//! Package FX-START (FR judgment 96 wave 3; FR-UXB-25, FR-GAP-10 (2), FR-FNB-27, judgment D-28's
//! screen share) through the assembly: the run settings' files, tag, DUT profiles and image file
//! reach the real `hbs.exe` and `hbs-sim.exe` through the control `Start`, and the engine runs
//! them as `hbs run` does. Each test runs under the bounded supervisor and waits for the models'
//! events (the run's end, the session's exit), never sleeps.
//!
//! The project is the example (`support::engine::install`): `tests/pair_a.hbt` and
//! `tests/pair_b.hbt` share the tag `pair`, `ecu_b` extends `ecu_a`, both declare the image
//! `app`. The command-line runs the tests compare with are the scratch install's `hbs.exe run`
//! of the same files, written under the scratch folder.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, EventEmitter, TestAppContext};
use hbs_runs::{EndCause, Phase, RunScope, RunView, RunsEvent};
use hbs_schema::Name;
use hbs_station::{SessionEnd, SessionState, StationEvent};
use hbs_view_run::{ConfirmState, RunSettingsView};
use hbs_workspace::NavTarget;
use std::{
    cell::RefCell,
    collections::VecDeque,
    ffi::OsString,
    fs,
    future::poll_fn,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    task::{Poll, Waker},
    time::Duration,
};

const PAIR_A: &str = "tests/pair_a.hbt";
const PAIR_B: &str = "tests/pair_b.hbt";
const ECU_A: &str = "duts/ecu_a.dut.toml";
const ECU_B: &str = "duts/ecu_b.dut.toml";

pub(crate) fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(
        name,
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
}

