//! The project file (`hbstudio.toml`): the pins of pack versions and type majors, and the
//! reading of versions and version requirements (design 2, design 4 "버전").

use hbs_schema::{Decoded, Spanned, Tree, TypeName};

use crate::read;

/// A pack version `major.minor.patch`. The order is the order of the three numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

/// A version requirement: `=x.y.z` (exactly that version) or `^x[.y[.z]]` (the caret rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionReq {
    Exact(Version),
    Caret {
        major: u64,
        minor: Option<u64>,
        patch: Option<u64>,
    },
}

impl Version {
    /// Reads `x.y.z`: three decimal numbers without sign and without a leading zero (`0`
    /// itself is one), each fitting `u64`, joined by single dots, nothing before or after.
    /// Every other text is `None`: a pre-release or build tag, a `v`, white space, fewer or
    /// more parts.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.');
        let version = Version {
            major: plain_number(parts.next()?)?,
            minor: plain_number(parts.next()?)?,
            patch: plain_number(parts.next()?)?,
        };
        parts.next().is_none().then_some(version)
    }
}

impl VersionReq {
    /// Reads `=x.y.z` (the version as [`Version::parse`] reads it) and `^x`, `^x.y`, `^x.y.z`
    /// (numbers as there). Every other text is `None`: a bare version (its meaning would be a
    /// guess between "exactly" and "compatible"), `~`, `*`, `>=`, white space, two
    /// requirements.
    pub fn parse(text: &str) -> Option<VersionReq> {
        if let Some(exact) = text.strip_prefix('=') {
            return Version::parse(exact).map(VersionReq::Exact);
        }
        let numbers = text
            .strip_prefix('^')?
            .split('.')
            .map(plain_number)
            .collect::<Option<Vec<u64>>>()?;
        match numbers[..] {
            [major] => Some(VersionReq::Caret {
                major,
                minor: None,
                patch: None,
            }),
            [major, minor] => Some(VersionReq::Caret {
                major,
                minor: Some(minor),
                patch: None,
            }),
            [major, minor, patch] => Some(VersionReq::Caret {
                major,
                minor: Some(minor),
                patch: Some(patch),
            }),
            _ => None,
        }
    }

    /// Whether `version` meets the requirement. `Exact` is equality. `Caret` is the caret
    /// rule: the version is at least `major.minor.patch` (a part not written is 0) and keeps
    /// the leftmost part that is not 0 among those written: `^1.2` takes `1.2.0` up to below
    /// `2.0.0`, `^0.2` takes `0.2.x`, `^0.0.3` takes only `0.0.3`, `^0.0` takes `0.0.x`, `^0`
    /// takes `0.x.y`.
    pub fn matches(&self, version: &Version) -> bool {
        match *self {
            VersionReq::Exact(exact) => *version == exact,
            VersionReq::Caret {
                major,
                minor,
                patch,
            } => {
                let lower = Version {
                    major,
                    minor: minor.unwrap_or(0),
                    patch: patch.unwrap_or(0),
                };
                if *version < lower {
                    return false;
                }
                match (major, minor, patch) {
                    (0, None, _) => version.major == 0,
                    (0, Some(0), None) => version.major == 0 && version.minor == 0,
                    (0, Some(0), Some(patch)) => {
                        *version
                            == Version {
                                major: 0,
                                minor: 0,
                                patch,
                            }
                    }
                    (0, Some(minor), _) => version.major == 0 && version.minor == minor,
                    (major, _, _) => version.major == major,
                }
            }
        }
    }
}

/// A decimal number without sign and without a leading zero, fitting `u64`.
fn plain_number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits || leading_zero {
        return None;
    }
    text.parse().ok()
}

/// One project file: the pins. It pins; it does not enable anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// `[pack]`, in file order.
    pub packs: Vec<PackPin>,
    /// `[type]`, in file order.
    pub types: Vec<TypePin>,
}

/// `<pack id> = "<version requirement>"` of `[pack]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPin {
    pub id: TypeName,
    pub version: Spanned<VersionReq>,
}

/// `<type name> = <major>` of `[type]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypePin {
    pub name: TypeName,
    pub major: u32,
}

/// Decodes the tree of `hbstudio.toml`.
///
/// Stage stub: one finding `not-in-this-stage` on the root table, no value. The wave package
/// of `hbs_bench` gives the body (`hbs_bench.md`).
pub fn decode_project(tree: &Tree) -> Decoded<Project> {
    read::not_in_this_stage(tree.root.range, "hbstudio.toml")
}
