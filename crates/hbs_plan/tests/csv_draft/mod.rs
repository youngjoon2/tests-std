//! ADR 0056 (`scenario-csv.md` 「초안 가져오기」, `hbs_plan.md` 「CSV 초안」): the CSV draft
//! import, its `unconverted` lines, the plan that refuses them, converting a line again, and
//! the rules of the CSV map of version 2 in both directions. The hand pairs are in
//! `fixtures/s7/csv/draft/`; the registry is `hbs_catalog::fixtures::registry_csv_draft`.

use hbs_catalog::fixtures::{registry_csv_draft, registry_csv_draft_with};
use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry};
use hbs_plan::scenario_csv::{
    Format, Reason, ReconvertRefusal, convert, draft, reconvert, unconverted_label,
    unconverted_line, unconverted_lines,
};
use hbs_plan::{DutInput, PlanInput, Selection, SourceFile, build, build_run_selected};
use hbs_schema::fixtures::digest;
use hbs_schema::language::Language;
use hbs_schema::{Name, Severity};
use hbs_script::UnconvertedReason as R;
use hbs_text::{TextBuffer, TextDocument};
use proptest::prelude::*;

/// The hand pairs of `fixtures/s7/csv/draft/`: each name with its CSV and its `.hbt` under the
/// slot rules (ADR 0067), which `fixtures/s13/slot/csv/restated/draft/` writes again; `timing` is
/// the new draft of a different observation interval of `fixtures/s13/slot/csv/draft/`, and
/// `timing-restated` the earlier one, which now converts.
const PAIRS: [(&str, &str, &str); 15] = [
    (
        "strict",
        include_str!("../../../../fixtures/s7/csv/draft/strict.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/strict.hbt"),
    ),
    (
        "unresolved",
        include_str!("../../../../fixtures/s7/csv/draft/unresolved.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/unresolved.hbt"),
    ),
    (
        "param",
        include_str!("../../../../fixtures/s7/csv/draft/param.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/param.hbt"),
    ),
    (
        "conflict",
        include_str!("../../../../fixtures/s7/csv/draft/conflict.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/conflict.hbt"),
    ),
    (
        "structure",
        include_str!("../../../../fixtures/s7/csv/draft/structure.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/structure.hbt"),
    ),
    (
        "timing",
        include_str!("../../../../fixtures/s13/slot/csv/draft/timing.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/draft/timing.hbt"),
    ),
    (
        "timing-restated",
        include_str!("../../../../fixtures/s7/csv/draft/timing.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/timing.hbt"),
    ),
    (
        "declaration",
        include_str!("../../../../fixtures/s7/csv/draft/declaration.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/declaration.hbt"),
    ),
    (
        "slot",
        include_str!("../../../../fixtures/s7/csv/draft/slot.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/slot.hbt"),
    ),
    (
        "hold",
        include_str!("../../../../fixtures/s7/csv/draft/hold.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/hold.hbt"),
    ),
    (
        "v2-words",
        include_str!("../../../../fixtures/s7/csv/draft/v2-words.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/v2-words.hbt"),
    ),
    (
        "v2-unit",
        include_str!("../../../../fixtures/s7/csv/draft/v2-unit.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/v2-unit.hbt"),
    ),
    (
        "v2-const",
        include_str!("../../../../fixtures/s7/csv/draft/v2-const.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/v2-const.hbt"),
    ),
    (
        "v2-range",
        include_str!("../../../../fixtures/s7/csv/draft/v2-range.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/v2-range.hbt"),
    ),
    (
        "v2-call",
        include_str!("../../../../fixtures/s7/csv/draft/v2-call.csv"),
        include_str!("../../../../fixtures/s13/slot/csv/restated/draft/v2-call.hbt"),
    ),
];

/// The hand pair `name`.
fn pair(name: &str) -> (&'static str, &'static str, &'static str) {
    PAIRS
        .into_iter()
        .find(|(found, _, _)| *found == name)
        .unwrap_or_else(|| panic!("no hand pair {name}"))
}

/// One hand pair of a reason: its name, the CSV, its draft, the count of each reason, and the
/// rows that convert.
type ReasonCase = (
    &'static str,
    &'static str,
    &'static str,
    Vec<(R, usize)>,
    usize,
);

