//! The "프로필" column of the table of checks (description document, 4.13.1 and its head) and
//! the check this stage leaves without a case (4.13.5), package S2-AN (G2 of the stage-2
//! check).
//!
//! - A check of the column does not run in a binding without a profile (OD-70 (a)): every fail
//!   file of 4.13.2 built without a profile gives no finding of its kind exactly when its check
//!   is in the column, and with its profile gives its `.diag`. The column is a hand list here;
//!   the fail files that lose their finding without a profile must be that list. The two rows
//!   the column marks for a part only (`group-missing` (b) and (c), `left-held` of a type whose
//!   position the profile chooses) have their other part stand without a profile.
//! - `vendor-action` is put off to stage 3 (OD-44 (c), S2-C decisions 56): a vendor action line
//!   is `unresolved` on `VENDOR.VERB` (4.10 item 20), has no node, gives no hint, and the plan
//!   does not run.

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::fixtures::{CheckProfile, check_cases};
use hbs_plan::{DutInput, Listed, Plan, PlanInput, PlanKind, SourceFile, build};
use hbs_schema::fixtures::digest;
use hbs_schema::{Diagnostic, DiagnosticData, Layer, Severity};
use hbs_script::parse;
use hbs_text::TextDocument;

/// The checks the "프로필" column of 4.13.1 marks `예`, in the order of the table, written from
/// the table: the limit checks, the two role checks, `group-missing` ((b) and (c)),
/// `feature-missing`, `left-held` (the pairs of a type whose position the profile chooses
/// without a default), `unguarded-not-allowed`, the two safe-position checks and the two
/// safe-order checks. `stimulus-unconfirmed` says `아니오`.
const PROFILE_COLUMN: [PlanKind; 13] = [
    PlanKind::LimitExceeded,
    PlanKind::LimitNegative,
    PlanKind::LimitUnbound,
    PlanKind::RoleUndeclared,
    PlanKind::RoleTypeMismatch,
    PlanKind::GroupMissing,
    PlanKind::FeatureMissing,
    PlanKind::LeftHeld,
    PlanKind::UnguardedNotAllowed,
    PlanKind::SafeWordUnknown,
    PlanKind::SafeWordMissing,
    PlanKind::SafeOrderUnknown,
    PlanKind::SafeOrderIncomplete,
];

fn document(text: &str) -> TextDocument {
    match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("a case text is UTF-8: {error:?}"),
    }
}

/// `build` of one file against the std pack, with the run's profile `profile` and the listed
/// profiles `listed`, or without any profile.
fn built(document: &TextDocument, profile: Option<&DutProfile>, listed: &[DutProfile]) -> Plan {
    let script = parse(document);
    let cited = digest('c');
    let registry: Registry = std_registry();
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
        registry: &registry,
        dut: profile.map(|profile| DutInput {
            profile,
            procedures: None,
        }),
        listed: &listed,
    })
}

/// Every finding of a plan, of the test file and of the files its lines came from.
fn every_finding(plan: &Plan) -> Vec<&Diagnostic> {
    plan.diagnostics()
        .iter()
        .chain(plan.foreign_diagnostics().iter().map(|(_, found)| found))
        .collect()
}

/// 4.13.1 "프로필" column, every check of 4.13.2: the fail file built with its profile gives its
/// `.diag`; built without a profile it gives either none of its kind's findings, and then its
/// check is in the column, or exactly its `.diag`'s, and then it is not. The checks that lose
/// their finding are the column's, in the order of the table. Catches: a check of the column
/// that runs without a profile (a finding the editor's plan should not have), a check outside
/// it that stops without a profile (`stimulus-unconfirmed`, whose row says it runs), one that
/// gives another finding without a profile, and a check the column names that its case no
/// longer reaches.
#[test]
fn a_check_of_the_profile_column_stands_with_the_profile_only() {
    let mut stopped = Vec::new();
    for case in check_cases() {
        let document = case.fail_document();
        let listed: Vec<DutProfile> = case.listed.iter().map(|listed| listed.profile()).collect();
        let with = built(&document, Some(&case.fail_profile.profile()), &listed);
        assert_eq!(
            with.diagnostics(),
            case.fail_diagnostics(),
            "{}_fail with its profile",
            case.stem
        );
        let without = built(&document, None, &[]);
        assert_eq!(without.profile(), None, "{}", case.stem);
        let of_kind: Vec<&Diagnostic> = every_finding(&without)
            .into_iter()
            .filter(|found| found.kind.0 == case.kind.as_str())
            .collect();
        if of_kind.is_empty() {
            stopped.push(case.kind);
        } else {
            let expected = case.fail_diagnostics();
            let expected: Vec<&Diagnostic> = expected.iter().collect();
            assert_eq!(of_kind, expected, "{}_fail without a profile", case.stem);
        }
    }
    assert_eq!(stopped, PROFILE_COLUMN);
}

