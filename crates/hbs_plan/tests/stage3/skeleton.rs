//! The four functions of the widening answer the stage stub of their error enum until S3-N9p
//! writes their bodies (description document 18.7). S3-N9p removes these tests with the stubs.

use hbs_bench::fixtures::{bench_desk3, dut_ecu_a};
use hbs_catalog::fixtures::std_registry;
use hbs_plan::fixtures::plan_suite;
use hbs_plan::{
    DriverSchema, DutInput, FormError, PlanInput, ProjectionError, ReachError, SettingsError,
    SourceFile, check_device, check_target, form, project, reached_pack_groups,
};
use hbs_schema::UnitTable;
use hbs_schema::fixtures::name;
use hbs_script::fixtures::{digest_suite, document_suite, line_id, script_suite};

#[test]
fn the_form_of_a_command_line_is_not_in_this_stage() {
    let document = document_suite();
    let script = script_suite();
    let digest = digest_suite();
    let registry = std_registry();
    let profile = dut_ecu_a();
    let files = [SourceFile::new(&document, &script, &digest)];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let line = line_id("skeleton", &document, 7);
    assert_eq!(form(&input, 0, line), Err(FormError::NotInThisStage));
    // Even a file that is not there answers the stub: the body is what tells them apart.
    assert_eq!(form(&input, 9, line), Err(FormError::NotInThisStage));
}

#[test]
fn the_projection_of_a_test_file_is_not_in_this_stage() {
    let plan = plan_suite();
    assert_eq!(project(&plan, 0), Err(ProjectionError::NotInThisStage));
    assert_eq!(project(&plan, 7), Err(ProjectionError::NotInThisStage));
}

#[test]
fn the_reached_pack_groups_are_not_in_this_stage() {
    let script = script_suite();
    let registry = std_registry();
    assert_eq!(
        reached_pack_groups(&[&script], &registry, &[]),
        Err(ReachError::NotInThisStage)
    );
}

#[test]
fn the_settings_and_target_checks_are_not_in_this_stage() {
    let bench = bench_desk3();
    let profile = dut_ecu_a();
    let units = UnitTable::product();
    let Some(relay) = bench
        .devices
        .iter()
        .find(|device| device.name == name("relay1"))
    else {
        panic!("desk3 has the device relay1");
    };
    let Some(probe) = profile.roles.iter().find(|role| role.name == name("probe")) else {
        panic!("ecu_a has the role probe");
    };
    let transports = [name("serial")];
    let schema = DriverSchema {
        transports: &transports,
        settings: &[],
        target: &[],
    };
    assert_eq!(
        check_device(relay, Some(&schema), &units),
        Err(SettingsError::NotInThisStage)
    );
    assert_eq!(
        check_device(relay, None, &units),
        Err(SettingsError::NotInThisStage)
    );
    assert_eq!(
        check_target(probe, Some(&schema), &units),
        Err(SettingsError::NotInThisStage)
    );
    assert_eq!(
        check_target(probe, None, &units),
        Err(SettingsError::NotInThisStage)
    );
}
