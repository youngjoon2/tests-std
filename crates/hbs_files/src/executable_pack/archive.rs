//! A pack archive (ADR 0060, `hbs_files.md` 「팩 zip 설치」): one zip file whose SHA-256 the
//! person states. The order is fixed, and nothing is written before step 5:
//!
//! 1. The archive's bytes are read whole through one pinned handle that denies writers and
//!    links (at most [`ARCHIVE_BYTES_MAX`]), and their digest is compared with the stated one.
//! 2. The zip is read strictly: one end record, no ZIP64, one disk, records that follow each
//!    other from byte 0 to the central directory without a gap or an overlap, local and central
//!    headers that agree, stored and DEFLATE entries only, no encryption, names that are
//!    relative installable paths (the folder install's name rule), no link and no special entry.
//! 3. `pack.toml`, at the archive's root or in its one top folder, is decoded: every file of the
//!    archive must be a file it lists, every file it lists must be in the archive, and every
//!    folder entry must be a folder of a listed file.
//! 4. Each entry's declared size is bounded ([`ENTRY_BYTES_MAX`], [`INSTALL_BYTES_MAX`] in all)
//!    before its data is touched, and its data must give exactly that many bytes and its CRC-32.
//!    The decoder writes into a buffer of the declared size, so a stream that would give more
//!    stops there and is refused.
//! 5. The files are written into a new staging folder ([`Staged`]); the caller checks it as a
//!    folder install (`Files::for_install`), publishes from it, and discards it. Each folder and
//!    file is held from the moment it is made until the discard (no other process may write,
//!    rename or delete it), each file is read back through its held handle and must have the
//!    checked bytes, and a held folder that became a link fails the stage. A failed write removes
//!    what it made before it answers. Removing goes by each made thing's identity, through a
//!    handle that does not follow a link, so nothing that is not the staging's own is removed.
//!    Staging folders that ended processes left behind are removed first ([`sweep`]); one that is
//!    held (in use) or cannot be removed stays and does not take the new folder's name.
//!
//! The words of a refusal name an entry with [`shown_name`]: control and invisible format
//! characters escaped, at most [`NAME_SHOWN_MAX`] bytes, with the name's length when cut.
//!
//! The DEFLATE decoder is `miniz_oxide`'s `inflate::core`, without that crate's default
//! features: neither its compressor nor its allocating helpers are asked for. This module is the
//! only user of it (`tools/policy/layers.json`, rule `inflate-in-files`).
use super::install::{INSTALL_BYTES_MAX, INSTALL_MEMBERS_MAX, component, validate_manifest};
use crate::{InputClass, PACK_PAYLOAD_LIMITS, check_input_limits, parse_toml};
use hbs_schema::{
    Digest,
    language::{Language, LocalizedText, StatusWord},
};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(windows)]
mod held;
#[cfg(windows)]
use super::install::windows::Identity;
#[cfg(not(windows))]
type Identity = ();

/// The largest archive read: the largest install and room for the records around it.
pub const ARCHIVE_BYTES_MAX: u64 = INSTALL_BYTES_MAX + 16 * 1024 * 1024;
/// The most entries an archive may hold: the listed files and as many folder entries.
pub const ARCHIVE_ENTRIES_MAX: usize = 2 * INSTALL_MEMBERS_MAX;
/// The largest declared size of one file: the largest limit of a listed pack file.
pub const ENTRY_BYTES_MAX: u64 = PACK_PAYLOAD_LIMITS.bytes;

const END: u32 = 0x0605_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const LOCAL: u32 = 0x0403_4b50;
const DESCRIPTOR: u32 = 0x0807_4b50;
const ZIP64_LOCATOR: u32 = 0x0706_4b50;
const END_LEN: usize = 22;
const CENTRAL_LEN: usize = 46;
const LOCAL_LEN: usize = 30;
/// Bit 0 (encrypted), bit 6 (strong encryption), bit 13 (encrypted central directory).
const ENCRYPTED: u16 = 0x0001 | 0x0040 | 0x2000;
/// Bits 1 and 2 (DEFLATE options), bit 3 (sizes in a data descriptor), bit 11 (UTF-8 name).
const ALLOWED_FLAGS: u16 = 0x0002 | 0x0004 | 0x0008 | 0x0800;
const STORED: u16 = 0;
const DEFLATE: u16 = 8;
const MANIFEST: &str = "pack.toml";
/// The name of a staging folder before `<process>-<n>`.
const STAGING_PREFIX: &str = ".hbs-archive-";
/// How many names a new staging folder tries past leftovers that could not be removed.
const STAGING_NAMES: usize = 64;
static NEXT: AtomicU64 = AtomicU64::new(1);
/// The most bytes of a name the words of a refusal show ([`shown_name`]).
pub const NAME_SHOWN_MAX: usize = 1024;

/// Whether `path` names an archive: a `.zip` (any letter case) that is not a folder.
pub fn is_archive(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
        && !path.is_dir()
}

/// Why the zip itself is refused. Each names the entry it is about, as the archive spells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No end record of a central directory at the end of the bytes.
    NotZip,
    /// Two end records both fit the end of the bytes.
    AmbiguousEnd,
    Zip64,
    MultiDisk,
    /// The records do not follow each other from byte 0 to the end record (a gap, an overlap,
    /// bytes before the first record or a central directory that does not end at the end record).
    Layout {
        at: u64,
    },
    /// The bytes end inside a record.
    Truncated {
        at: u64,
    },
    TooManyEntries {
        count: usize,
        limit: usize,
    },
    Encrypted {
        name: String,
    },
    Method {
        name: String,
        method: u16,
    },
    Flags {
        name: String,
        flags: u16,
    },
    /// A name that is neither ASCII nor marked as UTF-8, or marked and not UTF-8: its bytes.
    NameEncoding {
        raw: Vec<u8>,
    },
    /// Absolute, a drive, `..`, `.`, a backslash, an empty name or one Windows refuses.
    Path {
        name: String,
    },
    Duplicate {
        name: String,
    },
    /// A path that is a file and a folder of another entry.
    FileFolder {
        name: String,
    },
    Link {
        name: String,
    },
    /// Neither a regular file nor a folder.
    Special {
        name: String,
    },
    /// A folder entry that holds data.
    Folder {
        name: String,
    },
    HeaderMismatch {
        name: String,
    },
    EntryTooLarge {
        name: String,
        size: u64,
        limit: u64,
    },
    TotalTooLarge {
        size: u64,
        limit: u64,
    },
    /// The data gives more bytes than the entry declares (the decoder stopped at the declared size).
    Larger {
        name: String,
        declared: u64,
    },
    Smaller {
        name: String,
        declared: u64,
        actual: u64,
    },
    Corrupt {
        name: String,
    },
    Crc {
        name: String,
    },
    NoManifest,
    Manifest {
        detail: LocalizedText,
    },
    Unlisted {
        name: String,
    },
    Missing {
        name: String,
    },
}

