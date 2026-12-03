//! Package SLOT-N3 (ADR 0067; `scenario-csv.md` 「슬롯 시간과 순서 기대, 대응표 판 4」): the CSV
//! conversion of slots, ordered expectations, end reads and absences against the hand fixtures
//! of `fixtures/s13/slot/csv/`. The registry is `hbs_catalog::fixtures::registry_csv_slot`: the
//! std types and the version 4 map `slot-map.toml`. The slip each case catches is named on it.

use hbs_catalog::fixtures::{registry_csv_slot, registry_csv_slot_with};
use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry};
use hbs_plan::scenario_csv::{Format, HEADER, Reason, Refusal, convert, draft};
use hbs_plan::{Length, PlanInput, ProjectedKind, SourceFile, build, project};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::language::Language;
use hbs_script::UnconvertedReason;
use hbs_text::TextDocument;

/// The five hand pairs: the name, the CSV, its `.hbt`, and the standard CSV the `.hbt` converts
/// back to when it is not the input (`.std.csv`).
const PAIRS: [(&str, &str, &str, Option<&str>); 5] = [
    (
        "d_same_slot",
        include_str!("../../../../fixtures/s13/slot/csv/d_same_slot.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/d_same_slot.hbt"),
        Some(include_str!(
            "../../../../fixtures/s13/slot/csv/d_same_slot.std.csv"
        )),
    ),
    (
        "g_action_window",
        include_str!("../../../../fixtures/s13/slot/csv/g_action_window.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/g_action_window.hbt"),
        None,
    ),
    (
        "same_key",
        include_str!("../../../../fixtures/s13/slot/csv/same_key.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/same_key.hbt"),
        Some(include_str!(
            "../../../../fixtures/s13/slot/csv/same_key.std.csv"
        )),
    ),
    (
        "level_end",
        include_str!("../../../../fixtures/s13/slot/csv/level_end.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/level_end.hbt"),
        Some(include_str!(
            "../../../../fixtures/s13/slot/csv/level_end.std.csv"
        )),
    ),
    (
        "absent",
        include_str!("../../../../fixtures/s13/slot/csv/absent.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/absent.hbt"),
        None,
    ),
];

const WAIT_OVER_WINDOW: &str =
    include_str!("../../../../fixtures/s13/slot/csv/wait_over_window.csv");
const WAIT_OVER_WINDOW_DRAFT: &str =
    include_str!("../../../../fixtures/s13/slot/csv/wait_over_window.draft.hbt");
const REVERSE_REFUSALS: &str = include_str!("../../../../fixtures/s13/slot/csv/reverse.refusals");
/// The files `reverse.refusals` names.
const REFUSED: [(&str, &str); 2] = [
    (
        "no_continue.hbt",
        include_str!("../../../../fixtures/s13/slot/csv/no_continue.hbt"),
    ),
    (
        "within_full.hbt",
        include_str!("../../../../fixtures/s13/slot/csv/within_full.hbt"),
    ),
];

fn doc(text: &str) -> TextDocument {
    TextDocument::parse(text.as_bytes()).unwrap_or_else(|e| panic!("invalid hand document: {e:?}"))
}

/// The word of a reason in the hand files (`reverse.refusals`).
fn word(reason: &Reason) -> &'static str {
    match reason {
        Reason::Syntax => "syntax",
        Reason::Params => "params",
        Reason::Unresolved => "unresolved",
        Reason::Unmapped => "unmapped",
        Reason::Conflict => "conflict",
        Reason::Structure => "structure",
        Reason::Timing => "timing",
        Reason::Limit => "limit",
        Reason::Declaration => "declaration",
    }
}

/// The refusals of a conversion as (line, reason, English detail).
fn said(refusals: &[Refusal]) -> Vec<(usize, Reason, String)> {
    refusals
        .iter()
        .map(|r| (r.line, r.reason.clone(), r.detail.clone()))
        .collect()
}

