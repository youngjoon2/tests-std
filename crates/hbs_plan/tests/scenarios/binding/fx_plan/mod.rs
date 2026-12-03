//! The plan's part of package FX-PLAN (FR judgment 96): the checks the review found missing or
//! wrong. Each test names its finding, what it reproduces, and the change it catches.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_bench::{DutProfile, Rail};
use hbs_catalog::fixtures::parts_two_dimensions;
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{
    CodeDeclaration, CodeOutput, DeviceType, ManifestPart, PackPart, PackPlace, PackState, PinFit,
    Registry, RegistryParts,
};
use hbs_plan::{DutInput, Listed, PlanInput, PlanNodeKind, WindowEntry, build};
use hbs_schema::fixtures::{amps, digest, name, type_name};
use hbs_schema::{DiagnosticData, EffectClass, Origin, Quantity, Spanned, UnitTable, Value};
use hbs_text::ByteRange;

use super::support::{Declarations, at, binding_of, written};

/// `value` volts.
fn volts(value: i128) -> Quantity {
    hbs_schema::fixtures::volts(value, 0)
}

/// `ecu_b` whose rail `vbat` allows at most `max` volts.
fn ecu_b_with_max(max: i128) -> DutProfile {
    let mut profile = dut_ecu_b();
    profile.rails = profile
        .rails
        .into_iter()
        .map(|rail| Rail {
            max: volts(max),
            ..rail
        })
        .collect();
    profile
}

/// The diagnostics of `plan`'s first file as `(line, text, kind, profile of the data)`.
fn with_profiles(
    plan: &hbs_plan::Plan,
    document: &hbs_text::TextDocument,
) -> Vec<(usize, String, String, Option<String>)> {
    plan.diagnostics()
        .iter()
        .map(|diagnostic| {
            let line = super::support::line_of(document, diagnostic.range);
            let text = document
                .text(diagnostic.range)
                .unwrap_or("<outside>")
                .to_owned();
            let profile = match &diagnostic.data {
                DiagnosticData::Profile { profile, .. } => Some(profile.as_str().to_owned()),
                _ => None,
            };
            (line, text, diagnostic.kind.0.to_owned(), profile)
        })
        .collect()
}

/// FR-FNA-13 (design 6.7, CHK-6): a `$dut` value of a test that lists two profiles is held
/// against the limit of each listed profile too, with that profile and its note. Before, a
/// listed profile was asked only whether it holds the value: `ecu_b`'s 24 V above its 20 V
/// maximum had no finding and the guard refused the run on `ecu_b`.
/// Catches: the listed profile's limit not looked at, or the finding without the profile or
/// without its note.
#[test]
fn a_dut_value_is_held_against_the_limits_of_every_listed_profile() {
    let file = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  main.set voltage=$dut.rail.vbat.nominal limit=1A\n",
        'a',
    );
    let run = dut_ecu_a();
    let declarations = Declarations::example(run.clone(), vec![ecu_b_with_max(20)]);
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        with_profiles(&plan, &file.document),
        [(
            4,
            "$dut.rail.vbat.nominal".to_owned(),
            "limit-exceeded".to_owned(),
            Some("ecu_b".to_owned())
        )]
    );
    let DiagnosticData::Profile {
        limit: Some(note), ..
    } = &plan.diagnostics()[0].data
    else {
        panic!("{:?}", plan.diagnostics()[0].data);
    };
    assert_eq!(note.bound, volts(20));
    assert_eq!(note.got, volts(24));
    assert_eq!(note.from, "arg:voltage");
    // The run's profile binds the line: its node stays, and with `ecu_b`'s own maximum no
    // finding stands.
    assert_eq!(plan.tests()[0].body.len(), 1);
    let fine = Declarations::example(run, vec![dut_ecu_b()]).build(&[file.source()], &[]);
    assert!(fine.diagnostics().is_empty(), "{:?}", fine.diagnostics());
}

