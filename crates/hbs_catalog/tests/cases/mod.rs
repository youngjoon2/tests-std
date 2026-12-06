//! The std type file as lines, each with the tree builder call that declares it, so that a
//! case of the decoder is the file's text edited line by line and a tree built over that text
//! by hand with `TreeBuilder` (description document, section 13). Nothing here decodes.
//!
//! A line is found by the table it stands in (the text of the header line that opens the
//! table, `""` before the first header) and its own text. A header line stands in the table it
//! opens.

use hbs_catalog::{CatalogKind, DeviceType, decode_type};
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Severity, Tree, UnitTable};
use hbs_text::ByteRange;

use crate::kind::layer_of;

/// What the tree builder is told for one line.
#[derive(Clone, Debug)]
pub enum Step {
    /// `key = value` in the table the file is in.
    Pair(String, TreeItem),
    /// `[a.b]`.
    Header(Vec<String>),
}

/// One line of a type file and what declares it. A blank line declares nothing.
#[derive(Clone, Debug)]
pub struct Line {
    text: String,
    step: Option<Step>,
}

/// `key = "value"`.
pub fn text(key: &str, value: &str) -> Line {
    Line {
        text: format!("{key} = \"{value}\""),
        step: Some(Step::Pair(key.to_owned(), TreeItem::text(value))),
    }
}

/// `key = ["a", "b"]`; `key = []` for no item.
pub fn texts(key: &str, items: &[&str]) -> Line {
    let written: Vec<String> = items.iter().map(|item| format!("\"{item}\"")).collect();
    Line {
        text: format!("{key} = [{}]", written.join(", ")),
        step: Some(Step::Pair(
            key.to_owned(),
            TreeItem::array(items.iter().map(|item| TreeItem::text(item)).collect()),
        )),
    }
}

/// `key = { a = "x", b = "y" }`; `key = {}` for no member. A member key is given as written.
pub fn inline(key: &str, members: &[(&str, &str)]) -> Line {
    let written: Vec<String> = members
        .iter()
        .map(|(member, value)| format!("{member} = \"{value}\""))
        .collect();
    let text = if members.is_empty() {
        format!("{key} = {{}}")
    } else {
        format!("{key} = {{ {} }}", written.join(", "))
    };
    Line {
        text,
        step: Some(Step::Pair(
            key.to_owned(),
            TreeItem::inline(
                members
                    .iter()
                    .map(|(member, value)| (*member, TreeItem::text(value)))
                    .collect(),
            ),
        )),
    }
}

/// `key = <written>` for any other value: the value as written and as declared.
pub fn pair(key: &str, written: &str, item: TreeItem) -> Line {
    Line {
        text: format!("{key} = {written}"),
        step: Some(Step::Pair(key.to_owned(), item)),
    }
}

/// `[a.b]`.
pub fn header(path: &[&str]) -> Line {
    Line {
        text: format!("[{}]", path.join(".")),
        step: Some(Step::Header(
            path.iter().map(|key| (*key).to_owned()).collect(),
        )),
    }
}

pub fn blank() -> Line {
    Line {
        text: String::new(),
        step: None,
    }
}

/// A type file as lines.
#[derive(Clone, Debug)]
pub struct TypeText {
    lines: Vec<Line>,
}

/// The stage-1 std pack's `supply@1`, line by line (the 71 lines of
/// `fixtures/s1/types/supply.type.toml`).
pub fn supply() -> TypeText {
    let lines = vec![
        text("type", "supply@1"),
        pair("per_channel", "true", TreeItem::boolean(true)),
        inline("safe", &[("verb", "off"), ("confirm", "output == off")]),
        texts("limit_kinds", &["voltage", "current"]),
        blank(),
        header(&["verb", "set"]),
        text("effect", "setpoint"),
        header(&["verb", "set", "param", "voltage"]),
        text("type", "voltage"),
        text("limit", "voltage"),
        header(&["verb", "set", "param", "limit"]),
        text("type", "current"),
        text("limit", "current"),
        blank(),
        header(&["verb", "on"]),
        text("effect", "energize"),
        texts("requires_fresh", &["setpoint"]),
        blank(),
        header(&["verb", "off"]),
        text("effect", "de_energize"),
        blank(),
        header(&["reading", "voltage"]),
        text("class", "level"),
        text("unit", "V"),
        text("origin", "measured"),
        text("poll_period", "100 ms"),
        blank(),
        header(&["reading", "current"]),
        text("class", "level"),
        text("unit", "A"),
        text("origin", "measured"),
        text("poll_period", "100 ms"),
        blank(),
        header(&["reading", "setpoint"]),
        text("class", "level"),
        text("origin", "setpoint_readback"),
        text("poll_period", "100 ms"),
        header(&["reading", "setpoint", "field", "voltage"]),
        text("unit", "V"),
        text("limit", "voltage"),
        header(&["reading", "setpoint", "field", "limit"]),
        text("unit", "A"),
        text("limit", "current"),
        blank(),
        header(&["reading", "output"]),
        text("class", "level"),
        texts("values", &["on", "off", "tripped", "unknown"]),
        text("origin", "setpoint_readback"),
        text("poll_period", "100 ms"),
        blank(),
        header(&["twin"]),
        inline(
            "state",
            &[("voltage", "0 V"), ("limit", "0 A"), ("output", "off")],
        ),
        inline("input", &[("current", "0 A")]),
        header(&["twin", "verb", "set"]),
        inline("set", &[("voltage", "{voltage}"), ("limit", "{limit}")]),
        header(&["twin", "verb", "on"]),
        inline("set", &[("output", "on")]),
        header(&["twin", "verb", "off"]),
        inline("set", &[("output", "off")]),
        header(&["twin", "reading", "voltage"]),
        texts("when", &["output == on"]),
        text("value", "voltage"),
        text("otherwise", "0 V"),
        header(&["twin", "reading", "current"]),
        texts("when", &["output == on"]),
        text("value", "current"),
        text("otherwise", "0 A"),
        header(&["twin", "reading", "setpoint"]),
        inline("fields", &[("voltage", "voltage"), ("limit", "limit")]),
        header(&["twin", "reading", "output"]),
        text("value", "output"),
    ];
    TypeText { lines }
}

