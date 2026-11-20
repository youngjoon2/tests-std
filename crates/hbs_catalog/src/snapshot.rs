//! The value handed around (design 5: "세대 id가 붙은 `Arc`", contract 26).

use std::sync::Arc;

use hbs_schema::Digest;

use crate::registry::Registry;

/// The generation of a snapshot. The supplier of snapshots (the workspace service of contract
/// 27, or `hbs_cli` for one run) gives it and raises it whenever it builds a snapshot from
/// changed inputs. Generations compare only within one supplier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(pub u64);

/// One immutable registry with its generation and its content digest. Cloning copies a
/// pointer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrySnapshot {
    pub generation: Generation,
    /// The registry content digest (`hbs_files::registry_content_digest` over the selected
    /// packs and the type pins). What two processes compare.
    pub content: Digest,
    pub registry: Arc<Registry>,
}
