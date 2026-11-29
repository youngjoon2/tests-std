//! The start of a session (`hbs_sim.md` sections 19 and 19.1): read every input as exact bytes
//! against its digest, build the unit table from the units input, decode with the same crates
//! as `hbs.exe`, resolve the DUT profile chain, build the registry and the world, and compute
//! the registry digest. The first failure stops the start; no session is built from part of
//! the inputs.

use hbs_bench::{DutLayer, SimModel, decode_dut_layer, decode_sim_model, resolve_profile};
use hbs_catalog::{DeviceType, Registry, RegistryError, TypeLookup, decode_type};
use hbs_files::{InputError, InputFile, TomlError, parse_toml, read_input, registry_digest};
use hbs_schema::{Decoded, Diagnostic, Name, Tree, TypeId, TypeName, UnitTable};
use hbs_sim::{SimError, SimRole, World};
use hbs_wire::WireError;
use hbs_wire::record::{decode_units, pack_unit_table};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::args::{self, Input, Kind, Place, UsageError};
use crate::session::{Session, SessionRole};
use crate::text;

/// Why the host did not start serving. Each variant names the argument place or the file.
#[derive(Debug)]
pub enum StartError {
    Usage(UsageError),
    /// An input could not be read, or its bytes have another digest than the argument gives.
    Read(InputError),
    /// The units input is not the text `encode_units` writes: not UTF-8, or not that JSON
    /// array and one line ending (`hbs_wire.md` 19.2).
    Units {
        path: PathBuf,
        detail: String,
    },
    /// An input is not a TOML document.
    Toml {
        path: PathBuf,
        error: TomlError,
    },
    /// An input is TOML but not a file of its kind: the decoder gave no value. For a file of
    /// the DUT profile chain, the layer of that file has no value.
    Decode {
        path: PathBuf,
        kind: Kind,
        diagnostics: Vec<Diagnostic>,
    },
    /// The layers of the DUT profile chain do not resolve into one profile: their links do not
    /// hold, or the profile they make is not whole. The findings have ranges in the leaf's
    /// file (`hbs_bench.md` 17), and `path` is that file.
    Chain {
        path: PathBuf,
        diagnostics: Vec<Diagnostic>,
    },
    /// Two type files have one id.
    Registry(RegistryError),
    /// The DUT profile names a simulation model and no `--input sim` is given, or the other
    /// way round.
    ModelPresence {
        profile_names_one: bool,
    },
    /// The type of a role is not exactly one type of the registry.
    RoleType {
        role: Name,
        type_name: TypeName,
        found: Vec<TypeId>,
    },
    /// The world refuses the roles and the model.
    World(SimError),
    /// The served connection could not be set up.
    Serve(hbs_rpc::Error),
}

