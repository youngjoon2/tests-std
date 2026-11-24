//! The static checks of contract 25 as data (description document, 4.13): one case per check
//! with its pass file, its fail file and the `.diag` of the fail file; the findings of the
//! error corpus of design 6.9 with the exact texts of its ten lines; and the stage-2 twins of
//! the stage-1 plan fixtures (S2-C OD-20 (b)).
//!
//! Every finding is written by hand as a line number, the text it covers and its kind; the
//! `.diag` files count the same findings in bytes. The tests of this crate compare the two,
//! and parse every file to see that it holds no finding of the script layers but the listed
//! ones. Nothing here calls the parser, [`build`](crate::build), a decoder or
//! [`render`](crate::render).

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_profile, rail, role};
use hbs_bench::{DutProfile, Role, UnguardedRef};
use hbs_schema::fixtures::{amps, limit_note, name, type_name, volts};
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Nanos, Severity, Spanned};
use hbs_script::fixtures::{
    TEXT_ERRORS_BOOT, TEXT_ERRORS_CYCLE, document_fail_current, document_fail_teardown,
    document_foreign_setpoint, document_pass, token,
};
use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, TextDocument};

use super::parts::{POLL, binding};
use super::scenarios::{plan_fail_current, plan_fail_teardown, plan_foreign_setpoint, plan_pass};
use crate::plan::PlanParts;
use crate::{ObservedSource, Plan, PlanKind, PlanNode, PlanNodeKind, RunnablePlan, WindowEntry};

/// `fixtures/s2/checks/duts/check_roles.dut.toml`: the profile of the check cases whose fault
/// is a role of the profile. Each role serves the cases its comment names.
pub const TEXT_DUT_CHECK_ROLES: &str =
    include_str!("../../../../fixtures/s2/checks/duts/check_roles.dut.toml");
/// `fixtures/s2/checks/duts/check_order.dut.toml`: a safe order that names a role the profile
/// does not have.
pub const TEXT_DUT_CHECK_ORDER: &str =
    include_str!("../../../../fixtures/s2/checks/duts/check_order.dut.toml");
/// `fixtures/s2/errors/boot.diag`: every finding of the corpus file `boot.hbt`.
pub const TEXT_ERRORS_BOOT_DIAG: &str = include_str!("../../../../fixtures/s2/errors/boot.diag");
/// `fixtures/s2/errors/cycle.diag`: every finding of the corpus file `cycle.hbt`.
pub const TEXT_ERRORS_CYCLE_DIAG: &str = include_str!("../../../../fixtures/s2/errors/cycle.diag");
/// `fixtures/s2/errors/boot.messages`: the ten lines of design 6.9 as `hbs check` prints them,
/// with the file name for the path (`hbs_cli.md` 7.3).
pub const TEXT_ERRORS_BOOT_MESSAGES: &str =
    include_str!("../../../../fixtures/s2/errors/boot.messages");

/// A DUT profile a check case or a corpus file is bound with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckProfile {
    /// `fixtures/s2/example/duts/ecu_a.dut.toml`: `hbs_bench::fixtures::dut_ecu_a()`.
    EcuA,
    /// `fixtures/s2/example/duts/ecu_b.dut.toml`: `hbs_bench::fixtures::dut_ecu_b()`.
    EcuB,
    /// `fixtures/s2/checks/duts/check_roles.dut.toml`: [`dut_check_roles`].
    CheckRoles,
    /// `fixtures/s2/checks/duts/check_order.dut.toml`: [`dut_check_order`].
    CheckOrder,
}

impl CheckProfile {
    /// The resolved profile.
    pub fn profile(self) -> DutProfile {
        match self {
            CheckProfile::EcuA => dut_ecu_a(),
            CheckProfile::EcuB => dut_ecu_b(),
            CheckProfile::CheckRoles => dut_check_roles(),
            CheckProfile::CheckOrder => dut_check_order(),
        }
    }
}

/// Where a finding stands in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The `occurrence`-th `text` (from 1) in line `line` (from 1).
    Token {
        line: usize,
        text: &'static str,
        occurrence: usize,
    },
    /// The range `0..0` of the file: a finding about the profile, not about a line.
    FileStart,
}

/// One finding a file must give, written by hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    pub at: At,
    pub severity: Severity,
    pub layer: Layer,
    pub kind: &'static str,
    pub data: DiagnosticData,
}

