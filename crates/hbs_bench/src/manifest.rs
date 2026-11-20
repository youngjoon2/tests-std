//! A pack manifest (`pack.toml`): everything a pack declares, statically (design 4).

use hbs_schema::{Decoded, EffectClass, Name, Origin, Spanned, Tree, TypeId, TypeName};

use crate::project::{Version, VersionReq};
use crate::read;

/// One pack manifest. Every path is as written, relative to the pack folder with `/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackManifest {
    pub id: TypeName,
    pub version: Version,
    /// The range of host interface versions the pack works with.
    pub host_api: VersionReq,
    /// The SPDX expression as written.
    pub license: String,
    /// `files`: the files the trust hash covers, in file order. The host reads no other file
    /// of the pack.
    pub files: Vec<Spanned<String>>,
    /// `[[driver]]`, in file order.
    pub drivers: Vec<DriverDecl>,
    /// The `file` of each `[[type]]`, in file order.
    pub types: Vec<Spanned<String>>,
    /// `[[command]]`, in file order.
    pub commands: Vec<CommandEntry>,
}

/// One `[[driver]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverDecl {
    pub id: TypeName,
    /// The type ids it implements, with their majors.
    pub implements: Vec<TypeId>,
    pub groups: Vec<Name>,
    pub transports: Vec<Name>,
    /// The schema of an instance's `settings`.
    pub settings: Vec<ParamSchema>,
    /// The schema of a role's `target`.
    pub target: Vec<ParamSchema>,
    /// What opening the port can do (control lines change, bytes sent, a device reset).
    pub open_effects: Vec<Name>,
    /// The identity query as written, or the word that says there is none.
    pub identify: Option<String>,
    pub body: DriverBody,
}

/// What runs a driver: exactly one of a descriptor file and a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriverBody {
    /// `descriptor = "<file>"`: a file the product's descriptor driver runs. Its content is
    /// contract 35.
    Descriptor(Spanned<String>),
    Run(RunSpec),
}

/// `run = { program = "..." }` or `run = { interpreter = "...", args = [..] }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunSpec {
    Program {
        program: String,
    },
    Interpreter {
        interpreter: Name,
        args: Vec<String>,
    },
}

/// One `[[command]]`: a group of a command file, or a code command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandEntry {
    /// `id = "<pack>.<group>@<major>"`, `file = "<command file>"`.
    Group {
        id: Spanned<String>,
        file: Spanned<String>,
    },
    Code(CodeCommandDecl),
}

/// A code command as declared. Nothing runs it before contract 39.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeCommandDecl {
    pub id: Spanned<String>,
    pub run: RunSpec,
    pub params: Vec<ParamSchema>,
    pub outputs: Vec<OutputSchema>,
    /// `roles`: role names with the type each must have, in file order.
    pub roles: Vec<(Name, TypeName)>,
    pub effects: Vec<EffectClass>,
    /// `sim = "host_only"`: the command reaches a device only through host callbacks. `false`
    /// when not declared.
    pub sim_host_only: bool,
}

/// A parameter of a schema: its type word, range and default as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSchema {
    pub name: Name,
    pub type_word: Spanned<String>,
    pub range: Option<Spanned<String>>,
    pub default: Option<Spanned<String>>,
}

/// An output of a code command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputSchema {
    pub name: Name,
    /// The unit symbol as written.
    pub unit: Option<String>,
    pub origin: Origin,
    /// The reading class word as written (`level`, `event`).
    pub class: Spanned<String>,
}

/// Decodes the tree of a `pack.toml`. `expected_id` is the name of the pack folder, or
/// `None` when the caller does not check the folder rule.
///
/// Stage stub: one finding `not-in-this-stage` on the root table, no value. The wave package
/// of `hbs_bench` gives the body (`hbs_bench.md`).
pub fn decode_manifest(tree: &Tree, expected_id: Option<&str>) -> Decoded<PackManifest> {
    let _ = expected_id;
    read::not_in_this_stage(tree.root.range, "pack.toml")
}