/// SLOT-N3 criterion 1: each of the five hand pairs converts from CSV to the bytes of its
/// `.hbt`, in the strict conversion and the draft, and back to the bytes of its standard CSV
/// (`.std.csv`, else the input); the standard CSV converts to the same `.hbt`. The slips these
/// catch: an expectation and an action of one slot refused, `on fail continue` missing, the
/// expectations not under the `slot` line or after the actions, two rows of one key written as
/// two `expect` lines, an end read without `at end`, an absence as an `expect`, an expectation
/// row's time written as W beside an action, a reverse that writes the rows in another order.
#[test]
fn the_five_pairs_convert_both_ways_to_their_hand_bytes() {
    let reg = registry_csv_slot();
    assert!(
        reg.csv_commands().errors().is_empty(),
        "{:?}",
        reg.problems()
    );
    for (name, csv, hbt, standard) in PAIRS {
        assert_eq!(
            convert(&doc(csv), Format::Csv, &reg).as_deref(),
            Ok(hbt),
            "{name}"
        );
        let made = draft(&doc(csv), &reg).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(made.text, hbt, "{name}");
        assert_eq!(made.unconverted_lines(), 0, "{name}");
        let standard = standard.unwrap_or(csv);
        assert_eq!(
            convert(&doc(hbt), Format::Hbt, &reg).as_deref(),
            Ok(standard),
            "{name}"
        );
        assert_eq!(
            convert(&doc(standard), Format::Csv, &reg).as_deref(),
            Ok(hbt),
            "{name}"
        );
        // The `.hbt` is a file of the language: no finding of the script.
        assert!(
            hbs_script::parse(&doc(hbt)).diagnostics.is_empty(),
            "{name}"
        );
    }
}

/// SLOT-N3 criterion 2: a slot with an expectation whose direct waits are its window or more has
/// no `.hbt` form. The strict conversion refuses each row of the slot with `Timing` and the
/// contract's detail in both languages, and the draft keeps both rows as `timing` lines. The
/// slips these catch: the slot written with a wait that overruns it, one row of the slot
/// refused alone, a detail of the earlier rule (`slot 1 / 1 · 10 ms`).
#[test]
fn waits_that_fill_the_window_of_an_expectation_are_a_different_interval() {
    let reg = registry_csv_slot();
    let refused = convert(&doc(WAIT_OVER_WINDOW), Format::Csv, &reg).unwrap_err();
    let detail = "the direct waits fill the slot's window".to_owned();
    assert_eq!(
        said(&refused),
        [
            (2, Reason::Timing, detail.clone()),
            (3, Reason::Timing, detail)
        ]
    );
    for refusal in &refused {
        assert_eq!(
            refusal.detail_in(Language::Korean),
            "직접 대기가 슬롯의 창을 채움"
        );
        assert_eq!(
            WAIT_OVER_WINDOW.lines().nth(refusal.line - 1),
            Some(refusal.original.as_str())
        );
    }
    let made = draft(&doc(WAIT_OVER_WINDOW), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(made.text, WAIT_OVER_WINDOW_DRAFT);
    assert_eq!(made.unconverted, [(UnconvertedReason::Timing, 2)]);
    assert_eq!(made.converted, 0);
    // One millisecond less of waiting is a slot of the expectation and the wait.
    let fits = WAIT_OVER_WINDOW.replace("waitTime=20,10", "waitTime=9,10");
    assert_eq!(
        convert(&doc(&fits), Format::Csv, &reg).as_deref(),
        Ok(
            "uses can BUS_B\ntest 1\n  on fail continue\n  step 1\n    slot 10 ms\n      # rx\n      expect BUS_B.frame id=0x100 == hex\"0102\"\n    wait 9 ms\n"
        )
    );
}

/// SLOT-N3 criterion 3: the two refusals of `reverse.refusals` (`hbs-csv-refusals 1`) stand on
/// their line with their reason and detail, and nothing else is refused: a test without
/// `on fail continue` on its `test` line, a window at block position on its `within` line (not
/// the expectation under it). The slips these catch: a test that stops at a failure written to
/// CSV, the `within … full` step still taken, the refusal handed down to the lines under it.
///
/// The hand table gives the refusal of `within_full.hbt` the line 7, the `step 2` line; the
/// contract (`scenario-csv.md` 「`.hbt` → CSV」: 「그 `within` 줄이 `Structure`」) and FR-VER-8 put it
/// on the `within` line, line 8 of that file. The conversion follows the contract, and this test
/// takes the line of that entry from the file's `within` line (reported to the lead session as
/// a fault of the hand table); the rest of the entry, and the other entry whole, are the table's.
#[test]
fn the_reverse_refusals_are_the_hand_table() {
    let reg = registry_csv_slot();
    let mut lines = REVERSE_REFUSALS.lines();
    assert_eq!(lines.next(), Some("hbs-csv-refusals 1"));
    let within = REFUSED[1]
        .1
        .lines()
        .position(|line| line.trim_start().starts_with("within "))
        .map(|at| at + 1)
        .unwrap_or_else(|| panic!("within_full.hbt has a within line"));
    let expected: Vec<String> = lines
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| match line.strip_prefix("within_full.hbt:7 ") {
            Some(rest) => format!("within_full.hbt:{within} {rest}"),
            None => line.to_owned(),
        })
        .collect();
    assert_eq!(expected.len(), 2, "{expected:?}");
    let mut written = Vec::new();
    for (file, text) in REFUSED {
        for refusal in convert(&doc(text), Format::Hbt, &reg).unwrap_err() {
            written.push(format!(
                "{file}:{} {} {}",
                refusal.line,
                word(&refusal.reason),
                refusal.detail
            ));
        }
    }
    assert_eq!(written, expected);
    // The Korean details of the contract.
    let korean: Vec<String> = REFUSED
        .iter()
        .flat_map(|(_, text)| convert(&doc(text), Format::Hbt, &reg).unwrap_err())
        .map(|refusal| refusal.detail_in(Language::Korean).to_owned())
        .collect();
    assert_eq!(
        korean,
        [
            "CSV는 실패 뒤에도 다음 슬롯을 돎: on fail continue를 씀",
            "블록 자리의 창은 CSV 슬롯이 아님: slot으로 씀"
        ]
    );
}

