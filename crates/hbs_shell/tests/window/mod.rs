//! Closing the window (contract 48; S2-CG plan 6.3 item 6; package S2-G4): each answer of
//! the confirmation, `모두 저장` confirmed only after `report_saved` for every tab, a failed
//! save or an edit that cancels, a tab that becomes clean without a report, and a second
//! close request after a cancelled one. The cases are the list of `hbs_shell.md` 48.15.
//!
//! The window's close button and the system's close come through the should-close callback,
//! which the test platform asks with `simulate_close`; `request_close_window` is the same
//! flow. The registrant's part (saving, reporting, closing the window) is played by the test.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::finder::{Seen, question, show, spec};
use crate::support::ShellHarness;
use crate::tabs::{Doc, open, tab_id};
use gpui::TestAppContext;
use hbs_shell::{
    CloseCancel, Shell, ShellError, ShellOverlay, TabError, TabEvent, TabId, WindowEvent,
    fixtures::expected_close_window,
};

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

fn request(h: &mut ShellHarness) -> Result<(), ShellError> {
    let answer = h.update(|shell, window, cx| shell.request_close_window(window, cx));
    h.draw();
    answer
}

/// The window's close button or the system's close, through the shell's callback. The
/// callback always answers "not now": the window stays.
fn close_button(h: &mut ShellHarness) {
    assert!(!h.cx.simulate_close());
    h.draw();
}

/// Chooses the answer `index` of the shown confirmation with the keys: it opens on `취소`
/// (2), and `left` moves to the answer before.
fn answer(h: &mut ShellHarness, index: usize) {
    for _ in index..2 {
        assert!(!h.key("left"));
    }
    assert!(!h.key("enter"));
}

fn saved(h: &mut ShellHarness, id: &TabId) -> Result<(), TabError> {
    let answer = h.update(|shell, _, cx| shell.report_saved(id, cx));
    h.draw();
    answer
}

fn failed(h: &mut ShellHarness, id: &TabId) -> Result<(), TabError> {
    let answer = h.update(|shell, _, cx| shell.report_save_failed(id, cx));
    h.draw();
    answer
}

fn set_dirty(h: &mut ShellHarness, id: &TabId, dirty: bool) {
    h.update(|shell, _, cx| shell.set_tab_dirty(id, dirty, cx))
        .unwrap();
    h.draw();
}

fn save_requested(id: &TabId) -> TabEvent {
    TabEvent::SaveRequested {
        id: id.clone(),
        then_close: false,
    }
}

fn cancelled(reason: CloseCancel) -> WindowEvent {
    WindowEvent::CloseCancelled { reason }
}

/// The confirmation's content compared with the hand-written parts, and its focus.
fn assert_confirmation(h: &mut ShellHarness, message: &str) {
    let expected = expected_close_window();
    let (spec, focused) = h.read(|shell, cx| {
        let modal = shell.confirmation().unwrap();
        let modal = modal.read(cx);
        (modal.spec().clone(), modal.frame().focused)
    });
    assert_eq!(overlay(h), Some(ShellOverlay::CloseWindowConfirm));
    // The harness draws in Korean: the Korean halves are shown.
    assert_eq!(spec.title(), expected.title[1]);
    assert_eq!(spec.message(), message);
    assert_eq!(spec.detail(), None);
    assert_eq!(
        spec.choices()
            .iter()
            .map(|choice| choice.as_ref())
            .collect::<Vec<&str>>(),
        expected.choices.map(|[_, korean]| korean)
    );
    assert_eq!(
        (spec.initial(), spec.cancel()),
        (expected.initial, expected.cancel)
    );
    // Shown with focus on `취소`.
    assert_eq!(focused, Some(expected.initial));
}

/// A shell with the tabs `가.hbt` (dirty), `나.hbt` (clean) and `다.hbt` (dirty), in this
/// strip order, `다.hbt` active, and recorders of the window and tab events.
fn three_tabs(
    cx: &mut TestAppContext,
) -> (
    ShellHarness,
    [Doc; 3],
    crate::support::Recorder<WindowEvent>,
    crate::support::Recorder<TabEvent>,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let c = open(&mut h, "doc-c", "다.hbt", true);
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    let tabs = h.record::<Shell, TabEvent>(&shell);
    (h, [a, b, c], windows, tabs)
}

