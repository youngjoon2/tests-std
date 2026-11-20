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

mod declared;
mod decode;
mod findings;
mod forms;
mod kind;
mod members;
mod model;
mod registry;
mod twin;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decode::decode_type;
pub use kind::CatalogKind;
pub use model::{
    Derived, DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl,
    SafeLookup, SafePosition, SafeState, Stream, Timing, Twin, TwinEmit, TwinExpr, TwinLater,
    TwinPut, TwinReading, TwinRule, TwinTable, TwinVar, TwinVerb, Verb,
};
pub use registry::{Registry, RegistryError, TypeLookup};