/// One hand pair per reason.
fn reasons() -> Vec<ReasonCase> {
    let (u, uc, uh) = pair("unresolved");
    let (p, pc, ph) = pair("param");
    let (c, cc, ch) = pair("conflict");
    let (s, sc, sh) = pair("structure");
    let (t, tc, th) = pair("timing");
    let (d, dc, dh) = pair("declaration");
    let (l, lc, lh) = pair("slot");
    let (h, hc, hh) = pair("hold");
    vec![
        (u, uc, uh, vec![(R::Unresolved, 1)], 1),
        (p, pc, ph, vec![(R::Param, 1)], 0),
        (c, cc, ch, vec![(R::Conflict, 1)], 0),
        (s, sc, sh, vec![(R::Structure, 1)], 0),
        (t, tc, th, vec![(R::Timing, 2)], 2),
        (d, dc, dh, vec![(R::Declaration, 1)], 0),
        (l, lc, lh, vec![(R::Unresolved, 1), (R::Slot, 1)], 1),
        (h, hc, hh, vec![(R::Hold, 1)], 2),
    ]
}

fn doc(text: &str) -> TextDocument {
    TextDocument::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// `Mystery` mapped to `main.reset`: a pack that maps more than the draft's.
fn mystery() -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["Mystery".to_owned()],
        kind: CsvKind::Action,
        device: hbs_schema::TypeId::parse("example.bench@1"),
        member: Name::new("reset").unwrap_or_else(|| panic!("reset")),
        role: CsvRole::Fixed(Name::new("main").unwrap_or_else(|| panic!("main"))),
        omit: Default::default(),
        params: Vec::new(),
    }
}

/// CSVD-N acceptance 1: a file the strict conversion converts has a draft of the same bytes and
/// no `unconverted` line. The slips this catches: a draft that writes another form of a slot,
/// another order of the `uses` lines, or a placeholder for a row that converts.
#[test]
fn a_file_the_strict_conversion_converts_is_its_own_draft() {
    let reg = registry_csv_draft();
    for (name, rows) in [("strict", 6), ("timing-restated", 2)] {
        let (_, csv, hbt) = pair(name);
        assert_eq!(convert(&doc(csv), Format::Csv, &reg).as_deref(), Ok(hbt));
        let made = draft(&doc(csv), &reg).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(made.text, hbt);
        assert_eq!((made.converted, made.unconverted_lines()), (rows, 0));
    }
    // The hand pairs of the strict conversion of package S47-X, with their registries.
    let wait = hbs_catalog::fixtures::parts_two_dimensions();
    let mut wait = wait;
    wait.packs[0]
        .manifest
        .as_mut()
        .unwrap_or_else(|| panic!("manifest"))
        .csv_map = Some(hbs_plan::fixtures::csv_map(vec![
        hbs_plan::fixtures::csv_wait_map(),
    ]));
    let wait = Registry::build(wait, hbs_schema::UnitTable::product());
    for (csv, hbt, reg) in [
        (
            include_str!("../../../../fixtures/s7/csv/wait.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/restated/wait.hbt"),
            wait,
        ),
        (
            hbs_plan::fixtures::TEXT_CSV_ACTION_EVENT_CSV,
            include_str!("../../../../fixtures/s13/slot/csv/restated/action-event.hbt"),
            hbs_plan::fixtures::csv_action_event_registry(),
        ),
    ] {
        let made = draft(&doc(csv), &reg).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(made.text, hbt);
        assert_eq!(made.unconverted, Vec::new());
    }
}

/// One hand pair per reason (ADR 0056): the draft is the hand `.hbt`, the counts are the hand
/// ones, and the strict conversion refuses the file. The slips these catch: a reason given the
/// word of another, a placeholder without its row, a converted row lost, a hold not written
/// at the test's end.
#[test]
fn each_reason_has_its_hand_draft() {
    let reg = registry_csv_draft();
    for (name, csv, hbt, counts, converted) in reasons() {
        let made = draft(&doc(csv), &reg).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(made.text, hbt, "{name}");
        let mut counts = counts;
        counts.sort();
        assert_eq!(made.unconverted, counts, "{name}");
        assert_eq!(made.converted, converted, "{name}");
        assert!(convert(&doc(csv), Format::Csv, &reg).is_err(), "{name}");
    }
}

