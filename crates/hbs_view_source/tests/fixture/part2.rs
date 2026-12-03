//! The copy tests and the evidence tests of the four tables of part 2 and of the texts of the
//! strip and the notices (plan G-3; `hbs_view_source.md` 9.3, 9.9), and the properties of the
//! scenario fixture (`hbs_view_source::fixtures::scenario`, 9.11): every hand-written
//! expectation of a step is what contract 22's merged functions give for that text, and every
//! completion expectation is contract 25's table. The N-lane functions are the evidence here,
//! not code under test (`hbs_workspace.md` 27.36).

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use crate::support::InKorean;
use crate::support::korean::layer_reason_text;
use hbs_catalog::fixtures::TEXT_STD_MANIFEST;
use hbs_plan::fixtures::{CaseProfile, CaseRegistry, completion_cases};
use hbs_schema::Severity;
use hbs_script::fixtures::{TEXT_BOOT, TEXT_POWER};
use hbs_script::{Keyword, OutlineItem, Script, outline, parse, quick_fix};
use hbs_text::{ByteRange, Patch, TextBuffer, TextDocument};
use hbs_view_source::fixtures::scenario::{
    BOOT_FINAL, BOOT_PATH, COMPLETE_FINAL, COMPLETE_INITIAL, COMPLETE_PATH, ExpectedMark,
    ExpectedRow, ScenarioCase, ScenarioStep, expected_mark_table, expected_quick_fix_titles,
    expected_severity_labels, expected_token_table, scenario_cases, scenario_product_files,
    scenario_project_files,
};
use hbs_view_source::{
    CompletionUnavailable, ITEM_PACK_UNKNOWN, LAYER_NAMES, NO_ANALYSIS, OUTLINE_EMPTY,
    OUTLINE_NO_ANALYSIS, OUTLINE_NO_DOCUMENT, OUTLINE_PENDING, OUTLINE_STALE, OUTLINE_TITLE,
    QUICK_FIX_TITLES, SAVED_BYTES, SEVERITY_LABELS, STRIP_PENDING, SourceNotice, UNKNOWN_VALUE,
    mark_style, token_kind,
};
use hbs_workspace::{
    AnalysisError, ChainError, InputError, InputLimitExceeded, LayerReason, ProcedureProblem,
    ProfileProblem, ProjectFileFault, ProjectFileProblem, TestKey, TokenClass,
};

use super::{cells, section};

const UX: &str = include_str!("../../../../docs/spec/ux.md");
const SCRIPT: &str = include_str!("../../../../docs/interfaces/hbs_script.md");
const CONTRACT: &str = include_str!("../../../../docs/interfaces/hbs_view_source.md");

/// The rows of the first table under `heading`: the lines that start with `|`, without the
/// header row and the separator.
fn table_rows<'a>(document: &'a str, heading: &str) -> Vec<Vec<&'a str>> {
    section(document, heading)
        .into_iter()
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .skip(2)
        .map(cells)
        .collect()
}

/// The text between the first pair of backticks of `cell`.
fn code(cell: &str) -> &str {
    let mut parts = cell.split('`');
    parts.next();
    match parts.next() {
        Some(code) => code,
        None => panic!("no code span in {cell:?}"),
    }
}

#[test]
fn the_token_table_equals_its_copy_and_names_every_class_of_contract_22() {
    let table = expected_token_table();
    for (class, kind) in &table {
        assert_eq!(token_kind(class), *kind, "{class:?}");
    }
    let script: Vec<String> = table
        .iter()
        .filter_map(|(class, _)| match class {
            TokenClass::Script(class) => Some(format!("{class:?}")),
            TokenClass::Toml(_) => None,
        })
        .collect();
    let listed: Vec<String> = table_rows(SCRIPT, "### 26.1 `tokens`")
        .iter()
        .map(|row| code(row[0]).to_owned())
        .collect();
    assert_eq!(script, listed, "the classes of hbs_script.md 26.1");
    let toml: Vec<String> = table
        .iter()
        .filter_map(|(class, _)| match class {
            TokenClass::Toml(class) => Some(format!("{class:?}")),
            TokenClass::Script(_) => None,
        })
        .collect();
    assert_eq!(
        toml,
        ["TableKey", "Key", "Text", "Integer", "Bool", "Other"]
    );
}

