//! The static checks of contract 25 (description document, 4.13) and their data, each against
//! a second hand form: the `.diag` bytes against the hand table of findings, the check files
//! and the corpus against the parser, `boot.messages` against design 6.9, the check profiles
//! against their files, and the stage-2 twins of the stage-1 plan fixtures against the rules
//! that make them differ. And `build` against them (S2-N9b, 4.13.6): every pass file binds
//! without a finding and runs, every fail file gives its `.diag`, the corpus gives its `.diag`
//! and the words of `boot.messages`, and `call-output-unavailable` is a code command's alone.

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_std, std_registry};
use hbs_plan::fixtures::{
    CheckProfile, CorpusFile, TEXT_DUT_CHECK_ORDER, TEXT_DUT_CHECK_ROLES,
    TEXT_ERRORS_BOOT_MESSAGES, check_cases, dut_check_order, dut_check_roles, error_corpus,
    plan_fail_current, plan_fail_current_s2, plan_fail_teardown, plan_fail_teardown_s2,
    plan_foreign_setpoint, plan_foreign_setpoint_s2, plan_pass, plan_pass_s2, plan_sim_lost,
    plan_sim_lost_s2, runnable_fail_current_s2, runnable_fail_teardown_s2,
    runnable_foreign_setpoint_s2, runnable_pass_s2, runnable_sim_lost_s2,
};
use hbs_plan::{
    DutInput, Listed, ObserveMode, ObservedSource, Observer, Plan, PlanInput, PlanKind, PlanNode,
    PlanNodeKind, PlanTest, PlanTestExpr, RunnablePlan, SourceFile, WindowEntry, build,
};
use hbs_schema::fixtures::digest;
use hbs_schema::{Diagnostic, DiagnosticData, EffectClass, Layer, Name, Nanos, Severity};
use hbs_script::fixtures::{ERRORS_BOOT_SCRIPT_DIAG, ERRORS_CYCLE_SCRIPT_DIAG, TEXT_ERRORS_CYCLE};
use hbs_script::{CompareOp, parse};
use hbs_text::{ByteRange, TextDocument};

/// The checks of the description document, 4.13, in the order of its table.
const CHECKS: [PlanKind; 35] = [
    PlanKind::Unresolved,
    PlanKind::ArgUnknown,
    PlanKind::ArgDuplicate,
    PlanKind::ArgMissing,
    PlanKind::PrimaryUndeclared,
    PlanKind::ValueType,
    PlanKind::UnitMissing,
    PlanKind::UnitUnknown,
    PlanKind::DimensionMismatch,
    PlanKind::PathNeedsRaw,
    PlanKind::RefUnknown,
    PlanKind::RefType,
    PlanKind::OrderOnWord,
    PlanKind::RangeExceeded,
    PlanKind::LimitExceeded,
    PlanKind::LimitNegative,
    PlanKind::LimitUnbound,
    PlanKind::EnergizeUnset,
    PlanKind::RoleUndeclared,
    PlanKind::RoleTypeMismatch,
    PlanKind::RoleDuplicate,
    PlanKind::RoleUnknown,
    PlanKind::GroupMissing,
    PlanKind::FeatureMissing,
    PlanKind::EqNeedsTolerance,
    PlanKind::WindowTooShort,
    PlanKind::StopWithoutStart,
    PlanKind::StartDuplicate,
    PlanKind::LeftHeld,
    PlanKind::UnguardedNotAllowed,
    PlanKind::StimulusUnconfirmed,
    PlanKind::SafeWordUnknown,
    PlanKind::SafeWordMissing,
    PlanKind::SafeOrderUnknown,
    PlanKind::SafeOrderIncomplete,
];

/// The diagnostics in the `hbs-diag 1` form of `hbs_script.md` 12.1.
fn diag_text(file: &str, document: &TextDocument, diagnostics: &[Diagnostic]) -> String {
    let mut text = String::from("hbs-diag 1\n");
    for diagnostic in diagnostics {
        let Some(position) = document.position(diagnostic.range.start) else {
            panic!("{file}: {:?} starts off a character", diagnostic.range);
        };
        text.push_str(&format!(
            "{}:{} {} {} {} {}..{}\n",
            position.line,
            position.column,
            diagnostic.severity.as_str(),
            diagnostic.layer.as_str(),
            diagnostic.kind.0,
            diagnostic.range.start,
            diagnostic.range.end,
        ));
    }
    text
}

fn corpus(file: &str) -> CorpusFile {
    let found = error_corpus()
        .into_iter()
        .find(|corpus| corpus.file == file);
    match found {
        Some(corpus) => corpus,
        None => panic!("the corpus has no file {file}"),
    }
}

#[test]
fn there_is_one_case_per_check_in_the_order_of_the_table() {
    let cases = check_cases();
    let kinds: Vec<PlanKind> = cases.iter().map(|case| case.kind).collect();
    assert_eq!(kinds, CHECKS);
    for case in &cases {
        assert_eq!(case.stem, case.kind.as_str().replace('-', "_"));
    }
}

#[test]
fn every_check_file_is_lf_text_whose_first_line_names_its_check() {
    for case in check_cases() {
        let kind = case.kind.as_str();
        for (text, which) in [(case.pass, "통과"), (case.fail, "실패")] {
            assert!(!text.contains('\r'), "{}: {which} holds a CR", case.stem);
            assert!(
                !text.starts_with('\u{feff}'),
                "{}: {which} has a BOM",
                case.stem
            );
            assert!(
                text.ends_with('\n'),
                "{}: {which} ends without LF",
                case.stem
            );
            let head = format!("# 정적 검사 `{kind}`의 {which} 파일");
            assert_eq!(text.lines().next(), Some(head.as_str()), "{}", case.stem);
        }
        assert!(case.diag.starts_with("hbs-diag 1\n"), "{}", case.stem);
        assert!(
            case.diag.ends_with('\n') && !case.diag.contains('\r'),
            "{}",
            case.stem
        );
    }
}

