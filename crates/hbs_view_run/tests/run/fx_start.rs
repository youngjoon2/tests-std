//! FX-START (FR judgment 96 wave 3; FR-UXB-25, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27, judgment
//! D-28's screen share): the run settings choose the project's test files and the scopes over
//! them, several DUT profiles, the image overrides and real speed. Windowless: the settings over
//! a scratch project; the runs themselves are the assembly's tests (`hbstudio`'s `fx_start`).
use super::draw;
use gpui::{TestAppContext, VisualTestContext};
use hbs_runs::RunScope;
use hbs_schema::Name;
use hbs_view_run::{
    ActionState, ConfirmState, ImageFileWanted, RunSettingsView, create_run_panel,
    create_run_settings,
};
use hbs_workspace::Target;
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

const SECOND: &str =
    "test Second\n  tags smoke\n  wait 1 ms\n\ntest Third\n  tags slow\n  wait 1 ms\n";
const BOARD: &str = "schema = 1\nname = \"board\"\n\n[image]\napp = \"app.bin\"\nboot = { path = \"boot.bin\", format = \"binary\", base = 0x08000000 }\n";
const OTHER: &str = "schema = 1\nname = \"other\"\n";

struct Case {
    v: VisualTestContext,
    view: gpui::Entity<RunSettingsView>,
    root: PathBuf,
}

/// The settings over the scratch project of `support::open` with a second test file and two
/// DUT profiles. `no_test_tab`: the active tab is no test file (as a DUT profile's), so the
/// settings get no test document.
fn open(cx: &mut TestAppContext, no_test_tab: bool) -> Case {
    let (mut v, view, services) = crate::support::open(cx, move |id, s, a, w, c| {
        let selected = s.documents().read(c).snapshot(id).unwrap().path.clone();
        let root = selected.parent().unwrap().to_owned();
        fs::write(root.join("second.hbt"), SECOND).unwrap();
        fs::write(root.join("board.dut.toml"), BOARD).unwrap();
        fs::write(root.join("other.dut.toml"), OTHER).unwrap();
        s.project().update(c, |p, cx| p.rescan(cx)).unwrap();
        create_run_settings((!no_test_tab).then_some(id), s, a, 0, w, c)
    });
    draw(&mut v);
    let root = v.update(|_, cx| {
        view.read(cx)
            .services()
            .project()
            .read(cx)
            .state()
            .as_ref()
            .clone()
    });
    let root = match root {
        hbs_workspace::ProjectState::Ready(p) => p.root().to_path_buf(),
        _ => panic!("the scratch project is not ready"),
    };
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

/// FR-UXB-25: with a tab that is no test file (a DUT profile's), the four scope rows said
/// `쓸 수 없음(테스트 파일이 아님)` and no file could be chosen. Now the project's test files are
/// rows of the settings, nothing is chosen until the person chooses, and the scopes are those
/// of the chosen file: its tests and its tags. The slips: the files not listed, a profile
/// listed as a test file, the scopes of the tab's document kept, the tags of another file.
#[gpui::test]
fn a_test_file_is_chosen_in_the_settings_whatever_the_tab(cx: &mut TestAppContext) {
    let mut c = open(cx, true);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    let files = frame.files.clone().unwrap();
    assert_eq!(
        files
            .iter()
            .map(|f| f.file_name().unwrap().to_owned())
            .collect::<Vec<_>>(),
        ["second.hbt", "selected.hbt"]
    );
    // No test tab: nothing is chosen, and every scope says so (not "Not a test file").
    assert!(frame.chosen_files.is_empty());
    assert!(
        frame
            .choices
            .unwrap()
            .iter()
            .all(|c| c.availability == ActionState::Unavailable("고른 테스트 파일 없음".into()))
    );
    let second = path(&c.root, "second.hbt");
    c.v.update(|_, cx| {
        c.view
            .update(cx, |v, cx| v.select_files(vec![second.clone()], cx))
    })
    .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(&*frame.chosen_files, std::slice::from_ref(&second));
    let scopes = frame.choices.unwrap();
    let enabled = |scope: &RunScope| {
        scopes
            .iter()
            .any(|c| c.scope.as_ref() == Some(scope) && c.availability == ActionState::Enabled)
    };
    assert!(enabled(&RunScope::File));
    assert!(enabled(&RunScope::Test("Second".into())));
    assert!(enabled(&RunScope::Test("Third".into())));
    assert!(enabled(&RunScope::Tag(Name::new("smoke").unwrap())));
    assert!(enabled(&RunScope::Tag(Name::new("slow").unwrap())));
    assert!(!scopes.iter().any(|c| c.title.contains("First")));
    // A file outside the project's test files is refused with its path.
    let error =
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_files(vec![path(&c.root, "board.dut.toml")], cx)
            })
        })
        .unwrap_err();
    assert!(
        error
            .text(hbs_ui::UiLanguage::English)
            .contains("not a test file of the project")
    );
    assert!(
        error
            .text(hbs_ui::UiLanguage::Korean)
            .contains("프로젝트의 테스트 파일이 아님")
    );
}

