use super::events::{Events, os_exit, phase, supervisor};
use crate::{
    scenario as editor, start,
    support::{AppHarness, ScratchApp},
};
use gpui::{Context, Entity, Focusable, Subscription, TestAppContext};
use hbs_runs::{EndCause, HistoryState, Phase, RunScope, RunView, RunsEvent};
use hbs_station::{SessionState, StationEvent};
use hbs_ui::tree::Tree;
use hbs_view_results::{LinkState, ShownRecord};
use hbs_view_run::{ConfirmState, RunPanelEvent};
use hbs_workspace::{CheckLayer, DocumentId, NavLineEvent, NavTarget};
use hbstudio::{AppInputs, fixtures::part4 as hand};
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub(super) fn launch(
    cx: &mut TestAppContext,
    scratch: &ScratchApp,
    inputs: AppInputs,
) -> (AppHarness, DocumentId) {
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    // A real engine holds its runs on a real-time lease, and a child that starts or ends late
    // keeps the test executor waiting without a deadlock (LOAD-3).
    h.keep_lease();
    h.pulse();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    let doc = editor::open(&mut h, scratch, hand::TEST_PATH, NavTarget::Start);
    let fresh = h.read(|a, cx| {
        a.models()
            .station()
            .unwrap_or_else(|| panic!("station model is absent"))
            .read(cx)
            .snapshot()
    });
    assert_eq!((fresh.generation, &fresh.session), (0, &SessionState::Idle));
    (h, doc)
}
pub(super) fn choose_dut(h: &mut AppHarness, scratch: &ScratchApp) {
    let title = h.read(
        |a, cx| match a.models().settings().read(cx).snapshot().language() {
            hbs_workspace::Language::English => "Workspace: Choose DUT profile",
            hbs_workspace::Language::Korean => "작업공간: DUT 프로필 고르기",
        },
    );
    editor::run_title(h, title);
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
    let dut = h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone());
    assert_eq!(
        dut.as_deref(),
        Some(scratch.project_path(hand::DUT_PATH).as_path())
    );
}
pub(super) fn events(h: &mut AppHarness) -> (Events<RunsEvent>, Events<StationEvent>) {
    let (runs, station) = h.read(|a, _| {
        (
            a.models()
                .runs()
                .unwrap_or_else(|| panic!("runs model is absent"))
                .clone(),
            a.models()
                .station()
                .unwrap_or_else(|| panic!("station model is absent"))
                .clone(),
        )
    });
    (Events::watch(h, &runs), Events::watch(h, &station))
}
pub(super) fn confirm_file(h: &mut AppHarness, expected: ConfirmState) {
    let before = h.read(|a, cx| {
        a.models()
            .station()
            .unwrap_or_else(|| panic!("station model is absent"))
            .read(cx)
            .snapshot()
            .generation
    });
    let (dialog, list) = super::choices::open(h);
    let choices = h.cx.read(|cx| dialog.read(cx).frame().choices.unwrap());
    let test = choices
        .iter()
        .find(|choice| matches!(choice.scope, Some(RunScope::Test(_))))
        .expect("test scope");
    let file = choices
        .iter()
        .find(|choice| choice.scope == Some(RunScope::File))
        .expect("file scope");
    super::choices::enter(h, &list, &test.title);
    assert!(h.cx.read(|cx| matches!(dialog.read(cx).frame().scope, Some(RunScope::Test(_)))));
    super::choices::enter(h, &list, &file.title);
    assert_eq!(
        h.cx.read(|cx| dialog.read(cx).frame().scope),
        Some(RunScope::File)
    );
    assert_eq!(
        h.cx.read(|cx| dialog.read(cx).frame().confirm),
        Some(expected)
    );
    assert_eq!(
        h.read(|a, cx| a
            .models()
            .station()
            .unwrap_or_else(|| panic!("station model is absent"))
            .read(cx)
            .snapshot()
            .generation),
        before
    );
    crate::run::choices::confirm_from_choices(h);
    let (state, generation) = h.read(|a, cx| {
        (
            dialog.read(cx).frame(),
            a.models().station().unwrap().read(cx).snapshot().generation,
        )
    });
    assert!(
        matches!(state.confirm, Some(ConfirmState::Working(_))) || generation > before,
        "keyboard confirmation did not start the request: {:?}, {:?}, generation {generation}",
        state.confirm,
        state.message
    );
}
fn paste(h: &mut AppHarness, doc: DocumentId, offset: usize, new: &str) {
    editor::focus_view(h, doc);
    editor::caret_at(h, doc, offset);
    editor::set_clipboard(h, new);
    editor::press(h, "ctrl-v");
    h.settle();
}
fn text_errors(h: &AppHarness, doc: DocumentId) -> usize {
    editor::analysis(h, doc)
        .unwrap_or_else(|| panic!("expected analysis of the open test"))
        .findings
        .iter()
        .filter(|f| f.layer == CheckLayer::Text)
        .count()
}
fn shown(h: &AppHarness) -> Arc<ShownRecord> {
    h.read(|a, cx| {
        a.results_view()
            .unwrap_or_else(|| panic!("results view is absent"))
            .read(cx)
            .frame()
            .shown
    })
    .unwrap_or_else(|| panic!("no record selected in results"))
}
fn check_passes(h: &AppHarness, run: &RunView) {
    let outcome = run
        .outcome
        .as_ref()
        .unwrap_or_else(|| panic!("ended run has no outcome"));
    assert_eq!(
        outcome.cause,
        EndCause::Finished,
        "engine outcome: {outcome:?}"
    );
    let record = outcome
        .results
        .as_ref()
        .unwrap_or_else(|error| panic!("reading recorded run: {error:?}"));
    assert_eq!(record.header().target.as_str(), "simulated");
    assert_eq!(
        record
            .result()
            .tests
            .iter()
            .map(|t| (t.title.as_str(), t.verdict.kind().as_str()))
            .collect::<Vec<_>>(),
        [
            (hand::TEST_TITLES[0], "pass"),
            (hand::TEST_TITLES[1], "pass")
        ]
    );
    assert!(!record.verdicts().is_empty());
    assert!(
        record
            .verdicts()
            .iter()
            .all(|v| v.source.as_str() == "simulated")
    );
    let shown = shown(h);
    assert_eq!(shown.stage, hand::SIMULATED_STAGE);
    assert_eq!(shown.source, Some(hand::SOURCE));
    assert_eq!(Some(&shown.folder), run.folder.as_ref());
    for title in hand::TEST_TITLES {
        let row = shown
            .rows
            .iter()
            .find(|row| row.title.as_ref() == title)
            .unwrap_or_else(|| panic!("missing recorded test: {title}"));
        assert_eq!(
            (row.stage.as_ref(), row.word.as_ref()),
            (hand::SIMULATED_STAGE, hand::PASS)
        );
    }
}