impl Expected {
    /// The finding as a diagnostic of `document`, the file it is of. `fixture` names the case
    /// in the `panic!` of a text that does not stand where the finding says.
    pub fn diagnostic(&self, fixture: &str, document: &TextDocument) -> Diagnostic {
        let range = match self.at {
            At::Token {
                line,
                text,
                occurrence,
            } => token(fixture, document, line, text, occurrence),
            At::FileStart => ByteRange { start: 0, end: 0 },
        };
        Diagnostic {
            translation: None,
            severity: self.severity,
            layer: self.layer,
            kind: DiagnosticKind(self.kind),
            range,
            message: self.kind.to_owned(),
            data: self.data.clone(),
        }
    }
}

/// One static check: the files `<stem>_pass.hbt`, `<stem>_fail.hbt` and `<stem>_fail.diag`
/// of `fixtures/s2/checks/`, where the stem is the kind's name with `_` for `-`.
///
/// Every file is bound with the std pack (`hbs_catalog::fixtures::std_registry()`) and its
/// profile; a `duts` name other than the run's profile is given as a listed profile. The pass
/// file gives no finding at all. The fail file gives exactly `expected`, which are of `kind`.
#[derive(Clone, Debug)]
pub struct CheckCase {
    pub kind: PlanKind,
    pub stem: &'static str,
    pub pass: &'static str,
    pub fail: &'static str,
    pub diag: &'static str,
    pub pass_profile: CheckProfile,
    pub fail_profile: CheckProfile,
    /// The profiles of the `duts` names other than the run's, in file order.
    pub listed: &'static [CheckProfile],
    pub expected: Vec<Expected>,
}

impl CheckCase {
    pub fn pass_document(&self) -> TextDocument {
        document_lf(self.pass)
    }

    pub fn fail_document(&self) -> TextDocument {
        document_lf(self.fail)
    }

    /// The findings of the fail file as diagnostics, in the order of the `.diag`.
    pub fn fail_diagnostics(&self) -> Vec<Diagnostic> {
        let document = self.fail_document();
        self.expected
            .iter()
            .map(|expected| expected.diagnostic(self.stem, &document))
            .collect()
    }
}

/// One file of the error corpus of design 6.9 (`fixtures/s2/errors/`), with every finding it
/// gives: the lines of the script layers (contract 22) and of the binding layer.
#[derive(Clone, Debug)]
pub struct CorpusFile {
    /// The file name, as `boot.messages` writes it.
    pub file: &'static str,
    pub text: &'static str,
    pub diag: &'static str,
    pub profile: CheckProfile,
    /// The profiles of the `duts` names other than the run's, in file order.
    pub listed: &'static [CheckProfile],
    pub expected: Vec<Expected>,
}

impl CorpusFile {
    pub fn document(&self) -> TextDocument {
        document_lf(self.text)
    }

    /// Every finding of the file as a diagnostic, in the order of the `.diag`.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let document = self.document();
        self.expected
            .iter()
            .map(|expected| expected.diagnostic(self.file, &document))
            .collect()
    }
}

const NONE: DiagnosticData = DiagnosticData::None;

fn at(line: usize, text: &'static str, occurrence: usize) -> At {
    At::Token {
        line,
        text,
        occurrence,
    }
}

/// A finding of the binding layer of `kind`, with the kind's severity.
fn found(kind: PlanKind, at: At, data: DiagnosticData) -> Expected {
    Expected {
        at,
        severity: kind.severity(),
        layer: Layer::Binding,
        kind: kind.as_str(),
        data,
    }
}

/// A finding of a script layer (contract 22), as `hbs_script.md` 20 gives its severity.
fn script(severity: Severity, layer: Layer, kind: &'static str, at: At) -> Expected {
    Expected {
        at,
        severity,
        layer,
        kind,
        data: NONE,
    }
}

/// The finding was made against the profile `profile`.
fn profile_data(profile: &str) -> DiagnosticData {
    DiagnosticData::Profile {
        profile: name(profile),
        limit: None,
    }
}

/// The finding is about the safe order of `profile` and the role name `role` (S2-C decisions
/// 39 item 2): the name the order holds or the role it leaves out.
fn order_data(profile: &str, role: &str) -> DiagnosticData {
    DiagnosticData::SafeOrder {
        profile: name(profile),
        role: name(role),
    }
}

