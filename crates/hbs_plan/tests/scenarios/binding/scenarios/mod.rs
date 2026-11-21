//! `build` and `build_run` on the stage-2 scenarios (annex A 4.6 item 1): the plan of each
//! scenario is its plan fixture and renders to its `.plan` text, from the parsed scripts and
//! from the hand-built ones. Since S2-N9b the comparison is whole: the static checks' warnings
//! (`left-held`, `stimulus-unconfirmed`) and the estimate `effective_period` included.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_plan::fixtures::{
    TEXT_PLAN_DEMO_FAN, TEXT_PLAN_DEMO_FAN_LIMIT, TEXT_PLAN_EX_BOOT_ECU_A, TEXT_PLAN_EX_BOOT_ECU_B,
    TEXT_PLAN_PAIR, TEXT_PLAN_S1_BOOT, TEXT_PLAN_S2_FLASH, TEXT_PLAN_S3_CYCLE,
    TEXT_PLAN_STREAM_FAULTS, TEXT_PLAN_SUITE, plan_demo_fan, plan_demo_fan_limit,
    plan_ex_boot_ecu_a, plan_ex_boot_ecu_b, plan_pair, plan_s1_boot, plan_s2_flash, plan_s3_cycle,
    plan_stream_faults, plan_suite,
};
use hbs_plan::{Plan, render};
use hbs_script::fixtures::{
    digest_boot, digest_demo_fan, digest_demo_fan_limit, digest_demo_spin_up, digest_pair_a,
    digest_pair_b, digest_power, digest_s1_boot, digest_s2_flash, digest_s3_cycle,
    digest_stream_faults, digest_suite, document_boot, document_demo_fan, document_demo_fan_limit,
    document_demo_spin_up, document_pair_a, document_pair_b, document_power, document_s1_boot,
    document_s2_flash, document_s3_cycle, document_stream_faults, document_suite, script_boot,
    script_demo_fan, script_demo_fan_limit, script_demo_spin_up, script_pair_a, script_pair_b,
    script_power, script_s1_boot, script_s2_flash, script_s3_cycle, script_stream_faults,
    script_suite,
};

use super::support::{Declarations, FileOf, spin_up_id};

/// How a scenario's scripts are made.
#[derive(Clone, Copy, Debug)]
enum Scripts {
    Parsed,
    HandBuilt,
}

fn file(
    scripts: Scripts,
    document: hbs_text::TextDocument,
    script: fn() -> hbs_script::Script,
    digest: hbs_schema::Digest,
) -> FileOf {
    match scripts {
        Scripts::Parsed => FileOf::parsed(document, digest),
        Scripts::HandBuilt => FileOf::built(document, script(), digest),
    }
}

/// One single-file scenario: the plan `build` gives with its declarations.
fn single(
    scripts: Scripts,
    document: fn() -> hbs_text::TextDocument,
    script: fn() -> hbs_script::Script,
    digest: fn() -> hbs_schema::Digest,
    declarations: &Declarations,
) -> Plan {
    let test = file(scripts, document(), script, digest());
    declarations.build(&[test.source()], &[])
}

