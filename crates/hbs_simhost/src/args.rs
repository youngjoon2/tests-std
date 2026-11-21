//! The argument vector (`hbs_sim.md` sections 18 and 18.1): groups of four, `--input`, a kind, a
//! digest and a path. The types come first (one or more), then at most one units input, then
//! the files of the DUT profile chain (one or more, at most `PROFILE_CHAIN_MAX`, the leaf first),
//! then at most one simulation model. Anything else is a usage error.

use hbs_files::PROFILE_CHAIN_MAX;
use hbs_schema::Digest;
use std::ffi::OsString;
use std::path::PathBuf;

/// The word that opens every group of four.
const INPUT_WORD: &str = "--input";

/// One input file named on the argument vector: the digest its bytes must have and the path
/// as the operating system gave it (not required to be UTF-8, not looked at).
#[derive(Debug)]
pub struct Input {
    pub digest: Digest,
    pub path: PathBuf,
}

/// The inputs of one run, in the order of the argument vector.
#[derive(Debug)]
pub struct Inputs {
    /// One or more type files.
    pub types: Vec<Input>,
    /// The run's pack unit declarations (section 18.1); absent when the selected packs
    /// declare no unit.
    pub units: Option<Input>,
    /// The first file of the DUT profile chain: the leaf, the profile the user gave.
    pub leaf: Input,
    /// The other files of the chain, each the profile the one before it extends; with the
    /// leaf at most [`PROFILE_CHAIN_MAX`] files.
    pub extended: Vec<Input>,
    pub sim: Option<Input>,
}

/// The kind word of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Type,
    Units,
    Dut,
    Sim,
}

impl Kind {
    fn parse(text: &str) -> Option<Kind> {
        match text {
            "type" => Some(Kind::Type),
            "units" => Some(Kind::Units),
            "dut" => Some(Kind::Dut),
            "sim" => Some(Kind::Sim),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Type => "type",
            Kind::Units => "units",
            Kind::Dut => "dut",
            Kind::Sim => "sim",
        }
    }
}

/// What is wrong with the argument vector. `position` is the 1-based place of the argument
/// that is wrong or missing (the program name is not counted).
#[derive(Debug)]
pub enum UsageError {
    /// No argument at all.
    Empty,
    /// The argument is not Unicode: the word, the kind and the digest must be.
    NotUnicode { position: usize },
    /// The argument that opens a group is not `--input`.
    NotInputWord { position: usize },
    /// The group ends before this place: its kind, digest or path is missing.
    Missing { position: usize, place: Place },
    /// The kind is not `type`, `units`, `dut` or `sim`.
    KindUnknown { position: usize },
    /// The digest is not `sha256:` and 64 lowercase hex digits.
    DigestForm { position: usize },
    /// A group of this kind is not allowed here: a type after the units input or a DUT
    /// profile; a units input before any type, after a DUT profile, or a second one; a DUT
    /// profile before any type or after the model; a model before any DUT profile, or a second
    /// one.
    OutOfOrder { position: usize, kind: Kind },
    /// One DUT profile more than a chain holds (`PROFILE_CHAIN_MAX`).
    ChainTooLong { position: usize },
    /// The argument vector names types but no DUT profile.
    NoDut,
}

/// The places of a group after its opening word.
#[derive(Clone, Copy, Debug)]
pub enum Place {
    Kind,
    Digest,
    Path,
}

/// Reads the argument vector (`hbs_sim.md` sections 18 and 18.1). The first problem, from the
/// front, is the answer.
pub fn parse(args: &[OsString]) -> Result<Inputs, UsageError> {
    if args.is_empty() {
        return Err(UsageError::Empty);
    }
    let mut types = Vec::new();
    let mut units = None;
    let mut duts = Vec::new();
    let mut sim = None;
    let mut index = 0;
    while index < args.len() {
        if text(&args[index], index)? != INPUT_WORD {
            return Err(UsageError::NotInputWord {
                position: index + 1,
            });
        }
        let kind_at = index + 1;
        let kind = Kind::parse(required_text(args, kind_at, Place::Kind)?).ok_or(
            UsageError::KindUnknown {
                position: kind_at + 1,
            },
        )?;
        let digest_at = index + 2;
        let digest = Digest::new(required_text(args, digest_at, Place::Digest)?).ok_or(
            UsageError::DigestForm {
                position: digest_at + 1,
            },
        )?;
        let path_at = index + 3;
        let Some(path) = args.get(path_at) else {
            return Err(UsageError::Missing {
                position: path_at + 1,
                place: Place::Path,
            });
        };
        let input = Input {
            digest,
            path: PathBuf::from(path),
        };
        match kind {
            Kind::Type if units.is_none() && duts.is_empty() => types.push(input),
            Kind::Units if !types.is_empty() && units.is_none() && duts.is_empty() => {
                units = Some(input);
            }
            Kind::Dut if !types.is_empty() && sim.is_none() => {
                if duts.len() == PROFILE_CHAIN_MAX {
                    return Err(UsageError::ChainTooLong {
                        position: kind_at + 1,
                    });
                }
                duts.push(input);
            }
            Kind::Sim if !duts.is_empty() && sim.is_none() => sim = Some(input),
            _ => {
                return Err(UsageError::OutOfOrder {
                    position: kind_at + 1,
                    kind,
                });
            }
        }
        index += 4;
    }
    // A DUT profile is only taken after a type, so a vector without a DUT profile is the
    // only way left to have no type.
    let mut chain = duts.into_iter();
    let Some(leaf) = chain.next() else {
        return Err(UsageError::NoDut);
    };
    Ok(Inputs {
        types,
        units,
        leaf,
        extended: chain.collect(),
        sim,
    })
}

/// The argument at `index` as Unicode text.
fn text(arg: &OsString, index: usize) -> Result<&str, UsageError> {
    arg.to_str().ok_or(UsageError::NotUnicode {
        position: index + 1,
    })
}

/// The argument at `index` as Unicode text, or the place that is missing.
fn required_text(args: &[OsString], index: usize, place: Place) -> Result<&str, UsageError> {
    match args.get(index) {
        Some(arg) => text(arg, index),
        None => Err(UsageError::Missing {
            position: index + 1,
            place,
        }),
    }
}
