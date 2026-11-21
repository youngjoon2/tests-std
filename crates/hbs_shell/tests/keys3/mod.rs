//! The keys of stage 3 (contract 55, `hbs_shell.md` 55.3; the cases "키" of 55.10): package
//! S3-GS.
//!
//! The four keys run the registrant's command the way `ctrl-,` does; their cases without a
//! dialog are in `surface::contract55`. Here: the keys while a registrant's dialog is shown,
//! a command whose check turns available, the app's root-level bindings while focus is in a
//! kit input inside a dialog, and the unmodified reserved keys beside a dialog and a subview.
//
// Headless GPUI window, key and focus APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::dialog::{APP_KEY, app_key, dialog_id, dialog_view, show};
use crate::subviews::{THREE, open_subviews};
use crate::support::ShellHarness;
use crate::tabs::open;
use gpui::{App, Focusable, TestAppContext};
use hbs_shell::{
    Availability, Command, CommandContext, OneLine, PROBLEMS_SHOW, RESERVED_KEYS, RUN_RERUN,
    RUN_START, RUN_STOP, ShellOverlay,
};
use std::{cell::Cell, rc::Rc};

/// The four keys and the ids of the commands they run, in the order of `KEYMAP`.
const KEYS: [(&str, &str); 4] = [
    ("f4", RUN_START),
    ("shift-f5", RUN_STOP),
    ("ctrl-shift-f5", RUN_RERUN),
    ("ctrl-shift-m", PROBLEMS_SHOW),
];

type Runs = Rc<[Cell<usize>; 4]>;

/// A shell with the registrant's commands of the four keys, each counting its runs in `KEYS`
/// order; their checks answer `available` as it is when they are asked.
fn with_commands(cx: &mut TestAppContext, available: Rc<Cell<bool>>) -> (ShellHarness, Runs) {
    let runs: Runs = Rc::new(Default::default());
    let counted = runs.clone();
    let h = ShellHarness::new(cx, None, move |registry, _| {
        let titles = ["실행: 시작", "실행: 정지", "실행: 다시", "보기: 문제"];
        for (index, ((_, id), title)) in KEYS.into_iter().zip(titles).enumerate() {
            let counted = counted.clone();
            let available = available.clone();
            registry
                .add_command(
                    Command::new(id, title, move |_, _, _| {
                        counted[index].set(counted[index].get() + 1)
                    })
                    .available_when(move |_: &CommandContext, _: &App| {
                        if available.get() {
                            Availability::Available
                        } else {
                            Availability::Unavailable(OneLine::new("세션 없음").unwrap())
                        }
                    }),
                )
                .unwrap();
        }
    });
    (h, runs)
}

fn counts(runs: &Runs) -> [usize; 4] {
    [runs[0].get(), runs[1].get(), runs[2].get(), runs[3].get()]
}

/// Catches a key that runs its command under a dialog, or that does not reach the shell's
/// root through the dialog's focus.
#[gpui::test]
fn the_four_keys_do_nothing_under_a_dialog_though_their_commands_can_run(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, Rc::new(Cell::new(true)));
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    let shown = Some(ShellOverlay::Dialog { id: id.clone() });
    for (key, _) in KEYS {
        assert!(!h.key(key), "{key} reached the shell's root");
        assert_eq!(counts(&runs), [0; 4], "{key}");
        assert_eq!(h.read(|shell, _| shell.overlay()), shown, "{key}");
        assert!(h.is_focused(&focus), "{key}");
    }
    // Closed, each key runs its command once again.
    assert_eq!(
        h.update(|shell, window, cx| shell.close_dialog(&id, window, cx)),
        Ok(())
    );
    h.draw();
    assert!(h.is_focused(&doc.focus));
    let mut expected = [0; 4];
    for (index, (key, _)) in KEYS.into_iter().enumerate() {
        assert!(!h.key(key), "{key}");
        expected[index] += 1;
        assert_eq!(counts(&runs), expected, "{key}");
    }
}

/// Catches a key that keeps an answer of its command's check from before, so it runs nothing
/// after the check turned available, or runs while it was not.
#[gpui::test]
fn a_key_runs_its_command_once_after_its_check_turns_available(cx: &mut TestAppContext) {
    let available = Rc::new(Cell::new(false));
    let (mut h, runs) = with_commands(cx, available.clone());
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    for (key, _) in KEYS {
        assert!(!h.key(key), "{key}");
    }
    assert_eq!(counts(&runs), [0; 4]);
    available.set(true);
    let mut expected = [0; 4];
    for (index, (key, _)) in KEYS.into_iter().enumerate() {
        assert!(!h.key(key), "{key}");
        expected[index] += 1;
        assert_eq!(counts(&runs), expected, "{key}");
        assert!(h.is_focused(&doc.focus), "{key}");
    }
    available.set(false);
    for (key, _) in KEYS {
        h.key(key);
    }
    assert_eq!(counts(&runs), [1; 4]);
}

/// Catches a dialog, or the kit's input protection inside it, that swallows the app's
/// root-level bindings, and keys that make the input lose its text.
#[gpui::test]
fn the_apps_root_keys_reach_from_a_kit_input_in_a_dialog(cx: &mut TestAppContext) {
    let app = app_key(cx);
    let (mut h, runs) = with_commands(cx, Rc::new(Cell::new(true)));
    open(&mut h, "doc-1", "시험.hbt", false);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, true);
    show(&mut h, &id, &view);
    let input = h.cx.update(|_, cx| view.read(cx).input.clone().unwrap());
    let input_focus = h.cx.update(|_, cx| input.focus_handle(cx));
    h.focus(&input_focus);
    h.cx.simulate_input("정지");
    h.draw();
    for round in 1..=2 {
        h.key(APP_KEY);
        assert_eq!(app.get(), round);
        assert!(h.is_focused(&input_focus));
    }
    // The shell's own keys reach the shell's root from the input too, and do nothing.
    for (key, _) in KEYS {
        assert!(!h.key(key), "{key} reached the shell's root");
        assert!(h.is_focused(&input_focus), "{key}");
    }
    assert_eq!(counts(&runs), [0; 4]);
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Dialog { id })
    );
    assert_eq!(
        h.cx.update(|_, cx| input.read(cx).value().to_owned()),
        "정지"
    );
}

/// Catches an unmodified reserved key that runs one of the four commands beside a dialog or
/// from a subview, or that the shell takes.
#[gpui::test]
fn the_unmodified_reserved_keys_run_nothing_beside_a_dialog_or_a_subview(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, Rc::new(Cell::new(true)));
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    for key in RESERVED_KEYS {
        assert!(h.key(key), "{key} was taken");
        assert!(h.is_focused(&tab.focus[0]), "{key}");
    }
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    for key in RESERVED_KEYS {
        assert!(h.key(key), "{key} was taken");
        assert!(h.is_focused(&focus), "{key}");
    }
    assert_eq!(counts(&runs), [0; 4]);
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Dialog { id })
    );
}