#[test]
fn no_check_file_has_a_finding_of_the_script_layers() {
    for case in check_cases() {
        for (document, which) in [
            (case.pass_document(), "pass"),
            (case.fail_document(), "fail"),
        ] {
            assert_eq!(
                parse(&document).diagnostics,
                Vec::new(),
                "{}_{which}",
                case.stem
            );
        }
    }
}

#[test]
fn every_fail_diag_is_the_hand_table_counted_in_bytes() {
    for case in check_cases() {
        let document = case.fail_document();
        let diagnostics = case.fail_diagnostics();
        assert!(
            diagnostics
                .windows(2)
                .all(|pair| pair[0].range.start <= pair[1].range.start),
            "{}: the table is not in range order",
            case.stem
        );
        assert_eq!(
            case.diag,
            diag_text(case.stem, &document, &diagnostics),
            "{}",
            case.stem
        );
    }
}

/// A fail file holds the one place that fails and nothing else that could: every finding is of
/// the case's kind, with that kind's severity in the table of 4.12, at one range.
#[test]
fn the_findings_of_a_fail_file_are_of_its_check_at_one_place() {
    for case in check_cases() {
        let diagnostics = case.fail_diagnostics();
        let Some(first) = diagnostics.first() else {
            panic!("{}: the fail file gives no finding", case.stem);
        };
        for diagnostic in &diagnostics {
            assert_eq!(diagnostic.kind.0, case.kind.as_str(), "{}", case.stem);
            assert_eq!(diagnostic.severity, case.kind.severity(), "{}", case.stem);
            assert_eq!(diagnostic.layer, Layer::Binding, "{}", case.stem);
            assert_eq!(diagnostic.range, first.range, "{}", case.stem);
        }
    }
}

/// Inputs of `build` for one file: the parsed script and a placeholder digest.
fn built(document: &TextDocument, registry: &Registry, profile: &DutProfile) -> Plan {
    built_with(document, registry, profile, &[])
}

/// The same with the listed profiles `listed`.
fn built_with(
    document: &TextDocument,
    registry: &Registry,
    profile: &DutProfile,
    listed: &[DutProfile],
) -> Plan {
    let script = parse(document);
    let cited = digest('c');
    let listed: Vec<Listed<'_>> = listed
        .iter()
        .map(|profile| {
            Listed::Profile(DutInput {
                profile,
                procedures: None,
            })
        })
        .collect();
    build(&PlanInput {
        files: &[SourceFile::new(document, &script, &cited)],
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile,
            procedures: None,
        }),
        listed: &listed,
    })
}

/// The listed profiles of a case or a corpus file.
fn listed_of(listed: &[CheckProfile]) -> Vec<DutProfile> {
    listed.iter().map(|profile| profile.profile()).collect()
}

/// Annex A 4.6 item 3: every pass file binds without a finding and runs; every fail file
/// gives exactly its `.diag` (kind, range, severity, layer and data of each finding, in order).
/// Catches: a check that does not stand (the fail file gives nothing), one that stands where it
/// should not (the pass file), another range, severity or data, a second finding on the line.
#[test]
fn every_case_binds_to_its_findings() {
    let registry = std_registry();
    for case in check_cases() {
        let listed = listed_of(case.listed);
        let pass = built_with(
            &case.pass_document(),
            &registry,
            &case.pass_profile.profile(),
            &listed,
        );
        assert!(
            pass.diagnostics().is_empty() && pass.foreign_diagnostics().is_empty(),
            "{}_pass: {:?}",
            case.stem,
            pass.diagnostics()
        );
        assert!(pass.into_runnable().is_ok(), "{}_pass runs", case.stem);
        let fail = built_with(
            &case.fail_document(),
            &registry,
            &case.fail_profile.profile(),
            &listed,
        );
        assert_eq!(
            fail.diagnostics(),
            case.fail_diagnostics(),
            "{}_fail",
            case.stem
        );
        let refusing = matches!(case.kind.severity(), Severity::Error | Severity::Unresolved);
        assert_eq!(
            fail.into_runnable().is_err(),
            refusing,
            "{}_fail: runs exactly when its finding is no error",
            case.stem
        );
    }
}

/// The corpus files give their `.diag`: the script's lines and the binding's (4.13.3).
/// Catches: a binding line of the corpus missing or another one added (the four lines outside
/// design 6.9 included), another order of two findings.
#[test]
fn every_corpus_file_binds_to_its_diag() {
    let registry = std_registry();
    for file in error_corpus() {
        let document = file.document();
        let plan = built_with(
            &document,
            &registry,
            &file.profile.profile(),
            &listed_of(file.listed),
        );
        assert_eq!(plan.diagnostics(), file.diagnostics(), "{}", file.file);
        assert!(plan.foreign_diagnostics().is_empty(), "{}", file.file);
        assert_eq!(
            diag_text(file.file, &document, plan.diagnostics()),
            file.diag
        );
    }
}