#[test]
fn the_token_kinds_are_the_pairing_contract_22_recommends() {
    // `hbs_script.md` 26.1, the paragraph after the table: the six kinds and the four classes
    // without colour.
    let advice = section(SCRIPT, "### 26.1 `tokens`").join("\n");
    for (kind, classes) in [
        ("키워드", &["Keyword"][..]),
        ("이름", &["Role", "Argument", "Name"][..]),
        ("명령", &["Member"][..]),
        ("값", &["Number", "Unit", "Word"][..]),
        ("글", &["Text", "Title"][..]),
        ("주석", &["Comment"][..]),
    ] {
        let spans: Vec<String> = classes.iter().map(|class| format!("`{class}`")).collect();
        let phrase = format!("{kind} ← {}", spans.join("·"));
        assert!(
            advice.contains(&phrase),
            "no {phrase:?} in hbs_script.md 26.1"
        );
    }
    assert!(advice.contains("`Type`, `Reference`, `Operator`, `Broken`은 색이 없다"));
    for (class, kind) in expected_token_table() {
        let TokenClass::Script(script) = class else {
            continue;
        };
        let none = ["Type", "Reference", "Operator", "Broken"];
        assert_eq!(
            kind.is_none(),
            none.contains(&format!("{script:?}").as_str()),
            "{script:?}"
        );
    }
}

#[test]
fn the_mark_table_equals_its_copy() {
    let table = expected_mark_table();
    assert_eq!(table.len(), 4);
    for (severity, style) in table {
        assert_eq!(mark_style(severity), style, "{severity:?}");
    }
}

#[test]
fn the_severity_words_equal_their_copy_and_are_the_words_of_ux_3() {
    // The words are the declared pairs of the fixed vocabulary; ux.md and the copy are Korean.
    let korean: Vec<(Severity, &str)> = SEVERITY_LABELS
        .iter()
        .map(|(severity, word)| (*severity, word.phrase().korean))
        .collect();
    assert_eq!(korean, expected_severity_labels());
    let axis = |name: &str| -> Vec<String> {
        let row = UX
            .lines()
            .find(|line| line.starts_with(&format!("| {name} |")))
            .unwrap_or_else(|| panic!("ux.md 3 has no axis {name}"));
        cells(row)[1]
            .split(" / ")
            .map(|word| word.split('(').next().unwrap_or(word).trim().to_owned())
            .collect()
    };
    let diagnostics = axis("진단");
    assert_eq!(diagnostics, ["문제", "경고", "힌트"]);
    let verdicts = axis("판정");
    for (severity, word) in SEVERITY_LABELS {
        let word = word.phrase().korean;
        match severity {
            Severity::Unresolved => assert!(
                UX.lines().any(|line| line.starts_with("| 풀리지 않음 |")),
                "the fixed phrase 풀리지 않음 of ux.md 3"
            ),
            Severity::Error | Severity::Warning | Severity::Hint => {
                assert!(diagnostics.iter().any(|known| known == word), "{word}")
            }
        }
        assert!(
            !verdicts.iter().any(|verdict| verdict == word),
            "{word} is a verdict word"
        );
    }
    assert!(verdicts.iter().any(|verdict| verdict == "오류"));
}

