//! Hand-written expected trees: every range is a literal counted from the text in the test,
//! not taken from `parse_toml`. And the reader of the digest files with hashed texts.

#[cfg(feature = "fixtures")]
use hbs_schema::Digest;
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

pub fn tree(length: usize, entries: Vec<TreeEntry>) -> Tree {
    Tree {
        root: TreeTable {
            range: range(0, length),
            entries,
        },
    }
}

pub fn entry(key: &str, key_range: (usize, usize), value: TreeValue) -> TreeEntry {
    TreeEntry {
        key: key.to_owned(),
        key_range: range(key_range.0, key_range.1),
        value,
    }
}

pub fn value(at: (usize, usize), kind: TreeKind) -> TreeValue {
    TreeValue {
        range: range(at.0, at.1),
        kind,
    }
}

pub fn integer(at: (usize, usize), number: i128) -> TreeValue {
    value(at, TreeKind::Integer(number))
}

pub fn text(at: (usize, usize), read: &str) -> TreeValue {
    value(at, TreeKind::Text(read.to_owned()))
}

pub fn boolean(at: (usize, usize), flag: bool) -> TreeValue {
    value(at, TreeKind::Bool(flag))
}

pub fn array(at: (usize, usize), items: Vec<TreeValue>) -> TreeValue {
    value(at, TreeKind::Array(items))
}

/// A table value: the value and the table have the same range.
pub fn table(at: (usize, usize), entries: Vec<TreeEntry>) -> TreeValue {
    value(
        at,
        TreeKind::Table(TreeTable {
            range: range(at.0, at.1),
            entries,
        }),
    )
}

/// The same tree with every range moved by `at` (a change of the bytes in front of each
/// offset), and the root over `length` bytes.
pub fn moved(tree: &Tree, length: usize, at: &dyn Fn(usize) -> usize) -> Tree {
    Tree {
        root: TreeTable {
            range: range(0, length),
            entries: moved_entries(&tree.root.entries, at),
        },
    }
}

fn moved_entries(entries: &[TreeEntry], at: &dyn Fn(usize) -> usize) -> Vec<TreeEntry> {
    entries
        .iter()
        .map(|entry| TreeEntry {
            key: entry.key.clone(),
            key_range: moved_range(entry.key_range, at),
            value: moved_value(&entry.value, at),
        })
        .collect()
}

fn moved_value(value: &TreeValue, at: &dyn Fn(usize) -> usize) -> TreeValue {
    let kind = match &value.kind {
        TreeKind::Array(items) => {
            TreeKind::Array(items.iter().map(|item| moved_value(item, at)).collect())
        }
        TreeKind::Table(table) => TreeKind::Table(TreeTable {
            range: moved_range(table.range, at),
            entries: moved_entries(&table.entries, at),
        }),
        scalar => scalar.clone(),
    };
    TreeValue {
        range: moved_range(value.range, at),
        kind,
    }
}

fn moved_range(range: ByteRange, at: &dyn Fn(usize) -> usize) -> ByteRange {
    ByteRange {
        start: at(range.start),
        end: at(range.end),
    }
}

/// One block of a digest file with hashed texts (`registry.txt`, `demo.txt`): the digest, the
/// label and the text that was hashed (empty for a block that names a file).
#[cfg(feature = "fixtures")]
pub struct DigestBlock {
    pub digest: Digest,
    pub label: String,
    pub text: String,
}

/// Reads a digest file with hashed texts (`hbs_files.md` 29.4): after the first line, a line
/// `sha256:<hex>  <label>` starts a block; each following line that starts with two spaces is
/// one line of the hashed text, without the two spaces and with a line feed.
#[cfg(feature = "fixtures")]
pub fn digest_blocks(file: &str) -> Vec<DigestBlock> {
    digest_blocks_version(file, 1)
}