/// The words of the nine lines of design 6.9 are the messages of the corpus's findings, as
/// `boot.messages` holds them (S2-C decisions 31 item 3 and 42): the six of the binding, and
/// the three of the script (`tab-in-line`, `orphan-indent`, and `window-not-attached`, which
/// names the line above the window, `ign.close`). Before judgment D-27 there were ten: the
/// seventh of the binding was `cycle.hbt`'s `dut-value-missing` for `ecu_b`, which has no
/// finding now that `ecu_b` inherits `alive_id`.
/// Catches: a sentence of another form, a name or value of the line left out or wrong (the
/// type and argument, the unit and its name, the hold of two effective periods, the escape,
/// the line above the window).
#[test]
fn the_corpus_findings_say_the_words_of_boot_messages() {
    let registry = std_registry();
    let Some(body) = TEXT_ERRORS_BOOT_MESSAGES.strip_prefix("hbs-messages 2\n") else {
        panic!("boot.messages does not start with its version line");
    };
    let mut checked = Vec::new();
    for line in body.lines() {
        let Some((place, rest)) = line.split_once(' ') else {
            panic!("`{line}` has no head");
        };
        let Some((head, message)) = rest.split_once(' ') else {
            panic!("`{line}` has no message");
        };
        let mut parts = place.split(':');
        let (Some(file), Some(row), Some(column)) = (parts.next(), parts.next(), parts.next())
        else {
            panic!("`{place}` is not <file>:<line>:<column>");
        };
        let corpus = corpus(file);
        let document = corpus.document();
        let plan = built_with(
            &document,
            &registry,
            &corpus.profile.profile(),
            &listed_of(corpus.listed),
        );
        let found: Vec<&Diagnostic> = plan
            .diagnostics()
            .iter()
            .filter(|diagnostic| {
                let position = document.position(diagnostic.range.start);
                let printed = if diagnostic.severity == Severity::Unresolved {
                    "unresolved".to_owned()
                } else {
                    format!("{}[{}]", diagnostic.severity.as_str(), diagnostic.kind.0)
                };
                position.is_some_and(|position| {
                    position.line.to_string() == row && position.column.to_string() == column
                }) && printed == head
            })
            .collect();
        let [finding] = found.as_slice() else {
            panic!("`{line}`: {} findings stand there", found.len());
        };
        assert_eq!(
            finding.message_in(hbs_schema::language::Language::Korean),
            message,
            "{line}"
        );
        checked.push(finding.kind.0);
    }
    assert_eq!(checked, MESSAGED);
}

/// `PlanKind::CallOutputUnavailable` stays for code commands only (annex A 4.6 item 9, 4.9): no
/// check file, corpus file or scenario of this contract gives it, and a code command as the
/// source of a condition or of a `let` gives it on its line.
/// Catches: a form that falls back to `call-output-unavailable`, a code command that binds.
#[test]
fn not_supported_yet_is_a_code_command_s_alone() {
    let registry = std_registry();
    let never = |plan: &Plan, what: &str| {
        let all = plan
            .diagnostics()
            .iter()
            .chain(plan.foreign_diagnostics().iter().map(|(_, found)| found));
        for found in all {
            assert_ne!(
                found.kind.0,
                PlanKind::CallOutputUnavailable.as_str(),
                "{what}"
            );
        }
    };
    for case in check_cases() {
        let listed = listed_of(case.listed);
        for (document, profile, which) in [
            (case.pass_document(), case.pass_profile, "pass"),
            (case.fail_document(), case.fail_profile, "fail"),
        ] {
            let plan = built_with(&document, &registry, &profile.profile(), &listed);
            never(&plan, &format!("{}_{which}", case.stem));
        }
    }
    for file in error_corpus() {
        let plan = built_with(
            &file.document(),
            &registry,
            &file.profile.profile(),
            &listed_of(file.listed),
        );
        never(&plan, file.file);
    }
    let text =
        "uses supply main\ntest Code\n  expect call checksum == 3\n  let sum = call checksum\n";
    let document = match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("{error:?}"),
    };
    let plan = built(&document, &registry, &CheckProfile::EcuA.profile());
    let found: Vec<(&str, Option<&str>)> = plan
        .diagnostics()
        .iter()
        .map(|found| (found.kind.0, document.text(found.range)))
        .collect();
    assert_eq!(
        found,
        [
            ("call-output-unavailable", Some("expect call checksum == 3")),
            ("call-output-unavailable", Some("let sum = call checksum")),
        ]
    );
}

/// The flags of the `never` observers in the windows of a plan's test bodies, in line order.
fn never_flags(plan: &Plan) -> Vec<bool> {
    let mut flags = Vec::new();
    for test in plan.tests() {
        for node in &test.body {
            let PlanNodeKind::Invoke(invoke) = &node.kind else {
                continue;
            };
            for window in &invoke.windows {
                for entry in &window.entries {
                    if let WindowEntry::Observer(observer) = entry
                        && observer.mode == ObserveMode::Never
                    {
                        flags.push(observer.stimulus_unconfirmed);
                    }
                }
            }
        }
    }
    flags
}

/// The binding sets the flag the check reads (description document, 3.6; S2-C decisions 39
/// item 1): the pass file's `main.on` is confirmed by `output`, which rests on no group; the
/// fail file's `uart.send_line` declares no confirming reading, and its `never` has the
/// warning with the flag.
#[test]
fn the_stimulus_of_the_pass_file_is_confirmed_and_that_of_the_fail_file_is_not() {
    let registry = std_registry();
    let cases = check_cases();
    let Some(case) = cases
        .iter()
        .find(|case| case.kind == PlanKind::StimulusUnconfirmed)
    else {
        panic!("no case stimulus_unconfirmed");
    };
    let pass = built(
        &case.pass_document(),
        &registry,
        &case.pass_profile.profile(),
    );
    assert!(pass.diagnostics().is_empty(), "{:?}", pass.diagnostics());
    assert_eq!(never_flags(&pass), [false]);
    let fail = built(
        &case.fail_document(),
        &registry,
        &case.fail_profile.profile(),
    );
    assert_eq!(fail.diagnostics(), case.fail_diagnostics());
    assert_eq!(never_flags(&fail), [true]);
}

