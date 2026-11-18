//! Agent services. ACP v1 transport and permission policy are in [`acp`].

pub mod acp;
pub mod conversation;
pub mod launch_line;

mod filesystem;
mod prompt;
mod unknown;
mod workspace;

pub use prompt::*;
pub use unknown::*;
pub use workspace::*;

/// T046 decision 6 / T062 decision 5: one name for session setup and prompt
/// knowledge guidance (document 01 §5, AI-3). No configuration override.
pub const KNOWLEDGE_SERVER_NAME: &str = "hbstudio-knowledge";

/// Small, fabricated inputs shared with model-layer contract tests.
pub mod fixtures {
    pub const BASE: &[u8] = b"# first\n# keep one\n# second\n# keep two\n# third\n";
    pub const TARGET: &[u8] = b"# FIRST\n# keep one\n# SECOND\n# keep two\n# THIRD\n";
}