/// Starts a session from the argument vector (`hbs_sim.md` sections 19 and 19.1, steps 1 to 9).
pub fn session(args: &[OsString]) -> Result<Session, StartError> {
    let inputs = args::parse(args).map_err(StartError::Usage)?;
    // Step 2: every input, in the order of the argument vector, before anything is decoded.
    let type_files = read_all(&inputs.types)?;
    let units_file = inputs.units.as_ref().map(read).transpose()?;
    let leaf_file = read(&inputs.leaf)?;
    let extended_files = read_all(&inputs.extended)?;
    let sim_file = inputs.sim.as_ref().map(read).transpose()?;
    // Step 3: the unit table of the run's pack unit declarations (19.1), the product table
    // without them. The problems `with_units` gives do not stop the start (H38): the registry
    // has shown them already, and a declaration it leaves out is missing from both tables.
    let units = match &units_file {
        Some(file) => unit_table(file)?,
        None => UnitTable::product(),
    };
    let mut types = Vec::with_capacity(type_files.len());
    let mut digests = Vec::with_capacity(type_files.len());
    for file in &type_files {
        let tree = tree(file)?;
        let device_type: DeviceType = value(file, Kind::Type, decode_type(&tree, &units))?;
        digests.push((device_type.id.clone(), file.digest.clone()));
        types.push(device_type);
    }
    // Step 4: the types in argument order.
    let registry = Registry::new(types, units).map_err(StartError::Registry)?;
    // Step 5: each file of the chain as a layer, in argument order (the leaf first), then the
    // layers resolved into one profile. No name rule: a stored copy is named by its digest.
    let mut layers: Vec<DutLayer> = Vec::with_capacity(1 + extended_files.len());
    for file in std::iter::once(&leaf_file).chain(&extended_files) {
        let decoded = decode_dut_layer(&tree(file)?, registry.units(), None);
        layers.push(value(file, Kind::Dut, decoded)?);
    }
    let resolved = resolve_profile(&layers);
    let Some(profile) = resolved.value else {
        return Err(StartError::Chain {
            path: leaf_file.path.clone(),
            diagnostics: resolved.diagnostics,
        });
    };
    // Step 6: the model is the file the argument vector gives, held against the resolved
    // profile's `sim` (that of the nearest layer that writes one); its text is not resolved.
    let model: Option<SimModel> = match (&profile.sim, &sim_file) {
        (Some(_), Some(file)) => Some(value(
            file,
            Kind::Sim,
            decode_sim_model(&tree(file)?, registry.units()),
        )?),
        (None, None) => None,
        (named, _) => {
            return Err(StartError::ModelPresence {
                profile_names_one: named.is_some(),
            });
        }
    };
    // Step 7: in profile order, only a type found exactly once.
    let mut roles = Vec::with_capacity(profile.roles.len());
    for role in &profile.roles {
        match registry.lookup(&role.type_name) {
            TypeLookup::Found(device_type) => roles.push(SessionRole {
                name: role.name.clone(),
                device_type: device_type.clone(),
            }),
            TypeLookup::Missing => return Err(role_type(role, Vec::new())),
            TypeLookup::Ambiguous(found) => return Err(role_type(role, found)),
        }
    }
    // Step 8.
    let sim_roles: Vec<SimRole<'_>> = roles
        .iter()
        .map(|role| SimRole {
            role: &role.name,
            device_type: &role.device_type,
        })
        .collect();
    let world =
        World::new(&sim_roles, model.as_ref(), registry.units()).map_err(StartError::World)?;
    // Step 9: (type id, digest of its file) for every type. The units input is not in it: it
    // is bound by its own digest (18.1).
    let manifest = registry_digest(&digests).hex().to_owned();
    Ok(Session::new(
        world,
        roles,
        registry.units().clone(),
        manifest,
    ))
}

fn read(input: &Input) -> Result<InputFile, StartError> {
    read_input(&input.path, Some(&input.digest)).map_err(StartError::Read)
}

fn read_all(inputs: &[Input]) -> Result<Vec<InputFile>, StartError> {
    inputs.iter().map(read).collect()
}

/// The unit table of the units input (19.1, step 3): its bytes as UTF-8, read by
/// `hbs_wire::record::decode_units`, and the table `pack_unit_table` builds of that list, the
/// function the registry's and the record's tables come from. Its problems are left out (H38).
fn unit_table(file: &InputFile) -> Result<UnitTable, StartError> {
    let not_units = |detail: String| StartError::Units {
        path: file.path.clone(),
        detail,
    };
    let text = std::str::from_utf8(&file.bytes)
        .map_err(|error| not_units(format!("not UTF-8 after byte {}", error.valid_up_to())))?;
    let declared =
        decode_units(text).map_err(|error: WireError| not_units(text::wire_error(&error)))?;
    let (table, _problems) = pack_unit_table(&declared);
    Ok(table)
}

fn tree(file: &InputFile) -> Result<Tree, StartError> {
    parse_toml(&file.bytes).map_err(|error| StartError::Toml {
        path: file.path.clone(),
        error,
    })
}

/// The decoded value, or the findings of the file that has none.
fn value<T>(file: &InputFile, kind: Kind, decoded: Decoded<T>) -> Result<T, StartError> {
    decoded.value.ok_or_else(|| StartError::Decode {
        path: file.path.clone(),
        kind,
        diagnostics: decoded.diagnostics,
    })
}

fn role_type(role: &hbs_bench::Role, found: Vec<TypeId>) -> StartError {
    StartError::RoleType {
        role: role.name.clone(),
        type_name: role.type_name.clone(),
        found,
    }
}

