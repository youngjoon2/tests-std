//! The plan's part of package FX-GEN (judgment 99, D-19 to D-25, GEN-R-19): multi-profile
//! checks of the plan. Each test names its judgment, what it reproduces, and the change it
//! catches.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_bench::{DutProfile, Limit, RoleLimit};
use hbs_catalog::fixtures::{registry_unit_conflict, std_registry};
use hbs_plan::{
    CallOrigin, DutInput, Listed, PlanInput, PlanNodeKind, ProcedureLayers, build, build_run,
    build_with, warn_record_lines,
};
use hbs_schema::fixtures::{amps, name, type_name};
use hbs_schema::{DiagnosticData, Severity};

use super::support::{FileOf, at, binding_of, every_node, line_of, written};

fn volts(value: i128) -> hbs_schema::Quantity {
    hbs_schema::fixtures::volts(value, 0)
}

/// The findings of the first file of `plan` as `(line, kind, severity, profile, english)`.
fn findings(
    plan: &hbs_plan::Plan,
    file: &FileOf,
) -> Vec<(usize, String, Severity, Option<String>, String)> {
    plan.diagnostics()
        .iter()
        .map(|diagnostic| {
            let profile = match &diagnostic.data {
                DiagnosticData::Profile { profile, .. } => Some(profile.as_str().to_owned()),
                _ => None,
            };
            let english = diagnostic
                .translation
                .as_ref()
                .map(|(_, text)| text.to_string())
                .unwrap_or_default();
            (
                line_of(&file.document, diagnostic.range),
                diagnostic.kind.0.to_owned(),
                diagnostic.severity,
                profile,
                english,
            )
        })
        .collect()
}

/// `ecu_b` under the name `name`.
fn ecu_b_named(text: &str) -> DutProfile {
    DutProfile {
        name: name(text),
        ..dut_ecu_b()
    }
}

/// D-19 (GEN-V-01, GEN-V-07): a listed profile is held against its own procedure file, and a
/// group it does not have is `unresolved` on the call with the profile and words that say its
/// procedure file has no group of the name, not that the registry has no such name. The run's
/// profile is told the same way. Catches: the words of the registry (`No available pack` or
/// the kind's phrase) for a missing procedure, and a listed profile without its file.
#[test]
fn a_profile_without_the_procedure_names_itself_and_its_procedure_file() {
    let root = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  call dut.boot psu=main\n",
        'c',
    );
    let own = written("group boot\n  param psu supply\n  psu.off\n", 'd');
    let other = written("group other\n  param psu supply\n  psu.off\n", 'e');
    let run = dut_ecu_a();
    let ecu_b = dut_ecu_b();
    let registry = std_registry();
    let with = |listed_file: Option<usize>| {
        let listed = [Listed::Profile(DutInput {
            profile: &ecu_b,
            procedures: listed_file,
        })];
        build(&PlanInput {
            files: &[root.source(), own.source(), other.source()],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: Some(1),
            }),
            listed: &listed,
        })
    };
    let plan = with(Some(2));
    assert_eq!(
        findings(&plan, &root),
        [(
            4,
            "unresolved".to_owned(),
            Severity::Unresolved,
            Some("ecu_b".to_owned()),
            "DUT profile ecu_b: its procedure file has no group boot.".to_owned(),
        )]
    );
    let plan = with(None);
    assert_eq!(
        findings(&plan, &root)[0].4,
        "DUT profile ecu_b names no procedure file, so it has no group boot."
    );
    // The run's own profile (GEN-V-07: `dut.selftest` on a board without it).
    let selftest = written(
        "uses supply main\ntest T\n  call dut.selftest psu=main\n",
        'f',
    );
    let plan = build(&PlanInput {
        files: &[selftest.source(), own.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &[],
    });
    assert_eq!(
        findings(&plan, &selftest),
        [(
            3,
            "unresolved".to_owned(),
            Severity::Unresolved,
            None,
            "DUT profile ecu_a: its procedure file has no group selftest.".to_owned(),
        )]
    );
}

