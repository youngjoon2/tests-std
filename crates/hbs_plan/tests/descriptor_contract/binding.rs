#![cfg(test)]

use super::*;
use hbs_catalog::{
    DriverSummary, PackState, Registry, VendorDeclaration, fixtures::parts_two_dimensions,
};
use hbs_plan::*;
use hbs_schema::fixtures::{digest, type_id};
use hbs_text::fixtures::document_lf;

fn declared() -> VendorDeclaration {
    VendorDeclaration {
        device_type: type_id("alpha.fan", 1),
        vendor: name("alpha"),
        action: name("set_speed"),
        pack: type_name("alpha"),
        driver: type_name("alpha.io1"),
        params: vec![param()],
    }
}
fn registry(declarations: &[VendorDeclaration]) -> Registry {
    let mut parts = parts_two_dimensions();
    parts.packs[0].state = PackState::Enabled;
    let manifest = parts.packs[0].manifest.as_mut().unwrap();
    for id in ["alpha.io1", "alpha.io2"] {
        manifest.drivers.push(DriverSummary {
            id: type_name(id),
            implements: vec![type_id("alpha.fan", 1)],
            groups: Vec::new(),
            transports: vec![name("tcp")],
        });
    }
    Registry::build(parts, UnitTable::product())
        .with_vendor(declarations)
        .unwrap()
}
fn profile() -> hbs_bench::DutProfile {
    let mut profile = hbs_bench::fixtures::dut_ecu_a();
    profile.roles.retain(|role| role.name == name("main"));
    let role = &mut profile.roles[0];
    role.type_name = type_name("alpha.fan");
    role.needs.clear();
    role.safe = None;
    role.feeds = None;
    role.limits.clear();
    role.target = None;
    profile.safe_order = None;
    profile.identify.clear();
    profile
}
fn input<'a>(
    files: &'a [SourceFile<'a>],
    registry: &'a Registry,
    profile: &'a hbs_bench::DutProfile,
) -> PlanInput<'a> {
    PlanInput {
        files,
        registry,
        pack_groups: &[],
        dut: Some(DutInput {
            profile,
            procedures: None,
        }),
        listed: &[],
    }
}

#[test]
fn selected_vendor_binds_once_with_a_hint_form_sources_and_no_simulated_substitute() {
    let declaration = declared();
    let mut second = declaration.clone();
    second.driver = type_name("alpha.io2");
    let registry = registry(&[declaration, second]);
    let profile = profile();
    let doc = document_lf("uses alpha.fan main\ntest Vendor\n  main.alpha.set_speed level=2\n");
    let script = hbs_script::parse(&doc);
    let hash = digest('d');
    let files = [SourceFile::new(&doc, &script, &hash)];
    let input = input(&files, &registry, &profile);
    let plan = build(&input);
    assert_eq!(
        plan.diagnostics()
            .iter()
            .filter(|d| d.kind.0 == "vendor-action")
            .count(),
        1
    );
    let invoke = &plan.tests()[0].body[0];
    assert!(
        matches!(&invoke.kind, PlanNodeKind::Invoke(value) if value.vendor == Some(name("alpha")) && value.args == [(name("level"), PlanValue::Literal(Value::Int(2)))])
    );
    let FormAnswer::Resolved(form) = form(
        &input,
        hbs_plan::ProcedureLayers::default(),
        0,
        doc.lines()[2].id,
    )
    .unwrap() else {
        panic!("vendor form unresolved")
    };
    assert!(form.vendor_specific);
    assert_eq!(
        form.vendor_sources,
        [
            (type_name("alpha"), type_name("alpha.io1")),
            (type_name("alpha"), type_name("alpha.io2"))
        ]
    );
    assert_eq!(form.fields[0].range, Some((Value::Int(0), Value::Int(3))));
    let runnable = plan.into_runnable().unwrap();
    let result = preflight(
        &runnable,
        &PreflightInput {
            target: PreflightTarget::Simulated { model: None },
            registry: &registry,
            dut: &profile,
            images: &[],
            selection: &Selection::default(),
        },
    );
    assert!(
        result
            .refusals
            .iter()
            .any(|entry| entry.kind == PreflightKind::CannotSimulate
                && entry.subject == "main.alpha.set_speed")
    );
}