/// A CSV that does not read has no draft: the form of a row, its `Params` cell, the header,
/// and the input's limit refuse it as the strict conversion does, with the same refusals. The
/// slip this catches: a draft made of a file whose rows cannot be read.
#[test]
fn a_csv_that_does_not_read_has_no_draft() {
    let reg = registry_csv_draft();
    let header = hbs_plan::scenario_csv::HEADER;
    for text in [
        format!("{header}\n1,1,On,,0,\"open\n"),
        format!("{header}\n1,1,On,a,0,\n"),
        format!("{header}\n01,1,On,,0,\n"),
        "TC#,Sequence,Command\n1,1,On\n".to_owned(),
    ] {
        let strict = convert(&doc(&text), Format::Csv, &reg).unwrap_err();
        let refused = draft(&doc(&text), &reg).unwrap_err();
        assert!(
            refused
                .iter()
                .all(|r| matches!(r.reason, Reason::Syntax | Reason::Params)),
            "{text}: {refused:?}"
        );
        assert!(refused.iter().all(|r| strict.contains(r)), "{text}");
    }
}

proptest! {
    /// CSVD-N acceptance 1, as a property: for any CSV of rows that may or may not convert, the
    /// draft is the strict conversion's bytes whenever that converts; otherwise it has an
    /// `unconverted` line, and every row is either converted or such a line. The slips these
    /// catch: a draft that differs from the strict conversion of a file that converts, a row
    /// lost from both counts.
    #[test]
    fn the_draft_of_a_file_that_converts_is_the_strict_conversion(
        rows in proptest::collection::vec(
            (
                1u32..3,
                1u32..4,
                proptest::sample::select(vec![
                    "Wait,waitTime=4,0,",
                    "Mode,level=2;speed=SLOW,0,모드",
                    "Ramp,to=3,0,",
                    "Ramp,to=x,0,",
                    "On,,0,",
                    "Off,,0,",
                    "Edge,lo=1;hi=2,9,",
                    "Mystery,,0,",
                    "PulseLong,,0,",
                ]),
            ),
            0..8,
        ),
    ) {
        let reg = registry_csv_draft();
        let written: Vec<String> = rows
            .iter()
            .map(|(tc, slot, rest)| format!("{tc},{slot},{rest}"))
            .collect();
        let text = csv_of(&written, "\n");
        let made = draft(&doc(&text), &reg).unwrap_or_else(|e| panic!("{e:?}"));
        match convert(&doc(&text), Format::Csv, &reg) {
            Ok(strict) => {
                prop_assert_eq!(&made.text, &strict);
                prop_assert_eq!(made.unconverted_lines(), 0);
            }
            Err(_) => prop_assert!(made.unconverted_lines() > 0, "{}", made.text),
        }
        let rows_kept: usize = made
            .unconverted
            .iter()
            .filter(|(reason, _)| *reason != R::Hold)
            .map(|(_, n)| n)
            .sum();
        prop_assert_eq!(made.converted + rows_kept, rows.len());
    }
}

/// The line words of the reasons (`ux.md` 3): the refusal's words for a refusal's reason, and
/// the two words of a draft alone. The slip this catches: a reason shown in the words of
/// another, or a word that is no fixed word.
#[test]
fn the_reasons_have_their_words() {
    let words: Vec<(&str, &str)> = R::ALL
        .iter()
        .map(|r| {
            (
                unconverted_label(*r, Language::English),
                unconverted_label(*r, Language::Korean),
            )
        })
        .collect();
    assert_eq!(
        words,
        [
            ("Unresolved", "풀리지 않음"),
            ("Invalid parameters", "매개변수 오류"),
            ("Conflicting mappings", "대응 충돌"),
            ("Unrepresentable structure", "표현할 수 없는 구조"),
            ("Different observation interval", "관측 시각 불일치"),
            ("Invalid pack declaration", "팩 선언 오류"),
            ("Another row of the slot", "슬롯의 다른 행"),
            ("Holding not released", "놓지 않은 보유"),
        ]
    );
    assert_eq!(
        unconverted_line(R::Timing, "1,1,A,,0,it's"),
        "unconverted timing '1,1,A,,0,it''s'"
    );
    // The two words of a draft alone and the word of a draft are fixed words (`ux.md` 3,
    // `StatusWord`, fix round 1 of CSVD).
    use hbs_schema::language::StatusWord;
    for language in Language::ALL {
        assert_eq!(
            unconverted_label(R::Slot, language),
            StatusWord::AnotherRowOfTheSlot.text(language)
        );
        assert_eq!(
            unconverted_label(R::Hold, language),
            StatusWord::HoldingNotReleased.text(language)
        );
    }
    assert_eq!(
        hbs_plan::scenario_csv::draft_label(3, Language::Korean),
        "초안(변환 안 된 줄 3)"
    );
    assert_eq!(
        hbs_plan::scenario_csv::draft_label(0, Language::English),
        "Draft (0 unconverted lines)"
    );
}