/// The three files of one case and its profiles.
struct Files {
    pass: &'static str,
    fail: &'static str,
    diag: &'static str,
}

/// A case bound with one profile, without listed profiles, whose fail file gives one finding
/// of `kind` at `at`.
fn one(kind: PlanKind, stem: &'static str, files: Files, at: At) -> CheckCase {
    bound(
        kind,
        stem,
        files,
        CheckProfile::EcuA,
        vec![found(kind, at, NONE)],
    )
}

/// A case whose two files are bound with `profile`, without listed profiles.
fn bound(
    kind: PlanKind,
    stem: &'static str,
    files: Files,
    profile: CheckProfile,
    expected: Vec<Expected>,
) -> CheckCase {
    CheckCase {
        kind,
        stem,
        pass: files.pass,
        fail: files.fail,
        diag: files.diag,
        pass_profile: profile,
        fail_profile: profile,
        listed: &[],
        expected,
    }
}

/// Every static check of the description document, 4.13, in the order of its table.
pub fn check_cases() -> Vec<CheckCase> {
    vec![
        one(
            PlanKind::Unresolved,
            "unresolved",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/unresolved_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/unresolved_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/unresolved_fail.diag"),
            },
            at(5, "boost", 1),
        ),
        one(
            PlanKind::ArgUnknown,
            "arg_unknown",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/arg_unknown_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/arg_unknown_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/arg_unknown_fail.diag"),
            },
            at(5, "slew", 1),
        ),
        one(
            PlanKind::ArgDuplicate,
            "arg_duplicate",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/arg_duplicate_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/arg_duplicate_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/arg_duplicate_fail.diag"),
            },
            at(5, "limit", 2),
        ),
        one(
            PlanKind::ArgMissing,
            "arg_missing",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/arg_missing_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/arg_missing_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/arg_missing_fail.diag"),
            },
            at(5, "main.set", 1),
        ),
        one(
            PlanKind::PrimaryUndeclared,
            "primary_undeclared",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/primary_undeclared_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/primary_undeclared_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/primary_undeclared_fail.diag"),
            },
            at(5, "12V", 1),
        ),
        one(
            PlanKind::ValueType,
            "value_type",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/value_type_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/value_type_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/value_type_fail.diag"),
            },
            at(5, "high", 1),
        ),
        one(
            PlanKind::UnitMissing,
            "unit_missing",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/unit_missing_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/unit_missing_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/unit_missing_fail.diag"),
            },
            at(5, "2", 2),
        ),
        one(
            PlanKind::UnitUnknown,
            "unit_unknown",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/unit_unknown_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/unit_unknown_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/unit_unknown_fail.diag"),
            },
            at(5, "Volt", 1),
        ),
        one(
            PlanKind::DimensionMismatch,
            "dimension_mismatch",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/dimension_mismatch_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/dimension_mismatch_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/dimension_mismatch_fail.diag"),
            },
            at(5, "2V", 2),
        ),
        one(
            PlanKind::PathNeedsRaw,
            "path_needs_raw",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/path_needs_raw_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/path_needs_raw_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/path_needs_raw_fail.diag"),
            },
            at(5, "\"build/app.elf\"", 1),
        ),
        one(
            PlanKind::RefUnknown,
            "ref_unknown",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/ref_unknown_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/ref_unknown_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/ref_unknown_fail.diag"),
            },
            at(5, "$volts", 1),
        ),
        one(
            PlanKind::RefType,
            "ref_type",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/ref_type_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/ref_type_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/ref_type_fail.diag"),
            },
            at(6, "$state", 1),
        ),
        one(
            PlanKind::OrderOnWord,
            "order_on_word",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/order_on_word_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/order_on_word_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/order_on_word_fail.diag"),
            },
            at(5, ">", 1),
        ),
        one(
            PlanKind::RangeExceeded,
            "range_exceeded",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/range_exceeded_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/range_exceeded_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/range_exceeded_fail.diag"),
            },
            at(10, "2A", 1),
        ),
        bound(
            PlanKind::LimitExceeded,
            "limit_exceeded",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/limit_exceeded_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/limit_exceeded_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/limit_exceeded_fail.diag"),
            },
            CheckProfile::EcuA,
            vec![found(
                PlanKind::LimitExceeded,
                at(5, "20V", 1),
                DiagnosticData::Limit(limit_note(
                    "rail.vbat.max",
                    "voltage",
                    volts(16, 0),
                    volts(20, 0),
                    "arg:voltage",
                )),
            )],
        ),
        one(
            PlanKind::LimitNegative,
            "limit_negative",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/limit_negative_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/limit_negative_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/limit_negative_fail.diag"),
            },
            at(5, "-1V", 1),
        ),
        bound(
            PlanKind::LimitUnbound,
            "limit_unbound",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/limit_unbound_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/limit_unbound_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/limit_unbound_fail.diag"),
            },
            CheckProfile::CheckRoles,
            // One per limit-bound argument: `voltage`, then `limit`.
            vec![
                found(PlanKind::LimitUnbound, at(5, "aux.set", 1), NONE),
                found(PlanKind::LimitUnbound, at(5, "aux.set", 1), NONE),
            ],
        ),
        one(
            PlanKind::EnergizeUnset,
            "energize_unset",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/energize_unset_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/energize_unset_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/energize_unset_fail.diag"),
            },
            at(5, "main.on", 1),
        ),
        one(
            PlanKind::RoleUndeclared,
            "role_undeclared",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/role_undeclared_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/role_undeclared_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/role_undeclared_fail.diag"),
            },
            at(2, "aux", 1),
        ),
        one(
            PlanKind::RoleTypeMismatch,
            "role_type_mismatch",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/role_type_mismatch_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/role_type_mismatch_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/role_type_mismatch_fail.diag"),
            },
            at(2, "relay", 1),
        ),
        one(
            PlanKind::RoleDuplicate,
            "role_duplicate",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/role_duplicate_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/role_duplicate_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/role_duplicate_fail.diag"),
            },
            at(3, "main", 1),
        ),
        one(
            PlanKind::RoleUnknown,
            "role_unknown",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/role_unknown_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/role_unknown_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/role_unknown_fail.diag"),
            },
            at(5, "pump", 1),
        ),
        one(
            PlanKind::GroupMissing,
            "group_missing",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/group_missing_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/group_missing_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/group_missing_fail.diag"),
            },
            at(5, "main.arm", 1),
        ),
        CheckCase {
            listed: &[CheckProfile::EcuB],
            ..one(
                PlanKind::FeatureMissing,
                "feature_missing",
                Files {
                    pass: include_str!("../../../../fixtures/s2/checks/feature_missing_pass.hbt"),
                    fail: include_str!("../../../../fixtures/s2/checks/feature_missing_fail.hbt"),
                    diag: include_str!("../../../../fixtures/s2/checks/feature_missing_fail.diag"),
                },
                at(6, "deep_sleep", 1),
            )
        },
        one(
            PlanKind::EqNeedsTolerance,
            "eq_needs_tolerance",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/eq_needs_tolerance_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/eq_needs_tolerance_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/eq_needs_tolerance_fail.diag"),
            },
            at(5, "==", 1),
        ),
        one(
            PlanKind::WindowTooShort,
            "window_too_short",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/window_too_short_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/window_too_short_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/window_too_short_fail.diag"),
            },
            at(7, "within 50 ms", 1),
        ),
        one(
            PlanKind::StopWithoutStart,
            "stop_without_start",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/stop_without_start_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/stop_without_start_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/stop_without_start_fail.diag"),
            },
            at(5, "log", 1),
        ),
        one(
            PlanKind::StartDuplicate,
            "start_duplicate",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/start_duplicate_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/start_duplicate_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/start_duplicate_fail.diag"),
            },
            at(6, "log", 1),
        ),
        one(
            PlanKind::LeftHeld,
            "left_held",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/left_held_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/left_held_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/left_held_fail.diag"),
            },
            at(5, "ign.close", 1),
        ),
        bound(
            PlanKind::UnguardedNotAllowed,
            "unguarded_not_allowed",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/unguarded_not_allowed_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/unguarded_not_allowed_fail.hbt"),
                diag: include_str!(
                    "../../../../fixtures/s2/checks/unguarded_not_allowed_fail.diag"
                ),
            },
            CheckProfile::CheckRoles,
            vec![found(
                PlanKind::UnguardedNotAllowed,
                at(5, "link.query", 1),
                NONE,
            )],
        ),
        one(
            PlanKind::StimulusUnconfirmed,
            "stimulus_unconfirmed",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/stimulus_unconfirmed_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/stimulus_unconfirmed_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/stimulus_unconfirmed_fail.diag"),
            },
            at(7, "never", 1),
        ),
        bound(
            PlanKind::SafeWordUnknown,
            "safe_word_unknown",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/safe_word_unknown_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/safe_word_unknown_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/safe_word_unknown_fail.diag"),
            },
            CheckProfile::CheckRoles,
            vec![found(PlanKind::SafeWordUnknown, at(2, "k1", 1), NONE)],
        ),
        bound(
            PlanKind::SafeWordMissing,
            "safe_word_missing",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/safe_word_missing_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/safe_word_missing_fail.hbt"),
                diag: include_str!("../../../../fixtures/s2/checks/safe_word_missing_fail.diag"),
            },
            CheckProfile::CheckRoles,
            vec![found(PlanKind::SafeWordMissing, at(2, "k2", 1), NONE)],
        ),
        CheckCase {
            fail_profile: CheckProfile::CheckOrder,
            ..bound(
                PlanKind::SafeOrderUnknown,
                "safe_order_unknown",
                Files {
                    pass: include_str!(
                        "../../../../fixtures/s2/checks/safe_order_unknown_pass.hbt"
                    ),
                    fail: include_str!(
                        "../../../../fixtures/s2/checks/safe_order_unknown_fail.hbt"
                    ),
                    diag: include_str!(
                        "../../../../fixtures/s2/checks/safe_order_unknown_fail.diag"
                    ),
                },
                CheckProfile::EcuA,
                vec![found(
                    PlanKind::SafeOrderUnknown,
                    At::FileStart,
                    order_data("check_order", "fan"),
                )],
            )
        },
        bound(
            PlanKind::SafeOrderIncomplete,
            "safe_order_incomplete",
            Files {
                pass: include_str!("../../../../fixtures/s2/checks/safe_order_incomplete_pass.hbt"),
                fail: include_str!("../../../../fixtures/s2/checks/safe_order_incomplete_fail.hbt"),
                diag: include_str!(
                    "../../../../fixtures/s2/checks/safe_order_incomplete_fail.diag"
                ),
            },
            CheckProfile::CheckRoles,
            vec![found(
                PlanKind::SafeOrderIncomplete,
                At::FileStart,
                order_data("check_roles", "horn"),
            )],
        ),
    ]
}