/// A failed stage of an archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveError {
    /// The archive could not be read: why, in both languages (the system's words after the raw
    /// marker).
    Read {
        path: PathBuf,
        detail: LocalizedText,
    },
    TooLarge {
        size: u64,
        limit: u64,
    },
    DigestMismatch {
        expected: Digest,
        actual: Digest,
    },
    Refused(Refusal),
    /// Writing the staging folder failed; `cleanup` is the first thing it made that could not be
    /// removed, and why.
    Staging {
        path: PathBuf,
        detail: LocalizedText,
        cleanup: Option<Box<(PathBuf, LocalizedText)>>,
    },
    /// The staging folder could not all be removed.
    Cleanup {
        path: PathBuf,
        detail: LocalizedText,
    },
}

impl Refusal {
    pub fn message_in(&self, lang: Language) -> String {
        use hbs_schema::human_format as f;
        let shown = |name: &str| shown_name(name.as_bytes(), lang);
        match self {
            Self::NotZip => f!(
                lang,
                "not a zip archive (no end of a central directory)",
                "zip 아카이브가 아님(중앙 디렉터리의 끝 없음)"
            ),
            Self::AmbiguousEnd => f!(
                lang,
                "two ends of a central directory",
                "중앙 디렉터리의 끝이 둘"
            ),
            Self::Zip64 => f!(lang, "a ZIP64 archive", "ZIP64 아카이브"),
            Self::MultiDisk => f!(
                lang,
                "an archive of several disks",
                "여러 권으로 된 아카이브"
            ),
            Self::Layout { at } => f!(
                lang,
                "the records do not follow each other without a gap or an overlap (byte {at})",
                "레코드가 빈틈이나 겹침 없이 이어지지 않음(바이트 {at})"
            ),
            Self::Truncated { at } => f!(
                lang,
                "the archive ends inside a record (byte {at})",
                "레코드 가운데서 아카이브가 끝남(바이트 {at})"
            ),
            Self::TooManyEntries { count, limit } => f!(
                lang,
                "{count} entries, limit {limit}",
                "항목 {count}개, 한도 {limit}개"
            ),
            Self::Encrypted { name } => f!(
                lang,
                "encrypted entry: {}",
                "암호 걸린 항목: {}",
                shown(name)
            ),
            Self::Method { name, method } => f!(
                lang,
                "compression method {method} (only stored and deflate): {}",
                "압축 방식 {method}(stored와 deflate만): {}",
                shown(name)
            ),
            Self::Flags { name, flags } => f!(
                lang,
                "entry flags {flags:#06x}: {}",
                "항목 플래그 {flags:#06x}: {}",
                shown(name)
            ),
            Self::NameEncoding { raw } => f!(
                lang,
                "a name neither ASCII nor UTF-8 as marked: {}",
                "ASCII도 표시한 UTF-8도 아닌 이름: {}",
                shown_name(raw, lang)
            ),
            Self::Path { name } => f!(
                lang,
                "a path that cannot be installed (absolute, a drive, `..`, `.` or a name Windows refuses): {}",
                "설치할 수 없는 경로(절대 경로, 드라이브, `..`, `.`나 Windows가 거부하는 이름): {}",
                shown(name)
            ),
            Self::Duplicate { name } => f!(
                lang,
                "two entries of one name (letter case aside): {}",
                "이름이 같은 항목 둘(대소문자 무시): {}",
                shown(name)
            ),
            Self::FileFolder { name } => f!(
                lang,
                "a path that is a file and a folder: {}",
                "파일이면서 폴더인 경로: {}",
                shown(name)
            ),
            Self::Link { name } => f!(lang, "a link entry: {}", "링크 항목: {}", shown(name)),
            Self::Special { name } => f!(
                lang,
                "neither a file nor a folder: {}",
                "파일도 폴더도 아님: {}",
                shown(name)
            ),
            Self::Folder { name } => f!(
                lang,
                "a folder entry with data: {}",
                "데이터가 있는 폴더 항목: {}",
                shown(name)
            ),
            Self::HeaderMismatch { name } => f!(
                lang,
                "the local and the central record differ: {}",
                "로컬 레코드와 중앙 레코드가 다름: {}",
                shown(name)
            ),
            Self::EntryTooLarge { name, size, limit } => f!(
                lang,
                "declared size {size} bytes, limit {limit} bytes: {}",
                "선언 크기 {size}바이트, 한도 {limit}바이트: {}",
                shown(name)
            ),
            Self::TotalTooLarge { size, limit } => f!(
                lang,
                "declared sizes {size} bytes in all, limit {limit} bytes",
                "선언 크기 합계 {size}바이트, 한도 {limit}바이트"
            ),
            Self::Larger { name, declared } => f!(
                lang,
                "the data gives more than the declared size {}: {}",
                "데이터가 선언 크기 {}보다 많음: {}",
                bytes(lang, *declared),
                shown(name)
            ),
            Self::Smaller {
                name,
                declared,
                actual,
            } => f!(
                lang,
                "declared size {}, actual {}: {}",
                "선언 크기 {}, 실제 {}: {}",
                bytes(lang, *declared),
                bytes(lang, *actual),
                shown(name)
            ),
            Self::Corrupt { name } => f!(
                lang,
                "the compressed data cannot be read: {}",
                "압축 데이터를 읽을 수 없음: {}",
                shown(name)
            ),
            Self::Crc { name } => f!(lang, "CRC-32 differs: {}", "CRC-32가 다름: {}", shown(name)),
            Self::NoManifest => f!(
                lang,
                "no pack.toml at the archive's root or in its one top folder",
                "아카이브의 뿌리나 그 하나의 맨 위 폴더에 pack.toml 없음"
            ),
            Self::Manifest { detail } => {
                f!(lang, "pack.toml: {}", "pack.toml: {}", detail.text(lang))
            }
            Self::Unlisted { name } => f!(
                lang,
                "not listed by the manifest: {}",
                "매니페스트가 나열하지 않음: {}",
                shown(name)
            ),
            Self::Missing { name } => f!(
                lang,
                "a listed file the archive does not hold: {}",
                "아카이브에 없는 나열 파일: {}",
                shown(name)
            ),
        }
    }
}