/// FR-GAP-10 (2): several test files are one run. The file scope names them all, each test of
/// each file is a row with its file, a tag is across them all (the union), and a name that
/// selects tests of two files is refused as it is within one (judgment D-16: the engine selects
/// by name across the run's files). The slips: the second file's tests or tags missing, a test
/// name chosen that runs a test of the other file too, the chosen order lost.
#[gpui::test]
fn two_files_are_one_run_and_a_tag_is_across_them(cx: &mut TestAppContext) {
    let mut c = open(cx, false);
    let (second, selected) = (path(&c.root, "second.hbt"), path(&c.root, "selected.hbt"));
    fs::write(&*second, format!("{SECOND}\ntest First\n  wait 1 ms\n")).unwrap();
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.services()
                .project()
                .update(cx, |p, cx| p.rescan(cx))
                .unwrap();
        })
    });
    draw(&mut c.v);
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.select_files(vec![selected.clone(), second.clone()], cx)
        })
    })
    .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(&*frame.chosen_files, [selected.clone(), second.clone()]);
    let scopes = frame.choices.unwrap();
    let file = scopes
        .iter()
        .find(|c| c.scope == Some(RunScope::File))
        .unwrap();
    assert_eq!(&*file.title, "파일 · selected.hbt, second.hbt");
    let row = |title: &str| scopes.iter().find(|c| &*c.title == title).cloned();
    assert_eq!(
        row("테스트 · Second · second.hbt").unwrap().scope,
        Some(RunScope::Test("Second".into()))
    );
    // `First` is a test of both files: its name would run both.
    for title in [
        "테스트 · First · selected.hbt",
        "테스트 · First · second.hbt",
    ] {
        let refused = row(title).unwrap();
        assert_eq!(refused.scope, None);
        assert_eq!(
            refused.availability,
            ActionState::Unavailable("다른 테스트도 고르는 이름 · First".into())
        );
    }
    assert!(
        scopes
            .iter()
            .any(|c| c.scope == Some(RunScope::Tag(Name::new("smoke").unwrap())))
    );
    let tag = RunScope::Tag(Name::new("slow").unwrap());
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.select_scope(tag.clone(), cx)))
        .unwrap();
    assert_eq!(c.v.update(|_, cx| c.view.read(cx).frame().scope), Some(tag));
    // Toggling a chosen file takes it out of the run.
    c.v.update(|_, cx| {
        c.view
            .update(cx, |v, cx| v.toggle_file(selected.clone(), cx))
    })
    .unwrap();
    draw(&mut c.v);
    assert_eq!(
        &*c.v.update(|_, cx| c.view.read(cx).frame().chosen_files),
        std::slice::from_ref(&second)
    );
}

/// Judgment D-28's screen share: the run panel says which profile each run of a series was and
/// how it ended, the worst first (the command line's order 4, 2, 1, 0, 3; a run without a code
/// before all), then the profiles that did not run and why. Both languages; the state words are
/// the run's (`RunView::state_words`). The slips: the runs in the order they ran, a profile
/// unnamed, the profiles not run left out, a reason in one language.
#[gpui::test]
fn the_panel_names_each_profiles_run_and_the_worst_stands_first(cx: &mut TestAppContext) {
    use hbs_runs::fixtures;
    use hbs_schema::language::Language;
    use hbs_ui::{UiLanguage, icons::Icon};
    let run = |name: &str, code: Option<u8>| {
        fixtures::ended_run(&format!("C:/EXAMPLE/duts/{name}.dut.toml"), code)
    };
    let unknown = run("c", None);
    for (ui, lang, head, rest) in [
        (
            UiLanguage::Korean,
            Language::Korean,
            "DUT 프로필별 실행 · 3 / 4",
            "d.dut.toml · 실행하지 않음 · 정지 완료",
        ),
        (
            UiLanguage::English,
            Language::English,
            "Runs by DUT profile · 3 / 4",
            "d.dut.toml · Not run · Stopped",
        ),
    ] {
        let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
            a.update(c, |a, c| a.set_language(ui, c));
            create_run_panel(s, a, 0, w, c)
        });
        let snapshot = fixtures::series(
            &[
                "C:/EXAMPLE/duts/a.dut.toml",
                "C:/EXAMPLE/duts/b.dut.toml",
                "C:/EXAMPLE/duts/c.dut.toml",
                "C:/EXAMPLE/duts/d.dut.toml",
            ],
            vec![run("a", Some(0)), run("b", Some(1)), unknown.clone()],
            Some(hbs_schema::language::LocalizedText {
                english: "Stopped".into(),
                korean: "정지 완료".into(),
            }),
        );
        v.update(|_, cx| {
            s.runs()
                .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
        });
        draw(&mut v);
        let lines: Vec<(String, Icon)> = v.update(|_, cx| {
            panel
                .read(cx)
                .series_lines()
                .iter()
                .map(|(text, icon)| (text.to_string(), *icon))
                .collect()
        });
        let ended = |name: &str, code: Option<u8>| {
            format!("{name}.dut.toml · {}", run(name, code).state_words(lang))
        };
        assert_eq!(
            lines,
            [
                (head.to_owned(), Icon::Info),
                (ended("c", None), Icon::Warning),
                (ended("b", Some(1)), Icon::Error),
                (ended("a", Some(0)), Icon::Success),
                (rest.to_owned(), Icon::Warning),
            ]
        );
    }
}