#[test]
fn only_the_wired_provider_passes_even_when_other_driver_implements_the_same_type() {
    let registry = registry(&[declared()]);
    let profile = profile();
    let doc = document_lf("uses alpha.fan main\ntest Vendor\n  main.alpha.set_speed level=2\n");
    let script = hbs_script::parse(&doc);
    let hash = digest('d');
    let files = [SourceFile::new(&doc, &script, &hash)];
    let runnable = build(&input(&files, &registry, &profile))
        .into_runnable()
        .unwrap();
    let mut bench = hbs_bench::fixtures::bench_desk3();
    bench.devices.truncate(1);
    bench.dut_wiring.clear();
    let device = bench.devices[0].name.clone();
    bench.wiring = vec![hbs_bench::Wire {
        role: name("main"),
        target: Spanned {
            value: hbs_bench::WireTarget {
                device,
                rest: Vec::new(),
            },
            range: ByteRange { start: 0, end: 1 },
        },
    }];
    for (driver, refused) in [("alpha.io1", false), ("alpha.io2", true)] {
        bench.devices[0].driver.value = type_name(driver);
        let result = preflight(
            &runnable,
            &PreflightInput {
                target: PreflightTarget::Bench(&bench),
                registry: &registry,
                dut: &profile,
                images: &[],
                selection: &Selection::default(),
            },
        );
        assert_eq!(
            result
                .refusals
                .iter()
                .any(|entry| entry.kind == PreflightKind::DriverTypeMismatch
                    && entry.subject == "main.alpha.set_speed"),
            refused,
            "{result:?}"
        );
    }
}

#[test]
fn completion_uses_the_same_vendor_index_for_members_and_arguments() {
    let registry = registry(&[declared()]);
    let profile = profile();
    let hash = digest('d');
    for (tail, expected) in [
        ("main.al", "alpha.set_speed"),
        ("main.alpha.se", "alpha.set_speed"),
        ("main.alpha.set_speed ", "level"),
    ] {
        let text = format!("uses alpha.fan main\ntest Vendor\n  {tail}");
        let doc = document_lf(&text);
        let script = hbs_script::parse(&doc);
        let files = [SourceFile::new(&doc, &script, &hash)];
        let found = complete(&CompletionInput {
            files: &files,
            file: 0,
            offset: text.len(),
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &profile,
                procedures: None,
            }),
            layers: ProcedureLayers::default(),
        });
        assert!(
            found.candidates.iter().any(|entry| entry.label == expected),
            "{found:?}"
        );
        if expected == "level" {
            assert_eq!(found.candidates[0].patches[0].text, "level=");
        }
    }
}

#[test]
fn unknown_conflicting_and_invalid_vendor_arguments_keep_their_written_failure() {
    let declaration = declared();
    for (declarations, line, expected) in [
        (vec![], "main.alpha.set_speed level=2", "unresolved"),
        (
            vec![declaration.clone(), declaration.clone()],
            "main.alpha.set_speed level=2",
            "unresolved",
        ),
        (
            vec![declaration.clone()],
            "main.alpha.set_speed",
            "arg-missing",
        ),
        (
            vec![declaration.clone()],
            "main.alpha.set_speed other=2",
            "arg-unknown",
        ),
        (
            vec![declaration.clone()],
            "main.alpha.set_speed level=2 level=1",
            "arg-duplicate",
        ),
        (
            vec![declaration.clone()],
            "main.alpha.set_speed level=4",
            "range-exceeded",
        ),
        (
            vec![declaration],
            "main.alpha.set_speed level=true",
            "value-type",
        ),
    ] {
        let registry = registry(&declarations);
        let profile = profile();
        let hash = digest('d');
        let text = format!("uses alpha.fan main\ntest Vendor\n  {line}\n");
        let doc = document_lf(&text);
        let script = hbs_script::parse(&doc);
        let files = [SourceFile::new(&doc, &script, &hash)];
        let plan = build(&input(&files, &registry, &profile));
        assert!(
            plan.diagnostics()
                .iter()
                .any(|entry| entry.kind.0 == expected),
            "{line}: {:?}",
            plan.diagnostics()
        );
        assert!(plan.into_runnable().is_err());
        assert!(
            doc.as_bytes()
                .windows(line.len())
                .any(|bytes| bytes == line.as_bytes())
        );
    }
}

pub(crate) fn vendor_impacts() -> (impact::PlanImpact, impact::PlanImpact) {
    let registry = registry(&[declared()]);
    let profile = profile();
    let bind = |text: &str| {
        let doc = document_lf(text);
        let script = hbs_script::parse(&doc);
        let hash = digest('c');
        build(&input(
            &[SourceFile::new(&doc, &script, &hash)],
            &registry,
            &profile,
        ))
    };
    let old = bind("uses alpha.fan main\ntest Vendor\n  wait 1 ms\n");
    let new =
        bind("uses alpha.fan main\ntest Vendor\n  wait 1 ms\n  main.alpha.set_speed level=2\n");
    let a = impact::ImpactInput {
        plan: &old,
        registry: &registry,
        profile: Some(&profile),
    };
    let b = impact::ImpactInput { plan: &new, ..a };
    (impact::compare_plans(a, b), impact::compare_plans(b, b))
}
