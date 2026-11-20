//! A registrant's question on the overlay layer (contract 48; S2-CG plan 6.3 item 7; package
//! S2-G4): the answer reported with the registrant's id, and the one-overlay rule. The cases
//! are the list of `hbs_shell.md` 48.15.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::finder::{Seen, question, show, spec};
use crate::support::{ShellHarness, ShellSlot, shell_command};
use crate::tabs::open;
use gpui::{Focusable, Modifiers, TestAppContext, point, px};
use hbs_shell::{
    FILE_FINDER, PromptEvent, SETTINGS_OPEN, Shell, ShellError, ShellOverlay, TabEvent, WindowEvent,
};
use std::{cell::Cell, rc::Rc};

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

fn asking(id: &str) -> Option<ShellOverlay> {
    Some(ShellOverlay::Prompt {
        id: id.to_owned().into(),
    })
}

fn answered(id: &str, choice: usize) -> PromptEvent {
    PromptEvent::Answered {
        id: id.to_owned().into(),
        choice,
    }
}

/// Opens the question `question(initial, cancel)` as `disk-changed` and draws.
fn ask(h: &mut ShellHarness, initial: usize, cancel: usize) {
    assert_eq!(
        h.update(|shell, window, cx| {
            shell.open_prompt("disk-changed", question(initial, cancel), window, cx)
        }),
        Ok(())
    );
    h.draw();
}

#[gpui::test]
fn each_answer_comes_with_the_id_after_the_question_closed_and_focus_went_back(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let seen = Seen::<PromptEvent>::new(&mut h, &a.focus);
    // Shown with focus on its initial answer; the box is the spec given.
    ask(&mut h, 1, 2);
    assert_eq!(overlay(&mut h), asking("disk-changed"));
    let (spec, focused, focus) = h.read(|shell, cx| {
        let modal = shell.confirmation().unwrap();
        let focus = modal.focus_handle(cx);
        let modal = modal.read(cx);
        (modal.spec().clone(), modal.frame().focused, focus)
    });
    assert_eq!(spec, question(1, 2));
    assert_eq!(focused, Some(1));
    assert!(h.is_focused(&focus));
    assert!(h.frame().overlay.is_some());
    assert_eq!(seen.take(), []);
    // `enter` chooses the focused answer.
    assert!(!h.key("enter"));
    assert_eq!(seen.take(), [(answered("disk-changed", 1), None, true)]);
    assert!(h.is_focused(&a.focus));
    assert_eq!(h.frame().overlay, None);
    // `left` moves to the first answer; `space` chooses it.
    ask(&mut h, 1, 2);
    assert!(!h.key("left"));
    assert!(!h.key("space"));
    assert_eq!(seen.take(), [(answered("disk-changed", 0), None, true)]);
    // A press chooses the answer pressed.
    ask(&mut h, 0, 2);
    let third = h.read(|shell, cx| shell.confirmation().unwrap().read(cx).frame().choices[2]);
    h.cx.simulate_click(third.center(), Modifiers::none());
    h.draw();
    assert_eq!(seen.take(), [(answered("disk-changed", 2), None, true)]);
    assert_eq!(overlay(&mut h), None);
}

#[gpui::test]
fn escape_chooses_the_cancel_answer_of_the_spec_and_a_press_outside_chooses_nothing(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, PromptEvent>(&shell);
    let tabs = h.record::<Shell, TabEvent>(&shell);
    // The cancel answer is not the last one here.
    ask(&mut h, 2, 1);
    h.cx.simulate_click(point(px(10.), px(790.)), Modifiers::none());
    h.draw();
    assert_eq!(overlay(&mut h), asking("disk-changed"));
    assert_eq!(events.take(), []);
    assert_eq!(tabs.take(), []);
    assert!(!h.key("escape"));
    assert_eq!(events.take(), [answered("disk-changed", 1)]);
    assert!(h.is_focused(&a.focus));
}

#[gpui::test]
fn a_question_while_another_overlay_is_shown_is_overlay_open(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let events = h.record::<Shell, PromptEvent>(&shell);
    let refused = |h: &mut ShellHarness| {
        assert_eq!(
            h.update(|shell, window, cx| shell.open_prompt("second", question(0, 2), window, cx)),
            Err(ShellError::OverlayOpen)
        );
        h.draw();
    };
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    refused(&mut h);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert!(!h.key("escape"));
    show(&mut h, spec("test.finder", Vec::new()));
    refused(&mut h);
    assert!(!h.key("escape"));
    // One question at a time: the first stays and its answer still comes.
    ask(&mut h, 0, 2);
    refused(&mut h);
    assert_eq!(overlay(&mut h), asking("disk-changed"));
    // And the other layers refuse while it is shown.
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(
            spec("test.finder", Vec::new()),
            window,
            cx
        )),
        Err(ShellError::OverlayOpen)
    );
    h.draw();
    assert!(!h.key("enter"));
    assert_eq!(events.take(), [answered("disk-changed", 0)]);
}

#[gpui::test]
fn while_a_question_is_shown_the_palette_keys_ctrl_p_and_the_tab_keys_do_nothing(
    cx: &mut TestAppContext,
) {
    let slot = ShellSlot::default();
    let runs = Rc::new(Cell::new(0));
    let (s, r, q) = (slot.clone(), runs.clone(), runs.clone());
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_command(shell_command(
                FILE_FINDER,
                "파일: 파일 찾기",
                &s,
                move |_, _, _| r.set(r.get() + 1),
            ))
            .unwrap();
        registry
            .add_command(shell_command(
                SETTINGS_OPEN,
                "설정: 설정 열기",
                &s,
                move |_, _, _| q.set(q.get() + 1),
            ))
            .unwrap();
    });
    slot.fill(&h);
    open(&mut h, "doc-a", "가.hbt", false);
    open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let tabs = h.record::<Shell, TabEvent>(&shell);
    ask(&mut h, 0, 2);
    let focus = h.read(|shell, cx| shell.confirmation().unwrap().focus_handle(cx));
    for key in [
        "ctrl-shift-p",
        "f1",
        "ctrl-p",
        "ctrl-,",
        "ctrl-s",
        "ctrl-w",
        "ctrl-pagedown",
        "ctrl-pageup",
        "ctrl-alt-right",
        "ctrl-alt-m",
    ] {
        h.key(key);
        assert_eq!(overlay(&mut h), asking("disk-changed"), "{key}");
        assert!(h.is_focused(&focus), "{key}");
    }
    assert_eq!(runs.get(), 0);
    assert_eq!(tabs.take(), []);
}

#[gpui::test]
fn a_window_closed_while_a_question_is_shown_gives_no_answer(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    open(&mut h, "doc-a", "가.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, PromptEvent>(&shell);
    let windows = h.record::<Shell, WindowEvent>(&shell);
    ask(&mut h, 0, 2);
    // No tab is dirty, so the close is confirmed while the question is shown, and the
    // question stays.
    assert!(!h.cx.simulate_close());
    h.draw();
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    assert_eq!(overlay(&mut h), asking("disk-changed"));
    // The registrant closes the window: no answer ever comes.
    h.cx.update(|window, _| window.remove_window());
    h.cx.run_until_parked();
    assert_eq!(events.take(), []);
}
