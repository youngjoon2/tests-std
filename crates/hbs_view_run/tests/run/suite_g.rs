//! Package SUITE-G (ADR 0058; `hbs_view_run.md` "P2-C"): the run settings choose a run suite of
//! the project, whose entries are then the run's test files, read only, and whose declared DUT
//! profiles are the run's; the run panel names the suite of its run and counts what its stop left
//! unrun. Windowless: the settings over the scratch project of `support::open` with suite files of
//! its own; the runs themselves are the assembly's tests (`hbstudio`'s `suite_g`).
use super::*;
use hbs_ui::UiLanguage::{English, Korean};

const SECOND: &str = "test Second\n  tags smoke\n  wait 1 ms\n";
const BOARD: &str = "schema = 1\nname = \"board\"\n";
const OTHER: &str = "schema = 1\nname = \"other\"\n";
/// Two entries, the second with its selection.
const QUICK: &str = "schema = 1\nname = \"quick\"\n\n[[entry]]\nfile = \"../selected.hbt\"\n\n[[entry]]\nfile = \"../second.hbt\"\ntags = [\"smoke\"]\ntest = [\"Second\"]\n";
/// One entry and the DUT profiles the suite declares, `other` first.
const PINNED: &str = "schema = 1\nname = \"pinned\"\nduts = [\"../other.dut.toml\", \"../board.dut.toml\"]\n\n[[entry]]\nfile = \"../second.hbt\"\n";
/// A suite whose name is not its file's: the decoder refuses it (`name-mismatch`, 2:8).
const BROKEN: &str = "schema = 1\nname = \"other_name\"\n\n[[entry]]\nfile = \"../second.hbt\"\n";

struct Case {
    v: VisualTestContext,
    view: gpui::Entity<RunSettingsView>,
    root: PathBuf,
}

/// The settings of `selected.hbt` over the scratch project with `second.hbt`, two DUT profiles
/// (`board` the workspace's) and three suite files in `suites`.
fn open(cx: &mut TestAppContext) -> Case {
    let (mut v, view, services) = crate::support::open(cx, move |id, s, a, w, c| {
        let selected = s.documents().read(c).snapshot(id).unwrap().path.clone();
        let root = selected.parent().unwrap().to_owned();
        fs::write(root.join("second.hbt"), SECOND).unwrap();
        fs::write(root.join("board.dut.toml"), BOARD).unwrap();
        fs::write(root.join("other.dut.toml"), OTHER).unwrap();
        fs::create_dir_all(root.join("suites")).unwrap();
        fs::write(root.join("suites").join("quick.suite.toml"), QUICK).unwrap();
        fs::write(root.join("suites").join("pinned.suite.toml"), PINNED).unwrap();
        fs::write(root.join("suites").join("broken.suite.toml"), BROKEN).unwrap();
        s.project().update(c, |p, cx| p.rescan(cx)).unwrap();
        create_run_settings(Some(id), s, a, 0, w, c)
    });
    draw(&mut v);
    let root =
        v.update(
            |_, cx| match view.read(cx).services().project().read(cx).state().as_ref() {
                hbs_workspace::ProjectState::Ready(p) => p.root().to_path_buf(),
                _ => panic!("the scratch project is not ready"),
            },
        );
    v.update(|_, cx| {
        services.context().update(cx, |c, cx| {
            c.set(
                Some(Arc::from(root.join("board.dut.toml").as_path())),
                None,
                Some(Target::Simulation),
                cx,
            )
        })
    });
    draw(&mut v);
    Case { v, view, root }
}

fn path(root: &Path, name: &str) -> Arc<Path> {
    Arc::from(root.join(name).as_path())
}

/// An entry's file as the engine resolves it from the suite: absolute, its `..` taken.
fn resolved(root: &Path, name: &str) -> Arc<Path> {
    Arc::from(std::path::absolute(root.join("suites").join("..").join(name)).unwrap())
}

