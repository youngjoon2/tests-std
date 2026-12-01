//! Review BB3-UI F4 (contract 59, 7; judgments J84, J91): the words the run panel tells an AI
//! operation whose start failed name every host location by its place, while the panel shows the
//! same failure with the paths as written. The ways a start fails once it began are each played:
//! the engine that cannot be used (`SessionEnd::Unavailable`: the engine's file is missing), the
//! client's error while the start waits (`ClientError`: the engine answers the handshake with an
//! error), and the end of the control while it waits (`ControlEnded` of a protocol fault, or the
//! client's error of the same fault, whichever the run panel takes first: both go through
//! `fail_engine` with the engine's line). The engine is the replay peer with the hand scripts of
//! this folder (`op-error.peer`, `op-ended.peer`), the scratch paths put in; nothing opens a device.
use gpui::{AppContext, Entity, Subscription, TestAppContext, VisualTestContext};
use hbs_schema::language::LocalizedText;
use hbs_station::{EnginePlace, Station};
use hbs_testkit::{Limits, Role, supervise};
use hbs_view_run::{
    OperationStart, OperationStep, RunPanel, RunPanelEvent, RunServices, create_run_panel,
};
use hbs_workspace::Target;
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(20),
};

fn draw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}

/// A run panel over a station whose engine is `program`, its project's test document with the
/// DUT profile chosen, and the steps of an operation's start it tells, kept in order.
struct Case {
    v: VisualTestContext,
    panel: Entity<RunPanel>,
    steps: Rc<RefCell<Vec<OperationStep>>>,
    root: PathBuf,
    test: PathBuf,
    _watch: Subscription,
}

