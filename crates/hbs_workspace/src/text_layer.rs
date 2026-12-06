//! The text layer of an analysis (`hbs_workspace.md` 27.32): what the parser of a document's
//! language gives for one revision without the registry. Pure and blocking: the analysis service
//! runs it on the background executor. This crate parses nothing itself: a `.hbt` document is
//! contract 22's (`hbs_script::parse`, `tokens`, `outline`, `quick_fix`), a TOML document the
//! tree of `hbs_files::parse_toml`.

use std::collections::HashMap;
use std::sync::Arc;

use hbs_files::{FileKind, TomlError};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Tree, TreeKind, TreeTable,
    TreeValue,
};
use hbs_script::{FixRefusal, Node, NodeKind, Script};
use hbs_text::{ByteRange, LineId, TextDocument};

use crate::TestKey;
use crate::analysis::{
    CheckLayer, DocumentAnalysis, Finding, FixState, OutlineEntry, OutlineKind, SourceToken,
    TokenClass, TomlTokenClass,
};
use crate::index::test_key;

/// Which parser reads a document of a kind (27.32: the kind is `hbs_files::kind_of` of its
/// path and nothing else).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    /// `.hbt`: contract 22.
    Script,
    /// The TOML kinds: the tree of `hbs_files::parse_toml`, which the decoder of the kind reads
    /// in the registry layer (27.32 item 2).
    Toml(Decoder),
    /// `Other`, and a kind a later contract adds that this crate does not know: nothing is
    /// read (27.32 items 3 and 4).
    Unread,
}

/// The decoder of contracts 23 and 24 that reads the tree of a TOML kind (27.32 item 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decoder {
    /// `hbs_bench::decode_dut_layer`: one file of a profile chain.
    DutLayer,
    /// `hbs_bench::decode_sim_model`.
    SimModel,
    /// `hbs_bench::decode_bench`.
    Bench,
    /// `hbs_bench::decode_project`.
    Project,
    /// `hbs_bench::decode_manifest`.
    Manifest,
    CsvMap,
    /// `hbs_catalog::decode_type`.
    TypeFile,
    /// `hbs_bench::suite::decode_suite`: a run suite file (ADR 0058).
    Suite,
}

/// The language of a document of `kind`.
pub(crate) fn language(kind: FileKind) -> Language {
    match kind {
        FileKind::Test => Language::Script,
        FileKind::DutProfile => Language::Toml(Decoder::DutLayer),
        FileKind::SimModel => Language::Toml(Decoder::SimModel),
        FileKind::Bench => Language::Toml(Decoder::Bench),
        FileKind::Project => Language::Toml(Decoder::Project),
        FileKind::CsvMap => Language::Toml(Decoder::CsvMap),
        FileKind::PackManifest => Language::Toml(Decoder::Manifest),
        FileKind::TypeFile => Language::Toml(Decoder::TypeFile),
        FileKind::Suite => Language::Toml(Decoder::Suite),
        // `FileKind` is `#[non_exhaustive]`: a kind this crate has no reading of is analysed as
        // `Other` is, never guessed to be one of the above.
        _ => Language::Unread,
    }
}

/// The values of the text layer of one revision. Every member is shared, so a copy is a few
/// reference counts.
#[derive(Clone, Debug)]
pub(crate) struct TextLayer {
    pub(crate) script: Option<Arc<Script>>,
    pub(crate) not_toml: Option<TomlError>,
    pub(crate) tokens: Arc<[SourceToken]>,
    pub(crate) outline: Arc<[OutlineEntry]>,
    pub(crate) indent_unit: Option<usize>,
    pub(crate) findings: Arc<[Finding]>,
}

impl TextLayer {
    /// The text layer of a `.hbt` document.
    pub(crate) fn of_script(document: &TextDocument) -> TextLayer {
        script_layer(document)
    }

