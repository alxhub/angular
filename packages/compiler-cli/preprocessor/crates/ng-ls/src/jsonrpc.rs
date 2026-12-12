//! Minimal, zero-dependency LSP JSON-RPC 2.0 `Content-Length` framing and bidirectional client.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RpcId {
    Int(i64),
    Str(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcMessage {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<RpcId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

impl RpcMessage {
    pub fn request(id: RpcId, method: impl Into<String>, params: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id: Some(id),
            method: Some(method.into()),
            params: Some(params),
            result: None,
            error: None,
        }
    }

    pub fn notification(method: impl Into<String>, params: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id: None,
            method: Some(method.into()),
            params: Some(params),
            result: None,
            error: None,
        }
    }

    pub fn response(id: RpcId, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id: Some(id),
            method: None,
            params: None,
            result: Some(result),
            error: None,
        }
    }

    pub fn error_response(id: RpcId, code: i64, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id: Some(id),
            method: None,
            params: None,
            result: None,
            error: Some(RpcError {
                code,
                message: message.into(),
                data: None,
            }),
        }
    }

    pub fn is_request(&self) -> bool {
        self.id.is_some() && self.method.is_some()
    }

    pub fn is_notification(&self) -> bool {
        self.id.is_none() && self.method.is_some()
    }

    pub fn is_response(&self) -> bool {
        self.id.is_some() && self.method.is_none()
    }
}

/// Reads a single `Content-Length`-framed JSON-RPC message from `reader`.
/// Returns `Ok(None)` on clean EOF.
pub fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<RpcMessage>> {
    let mut content_length: Option<usize> = None;
    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            if content_length.is_some() {
                break;
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("Content-Length") {
                content_length = v.trim().parse::<usize>().ok();
            }
        }
    }

    let len = content_length.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "missing Content-Length header in JSON-RPC frame",
        )
    })?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    let msg: RpcMessage = serde_json::from_slice(&buf)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("invalid JSON-RPC: {e}")))?;
    Ok(Some(msg))
}

/// Writes a single `Content-Length`-framed JSON-RPC message to `writer` and flushes.
pub fn write_message<W: Write>(writer: &mut W, msg: &RpcMessage) -> io::Result<()> {
    let body = serde_json::to_vec(msg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()
}

/// Thread-safe JSON-RPC client over an arbitrary reader/writer pair (e.g. a child `tsgo --lsp`
/// process or a Unix domain socket). Handles server-initiated requests automatically (responding
/// with `null` so `tsgo` never deadlocks on `client/registerCapability` or `window/workDoneProgress/create`).
pub struct JsonRpcClient {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    next_id: AtomicI64,
    pending: Arc<Mutex<HashMap<i64, Arc<(Mutex<Option<Result<Value, String>>>, Condvar)>>>>,
}

impl JsonRpcClient {
    pub fn start<R, W>(reader: R, writer: W) -> Self
    where
        R: io::Read + Send + 'static,
        W: Write + Send + 'static,
    {
        let writer: Arc<Mutex<Box<dyn Write + Send>>> = Arc::new(Mutex::new(Box::new(writer)));
        let pending: Arc<Mutex<HashMap<i64, Arc<(Mutex<Option<Result<Value, String>>>, Condvar)>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        let reader_writer = writer.clone();
        let reader_pending = pending.clone();
        std::thread::spawn(move || {
            let mut buf_reader = BufReader::new(reader);
            while let Ok(Some(msg)) = read_message(&mut buf_reader) {
                if msg.is_response() {
                    if let Some(RpcId::Int(id)) = msg.id {
                        let slot = reader_pending.lock().unwrap().remove(&id);
                        if let Some(slot) = slot {
                            let res = if let Some(err) = msg.error {
                                Err(format!("RPC error {}: {}", err.code, err.message))
                            } else {
                                Ok(msg.result.unwrap_or(Value::Null))
                            };
                            let (lock, cvar) = &*slot;
                            *lock.lock().unwrap() = Some(res);
                            cvar.notify_all();
                        }
                    }
                } else if msg.is_request() {
                    // Reply `null` to server->client requests (e.g. registerCapability, workDoneProgress)
                    // so tsgo never blocks waiting on client acks.
                    if let Some(id) = msg.id {
                        let resp = RpcMessage::response(id, Value::Null);
                        if let Ok(mut w) = reader_writer.lock() {
                            let _ = write_message(&mut *w, &resp);
                        }
                    }
                }
            }
            // Wake any remaining waiters with EOF error.
            let mut map = reader_pending.lock().unwrap();
            for (_, slot) in map.drain() {
                let (lock, cvar) = &*slot;
                *lock.lock().unwrap() = Some(Err("JSON-RPC stream closed".to_string()));
                cvar.notify_all();
            }
        });

        Self {
            writer,
            next_id: AtomicI64::new(1),
            pending,
        }
    }

    pub fn send_notification(&self, method: &str, params: Value) -> Result<(), String> {
        let msg = RpcMessage::notification(method, params);
        let mut w = self.writer.lock().map_err(|e| e.to_string())?;
        write_message(&mut *w, &msg).map_err(|e| e.to_string())
    }

    pub fn send_request(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let slot = Arc::new((Mutex::new(None), Condvar::new()));
        self.pending.lock().unwrap().insert(id, slot.clone());

        let msg = RpcMessage::request(RpcId::Int(id), method, params);
        {
            let mut w = self.writer.lock().map_err(|e| e.to_string())?;
            if let Err(e) = write_message(&mut *w, &msg) {
                self.pending.lock().unwrap().remove(&id);
                return Err(e.to_string());
            }
        }

        let (lock, cvar) = &*slot;
        let mut guard = lock.lock().unwrap();
        while guard.is_none() {
            guard = cvar.wait(guard).unwrap();
        }
        guard.take().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn roundtrip_content_length_frame() {
        let msg = RpcMessage::request(
            RpcId::Int(42),
            "textDocument/hover",
            serde_json::json!({"textDocument": {"uri": "file:///a.ts"}}),
        );
        let mut buf = Vec::new();
        write_message(&mut buf, &msg).unwrap();
        let mut cursor = Cursor::new(buf);
        let decoded = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(decoded.id, Some(RpcId::Int(42)));
        assert_eq!(decoded.method.as_deref(), Some("textDocument/hover"));
    }
}