/// D-20 (GEN-X-02, GEN-R-2, GEN-V-02): a `uses` role the run's profile does not declare is no
/// error when only tests this run skips use it (`duts`, `needs`): the plan runs, and those
/// tests show their skip. A test that applies and uses it keeps `role-undeclared`, and so does
/// a `uses` line no test uses (design 6.9). In a run of several files one file's such role does
/// not stop another file. Catches: `role-undeclared` on the `uses` line whatever the tests.
#[test]
fn a_role_only_skipped_tests_use_does_not_stop_the_run() {
    let registry = std_registry();
    let run = dut_ecu_a();
    // The other board has the role `shell` the run's profile lacks.
    let mut board_x = ecu_b_named("board_x");
    let mut shell = board_x.roles[0].clone();
    shell.name = name("shell");
    shell.type_name = type_name("console");
    shell.needs.clear();
    shell.feeds = None;
    shell.switches = None;
    shell.limits.clear();
    shell.safe = None;
    shell.flash_regions.clear();
    shell.target = None;
    board_x.roles.push(shell);
    let listed = [Listed::Profile(DutInput {
        profile: &board_x,
        procedures: None,
    })];
    let build_of = |file: &FileOf| {
        build(&PlanInput {
            files: &[file.source()],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: None,
            }),
            listed: &listed,
        })
    };
    let mixed = written(
        "uses supply main\nuses console shell\ntest Common\n  main.off\ntest Other board\n  duts board_x\n  shell.send_line text=\"x\"\ntest Feature board\n  needs no_such_feature\n  shell.send_line text=\"y\"\n",
        'a',
    );
    let plan = build_of(&mixed);
    assert_eq!(binding_of(&plan, &mixed.document), []);
    let skips: Vec<Option<hbs_schema::SkipReason>> =
        plan.tests().iter().map(|test| test.skip).collect();
    assert_eq!(
        skips,
        [
            None,
            Some(hbs_schema::SkipReason::NotApplicable),
            Some(hbs_schema::SkipReason::FeatureMissing)
        ]
    );
    assert!(plan.clone().into_runnable().is_ok());
    // A test that applies uses the role: the error stands.
    let used = written(
        "uses supply main\nuses console shell\ntest Common\n  shell.send_line text=\"x\"\n",
        'b',
    );
    assert_eq!(
        binding_of(&build_of(&used), &used.document),
        [at(2, "shell", "role-undeclared")]
    );
    // The file `setup` uses it: it runs with every test.
    let setup = written(
        "uses console shell\nsetup\n  shell.send_line text=\"x\"\ntest Other\n  duts board_x\n  shell.send_line text=\"y\"\n",
        'c',
    );
    assert_eq!(
        binding_of(&build_of(&setup), &setup.document),
        [at(1, "shell", "role-undeclared")]
    );
    // No test uses it (the error corpus of design 6.9).
    let unused = written(
        "uses supply main\nuses console shell\ntest T\n  main.off\n",
        'd',
    );
    assert_eq!(
        binding_of(&build_of(&unused), &unused.document),
        [at(2, "shell", "role-undeclared")]
    );
    // Two files: the first file's skipped-only role does not stop the second file.
    let plain = written("uses supply main\ntest Plain\n  main.off\n", 'e');
    let inputs = [mixed.source(), plain.source()];
    let plan = build_run(&[
        PlanInput {
            files: &inputs[..1],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: None,
            }),
            listed: &listed,
        },
        PlanInput {
            files: &inputs[1..],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: None,
            }),
            listed: &[],
        },
    ]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert!(plan.foreign_diagnostics().is_empty());
    assert!(plan.into_runnable().is_ok());
}

