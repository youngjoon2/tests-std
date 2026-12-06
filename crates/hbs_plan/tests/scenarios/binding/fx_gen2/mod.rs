//! The plan's part of package FX-GEN2: the selection of a run reaches the binding (judgment
//! D-20), the input of a test file is put together by one function (`assemble`, FX-GEN-W
//! request 1), the reason of a listed profile that could not be read is said in both languages
//! (FX-GEN-W request 2), and a finding about a listed profile's value names that profile
//! (FX-DOC1 request 6b). Each test names the change it catches.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_bench::{DutProfile, Rail};
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    DutInput, FileOrigin, Listed, ListedSource, PlanInput, ProcedureLayers, ProfileProcedures,
    Selection, assemble, build_assembled, build_run_selected, build_with,
};
use hbs_schema::fixtures::name;
use hbs_schema::language::{Language, LocalizedText};

use super::support::{binding_of, written};

/// A file whose `Aux only` test uses the role `aux`, which `ecu_a` does not declare, beside a
/// common test, and a role `spare` that no test uses (design 6.9: an error whatever is chosen).
const CHOSEN: &str = "uses supply main\nuses supply aux\nuses supply spare\n\ntest Common\n  id common\n  tags quick\n  main.off\n\ntest Aux only\n  aux.off\n";

fn selection(tests: &[&str], tags: &[&str]) -> Selection {
    Selection {
        tests: tests.iter().map(|test| (*test).to_owned()).collect(),
        tags: tags.iter().map(|tag| name(tag)).collect(),
    }
}

/// Judgment D-20, the selection's part: a role only a test the selection leaves out uses is no
/// error, by title, by `id` or by tag, and that test is not shown as skipped. A role the chosen
/// test uses, and one no test uses, stay errors. Catches: the selection not reaching the plan
/// (`role-undeclared` on `aux` under `--test Common`), an unchosen test shown skipped, and a
/// selection that clears the error of a role nothing uses.
#[test]
fn a_role_only_tests_the_selection_leaves_out_use_is_no_error() {
    let file = written(CHOSEN, 'a');
    let registry = std_registry();
    let run = dut_ecu_a();
    let input = PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &[],
    };
    let plan_of = |chosen: &Selection| {
        build_run_selected(
            std::slice::from_ref(&input),
            &[ProcedureLayers::default()],
            chosen,
        )
    };
    let both = [
        (2, "aux".to_owned(), "role-undeclared".to_owned()),
        (3, "spare".to_owned(), "role-undeclared".to_owned()),
    ];
    let spare = [(3, "spare".to_owned(), "role-undeclared".to_owned())];
    for (chosen, said) in [
        (Selection::default(), &both[..]),
        (selection(&["Common"], &[]), &spare[..]),
        (selection(&["common"], &[]), &spare[..]),
        (selection(&[], &["quick"]), &spare[..]),
        (selection(&["Aux only"], &[]), &both[..]),
    ] {
        let plan = plan_of(&chosen);
        assert_eq!(binding_of(&plan, &file.document), said, "{chosen:?}");
        assert!(
            plan.tests().iter().all(|test| test.skip.is_none()),
            "{chosen:?}"
        );
        assert_eq!(plan.tests().len(), 2, "{chosen:?}");
    }
    // The selection is the one `selected_tests` applies at run time.
    let plan = plan_of(&selection(&["Common"], &[]));
    assert_eq!(
        hbs_plan::selected_tests(&plan, &selection(&["Common"], &[])),
        [0]
    );
}

/// `ecu_b` with the maximum of its rail `vbat` at `max` volts.
fn ecu_b_with_max(max: i128) -> DutProfile {
    let mut profile = dut_ecu_b();
    profile.rails = profile
        .rails
        .into_iter()
        .map(|rail| Rail {
            max: hbs_schema::fixtures::volts(max, 0),
            ..rail
        })
        .collect();
    profile
}