/// `fix.md` F2: the lines of a series go with its runs only. The stopped series of the test above
/// and, as the current run, a run under way of no series (one started after it): the panel shows
/// no line of the series, neither its ended runs nor its profiles not run, nor a line without a
/// profile name for the current run. The slips: the old series' lines under a later run, its
/// `돌지 않은 DUT 프로필 …` beside every run after it, the later run named ` · 실행 중`.
#[gpui::test]
fn the_lines_of_a_series_do_not_go_with_a_later_run(cx: &mut TestAppContext) {
    use hbs_runs::fixtures;
    let run = |name: &str, code: Option<u8>| {
        fixtures::ended_run(&format!("C:/EXAMPLE/duts/{name}.dut.toml"), code)
    };
    let (mut v, panel, s) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    let mut snapshot = fixtures::series(
        &["C:/EXAMPLE/duts/a.dut.toml", "C:/EXAMPLE/duts/b.dut.toml"],
        vec![run("a", Some(0))],
        Some(hbs_schema::language::LocalizedText {
            english: "Stopped".into(),
            korean: "정지 완료".into(),
        }),
    );
    // While the series' last run is current, its lines are there.
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot.clone(), cx))
    });
    draw(&mut v);
    assert_eq!(v.update(|_, cx| panel.read(cx).series_lines().len()), 3);
    snapshot.current = Some(std::sync::Arc::new(fixtures::run_of_no_series()));
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let lines: Vec<String> = v.update(|_, cx| {
        panel
            .read(cx)
            .series_lines()
            .iter()
            .map(|(text, _)| text.to_string())
            .collect()
    });
    assert!(lines.is_empty(), "{lines:?}");
}

