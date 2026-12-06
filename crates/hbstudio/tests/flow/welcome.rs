//! The first steps (package UXR-FLOW, review U28, U29): the screen language chosen on the
//! welcome page, the guide after the example opened, and the manual from the Help menu.

use std::path::Path;

use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_ui::UiLanguage;
use hbs_view_welcome::{GuideStep, WelcomeAction, WelcomeGuide, WelcomeLanguage};
use hbstudio::AppInputs;

use crate::scenario::palette_query;
use crate::start::{active_title, overlay, shell};
use crate::support::{AppHarness, ScratchApp};

/// The palette row `title`'s reason; `None` while it can run.
fn reason(h: &mut AppHarness, title: &str) -> Option<String> {
    let picker = palette_query(h, title);
    let found = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .find(|item| item.label.as_ref() == title)
            .map(|item| item.disabled_reason.as_ref().map(|r| r.to_string()))
    });
    h.main_window().key("escape");
    h.settle();
    found.unwrap_or_else(|| panic!("no palette row {title}"))
}

fn run(h: &mut AppHarness, id: &str) {
    let shell = shell(h);
    let ran = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
    assert_eq!(ran, Ok(()));
    h.settle();
}

/// No settings file: the window is in English (the default stays). The welcome page's `한국어`
/// sets setting 10 to `ko` and the window is Korean at once; `English` sets it back. Catches a
/// choice that does not reach the setting, a window that waits for a restart, and a default
/// taken from the OS.
#[gpui::test]
fn the_welcome_language_sets_setting_10_and_the_window_follows(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-language");
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    assert_eq!(h.read(|a, _| a.language()), UiLanguage::English);
    let welcome = h.read(|a, _| a.welcome_view().unwrap());
    for (chosen, word) in [(UiLanguage::Korean, "ko"), (UiLanguage::English, "en")] {
        h.update(|_, cx| welcome.update(cx, |_, cx| cx.emit(WelcomeLanguage(chosen))));
        h.settle();
        let setting = h.read(|a, cx| a.models().settings().read(cx).snapshot().language());
        assert_eq!(setting.code(), word);
        assert_eq!(h.read(|a, _| a.language()), chosen);
    }
    drop(h);
    scratch.finish();
}

/// The example opened from the welcome page: the page shows its guide (three steps) while the
/// example's tab stays in front; `실행…` opens the run settings for the example's tab, `디버그…` the same with
/// debug on, `결과 보기` the results panel; nothing runs before the person confirms. `안내 닫기`
/// hides the guide. Catches a guide never shown, the example's tab pushed back, a step that does
/// nothing or starts a run by itself, and a guide that cannot be closed.
#[gpui::test]
fn the_guide_after_the_example_starts_each_step_and_closes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-guide");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let welcome = h.read(|a, _| a.welcome_view().unwrap());
    h.update(|_, cx| welcome.update(cx, |_, cx| cx.emit(WelcomeAction::OpenExample)));
    h.settle();
    assert!(h.cx.did_prompt_for_paths(), "no folder window");
    let place = scratch.root().join("example-place");
    std::fs::create_dir_all(&place).unwrap();
    h.cx.simulate_path_prompt_response(|_| Some(vec![place.clone()]));
    h.settle();
    assert_eq!(
        h.read(|_, cx| welcome.read(cx).guide().map(|g| g.to_string())),
        Some("welcome.hbt".to_owned())
    );
    let center = h.read(|a, cx| {
        let shell = a.shell().unwrap();
        shell.read(cx).state().regions[hbs_shell::Region::Center.index()]
            .active_panel
            .clone()
    });
    assert_eq!(
        center.as_deref(),
        Some("hbstudio.panel.welcome"),
        "the guide is in front"
    );
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    for (step, debug) in [(GuideStep::Run, false), (GuideStep::Debug, true)] {
        h.update(|_, cx| welcome.update(cx, |_, cx| cx.emit(WelcomeGuide::Step(step))));
        h.settle();
        assert!(
            matches!(overlay(&h), Some(ShellOverlay::Dialog { id }) if id.as_str() == hbstudio::RUN_SETTINGS_DIALOG),
            "{:?}",
            overlay(&h)
        );
        let frame = h.read(|a, cx| a.run_settings().unwrap().read(cx).frame());
        assert_eq!(frame.debug, debug);
        assert!(
            runs.read_with(&h.cx, |r, _| r.snapshot().current.is_none()),
            "nothing runs"
        );
        h.main_window().key("escape");
        h.settle();
    }
    h.update(|_, cx| welcome.update(cx, |_, cx| cx.emit(WelcomeGuide::Step(GuideStep::Results))));
    h.settle();
    let bottom = h.read(|a, cx| {
        let shell = a.shell().unwrap();
        shell.read(cx).state().regions[hbs_shell::Region::Bottom.index()]
            .active_panel
            .clone()
    });
    assert_eq!(bottom.as_deref(), Some(hbstudio::PANEL_RESULTS));
    h.update(|_, cx| welcome.update(cx, |_, cx| cx.emit(WelcomeGuide::Dismiss)));
    h.settle();
    assert_eq!(h.read(|_, cx| welcome.read(cx).guide().cloned()), None);
    drop(h);
    scratch.finish();
}

/// `도움말: 설명서`: without an app folder it is `쓸 수 없음(앱 폴더를 모름)`; with an app folder that
/// holds no manual it is `쓸 수 없음(앱 폴더에 설명서 없음)`, even though the source tree has
/// `docs/manual`; with `manual\README.md` beside the engine it opens it as a tab. Catches a menu
/// row that opens nothing or the source tree's manual in its place, and one off without its
/// reason.
#[gpui::test]
fn the_manual_opens_from_the_app_folder_or_says_why_not(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-manual");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    assert_eq!(
        reason(&mut h, "도움말: 설명서").as_deref(),
        Some("쓸 수 없음(앱 폴더를 모름)")
    );
    drop(h);
    let install = scratch.root().join("install");
    let engine = || {
        AppInputs::new(Ok(scratch.folders().clone()))
            .with_engine(hbstudio::EnginePlace::new(install.join("hbs.exe")).unwrap())
    };
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/manual/README.md")
            .is_file()
    );
    let mut h = AppHarness::start(cx, engine()).unwrap();
    h.settle();
    assert_eq!(
        reason(&mut h, "도움말: 설명서").as_deref(),
        Some("쓸 수 없음(앱 폴더에 설명서 없음)")
    );
    drop(h);
    scratch.write(&install.join("manual").join("README.md"), b"# Manual\n");
    let mut h = AppHarness::start(cx, engine()).unwrap();
    h.settle();
    assert_eq!(reason(&mut h, "도움말: 설명서"), None);
    run(&mut h, "hbstudio.help.manual");
    assert_eq!(active_title(&h).as_deref(), Some("README.md"));
    drop(h);
    scratch.finish();
}