/// Asks to close the window of `three_tabs` and answers `모두 저장`: the pending close holds
/// `가.hbt` and `다.hbt`.
fn save_all(
    h: &mut ShellHarness,
    windows: &crate::support::Recorder<WindowEvent>,
    tabs: &crate::support::Recorder<TabEvent>,
    asked: &[&TabId],
) {
    assert_eq!(request(h), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    answer(h, 0);
    assert_eq!(
        tabs.take(),
        asked
            .iter()
            .map(|id| save_requested(id))
            .collect::<Vec<_>>()
    );
    assert_eq!(windows.take(), []);
    assert_eq!(overlay(h), None);
}

// --- requests -----------------------------------------------------------------------------

#[gpui::test]
fn with_no_dirty_tab_the_close_button_and_the_request_confirm_at_once(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    // No tab at all.
    close_button(&mut h);
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    // Clean tabs.
    let a = open(&mut h, "doc-a", "가.hbt", false);
    close_button(&mut h);
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    let seen = Seen::<WindowEvent>::new(&mut h, &a.focus);
    assert_eq!(request(&mut h), Ok(()));
    assert_eq!(
        seen.take(),
        [
            (WindowEvent::CloseRequested, None, true),
            (WindowEvent::CloseConfirmed, None, true)
        ]
    );
    // Nothing else happens: closing the window is the registrant's.
    assert_eq!(overlay(&mut h), None);
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 1);
}

#[gpui::test]
fn with_dirty_tabs_the_close_asks_once_with_their_titles_in_strip_order(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    let tabs = h.record::<Shell, TabEvent>(&shell);
    for (index, (titles, message)) in expected_close_window().messages.into_iter().enumerate() {
        // The titles are dirty tabs, with a clean tab before and after each, which the
        // message does not name.
        let mut docs = vec![open(
            &mut h,
            &format!("clean-{index}-start"),
            "깨끗함",
            false,
        )];
        for (n, title) in titles.iter().enumerate() {
            docs.push(open(&mut h, &format!("dirty-{index}-{n}"), title, true));
            docs.push(open(&mut h, &format!("clean-{index}-{n}"), "깨끗함", false));
        }
        tabs.take();
        if index == 0 {
            close_button(&mut h);
        } else {
            assert_eq!(request(&mut h), Ok(()));
        }
        assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
        assert_confirmation(&mut h, message);
        // One question for all the tabs: no tab is asked about, none is activated.
        assert_eq!(tabs.take(), []);
        assert!(!h.key("escape"));
        assert_eq!(
            windows.take(),
            [cancelled(CloseCancel::Answered)],
            "{titles:?}"
        );
        for doc in docs {
            h.update(|shell, window, cx| shell.discard_tab(&doc.id, window, cx))
                .unwrap();
        }
        h.draw();
        tabs.take();
    }
}

#[gpui::test]
fn cancel_and_escape_end_the_close_and_focus_goes_back(cx: &mut TestAppContext) {
    let (mut h, [_, _, c], windows, tabs) = three_tabs(cx);
    let seen = Seen::<WindowEvent>::new(&mut h, &c.focus);
    for keys in ["enter", "escape"] {
        assert_eq!(request(&mut h), Ok(()));
        assert_confirmation(&mut h, "'가.hbt', '다.hbt'의 변경 내용을 저장할까요?");
        let modal = h.read(|shell, _| shell.confirmation().unwrap());
        let focus =
            h.cx.update(|_, cx| gpui::Focusable::focus_handle(&modal, cx));
        assert!(h.is_focused(&focus));
        assert!(!h.key(keys));
        assert_eq!(
            seen.take(),
            [
                (
                    WindowEvent::CloseRequested,
                    Some(ShellOverlay::CloseWindowConfirm),
                    false
                ),
                (cancelled(CloseCancel::Answered), None, true)
            ],
            "{keys}"
        );
        assert_eq!(overlay(&mut h), None);
        assert!(h.is_focused(&c.focus));
    }
    windows.take();
    assert_eq!(tabs.take(), []);
    let dirty = h
        .read(|shell, _| shell.tabs())
        .iter()
        .filter(|t| t.dirty)
        .count();
    assert_eq!(dirty, 2);
}