/// The events of an entity in order, awaited one at a time.
pub(crate) struct Events<E> {
    pending: Rc<RefCell<(VecDeque<E>, Option<Waker>)>>,
    _subscription: gpui::Subscription,
}
impl<E: Clone + 'static> Events<E> {
    pub(crate) fn watch<T: EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
        let pending = Rc::new(RefCell::new((VecDeque::new(), None::<Waker>)));
        let sink = pending.clone();
        let subscription = h.cx.update(|cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                let mut pending = sink.borrow_mut();
                pending.0.push_back(event.clone());
                if let Some(waker) = pending.1.take() {
                    waker.wake();
                }
            })
        });
        Self {
            pending,
            _subscription: subscription,
        }
    }
    pub(crate) async fn next(&self) -> E {
        poll_fn(|cx| {
            let mut pending = self.pending.borrow_mut();
            match pending.0.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    pending.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

/// The assembly over the scratch install with the example open, `opened` open in a tab and
/// `ecu_a` chosen from the palette, as a person does. The real engine holds a run on a lease of
/// 3 s of real time: the lease and the test clock's pulse are taken before any session (package
/// LOAD-8, as `run::real::launch` since LOAD-3), so the heartbeat goes each half second of real
/// time whenever the foreground runs, also while the test reads and draws between two events of
/// the run. Before, it went only when the test clock moved (`advance_clock` after each event of
/// the runs, or a park).
pub(crate) fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, opened: &str) -> AppHarness {
    let inputs = crate::support::engine::install(scratch);
    // A copy of `ecu_a` that pins its own image's digest (FR-FNB-27). The digest is the one of
    // the example's `build/ecu_a/app.elf`, read here (`hbs run` checks it, not this test).
    let profile = fs::read_to_string(scratch.project_path(ECU_A)).unwrap();
    let pinned = profile.replacen("name = \"ecu_a\"", "name = \"ecu_pin\"", 1).replacen(
        "app = \"../build/ecu_a/app.elf\"",
        "app = { path = \"../build/ecu_a/app.elf\", sha256 = \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\" }",
        1,
    );
    assert!(pinned.contains("ecu_pin") && pinned.contains("sha256:aaaa"));
    scratch.write(
        &scratch.project_path("duts/ecu_pin.dut.toml"),
        pinned.as_bytes(),
    );
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.keep_lease();
    h.pulse();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    editor::open(&mut h, scratch, opened, NavTarget::Start);
    editor::run_title(&mut h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = editor::shell(&h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(&mut h, "enter");
    h.settle();
    h
}

/// F4: the run settings of the active tab.
pub(crate) fn settings(h: &mut AppHarness) -> Entity<RunSettingsView> {
    editor::press(h, "f4");
    h.main_window().draw();
    h.settle();
    h.read(|a, _| a.run_settings())
        .unwrap_or_else(|| panic!("F4 did not open the run settings"))
}

/// The settings' own path of the project file `relative` (a test file or a DUT profile).
pub(crate) fn listed(scratch: &ScratchApp, relative: &str) -> Arc<Path> {
    Arc::from(scratch.project_path(relative).as_path())
}

pub(crate) fn update<R>(
    h: &mut AppHarness,
    view: &Entity<RunSettingsView>,
    change: impl FnOnce(&mut RunSettingsView, &mut gpui::Context<RunSettingsView>) -> R,
) -> R {
    let result = h.cx.update(|cx| view.update(cx, change));
    h.main_window().draw();
    h.settle();
    result
}

/// The settings' confirmation, as its button does.
pub(crate) fn confirm(h: &mut AppHarness, view: &Entity<RunSettingsView>) {
    let confirmed = h
        .main_window()
        .update(|w, cx| view.update(cx, |v, cx| v.confirm(w, cx)));
    if let Err(error) = confirmed {
        panic!("{}", error.text(hbs_ui::UiLanguage::English));
    }
    h.settle();
}

/// The runs that end until `count` of them ended, then the session's exit.
pub(crate) async fn ended(
    h: &mut AppHarness,
    runs: &Events<RunsEvent>,
    session: &Events<StationEvent>,
    count: usize,
) -> Vec<Arc<RunView>> {
    let mut ended: Vec<Arc<RunView>> = Vec::new();
    while ended.len() < count {
        match runs.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = s.current.as_ref()
                    && run.phase == Phase::Ended
                    && !ended.iter().any(|seen| seen.id == run.id)
                {
                    ended.push(run.clone());
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("control during run: {detail:?}"),
            _ => {}
        }
    }
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let SessionState::Ended(end) = &s.session
        {
            assert!(matches!(end, SessionEnd::Exited { code: 0 }), "{end:?}");
            break;
        }
    }
    h.settle();
    ended
}

pub(crate) fn watch(h: &mut AppHarness) -> (Events<RunsEvent>, Events<StationEvent>) {
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    (Events::watch(h, &runs), Events::watch(h, &station))
}

/// `hbs run <args> --simulated --out <scratch>\<out>` of the scratch install, in the project:
/// its one run folder.
pub(crate) fn command_line(scratch: &ScratchApp, args: &[&str], out: &str) -> PathBuf {
    let out = scratch.root().join(out);
    let mut all: Vec<OsString> = vec!["run".into()];
    all.extend(args.iter().map(|arg| {
        if arg.ends_with(".hbt") || arg.ends_with(".dut.toml") || arg.ends_with(".suite.toml") {
            scratch.project_path(arg).into_os_string()
        } else {
            OsString::from(arg)
        }
    }));
    all.extend([
        "--simulated".into(),
        "--out".into(),
        out.clone().into_os_string(),
    ]);
    let ran = hbs_testkit::run_bounded(
        &scratch.root().join("install").join("hbs.exe"),
        &all,
        scratch.project_root(),
        b"",
        hbs_testkit::Limits {
            case: Duration::from_secs(60),
            reap: Duration::from_secs(10),
        },
    );
    assert!(
        matches!(ran.exit_code, Some(0..=3)),
        "{:?}: {}",
        ran.exit_code,
        String::from_utf8_lossy(&ran.stderr)
    );
    let folders: Vec<PathBuf> = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "inputs"))
        .collect();
    let [folder] = folders.as_slice() else {
        panic!("one run folder in {}: {folders:?}", out.display());
    };
    folder.clone()
}

/// The record of the app's run `run` is the record of the command line's in `cli`, the header's
/// masked fields excepted (`hbs_wire.md` 8: the tool's version, the run id, the start time, the
/// inputs' paths): the same header otherwise and the same lines after it, byte for byte.
pub(crate) fn same_record(run: &RunView, cli: &Path) {
    let app = run
        .folder
        .as_deref()
        .unwrap_or_else(|| panic!("no folder: {run:?}"));
    let read = |folder: &Path| {
        hbs_runs::fixtures::read_record(folder)
            .unwrap_or_else(|error| panic!("{}: {error:?}", folder.display()))
    };
    let mask = |folder: &Path| {
        let mut header = read(folder).header().clone();
        header.tool.version.clear();
        header.run.clear();
        header.started_utc.clear();
        for input in &mut header.inputs {
            input.path.clear();
        }
        header.path_kinds.clear();
        header
    };
    assert_eq!(mask(app), mask(cli));
    let lines = |folder: &Path| {
        let text = fs::read_to_string(folder.join("run.jsonl")).unwrap();
        text.split('\n')
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(app), lines(cli));
}

/// Acceptance 1, the first case (FR-UXB-25, FR-GAP-10 (2)): in the settings of `pair_a.hbt`,
/// changed and not saved, the person chooses `pair_b.hbt` too and the tag `pair` (in both
/// files). The confirmation says `저장하고 실행`; it saves the file and starts one run of both
/// files; the record is the one of `hbs run pair_a.hbt pair_b.hbt --tag pair` of the saved files
/// (header masked), its tests `Supply on` and `Ignition still open`, not `Console open`.
/// `pair_b.hbt` is open in a tab under another spelling of its path (`TESTS\pair_b.hbt`), so the
/// workspace answers the run's open of the chosen path with that tab (`fix.md` F7). The slips:
/// the second file dropped (before F7, in silence, when its tab's path was spelled otherwise),
/// the tag of the first file only, the change not saved before the run (the engine would refuse
/// the digest), two runs for two files, a run digest the engine refuses.
#[gpui::test]
async fn two_files_and_a_tag_are_one_run_and_the_command_lines_record(cx: &mut TestAppContext) {
    if supervised("fx_start::two_files_and_a_tag_are_one_run_and_the_command_lines_record") {
        return;
    }
    let scratch = ScratchApp::new("fx-start-files");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch, PAIR_A);
    let other_spelling = scratch.project_path("TESTS/pair_b.hbt");
    h.update(|a, cx| a.open_document(&other_spelling, NavTarget::Start, cx));
    h.settle();
    editor::document_at(&h, &other_spelling);
    editor::open(&mut h, &scratch, PAIR_A, NavTarget::Start);
    let doc = editor::document_at(&h, &scratch.project_path(PAIR_A));
    let end = editor::text(&h, doc).as_str().len();
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, end);
    editor::set_clipboard(&h, "\n# FX-START: saved by the run\n");
    editor::press(&mut h, "ctrl-v");
    h.settle();
    assert!(editor::snapshot(&h, doc).dirty);
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_files(vec![listed(&scratch, PAIR_A), listed(&scratch, PAIR_B)], cx)
    })
    .unwrap();
    let pair = RunScope::Tag(Name::new("pair").unwrap());
    update(&mut h, &view, |v, cx| v.select_scope(pair.clone(), cx)).unwrap();
    let frame = h.cx.read(|cx| view.read(cx).frame());
    assert_eq!(
        &*frame.chosen_files,
        [listed(&scratch, PAIR_A), listed(&scratch, PAIR_B)]
    );
    assert_eq!(frame.scope, Some(pair));
    assert_eq!(frame.confirm, Some(ConfirmState::SaveAndRun));
    let (runs, session) = watch(&mut h);
    confirm(&mut h, &view);
    let run = ended(&mut h, &runs, &session, 1).await.remove(0);
    assert!(!editor::snapshot(&h, doc).dirty);
    let outcome = run.outcome.as_ref().unwrap();
    assert_eq!(outcome.cause, EndCause::Finished, "{outcome:?}");
    let results = outcome.results.as_ref().unwrap();
    let titles: Vec<&str> = results
        .result()
        .tests
        .iter()
        .map(|test| test.title.as_str())
        .collect();
    assert_eq!(titles, ["Supply on", "Ignition still open"]);
    let cli = command_line(
        &scratch,
        &[PAIR_A, PAIR_B, "--dut", ECU_A, "--tag", "pair"],
        "cli",
    );
    same_record(&run, &cli);
    drop(h);
    scratch.finish();
}

