//! The skeleton of contract 25 (description document, sections 2, 6, 7, 8 and 11) after the
//! binding package S2-N9a: the one stage stub left (`preflight`, S2-N9b) answers
//! `NotInThisStage` as a value and the marker stands nowhere else; the functions that were
//! stubs answer with their bodies (`build` without a profile or a file, `build_run`,
//! `close_imports`, `complete`); the real bodies of the skeleton (`listed_profiles`,
//! `RunnablePlan::with_images`, the kinds and their severities) do what the document says.

use std::cell::Cell;

use hbs_bench::fixtures::{dut_ecu_a, dut_rig_a};
use hbs_catalog::fixtures::std_registry;
use hbs_plan::fixtures::{plan_s2_flash, runnable_s1_boot, runnable_s2_flash};
use hbs_plan::{
    CandidateKind, Completion, CompletionInput, DutInput, ImageFact, ImageState, ImportSource,
    ImportTarget, Listed, PlanInput, PlanKind, Preflight, PreflightInput, PreflightKind,
    PreflightTarget, Refusal, RoleSafe, RootFile, Selection, SourceFile, build, build_run,
    close_imports, complete, listed_profiles, preflight,
};
use hbs_schema::fixtures::{digest, name, type_id};
use hbs_schema::{AddressRange, Severity};
use hbs_script::fixtures::{
    digest_boot, digest_pair_a, digest_pair_b, digest_power, digest_s2_flash, digest_s3_cycle,
    digest_suite, document_boot, document_pair_a, document_pair_b, document_power,
    document_s2_flash, document_s3_cycle, document_suite, script_boot, script_pair_a,
    script_pair_b, script_s2_flash, script_s3_cycle, script_suite,
};

