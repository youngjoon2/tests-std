//! Package FX-UI2 (FR judgment 96): the run, results, bench and AI screens through the
//! assembly. The views' own tests stand in their crates; here are the joins the assembly makes:
//! the record of accepted lines across a restart (FR-ALL-05), the run panel brought forward for
//! a rerun's confirmation (FR-UXB-4), a refused "make safe" with its reason (FR-UXB-5), the
//! channels an earlier session left energized (FR-GAP-12), the empty history of a project that
//! never ran (FR-FNB-8), a new request over proposals not yet reviewed (FR-UXB-6) and the next
//! run's review of an accepted DUT profile change (FR-ALL-04).
mod profile_review;

use crate::support::{AppHarness, ScratchApp};
use gpui::{Keystroke, TestAppContext};
use hbs_runs::reviewed_input::{
    InputMatch, RECORD_FILE, ReviewedLine, ReviewedRunInput, RunImpact,
};
use hbs_shell::Region;
use std::{num::NonZeroU32, sync::Arc};

/// Sends one keystroke to the main window as the platform would, running no pending work.
fn press(h: &mut AppHarness, keystroke: &str) {
    let window = h
        .read(|a, _| a.main_window())
        .unwrap_or_else(|| panic!("the main window is not open"));
    let os = h.cx.update(|cx| cx.platform_info().os);
    let parsed = Keystroke::parse_with_os(keystroke, os)
        .unwrap_or_else(|e| panic!("{keystroke:?} is not a keystroke: {e}"));
    h.cx.dispatch_keystroke(window, parsed);
}
fn notices(h: &AppHarness) -> Vec<String> {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(n, _)| n.text.to_string())
            .collect()
    })
}
fn accepted(request: &hbs_runs::RunRequest) -> ReviewedRunInput {
    ReviewedRunInput {
        file: request.file.clone(),
        lines: Arc::from([ReviewedLine {
            file: request.file.clone(),
            line: NonZeroU32::new(4).unwrap(),
            text: "  main.on".into(),
            impact: RunImpact::Energize,
        }]),
    }
}

/// FR-ALL-05: lines accepted in one run of the app are reviewed before the first run of the
/// next one. The record lives in the app's local folder.
#[gpui::test]
fn lines_accepted_before_a_restart_are_reviewed_before_the_first_run_after_it(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-ui2-reviewed-restart");
    let request = hbs_runs::fixtures::request();
    let mut a = AppHarness::start(cx_a, scratch.inputs()).unwrap();
    a.settle();
    let runs = a.read(|s, _| s.models().runs().unwrap().clone());
    runs.update(&mut a.cx, |r, cx| r.note_reviewed(accepted(&request), cx));
    a.settle();
    assert!(scratch.folders().local.join(RECORD_FILE).is_file());
    let mut main = a.main_window();
    assert!(!main.simulate_close());
    a.settle();
    assert_eq!(a.read(|s, _| s.main_window()), None);
    drop(a);

    let mut b = AppHarness::start(cx_b, scratch.inputs()).unwrap();
    b.settle();
    let runs = b.read(|s, _| s.models().runs().unwrap().clone());
    let shown = runs
        .update(&mut b.cx, |r, _| r.run_review(&request, false))
        .unwrap_or_else(|| panic!("the first run after the restart skipped the review"));
    assert_eq!(
        &*shown.entries,
        &[(accepted(&request), InputMatch::SameBytes)]
    );
    scratch.finish();
}

/// FR-UXB-4: the confirmation of Ctrl+Shift+F5 is drawn in the run panel; when the panel asks,
/// the assembly brings it forward over the results panel.
#[gpui::test]
fn the_run_panel_comes_forward_when_it_shows_a_rerun_confirmation(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2-reveal-review");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let shell = h.read(|a, _| a.shell()).unwrap();
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, false, w, cx)
        })
    })
    .unwrap();
    main.draw();
    let active = |h: &mut AppHarness| {
        h.cx.read(|cx| {
            shell.read(cx).state().regions[Region::Bottom.index()]
                .active_panel
                .clone()
        })
    };
    assert_eq!(active(&mut h).as_deref(), Some(hbstudio::PANEL_RESULTS));
    let panel = h.read(|a, _| a.run_panel()).unwrap();
    panel.update(&mut h.cx, |_, cx| cx.emit(hbs_view_run::RevealReview));
    h.settle();
    assert_eq!(active(&mut h).as_deref(), Some(hbstudio::PANEL_RUN));
    scratch.finish();
}