impl TypeText {
    /// The index of the one line `text` of the table `table`.
    fn find(&self, table: &str, text: &str) -> usize {
        let mut current = "";
        let mut found = Vec::new();
        for (index, line) in self.lines.iter().enumerate() {
            if matches!(line.step, Some(Step::Header(_))) {
                current = &line.text;
            }
            if current == table && line.text == text {
                found.push(index);
            }
        }
        match found.as_slice() {
            [index] => *index,
            other => panic!(
                "the table `{table}` has {} lines `{text}`, not one",
                other.len()
            ),
        }
    }

    /// The line `text` of `table` replaced by `with` (none removes it).
    pub fn replace(mut self, table: &str, text: &str, with: Vec<Line>) -> TypeText {
        let index = self.find(table, text);
        self.lines.splice(index..=index, with);
        self
    }

    pub fn remove(self, table: &str, text: &str) -> TypeText {
        self.replace(table, text, Vec::new())
    }

    /// `lines` after the line `text` of `table`.
    pub fn insert_after(mut self, table: &str, text: &str, lines: Vec<Line>) -> TypeText {
        let index = self.find(table, text) + 1;
        self.lines.splice(index..index, lines);
        self
    }

    /// `lines` before the line `text` of `table`.
    pub fn insert_before(mut self, table: &str, text: &str, lines: Vec<Line>) -> TypeText {
        let index = self.find(table, text);
        self.lines.splice(index..index, lines);
        self
    }

    /// The file without the line `text` of `table` and every line after it.
    pub fn cut_from(mut self, table: &str, text: &str) -> TypeText {
        let index = self.find(table, text);
        self.lines.truncate(index);
        self
    }

    /// `lines` at the end of the file.
    pub fn append(mut self, lines: Vec<Line>) -> TypeText {
        self.lines.extend(lines);
        self
    }

    /// The text, one line feed after each line, and the tree declared over it.
    pub fn build(&self, fixture: &str) -> Case {
        let mut text = String::new();
        let mut starts = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            starts.push(text.len());
            text.push_str(&line.text);
            text.push('\n');
        }
        let mut builder = TreeBuilder::new(fixture, &text);
        for line in &self.lines {
            builder = match &line.step {
                None => builder,
                Some(Step::Pair(key, item)) => builder.pair(key, item.clone()),
                Some(Step::Header(path)) => {
                    let path: Vec<&str> = path.iter().map(String::as_str).collect();
                    builder.header(&path)
                }
            };
        }
        let tree = builder.finish();
        Case {
            lines: self.lines.clone(),
            starts,
            text,
            tree,
        }
    }
}

/// One case: the text, where each line starts, and the hand-built tree.
pub struct Case {
    lines: Vec<Line>,
    starts: Vec<usize>,
    pub text: String,
    pub tree: Tree,
}

impl Case {
    pub fn decode(&self) -> Decoded<DeviceType> {
        decode_type(&self.tree, &UnitTable::product())
    }

    /// The whole file: the range of the root table.
    pub fn whole(&self) -> ByteRange {
        ByteRange {
            start: 0,
            end: self.text.len(),
        }
    }

    /// The range of the one line `line` of `table`, without its line feed.
    pub fn line(&self, table: &str, line: &str) -> ByteRange {
        let index = TypeText {
            lines: self.lines.clone(),
        }
        .find(table, line);
        let start = self.starts[index];
        ByteRange {
            start,
            end: start + line.len(),
        }
    }

    /// The range of the first `needle` in the line `line` of `table`.
    pub fn token(&self, table: &str, line: &str, needle: &str) -> ByteRange {
        self.token_n(table, line, needle, 1)
    }

    /// The range of the `nth` (from 1) `needle` in the line `line` of `table`.
    pub fn token_n(&self, table: &str, line: &str, needle: &str, nth: usize) -> ByteRange {
        let whole = self.line(table, line);
        let mut from = 0;
        for _ in 1..nth {
            from += match line[from..].find(needle) {
                Some(at) => at + needle.len(),
                None => panic!("`{line}` holds fewer than {nth} `{needle}`"),
            };
        }
        let at = match line[from..].find(needle) {
            Some(at) => from + at,
            None => panic!("`{line}` holds fewer than {nth} `{needle}`"),
        };
        ByteRange {
            start: whole.start + at,
            end: whole.start + at + needle.len(),
        }
    }
}

/// The finding a case expects: an error of `kind` on `range`, with the layer of section 5.2
/// and no data. The message is not compared.
pub fn found(kind: CatalogKind, range: ByteRange) -> Diagnostic {
    Diagnostic::paired(
        Severity::Error,
        layer_of(kind),
        DiagnosticKind(kind.as_str()),
        range,
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::None,
    )
}

/// The case gives no type and exactly these findings, in this order.
pub fn assert_found(case: &Case, expected: &[Diagnostic]) {
    let decoded = case.decode();
    assert_eq!(decoded.diagnostics, expected, "\n{}", case.text);
    assert_eq!(decoded.value, None);
}
