//! The argument vector (`hbs_sim.md` section 18): groups of four, `--input`, a kind, a digest
//! and a path. The types come first (one or more), then exactly one DUT profile, then at most
//! one simulation model. Anything else is a usage error.
//!
//! Contract 29e widens the DUT profile to its chain, one group per file, leaf first (section
//! 18.1); S2-N15 takes it. Until then a second DUT profile stays a usage error, the answer a
//! stage-1 test pins (plan W-2 (a)).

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
    pub dut: Input,
    pub sim: Option<Input>,
}

/// The kind word of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Type,
    Dut,
    Sim,
}

impl Kind {
    fn parse(text: &str) -> Option<Kind> {
        match text {
            "type" => Some(Kind::Type),
            "dut" => Some(Kind::Dut),
            "sim" => Some(Kind::Sim),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Type => "type",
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
    /// The kind is not `type`, `dut` or `sim`.
    KindUnknown { position: usize },
    /// The digest is not `sha256:` and 64 lowercase hex digits.
    DigestForm { position: usize },
    /// A group of this kind is not allowed here: a type after the DUT profile, a DUT profile
    /// before any type or a second one, a model before the DUT profile or a second one.
    OutOfOrder { position: usize, kind: Kind },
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

/// Reads the argument vector (`hbs_sim.md` section 18). The first problem, from the front, is
/// the answer.
pub fn parse(args: &[OsString]) -> Result<Inputs, UsageError> {
    if args.is_empty() {
        return Err(UsageError::Empty);
    }
    let mut types = Vec::new();
    let mut dut = None;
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
            Kind::Type if dut.is_none() => types.push(input),
            Kind::Dut if !types.is_empty() && dut.is_none() => dut = Some(input),
            Kind::Sim if dut.is_some() && sim.is_none() => sim = Some(input),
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
    let Some(dut) = dut else {
        return Err(UsageError::NoDut);
    };
    Ok(Inputs { types, dut, sim })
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
