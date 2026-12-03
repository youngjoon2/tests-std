//! The one hand table of completion (S2-C plan, contract 25 "Completion"; section 8, request
//! N-5): written from design 5 (the order of the categories), design 6.10 (what each place
//! offers), section 15 items 62 to 65 of the description document (the places beyond design
//! 6.10), the stage-2 std pack's `supply.type.toml` and `relay.type.toml`, the demo pack's
//! `fan.type.toml` and `commands/fan.hbt`, and the profile `ecu_a.dut.toml`. The G lane
//! reuses this table and writes none of its own.
//!
//! Contract 27 row b (package S2-CGb3) added the line-head keywords (the lines `hbs_script.md`
//! 19.1 lets stand at the place, in the order of design 6.2, before the roles, each with the
//! help of `hbs_catalog::KEYWORD_ENTRIES`; section 8) and the `$name`s (after the `$dut.`
//! values, in the order of the lines that declare them), and renamed the roles of the case past
//! the bound so that no keyword starts with their prefix.
//!
//! Package S2-N9c added the levels of an `always` in a window: an event there is always
//! refused (`always-on-event`), so completion does not offer one (section 8).
//!
//! Package FX-ASK2 added the person lines `ask` and `operator` to the keywords of a body and
//! of a section (they are item lines, `hbs_script.md` 19.1) and the case of a `setup`; a
//! window still offers its four lines only.
//!
//! Every case's text is a whole test file with the caret at its end. The registry is
//! `hbs_catalog::fixtures::std_registry()` or `registry_demo()` ([`CaseRegistry`]); the
//! profile, when the case has one, is `hbs_bench::fixtures::dut_ecu_a()`. Nothing here calls
//! `complete`.

use hbs_catalog::keyword_entry;
use hbs_script::Keyword;
use hbs_text::{ByteRange, Patch};

use crate::{COMPLETION_ITEMS_MAX, Candidate, CandidateKind, Completion};

/// The profile a completion case binds against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseProfile {
    /// No profile: only the roles of the `uses` lines are offered.
    None,
    /// `hbs_bench::fixtures::dut_ecu_a()`.
    EcuA,
}

/// The registry a completion case binds against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseRegistry {
    /// `hbs_catalog::fixtures::std_registry()`.
    Std,
    /// `hbs_catalog::fixtures::registry_demo()`: the std types, the pack type `demo.fan` and
    /// the pack group `demo.spin_up`.
    Demo,
}

/// One case: the file, the files it reaches, the caret and the completion `complete` must give
/// there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCase {
    pub name: &'static str,
    /// The whole test file, parsed as it is.
    pub text: String,
    /// The files the `import` lines of `text` name, in line order: the `k`-th import line
    /// names input file `k + 1`.
    pub imports: Vec<&'static str>,
    /// The procedure file of the profile (`call dut.<name>`), the input file after the
    /// imports. Only with [`CaseProfile::EcuA`].
    pub procedures: Option<&'static str>,
    pub registry: CaseRegistry,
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

