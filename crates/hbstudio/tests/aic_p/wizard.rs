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
/// `수행하지 못함(마법사를 닫음)` with nothing made; on the next card the person goes through the
/// steps and presses [만들기], and the card ends performed with the project and the profile. Catches a wizard opened at another step or with
/// a field left empty or filled with another argument, a card that does not wait for the
/// wizard, a close taken for a creation, and a creation answered otherwise than the reference.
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
    let reference = super::reference("new-project.operate");
    let answers = super::tool_results(&reference);
    let (outcome, answered) = o.ended(1).await;
    assert_eq!(could_not_ko(&outcome), "마법사를 닫음");
    assert!(super::masked_eq(answers[0], &answered), "{answered}");
    assert!(!projects.join("bench_a").exists());

    // Card 2: the person goes through the wizard and presses [만들기] (no tool does): the card
    // ends performed with the project and the profile it made.
    o.send(&super::hand(
        "c-wizard-3",
        &[("FOLDER", &projects.display().to_string())],
    ));
    o.until(2, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(2, CardAnswer::Allow);
    o.until(2, |s| matches!(s, CardState::AwaitingWizard(_)))
        .await;
    let wizard = made.borrow().last().cloned().unwrap();
    for next in [
        NewProjectStep::Profile,
        NewProjectStep::Roles,
        NewProjectStep::Limits,
        NewProjectStep::Confirm,
    ] {
        // As `new-project.operate`'s person: the role psu of the supply type, then a limit
        // of it.
        if next == NewProjectStep::Limits {
            type_in(&mut o, &wizard, NewProjectField::Role, "psu");
            type_in(&mut o, &wizard, NewProjectField::Type, "supply@1");
            super::click(&mut o, "new-project-add-role");
        }
        if next == NewProjectStep::Confirm {
            type_in(&mut o, &wizard, NewProjectField::LimitRole, "psu");
            type_in(&mut o, &wizard, NewProjectField::LimitKind, "voltage");
            type_in(&mut o, &wizard, NewProjectField::Min, "9 V");
            type_in(&mut o, &wizard, NewProjectField::Max, "16 V");
            super::click(&mut o, "new-project-apply-limit");
        }
        super::click(&mut o, "new-project-next");
        let message = wizard.read_with(&o.h.cx, |w, cx| w.message(cx).to_owned());
        assert_eq!(
            wizard.read_with(&o.h.cx, |w, _| w.step()),
            next,
            "{message}"
        );
    }
    super::click(&mut o, "new-project-create");
    let (outcome, answered) = o.ended(2).await;
    assert!(
        matches!(outcome, hbs_assist::operate::Outcome::Performed { .. }),
        "{outcome:?}"
    );
    assert!(super::masked_eq(answers[1], &answered), "{answered}");
    assert!(projects.join("bench_a").is_dir());
    o.finish();
}

/// Types `text` into the wizard's `field` as the person does (a list it opened closes again).
fn type_in(
    o: &mut super::Operated,
    wizard: &Entity<NewProjectWizard>,
    field: NewProjectField,
    text: &str,
) {
    let input = o.h.cx.read(|cx| wizard.read(cx).input(field));
    let mut main = o.h.main_window();
    main.update(|window, cx| {
        input
            .update(cx, |i, cx| i.set_value(text, window, cx))
            .unwrap_or_else(|error| panic!("{field:?} took no {text:?}: {error:?}"))
    });
    main.draw();
    if let Some(combo) = main.update(|_, cx| wizard.read(cx).picker(field)) {
        main.update(|_, cx| combo.update(cx, |c, cx| c.close(cx)));
        main.draw();
    }
    drop(main);
    o.h.settle();
}
