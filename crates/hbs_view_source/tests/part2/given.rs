//! Helpers of the part-2 tests (package S2-G9), over the means of `tests/support` and the
//! public API only: files written into the scenario's project folder, hand-built analyses of
//! `hbs_workspace::fixtures::analysis_example()` moved onto an opened document and emitted
//! from the analysis entity's update (`hbs_view_source.md` 9.11, S2-CG decisions 29 item 6),
//! lines by number, and a paint without running pending work.

use std::fs;
use std::sync::Arc;

use gpui::Entity;
use hbs_catalog::Generation;
use hbs_text::{LineId, TextDocument};
use hbs_ui::editor::{DocumentEditor, EditorMenu};
use hbs_view_source::fixtures::widget::editor_of;
use hbs_view_source::{SourceView, SourceViewError, StripItem};
use hbs_workspace::fixtures::{ANALYSIS_TEXT, AnalysisExample, analysis_example};
use hbs_workspace::{
    AnalysisEvent, AnalysisKey, DocumentAnalysis, DocumentId, DocumentSnapshot, NavTarget, Now,
    OutlineEntry,
};

use crate::support::ScenarioHarness;

/// The path of the document of [`ANALYSIS_TEXT`] the tests write into the project folder.
pub const ANALYSIS_PATH: &str = "tests/analysis.hbt";