/// A case of one file with the std registry, nothing cut.
fn case(
    name: &'static str,
    text: &'static str,
    profile: CaseProfile,
    candidates: Vec<Candidate>,
) -> CompletionCase {
    CompletionCase {
        name,
        text: text.to_owned(),
        imports: Vec::new(),
        procedures: None,
        registry: CaseRegistry::Std,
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

/// The levels of `supply@1` in an `always` in a window: `always` holds its condition through
/// the span (design 6.6) and an event is an instant, so an event there is always refused
/// (`always-on-event`, package S2-N9c) and the group event `trip`, which an `expect` in the
/// same window is offered, is not.
const ALWAYS_IN_A_WINDOW: &str =
    "uses supply main\ntest Always\n  main.on\n    within 1 s\n      always main.";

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

/// The groups a `call` can name (section 15 item 65), in this order: the file's own groups in
/// file order (`warm_up`, `cool_down`), those of the file its `import` names (`settle`), the
/// procedures of the profile with `dut.` (`dut.reset_board`), the group commands of the
/// registry (`demo.spin_up`, with the help its command file's `about` gives the registry). The
/// groups of the files carry no `about`: whether a file group's `about` is its candidate's help
/// is not decided (section 8).
const GROUPS: &str = "import 'lib.hbt'\ngroup warm_up\n  wait 1 s\ngroup cool_down\n  wait 1 s\ntest Groups\n  call ";

/// The file `GROUPS` imports.
const GROUPS_IMPORTED: &str = "group settle\n  wait 1 s\n";

/// The procedure file of the profile in the case `GROUPS`.
const GROUPS_PROCEDURES: &str = "group reset_board\n  wait 1 s\n";

/// The type names of the registry after `uses`, each once, in the registry's order, with the
/// type's help (only `demo.fan` declares one).
const TYPES: &str = "uses ";

/// The help of `demo.fan@1` (`fan.type.toml`).
const FAN_HELP: &str = "제품이 모르는 팩의 타입이다. 속도를 정하고, 돌리고, 멈춘다";

/// The help of `demo.spin_up@1`: the `about` line of `commands/fan.hbt`.
const SPIN_UP_HELP: &str = "팬을 정한 속도로 돌린다";

/// How many roles the case past the bound declares: five more than
/// [`COMPLETION_ITEMS_MAX`].
const PAST_THE_BOUND: usize = COMPLETION_ITEMS_MAX + 5;

/// An empty line of a test: the keywords a test takes there (its header lines, `setup`,
/// `teardown` and its body lines without `always` and `never`, which need a window), in the
/// order of design 6.2, then the roles of the `uses` lines.
const KEYWORDS_IN_A_TEST: &str = "uses supply main\ntest Keywords\n  ";

/// The same place with `s` typed: the keywords and roles that start with it (no role of
/// `ecu_a` does).
const KEYWORDS_TYPED: &str = "uses supply main\ntest Keywords\n  s";

/// The file's depth with `te` typed: `test` and `teardown`, and no role (a command line does
/// not stand at the file's depth).
const KEYWORDS_OF_THE_FILE: &str = "uses supply main\nte";

/// An empty line in a window: the four lines a window takes, and no role. No `ask` and no
/// `operator`: a window does not wait for a person (`ask-in-window`, `operator-in-window`).
const KEYWORDS_IN_A_WINDOW: &str =
    "uses supply main\ntest Window\n  main.on\n    within 1 s\n      ";

/// An empty line of a test's `setup` (package FX-ASK2): the item lines a section takes
/// (`hbs_script.md` 19.1: no loop, no `step`, no `always` and `never` outside a window), the
/// person lines among them, in the order of design 6.2, then the roles of the `uses` lines.
const KEYWORDS_IN_A_SETUP: &str = "uses supply main\ntest Setup\n  setup\n    ";

/// The keywords of [`KEYWORDS_IN_A_SETUP`], in the order of design 6.2.
const SETUP_KEYWORDS: [Keyword; 11] = [
    Keyword::Within,
    Keyword::Expect,
    Keyword::Wait,
    Keyword::Let,
    Keyword::Call,
    Keyword::Start,
    Keyword::Update,
    Keyword::Stop,
    Keyword::Attach,
    Keyword::Ask,
    Keyword::Operator,
];

/// The keywords of [`KEYWORDS_IN_A_TEST`], in the order of design 6.2. The person lines `ask`
/// and `operator` are body lines (package FX-ASK2) and come last.
const TEST_KEYWORDS: [Keyword; 23] = [
    Keyword::About,
    Keyword::Id,
    Keyword::Tags,
    Keyword::Duts,
    Keyword::Needs,
    Keyword::On,
    Keyword::Watch,
    Keyword::Setup,
    Keyword::Teardown,
    Keyword::Step,
    Keyword::Within,
    Keyword::Expect,
    Keyword::Wait,
    Keyword::Let,
    Keyword::Call,
    Keyword::Start,
    Keyword::Update,
    Keyword::Stop,
    Keyword::Attach,
    Keyword::Repeat,
    Keyword::For,
    Keyword::Ask,
    Keyword::Operator,
];

/// A value place in a group: the `$dut.` values of the profile whose type fits, then the
/// group's value parameters whose type fits (`psu` is a role parameter, so no value).
const REFERENCES_IN_A_GROUP: &str =
    "uses supply main\ngroup warm\n  param psu supply\n  param level voltage\n  psu.set voltage=$";

/// A value place in a loop of a test, without a profile: the `let` above it and the loop
/// variable, in line order, whose type fits; the `let` of a current does not fit a voltage.
const REFERENCES_IN_A_TEST: &str = "uses supply main\ntest References\n  let v = main.voltage\n  for each level in 11 V, 12 V\n    let i = main.current\n    main.set voltage=$";

/// The keyword candidates of `keywords`, each inserted at the caret `end` in place of the
/// `typed` bytes before it, with the help of its catalogue entry.
fn keywords(end: usize, typed: usize, keywords: &[Keyword]) -> Vec<Candidate> {
    keywords
        .iter()
        .map(|keyword| Candidate {
            label: keyword.as_str().to_owned(),
            kind: CandidateKind::Keyword,
            patches: vec![Patch {
                range: ByteRange {
                    start: end - typed,
                    end,
                },
                text: keyword.as_str().to_owned(),
            }],
            help: Some(keyword_entry(*keyword).help.to_owned()),
        })
        .collect()
}

/// The first line of every case: where `InsertUses` puts a new `uses` line.
const FIRST_LINE: &str = "uses supply main\n";

/// The completion cases, one per category of design 5 and per place of design 6.10 and of
/// section 15 items 62 to 65, one past [`COMPLETION_ITEMS_MAX`], and the line-head keywords
/// and the `$name`s of contract 27 row b (section 8).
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
                &[
                    "voltage",
                    "current",
                    "setpoint",
                    "output",
                    "protection_state",
                ],
            ),
        ),
        case(
            "levels_in_an_always_of_a_window",
            ALWAYS_IN_A_WINDOW,
            CaseProfile::EcuA,
            replacing(
                member,
                ALWAYS_IN_A_WINDOW.len(),
                0,
                &[
                    "voltage",
                    "current",
                    "setpoint",
                    "output",
                    "protection_state",
                ],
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
                    // FX-MEAS (GEN-V-09): the rail `main` feeds, after the profile's values.
                    "$dut.role.main.rail.nominal",
                    "$dut.role.main.rail.min",
                    "$dut.role.main.rail.max",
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
        groups_after_call(),
        types_after_uses(),
        roles_past_the_bound(),
        case(
            "keywords_and_roles_at_a_line_head",
            KEYWORDS_IN_A_TEST,
            CaseProfile::None,
            keywords(KEYWORDS_IN_A_TEST.len(), 0, &TEST_KEYWORDS)
                .into_iter()
                .chain(replacing(
                    CandidateKind::Role,
                    KEYWORDS_IN_A_TEST.len(),
                    0,
                    &["main"],
                ))
                .collect(),
        ),
        case(
            "keywords_with_a_prefix",
            KEYWORDS_TYPED,
            CaseProfile::EcuA,
            keywords(
                KEYWORDS_TYPED.len(),
                1,
                &[Keyword::Setup, Keyword::Step, Keyword::Start, Keyword::Stop],
            ),
        ),
        case(
            "keywords_of_the_file_depth",
            KEYWORDS_OF_THE_FILE,
            CaseProfile::None,
            keywords(
                KEYWORDS_OF_THE_FILE.len(),
                2,
                &[Keyword::Test, Keyword::Teardown],
            ),
        ),
        case(
            "keywords_in_a_window",
            KEYWORDS_IN_A_WINDOW,
            CaseProfile::None,
            keywords(
                KEYWORDS_IN_A_WINDOW.len(),
                0,
                &[
                    Keyword::Expect,
                    Keyword::Always,
                    Keyword::Never,
                    Keyword::Let,
                ],
            ),
        ),
        case(
            "keywords_and_roles_in_a_setup",
            KEYWORDS_IN_A_SETUP,
            CaseProfile::None,
            keywords(KEYWORDS_IN_A_SETUP.len(), 0, &SETUP_KEYWORDS)
                .into_iter()
                .chain(replacing(
                    CandidateKind::Role,
                    KEYWORDS_IN_A_SETUP.len(),
                    0,
                    &["main"],
                ))
                .collect(),
        ),
        case(
            "references_in_a_group",
            REFERENCES_IN_A_GROUP,
            CaseProfile::EcuA,
            replacing(
                CandidateKind::DutValue,
                REFERENCES_IN_A_GROUP.len(),
                1,
                &[
                    "$dut.rail.vbat.nominal",
                    "$dut.rail.vbat.min",
                    "$dut.rail.vbat.max",
                    // FX-MEAS (GEN-V-09): the rail `main` feeds, before the names.
                    "$dut.role.main.rail.nominal",
                    "$dut.role.main.rail.min",
                    "$dut.role.main.rail.max",
                ],
            )
            .into_iter()
            .chain(replacing(
                CandidateKind::Reference,
                REFERENCES_IN_A_GROUP.len(),
                1,
                &["$level"],
            ))
            .collect(),
        ),
        case(
            "references_in_a_test",
            REFERENCES_IN_A_TEST,
            CaseProfile::None,
            replacing(
                CandidateKind::Reference,
                REFERENCES_IN_A_TEST.len(),
                1,
                &["$v", "$level"],
            ),
        ),
    ]
}

