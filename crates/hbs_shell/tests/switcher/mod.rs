//! The tab switcher and the close of the other tabs (package UXR-FIN2; ADR 0071 decision 5;
//! `ux.md` 2.1.1 「탭 전환기와 탭 묶음 동작」): their availability, the recency order, the keys
//! while the switcher is shown, the confirm when `Ctrl` is let go, and the close of the other
//! tabs with the window-close confirmation's answers and the registrant's reports.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::{ShellHarness, ShellSlot, shell_command};
use crate::tabs::{Doc, open, tab_id};
use gpui::{Modifiers, ModifiersChangedEvent, SharedString, TestAppContext};
use hbs_shell::{
    Availability, COMMAND_TAB_CLOSE_OTHERS, COMMAND_TAB_SWITCHER, COMMAND_TAB_SWITCHER_BACK,
    CommandContext, Panel, Region, Shell, ShellError, ShellOverlay, TAB_COMMANDS, TabEvent, TabId,
    tab_availability,
};

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

fn active_tab(h: &mut ShellHarness) -> Option<TabId> {
    h.read(|shell, _| shell.active_tab())
}

/// Binds the switcher's two keys and the close of the other tabs as the app's default table
/// does (`hbs_keymap.md` 12.5), in `Shell`.
fn bind_tab_keys(h: &mut ShellHarness) {
    h.cx.update(|_, cx| {
        let bindings = [
            ("ctrl-tab", COMMAND_TAB_SWITCHER),
            ("ctrl-shift-tab", COMMAND_TAB_SWITCHER_BACK),
            ("ctrl-shift-alt-t", COMMAND_TAB_CLOSE_OTHERS),
        ]
        .map(|(keys, id)| hbs_shell::key_binding(id, keys, "Shell", cx).unwrap());
        cx.bind_keys(bindings);
    });
}

/// `Ctrl` pressed (`true`) or let go, as the platform reports it.
fn ctrl(h: &mut ShellHarness, held: bool) {
    let modifiers = if held {
        Modifiers::control()
    } else {
        Modifiers::none()
    };
    h.cx.simulate_event(ModifiersChangedEvent {
        modifiers,
        capslock: Default::default(),
    });
    h.draw();
}

fn run(h: &mut ShellHarness, id: &str) -> Result<(), ShellError> {
    let answer = h.update(|shell, window, cx| shell.run_tab_command(id, window, cx));
    h.draw();
    answer
}

/// The switcher's rows as `(label, note)`, and the active row.
fn rows(h: &mut ShellHarness) -> (Vec<(String, Option<String>)>, Option<usize>) {
    h.read(|shell, cx| {
        let picker = shell.tab_switcher().expect("the switcher is shown");
        let picker = picker.read(cx);
        (
            picker
                .items()
                .iter()
                .map(|item| {
                    (
                        item.label.to_string(),
                        item.hint.as_ref().map(ToString::to_string),
                    )
                })
                .collect(),
            picker.active_index(),
        )
    })
}

fn labels(h: &mut ShellHarness) -> Vec<String> {
    rows(h).0.into_iter().map(|(label, _)| label).collect()
}

fn active_row(h: &mut ShellHarness) -> Option<usize> {
    rows(h).1
}

/// Registers the tab commands as the registrant does (`hbs_shell.md` 「꾸러미 UXR-FIN2」): each
/// checked with `tab_availability` and run with `Shell::run_tab_command`.
fn register_tab_commands(registry: &mut hbs_shell::Registry, slot: &ShellSlot) {
    for (id, title) in TAB_COMMANDS {
        let command = shell_command(id, title.korean, slot, move |shell, window, cx| {
            shell.run_tab_command(id, window, cx).unwrap();
        })
        .available_when(move |context, _| tab_availability(id, context).unwrap());
        registry.add_command(command).unwrap();
    }
}

/// A shell with the tab commands registered and their keys bound, and `register` for the rest.
fn tab_shell(
    cx: &mut TestAppContext,
    register: impl FnOnce(&mut hbs_shell::Registry),
) -> ShellHarness {
    let slot = ShellSlot::default();
    let filled = slot.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        register_tab_commands(registry, &filled);
        register(registry);
    });
    slot.fill(&h);
    bind_tab_keys(&mut h);
    h
}

