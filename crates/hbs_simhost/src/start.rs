//! The start of a session (`hbs_sim.md` section 19): read every input as exact bytes against
//! its digest, decode with the same crates as `hbs.exe`, build the registry and the world, and
//! compute the registry digest. The first failure stops the start; no session is built from
//! part of the inputs.

use hbs_bench::{DutProfile, SimModel, decode_dut_profile, decode_sim_model};
use hbs_catalog::{DeviceType, Registry, RegistryError, TypeLookup, decode_type};
use hbs_files::{InputError, InputFile, TomlError, parse_toml, read_input, registry_digest};
use hbs_schema::{Decoded, Diagnostic, Name, Tree, TypeId, TypeName, UnitTable};
use hbs_sim::{SimError, SimRole, World};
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
    /// An input is not a TOML document.
    Toml {
        path: PathBuf,
        error: TomlError,
    },
    /// An input is TOML but not a file of its kind: the decoder gave no value.
    Decode {
        path: PathBuf,
        kind: Kind,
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

/// Starts a session from the argument vector (`hbs_sim.md` section 19, steps 1 to 9).
pub fn session(args: &[OsString]) -> Result<Session, StartError> {
    let inputs = args::parse(args).map_err(StartError::Usage)?;
    // Step 2: every input, in the order of the argument vector, before anything is decoded.
    let type_files = inputs
        .types
        .iter()
        .map(read)
        .collect::<Result<Vec<InputFile>, StartError>>()?;
    let dut_file = read(&inputs.dut)?;
    let sim_file = inputs.sim.as_ref().map(read).transpose()?;
    // Step 3.
    let units = UnitTable::product();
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
    // Step 5: no name rule, the stored copy is named by its digest.
    let profile: DutProfile = value(
        &dut_file,
        Kind::Dut,
        decode_dut_profile(&tree(&dut_file)?, registry.units(), None),
    )?;
    // Step 6: the model is the file the argument vector gives; the profile's text is not
    // resolved.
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
    // Step 9: (type id, digest of its file) for every type.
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
    let usage_line = "usage: --input type <digest> <path> (one or more), --input dut <digest> <path>, [--input sim <digest> <path>]";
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
            format!("argument {position} is not type, dut or sim")
        }
        UsageError::DigestForm { position } => {
            format!("argument {position} is not sha256: and 64 lowercase hex digits")
        }
        UsageError::OutOfOrder { position, kind } => format!(
            "argument {position}: an input of kind {} is not allowed here",
            kind.as_str()
        ),
        UsageError::NoDut => "no --input dut is given".to_owned(),
    };
    format!("{problem}; {usage_line}")
}

/// A path as the operating system gave it, for a message.
fn shown(path: &Path) -> std::path::Display<'_> {
    path.display()
}