/// The case `GROUPS`: every source of a group a `call` names, in the order of section 15
/// item 65.
fn groups_after_call() -> CompletionCase {
    let mut candidates = replacing(
        CandidateKind::Group,
        GROUPS.len(),
        0,
        &[
            "warm_up",
            "cool_down",
            "settle",
            "dut.reset_board",
            "demo.spin_up",
        ],
    );
    if let Some(spin_up) = candidates.last_mut() {
        spin_up.help = Some(SPIN_UP_HELP.to_owned());
    }
    CompletionCase {
        imports: vec![GROUPS_IMPORTED],
        procedures: Some(GROUPS_PROCEDURES),
        registry: CaseRegistry::Demo,
        ..case("groups_after_call", GROUPS, CaseProfile::EcuA, candidates)
    }
}

/// The case `TYPES`: the type names of the demo registry in its order, each with its help.
fn types_after_uses() -> CompletionCase {
    let mut candidates = replacing(
        CandidateKind::Type,
        TYPES.len(),
        0,
        &[
            "can", "console", "debugger", "demo.fan", "raw", "relay", "supply",
        ],
    );
    for candidate in &mut candidates {
        if candidate.label == "demo.fan" {
            candidate.help = Some(FAN_HELP.to_owned());
        }
    }
    CompletionCase {
        registry: CaseRegistry::Demo,
        ..case("types_after_uses", TYPES, CaseProfile::None, candidates)
    }
}

/// More roles than [`COMPLETION_ITEMS_MAX`] without a profile, `q` typed (no keyword starts
/// with it): the first ones in the order of the `uses` lines, and the number past the bound in
/// `omitted`.
fn roles_past_the_bound() -> CompletionCase {
    let mut text = String::new();
    for k in 0..PAST_THE_BOUND {
        text.push_str(&format!("uses supply q{k}\n"));
    }
    text.push_str("test Roles\n  q");
    let labels: Vec<String> = (0..COMPLETION_ITEMS_MAX).map(|k| format!("q{k}")).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let candidates = replacing(CandidateKind::Role, text.len(), 1, &labels);
    CompletionCase {
        name: "roles_past_the_bound",
        offset: text.len(),
        imports: Vec::new(),
        procedures: None,
        registry: CaseRegistry::Std,
        profile: CaseProfile::None,
        expected: Completion {
            candidates,
            omitted: PAST_THE_BOUND - COMPLETION_ITEMS_MAX,
        },
        text,
    }
}
