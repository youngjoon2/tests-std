//! The command palette: opening and closing keys, filtering, running after the palette closed, availability (S1-CG plan 1.3; package S1-G2).
//!
//! Contract 46 skeleton: one test per function that answers with the stage stub. Package
//! S1-G2 replaces them with the tests of its acceptance.

use crate::support::{ShellHarness, ShellSlot, shell_command};
use gpui::TestAppContext;
use hbs_shell::{Availability, COMMAND_TAB_SAVE, Command, ShellError};
use std::{cell::Cell, rc::Rc};

/// A shell with one registered command whose run and check count their calls, and one
/// command that calls a method of the shell.
fn shell(cx: &mut TestAppContext) -> (ShellHarness, Rc<Cell<usize>>, Rc<Cell<usize>>) {
    let (runs, checks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (run, check) = (runs.clone(), checks.clone());
    let slot = ShellSlot::default();
    let shell_run = (slot.clone(), runs.clone());
    let h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_command(shell_command(
                "test.palette",
                "시험: 팔레트 열기",
                &shell_run.0,
                move |shell, window, cx| {
                    shell_run.1.set(shell_run.1.get() + 1);
                    assert_eq!(
                        shell.toggle_palette(window, cx),
                        Err(ShellError::NotInThisStage)
                    );
                },
            ))
            .unwrap();
        registry
            .add_command(
                Command::new("doc.reload", "문서: 다시 읽기", move |_, _, _| {
                    run.set(run.get() + 1)
                })
                .available_when(move |_, _| {
                    check.set(check.get() + 1);
                    Availability::Available
                }),
            )
            .unwrap();
    });
    slot.fill(&h);
    (h, runs, checks)
}

#[gpui::test]
fn toggle_palette_answers_with_the_stage_stub_and_shows_nothing(cx: &mut TestAppContext) {
    let (mut h, runs, checks) = shell(cx);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Err(ShellError::NotInThisStage)
    );
    h.draw();
    h.read(|shell, _| {
        assert_eq!(shell.overlay(), None);
        assert!(shell.palette().is_none());
    });
    assert_eq!(h.frame().overlay, None);
    assert_eq!((runs.get(), checks.get()), (0, 0));
    assert_eq!(ShellError::NotInThisStage.to_string(), "이 단계에 없음");
}

#[gpui::test]
fn run_command_answers_with_the_stage_stub_and_runs_nothing(cx: &mut TestAppContext) {
    let (mut h, runs, checks) = shell(cx);
    for id in [
        "doc.reload",
        "test.palette",
        COMMAND_TAB_SAVE,
        "doc.unknown",
    ] {
        assert_eq!(
            h.update(|shell, window, cx| shell.run_command(id, window, cx)),
            Err(ShellError::NotInThisStage),
            "{id}"
        );
    }
    h.draw();
    assert_eq!((runs.get(), checks.get()), (0, 0));
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
}