#[gpui::test]
fn discard_confirms_the_close_and_keeps_every_tab_open(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    let seen = Seen::<WindowEvent>::new(&mut h, &c.focus);
    assert_eq!(request(&mut h), Ok(()));
    seen.take();
    answer(&mut h, 1);
    assert_eq!(seen.take(), [(WindowEvent::CloseConfirmed, None, true)]);
    windows.take();
    // The shell closes no tab: they go with the window, and closing the documents is the
    // registrant's.
    assert_eq!(tabs.take(), []);
    let open_tabs = h.read(|shell, _| shell.tabs());
    assert_eq!(open_tabs.len(), 3);
    assert!(open_tabs[0].dirty && open_tabs[2].dirty);
    assert_eq!(open_tabs[0].id, a.id);
}

// --- `모두 저장` and the pending close ------------------------------------------------------

#[gpui::test]
fn save_all_asks_each_dirty_tab_in_strip_order_and_confirms_only_after_every_report(
    cx: &mut TestAppContext,
) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    let seen = Seen::<TabEvent>::new(&mut h, &c.focus);
    assert_eq!(request(&mut h), Ok(()));
    windows.take();
    answer(&mut h, 0);
    // The confirmation closed and focus went back before the requests came.
    assert_eq!(
        seen.take(),
        [
            (save_requested(&a.id), None, true),
            (save_requested(&c.id), None, true)
        ]
    );
    tabs.take();
    assert_eq!(windows.take(), []);
    // The first save is written: the registrant clears the dirty mark, then reports.
    set_dirty(&mut h, &a.id, false);
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    assert_eq!(windows.take(), []);
    // The pending close is not a layer: the keys and the palette work.
    assert!(!h.key("ctrl-pageup"));
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(tab_id("doc-b")));
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert!(!h.key("escape"));
    // A second request while it waits: no second confirmation, through both paths.
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    close_button(&mut h);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(windows.take(), []);
    // The last save is written: the close is confirmed.
    set_dirty(&mut h, &c.id, false);
    assert_eq!(windows.take(), []);
    assert_eq!(saved(&mut h, &c.id), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
    tabs.take();
}