/// A shell with the center panel `시작` and the tabs `가`, `나`, `다` opened in that order
/// (`다` active), the switcher's keys bound.
fn three(cx: &mut TestAppContext) -> (ShellHarness, [Doc; 3]) {
    let mut h = tab_shell(cx, |registry| {
        registry
            .add_panel(Panel::new("welcome", "시작", Region::Center, |_, cx| {
                crate::support::TestView::new("시작", cx)
            }))
            .unwrap();
    });
    let a = open(&mut h, "doc-a", "가", false);
    let b = open(&mut h, "doc-b", "나", false);
    let c = open(&mut h, "doc-c", "다", false);
    (h, [a, b, c])
}

/// The checks of the three commands on the context alone: the switcher needs two entries of
/// the strip, the close of the other tabs an active document tab and another one; another id
/// is none of theirs. Catches a switcher offered over one entry and a close of the other tabs
/// offered with no active tab or no other tab.
#[test]
fn the_tab_commands_need_two_entries_or_an_active_tab_and_another() {
    let reason = |answer: Option<Availability>| match answer {
        Some(Availability::Unavailable(reason)) => Some(reason.as_str().to_owned()),
        Some(Availability::Available) => None,
        None => Some("no answer".to_owned()),
    };
    let with = |strip_entries, document_tabs, active: bool| CommandContext {
        active_tab: active.then(|| tab_id("doc-a")),
        strip_entries,
        document_tabs,
        ..CommandContext::default()
    };
    for id in [COMMAND_TAB_SWITCHER, COMMAND_TAB_SWITCHER_BACK] {
        assert_eq!(
            reason(tab_availability(id, &with(1, 1, true))).as_deref(),
            Some("옮겨 갈 탭 없음")
        );
        assert_eq!(reason(tab_availability(id, &with(2, 0, false))), None);
    }
    let close = |context| reason(tab_availability(COMMAND_TAB_CLOSE_OTHERS, &context));
    assert_eq!(
        close(with(3, 2, false)).as_deref(),
        Some("닫을 다른 탭 없음")
    );
    assert_eq!(
        close(with(3, 1, true)).as_deref(),
        Some("닫을 다른 탭 없음")
    );
    assert_eq!(close(with(3, 2, true)), None);
    assert!(tab_availability("shell.tab.next", &with(3, 2, true)).is_none());
}

/// `ux.md` 2.1.1: `Ctrl+Tab` with `Ctrl` held lists the strip's entries, the latest active
/// first and the panel never active since last; the entry active before is the active row and
/// the center does not change while the rows move; `Ctrl+Tab` and `Ctrl+Shift+Tab` move around
/// at the ends; letting `Ctrl` go makes the active row's entry the active one, focused. Catches
/// a list in strip order, a first row that is the active entry itself, a center that follows
/// the rows, a move that stops at an end, and a release that confirms nothing.
#[gpui::test]
fn ctrl_tab_lists_the_recent_entries_and_letting_ctrl_go_confirms(cx: &mut TestAppContext) {
    let (mut h, [a, _, c]) = three(cx);
    ctrl(&mut h, true);
    assert!(!h.key("ctrl-tab"));
    assert_eq!(overlay(&mut h), Some(ShellOverlay::TabSwitcher));
    assert_eq!(labels(&mut h), ["다", "나", "가", "시작"]);
    assert_eq!(active_row(&mut h), Some(1));
    assert!(!h.key("ctrl-tab"));
    assert_eq!(active_row(&mut h), Some(2));
    assert_eq!(active_tab(&mut h), Some(c.id.clone()), "the center waits");
    for expected in [1, 0, 3, 2] {
        assert!(!h.key("ctrl-shift-tab"));
        assert_eq!(active_row(&mut h), Some(expected));
    }
    assert!(!h.key("ctrl-tab"));
    assert!(!h.key("ctrl-tab"));
    assert_eq!(
        active_row(&mut h),
        Some(0),
        "around from the last row to the first"
    );
    assert!(!h.key("ctrl-tab"));
    assert!(!h.key("ctrl-tab"));
    ctrl(&mut h, false);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(active_tab(&mut h), Some(a.id.clone()));
    assert!(h.is_focused(&a.focus));
    // The order follows: `가` is the latest now, `다` the one before.
    ctrl(&mut h, true);
    assert!(!h.key("ctrl-tab"));
    assert_eq!(labels(&mut h), ["가", "다", "나", "시작"]);
    assert_eq!(active_row(&mut h), Some(1));
    // `Escape` closes it and changes nothing.
    assert!(!h.key("escape"));
    ctrl(&mut h, false);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(active_tab(&mut h), Some(a.id.clone()));
}

