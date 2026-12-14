//! Native Rust Angular Language Server binary (`ng-ls`).
//!
//! Usage:
//!   ng-ls --stdio [--tsgo /path/to/tsgo]

#![forbid(unsafe_code)]

use std::io;
use std::path::PathBuf;

use ng_ls::server::{LspServer, ServerConfig};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut tsgo_bin: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stdio" => {}
            "--tsgo" => {
                if let Some(p) = args.next() {
                    tsgo_bin = Some(PathBuf::from(p));
                }
            }
            "--help" | "-h" => {
                eprintln!("Usage: ng-ls --stdio [--tsgo <path-to-tsgo>]");
                std::process::exit(0);
            }
            _ => {}
        }
    }

    if tsgo_bin.is_none() {
        if let Ok(env_path) = std::env::var("NG_LS_TSGO_PATH") {
            if !env_path.is_empty() {
                tsgo_bin = Some(PathBuf::from(env_path));
            }
        }
    }

    let mut server = LspServer::new(ServerConfig { tsgo_bin });
    let stdin = io::stdin().lock();
    let stdout = io::stdout().lock();
    if let Err(err) = server.run(stdin, stdout) {
        eprintln!("ng-ls fatal error: {err}");
        std::process::exit(1);
    }
}