#[gpui::test]
fn a_failed_save_ends_the_close_and_a_later_close_asks_again(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    set_dirty(&mut h, &a.id, false);
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    assert_eq!(failed(&mut h, &c.id), Ok(()));
    assert_eq!(
        windows.take(),
        [cancelled(CloseCancel::SaveFailed { tab: c.id.clone() })]
    );
    // The close ended: a later report changes nothing.
    set_dirty(&mut h, &c.id, false);
    assert_eq!(saved(&mut h, &c.id), Ok(()));
    assert_eq!(windows.take(), []);
    // The window can be asked to close again, and it asks again.
    set_dirty(&mut h, &c.id, true);
    assert_eq!(request(&mut h), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    assert_confirmation(&mut h, "'다.hbt'의 변경 내용을 저장할까요?");
    assert_eq!(tabs.take(), []);
}

#[gpui::test]
fn a_report_for_a_tab_still_dirty_ends_the_close_as_edited(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    // `가.hbt` was edited while it was written: the registrant reports the write and the tab
    // stays dirty.
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    assert_eq!(
        windows.take(),
        [cancelled(CloseCancel::Edited { tab: a.id.clone() })]
    );
    set_dirty(&mut h, &c.id, false);
    assert_eq!(saved(&mut h, &c.id), Ok(()));
    assert_eq!(windows.take(), []);
}

#[gpui::test]
fn a_tab_that_becomes_dirty_ends_the_close_as_edited(cx: &mut TestAppContext) {
    let (mut h, [a, b, c], windows, tabs) = three_tabs(cx);
    // A clean tab outside the close becomes dirty.
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    set_dirty(&mut h, &b.id, true);
    assert_eq!(
        windows.take(),
        [cancelled(CloseCancel::Edited { tab: b.id.clone() })]
    );
    set_dirty(&mut h, &b.id, false);
    // A tab of the close that was written becomes dirty again.
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    set_dirty(&mut h, &a.id, false);
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    set_dirty(&mut h, &a.id, true);
    assert_eq!(
        windows.take(),
        [cancelled(CloseCancel::Edited { tab: a.id.clone() })]
    );
    // A tab opened dirty.
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    let d = open(&mut h, "doc-d", "라.hbt", true);
    assert_eq!(
        windows.take(),
        [cancelled(CloseCancel::Edited { tab: d.id.clone() })]
    );
    tabs.take();
}

#[gpui::test]
fn a_tab_that_becomes_clean_without_a_report_confirms_nothing(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    // Reloaded or undone back to the saved text: no tab of the close was written.
    set_dirty(&mut h, &a.id, false);
    set_dirty(&mut h, &c.id, false);
    assert_eq!(windows.take(), []);
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    // One of them is reported written: still not every one.
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    assert_eq!(windows.take(), []);
    assert_eq!(saved(&mut h, &c.id), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
}

#[gpui::test]
fn a_tab_of_the_close_that_closes_leaves_it(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    // `가.hbt` is discarded unwritten: the close waits for `다.hbt` only.
    h.update(|shell, window, cx| shell.discard_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(windows.take(), []);
    assert_eq!(
        saved(&mut h, &a.id),
        Err(TabError::UnknownTab(a.id.clone()))
    );
    assert_eq!(
        failed(&mut h, &a.id),
        Err(TabError::UnknownTab(a.id.clone()))
    );
    set_dirty(&mut h, &c.id, false);
    assert_eq!(saved(&mut h, &c.id), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
    tabs.take();
}

#[gpui::test]
fn a_dirty_mark_set_again_changes_nothing_and_a_close_left_empty_is_confirmed(
    cx: &mut TestAppContext,
) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    // Both are dirty already: marking them dirty again is no change and ends nothing.
    set_dirty(&mut h, &a.id, true);
    set_dirty(&mut h, &c.id, true);
    assert_eq!(windows.take(), []);
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    // The registrant discards both unwritten: no tab is left to wait for.
    h.update(|shell, window, cx| shell.discard_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(windows.take(), []);
    h.update(|shell, window, cx| shell.discard_tab(&c.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
    tabs.take();
}

#[gpui::test]
fn the_last_unwritten_tab_of_the_close_that_closes_confirms_it(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    save_all(&mut h, &windows, &tabs, &[&a.id, &c.id]);
    set_dirty(&mut h, &a.id, false);
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    // `다.hbt` closes through its own confirmation's `저장 안 함`: every tab left was written.
    h.update(|shell, window, cx| shell.request_close_tab(&c.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: c.id.clone() })
    );
    answer(&mut h, 1);
    assert_eq!(
        tabs.take(),
        [
            TabEvent::Closed { id: c.id.clone() },
            TabEvent::Activated {
                id: tab_id("doc-b")
            }
        ]
    );
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
}

#[gpui::test]
fn with_no_dirty_tab_left_at_the_answer_save_all_confirms_at_once(cx: &mut TestAppContext) {
    let (mut h, [a, _, c], windows, tabs) = three_tabs(cx);
    assert_eq!(request(&mut h), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    // Both saves the registrant had running end while the confirmation is shown.
    set_dirty(&mut h, &a.id, false);
    set_dirty(&mut h, &c.id, false);
    answer(&mut h, 0);
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
    assert_eq!(tabs.take(), []);
    // Nothing is pending: a request is confirmed at once.
    assert_eq!(request(&mut h), Ok(()));
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
}

// --- requests and other layers --------------------------------------------------------

#[gpui::test]
fn a_second_request_while_the_confirmation_is_shown_is_overlay_open(cx: &mut TestAppContext) {
    let (mut h, _, windows, _tabs) = three_tabs(cx);
    assert_eq!(request(&mut h), Ok(()));
    windows.take();
    let modal = h.read(|shell, _| shell.confirmation().unwrap());
    assert_eq!(request(&mut h), Err(ShellError::OverlayOpen));
    close_button(&mut h);
    assert_eq!(windows.take(), []);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::CloseWindowConfirm));
    assert_eq!(h.read(|shell, _| shell.confirmation()), Some(modal));
}

#[gpui::test]
fn a_request_after_the_dirty_tabs_were_saved_confirms_and_closes_the_shown_confirmation(
    cx: &mut TestAppContext,
) {
    let (mut h, [a, _, c], windows, _tabs) = three_tabs(cx);
    assert_eq!(request(&mut h), Ok(()));
    windows.take();
    set_dirty(&mut h, &a.id, false);
    set_dirty(&mut h, &c.id, false);
    // The system asks again: nothing is left to save, so the close is confirmed, and the
    // shown confirmation closes without an answer.
    close_button(&mut h);
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    assert_eq!(overlay(&mut h), None);
    assert!(h.is_focused(&c.focus));
}

#[gpui::test]
fn dirty_tabs_with_another_overlay_refuse_the_request_and_clean_ones_confirm_it(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    // The palette, a finder, a question: each refuses, through both paths, without events.
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    assert_eq!(request(&mut h), Err(ShellError::OverlayOpen));
    close_button(&mut h);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert!(!h.key("escape"));
    show(&mut h, spec("test.finder", Vec::new()));
    assert_eq!(request(&mut h), Err(ShellError::OverlayOpen));
    assert!(!h.key("escape"));
    h.update(|shell, window, cx| shell.open_prompt("question", question(0, 2), window, cx))
        .unwrap();
    h.draw();
    assert_eq!(request(&mut h), Err(ShellError::OverlayOpen));
    close_button(&mut h);
    assert_eq!(windows.take(), []);
    assert!(!h.key("escape"));
    // The unsaved-changes confirmation of a tab.
    h.update(|shell, window, cx| shell.request_close_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(request(&mut h), Err(ShellError::OverlayOpen));
    assert_eq!(windows.take(), []);
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: a.id.clone() })
    );
    // With no dirty tab the close is confirmed while the layer is shown, and it stays.
    set_dirty(&mut h, &a.id, false);
    close_button(&mut h);
    assert_eq!(
        windows.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: a.id.clone() })
    );
}

