//! The breakpoints the project keeps (contract change UXR-C4, ADR 0072 decision 2; package
//! UXR-W3M; `ux.md` 7.2 「중단점의 유지와 켜고 끄기」).
//!
//! A breakpoint outlives its document: when a document of the open folder closes, its
//! breakpoints are kept as (line number, the line's text, on or off) and, with the UI state,
//! across starts. When the file opens again they reattach strictly: a kept breakpoint goes on
//! line `n` only when line `n` holds the kept text, and never on a similar line or on the same
//! text on another line. One that does not reattach is not dropped: it stays kept with its line
//! number and text and the screen says `중단점 위치 잃음`. A debug run and a plan replay use the
//! kept breakpoints that are on of their input files whose documents are not open, read against
//! the bytes of the file on disk by the same rule.
use hbs_debug::{Breakpoint, Breakpoints};
use hbs_text::{LineId, TextDocument};
use std::{collections::HashMap, path::Path, sync::Arc};

/// One breakpoint the project keeps: the 1-based line number, the line's text without its
/// line break (and without the byte order mark on line 1), and whether it is on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeptBreakpoint {
    pub line: u32,
    pub text: Arc<str>,
    pub on: bool,
}

/// The kept breakpoints of one file: its canonical path, and its breakpoints in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptFile {
    pub file: Arc<Path>,
    pub breakpoints: Arc<[KeptBreakpoint]>,
}

/// The kept breakpoints changed: a file's were kept, reattached, removed or turned on or off.
/// [`crate::Documents::kept_version`] rose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptBreakpointsChanged;

/// The text of line `row` (0-based) of `text`, without its break.
pub(crate) fn line_text(text: &TextDocument, row: usize) -> Option<&str> {
    let line = text.lines().get(row)?;
    Some(&text.as_str()[line.content.start..line.content.end])
}

/// Whether the kept breakpoint stands where it was kept in `text`: line `line` holds its text.
/// The strict rule of `ux.md` 7.2: nothing else is looked at.
pub(crate) fn stands_in(text: &TextDocument, kept: &KeptBreakpoint) -> Option<LineId> {
    let row = usize::try_from(kept.line.checked_sub(1)?).ok()?;
    (line_text(text, row)? == &*kept.text).then(|| text.lines()[row].id)
}

/// Puts each of `kept` that stands in `text` into `set` (on or off as kept), at the end of its
/// order, and answers the ones that do not stand, in their order. A line that holds a breakpoint
/// already keeps it: the kept one names the same line and is not put in twice.
pub(crate) fn attach(
    text: &TextDocument,
    set: &mut Breakpoints,
    kept: impl IntoIterator<Item = KeptBreakpoint>,
) -> Vec<KeptBreakpoint> {
    let mut lost = Vec::new();
    for one in kept {
        match stands_in(text, &one) {
            Some(line) => {
                if !set.contains(line) {
                    set.set(line);
                    if !one.on {
                        set.set_enabled(line, false);
                    }
                }
            }
            None => lost.push(one),
        }
    }
    lost
}

/// The breakpoints of `set` as the project keeps them. A `Set` or `Off` line is found in
/// `known`, the text last read from or written to the file, when it is there (that is the
/// file's line number), else in `text`, the buffer of now (an unsaved line: when the document
/// closes without a save it does not stand in the file and reopens as `위치 잃음`). A `Lost`
/// entry keeps the line number and text it had when it was lost (`lost`); every `Lost` of a
/// document's set has one (the reload that lost it noted it).
pub(crate) fn kept_of(
    set: &Breakpoints,
    text: &TextDocument,
    known: Option<&TextDocument>,
    lost: &HashMap<LineId, KeptBreakpoint>,
) -> Vec<KeptBreakpoint> {
    if set.entries().is_empty() {
        return Vec::new();
    }
    let rows = |doc: &TextDocument| -> HashMap<LineId, usize> {
        doc.lines()
            .iter()
            .enumerate()
            .map(|(row, line)| (line.id, row))
            .collect()
    };
    let in_known = known.map(rows);
    let in_text = rows(text);
    set.entries()
        .iter()
        .filter_map(|entry| {
            let (line, on) = match *entry {
                Breakpoint::Set(line) => (line, true),
                Breakpoint::Off(line) => (line, false),
                Breakpoint::Lost(line) => return lost.get(&line).cloned(),
            };
            let (doc, row) = match (known, in_known.as_ref().and_then(|m| m.get(&line))) {
                (Some(doc), Some(row)) => (doc, *row),
                _ => (text, *in_text.get(&line)?),
            };
            Some(KeptBreakpoint {
                line: u32::try_from(row + 1).ok()?,
                text: Arc::from(line_text(doc, row)?),
                on,
            })
        })
        .collect()
}