/// How a name of the archive (or a path of the staging) is said in the words of a refusal (F2 of
/// the PKX review, ADR 0060): a control character (Unicode Cc) or an invisible format character
/// (the direction marks, embeddings, overrides and isolates, the zero-width characters, the line
/// and paragraph separators, the byte order mark) as `⟨U+001B⟩` with its code, a byte that is not
/// UTF-8 as `⟨0xFF⟩`, and the opening bracket `⟨` itself as `⟨U+27E8⟩`; every other character as
/// it is, `\` included. So no such byte reaches a terminal or a screen as it is, and none is lost:
/// each `⟨` of the words opens one of these forms. At most [`NAME_SHOWN_MAX`] bytes are shown; a
/// longer one ends with `…` and the name's length in bytes.
pub fn shown_name(raw: &[u8], lang: Language) -> String {
    let mut out = String::new();
    let mut piece = String::new();
    let mut cut = false;
    'chunks: for chunk in raw.utf8_chunks() {
        let chars = chunk.valid().chars().map(Ok);
        let bytes = chunk.invalid().iter().map(|b| Err(*b));
        for unit in chars.chain(bytes) {
            piece.clear();
            match unit {
                Ok(c) if c == '⟨' || invisible(c) => {
                    piece.push_str(&format!("⟨U+{:04X}⟩", u32::from(c)));
                }
                Ok(c) => piece.push(c),
                Err(b) => piece.push_str(&format!("⟨0x{b:02X}⟩")),
            }
            if out.len() + piece.len() > NAME_SHOWN_MAX {
                cut = true;
                break 'chunks;
            }
            out.push_str(&piece);
        }
    }
    if cut {
        out.push_str(&hbs_schema::human_format!(
            lang,
            "… (cut: the name has {} bytes)",
            "…(잘림: 이름은 {}바이트)",
            raw.len()
        ));
    }
    out
}

/// A size in bytes in `lang` (`ux.md` 13.2): `1 byte`, `2 bytes` / `2바이트`.
fn bytes(lang: Language, n: u64) -> String {
    match (lang, n) {
        (Language::English, 1) => "1 byte".to_owned(),
        (Language::English, n) => format!("{n} bytes"),
        (Language::Korean, n) => format!("{n}바이트"),
    }
}

/// A path of the staging in the words of a refusal, as [`shown_name`] says a name.
fn shown_path(path: &Path, lang: Language) -> String {
    shown_name(path.as_os_str().as_encoded_bytes(), lang)
}
/// A control character, or a format character that shows nothing or turns the text around it.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
        )
}
impl ArchiveError {
    pub fn message_in(&self, lang: Language) -> String {
        use hbs_schema::human_format as f;
        match self {
            Self::Read { path, detail } => f!(
                lang,
                "pack archive {}: {}",
                "팩 아카이브 {}: {}",
                path.display(),
                detail.text(lang)
            ),
            Self::TooLarge { size, limit } => f!(
                lang,
                "pack archive: size {size} bytes, limit {limit} bytes",
                "팩 아카이브: 크기 {size}바이트, 한도 {limit}바이트"
            ),
            Self::DigestMismatch { expected, actual } => f!(
                lang,
                "{}: expected {}, actual {}",
                "{}: 기대 {}, 실제 {}",
                StatusWord::DigestMismatch.text(lang),
                expected.as_str(),
                actual.as_str()
            ),
            Self::Refused(refusal) => f!(
                lang,
                "pack archive refused: {}",
                "팩 아카이브 거부: {}",
                refusal.message_in(lang)
            ),
            Self::Staging {
                path,
                detail,
                cleanup,
            } => {
                let first = f!(
                    lang,
                    "staging folder {}: {}",
                    "준비 폴더 {}: {}",
                    shown_path(path, lang),
                    detail.text(lang)
                );
                match cleanup {
                    None => first,
                    Some(left_over) => {
                        let (left, why) = &**left_over;
                        f!(
                            lang,
                            "{first} · could not remove what it made: {} · {}",
                            "{first} · 만든 것을 지우지 못함: {} · {}",
                            shown_path(left, lang),
                            why.text(lang)
                        )
                    }
                }
            }
            Self::Cleanup { path, detail } => f!(
                lang,
                "staging folder {}: could not remove what it made: {}",
                "준비 폴더 {}: 만든 것을 지우지 못함: {}",
                shown_path(path, lang),
                detail.text(lang)
            ),
        }
    }
}

/// The files of a checked archive, written in a staging folder that this value owns and holds:
/// each folder and file it made stays open, readable by others, against writing, renaming and
/// deleting, until the value is discarded. Call [`Staged::discard`] when done: it closes them and
/// removes exactly what was made (by identity, never through a link) and says when it cannot.
/// Dropping a value that was not discarded removes the same, without an answer (for an early
/// return of the caller); the engine discards every staged value it makes.
#[derive(Debug)]
pub struct Staged {
    folder: PathBuf,
    /// Each folder and file made, the staging folder first, in the order made.
    made: Vec<Made>,
    done: bool,
}

/// A folder or file the staging made: where, what it is on its volume, and its held handle.
#[derive(Debug)]
struct Made {
    path: PathBuf,
    folder: bool,
    identity: Identity,
    held: Option<fs::File>,
}

impl Staged {
    pub fn folder(&self) -> &Path {
        &self.folder
    }
    pub fn discard(mut self) -> Result<(), ArchiveError> {
        self.done = true;
        self.remove()
            .map_err(|(path, detail)| ArchiveError::Cleanup { path, detail })
    }
    /// Closes every held handle, then removes what was made, the last made first. A thing that
    /// cannot be removed is passed over (its folder then cannot be either); the first is said.
    fn remove(&mut self) -> Result<(), (PathBuf, LocalizedText)> {
        for made in &mut self.made {
            made.held = None;
        }
        let mut first = None;
        for made in self.made.drain(..).rev() {
            if let Err(detail) = unmake(&made) {
                first.get_or_insert((made.path, detail));
            }
        }
        first.map_or(Ok(()), Err)
    }
}

#[cfg(windows)]
fn unmake(made: &Made) -> Result<(), LocalizedText> {
    held::remove(&made.path, &made.identity)
}
#[cfg(not(windows))]
fn unmake(_: &Made) -> Result<(), LocalizedText> {
    Err(hbs_schema::human_text!(
        "removing a pack archive's staging needs Windows handles",
        "팩 아카이브의 준비를 지우려면 Windows의 핸들이 필요하다"
    ))
}

