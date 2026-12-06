//! Package FX-NEWPRJ (judgment 96, wave 3, FR-GAP-3): a new project that starts in simulation,
//! without devices, made by the welcome page's and the palette's `새 프로젝트`, through the
//! assembly, windowless. The registry is the scratch install's product place (the std pack); the
//! folder is a scratch folder.
//!
//! - this module: the whole flow (criteria 1 and 2): an empty folder, two roles of one type, one
//!   limit, [Create]; the files are the hand reference `fixtures/s9/new_project/` byte for byte,
//!   the project opens, the real `hbs.exe check` finds no error in it and the app's simulation
//!   run gives verdict lines.
//! - `steps`: each step refuses what the declarations do not hold, with the reason, and writes
//!   nothing (criterion 3); under a bench connection the button is off with its reason and a
//!   project made meanwhile is not opened.
//! - `palette`: the palette's command (fix round 1, F1): the button's way, its reason while a
//!   bench is connected, its id written once.

mod palette;
mod steps;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::future::poll_fn;
use std::path::Path;
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui::{Context, Entity, EventEmitter, Focusable, Subscription, TestAppContext};
use hbs_runs::{EndCause, Phase, RunsEvent};
use hbs_station::{SessionEnd, SessionState, StationEvent};
use hbs_view_dut::{NewProjectField, NewProjectStep, NewProjectWizard};
use hbs_view_welcome::WelcomeAction;
use hbs_workspace::{ProjectState, Target};

use crate::scenario as editor;
use crate::support::{AppHarness, ScratchApp};

/// The hand reference of the files of the flow, by name.
const REFERENCE: [(&str, &[u8]); 6] = [
    (
        ".editorconfig",
        include_bytes!("../../../../fixtures/s9/new_project/.editorconfig"),
    ),
    (
        ".gitignore",
        include_bytes!("../../../../fixtures/s9/new_project/.gitignore"),
    ),
    (
        "board.dut.toml",
        include_bytes!("../../../../fixtures/s9/new_project/board.dut.toml"),
    ),
    (
        "board.sim.toml",
        include_bytes!("../../../../fixtures/s9/new_project/board.sim.toml"),
    ),
    (
        "hbstudio.toml",
        include_bytes!("../../../../fixtures/s9/new_project/hbstudio.toml"),
    ),
    (
        "start.hbt",
        include_bytes!("../../../../fixtures/s9/new_project/start.hbt"),
    ),
];

/// The wizards made from now on, in order.
struct Wizards {
    all: Rc<RefCell<Vec<Entity<NewProjectWizard>>>>,
    _watch: Subscription,
}
impl Wizards {
    fn watch(h: &mut AppHarness) -> Self {
        let all = Rc::new(RefCell::new(Vec::new()));
        let sink = all.clone();
        let watch = h.cx.update(|cx| {
            cx.observe_new(
                move |_: &mut NewProjectWizard, _, cx: &mut Context<NewProjectWizard>| {
                    sink.borrow_mut().push(cx.entity());
                },
            )
        });
        Self { all, _watch: watch }
    }
    fn last(&self) -> Entity<NewProjectWizard> {
        match self.all.borrow().last() {
            Some(wizard) => wizard.clone(),
            None => panic!("no new project wizard was made"),
        }
    }
    fn count(&self) -> usize {
        self.all.borrow().len()
    }
}

/// The welcome page's `새 프로젝트`, the system folder window answered with `folder`.
fn new_project(h: &mut AppHarness, folder: &Path) {
    let welcome = h
        .read(|a, _| a.welcome_view())
        .unwrap_or_else(|| panic!("no welcome page"));
    welcome.update(&mut h.cx, |_, cx| cx.emit(WelcomeAction::NewProject));
    h.settle();
    assert!(h.cx.did_prompt_for_paths(), "no folder window");
    let folder = folder.to_path_buf();
    h.cx.simulate_path_prompt_response(move |_| Some(vec![folder]));
    h.settle();
}

