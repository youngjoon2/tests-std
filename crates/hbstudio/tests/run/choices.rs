//! Keyboard selection of a named, rendered row in the grouped Run settings list.
use crate::{scenario, support::AppHarness};
use gpui::{Entity, Focusable};
use hbs_ui::list::VirtualList;
use hbs_view_run::RunSettingsView;
use std::{cell::RefCell, rc::Rc};

pub(crate) fn open(h: &mut AppHarness) -> (Entity<RunSettingsView>, Entity<VirtualList>) {
    let new_lists = Rc::new(RefCell::new(Vec::new()));
    let created = new_lists.clone();
    let _watch = h.cx.update(|cx| {
        cx.observe_new(move |_: &mut VirtualList, _, cx| created.borrow_mut().push(cx.entity()))
    });
    scenario::press(h, "f4");
    h.main_window().draw();
    h.settle();
    let view = h.read(|a, _| a.run_settings().expect("F4 opens Run settings"));
    let list =
        h.cx.read(|cx| {
            let focus = view.focus_handle(cx);
            new_lists
                .borrow()
                .iter()
                .find(|l| l.focus_handle(cx) == focus)
                .cloned()
        })
        .expect("Run settings keyboard list");
    (view, list)
}

pub(crate) fn enter(h: &mut AppHarness, list: &Entity<VirtualList>, title: &str) {
    let selector: &'static str = Box::leak(hbs_ui::text_selector(title).into_boxed_str());
    scenario::press(h, "home");
    let count = h.cx.read(|cx| list.read(cx).count());
    for _ in 0..count {
        let mut window = h.main_window();
        window.draw();
        let selected =
            h.cx.read(|cx| {
                let list = list.read(cx);
                let selected = list.selected()?;
                list.frame()
                    .painted
                    .into_iter()
                    .find(|(i, _)| *i == selected)
                    .map(|(_, bounds)| bounds)
            })
            .expect("the selected keyboard row is on screen");
        if window
            .cx
            .debug_bounds(selector)
            .is_some_and(|label| selected.contains(&label.center()))
        {
            scenario::press(h, "enter");
            return;
        }
        scenario::press(h, "down");
    }
    panic!("Run settings has no keyboard row titled {title:?}");
}

/// Selects the file scope and an option by its painted title, keeping keyboard focus
/// in the choices list before confirming.
pub(crate) fn start_debug(h: &mut AppHarness, hold_on_failure: bool) {
    let (dialog, list) = open(h);
    let choices = h.cx.read(|cx| dialog.read(cx).frame().choices.unwrap());
    let file = choices
        .iter()
        .find(|choice| choice.scope == Some(hbs_runs::RunScope::File))
        .expect("file scope");
    enter(h, &list, &file.title);
    let label = h.read(|a, cx| {
        a.models()
            .settings()
            .read(cx)
            .snapshot()
            .language()
            .labels()
    });
    let option = if hold_on_failure {
        label(
            "Pause before cleanup on failure or error",
            "실패나 오류가 나면 정리 전에 멈춤",
        )
    } else {
        label("Debug run", "디버그 실행")
    };
    enter(h, &list, option);
    let frame = h.cx.read(|cx| dialog.read(cx).frame());
    assert!(frame.debug);
    assert_eq!(frame.pause_on_failure, hold_on_failure);
    confirm_from_choices(h);
}

/// Confirms through the footer in its displayed keyboard order: choices, Cancel, Run.
/// A disabled confirmation cannot start an engine and is skipped by Tab.
pub(crate) fn confirm_from_choices(h: &mut AppHarness) {
    let dialog = h.read(|a, _| a.run_settings().expect("Run settings is open"));
    let mut main = h.main_window();
    main.draw();
    main.update(|window, cx| {
        let dialog = dialog.read(cx);
        assert!(
            dialog.focus_handle(cx).is_focused(window),
            "the choices have keyboard focus"
        );
        assert!(
            matches!(
                dialog.frame().confirm,
                Some(hbs_view_run::ConfirmState::Run | hbs_view_run::ConfirmState::SaveAndRun)
            ),
            "the selected run can be confirmed: {:?}",
            dialog.frame().confirm
        );
    });
    scenario::press(h, "tab");
    scenario::press(h, "tab");
    scenario::press(h, "enter");
}