/// The stderr text of a start failure: the argument place or the file, and what is wrong
/// there (ER-2).
pub fn describe(error: &StartError) -> String {
    match error {
        StartError::Usage(usage) => describe_usage(usage),
        StartError::Read(InputError::Read { path, detail }) => {
            format!("{}: the file cannot be read: {detail}", shown(path))
        }
        // `read_input` sets no limit; the arm says a limit's words should a limited read give
        // one (package FU-LIM: `InputError::Limit`).
        StartError::Read(InputError::Limit { path, exceeded }) => {
            format!("{}: the file cannot be read: {exceeded}", shown(path))
        }
        StartError::Read(InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => format!(
            "{}: the bytes have digest {}, the argument gives {}",
            shown(path),
            actual.as_str(),
            expected.as_str()
        ),
        StartError::Read(InputError::PathForm { text }) => {
            format!("{text}: not a path this host reads")
        }
        StartError::Units { path, detail } => {
            format!("{}: not a units input: {detail}", shown(path))
        }
        StartError::Toml { path, error } => match error {
            TomlError::InvalidUtf8 { valid_up_to } => {
                format!("{}: not UTF-8 after byte {valid_up_to}", shown(path))
            }
            TomlError::Syntax { range, detail, .. } => match range {
                Some(range) => format!(
                    "{}: not TOML at bytes {}..{}: {detail}",
                    shown(path),
                    range.start,
                    range.end
                ),
                None => format!("{}: not TOML: {detail}", shown(path)),
            },
        },
        StartError::Decode {
            path,
            kind,
            diagnostics,
        } => format!(
            "{}: not a {} file: {}",
            shown(path),
            kind.as_str(),
            text::findings(diagnostics)
        ),
        StartError::Chain { path, diagnostics } => format!(
            "{}: the DUT profile chain the argument vector gives does not resolve: {}",
            shown(path),
            text::findings(diagnostics)
        ),
        StartError::Registry(RegistryError::DuplicateType(id)) => {
            format!("two type files have the id {id}")
        }
        StartError::ModelPresence {
            profile_names_one: true,
        } => "the DUT profile names a simulation model and no --input sim is given".to_owned(),
        StartError::ModelPresence {
            profile_names_one: false,
        } => "an --input sim is given and the DUT profile names no simulation model".to_owned(),
        StartError::RoleType {
            role,
            type_name,
            found,
        } => {
            if found.is_empty() {
                format!(
                    "role {}: no type file has the type {}",
                    role.as_str(),
                    type_name.as_str()
                )
            } else {
                let ids: Vec<String> = found.iter().map(TypeId::to_string).collect();
                format!(
                    "role {}: the type {} has more than one major: {}",
                    role.as_str(),
                    type_name.as_str(),
                    ids.join(", ")
                )
            }
        }
        StartError::World(error) => {
            format!("the world cannot be built: {}", text::sim_error(error))
        }
        StartError::Serve(error) => format!("stdin and stdout cannot be served: {error}"),
    }
}

fn describe_usage(usage: &UsageError) -> String {
    let usage_line = "usage: --input type <digest> <path> (one or more), [--input units <digest> <path>], --input dut <digest> <path> (one per file of the profile chain, the leaf first), [--input sim <digest> <path>]";
    let problem = match usage {
        UsageError::Empty => "no argument is given".to_owned(),
        UsageError::NotUnicode { position } => format!("argument {position} is not Unicode"),
        UsageError::NotInputWord { position } => {
            format!("argument {position} is not --input")
        }
        UsageError::Missing { position, place } => {
            let place = match place {
                Place::Kind => "kind",
                Place::Digest => "digest",
                Place::Path => "path",
            };
            format!("argument {position} is missing: the {place} of the input")
        }
        UsageError::KindUnknown { position } => {
            format!("argument {position} is not type, units, dut or sim")
        }
        UsageError::DigestForm { position } => {
            format!("argument {position} is not sha256: and 64 lowercase hex digits")
        }
        UsageError::OutOfOrder { position, kind } => format!(
            "argument {position}: an input of kind {} is not allowed here",
            kind.as_str()
        ),
        UsageError::ChainTooLong { position } => format!(
            "argument {position}: a DUT profile chain holds at most {} files",
            hbs_files::PROFILE_CHAIN_MAX
        ),
        UsageError::NoDut => "no --input dut is given".to_owned(),
    };
    format!("{problem}; {usage_line}")
}

/// A path as the operating system gave it, for a message.
fn shown(path: &Path) -> std::path::Display<'_> {
    path.display()
}