/// `Ctrl+Shift+Tab` opens on the oldest entry; arrows move it as in a picker and `Enter`
/// confirms; opened from the palette (no `Ctrl` held) a release confirms nothing. A dirty tab's
/// row carries the strip's unsaved words. Over a single entry the commands are refused with
/// their reason and nothing is shown. Catches a backward switcher that starts at the second
/// row, an `Enter` that confirms nothing, a release confirm without `Ctrl` held at the open,
/// and a dirty tab whose row does not say it.
#[gpui::test]
fn the_backward_switcher_starts_at_the_oldest_and_enter_confirms(cx: &mut TestAppContext) {
    let (mut h, [_, b, _]) = three(cx);
    h.update(|shell, _, cx| shell.set_tab_dirty(&b.id, true, cx))
        .unwrap();
    h.draw();
    ctrl(&mut h, true);
    assert!(!h.key("ctrl-shift-tab"));
    let (rows, active) = rows(&mut h);
    assert_eq!(active, Some(3));
    assert_eq!(
        rows[1],
        ("나".to_owned(), Some("저장 안 됨".to_owned())),
        "the unsaved mark's words"
    );
    assert_eq!(rows[0].1, None);
    assert!(!h.key("up"));
    assert!(!h.key("up"));
    assert_eq!(active_row(&mut h), Some(1));
    assert!(!h.key("enter"));
    assert_eq!(overlay(&mut h), None);
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    ctrl(&mut h, false);

    // From the palette's path: no `Ctrl` held, so letting go of nothing confirms nothing.
    assert_eq!(run(&mut h, COMMAND_TAB_SWITCHER), Ok(()));
    assert_eq!(active_row(&mut h), Some(1));
    ctrl(&mut h, false);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::TabSwitcher));
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    // A second tab command while it is shown is refused.
    assert_eq!(
        h.update(|shell, window, cx| shell.run_tab_command(COMMAND_TAB_CLOSE_OTHERS, window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert!(!h.key("escape"));
}

/// Over one entry of the strip the switcher is refused, and with no other document tab the
/// close of the other tabs is, each with its reason, and nothing is shown or closed; an id that
/// is no tab command is `UnknownCommand`. Catches a command that runs while its check says no.
#[gpui::test]
fn the_tab_commands_are_refused_with_their_reasons(cx: &mut TestAppContext) {
    let mut h = tab_shell(cx, |_| {});
    let a = open(&mut h, "doc-a", "가", false);
    let reason = |answer: Result<(), ShellError>| match answer {
        Err(ShellError::Unavailable { reason, .. }) => reason.as_str().to_owned(),
        other => format!("{other:?}"),
    };
    for id in [COMMAND_TAB_SWITCHER, COMMAND_TAB_SWITCHER_BACK] {
        assert_eq!(reason(run(&mut h, id)), "옮겨 갈 탭 없음");
    }
    assert_eq!(
        reason(run(&mut h, COMMAND_TAB_CLOSE_OTHERS)),
        "닫을 다른 탭 없음"
    );
    assert_eq!(overlay(&mut h), None);
    assert_eq!(active_tab(&mut h), Some(a.id.clone()));
    assert_eq!(
        run(&mut h, "shell.tab.next"),
        Err(ShellError::UnknownCommand("shell.tab.next".into()))
    );
}

/// Chooses the answer `index` of the shown confirmation with the keys: it opens on `취소`
/// (2), and `left` moves to the answer before.
fn answer(h: &mut ShellHarness, index: usize) {
    for _ in index..2 {
        assert!(!h.key("left"));
    }
    assert!(!h.key("enter"));
}

fn titles(h: &mut ShellHarness) -> Vec<SharedString> {
    h.read(|shell, _| shell.tabs().iter().map(|tab| tab.title.clone()).collect())
}

/// `ux.md` 2.1.1 「다른 탭 닫기」 with no unsaved tab among the others: they close at once and
/// the active tab and the registered panel stay. Catches a close that asks while nothing is
/// unsaved, one that closes the active tab, and one that leaves another tab open.
#[gpui::test]
fn the_other_clean_tabs_close_at_once(cx: &mut TestAppContext) {
    let (mut h, [a, b, c]) = three(cx);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert!(!h.key("ctrl-shift-alt-t"));
    assert_eq!(overlay(&mut h), None);
    assert_eq!(titles(&mut h), ["다"]);
    assert_eq!(active_tab(&mut h), Some(c.id.clone()));
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: a.id.clone() },
            TabEvent::Closed { id: b.id.clone() }
        ]
    );
    assert_eq!(
        h.frame().active_panels[1],
        None,
        "the tab is still the active entry"
    );
}