/// Acceptance (실행 설정의 「무엇을」): the project's suite files are rows of the settings (a
/// readable one with its entries' count, a refused one with its decoder's first error). Choosing
/// `quick` makes its entries the run's test files in entry order, each whole: their rows show the
/// files and what each entry selects (`태그 · smoke · 테스트 · Second`), the files and the scopes
/// can no longer be chosen (`묶음이 정함`), and a debug run is refused. Choosing no suite gives
/// the files back. Both languages for the rows. Catches: the files of before kept beside the
/// suite's, an entry's selection made the run's selection (the engine refuses it,
/// `suite_selection`), a refused suite chosen, a debug run of a suite.
#[gpui::test]
fn a_suite_is_chosen_and_its_entries_are_the_runs_files(cx: &mut TestAppContext) {
    let mut c = open(cx);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    let suites = frame.suites.clone().unwrap();
    assert_eq!(
        suites.iter().map(|s| s.path.clone()).collect::<Vec<_>>(),
        [
            path(&c.root, "suites/broken.suite.toml"),
            path(&c.root, "suites/pinned.suite.toml"),
            path(&c.root, "suites/quick.suite.toml"),
        ]
    );
    let words = c.v.update(|_, cx| c.view.read(cx).row_words());
    let shown = |title: &str| {
        words
            .iter()
            .find(|(t, _)| t == title)
            .unwrap_or_else(|| panic!("no row {title}: {words:#?}"))
            .1
            .clone()
    };
    assert_eq!(shown("실행 묶음 · quick").as_deref(), Some("항목 2"));
    assert!(
        shown("실행 묶음 · broken.suite.toml").is_some_and(|d| d.starts_with("쓸 수 없음(2:8 · ")),
        "{words:#?}"
    );
    let refused =
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_suite(Some(path(&c.root, "suites/broken.suite.toml")), cx)
            })
        })
        .unwrap_err();
    assert!(
        refused.text(English).starts_with("Unavailable (2:8 · "),
        "{refused:?}"
    );
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.select_suite(Some(path(&c.root, "suites/quick.suite.toml")), cx)
        })
    })
    .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(
        frame.chosen_suite,
        Some(path(&c.root, "suites/quick.suite.toml"))
    );
    assert_eq!(
        &*frame.chosen_files,
        [
            resolved(&c.root, "selected.hbt"),
            resolved(&c.root, "second.hbt")
        ]
    );
    assert_eq!(frame.scope, Some(RunScope::File));
    assert!(!frame.profiles_set_by_suite);
    // The entries' rows: each file and what its entry selects, read only.
    let words = c.v.update(|_, cx| c.view.read(cx).row_words());
    assert_eq!(
        words.iter().skip(1).take(2).cloned().collect::<Vec<_>>(),
        [
            ("selected.hbt".to_owned(), Some("파일".to_owned())),
            (
                "second.hbt".to_owned(),
                Some("태그 · smoke · 테스트 · Second".to_owned())
            ),
        ],
        "{words:#?}"
    );
    assert!(
        words
            .iter()
            .any(|(t, d)| t == "실행 묶음 · quick" && d.as_deref() == Some("선택됨")),
        "{words:#?}"
    );
    assert!(
        !words.iter().any(|(t, _)| t.starts_with("태그 · ")),
        "no scope row while a suite is chosen: {words:#?}"
    );
    for refused in [
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_files(vec![path(&c.root, "second.hbt")], cx)
            })
        }),
        c.v.update(|_, cx| {
            c.view
                .update(cx, |v, cx| v.select_scope(RunScope::File, cx))
        }),
    ] {
        let refused = refused.unwrap_err();
        assert_eq!(refused.text(Korean), "쓸 수 없음(묶음이 정함)");
        assert_eq!(refused.text(English), "Unavailable (Set by the suite)");
    }
    // A debug run of a suite is refused (the debug row is the one before the last).
    let list =
        c.v.update(|_, cx| gpui::Focusable::focus_handle(c.view.read(cx), cx));
    c.v.update(|w, cx| list.focus(w, cx));
    c.v.simulate_keystrokes("end up enter");
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert!(frame.debug);
    assert_eq!(
        frame.confirm,
        Some(ConfirmState::Unavailable(
            "실행 묶음은 디버그 실행이 없음".into()
        ))
    );
    c.v.simulate_keystrokes("end up enter");
    draw(&mut c.v);
    // No suite: the active tab's file is the run's again.
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.select_suite(None, cx)))
        .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(frame.chosen_suite, None);
    assert_eq!(&*frame.chosen_files, [path(&c.root, "selected.hbt")]);
}