#[test]
fn the_cases_are_bound_with_the_profiles_their_lines_need() {
    for case in check_cases() {
        let expected_listed: &[CheckProfile] = if case.kind == PlanKind::FeatureMissing {
            &[CheckProfile::EcuB]
        } else {
            &[]
        };
        assert_eq!(case.listed, expected_listed, "{}", case.stem);
        for (text, profile) in [
            (case.pass, case.pass_profile),
            (case.fail, case.fail_profile),
        ] {
            let profile = profile.profile();
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("uses ") else {
                    continue;
                };
                let Some((_, role)) = rest.split_once(' ') else {
                    panic!("{}: `{line}` names no role", case.stem);
                };
                let declared = profile
                    .roles
                    .iter()
                    .any(|found| found.name.as_str() == role);
                let undeclared_on_purpose = case.kind == PlanKind::RoleUndeclared && role == "aux";
                assert!(
                    declared || undeclared_on_purpose,
                    "{}: {} has no role {role}",
                    case.stem,
                    profile.name.as_str()
                );
            }
        }
    }
}

#[test]
fn every_corpus_diag_is_the_hand_table_counted_in_bytes() {
    for file in error_corpus() {
        let document = file.document();
        let diagnostics = file.diagnostics();
        assert!(
            diagnostics
                .windows(2)
                .all(|pair| pair[0].range.start <= pair[1].range.start),
            "{}: the table is not in range order",
            file.file
        );
        assert_eq!(
            file.diag,
            diag_text(file.file, &document, &diagnostics),
            "{}",
            file.file
        );
    }
}

/// The lines of layers `syntax` and `structure` are contract 22's (`hbs_script.md` 27.4), and
/// the parser of contract 22 gives exactly them.
#[test]
fn the_script_lines_of_the_corpus_are_contract_22s_and_the_parser_gives_them() {
    for (file, script_diag) in [
        ("boot.hbt", ERRORS_BOOT_SCRIPT_DIAG),
        ("cycle.hbt", ERRORS_CYCLE_SCRIPT_DIAG),
    ] {
        let corpus = corpus(file);
        let document = corpus.document();
        let script_lines: Vec<Diagnostic> = corpus
            .diagnostics()
            .into_iter()
            .filter(|diagnostic| diagnostic.layer != Layer::Binding)
            .collect();
        assert_eq!(
            diag_text(file, &document, &script_lines),
            script_diag,
            "{file}"
        );
        assert_eq!(parse(&document).diagnostics, script_lines, "{file}");
    }
}

/// The binding lines of the corpus are of the table of 4.12 with its severities.
#[test]
fn the_binding_lines_of_the_corpus_have_the_severities_of_their_kinds() {
    let kinds = [
        PlanKind::Unresolved,
        PlanKind::RoleUndeclared,
        PlanKind::UnitMissing,
        PlanKind::LeftHeld,
        PlanKind::NeedsWindow,
        PlanKind::UnitUnknown,
        PlanKind::NeedsHold,
        PlanKind::PathNeedsRaw,
        PlanKind::DutValueMissing,
    ];
    for file in error_corpus() {
        for diagnostic in file.diagnostics() {
            if diagnostic.layer != Layer::Binding {
                continue;
            }
            let Some(kind) = kinds.iter().find(|kind| kind.as_str() == diagnostic.kind.0) else {
                panic!(
                    "{}: {} is no kind of the corpus",
                    file.file, diagnostic.kind.0
                );
            };
            assert_eq!(diagnostic.severity, kind.severity(), "{}", file.file);
        }
    }
}

/// `cycle.hbt` names `ecu_a` and `ecu_b` on its `duts` line; `ecu_a` holds `var.alive_id` and
/// `ecu_b` keeps it (judgment D-27: `[var]` merges key by key), so the line has no
/// `dut-value-missing`. The slip it catches: `ecu_b`'s own `[var]` replacing `ecu_a`'s whole.
#[test]
fn the_dut_value_of_the_cycle_file_is_in_ecu_a_and_inherited_by_ecu_b() {
    let file = corpus("cycle.hbt");
    assert_eq!(file.profile, CheckProfile::EcuA);
    assert_eq!(file.listed, [CheckProfile::EcuB]);
    let holds = |profile: &DutProfile| {
        profile
            .vars
            .iter()
            .any(|var| var.name.as_str() == "alive_id")
    };
    assert!(holds(&CheckProfile::EcuA.profile()));
    assert!(holds(&CheckProfile::EcuB.profile()));
}

/// One entry of the listing of design 6.9: the file, the severity with the kind as printed,
/// and the message with its continuation lines joined by one space.
struct DesignLine {
    file: String,
    head: String,
    message: String,
}