/// Each reference declares its expected version independently of the bytes being checked.
#[cfg(feature = "fixtures")]
pub fn digest_blocks_version(file: &str, version: u32) -> Vec<DigestBlock> {
    let header = format!("hbs-digests {version}");
    let mut lines = file.lines();
    assert_eq!(lines.next(), Some(header.as_str()));
    let mut blocks: Vec<DigestBlock> = Vec::new();
    for line in lines {
        if let Some(hashed) = line.strip_prefix("  ") {
            let Some(block) = blocks.last_mut() else {
                panic!("a hashed line before any digest: `{line}`");
            };
            block.text.push_str(hashed);
            block.text.push('\n');
            continue;
        }
        let Some((value, label)) = line.split_once("  ") else {
            panic!("no two spaces in `{line}`");
        };
        let Some(digest) = Digest::new(value) else {
            panic!("`{value}` is not a digest");
        };
        blocks.push(DigestBlock {
            digest,
            label: label.to_owned(),
            text: String::new(),
        });
    }
    blocks
}

/// A new scratch folder whose path holds Hangul and spaces (WU-4), under the scratch root of
/// this worktree's build folder; with the folder to remove when the test is done.
pub fn scratch(prefix: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = hbs_testkit::scratch_dir(prefix);
    let folder = root.join("시험 폴더 one");
    make(&folder);
    (root, folder)
}

/// Makes `folder` and the folders above it.
pub fn make(folder: &std::path::Path) {
    if let Err(error) = std::fs::create_dir_all(folder) {
        panic!("creating {} failed: {error}", folder.display());
    }
}

/// Writes `bytes` to `path`, making its folder first.
pub fn write(path: &std::path::Path, bytes: impl AsRef<[u8]>) {
    if let Some(folder) = path.parent() {
        make(folder);
    }
    if let Err(error) = std::fs::write(path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
}

/// Removes a scratch folder made by [`scratch`].
pub fn remove(root: &std::path::Path) {
    if let Err(error) = std::fs::remove_dir_all(root) {
        panic!("removing {} failed: {error}", root.display());
    }
}

/// An excerpt written out: line, column, text, nothing cut.
pub fn shown(line: usize, column: usize, text: &str) -> Option<Box<hbs_files::Excerpt>> {
    Some(Box::new(hbs_files::Excerpt {
        line,
        column,
        text: text.to_owned(),
        cut_head: false,
        cut_tail: false,
    }))
}

/// The tree of bytes that are TOML; anything else stops the test with the bytes.
pub fn toml(bytes: &[u8]) -> Tree {
    match hbs_files::parse_toml(bytes) {
        Ok(tree) => tree,
        Err(error) => panic!(
            "{:?} is not TOML: {error:?}",
            String::from_utf8_lossy(bytes)
        ),
    }
}

/// English prose left in a Korean text (`ux.md` 13.1, package UXR-L1): the first two words in a
/// row, each of two or more ASCII letters only, separated by a space, in the part before the raw
/// marker (`원문:`, after which the words are the outside's own) and outside backticked and
/// quoted spans. Paths and other values a caller knows are removed by the caller (`values`).
pub fn english_prose(korean: &str, values: &[&str]) -> Option<String> {
    let mut text = korean.split("원문:").next().unwrap_or(korean).to_owned();
    for value in values {
        text = text.replace(value, " ");
    }
    let mut kept = String::new();
    let mut open: Option<char> = None;
    for c in text.chars() {
        match open {
            Some(close) if c == close => open = None,
            Some(_) => {}
            None if matches!(c, '`' | '"' | '\'') => open = Some(c),
            None => kept.push(c),
        }
    }
    let word = |token: &str| token.len() >= 2 && token.chars().all(|c| c.is_ascii_alphabetic());
    let tokens: Vec<&str> = kept.split(' ').collect();
    tokens
        .windows(2)
        .find(|pair| word(pair[0]) && word(pair[1]))
        .map(|pair| format!("{} {}", pair[0], pair[1]))
}