/// Every scenario: its id, the plan `build` (or `build_run`) gives, the fixture and the text.
fn scenarios(scripts: Scripts) -> Vec<(&'static str, Plan, Plan, &'static str)> {
    let ecu_a = Declarations::ecu_a();
    let ecu_a_with_b = Declarations::ecu_a_with_b();
    let demo = Declarations::demo();
    let mut all = vec![
        (
            "s1_boot",
            single(
                scripts,
                document_s1_boot,
                script_s1_boot,
                digest_s1_boot,
                &ecu_a,
            ),
            plan_s1_boot(),
            TEXT_PLAN_S1_BOOT,
        ),
        (
            "s2_flash",
            single(
                scripts,
                document_s2_flash,
                script_s2_flash,
                digest_s2_flash,
                &ecu_a,
            ),
            plan_s2_flash(),
            TEXT_PLAN_S2_FLASH,
        ),
        (
            "s3_cycle",
            single(
                scripts,
                document_s3_cycle,
                script_s3_cycle,
                digest_s3_cycle,
                &ecu_a_with_b,
            ),
            plan_s3_cycle(),
            TEXT_PLAN_S3_CYCLE,
        ),
        (
            "suite",
            single(
                scripts,
                document_suite,
                script_suite,
                digest_suite,
                &ecu_a_with_b,
            ),
            plan_suite(),
            TEXT_PLAN_SUITE,
        ),
        (
            "stream_faults",
            single(
                scripts,
                document_stream_faults,
                script_stream_faults,
                digest_stream_faults,
                &ecu_a,
            ),
            plan_stream_faults(),
            TEXT_PLAN_STREAM_FAULTS,
        ),
        (
            "demo_fan_limit",
            single(
                scripts,
                document_demo_fan_limit,
                script_demo_fan_limit,
                digest_demo_fan_limit,
                &demo,
            ),
            plan_demo_fan_limit(),
            TEXT_PLAN_DEMO_FAN_LIMIT,
        ),
    ];
    let pair_a = file(scripts, document_pair_a(), script_pair_a, digest_pair_a());
    let pair_b = file(scripts, document_pair_b(), script_pair_b, digest_pair_b());
    all.push((
        "pair",
        ecu_a.build_run(&[&[pair_a.source()], &[pair_b.source()]]),
        plan_pair(),
        TEXT_PLAN_PAIR,
    ));
    let boot = file(scripts, document_boot(), script_boot, digest_boot());
    let power = file(scripts, document_power(), script_power, digest_power());
    let files = [boot.importing(1), power.source()];
    all.push((
        "ex_boot_ecu_a",
        ecu_a_with_b.build(&files, &[]),
        plan_ex_boot_ecu_a(),
        TEXT_PLAN_EX_BOOT_ECU_A,
    ));
    let ecu_b_with_a = Declarations::example(dut_ecu_b(), vec![dut_ecu_a()]);
    all.push((
        "ex_boot_ecu_b",
        ecu_b_with_a.build(&files, &[]),
        plan_ex_boot_ecu_b(),
        TEXT_PLAN_EX_BOOT_ECU_B,
    ));
    let fan = file(
        scripts,
        document_demo_fan(),
        script_demo_fan,
        digest_demo_fan(),
    );
    let spin_up = file(
        scripts,
        document_demo_spin_up(),
        script_demo_spin_up,
        digest_demo_spin_up(),
    );
    all.push((
        "demo_fan",
        demo.build(&[fan.source(), spin_up.source()], &[(spin_up_id(), 1)]),
        plan_demo_fan(),
        TEXT_PLAN_DEMO_FAN,
    ));
    all
}

#[test]
fn every_scenario_binds_to_its_plan_fixture_from_the_parsed_scripts() {
    for (id, plan, fixture, _) in scenarios(Scripts::Parsed) {
        assert_eq!(plan, fixture, "{id}");
    }
}

#[test]
fn every_scenario_binds_to_its_plan_fixture_from_the_hand_built_scripts() {
    for (id, plan, fixture, _) in scenarios(Scripts::HandBuilt) {
        assert_eq!(plan, fixture, "{id}");
    }
}

#[test]
fn every_scenario_renders_to_its_plan_text() {
    for (id, plan, _, text) in scenarios(Scripts::Parsed) {
        assert_eq!(render(&plan), text, "{id}");
    }
}

/// The static checks' parts of the fixtures are what the checks give: each scenario's warnings
/// and its estimates are there, and only the ones the plan fixtures list (12.2).
/// Catches: a check that adds a warning to a scenario, an estimate left out (`None`).
#[test]
fn the_parts_of_the_static_checks_are_the_warnings_and_estimates_of_the_fixtures() {
    let mut warned: Vec<(&str, Vec<&str>)> = Vec::new();
    for (id, plan, _, text) in scenarios(Scripts::Parsed) {
        let kinds: Vec<&str> = plan
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.kind.0)
            .filter(|kind| ["left-held", "stimulus-unconfirmed"].contains(kind))
            .collect();
        warned.push((id, kinds));
        assert_eq!(
            render(&plan).matches(" effective ").count(),
            text.matches(" effective ").count(),
            "{id}"
        );
    }
    let expected: Vec<(&str, Vec<&str>)> = vec![
        ("s1_boot", vec![]),
        ("s2_flash", vec![]),
        ("s3_cycle", vec![]),
        ("suite", vec!["left-held", "stimulus-unconfirmed"]),
        ("stream_faults", vec!["stimulus-unconfirmed"]),
        ("demo_fan_limit", vec![]),
        ("pair", vec![]),
        ("ex_boot_ecu_a", vec![]),
        ("ex_boot_ecu_b", vec![]),
        ("demo_fan", vec!["stimulus-unconfirmed"]),
    ];
    assert_eq!(warned, expected);
}