/// The DUT profile of the draft fixtures: one role `main` of type `example.bench`.
fn profile() -> hbs_bench::DutProfile {
    let mut profile = hbs_bench::fixtures::dut_board_a();
    profile.roles.truncate(1);
    let role = &mut profile.roles[0];
    role.name = Name::new("main").unwrap_or_else(|| panic!("main"));
    role.type_name = hbs_schema::TypeName::new("example.bench").unwrap_or_else(|| panic!("type"));
    role.needs.clear();
    role.feeds = None;
    profile.safe_order = None;
    profile
}

fn plan_of(text: &str, reg: &Registry, selection: &Selection) -> hbs_plan::Plan {
    let document = doc(text);
    let script = hbs_script::parse(&document);
    let profile = profile();
    build_run_selected(
        &[PlanInput {
            files: &[SourceFile::new(&document, &script, &digest('a'))],
            registry: reg,
            dut: Some(DutInput {
                profile: &profile,
                procedures: None,
            }),
            pack_groups: &[],
            listed: &[],
        }],
        &[],
        selection,
    )
}

/// CSVD-N acceptance 3: a plan of a draft with `unconverted` lines does not run. Each such line
/// is `unconverted-line` (severity `unresolved`) on its node range, also in a test the run
/// skips or does not select, and the plan of the same file without them runs. The slips these
/// catch: a placeholder that binds as nothing and lets the plan run, one in a skipped or an
/// unselected test left out, a severity that does not stop the plan.
#[test]
fn a_plan_with_an_unconverted_line_does_not_run() {
    let reg = registry_csv_draft();
    let none = Selection::default();
    for (name, _, hbt, counts, _) in reasons() {
        let plan = plan_of(hbt, &reg, &none);
        let lines: Vec<_> = plan
            .diagnostics()
            .iter()
            .filter(|d| d.kind.0 == "unconverted-line")
            .collect();
        let expected: usize = counts.iter().map(|(_, n)| n).sum();
        assert_eq!(lines.len(), expected, "{name}: {:?}", plan.diagnostics());
        assert!(lines.iter().all(|d| d.severity == Severity::Unresolved));
        for line in &lines {
            assert!(
                hbt[line.range.start..line.range.end].starts_with("unconverted "),
                "{name}"
            );
        }
        assert!(plan.into_runnable().is_err(), "{name}");
    }
    // The same lines converted run: the placeholder is the cause.
    let converted =
        "uses example.bench main\ntest 1\n  step 1\n    main.on\n  step 2\n    main.off\n";
    assert!(
        plan_of(converted, &reg, &none).into_runnable().is_ok(),
        "{:?}",
        plan_of(converted, &reg, &none).diagnostics()
    );
    // A test the run skips (`duts` without the run's profile) and a test the run does not
    // select hold their placeholders too.
    let skipped = "uses example.bench main\ntest 1\n  duts other\n  step 1\n    unconverted unresolved '1,1,X,,0,'\ntest 2\n  step 1\n    main.off\n";
    let plan = plan_of(skipped, &reg, &none);
    assert!(
        plan.diagnostics()
            .iter()
            .any(|d| d.kind.0 == "unconverted-line")
    );
    assert!(plan.into_runnable().is_err());
    let unselected = Selection {
        tests: vec!["2".to_owned()],
        tags: Vec::new(),
    };
    let text = "uses example.bench main\ntest 1\n  step 1\n    unconverted unresolved '1,1,X,,0,'\ntest 2\n  step 1\n    main.off\n";
    assert!(plan_of(text, &reg, &unselected).into_runnable().is_err());
    // The file `setup` and `teardown` too.
    let file_scope = "uses example.bench main\nsetup\n  unconverted timing '1,1,On,,40,'\ntest 1\n  step 1\n    main.off\n";
    let document = doc(file_scope);
    let script = hbs_script::parse(&document);
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &digest('a'))],
        registry: &reg,
        dut: None,
        pack_groups: &[],
        listed: &[],
    });
    assert!(plan.into_runnable().is_err());
}