impl Drop for Staged {
    fn drop(&mut self) {
        if !self.done {
            // The caller returned before `discard`, which is the call that answers.
            let _unanswered = self.remove();
        }
    }
}
/// The SHA-256 of the archive at `path` (the value `hbs pack digest` prints for an archive),
/// read as [`stage`] reads it.
pub fn archive_digest(path: &Path) -> Result<Digest, ArchiveError> {
    read_archive(path).map(|bytes| crate::digest(&bytes))
}

/// Reads the archive at `path`, checks its digest against `expected`, checks the zip and the
/// pack it holds (steps 1 to 4 of the module) and writes the pack's files into a new folder
/// `.hbs-archive-<process>-<n>` in `parent` (step 5).
pub fn stage(archive: &Path, expected: &Digest, parent: &Path) -> Result<Staged, ArchiveError> {
    let bytes = read_archive(archive)?;
    let actual = crate::digest(&bytes);
    if &actual != expected {
        return Err(ArchiveError::DigestMismatch {
            expected: expected.clone(),
            actual,
        });
    }
    let members = read_pack(&bytes).map_err(ArchiveError::Refused)?;
    write_staging(&members, parent)
}

fn read_archive(path: &Path) -> Result<Vec<u8>, ArchiveError> {
    let read = |detail: LocalizedText| ArchiveError::Read {
        path: path.to_path_buf(),
        detail,
    };
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(read(hbs_schema::human_text!(
            "the archive path must be absolute and contain no relative components",
            "아카이브 경로는 절대 경로여야 하고 상대 성분이 없어야 한다"
        )));
    }
    let file = super::pin(path, false).map_err(read)?;
    let size = file.metadata().map_err(|e| read(super::os(e)))?.len();
    if size > ARCHIVE_BYTES_MAX {
        return Err(ArchiveError::TooLarge {
            size,
            limit: ARCHIVE_BYTES_MAX,
        });
    }
    let mut bytes = Vec::new();
    (&file)
        .take(ARCHIVE_BYTES_MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| read(super::os(e)))?;
    if bytes.len() as u64 > ARCHIVE_BYTES_MAX {
        return Err(ArchiveError::TooLarge {
            size: bytes.len() as u64,
            limit: ARCHIVE_BYTES_MAX,
        });
    }
    Ok(bytes)
}

/// One entry of the central directory, with its data once the local record is read.
struct Entry<'a> {
    raw: &'a [u8],
    /// The name as the archive spells it, for the words of a refusal.
    spelled: String,
    /// The name with `/` between its parts, which every check reads.
    name: String,
    folder: bool,
    flags: u16,
    method: u16,
    crc: u32,
    compressed: u32,
    size: u32,
    offset: u32,
    data: &'a [u8],
}

/// A file of the checked pack: its path as the manifest lists it and its entry's data.
struct Member<'a> {
    name: String,
    spelled: String,
    method: u16,
    crc: u32,
    size: u64,
    data: &'a [u8],
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, Refusal> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or(Refusal::Truncated { at: at as u64 })
}
fn u32_at(b: &[u8], at: usize) -> Result<u32, Refusal> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(Refusal::Truncated { at: at as u64 })
}
fn slice(b: &[u8], at: usize, len: usize) -> Result<&[u8], Refusal> {
    at.checked_add(len)
        .and_then(|end| b.get(at..end))
        .ok_or(Refusal::Truncated { at: at as u64 })
}

/// The one end record whose comment ends the bytes.
fn end_record(b: &[u8]) -> Result<usize, Refusal> {
    let last = b.len().checked_sub(END_LEN).ok_or(Refusal::NotZip)?;
    let mut found = None;
    for at in (last.saturating_sub(0xFFFF)..=last).rev() {
        if u32_at(b, at)? == END && at + END_LEN + usize::from(u16_at(b, at + 20)?) == b.len() {
            if found.is_some() {
                return Err(Refusal::AmbiguousEnd);
            }
            found = Some(at);
        }
    }
    found.ok_or(Refusal::NotZip)
}

/// The extra fields of a record: well formed, and none of ZIP64 (header id 1).
fn extra(field: &[u8], at: usize) -> Result<(), Refusal> {
    let mut i = 0;
    while i < field.len() {
        let id = u16_at(field, i).map_err(|_| Refusal::Layout {
            at: (at + i) as u64,
        })?;
        let len = u16_at(field, i + 2).map_err(|_| Refusal::Layout {
            at: (at + i) as u64,
        })?;
        if id == 1 {
            return Err(Refusal::Zip64);
        }
        i += 4 + usize::from(len);
    }
    if i != field.len() {
        return Err(Refusal::Layout {
            at: (at + i) as u64,
        });
    }
    Ok(())
}

fn entry_name(raw: &[u8], flags: u16) -> Result<String, Refusal> {
    let refused = || Refusal::NameEncoding { raw: raw.to_vec() };
    if flags & 0x0800 == 0 && !raw.is_ascii() {
        return Err(refused());
    }
    String::from_utf8(raw.to_vec()).map_err(|_| refused())
}

/// A relative path of names that the folder install could install, `/` between them; a folder
/// entry ends with one `/`.
fn installable(name: &str) -> bool {
    let body = name.strip_suffix('/').unwrap_or(name);
    !body.is_empty()
        && !body.contains('\\')
        && body
            .split('/')
            .all(|part| part != "." && part != ".." && component(part))
}

