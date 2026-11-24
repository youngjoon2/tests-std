//! Conversation-owned editable copies, ACP v1 and per-launch confirmation (contract 42).
pub mod acp;
pub mod conversation;
mod filesystem;
pub mod launch_line;
mod workspace;
pub use workspace::*;
pub const KNOWLEDGE_SERVER_NAME: &str = "hbstudio-knowledge";

pub use filesystem::SessionPlaces;
