//! Completion (`hbs_view_source.md` 9.5, 9.11 "완성"): explicit requests that cannot be
//! answered and their notices, typed requests that stay silent, the focus rule of S2-CG
//! decisions 17 (c), lists that are dropped, an empty list, and the notes of the items.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::{EditorAction, MenuPurpose};
use hbs_view_source::fixtures::scenario::{COMPLETE_INITIAL, COMPLETE_PATH};
use hbs_view_source::{
    CompletionUnavailable, SourceNotice, SourceServices, SourceView, SourceViewEvent,
};
use hbs_workspace::{
    Analysis, AnalysisError, EditMerge, LayerReason, NavTarget, PackPlaceInputs, Registries,
};

use super::given::{caret_at, menu, menu_labels, open_file, widget};
use crate::support::{InKorean, ScenarioHarness, SourceHarness};

/// Opens the completion case's document with the caret at its end and focus on the view.
fn open_complete(harness: &mut ScenarioHarness) -> hbs_workspace::DocumentId {
    let id = harness.open(COMPLETE_PATH, NavTarget::Start);
    caret_at(harness, COMPLETE_INITIAL.len());
    harness.focus_view();
    id
}

/// Catches a view without the analysis service that drops an explicit request silently, or
/// that speaks for a typed one: `perform(ShowCompletions)` and its key are the notice
/// `완성: 쓸 수 없음(분석이 이어지지 않음)`; a typed name character is silent.
#[gpui::test]
fn without_the_analysis_service_an_explicit_request_says_so(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-complete-none", b"uses supply main\n");
    let view = harness.ui.part.clone();
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    let answer = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::ShowCompletions, window, cx));
    assert_eq!(answer, Ok(()));
    harness.ui.focus_part();
    harness.ui.keys("ctrl-space");
    let notice = SourceNotice::CompletionUnavailable(CompletionUnavailable::NoAnalysis);
    assert_eq!(notice.korean(), "완성: 쓸 수 없음(분석이 이어지지 않음)");
    assert_eq!(
        recorder.take(),
        vec![
            SourceViewEvent::Notice(notice.clone()),
            SourceViewEvent::Notice(notice)
        ]
    );
    harness.ui.type_text("m");
    assert_eq!(recorder.take(), Vec::new());
    harness.finish();
}

/// Catches an explicit request whose refusal is not shown with its reason: while the
/// registry of the analysis service is first being built, `ShowCompletions` is the notice
/// `완성: 쓸 수 없음(레지스트리를 읽는 중)`.
#[gpui::test]
fn an_explicit_request_while_the_registry_loads_gives_its_reason(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-loading");
    let id = harness.open(COMPLETE_PATH, NavTarget::Start);
    let services = harness.services.clone();
    let place = Arc::from(harness.product_place.as_path());
    // A second analysis service whose registry has not been built yet (no pending work runs
    // until the end of this test), and a view over it.
    let view = harness.ui.cx.update(|window, cx| {
        let registries = cx.new(|cx| {
            Registries::new(
                PackPlaceInputs::new(place),
                services.project.clone(),
                services.documents.clone(),
                cx,
            )
        });
        let analysis = cx.new(|cx| {
            Analysis::new(
                services.documents.clone(),
                services.project.clone(),
                registries,
                services.context.clone(),
                cx,
            )
        });
        let source = SourceServices::new(services.documents.clone(), services.navigator.clone())
            .with_analysis(analysis);
        let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        cx.new(|cx| SourceView::new(source, id, appearance, 5, window, cx))
    });
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    let answer = harness.ui.cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.perform(EditorAction::ShowCompletions, window, cx)
        })
    });
    assert_eq!(answer, Ok(()));
    let notice = SourceNotice::CompletionUnavailable(CompletionUnavailable::Refused(
        AnalysisError::Unavailable(LayerReason::RegistryLoading),
    ));
    assert_eq!(
        recorder.take(),
        vec![SourceViewEvent::Notice(notice.clone())]
    );
    assert_eq!(notice.korean(), "완성: 쓸 수 없음(레지스트리를 읽는 중)");
    harness.finish();
}