#[test]
fn build_without_a_profile_binds_the_roles_to_their_types_and_does_not_run() {
    // Plan OD-70 (a): the roles bind to the types their `uses` lines name, the checks that need
    // a profile do not run, and the plan says it has no profile.
    let document = document_s2_flash();
    let script = script_s2_flash();
    let file = digest_s2_flash();
    let registry = std_registry();
    let files = [SourceFile::new(&document, &script, &file)];
    let plan = build(&PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    assert_eq!(plan.profile(), None);
    assert_eq!(plan.files(), [digest_s2_flash()]);
    let roles: Vec<_> = plan
        .roles()
        .iter()
        .map(|role| {
            (
                role.role.clone(),
                role.type_id.clone(),
                role.position.clone(),
            )
        })
        .collect();
    assert_eq!(
        roles,
        [
            (name("main"), type_id("supply", 1), None),
            (name("probe"), type_id("debugger", 1), None)
        ]
    );
    // The debugger's default position `leave` sends nothing.
    assert_eq!(plan.roles()[1].safe, RoleSafe::Nothing);
    // Nothing is found without a profile; a line whose value is `$dut.` has no node (the value
    // is the profile's), the other lines bind.
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    assert_eq!(plan.tests().len(), 1);
    let setup: Vec<u32> = plan.tests()[0]
        .setup
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(setup, [10, 11]);
    assert!(plan.into_runnable().is_err());
}

#[test]
fn build_without_a_file_is_a_plan_of_nothing() {
    let registry = std_registry();
    let profile = dut_ecu_a();
    let plan = build(&PlanInput {
        files: &[],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    assert!(plan.files().is_empty() && plan.scopes().is_empty() && plan.tests().is_empty());
    assert!(plan.diagnostics().is_empty() && plan.roles().is_empty());
    assert_eq!(plan.profile(), Some(&name("ecu_a")));
}

#[test]
fn build_run_holds_the_files_of_every_input_once_and_a_scope_per_test_file() {
    let (first_document, second_document) = (document_pair_a(), document_pair_b());
    let (first_script, second_script) = (script_pair_a(), script_pair_b());
    let (first_digest, second_digest) = (digest_pair_a(), digest_pair_b());
    let registry = std_registry();
    let profile = dut_ecu_a();
    let first = [SourceFile::new(
        &first_document,
        &first_script,
        &first_digest,
    )];
    let second = [SourceFile::new(
        &second_document,
        &second_script,
        &second_digest,
    )];
    let input = |files| PlanInput {
        files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let plan = build_run(&[input(&first), input(&second), input(&first)]);
    assert_eq!(plan.files(), [digest_pair_a(), digest_pair_b()]);
    assert_eq!(plan.profile(), Some(&name("ecu_a")));
    let scopes: Vec<(u32, std::ops::Range<usize>)> = plan
        .scopes()
        .iter()
        .map(|scope| (scope.file, scope.tests.clone()))
        .collect();
    assert_eq!(scopes, [(0, 0..1), (1, 1..3), (0, 3..4)]);
    // The roles are the union, each once.
    let roles: Vec<&str> = plan.roles().iter().map(|role| role.role.as_str()).collect();
    assert_eq!(roles, ["main", "ign", "uart"]);
    assert!(plan.diagnostics().is_empty() && plan.foreign_diagnostics().is_empty());
    // No input is a plan of nothing.
    assert!(build_run(&[]).files().is_empty());
}

#[test]
fn close_imports_reads_the_import_of_the_root_with_the_reader() {
    let document = document_boot();
    let script = script_boot();
    let file = digest_boot();
    let read = Cell::new(0);
    let power = document_power();
    let mut reader = |importing: &str, written: &str| {
        read.set(read.get() + 1);
        assert_eq!(
            (importing, written),
            ("tests/boot.hbt", "../commands/power.hbt")
        );
        ImportSource::File {
            path: "commands/power.hbt".to_owned(),
            bytes: power.as_bytes().to_vec(),
            digest: digest_power(),
        }
    };
    let closure = close_imports(
        RootFile {
            path: "tests/boot.hbt",
            document: &document,
            script: &script,
            digest: &file,
        },
        &mut reader,
    );
    assert_eq!(read.get(), 1, "one import, read once");
    let files = closure.files();
    assert_eq!(files.len(), 2);
    let import_line = script.nodes[0].line;
    assert_eq!(files[0].imports, [(import_line, ImportTarget::File(1))]);
    assert_eq!(files[1].digest, &digest_power());
    assert!(files[1].imports.is_empty());
    assert_eq!(closure.paths(), ["tests/boot.hbt", "commands/power.hbt"]);
    assert_eq!(closure.limit(), None);
}

#[test]
fn complete_answers_with_candidates_not_a_stub() {
    // The caret at the head of the first line of `suite.hbt`, without a profile: the roles of
    // the `uses` lines, in line order.
    let document = document_suite();
    let script = script_suite();
    let file = digest_suite();
    let registry = std_registry();
    let files = [SourceFile::new(&document, &script, &file)];
    let completion = complete(&CompletionInput {
        files: &files,
        file: 0,
        offset: 0,
        pack_groups: &[],
        registry: &registry,
        dut: None,
    });
    let Completion {
        candidates,
        omitted,
    } = completion;
    assert_eq!(omitted, 0);
    let labels: Vec<(&str, CandidateKind)> = candidates
        .iter()
        .map(|candidate| (candidate.label.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        labels,
        [
            ("main", CandidateKind::Role),
            ("ign", CandidateKind::Role),
            ("uart", CandidateKind::Role),
            ("bus", CandidateKind::Role)
        ]
    );
}

#[test]
fn preflight_is_the_stage_stub_as_a_refusal() {
    let registry = std_registry();
    let profile = dut_ecu_a();
    let selection = Selection::default();
    let answer = preflight(
        &runnable_s1_boot(),
        &PreflightInput {
            target: PreflightTarget::Simulated { model: None },
            registry: &registry,
            dut: &profile,
            images: &[],
            selection: &selection,
        },
    );
    assert_eq!(
        answer,
        Preflight {
            refusals: vec![Refusal {
                kind: PreflightKind::NotInThisStage,
                source: None,
                subject: String::new(),
            }],
            notes: Vec::new(),
            selected: Vec::new(),
        }
    );
}

#[test]
fn a_runnable_plan_carries_the_image_facts_it_is_given() {
    let plain = runnable_s2_flash();
    assert!(plain.images().is_empty());
    let facts = vec![
        ImageFact {
            name: name("app"),
            state: ImageState::Present {
                digest: digest('e'),
                segments: vec![AddressRange {
                    first: 0x0800_0000,
                    last: 0x0800_00ff,
                }],
            },
        },
        ImageFact {
            name: name("boot"),
            state: ImageState::Missing,
        },
    ];
    let with = plain.clone().with_images(facts.clone());
    assert_eq!(with.images(), facts.as_slice());
    assert_eq!(with.plan(), &plan_s2_flash());
    // The facts replace any given before.
    let again = with.with_images(Vec::new());
    assert_eq!(again, plain);
}

#[test]
fn listed_profiles_are_the_duts_names_in_file_order_each_once() {
    assert_eq!(
        listed_profiles(&script_s3_cycle()),
        [name("ecu_a"), name("ecu_b")]
    );
    assert_eq!(listed_profiles(&script_suite()), [name("ecu_b")]);
    assert_eq!(
        listed_profiles(&script_boot()),
        [name("ecu_a"), name("ecu_b")]
    );
    // A file without a `duts` line lists no profile.
    assert!(listed_profiles(&script_pair_a()).is_empty());
    // Two lines that name one profile list it once, in the order of the first.
    let text = "uses supply main\ntest A\n  duts ecu_b ecu_a\n  main.on\ntest B\n  duts ecu_a rig_a ecu_b\n  main.off\n";
    let document =
        hbs_text::TextDocument::parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"));
    let script = hbs_script::parse(&document);
    assert_eq!(
        listed_profiles(&script),
        [name("ecu_b"), name("ecu_a"), name("rig_a")]
    );
}

#[test]
fn a_listed_profile_that_was_not_loaded_keeps_its_name_and_reason() {
    // The input carries a profile the loader could not read (plan OD-69 (a)): nothing drops it.
    let profile = dut_rig_a();
    let listed = [
        Listed::Profile(DutInput {
            profile: &profile,
            procedures: None,
        }),
        Listed::NotLoaded {
            name: name("ecu_c"),
            reason: "not found".to_owned(),
        },
    ];
    let Listed::NotLoaded { name: missing, .. } = &listed[1] else {
        panic!("the second entry is the one not loaded");
    };
    assert_eq!(missing, &name("ecu_c"));
    let document = document_s3_cycle();
    let script = script_s3_cycle();
    let file = digest_s3_cycle();
    let files = [SourceFile::new(&document, &script, &file)];
    let registry = std_registry();
    let run = dut_ecu_a();
    // The binding of this file is unchanged by listed profiles its `duts` lines do not name.
    let plain = build(&PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &[],
    });
    let with_listed = build(&PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: None,
        }),
        listed: &listed,
    });
    assert_eq!(plain, with_listed);
}

/// The kinds contract 25 adds to section 6, with their severities, written out from the
/// table of section 4.12 (`not-in-this-stage` left with the stage stubs of the binding,
/// S2-N9a).
const ADDED: [(PlanKind, &str, Severity); 44] = [
    (PlanKind::NeedsWindow, "needs-window", Severity::Error),
    (
        PlanKind::OccursNeedsEvent,
        "occurs-needs-event",
        Severity::Error,
    ),
    (
        PlanKind::WaitUntilEvent,
        "wait-until-event",
        Severity::Error,
    ),
    (PlanKind::HoldOnEvent, "hold-on-event", Severity::Error),
    (PlanKind::NeedsHold, "needs-hold", Severity::Warning),
    (PlanKind::OrderOnWord, "order-on-word", Severity::Error),
    (PlanKind::LetDuplicate, "let-duplicate", Severity::Error),
    (PlanKind::RefUnknown, "ref-unknown", Severity::Error),
    (PlanKind::RefType, "ref-type", Severity::Error),
    (PlanKind::RangeExceeded, "range-exceeded", Severity::Error),
    (PlanKind::PathNeedsRaw, "path-needs-raw", Severity::Error),
    (
        PlanKind::DutValueMissing,
        "dut-value-missing",
        Severity::Error,
    ),
    (
        PlanKind::DutProfileUnknown,
        "dut-profile-unknown",
        Severity::Error,
    ),
    (
        PlanKind::DutProfileUnreadable,
        "dut-profile-unreadable",
        Severity::Error,
    ),
    (PlanKind::FeatureMissing, "feature-missing", Severity::Error),
    (PlanKind::ImportMissing, "import-missing", Severity::Error),
    (PlanKind::ImportCase, "import-case", Severity::Error),
    (PlanKind::ImportPath, "import-path", Severity::Error),
    (
        PlanKind::ImportUnreadable,
        "import-unreadable",
        Severity::Error,
    ),
    (PlanKind::ImportCycle, "import-cycle", Severity::Error),
    (PlanKind::GroupDuplicate, "group-duplicate", Severity::Error),
    (PlanKind::GroupRecursion, "group-recursion", Severity::Error),
    (PlanKind::ExpansionLimit, "expansion-limit", Severity::Error),
    (PlanKind::CallHasErrors, "call-has-errors", Severity::Error),
    (PlanKind::StepInStep, "step-in-step", Severity::Error),
    (PlanKind::RepeatLimit, "repeat-limit", Severity::Error),
    (PlanKind::RoleConflict, "role-conflict", Severity::Error),
    (PlanKind::EnergizeUnset, "energize-unset", Severity::Warning),
    (
        PlanKind::WindowTooShort,
        "window-too-short",
        Severity::Warning,
    ),
    (PlanKind::LeftHeld, "left-held", Severity::Warning),
    (
        PlanKind::StopWithoutStart,
        "stop-without-start",
        Severity::Error,
    ),
    (PlanKind::StartDuplicate, "start-duplicate", Severity::Error),
    (
        PlanKind::UnguardedNotAllowed,
        "unguarded-not-allowed",
        Severity::Error,
    ),
    (PlanKind::VendorAction, "vendor-action", Severity::Hint),
    (
        PlanKind::StimulusUnconfirmed,
        "stimulus-unconfirmed",
        Severity::Warning,
    ),
    (
        PlanKind::SafeWordUnknown,
        "safe-word-unknown",
        Severity::Error,
    ),
    (
        PlanKind::SafeWordMissing,
        "safe-word-missing",
        Severity::Error,
    ),
    (
        PlanKind::SafeOrderUnknown,
        "safe-order-unknown",
        Severity::Error,
    ),
    (
        PlanKind::SafeOrderIncomplete,
        "safe-order-incomplete",
        Severity::Warning,
    ),
    (PlanKind::SourceMismatch, "source-mismatch", Severity::Error),
    (
        PlanKind::TemperatureScales,
        "temperature-scales",
        Severity::Error,
    ),
    (
        PlanKind::RatioOfTemperature,
        "ratio-of-temperature",
        Severity::Error,
    ),
    (
        PlanKind::ToleranceBelowZero,
        "tolerance-below-zero",
        Severity::Error,
    ),
    (
        PlanKind::NotSupportedYet,
        "not-supported-yet",
        Severity::Error,
    ),
];

#[test]
fn the_kinds_of_contract_25_have_their_names_and_severities() {
    for (kind, spelling, severity) in ADDED {
        assert_eq!(kind.as_str(), spelling, "{kind:?}");
        assert_eq!(kind.severity(), severity, "{kind:?}");
    }
    // No spelling is shared with a kind of section 6 or with another added kind.
    let mut names: Vec<&str> = ADDED.iter().map(|(_, spelling, _)| *spelling).collect();
    names.extend(crate::kind::KINDS.iter().map(|(_, spelling)| *spelling));
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    // `not-supported-yet` is in both lists.
    assert_eq!(names.len(), count - 1);
    // The stage-1 kinds keep the severities of section 6.
    for (kind, _) in crate::kind::KINDS {
        assert_eq!(kind.severity(), crate::kind::severity(kind), "{kind:?}");
    }
}

/// The source files of the crate, with the stage stub's marker where section 11 says: after
/// S2-N9a only `preflight` (S2-N9b) is a stub.
#[test]
fn the_stage_stub_stands_only_where_the_document_says() {
    const MARKER: &str = "NotInThisStage";
    let with_stub = [("preflight.rs", include_str!("../../src/preflight.rs"))];
    let without = [
        ("lib.rs", include_str!("../../src/lib.rs")),
        ("action.rs", include_str!("../../src/action.rs")),
        ("bind.rs", include_str!("../../src/bind.rs")),
        ("build.rs", include_str!("../../src/build.rs")),
        ("closure.rs", include_str!("../../src/closure.rs")),
        ("complete.rs", include_str!("../../src/complete.rs")),
        ("expand.rs", include_str!("../../src/expand.rs")),
        ("head.rs", include_str!("../../src/head.rs")),
        ("input.rs", include_str!("../../src/input.rs")),
        ("kind.rs", include_str!("../../src/kind.rs")),
        ("limits.rs", include_str!("../../src/limits.rs")),
        ("node.rs", include_str!("../../src/node.rs")),
        ("observe.rs", include_str!("../../src/observe.rs")),
        ("plan.rs", include_str!("../../src/plan.rs")),
        ("render.rs", include_str!("../../src/render.rs")),
        ("roles.rs", include_str!("../../src/roles.rs")),
        ("value.rs", include_str!("../../src/value.rs")),
        ("fixtures/mod.rs", include_str!("../../src/fixtures/mod.rs")),
        (
            "fixtures/completion.rs",
            include_str!("../../src/fixtures/completion.rs"),
        ),
        (
            "fixtures/forms.rs",
            include_str!("../../src/fixtures/forms.rs"),
        ),
        (
            "fixtures/parts.rs",
            include_str!("../../src/fixtures/parts.rs"),
        ),
        (
            "fixtures/scenarios.rs",
            include_str!("../../src/fixtures/scenarios.rs"),
        ),
        (
            "fixtures/shapes.rs",
            include_str!("../../src/fixtures/shapes.rs"),
        ),
        (
            "fixtures/stage2.rs",
            include_str!("../../src/fixtures/stage2.rs"),
        ),
    ];
    for (file, text) in with_stub {
        assert!(text.contains(MARKER), "{file}");
    }
    for (file, text) in without {
        assert!(!text.contains(MARKER), "{file}");
    }
}