/// Acceptance 1, the second case (judgment D-28's screen share): `ecu_a` and `ecu_b` chosen for
/// `pair_a.hbt` are two runs, one after the other, each its own record of its own profile: the
/// record of `hbs run pair_a.hbt --dut <profile>` (header masked). `ecu_b`'s rail is 24 V, so its
/// `Supply on` fails: the panel's series puts it first, then `ecu_a`'s. The slips: one run for
/// two profiles, the second run with the first profile's inputs, the second profile's record in
/// the first's folder, the series in the order the runs ran.
#[gpui::test]
async fn two_profiles_are_two_runs_and_the_worst_stands_first(cx: &mut TestAppContext) {
    if supervised("fx_start::two_profiles_are_two_runs_and_the_worst_stands_first") {
        return;
    }
    let scratch = ScratchApp::new("fx-start-profiles");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch, PAIR_A);
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_duts(vec![listed(&scratch, ECU_A), listed(&scratch, ECU_B)], cx)
    })
    .unwrap();
    update(&mut h, &view, |v, cx| v.select_scope(RunScope::File, cx)).unwrap();
    let frame = h.cx.read(|cx| view.read(cx).frame());
    assert_eq!(
        &*frame.chosen_profiles,
        [listed(&scratch, ECU_A), listed(&scratch, ECU_B)]
    );
    assert_eq!(frame.confirm, Some(ConfirmState::Run));
    let panel = h.read(|a, _| a.run_panel().unwrap());
    let first_rows = Rc::new(RefCell::new(None));
    let sample = first_rows.clone();
    let _watch_rows = h.cx.update(|cx| {
        cx.observe(&panel, move |panel, cx| {
            let panel = panel.read(cx);
            if sample.borrow().is_none() && panel.frame().phase == Some(Phase::Running) {
                *sample.borrow_mut() = Some(panel.series_lines());
            }
        })
    });
    let (runs, session) = watch(&mut h);
    confirm(&mut h, &view);
    // These are the engine's actual Changed events, including the first run while the second
    // profile is queued. The simulator may finish before a later read of the current snapshot.
    loop {
        let RunsEvent::Changed(snapshot) = runs.next().await else {
            continue;
        };
        let Some(run) = &snapshot.current else {
            continue;
        };
        assert_ne!(
            run.phase,
            Phase::Ended,
            "first run ended without reporting Running"
        );
        if run.phase == Phase::Running {
            let series = snapshot.series.as_ref().expect("the two-profile queue");
            assert_eq!(
                &*series.profiles,
                [listed(&scratch, ECU_A), listed(&scratch, ECU_B)]
            );
            assert!(series.ended.is_empty());
            assert!(series.stopped.is_none());
            assert!(run.in_series);
            assert_eq!(run.request.profile_chain[0].path, series.profiles[0]);
            break;
        }
    }
    let ended = ended(&mut h, &runs, &session, 2).await;
    let rows = first_rows
        .borrow()
        .as_ref()
        .expect("Run panel while the first profile was running")
        .clone();
    assert_eq!(
        rows.iter()
            .map(|(text, _)| text.as_ref())
            .collect::<Vec<_>>(),
        [
            "DUT 프로필별 실행 · 0 / 2",
            "ecu_a.dut.toml · 실행 중",
            "ecu_b.dut.toml · 아직 실행하지 않음",
        ]
    );
    assert_ne!(ended[0].folder, ended[1].folder);
    for (run, (profile, out)) in ended.iter().zip([(ECU_A, "cli-a"), (ECU_B, "cli-b")]) {
        assert_eq!(
            *run.request.profile_chain[0].path,
            *scratch.project_path(profile)
        );
        assert_eq!(
            run.outcome.as_ref().map(|outcome| &outcome.cause),
            Some(&EndCause::Finished)
        );
        same_record(
            run,
            &command_line(&scratch, &[PAIR_A, "--dut", profile], out),
        );
    }
    let series = h
        .read(|a, cx| {
            a.models()
                .runs()
                .unwrap()
                .read(cx)
                .snapshot()
                .series
                .clone()
        })
        .unwrap_or_else(|| panic!("no series"));
    let worst: Vec<_> = series.worst_first().iter().map(|run| run.id).collect();
    assert_eq!(worst, [ended[1].id, ended[0].id]);
    let lines: Vec<String> = h.read(|a, cx| {
        a.run_panel()
            .unwrap()
            .read(cx)
            .series_lines()
            .iter()
            .map(|(text, _)| text.to_string())
            .collect()
    });
    assert_eq!(
        lines,
        [
            "DUT 프로필별 실행 · 2 / 2",
            "ecu_b.dut.toml · 끝남 · 시뮬레이션 실행 · 판정 · 실패 1",
            "ecu_a.dut.toml · 끝남 · 시뮬레이션 실행 · 판정 · 통과 1",
        ]
    );
    let shell = h.read(|a, _| a.shell().unwrap());
    let mut window = h.main_window();
    window
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_RUN, true, w, cx)
            })
        })
        .unwrap();
    window.draw();
    let mut bounds = |selector: &'static str| {
        window
            .cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing series cell: {selector}"))
    };
    let count = bounds("section-hint-2 / 2");
    let mut previous_y = count.center().y;
    for (name, verdict) in [
        ("text:ecu_b", "text:끝남 · 시뮬레이션 실행 · 판정 · 실패 1"),
        ("text:ecu_a", "text:끝남 · 시뮬레이션 실행 · 판정 · 통과 1"),
    ] {
        let key = bounds(name);
        let value = bounds(verdict);
        assert!(key.center().y > previous_y, "{key:?} after {previous_y:?}");
        assert!(key.right() <= value.left(), "{key:?}, {value:?}");
        assert!(
            value.top() <= key.center().y && key.center().y <= value.bottom(),
            "{key:?}, {value:?}"
        );
        previous_y = key.center().y;
    }
    drop(window);
    // `fix.md` F2: a run of one profile after the series is no run of it; the series' lines
    // and its two-profile count go with it.
    let doc = editor::document_at(&h, &scratch.project_path(PAIR_A));
    editor::focus_view(&mut h, doc);
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_duts(vec![listed(&scratch, ECU_A)], cx)
    })
    .unwrap();
    update(&mut h, &view, |v, cx| v.select_scope(RunScope::File, cx)).unwrap();
    let (runs, session) = watch(&mut h);
    confirm(&mut h, &view);
    let alone = self::ended(&mut h, &runs, &session, 1).await.remove(0);
    assert!(!alone.in_series);
    let (series, lines) = h.read(|a, cx| {
        (
            a.models()
                .runs()
                .unwrap()
                .read(cx)
                .snapshot()
                .series
                .clone(),
            a.run_panel().unwrap().read(cx).series_lines(),
        )
    });
    assert!(series.is_none(), "{series:?}");
    assert!(lines.is_empty(), "{lines:?}");
    drop(h);
    scratch.finish();
}