/// The two files of the error corpus of design 6.9, each bound with `ecu_a` (`cycle.hbt` also
/// with `ecu_b`, which its `duts` line lists), and every finding they give.
pub fn error_corpus() -> Vec<CorpusFile> {
    vec![
        CorpusFile {
            file: "boot.hbt",
            text: TEXT_ERRORS_BOOT,
            diag: TEXT_ERRORS_BOOT_DIAG,
            profile: CheckProfile::EcuA,
            listed: &[],
            expected: vec![
                found(PlanKind::Unresolved, at(6, "acme.chamber", 1), NONE),
                found(PlanKind::RoleUndeclared, at(6, "box", 1), NONE),
                found(PlanKind::UnitMissing, at(10, "2", 2), NONE),
                found(PlanKind::LeftHeld, at(11, "main.on", 1), NONE),
                found(PlanKind::NeedsWindow, at(12, "uart.line", 1), NONE),
                found(PlanKind::UnitUnknown, at(13, "Ms", 1), NONE),
                script(
                    Severity::Error,
                    Layer::Syntax,
                    "tab-in-line",
                    at(14, "\t", 1),
                ),
                found(PlanKind::LeftHeld, at(15, "ign.close", 1), NONE),
                script(
                    Severity::Warning,
                    Layer::Structure,
                    "window-not-attached",
                    at(16, "within 3 s", 1),
                ),
                found(
                    PlanKind::NeedsHold,
                    at(17, "expect main.current in 0.1 A .. 0.5 A", 1),
                    NONE,
                ),
                script(
                    Severity::Error,
                    Layer::Structure,
                    "orphan-indent",
                    at(20, "expect uart.line contains \"READY\"", 1),
                ),
                found(
                    PlanKind::PathNeedsRaw,
                    at(21, "\"scripts\\reset.cmm\"", 1),
                    NONE,
                ),
            ],
        },
        CorpusFile {
            file: "cycle.hbt",
            text: TEXT_ERRORS_CYCLE,
            diag: TEXT_ERRORS_CYCLE_DIAG,
            profile: CheckProfile::EcuA,
            listed: &[CheckProfile::EcuB],
            expected: vec![
                found(PlanKind::LeftHeld, at(8, "main.on", 1), NONE),
                found(
                    PlanKind::DutValueMissing,
                    at(10, "$dut.var.alive_id", 1),
                    profile_data("ecu_b"),
                ),
            ],
        },
    ]
}