/// CSVD-N acceptance 4: a reason of a slot leaves every row of the slot. A slot whose time has
/// no `.hbt` form (an expectation whose direct waits fill the slot's window, ADR 0067) is
/// `timing` on each row; a slot with a row that does not convert keeps its other rows as `slot`.
/// The slip this catches: a slot half converted, whose lines would hold another time than the
/// CSV's.
#[test]
fn a_slot_reason_leaves_every_row_of_the_slot() {
    let reg = registry_csv_draft();
    let header = hbs_plan::scenario_csv::HEADER;
    let csv = format!(
        "{header}\n1,1,Wait,waitTime=5,0,\n1,1,Edge,lo=1;hi=2,5,\n1,2,Ramp,to=1,0,\n1,2,Ramp,to=x,0,\n1,2,Mode,level=1;speed=FAST,0,\n"
    );
    let made = draft(&doc(&csv), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        made.text,
        "uses example.bench main\ntest 1\n  on fail continue\n  step 1\n    unconverted timing '1,1,Wait,waitTime=5,0,'\n    unconverted timing '1,1,Edge,lo=1;hi=2,5,'\n  step 2\n    unconverted slot '1,2,Ramp,to=1,0,'\n    unconverted param '1,2,Ramp,to=x,0,'\n    unconverted slot '1,2,Mode,level=1;speed=FAST,0,'\n"
    );
    assert_eq!(made.converted, 0);
}

/// Every row of `rows` as the CSV text writes it, header first, each line ended by `ending`.
fn csv_of(rows: &[String], ending: &str) -> String {
    let mut text = format!("{}{ending}", hbs_plan::scenario_csv::HEADER);
    for row in rows {
        text.push_str(row);
        text.push_str(ending);
    }
    text
}

