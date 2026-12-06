//! The text layer of each kind of document (27.32, 27.34): the example test against the
//! hand-built `analysis_example().done`, a TOML document and one the parser refuses, a file of no
//! kind and a TOML file without a name pattern, and the oddities of TS-3 with their fixes.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_script::fixtures::{line_id, token};
use hbs_text::TextDocument;
use hbs_workspace::fixtures::{ANALYSIS_TEXT, analysis_example};
use hbs_workspace::{
    AnalysisEvent, AnalysisKey, CheckLayer, DocumentAnalysis, DocumentEvent, EditMerge, FileKind,
    Finding, FixState, LayerReason, LayerState, OutlineEntry, OutlineKind, SourceToken, TokenClass,
    TomlError, TomlTokenClass,
};

use super::{open, published, revision, updated};
use crate::support::{Recorder, Scratch, Services, product_place};

/// The name the helpers report in a panic.
const CASE: &str = "analysis text";

/// An outline entry without its line id, which is the opened document's.
fn without_line(entry: &OutlineEntry) -> (OutlineKind, Option<&str>, (usize, usize), u32) {
    (
        entry.kind,
        entry.title.as_deref(),
        (entry.range.start, entry.range.end),
        entry.depth,
    )
}

/// The text of the opened document `id`.
fn text_of(
    services: &Services,
    id: hbs_workspace::DocumentId,
    cx: &mut TestAppContext,
) -> Arc<TextDocument> {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => Arc::clone(&snapshot.text),
        None => panic!("the document is open"),
    }
}

/// The example test: nothing is published before its analysis ends; then one `Updated` whose
/// text layer is the one of `analysis_example().done` (the outline's line ids are those of the
/// opened document), keyed by the revision, the registry of generation 1, the input and the
/// context generation.
#[gpui::test]
fn the_first_analysis_of_the_example_is_its_text_layer(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-example");
    let packs = product_place(&scratch);
    let path = scratch.write(&["tests", "전원 시험.hbt"], ANALYSIS_TEXT.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    // What the analysis service holds for the document when the document service says it is
    // open: not analysed yet.
    let seen: Rc<RefCell<Vec<Option<Arc<DocumentAnalysis>>>>> = Rc::default();
    let _subscription = cx.update(|cx| {
        let seen = Rc::clone(&seen);
        let analysis = services.analysis.clone();
        cx.subscribe(&services.documents, move |_, event: &DocumentEvent, cx| {
            if let DocumentEvent::Opened { id, .. } = event {
                seen.borrow_mut().push(analysis.read(cx).snapshot(*id));
            }
        })
    });
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let id = open(&services, &path, cx);
    assert_eq!(*seen.borrow(), [None]);
    let current = revision(&services, id, cx);
    assert_eq!(updated(&events.take()), [(id, current)]);
    let analysis = published(&services, id, cx);
    let inputs = services
        .project
        .read_with(cx, |project, _| project.inputs());
    assert_eq!(
        analysis.key,
        AnalysisKey {
            document: id,
            revision: current,
            registry: Some(Generation(1)),
            inputs,
            context: 0,
        }
    );
    let example = analysis_example();
    let done = &example.done;
    assert_eq!(analysis.kind, FileKind::Test);
    assert_eq!(analysis.layers[CheckLayer::Text.index()], LayerState::Done);
    assert_eq!(analysis.tokens, done.tokens);
    // The findings of the text layer only: `done` holds no other layer's, and the registry and
    // bench layers are not this test's (S2-CG plan 10.2, G-16; the registry layer has findings
    // on `main.on`, package S2-G11).
    let text_layer: Vec<&Finding> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Text)
        .collect();
    let expected: Vec<&Finding> = done.findings.iter().collect();
    assert_eq!(text_layer, expected);
    assert_eq!(analysis.indent_unit, done.indent_unit);
    assert_eq!(analysis.not_toml, None);
    let outline: Vec<_> = analysis.outline.iter().map(without_line).collect();
    let expected: Vec<_> = done.outline.iter().map(without_line).collect();
    assert_eq!(outline, expected);
    let tests: Vec<_> = analysis.outline.iter().map(|entry| &entry.test).collect();
    let expected_tests: Vec<_> = done.outline.iter().map(|entry| &entry.test).collect();
    assert_eq!(tests, expected_tests);
    let text = text_of(&services, id, cx);
    let lines: Vec<_> = analysis.outline.iter().map(|entry| entry.line).collect();
    assert_eq!(lines, [line_id(CASE, &text, 2), line_id(CASE, &text, 7)]);
    assert_eq!(analysis.script.as_deref(), Some(&hbs_script::parse(&text)));
    // While open, `now` names the published key's values.
    let now = services
        .analysis
        .read_with(cx, |analysis, _| analysis.now(id));
    assert_eq!(
        now.map(|now| (now.revision, now.registry, now.inputs, now.context)),
        Some((current, Some(Generation(1)), inputs, 0))
    );
    scratch.finish();
}