/// Acceptance 1, the third case (FR-FNB-27): in the settings of `s2_flash.hbt`, the image row
/// `app` asks for a file through the system's path window (files only, one), and the file
/// chosen (`ecu_b`'s `app.elf`) is the run's image: the header holds its hash, and the record is
/// the one of `hbs run --image app=<file>`. With `ecu_pin`, whose profile pins another digest,
/// the same choice is the preflight refusal `image-digest-mismatch`, as on the command line.
/// The slips: the window asking for folders or several files, the choice dropped (the profile's
/// own file hashed), the choice taken over the pin.
#[gpui::test]
async fn an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it(
    cx: &mut TestAppContext,
) {
    if supervised("fx_start::an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it")
    {
        return;
    }
    let scratch = ScratchApp::new("fx-start-image");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let test = "tests/s2_flash.hbt";
    let mut h = launch(cx, &scratch, test);
    let doc = editor::document_at(&h, &scratch.project_path(test));
    let image = scratch.project_path("build/ecu_b/app.elf");
    let mut records = Vec::new();
    for (profile, out) in [(ECU_A, "cli-a"), ("duts/ecu_pin.dut.toml", "cli-pin")] {
        editor::focus_view(&mut h, doc);
        let (view, list) = crate::run::choices::open(&mut h);
        update(&mut h, &view, |v, cx| {
            v.select_duts(vec![listed(&scratch, profile)], cx)
        })
        .unwrap();
        update(&mut h, &view, |v, cx| v.select_scope(RunScope::File, cx)).unwrap();
        let frame = h.cx.read(|cx| view.read(cx).frame());
        let Some(Ok(names)) = frame.images.clone() else {
            panic!("the profile's images: {:?}", frame.images);
        };
        assert_eq!(
            names.iter().map(|n| n.as_str()).collect::<Vec<_>>(),
            ["app"]
        );
        crate::run::choices::enter(&mut h, &list, "이미지 · app");
        h.settle();
        assert!(h.cx.did_prompt_for_paths());
        let chosen = image.clone();
        h.cx.simulate_path_prompt_response(move |options| {
            assert!(options.files && !options.directories && !options.multiple);
            Some(vec![chosen])
        });
        h.main_window().draw();
        h.settle();
        let frame = h.cx.read(|cx| view.read(cx).frame());
        assert_eq!(frame.image_overrides.len(), 1);
        assert_eq!(*frame.image_overrides[0].path, *image);
        let (runs, session) = watch(&mut h);
        confirm(&mut h, &view);
        let run = ended(&mut h, &runs, &session, 1).await.remove(0);
        let cli = command_line(
            &scratch,
            &[
                test,
                "--dut",
                profile,
                "--image",
                &format!("app={}", image.display()),
            ],
            out,
        );
        same_record(&run, &cli);
        let results = run
            .outcome
            .as_ref()
            .unwrap()
            .results
            .as_ref()
            .unwrap()
            .clone();
        let images: Vec<String> = results
            .header()
            .images
            .iter()
            .map(|image| format!("{}={}", image.name.as_str(), image.input.as_str()))
            .collect();
        let refusals: Vec<String> = results
            .refusal()
            .map(|refused| refused.preflight.iter().map(|r| r.kind.clone()).collect())
            .unwrap_or_default();
        records.push((images, refusals));
    }
    let [(images, refusals), (pinned_images, pinned_refusals)] = records.as_slice() else {
        panic!("two runs");
    };
    assert_eq!(images, pinned_images);
    assert_eq!(images.len(), 1);
    assert!(refusals.is_empty(), "{refusals:?}");
    assert_eq!(pinned_refusals, &["image-digest-mismatch"]);
    drop(h);
    scratch.finish();
}