struct Trees {
    all: Rc<RefCell<Vec<Entity<Tree>>>>,
    _watch: Subscription,
}
impl Trees {
    fn watch(cx: &mut TestAppContext) -> Self {
        let all = Rc::new(RefCell::new(Vec::new()));
        let collector = all.clone();
        let watch = cx.update(|cx| {
            cx.observe_new(move |_: &mut Tree, _, cx: &mut Context<Tree>| {
                collector.borrow_mut().push(cx.entity());
            })
        });
        Self { all, _watch: watch }
    }
    fn results_tree(&self, h: &mut AppHarness) -> Entity<Tree> {
        let results = h.read(|a, _| {
            a.results_view()
                .unwrap_or_else(|| panic!("results view is absent"))
        });
        let shell = editor::shell(h);
        let mut main = h.main_window();
        let focus = main.update(|w, cx| {
            shell
                .update(cx, |s, cx| s.activate_panel(hand::PANELS[1], true, w, cx))
                .unwrap_or_else(|error| panic!("activating results panel: {error:?}"));
            results.read(cx).focus_handle(cx)
        });
        // Install the newly visible panel’s keyboard listeners before sending Home.
        main.focus(&focus);
        main.update(|w, cx| {
            self.all
                .borrow()
                .iter()
                .find(|t| t.read(cx).focus_handle(cx).is_focused(w))
                .unwrap_or_else(|| panic!("results tree did not receive focus"))
                .clone()
        })
    }
    fn follow_first_test(&self, h: &mut AppHarness, doc: DocumentId, expected_line: usize) {
        let id = editor::line_id(&editor::text(h, doc), expected_line);
        let navigator = h.read(|a, _| a.models().navigator().clone());
        let nav = h.record::<_, NavLineEvent>(&navigator);
        let tree = self.results_tree(h);
        editor::press(h, "home");
        let mut visited = std::collections::HashSet::new();
        loop {
            let selected =
                h.cx.read(|cx| tree.read(cx).selected())
                    .unwrap_or_else(|| panic!("result tree has no selected row"));
            assert!(
                visited.insert(selected),
                "no result row followed the first test"
            );
            editor::press(h, "enter");
            h.settle();
            if nav.take().iter().any(|event| {
                matches!(event, NavLineEvent::Answered { result: Ok((document, line)), .. } if *document == doc && *line == id)
            }) {
                assert_eq!(editor::caret(h, doc), editor::line_start(&editor::text(h, doc), expected_line));
                return;
            }
            self.results_tree(h);
            editor::press(h, "down");
        }
    }
}
#[gpui::test]
async fn the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes",
    ) {
        return;
    }
    let scratch = ScratchApp::new("joined-real-engine");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let trees = Trees::watch(cx);
    let (mut h, doc) = launch(cx, &scratch, inputs);
    // A launch that fails before Runs::start produces a panel notice instead of a phase.
    let panel = h.read(|a, _| {
        a.run_panel()
            .unwrap_or_else(|| panic!("run panel is absent"))
    });
    let _unexpected_notice = h.cx.update(|cx| {
        cx.subscribe(&panel, |_, event: &RunPanelEvent, _| {
            if let RunPanelEvent::Notice(detail) = event {
                panic!("run panel reported a failure: {detail:?}");
            }
        })
    });
    let original = editor::text(&h, doc).as_str().to_owned();
    let baseline = text_errors(&h, doc);
    paste(&mut h, doc, original.len(), "test\n");
    assert!(text_errors(&h, doc) > baseline);
    editor::press(&mut h, "ctrl-z");
    h.settle();
    assert_eq!(text_errors(&h, doc), baseline);
    paste(&mut h, doc, original.len(), hand::SAVED_SUFFIX);
    assert!(editor::snapshot(&h, doc).dirty);
    choose_dut(&mut h, &scratch);
    let (run_events, station_events) = events(&mut h);
    confirm_file(&mut h, ConfirmState::SaveAndRun);
    let first = phase(&run_events, Phase::Ended).await;
    assert_eq!(os_exit(&station_events).await, 0);
    h.settle();
    let path = scratch.project_path(hand::TEST_PATH);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("{original}{}", hand::SAVED_SUFFIX)
    );
    assert!(!editor::snapshot(&h, doc).dirty);
    check_passes(&h, &first);
    assert!(matches!(
        shown(&h)
            .rows
            .iter()
            .find(|row| row.title.as_ref() == hand::TEST_TITLES[0])
            .unwrap()
            .link,
        LinkState::Same(_)
    ));
    editor::run_title(&mut h, "보기: 단계");
    h.settle();
    trees.follow_first_test(&mut h, doc, hand::FIRST_TEST_LINE);
    let tab = h.read(|a, _| a.tab_of(doc).unwrap());
    assert_eq!(
        h.cx.read(|cx| editor::shell(&h).read(cx).subview(&tab)),
        hbs_shell::SubviewId::new(hbstudio::SUBVIEW_SOURCE)
    );
    paste(&mut h, doc, 0, hand::MOVED_PREFIX);
    assert!(matches!(
        shown(&h)
            .rows
            .iter()
            .find(|row| row.title.as_ref() == hand::TEST_TITLES[0])
            .unwrap()
            .link,
        LinkState::Moved(_)
    ));
    trees.follow_first_test(&mut h, doc, hand::FIRST_TEST_LINE + 1);
    let (run_events, station_events) = events(&mut h);
    editor::press(&mut h, "ctrl-shift-f5");
    let second = phase(&run_events, Phase::Ended).await;
    assert_eq!(os_exit(&station_events).await, 0);
    h.settle();
    check_passes(&h, &second);
    assert_ne!(first.folder, second.folder);
    assert_eq!(first.request.scope, second.request.scope);
    assert_eq!(first.request.file.path, second.request.file.path);
    assert_eq!(first.request.profile_chain, second.request.profile_chain);
    assert_ne!(first.request.file.digest, second.request.file.digest);
    let history = h.read(|a, cx| {
        a.models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .history
            .clone()
    });
    assert!(
        matches!(history,HistoryState::Ready(ref rows) if rows.len()==2 && rows.iter().any(|r|Some(&r.folder)==first.folder.as_ref()) && rows.iter().any(|r|Some(&r.folder)==second.folder.as_ref()))
    );
    // The app's saved revision is current but the engine now reads different bytes.
    let changed = format!(
        "{}# changed outside the open app\n",
        std::fs::read_to_string(&path).unwrap()
    );
    scratch.write(&path, changed.as_bytes());
    let (run_events, station_events) = events(&mut h);
    confirm_file(&mut h, ConfirmState::Run);
    let refused = phase(&run_events, Phase::Ended).await;
    assert_eq!(os_exit(&station_events).await, 0);
    h.settle();
    let outcome = refused.outcome.as_ref().unwrap();
    let EndCause::Refused(refusal) = &outcome.cause else {
        panic!("expected a digest refusal: {outcome:?}");
    };
    assert!(
        refusal
            .message
            .contains(path.file_name().unwrap().to_str().unwrap()),
        "{}",
        refusal.message
    );
    assert!(
        refusal.message.contains(second.request.file.digest.hex()),
        "{}",
        refusal.message
    );
    assert!(refused.folder.is_none() && outcome.results.is_err());
    let status = h.read(|a, cx| a.run_panel().unwrap().read(cx).frame().status.unwrap());
    assert!(status.contains(refusal.message.as_str()));
    let results = h.read(|a, cx| a.results_view().unwrap().read(cx).frame());
    assert!(results.shown.is_none());
    assert!(
        results
            .message
            .as_ref()
            .is_some_and(|m| m.contains(refusal.message.as_str()))
    );
    assert!(matches!(results.history, Some(HistoryState::Ready(ref rows)) if rows.len() == 2));
    drop(_unexpected_notice);
    scratch.write(&path, editor::text(&h, doc).as_bytes());
    let engine = scratch.root().join("install/hbs.exe");
    let held = engine.with_file_name("example-held.exe");
    std::fs::rename(&engine, &held).unwrap();
    let (_, failures) = events(&mut h);
    editor::press(&mut h, "ctrl-shift-f5");
    loop {
        if let StationEvent::Changed(state) = failures.next().await
            && let SessionState::Ended(cause) = &state.session
        {
            assert!(
                matches!(cause, hbs_station::SessionEnd::Unavailable(hbs_station::EngineUnavailable::Missing{path}) if path.as_ref() == engine)
            );
            break;
        }
    }
    h.settle();
    let frame = h.read(|a, cx| a.run_panel().unwrap().read(cx).frame());
    assert_eq!(frame.start, Some(hbs_view_run::ActionState::Enabled));
    assert_eq!(frame.rerun, Some(hbs_view_run::ActionState::Enabled));
    std::fs::rename(held, engine).unwrap();
    let (starts, retry_station) = events(&mut h);
    confirm_file(&mut h, ConfirmState::Run);
    let retry = phase(&starts, Phase::Ended).await;
    assert_eq!(os_exit(&retry_station).await, 0);
    assert_eq!(retry.outcome.as_ref().unwrap().cause, EndCause::Finished);
    assert_ne!(retry.id, refused.id);
    scratch.finish();
}