/// A TOML document: its tokens are the tree's keys and scalars in document order (a key whose
/// value holds tables is a `TableKey`; a header written again has no key range, so no token),
/// and its outline the tables and the elements of an array of tables, by line.
#[gpui::test]
fn a_toml_document_has_the_tokens_and_tables_of_its_tree(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-toml");
    let packs = product_place(&scratch);
    let text = "name = \"보드\"\n[rail.vbat]\nnominal = 12\non = true\nratio = 1.5\n[[step]]\nx = \"a\"\n[[step]]\nx = \"b\"\n";
    let path = scratch.write(&["duts", "board.dut.toml"], text.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let analysis = published(&services, id, cx);
    let document = text_of(&services, id, cx);
    let at = |line: usize, written: &str, class: TomlTokenClass| SourceToken {
        range: token(CASE, &document, line, written, 1),
        class: TokenClass::Toml(class),
    };
    assert_eq!(
        *analysis.tokens,
        [
            at(1, "name", TomlTokenClass::Key),
            at(1, "\"보드\"", TomlTokenClass::Text),
            at(2, "rail", TomlTokenClass::TableKey),
            at(2, "vbat", TomlTokenClass::TableKey),
            at(3, "nominal", TomlTokenClass::Key),
            at(3, "12", TomlTokenClass::Integer),
            at(4, "on", TomlTokenClass::Key),
            at(4, "true", TomlTokenClass::Bool),
            at(5, "ratio", TomlTokenClass::Key),
            at(5, "1.5", TomlTokenClass::Other),
            at(6, "step", TomlTokenClass::TableKey),
            at(7, "x", TomlTokenClass::Key),
            at(7, "\"a\"", TomlTokenClass::Text),
            at(9, "x", TomlTokenClass::Key),
            at(9, "\"b\"", TomlTokenClass::Text),
        ]
    );
    let line = |number: usize| {
        document
            .lines()
            .get(number - 1)
            .map(|line| (line.id, line.content))
    };
    let table = |number: usize, title: &str, depth: u32| {
        let Some((id, content)) = line(number) else {
            panic!("line {number}");
        };
        OutlineEntry {
            kind: OutlineKind::Table,
            title: Some(Arc::from(title)),
            line: id,
            range: content,
            depth,
            test: None,
        }
    };
    assert_eq!(
        *analysis.outline,
        [
            table(2, "rail", 0),
            table(2, "rail.vbat", 1),
            table(6, "step", 0),
            table(8, "step", 0),
        ]
    );
    assert_eq!(analysis.kind, FileKind::DutProfile);
    assert_eq!(analysis.layers[CheckLayer::Text.index()], LayerState::Done);
    assert_eq!(analysis.not_toml, None);
    assert_eq!(analysis.script, None);
    assert_eq!(analysis.indent_unit, None);
    // The text layer of a TOML document has no finding (27.32 item 2); the findings of its
    // decoder are the registry layer's and not this test's (G-16, package S2-G11).
    let text_layer: Vec<&Finding> = analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == CheckLayer::Text)
        .collect();
    assert_eq!(text_layer, Vec::<&Finding>::new());
    scratch.finish();
}

/// A TOML document the parser refuses: the layer ran, the refusal is `not_toml` with its
/// excerpt, there is no token and no entry, and the refusal is the layer's one finding
/// `toml-syntax` at the parser's place (FR-UXA-12: catches a refusal whose place shows nowhere).
#[gpui::test]
fn a_toml_document_the_parser_refuses_is_not_toml(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-not-toml");
    let packs = product_place(&scratch);
    let path = scratch.write(&["benches", "desk.bench.toml"], b"name = \"a\"\nport = \n");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let analysis = published(&services, id, cx);
    let Some(TomlError::Syntax { excerpt, .. }) = &analysis.not_toml else {
        panic!("the parser's refusal: {:?}", analysis.not_toml);
    };
    assert_eq!(excerpt.as_ref().map(|excerpt| excerpt.line), Some(2));
    assert_eq!(analysis.kind, FileKind::Bench);
    assert_eq!(analysis.layers[CheckLayer::Text.index()], LayerState::Done);
    assert!(analysis.tokens.is_empty());
    assert!(analysis.outline.is_empty());
    let [finding] = &analysis.findings[..] else {
        panic!("one finding of the refusal: {:?}", analysis.findings);
    };
    assert_eq!(finding.layer, CheckLayer::Text);
    assert_eq!(finding.diagnostic.kind.0, "toml-syntax");
    assert_eq!(finding.diagnostic.severity, hbs_schema::Severity::Error);
    assert_eq!(finding.diagnostic.layer, hbs_schema::Layer::Syntax);
    // `port = ` ends the second line, which starts at byte 11: the place is on that line.
    assert!(
        (11..=19).contains(&finding.diagnostic.range.start),
        "{:?}",
        finding.diagnostic.range
    );
    // The parser's message after the parser's raw marker in each language (`ux.md` 13.1,
    // package UXR-L2).
    assert!(
        finding
            .diagnostic
            .message_in(hbs_schema::language::Language::Korean)
            .starts_with("TOML이 아니다: 해석기 원문: ")
    );
    assert!(
        finding
            .diagnostic
            .message_in(hbs_schema::language::Language::English)
            .starts_with("Invalid TOML: Parser raw text: ")
    );
    assert_eq!(finding.fix, hbs_workspace::FixState::NoFixFunction);
    scratch.finish();
}

