//! The registry: typed model of types, verbs, readings and their twins, and lookup (contract 17).
//!
//! The description document is `docs/interfaces/hbs_catalog.md`. This is the contract
//! skeleton: the model types, the spelling table of the decode kinds, the registry's accessors
//! and its lookup, and the member lookups of a type are real. The two bodies that check and
//! decode, [`decode_type`] and [`Registry::new`], answer with the stage stub until the stage-1
//! implementation package fills them.
//!
//! A type is known only as its file declares it. Nothing here reads a meaning from a name or
//! from an enumeration word.

mod decode;
mod kind;
mod model;
mod registry;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decode::decode_type;
pub use kind::CatalogKind;
pub use model::{
    DeviceType, Param, Reading, ReadingClass, ReadingField, SafeState, Twin, TwinExpr, TwinReading,
    TwinVar, TwinVerb, Verb,
};
pub use registry::{Registry, RegistryError, TypeLookup};