fn case(cx: &mut TestAppContext, program: &Path) -> Case {
    let place = EnginePlace::new(Arc::<Path>::from(program))
        .unwrap_or_else(|| panic!("expected absolute test engine path"));
    let station = cx.new(|cx| Station::new(Some(place), cx));
    let (mut v, panel, svc) = crate::support::open(cx, |_, s, a, w, c| {
        let s = RunServices::new(
            station,
            s.runs(),
            s.documents(),
            s.analysis(),
            s.navigator(),
            s.context(),
            s.project(),
        );
        create_run_panel(s, a, 0, w, c)
    });
    let doc = v.update(|_, cx| svc.documents().read(cx).ids()[0]);
    let test = v.update(|_, cx| {
        svc.documents()
            .read(cx)
            .snapshot(doc)
            .unwrap_or_else(|| panic!("open document has no snapshot"))
            .path
            .to_path_buf()
    });
    let root = test
        .parent()
        .unwrap_or_else(|| panic!("test path has no parent"))
        .to_owned();
    let profile = root.join("example.dut.toml");
    fs::write(&profile, "schema = 1\nname = \"example\"\n").unwrap_or_else(|e| panic!("{e}"));
    v.update(|_, cx| {
        svc.project()
            .update(cx, |p, cx| p.rescan(cx))
            .unwrap_or_else(|e| panic!("{e:?}"));
        svc.context().update(cx, |c, cx| {
            c.set(
                Some(Arc::from(profile.as_path())),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
    });
    draw(&mut v);
    let steps = Rc::new(RefCell::new(Vec::new()));
    let kept = steps.clone();
    let watch = v.update(|_, cx| {
        cx.subscribe(&panel, move |_, step: &OperationStep, _| {
            kept.borrow_mut().push(step.clone())
        })
    });
    v.executor().allow_parking();
    Case {
        v,
        panel,
        steps,
        root,
        test,
        _watch: watch,
    }
}

impl Case {
    /// The operation's start of the test document in the open project, and once it failed: the
    /// words it was told and the panel's notice (the screen's words, in the window's Korean).
    async fn fails(&mut self) -> (LocalizedText, String) {
        let start = OperationStart {
            file: Arc::from(self.test.as_path()),
            selected: Arc::new(
                hbs_workspace::HeldPath::open(&self.test, false)
                    .unwrap_or_else(|e| panic!("{e:?}")),
            ),
            scope: hbs_runs::RunScope::File,
            debug: false,
            who: hbs_runs::RunChoices::default(),
            bench: false,
            project: Some(Arc::from(self.root.as_path())),
        };
        let panel = self.panel.clone();
        self.v
            .update(|_, cx| panel.update(cx, |p, cx| p.start_for_operation(start, cx)))
            .unwrap_or_else(|e| panic!("refused before the start began: {e:?}"));
        self.panel
            .condition::<RunPanelEvent>(&self.v, |p, _| p.frame().message.is_some())
            .await;
        draw(&mut self.v);
        let told = self
            .steps
            .borrow()
            .iter()
            .find_map(|step| match step {
                OperationStep::Failed(words) => Some(words.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no failure told: {:?}", self.steps.borrow()));
        let shown = self
            .v
            .update(|_, cx| self.panel.read(cx).frame().message)
            .unwrap_or_else(|| panic!("no notice"))
            .to_string();
        (told, shown)
    }
}

/// The replay peer placed as `program`, with `script` beside it.
fn place_peer(program: &Path, script: &str) {
    let test = std::env::current_exe().unwrap_or_else(|e| panic!("test executable: {e}"));
    let built = test
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("build directory"))
        .join("hbs-peer.exe");
    fs::copy(built, program).unwrap_or_else(|e| panic!("built replay peer: {e}"));
    fs::write(hbs_testkit::peer::script_path(program), script)
        .unwrap_or_else(|e| panic!("scratch replay script: {e}"));
}

/// `path` as a JSON string's content.
fn json(path: &Path) -> String {
    path.display().to_string().replace('\\', r"\\")
}

/// The hand script of the handshake answered with an error that names host paths.
const ERROR_SCRIPT: &str = include_str!("op-error.peer");
/// The hand script of the handshake answered with a line the client cannot take.
const ENDED_SCRIPT: &str = include_str!("op-ended.peer");

/// The reply line of the hand script `script`.
fn reply(script: &str) -> &str {
    script
        .lines()
        .find_map(|line| line.strip_prefix("< "))
        .unwrap_or_else(|| panic!("the hand script has a reply line"))
}

/// No text of `told` holds an absolute path of `hosts` (as written or escaped in a JSON string)
/// or a final name.
fn no_host_path(told: &LocalizedText, hosts: &[&Path]) {
    for words in [&told.english, &told.korean] {
        assert!(!words.contains(r"\\?\"), "{words}");
        for host in hosts {
            for spelled in [host.display().to_string(), json(host)] {
                assert!(!words.contains(&spelled), "{spelled}: {words}");
            }
        }
    }
}

/// `SessionEnd::Unavailable`: the engine's file is missing. The operation is told
/// `엔진 파일이 없음: 엔진 프로그램`; the panel shows the file's path. Catches the screen's words
/// (the engine's absolute path) given to the operation, and the screen's words placed.
#[gpui::test]
async fn a_missing_engine_is_told_by_its_role_and_shown_by_its_path(cx: &mut TestAppContext) {
    if supervise(
        "run::op_failure::a_missing_engine_is_told_by_its_role_and_shown_by_its_path",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("run-op-missing-EXAMPLE");
    let program = scratch.join("missing.exe");
    let mut case = case(cx, &program);
    let (told, shown) = case.fails().await;
    assert_eq!(told.english, "Engine file missing: Engine program");
    assert_eq!(told.korean, "엔진 파일이 없음: 엔진 프로그램");
    no_host_path(&told, &[&scratch, &case.root]);
    assert_eq!(shown, format!("엔진 파일이 없음: {}", program.display()));
    let _ = fs::remove_dir_all(scratch);
}

/// `ClientError` while the start waits: the engine answers the handshake with an error whose
/// words hold a file outside the open project and the test file in it. The operation is told them
/// as `실행 입력` and `selected.hbt` (`fail_engine`); the panel shows both paths as the engine
/// wrote them. Catches `fail_engine` giving the operation the screen's words, and the screen's
/// words placed.
#[gpui::test]
async fn an_engines_error_is_told_with_its_places_and_shown_as_written(cx: &mut TestAppContext) {
    if supervise(
        "run::op_failure::an_engines_error_is_told_with_its_places_and_shown_as_written",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("run-op-error-EXAMPLE");
    let program = scratch.join("hbs.exe");
    let outside = scratch.join("outside").join("trust.json");
    let mut case = case(cx, &program);
    place_peer(
        &program,
        &ERROR_SCRIPT
            .replace("@OUTSIDE@", &json(&outside))
            .replace("@TEST@", &json(&case.test)),
    );
    let (told, shown) = case.fails().await;
    assert_eq!(
        told.english,
        "Code 106 · Invalid request · Engine detail · hbs: Run input: EXAMPLE system text · selected.hbt"
    );
    assert_eq!(
        told.korean,
        "코드 106 · 요청이 올바르지 않음 · 엔진 세부 원문 · hbs: 실행 입력: EXAMPLE system text · selected.hbt"
    );
    no_host_path(&told, &[&scratch, &case.root]);
    assert_eq!(
        shown,
        format!(
            "코드 106 · 요청이 올바르지 않음 · 엔진 세부 원문 · hbs: {}: EXAMPLE system text · {}",
            outside.display(),
            case.test.display()
        )
    );
    let _ = fs::remove_dir_all(scratch);
}

/// The control's end of a protocol fault while the start waits: the engine answers the handshake
/// with a line the client cannot take (no target), whose engine name is a folder outside the open
/// project. The operation is told the engine's line with that folder as `실행 입력`; the panel
/// shows the line as the engine wrote it. Catches the end of the control (or the client's error of
/// it) told with the screen's words.
#[gpui::test]
async fn an_engines_line_the_control_ends_on_is_told_with_its_places(cx: &mut TestAppContext) {
    if supervise(
        "run::op_failure::an_engines_line_the_control_ends_on_is_told_with_its_places",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("run-op-ended-EXAMPLE");
    let program = scratch.join("hbs.exe");
    let outside = scratch.join("outside");
    let mut case = case(cx, &program);
    let line = |name: &str| reply(ENDED_SCRIPT).replace("@OUTSIDE@", name);
    place_peer(
        &program,
        &ENDED_SCRIPT.replace("@OUTSIDE@", &json(&outside)),
    );
    let (told, shown) = case.fails().await;
    for (words, head, role) in [
        (&told.english, "Unexpected response · ", "Run input"),
        (&told.korean, "예상하지 않은 답 · ", "실행 입력"),
    ] {
        let placed = format!("{head}{}", line(role));
        assert!(words.ends_with(&placed), "{placed}: {words}");
    }
    no_host_path(&told, &[&scratch, &case.root]);
    assert!(
        shown.ends_with(&format!("예상하지 않은 답 · {}", line(&json(&outside)))),
        "{shown}"
    );
    let _ = fs::remove_dir_all(scratch);
}
