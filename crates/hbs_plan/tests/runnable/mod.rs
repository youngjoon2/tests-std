//! `Plan::into_runnable` on the scenario plans: warnings let a plan through, an error keeps it
//! back unchanged, and the runnable fixtures are what it gives.

use hbs_plan::fixtures::{plan_limit_static, plan_nothing, plan_pass};
use hbs_schema::Severity;

use crate::support::scenarios;

#[test]
fn every_runnable_fixture_is_what_into_runnable_gives() {
    for scenario in scenarios() {
        let plan = (scenario.plan)();
        match scenario.runnable {
            Some(runnable) => {
                assert_eq!(
                    plan.clone().into_runnable(),
                    Ok(runnable()),
                    "{}",
                    scenario.id
                );
                assert_eq!(runnable().plan(), &plan, "{}", scenario.id);
            }
            None => assert_eq!(plan.clone().into_runnable(), Err(plan), "{}", scenario.id),
        }
    }
}

#[test]
fn a_warning_does_not_stop_a_plan() {
    let plan = plan_pass();
    assert!(
        plan.diagnostics()
            .iter()
            .all(|diagnostic| diagnostic.severity == Severity::Warning)
    );
    assert!(!plan.diagnostics().is_empty());
    assert!(plan.into_runnable().is_ok());
}

#[test]
fn an_error_keeps_the_plan_back_with_its_diagnostics() {
    let plan = plan_limit_static();
    assert!(
        plan.diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    );
    let Err(back) = plan.clone().into_runnable() else {
        panic!("limit_static became runnable");
    };
    // Nothing is dropped from the refused plan: the diagnostics stay for the refusal line.
    assert_eq!(back.diagnostics(), plan.diagnostics());
    assert_eq!(back.tests(), plan.tests());
}

#[test]
fn a_file_without_tests_is_a_runnable_plan_without_tests() {
    let plan = plan_nothing();
    assert!(plan.tests().is_empty());
    assert_eq!(plan.roles().len(), 1);
    let runnable = plan.into_runnable();
    assert!(runnable.is_ok_and(|runnable| runnable.plan().tests().is_empty()));
}
