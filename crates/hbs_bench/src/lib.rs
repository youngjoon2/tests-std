//! Bench-side model: DUT profiles, limits and the simulation model (contract 16), and the full
//! TOML schemas of stage 2 (contracts 23 and 24): every key of a DUT profile with `extends`,
//! the simulation model with `emit` and `put`, bench files with wiring, rating intersection,
//! the safety fingerprint, the project file and the pack manifest.
//!
//! The description document is `docs/interfaces/hbs_bench.md`. The decoders read the trees
//! that the IO layer built, report every finding with the range of a key or a value of the
//! file, and give a value only when no finding is an error. A profile that `extends` another
//! is decoded one file at a time ([`decode_dut_layer`]) and resolved as a chain
//! ([`resolve_profile`]). [`DutProfile::limit`] answers which limit a role is bound to;
//! [`DutProfile::value_at`] what `$dut.<path>` reads.
//!
//! This crate reads no file and computes no digest. A role's type is a name here: whether the
//! registry has it is the plan's question. Whether the roles, states, inputs and readings a
//! model names exist is the twin world's question.
//!
//! Stage 3 adds pure rules a device's opening uses, each called apart from the decoders
//! (contract change S3-CB): the form and normal form of an address per transport
//! ([`TransportAddress`]), a device's identity state ([`identity_state`]), where the minimum
//! of an intersected limit came from ([`EffectiveLimit::min_from`]) and the declared format of
//! an image ([`ImageFormat`]).
//!
//! Contract change P2-C adds two file models: the local layer of a bench ([`local`], ADR 0057;
//! package LB-N), whose decoder and layering are real, and a bench file of schema 2 whose
//! devices may leave `address` to that layer; and the run suite file ([`suite`], ADR 0058),
//! whose decoder is a skeleton until package SUITE-N1 fills it.

mod profile_edit;
pub use profile_edit::{ProfileEditError, ProfileKeyChange, profile_edit};

mod address;
mod bench;
mod decode_model;
mod decode_profile;
pub mod descriptor;
mod dut_file;
mod fingerprint;
mod identity;
mod kind;
mod layer;
pub mod local;
mod manifest;
mod model;
mod profile;
mod project;
mod read;
pub mod suite;
pub mod template;
mod wiring;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use address::{AddressProblem, TransportAddress, UsbSelection, UsbTransport};
pub use bench::{Address, Bench, Device, DutWiring, Wire, WireTarget, decode_bench, wires_for};
pub use decode_model::decode_sim_model;
pub use decode_profile::decode_dut_profile;
pub use fingerprint::{FingerprintError, IdentityNote, safety_fingerprint_text};
pub use identity::{IdentityGap, IdentityState, ReportedIdentity, identity_state};
pub use kind::BenchKind;
pub use layer::{DutLayer, decode_dut_layer, resolve_profile};
pub use manifest::{
    CodeCommandDecl, CommandEntry, DriverBody, DriverDecl, OutputKind, OutputSchema, PackManifest,
    ParamSchema, RunSpec, decode_manifest,
};
pub use model::{InitialState, Rule, RuleEffect, SimModel};
pub use profile::{
    DutProfile, DutValue, Image, ImageFormat, Inherited, Limit, LimitBinding, LimitLookup, Rail,
    Role, RoleLimit, UnguardedRef, Var, VarValue,
};
pub use project::{PackPin, Project, TypePin, Version, VersionReq, decode_project};
pub use wiring::{
    BoundSource, DeviceDecl, EffectiveLimit, EndpointDecl, IntersectError, RatingCheck,
    ResolvedRole, RoleType, Wiring, WiringProblem, intersect, resolve_wiring,
};