#[test]
fn the_fix_titles_equal_their_copy_and_cover_the_kinds_with_a_fix() {
    let korean: Vec<(&str, &str)> = QUICK_FIX_TITLES
        .iter()
        .map(|(kind, title)| (*kind, title.korean))
        .collect();
    assert_eq!(korean, expected_quick_fix_titles());
    assert!(
        QUICK_FIX_TITLES
            .iter()
            .all(|(_, title)| !title.english.is_empty() && title.english != title.korean)
    );
    let kinds: Vec<&str> = table_rows(SCRIPT, "## 24. 빠른 수정")
        .iter()
        .map(|row| code(row[0]))
        .collect();
    let titled: Vec<&str> = QUICK_FIX_TITLES.iter().map(|(kind, _)| *kind).collect();
    // The script's fixes, then the one fix of a plan finding: converting a CSV draft's line
    // again (ADR 0056, package CSVD-G; `hbs_workspace::FixState::ConvertAgain`).
    let mut expected = kinds.clone();
    expected.push("unconverted-line");
    assert_eq!(
        titled, expected,
        "the kinds of hbs_script.md 24 and the draft's"
    );
}

/// The texts of `hbs_view_source.md` 9.9, keyed by the value they are the text of.
/// `text` with its cause after the first ` · ` written as the table writes it, `{원인}`
/// (FR-UXA-44: the cause is the error's own text, which the table does not copy).
fn cause_marked(text: String) -> String {
    match text.split_once(" · ") {
        Some((head, _)) => format!("{head} · {{원인}}"),
        None => text,
    }
}

fn texts() -> Vec<(&'static str, String)> {
    let reason = |reason: LayerReason| layer_reason_text(&reason);
    let profile = |problem| cause_marked(reason(LayerReason::DutProfileNotLoaded(problem)));
    let unreadable = || InputError::Read {
        path: PathBuf::from(r"C:\hbs-fixture\ecu_a.dut.toml"),
        detail: "지정된 파일을 찾을 수 없습니다. (os error 2)".to_owned(),
    };
    vec![
        ("STRIP_PENDING", STRIP_PENDING.to_owned()),
        ("NO_ANALYSIS", NO_ANALYSIS.to_owned()),
        ("UNKNOWN_VALUE", UNKNOWN_VALUE.to_owned()),
        ("ITEM_PACK_UNKNOWN", ITEM_PACK_UNKNOWN.to_owned()),
        ("SAVED_BYTES", SAVED_BYTES.to_owned()),
        ("LAYER_NAMES[Text]", LAYER_NAMES[0].1.korean.to_owned()),
        ("LAYER_NAMES[Registry]", LAYER_NAMES[1].1.korean.to_owned()),
        ("LAYER_NAMES[Bench]", LAYER_NAMES[2].1.korean.to_owned()),
        ("LayerReason::NotThisKind", reason(LayerReason::NotThisKind)),
        ("LayerReason::NotToml", reason(LayerReason::NotToml)),
        (
            "LayerReason::RegistryLoading",
            reason(LayerReason::RegistryLoading),
        ),
        (
            "LayerReason::ProjectFile(_)",
            cause_marked(reason(LayerReason::ProjectFile(ProjectFileFault::File {
                path: Arc::from(std::path::Path::new(r"C:\hbs-fixture\hbstudio.toml")),
                problem: ProjectFileProblem::Limit(InputLimitExceeded::Bytes {
                    size: 2_097_153,
                    limit: 2_097_152,
                }),
            }))),
        ),
        (
            "LayerReason::NoDutProfile",
            reason(LayerReason::NoDutProfile),
        ),
        (
            "LayerReason::DutProfileNotLoaded(Chain(_))",
            profile(ProfileProblem::Chain(ChainError::Input(unreadable()))),
        ),
        (
            "LayerReason::DutProfileNotLoaded(Findings(_))",
            profile(ProfileProblem::Findings(Arc::from([]))),
        ),
        (
            "LayerReason::DutProfileNotLoaded(Procedures(_))",
            profile(ProfileProblem::Procedures(ProcedureProblem::Input(
                unreadable(),
            ))),
        ),
        (
            "LayerReason::DutProfileNotLoaded(Procedures(NotUnicode))",
            profile(ProfileProblem::Procedures(ProcedureProblem::NotUnicode {
                path: Arc::from(std::path::Path::new(r"C:\hbs-fixture\ecu_a.proc.hbt")),
            })),
        ),
        (
            "LayerReason::PathNotUnicode",
            reason(LayerReason::PathNotUnicode),
        ),
        ("OUTLINE_TITLE", OUTLINE_TITLE.to_owned()),
        ("OUTLINE_EMPTY", OUTLINE_EMPTY.to_owned()),
        ("OUTLINE_NO_DOCUMENT", OUTLINE_NO_DOCUMENT.to_owned()),
        ("OUTLINE_PENDING", OUTLINE_PENDING.to_owned()),
        ("OUTLINE_STALE", OUTLINE_STALE.to_owned()),
        ("OUTLINE_NO_ANALYSIS", OUTLINE_NO_ANALYSIS.to_owned()),
        (
            "CompletionUnavailable(NoAnalysis)",
            SourceNotice::CompletionUnavailable(CompletionUnavailable::NoAnalysis).korean(),
        ),
        (
            "CompletionUnavailable(Refused(UnknownDocument))",
            SourceNotice::CompletionUnavailable(CompletionUnavailable::Refused(
                AnalysisError::UnknownDocument,
            ))
            .korean(),
        ),
        ("FixStale", SourceNotice::FixStale.korean()),
    ]
}