/// What the shell's overlay shows: `dialog <id>`, or another overlay's kind.
fn overlay(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(hbs_shell::ShellOverlay::Dialog { id }) => Some(format!("dialog {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

/// Puts `text` into `field`'s input as a paste does.
fn type_in(
    h: &mut AppHarness,
    wizard: &Entity<NewProjectWizard>,
    field: NewProjectField,
    text: &str,
) {
    let input = h.cx.read(|cx| wizard.read(cx).input(field));
    let mut main = h.main_window();
    main.update(|window, cx| {
        input
            .update(cx, |i, cx| i.set_value(text, window, cx))
            .unwrap_or_else(|error| panic!("{field:?} took no {text:?}: {error:?}"))
    });
    main.draw();
    // A list the text opened is closed again, as a click elsewhere closes it.
    if let Some(combo) = main.update(|_, cx| wizard.read(cx).picker(field)) {
        main.update(|_, cx| combo.update(cx, |c, cx| c.close(cx)));
        main.draw();
    }
    drop(main);
    h.settle();
}

/// Types `keys` (space-separated keystrokes) into `field`'s input, focused, as a person does.
fn keys_in(
    h: &mut AppHarness,
    wizard: &Entity<NewProjectWizard>,
    field: NewProjectField,
    keys: &str,
) {
    let input = h.cx.read(|cx| wizard.read(cx).input(field));
    let mut main = h.main_window();
    let handle = main.update(|_, cx| input.read(cx).focus_handle(cx));
    main.focus(&handle);
    main.keys(keys);
    drop(main);
    h.settle();
}

/// Clicks the button whose label carries the selector `<id>-label`, then lets the work it
/// started end.
fn click(h: &mut AppHarness, id: &str) {
    let mut main = h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(format!("{id}-label").into_boxed_str());
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
    drop(main);
    h.settle();
}

fn step(h: &AppHarness, wizard: &Entity<NewProjectWizard>) -> NewProjectStep {
    h.cx.read(|cx| wizard.read(cx).step())
}

fn message(h: &AppHarness, wizard: &Entity<NewProjectWizard>) -> String {
    h.cx.read(|cx| wizard.read(cx).message(cx).to_owned())
}

/// Every file under `folder` (not into folders) with its bytes, by name.
fn files_in(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| {
            let entry = entry.expect("a folder entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = std::fs::read(entry.path())
                .unwrap_or_else(|e| panic!("{}: {e}", entry.path().display()));
            (name, bytes)
        })
        .collect();
    files.sort();
    files
}

/// The events an entity emits from now on, awaited one at a time.
struct Events<E> {
    pending: Rc<RefCell<(VecDeque<E>, Option<Waker>)>>,
    _subscription: Subscription,
}
impl<E: Clone + 'static> Events<E> {
    fn watch<T: EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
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
    async fn next(&self) -> E {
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

/// Criteria 1 and 2: an empty scratch folder, the project `newboard` with the DUT profile
/// `board`, two roles `main` and `aux` of the registry's `supply@1` (the type picked from its
/// list with the keyboard), the limit `voltage` of `main` typed as `9 V` .. `16 V`, [Create].
/// The six files are the hand reference byte for byte and nothing else is in the folder; the
/// project is open with its profile and the simulation chosen and its start test in a tab; the
/// real `hbs.exe check` exits 0 with no error line; the app's simulation run (F4, the file,
/// [Run]) ends finished with the start test's two verdict lines, simulated. Catches a wizard
/// that writes before [Create], other bytes, a project that does not open, and a project the
/// check or the simulation refuses.
#[gpui::test]
async fn a_new_project_is_written_opened_checked_and_run_in_simulation(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-newprj-flow");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let hbs = inputs
        .engine()
        .unwrap_or_else(|| panic!("no engine in the install"))
        .path()
        .to_owned();
    let folder = scratch.root().join("projects");
    std::fs::create_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap_or_else(|e| panic!("{e:?}"));
    h.settle();
    h.main_window().draw();
    let wizards = Wizards::watch(&mut h);
    new_project(&mut h, &folder);
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.new_project"));
    let wizard = wizards.last();
    let typed = h.cx.read(|cx| {
        wizard
            .read(cx)
            .input(NewProjectField::Folder)
            .read(cx)
            .value()
            .to_owned()
    });
    assert_eq!(typed, folder.display().to_string());
    // 1 Folder and project name.
    type_in(&mut h, &wizard, NewProjectField::Project, "newboard");
    click(&mut h, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Profile,
        "{}",
        message(&h, &wizard)
    );
    // 2 DUT profile.
    type_in(&mut h, &wizard, NewProjectField::Dut, "board");
    click(&mut h, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Roles,
        "{}",
        message(&h, &wizard)
    );
    // 3 Roles: the type from the registry's list, with the keyboard.
    for role in ["main", "aux"] {
        type_in(&mut h, &wizard, NewProjectField::Role, role);
        if role == "main" {
            keys_in(&mut h, &wizard, NewProjectField::Type, "s u p p l y");
            let combo =
                h.cx.read(|cx| wizard.read(cx).picker(NewProjectField::Type))
                    .unwrap_or_else(|| panic!("the type is no picker"));
            assert!(h.cx.read(|cx| combo.read(cx).is_open()), "no list opened");
            let mut main = h.main_window();
            main.keys("down enter");
            drop(main);
            h.settle();
            let picked =
                h.cx.read(|cx| combo.read(cx).input().read(cx).value().to_owned());
            assert_eq!(picked, "supply@1");
        }
        click(&mut h, "new-project-add-role");
    }
    let roles: Vec<(String, String)> = h.cx.read(|cx| {
        wizard
            .read(cx)
            .roles()
            .iter()
            .map(|r| (r.name.as_str().to_owned(), r.kind.to_string()))
            .collect()
    });
    assert_eq!(
        roles,
        [
            ("main".to_owned(), "supply@1".to_owned()),
            ("aux".to_owned(), "supply@1".to_owned())
        ]
    );
    click(&mut h, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Limits,
        "{}",
        message(&h, &wizard)
    );
    // 4 Limits: one, typed by the person.
    type_in(&mut h, &wizard, NewProjectField::LimitRole, "main");
    type_in(&mut h, &wizard, NewProjectField::LimitKind, "voltage");
    type_in(&mut h, &wizard, NewProjectField::Min, "9 V");
    type_in(&mut h, &wizard, NewProjectField::Max, "16 V");
    click(&mut h, "new-project-apply-limit");
    assert_eq!(
        h.cx.read(|cx| wizard.read(cx).limits().len()),
        1,
        "{}",
        message(&h, &wizard)
    );
    click(&mut h, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Confirm,
        "{}",
        message(&h, &wizard)
    );
    // Nothing is written before [Create].
    assert!(files_in(&folder).is_empty());
    // 5 Check and create.
    click(&mut h, "new-project-create");
    let root = folder.join("newboard");
    assert_eq!(
        files_in(&root),
        REFERENCE
            .iter()
            .map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec()))
            .collect::<Vec<_>>()
    );
    let beside: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| {
            entry
                .expect("a folder entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        beside,
        ["newboard"],
        "something beside the project's folder"
    );
    assert_eq!(overlay(&h), None);
    // The project is open: its folder, its profile with the simulation, its start test.
    let open = h.read(|a, cx| match &*a.models().project().read(cx).state() {
        ProjectState::Ready(snapshot) => Some(snapshot.root().to_path_buf()),
        _ => None,
    });
    assert_eq!(open, Some(root.clone()));
    let context = h.read(|a, cx| a.models().context().read(cx).snapshot());
    assert_eq!(
        context.dut.as_deref(),
        Some(root.join("board.dut.toml").as_path())
    );
    assert_eq!(context.target, Some(Target::Simulation));
    let test = root.join("start.hbt");
    let doc = editor::document_at(&h, &test);
    // The real `hbs check` (criterion 2).
    let args: Vec<OsString> = vec![
        "check".into(),
        test.clone().into(),
        "--dut".into(),
        root.join("board.dut.toml").into(),
    ];
    let checked = hbs_testkit::run_bounded(
        &hbs,
        &args,
        &root,
        b"",
        hbs_testkit::Limits {
            case: Duration::from_secs(60),
            reap: Duration::from_secs(10),
        },
    );
    let stderr = String::from_utf8_lossy(&checked.stderr).into_owned();
    assert_eq!(checked.exit_code, Some(0), "{stderr}");
    assert!(checked.stdout.is_empty(), "{:?}", checked.stdout);
    assert!(!stderr.contains("error["), "{stderr}");
    // The app's simulation run of the start test's file (criterion 2).
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run_events = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    // The first screen keeps the bottom closed (review L12); a run that starts opens it on the
    // run and debug panel (the owner's answer 4).
    let bottom = |h: &mut AppHarness| {
        let shell = h.read(|a, _| a.shell()).unwrap();
        h.cx.read(|cx| {
            let state = shell.read(cx).state();
            let region = &state.regions[hbs_shell::Region::Bottom.index()];
            (region.open, region.active_panel.clone())
        })
    };
    assert!(!bottom(&mut h).0, "the bottom is closed before the run");
    editor::focus_view(&mut h, doc);
    crate::run::choices::choose_whole_file(&mut h, "start.hbt");
    crate::run::choices::confirm_from_choices(&mut h);
    let ended = loop {
        match run_events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = &s.current
                    && run.phase == Phase::Ended
                {
                    break run.clone();
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("control during run: {detail:?}"),
            _ => {}
        }
    };
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let SessionState::Ended(end) = &s.session
        {
            assert!(matches!(end, SessionEnd::Exited { code: 0 }), "{end:?}");
            break;
        }
    }
    h.settle();
    assert_eq!(
        bottom(&mut h),
        (true, Some(hbstudio::PANEL_RUN.to_owned())),
        "the run opened the bottom on its panel"
    );
    let outcome = ended
        .outcome
        .as_ref()
        .unwrap_or_else(|| panic!("the run has no outcome"));
    assert_eq!(outcome.cause, EndCause::Finished, "{outcome:?}");
    let record = outcome
        .results
        .as_ref()
        .unwrap_or_else(|e| panic!("the record was not read: {e:?}"));
    assert_eq!(record.header().target.as_str(), "simulated");
    assert_eq!(
        record
            .result()
            .tests
            .iter()
            .map(|t| (t.title.as_str(), t.verdict.kind().as_str()))
            .collect::<Vec<_>>(),
        [("Safe state", "pass")]
    );
    assert_eq!(record.verdicts().len(), 2);
    assert!(
        record
            .verdicts()
            .iter()
            .all(|v| v.source.as_str() == "simulated")
    );
    assert_eq!(wizards.count(), 1);
    drop(h);
    scratch.finish();
}