/// The findings of a plan as kind, severity and covered text.
fn findings<'d>(plan: &Plan, document: &'d TextDocument) -> Vec<(&'static str, Severity, &'d str)> {
    every_finding(plan)
        .into_iter()
        .map(|found| {
            let Some(text) = document.text(found.range) else {
                panic!("{:?} is not a range of the file", found.range);
            };
            (found.kind.0, found.severity, text)
        })
        .collect()
}

/// The parts of the two rows the column marks for a part only stand without a profile: a
/// `needs` group the type does not have (`group-missing` (a); `supply@1` has no `turbo`, its
/// `ramp` is a group a profile may leave out, (b)), and `left-held` of a pair whose safe verb the
/// type fixes (`supply@1`'s `on`, `off` and its fixed safe `off`) and of a `start` handle (4.13
/// the head). Catches: the profile gate put over the whole row.
#[test]
fn the_rows_marked_for_a_part_stand_without_a_profile_for_the_other_part() {
    let needs = document("uses supply main needs turbo\ntest Needs\n  wait 10 ms\n");
    let plan = built(&needs, None, &[]);
    assert_eq!(
        findings(&plan, &needs),
        [("group-missing", Severity::Error, "turbo")]
    );
    let held = document(
        "uses supply main\nuses console uart\ntest Held\n  main.set voltage=12V limit=2A\n  main.on\n  start uart.capture as log\n",
    );
    let plan = built(&held, None, &[]);
    assert_eq!(
        findings(&plan, &held),
        [
            ("left-held", Severity::Warning, "main.on"),
            ("left-held", Severity::Warning, "log"),
        ]
    );
}

/// 4.13.5, OD-44 (c) as S2-C decisions 56 keeps it: no registry declares a vendor action, so the
/// line `main.acme.ramp rate=1` is `unresolved` (severity `unresolved`, layer `binding`, no data)
/// on `acme.ramp` and on nothing else, the hint `vendor-action` stands nowhere, the line keeps no
/// node, and the plan does not run; with a profile and without one. Catches: a vendor action
/// bound to the type's verb `ramp` or let through as a hint (the plan would run), a finding on
/// the role or the whole line, a node kept for a line that resolved nothing.
#[test]
fn a_vendor_action_line_is_unresolved_and_the_plan_does_not_run() {
    let text = "uses supply main\ntest Vendor\n  main.acme.ramp rate=1\n";
    let document = document(text);
    let profile = CheckProfile::EcuA.profile();
    for (plan, with) in [
        (built(&document, Some(&profile), &[]), "with ecu_a"),
        (built(&document, None, &[]), "without a profile"),
    ] {
        let found: Vec<(&str, Severity, Layer, &DiagnosticData, Option<&str>)> =
            every_finding(&plan)
                .into_iter()
                .map(|found| {
                    (
                        found.kind.0,
                        found.severity,
                        found.layer,
                        &found.data,
                        document.text(found.range),
                    )
                })
                .collect();
        assert_eq!(
            found,
            [(
                "unresolved",
                Severity::Unresolved,
                Layer::Binding,
                &DiagnosticData::None,
                Some("acme.ramp"),
            )],
            "{with}"
        );
        assert!(
            every_finding(&plan)
                .iter()
                .all(|found| found.kind.0 != PlanKind::VendorAction.as_str()),
            "{with}"
        );
        let [test] = plan.tests() else {
            panic!("{with}: not one test");
        };
        assert!(test.body.is_empty(), "{with}: {:?}", test.body);
        assert!(plan.into_runnable().is_err(), "{with}: the plan runs");
    }
}