fn central<'a>(b: &'a [u8], at: usize, end: usize) -> Result<Vec<Entry<'a>>, Refusal> {
    let here = u16_at(b, at + 8)?;
    let total = u16_at(b, at + 10)?;
    let size = u32_at(b, at + 12)?;
    let offset = u32_at(b, at + 16)?;
    if here == u16::MAX || total == u16::MAX || size == u32::MAX || offset == u32::MAX {
        return Err(Refusal::Zip64);
    }
    if at >= 20 && u32_at(b, at - 20)? == ZIP64_LOCATOR {
        return Err(Refusal::Zip64);
    }
    if u16_at(b, at + 4)? != 0 || u16_at(b, at + 6)? != 0 || here != total {
        return Err(Refusal::MultiDisk);
    }
    if usize::from(total) > ARCHIVE_ENTRIES_MAX {
        return Err(Refusal::TooManyEntries {
            count: usize::from(total),
            limit: ARCHIVE_ENTRIES_MAX,
        });
    }
    let offset = offset as usize;
    if offset.checked_add(size as usize) != Some(end) {
        return Err(Refusal::Layout { at: offset as u64 });
    }
    let mut entries = Vec::with_capacity(usize::from(total));
    let mut pos = offset;
    for _ in 0..total {
        if pos + CENTRAL_LEN > end || u32_at(b, pos)? != CENTRAL {
            return Err(Refusal::Layout { at: pos as u64 });
        }
        let made_by = u16_at(b, pos + 4)?;
        let flags = u16_at(b, pos + 8)?;
        let method = u16_at(b, pos + 10)?;
        let crc = u32_at(b, pos + 16)?;
        let compressed = u32_at(b, pos + 20)?;
        let size = u32_at(b, pos + 24)?;
        let name_len = usize::from(u16_at(b, pos + 28)?);
        let extra_len = usize::from(u16_at(b, pos + 30)?);
        let comment_len = usize::from(u16_at(b, pos + 32)?);
        let disk = u16_at(b, pos + 34)?;
        let external = u32_at(b, pos + 38)?;
        let local = u32_at(b, pos + 42)?;
        let raw = slice(b, pos + CENTRAL_LEN, name_len)?;
        extra(
            slice(b, pos + CENTRAL_LEN + name_len, extra_len)?,
            pos + CENTRAL_LEN + name_len,
        )?;
        pos += CENTRAL_LEN + name_len + extra_len + comment_len;
        if pos > end {
            return Err(Refusal::Layout { at: pos as u64 });
        }
        if compressed == u32::MAX || size == u32::MAX || local == u32::MAX {
            return Err(Refusal::Zip64);
        }
        if disk != 0 {
            return Err(Refusal::MultiDisk);
        }
        let spelled = entry_name(raw, flags)?;
        // Windows PowerShell 5.1's Compress-Archive writes `\` between the names of a path
        // (APPNOTE 4.4.17 asks for `/`). On Windows no name holds a `\`, so it is read as the
        // separator, before every check of the path.
        let name = spelled.replace('\\', "/");
        if flags & ENCRYPTED != 0 {
            return Err(Refusal::Encrypted { name: spelled });
        }
        if flags & !ALLOWED_FLAGS != 0 {
            return Err(Refusal::Flags {
                name: spelled,
                flags,
            });
        }
        if method != STORED && method != DEFLATE {
            return Err(Refusal::Method {
                name: spelled,
                method,
            });
        }
        if !installable(&name) {
            return Err(Refusal::Path { name: spelled });
        }
        let folder = name.ends_with('/');
        kind(&spelled, folder, made_by, external)?;
        if folder && (method != STORED || compressed != 0 || size != 0) {
            return Err(Refusal::Folder { name: spelled });
        }
        entries.push(Entry {
            raw,
            spelled,
            name,
            folder,
            flags,
            method,
            crc,
            compressed,
            size,
            offset: local,
            data: &[],
        });
    }
    if pos != end {
        return Err(Refusal::Layout { at: pos as u64 });
    }
    Ok(entries)
}

/// What the external attributes say an entry is: a Unix mode (the high half) or MS-DOS
/// attributes (the low byte; `0x10` folder, `0x400` reparse point). A link mode in the high half
/// is a link whatever system the entry says made it (F6 of the PKX review): the Unix tools write
/// it with their own system number too; the rest of the mode is read for Unix entries.
fn kind(name: &str, folder: bool, made_by: u16, external: u32) -> Result<(), Refusal> {
    let name = || name.to_owned();
    let mode = (external >> 16) & 0o170_000;
    if mode == 0o120_000 {
        return Err(Refusal::Link { name: name() });
    }
    if made_by >> 8 == 3 {
        match mode {
            0 => {}
            0o100_000 if !folder => {}
            0o040_000 if folder => {}
            _ => return Err(Refusal::Special { name: name() }),
        }
    }
    if external & 0x400 != 0 {
        return Err(Refusal::Link { name: name() });
    }
    if external & 0x10 != 0 && !folder {
        return Err(Refusal::Special { name: name() });
    }
    Ok(())
}

/// Reads each local record in the order of the bytes: each starts where the previous one (and
/// its data descriptor) ends, agrees with its central record, and the last ends where the
/// central directory starts.
fn locals<'a>(b: &'a [u8], entries: &mut [Entry<'a>], end: usize) -> Result<(), Refusal> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&i| entries[i].offset);
    let local_area = &b[..end];
    let mut expected = 0usize;
    for i in order {
        let at = entries[i].offset as usize;
        if at != expected || u32_at(local_area, at)? != LOCAL {
            return Err(Refusal::Layout { at: at as u64 });
        }
        let e = &entries[i];
        let mismatch = || Refusal::HeaderMismatch {
            name: e.spelled.clone(),
        };
        let flags = u16_at(local_area, at + 6)?;
        let method = u16_at(local_area, at + 8)?;
        let crc = u32_at(local_area, at + 14)?;
        let compressed = u32_at(local_area, at + 18)?;
        let size = u32_at(local_area, at + 22)?;
        let name_len = usize::from(u16_at(local_area, at + 26)?);
        let extra_len = usize::from(u16_at(local_area, at + 28)?);
        let described = e.flags & 0x0008 != 0;
        let agrees = |local: u32, central: u32| local == central || (described && local == 0);
        if flags != e.flags
            || method != e.method
            || !agrees(crc, e.crc)
            || !agrees(compressed, e.compressed)
            || !agrees(size, e.size)
            || slice(local_area, at + LOCAL_LEN, name_len)? != e.raw
        {
            return Err(mismatch());
        }
        let extra_at = at + LOCAL_LEN + name_len;
        extra(slice(local_area, extra_at, extra_len)?, extra_at)?;
        let start = extra_at + extra_len;
        let data = slice(local_area, start, e.compressed as usize)?;
        let mut next = start + e.compressed as usize;
        if described {
            let fields = |from: usize| -> Result<bool, Refusal> {
                Ok(u32_at(local_area, from)? == e.crc
                    && u32_at(local_area, from + 4)? == e.compressed
                    && u32_at(local_area, from + 8)? == e.size)
            };
            let signed = u32_at(local_area, next).is_ok_and(|v| v == DESCRIPTOR)
                && fields(next + 4).unwrap_or(false);
            if signed {
                next += 16;
            } else if fields(next).unwrap_or(false) {
                next += 12;
            } else {
                return Err(mismatch());
            }
        }
        entries[i].data = data;
        expected = next;
    }
    if expected != end {
        return Err(Refusal::Layout {
            at: expected as u64,
        });
    }
    Ok(())
}

