//! `duts` and `needs` (annex A 4.6 item 5; description document, 4.10 item 7) and the groups
//! of the DUT role (plan OD-30 (a)): a test for another profile is skipped `NotApplicable` and
//! has no nodes, one that needs a feature the run's profile lacks `FeatureMissing`; the names of
//! `duts` the caller gave no profile for; `boot` builds without error for `ecu_a` and `ecu_b`.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_plan::fixtures::{plan_ex_boot_ecu_a, plan_ex_boot_ecu_b};
use hbs_plan::{DutInput, Listed, PlanInput, build};
use hbs_schema::SkipReason;
use hbs_script::fixtures::{digest_boot, digest_power, document_boot, document_power};

use super::support::{Declarations, FileOf, at, binding_of, written};

#[test]
fn a_test_for_another_profile_is_skipped_and_has_no_nodes() {
    // S2-N9b: the line that only has to bind is `main.off`, the role's safe verb: an
    // energizing `main.on` would also give `energize-unset` and `left-held` (4.13.1).
    let file = written(
        "uses supply main\ntest Other\n  duts ecu_b\n  watch never main.output == tripped\n  setup\n    main.on\n  main.set voltage=$dut.rail.vbat.nominal limit=9A\ntest Here\n  duts ecu_a\n  main.off\n",
        'a',
    );
    let plan = Declarations::ecu_a_with_b().build(&[file.source()], &[]);
    // Nothing of the skipped test is bound to the run's profile: `9A` above `ecu_a`'s 3 A
    // says nothing.
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    let other = &plan.tests()[0];
    assert_eq!(other.skip, Some(SkipReason::NotApplicable));
    assert!(other.setup.is_empty() && other.body.is_empty() && other.teardown.is_empty());
    assert!(other.watches.is_empty());
    assert_eq!(other.duts.len(), 1);
    let here = &plan.tests()[1];
    assert_eq!(here.skip, None);
    assert_eq!(here.body.len(), 1);
}

#[test]
fn a_skipped_test_still_checks_its_dut_values_against_its_listed_profiles() {
    let file = written(
        "uses supply main\ntest Other\n  duts ecu_b\n  main.set voltage=$dut.var.beat_id limit=2A\n",
        'a',
    );
    let plan = Declarations::ecu_a_with_b().build(&[file.source()], &[]);
    // `ecu_b` holds no `beat_id` (judgment D-27: it keeps `ecu_a`'s `alive_id`, so that
    // variable no longer shows the finding).
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(4, "$dut.var.beat_id", "dut-value-missing")]
    );
}

#[test]
fn a_feature_the_run_profile_does_not_declare_skips_the_test() {
    // `ecu_a` declares `sleep_mode`; `ecu_b` inherits it.
    let file = written(
        "uses supply main\ntest Sleep\n  needs sleep_mode\n  main.off\ntest Deep\n  needs deep_sleep\n  main.off\ntest Listed\n  duts ecu_a ecu_b\n  needs deep_sleep\n  main.off\n",
        'a',
    );
    let plan = Declarations::ecu_a_with_b().build(&[file.source()], &[]);
    let skips: Vec<Option<SkipReason>> = plan.tests().iter().map(|test| test.skip).collect();
    assert_eq!(
        skips,
        [
            None,
            Some(SkipReason::FeatureMissing),
            Some(SkipReason::FeatureMissing)
        ]
    );
    // Only a test with a `duts` line, every profile of it given, says that none of them
    // declares the feature (plan OD-29 (b)).
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(10, "deep_sleep", "feature-missing")]
    );
}

#[test]
fn a_duts_name_without_a_profile_is_unknown_and_one_not_read_unreadable() {
    let file = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_c ecu_d\n  needs deep_sleep\n  main.on\n",
        'a',
    );
    let registry = hbs_catalog::fixtures::std_registry();
    let run = dut_ecu_a();
    let listed = [Listed::NotLoaded {
        name: hbs_schema::fixtures::name("ecu_d"),
        reason: hbs_schema::language::LocalizedText {
            english: "no such file".to_owned(),
            korean: "그런 파일이 없다".to_owned(),
        },
    }];
    let plan = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &listed,
    });
    // A profile not known is not one without the feature: no `feature-missing`.
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "ecu_c", "dut-profile-unknown"),
            at(3, "ecu_d", "dut-profile-unreadable"),
        ]
    );
    let unreadable = &plan.diagnostics()[1];
    assert!(
        unreadable
            .message_in(hbs_schema::language::Language::English)
            .contains("no such file")
    );
    assert!(
        unreadable
            .message_in(hbs_schema::language::Language::Korean)
            .contains("그런 파일이 없다")
    );
}