/// `[rail.vbat]` of the check profiles: 12 V nominal, 6 V to 16 V, at most 3 A (`ecu_a`'s).
fn rail_vbat() -> hbs_bench::Rail {
    rail(
        name("vbat"),
        volts(12, 0),
        volts(6, 0),
        volts(16, 0),
        amps(3, 0),
    )
}

/// A supply role that the rail `vbat` feeds.
fn fed_supply(role_name: &str) -> Role {
    Role {
        feeds: Some(name("vbat")),
        ..role(name(role_name), type_name("supply"), Vec::new())
    }
}

/// A relay role whose `safe` word, quotes included, is the bytes `start..end` of the profile.
fn relay_at(role_name: &str, word: &str, start: usize, end: usize) -> Role {
    Role {
        safe: Some(Spanned {
            value: name(word),
            range: ByteRange { start, end },
        }),
        ..role(name(role_name), type_name("relay"), Vec::new())
    }
}

/// The profile of `check_roles.dut.toml`: `main` (fed), `aux` (fed by no rail), `ign` and
/// `horn` (relays with the position `open`; the safe order leaves `horn` out), `k1` (the
/// position `ajar` the relay type does not have), `k2` (a relay without a position), `link`
/// (`raw@1`, whose `send` alone is allowed unguarded).
pub fn dut_check_roles() -> DutProfile {
    DutProfile {
        safe_order: Some(vec![
            name("main"),
            name("aux"),
            name("ign"),
            name("k1"),
            name("k2"),
        ]),
        allow_unguarded: vec![UnguardedRef {
            role: name("link"),
            vendor: None,
            verb: name("send"),
        }],
        ..dut_profile(
            name("check_roles"),
            vec![rail_vbat()],
            vec![
                fed_supply("main"),
                role(name("aux"), type_name("supply"), Vec::new()),
                relay_at("ign", "open", 500, 506),
                relay_at("horn", "open", 634, 640),
                relay_at("k1", "ajar", 757, 763),
                role(name("k2"), type_name("relay"), Vec::new()),
                role(name("link"), type_name("raw"), Vec::new()),
            ],
        )
    }
}

