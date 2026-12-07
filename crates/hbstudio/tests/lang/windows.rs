//! The settings window's make-safe button and combo box, the welcome tab's folder windows and
//! the center's layout restore error, in both languages.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{Context, Entity, TestAppContext};
use hbs_station::fixtures::{BenchBarrier, attach_bench, publish};
use hbs_station::{BenchObservation, BenchPhase, Known};
use hbs_ui::combobox::ComboBox;
use hbs_view_welcome::WelcomeAction;

use super::{assert_painted, painted_at, set_language};
use crate::scenario::shell;
use crate::start::launch;
use crate::support::{AppHarness, ScratchApp};

/// A bench observation of session `session` in `state`, with nothing else known.
fn observation(session: u64, state: BenchPhase) -> BenchObservation {
    BenchObservation {
        session,
        revision: Some(1),
        idle_time: None,
        closed: false,
        state: Known::Known(state),
        fingerprint: Some("a".repeat(64)),
        devices: vec![],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    }
}

/// The standalone window reads the station even before a bench is attached.
#[gpui::test]
fn settings_footer_paints_the_disconnected_station_in_each_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-settings-before-attach");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.main_window().key("ctrl-,");
    for ((language, _), status) in super::LANGUAGES
        .into_iter()
        .zip(["bench-status-Disconnected", "bench-status-연결 안 됨"])
    {
        set_language(&mut h, language);
        let mut settings = h.settings_window();
        settings.draw();
        assert!(settings.cx.debug_bounds(status).is_some(), "{status}");
    }
    drop(h);
    scratch.finish();
}

/// Catches the settings window's make-safe button drawn in Korean only, or a button that keeps
/// the old language after a change while the window is open.
#[gpui::test]
fn the_settings_window_make_safe_button_is_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-settings-safe");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, BenchBarrier::default(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observation = Some(Arc::new(observation(7, BenchPhase::Armed)));
        publish(s, snapshot, cx);
    });
    h.settle();
    h.main_window().draw();
    h.main_window().key("ctrl-,");
    let words = ["Make safe", "안전 상태로"];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let mut settings = h.settings_window();
        settings.draw();
        assert_painted(&mut settings, &[words[index]], &[words[1 - index]]);
    }
    drop(h);
    scratch.finish();
}

/// Catches the settings window's combo box drawing its empty list in Korean only, or keeping
/// the old words after a change while the list is open.
#[gpui::test]
fn the_settings_combo_box_draws_its_empty_list_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-settings-combo");
    let mut h = launch(cx, &scratch);
    h.main_window().draw();
    let combos: Rc<RefCell<Vec<Entity<ComboBox>>>> = Rc::default();
    let seen = Rc::clone(&combos);
    let watching = h.cx.update(|cx| {
        cx.observe_new(move |_: &mut ComboBox, _, cx: &mut Context<ComboBox>| {
            seen.borrow_mut().push(cx.entity())
        })
    });
    h.main_window().key("ctrl-,");
    h.settle();
    drop(watching);
    // The first combo box of the window is the language's (`hbs_view_settings.md`).
    let combo = combos.borrow().first().cloned().expect("a combo box");
    let value =
        h.cx.read(|cx| combo.read(cx).input().read(cx).value().to_owned());
    combo.update(&mut h.cx, |combo, cx| {
        combo.open(cx);
        combo.set_candidates(value, Vec::new(), cx).unwrap();
    });
    let words = ["No candidates", "후보 없음"];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let value =
            h.cx.read(|cx| combo.read(cx).input().read(cx).value().to_owned());
        combo.update(&mut h.cx, |combo, cx| {
            combo.open(cx);
            combo.set_candidates(value, Vec::new(), cx).unwrap();
        });
        let mut settings = h.settings_window();
        settings.draw();
        assert!(
            painted_at(&mut settings, words[index]).is_some(),
            "{}",
            words[index]
        );
        assert!(painted_at(&mut settings, words[1 - index]).is_none());
    }
    drop(h);
    scratch.finish();
}