/// A file of no kind and a `.toml` file whose name is none of the patterns: nothing is read;
/// all three layers are `Unavailable(NotThisKind)`, bound against no registry (27.32 items 3,
/// 4).
#[gpui::test]
fn a_file_of_no_kind_is_not_analysed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-other");
    let packs = product_place(&scratch);
    let notes = scratch.write(&["notes.txt"], b"test T\n  main.on\n");
    let settings = scratch.write(&["settings.toml"], b"[editor]\nfont = 14\n");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    for path in [notes, settings] {
        let id = open(&services, &path, cx);
        let analysis = published(&services, id, cx);
        let not_this_kind = LayerState::Unavailable(LayerReason::NotThisKind);
        assert_eq!(analysis.kind, FileKind::Other, "{}", path.display());
        assert_eq!(
            analysis.layers,
            [not_this_kind.clone(), not_this_kind.clone(), not_this_kind]
        );
        assert_eq!(analysis.key.registry, None);
        assert!(analysis.tokens.is_empty());
        assert!(analysis.outline.is_empty());
        assert!(analysis.findings.is_empty());
        assert_eq!(analysis.script, None);
        assert_eq!(analysis.not_toml, None);
    }
    scratch.finish();
}

/// The oddities of TS-3 in a test: a tab at a line head, a full-width space, curly quotes and
/// the marks of a merge conflict. Each is a finding of the text layer; the first three have a
/// fix, which applied as one edit of the analysed revision gives the hand-written bytes, and
/// the next analysis has no finding of that kind; a conflict mark has none.
#[gpui::test]
fn the_oddities_of_ts3_are_findings_with_their_fixes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-ts3");
    let packs = product_place(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let fixed = [
        (
            "탭.hbt",
            "uses supply main\ntest 탭\n\tmain.on\n",
            "tab-in-indent",
            "uses supply main\ntest 탭\n  main.on\n",
        ),
        (
            "전각.hbt",
            "uses supply main\ntest 전각\n  main.set\u{3000}voltage=5V\n",
            "space-not-ascii",
            "uses supply main\ntest 전각\n  main.set voltage=5V\n",
        ),
        (
            "따옴표.hbt",
            "uses supply main\ntest 따옴표\n  expect main.output == \u{201c}on\u{201d}\n",
            "quote-not-ascii",
            "uses supply main\ntest 따옴표\n  expect main.output == \"on\"\n",
        ),
    ];
    for (name, before, kind, after) in fixed {
        let path = scratch.write(&["tests", name], before.as_bytes());
        let id = open(&services, &path, cx);
        let analysis = published(&services, id, cx);
        let finding = analysis
            .findings
            .iter()
            .find(|finding| finding.diagnostic.kind.0 == kind);
        let Some(finding) = finding else {
            panic!("{name}: a `{kind}` finding in {:?}", analysis.findings);
        };
        assert_eq!(finding.layer, CheckLayer::Text, "{name}");
        let FixState::Fix(patches) = &finding.fix else {
            panic!("{name}: a fix: {:?}", finding.fix);
        };
        let edited = services.documents.update(cx, |documents, cx| {
            documents.edit(id, analysis.key.revision, patches, EditMerge::NewStep, cx)
        });
        let Ok(snapshot) = edited else {
            panic!("{name}: the fix applies: {edited:?}");
        };
        assert_eq!(snapshot.text.as_str(), after, "{name}");
        cx.run_until_parked();
        let again = published(&services, id, cx);
        assert_eq!(again.key.revision, snapshot.revision, "{name}");
        assert!(
            again
                .findings
                .iter()
                .all(|finding| finding.diagnostic.kind.0 != kind),
            "{name}: {:?}",
            again.findings
        );
    }
    let conflict = "test 앞\n<<<<<<< 내 쪽\n  wait 1 s\n=======\n  wait 2 s\n>>>>>>> 남의 쪽\n";
    let path = scratch.write(&["tests", "충돌 표식.hbt"], conflict.as_bytes());
    let id = open(&services, &path, cx);
    let analysis = published(&services, id, cx);
    let marks: Vec<&FixState> = analysis
        .findings
        .iter()
        .filter(|finding| finding.diagnostic.kind.0 == "conflict-marker")
        .map(|finding| &finding.fix)
        .collect();
    assert_eq!(
        marks,
        [&FixState::NoFix, &FixState::NoFix, &FixState::NoFix]
    );
    scratch.finish();
}
