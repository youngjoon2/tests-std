//! The detector of screen text in one language only (S7-LANG2, S7-LANG3, ACC-7.5; decisions
//! 84.5), and of Korean chosen by default (S7-LANG4).
//!
//! It reads the product source (not the tests, not the `fixtures` feature) of every crate that
//! makes screen text, the model and UI crates (`SCANNED`: every crate with gpui among its product
//! dependencies, AGENTS 5), and lists every Korean literal that has no English beside it.
//! A Korean literal stands beside its English when:
//!
//! - it is the second operand after an English literal: `("Find", "찾기")`,
//!   `lang.label("Searching", "찾는 중")`, `ui_format!(lang, "{n} more", "외 {n}개")`. An
//!   English operand is a non-empty literal without Hangul that is not an id such as
//!   `hbstudio.panel.run`;
//! - it is the title of `Menu::new` and that menu's `.with_english("…")` supplies its English;
//! - it initializes a constant (`const NAME: T = "…";`) whose every use is such a second
//!   operand;
//! - it is the value of a field `name:` in braces that also set `english_name:`, or of a field
//!   `korean:` in braces that also set `english:` (`LocalizedText { english, korean }`).
//!
//! A Korean constant of any crate used without its English in a scanned crate is listed too.
//! The detector is lexical: it does not know what is drawn. It errs towards listing, and a
//! listed literal is made a pair, never excused.
//!
//! Text in no screen language (what these crates write into files, onto the wire and into
//! records) is spelled in ASCII here, so it never holds a Hangul literal and the detector has
//! no exception mark. The other direction, that such bytes do not follow the screen language,
//! is held by the tests of each place that writes them with a language at hand (S7-LANG3).
//!
//! The second rule (S7-LANG4) lists what chooses Korean in a fixed way where a screen language
//! belongs: a default function or `Display` that words a value in Korean whatever the window's
//! language. In the same product source it lists
//!
//! - a value `…Language::Korean` (the path's segment before `Korean` ends in `Language`:
//!   `Language`, `UiLanguage`, `hbs_workspace::Language`), and
//! - a closure that answers its second argument named `ko` or `korean`, `|_, ko| ko`, the Korean
//!   of a pair of labels,
//! - an import of `Korean` (`use …::{English, Korean}`).
//!
//! A `Korean` that chooses nothing is not listed: a pattern (`Language::Korean =>`,
//! `A | Language::Korean`), a comparison (`== Language::Korean`), the second of a pair after its
//! English (`[Language::English, Language::Korean]`, `lang.select(Language::English,
//! Language::Korean)`), the arm of a Korean pattern that maps one language type onto another
//! (`UiLanguage::Korean => Language::Korean`), and the closure of a Korean arm, which is the
//! language's own selector (`Self::Korean => |_, ko| ko`). A place that has a reason to name a
//! language (a test, the gallery of the kit) is outside the product source and not read.
//!
//! The third rule (FX-UI1b, the board's follow-up) lists two shapes the first two do not see:
//!
//! - the Korean half of a pair read on its own, `title.korean`: a member `korean` that is not
//!   the operand after its `….english` (`lang.select(t.english, t.korean)`), nor the value of a
//!   field `korean:` beside `english:`;
//! - the `Display` of a value of unknown language: `{e}`, `{err}` or `{error}` in a format string,
//!   or `e.to_string()` on one of those names. Such a value is often another crate's error, whose
//!   `Display` is written in one language; its words in the window's language come from its
//!   `message_in`/`text_in`. A place whose value is the system's or gpui's text (the words of
//!   the operating system, which the screen shows as they are, `ux.md` 1) is in `SYSTEM_TEXT`
//!   with that reason.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The crates that make screen text: the model and UI crates and the assembly (AGENTS 5), the
/// nine of S7-LANG2 first. `the_scanned_crates_are_the_crates_that_depend_on_gpui` keeps the
/// list equal to the crates with gpui among their product dependencies.
const SCANNED: [&str; 23] = [
    "hbs_ui",
    "hbs_shell",
    "hbs_view_settings",
    "hbs_view_source",
    "hbs_view_run",
    "hbs_view_bench",
    "hbs_view_monitor",
    "hbs_view_welcome",
    "hbstudio",
    "hbs_workspace",
    "hbs_station",
    "hbs_runs",
    "hbs_assist",
    "hbs_view_command",
    "hbs_view_conversation",
    "hbs_view_diagram",
    "hbs_view_dut",
    "hbs_view_explorer",
    "hbs_view_packs",
    "hbs_view_problems",
    "hbs_view_results",
    "hbs_view_review",
    "hbs_view_steps",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Str,
    Char,
    Ident,
    Punct,
}

#[derive(Clone, Copy, Debug)]
struct Token<'a> {
    kind: Kind,
    text: &'a str,
    line: usize,
    start: usize,
    end: usize,
}

impl Token<'_> {
    fn is(&self, punct: &str) -> bool {
        self.kind == Kind::Punct && self.text == punct
    }
    fn ident(&self, name: &str) -> bool {
        self.kind == Kind::Ident && self.text == name
    }
}

fn hangul(text: &str) -> bool {
    text.chars()
        .any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c) || ('\u{3131}'..='\u{318E}').contains(&c))
}

/// The literals, identifiers and punctuation of `src`; comments and white space are dropped.
fn tokens(src: &str) -> Vec<Token<'_>> {
    let b = src.as_bytes();
    let n = b.len();
    let word_before = |k: usize| k > 0 && (b[k - 1].is_ascii_alphanumeric() || b[k - 1] == b'_');
    let mut out = Vec::new();
    let (mut i, mut line) = (0, 1);
    while i < n {
        let c = b[i];
        if c == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b[i..].starts_with(b"//") {
            i = src[i..].find('\n').map_or(n, |k| i + k);
            continue;
        }
        if b[i..].starts_with(b"/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < n && depth > 0 {
                if b[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if b[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    line += usize::from(b[j] == b'\n');
                    j += 1;
                }
            }
            i = j;
            continue;
        }
        // A raw string: `r"…"`, `r#"…"#`, `br"…"`.
        if !word_before(i) && (c == b'r' || (c == b'b' && b.get(i + 1) == Some(&b'r'))) {
            let mut j = i + if c == b'b' { 2 } else { 1 };
            let hashes = b[j..].iter().take_while(|&&h| h == b'#').count();
            j += hashes;
            if b.get(j) == Some(&b'"') {
                let body = j + 1;
                let mut k = body;
                let close = loop {
                    match src[k..].find('"') {
                        Some(at)
                            if b[k + at + 1..]
                                .iter()
                                .take(hashes)
                                .filter(|&&h| h == b'#')
                                .count()
                                == hashes =>
                        {
                            break k + at;
                        }
                        Some(at) => k += at + 1,
                        None => break n,
                    }
                };
                let text = &src[body..close];
                let end = (close + 1 + hashes).min(n);
                out.push(Token {
                    kind: Kind::Str,
                    text,
                    line,
                    start: i,
                    end,
                });
                line += text.matches('\n').count();
                i = end;
                continue;
            }
        }
        // A string or a byte string.
        if c == b'"' || (c == b'b' && b.get(i + 1) == Some(&b'"') && !word_before(i)) {
            let body = i + if c == b'b' { 2 } else { 1 };
            let mut j = body;
            while j < n && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let close = j.min(n);
            let text = &src[body..close];
            let end = (close + 1).min(n);
            out.push(Token {
                kind: Kind::Str,
                text,
                line,
                start: i,
                end,
            });
            line += text.matches('\n').count();
            i = end;
            continue;
        }
        // A character literal, or the quote of a lifetime.
        if c == b'\'' {
            let rest = &src[i + 1..];
            let mut chars = rest.char_indices();
            let literal = match chars.next() {
                Some((_, '\\')) => chars
                    .nth(1)
                    .and_then(|(at, _)| rest[at..].find('\'').map(|k| at + k))
                    .filter(|&k| k < 12),
                Some((_, ch)) if ch != '\'' && rest[ch.len_utf8()..].starts_with('\'') => {
                    Some(ch.len_utf8())
                }
                _ => None,
            };
            match literal {
                Some(k) => {
                    out.push(Token {
                        kind: Kind::Char,
                        text: &rest[..k],
                        line,
                        start: i,
                        end: i + 1 + k + 1,
                    });
                    i += k + 2;
                }
                None => i += 1,
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let len = b[i..]
                .iter()
                .take_while(|&&w| w.is_ascii_alphanumeric() || w == b'_')
                .count();
            out.push(Token {
                kind: Kind::Ident,
                text: &src[i..i + len],
                line,
                start: i,
                end: i + len,
            });
            i += len;
            continue;
        }
        let len = src[i..].chars().next().map_or(1, char::len_utf8);
        out.push(Token {
            kind: Kind::Punct,
            text: &src[i..i + len],
            line,
            start: i,
            end: i + len,
        });
        i += len;
    }
    out
}