#[test]
fn every_text_of_part_2_is_stated_in_the_contract_table() {
    let rows = table_rows(CONTRACT, "### 9.9 2부의 글");
    for (value, text) in texts() {
        let Some(row) = rows.iter().find(|row| code(row[0]) == value) else {
            panic!("hbs_view_source.md 9.9 has no row for {value}");
        };
        assert_eq!(code(row[1]), text, "{value}");
    }
}

/// The 1-based number of the line that holds `offset`.
fn line_of(document: &TextDocument, offset: usize) -> u32 {
    let lines = document.lines();
    let index = lines.partition_point(|line| line.range.end <= offset);
    let number = lines.get(index).map_or(lines.len(), |line| line.number);
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// The text of the 1-based line `number`, without its ending.
fn line_text(document: &TextDocument, number: u32) -> &str {
    let Some(line) = document
        .lines()
        .iter()
        .find(|line| line.number as u32 == number)
    else {
        panic!("no line {number}");
    };
    match document.text(line.content) {
        Some(text) => text,
        None => panic!("line {number} has no text"),
    }
}

fn document(text: &str) -> TextDocument {
    match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("not a text: {error:?}"),
    }
}

/// The text-layer findings of `script` as the scenario writes them.
fn marks(document: &TextDocument, script: &Script) -> Vec<ExpectedMark> {
    script
        .diagnostics
        .iter()
        .map(|diagnostic| ExpectedMark {
            kind: diagnostic.kind.0,
            severity: diagnostic.severity,
            line: line_of(document, diagnostic.range.start),
        })
        .collect()
}

/// The outline of `script` as the scenario writes it.
fn rows(document: &TextDocument, items: &[OutlineItem]) -> Vec<(String, u32, u32)> {
    items
        .iter()
        .map(|item| {
            let label = match &item.title {
                Some(title) => title.clone(),
                None => match item.kind {
                    hbs_script::OutlineKind::Setup => Keyword::Setup.as_str().to_owned(),
                    hbs_script::OutlineKind::Teardown => Keyword::Teardown.as_str().to_owned(),
                    hbs_script::OutlineKind::Step => Keyword::Step.as_str().to_owned(),
                    hbs_script::OutlineKind::Test => Keyword::Test.as_str().to_owned(),
                    hbs_script::OutlineKind::Group => Keyword::Group.as_str().to_owned(),
                },
            };
            let Some(line) = document.line(item.line) else {
                panic!("an outline line is not in the text");
            };
            (label, item.depth, line.number as u32)
        })
        .collect()
}