/// Catches a typed request whose refusal is shown: in a TOML document (no completion for its
/// kind) a typed name character is silent, and the explicit request shows the reason.
#[gpui::test]
fn a_refused_typed_request_is_silent(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-silent");
    let bytes = b"[ecu]\n";
    open_file(&mut harness, "duts/one.dut.toml", bytes, NavTarget::Start);
    caret_at(&mut harness, bytes.len());
    harness.focus_view();
    harness.notices();
    harness.ui.type_text("a");
    assert_eq!(harness.notices(), Vec::new());
    harness.ui.keys("ctrl-space");
    let notice = SourceNotice::CompletionUnavailable(CompletionUnavailable::Refused(
        AnalysisError::Unavailable(LayerReason::NotThisKind),
    ));
    assert_eq!(harness.notices(), vec![notice.clone()]);
    assert_eq!(notice.korean(), "완성: 쓸 수 없음(이 파일 종류에는 없음)");
    harness.finish();
}

/// Catches a list that comes after focus left the editor shown as a menu there (the
/// stage-wide review's ui-2, package S2-RF-G; S2-CG decisions 17 (c), 9.5 item 2): a character
/// typed while the editor has focus asks, focus moves to the outline before the list comes, and
/// no menu comes; an explicit request, asked whatever has focus, gets none either when its list
/// comes after focus left. Back in the editor, the next character is answered.
#[gpui::test]
fn a_list_that_comes_after_the_focus_left_gets_no_menu(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-late");
    let id = open_complete(&mut harness);
    // Asked while focused; the list is made on the background executor and has not come.
    harness.ui.press("m");
    harness.focus_outline();
    harness.ui.draw();
    assert_eq!(
        harness.snapshot(id).text.as_str(),
        format!("{COMPLETE_INITIAL}m")
    );
    assert_eq!(menu(&mut harness), None);
    // The explicit request, asked from the editor, answered after focus left.
    harness.focus_view();
    let view = harness.view();
    let answer = harness.ui.cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.perform(EditorAction::ShowCompletions, window, cx)
        })
    });
    assert_eq!(answer, Ok(()));
    harness.focus_outline();
    harness.ui.draw();
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.notices(), Vec::new());
    // The dropped lists do not come back with focus; a new request is answered.
    harness.focus_view();
    assert_eq!(menu(&mut harness), None);
    harness.ui.type_text("a");
    assert_eq!(menu_labels(&mut harness), vec!["main".to_owned()]);
    harness.finish();
}

/// Catches a menu on an editor without focus (S2-CG decisions 17 (c)): a composition the
/// focus move commits asks for completions, and the view does not answer; typed while
/// focused, the next character is answered.
#[gpui::test]
fn an_unfocused_editor_gets_no_menu_for_a_typed_request(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-focus");
    let id = open_complete(&mut harness);
    let view = harness.view();
    let editor = widget(&mut harness, &view);
    harness.ui.mark(&editor, None, "m", None);
    harness.focus_outline();
    harness.ui.draw();
    assert_eq!(
        harness.snapshot(id).text.as_str(),
        format!("{COMPLETE_INITIAL}m")
    );
    assert_eq!(menu(&mut harness), None);
    harness.focus_view();
    harness.ui.type_text("a");
    assert_eq!(menu_labels(&mut harness), vec!["main".to_owned()]);
    harness.finish();
}

/// Catches a view that keeps its first request when a newer one is asked: two characters
/// typed before any answer give the menu of the second.
#[gpui::test]
fn a_newer_request_replaces_the_one_before(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-newer");
    open_complete(&mut harness);
    // Both requests are asked before any background work runs.
    harness.ui.press("m");
    harness.ui.press("a");
    harness.ui.draw();
    assert_eq!(menu_labels(&mut harness), vec!["main".to_owned()]);
    harness.finish();
}

