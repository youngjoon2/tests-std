//! The files of a DUT profile that `extends` others: the leaf and its ancestors, read as
//! exact bytes (design 14, contract 23).

use std::path::{Path, PathBuf};

use hbs_schema::{Digest, Name, TreeKind};
use hbs_text::ByteRange;

use crate::codec::{TomlError, parse_toml};
use crate::excerpt::{Excerpt, excerpt};
use crate::input::{InputError, InputFile, profile_beside, profile_name_of};
use crate::{InputClass, read_input_limited};

/// The most files a chain holds: the leaf and seven ancestors (S2-C plan OD-15 (a)).
pub const PROFILE_CHAIN_MAX: usize = 8;

/// The files of one profile chain, the leaf (the file the user gave) first and each next one
/// the profile the one before it extends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileChain {
    pub files: Vec<InputFile>,
}

/// Why a chain could not be read. An error about the content of a file of the chain names
/// that file and carries the excerpt at the place it is about (`hbs_files.md` 16.1): the
/// caller does not hold the bytes of the ancestors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainError {
    /// A file of the chain could not be read, is over its input limit ([`InputError::Limit`],
    /// package FU-LIM), or its digest is not the expected one.
    Input(InputError),
    /// A file of the chain is UTF-8 and not TOML, so its `extends` cannot be read. `error` is
    /// [`TomlError::Syntax`] with its own excerpt; a file that is not UTF-8 is
    /// [`ChainError::NotText`].
    Toml { path: PathBuf, error: TomlError },
    /// The bytes of a file of the chain are not UTF-8 from byte `valid_up_to` on (the value of
    /// [`TomlError::InvalidUtf8`]); `excerpt` is the excerpt at that byte.
    NotText {
        path: PathBuf,
        valid_up_to: usize,
        excerpt: Option<Box<Excerpt>>,
    },
    /// A name came twice: `names` are the names of the chain in order, the repeated one last.
    /// `path` is the file whose root `extends`, at `range`, names it again.
    Cycle {
        names: Vec<String>,
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// The chain holds [`PROFILE_CHAIN_MAX`] (`limit`) files and the last of them, at `path`,
    /// names one more with its root `extends` at `range`.
    TooDeep {
        limit: usize,
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// A root `extends` that is not a string holding a name, at `range` of the file at `path`.
    ExtendsForm {
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// `expected` gave another number of digests than the chain has files.
    LengthMismatch { expected: usize, read: usize },
}

/// Reads the chain that starts at the profile file `leaf`: the leaf, then for each file whose
/// root holds `extends = "<name>"` the file `<name>.dut.toml` beside it ([`profile_beside`]),
/// until a file without `extends`. Each file is read as exact bytes ([`read_input`]) and
/// parsed only to read its root `extends`; [`decode_profile_chain`](crate::decode_profile_chain)
/// decodes the already read layers and resolves them. The names of the chain are the leaf's
/// name by its file name ([`profile_name_of`]) and then each name an `extends` gave. A name
/// already in the chain is [`ChainError::Cycle`] before the length is looked at
/// ([`ChainError::TooDeep`]). `expected`, when not empty, gives the digest of each file, leaf
/// first (HB-20): a file whose digest differs is [`InputError::DigestMismatch`], and a number
/// of digests other than the number of files read is [`ChainError::LengthMismatch`].
///
/// A leaf whose file name gives no profile name is [`InputError::PathForm`], before anything is
/// read. Each file is read under the `DutLayer` limits ([`read_input_limited`]): a file over them
/// is [`InputError::Limit`] with the value (package FU-LIM).
pub fn read_profile_chain(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError> {
    let mut names = vec![profile_name_of(leaf).map_err(ChainError::Input)?];
    let mut files: Vec<InputFile> = Vec::new();
    let mut path = leaf.to_path_buf();
    loop {
        let file = read_input_limited(
            &path,
            expected.get(files.len()),
            InputClass::DutLayer.limits(),
        )
        .map_err(ChainError::Input)?;
        let next = extends_of(&file)?;
        let Some((name, range)) = next else {
            files.push(file);
            break;
        };
        let excerpt = boxed(excerpt(&file.bytes, range));
        if names.iter().any(|known| known == name.as_str()) {
            names.push(name.as_str().to_owned());
            return Err(ChainError::Cycle {
                names,
                path: file.path,
                range,
                excerpt,
            });
        }
        files.push(file);
        if files.len() == PROFILE_CHAIN_MAX {
            return Err(ChainError::TooDeep {
                limit: PROFILE_CHAIN_MAX,
                path,
                range,
                excerpt,
            });
        }
        path = profile_beside(&path, &name);
        names.push(name.as_str().to_owned());
    }
    if !expected.is_empty() && expected.len() != files.len() {
        return Err(ChainError::LengthMismatch {
            expected: expected.len(),
            read: files.len(),
        });
    }
    Ok(ProfileChain { files })
}

/// [`read_profile_chain`]: `lang` changes nothing since package FU-LIM, which made an exceeded
/// limit a value ([`InputError::Limit`]) that the host says in its language. Kept only for its
/// caller in the assembly (`crates/hbstudio`, the files of another package at the time); it goes
/// when that caller reads with [`read_profile_chain`].
pub fn read_profile_chain_in(
    leaf: &Path,
    expected: &[Digest],
    _lang: hbs_schema::language::Language,
) -> Result<ProfileChain, ChainError> {
    read_profile_chain(leaf, expected)
}

/// The name the root `extends` of `file` gives, with the range of its value; `None` when the
/// root has no `extends`.
fn extends_of(file: &InputFile) -> Result<Option<(Name, ByteRange)>, ChainError> {
    let tree = tree_of(file)?;
    let Some(entry) = tree
        .root
        .entries
        .iter()
        .find(|entry| entry.key == "extends")
    else {
        return Ok(None);
    };
    let range = entry.value.range;
    let name = match &entry.value.kind {
        TreeKind::Text(text) => Name::new(text),
        _ => None,
    };
    match name {
        Some(name) => Ok(Some((name, range))),
        None => Err(ChainError::ExtendsForm {
            path: file.path.clone(),
            range,
            excerpt: boxed(excerpt(&file.bytes, range)),
        }),
    }
}

pub(crate) fn tree_of(file: &InputFile) -> Result<hbs_schema::Tree, ChainError> {
    match parse_toml(&file.bytes) {
        Ok(tree) => Ok(tree),
        Err(TomlError::InvalidUtf8 { valid_up_to }) => Err(ChainError::NotText {
            path: file.path.clone(),
            valid_up_to,
            excerpt: boxed(excerpt(
                &file.bytes,
                ByteRange {
                    start: valid_up_to,
                    end: valid_up_to,
                },
            )),
        }),
        Err(error) => Err(ChainError::Toml {
            path: file.path.clone(),
            error,
        }),
    }
}

fn boxed(excerpt: Option<Excerpt>) -> Option<Box<Excerpt>> {
    excerpt.map(Box::new)
}

impl ChainError {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, |path| path.display().to_string())
    }

    /// Formats structured file locations before composing the diagnostic.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: impl Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::Input(e) => e.message_with_paths(lang, show),
            Self::Toml { path, error } => {
                format!("{} · {}", show(path), error.message_in(lang))
            }
            Self::NotText {
                path, valid_up_to, ..
            } => format!(
                "{} · {}",
                show(path),
                TomlError::InvalidUtf8 {
                    valid_up_to: *valid_up_to
                }
                .message_in(lang)
            ),
            Self::Cycle { path, names, .. } => hbs_schema::human_format!(
                lang,
                "{} · profile inheritance cycle: {}",
                "{} · 프로필 상속 순환: {}",
                show(path),
                names.join(" → ")
            ),
            Self::TooDeep { path, limit, .. } => hbs_schema::human_format!(
                lang,
                "{} · profile chain exceeds {limit} layers",
                "{} · 프로필 사슬 길이 한도 {limit} 초과",
                show(path)
            ),
            Self::ExtendsForm { path, .. } => hbs_schema::human_format!(
                lang,
                "{} · extends requires a profile name",
                "{} · extends에 프로필 이름 필요",
                show(path)
            ),
            Self::LengthMismatch { expected, read } => hbs_schema::human_format!(
                lang,
                "Profile chain length: expected {expected}, read {read}",
                "프로필 사슬 길이: 기대 {expected}, 읽은 값 {read}"
            ),
        }
    }
}
