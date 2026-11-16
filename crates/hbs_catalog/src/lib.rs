//! Immutable command knowledge supplied by a caller, without IO or wire formats.
//!
//! Missing information stays missing. No command vocabulary is built in
//! (문서 01 §7 L96, CAT-1). See `docs/interfaces/hbs_catalog.md` for the contract.
//!
//! Fixtures deliberately have no product API, including in release builds:
//! ```compile_fail
//! use hbs_catalog::fixtures;
//! ```

mod knowledge;
mod model;
mod search;

pub use knowledge::{
    ContractId, Evidence, InvalidContractId, Knowledge, KnowledgeStatus, UnverifiedBasis,
};
pub use model::{
    Command, CommandKind, CommandRole, Coverage, EvidenceKind, KbCard, Lifecycle, Versions,
    WaitBehavior,
};
pub use search::{Catalog, CommandMatch, Lookup, MatchLocation, NameMatch, NameSource};