/// The buffer's text after `patches`.
fn apply(buffer: &mut TextBuffer, patches: &[Patch]) -> String {
    if let Err(error) = buffer.apply(patches) {
        panic!("the patches were refused: {error:?}");
    }
    buffer.snapshot().as_str().to_owned()
}

fn line_range(document: &TextDocument, number: u32) -> Range<usize> {
    let Some(line) = document
        .lines()
        .iter()
        .find(|line| line.number as u32 == number)
    else {
        panic!("no line {number}");
    };
    line.content.start..line.content.end
}

fn case(name: &str) -> ScenarioCase {
    match scenario_cases().into_iter().find(|case| case.name == name) {
        Some(case) => case,
        None => panic!("no scenario case {name}"),
    }
}

#[test]
fn the_scenario_files_are_the_owners_bytes() {
    let project = scenario_project_files();
    let paths: Vec<&str> = project.iter().map(|file| file.path).collect();
    assert_eq!(paths, [BOOT_PATH, "commands/power.hbt", COMPLETE_PATH]);
    assert_eq!(project[0].bytes, TEXT_BOOT.as_bytes());
    assert_eq!(project[1].bytes, TEXT_POWER.as_bytes());
    assert_eq!(project[2].bytes, COMPLETE_INITIAL.as_bytes());
    // The import line of `boot.hbt` names the command file from the test's folder.
    assert!(TEXT_BOOT.starts_with("import '../commands/power.hbt'\n"));
    let product = scenario_product_files();
    assert_eq!(product.len(), 7);
    assert_eq!(product[0].bytes, TEXT_STD_MANIFEST.as_bytes());
    for file in &product {
        let Some(inner) = file.path.strip_prefix("std/") else {
            panic!("{} is not in the pack folder std", file.path);
        };
        assert!(
            TEXT_STD_MANIFEST.contains(&format!("\"{inner}\"")),
            "the std manifest does not list {inner}"
        );
    }
    assert!(TEXT_STD_MANIFEST.starts_with("id = \"std\"\n"));
    for case in scenario_cases() {
        let Some(file) = project.iter().find(|file| file.path == case.path) else {
            panic!("case {} has no file", case.name);
        };
        assert_eq!(file.bytes, case.initial.as_bytes(), "{}", case.name);
    }
}