/// FX-DOC1 request 6b: a finding about a value of a listed profile (`limit-exceeded`) names that
/// profile in its words, in both languages; its data is the same `Profile` as before. Catches:
/// the kind's own sentence alone, which does not say whose value it is.
#[test]
fn a_finding_about_a_listed_profiles_value_names_the_profile() {
    let file = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  main.set voltage=$dut.rail.vbat.nominal limit=1A\n",
        'b',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let listed_profile = ecu_b_with_max(20);
    let listed = [Listed::Profile(DutInput {
        profile: &listed_profile,
        procedures: None,
    })];
    let plan = hbs_plan::build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &listed,
    });
    let [found] = plan.diagnostics() else {
        panic!("{:?}", plan.diagnostics());
    };
    assert_eq!(found.kind.0, "limit-exceeded");
    assert!(
        matches!(&found.data, hbs_schema::DiagnosticData::Profile { profile, limit: Some(_) } if profile.as_str() == "ecu_b")
    );
    let english = found
        .translation
        .as_ref()
        .map(|(_, text)| text.to_string())
        .unwrap_or_default();
    assert!(english.starts_with("DUT profile ecu_b: "), "{english}");
    assert!(
        found.message.starts_with("DUT 프로필 `ecu_b`: "),
        "{}",
        found.message
    );
    // The rest is the kind's own sentence.
    assert!(english.len() > "DUT profile ecu_b: ".len(), "{english}");
}

