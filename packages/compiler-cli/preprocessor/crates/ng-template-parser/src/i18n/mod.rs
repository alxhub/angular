//! Internationalization (i18n) support: the i18n message AST, message extraction from the HTML
//! AST, placeholder naming, message id digests and the message file formats. Mirrors Angular's
//! `packages/compiler/src/i18n` and `render3/view/i18n/meta.ts`.

pub mod ast;
pub mod digest;
pub mod extractor_merger;
pub mod message_bundle;
pub mod meta;
pub mod parser;
pub mod placeholder;
pub mod serializers;

pub use ast::{I18nMeta, JsMap, Message, MessagePlaceholder, MessageSpan, Node};
pub use message_bundle::MessageBundle;
pub use parser::I18nMessageFactory;
