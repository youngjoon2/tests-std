//! The one hand table of completion (S2-C plan, contract 25 "Completion"; section 8, request
//! N-5): written from design 5 (the order of the categories), design 6.10 (what each place
//! offers), the staged std pack's `supply.type.toml` and `relay.type.toml`, and the profile
//! `ecu_a.dut.toml`. The G lane reuses this table and writes none of its own.
//!
//! Every case's text is a whole test file with the caret at its end. The registry is
//! `hbs_catalog::fixtures::std_registry()`; the profile, when the case has one, is
//! `hbs_bench::fixtures::dut_ecu_a()`. Nothing here calls `complete`.

use hbs_text::{ByteRange, Patch};

use crate::{Candidate, CandidateKind, Completion};

/// The profile a completion case binds against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseProfile {
    /// No profile: only the roles of the `uses` lines are offered.
    None,
    /// `hbs_bench::fixtures::dut_ecu_a()`.
    EcuA,
}

/// One case: the file, the caret and the completion `complete` must give there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCase {
    pub name: &'static str,
    /// The whole test file, parsed as it is.
    pub text: &'static str,
    /// The caret: a byte offset into `text`.
    pub offset: usize,
    pub profile: CaseProfile,
    pub expected: Completion,
}

/// The candidates of `labels`, in order, each inserted at the caret `end` in place of the
/// `typed` bytes before it.
fn replacing(kind: CandidateKind, end: usize, typed: usize, labels: &[&str]) -> Vec<Candidate> {
    labels
        .iter()
        .map(|label| Candidate {
            label: (*label).to_owned(),
            kind,
            patches: vec![Patch {
                range: ByteRange {
                    start: end - typed,
                    end,
                },
                text: (*label).to_owned(),
            }],
            help: None,
        })
        .collect()
}

fn case(
    name: &'static str,
    text: &'static str,
    profile: CaseProfile,
    candidates: Vec<Candidate>,
) -> CompletionCase {
    CompletionCase {
        name,
        text,
        offset: text.len(),
        profile,
        expected: Completion {
            candidates,
            omitted: 0,
        },
    }
}

/// The verbs of `supply@1` on an action line: the base verbs in file order, then the verbs of
/// the groups the DUT role needs (`main` needs `protection` in `ecu_a`), in file order.
const VERBS: &str = "uses supply main\ntest Verbs\n  main.";

/// The same place with `se` typed: the verbs whose name starts with it.
const VERBS_TYPED: &str = "uses supply main\ntest Verbs\n  main.se";

/// The levels of `supply@1` in a condition outside a window: an `expect` there reads levels
/// only (design 6.6), so the group event `trip` is not offered.
const READINGS: &str = "uses supply main\ntest Readings\n  expect main.";

/// The required parameters the line does not write yet, in declared order.
const ARGUMENTS: &str = "uses supply main\ntest Arguments\n  main.set ";

/// The words of the enumeration of `output`, in declared order, `unknown` included.
const WORDS: &str = "uses supply main\ntest Words\n  expect main.output == ";

/// The units of the dimension of `voltage` after a number, in the order of the unit table.
const UNITS: &str = "uses supply main\ntest Units\n  main.set voltage=12";

/// The `$dut.` values of the profile whose type fits `voltage`, in the order of
/// `DutProfile::values` (`max_current` is a current).
const DUT_VALUES: &str = "uses supply main\ntest Values\n  main.set voltage=$dut.";

/// A role of the profile that has no `uses` line: choosing it inserts the line too.
const ROLE_WITHOUT_USES: &str = "uses supply main\ntest Roles\n  ig";

/// Without a profile, the roles of the `uses` lines only.
const ROLE_WITHOUT_PROFILE: &str = "uses supply main\ntest Roles\n  ma";

/// The first line of every case: where `InsertUses` puts a new `uses` line.
const FIRST_LINE: &str = "uses supply main\n";

/// The completion cases, one per category of design 5 and per place of design 6.10.
pub fn completion_cases() -> Vec<CompletionCase> {
    let member = CandidateKind::Member;
    let role_ign = Candidate {
        label: "ign".to_owned(),
        kind: CandidateKind::Role,
        patches: vec![
            Patch {
                range: ByteRange {
                    start: FIRST_LINE.len(),
                    end: FIRST_LINE.len(),
                },
                text: "uses relay ign\n".to_owned(),
            },
            Patch {
                range: ByteRange {
                    start: ROLE_WITHOUT_USES.len() - 2,
                    end: ROLE_WITHOUT_USES.len(),
                },
                text: "ign".to_owned(),
            },
        ],
        help: None,
    };
    vec![
        case(
            "verbs_after_a_role",
            VERBS,
            CaseProfile::EcuA,
            replacing(
                member,
                VERBS.len(),
                0,
                &["set", "on", "off", "set_ovp", "set_ocp", "clear_trip"],
            ),
        ),
        case(
            "verbs_with_a_prefix",
            VERBS_TYPED,
            CaseProfile::EcuA,
            replacing(member, VERBS_TYPED.len(), 2, &["set", "set_ovp", "set_ocp"]),
        ),
        case(
            "levels_in_a_condition",
            READINGS,
            CaseProfile::EcuA,
            replacing(
                member,
                READINGS.len(),
                0,
                &["voltage", "current", "setpoint", "output"],
            ),
        ),
        case(
            "missing_arguments",
            ARGUMENTS,
            CaseProfile::EcuA,
            ["voltage", "limit"]
                .into_iter()
                .map(|label| Candidate {
                    label: label.to_owned(),
                    kind: CandidateKind::Argument,
                    patches: vec![Patch {
                        range: ByteRange {
                            start: ARGUMENTS.len(),
                            end: ARGUMENTS.len(),
                        },
                        text: format!("{label}="),
                    }],
                    help: None,
                })
                .collect(),
        ),
        case(
            "words_of_an_enumeration",
            WORDS,
            CaseProfile::EcuA,
            replacing(
                CandidateKind::Word,
                WORDS.len(),
                0,
                &["on", "off", "tripped", "unknown"],
            ),
        ),
        case(
            "units_of_a_dimension",
            UNITS,
            CaseProfile::EcuA,
            replacing(
                CandidateKind::Unit,
                UNITS.len(),
                0,
                &["uV", "mV", "V", "kV"],
            ),
        ),
        case(
            "dut_values_of_the_type",
            DUT_VALUES,
            CaseProfile::EcuA,
            replacing(
                CandidateKind::DutValue,
                DUT_VALUES.len(),
                "$dut.".len(),
                &[
                    "$dut.rail.vbat.nominal",
                    "$dut.rail.vbat.min",
                    "$dut.rail.vbat.max",
                ],
            ),
        ),
        case(
            "a_role_without_uses",
            ROLE_WITHOUT_USES,
            CaseProfile::EcuA,
            vec![role_ign],
        ),
        case(
            "roles_without_a_profile",
            ROLE_WITHOUT_PROFILE,
            CaseProfile::None,
            replacing(
                CandidateKind::Role,
                ROLE_WITHOUT_PROFILE.len(),
                2,
                &["main"],
            ),
        ),
    ]
}