/// The index of the token that closes the group `open` starts (`[`…`]`, `{`…`}`).
fn group_end(toks: &[Token<'_>], open: usize, pair: (&str, &str)) -> usize {
    let mut depth = 0usize;
    for (k, t) in toks.iter().enumerate().skip(open) {
        if t.is(pair.0) {
            depth += 1;
        } else if t.is(pair.1) {
            depth -= 1;
            if depth == 0 {
                return k;
            }
        }
    }
    toks.len()
}

/// An item built only for tests or the `fixtures` feature: its byte range, and for a module
/// declared with `;` its name and `#[path]`.
struct Gated<'a> {
    start: usize,
    end: usize,
    module: Option<&'a str>,
    path: Option<&'a str>,
}

fn gated<'a>(toks: &[Token<'a>]) -> Vec<Gated<'a>> {
    let n = toks.len();
    let mut out = Vec::new();
    for idx in 0..n {
        if !(toks[idx].is("#") && toks.get(idx + 1).is_some_and(|t| t.is("["))) {
            continue;
        }
        let close = group_end(toks, idx + 1, ("[", "]"));
        let attr = &toks[idx + 1..close.min(n)];
        if !attr.get(1).is_some_and(|t| t.ident("cfg")) {
            continue;
        }
        let test = attr.iter().any(|t| t.ident("test"))
            || attr
                .iter()
                .any(|t| t.kind == Kind::Str && t.text == "fixtures");
        if !test || attr.iter().any(|t| t.ident("not")) {
            continue;
        }
        let mut m = close + 1;
        let mut path = None;
        while m + 1 < n && toks[m].is("#") && toks[m + 1].is("[") {
            let end = group_end(toks, m + 1, ("[", "]"));
            if toks.get(m + 2).is_some_and(|t| t.ident("path")) {
                path = toks[m + 2..end.min(n)]
                    .iter()
                    .find(|t| t.kind == Kind::Str)
                    .map(|t| t.text);
            }
            m = end + 1;
        }
        let mut q = m;
        while q < n && !(toks[q].is("{") || toks[q].is(";")) {
            q += 1;
        }
        if q < n && toks[q].is(";") {
            let module = toks[m.min(q)..q]
                .iter()
                .position(|t| t.ident("mod"))
                .and_then(|p| toks.get(m + p + 1))
                .map(|t| t.text);
            out.push(Gated {
                start: toks[idx].start,
                end: toks[q].end,
                module,
                path,
            });
            continue;
        }
        let end = group_end(toks, q, ("{", "}"));
        out.push(Gated {
            start: toks[idx].start,
            end: toks.get(end).map_or(usize::MAX, |t| t.end),
            module: None,
            path: None,
        });
    }
    out
}

/// The byte ranges of `use` declarations.
fn uses(toks: &[Token<'_>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let item_start = i == 0
            || [";", "}", "{", "]", ")"].iter().any(|p| toks[i - 1].is(p))
            || toks[i - 1].ident("pub");
        if t.ident("use") && item_start {
            let end = toks[i..]
                .iter()
                .position(|t| t.is(";"))
                .map_or(usize::MAX, |k| toks[i + k].end);
            out.push((t.start, end));
        }
    }
    out
}

fn inside(pos: usize, ranges: &[(usize, usize)]) -> bool {
    ranges.iter().any(|&(a, b)| a <= pos && pos < b)
}

/// The Korean constants `const NAME: T = "…";` outside the test ranges, as (name, the
/// literal's start).
fn korean_defs<'a>(toks: &[Token<'a>], tests: &[(usize, usize)]) -> Vec<(&'a str, usize)> {
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if !(t.ident("const") || t.ident("static")) || inside(t.start, tests) {
            continue;
        }
        let Some(name) = toks.get(i + 1).filter(|t| t.kind == Kind::Ident) else {
            continue;
        };
        let Some(j) = toks[i + 2..]
            .iter()
            .position(|t| t.is("=") || t.is(";") || t.is("{"))
            .map(|k| i + 2 + k)
        else {
            continue;
        };
        if toks[j].is("=")
            && toks
                .get(j + 1)
                .is_some_and(|t| t.kind == Kind::Str && hangul(t.text))
            && toks.get(j + 2).is_some_and(|t| t.is(";"))
        {
            out.push((name.text, toks[j + 1].start));
        }
    }
    out
}