    /// The text layer of a TOML document from what `hbs_files::parse_toml` answered for its
    /// bytes (27.32 item 2): the tree's tokens and tables, or the parser's refusal with no
    /// token and no entry. Either way the layer ran. The refusal is also the layer's one
    /// finding, `toml-syntax` at the place the parser names, so the place shows where findings
    /// show (FR-UXA-12).
    pub(crate) fn of_toml(document: &TextDocument, parsed: &Result<Tree, TomlError>) -> TextLayer {
        let (not_toml, tokens, outline, findings) = match parsed {
            Ok(tree) => (
                None,
                toml_tokens(tree),
                toml_outline(document, tree),
                Arc::from([]),
            ),
            Err(error) => (
                Some(error.clone()),
                Arc::from([]),
                Arc::from([]),
                Arc::from([toml_syntax_finding(document, error)]),
            ),
        };
        TextLayer {
            script: None,
            not_toml,
            tokens,
            outline,
            indent_unit: None,
            findings,
        }
    }

    /// The text layer of a document of no language this crate reads: nothing.
    pub(crate) fn unread() -> TextLayer {
        TextLayer {
            script: None,
            not_toml: None,
            tokens: Arc::from([]),
            outline: Arc::from([]),
            indent_unit: None,
            findings: Arc::from([]),
        }
    }

    /// The text layer a published analysis holds: what depends on its revision only. A new
    /// analysis of the same revision (another registry, input or context generation) takes it
    /// as it is and parses nothing again (27.31 item 7: the bytes held are not read twice).
    pub(crate) fn from_analysis(analysis: &DocumentAnalysis) -> TextLayer {
        let findings: Arc<[Finding]> = if analysis
            .findings
            .iter()
            .all(|finding| finding.layer == CheckLayer::Text)
        {
            Arc::clone(&analysis.findings)
        } else {
            analysis
                .findings
                .iter()
                .filter(|finding| finding.layer == CheckLayer::Text)
                .cloned()
                .collect()
        };
        TextLayer {
            script: analysis.script.clone(),
            not_toml: analysis.not_toml.clone(),
            tokens: Arc::clone(&analysis.tokens),
            outline: Arc::clone(&analysis.outline),
            indent_unit: analysis.indent_unit,
            findings,
        }
    }
}

/// The kind of the finding of a TOML document the parser refused (FR-UXA-12): the spelling the
/// descriptor corpus of `hbs_files` gives the same refusal.
pub(crate) const TOML_SYNTAX: DiagnosticKind = DiagnosticKind("toml-syntax");

/// The finding of the parser's refusal of a TOML document (27.32 item 2): an error of the text
/// layer at the range the parser names, its message the parser's own after the words of the
/// command line (`TOML이 아니다` / `invalid TOML`) and the parser's raw marker (`ux.md` 13.1). A
/// parser that names no place, and bytes that are not UTF-8 (a document never is), put it at
/// the start of the text. No fix.
fn toml_syntax_finding(document: &TextDocument, error: &TomlError) -> Finding {
    let size = document.as_bytes().len();
    let (range, text) = match error {
        TomlError::Syntax { range, detail, .. } => (
            range.map_or(ByteRange { start: 0, end: 0 }, |range| ByteRange {
                start: range.start.min(size),
                end: range.end.clamp(range.start.min(size), size),
            }),
            hbs_schema::human_text!(
                |lang| "Invalid TOML: {}",
                "TOML이 아니다: {}",
                hbs_schema::language::RawSource::Parser.marked_in(lang, detail)
            ),
        ),
        TomlError::InvalidUtf8 { valid_up_to } => {
            let at = (*valid_up_to).min(size);
            (
                ByteRange { start: at, end: at },
                hbs_schema::human_text!("Invalid TOML: UTF-8", "TOML이 아니다: UTF-8"),
            )
        }
    };
    Finding {
        diagnostic: Diagnostic::paired(
            Severity::Error,
            Layer::Syntax,
            TOML_SYNTAX,
            range,
            text,
            DiagnosticData::None,
        ),
        layer: CheckLayer::Text,
        fix: FixState::NoFixFunction,
    }
}

