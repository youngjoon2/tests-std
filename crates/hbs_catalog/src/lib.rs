//! The registry: typed model of types, verbs, readings and their twins, and lookup (contracts
//! 17 and 24).
//!
//! The description document is `docs/interfaces/hbs_catalog.md`. [`decode_type`] reads the
//! ranged tree of one type file into a [`DeviceType`] (contract 24: groups, events, streams,
//! units, safe positions, the twin's tables, events and rules), or reports every finding with
//! its byte range and gives no type. [`Registry::new`] holds decoded types and the unit table,
//! refuses two types with one id, and finds a type by its bare name.
//!
//! A type is known only as its file declares it. Nothing here reads a meaning from a name or
//! from an enumeration word.
//!
//! Contract 26 adds the registry of packs: [`Registry::build`] makes a registry from what the
//! loader found ([`RegistryParts`]), with the packs ([`PackEntry`]), the type pins, one shape of
//! command definition ([`CommandDef`], with the groups of [`group_command`]) and the problems
//! as content; [`RegistrySnapshot`] is the value handed around with its [`Generation`].
//!
//! Contract 27 row b adds the engine keywords as catalogue entries: the command kind
//! [`CommandKind::Keyword`] and the constant table [`KEYWORD_ENTRIES`] of a Korean title and
//! one line of help per line-head keyword of `hbs_script`.
//!
//! Stage 3's safety gate adds two rules on what a type declares (`hbs_catalog.md` 26), each
//! one function that every place holding it calls: the rule of safe verbs
//! ([`safe_verb_faults`], held by the decoder and by the engine) and the rule of the release
//! verb ([`release_faults`], held where [`Registry::build`] takes a pack place's type); and two
//! keys of a verb, `released_by` ([`Verb::released_by`]) and the write width `span` of an
//! `address` parameter ([`Verb::spans`]).
//!
//! The contract 25 widening of stage 3 (`hbs_catalog.md` 27) makes the grammar the decoder
//! reads a parameter's `type`, `default` and `range` with public, so that a schema written
//! elsewhere (a driver's `settings` and `target`, held against by `hbs_plan`) is read by the
//! same functions and not by a copy: [`read_type_word`], [`read_typed_value`],
//! [`read_typed_range`].
//!
//! Judgment D-26 (FX-D26) adds what a capability group protects, as the type file declares it
//! (`protects`, `armed` of `[group.<g>]`): [`DeviceType::protections`] and
//! [`DeviceType::protects`]. A group that declares nothing is an ordinary group whatever its name.

mod build;
mod code_command;
mod command;
mod csv;
pub use code_command::{CodeDeclaration, CodeOutput, CodeOutputKind, CodeParameter, is_computed};
pub use csv::{
    CsvCommand, CsvCommands, CsvKey, CsvKind, CsvLookup, CsvMap, CsvMapFile, CsvMapSummary,
    CsvOrigin, CsvRole, CsvRoles, CsvSource, CsvTarget, EXPECTED_MAX, EXPECTED_MIN, csv_diagnostic,
    csv_unprovided, decode_csv_map,
};
mod declared;
mod decode;
pub mod extract;
mod findings;
mod forms;
mod group;
mod keyword;
mod kind;
mod members;
mod model;
mod pack;
mod parts;
mod registry;
mod rules;
mod safe;
mod search;
// The stage-3 declarations of a type file (contract change P3-C1, ADR 0061 and 0062): sessions,
// aggregate readings, artifacts, sensitive readings, table parameters, the twin's sessions.
pub mod session;
mod session_decl;
mod snapshot;
mod twin;
mod twin_fit;
mod vendor;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use command::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, Effects, GroupCommandError,
    MAX_CALL_DEPTH, Output, group_command, member_commands,
};
pub use decode::decode_type;
pub use forms::{
    hbt_value, read_setting_value, read_type_word, read_typed_range, read_typed_value,
};
pub use keyword::{KEYWORD_ENTRIES, KeywordEntry, keyword_entry};
pub use kind::CatalogKind;
pub use model::{
    Derived, DeviceType, EffectDecl, GroupProtection, Param, Protects, Reading, ReadingClass,
    ReadingField, SafeDecl, SafeLookup, SafePosition, SafeState, Stream, Timing, Twin, TwinCase,
    TwinEmit, TwinExpr, TwinLater, TwinPut, TwinReading, TwinRule, TwinTable, TwinVar, TwinVerb,
    Verb, WatchdogArmed, WriteSpan,
};
pub use pack::{DriverSummary, PackEntry, PackPlace, PackState};
pub use parts::{
    GroupFilePart, ManifestPart, PackPart, PartProblem, PinFit, PlaceProblem, RegistryParts,
    TypeFilePart,
};
pub use registry::{Registry, RegistryError, RegistryProblem, TypeLookup};
pub use rules::{ReleaseCause, ReleaseFault, SafeVerbFault, release_faults, safe_verb_faults};
pub use search::{Hit, HitField};
pub use snapshot::{Generation, RegistrySnapshot};
pub use vendor::{VendorConflict, VendorDeclaration, VendorError, VendorSet, bind_vendor};