/// FR-FNA-13: a listed profile's value of another dimension than the place, or outside a
/// declared range, is that finding with the profile. Before, both passed the check.
/// Catches: the type or the range of a listed profile's value not looked at.
#[test]
fn a_listed_profiles_value_of_another_type_or_outside_a_range_is_found_with_the_profile() {
    let file = written(
        "uses supply main\ngroup g\n  param psu supply\n  param v voltage in 1 V .. 20 V\n  psu.set voltage=$v limit=1A\ntest T\n  duts ecu_a ecu_b\n  main.set voltage=$dut.var.level limit=1A\n  call g psu=main v=$dut.rail.vbat.nominal\n",
        'b',
    );
    let mut run = dut_ecu_a();
    let mut listed = dut_ecu_b();
    let quantity = |value: Quantity| hbs_bench::Var {
        name: name("level"),
        value: hbs_bench::VarValue::Quantity(value),
    };
    run.vars.push(quantity(volts(5)));
    listed.vars.push(quantity(amps(5, 0)));
    let plan = Declarations::example(run, vec![listed]).build(&[file.source()], &[]);
    let found = with_profiles(&plan, &file.document);
    assert!(
        found.contains(&(
            8,
            "$dut.var.level".to_owned(),
            "dimension-mismatch".to_owned(),
            Some("ecu_b".to_owned())
        )),
        "{found:?}"
    );
    assert!(
        found.contains(&(
            9,
            "$dut.rail.vbat.nominal".to_owned(),
            "range-exceeded".to_owned(),
            Some("ecu_b".to_owned())
        )),
        "{found:?}"
    );
    // The run's profile (12 V, 5 V) is inside: nothing is said about it.
    assert!(
        found
            .iter()
            .all(|(.., profile)| profile.as_deref() == Some("ecu_b")),
        "{found:?}"
    );
}

/// FR-FNA-14, D-7: `call dut.boot` runs the procedure of the run's profile; the other listed
/// profile is asked only whether its own procedure file has `boot`. Before, the run profile's
/// procedure lines were checked with `ecu_b`'s values: `$dut.var.boot_v`, which `ecu_b` does
/// not hold, gave `dut-value-missing` (ecu_b) in the procedure file and `call-has-errors`, and
/// the plan did not run.
/// Catches: the listed profiles' values asked on the run profile's procedure lines again.
#[test]
fn a_procedure_of_the_run_profile_is_not_checked_with_another_profiles_values() {
    let root = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  call dut.boot psu=main\n",
        'c',
    );
    let own = written(
        "group boot\n  param psu supply\n  psu.set voltage=$dut.var.boot_v limit=1A\n",
        'd',
    );
    let other = written("group boot\n  param psu supply\n  psu.off\n", 'e');
    let declarations = Declarations::ecu_a_with_b();
    let mut run = dut_ecu_a();
    run.vars.push(hbs_bench::Var {
        name: name("boot_v"),
        value: hbs_bench::VarValue::Quantity(volts(12)),
    });
    let ecu_b = dut_ecu_b();
    let listed = [Listed::Profile(DutInput {
        profile: &ecu_b,
        procedures: Some(2),
    })];
    let plan = build(&PlanInput {
        files: &[root.source(), own.source(), other.source()],
        pack_groups: &[],
        registry: &declarations.registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &listed,
    });
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert!(
        plan.foreign_diagnostics().is_empty(),
        "{:?}",
        plan.foreign_diagnostics()
    );
    assert!(plan.clone().into_runnable().is_ok());
    // The listed profile is still asked for the group in its own file.
    let empty = written("group other\n  param psu supply\n  psu.off\n", 'f');
    let plan = build(&PlanInput {
        files: &[root.source(), own.source(), empty.source()],
        pack_groups: &[],
        registry: &declarations.registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &listed,
    });
    assert_eq!(
        binding_of(&plan, &root.document),
        [at(4, "dut.boot", "unresolved")]
    );
}