fn design_listing() -> Vec<DesignLine> {
    const DESIGN: &str = include_str!("../../../../docs/design/06-script-format.md");
    let Some((_, section)) = DESIGN.split_once("## 6.9 ") else {
        panic!("design 6 has no section 6.9");
    };
    let Some((_, block)) = section.split_once("```\n") else {
        panic!("section 6.9 has no listing");
    };
    let Some((listing, _)) = block.split_once("```") else {
        panic!("the listing of 6.9 is not closed");
    };
    let mut entries: Vec<DesignLine> = Vec::new();
    for line in listing.lines() {
        if line.starts_with(' ') {
            let Some(last) = entries.last_mut() else {
                panic!("the listing of 6.9 starts with a continuation line");
            };
            last.message.push(' ');
            last.message.push_str(line.trim());
            continue;
        }
        let Some((place, rest)) = line.split_once(' ') else {
            panic!("`{line}` has no head");
        };
        let rest = rest.trim_start();
        let Some((head, message)) = rest.split_once(' ') else {
            panic!("`{line}` has no message");
        };
        let Some((file, _)) = place.split_once(':') else {
            panic!("`{line}` has no file");
        };
        entries.push(DesignLine {
            file: file.to_owned(),
            head: head.to_owned(),
            message: message.trim_start().to_owned(),
        });
    }
    entries
}

/// The kinds of the corpus's lines of design 6.9, in the order of the corpus files: the nine of
/// `boot.hbt`. The tenth line the design had, `cycle.hbt`'s `dut-value-missing` for `ecu_b`, is
/// no finding since judgment D-27 (`ecu_b` keeps `ecu_a`'s `alive_id`, FX-GEN2), and the
/// document package FX-DOC2 took it out of the design's listing.
const MESSAGED: [&str; 9] = [
    "unresolved",
    "unit-missing",
    "needs-window",
    "unit-unknown",
    "tab-in-line",
    "window-not-attached",
    "needs-hold",
    "orphan-indent",
    "path-needs-raw",
];

/// The design's line that judgment D-27 left without a finding, which is no line of the corpus.
/// Design 6.9 printed it until FX-DOC2 took it out; the listing has no such line now, so this
/// filter finds nothing and the nine lines below are the listing whole.
fn d27_line(entry: &DesignLine) -> bool {
    entry.file == "cycle.hbt" && entry.head == "error[dut-value-missing]"
}

/// Each line of `boot.messages` is the `hbs check` line of one finding of the corpus
/// (`hbs_cli.md` 7.3, the file name for the path) with the words of design 6.9. Positions are
/// the corpus files' (S2-C OD-25 (a)); the `duts` line of `cycle.hbt` is its line 6, which the
/// `dut-value-missing` message of before judgment D-27 named and the design's paragraph on
/// `cycle.hbt` names. The test's name keeps the ten lines of before D-27; they are nine now.
#[test]
fn boot_messages_are_the_ten_lines_of_design_6_9_at_the_findings_of_the_corpus() {
    let Some(body) = TEXT_ERRORS_BOOT_MESSAGES.strip_prefix("hbs-messages 2\n") else {
        panic!("boot.messages does not start with its version line");
    };
    assert!(!TEXT_ERRORS_BOOT_MESSAGES.contains('\r'));
    assert!(TEXT_ERRORS_BOOT_MESSAGES.ends_with('\n'));
    let design: Vec<DesignLine> = design_listing()
        .into_iter()
        .filter(|entry| !d27_line(entry))
        .collect();
    assert_eq!(design.len(), 9, "design 6.9 lists nine lines of the corpus");
    let duts_line = TEXT_ERRORS_CYCLE
        .lines()
        .position(|line| line.trim_start().starts_with("duts "))
        .map(|index| index + 1);
    assert_eq!(duts_line, Some(6));
    let mut kinds = Vec::new();
    for line in body.lines() {
        let Some((place, rest)) = line.split_once(' ') else {
            panic!("`{line}` has no head");
        };
        let Some((head, message)) = rest.split_once(' ') else {
            panic!("`{line}` has no message");
        };
        let mut parts = place.split(':');
        let (Some(file), Some(row), Some(column), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            panic!("`{place}` is not <file>:<line>:<column>");
        };
        let corpus = corpus(file);
        let document = corpus.document();
        let found: Vec<Diagnostic> = corpus
            .diagnostics()
            .into_iter()
            .filter(|diagnostic| {
                let printed = if diagnostic.severity == Severity::Unresolved
                    && diagnostic.kind.0 == "unresolved"
                {
                    "unresolved".to_owned()
                } else {
                    format!("{}[{}]", diagnostic.severity.as_str(), diagnostic.kind.0)
                };
                printed == head
            })
            .collect();
        let [finding] = found.as_slice() else {
            panic!(
                "`{line}`: {} findings of the corpus print as {head}",
                found.len()
            );
        };
        let Some(position) = document.position(finding.range.start) else {
            panic!("{file}: {:?} starts off a character", finding.range);
        };
        assert_eq!(
            (row, column),
            (
                position.line.to_string().as_str(),
                position.column.to_string().as_str()
            ),
            "{line}"
        );
        let Some(listed) = design
            .iter()
            .find(|entry| entry.file == file && entry.head == head)
        else {
            panic!("design 6.9 has no line {file} {head}");
        };
        assert_eq!(message, listed.message, "{line}");
        kinds.push(finding.kind.0);
    }
    assert_eq!(kinds, MESSAGED);
}

/// The keys of a profile file in the form of the check profiles: one key or table header per
/// line, a comment after it.
fn sections(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut found: Vec<(String, Vec<(String, String)>)> = vec![(String::new(), Vec::new())];
    for line in text.lines() {
        let code = line.split_once(" #").map_or(line, |(code, _)| code).trim();
        if code.is_empty() {
            continue;
        }
        if let Some(header) = code.strip_prefix('[') {
            let Some(header) = header.strip_suffix(']') else {
                panic!("`{line}` is not a table header");
            };
            found.push((header.to_owned(), Vec::new()));
            continue;
        }
        let Some((key, value)) = code.split_once(" = ") else {
            panic!("`{line}` is not a key");
        };
        let Some((_, keys)) = found.last_mut() else {
            panic!("no table");
        };
        keys.push((key.to_owned(), value.to_owned()));
    }
    found
}

fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

fn listed(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| quoted(name)).collect();
    format!("[{}]", quoted.join(", "))
}

/// The profile files of the checks are their fixtures: the keys of the root, the rail of
/// `ecu_a`, the roles in file order with their type, `feeds` and `safe`, and every `safe`
/// range on its quoted word inside its role's table.
#[test]
fn the_check_profiles_are_their_files() {
    for (text, profile) in [
        (TEXT_DUT_CHECK_ROLES, dut_check_roles()),
        (TEXT_DUT_CHECK_ORDER, dut_check_order()),
    ] {
        let profile_name = profile.name.as_str();
        let found = sections(text);
        let Some(((root, root_keys), tables)) = found.split_first() else {
            panic!("{profile_name}: no root");
        };
        assert_eq!(root, "");
        let mut expected_root = vec![
            ("schema".to_owned(), "1".to_owned()),
            ("name".to_owned(), quoted(profile_name)),
        ];
        if let Some(order) = &profile.safe_order {
            let names: Vec<&str> = order.iter().map(Name::as_str).collect();
            expected_root.push(("safe_order".to_owned(), listed(&names)));
        }
        if !profile.allow_unguarded.is_empty() {
            let names: Vec<String> = profile
                .allow_unguarded
                .iter()
                .map(|allowed| format!("{}.{}", allowed.role.as_str(), allowed.verb.as_str()))
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            expected_root.push(("allow_unguarded".to_owned(), listed(&names)));
        }
        assert_eq!(root_keys, &expected_root, "{profile_name}");
        let Some(((rail, rail_keys), roles)) = tables.split_first() else {
            panic!("{profile_name}: no rail");
        };
        assert_eq!(rail, "rail.vbat", "{profile_name}");
        let [vbat] = profile.rails.as_slice() else {
            panic!("{profile_name}: not one rail");
        };
        assert_eq!(profile.rails, CheckProfile::EcuA.profile().rails);
        let expected_rail = [
            ("nominal", vbat.nominal.to_string()),
            ("min", vbat.min.to_string()),
            ("max", vbat.max.to_string()),
            ("max_current", vbat.max_current.to_string()),
        ]
        .map(|(key, value)| (key.to_owned(), quoted(&value)));
        assert_eq!(rail_keys, &expected_rail, "{profile_name}");
        assert_eq!(roles.len(), profile.roles.len(), "{profile_name}");
        for ((header, keys), role) in roles.iter().zip(&profile.roles) {
            let role_name = role.name.as_str();
            assert_eq!(header, &format!("role.{role_name}"), "{profile_name}");
            let mut expected = vec![("type".to_owned(), quoted(role.type_name.as_str()))];
            if let Some(feeds) = &role.feeds {
                expected.push(("feeds".to_owned(), quoted(feeds.as_str())));
            }
            if let Some(safe) = &role.safe {
                expected.push(("safe".to_owned(), quoted(safe.value.as_str())));
                let Some(written) = text.get(safe.range.start..safe.range.end) else {
                    panic!(
                        "{profile_name}: {role_name}: {:?} is not in the file",
                        safe.range
                    );
                };
                assert_eq!(written, quoted(safe.value.as_str()), "{profile_name}");
                let Some(table) = text.find(&format!("[role.{role_name}]")) else {
                    panic!("{profile_name}: no table of {role_name}");
                };
                let next = text[table + 1..]
                    .find("\n[")
                    .map_or(text.len(), |at| table + 1 + at);
                assert!(
                    table < safe.range.start && safe.range.end <= next,
                    "{profile_name}: the safe word of {role_name} is outside its table"
                );
            }
            assert!(
                role.needs.is_empty() && role.switches.is_none(),
                "{role_name}"
            );
            assert_eq!(keys, &expected, "{profile_name}: {role_name}");
        }
    }
}