/// A `.hbt` document (27.32 item 1): the parse, its findings each with the answer of
/// `quick_fix` (27.34 item 1), the tokens, and the outline with the content range of each
/// entry's line and the key of each test.
fn script_layer(document: &TextDocument) -> TextLayer {
    let script = hbs_script::parse(document);
    let tokens = hbs_script::tokens(document, &script)
        .into_iter()
        .map(|token| SourceToken {
            range: token.range,
            class: TokenClass::Script(token.class),
        })
        .collect();
    let contents: HashMap<LineId, ByteRange> = document
        .lines()
        .iter()
        .map(|line| (line.id, line.content))
        .collect();
    let tests = test_keys(&script.nodes);
    // Every line id of the parse is a line of the document it was parsed from (contract 22), so
    // every entry finds its line.
    let outline = hbs_script::outline(&script)
        .into_iter()
        .filter_map(|item| {
            let range = *contents.get(&item.line)?;
            let test = match item.kind {
                hbs_script::OutlineKind::Test => tests.get(&item.line).cloned(),
                _ => None,
            };
            Some(OutlineEntry {
                kind: OutlineKind::Script(item.kind),
                title: item.title.map(Arc::from),
                line: item.line,
                range,
                depth: item.depth,
                test,
            })
        })
        .collect();
    let findings = script
        .diagnostics
        .iter()
        .map(|diagnostic| Finding {
            diagnostic: diagnostic.clone(),
            layer: CheckLayer::Text,
            fix: match hbs_script::quick_fix(document, &script, diagnostic) {
                Ok(patches) => FixState::Fix(patches.into()),
                Err(FixRefusal::NoFix) => FixState::NoFix,
                Err(refusal) => FixState::Refused(refusal),
            },
        })
        .collect();
    TextLayer {
        indent_unit: script.indent_unit,
        script: Some(Arc::new(script)),
        not_toml: None,
        tokens,
        outline,
        findings,
    }
}

/// The key of every typed `test` line of the tree, by its line (27.16 item 5). A typed test
/// line stands at file level only, but the walk looks at every depth so that no test entry of
/// the outline is left without its key. The walk is a loop, not a recursion.
fn test_keys(nodes: &[Node]) -> HashMap<LineId, TestKey> {
    let mut keys = HashMap::new();
    let mut stack: Vec<&Node> = nodes.iter().collect();
    while let Some(node) = stack.pop() {
        if let NodeKind::Test(title) = &node.kind {
            let title: Arc<str> = Arc::from(title.value.as_str());
            keys.insert(node.line, test_key(&title, &node.children));
        }
        stack.extend(node.children.iter());
    }
    keys
}

/// Whether a value is a table or an array of tables: a non-empty array whose every element is a
/// table (a `[[name]]` array, or an inline array of inline tables).
fn holds_tables(value: &TreeValue) -> bool {
    match &value.kind {
        TreeKind::Table(_) => true,
        TreeKind::Array(items) => {
            !items.is_empty()
                && items
                    .iter()
                    .all(|item| matches!(item.kind, TreeKind::Table(_)))
        }
        _ => false,
    }
}

