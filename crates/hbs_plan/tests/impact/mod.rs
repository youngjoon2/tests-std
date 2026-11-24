use hbs_bench::{DutProfile, Var, VarValue, fixtures::dut_ecu_a};
use hbs_catalog::{Registry, fixtures::std_registry};
use hbs_plan::{
    DutInput, PlanInput, SourceFile, build,
    impact::{ImpactInput, ImpactKind, PlanImpact, compare_plans},
};
use hbs_schema::{Name, Quantity, fixtures::digest};
use hbs_text::TextDocument;

fn compare(
    a: &str,
    b: &str,
    old: &DutProfile,
    new: &DutProfile,
    registry: &Registry,
) -> PlanImpact {
    fn plan(source: &str, dut: &DutProfile, registry: &Registry) -> hbs_plan::Plan {
        let doc =
            TextDocument::parse(source.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"));
        let script = hbs_script::parse(&doc);
        let hash = digest('b');
        let files = [SourceFile::new(&doc, &script, &hash)];
        build(&PlanInput {
            files: &files,
            registry,
            dut: Some(DutInput {
                profile: dut,
                procedures: None,
            }),
            pack_groups: &[],
            listed: &[],
        })
    }
    let a = plan(a, old, registry);
    let b = plan(b, new, registry);
    let make = |p, d| ImpactInput {
        plan: p,
        registry,
        profile: Some(d),
    };
    compare_plans(make(&a, old), make(&b, new))
}
fn flags(impact: &PlanImpact) -> Vec<ImpactKind> {
    let mut flags: Vec<_> = impact.findings.iter().map(|e| e.kind).collect();
    flags.sort();
    flags.dedup();
    flags
}

#[test]
fn group_body_and_profile_variable_changes_are_attributed_to_the_expanded_line() {
    let registry = std_registry();
    let mut old = dut_ecu_a();
    let mut new = old.clone();
    for (profile, value) in [(&mut old, "10 V"), (&mut new, "12 V")] {
        profile.vars.push(Var {
            name: Name::new("setting").unwrap(),
            value: VarValue::Quantity(Quantity::parse(value, registry.units()).unwrap()),
        });
    }
    let source = "uses supply main\ngroup switch_power\n  param psu supply\n  psu.set voltage=$dut.var.setting limit=2A\n  psu.off\n\ntest T\n  call switch_power psu=main\n";
    let changed = source.replace("  psu.off", "  psu.on\n  psu.off");
    let impact = compare(source, &changed, &old, &new, &registry);
    assert!(
        impact.unknown_before.is_empty() && impact.unknown_after.is_empty(),
        "{impact:?}"
    );
    assert_eq!(flags(&impact), [ImpactKind::Energize, ImpactKind::Peak]);
    assert!(impact.findings.iter().any(|f| f.kind == ImpactKind::Peak
        && f.before.unwrap().line == Some(4)
        && f.after.unwrap().line == Some(4)));
    assert!(
        impact
            .findings
            .iter()
            .any(|f| f.kind == ImpactKind::Energize && f.after.unwrap().line == Some(5))
    );
    assert!(
        compare(&changed, source, &new, &old, &registry)
            .findings
            .is_empty()
    );
    let first = source.replace("$dut.var.setting", "12 V");
    let same = source.replace("$dut.var.setting", "12000 mV");
    let equivalent = compare(&first, &same, &new, &new, &registry);
    assert!(
        equivalent.unknown_after.is_empty() && equivalent.findings.is_empty(),
        "{equivalent:?}"
    );
}

#[test]
fn the_deleted_observer_looser_window_tolerance_and_shortened_discharge_wait_are_marked() {
    let dut = dut_ecu_a();
    let registry = std_registry();
    let base = "uses supply main\ntest T\n  watch never main.current > 2 A\n  main.off\n  wait 2 s\n  within 3 s\n    expect main.voltage == 12 V +- 1 V\n";
    for after in [
        base.replace("  watch never main.current > 2 A\n", ""),
        base.replace("within 3 s", "within 4 s"),
        base.replace("+- 1 V", "+- 2 V"),
        base.replace("  wait 2 s\n", ""),
    ] {
        let impact = compare(base, &after, &dut, &dut, &registry);
        assert!(
            impact.unknown_before.is_empty() && impact.unknown_after.is_empty(),
            "{impact:?}"
        );
        assert_eq!(flags(&impact), [ImpactKind::Observer], "{after}");
        assert!(impact.findings[0].before.unwrap().line.is_some());
        assert!(
            compare(&after, base, &dut, &dut, &registry)
                .findings
                .is_empty(),
            "{after}"
        );
    }
}

#[test]
fn an_unreleased_stream_and_a_new_unguarded_call_are_detected_independently() {
    let registry = std_registry();
    let dut = dut_ecu_a();
    let before = "uses can bus\ntest T\n  start bus.log as trace\n  stop trace\n";
    let after = before.replace("  stop trace\n", "");
    let impact = compare(before, &after, &dut, &dut, &registry);
    assert!(impact.unknown_after.is_empty(), "{impact:?}");
    assert_eq!(flags(&impact), [ImpactKind::Held]);
    assert_eq!(impact.findings[0].after.unwrap().line, Some(3));
    assert!(
        compare(&after, before, &dut, &dut, &registry)
            .findings
            .is_empty()
    );
    let dut = hbs_plan::fixtures::dut_check_roles();
    let before = "uses raw link\ntest T\n  wait 1 ms\n";
    let after = format!("{before}  link.send data=hex\"01\"\n");
    let impact = compare(before, &after, &dut, &dut, &registry);
    assert_eq!(flags(&impact), [ImpactKind::UnguardedOrVendor]);
    assert_eq!(impact.findings[0].after.unwrap().line, Some(4));
    assert!(
        compare(&after, &after, &dut, &dut, &registry)
            .findings
            .is_empty()
    );
}

#[test]
fn a_watch_that_forbids_excess_current_gets_weaker_only_as_its_threshold_increases() {
    let dut = dut_ecu_a();
    let registry = std_registry();
    let a = "uses supply main\ntest T\n  watch never main.current > 2 A\n  wait 1 ms\n";
    let b = a.replace("2 A", "3 A");
    assert_eq!(
        flags(&compare(a, &b, &dut, &dut, &registry)),
        [ImpactKind::Observer]
    );
    assert!(compare(&b, a, &dut, &dut, &registry).findings.is_empty());
    let unknown = a.replace("main.current", "main.EXAMPLE_UNKNOWN");
    let result = compare(a, &unknown, &dut, &dut, &registry);
    assert!(result.unknown_before.is_empty() && !result.unknown_after.is_empty());
}