#[gpui::test]
fn reports_outside_the_close_change_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let windows = h.record::<Shell, WindowEvent>(&shell);
    let tabs = h.record::<Shell, TabEvent>(&shell);
    save_all(&mut h, &windows, &tabs, &[&a.id]);
    // `나.hbt` is not in the close (it was clean at the answer): its reports change nothing.
    assert_eq!(saved(&mut h, &b.id), Ok(()));
    assert_eq!(failed(&mut h, &b.id), Ok(()));
    assert_eq!(windows.take(), []);
    let unknown = tab_id("doc-unknown");
    assert_eq!(
        saved(&mut h, &unknown),
        Err(TabError::UnknownTab(unknown.clone()))
    );
    assert_eq!(failed(&mut h, &unknown), Err(TabError::UnknownTab(unknown)));
    assert_eq!(windows.take(), []);
    // The close still waits for `가.hbt`.
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    set_dirty(&mut h, &a.id, false);
    assert_eq!(saved(&mut h, &a.id), Ok(()));
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
    assert_eq!(tabs.take(), []);
}

#[gpui::test]
fn a_connected_close_waits_for_the_exact_safe_session_and_then_for_documents(
    cx: &mut TestAppContext,
) {
    let (mut h, _, windows, _) = three_tabs(cx);
    let shell = h.shell.clone();
    let requests = h.record::<Shell, hbs_shell::BenchCloseRequest>(&shell);
    h.update(|shell, window, cx| shell.set_connected_bench(Some(21), window, cx));
    request(&mut h).unwrap();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::BenchCloseConfirm));
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    h.key("enter");
    assert_eq!(windows.take(), [cancelled(CloseCancel::Answered)]);
    assert!(requests.take().is_empty());

    request(&mut h).unwrap();
    h.key("left");
    h.key("enter");
    let first = requests.take().pop().unwrap();
    assert_eq!(first.session(), 21);
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    assert_eq!(request(&mut h), Err(ShellError::ClosePending));
    h.update(|shell, window, cx| shell.set_connected_bench(Some(22), window, cx));
    assert_eq!(windows.take(), [cancelled(CloseCancel::SessionChanged)]);
    assert!(
        !h.update(|shell, window, cx| shell.finish_bench_close(&first, Ok(()), window, cx))
            .unwrap()
    );

    request(&mut h).unwrap();
    h.key("left");
    h.key("enter");
    let second = requests.take().pop().unwrap();
    let reason = hbs_shell::OneLine::new("채널 확인 없음").unwrap();
    assert!(
        h.update(|shell, window, cx| shell.finish_bench_close(
            &second,
            Err(reason.clone()),
            window,
            cx
        ))
        .unwrap()
    );
    assert_eq!(
        windows.take(),
        [
            WindowEvent::CloseRequested,
            cancelled(CloseCancel::SafetyUnconfirmed { reason })
        ]
    );

    request(&mut h).unwrap();
    h.key("left");
    h.key("enter");
    let last = requests.take().pop().unwrap();
    assert_eq!(last.session(), 22);
    assert!(
        !h.update(|shell, window, cx| shell.finish_bench_close(&second, Ok(()), window, cx))
            .unwrap()
    );
    assert!(
        h.update(|shell, window, cx| shell.finish_bench_close(&last, Ok(()), window, cx))
            .unwrap()
    );
    h.draw();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::CloseWindowConfirm));
    assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
    answer(&mut h, 1);
    assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
}