/// Acceptance (묶음이 정한 DUT): a suite that declares its DUT profiles sets them as the run's,
/// in the suite's order, one run each, the workspace's the first of them; another profile cannot
/// be chosen while it is chosen (`묶음이 정함`), and choosing no suite gives the choice back.
/// Catches: the person's profile kept beside the suite's (the engine refuses it, `suite_duts`),
/// the suite's order lost, a profile chosen over the suite's.
#[gpui::test]
fn a_suites_declared_profiles_are_the_runs(cx: &mut TestAppContext) {
    let mut c = open(cx);
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.select_suite(Some(path(&c.root, "suites/pinned.suite.toml")), cx)
        })
    })
    .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert!(frame.profiles_set_by_suite);
    assert_eq!(
        &*frame.chosen_profiles,
        [
            resolved(&c.root, "other.dut.toml"),
            resolved(&c.root, "board.dut.toml")
        ]
    );
    assert_eq!(frame.dut, Some(resolved(&c.root, "other.dut.toml")));
    assert_eq!(&*frame.chosen_files, [resolved(&c.root, "second.hbt")]);
    for refused in [
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_dut(path(&c.root, "board.dut.toml"), cx)
            })
        }),
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_duts(vec![path(&c.root, "board.dut.toml")], cx)
            })
        }),
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.toggle_dut(path(&c.root, "board.dut.toml"), cx)
            })
        }),
    ] {
        assert_eq!(refused.unwrap_err().text(Korean), "쓸 수 없음(묶음이 정함)");
    }
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.select_suite(None, cx)))
        .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert!(!frame.profiles_set_by_suite);
    assert_eq!(
        &*frame.chosen_profiles,
        [resolved(&c.root, "other.dut.toml")]
    );
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.select_dut(path(&c.root, "board.dut.toml"), cx)
        })
    })
    .unwrap();
}

/// Acceptance (실행 패널의 머리와 끝 사실): the panel of a finished run of the nightly suite (its
/// hand record, read from a run folder) names the suite beside the run's kind, `실행 묶음 ·
/// nightly`, and its end facts count the tests the suite's stop left unrun,
/// `미평가(묶음 중단) · 1` (`Info`), not one row per test. Both languages. Catches a panel that
/// does not say the run was a suite's, and a stop's unrun tests listed as an end's are.
#[gpui::test]
fn the_panel_names_the_suite_and_counts_what_its_stop_left(cx: &mut TestAppContext) {
    // The hand record `nightly.run.jsonl` with its masked header given a run and a start.
    const NIGHTLY: &str = include_str!("../../../../fixtures/s11/suites/nightly.opened.run.jsonl");
    let scratch = hbs_testkit::scratch_dir("run-panel-suite");
    let folder = scratch.join("20260101T000000Z-00000011");
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), NIGHTLY).unwrap_or_else(|e| panic!("{e}"));
    let results = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    for (lang, head, unrun) in [
        (Korean, "실행 묶음 · nightly", "미평가(묶음 중단) · 1"),
        (
            English,
            "Run suite · nightly",
            "Not evaluated (Suite stopped) · 1",
        ),
    ] {
        let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(lang, c));
            create_run_panel(s, a, 0, w, c)
        });
        let mut snapshot = fixtures::stopped(&folder, results.clone());
        let mut run = (**snapshot.current.as_ref().unwrap()).clone();
        run.choices = Arc::new(hbs_runs::RunChoices {
            suite: Some(hbs_runs::RunSuite {
                file: hbs_runs::RunInputFile {
                    path: Arc::from(Path::new("C:/EXAMPLE/project/suites/nightly.suite.toml")),
                    digest: results.suite().unwrap().input.clone(),
                },
                name: Arc::from("nightly"),
                input_digest: results.header().input_digest.clone(),
            }),
            ..hbs_runs::RunChoices::default()
        });
        let mut outcome = (**run.outcome.as_ref().unwrap()).clone();
        outcome.cause = hbs_runs::EndCause::Finished;
        run.outcome = Some(Arc::new(outcome));
        snapshot.current = Some(Arc::new(run));
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        let frame = v.update(|_, cx| panel.read(cx).frame());
        assert_eq!(frame.suite.as_deref(), Some(head), "{lang:?}");
        let facts = v.update(|_, cx| panel.read(cx).end_facts());
        let words: Vec<(String, hbs_ui::icons::Icon)> = facts
            .iter()
            .map(|(text, icon)| (text.to_string(), *icon))
            .collect();
        assert_eq!(
            words,
            [(unrun.to_owned(), hbs_ui::icons::Icon::Info)],
            "{lang:?}"
        );
    }
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
