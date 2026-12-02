//! Package FX-UI1b (judgment 96, wave 2): the shell's part of the authoring screens' rest.
//!
//! - The palette's rows show the keys of the commands (FR-UXA-27, FR-ALL-22, FR-UXB-29).
//! - A menu entry whose command cannot run is disabled with its reason (FR-UXA-18).
//! - The safety button is drawn disabled with its reason when no request can go, and a press
//!   still asks (FX-UI2 request 4, FR-UXB-5).
//! - The bench's state word in the status bar is a state label: icon and words (FR-UXA-24,
//!   FR-UXB-10).
//! - The window has a title: the app's name, after the folder and file (FR-UXA-40).

use std::{cell::Cell, rc::Rc};

use gpui::{SharedString, TestAppContext};
use hbs_shell::{
    APP_NAME, Availability, BenchStatusStyle, COMMAND_TAB_SAVE, Command, OneLine, RUN_START,
    Registry, SETTINGS_OPEN,
};
use hbs_ui::{StatusTone, icons::Icon};

use crate::support::ShellHarness;
use crate::tabs::open;

/// The palette's items as `(label, key)`, in order.
fn palette_keys(h: &mut ShellHarness) -> Vec<(String, Option<String>)> {
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    let picker = h.read(|shell, _| shell.palette()).unwrap();
    h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .map(|item| {
                (
                    item.label.to_string(),
                    item.hint.as_ref().map(|hint| hint.to_string()),
                )
            })
            .collect()
    })
}

/// FR-UXA-27, FR-ALL-22, FR-UXB-29: catches palette rows without the key of their command. A
/// command the shell's keymap runs shows its binding (F4, Ctrl+,), also while it cannot run; a
/// command that borrows another action's key shows that key (an editor's Ctrl+F; contract change
/// KEY-C: all from the registered key table). Before FX-UI1b
/// only the debugger's six and the four tab commands had a key.
#[gpui::test]
fn palette_rows_show_the_keys_of_their_commands(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |registry: &mut Registry, _| {
        registry
            .add_command(
                Command::new(RUN_START, "실행: 실행 시작", |_, _, _| {}).available_when(|_, _| {
                    Availability::Unavailable(OneLine::new("열린 문서 탭 없음").unwrap())
                }),
            )
            .unwrap();
        registry
            .add_command(Command::new(SETTINGS_OPEN, "설정: 설정 열기", |_, _, _| {}))
            .unwrap();
        registry
            .add_command(Command::new("x.find", "편집기: 찾기", |_, _, _| {}))
            .unwrap();
        registry
            .add_command(Command::new("x.none", "프로젝트: 새로 고침", |_, _, _| {}))
            .unwrap();
    });
    // Contract change KEY-C: the keys come from the registered table; the editor command shows
    // the key of the editor action it borrows (`shows_key_of`, `hbs_keymap.md` 9.3).
    let mut find = crate::support::free_command("x.find");
    find.shows_key_of = hbs_keymap::ActionId::new("x.editor.find");
    let mut editor_find = crate::support::free_command("x.editor.find");
    editor_find.contexts = vec![hbs_keymap::KeyContext::Editor];
    let keys = crate::support::key_table(
        vec![find, editor_find, crate::support::free_command("x.none")],
        vec![crate::support::default_key(
            "ctrl-f",
            "x.editor.find",
            hbs_keymap::KeyContext::Editor,
        )],
    );
    h.apply_keys(keys);
    let rows = palette_keys(&mut h);
    let key = |title: &str| {
        rows.iter()
            .find(|(label, _)| label == title)
            .and_then(|(_, key)| key.clone())
    };
    assert_eq!(key("실행: 실행 시작").as_deref(), Some("F4"));
    assert_eq!(key("설정: 설정 열기").as_deref(), Some("Ctrl+,"));
    assert_eq!(key("편집기: 찾기").as_deref(), Some("Ctrl+F"));
    assert_eq!(key("프로젝트: 새로 고침"), None);
    assert_eq!(key("탭: 저장").as_deref(), Some("Ctrl+S"));
}

/// The menu's entries as `(label, enabled)`.
fn menu_entries(h: &mut ShellHarness) -> Vec<(String, bool, Option<String>)> {
    let menu = h.read(|shell, _| shell.menu());
    h.read(|_, cx| {
        menu.read(cx)
            .entries()
            .iter()
            .map(|entry| {
                (
                    entry.label().to_owned(),
                    entry.is_enabled(),
                    entry
                        .reason_in(hbs_ui::UiLanguage::Korean)
                        .map(ToString::to_string),
                )
            })
            .collect()
    })
}