/// D-21 (GEN-X-03, GEN-R-6, GEN-V-03): a listed profile that is not there
/// (`dut-profile-unknown`) or cannot be read (`dut-profile-unreadable`, with the loader's
/// reason) is a warning on its name in the `duts` line that names the profile and the cause;
/// the test still runs on the run's profile, and so do the other tests of the file. Catches:
/// the error of before, which refused the whole file on the profiles that remain.
#[test]
fn a_listed_profile_that_is_not_there_is_a_warning_and_the_tests_run() {
    let file = written(
        "uses supply main\ntest Family\n  duts ecu_a ecu_b ecu_c\n  main.off\ntest Any\n  main.off\n",
        'a',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let listed = [Listed::NotLoaded {
        name: name("ecu_b"),
        reason: hbs_schema::language::LocalizedText {
            english: "duts\\ecu_b.dut.toml: not TOML".to_owned(),
            korean: "duts\\ecu_b.dut.toml: TOML이 아니다".to_owned(),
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
    assert_eq!(
        findings(&plan, &file),
        [
            (
                3,
                "dut-profile-unreadable".to_owned(),
                Severity::Warning,
                None,
                "DUT profile ecu_b: could not read it: duts\\ecu_b.dut.toml: not TOML. The test runs on the other profiles of this line.".to_owned(),
            ),
            (
                3,
                "dut-profile-unknown".to_owned(),
                Severity::Warning,
                None,
                "DUT profile ecu_c: missing (there is no profile of this name). The test runs on the other profiles of this line.".to_owned(),
            ),
        ]
    );
    assert!(plan.tests().iter().all(|test| test.skip.is_none()));
    assert!(plan.into_runnable().is_ok());
}

/// D-22 (GEN-R-4, GEN-V-06, GEN-X-04): the procedure files of an `extends` chain merge by
/// group name: the nearer layer's group of a name wins, a farther layer's other groups stay;
/// and a procedure file's `import` lines take part in its name space, for `dut.<name>` and for
/// the calls of its groups. Catches: a farther layer not seen (`dut.purge` unresolved), the
/// farther layer's `boot` taken over the nearer one, and an imported group called
/// `import-missing` or unresolved.
#[test]
fn procedures_of_a_chain_merge_by_group_name_and_take_their_imports() {
    let root = written(
        "uses supply main\ntest T\n  call dut.boot psu=main\n  call dut.purge psu=main\n  call dut.shutdown psu=main\n",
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
    let registry = std_registry();
    let run = dut_ecu_a();
    let files = [
        root.source(),
        leaf.importing(2),
        common.source(),
        parent.source(),
    ];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &[],
    };
    let plan = build_with(
        &input,
        ProcedureLayers {
            run: &[3],
            listed: &[],
        },
    );
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert!(
        plan.foreign_diagnostics().is_empty(),
        "{:?}",
        plan.foreign_diagnostics()
    );
    let origins: Vec<(String, CallOrigin)> = plan
        .tests()
        .iter()
        .flat_map(|test| every_node(&test.body))
        .filter_map(|node| match &node.kind {
            PlanNodeKind::Call(call) => Some((call.name.as_str().to_owned(), call.origin.clone())),
            _ => None,
        })
        .collect();
    // The plan's files are the test, the leaf's, the imported and the parent's, in that order.
    assert_eq!(
        origins,
        [
            ("dut.boot".to_owned(), CallOrigin::Procedure { file: 1 }),
            ("shutdown".to_owned(), CallOrigin::File { file: 2 }),
            ("dut.purge".to_owned(), CallOrigin::Procedure { file: 3 }),
            ("dut.shutdown".to_owned(), CallOrigin::Procedure { file: 2 }),
        ]
    );
    // Without the chain the parent's `purge` is not there.
    let plan = build(&input);
    assert_eq!(
        binding_of(&plan, &root.document),
        [at(4, "dut.purge", "unresolved")]
    );
    // A listed profile is asked through its own chain too.
    let listed_root = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  call dut.purge psu=main\n",
        'e',
    );
    let ecu_b = dut_ecu_b();
    let listed = [Listed::Profile(DutInput {
        profile: &ecu_b,
        procedures: Some(1),
    })];
    let files = [
        listed_root.source(),
        leaf.importing(2),
        common.source(),
        parent.source(),
    ];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(3),
        }),
        listed: &listed,
    };
    let farther: [&[usize]; 1] = [&[3]];
    let plan = build_with(
        &input,
        ProcedureLayers {
            run: &[],
            listed: &farther,
        },
    );
    assert_eq!(binding_of(&plan, &listed_root.document), []);
    let plan = build(&input);
    assert_eq!(
        binding_of(&plan, &listed_root.document),
        [at(4, "dut.purge", "unresolved")]
    );
}

/// D-23 (GEN-R-3): the roles a test uses are held against every listed profile the test
/// applies to: the role is declared there, of the `uses` line's type, and needs its groups, on
/// the `uses` line's tokens with the profile. A test that does not apply to a listed profile
/// (`needs`) is not held against it. Catches: a check that passes on one profile and a run
/// refused on another, with no finding before the run.
#[test]
fn the_roles_a_test_uses_are_held_against_every_listed_profile() {
    let file = written(
        "uses supply main needs protection\nuses debugger probe\ntest Flash\n  duts ecu_a board_c\n  probe.halt\n  main.off\n",
        'a',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let mut board_c = ecu_b_named("board_c");
    board_c.roles.retain(|role| role.name.as_str() != "probe");
    for role in &mut board_c.roles {
        if role.name.as_str() == "main" {
            role.needs.clear();
        }
    }
    let listed = [Listed::Profile(DutInput {
        profile: &board_c,
        procedures: None,
    })];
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
    let found: Vec<(usize, String, Option<String>)> = findings(&plan, &file)
        .into_iter()
        .map(|(line, kind, _, profile, _)| (line, kind, profile))
        .collect();
    assert_eq!(
        found,
        [
            (1, "group-missing".to_owned(), Some("board_c".to_owned())),
            (2, "role-undeclared".to_owned(), Some("board_c".to_owned())),
        ]
    );
    assert_eq!(
        findings(&plan, &file)[1].4,
        "DUT profile board_c does not declare the role probe."
    );
    // Another type of the role.
    let mut board_d = ecu_b_named("board_c");
    for role in &mut board_d.roles {
        if role.name.as_str() == "probe" {
            role.type_name = type_name("console");
        }
    }
    let listed = [Listed::Profile(DutInput {
        profile: &board_d,
        procedures: None,
    })];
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
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(2, "debugger", "role-type-mismatch")]
    );
    // A test that `needs` a feature the listed profile lacks does not apply to it.
    let scoped = written(
        "uses debugger probe\ntest Flash\n  duts ecu_a board_c\n  needs sleep_mode\n  probe.halt\n",
        'b',
    );
    let mut lacking = board_c.clone();
    lacking.features.clear();
    let listed = [Listed::Profile(DutInput {
        profile: &lacking,
        procedures: None,
    })];
    let plan = build(&PlanInput {
        files: &[scoped.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &listed,
    });
    assert_eq!(binding_of(&plan, &scoped.document), []);
}