/// Steps 2 to 4 of the module: the pack's files with their checked data.
fn read_pack(b: &[u8]) -> Result<Vec<Member<'_>>, Refusal> {
    let at = end_record(b)?;
    // The central directory ends at the end record, so the local records end where it starts.
    let mut entries = central(b, at, at)?;
    locals(b, &mut entries, u32_at(b, at + 16)? as usize)?;
    // Names once each, letter case aside; one spelling of each folder; no path both a file and
    // a folder.
    let mut seen = BTreeSet::new();
    let mut spelled = std::collections::BTreeMap::new();
    for e in &entries {
        let body = e.name.trim_end_matches('/');
        if !seen.insert(body.to_lowercase()) {
            return Err(Refusal::Duplicate {
                name: e.spelled.clone(),
            });
        }
        let folders = body
            .match_indices('/')
            .map(|(i, _)| &body[..i])
            .chain(e.folder.then_some(body));
        for folder in folders {
            if spelled
                .insert(folder.to_lowercase(), folder)
                .is_some_and(|before| before != folder)
            {
                return Err(Refusal::Duplicate {
                    name: e.spelled.clone(),
                });
            }
        }
    }
    let files: BTreeSet<String> = entries
        .iter()
        .filter(|e| !e.folder)
        .map(|e| e.name.to_lowercase())
        .collect();
    for e in &entries {
        let body = e.name.trim_end_matches('/').to_lowercase();
        let mut parents = body.match_indices('/').map(|(i, _)| &body[..i]);
        if (e.folder && files.contains(&body)) || parents.any(|p| files.contains(p)) {
            return Err(Refusal::FileFolder {
                name: e.spelled.clone(),
            });
        }
    }
    let count = entries.iter().filter(|e| !e.folder).count();
    if count > INSTALL_MEMBERS_MAX {
        return Err(Refusal::TooManyEntries {
            count,
            limit: INSTALL_MEMBERS_MAX,
        });
    }
    // Declared sizes, before any data is read.
    let mut total = 0u64;
    for e in entries.iter().filter(|e| !e.folder) {
        let size = u64::from(e.size);
        if size > ENTRY_BYTES_MAX {
            return Err(Refusal::EntryTooLarge {
                name: e.spelled.clone(),
                size,
                limit: ENTRY_BYTES_MAX,
            });
        }
        total += size;
    }
    if total > INSTALL_BYTES_MAX {
        return Err(Refusal::TotalTooLarge {
            size: total,
            limit: INSTALL_BYTES_MAX,
        });
    }
    let prefix = top(&entries)?;
    let mut members = Vec::new();
    let mut folders = Vec::new();
    for e in &entries {
        let Some(name) = e.name.strip_prefix(prefix.as_str()) else {
            return Err(Refusal::NoManifest);
        };
        if name.is_empty() {
            continue;
        }
        if e.folder {
            folders.push((name.to_owned(), e.spelled.clone()));
        } else {
            members.push(Member {
                name: name.to_owned(),
                spelled: e.spelled.clone(),
                method: e.method,
                crc: e.crc,
                size: u64::from(e.size),
                data: e.data,
            });
        }
    }
    let manifest = members
        .iter()
        .find(|m| m.name == MANIFEST)
        .ok_or(Refusal::NoManifest)?;
    let listed = listed(&content(manifest)?)?;
    for m in &members {
        if !listed.contains(&m.name) {
            return Err(Refusal::Unlisted {
                name: m.spelled.clone(),
            });
        }
    }
    let held: BTreeSet<&str> = members.iter().map(|m| m.name.as_str()).collect();
    if let Some(name) = listed.iter().find(|n| !held.contains(n.as_str())) {
        return Err(Refusal::Missing { name: name.clone() });
    }
    for (folder, name) in &folders {
        if !listed.iter().any(|n| n.starts_with(folder.as_str())) {
            return Err(Refusal::Unlisted { name: name.clone() });
        }
    }
    for m in &members {
        content(m)?;
    }
    Ok(members)
}