/// Catches a list shown for a text the widget no longer holds (the menu set for the widget's
/// current generation without the revision check): a request is answered after the document
/// changed elsewhere, and no menu comes.
#[gpui::test]
fn a_list_of_another_revision_is_dropped(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-revision");
    let id = open_complete(&mut harness);
    harness.ui.press("m");
    let documents = harness.services.documents.clone();
    let revision = harness.snapshot(id).revision;
    let patch = Patch {
        range: ByteRange { start: 0, end: 0 },
        text: "# x\n".to_owned(),
    };
    let edited = harness.ui.cx.update(|_, cx| {
        documents.update(cx, |documents, cx| {
            documents.edit(id, revision, &[patch], EditMerge::NewStep, cx)
        })
    });
    assert!(edited.is_ok());
    harness.ui.draw();
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}

/// Catches a menu kept with the items of an earlier text, or an empty list shown or reported:
/// after `m` the menu shows `main`; after `x` nothing matches, and there is no menu and no
/// notice.
#[gpui::test]
fn an_empty_list_shows_no_menu_and_no_notice(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-empty");
    open_complete(&mut harness);
    harness.ui.type_text("m");
    assert!(!menu_labels(&mut harness).is_empty());
    harness.notices();
    harness.ui.type_text("x");
    assert_eq!(menu(&mut harness), None);
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}

/// Catches an item of a pack shown with a word it does not need, or an item whose pack is not
/// named shown as allowed: the types after `uses` are the verified std pack's (`Product` since
/// the contract change S3-CS), which needs no admission, so they carry no note (`ux.md` 3: no
/// word on a completion item); the members of a role, whose pack contract 25 does not name,
/// `팩: 알 수 없음`.
#[gpui::test]
fn the_items_carry_their_pack_notes(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-complete-notes");
    // This case checks admission of the currently shipped product, independently of the
    // stage-2 editor scenario's frozen file bytes.
    let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let inventory = include_str!("../../../../fixtures/s7/csv/std.digests");
    for line in inventory.lines() {
        if let Some(path) = line
            .strip_prefix("file|packs/")
            .and_then(|entry| entry.split('|').next())
        {
            std::fs::copy(packs.join(path), harness.product_place.join(path)).unwrap();
        }
    }
    let registries = harness.services.registries.clone();
    harness
        .ui
        .cx
        .update(|_, cx| registries.update(cx, |r, cx| r.reload(cx)));
    harness.ui.draw();
    let bytes = b"uses ";
    open_file(&mut harness, "tests/types.hbt", bytes, NavTarget::Start);
    caret_at(&mut harness, bytes.len());
    harness.focus_view();
    harness.ui.keys("ctrl-space");
    let Some(types) = menu(&mut harness) else {
        panic!("no menu after uses");
    };
    assert_eq!(types.purpose, MenuPurpose::Completion);
    assert!(!types.items.is_empty());
    for item in types.items.iter() {
        assert_eq!(item.note.as_deref(), None, "{}", item.label);
    }
    let bytes = b"uses supply main\ntest Members\n  main.";
    open_file(&mut harness, "tests/members.hbt", bytes, NavTarget::Start);
    caret_at(&mut harness, bytes.len());
    harness.focus_view();
    harness.ui.keys("ctrl-space");
    let Some(members) = menu(&mut harness) else {
        panic!("no menu after main.");
    };
    assert!(!members.items.is_empty());
    // The members are of `supply`, declared by the verified product pack `std`: no note
    // (FR-UXA-29: before FX-UI1b each was `팩: 알 수 없음`).
    for item in members.items.iter() {
        assert_eq!(item.note.as_deref(), None, "{}", item.label);
        assert!(item.help.is_some(), "{}", item.label);
    }
    harness.finish();
}