/// FR-UXB-5: Ctrl+Shift+F12 with nothing that can carry the request is not ignored: a notice
/// gives the reason and what to do.
#[gpui::test]
fn make_safe_that_cannot_be_sent_says_why_and_what_to_do(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2-make-safe");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.main_window().draw();
    let before = notices(&h).len();
    press(&mut h, "ctrl-shift-f12");
    h.settle();
    let after = notices(&h);
    assert_eq!(after.len(), before + 1, "{after:?}");
    assert_eq!(
        after.last().map(String::as_str),
        Some(
            "Make safe · Unavailable (Disconnected) · The request was not sent: check the devices directly"
        )
    );
    scratch.finish();
}

/// FR-GAP-12: the channels an earlier session left with an energize intent are named at start,
/// with what to do, without opening the bench panel: [안전 상태로] without a connection, or a
/// direct check (FX-SAFE R1).
#[gpui::test]
fn channels_left_energized_by_an_earlier_session_are_named_at_start(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2-left-energized");
    let store = scratch.root().join("station");
    scratch.write(
        &store.join("energize.json"),
        include_bytes!("../../../../fixtures/s3/store/energize.json"),
    );
    let places = hbs_workspace::PackPlaceInputs::new(Arc::from(scratch.product_place()))
        .with_trust_root(hbs_workspace::StoreRoot::new(store));
    let mut h = AppHarness::start(cx, scratch.inputs().with_pack_places(places)).unwrap();
    h.settle();
    assert!(
        notices(&h).iter().any(|n| n
            == "May still be energized · Bench example_bench · Device supply · Endpoint output · Channel 1 · Role main · Make safe sends their saved safety plan without connecting the bench, or check the devices directly"),
        "{:?}",
        notices(&h)
    );
    scratch.finish();
}

/// FR-FNB-8: a project that never ran has no record folder; its history is empty, not an
/// error.
#[gpui::test]
fn a_project_that_never_ran_has_an_empty_history(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2-no-runs");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let history = runs.read_with(&h.cx, |r, _| r.snapshot().history.clone());
    assert!(
        matches!(&history, hbs_runs::HistoryState::Ready(entries) if entries.is_empty()),
        "{history:?}"
    );
    scratch.finish();
}

/// FR-UXB-6: a new request over proposals not yet accepted says so and sends nothing; the same
/// request sent again over the same review goes.
#[gpui::test]
fn a_new_request_over_unreviewed_proposals_is_told_first_and_goes_when_sent_again(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-ui2-unreviewed");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let (model, panel) =
        h.read(|a, _| (a.models().assist().clone(), a.conversation_panel().unwrap()));
    let line = hbs_assist::Agent::Claude
        .resolve(hbs_assist::AgentInputs::<()> {
            claude: Ok(scratch.root().join("example.exe")),
            copilot: Err(()),
            codex: Err::<hbs_assist::CodexPaths, _>(()),
            local_app_data: Err(()),
        })
        .unwrap();
    model.update(&mut h.cx, |a, cx| {
        let t = a.ask_to_launch(line, cx).unwrap();
        a.accept_launch(&t, cx).unwrap();
        assert!(a.opened(&t, cx));
        let row = hbs_assist::ReviewRow {
            file: 0,
            unit: Some(0),
            name: "example.hbt".into(),
            before: "  wait 1 ms".into(),
            after: "  wait 2 ms".into(),
            notes: Arc::from([]),
            selectable: true,
            stale: false,
            individual: false,
        };
        let shown = a.review();
        let mut review = (*shown).clone();
        review.rows = Arc::from([row]);
        assert!(a.publish_review(&shown, review, cx));
    });
    let submit = |h: &mut AppHarness| {
        panel.update(&mut h.cx, |_, cx| {
            cx.emit(hbs_view_conversation::ConversationAction::Submit(
                "and the voltage too".into(),
            ))
        });
        h.settle();
    };
    submit(&mut h);
    model.read_with(&h.cx, |m, _| {
        assert_eq!(m.review().rows.len(), 1, "the proposal is kept");
        assert!(matches!(
            m.conversation().phase,
            hbs_assist::Phase::Ready(_)
        ));
        let row = m.conversation().rows.back().cloned().unwrap();
        assert_eq!(row.caption.english, "Unreviewed proposals remain");
        assert!(
            row.body_in(hbs_assist::Language::Korean)
                .contains("아직 수락하지 않은 제안 조각 1개가 있습니다")
        );
    });
    submit(&mut h);
    model.read_with(&h.cx, |m, _| {
        // Sent: the turn began, which replaces the review.
        assert!(m.review().rows.is_empty(), "the second send went");
        assert!(
            m.conversation()
                .rows
                .iter()
                .any(|r| r.body.as_ref() == "and the voltage too")
        );
    });
    scratch.finish();
}