/// The folder all the pack's names are in: none when `pack.toml` is at the root, else the one
/// top folder that every entry is in and that holds `pack.toml`.
fn top(entries: &[Entry<'_>]) -> Result<String, Refusal> {
    if entries.iter().any(|e| e.name == MANIFEST) {
        return Ok(String::new());
    }
    let first = entries.first().ok_or(Refusal::NoManifest)?;
    let top = match first.name.split_once('/') {
        Some((top, _)) => format!("{top}/"),
        None => return Err(Refusal::NoManifest),
    };
    let manifest = format!("{top}{MANIFEST}");
    if entries.iter().all(|e| e.name.starts_with(&top))
        && entries.iter().any(|e| e.name == manifest)
    {
        Ok(top)
    } else {
        Err(Refusal::NoManifest)
    }
}

/// The files `pack.toml` lists, after the folder install's own check of that list.
fn listed(bytes: &[u8]) -> Result<BTreeSet<String>, Refusal> {
    let refuse = |detail: LocalizedText| Refusal::Manifest { detail };
    check_input_limits(bytes, InputClass::Manifest.limits())
        .map_err(|e| refuse(LocalizedText::render(|lang| e.message_in(lang))))?;
    let tree =
        parse_toml(bytes).map_err(|e| refuse(LocalizedText::render(|lang| e.message_in(lang))))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded.value.ok_or_else(|| {
        refuse(LocalizedText::render(|lang| {
            decoded
                .diagnostics
                .iter()
                .map(|d| {
                    format!(
                        "{}[{}] {}",
                        d.severity.as_str(),
                        d.kind.0,
                        d.message_in(lang)
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        }))
    })?;
    validate_manifest(&manifest).map_err(refuse)?;
    Ok(manifest.files.iter().map(|f| f.value.clone()).collect())
}

/// The bytes of a member: its data as stored, or inflated into a buffer of the declared size,
/// with that size and CRC-32.
fn content(m: &Member<'_>) -> Result<Vec<u8>, Refusal> {
    let name = || m.spelled.clone();
    let declared = m.size;
    let bytes = match m.method {
        STORED => {
            let actual = m.data.len() as u64;
            if actual > declared {
                return Err(Refusal::Larger {
                    name: name(),
                    declared,
                });
            }
            if actual < declared {
                return Err(Refusal::Smaller {
                    name: name(),
                    declared,
                    actual,
                });
            }
            m.data.to_vec()
        }
        _ => inflate(m.data, declared).map_err(|fault| match fault {
            Inflated::Larger => Refusal::Larger {
                name: name(),
                declared,
            },
            Inflated::Smaller(actual) => Refusal::Smaller {
                name: name(),
                declared,
                actual,
            },
            Inflated::Corrupt => Refusal::Corrupt { name: name() },
        })?,
    };
    if crc32(&bytes) != m.crc {
        return Err(Refusal::Crc { name: name() });
    }
    Ok(bytes)
}

enum Inflated {
    Larger,
    Smaller(u64),
    Corrupt,
}

/// Raw DEFLATE into a buffer of exactly `declared` bytes. The stream must end in the data, use
/// all of it and fill the buffer.
fn inflate(data: &[u8], declared: u64) -> Result<Vec<u8>, Inflated> {
    use miniz_oxide::inflate::{
        TINFLStatus,
        core::{
            DecompressorOxide, decompress, inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        },
    };
    let mut out = vec![0u8; usize::try_from(declared).map_err(|_| Inflated::Larger)?];
    let mut state = Box::new(DecompressorOxide::new());
    let (status, read, written) = decompress(
        &mut state,
        data,
        &mut out,
        0,
        TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    );
    match status {
        TINFLStatus::Done if read == data.len() && written == out.len() => Ok(out),
        TINFLStatus::Done if written < out.len() => Err(Inflated::Smaller(written as u64)),
        TINFLStatus::HasMoreOutput => Err(Inflated::Larger),
        _ => Err(Inflated::Corrupt),
    }
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// CRC-32 of zip (ISO 3309, reflected polynomial 0xEDB88320).
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, b| {
        CRC_TABLE[((c ^ u32::from(*b)) & 0xFF) as usize] ^ (c >> 8)
    })
}

/// Step 5: a new folder in `parent`, each folder held as it is made and each member written into
/// it and held ([`held`]); then no held folder may have become a link. A failure removes what
/// this made before it answers.
#[cfg(windows)]
fn write_staging(members: &[Member<'_>], parent: &Path) -> Result<Staged, ArchiveError> {
    let failed = |path: &Path, detail: LocalizedText| ArchiveError::Staging {
        path: path.to_path_buf(),
        detail,
        cleanup: None,
    };
    if !parent.is_absolute()
        || parent
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(failed(
            parent,
            hbs_schema::human_text!(
                "the staging folder must be an absolute path without relative components",
                "준비 폴더는 상대 성분이 없는 절대 경로여야 한다"
            ),
        ));
    }
    fs::create_dir_all(parent).map_err(|e| failed(parent, super::os(e)))?;
    sweep(parent);
    let folder = new_folder(parent, &mut || NEXT.fetch_add(1, Ordering::Relaxed))
        .map_err(|(path, detail)| failed(&path, detail))?;
    let mut staged = Staged {
        folder: folder.clone(),
        made: Vec::new(),
        done: false,
    };
    let written = (|| -> Result<(), (PathBuf, LocalizedText)> {
        let hold = |staged: &mut Staged, path: &Path| {
            let (handle, identity) = held::folder(path).map_err(|e| (path.to_path_buf(), e))?;
            staged.made.push(Made {
                path: path.to_path_buf(),
                folder: true,
                identity,
                held: Some(handle),
            });
            Ok::<(), (PathBuf, LocalizedText)>(())
        };
        hold(&mut staged, &folder)?;
        let mut folders = BTreeSet::new();
        for m in members {
            let mut path = folder.clone();
            let mut parts = m.name.split('/').peekable();
            while let Some(part) = parts.next() {
                path.push(part);
                if parts.peek().is_some() && folders.insert(path.clone()) {
                    fs::create_dir(&path).map_err(|e| (path.clone(), super::os(e)))?;
                    hold(&mut staged, &path)?;
                }
            }
            let bytes = content(m).map_err(|r| {
                (
                    path.clone(),
                    LocalizedText::render(|lang| r.message_in(lang)),
                )
            })?;
            let mut made = None;
            let file = held::file(&path, &bytes, &mut made);
            if let Some(identity) = made {
                staged.made.push(Made {
                    path: path.clone(),
                    folder: false,
                    identity,
                    held: None,
                });
            }
            let file = file.map_err(|e| (path.clone(), e))?;
            if let Some(last) = staged.made.last_mut() {
                last.held = Some(file);
            }
        }
        for made in &staged.made {
            if made.folder
                && let Some(handle) = &made.held
                && held::is_link(handle).map_err(|e| (made.path.clone(), e))?
            {
                return Err((
                    made.path.clone(),
                    hbs_schema::human_text!(
                        "the staged folder became a link while it was written",
                        "준비한 폴더가 쓰는 동안 링크가 되었다"
                    ),
                ));
            }
        }
        Ok(())
    })();
    match written {
        Ok(()) => Ok(staged),
        Err((path, detail)) => {
            staged.done = true;
            // The staging folder is not among what was made when it could not be held: what is
            // at its name is removed only when it is an empty folder or a link itself.
            if staged.made.is_empty()
                && let Err(e) = fs::remove_dir(&folder)
                && e.kind() != io::ErrorKind::NotFound
            {
                return Err(ArchiveError::Staging {
                    path,
                    detail,
                    cleanup: Some(Box::new((folder, super::os(e)))),
                });
            }
            let cleanup = staged.remove().err().map(Box::new);
            Err(ArchiveError::Staging {
                path,
                detail,
                cleanup,
            })
        }
    }
}
#[cfg(not(windows))]
fn write_staging(_: &[Member<'_>], parent: &Path) -> Result<Staged, ArchiveError> {
    Err(ArchiveError::Staging {
        path: parent.to_path_buf(),
        detail: hbs_schema::human_text!(
            "staging a pack archive needs Windows handles",
            "팩 아카이브의 준비에는 Windows의 핸들이 필요하다"
        ),
        cleanup: None,
    })
}

/// A new staging folder `.hbs-archive-<process>-<n>` in `parent`, `n` from `next`. A name that is
/// taken (a leftover [`sweep`] could not remove) is passed over for the next, at most
/// [`STAGING_NAMES`] times; any other failure is the answer.
fn new_folder(
    parent: &Path,
    next: &mut dyn FnMut() -> u64,
) -> Result<PathBuf, (PathBuf, LocalizedText)> {
    for _ in 0..STAGING_NAMES {
        let folder = parent.join(format!("{STAGING_PREFIX}{}-{}", std::process::id(), next()));
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err((folder, super::os(e))),
        }
    }
    Err((
        parent.to_path_buf(),
        hbs_schema::human_text!(
            "no free staging folder name after {STAGING_NAMES} names",
            "준비 폴더의 이름 {STAGING_NAMES}개를 시도했으나 빈 이름이 없다"
        ),
    ))
}

/// Removes the staging folders in `parent` that processes which ended left behind (F3 of the PKX
/// review): each folder of that name that is a folder and no link is removed whole
/// (`remove_dir_all`, which removes a link inside as a link). A staging in use holds its folders
/// and files against deletion, so its removal fails and it stays as it is; so does one the user
/// cannot remove. Neither failure is an error of this install: the new folder takes another name
/// ([`new_folder`]), and what stays is there for the next install to try again.
fn sweep(parent: &Path) {
    let Ok(entries) = fs::read_dir(parent) else {
        // The folder was made just before; a failure to list it is said by the staging's own
        // folder, which is made next in it.
        return;
    };
    for entry in entries.flatten() {
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(STAGING_PREFIX))
        {
            continue;
        }
        let path = entry.path();
        if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir() && !linked(&meta)) {
            let _in_use_or_kept = fs::remove_dir_all(&path);
        }
    }
}

#[cfg(windows)]
fn linked(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0
}
#[cfg(not(windows))]
fn linked(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The check value of CRC-32 (`123456789`). Catches a wrong polynomial, a missing final
    /// inversion or an unreflected table, which every CRC of a fixture would then share.
    #[test]
    fn the_crc_is_the_crc_of_zip() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    /// F2 of the PKX review: a name's control and invisible characters, its bytes that are not
    /// UTF-8 and the bracket that opens their forms are said in those forms, `\` and every other
    /// character as it is, and a name over the limit is cut on a whole form with its length.
    /// Catches an escape character left raw (ESC, C1, a direction override, a line separator), a
    /// bracket left as it is (two names would read alike), a cut inside a form, and a cut that
    /// does not say the length.
    #[test]
    fn a_name_is_said_without_its_control_characters_and_within_its_limit() {
        let en = Language::English;
        assert_eq!(shown_name(b"sub\\data.txt", en), "sub\\data.txt");
        assert_eq!(shown_name("데이터.bin".as_bytes(), en), "데이터.bin");
        assert_eq!(
            shown_name("a\u{1b}[31m\u{85}b\u{7f}".as_bytes(), en),
            "a⟨U+001B⟩[31m⟨U+0085⟩b⟨U+007F⟩"
        );
        assert_eq!(
            shown_name("x\u{202e}txt.exe\u{2028}\u{200b}\u{feff}".as_bytes(), en),
            "x⟨U+202E⟩txt.exe⟨U+2028⟩⟨U+200B⟩⟨U+FEFF⟩"
        );
        assert_eq!(shown_name("⟨U+001B⟩".as_bytes(), en), "⟨U+27E8⟩U+001B⟩");
        assert_eq!(shown_name(b"n\xf6tes\xff", en), "n⟨0xF6⟩tes⟨0xFF⟩");
        let long = [b"\x1b".as_slice(), &[b'a'; 60_000]].concat();
        let said = shown_name(&long, en);
        let kept = format!("⟨U+001B⟩{}", "a".repeat(NAME_SHOWN_MAX - "⟨U+001B⟩".len()));
        assert_eq!(said, format!("{kept}… (cut: the name has 60001 bytes)"));
        assert_eq!(
            shown_name(&long, Language::Korean),
            format!("{kept}…(잘림: 이름은 60001바이트)")
        );
        let forms = "\u{1b}".repeat(NAME_SHOWN_MAX);
        let said = shown_name(forms.as_bytes(), en);
        let whole = NAME_SHOWN_MAX / "⟨U+001B⟩".len();
        assert!(said.starts_with(&"⟨U+001B⟩".repeat(whole)));
        assert!(said.ends_with(&format!(
            "⟨U+001B⟩… (cut: the name has {NAME_SHOWN_MAX} bytes)"
        )));
        assert!(!said.chars().any(invisible));
    }

    /// F1 of the PKX review: the staging removes a thing by its identity through a handle that
    /// does not follow a link: another file put at the path is left as it is and said, a path
    /// that is gone is done, and the file the staging made is removed. Catches a removal by the
    /// path alone, which would delete what another process put there.
    #[cfg(windows)]
    #[test]
    fn a_removal_leaves_what_the_staging_did_not_make() {
        let root = hbs_testkit::scratch_dir("archive-identity");
        let path = root.join("made.bin");
        let mut made = None;
        drop(held::file(&path, b"x", &mut made).unwrap());
        let identity = made.unwrap();
        fs::remove_file(&path).unwrap();
        fs::write(&path, b"another").unwrap();
        let refused = held::remove(&path, &identity).unwrap_err();
        assert_eq!(
            refused.english,
            "not the folder or file the staging made · left as it is"
        );
        assert_eq!(
            refused.korean,
            "준비가 만든 폴더나 파일이 아니다 · 그대로 둔다"
        );
        assert_eq!(fs::read(&path).unwrap(), b"another");
        fs::remove_file(&path).unwrap();
        assert_eq!(held::remove(&path, &identity), Ok(()));
        let mut made = None;
        drop(held::file(&path, b"x", &mut made).unwrap());
        assert_eq!(held::remove(&path, &made.unwrap()), Ok(()));
        assert!(!path.exists());
        fs::remove_dir_all(root).unwrap();
    }

    /// F3 of the PKX review: a staging folder name that is taken (a leftover the sweep could not
    /// remove) is passed over for the next number, and a parent where no name can be made says
    /// so after its tries. Catches a taken name that fails the install, and a search with no end.
    #[test]
    fn a_taken_staging_name_is_passed_over() {
        let root = hbs_testkit::scratch_dir("archive-names");
        let pid = std::process::id();
        for n in [1, 2] {
            fs::create_dir(root.join(format!("{STAGING_PREFIX}{pid}-{n}"))).unwrap();
        }
        let mut n = 0;
        let made = new_folder(&root, &mut || {
            n += 1;
            n
        })
        .unwrap();
        assert_eq!(made, root.join(format!("{STAGING_PREFIX}{pid}-3")));
        let mut asked = 0;
        let taken = new_folder(&root, &mut || {
            asked += 1;
            1
        })
        .unwrap_err();
        assert_eq!(asked, STAGING_NAMES);
        assert_eq!(taken.0, root);
        fs::remove_dir_all(root).unwrap();
    }
}