/// A CSV cell written as the CSV form quotes it.
fn cell(text: &str) -> String {
    if text.contains([',', '"']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

proptest! {
    /// CSVD-N acceptance 2: the original of every `unconverted` line of a draft is its CSV row
    /// byte for byte, whatever the row's description, its parameters and the file's line
    /// ends; the rows keep their order within a slot. The slips this catches: a row trimmed,
    /// its quotes or its `'` rewritten, a `\r` of a CRLF file kept, a row of another slot.
    #[test]
    fn the_original_of_an_unconverted_line_is_its_row(
        rows in proptest::collection::vec(
            (
                1u32..4,
                1u32..4,
                proptest::sample::select(vec!["Mystery", "Ramp", "Twice", "Boost"]),
                proptest::collection::vec(
                    proptest::sample::select(vec!['a', '\'', '"', ',', ' ', '#', '가', ';', '=']),
                    0..12,
                ),
            ),
            1..8,
        ),
        crlf in proptest::bool::ANY,
    ) {
        let reg = registry_csv_draft();
        let written: Vec<String> = rows
            .iter()
            .map(|(tc, slot, command, letters)| {
                let description: String = letters.iter().collect();
                let params = if *command == "Ramp" { "to=bad" } else { "" };
                format!("{tc},{slot},{command},{params},0,{}", cell(&description))
            })
            .collect();
        let text = csv_of(&written, if crlf { "\r\n" } else { "\n" });
        let made = draft(&doc(&text), &reg).unwrap_or_else(|e| panic!("{e:?}"));
        let script = hbs_script::parse(&doc(&made.text));
        prop_assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
        let mut originals = Vec::new();
        let mut stack: Vec<&hbs_script::Node> = script.nodes.iter().rev().collect();
        while let Some(node) = stack.pop() {
            if let hbs_script::NodeKind::Unconverted(line) = &node.kind {
                originals.push(line.original.value.clone());
            }
            stack.extend(node.children.iter().rev());
        }
        // The draft holds the rows by slot (TC#, Sequence), in file order within a slot.
        let mut expected: Vec<(u32, u32, usize)> = rows
            .iter()
            .enumerate()
            .map(|(at, (tc, slot, _, _))| (*tc, *slot, at))
            .collect();
        expected.sort();
        let expected: Vec<String> = expected.into_iter().map(|(_, _, at)| written[at].clone()).collect();
        prop_assert_eq!(originals, expected);
        prop_assert_eq!(made.converted, 0);
    }
}

/// The line `number` (1-based) of `document`.
fn line_id(document: &TextDocument, number: usize) -> hbs_text::LineId {
    document.lines()[number - 1].id
}

fn applied(document: &TextDocument, patches: &[hbs_text::Patch]) -> String {
    let mut buffer = TextBuffer::new(document.clone());
    buffer.apply(patches).unwrap_or_else(|e| panic!("{e:?}"));
    buffer.snapshot().as_str().to_owned()
}

/// CSVD-N acceptance 5: converting an `unconverted` line again looks at the rows of its slot
/// together and changes only those lines: the slot of `slot.hbt` with `Mystery` mapped becomes
/// the lines the strict conversion writes, every other line keeps its bytes, and either line of
/// the slot gives the same patches. The slips these catch: one row of a slot converted alone,
/// a line outside the slot rewritten, a result other than the strict conversion's.
#[test]
fn converting_again_changes_only_the_lines_of_its_slot() {
    let (_, csv, hbt) = pair("slot");
    let reg = registry_csv_draft_with(vec![mystery()]);
    let document = doc(hbt);
    let first =
        reconvert(&document, line_id(&document, 5), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    let second =
        reconvert(&document, line_id(&document, 6), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(first, second);
    assert_eq!((first.rows, first.uses, first.holds), (2, 0, 0));
    let after = applied(&document, &first.patches);
    assert_eq!(
        Ok(after.as_str()),
        convert(&doc(csv), Format::Csv, &reg).as_deref()
    );
    // Only the slot's lines changed: the lines before and after it are as they were.
    let before: Vec<&str> = hbt.lines().collect();
    let now: Vec<&str> = after.lines().collect();
    assert_eq!(now[..4], before[..4]);
    assert_eq!(now[now.len() - 2..], before[before.len() - 2..]);
    // Still unresolved with the draft's own registry: nothing changes, and the reason is said.
    let Err(ReconvertRefusal::Refused(refusals)) =
        reconvert(&document, line_id(&document, 5), &registry_csv_draft())
    else {
        panic!("converted with the draft's registry")
    };
    assert_eq!(
        refusals
            .iter()
            .map(|r| (r.line, r.reason.clone(), r.original.as_str()))
            .collect::<Vec<_>>(),
        [(6, Reason::Unresolved, "1,1,Mystery,,0,")]
    );
    // A line that is no `unconverted` row line, and a `hold` line.
    for number in [1, 3, 4, 7] {
        assert_eq!(
            reconvert(&document, line_id(&document, number), &reg),
            Err(ReconvertRefusal::NotUnconverted)
        );
    }
    let (_, _, held) = pair("hold");
    let held = doc(held);
    assert_eq!(
        reconvert(&held, line_id(&held, 7), &reg),
        Err(ReconvertRefusal::Hold)
    );
}

/// Converting again keeps the draft's honesty: a slot whose rows now hold a role until the end
/// of the test gets a `hold` line at the test's end, a role the document did not declare gets
/// its `uses` line, and a `hold` line already there is not written twice. The slips these
/// catch: a converted holding left without its `hold` line, a role used without `uses`.
#[test]
fn converting_again_adds_the_hold_and_uses_lines_it_needs() {
    let header = hbs_plan::scenario_csv::HEADER;
    let reg = registry_csv_draft_with(vec![mystery()]);
    let csv = format!("{header}\n1,1,On,,0,\n1,1,Mystery,,0,\n1,2,Wait,waitTime=3,0,\n");
    let made = draft(&doc(&csv), &registry_csv_draft()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        made.text,
        "uses example.bench main\ntest 1\n  on fail continue\n  step 1\n    unconverted slot '1,1,On,,0,'\n    unconverted unresolved '1,1,Mystery,,0,'\n  step 2\n    wait 3 ms\n"
    );
    let document = doc(&made.text);
    let again =
        reconvert(&document, line_id(&document, 6), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((again.rows, again.uses, again.holds), (2, 0, 1));
    assert_eq!(
        applied(&document, &again.patches),
        "uses example.bench main\ntest 1\n  on fail continue\n  step 1\n    main.on\n    main.reset\n  step 2\n    wait 3 ms\n  unconverted hold 'main.off'\n"
    );
    // The same draft as the CSV with the new map writes it.
    assert_eq!(
        draft(&doc(&csv), &reg).map(|d| d.text),
        Ok(applied(&document, &again.patches))
    );
    // A draft without `uses`: the role of the converted row is declared.
    let bare = "test 1\n  step 1\n    unconverted unresolved '1,1,Off,,0,'\n";
    let document = doc(bare);
    let again =
        reconvert(&document, line_id(&document, 3), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((again.uses, again.holds), (1, 0));
    assert_eq!(
        applied(&document, &again.patches),
        "uses example.bench main\ntest 1\n  step 1\n    main.off\n"
    );
    // A `hold` line that names the release already: none is added.
    let held = "uses example.bench main\ntest 1\n  step 1\n    unconverted unresolved '1,1,On,,0,'\n  unconverted hold 'main.off'\n";
    let document = doc(held);
    let again =
        reconvert(&document, line_id(&document, 4), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(again.holds, 0);
    assert_eq!(
        applied(&document, &again.patches),
        "uses example.bench main\ntest 1\n  step 1\n    main.on\n  unconverted hold 'main.off'\n"
    );
}

proptest! {
    /// CSVD-N acceptance 5, as a property: in a draft of several slots, converting one slot's
    /// line again changes the bytes of that slot's lines only (with the CRLF of the file kept),
    /// and the lines before and after keep theirs. The slip this catches: a patch that reaches
    /// a line of another slot.
    #[test]
    fn converting_again_is_local(
        slots in proptest::collection::vec(
            proptest::sample::select(vec!["1,{s},Mystery,,0,", "1,{s},Ramp,to=bad,0,", "1,{s},Wait,waitTime=2,0,"]),
            2..6,
        ),
        pick in 0usize..6,
        crlf in proptest::bool::ANY,
    ) {
        let rows: Vec<String> = slots
            .iter()
            .enumerate()
            .map(|(at, row)| row.replace("{s}", &(at + 1).to_string()))
            .collect();
        let ending = if crlf { "\r\n" } else { "\n" };
        let made = draft(&doc(&csv_of(&rows, ending)), &registry_csv_draft())
            .unwrap_or_else(|e| panic!("{e:?}"));
        let text = if crlf { made.text.replace('\n', "\r\n") } else { made.text.clone() };
        let document = doc(&text);
        let mysteries: Vec<usize> = document
            .lines()
            .iter()
            .filter(|l| document.text(l.content).is_some_and(|t| t.contains("Mystery")))
            .map(|l| l.number)
            .collect();
        prop_assume!(!mysteries.is_empty());
        let number = mysteries[pick % mysteries.len()];
        let reg = registry_csv_draft_with(vec![mystery()]);
        let again = reconvert(&document, line_id(&document, number), &reg)
            .unwrap_or_else(|e| panic!("{e:?}"));
        let after = applied(&document, &again.patches);
        let before: Vec<&str> = text.split_inclusive('\n').collect();
        let now: Vec<&str> = after.split_inclusive('\n').collect();
        // A draft without a `uses` line gets the one of the role first.
        let added = again.uses;
        prop_assert!(added <= 1);
        if added == 1 {
            prop_assert_eq!(now[0], format!("uses example.bench main{ending}"));
        }
        let now = &now[added..];
        prop_assert_eq!(now.len(), before.len());
        for (at, (old, new)) in before.iter().zip(now).enumerate() {
            if at + 1 == number {
                prop_assert_eq!(*new, format!("    main.reset{ending}"));
            } else {
                prop_assert_eq!(old, new);
            }
        }
    }
}

/// The converter of `.hbt` to CSV refuses an `unconverted` line as its own cause, a draft is
/// not exported as if its rows had converted. The slip this catches: a placeholder written to
/// CSV as its row, or a `hold` line taken as a line outside a step.
#[test]
fn an_unconverted_line_has_no_csv_form() {
    let reg = registry_csv_draft();
    for (name, _, hbt, counts, _) in reasons() {
        let refusals = convert(&doc(hbt), Format::Hbt, &reg).unwrap_err();
        let unconverted: Vec<_> = refusals
            .iter()
            .filter(|r| r.original.trim_start().starts_with("unconverted "))
            .collect();
        let expected: usize = counts.iter().map(|(_, n)| n).sum();
        assert_eq!(unconverted.len(), expected, "{name}: {refusals:?}");
        assert!(
            unconverted
                .iter()
                .all(|r| r.reason == Reason::Structure && r.detail.contains("unconverted")),
            "{name}"
        );
    }
    assert_eq!(
        unconverted_lines(&hbs_script::parse(&doc(pair("slot").2)))
            .iter()
            .map(|(_, r)| *r)
            .collect::<Vec<_>>(),
        [R::Slot, R::Unresolved]
    );
}

/// CSVD-N acceptance 6: each rule of the map of version 2 in both directions, CSV to `.hbt` and
/// back to the same bytes: the words of a key, the unit of a key, the constants that choose
/// between two commands of one member, the ends of a range, and a call of a group. The slips
/// these catch: a rule applied one way only, a word or a unit written as the CSV cell, a
/// constant written to CSV or not chosen by its value.
#[test]
fn every_rule_of_version_2_converts_both_ways() {
    let reg = registry_csv_draft();
    for (name, csv, hbt) in [
        pair("timing-restated"),
        pair("v2-words"),
        pair("v2-unit"),
        pair("v2-const"),
        pair("v2-range"),
        pair("v2-call"),
        pair("strict"),
    ] {
        assert_eq!(
            convert(&doc(csv), Format::Csv, &reg).as_deref(),
            Ok(hbt),
            "{name}"
        );
        assert_eq!(
            convert(&doc(hbt), Format::Hbt, &reg).as_deref(),
            Ok(csv),
            "{name}"
        );
    }
}

/// What the map of version 2 cannot say back has no mapping, and what it cannot read is a
/// parameter error: a constant of another value, a word the table does not have, a cell that is
/// no bare number where a unit is given. A quantity in another unit of the key's dimension is
/// its exact number in the key's unit. A call of a command the registry does not have is
/// unresolved. The slips these catch: a constant's value not compared, a unit glued to a cell
/// that has one, an inexact or a wrong unit taken.
#[test]
fn what_version_2_cannot_say_is_refused_with_its_cause() {
    let reg = registry_csv_draft();
    let hbt = |line: &str| {
        format!("uses example.bench main\ntest 1\n  on fail continue\n  step 1\n    {line}\n")
    };
    let refused = |text: &str, format| {
        convert(&doc(text), format, &reg)
            .unwrap_err()
            .iter()
            .map(|r| (r.reason.clone(), r.detail.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        refused(&hbt("main.pulse width=20ms"), Format::Hbt),
        [(Reason::Unmapped, "main.pulse".to_owned())]
    );
    assert_eq!(
        convert(&doc(&hbt("main.ramp to=1500mV")), Format::Hbt, &reg).as_deref(),
        Ok("TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Ramp,to=1.5,0,\n")
    );
    let header = hbs_plan::scenario_csv::HEADER;
    for (row, detail) in [
        ("1,1,Mode,level=1;speed=MEDIUM,0,", "MEDIUM"),
        ("1,1,Ramp,to=12V,0,", "12V"),
        ("1,1,Edge,lo=1,5,", "no omission rule for hi"),
    ] {
        assert_eq!(
            refused(&format!("{header}\n{row}\n"), Format::Csv),
            [(Reason::Params, detail.to_owned())],
            "{row}"
        );
    }
    // A call no map names has no CSV form, as before version 2; a map's call of a command the
    // registry does not have is unresolved.
    let call = "test 1\n  on fail continue\n  step 1\n    call example.other count=1\n";
    assert_eq!(
        convert(&doc(call), Format::Hbt, &reg)
            .unwrap_err()
            .iter()
            .map(|r| r.reason.clone())
            .collect::<Vec<_>>(),
        [Reason::Structure]
    );
    let absent = CsvCommand {
        kind: CsvKind::Call(hbs_catalog::CommandId {
            name: hbs_schema::TypeName::new("example.absent").unwrap_or_else(|| panic!("name")),
            major: Some(1),
        }),
        device: None,
        role: CsvRole::None,
        names: vec!["Absent".to_owned()],
        ..mystery()
    };
    let with_absent = registry_csv_draft_with(vec![absent]);
    assert_eq!(
        convert(
            &doc(&format!("{header}\n1,1,Absent,,0,\n")),
            Format::Csv,
            &with_absent
        )
        .unwrap_err()
        .iter()
        .map(|r| (r.reason.clone(), r.detail.clone()))
        .collect::<Vec<_>>(),
        [(Reason::Unresolved, "example.absent@1".to_owned())]
    );
}