/// The tokens of a tree, in document order and never overlapping: each key (`TableKey` when its
/// value holds tables, else `Key`) and each scalar value, the elements of an array one by one.
/// Only the ranges the tree holds are tokens (B-3 (a)): a comment has none, and a header written
/// again (the second `[[name]]`, the `a` of `[a.y]` after `[a.x]`) has no key range of its own.
/// The ranges of one tree do not overlap (`hbs_schema.md` 10); were two to overlap, the first
/// in document order is kept, so that the tokens stay what `SourceToken` promises.
fn toml_tokens(tree: &Tree) -> Arc<[SourceToken]> {
    let token = |range: ByteRange, class: TomlTokenClass| SourceToken {
        range,
        class: TokenClass::Toml(class),
    };
    let mut tokens = Vec::new();
    let mut tables: Vec<&TreeTable> = vec![&tree.root];
    let mut values: Vec<&TreeValue> = Vec::new();
    loop {
        if let Some(table) = tables.pop() {
            for entry in &table.entries {
                let class = if holds_tables(&entry.value) {
                    TomlTokenClass::TableKey
                } else {
                    TomlTokenClass::Key
                };
                tokens.push(token(entry.key_range, class));
                values.push(&entry.value);
            }
        } else if let Some(value) = values.pop() {
            match &value.kind {
                TreeKind::Text(_) => tokens.push(token(value.range, TomlTokenClass::Text)),
                TreeKind::Integer(_) => tokens.push(token(value.range, TomlTokenClass::Integer)),
                TreeKind::Bool(_) => tokens.push(token(value.range, TomlTokenClass::Bool)),
                TreeKind::Other { .. } => tokens.push(token(value.range, TomlTokenClass::Other)),
                TreeKind::Array(items) => values.extend(items.iter()),
                TreeKind::Table(table) => tables.push(table),
            }
        } else {
            break;
        }
    }
    tokens.sort_by_key(|token| (token.range.start, token.range.end));
    let mut kept: Vec<SourceToken> = Vec::with_capacity(tokens.len());
    for token in tokens {
        if kept
            .last()
            .is_none_or(|last| token.range.start >= last.range.end)
        {
            kept.push(token);
        }
    }
    kept.into()
}

/// One table of the outline walk: the table, the key path to it, and how many tables hold it.
struct Frame<'t> {
    table: &'t TreeTable,
    path: String,
    depth: u32,
}

/// The tables of a tree as outline entries (27.32 item 2): one per entry whose value is a table
/// and one per element of an array of tables. The title is the key path from the root joined
/// with `.` (an element's is the path of its array), the line is the line its key is on (an
/// element's: the line its own header is on), the depth the number of tables that hold it. In
/// the order of their lines, and on one line in the order of their keys.
fn toml_outline(document: &TextDocument, tree: &Tree) -> Arc<[OutlineEntry]> {
    let mut found: Vec<(usize, OutlineEntry)> = Vec::new();
    let mut frames = vec![Frame {
        table: &tree.root,
        path: String::new(),
        depth: 0,
    }];
    while let Some(frame) = frames.pop() {
        for entry in &frame.table.entries {
            let path = if frame.path.is_empty() {
                entry.key.clone()
            } else {
                format!("{}.{}", frame.path, entry.key)
            };
            // Each table of this entry: its own one, or every element of its array of tables,
            // with the byte its line is found by.
            let tables: Vec<(usize, &TreeTable)> = match &entry.value.kind {
                TreeKind::Table(table) => vec![(entry.key_range.start, table)],
                TreeKind::Array(items) if holds_tables(&entry.value) => items
                    .iter()
                    .filter_map(|item| match &item.kind {
                        TreeKind::Table(table) => Some((item.range.start, table)),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            for (at, table) in tables {
                if let Some(line) = line_at(document, at) {
                    found.push((
                        at,
                        OutlineEntry {
                            kind: OutlineKind::Table,
                            title: Some(Arc::from(path.as_str())),
                            line: line.id,
                            range: line.content,
                            depth: frame.depth,
                            test: None,
                        },
                    ));
                }
                frames.push(Frame {
                    table,
                    path: path.clone(),
                    depth: frame.depth + 1,
                });
            }
        }
    }
    found.sort_by_key(|(at, entry)| (entry.range.start, *at));
    found.into_iter().map(|(_, entry)| entry).collect()
}

/// The line of `document` the byte `at` is on. Every range of a tree of the document's bytes
/// lies in it, so every key and header finds its line.
fn line_at(document: &TextDocument, at: usize) -> Option<&hbs_text::Line> {
    let lines = document.lines();
    let after = lines.partition_point(|line| line.range.start <= at);
    lines.get(after.checked_sub(1)?)
}