/// FX-GEN-W request 2: a listed profile that could not be read, given to `assemble` with its
/// reason in both languages, is said with the reason in each language in the plan's sentence
/// of that language; the `Listed::NotLoaded` entry holds the reason in both languages
/// (FX-CLEAN; before, its English alone). Catches: the English reason inside the Korean
/// sentence (the one text of before).
#[test]
fn the_reason_of_an_unreadable_listed_profile_is_said_in_each_language() {
    let file = written(
        "uses supply main\ntest Family\n  duts ecu_a ecu_b\n  main.off\n",
        'c',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let reason = LocalizedText {
        english: "duts\\ecu_b.dut.toml: invalid TOML".to_owned(),
        korean: "duts\\ecu_b.dut.toml: TOML이 아니다".to_owned(),
    };
    let assembled = assemble(
        &[file.source()],
        Some(ProfileProcedures {
            profile: &run,
            layers: &[],
        }),
        |_| ListedSource::Unreadable(&reason),
        &registry,
        &[],
        |_| unreachable!("no group is offered"),
    )
    .unwrap();
    assert!(matches!(
        assembled.listed(),
        [Listed::NotLoaded { reason: held, .. }] if *held == reason
    ));
    let plan = build_assembled(&[assembled], &Selection::default());
    let [found] = plan.diagnostics() else {
        panic!("{:?}", plan.diagnostics());
    };
    assert_eq!(found.kind.0, "dut-profile-unreadable");
    assert_eq!(
        found.translation.as_ref().map(|(language, text)| (*language, text.to_string())),
        Some((
            Language::English,
            "DUT profile ecu_b: could not read it: duts\\ecu_b.dut.toml: invalid TOML. The test runs on the other profiles of this line.".to_owned()
        ))
    );
    assert_eq!(
        found.message,
        "DUT 프로필 `ecu_b`을 읽지 못했다: duts\\ecu_b.dut.toml: TOML이 아니다. 이 테스트는 이 줄의 다른 프로필로 돈다."
    );
    assert!(plan.into_runnable().is_ok());
}

/// FX-GEN-W request 1: `assemble` puts the input of a test file together in the order of
/// `hbs_cli.md` 20.4 A10 (the closure, the run's procedure files by layer with their imports,
/// each listed profile's, the reached pack group files), with the imports of each layer counted
/// from where it stands, the `Listed` entries in the order of the `duts` names (a missing one
/// left out, an unreadable one with its reason) and the procedure layers; the plan it gives is
/// the plan of the same input placed by hand. Catches: a layer's imports not rebased, the
/// nearer layer not first, a missing profile given an entry, a listed profile's files searched
/// for pack groups.
#[test]
fn assemble_places_the_files_of_an_input_as_the_loader_does() {
    let root = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b ecu_c ecu_d\n  call dut.boot psu=main\n  call dut.purge psu=main\n",
        'a',
    );
    let leaf = written(
        "import 'common.hbt'\ngroup boot\n  param psu supply\n  psu.set voltage=12V limit=1A\n  call shutdown psu=psu\n",
        'b',
    );
    let common = written("group shutdown\n  param psu supply\n  psu.off\n", 'c');
    let parent = written(
        "group boot\n  param psu supply\n  psu.off\ngroup purge\n  param psu supply\n  psu.off\n",
        'd',
    );
    let listed_boot = written(
        "group boot\n  param psu supply\n  psu.off\ngroup purge\n  param psu supply\n  psu.off\n",
        'e',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let ecu_b = dut_ecu_b();
    // The run's layers: the leaf's procedure file importing `common` (index 1 of its layer),
    // then the parent's.
    let run_layers = vec![
        vec![leaf.importing(1), common.source()],
        vec![parent.source()],
    ];
    let listed_layers = vec![vec![listed_boot.source()]];
    let unreadable = hbs_schema::human_text!("not read", "읽지 못함");
    let closure = [root.source()];
    let assembled = assemble(
        &closure,
        Some(ProfileProcedures {
            profile: &run,
            layers: &run_layers,
        }),
        |named| match named.as_str() {
            "ecu_b" => ListedSource::Profile(ProfileProcedures {
                profile: &ecu_b,
                layers: &listed_layers,
            }),
            "ecu_c" => ListedSource::Missing,
            _ => ListedSource::Unreadable(&unreadable),
        },
        &registry,
        &[],
        |_| unreachable!("no group is offered"),
    )
    .unwrap();
    assert_eq!(
        assembled.origins(),
        [
            FileOrigin::Closure(0),
            FileOrigin::Run { layer: 0, file: 0 },
            FileOrigin::Run { layer: 0, file: 1 },
            FileOrigin::Run { layer: 1, file: 0 },
            FileOrigin::Listed {
                entry: 0,
                layer: 0,
                file: 0
            },
        ]
    );
    assert_eq!(assembled.reaching(), 4);
    // The leaf's import is rebased to where `common` stands in the input.
    assert_eq!(
        assembled.files()[1]
            .imports
            .first()
            .map(|(_, target)| target.clone()),
        Some(hbs_plan::ImportTarget::File(2))
    );
    let names: Vec<&str> = assembled
        .listed()
        .iter()
        .map(|entry| entry.name().as_str())
        .collect();
    assert_eq!(names, ["ecu_b", "ecu_d"]);
    assert!(matches!(
        &assembled.listed()[1],
        Listed::NotLoaded { reason, .. } if *reason == unreadable
    ));
    let by_hand_files = [
        root.source(),
        leaf.importing(2),
        common.source(),
        parent.source(),
        listed_boot.source(),
    ];
    let by_hand_listed = [
        Listed::Profile(DutInput {
            profile: &ecu_b,
            procedures: Some(4),
        }),
        Listed::NotLoaded {
            name: name("ecu_d"),
            reason: unreadable.clone(),
        },
    ];
    let by_hand = build_with(
        &PlanInput {
            files: &by_hand_files,
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: Some(1),
            }),
            listed: &by_hand_listed,
        },
        ProcedureLayers {
            run: &[3],
            listed: &[&[], &[]],
        },
    );
    let plan = build_assembled(&[assembled], &Selection::default());
    assert_eq!(plan, by_hand);
    assert!(
        plan.diagnostics()
            .iter()
            .any(|found| found.kind.0 == "dut-profile-unknown")
    );
}
