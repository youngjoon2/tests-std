//! The editor scenario of stage 2 (contract row c2; S2-CG plan 1.2 wave 3, 5.4, 8.1;
//! `hbs_view_source.md` 9.11): the files of a small project and of the product pack place,
//! the scenario cases with their steps and hand-written expectations, and the second copies of
//! the four tables of part 2 (plan G-3). Read by the tests of this crate (package S2-G9) and of
//! `hbstudio` (package S2-G10, the joined run).
//!
//! The scenario asserts the text layer only (plan OD-45): what the registry and bench layers
//! show changes with package S2-G11 and is asserted there and over hand-built analyses.
//!
//! Every byte is taken from its owner's fixture or written here by hand. The test texts are
//! contract 22's (`hbs_script::fixtures`), the std pack's files contract 24's
//! (`hbs_catalog::fixtures`), the completion labels contract 25's one table
//! (`hbs_plan::fixtures::completion_cases()`, by reference, plan OD-3). No path of the
//! repository is written here (`fixtures/README.md`, the addendum rule 1): a test writes these
//! files into a scratch folder.

use hbs_catalog::fixtures::{
    TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST, TEXT_STD_RAW,
    TEXT_STD_RELAY, TEXT_STD_SUPPLY,
};
use hbs_plan::fixtures::completion_cases;
use hbs_schema::Severity;
use hbs_script::fixtures::{TEXT_BOOT, TEXT_POWER};
use hbs_ui::editor::{MarkStyle, TokenKind};
use hbs_workspace::{TestKey, TokenClass, TomlTokenClass};

/// One file a test writes: its path relative to the folder it belongs in (`/` separators) and
/// its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenarioFile {
    pub path: &'static str,
    pub bytes: &'static [u8],
}

/// The path of the boot case's document in the project folder.
pub const BOOT_PATH: &str = "tests/boot.hbt";

/// The path of the completion case's document in the project folder.
pub const COMPLETE_PATH: &str = "tests/complete.hbt";

/// The completion case's document before the typing: the text of the completion case
/// `roles_without_a_profile` of contract 25 without the two typed bytes `ma`.
pub const COMPLETE_INITIAL: &str = "uses supply main\ntest Roles\n  ";

/// The project folder of the scenario: the example project's test `boot.hbt` and the command
/// file its `import` line names, and the completion case's document. No `hbstudio.toml`: the
/// project file is `NotFound` and the registry is the product place's (`hbs_workspace.md`
/// 27.30 item 3), which is all the text layer and completion without a profile need.
pub fn scenario_project_files() -> Vec<ScenarioFile> {
    vec![
        ScenarioFile {
            path: BOOT_PATH,
            bytes: TEXT_BOOT.as_bytes(),
        },
        ScenarioFile {
            path: "commands/power.hbt",
            bytes: TEXT_POWER.as_bytes(),
        },
        ScenarioFile {
            path: COMPLETE_PATH,
            bytes: COMPLETE_INITIAL.as_bytes(),
        },
    ]
}

/// The product pack place of the scenario: the stage-2 std pack, its manifest and its six type
/// files, in a folder named after its id (`hbs_files.md` 19: `<place>\<pack id>\pack.toml`).
pub fn scenario_product_files() -> Vec<ScenarioFile> {
    vec![
        ScenarioFile {
            path: "std/pack.toml",
            bytes: TEXT_STD_MANIFEST.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/supply.type.toml",
            bytes: TEXT_STD_SUPPLY.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/relay.type.toml",
            bytes: TEXT_STD_RELAY.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/debugger.type.toml",
            bytes: TEXT_STD_DEBUGGER.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/console.type.toml",
            bytes: TEXT_STD_CONSOLE.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/can.type.toml",
            bytes: TEXT_STD_CAN.as_bytes(),
        },
        ScenarioFile {
            path: "std/types/raw.type.toml",
            bytes: TEXT_STD_RAW.as_bytes(),
        },
    ]
}

/// A finding of the text layer: its kind's spelling, its severity and the 1-based line its
/// range starts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedMark {
    pub kind: &'static str,
    pub severity: Severity,
    pub line: u32,
}

/// One row of the outline panel: its label, its depth and the 1-based line of its entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedRow {
    pub label: &'static str,
    pub depth: u32,
    pub line: u32,
}