/// Walks the boot case with contract 22's functions in place of the view and the service.
#[test]
fn the_boot_steps_are_what_contract_22_gives_for_each_text() {
    let case = case("boot");
    let mut buffer = TextBuffer::new(document(case.initial));
    let mut script = parse(&buffer.snapshot());
    let mut steps = case.steps.iter();
    let mut saved = false;
    for step in steps.by_ref() {
        let text = buffer.snapshot();
        match step {
            ScenarioStep::RevealBeforeAnalysis { key, line } => {
                let TestKey::Title(title) = key else {
                    panic!("the boot case reveals a test by its title");
                };
                let found = outline(&script).into_iter().find(|item| {
                    item.kind == hbs_script::OutlineKind::Test
                        && item.title.as_deref() == Some(title.as_ref())
                });
                let Some(found) = found else {
                    panic!("no test {title}");
                };
                assert_eq!(rows(&text, &[found])[0].2, *line);
                // The test has no `id` line, so design 6.7 names it by its title.
                assert!(!text.as_str().contains("\n  id "));
            }
            ScenarioStep::Settle | ScenarioStep::StaleBeforeSettle => {}
            ScenarioStep::TextMarks(expected) => {
                assert_eq!(marks(&text, &script), *expected);
            }
            ScenarioStep::Outline {
                rows: expected,
                activate,
            } => {
                let actual = rows(&text, &outline(&script));
                let expected: Vec<(String, u32, u32)> = expected
                    .iter()
                    .map(|row: &ExpectedRow| (row.label.to_owned(), row.depth, row.line))
                    .collect();
                assert_eq!(actual, expected);
                assert!(*activate < expected.len());
            }
            ScenarioStep::MoveLine { line, by, after } => {
                let index = (*line - 1) as usize;
                let moved = text.lines()[index].id;
                if let Err(error) = buffer.move_lines(index..index + 1, *by as isize) {
                    panic!("the move was refused: {error:?}");
                }
                let text = buffer.snapshot();
                let target = (i64::from(*line) + i64::from(*by)) as u32;
                let line_now = text.lines()[(target - 1) as usize].id;
                assert_eq!(line_now, moved, "the moved line kept its id");
                for (number, expected) in after {
                    assert_eq!(line_text(&text, *number), *expected, "line {number}");
                }
                script = parse(&text);
            }
            ScenarioStep::PasteAtEnd { line, text: pasted } => {
                let at = line_range(&text, *line).end;
                let patch = Patch {
                    range: ByteRange { start: at, end: at },
                    text: (*pasted).to_owned(),
                };
                apply(&mut buffer, &[patch]);
                script = parse(&buffer.snapshot());
            }
            ScenarioStep::QuickFix { line, kind, after } => {
                let Some(diagnostic) = script
                    .diagnostics
                    .iter()
                    .find(|diagnostic| {
                        diagnostic.kind.0 == *kind
                            && line_of(&text, diagnostic.range.start) == *line
                    })
                    .cloned()
                else {
                    panic!("no {kind} on line {line}");
                };
                let patches = match quick_fix(&text, &script, &diagnostic) {
                    Ok(patches) => patches,
                    Err(refusal) => panic!("no fix for {kind}: {refusal:?}"),
                };
                apply(&mut buffer, &patches);
                let text = buffer.snapshot();
                for (number, expected) in after {
                    assert_eq!(line_text(&text, *number), *expected, "line {number}");
                }
                script = parse(&text);
            }
            ScenarioStep::Save { bytes } => {
                assert_eq!(text.as_str(), *bytes);
                saved = true;
            }
            ScenarioStep::Complete { .. } => panic!("the boot case completes nothing"),
        }
    }
    assert!(saved, "the boot case ends with a save");
    assert_eq!(buffer.snapshot().as_str(), BOOT_FINAL);
}

#[test]
fn the_completion_step_is_contract_25s_case() {
    let case = case("completion");
    let Some(ScenarioStep::Complete {
        case: name,
        typed,
        labels,
        accept,
        after,
    }) = case
        .steps
        .iter()
        .find(|step| matches!(step, ScenarioStep::Complete { .. }))
        .cloned()
    else {
        panic!("the completion case has no completion step");
    };
    let Some(table) = completion_cases()
        .into_iter()
        .find(|table| table.name == name)
    else {
        panic!("contract 25 has no case {name}");
    };
    assert_eq!(format!("{}{typed}", case.initial), table.text);
    assert_eq!(table.offset, table.text.len(), "the caret is at the end");
    assert_eq!(
        table.profile,
        CaseProfile::None,
        "stage 2 completes without a profile"
    );
    assert_eq!(
        table.registry,
        CaseRegistry::Std,
        "the product place holds the std pack"
    );
    assert!(table.imports.is_empty());
    assert!(table.procedures.is_none());
    let expected: Vec<String> = table
        .expected
        .candidates
        .iter()
        .map(|candidate| candidate.label.clone())
        .collect();
    assert_eq!(labels, expected);
    assert_eq!(table.expected.omitted, 0);
    let Some(chosen) = table.expected.candidates.get(accept) else {
        panic!("no candidate {accept}");
    };
    let mut buffer = TextBuffer::new(document(&table.text));
    assert_eq!(apply(&mut buffer, &chosen.patches), after);
    assert_eq!(after, COMPLETE_FINAL);
    assert!(case.steps.contains(&ScenarioStep::Save {
        bytes: COMPLETE_FINAL,
    }));
}
