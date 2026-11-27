//! `new-project.operate` (ACC-7.16): `new_project` opens the person's wizard at its first step
//! with its three fields filled in; the card waits for the wizard and its close does not
//! perform.
use super::{could_not_ko, operated};
use gpui::{Context, Entity, TestAppContext};
use hbs_assist::operate::{CardAnswer, CardState};
use hbs_view_dut::{NewProjectField, NewProjectStep, NewProjectWizard};
use std::cell::RefCell;
use std::rc::Rc;

/// The wizard opens at step 1 with the folder, the project name and the DUT profile name of
/// the operation, the card waits for it (`마법사 기다림`), and the person's close ends the card
/// `수행하지 못함(마법사를 닫음)` with nothing made. Catches a wizard opened at another step or with
/// a field left empty or filled with another argument, a card that does not wait for the
/// wizard, and a close taken for a creation.
#[gpui::test]
async fn the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "aic_p::wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-wizard", b"language = 'ko'\n", None).await;
    let projects = o.scratch.root().join("projects");
    std::fs::create_dir_all(&projects).unwrap();
    let made: Rc<RefCell<Vec<Entity<NewProjectWizard>>>> = Rc::default();
    let sink = made.clone();
    let _watch = o.h.cx.update(|cx| {
        cx.observe_new(
            move |_: &mut NewProjectWizard, _, cx: &mut Context<NewProjectWizard>| {
                sink.borrow_mut().push(cx.entity());
            },
        )
    });
    o.send(&super::hand(
        "c-wizard",
        &[("FOLDER", &projects.display().to_string())],
    ));
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(1, CardAnswer::Allow);
    o.until(1, |s| matches!(s, CardState::AwaitingWizard(_)))
        .await;
    let wizard = made.borrow().last().cloned().unwrap();
    let value =
        |field| wizard.read_with(&o.h.cx, |w, cx| w.input(field).read(cx).value().to_string());
    assert_eq!(
        wizard.read_with(&o.h.cx, |w, _| w.step()),
        NewProjectStep::Place
    );
    assert_eq!(
        value(NewProjectField::Folder),
        projects.display().to_string()
    );
    assert_eq!(value(NewProjectField::Project), "bench_a");
    assert_eq!(value(NewProjectField::Dut), "board_a");
    wizard.update(&mut o.h.cx, |_, cx| {
        cx.emit(hbs_view_dut::NewProjectEvent::Cancel)
    });
    o.h.settle();
    let (outcome, _) = o.ended(1).await;
    assert_eq!(could_not_ko(&outcome), "마법사를 닫음");
    assert!(!projects.join("bench_a").exists());
    o.finish();
}