/// Writes `bytes` to the project file at `relative` (`/` separators) under the scenario's
/// scratch project folder, creating its folders.
pub fn write_project_file(harness: &ScenarioHarness, relative: &str, bytes: &[u8]) {
    let path = harness.path(relative);
    if let Some(folder) = path.parent()
        && let Err(error) = fs::create_dir_all(folder)
    {
        panic!("creating {} failed: {error}", folder.display());
    }
    if let Err(error) = fs::write(&path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
}

/// Writes `bytes` at `relative`, opens it as the assembly does with `target` and runs the
/// pending work (the first analysis is published and drawn).
pub fn open_file(
    harness: &mut ScenarioHarness,
    relative: &str,
    bytes: &[u8],
    target: NavTarget,
) -> DocumentId {
    write_project_file(harness, relative, bytes);
    harness.open(relative, target)
}

/// Opens the document of [`ANALYSIS_TEXT`] (the text of `analysis_example()`) and settles.
pub fn open_example(harness: &mut ScenarioHarness) -> DocumentId {
    open_file(
        harness,
        ANALYSIS_PATH,
        ANALYSIS_TEXT.as_bytes(),
        NavTarget::Start,
    )
}

/// What the analysis service compares the analyses of `id` against now.
pub fn now(harness: &mut ScenarioHarness, id: DocumentId) -> Now {
    let analysis = harness.services.analysis.clone();
    match harness.ui.cx.update(|_, cx| analysis.read(cx).now(id)) {
        Some(now) => now,
        None => panic!("the analysis service holds no state for {id:?}"),
    }
}

/// `analysis` (one of `example`'s) moved onto the open document `id`, whose text is the
/// example's: the key names that document and its current revision, the input and context
/// generations of now, and the registry generation of now when `analysis` is bound to a
/// registry (`None` stays `None`); every outline entry names that document's line of the same
/// number (`hbs_workspace.md` 27.36: the document's revision and line ids are its own).
pub fn rebased(
    harness: &mut ScenarioHarness,
    id: DocumentId,
    example: &AnalysisExample,
    analysis: &DocumentAnalysis,
) -> Arc<DocumentAnalysis> {
    let snapshot = harness.snapshot(id);
    let now = now(harness, id);
    let registry = analysis.key.registry.and(now.registry);
    moved(
        example,
        analysis,
        &snapshot,
        registry,
        now.inputs,
        now.context,
    )
}

/// `analysis` moved onto `snapshot` (the example's text) with the generations `registry`,
/// `inputs` and `context`, as [`rebased`] does.
pub fn moved(
    example: &AnalysisExample,
    analysis: &DocumentAnalysis,
    snapshot: &DocumentSnapshot,
    registry: Option<Generation>,
    inputs: u64,
    context: u64,
) -> Arc<DocumentAnalysis> {
    assert_eq!(
        snapshot.text.as_bytes(),
        example.snapshot.text.as_bytes(),
        "the document is not the example's text"
    );
    let from = example.snapshot.text.lines();
    let to = snapshot.text.lines();
    let mut moved = analysis.clone();
    moved.key = AnalysisKey {
        document: snapshot.id,
        revision: snapshot.revision,
        registry,
        inputs,
        context,
    };
    moved.outline = analysis
        .outline
        .iter()
        .map(|entry| {
            let Some(index) = from.iter().position(|line| line.id == entry.line) else {
                panic!("an outline entry of the example names no line of its text");
            };
            OutlineEntry {
                line: to[index].id,
                ..entry.clone()
            }
        })
        .collect();
    Arc::new(moved)
}

/// The analyses of the example.
pub fn example() -> AnalysisExample {
    analysis_example()
}

/// Emits `event` from the analysis entity's update, as the service does.
pub fn emit(harness: &mut ScenarioHarness, event: AnalysisEvent) {
    let analysis = harness.services.analysis.clone();
    harness
        .ui
        .cx
        .update(|_, cx| analysis.update(cx, |_, cx| cx.emit(event)));
}

/// Emits `Updated` with `analysis` for `id`.
pub fn publish(harness: &mut ScenarioHarness, id: DocumentId, analysis: &Arc<DocumentAnalysis>) {
    emit(
        harness,
        AnalysisEvent::Updated {
            id,
            analysis: Arc::clone(analysis),
        },
    );
}

/// The texts of a strip, in order.
pub fn texts(strip: &[StripItem]) -> Vec<String> {
    strip.iter().map(|item| item.text.to_string()).collect()
}

/// The 1-based line `number` of `text`.
fn line(text: &TextDocument, number: usize) -> &hbs_text::Line {
    match text.lines().get(number.wrapping_sub(1)) {
        Some(line) => line,
        None => panic!("the text has no line {number}"),
    }
}

/// The id of the 1-based line `number` of `text`.
pub fn line_id(text: &TextDocument, number: usize) -> LineId {
    line(text, number).id
}

/// The byte offset where the content of the 1-based line `number` of `text` starts.
pub fn line_start(text: &TextDocument, number: usize) -> usize {
    line(text, number).content.start
}

/// The byte offset where the content of the 1-based line `number` of `text` ends.
pub fn line_end(text: &TextDocument, number: usize) -> usize {
    line(text, number).content.end
}

/// The content of the 1-based line `number` of `text`.
pub fn line_text(text: &TextDocument, number: usize) -> &str {
    match text.text(line(text, number).content) {
        Some(content) => content,
        None => panic!("line {number} has no readable content"),
    }
}

/// The 1-based number of the line `id` of `text`.
pub fn line_number(text: &TextDocument, id: LineId) -> usize {
    match text.line(id) {
        Some(line) => line.number,
        None => panic!("the text has no line {id:?}"),
    }
}

/// The 1-based number of the line that holds the byte `offset` of `text`.
pub fn line_of(text: &TextDocument, offset: usize) -> usize {
    match text
        .lines()
        .iter()
        .find(|line| line.range.start <= offset && offset < line.range.end)
    {
        Some(line) => line.number,
        None => panic!("no line of the text holds byte {offset}"),
    }
}

/// The byte range of the `nth` (from 1) occurrence of `needle` in the 1-based line `number`
/// of `text`.
pub fn span(
    text: &TextDocument,
    number: usize,
    needle: &str,
    nth: usize,
) -> std::ops::Range<usize> {
    let content = line_text(text, number);
    let start = line_start(text, number);
    let found = content
        .match_indices(needle)
        .nth(nth.wrapping_sub(1))
        .map(|(at, _)| at);
    match found {
        Some(at) => start + at..start + at + needle.len(),
        None => panic!("line {number} has no occurrence {nth} of {needle:?}"),
    }
}

/// The widget of `view`, through the test seam.
pub fn widget(harness: &mut ScenarioHarness, view: &Entity<SourceView>) -> Entity<DocumentEditor> {
    harness.ui.cx.update(|_, cx| editor_of(view.read(cx)))
}

/// The menu the widget of the opened view shows, as the view gave it.
pub fn menu(harness: &mut ScenarioHarness) -> Option<EditorMenu> {
    let view = harness.view();
    let widget = widget(harness, &view);
    harness
        .ui
        .cx
        .update(|_, cx| widget.read(cx).menu().cloned())
}

/// The labels of the menu the widget shows; empty without a menu.
pub fn menu_labels(harness: &mut ScenarioHarness) -> Vec<String> {
    menu(harness).map_or_else(Vec::new, |menu| {
        menu.items
            .iter()
            .map(|item| item.label.to_string())
            .collect()
    })
}

/// Calls `reveal` on the opened view, drawing nothing and running no pending work.
pub fn reveal(harness: &mut ScenarioHarness, target: &NavTarget) -> Result<(), SourceViewError> {
    let view = harness.view();
    harness
        .ui
        .cx
        .update(|window, cx| view.update(cx, |view, cx| view.reveal(target, window, cx)))
}

/// Puts the caret of the opened view at `offset`, drawing nothing.
pub fn caret_at(harness: &mut ScenarioHarness, offset: usize) {
    let answer = reveal(
        harness,
        &NavTarget::Range {
            range: hbs_text::ByteRange {
                start: offset,
                end: offset,
            },
            revision: None,
        },
    );
    assert_eq!(answer, Ok(()));
}

/// Lays out and paints one frame and runs nothing else: what the window shows before any
/// pending background result arrives.
pub fn paint(harness: &mut ScenarioHarness) {
    harness.ui.cx.update(|window, cx| window.draw(cx).clear(cx));
}
