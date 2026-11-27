//! Conversation-owned editable copies, ACP v1 and per-launch confirmation (contract 42).
pub mod acp;
pub mod conversation;
mod filesystem;
pub mod launch_line;
mod workspace;
pub use workspace::*;
pub const KNOWLEDGE_SERVER_NAME: &str = "hbstudio-knowledge";
/// The second MCP server of `session/new`: the AI operation server (contract 59, 6.1).
pub const OPERATE_SERVER_NAME: &str = "hbstudio-operate";

pub use filesystem::SessionPlaces;