/// With unsaved tabs among the others the window-close confirmation's question is asked once,
/// naming the unsaved ones; nothing closes before the answer. `취소` changes nothing;
/// `저장 안 함` closes every other tab, unsaved ones too, and asks no save. Catches a close
/// that does not ask, asks about a saved tab, closes before the answer, or saves on
/// `저장 안 함`.
#[gpui::test]
fn unsaved_others_ask_once_and_discard_closes_them_all(cx: &mut TestAppContext) {
    let (mut h, [a, b, c]) = three(cx);
    h.update(|shell, _, cx| shell.set_tab_dirty(&a.id, true, cx))
        .unwrap();
    h.draw();
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert_eq!(run(&mut h, COMMAND_TAB_CLOSE_OTHERS), Ok(()));
    assert_eq!(overlay(&mut h), Some(ShellOverlay::CloseOthersConfirm));
    let (message, choices) = h.read(|shell, cx| {
        let modal = shell.confirmation().unwrap();
        let spec = modal.read(cx).spec().clone();
        (
            spec.message().to_string(),
            spec.choices()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(message, "'가'의 변경 내용을 저장할까요?");
    assert_eq!(choices, ["모두 저장", "저장 안 함", "취소"]);
    assert_eq!(titles(&mut h), ["가", "나", "다"]);
    // `취소` (also `escape`) changes nothing.
    assert!(!h.key("escape"));
    assert_eq!(overlay(&mut h), None);
    assert_eq!(titles(&mut h), ["가", "나", "다"]);
    assert_eq!(run(&mut h, COMMAND_TAB_CLOSE_OTHERS), Ok(()));
    answer(&mut h, 1);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(titles(&mut h), ["다"]);
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: a.id.clone() },
            TabEvent::Closed { id: b.id.clone() }
        ],
        "no save was asked"
    );
    assert_eq!(active_tab(&mut h), Some(c.id.clone()));
}

/// `모두 저장` closes the saved others at once and asks each unsaved one to save; a tab closes
/// when its save is reported written and it is clean, and stays open when its save failed or
/// it was edited while it was written. Catches a tab closed before its save was written, one
/// closed after a failed save or an edit, and one that never closes after its save.
#[gpui::test]
fn save_all_closes_only_the_tabs_written(cx: &mut TestAppContext) {
    let mut h = tab_shell(cx, |_| {});
    let docs: Vec<Doc> = ["가", "나", "다", "라", "마"]
        .iter()
        .enumerate()
        .map(|(i, title)| {
            open(
                &mut h,
                &format!("doc-{i}"),
                title,
                *title != "라" && *title != "마",
            )
        })
        .collect();
    // `마` is active and clean; `라` is clean; `가`, `나`, `다` are unsaved.
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert_eq!(run(&mut h, COMMAND_TAB_CLOSE_OTHERS), Ok(()));
    assert_eq!(
        h.read(|shell, cx| shell
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .message()
            .to_string()),
        "'가', '나', '다'의 변경 내용을 저장할까요?"
    );
    answer(&mut h, 0);
    assert_eq!(
        titles(&mut h),
        ["가", "나", "다", "마"],
        "the saved `라` closed"
    );
    let asked = |doc: &Doc| TabEvent::SaveRequested {
        id: doc.id.clone(),
        then_close: false,
    };
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed {
                id: docs[3].id.clone()
            },
            asked(&docs[0]),
            asked(&docs[1]),
            asked(&docs[2]),
        ]
    );
    // `가` is written: it closes.
    h.update(|shell, _, cx| shell.set_tab_dirty(&docs[0].id, false, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.report_saved(&docs[0].id, cx))
        .unwrap();
    h.draw();
    // `나` failed: it stays.
    h.update(|shell, _, cx| shell.report_save_failed(&docs[1].id, cx))
        .unwrap();
    h.draw();
    // `다` was edited while it was written: reported saved but still dirty, it stays.
    h.update(|shell, _, cx| shell.report_saved(&docs[2].id, cx))
        .unwrap();
    h.draw();
    assert_eq!(titles(&mut h), ["나", "다", "마"]);
    // Neither is asked again: a later report of them closes nothing.
    h.update(|shell, _, cx| shell.set_tab_dirty(&docs[2].id, false, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.report_saved(&docs[2].id, cx))
        .unwrap();
    h.draw();
    assert_eq!(titles(&mut h), ["나", "다", "마"]);
    assert_eq!(active_tab(&mut h), Some(docs[4].id.clone()));
}
