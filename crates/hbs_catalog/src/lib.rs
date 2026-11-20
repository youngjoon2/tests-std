//! The registry: typed model of types, verbs, readings and their twins, and lookup (contracts
//! 17 and 24).
//!
//! The description document is `docs/interfaces/hbs_catalog.md`. [`decode_type`] reads the
//! ranged tree of one type file of the stage-1 subset into a [`DeviceType`], or reports every
//! finding with its byte range and gives no type. Contract 24 widens the model to the whole
//! type file (groups, events, streams, units, safe positions, the twin's tables, events and
//! rules); until the wave package of this crate, the decoder keeps its stage-1 answers and
//! gives every member contract 24 added its "nothing declared" value. [`Registry::new`] holds
//! decoded types and the unit table, refuses two types with one id, and finds a type by its
//! bare name.
//!
//! A type is known only as its file declares it. Nothing here reads a meaning from a name or
//! from an enumeration word.
//!
//! Contract 26 adds the registry of packs: [`Registry::build`] makes a registry from what the
//! loader found ([`RegistryParts`]), with the packs ([`PackEntry`]), the type pins, one shape of
//! command definition ([`CommandDef`]) and the problems as content; [`RegistrySnapshot`] is
//! the value handed around with its [`Generation`].

mod command;
mod declared;
mod decode;
mod findings;
mod forms;
mod kind;
mod members;
mod model;
mod pack;
mod parts;
mod registry;
mod search;
mod snapshot;
mod twin;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use command::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, Effects, GroupCommandError,
    MAX_CALL_DEPTH, Output, group_command, member_commands,
};
pub use decode::decode_type;
pub use kind::CatalogKind;
pub use model::{
    Derived, DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl,
    SafeLookup, SafePosition, SafeState, Stream, Timing, Twin, TwinEmit, TwinExpr, TwinLater,
    TwinPut, TwinReading, TwinRule, TwinTable, TwinVar, TwinVerb, Verb,
};
pub use pack::{DriverSummary, PackEntry, PackPlace, PackState};
pub use parts::{
    GroupFilePart, ManifestPart, PackPart, PartProblem, PinFit, PlaceProblem, RegistryParts,
    TypeFilePart,
};
pub use registry::{Registry, RegistryError, RegistryProblem, TypeLookup};
pub use search::{Hit, HitField};
pub use snapshot::{Generation, RegistrySnapshot};