/// The titles of the settings' scope rows.
fn scope_titles(h: &AppHarness, view: &Entity<RunSettingsView>) -> Vec<String> {
    h.cx.read(|cx| {
        view.read(cx)
            .frame()
            .choices
            .map(|choices| choices.iter().map(|c| c.title.to_string()).collect())
            .unwrap_or_default()
    })
}

/// `fix.md` F6 (FR-GAP-10 (2), EXE-8): a chosen file open in another tab with edits not saved
/// gives the scopes of its open text, the text the run saves and runs. `pair_b.hbt` gets a test
/// `Night only` with the tag `nightly` in its tab, unsaved; the settings of `pair_a.hbt` with both
/// files chosen offer `태그 · nightly` and `테스트 · Night only · pair_b.hbt`, and the confirmation
/// is `저장하고 실행`. No run starts. The slips: the scopes of the saved bytes for that file (the
/// project's index: no `nightly`, no `Night only`), a tag of an edit offered while its analysis
/// is not of the open text.
#[gpui::test]
fn the_scopes_of_a_file_open_in_another_tab_are_those_of_its_open_text(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-start-open-scopes");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch, PAIR_B);
    let b = editor::document_at(&h, &scratch.project_path(PAIR_B));
    let end = editor::text(&h, b).as_str().len();
    editor::focus_view(&mut h, b);
    editor::caret_at(&mut h, b, end);
    editor::set_clipboard(
        &h,
        "\ntest Night only\n  tags nightly\n  expect ign.state == open\n",
    );
    editor::press(&mut h, "ctrl-v");
    h.settle();
    assert!(editor::snapshot(&h, b).dirty);
    let a = editor::open(&mut h, &scratch, PAIR_A, NavTarget::Start);
    editor::focus_view(&mut h, a);
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_files(vec![listed(&scratch, PAIR_A), listed(&scratch, PAIR_B)], cx)
    })
    .unwrap();
    let titles = scope_titles(&h, &view);
    for row in [
        "태그 · nightly",
        "테스트 · Night only · pair_b.hbt",
        "태그 · pair",
    ] {
        assert!(titles.iter().any(|t| t == row), "{row}: {titles:#?}");
    }
    assert_eq!(
        h.cx.read(|cx| view.read(cx).frame().confirm),
        Some(ConfirmState::SaveAndRun)
    );
    drop(h);
    scratch.finish();
}