/// Judgment D-28's screen share and FR-GAP-14, FR-FNB-27: the DUT profiles of a simulation are
/// chosen one or several, the first the workspace's; a bench run takes one. The image rows are
/// the names the first profile declares, and activating one asks the host for its file; real
/// speed is a simulation's switch. The slips: a second profile replacing the first instead of
/// joining it, several profiles taken for a bench run, an image name the profile does not
/// declare taken, the host never asked for the file, real speed taken for a bench run.
#[gpui::test]
fn profiles_images_and_real_speed_are_the_runs_choices(cx: &mut TestAppContext) {
    let mut c = open(cx, false);
    let (board, other) = (
        path(&c.root, "board.dut.toml"),
        path(&c.root, "other.dut.toml"),
    );
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(&*frame.chosen_profiles, std::slice::from_ref(&board));
    let names: Vec<String> = match frame.images.clone().unwrap() {
        Ok(names) => names.iter().map(|n| n.as_str().to_owned()).collect(),
        Err(why) => panic!("the board's images: {why}"),
    };
    assert_eq!(names, ["app", "boot"]);
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.toggle_dut(other.clone(), cx)))
        .unwrap();
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(&*frame.chosen_profiles, [board.clone(), other.clone()]);
    // The workspace's profile stays the first one's.
    let dut = c.v.update(|_, cx| {
        c.view
            .read(cx)
            .services()
            .context()
            .read(cx)
            .snapshot()
            .dut
            .clone()
    });
    assert_eq!(dut, Some(board.clone()));
    // A profile that is the only one stays.
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.toggle_dut(other.clone(), cx)))
        .unwrap();
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.toggle_dut(board.clone(), cx)))
        .unwrap();
    draw(&mut c.v);
    assert_eq!(
        &*c.v.update(|_, cx| c.view.read(cx).frame().chosen_profiles),
        std::slice::from_ref(&board)
    );
    // The image rows: activating the first asks the host for its file.
    let wanted = Rc::new(RefCell::new(Vec::new()));
    let seen = wanted.clone();
    let _subscription = c.v.update(|_, cx| {
        cx.subscribe(&c.view, move |_, e: &ImageFileWanted, _| {
            seen.borrow_mut().push(e.name.clone())
        })
    });
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    let images = frame.images.as_ref().unwrap().as_ref().unwrap().len();
    let focus =
        c.v.update(|_, cx| gpui::Focusable::focus_handle(c.view.read(cx), cx));
    c.v.update(|w, cx| focus.focus(w, cx));
    c.v.simulate_keystrokes("end up up up");
    for _ in 1..images {
        c.v.simulate_keystrokes("up");
    }
    c.v.simulate_keystrokes("enter");
    draw(&mut c.v);
    assert_eq!(*wanted.borrow(), [Name::new("app").unwrap()]);
    let chosen: Arc<Path> = Arc::from(Path::new("C:/EXAMPLE/other/app.bin"));
    c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.set_image(Name::new("app").unwrap(), chosen.clone(), cx)
        })
    })
    .unwrap();
    let undeclared = c.v.update(|_, cx| {
        c.view.update(cx, |v, cx| {
            v.set_image(Name::new("fpga").unwrap(), chosen.clone(), cx)
        })
    });
    assert!(undeclared.is_err());
    draw(&mut c.v);
    let frame = c.v.update(|_, cx| c.view.read(cx).frame());
    assert_eq!(frame.image_overrides.len(), 1);
    assert_eq!(frame.image_overrides[0].path, chosen);
    // Activating the row of a chosen file takes it back.
    c.v.update(|w, cx| focus.focus(w, cx));
    c.v.simulate_keystrokes("end up up up");
    for _ in 1..images {
        c.v.simulate_keystrokes("up");
    }
    c.v.simulate_keystrokes("enter");
    draw(&mut c.v);
    assert!(c.v.update(|_, cx| c.view.read(cx).frame().image_overrides.is_empty()));
    // Real speed.
    c.v.update(|_, cx| c.view.update(cx, |v, cx| v.set_real_time(true, cx)))
        .unwrap();
    assert!(c.v.update(|_, cx| c.view.read(cx).frame().real_time));
    c.v.update(|_, cx| {
        c.view
            .read(cx)
            .services()
            .context()
            .update(cx, |context, cx| {
                let now = context.snapshot();
                context.set(now.dut.clone(), now.bench.clone(), Some(Target::Bench), cx)
            })
    });
    draw(&mut c.v);
    let refused =
        c.v.update(|_, cx| c.view.update(cx, |v, cx| v.set_real_time(true, cx)))
            .unwrap_err();
    assert!(
        refused
            .text(hbs_ui::UiLanguage::English)
            .contains("A bench run is in real time")
    );
    let refused =
        c.v.update(|_, cx| {
            c.view.update(cx, |v, cx| {
                v.select_duts(vec![board.clone(), other.clone()], cx)
            })
        })
        .unwrap_err();
    assert!(
        refused
            .text(hbs_ui::UiLanguage::Korean)
            .contains("벤치 실행은 DUT 프로필 하나로 돈다")
    );
    assert!(matches!(
        c.v.update(|_, cx| c.view.read(cx).frame().confirm),
        Some(ConfirmState::Unavailable(_))
    ));
}

/// Package FU3-UI (owner check 3, D4 N7 of UIX: the mock's Run and DUT profiles sections share
/// one key column): the rows of a series' DUT profiles take the Run section's key column, so
/// their states start where the Run section's values do. Catches the 130 DIP column of before,
/// which put the profiles' states about 72 DIP to the right.
#[gpui::test]
fn the_profile_rows_of_a_series_share_the_run_sections_key_column(cx: &mut TestAppContext) {
    use hbs_runs::fixtures;
    let run = |name: &str, code: Option<u8>| {
        fixtures::ended_run(&format!("C:/EXAMPLE/duts/{name}.dut.toml"), code)
    };
    let (mut v, _panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(hbs_ui::UiLanguage::English, c));
        create_run_panel(s, a, 0, w, c)
    });
    let snapshot = fixtures::series(
        &[
            "C:/EXAMPLE/duts/alpha.dut.toml",
            "C:/EXAMPLE/duts/beta.dut.toml",
        ],
        vec![run("alpha", Some(0)), run("beta", Some(1))],
        None,
    );
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let kind = v.debug_bounds("text:Kind").unwrap();
    for name in ["text:alpha", "text:beta"] {
        let key = v.debug_bounds(name).unwrap();
        assert!(
            (key.size.width - kind.size.width).abs() <= gpui::px(0.5)
                && (key.left() - kind.left()).abs() <= gpui::px(0.5),
            "{name}: {key:?} against Kind {kind:?}"
        );
    }
}
