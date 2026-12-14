//! The Render3 template parsing pipeline (upstream `render3/`): the HTML AST to Render3 AST
//! transform, the block creators, the Render3 AST and `parseTemplate`.

pub mod r3_ast;
pub mod r3_boundaries;
pub mod r3_content_blocks;
pub mod r3_control_flow;
pub mod r3_deferred_blocks;
pub mod r3_deferred_triggers;
pub mod r3_template_transform;
pub mod util;
pub mod view;