/// The first token of the path `a::b::token` ends with.
fn path_start(toks: &[Token<'_>], i: usize) -> usize {
    let mut j = i;
    while j >= 3 && toks[j - 1].is(":") && toks[j - 2].is(":") && toks[j - 3].kind == Kind::Ident {
        j -= 3;
    }
    j
}

/// Words a person reads in English: not empty, no Hangul, not an id.
fn english(text: &str) -> bool {
    let id = text
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.:/-".contains(c))
        && text.chars().any(|c| "_.:/-".contains(c));
    !text.is_empty() && !hangul(text) && !id
}

/// The token is the operand after `, ` that follows an English literal (with any `.name()`
/// calls on it).
fn paired_before(toks: &[Token<'_>], i: usize) -> bool {
    let j = path_start(toks, i);
    if !(j >= 2 && toks[j - 1].is(",")) {
        return false;
    }
    let mut k = j - 2;
    while k >= 3
        && toks[k].is(")")
        && toks[k - 1].is("(")
        && toks[k - 2].kind == Kind::Ident
        && toks[k - 3].is(".")
    {
        k -= 4;
    }
    toks[k].kind == Kind::Str && english(toks[k].text)
}

/// The first argument of the same `Menu::new(…)` on which `.with_english("…")` is called.
fn menu_title_has_english(toks: &[Token<'_>], i: usize) -> bool {
    let first = path_start(toks, i);
    let [menu, colon1, colon2, new, open] = &toks[first.saturating_sub(5)..first] else {
        return false;
    };
    if !(menu.ident("Menu")
        && colon1.is(":")
        && colon2.is(":")
        && new.ident("new")
        && open.is("(")
        && toks.get(i + 1).is_some_and(|t| t.is(",")))
    {
        return false;
    }
    let end = group_end(toks, first - 1, ("(", ")"));
    let Some([dot, method, open, title, close]) = toks.get(end + 1..end + 6) else {
        return false;
    };
    dot.is(".")
        && method.ident("with_english")
        && open.is("(")
        && title.kind == Kind::Str
        && english(title.text.trim())
        && close.is(")")
}

/// The token is the value of `field:` in braces that also set `english_field:` (for the field
/// `korean:`, `english:`) to an English literal or a call or name.
fn sibling_english(toks: &[Token<'_>], i: usize) -> bool {
    let j = path_start(toks, i);
    if !(j >= 2
        && toks[j - 1].is(":")
        && toks[j - 2].kind == Kind::Ident
        && (j < 3 || !toks[j - 3].is(":")))
    {
        return false;
    }
    let field = match toks[j - 2].text {
        "korean" => "english".to_owned(),
        name => format!("english_{name}"),
    };
    let mut depth = 0usize;
    let mut k = j.saturating_sub(3);
    let open = loop {
        let t = toks[k];
        if [")", "]", "}"].iter().any(|p| t.is(p)) {
            depth += 1;
        } else if ["(", "[", "{"].iter().any(|p| t.is(p)) {
            if depth == 0 {
                break Some(k);
            }
            depth -= 1;
        }
        if k == 0 {
            break None;
        }
        k -= 1;
    };
    let Some(open) = open.filter(|&k| toks[k].is("{")) else {
        return false;
    };
    let mut depth = 0usize;
    for m in open + 1..toks.len() {
        let t = toks[m];
        if ["(", "[", "{"].iter().any(|p| t.is(p)) {
            depth += 1;
        } else if [")", "]", "}"].iter().any(|p| t.is(p)) {
            if depth == 0 {
                return false;
            }
            depth -= 1;
        } else if depth == 0 && t.ident(&field) && toks.get(m + 1).is_some_and(|t| t.is(":")) {
            return toks.get(m + 2).is_some_and(|v| {
                (v.kind == Kind::Str && !hangul(v.text)) || v.kind == Kind::Ident
            });
        }
    }
    false
}

/// A product source file, read.
struct Source {
    path: PathBuf,
    text: String,
}

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crates folder")
        .to_path_buf()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The files of `crate_name/src` that the product builds: those of modules gated on `test` or
/// the `fixtures` feature are left out.
fn product_sources(crate_name: &str) -> Vec<Source> {
    let root = crates_dir().join(crate_name).join("src");
    let mut paths = Vec::new();
    rust_files(&root, &mut paths);
    let read: Vec<Source> = paths
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            Source { path, text }
        })
        .collect();
    let mut left_out: Vec<PathBuf> = Vec::new();
    for source in &read {
        let dir = source.path.parent().expect("a source folder");
        let stem = source
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let sub = if ["lib", "main", "mod"].contains(&stem) {
            dir.to_path_buf()
        } else {
            dir.join(stem)
        };
        for gate in gated(&tokens(&source.text)) {
            match (gate.path, gate.module) {
                (Some(path), _) => left_out.push(dir.join(path)),
                (None, Some(name)) => {
                    left_out.push(sub.join(format!("{name}.rs")));
                    left_out.push(sub.join(name));
                }
                (None, None) => {}
            }
        }
    }
    read.into_iter()
        .filter(|source| !left_out.iter().any(|gone| source.path.starts_with(gone)))
        .collect()
}

/// One literal or constant use with no English beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Finding {
    file: String,
    line: usize,
    text: String,
}

/// What `text` (the file `file`) shows in one language only; `korean` holds the names of the
/// Korean constants of every crate.
fn scan(file: &str, text: &str, korean: &HashSet<String>) -> Vec<Finding> {
    let toks = tokens(text);
    let tests: Vec<(usize, usize)> = gated(&toks).iter().map(|g| (g.start, g.end)).collect();
    let used = uses(&toks);
    let defs: HashSet<usize> = korean_defs(&toks, &tests)
        .into_iter()
        .map(|(_, at)| at)
        .collect();
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if inside(t.start, &tests) {
            continue;
        }
        let listed = match t.kind {
            Kind::Str | Kind::Char if hangul(t.text) => {
                !(paired_before(&toks, i)
                    || menu_title_has_english(&toks, i)
                    || sibling_english(&toks, i)
                    || defs.contains(&t.start))
            }
            Kind::Ident if korean.contains(t.text) => {
                !(inside(t.start, &used)
                    || (i >= 1 && (toks[i - 1].ident("const") || toks[i - 1].ident("static")))
                    || paired_before(&toks, i)
                    || menu_title_has_english(&toks, i)
                    || sibling_english(&toks, i))
            }
            _ => false,
        };
        if listed {
            out.push(Finding {
                file: file.to_owned(),
                line: t.line,
                text: t.text.chars().take(80).collect(),
            });
        }
    }
    out
}