/// The CSV map entry `ExpectNoState`: an absence of the level `state` of `can@1`.
fn absent_level() -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["ExpectNoState".to_owned()],
        kind: CsvKind::Absent,
        device: hbs_schema::TypeId::parse("can@1"),
        member: name("state"),
        role: CsvRole::Parameter(name("network")),
        omit: Default::default(),
        params: Vec::new(),
    }
}

/// SLOT-N3 criterion 4 (the part the registry decides): an absence whose reading is a level is
/// that entry's pack declaration error with the cause `absent / event`, on its rows only. The
/// slips these catch: an absence of a level converted to a `never` that the plan reads as a
/// level, the whole conversion refused for one entry.
#[test]
fn an_absence_of_a_level_is_a_declaration_error_of_its_rows() {
    let reg = registry_csv_slot_with(vec![absent_level()]);
    let csv = format!(
        "{HEADER}\n1,1,SendCanMsgOnce,network=BUS_A;id=1;data=01,0,\n1,2,ExpectNoState,network=BUS_A,10,\n"
    );
    assert_eq!(
        said(&convert(&doc(&csv), Format::Csv, &reg).unwrap_err()),
        [(
            3,
            Reason::Declaration,
            "ExpectNoState · absent / event".to_owned()
        )]
    );
    let made = draft(&doc(&csv), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(made.unconverted, [(UnconvertedReason::Declaration, 1)]);
    assert_eq!(made.converted, 1);
}

/// `slot W` steps back to CSV (`scenario-csv.md` 「`.hbt` → CSV」): what has no CSV row is refused
/// on its own line with its cause, and the rows beside it are not. The slips these catch: a
/// level `expect` in a slot taken as a CSV expectation at the slot's start, a `then` line of
/// another key taken, a `never` with a condition or a hold written as an absence, a slot whose
/// waits fill it, `slot 0`, a `wait 0 ms` whose time cell would read as W, an empty slot.
#[test]
fn what_a_slot_step_cannot_say_in_csv_is_refused_on_its_line() {
    let reg = registry_csv_slot();
    let file = |lines: &str| {
        format!("uses can BUS_A\nuses supply main\ntest 1\n  on fail continue\n  step 1\n{lines}")
    };
    let cases: [(&str, Vec<(usize, Reason)>); 8] = [
        // A level `expect` without `at end` (and the role `BUS_A` no line uses).
        (
            "    slot 10 ms\n      expect main.output == on\n    main.on\n",
            vec![(1, Reason::Structure), (7, Reason::Structure)],
        ),
        // A `then` line of another key.
        (
            "    slot 10 ms\n      expect BUS_A.frame id=1 == hex\"01\"\n        then BUS_A.frame id=2 == hex\"02\"\n",
            vec![(8, Reason::Structure)],
        ),
        // A `never` with a condition, and one with a hold (the script's own finding
        // `hold-not-allowed` stands on that line too).
        (
            "    slot 10 ms\n      never BUS_A.frame id=1 == hex\"01\"\n      never BUS_A.frame id=2 for 5 ms\n",
            vec![
                (7, Reason::Structure),
                (8, Reason::Syntax),
                (8, Reason::Structure),
            ],
        ),
        // Two `expect` lines of one key: the second (0x1 is 1).
        (
            "    slot 10 ms\n      expect BUS_A.frame id=1 == hex\"01\"\n      expect BUS_A.frame id=0x1 == hex\"02\"\n",
            vec![(8, Reason::Structure)],
        ),
        // Waits that fill the slot: on the `slot` line.
        (
            "    slot 10 ms\n      expect BUS_A.frame id=1 == hex\"01\"\n    wait 10 ms\n",
            vec![(6, Reason::Timing)],
        ),
        // `slot 0`.
        (
            "    slot 0 ms\n      expect BUS_A.frame id=1 == hex\"01\"\n",
            vec![(6, Reason::Timing)],
        ),
        // A wait of 0 in a slot.
        (
            "    slot 10 ms\n    BUS_A.send id=1 data=hex\"01\"\n    wait 0 ms\n",
            vec![(8, Reason::Timing)],
        ),
        // An end read of an event.
        (
            "    slot 10 ms\n      expect BUS_A.frame id=1 == hex\"01\" at end\n",
            vec![(7, Reason::Structure)],
        ),
    ];
    for (lines, expected) in cases {
        let text = file(&format!("{lines}    main.off\n"));
        let refused = convert(&doc(&text), Format::Hbt, &reg).unwrap_err();
        let got: Vec<(usize, Reason)> =
            refused.iter().map(|r| (r.line, r.reason.clone())).collect();
        assert_eq!(got, expected, "{text}\n{refused:?}");
    }
    // A slot with nothing under it and nothing after it: the step has no CSV row.
    let empty = "test 1\n  on fail continue\n  step 1\n    slot 10 ms\n";
    assert_eq!(
        said(&convert(&doc(empty), Format::Hbt, &reg).unwrap_err()),
        [(
            3,
            Reason::Structure,
            "a step without lines has no CSV row".to_owned()
        )]
    );
}
/// One step of a plan's projection: its test, its title, and its slot's length, start in the
/// chain and marks, and its parts.
type Step = (String, String, Option<(Length, Length, usize)>, usize);

/// The steps of the plan `build` gives for `text` with `reg`, the roles bound to the types of
/// their `uses` lines. Until the engine runs slots (SLOT-N2) a slot is `not-in-this-stage`
/// (J177); the plan has no other error.
fn timeline(text: &str, reg: &Registry) -> Vec<Step> {
    let document = doc(text);
    let script = hbs_script::parse(&document);
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &digest('a'))],
        registry: reg,
        dut: None,
        pack_groups: &[],
        listed: &[],
    });
    assert!(
        plan.diagnostics()
            .iter()
            .all(|d| d.kind.0 == "not-in-this-stage"
                || !matches!(
                    d.severity,
                    hbs_schema::Severity::Error | hbs_schema::Severity::Unresolved
                )),
        "{text}\n{:?}",
        plan.diagnostics()
    );
    let projection = project(&plan, 0).unwrap_or_else(|e| panic!("{e:?}"));
    let mut steps = Vec::new();
    for test in projection.tests {
        for step in test.body {
            let ProjectedKind::Step { title, slot, parts } = step.kind else {
                panic!("{step:?}")
            };
            steps.push((
                test.title.clone(),
                title.unwrap_or_default(),
                slot.map(|slot| (slot.length, slot.from, slot.marks.len())),
                parts.len(),
            ));
        }
    }
    steps
}

/// SLOT-N3 criterion 7: the plan of each hand `.hbt` and the plan of its conversion to CSV and
/// back have the same timeline: each step's slot, its place in the chain, its marks and its
/// parts. The slips these catch: a way back that loses a slot, a mark or a line, or makes a
/// plain step of a slot.
#[test]
fn the_plans_timeline_is_the_same_in_both_directions() {
    let reg = registry_csv_slot();
    for (name, _, hbt, _) in PAIRS {
        let there = convert(&doc(hbt), Format::Hbt, &reg).unwrap_or_else(|e| panic!("{e:?}"));
        let back = convert(&doc(&there), Format::Csv, &reg).unwrap_or_else(|e| panic!("{e:?}"));
        let planned = timeline(hbt, &reg);
        assert!(
            planned.iter().any(|(_, _, slot, _)| slot.is_some()),
            "{name}"
        );
        assert_eq!(timeline(&back, &reg), planned, "{name}");
    }
}