/// FR-FNA-18 (design 6.5: `within D .. T` judges `[d + D, d + T]`): a window whose start is
/// later than its end is `window-reversed` on the `within` line and the plan does not run.
/// Before, `within 2 s .. 1 s` had no finding and the engine judged an interval that ends
/// before it starts. A window whose two ends are equal is a point and stays.
/// Catches: the check missing, or taken for `window-too-short` (a warning).
#[test]
fn a_window_that_starts_after_it_ends_is_window_reversed() {
    for (window, found) in [
        (
            "within 2 s .. 1 s",
            vec![at(4, "within 2 s .. 1 s", "window-reversed")],
        ),
        ("within 1 s .. 1 s", Vec::new()),
        ("within 500 ms .. 1 s", Vec::new()),
    ] {
        let file = written(
            &format!(
                "uses supply main\ntest T\n  main.on\n    {window}\n      expect main.output == on\n  main.off\n"
            ),
            '7',
        );
        let plan = Declarations::ecu_a().build(&[file.source()], &[]);
        let kinds: Vec<(usize, String, String)> = binding_of(&plan, &file.document)
            .into_iter()
            .filter(|(_, _, kind)| kind == "window-reversed")
            .collect();
        assert_eq!(kinds, found, "{window}");
        if !found.is_empty() {
            assert!(plan.into_runnable().is_err(), "{window}");
        }
    }
}

/// FR-FNA-19 (section 4.10, item 14): a skipped test still has its `$dut` values checked
/// against its listed profiles, those of its `watch` lines and of the groups it calls too.
/// Before, the walk had no `watch` arm and did not follow calls: run on `ecu_a`, a test for
/// `ecu_b` reading `$dut.rail.aux.min` there had no finding, and the same test on `ecu_b` did.
/// Catches: the `watch` line or the called group left out of the skipped test's check.
#[test]
fn a_skipped_test_checks_the_dut_values_of_its_watch_and_its_groups() {
    let file = written(
        "uses supply main\ngroup g\n  param psu supply\n  psu.set voltage=$dut.rail.aux.min limit=1A\ntest T\n  duts ecu_b\n  watch always main.voltage in $dut.rail.aux.min .. $dut.rail.aux.max\n  call g psu=main\n",
        '8',
    );
    let plan = Declarations::ecu_a_with_b().build(&[file.source()], &[]);
    let found = with_profiles(&plan, &file.document);
    assert_eq!(
        found,
        [
            (
                4,
                "$dut.rail.aux.min".to_owned(),
                "dut-value-missing".to_owned(),
                Some("ecu_b".to_owned())
            ),
            (
                7,
                "$dut.rail.aux.min".to_owned(),
                "dut-value-missing".to_owned(),
                Some("ecu_b".to_owned())
            ),
            (
                7,
                "$dut.rail.aux.max".to_owned(),
                "dut-value-missing".to_owned(),
                Some("ecu_b".to_owned())
            ),
            (
                8,
                "call g psu=main".to_owned(),
                "call-has-errors".to_owned(),
                None
            ),
        ]
    );
    assert_eq!(
        plan.tests()[0].skip,
        Some(hbs_schema::SkipReason::NotApplicable)
    );
}

/// `std` with the supply's `set` given a default voltage of 50 V: a limit-bound argument a
/// line may leave out.
fn std_with_default_voltage() -> Registry {
    let types: Vec<DeviceType> = std_registry()
        .types()
        .iter()
        .cloned()
        .map(|mut kind| {
            if kind.id.name.as_str() == "supply" {
                for verb in &mut kind.verbs {
                    for param in &mut verb.params {
                        if verb.name.as_str() == "set" && param.name.as_str() == "voltage" {
                            param.required = false;
                            param.default = Some(Value::Quantity(volts(50)));
                        }
                    }
                }
            }
            kind
        })
        .collect();
    match Registry::new(types, UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("{error:?}"),
    }
}