/// The token `i` ends a path whose segment before it ends in `Language`
/// (`hbs_ui::UiLanguage::Korean`, `crate::Language::English`).
fn language_path(toks: &[Token<'_>], i: usize, variant: &str) -> bool {
    i >= 3
        && toks[i].ident(variant)
        && toks[i - 1].is(":")
        && toks[i - 2].is(":")
        && toks[i - 3].kind == Kind::Ident
        && toks[i - 3].text.ends_with("Language")
}

/// The tokens `at` and `at + 1` are the two characters of `op` (`=>`, `==`, `!=`).
fn operator(toks: &[Token<'_>], at: usize, op: &str) -> bool {
    let mut chars = op.chars();
    let (Some(first), Some(second)) = (chars.next(), chars.next()) else {
        return false;
    };
    toks.get(at)
        .is_some_and(|t| t.kind == Kind::Punct && t.text.starts_with(first))
        && toks
            .get(at + 1)
            .is_some_and(|t| t.kind == Kind::Punct && t.text.starts_with(second))
        && toks[at].end == toks[at + 1].start
}

/// The token before `j` closes `X::Korean =>` or `X::Korean => {`: what starts at `j` is the
/// arm of a Korean pattern.
fn after_korean_arm(toks: &[Token<'_>], j: usize) -> bool {
    let arrow = if j >= 1 && toks[j - 1].is("{") {
        j - 1
    } else {
        j
    };
    arrow >= 3 && operator(toks, arrow - 2, "=>") && toks[arrow - 3].ident("Korean")
}

/// The `Korean` token `i` (a language path) chooses Korean: it is not a pattern, a comparison,
/// the second of a pair after its English, or the arm of a Korean pattern.
fn chooses_korean(toks: &[Token<'_>], i: usize) -> bool {
    let j = path_start(toks, i);
    let pattern = operator(toks, i + 1, "=>")
        || toks.get(i + 1).is_some_and(|t| t.is("|"))
        || (j >= 1 && toks[j - 1].is("|") && !(j >= 2 && toks[j - 2].is("|")));
    let compared = (j >= 2 && (operator(toks, j - 2, "==") || operator(toks, j - 2, "!=")))
        || operator(toks, i + 1, "==")
        || operator(toks, i + 1, "!=");
    let paired = j >= 2 && toks[j - 1].is(",") && language_path(toks, j - 2, "English");
    !(pattern || compared || paired || after_korean_arm(toks, j))
}

/// The closure at `i` answers its second argument, the Korean of a pair of labels: `|_, ko| ko`,
/// `|_en, korean| korean`. The pair's halves are named `en` and `ko` (or `english` and
/// `korean`) in these crates; a closure that answers another second argument (`|_, cx| cx`)
/// chooses no language.
fn second_of_pair(toks: &[Token<'_>], i: usize) -> bool {
    let at = |k: usize| toks.get(i + k);
    let korean = |t: &Token<'_>| t.kind == Kind::Ident && ["ko", "korean"].contains(&t.text);
    at(0).is_some_and(|t| t.is("|"))
        && at(1).is_some_and(|t| t.kind == Kind::Ident && t.text.starts_with('_'))
        && at(2).is_some_and(|t| t.is(","))
        && at(3).is_some_and(korean)
        && at(4).is_some_and(|t| t.is("|"))
        && at(5).is_some_and(|t| t.kind == Kind::Ident && Some(t.text) == at(3).map(|a| a.text))
}

/// What `text` (the file `file`) chooses Korean in by default (the second rule, S7-LANG4).
fn korean_choices(file: &str, text: &str) -> Vec<Finding> {
    let toks = tokens(text);
    let tests: Vec<(usize, usize)> = gated(&toks).iter().map(|g| (g.start, g.end)).collect();
    let used = uses(&toks);
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if inside(t.start, &tests) {
            continue;
        }
        let listed = if t.ident("Korean") && inside(t.start, &used) {
            true
        } else if language_path(&toks, i, "Korean") {
            chooses_korean(&toks, i)
        } else {
            second_of_pair(&toks, i) && !after_korean_arm(&toks, i)
        };
        if listed {
            let shown = if t.is("|") {
                &text[t.start..toks.get(i + 5).map_or(t.end, |last| last.end)]
            } else {
                &text[toks[path_start(&toks, i)].start..t.end]
            };
            out.push(Finding {
                file: file.to_owned(),
                line: t.line,
                text: shown.chars().take(80).collect(),
            });
        }
    }
    out
}

/// The start of the receiver of a member, including paths and method arguments so
/// `a.phrase(x).english` can pair only with the same `a.phrase(x).korean`.
fn member_start(toks: &[Token<'_>], i: usize) -> usize {
    let mut j = i;
    while j >= 2 && toks[j - 1].is(".") {
        let mut head = j - 2;
        if toks[head].is(")") {
            let mut depth = 1;
            while head > 0 && depth > 0 {
                head -= 1;
                if toks[head].is(")") {
                    depth += 1;
                } else if toks[head].is("(") {
                    depth -= 1;
                }
            }
            if depth != 0 || head == 0 || toks[head - 1].kind != Kind::Ident {
                break;
            }
            head -= 1;
        }
        if toks[head].kind != Kind::Ident {
            break;
        }
        j = path_start(toks, head);
    }
    j
}

/// The member `korean` at `i` is read on its own: it is not the operand after a `….english`
/// operand (`select(t.english, t.korean)`, `(t.english, t.korean)`) nor the value of a field
/// `korean:` whose braces set `english:` (third rule).
fn korean_member_alone(toks: &[Token<'_>], i: usize) -> bool {
    if !(i >= 1 && toks[i].ident("korean") && toks[i - 1].is(".")) {
        return false;
    }
    if toks.get(i + 1).is_some_and(|t| t.is(":")) || toks.get(i + 1).is_some_and(|t| t.is("(")) {
        return false;
    }
    let j = member_start(toks, i);
    // The same value's `english` read within the 40 tokens around: the two halves go on
    // together (`lang.select(t.english, t.korean)`, `[t.english.into(), t.korean.into()]`).
    let Some(base) = toks.get(j..i - 1) else {
        // An unrecognized receiver still reads a Korean member.
        return true;
    };
    let mut near = i.saturating_sub(40)..(i + 40).min(toks.len());
    let english_near = near.any(|k| {
        toks[k].ident("english")
            && k >= 1
            && toks[k - 1].is(".")
            && toks.get(member_start(toks, k)..k - 1).is_some_and(|other| {
                other.len() == base.len()
                    && other
                        .iter()
                        .zip(base)
                        .all(|(a, b)| a.kind == b.kind && a.text == b.text)
            })
    });
    !(english_near || sibling_english(toks, j) || after_korean_arm(toks, j))
}

/// The token ranges the third rule does not read: the bodies of `fn fmt` (a type's own
/// `Display`, which the second rule reads), and the messages of `panic!`, `unreachable!`,
/// `assert!`, `assert_eq!` and `.expect(`, which are no screen text.
fn not_shown(toks: &[Token<'_>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let open = if t.ident("fn") && toks.get(i + 1).is_some_and(|n| n.ident("fmt")) {
            (i + 2..toks.len()).find(|&k| toks[k].is("{"))
        } else if [
            "panic",
            "unreachable",
            "assert",
            "assert_eq",
            "debug_assert",
        ]
        .iter()
        .any(|name| t.ident(name))
            && toks.get(i + 1).is_some_and(|n| n.is("!"))
            && toks.get(i + 2).is_some_and(|n| n.is("("))
        {
            Some(i + 2)
        } else if t.ident("expect")
            && i >= 1
            && toks[i - 1].is(".")
            && toks.get(i + 1).is_some_and(|n| n.is("("))
        {
            Some(i + 1)
        } else {
            None
        };
        let Some(open) = open else { continue };
        let pair = if toks[open].is("{") {
            ("{", "}")
        } else {
            ("(", ")")
        };
        let close = group_end(toks, open, pair);
        out.push((
            toks[open].start,
            toks.get(close).map_or(usize::MAX, |c| c.end),
        ));
    }
    out
}

/// The value named `name` at `i` was bound just before in the window's language: a `let name
/// = …` within the 80 tokens before `i` that calls `message_in`, `text_in`, `notice_text`,
/// `label`, `reason_in` or `ui_format`.
fn rebound_in_language(toks: &[Token<'_>], i: usize, name: &str) -> bool {
    let from = i.saturating_sub(80);
    (from..i).rev().any(|k| {
        toks[k].ident("let")
            && toks.get(k + 1).is_some_and(|t| t.ident(name))
            && toks.get(k + 2).is_some_and(|t| t.is("="))
            && toks
                .get(k + 3..i)
                .unwrap_or_default()
                .iter()
                .take_while(|t| !t.is(";"))
                .any(|t| {
                    [
                        "message_in",
                        "text_in",
                        "notice_text",
                        "label",
                        "reason_in",
                        "ui_format",
                    ]
                    .iter()
                    .any(|call| t.ident(call))
                })
    })
}

/// The names of values whose `Display` the third rule lists.
const SHOWN_NAMES: [&str; 3] = ["e", "err", "error"];

/// The literal at `i` is a format string that shows one of `SHOWN_NAMES` with its `Display`
/// (`{e}`, `{error}`; not `{e:?}`), not bound just before in the window's language.
fn shows_display(toks: &[Token<'_>], i: usize) -> bool {
    let t = &toks[i];
    t.kind == Kind::Str
        && SHOWN_NAMES.iter().any(|name| {
            t.text.contains(&format!("{{{name}}}")) && !rebound_in_language(toks, i, name)
        })
}

/// The token at `i` is `name.to_string()` for one of `SHOWN_NAMES`.
fn calls_to_string(toks: &[Token<'_>], i: usize) -> bool {
    SHOWN_NAMES
        .iter()
        .any(|name| toks[i].ident(name) && !rebound_in_language(toks, i, name))
        && (i == 0 || !toks[i - 1].is("."))
        && toks.get(i + 1).is_some_and(|t| t.is("."))
        && toks.get(i + 2).is_some_and(|t| t.ident("to_string"))
        && toks.get(i + 3).is_some_and(|t| t.is("("))
}

/// What `text` (the file `file`) shows in one language by the two shapes of the third rule.
fn one_sided(file: &str, text: &str) -> Vec<Finding> {
    let toks = tokens(text);
    let mut skipped: Vec<(usize, usize)> = gated(&toks).iter().map(|g| (g.start, g.end)).collect();
    skipped.extend(not_shown(&toks));
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if inside(t.start, &skipped) {
            continue;
        }
        let listed =
            korean_member_alone(&toks, i) || shows_display(&toks, i) || calls_to_string(&toks, i);
        if listed {
            let start = if t.kind == Kind::Ident {
                toks[member_start(&toks, i)].start
            } else {
                t.start
            };
            let end = if calls_to_string(&toks, i) {
                toks.get(i + 4).map_or(t.end, |close| close.end)
            } else {
                t.end
            };
            let shown = text.get(start..end).unwrap_or(t.text);
            out.push(Finding {
                file: file.to_owned(),
                line: t.line,
                text: shown.chars().take(80).collect(),
            });
        }
    }
    out
}

/// The product sources of every crate, and the names of their Korean constants.
struct Tree {
    scanned: Vec<(String, Source)>,
    korean: HashSet<String>,
}

fn tree() -> &'static Tree {
    static TREE: OnceLock<Tree> = OnceLock::new();
    TREE.get_or_init(|| {
        let mut names: Vec<String> = std::fs::read_dir(crates_dir())
            .expect("the crates folder")
            .map(|entry| entry.expect("a crate folder").path())
            .filter(|path| path.join("src").is_dir())
            .filter_map(|path| path.file_name().and_then(|n| n.to_str()).map(str::to_owned))
            .collect();
        names.sort();
        assert!(SCANNED.iter().all(|name| names.iter().any(|n| n == name)));
        let mut korean = HashSet::new();
        let mut scanned = Vec::new();
        for name in names {
            for source in product_sources(&name) {
                let toks = tokens(&source.text);
                let tests: Vec<(usize, usize)> =
                    gated(&toks).iter().map(|g| (g.start, g.end)).collect();
                korean.extend(
                    korean_defs(&toks, &tests)
                        .into_iter()
                        .map(|(n, _)| n.to_owned()),
                );
                if SCANNED.contains(&name.as_str()) {
                    scanned.push((name.clone(), source));
                }
            }
        }
        Tree { scanned, korean }
    })
}

fn relative(source: &Source) -> String {
    source
        .path
        .strip_prefix(crates_dir())
        .unwrap_or(&source.path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Catches screen text in one language only in the scanned crates: a Korean literal or
/// constant with no English beside it (ACC-7.5, the device of decisions 84.5).
#[test]
fn the_screen_crates_show_no_text_in_korean_only() {
    let tree = tree();
    assert!(tree.scanned.len() > 100, "{} files", tree.scanned.len());
    let found: Vec<Finding> = tree
        .scanned
        .iter()
        .flat_map(|(_, source)| scan(&relative(source), &source.text, &tree.korean))
        .collect();
    assert!(
        found.is_empty(),
        "text in Korean only:\n{}",
        found
            .iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line, f.text))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn a_menu_title_needs_english_on_its_own_menu() {
    for (source, missing) in [
        (
            r#"hbs_ui::menu::Menu::new("내보내기", items(), cx).with_english("Export")"#,
            vec![],
        ),
        (
            r#"Menu::new("내보내기", items, cx); other.with_english("Export")"#,
            vec!["내보내기"],
        ),
        (
            r#"Menu::new("내보내기", items.with_english("Entries"), cx)"#,
            vec!["내보내기"],
        ),
        (
            r#"Menu::new("내보내기", items, cx).with_english("")"#,
            vec!["내보내기"],
        ),
        (
            r#"Menu::new("내보내기", items, cx).with_english("  ")"#,
            vec!["내보내기"],
        ),
        (
            r#"Menu::new("내보내기", item("기록"), cx).with_english("Export")"#,
            vec!["기록"],
        ),
    ] {
        let found = scan("view.rs", source, &HashSet::new());
        assert_eq!(
            found.iter().map(|f| f.text.as_str()).collect::<Vec<_>>(),
            missing,
            "{source}"
        );
    }
}

/// The places of the third rule whose value is the operating system's, the standard library's
/// or gpui's text, which the screen shows as it is (`ux.md` 1: "시스템의 글"), or the kit's
/// own words already made in the window's language, as `(file, text as listed, reason)`. The one
/// place that was neither (`hbs_workspace/src/registry.rs`, the English `Display` of the project
/// file's exceeded input limit, held by package FU-GB) is gone: package FU-LANG keeps the limit
/// as its value and words it in the window's language.
const SYSTEM_TEXT: [(&str, &str, &str); 28] = [
    (
        "hbs_ui/src/editor/element.rs",
        "error.to_string()",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/editor/element.rs",
        "\"Editor text could not be drawn: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/editor/element.rs",
        "\"편집기 글자 그리기 실패: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/input_keymap.rs",
        "error.to_string()",
        "gpui's keystroke parse error (a passing key)",
    ),
    (
        "hbs_ui/src/input_keymap.rs",
        "error.to_string()",
        "gpui's keystroke parse error (a protection binding)",
    ),
    (
        "hbs_ui/src/text_area.rs",
        "error.to_string()",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/text_area.rs",
        "\"Input text could not be drawn: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/text_area.rs",
        "\"입력창 글자 그리기 실패: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/text_input.rs",
        "\"Input text could not be drawn: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_ui/src/text_input.rs",
        "\"입력창 글자 그리기 실패: {error}\"",
        "gpui's paint error",
    ),
    (
        "hbs_runs/src/reviewed_input.rs",
        "error.to_string()",
        "the operating system's I/O error of the record of accepted changes",
    ),
    (
        "hbs_runs/src/reviewed_input.rs",
        "e.to_string()",
        "the operating system's I/O error of the record of accepted changes",
    ),
    (
        "hbs_view_command/src/author.rs",
        "e.to_string()",
        "the kit's render failure, made in the window's language",
    ),
    (
        "hbs_view_results/src/view/export.rs",
        "error.to_string()",
        "gpui's path window error (FX-RES, the export's file)",
    ),
    (
        "hbs_view_results/src/view/export.rs",
        "\"Export failed · system path dialog · {error}\"",
        "gpui's path window error (FX-RES, the export's file)",
    ),
    (
        "hbs_view_results/src/view/export.rs",
        "\"내보내기 실패 · 시스템 경로 창 · {error}\"",
        "gpui's path window error (FX-RES, the export's file)",
    ),
    (
        "hbs_view_packs/src/manager.rs",
        "error.to_string()",
        "gpui's path window error (PKX, the pack manager's browse)",
    ),
    (
        "hbs_view_packs/src/manager.rs",
        "\"System path dialog · {error}\"",
        "gpui's path window error (PKX, the pack manager's browse)",
    ),
    (
        "hbs_view_packs/src/manager.rs",
        "\"시스템 경로 창 · {error}\"",
        "gpui's path window error (PKX, the pack manager's browse)",
    ),
    (
        "hbs_workspace/src/bench_setup.rs",
        "e.to_string()",
        "std's formatting error of the TOML writer",
    ),
    (
        "hbs_workspace/src/disk.rs",
        "error.to_string()",
        "the operating system's I/O error",
    ),
    (
        "hbs_workspace/src/example.rs",
        "\"{} · {e}\"",
        "the operating system's I/O error",
    ),
    (
        "hbs_workspace/src/example.rs",
        "\"{} · {error}\"",
        "the operating system's I/O error",
    ),
    (
        "hbs_workspace/src/scenario_file.rs",
        "e.to_string()",
        "the operating system's I/O error",
    ),
    (
        "hbs_workspace/src/settings.rs",
        "error.to_string()",
        "std's UTF-8 error",
    ),
    (
        "hbs_workspace/src/keymap.rs",
        "error.to_string()",
        "the standard library's UTF-8 error of the key file (package KEY-G1)",
    ),
    (
        "hbstudio/src/assembly_commands.rs",
        "error.to_string()",
        "gpui's path window error",
    ),
    (
        "hbstudio/src/assembly_test_file.rs",
        "e.to_string()",
        "gpui's path window error",
    ),
];

/// More places of the third rule that are the system's text, in the files of the assembly.
const SYSTEM_TEXT_ASSEMBLY: [(&str, &str, &str); 6] = [
    (
        "hbstudio/src/assembly_assist.rs",
        "e.to_string()",
        "the kit's render failure of the conversation's input, made in the window's language",
    ),
    (
        "hbstudio/src/assembly_welcome.rs",
        "e.to_string()",
        "gpui's path window error",
    ),
    (
        "hbstudio/src/assembly_window.rs",
        "error.to_string()",
        "gpui's window error",
    ),
    (
        "hbstudio/src/assembly_operate_paths.rs",
        "error.to_string()",
        "the operating system's text of a path it could not resolve (contract 59, 4.4 (a))",
    ),
    (
        "hbstudio/src/assembly_operate_act.rs",
        "error.to_string()",
        "the operating system's \"not found\" of an import's source that is not there, as its read says it (contract 59, 4.4; judgment J85)",
    ),
    (
        "hbstudio/src/main.rs",
        "\"{EXECUTABLE_UNKNOWN}: {error}\"",
        "the operating system's error, before any window",
    ),
];

/// Every listed place of the third rule: the system's text. The places FX-UI1b left to the
/// packages of other files (`LEFT_TO_OTHERS`) were fixed by FX-UI2d and are no longer listed.
fn third_rule_listed() -> impl Iterator<Item = (&'static str, &'static str)> {
    SYSTEM_TEXT
        .into_iter()
        .chain(SYSTEM_TEXT_ASSEMBLY)
        .map(|(file, text, _)| (file, text))
}

/// Catches the Korean half of a pair read on its own and the `Display` of a value of unknown
/// language in the scanned crates (third rule, the board's follow-up of FX-UI1b). Before
/// FX-UI1b the detector saw neither shape.
#[test]
fn the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language() {
    let tree = tree();
    let found: Vec<Finding> = tree
        .scanned
        .iter()
        .flat_map(|(_, source)| one_sided(&relative(source), &source.text))
        .filter(|f| !third_rule_listed().any(|(file, text)| f.file == file && f.text == text))
        .collect();
    assert!(
        found.is_empty(),
        "one language by the third rule:\n{}",
        found
            .iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line, f.text))
            .collect::<Vec<_>>()
            .join("\n")
    );
    // Every place listed is still found where it stands.
    for (file, text) in third_rule_listed() {
        let (_, source) = tree
            .scanned
            .iter()
            .find(|(_, source)| relative(source) == file)
            .unwrap_or_else(|| panic!("{file} is not scanned"));
        assert!(
            one_sided(file, &source.text).iter().any(|f| f.text == text),
            "{file}: {text} is no longer there"
        );
    }
}

/// Catches a third rule that lists a pair, a field pair or Debug, or leaves out a Korean half
/// read alone or a `Display` of an error, on hand-written lines.
#[test]
fn the_detector_reads_halves_and_displays() {
    let cases = [
        ("fn f(t: P) -> &str { t.korean }", 1),
        ("fn f() { show(StatusWord::Running.phrase().korean) }", 1),
        (
            "fn f() { show(StatusWord::Running.phrase().english, StatusWord::Running.phrase().korean) }",
            0,
        ),
        (
            "fn f() { show(Old::Running.phrase().english, New::Running.phrase().korean) }",
            1,
        ),
        (
            "fn f(t: P) { show(t.words(key(a)).english, t.words(key(b)).korean) }",
            1,
        ),
        ("fn f(ts: Ps) { show(ts[index].korean) }", 1),
        (
            "fn f(t: P) -> Command { Command::new(id, t.korean, run) }",
            1,
        ),
        (
            "fn f(l: L, t: P) -> &str { l.select(t.english, t.korean) }",
            0,
        ),
        ("fn f(t: P) -> (&str, &str) { (t.english, t.korean) }", 0),
        (
            "fn f(t: P) -> Q { Q { english: t.english, korean: t.korean } }",
            0,
        ),
        ("fn f(e: E) -> String { format!(\"failed: {e}\") }", 1),
        ("fn f(e: E) -> String { e.to_string() }", 1),
        ("fn f(e: E) -> String { format!(\"failed: {e:?}\") }", 0),
        ("fn f(e: E, l: L) -> String { e.message_in(l) }", 0),
    ];
    for (line, listed) in cases {
        assert_eq!(one_sided("case.rs", line).len(), listed, "{line}");
    }
}

/// One place put back to its Korean-only text: the file, the paired text as it stands and the
/// Korean-only text it had. The first nine are places of S7-LANG2's table; then one place of
/// each crate S7-LANG3 added to `SCANNED`, in its order.
const REVERTED: [(&str, &str, &str); 23] = [
    (
        "hbstudio/src/assembly_register.rs",
        r#"bilingual("Source", "원문")?"#,
        r#"line("원문")?"#,
    ),
    (
        "hbstudio/src/assembly_register.rs",
        r#"hbs_ui::UiPhrase::new("No matching files", "일치하는 파일 없음")"#,
        r#""일치하는 파일 없음""#,
    ),
    (
        "hbs_ui/src/editor/mod.rs",
        r#"UiPhrase::new("Searching", "찾는 중")"#,
        r#""찾는 중""#,
    ),
    (
        "hbs_ui/src/tabs.rs",
        r#"UiPhrase::new("No tabs", "탭 없음")"#,
        r#""탭 없음""#,
    ),
    (
        "hbs_ui/src/combobox.rs",
        r#"crate::UiPhrase::new("No candidates", "후보 없음")"#,
        r#""후보 없음""#,
    ),
    (
        "hbs_view_settings/src/view.rs",
        r#"style.language.label("Make safe", "안전 상태로")"#,
        r#""안전 상태로""#,
    ),
    (
        "hbstudio/src/assembly_stage5.rs",
        r#"unavailable("no source test tab", "원문 테스트 탭 없음")"#,
        r#"unavailable("원문 테스트 탭 없음")"#,
    ),
    (
        "hbstudio/src/assembly_welcome.rs",
        r#"hbs_ui::UiPhrase::new(
                "Choose a folder for the new example project",
                "새 예제 프로젝트를 만들 폴더 선택",
            )"#,
        r#""새 예제 프로젝트를 만들 폴더 선택""#,
    ),
    (
        "hbs_shell/src/shell.rs",
        r#""Layout restore error: {} · Default layout","#,
        "",
    ),
    (
        "hbs_workspace/src/setup_write.rs",
        r#"lang.label("Before writing", "작성 전")"#,
        r#""작성 전""#,
    ),
    (
        "hbs_station/src/monitor.rs",
        r#"fail("no manual session limit", "수동 세션 한계 없음")"#,
        r#"fail("수동 세션 한계 없음")"#,
    ),
    (
        "hbs_runs/src/lib.rs",
        r#"lang.label("no active run", "진행 중인 실행 없음")"#,
        r#""진행 중인 실행 없음""#,
    ),
    (
        "hbs_assist/src/display.rs",
        r#"Caption::new("Permission", "권한")"#,
        r#"Caption::new("권한")"#,
    ),
    (
        "hbs_view_command/src/author.rs",
        r#"lang.label("Units", "단위")"#,
        r#""단위""#,
    ),
    (
        "hbs_view_conversation/src/chip_strip.rs",
        r#"lang.label("Base revision", "기준 판")"#,
        r#"lang.label("기준 판")"#,
    ),
    (
        "hbs_view_diagram/src/timeline.rs",
        r#""Resource from start to stop","#,
        "",
    ),
    (
        "hbs_view_dut/src/lib.rs",
        r#".label("Unit dimension mismatch", "단위 차원이 다름")"#,
        r#".label("단위 차원이 다름")"#,
    ),
    (
        "hbs_view_explorer/src/rows.rs",
        r#"lang.label("Based on saved contents", EXPLORER_SAVED_BYTES)"#,
        "EXPLORER_SAVED_BYTES",
    ),
    (
        "hbs_view_packs/src/lib.rs",
        r#"lang.label("Project", "프로젝트")"#,
        r#""프로젝트""#,
    ),
    (
        "hbs_view_problems/src/labels.rs",
        r#"(CheckLayer::Text, "Text", "텍스트")"#,
        r#"(CheckLayer::Text, "텍스트")"#,
    ),
    (
        "hbs_view_results/src/view/playback.rs",
        r#"lang.label("Source line", "원본 줄")"#,
        r#""원본 줄""#,
    ),
    (
        "hbs_view_review/src/lib.rs",
        r#"lang.label("the document changed", "원문이 바뀜")"#,
        r#""원문이 바뀜""#,
    ),
    (
        "hbs_view_steps/src/move_card.rs",
        r#"lang.label("No neighboring card to move", "옮길 이웃 카드가 없음")"#,
        r#""옮길 이웃 카드가 없음""#,
    ),
];

/// Catches a list of scanned crates that falls behind the crates that make screen text: a crate
/// with gpui among its product dependencies (a model or UI crate, AGENTS 5) that is not in
/// `SCANNED`, or a listed crate that has none.
#[test]
fn the_scanned_crates_are_the_crates_that_depend_on_gpui() {
    let mut screen: Vec<String> = std::fs::read_dir(crates_dir())
        .expect("the crates folder")
        .map(|entry| entry.expect("a crate folder").path())
        .filter(|path| path.join("src").is_dir())
        .filter(|path| {
            let manifest = std::fs::read_to_string(path.join("Cargo.toml"))
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            product_dependencies(&manifest).contains(&"gpui")
        })
        .filter_map(|path| path.file_name().and_then(|n| n.to_str()).map(str::to_owned))
        .collect();
    screen.sort();
    let mut scanned: Vec<String> = SCANNED.iter().map(|name| (*name).to_owned()).collect();
    scanned.sort();
    assert_eq!(scanned, screen);
}

/// The names of the `[dependencies]` table of a manifest: the keys of its lines, before `.` or
/// ` ` or `=`.
fn product_dependencies(manifest: &str) -> Vec<&str> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[dependencies]";
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let end = line.find(['.', ' ', '=']).unwrap_or(line.len());
        out.push(&line[..end]);
    }
    out
}

/// Catches a detector that does not see a place put back to Korean only, in every crate it
/// scans for S7-LANG2 or S7-LANG3: with each reverted text alone in an otherwise unchanged tree,
/// the crate of that file has a listed line (the literal itself, or a use of the constant it now
/// initializes). Every crate S7-LANG3 added has its place here.
#[test]
fn the_detector_lists_a_table_place_put_back_to_korean_only() {
    let tree = tree();
    for added in &SCANNED[9..] {
        assert!(
            REVERTED
                .iter()
                .any(|(file, _, _)| file.split('/').next() == Some(*added)),
            "{added} has no place put back to Korean only"
        );
    }
    for (file, paired, reverted) in REVERTED {
        let (crate_name, source) = tree
            .scanned
            .iter()
            .find(|(_, source)| relative(source) == file)
            .unwrap_or_else(|| panic!("{file} is not scanned"));
        assert_eq!(source.text.matches(paired).count(), 1, "{file}: {paired}");
        let mutated = source.text.replacen(paired, reverted, 1);
        let mut korean = tree.korean.clone();
        let toks = tokens(&mutated);
        let tests: Vec<(usize, usize)> = gated(&toks).iter().map(|g| (g.start, g.end)).collect();
        korean.extend(
            korean_defs(&toks, &tests)
                .into_iter()
                .map(|(n, _)| n.to_owned()),
        );
        let found: Vec<Finding> = tree
            .scanned
            .iter()
            .filter(|(name, _)| name == crate_name)
            .flat_map(|(_, other)| {
                let text = if other.path == source.path {
                    mutated.as_str()
                } else {
                    other.text.as_str()
                };
                scan(&relative(other), text, &korean)
            })
            .collect();
        assert!(!found.is_empty(), "{file}: {reverted} is not listed");
    }
}

/// Catches a detector that lists a pair, leaves out a Korean-only literal, or reads an id as
/// English, on hand-written lines.
#[test]
fn the_detector_reads_pairs_ids_tests_and_fields() {
    let korean = HashSet::from(["NAME_KO".to_owned()]);
    let cases: [(&str, usize); 15] = [
        (r#"fn f() { label("Find", "찾기"); }"#, 0),
        (r#"fn f() { label("찾기"); }"#, 1),
        (
            r#"fn f() { ui_format!(lang, "{n} more", "외 {n}개", n); }"#,
            0,
        ),
        (r#"fn f() { pair("tab-in-indent", "들여쓰기"); }"#, 1),
        (r#"fn f() { pair("", "들여쓰기"); }"#, 1),
        (r#"fn f() { x("Done".into(), "끝".into()); }"#, 0),
        (
            r#"const NAME_KO: &str = "이름"; fn f() { show(NAME_KO); }"#,
            1,
        ),
        (
            r#"const NAME_KO: &str = "이름"; fn f() { label("Name", NAME_KO); }"#,
            0,
        ),
        (
            r#"use a::NAME_KO; fn f() { label("Name", a::NAME_KO); }"#,
            0,
        ),
        (
            r#"fn f() { S { english_title: "Run", title: "실행" }; }"#,
            0,
        ),
        (r#"#[cfg(test)] mod tests { fn t() { show("시험"); } }"#, 0),
        (
            r#"fn f() { LocalizedText { english: "Saved".into(), korean: "저장됨".into() }; }"#,
            0,
        ),
        (
            r#"fn f() { LocalizedText { korean: "저장됨".into() }; }"#,
            1,
        ),
        (r#"fn f() { S { title: "실행", korean: "끝".into() }; }"#, 2),
        ("fn f() { let c = '가'; let s = r#\"원문\"#; }", 2),
    ];
    for (code, listed) in cases {
        assert_eq!(scan("case.rs", code, &korean).len(), listed, "{code}");
    }
}

/// Catches a default that chooses Korean whatever the window's language, in the scanned crates:
/// a `…Language::Korean` value, a closure `|_, ko| ko` or an import of `Korean` in product
/// source (the second rule, S7-LANG4).
#[test]
fn the_screen_crates_choose_no_korean_by_default() {
    let tree = tree();
    let found: Vec<Finding> = tree
        .scanned
        .iter()
        .flat_map(|(_, source)| korean_choices(&relative(source), &source.text))
        .collect();
    assert!(
        found.is_empty(),
        "Korean chosen by default:\n{}",
        found
            .iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line, f.text))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// One default put back to a fixed Korean choice, at least one in every scanned crate: the file,
/// a text as it stands and the text that chooses Korean in its place. Where S7-LANG4 removed a
/// default function or `Display`, the default is put back; elsewhere the window's language at
/// a call is replaced by Korean.
const DEFAULTS: [(&str, &str, &str); 25] = [
    (
        "hbs_ui/src/tree.rs",
        "fault.message_in(style.language)",
        "fault.message_in(crate::UiLanguage::Korean)",
    ),
    (
        "hbs_shell/src/window_close.rs",
        "pub fn close_window_message_in(titles: &[&str], language: UiLanguage) -> String {",
        "pub fn close_window_message(titles: &[&str]) -> String {
    close_window_message_in(titles, UiLanguage::Korean)
}
pub fn close_window_message_in(titles: &[&str], language: UiLanguage) -> String {",
    ),
    (
        "hbs_view_settings/src/text.rs",
        "pub fn unavailable_in(lang: hbs_ui::UiLanguage, reason: &str) -> String {",
        "pub fn unavailable(reason: &str) -> String {
    unavailable_in(hbs_ui::UiLanguage::Korean, reason)
}
pub fn unavailable_in(lang: hbs_ui::UiLanguage, reason: &str) -> String {",
    ),
    (
        "hbs_view_source/src/strip.rs",
        "pub fn layer_name_in(lang: hbs_ui::UiLanguage, layer: CheckLayer) -> &'static str {",
        "pub fn layer_name(layer: CheckLayer) -> &'static str {
    layer_name_in(hbs_ui::UiLanguage::Korean, layer)
}
pub fn layer_name_in(lang: hbs_ui::UiLanguage, layer: CheckLayer) -> &'static str {",
    ),
    (
        "hbs_view_run/src/lib.rs",
        "impl RunPanelError {
    pub fn text(",
        "impl fmt::Display for RunPanelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(hbs_ui::UiLanguage::Korean))
    }
}
impl RunPanelError {
    pub fn text(",
    ),
    (
        "hbs_view_bench/src/lib.rs",
        "let error = error.message_in(model_language(lang));",
        "let error = error.message_in(hbs_workspace::Language::Korean);",
    ),
    (
        "hbs_view_bench/src/lib.rs",
        "hbs_station::bench_reason_in(crate::bench_labels(lang), reason)",
        "hbs_station::bench_reason_in(|_, ko| ko, reason)",
    ),
    (
        "hbs_view_monitor/src/form.rs",
        "hbs_ui::debug_display::manual_outcome_in(lang, v.as_str())",
        "hbs_ui::debug_display::manual_outcome_in(hbs_ui::UiLanguage::Korean, v.as_str())",
    ),
    (
        "hbs_view_welcome/src/lib.rs",
        "SharedString::new_static(action.label(style.language))",
        "SharedString::new_static(action.label(hbs_ui::UiLanguage::Korean))",
    ),
    (
        "hbstudio/src/text.rs",
        "pub fn save_error_text_in(lang: hbs_ui::UiLanguage, error: &SaveError) -> String {",
        "pub fn save_error_text(error: &SaveError) -> String {
    save_error_text_in(hbs_ui::UiLanguage::Korean, error)
}
pub fn save_error_text_in(lang: hbs_ui::UiLanguage, error: &SaveError) -> String {",
    ),
    (
        "hbs_workspace/src/document_words.rs",
        "pub fn io_text_in(lang: crate::Language, failure: &IoFailure) -> String {",
        "pub fn io_text(failure: &IoFailure) -> String {
    io_text_in(crate::Language::Korean, failure)
}
pub fn io_text_in(lang: crate::Language, failure: &IoFailure) -> String {",
    ),
    (
        "hbs_workspace/src/breakpoints.rs",
        "#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointTarget {",
        "impl std::fmt::Display for BreakpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message_in(crate::Language::Korean))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointTarget {",
    ),
    (
        "hbs_station/src/lib.rs",
        "error.detail_with(lang, places)",
        "error.detail_with(hbs_schema::language::Language::Korean, places)",
    ),
    (
        "hbs_runs/src/lib.rs",
        "pub fn stage_text_in(",
        "pub fn stage_text(target: Source, refusal: Option<RefusalStage>) -> SharedString {
    stage_text_in(hbs_schema::language::Language::Korean, target, refusal)
}
pub fn stage_text_in(",
    ),
    (
        "hbs_assist/src/review_state.rs",
        "let (caption, raw) = refusal_in(reason, lang);",
        "let (caption, raw) = refusal_in(reason, crate::Language::Korean);",
    ),
    (
        "hbs_view_command/src/author.rs",
        "self.error = Some(e.text_in(self.lang(cx)));",
        "self.error = Some(e.text_in(hbs_ui::UiLanguage::Korean));",
    ),
    (
        "hbs_view_conversation/src/lib.rs",
        "Self::Input(error) => error.message_in(lang),",
        "Self::Input(error) => error.message_in(hbs_ui::UiLanguage::Korean),",
    ),
    (
        "hbs_view_diagram/src/view.rs",
        "        self.frame.message = Some(state.label_in(crate::model_language(lang)).into());",
        "        self.frame.message = Some(state.label_in(hbs_workspace::Language::Korean).into());",
    ),
    (
        "hbs_view_dut/src/lib.rs",
        "let e = e.message_in(lang);",
        "let e = e.message_in(hbs_ui::UiLanguage::Korean);",
    ),
    (
        "hbs_view_explorer/src/view.rs",
        "error.message_in(self.lang).into(),",
        "error.message_in(hbs_ui::UiLanguage::Korean).into(),",
    ),
    (
        "hbs_view_packs/src/lib.rs",
        "let reason = problem.message_in(lang.select(
                        hbs_schema::language::Language::English,
                        hbs_schema::language::Language::Korean,
                    ));",
        "let reason = problem.message_in(hbs_schema::language::Language::Korean);",
    ),
    (
        "hbs_view_problems/src/rows.rs",
        "_ => layer_name(layer.index(), lang).to_owned(),",
        "_ => layer_name(layer.index(), hbs_ui::UiLanguage::Korean).to_owned(),",
    ),
    (
        "hbs_view_results/src/record.rs",
        "LinkState::Unavailable(e.message_in(crate::model_language(lang)).into())",
        "LinkState::Unavailable(e.message_in(hbs_workspace::Language::Korean).into())",
    ),
    (
        "hbs_view_review/src/lib.rs",
        r#".child(lang.label("Before", "변경 전"))"#,
        r#".child(hbs_ui::UiLanguage::Korean.label("Before", "변경 전"))"#,
    ),
    (
        "hbs_view_steps/src/view.rs",
        "StepsError::Unavailable(error.message_in(lang).into())",
        "StepsError::Unavailable(error.message_in(hbs_ui::UiLanguage::Korean).into())",
    ),
];

/// Catches a second rule that does not see a default put back to Korean, in any scanned crate:
/// with each change of `DEFAULTS` alone, the changed file has a listed line, and every crate of
/// `SCANNED` has its place in the table.
#[test]
fn the_detector_lists_a_default_put_back_to_korean() {
    let tree = tree();
    for name in SCANNED {
        assert!(
            DEFAULTS
                .iter()
                .any(|(file, _, _)| file.split('/').next() == Some(name)),
            "{name} has no default put back to Korean"
        );
    }
    for (file, standing, korean) in DEFAULTS {
        let (_, source) = tree
            .scanned
            .iter()
            .find(|(_, source)| relative(source) == file)
            .unwrap_or_else(|| panic!("{file} is not scanned"));
        assert_eq!(
            source.text.matches(standing).count(),
            1,
            "{file}: {standing}"
        );
        assert!(korean_choices(file, &source.text).is_empty(), "{file}");
        let mutated = source.text.replacen(standing, korean, 1);
        assert!(
            !korean_choices(file, &mutated).is_empty(),
            "{file}: {korean} is not listed"
        );
    }
}

/// Catches a second rule that lists a pattern, a comparison, a pair or a mapping of language
/// types, or leaves out a fixed Korean value, closure or import, on hand-written lines.
#[test]
fn the_detector_reads_fixed_korean_choices() {
    let cases: [(&str, usize); 17] = [
        ("fn f(e: E) -> String { e.text_in(UiLanguage::Korean) }", 1),
        (
            "fn f(e: E) -> String { e.text_in(hbs_ui::UiLanguage::Korean) }",
            1,
        ),
        ("fn f(e: E) -> String { e.text_in(lang) }", 0),
        (
            "fn f(l: Language) -> u8 { match l { Language::Korean => 1, _ => 0 } }",
            0,
        ),
        (
            "fn f(l: Language) -> u8 { match l { Language::English | Language::Korean => 1 } }",
            0,
        ),
        ("fn f(l: Language) -> bool { l == Language::Korean }", 0),
        ("fn f(l: Language) -> bool { Language::Korean != l }", 0),
        (
            "fn f() -> [S; 2] { [Language::English, Language::Korean].map(s) }",
            0,
        ),
        (
            "fn f(l: UiLanguage) -> Language { l.select(Language::English, Language::Korean) }",
            0,
        ),
        (
            "fn f(l: UiLanguage) -> Language { match l { UiLanguage::Korean => { Language::Korean } } }",
            0,
        ),
        (
            "fn f() -> [S; 2] { [Language::Korean, Language::English].map(s) }",
            1,
        ),
        ("fn f() -> &'static str { pick(|_, ko| ko) }", 1),
        ("fn f() -> &'static str { pick(|_en, korean| korean) }", 1),
        ("fn f() { view.update(cx, |_, cx| cx.notify()) }", 0),
        (
            "const fn f(s: Language) -> L { match s { Self::English => |en, _| en, Self::Korean => |_, ko| ko } }",
            0,
        ),
        ("use hbs_ui::UiLanguage::{English, Korean}; fn f() {}", 1),
        (
            "#[cfg(test)] mod tests { fn t() { e.text_in(UiLanguage::Korean); } }",
            0,
        ),
    ];
    for (code, listed) in cases {
        assert_eq!(korean_choices("case.rs", code).len(), listed, "{code}");
    }
}