/// The roles of `check_roles` serve the cases their comments name: `aux` is fed by no rail;
/// `horn` is the one role with an energizing verb the safe order leaves out; `k1` names a
/// position its type does not have and `k2` none where its type has no default; only
/// `link.send` is allowed unguarded. `check_order` names one role it does not have.
#[test]
fn the_roles_of_the_check_profiles_carry_the_faults_of_their_cases() {
    let registry = std_registry();
    let profile = dut_check_roles();
    let Some(order) = &profile.safe_order else {
        panic!("check_roles has no safe order");
    };
    let mut left_out_energizing = Vec::new();
    for role in &profile.roles {
        let found = registry
            .types()
            .iter()
            .find(|found| found.id.name == role.type_name);
        let Some(device) = found else {
            panic!("std has no type {}", role.type_name.as_str());
        };
        let word = role.safe.as_ref().map(|safe| &safe.value);
        let energizes = device.verbs.iter().any(|verb| {
            let usable = verb
                .group
                .as_ref()
                .is_none_or(|group| role.needs.contains(group));
            usable && device.effect_of(&verb.name, word) == Some(EffectClass::Energize)
        });
        if energizes && !order.contains(&role.name) {
            left_out_energizing.push(role.name.as_str());
        }
    }
    assert_eq!(left_out_energizing, ["horn"]);
    let fed: Vec<&str> = profile
        .roles
        .iter()
        .filter(|role| role.feeds.is_some())
        .map(|role| role.name.as_str())
        .collect();
    assert_eq!(fed, ["main"]);
    let words: Vec<(&str, Option<&str>)> = profile
        .roles
        .iter()
        .filter(|role| role.type_name.as_str() == "relay")
        .map(|role| {
            (
                role.name.as_str(),
                role.safe.as_ref().map(|safe| safe.value.as_str()),
            )
        })
        .collect();
    assert_eq!(
        words,
        [
            ("ign", Some("open")),
            ("horn", Some("open")),
            ("k1", Some("ajar")),
            ("k2", None),
        ]
    );
    let order = dut_check_order();
    let unknown: Vec<&str> = order
        .safe_order
        .iter()
        .flatten()
        .filter(|named| !order.roles.iter().any(|role| role.name == **named))
        .map(Name::as_str)
        .collect();
    assert_eq!(unknown, ["fan"]);
    // The two safe-order cases carry, one finding per name, the profile and the name the
    // profile gives (S2-C decisions 39 item 2): the unknown name of `check_order`, the role
    // `check_roles` leaves out.
    let named = |kind: PlanKind| -> Vec<(String, String)> {
        let cases = check_cases();
        let Some(case) = cases.iter().find(|case| case.kind == kind) else {
            panic!("no case {}", kind.as_str());
        };
        case.expected
            .iter()
            .map(|expected| match &expected.data {
                DiagnosticData::SafeOrder { profile, role } => {
                    (profile.as_str().to_owned(), role.as_str().to_owned())
                }
                other => panic!("{}: {other:?} is no safe-order data", kind.as_str()),
            })
            .collect()
    };
    let pairs = |profile: &str, roles: &[&str]| -> Vec<(String, String)> {
        roles
            .iter()
            .map(|role| (profile.to_owned(), (*role).to_owned()))
            .collect()
    };
    assert_eq!(
        named(PlanKind::SafeOrderUnknown),
        pairs(order.name.as_str(), &unknown)
    );
    assert_eq!(
        named(PlanKind::SafeOrderIncomplete),
        pairs(profile.name.as_str(), &left_out_energizing)
    );
}

/// A twin with its effective periods cleared and the findings of contract 25's checks taken
/// out: the stage-1 plan must be what remains.
fn without_the_checks(plan: &Plan) -> (Vec<PlanTest>, Vec<Diagnostic>) {
    let mut tests = plan.tests().to_vec();
    for test in &mut tests {
        for node in test
            .setup
            .iter_mut()
            .chain(test.body.iter_mut())
            .chain(test.teardown.iter_mut())
        {
            for observer in observers_mut(node) {
                if let ObservedSource::Reading(reading) = &mut observer.observation.source {
                    reading.effective_period = None;
                }
            }
        }
    }
    let diagnostics = plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| {
            diagnostic.kind.0 != PlanKind::NeedsHold.as_str()
                && diagnostic.kind.0 != PlanKind::EnergizeUnset.as_str()
        })
        .cloned()
        .collect();
    (tests, diagnostics)
}

fn observers_mut(node: &mut PlanNode) -> Vec<&mut Observer> {
    let PlanNodeKind::Invoke(invoke) = &mut node.kind else {
        return Vec::new();
    };
    invoke
        .windows
        .iter_mut()
        .flat_map(|window| window.entries.iter_mut())
        .filter_map(|entry| match entry {
            WindowEntry::Observer(observer) => Some(observer),
            _ => None,
        })
        .collect()
}

fn nodes(test: &PlanTest) -> impl Iterator<Item = &PlanNode> {
    test.setup
        .iter()
        .chain(test.body.iter())
        .chain(test.teardown.iter())
}