/// FR-FNA-20 (design 7: the plan holds the same limits statically, CHK-7): a limit-bound
/// argument the line leaves to its declared default is held against the limit with that
/// default, on `ROLE.VERB`. Before, only written arguments were held: the 50 V default above
/// `ecu_a`'s 16 V had no finding and the guard refused the run.
/// Catches: the default left out of the static limit check.
#[test]
fn a_declared_default_of_a_limit_bound_argument_is_held_against_the_limit() {
    let file = written("uses supply main\ntest T\n  main.set limit=1A\n", '9');
    let declarations = Declarations {
        registry: std_with_default_voltage(),
        run: dut_ecu_a(),
        listed: Vec::new(),
    };
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(3, "main.set", "limit-exceeded")]
    );
    let DiagnosticData::Limit(note) = &plan.diagnostics()[0].data else {
        panic!("{:?}", plan.diagnostics()[0].data);
    };
    assert_eq!(note.got, volts(50));
    assert_eq!(note.from, "arg:voltage");
    // A written value in the limit is fine, and the default is not used.
    let written_value = written(
        "uses supply main\ntest T\n  main.set voltage=12V limit=1A\n",
        '0',
    );
    let plan = declarations.build(&[written_value.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
}

/// A pack with the code commands `acme.poke@1` (it stimulates, it gives nothing) and
/// `acme.sample@1` (a level in volts), beside the pack `alpha` of `alpha.fan@1` (a level
/// `speed` in `rpm` to observe, [`with_fan`]).
pub(super) fn code_registry() -> Registry {
    let token = |text: &str| Spanned {
        value: text.to_owned(),
        range: ByteRange {
            start: 0,
            end: text.len(),
        },
    };
    let declaration =
        |id: &str, outputs: Vec<CodeOutput>, effects: Vec<EffectClass>| CodeDeclaration {
            id: token(id),
            roles: Vec::new(),
            params: Vec::new(),
            outputs,
            effects,
            host_only: false,
            source: "independent test declaration".into(),
        };
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "acme".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("acme"),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![
                declaration("acme.poke@1", Vec::new(), vec![EffectClass::Stimulate]),
                declaration(
                    "acme.sample@1",
                    vec![CodeOutput {
                        name: name("value"),
                        kind: Some(hbs_catalog::CodeOutputKind::Unit("V".into())),
                        origin: Origin::Measured,
                        class: token("level"),
                    }],
                    Vec::new(),
                ),
            ],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('d')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some(alpha) = parts_two_dimensions().packs.into_iter().next() else {
        panic!("the fixture has the pack alpha");
    };
    Registry::build(
        RegistryParts {
            packs: vec![alpha, pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    )
}

/// `profile` with a role `fan` of the type `alpha.fan` (no limit, no rail).
pub(super) fn with_fan(mut profile: DutProfile) -> DutProfile {
    profile.roles.push(hbs_bench::fixtures::role(
        name("fan"),
        type_name("alpha.fan"),
        Vec::new(),
    ));
    profile
}

/// FR-FNA-17 (design 6.7, section 3.6): a code command declares no confirming reading, so a
/// `never` in a window under its `call` line, or under a call of a group that calls it, gets
/// the flag and the warning `stimulus-unconfirmed`. Before, the code call was taken for a line
/// with nothing unconfirmed and the absence passed without the note.
/// Catches: the flag missing under a code call or under the group that makes it.
///
/// FX-ENG2 (FR judgment D-4): the `never` reads a level of a role. A window line over a `call`,
/// which this test read before, is `source-not-sampled` now.
#[test]
fn a_never_after_a_code_command_is_stimulus_unconfirmed() {
    let file = written(
        "uses alpha.fan fan\ngroup twice\n  call acme.poke\ntest T\n  call acme.poke\n    within 0 s .. 1 s\n      never fan.speed in 1 rpm .. 2 rpm\n  call twice\n    within 0 s .. 1 s\n      never fan.speed in 1 rpm .. 2 rpm\n",
        '1',
    );
    let declarations = Declarations {
        registry: code_registry(),
        run: with_fan(dut_ecu_a()),
        listed: Vec::new(),
    };
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(7, "never", "stimulus-unconfirmed"),
            at(10, "never", "stimulus-unconfirmed")
        ]
    );
    for node in &plan.tests()[0].body {
        let PlanNodeKind::Call(call) = &node.kind else {
            panic!("{node:?}");
        };
        let flagged: Vec<bool> = call
            .windows
            .iter()
            .flat_map(|window| window.entries.iter())
            .map(|entry| match entry {
                WindowEntry::Observer(observer) => observer.stimulus_unconfirmed,
                WindowEntry::Let(_) | WindowEntry::Ordered(_) => false,
            })
            .collect();
        assert_eq!(flagged, [true], "{node:?}");
    }
}