/// `fix.md` R2 (judgment 4: the inputs serve a bench run too; 49.13): while a bench is connected,
/// the image row's file is taken through the system path window after the assembly's warning,
/// as every path window then. The station holds a connected bench (hand state, no process);
/// Enter on the image row of `s2_flash.hbt`'s settings opens the warning `hbstudio.system-path`
/// (the settings step aside: the window has one overlay) and no window yet; [경로 창 열기] brings
/// the settings back and opens the window (files only, one), and the file chosen is the override
/// of the same settings. The slips: no way to choose an image file while a bench is connected
/// (before R2, a notice that refused it), the window opened without the warning (the make-safe
/// key unheard unawares), the settings lost or made anew after the warning (the choice gone).
#[gpui::test]
fn while_a_bench_is_connected_the_image_window_opens_after_the_warning(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-start-bench-image");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch, "tests/s2_flash.hbt");
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        hbs_station::fixtures::publish(s, snapshot, cx);
    });
    h.settle();
    let (view, list) = crate::run::choices::open(&mut h);
    let frame = h.cx.read(|cx| view.read(cx).frame());
    assert!(matches!(&frame.images, Some(Ok(names)) if names.iter().any(|n| n.as_str() == "app")));
    crate::run::choices::enter(&mut h, &list, "이미지 · app");
    h.settle();
    assert!(
        !h.cx.did_prompt_for_paths(),
        "the window opened before the warning"
    );
    let prompt = h.read(|a, cx| match a.shell().unwrap().read(cx).overlay() {
        Some(hbs_shell::ShellOverlay::Prompt { id }) => Some(id.as_str().to_owned()),
        _ => None,
    });
    assert_eq!(prompt.as_deref(), Some("hbstudio.system-path"));
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    // The run settings, which stepped aside for the warning, are back under the window.
    let back = h.read(|a, cx| {
        matches!(
            a.shell().unwrap().read(cx).overlay(),
            Some(hbs_shell::ShellOverlay::Dialog { .. })
        )
    });
    assert!(back, "the run settings did not come back");
    assert!(h.cx.did_prompt_for_paths());
    let image = scratch.project_path("build/ecu_b/app.elf");
    let chosen = image.clone();
    h.cx.simulate_path_prompt_response(move |options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec![chosen])
    });
    h.main_window().draw();
    h.settle();
    let overrides = h.cx.read(|cx| view.read(cx).frame().image_overrides);
    assert_eq!(overrides.len(), 1);
    assert_eq!(*overrides[0].path, *image);
    drop(h);
    scratch.finish();
}