/// ACC-7.28 (`ux.md` 13.2, ADR 0070 B.5): the settings window names the chosen screen language
/// by its own name, `English` or `한국어`, whatever the window's language (the candidates are
/// the same words, which `hbs_view_settings`' unit test holds). Catches a name in the window's
/// language (`영어`, `Korean`, as before UXR-L2).
#[gpui::test]
fn the_language_candidates_are_their_own_names_in_both_window_languages(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-settings-names");
    let mut h = launch(cx, &scratch);
    h.main_window().draw();
    h.main_window().key("ctrl-,");
    h.settle();
    for ((language, _), own) in super::LANGUAGES.into_iter().zip(["English", "한국어"]) {
        set_language(&mut h, language);
        let mut settings = h.settings_window();
        settings.draw();
        assert_painted(&mut settings, &[own], &["영어", "Korean"]);
    }
    drop(h);
    scratch.finish();
}

/// ADR 0070 B.5, `ux.md` 13.2 (ACC-7.28): the system folder window of each welcome action and
/// of the folder opening gets the short words of its confirm button in the window's language.
/// Catches a window that asks in Korean only, with no words (`prompt: None`), or with a sentence
/// that does not fit a button (`Choose a folder for the new example project`).
#[gpui::test]
fn the_welcome_folder_windows_ask_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-welcome");
    let mut h = launch(cx, &scratch);
    h.main_window().draw();
    let welcome = h.read(|a, _| a.welcome_view()).expect("the welcome tab");
    let asked = ["Select folder", "폴더 선택"];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        for action in [
            WelcomeAction::OpenExample,
            WelcomeAction::SetUpBench,
            WelcomeAction::OpenFolder,
        ] {
            let expected = asked[index];
            welcome.update(&mut h.cx, |_, cx| cx.emit(action));
            h.settle();
            assert!(h.cx.did_prompt_for_paths(), "{action:?}");
            let prompt: Rc<RefCell<Option<String>>> = Rc::default();
            let seen = Rc::clone(&prompt);
            h.cx.simulate_path_prompt_response(move |options| {
                *seen.borrow_mut() = options.prompt.as_ref().map(|p| p.to_string());
                None
            });
            h.settle();
            assert_eq!(prompt.borrow().as_deref(), Some(expected));
        }
    }
    drop(h);
    scratch.finish();
}

/// Catches the center's line after a refused layout drawn in Korean only, or not following a
/// change of language.
#[gpui::test]
fn the_center_layout_restore_error_is_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-layout-restore");
    // A layout text that reads but that the shell refuses: a left region too narrow.
    let mut layout = hbs_shell::LayoutState::default();
    layout.regions[hbs_shell::Region::Left.index()].preferred =
        hbs_shell::PreferredSize::WidthRem(1.);
    let state = hbs_workspace::UiState {
        conversation_choices: Default::default(),
        layout: Some(hbs_shell::layout_to_text(&layout)),
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    scratch.write(
        &scratch.ui_state_file(),
        hbs_workspace::ui_state_to_text(&state).unwrap().as_bytes(),
    );
    let mut h = launch(cx, &scratch);
    let words = [
        ("Layout restore error: ", " · Default layout"),
        ("배치 복원 오류: ", " · 기본 배치"),
    ];
    let mut shown = Vec::new();
    for (index, (language, kit)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let shell = shell(&h);
        let message =
            h.cx.read(|cx| shell.read(cx).restore_message(kit))
                .expect("a refused layout");
        assert!(
            message.starts_with(words[index].0) && message.ends_with(words[index].1),
            "{message}"
        );
        assert!(
            !message.contains(words[1 - index].0.trim_end()),
            "{message}"
        );
        let mut main = h.main_window();
        main.draw();
        assert!(painted_at(&mut main, &message).is_some(), "{message}");
        shown.push(message.to_string());
    }
    let mut main = h.main_window();
    assert!(painted_at(&mut main, &shown[1]).is_some());
    assert!(painted_at(&mut main, &shown[0]).is_none());
    drop(h);
    scratch.finish();
}