/// The profile of `check_order.dut.toml`: one fed supply `main`, and a safe order that also
/// names `fan`, which is no role of the profile.
pub fn dut_check_order() -> DutProfile {
    DutProfile {
        safe_order: Some(vec![name("main"), name("fan")]),
        ..dut_profile(
            name("check_order"),
            vec![rail_vbat()],
            vec![fed_supply("main")],
        )
    }
}

/// The effective period of two polled observers of one role in the windows of one line.
const TWO_OBSERVERS: Nanos = Nanos(2 * POLL.0);

/// The stage-1 plan `plan` with what the checks of contract 25 add to it for the same input
/// (`registry_std()` and the stage-1 profile): the effective period `period` on the window
/// observer at line `line` for each of `periods`, and a finding of the binding layer for each
/// of `added` (kind, line, the text the range covers), among the diagnostics in range order.
fn twin(
    fixture: &'static str,
    plan: &Plan,
    document: &TextDocument,
    periods: &[(u32, Nanos)],
    added: &[(PlanKind, usize, &str)],
) -> Plan {
    let mut tests = plan.tests().to_vec();
    for &(line, period) in periods {
        let found: usize = tests
            .iter_mut()
            .flat_map(|test| {
                test.setup
                    .iter_mut()
                    .chain(test.body.iter_mut())
                    .chain(test.teardown.iter_mut())
            })
            .map(|node| set_period(node, line, period))
            .sum();
        if found != 1 {
            panic!("{fixture}: line {line} is the line of {found} window observers, not one");
        }
    }
    let mut diagnostics = plan.diagnostics().to_vec();
    for &(kind, line, text) in added {
        diagnostics.push(binding(kind, token(fixture, document, line, text, 1), NONE));
    }
    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);
    Plan::assemble(PlanParts {
        files: plan.files().to_vec(),
        profile: plan.profile().cloned(),
        roles: plan.roles().to_vec(),
        scopes: plan.scopes().to_vec(),
        tests,
        slots: plan.slots().to_vec(),
        diagnostics,
        foreign: plan.foreign_diagnostics().to_vec(),
    })
}