/// `ecu_a` whose `main` binds `voltage` to a named limit `bias` (`min` as given, max 3 V) and
/// `current` to `cap` (2 A), with no `feeds`.
fn biased(min: Option<i128>) -> DutProfile {
    let mut profile = dut_ecu_a();
    profile.limits = vec![
        Limit {
            name: name("bias"),
            min: min.map(volts),
            max: volts(3),
        },
        Limit {
            name: name("cap"),
            min: None,
            max: amps(2, 0),
        },
    ];
    for role in &mut profile.roles {
        if role.name.as_str() == "main" {
            role.feeds = None;
            role.limits = vec![
                RoleLimit {
                    kind: name("voltage"),
                    limit: name("bias"),
                },
                RoleLimit {
                    kind: name("current"),
                    limit: name("cap"),
                },
            ];
        }
    }
    profile
}

/// D-25 (GEN-X-10), the plan's part: a negative value of a limit-bound argument is taken only
/// when the DUT limit writes a `min` below zero; otherwise it is `limit-negative` as before.
/// Catches: `limit-negative` on every value below zero.
#[test]
fn a_negative_value_is_taken_only_under_a_minimum_below_zero() {
    let file = written(
        "uses supply main\ntest T\n  main.set voltage=-1V limit=1A\n",
        'a',
    );
    let registry = std_registry();
    let of = |profile: &DutProfile| {
        build(&PlanInput {
            files: &[file.source()],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile,
                procedures: None,
            }),
            listed: &[],
        })
    };
    assert_eq!(binding_of(&of(&biased(Some(-2))), &file.document), []);
    assert_eq!(
        binding_of(&of(&biased(None)), &file.document),
        [at(3, "-1V", "limit-negative")]
    );
    assert_eq!(
        binding_of(&of(&biased(Some(0))), &file.document),
        [at(3, "-1V", "limit-negative")]
    );
}

/// GEN-R-19: a test whose run writes more record lines than the limit given (the record's
/// `MAX_RECORD_LINES`) is warned on its title, counted from below through its `repeat`. A
/// shorter test and a skipped one are not. Catches: no warning, and a count that does not
/// multiply the rounds.
#[test]
fn a_test_that_writes_more_record_lines_than_a_record_holds_is_warned() {
    let file = written(
        "uses supply main\ntest Soak\n  repeat 600\n    main.off\n    wait 1 ms\ntest Short\n  repeat 10\n    main.off\ntest Skipped\n  duts ecu_b\n  repeat 600\n    main.off\n    wait 1 ms\n",
        'a',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let ecu_b = dut_ecu_b();
    let listed = [Listed::Profile(DutInput {
        profile: &ecu_b,
        procedures: None,
    })];
    let mut plan = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &listed,
    });
    warn_record_lines(&mut plan, 1_000);
    let found = findings(&plan, &file);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, 2);
    assert_eq!(found[0].1, "record-lines-exceeded");
    assert_eq!(found[0].2, Severity::Warning);
    assert!(
        found[0].4.contains("at least 1200 record lines"),
        "{}",
        found[0].4
    );
    assert!(plan.clone().into_runnable().is_ok());
    let before = plan.diagnostics().len();
    warn_record_lines(&mut plan, 1_000_000);
    assert_eq!(plan.diagnostics().len(), before);
}

/// D-24 (GEN-V-05 (B)): a unit symbol declared more than once (here by two packs with different
/// meanings; a same-meaning or same-pack repeat is the same fact) is ambiguous where a test
/// writes it, and the words name the packs and say no declaration was taken. Catches: the words of a unit no table
/// has.
#[test]
fn a_unit_of_two_meanings_is_ambiguous_where_it_is_written() {
    let file = written("test T\n  wait 5 rpm\n", 'a');
    let registry = registry_unit_conflict();
    let plan = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    let found = findings(&plan, &file);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].1, "unit-unknown");
    assert!(
        found[0].4.contains("ambiguous")
            && found[0].4.contains("alpha, beta")
            && found[0].4.contains("no declaration of it was taken"),
        "{}",
        found[0].4
    );
}