/// One step of a scenario case, in the order it runs. Lines are 1-based and are the lines of
/// the text at that step. "Settled" means: the registry is ready and the analysis of the
/// document's current revision is published and drawn (`run_until_parked`; no sleep).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScenarioStep {
    /// Right after the view is made, before any analysis of the document is published: reveal
    /// the test `key` (`NavTarget::Test`). Until the first analysis is published the view
    /// holds the reveal pending (`SourceViewFrame::pending_reveal` is `key`) and reports no
    /// `TargetGone`; once it is published, the caret is at the start of line `line` and
    /// nothing waits.
    RevealBeforeAnalysis { key: TestKey, line: u32 },
    /// Wait until settled.
    Settle,
    /// The findings of the text layer of the published analysis are exactly these, in order,
    /// and the widget's frame has a mark over each one's range that is not stale.
    TextMarks(Vec<ExpectedMark>),
    /// The outline panel, with the shared selection on the document, shows exactly `rows` and
    /// is not stale; activating row `activate` (`enter`) puts the caret at the start of that
    /// row's line.
    Outline {
        rows: Vec<ExpectedRow>,
        activate: usize,
    },
    /// Put the caret at the start of line `line` and move that line by `by` (`alt-up` for -1,
    /// `alt-down` for +1): one history step; the line keeps its `LineId`; the lines numbered
    /// in `after` read so.
    MoveLine {
        line: u32,
        by: i32,
        after: Vec<(u32, &'static str)>,
    },
    /// Put the caret at the end of line `line` and paste `text` (one history step; a paste is
    /// no typing, so it raises no completion menu).
    PasteAtEnd { line: u32, text: &'static str },
    /// Before the analysis of the new revision is published (nothing settled since the last
    /// edit): the strip shows the text layer as stale, and every mark the widget draws is
    /// drawn stale.
    StaleBeforeSettle,
    /// Put the caret on the mark of the text-layer finding of kind `kind` on line `line` and
    /// ask for its quick fix (`ShowQuickFixes`): the menu has one row, the fix's title
    /// (`quick_fix_title(kind)`); accept it (`enter`): one history step, and the lines
    /// numbered in `after` read so.
    QuickFix {
        line: u32,
        kind: &'static str,
        after: Vec<(u32, &'static str)>,
    },
    /// With the caret at the end of the text, type `typed` one scalar at a time and settle:
    /// the completion menu's labels are `labels`, which are contract 25's completion case
    /// `case` (`hbs_plan::fixtures::completion_cases()`), in its order. Accept row `accept`
    /// (`enter`): one history step, and the text is `after`.
    Complete {
        case: &'static str,
        typed: &'static str,
        labels: Vec<String>,
        accept: usize,
        after: &'static str,
    },
    /// Save the document: the file's bytes are `bytes`.
    Save { bytes: &'static str },
}

/// One case: a document of the project folder, opened in a source view over the real
/// workspace services, and its steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioCase {
    pub name: &'static str,
    /// The document's path in the project folder ([`scenario_project_files`]).
    pub path: &'static str,
    /// Its bytes before the first step: the bytes of that file.
    pub initial: &'static str,
    pub steps: Vec<ScenarioStep>,
}

/// The boot case's file after its steps: `boot.hbt` with lines 14 and 15 swapped and, under
/// the second, a window one level deeper.
pub const BOOT_FINAL: &str = concat!(
    "import '../commands/power.hbt'\n",
    "uses supply main\n",
    "uses relay ign\n",
    "uses debugger probe\n",
    "uses console uart\n",
    "\n",
    "setup                                           # 파일 범위: 이 파일의 테스트들 앞에 한 번\n",
    "  call power_up psu=main sw=ign limit=2A\n",
    "  probe.connect\n",
    "  probe.load image=$dut.image.app\n",
    "\n",
    "teardown\n",
    "  probe.halt\n",
    "  main.off\n",
    "  ign.open\n",
    "    within 1 s\n",
    "      expect main.output == off\n",
    "\n",
    "test Boot banner and current\n",
    "  about 실행을 시작한 뒤 3초 안에 부팅 메시지와 소비 전류를 확인한다\n",
    "  duts ecu_a ecu_b\n",
    "\n",
    "  step Start the target\n",
    "    probe.reset mode=halt\n",
    "    probe.go\n",
    "      within 3 s\n",
    "        expect uart.line contains $dut.var.boot_banner\n",
    "        expect main.current in 0.1 A .. 0.5 A for 200 ms\n",
    "\n",
    "test Marker in RAM\n",
    "  about 부팅 뒤 메모리 표식을 확인한다\n",
    "  wait until probe.var name=\"boot_state\" == 3 timeout 5 s\n",
    "  expect probe.read32 addr=0x20000000 == 0xCAFE0001\n",
);

/// The completion case's file after its steps: `ma` completed to the role `main`.
pub const COMPLETE_FINAL: &str = "uses supply main\ntest Roles\n  main";

/// The cases of the scenario (`hbs_view_source.md` 9.11).
///
/// - `boot`: the example project's `boot.hbt`. A reveal of the second test asked before the
///   first analysis lands on it; the outline rows and their activation; a line move that
///   keeps the line's id; a pasted window right after an action line (design 6.9's
///   `window-not-attached`), its mark, its stale mark after the next edit, and its quick fix,
///   after which the mark is gone; the saved bytes.
/// - `completion`: typing `ma` on a line head of a test gives the labels of contract 25's case
///   `roles_without_a_profile` (no DUT profile: stage 2's completion has none until package
///   S2-G11, `hbs_workspace.md` 27.33 item 7); accepting the first gives `main`.
///
/// Panics when contract 25's table has no case of a name this fixture names: the fixture and
/// the table disagree.
pub fn scenario_cases() -> Vec<ScenarioCase> {
    vec![
        ScenarioCase {
            name: "boot",
            path: BOOT_PATH,
            initial: TEXT_BOOT,
            steps: vec![
                ScenarioStep::RevealBeforeAnalysis {
                    key: TestKey::Title("Marker in RAM".into()),
                    line: 28,
                },
                ScenarioStep::Settle,
                ScenarioStep::TextMarks(Vec::new()),
                ScenarioStep::Outline {
                    rows: vec![
                        ExpectedRow {
                            label: "setup",
                            depth: 0,
                            line: 7,
                        },
                        ExpectedRow {
                            label: "teardown",
                            depth: 0,
                            line: 12,
                        },
                        ExpectedRow {
                            label: "Boot banner and current",
                            depth: 0,
                            line: 17,
                        },
                        ExpectedRow {
                            label: "Start the target",
                            depth: 1,
                            line: 21,
                        },
                        ExpectedRow {
                            label: "Marker in RAM",
                            depth: 0,
                            line: 28,
                        },
                    ],
                    activate: 2,
                },
                ScenarioStep::MoveLine {
                    line: 14,
                    by: 1,
                    after: vec![(14, "  main.off"), (15, "  ign.open")],
                },
                ScenarioStep::Settle,
                ScenarioStep::TextMarks(Vec::new()),
                ScenarioStep::PasteAtEnd {
                    line: 15,
                    text: "\n  within 1 s\n    expect main.output == off",
                },
                ScenarioStep::Settle,
                ScenarioStep::TextMarks(vec![ExpectedMark {
                    kind: "window-not-attached",
                    severity: Severity::Warning,
                    line: 16,
                }]),
                ScenarioStep::QuickFix {
                    line: 16,
                    kind: "window-not-attached",
                    after: vec![
                        (15, "  ign.open"),
                        (16, "    within 1 s"),
                        (17, "      expect main.output == off"),
                    ],
                },
                ScenarioStep::StaleBeforeSettle,
                ScenarioStep::Settle,
                ScenarioStep::TextMarks(Vec::new()),
                ScenarioStep::Save { bytes: BOOT_FINAL },
            ],
        },
        ScenarioCase {
            name: "completion",
            path: COMPLETE_PATH,
            initial: COMPLETE_INITIAL,
            steps: vec![
                ScenarioStep::Settle,
                ScenarioStep::Complete {
                    case: "roles_without_a_profile",
                    typed: "ma",
                    labels: completion_labels("roles_without_a_profile"),
                    accept: 0,
                    after: COMPLETE_FINAL,
                },
                ScenarioStep::Save {
                    bytes: COMPLETE_FINAL,
                },
            ],
        },
    ]
}

/// The labels of contract 25's completion case `name`, in its order: the one table, read by
/// reference (plan OD-3, 5.4).
fn completion_labels(name: &str) -> Vec<String> {
    let Some(case) = completion_cases()
        .into_iter()
        .find(|case| case.name == name)
    else {
        panic!("hbs_plan::fixtures::completion_cases() has no case {name:?}");
    };
    case.expected
        .candidates
        .into_iter()
        .map(|candidate| candidate.label)
        .collect()
}

/// The second copy of `token_kind` (plan G-3), written from `ux.md` 9 "구문 색" and the class
/// lists of `hbs_script.md` 26.1 and `hbs_workspace.md` 27.32: every class, in declaration
/// order, with its colour kind (`None`: `editor.foreground`).
pub fn expected_token_table() -> Vec<(TokenClass, Option<TokenKind>)> {
    use hbs_script::TokenClass as S;
    vec![
        (TokenClass::Script(S::Keyword), Some(TokenKind::Keyword)),
        (TokenClass::Script(S::Role), Some(TokenKind::Name)),
        (TokenClass::Script(S::Member), Some(TokenKind::Command)),
        (TokenClass::Script(S::Argument), Some(TokenKind::Name)),
        (TokenClass::Script(S::Name), Some(TokenKind::Name)),
        (TokenClass::Script(S::Type), None),
        (TokenClass::Script(S::Number), Some(TokenKind::Literal)),
        (TokenClass::Script(S::Unit), Some(TokenKind::Literal)),
        (TokenClass::Script(S::Word), Some(TokenKind::Literal)),
        (TokenClass::Script(S::Text), Some(TokenKind::Text)),
        (TokenClass::Script(S::Reference), None),
        (TokenClass::Script(S::Operator), None),
        (TokenClass::Script(S::Comment), Some(TokenKind::Comment)),
        (TokenClass::Script(S::Title), Some(TokenKind::Text)),
        (TokenClass::Script(S::Broken), None),
        (
            TokenClass::Toml(TomlTokenClass::TableKey),
            Some(TokenKind::Keyword),
        ),
        (TokenClass::Toml(TomlTokenClass::Key), Some(TokenKind::Name)),
        (
            TokenClass::Toml(TomlTokenClass::Text),
            Some(TokenKind::Text),
        ),
        (
            TokenClass::Toml(TomlTokenClass::Integer),
            Some(TokenKind::Literal),
        ),
        (
            TokenClass::Toml(TomlTokenClass::Bool),
            Some(TokenKind::Literal),
        ),
        (
            TokenClass::Toml(TomlTokenClass::Other),
            Some(TokenKind::Literal),
        ),
    ]
}

/// The second copy of `mark_style`: every severity of contract 14 with its mark style.
pub fn expected_mark_table() -> Vec<(Severity, MarkStyle)> {
    vec![
        (Severity::Error, MarkStyle::Error),
        (Severity::Warning, MarkStyle::Warning),
        (Severity::Unresolved, MarkStyle::Unresolved),
        (Severity::Hint, MarkStyle::Hint),
    ]
}

/// The second copy of `SEVERITY_LABELS`, in its order.
pub fn expected_severity_labels() -> Vec<(Severity, &'static str)> {
    vec![
        (Severity::Error, "문제"),
        (Severity::Warning, "경고"),
        (Severity::Unresolved, "풀리지 않음"),
        (Severity::Hint, "힌트"),
    ]
}

/// The second copy of `QUICK_FIX_TITLES`, in its order.
pub fn expected_quick_fix_titles() -> Vec<(&'static str, &'static str)> {
    vec![
        ("tab-in-indent", "줄 머리의 탭을 모두 공백으로 바꾸기"),
        ("tab-in-line", "줄 안의 탭을 공백으로 바꾸기"),
        ("space-not-ascii", "특수 공백을 ASCII 공백으로 바꾸기"),
        ("quote-not-ascii", "따옴표를 ASCII 따옴표로 바꾸기"),
        ("unit-not-ascii", "단위를 ASCII 글자로 쓰기"),
        ("window-not-attached", "창을 한 단계 들여 쓰기"),
        ("unconverted-line", "이 줄 다시 변환"),
    ]
}