fn twins() -> [(&'static str, Plan, Plan); 5] {
    [
        ("pass", plan_pass_s2(), plan_pass()),
        ("fail_current", plan_fail_current_s2(), plan_fail_current()),
        (
            "fail_teardown",
            plan_fail_teardown_s2(),
            plan_fail_teardown(),
        ),
        (
            "foreign_setpoint",
            plan_foreign_setpoint_s2(),
            plan_foreign_setpoint(),
        ),
        ("sim_lost", plan_sim_lost_s2(), plan_sim_lost()),
    ]
}

#[test]
fn a_twin_is_its_stage_one_plan_with_the_periods_and_findings_of_the_checks() {
    for (id, twin, stage_one) in twins() {
        assert_eq!(twin.files(), stage_one.files(), "{id}");
        assert_eq!(twin.profile(), stage_one.profile(), "{id}");
        assert_eq!(twin.roles(), stage_one.roles(), "{id}");
        assert_eq!(twin.scopes(), stage_one.scopes(), "{id}");
        assert_eq!(twin.slots(), stage_one.slots(), "{id}");
        assert_eq!(
            twin.foreign_diagnostics(),
            stage_one.foreign_diagnostics(),
            "{id}"
        );
        let (tests, diagnostics) = without_the_checks(&twin);
        assert_eq!(tests, stage_one.tests(), "{id}");
        assert_eq!(diagnostics, stage_one.diagnostics(), "{id}");
        assert_ne!(twin, stage_one, "{id}: the twin changes nothing");
    }
}

/// Description document 3.5: a polled level observer in the windows of one line has the
/// declared period times the number of polled level observers of its role in those windows;
/// a reading outside a window (a check) has none.
#[test]
fn the_effective_periods_of_a_twin_count_the_observers_of_one_line() {
    for (id, twin, _) in twins() {
        for test in twin.tests() {
            for node in nodes(test) {
                match &node.kind {
                    PlanNodeKind::Invoke(invoke) => {
                        let observers: Vec<&Observer> = invoke
                            .windows
                            .iter()
                            .flat_map(|window| window.entries.iter())
                            .filter_map(|entry| match entry {
                                WindowEntry::Observer(observer) => Some(observer),
                                _ => None,
                            })
                            .collect();
                        for observer in &observers {
                            let ObservedSource::Reading(reading) = &observer.observation.source
                            else {
                                panic!("{id}: an observer of a slot");
                            };
                            let Some(poll) = reading.poll_period else {
                                assert_eq!(reading.effective_period, None, "{id}");
                                continue;
                            };
                            let count = observers
                                .iter()
                                .filter(|other| match &other.observation.source {
                                    ObservedSource::Reading(other) => {
                                        other.role == reading.role && other.poll_period.is_some()
                                    }
                                    _ => false,
                                })
                                .count();
                            let count = u64::try_from(count).unwrap_or(u64::MAX);
                            assert_eq!(
                                reading.effective_period,
                                Some(Nanos(poll.0 * count)),
                                "{id}: line {}",
                                observer.step.line
                            );
                        }
                    }
                    PlanNodeKind::Check(observation) => {
                        if let ObservedSource::Reading(reading) = &observation.source {
                            assert_eq!(reading.effective_period, None, "{id}");
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Description document 4.12: `needs-hold` stands on every `expect` in a window that compares
/// a level by a range or an order without `for`, at the line's node range, and nowhere else.
#[test]
fn needs_hold_stands_on_every_level_expect_by_range_in_a_window() {
    for (id, twin, _) in twins() {
        let mut expected: Vec<ByteRange> = Vec::new();
        for test in twin.tests() {
            for node in nodes(test) {
                let PlanNodeKind::Invoke(invoke) = &node.kind else {
                    continue;
                };
                for entry in invoke
                    .windows
                    .iter()
                    .flat_map(|window| window.entries.iter())
                {
                    let WindowEntry::Observer(observer) = entry else {
                        continue;
                    };
                    let ObservedSource::Reading(reading) = &observer.observation.source else {
                        continue;
                    };
                    let by_range = match &observer.observation.test {
                        PlanTestExpr::InRange { .. } => true,
                        PlanTestExpr::Compare { op, .. } => matches!(
                            op,
                            CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge
                        ),
                        _ => false,
                    };
                    if observer.mode == ObserveMode::Expect
                        && reading.poll_period.is_some()
                        && by_range
                        && observer.hold.is_none()
                    {
                        expected.push(observer.source.range);
                    }
                }
            }
        }
        let found: Vec<ByteRange> = twin
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.kind.0 == PlanKind::NeedsHold.as_str())
            .map(|diagnostic| diagnostic.range)
            .collect();
        assert_eq!(found, expected, "{id}");
    }
}

/// OD-43 (a): `energize-unset` stands on an action whose verb energizes and reads a reading
/// with a limit-bound field before it, without an earlier setting of the role in the test's
/// `setup` or body, at `ROLE.VERB`. The effects come from the type of the stage-1 input.
#[test]
fn energize_unset_stands_on_an_energize_without_an_earlier_setting() {
    let registry = registry_std();
    for (id, twin, _) in twins() {
        let mut expected: Vec<ByteRange> = Vec::new();
        for test in twin.tests() {
            let mut set: Vec<&Name> = Vec::new();
            for node in nodes(test) {
                let PlanNodeKind::Invoke(invoke) = &node.kind else {
                    continue;
                };
                let Some(role) = twin.roles().iter().find(|role| role.role == invoke.role) else {
                    panic!("{id}: no role {}", invoke.role.as_str());
                };
                let Some(device) = registry.type_by_id(&role.type_id) else {
                    panic!("{id}: no type {:?}", role.type_id);
                };
                let Some(verb) = device.verb(&invoke.verb) else {
                    panic!("{id}: no verb {}", invoke.verb.as_str());
                };
                let effect = device.effect_of(&verb.name, role.position.as_ref());
                if effect == Some(EffectClass::Setpoint) {
                    set.push(&invoke.role);
                }
                let fresh_bound = verb.requires_fresh.iter().any(|fresh| {
                    device.reading(fresh).is_some_and(|reading| {
                        reading.fields.iter().any(|field| field.limit.is_some())
                    })
                });
                if effect == Some(EffectClass::Energize)
                    && fresh_bound
                    && !set.contains(&&invoke.role)
                {
                    let start = node.source.range.start;
                    let verb_end =
                        start + invoke.role.as_str().len() + 1 + invoke.verb.as_str().len();
                    expected.push(ByteRange {
                        start,
                        end: verb_end,
                    });
                }
            }
        }
        let found: Vec<ByteRange> = twin
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.kind.0 == PlanKind::EnergizeUnset.as_str())
            .map(|diagnostic| diagnostic.range)
            .collect();
        assert_eq!(found, expected, "{id}");
    }
}

#[test]
fn a_runnable_twin_is_what_into_runnable_gives() {
    let runnable: [(&str, Plan, RunnablePlan); 5] = [
        ("pass", plan_pass_s2(), runnable_pass_s2()),
        (
            "fail_current",
            plan_fail_current_s2(),
            runnable_fail_current_s2(),
        ),
        (
            "fail_teardown",
            plan_fail_teardown_s2(),
            runnable_fail_teardown_s2(),
        ),
        (
            "foreign_setpoint",
            plan_foreign_setpoint_s2(),
            runnable_foreign_setpoint_s2(),
        ),
        ("sim_lost", plan_sim_lost_s2(), runnable_sim_lost_s2()),
    ];
    for (id, plan, expected) in runnable {
        assert_eq!(plan.into_runnable(), Ok(expected), "{id}");
    }
}