#[gpui::test]
async fn welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::real::welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result",
    ) {
        return;
    }
    cx.executor().allow_parking();
    let scratch = ScratchApp::new("welcome-real-engine");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    let welcome = h.read(|a, _| a.welcome_view().unwrap());
    let base = scratch.root().to_path_buf();
    let root = base.join("hbstudio-example");
    h.main_window().draw();
    assert!(
        h.main_window()
            .update(|w, cx| welcome.focus_handle(cx).is_focused(w))
    );
    editor::press(&mut h, "enter");
    assert!(h.cx.did_prompt_for_paths());
    h.cx.simulate_path_prompt_response(|p| {
        assert!(p.directories && !p.multiple && !p.files);
        Some(vec![base])
    });
    h.settle();
    let (ctx, doc) = h.read(|a, cx| {
        let docs = a.models().documents().read(cx);
        (
            a.models().context().read(cx).snapshot(),
            docs.ids()
                .into_iter()
                .find(|id| docs.snapshot(*id).unwrap().path.ends_with("welcome.hbt"))
                .unwrap(),
        )
    });
    assert_eq!(
        ctx.dut.as_deref(),
        Some(root.join("board.dut.toml").as_path())
    );
    assert!(ctx.bench.is_none());
    assert_eq!(ctx.target, Some(hbs_workspace::Target::Simulation));
    assert!(std::fs::read_dir(&root).unwrap().all(|f| {
        !f.unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".bench.toml")
    }));
    assert_eq!(text_errors(&h, doc), 0);
    let (run_events, station_events) = events(&mut h);
    confirm_file(&mut h, ConfirmState::Run);
    let end = phase(&run_events, Phase::Ended).await;
    assert_eq!(os_exit(&station_events).await, 0);
    h.settle();
    let outcome = end.outcome.as_ref().unwrap();
    assert_eq!(outcome.cause, EndCause::Finished, "{outcome:?}");
    let result = outcome.results.as_ref().unwrap();
    assert_eq!(result.header().target.as_str(), "simulated");
    assert_eq!(result.result().tests.len(), 1);
    assert_eq!(result.result().tests[0].title, "Welcome banner");
    assert_eq!(result.result().tests[0].verdict.kind().as_str(), "pass");
    assert!(!result.verdicts().is_empty());
    assert!(
        result
            .verdicts()
            .iter()
            .all(|v| v.source.as_str() == "simulated")
    );
    let displayed = shown(&h);
    assert_eq!(
        (displayed.stage.as_ref(), displayed.source),
        (hand::SIMULATED_STAGE, Some(hand::SOURCE))
    );
    assert_eq!(Some(&displayed.folder), end.folder.as_ref());
    assert!(
        displayed
            .rows
            .iter()
            .any(|r| r.title.as_ref() == "Welcome banner"
                && r.stage == hand::SIMULATED_STAGE
                && r.word.as_ref() == hand::PASS)
    );
    drop(h);
    scratch.finish();
}