#[test]
fn boot_builds_without_an_error_for_ecu_a_and_for_ecu_b() {
    // Design 14: `2A` equals the 2 A rail limit of `ecu_b` and passes.
    let boot = FileOf::parsed(document_boot(), digest_boot());
    let power = FileOf::parsed(document_power(), digest_power());
    let files = [boot.importing(1), power.source()];
    for (run, other, fixture) in [
        (dut_ecu_a(), dut_ecu_b(), plan_ex_boot_ecu_a()),
        (dut_ecu_b(), dut_ecu_a(), plan_ex_boot_ecu_b()),
    ] {
        let plan = Declarations::example(run, vec![other]).build(&files, &[]);
        assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
        assert!(plan.foreign_diagnostics().is_empty());
        assert_eq!(plan.tests(), fixture.tests());
        assert!(plan.into_runnable().is_ok());
    }
}

#[test]
fn a_member_of_a_group_the_dut_role_does_not_need_is_group_missing() {
    // `ecu_a`'s `main` needs `protection` only: `watchdog`'s `arm` is not offered.
    let file = written(
        "uses supply main\ntest T\n  main.arm period=1s\n  main.set_ovp voltage=15V\n  uses_nothing.on\n",
        'a',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "main.arm", "group-missing"),
            at(5, "uses_nothing", "role-unknown"),
        ]
    );
    let lines: Vec<u32> = plan.tests()[0]
        .body
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(lines, [4]);
}

/// `ecu_a` with the role `ign` choosing the position `word`, or none.
fn ecu_a_with_ign(word: Option<&str>) -> hbs_bench::DutProfile {
    let mut profile = dut_ecu_a();
    for role in &mut profile.roles {
        if role.name.as_str() == "ign" {
            role.safe = word.map(|word| hbs_schema::Spanned {
                value: hbs_schema::fixtures::name(word),
                range: hbs_text::ByteRange { start: 0, end: 0 },
            });
        }
    }
    profile
}

#[test]
fn a_safe_word_the_type_does_not_have_or_lacks_is_found_on_the_role() {
    // `relay@1` has the positions `open` and `closed` and no default (description document,
    // 4.10 item 8).
    let file = written("uses relay ign\ntest T\n  ign.close\n", 'a');
    for (word, kind) in [
        (Some("ajar"), "safe-word-unknown"),
        (None, "safe-word-missing"),
    ] {
        let declarations = Declarations::example(ecu_a_with_ign(word), Vec::new());
        let plan = declarations.build(&[file.source()], &[]);
        assert_eq!(binding_of(&plan, &file.document), [at(1, "ign", kind)]);
        // The role is not bound: the engine could not make it safe.
        assert!(plan.roles().is_empty() && plan.tests()[0].body.is_empty());
    }
    let declarations = Declarations::example(ecu_a_with_ign(Some("closed")), Vec::new());
    let plan = declarations.build(&[file.source()], &[]);
    assert!(plan.diagnostics().is_empty());
    let role = &plan.roles()[0];
    assert_eq!(
        role.position.as_ref().map(|word| word.as_str()),
        Some("closed")
    );
    // On a role safe at `closed`, `close` is the way to the safe side.
    let safe = role
        .reach()
        .unwrap_or_else(|| panic!("`closed` reaches its state"));
    assert_eq!(safe.verb.as_str(), "close");
    assert_eq!(safe.effect, hbs_schema::EffectClass::DeEnergize);
}

#[test]
fn a_safe_word_is_looked_at_only_for_a_role_its_line_binds() {
    // `ecu_a`'s `main` is a supply: the line's type is wrong, and the relay's missing position
    // says nothing more (S2-C3 row h2, 4.13.1).
    let file = written("uses relay main\ntest T\n  main.close\n", 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(1, "relay", "role-type-mismatch")]
    );
}