/// FR-UXA-18: catches a menu entry that looks enabled while its command cannot run. Without a
/// document tab `저장` is disabled with the shell's reason; with one it is enabled again; an
/// entry with no command stays as it was. Before FX-UI1b every entry was always enabled.
#[gpui::test]
fn a_menu_entry_is_disabled_with_the_reason_of_its_command(cx: &mut TestAppContext) {
    let ran = Rc::new(Cell::new(0));
    let count = ran.clone();
    let mut h = ShellHarness::new(cx, None, move |registry: &mut Registry, _| {
        registry
            .add_command_menu("Save", "저장", COMMAND_TAB_SAVE, move |_, _| {
                count.set(count.get() + 1)
            })
            .unwrap();
        registry.add_menu("항목 하나", |_, _| {}).unwrap();
    });
    assert_eq!(
        menu_entries(&mut h),
        [
            (
                "저장".to_owned(),
                false,
                Some("쓸 수 없음(열린 문서 탭 없음)".to_owned())
            ),
            ("항목 하나".to_owned(), true, None),
        ]
    );
    open(&mut h, "doc-a", "가.hbt", false);
    h.draw();
    assert_eq!(
        menu_entries(&mut h),
        [
            ("저장".to_owned(), true, None),
            ("항목 하나".to_owned(), true, None)
        ]
    );
    assert_eq!(ran.get(), 0);
}

/// FX-UI2 request 4 (FR-UXB-5): catches a safety button drawn enabled while no request can go.
/// With a reason it is drawn disabled with `쓸 수 없음(reason)` and a press still dispatches
/// `MakeSafe`, whose handler tells why; without one it is a plain button. Before FX-UI1b the
/// shell had no reason to draw and the button always looked enabled.
#[gpui::test]
fn the_safety_button_is_disabled_with_its_reason_and_still_asks(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_: &mut Registry, _| {});
    let asked = Rc::new(Cell::new(0));
    let count = asked.clone();
    h.cx.update(|_, cx| {
        cx.on_action(move |_: &hbs_shell::MakeSafe, _| count.set(count.get() + 1));
    });
    h.update(|shell, window, cx| shell.set_connected_bench(Some(3), window, cx));
    h.update(|shell, _, cx| shell.set_safety_unavailable(Some("엔진 응답 대기".into()), cx));
    h.draw();
    assert!(
        h.bounds("bench-safe-unavailable:쓸 수 없음(엔진 응답 대기)")
            .is_some()
    );
    let button = h.bounds("shell-safe-first").unwrap();
    h.cx.simulate_click(button.center(), gpui::Modifiers::none());
    h.draw();
    assert_eq!(asked.get(), 1);
    h.update(|shell, _, cx| shell.set_safety_unavailable(None, cx));
    h.draw();
    assert!(
        h.bounds("bench-safe-unavailable:쓸 수 없음(엔진 응답 대기)")
            .is_none()
    );
}

/// FR-UXA-24, FR-UXB-10 (the shell's part): catches the bench's state word drawn as bare
/// words. The status bar draws it as a state label with the icon and tone it is given. Before
/// FX-UI1b it was text without an icon.
#[gpui::test]
fn the_bench_state_in_the_status_bar_has_its_icon(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_: &mut Registry, _| {});
    h.update(|shell, _, cx| {
        shell.set_bench_status(Some(SharedString::from("안전 미확인 · 낡음")), cx);
        shell.set_bench_status_style(
            BenchStatusStyle {
                icon: Icon::Warning,
                tone: StatusTone::Warning,
            },
            cx,
        );
    });
    h.draw();
    assert!(
        h.bounds("status:triangle-alert.svg:안전 미확인 · 낡음")
            .is_some()
    );
}

/// FR-UXA-40: catches a window without a title. With no folder and no file the window's title
/// and the drawn title are the app's name; with a folder and a file they come first. Before
/// FX-UI1b the window had no title and the drawn one was empty.
#[gpui::test]
fn the_window_title_names_the_app(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_: &mut Registry, _| {});
    assert_eq!(h.cx.window_title().as_deref(), Some(APP_NAME));
    h.update(|shell, _, cx| shell.set_title(Some("example".into()), Some("boot.hbt".into()), cx));
    h.draw();
    assert_eq!(
        h.cx.window_title().as_deref(),
        Some("example — boot.hbt — hbstudio")
    );
    h.update(|shell, _, cx| shell.set_title(None, None, cx));
    h.draw();
    assert_eq!(h.cx.window_title().as_deref(), Some(APP_NAME));
}
