//! Agent services. ACP v1 transport and permission policy are in [`acp`].

pub mod acp;
pub mod conversation;

mod filesystem;
mod workspace;

pub use workspace::*;

/// Small, fabricated inputs shared with model-layer contract tests.
pub mod fixtures {
    pub const BASE: &[u8] = b"# first\n# keep one\n# second\n# keep two\n# third\n";
    pub const TARGET: &[u8] = b"# FIRST\n# keep one\n# SECOND\n# keep two\n# THIRD\n";
}