#[gpui::test]
fn accepting_unconfirmed_channel_states_requires_a_second_answer_before_document_close(
    cx: &mut TestAppContext,
) {
    let (mut h, _, windows, _) = three_tabs(cx);
    let shell = h.shell.clone();
    let requests = h.record::<Shell, hbs_shell::BenchCloseRequest>(&shell);
    h.update(|s, w, cx| s.set_connected_bench(Some(23), w, cx));
    let evidence =
        "열린 엔진 세션 없음\nEXAMPLE.a · 안전 지령됨(확인 불가)\nEXAMPLE.b · 알 수 없음";
    for accept in [false, true] {
        request(&mut h).unwrap();
        h.key("left");
        h.key("enter");
        let q = requests.take().pop().unwrap();
        assert_eq!(
            h.update(|s, w, cx| s.review_bench_close(&q, [" ".into(), " ".into()], w, cx)),
            Err(ShellError::EmptyBenchReview)
        );
        assert!(
            h.update(|s, w, cx| s.review_bench_close(
                &q,
                ["Last bench observation".into(), evidence.into()],
                w,
                cx
            ))
            .unwrap()
        );
        h.draw();
        let (spec, focused) = h.read(|s, cx| {
            let modal = s.confirmation().unwrap();
            (
                modal.read(cx).spec().clone(),
                modal.read(cx).frame().focused,
            )
        });
        assert_eq!(spec.detail(), Some(evidence));
        assert_eq!(spec.choices()[spec.initial()].as_ref(), "취소");
        assert_eq!(focused, Some(spec.cancel()));
        assert_eq!(request(&mut h), Err(ShellError::ClosePending));
        if accept {
            h.key("left");
        }
        h.key("enter");
        assert!(requests.take().is_empty());
        if accept {
            assert_eq!(overlay(&mut h), Some(ShellOverlay::CloseWindowConfirm));
            assert_eq!(windows.take(), [WindowEvent::CloseRequested]);
            answer(&mut h, 1);
            assert_eq!(windows.take(), [WindowEvent::CloseConfirmed]);
        } else {
            assert_eq!(overlay(&mut h), None);
            assert_eq!(
                windows.take(),
                [
                    WindowEvent::CloseRequested,
                    cancelled(CloseCancel::Answered)
                ]
            );
        }
    }
}