/// Sets the effective period of every window observer at line `line` under the action
/// `node`; answers how many it set.
fn set_period(node: &mut PlanNode, line: u32, period: Nanos) -> usize {
    let PlanNodeKind::Invoke(invoke) = &mut node.kind else {
        return 0;
    };
    let mut set = 0;
    for window in &mut invoke.windows {
        for entry in &mut window.entries {
            let WindowEntry::Observer(observer) = entry else {
                continue;
            };
            if observer.step.line != line {
                continue;
            }
            if let ObservedSource::Reading(reading) = &mut observer.observation.source {
                reading.effective_period = Some(period);
                set += 1;
            }
        }
    }
    set
}

/// `pass.hbt` under the checks of contract 25: the window of line 8 holds two polled
/// observers of `main` (200 ms each), and the `expect` of line 9 compares a level by a range
/// without `for` (`needs-hold`).
pub fn plan_pass_s2() -> Plan {
    twin(
        "plan_pass_s2",
        &plan_pass(),
        &document_pass(),
        &[(9, TWO_OBSERVERS), (10, TWO_OBSERVERS)],
        &[(
            PlanKind::NeedsHold,
            9,
            "expect main.current in 0.1 A .. 0.5 A",
        )],
    )
}

pub fn runnable_pass_s2() -> RunnablePlan {
    RunnablePlan::assemble(plan_pass_s2())
}

/// `fail_current.hbt` under the checks of contract 25: as `pass`.
pub fn plan_fail_current_s2() -> Plan {
    twin(
        "plan_fail_current_s2",
        &plan_fail_current(),
        &document_fail_current(),
        &[(9, TWO_OBSERVERS), (10, TWO_OBSERVERS)],
        &[(
            PlanKind::NeedsHold,
            9,
            "expect main.current in 0.4 A .. 0.5 A",
        )],
    )
}

pub fn runnable_fail_current_s2() -> RunnablePlan {
    RunnablePlan::assemble(plan_fail_current_s2())
}

/// `fail_teardown.hbt` under the checks of contract 25: the window of line 7 holds one polled
/// observer (100 ms, an `always`: no `needs-hold`); the second test is the test of `pass`.
pub fn plan_fail_teardown_s2() -> Plan {
    twin(
        "plan_fail_teardown_s2",
        &plan_fail_teardown(),
        &document_fail_teardown(),
        &[(8, POLL), (18, TWO_OBSERVERS), (19, TWO_OBSERVERS)],
        &[(
            PlanKind::NeedsHold,
            18,
            "expect main.current in 0.1 A .. 0.5 A",
        )],
    )
}

pub fn runnable_fail_teardown_s2() -> RunnablePlan {
    RunnablePlan::assemble(plan_fail_teardown_s2())
}

/// `foreign_setpoint.hbt` under the checks of contract 25: `main.on` of line 4 energizes
/// without an earlier setting of `main` (`energize-unset`).
pub fn plan_foreign_setpoint_s2() -> Plan {
    twin(
        "plan_foreign_setpoint_s2",
        &plan_foreign_setpoint(),
        &document_foreign_setpoint(),
        &[],
        &[(PlanKind::EnergizeUnset, 4, "main.on")],
    )
}

pub fn runnable_foreign_setpoint_s2() -> RunnablePlan {
    RunnablePlan::assemble(plan_foreign_setpoint_s2())
}

/// `sim_lost` runs `pass.hbt` with `board_a`: the twin of `pass`.
pub fn plan_sim_lost_s2() -> Plan {
    plan_pass_s2()
}

/// `sim_lost` runs `pass.hbt` with `board_a`: the runnable twin of `pass`.
pub fn runnable_sim_lost_s2() -> RunnablePlan {
    runnable_pass_s2()
}
