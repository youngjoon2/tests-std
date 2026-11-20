//! `build` of the skeleton answers with the stage stub and makes nothing up. The
//! implementation package replaces this test when it writes the planner.

use hbs_catalog::fixtures::registry_std;
use hbs_plan::{PlanInput, PlanKind, build};
use hbs_schema::{DiagnosticData, DiagnosticKind, Layer, Severity};

use crate::support::scenarios;

#[test]
fn build_answers_with_one_error_of_the_stage_kind_and_nothing_else() {
    let registry = registry_std();
    for scenario in scenarios() {
        let document = (scenario.document)();
        let script = (scenario.script)();
        let file = (scenario.test)();
        let dut = (scenario.dut)();
        let plan = build(&PlanInput {
            document: &document,
            script: &script,
            file: &file,
            registry: &registry,
            dut: &dut,
        });
        // No role and no test: a run of this plan has nothing to do, and it cannot run.
        assert!(plan.roles().is_empty(), "{}", scenario.id);
        assert!(plan.tests().is_empty(), "{}", scenario.id);
        assert_eq!(plan.diagnostics().len(), 1, "{}", scenario.id);
        let stub = &plan.diagnostics()[0];
        assert_eq!(stub.kind, DiagnosticKind(PlanKind::NotInThisStage.as_str()));
        assert_eq!(stub.severity, Severity::Error);
        assert_eq!(stub.layer, Layer::Binding);
        assert_eq!(stub.data, DiagnosticData::None);
        assert!(plan.into_runnable().is_err(), "{}", scenario.id);
    }
}
