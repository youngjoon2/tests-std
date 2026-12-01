use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry};
use hbs_plan::fixtures::{csv_map as map, csv_wait_map as wait_map};
use hbs_plan::{
    DutInput, Length, PlanInput, ProjectedKind, SourceFile, build, project,
    scenario_csv::{Format, Reason, convert},
};
use hbs_schema::{Name, Nanos, UnitTable, fixtures::digest};
use hbs_text::TextDocument;

const HBT: &str = include_str!("../../../../fixtures/s7/csv/wait.hbt");
const CSV: &str = include_str!("../../../../fixtures/s7/csv/wait.csv");
const TIMING: &str = include_str!("../../../../fixtures/s7/csv/timing.csv");
fn doc(s: &str) -> TextDocument {
    TextDocument::parse(s.as_bytes()).unwrap_or_else(|e| panic!("invalid hand document: {e:?}"))
}
fn registry(conflict: bool) -> Registry {
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    parts.packs[0]
        .manifest
        .as_mut()
        .unwrap_or_else(|| panic!("hand pack has no manifest"))
        .csv_map = Some(map(vec![wait_map()]));
    if conflict {
        parts.packs[1]
            .manifest
            .as_mut()
            .unwrap_or_else(|| panic!("hand pack has no manifest"))
            .csv_map = Some(map(vec![wait_map()]))
    }
    Registry::build(parts, UnitTable::product())
}
fn timeline(s: &str, reg: &Registry) -> Vec<(String, String, Vec<u64>)> {
    let d = doc(s);
    let script = hbs_script::parse(&d);
    let profile = hbs_bench::fixtures::dut_board_a();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&d, &script, &digest('a'))],
        registry: reg,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        pack_groups: &[],
        listed: &[],
    });
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    let projection =
        project(&plan, 0).unwrap_or_else(|e| panic!("cannot project hand plan: {e:?}"));
    let mut slots = vec![];
    for test in projection.tests {
        for step in test.body {
            let ProjectedKind::Step { title, parts } = step.kind else {
                panic!("{step:?}")
            };
            let waits = parts
                .into_iter()
                .map(|p| match p.kind {
                    ProjectedKind::Wait {
                        length: Length::Known(Nanos(ns)),
                    } => ns / 1_000_000,
                    kind => panic!("{kind:?}"),
                })
                .collect();
            slots.push((
                test.title.clone(),
                title.unwrap_or_else(|| panic!("missing slot title")),
                waits,
            ));
        }
    }
    slots
}

fn assert_window(
    source: &str,
    reg: &Registry,
    role: &str,
    device: &str,
    delay: Option<u64>,
    end: u64,
    observers: usize,
) {
    let document = doc(source);
    let script = hbs_script::parse(&document);
    let mut profile = hbs_bench::fixtures::dut_board_a();
    profile.roles.truncate(1);
    let declared = &mut profile.roles[0];
    declared.name = Name::new(role).unwrap_or_else(|| panic!("invalid test role"));
    declared.type_name =
        hbs_schema::TypeName::new(device).unwrap_or_else(|| panic!("invalid test type"));
    declared.needs.clear();
    declared.feeds = None;
    profile.safe_order = None;
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &digest('a'))],
        registry: reg,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        pack_groups: &[],
        listed: &[],
    });
    assert!(
        !plan.diagnostics().iter().any(|d| matches!(
            d.severity,
            hbs_schema::Severity::Error | hbs_schema::Severity::Unresolved
        )),
        "{:?}",
        plan.diagnostics()
    );
    let projection = project(&plan, 0).unwrap_or_else(|e| panic!("missing test plan: {e:?}"));
    let ProjectedKind::Step { parts, .. } = &projection.tests[0].body[0].kind else {
        panic!("missing slot")
    };
    let ProjectedKind::Window(w) = &parts[0].kind else {
        panic!("missing slot window")
    };
    assert_eq!(w.delay, delay.map(|v| Length::Known(Nanos(v * 1_000_000))));
    assert_eq!(w.length, Length::Known(Nanos(end * 1_000_000)));
    assert!(w.full);
    assert_eq!(w.marks.len(), observers);
}
#[test]
fn hand_pair_and_planner_agree_in_both_directions() {
    let reg = registry(false);
    assert_eq!(convert(&doc(HBT), Format::Hbt, &reg).unwrap(), CSV);
    let converted = convert(&doc(CSV), Format::Csv, &reg).unwrap();
    assert_eq!(converted, HBT);
    let mut start = 0;
    let mut written = String::from("hbs-csv-timeline 1\n");
    for (tc, slot, waits) in timeline(&convert(&doc(TIMING), Format::Csv, &reg).unwrap(), &reg) {
        let end = start + waits.iter().sum::<u64>();
        let ds = waits
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        written.push_str(&format!("{tc}/{slot} start={start} waits={ds} end={end}\n"));
        start = end;
    }
    assert_eq!(
        written,
        include_str!("../../../../fixtures/s7/csv/timing.txt")
    );
}
#[test]
fn refuses_every_unrepresentable_line_and_retains_the_original_spelling() {
    let reg = registry(false);
    let bad = include_str!("../../../../fixtures/s7/csv/refusal.csv");
    let errors = convert(&doc(bad), Format::Csv, &reg).unwrap_err();
    assert_eq!(
        errors
            .iter()
            .map(|r| (&r.reason, r.line))
            .collect::<Vec<_>>(),
        [
            (&Reason::Unresolved, 2),
            (&Reason::Params, 3),
            (&Reason::Params, 4)
        ]
    );
    for e in errors {
        assert_eq!(bad.lines().nth(e.line - 1), Some(e.original.as_str()))
    }
    let errors = convert(
        &doc(include_str!("../../../../fixtures/s7/csv/refusal.hbt")),
        Format::Hbt,
        &reg,
    )
    .unwrap_err();
    assert!(errors.iter().any(|r| r.original.trim() == "teardown"));
    assert!(errors.iter().any(|r| r.original.trim() == "setup"));
    for (s, format) in [(HBT, Format::Hbt), (CSV, Format::Csv)] {
        assert!(
            convert(&doc(s), format, &registry(true))
                .unwrap_err()
                .iter()
                .all(|r| r.reason == Reason::Conflict)
        );
    }
}

#[test]
fn a_typed_action_uses_only_its_declared_role_verb_and_parameter_keys() {
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    let pack = &mut parts.packs[0];
    let name = |s| Name::new(s).unwrap();
    let set = CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["SetExample".into()],
        kind: CsvKind::Action,
        device: hbs_schema::TypeId::parse("alpha.fan@1"),
        member: name("set_speed"),
        role: CsvRole::Parameter(name("device")),
        omit: Default::default(),
        params: vec![("v".into(), name("speed"))],
    };
    let level = CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["ReadExample".into()],
        kind: CsvKind::LevelEnd,
        device: hbs_schema::TypeId::parse("alpha.fan@1"),
        member: name("speed"),
        role: CsvRole::Fixed(name("main")),
        omit: Default::default(),
        params: vec![("v".into(), name("expected"))],
    };
    pack.manifest.as_mut().unwrap().csv_map = Some(map(vec![set, level, wait_map()]));
    let registry = Registry::build(parts, UnitTable::product());
    let header = hbs_plan::scenario_csv::HEADER;
    let csv = format!("{header}\n1,1,SetExample,device=main;v=5rpm,0,apply\n");
    let hbt = "uses alpha.fan main\ntest 1\n  step 1\n    # apply\n    main.set_speed speed=5rpm\n";
    assert_eq!(convert(&doc(&csv), Format::Csv, &registry).unwrap(), hbt);
    assert_eq!(convert(&doc(hbt), Format::Hbt, &registry).unwrap(), csv);
    let read = format!("{header}\n1,1,ReadExample,v=5rpm,40,\n");
    let observed = "uses alpha.fan main\ntest 1\n  step 1\n    within 40 ms .. 40 ms full\n      expect main.speed in 5rpm .. 5rpm\n";
    for (source, format) in [(read.as_str(), Format::Csv), (observed, Format::Hbt)] {
        assert!(
            convert(&doc(source), format, &registry)
                .unwrap_err()
                .iter()
                .any(|e| e.reason == Reason::Timing)
        );
    }
    let mixed = format!("{header}\n1,1,Wait,waitTime=2,0,\n1,1,ReadExample,v=5rpm,90,\n");
    let failures = convert(&doc(&mixed), Format::Csv, &registry).unwrap_err();
    assert_eq!(failures.len(), 2);
    assert!(
        failures
            .iter()
            .all(|e| e.reason == Reason::Timing && e.detail.contains("5 ms"))
    );
    for bad in [
        csv.replace("v=5rpm", "v=5A"),
        csv.replace(";v=5rpm", ""),
        csv.replace(",0,apply", ",5,apply"),
        csv.replace("device=main", "device=main.off"),
    ] {
        assert!(
            convert(&doc(&bad), Format::Csv, &registry).is_err(),
            "{bad}"
        )
    }
}

/// The parts of two dimensions with the event type `alpha.pulse@1` (its event `edge` of one text
/// field) in the pack `alpha`, and `commands` as that pack's CSV map.
fn pulse_registry(commands: Vec<CsvCommand>) -> Registry {
    use hbs_schema::fixtures::{TreeBuilder, TreeItem};
    const TYPE: &str = "type = \"alpha.pulse@1\"\nper_channel = false\nsafe = \"none\"\n[reading.edge]\nclass = \"event\"\norigin = \"measured\"\n[reading.edge.field.text]\ntype = \"text\"\n[twin]\n";
    let tree = TreeBuilder::new("pulse", TYPE)
        .pair("type", TreeItem::text("alpha.pulse@1"))
        .pair("per_channel", TreeItem::boolean(false))
        .pair("safe", TreeItem::text("none"))
        .header(&["reading", "edge"])
        .pair("class", TreeItem::text("event"))
        .pair("origin", TreeItem::text("measured"))
        .header(&["reading", "edge", "field", "text"])
        .pair("type", TreeItem::text("text"))
        .header(&["twin"])
        .finish();
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    let pack = &mut parts.packs[0];
    pack.types.push(hbs_catalog::TypeFilePart {
        file: "pulse.type.toml".into(),
        digest: digest('f'),
        tree,
        text: TYPE.into(),
    });
    pack.manifest
        .as_mut()
        .unwrap_or_else(|| panic!("hand pack has no manifest"))
        .csv_map = Some(map(commands));
    Registry::build(parts, UnitTable::product())
}

/// The CSV command `Receive` of the event `input.edge` of `alpha.pulse@1`, with `params`, each
/// key of which may be left out.
fn receive(params: Vec<(String, Name)>) -> CsvCommand {
    let name = |s| Name::new(s).unwrap_or_else(|| panic!("invalid hand name {s}"));
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["Receive".into()],
        kind: CsvKind::Event,
        device: hbs_schema::TypeId::parse("alpha.pulse@1"),
        member: name("edge"),
        role: CsvRole::Fixed(name("input")),
        omit: params.iter().map(|(key, _)| key.clone()).collect(),
        params,
    }
}

#[test]
fn events_that_consume_shared_evidence_cannot_be_converted() {
    let name = |s| Name::new(s).unwrap();
    let reg = pulse_registry(vec![receive(vec![("text".into(), name("expected"))])]);
    let header = hbs_plan::scenario_csv::HEADER;
    let csv = format!("{header}\n1,1,Receive,text=second,8,\n1,1,Receive,,11,\n");
    let hbt = "uses alpha.pulse input\ntest 1\n  step 1\n    within 11 ms full\n      expect input.edge == \"second\"\n      expect input.edge\n";
    let errors = convert(&doc(&csv), Format::Csv, &reg).unwrap_err();
    assert_eq!(errors.iter().map(|e| e.line).collect::<Vec<_>>(), [2, 3]);
    assert!(errors.iter().all(|e| e.reason == Reason::Timing));
    assert!(convert(&doc(hbt), Format::Hbt, &reg).is_err());
    let single = format!("{header}\n1,1,Receive,text=second,11,\n");
    let projected = convert(&doc(&single), Format::Csv, &reg).unwrap();
    assert_window(&projected, &reg, "input", "alpha.pulse", None, 11, 1);
    assert_eq!(
        convert(&doc(&projected), Format::Hbt, &reg).unwrap(),
        single
    );
}

#[test]
fn structural_line_comments_have_no_csv_description_cell() {
    let reg = registry(false);
    for (doc_text, comment) in [
        (
            "hbt 1 # version\ntest 1\n  step 1\n    wait 3 ms\n",
            "# version",
        ),
        (
            "test 1 # test note\n  step 1\n    wait 3 ms\n",
            "# test note",
        ),
        ("test 1\n  step 1 # slot\n    wait 3 ms\n", "# slot"),
        (
            "uses alpha.fan main # wiring\ntest 1\n  step 1\n    wait 3 ms\n",
            "# wiring",
        ),
        (
            "test 1\n  step 1\n    within 4 ms full # timing\n      expect main.speed\n",
            "# timing",
        ),
    ] {
        let row = doc_text.lines().position(|l| l.contains(comment)).unwrap() + 1;
        assert!(
            convert(&doc(doc_text), Format::Hbt, &reg)
                .unwrap_err()
                .iter()
                .any(|r| r.line == row
                    && r.original.contains(comment)
                    && r.reason == Reason::Structure)
        );
    }
}

#[test]
fn hand_action_event_pair_keeps_slot_order_and_omitted_empty_zero_and_false() {
    use hbs_plan::fixtures::{TEXT_CSV_ACTION_EVENT_CSV as CSV, TEXT_CSV_ACTION_EVENT_HBT as HBT};
    let reg = hbs_plan::fixtures::csv_action_event_registry();
    assert!(
        reg.csv_commands().errors().is_empty(),
        "{:?}",
        reg.problems()
    );
    let converted = convert(&doc(CSV), Format::Csv, &reg).unwrap();
    assert_eq!(convert(&doc(HBT), Format::Hbt, &reg).unwrap(), CSV);
    assert_eq!(converted, HBT);
    let document = doc(&converted);
    let script = hbs_script::parse(&document);
    let mut profile = hbs_bench::fixtures::dut_board_a();
    profile.roles.truncate(1);
    let role = &mut profile.roles[0];
    role.name = Name::new("input").unwrap();
    role.type_name = hbs_schema::TypeName::new("example.pulse").unwrap();
    role.needs.clear();
    role.feeds = None;
    profile.safe_order = None;
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &digest('a'))],
        registry: &reg,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        pack_groups: &[],
        listed: &[],
    });
    let p = project(&plan, 0).unwrap();
    let actual: Vec<_> = p.tests[0]
        .body
        .iter()
        .map(|step| {
            let ProjectedKind::Step { title, parts } = &step.kind else {
                panic!("slot missing")
            };
            let [part] = parts.as_slice() else {
                panic!("unexpected slot size")
            };
            let kind = match &part.kind {
                ProjectedKind::Action(a) => format!("{}.{}", a.role.as_str(), a.verb.as_str()),
                ProjectedKind::Wait {
                    length: Length::Known(Nanos(n)),
                } => format!("wait {n}"),
                ProjectedKind::Window(w) => {
                    assert!(w.full);
                    assert_eq!(w.marks.len(), 1);
                    let Length::Known(Nanos(n)) = w.length else {
                        panic!("window length absent")
                    };
                    format!("observe {n}")
                }
                other => panic!("unexpected slot {other:?}"),
            };
            (title.as_deref().unwrap(), kind)
        })
        .collect();
    assert_eq!(
        actual,
        [
            ("1", "input.write".into()),
            ("2", "wait 3000000".into()),
            ("3", "input.write".into()),
            ("4", "observe 7000000".into())
        ]
    );
}

/// FR-VER-8 (`scenario-csv.md`: a refusal shows its reason and the original; a command
/// without a map has no mapping, J47): a refusal stands on the line that is its cause and names
/// the cause, not the line again; the lines under it that would convert are not refused for it.
/// Before, a test title that is no number refused every line under it and the `uses` line,
/// each with the line as its detail, and an expectation the packs map to no CSV command was
/// an unrepresentable structure.
/// Catches: the refusal of a line handed down to the lines under it, a detail that repeats
/// the line, the missing map taken for a structure.
#[test]
fn a_refusal_names_its_cause_on_the_line_that_is_its_cause() {
    let standard = hbs_catalog::fixtures::std_registry();
    let said = |text: &str, reg: &Registry| -> Vec<(usize, Reason)> {
        let errors = convert(&doc(text), Format::Hbt, reg).unwrap_err();
        for error in &errors {
            assert_ne!(error.detail, error.original, "{error:?}");
            assert_ne!(error.detail.trim(), error.original.trim(), "{error:?}");
        }
        errors
            .iter()
            .map(|error| (error.line, error.reason.clone()))
            .collect()
    };
    // The welcome template's test, written here.
    let welcome = "uses console uart\n\ntest Welcome banner\n  within 1 s\n    expect uart.line contains \"READY\"\n";
    assert_eq!(
        said(welcome, &standard),
        [(3, Reason::Structure), (4, Reason::Structure)]
    );
    let errors = convert(&doc(welcome), Format::Hbt, &standard).unwrap_err();
    assert!(
        errors[0]
            .label(hbs_schema::language::Language::English)
            .contains("test title")
    );
    assert!(
        errors[0]
            .label(hbs_schema::language::Language::Korean)
            .contains("테스트 제목")
    );
    assert_eq!(
        said(
            "uses console uart\ntest 1\n  step 1\n    within 1 s full\n      expect uart.line contains \"READY\"\n",
            &standard
        ),
        [(5, Reason::Unmapped)]
    );
    let reg = registry(false);
    assert_eq!(
        said("test Boot check\n  step 1\n    wait 12 ms\n", &reg),
        [(1, Reason::Structure)]
    );
    assert_eq!(
        said("test 1\n  step one\n    wait 12 ms\n", &reg),
        [(2, Reason::Structure)]
    );
    assert!(
        convert(
            &doc("test 1\n  step 1\n    wait 12 ms\n"),
            Format::Hbt,
            &reg
        )
        .is_ok()
    );
}

/// Package FX-ASK1 (ADR 0038 decision 4): the person lines `ask` and `operator` have no CSV
/// form, and each is refused on its own line with that cause; the `wait` beside them converts.
/// Catches a person line dropped from the CSV without a refusal, and a refusal that says only
/// that the line has no form.
#[test]
fn a_person_line_is_refused_with_its_cause() {
    let reg = registry(false);
    let text = "test 1\n  step 1\n    wait 12 ms\n    ask \"Is the LED green?\"\n    operator \"Press the button\"\n";
    let errors = convert(&doc(text), Format::Hbt, &reg).unwrap_err();
    let said: Vec<(usize, Reason)> = errors
        .iter()
        .map(|error| (error.line, error.reason.clone()))
        .collect();
    assert_eq!(said, [(4, Reason::Structure), (5, Reason::Structure)]);
    for error in &errors {
        let english = error.label(hbs_schema::language::Language::English);
        assert!(english.contains("a person answers"), "{english}");
        let korean = error.label(hbs_schema::language::Language::Korean);
        assert!(korean.contains("사람이 답하는 줄"), "{korean}");
    }
}

/// Package FU3-PLAN (J47): a line the packs map to no CSV form is refused with its own reason,
/// `대응 없음` / `No mapping`, whose detail names the role and the member (and the argument
/// without a key), in both languages. The diagnostic's `풀리지 않음` (the registry or a type
/// does not declare the name) stays the reason of a CSV command name no pack declares.
/// Catches the missing map called `Unresolved` again, a detail with the member alone, and a
/// reason word of one language.
#[test]
fn a_line_without_a_csv_form_has_no_mapping_with_its_role_and_member() {
    use hbs_schema::language::{Language, StatusWord};
    let said = |text: &str, reg: &Registry| -> Vec<(usize, Reason, String)> {
        convert(&doc(text), Format::Hbt, reg)
            .unwrap_err()
            .into_iter()
            .map(|e| (e.line, e.reason, e.detail))
            .collect()
    };
    let action = "uses alpha.fan main\ntest 1\n  step 1\n    main.set_speed speed=5rpm\n";
    assert_eq!(
        said(action, &registry(false)),
        [(4, Reason::Unmapped, "main.set_speed".to_owned())]
    );
    let reading = "uses console uart\ntest 1\n  step 1\n    within 1 s full\n      expect uart.line contains \"READY\"\n";
    assert_eq!(
        said(reading, &hbs_catalog::fixtures::std_registry()),
        [(5, Reason::Unmapped, "uart.line".to_owned())]
    );
    // A map of the action without a key for its argument.
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    let name = |s| Name::new(s).unwrap();
    parts.packs[0].manifest.as_mut().unwrap().csv_map = Some(map(vec![
        wait_map(),
        CsvCommand {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            names: vec!["SetExample".into()],
            kind: CsvKind::Action,
            device: hbs_schema::TypeId::parse("alpha.fan@1"),
            member: name("set_speed"),
            role: CsvRole::Parameter(name("device")),
            omit: Default::default(),
            params: vec![],
        },
    ]));
    let keyless = Registry::build(parts, UnitTable::product());
    assert_eq!(
        said(action, &keyless),
        [(4, Reason::Unmapped, "main.set_speed · speed".to_owned())]
    );
    let refusal = &convert(&doc(action), Format::Hbt, &registry(false)).unwrap_err()[0];
    assert_eq!(
        refusal.label(Language::English),
        "4 · Cannot convert (No mapping: main.set_speed) ·     main.set_speed speed=5rpm"
    );
    assert_eq!(
        refusal.label(Language::Korean),
        "4 · 변환할 수 없음(대응 없음: main.set_speed) ·     main.set_speed speed=5rpm"
    );
    for language in Language::ALL {
        assert_ne!(
            Reason::Unmapped.label(language),
            StatusWord::Unresolved.text(language)
        );
        assert_eq!(
            Reason::Unresolved.label(language),
            StatusWord::Unresolved.text(language)
        );
    }
    // From CSV, a command name no pack declares is the diagnostic's word.
    let errors = convert(
        &doc(include_str!("../../../../fixtures/s7/csv/refusal.csv")),
        Format::Csv,
        &registry(false),
    )
    .unwrap_err();
    assert_eq!(errors[0].reason, Reason::Unresolved);
}

/// BB3-FIX-FN, FN-F1 and FN-F16 (`hbs_plan.md` 1680, J47): `대응 없음` is a line that resolves
/// with no CSV form; a member or an argument the role's type does not declare is `풀리지 않음`,
/// whatever the packs map. The three are told apart, each with its detail: a member the type
/// does not declare (`main.set_sped`), an argument the verb does not declare
/// (`main.set_speed · sped`), and a declared action with no map (`main.set_speed`); the same for
/// a reading's argument (`input.edge · nope`). The other details of the contract: a reading's
/// expectation whose map has no `expected` key (`input.edge · expected`) and a wait with no map
/// (`wait`). Catches the map looked for before the declaration (before the fix: `No mapping` for
/// the two undeclared names), a detail without the role or the argument, and a refusal of a
/// declared, mapped line.
#[test]
fn an_undeclared_member_or_argument_is_unresolved_whatever_the_map() {
    let said = |text: &str, reg: &Registry| -> Vec<(usize, Reason, String)> {
        convert(&doc(text), Format::Hbt, reg)
            .unwrap_err()
            .into_iter()
            .map(|e| (e.line, e.reason, e.detail))
            .collect()
    };
    let line = |body: &str| format!("uses alpha.fan main\ntest 1\n  step 1\n    {body}\n");
    let name = |s| Name::new(s).unwrap();
    // The action `set_speed` mapped with a key for its argument.
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    parts.packs[0].manifest.as_mut().unwrap().csv_map = Some(map(vec![
        wait_map(),
        CsvCommand {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            names: vec!["SetExample".into()],
            kind: CsvKind::Action,
            device: hbs_schema::TypeId::parse("alpha.fan@1"),
            member: name("set_speed"),
            role: CsvRole::Parameter(name("device")),
            omit: Default::default(),
            params: vec![("v".into(), name("speed"))],
        },
    ]));
    let mapped = Registry::build(parts, UnitTable::product());
    for reg in [&registry(false), &mapped] {
        assert_eq!(
            said(&line("main.set_sped speed=5rpm"), reg),
            [(4, Reason::Unresolved, "main.set_sped".to_owned())]
        );
        assert_eq!(
            said(&line("main.set_speed sped=5rpm"), reg),
            [(4, Reason::Unresolved, "main.set_speed · sped".to_owned())]
        );
    }
    assert_eq!(
        said(&line("main.set_speed speed=5rpm"), &registry(false)),
        [(4, Reason::Unmapped, "main.set_speed".to_owned())]
    );
    let header = hbs_plan::scenario_csv::HEADER;
    assert_eq!(
        convert(
            &doc(&line("main.set_speed speed=5rpm")),
            Format::Hbt,
            &mapped
        )
        .unwrap(),
        format!("{header}\n1,1,SetExample,device=main;v=5rpm,0,\n")
    );
    // A reading: its undeclared argument, then a map without the `expected` key.
    let observed = |source: &str| {
        format!(
            "uses alpha.pulse input\ntest 1\n  step 1\n    within 11 ms full\n      expect {source} == \"second\"\n"
        )
    };
    let keyed = pulse_registry(vec![receive(vec![("text".into(), name("expected"))])]);
    assert_eq!(
        said(&observed("input.edge nope=1"), &keyed),
        [(5, Reason::Unresolved, "input.edge · nope".to_owned())]
    );
    assert_eq!(
        convert(&doc(&observed("input.edge")), Format::Hbt, &keyed).unwrap(),
        format!("{header}\n1,1,Receive,text=second,11,\n")
    );
    assert_eq!(
        said(
            &observed("input.edge"),
            &pulse_registry(vec![receive(vec![])])
        ),
        [(5, Reason::Unmapped, "input.edge · expected".to_owned())]
    );
    // A wait with no map: the member alone, as no role calls it.
    let unmapped = Registry::build(
        hbs_catalog::fixtures::parts_two_dimensions(),
        UnitTable::product(),
    );
    assert_eq!(
        said("test 1\n  step 1\n    wait 12 ms\n", &unmapped),
        [(3, Reason::Unmapped, "wait".to_owned())]
    );
}

/// C-F22 of the independent review of FU3 (TS-5): the registry of the hand pair
/// (`csv_action_event_registry`) is made by `Registry::build`, the one public way to a registry
/// with a CSV map (the catalog's hand-made registries have none; `hbs_catalog` is outside this
/// package). What that build gives is pinned here against the fixture's hand values, so that a
/// change of the catalog's reading cannot change the fixture unseen: no problem, the type
/// `example.pulse@1` of the pack `example`, its verb `write` with the three hand parameters and
/// defaults, its event `edge` with its one text field, and the three CSV commands as given.
#[test]
fn the_hand_pair_s_registry_holds_the_fixture_s_hand_values() {
    use hbs_catalog::ReadingClass;
    use hbs_schema::{Origin, TypeId, Value, ValueType};
    let reg = hbs_plan::fixtures::csv_action_event_registry();
    assert!(reg.problems().is_empty(), "{:?}", reg.problems());
    let id = TypeId::parse("example.pulse@1").unwrap_or_else(|| panic!("the type id"));
    let kind = reg
        .type_by_id(&id)
        .unwrap_or_else(|| panic!("example.pulse@1"));
    assert_eq!(
        reg.pack_of_type(&id).map(|pack| pack.id.as_str()),
        Some("example")
    );
    assert_eq!(
        kind.verbs
            .iter()
            .map(|verb| (
                verb.name.as_str(),
                verb.params
                    .iter()
                    .map(|p| (p.name.as_str(), p.value_type.clone(), p.default.clone()))
                    .collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>(),
        [(
            "write",
            vec![
                (
                    "text",
                    ValueType::Text,
                    Some(Value::Text("unset".to_owned()))
                ),
                ("count", ValueType::Int, Some(Value::Int(7))),
                ("flag", ValueType::Bool, Some(Value::Bool(true))),
            ]
        )]
    );
    assert_eq!(
        kind.readings
            .iter()
            .map(|reading| (
                reading.name.as_str(),
                reading.class,
                reading.origin,
                reading
                    .fields
                    .iter()
                    .map(|field| (field.name.as_str(), field.value_type.clone()))
                    .collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>(),
        [(
            "edge",
            ReadingClass::Event,
            Origin::Measured,
            vec![("text", ValueType::Text)]
        )]
    );
    assert_eq!(
        reg.csv_commands()
            .entries()
            .iter()
            .map(|command| (
                command.names.clone(),
                command.kind,
                command.member.as_str(),
                command.params.clone(),
                command.omit.iter().cloned().collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>(),
        [
            (
                vec!["Wait".to_owned(), "WaitTime".to_owned()],
                CsvKind::Wait,
                "wait",
                vec![("waitTime".to_owned(), Name::new("duration_ms").unwrap())],
                vec![]
            ),
            (
                vec!["Send".to_owned()],
                CsvKind::Action,
                "write",
                ["text", "count", "flag"]
                    .map(|p| (p.to_owned(), Name::new(p).unwrap()))
                    .to_vec(),
                vec!["count".to_owned(), "flag".to_owned(), "text".to_owned()]
            ),
            (
                vec!["Receive".to_owned()],
                CsvKind::Event,
                "edge",
                vec![("text".to_owned(), Name::new("expected").unwrap())],
                vec![]
            ),
        ]
    );
}

/// Package FU3-PLAN (P2): the CSV table of an HBT document is the conversion's text as rows —
/// each row's line in the text, its record, its cells before quoting and the HBT lines of its
/// slot and of itself — and its text is the bytes `convert` gives. Catches a view that has to
/// read the CSV text back (the cells are not the unquoted record), a source line paired by
/// position, and a table or a conversion whose text is not the hand CSV file. The table's and
/// the conversion's text and refusals are compared with hand values, not with each other (C-F11
/// of the independent review of FU3: `convert` is the table's text, so that comparison could not
/// fail).
#[test]
fn the_csv_table_gives_each_row_its_cells_and_its_source_lines() {
    use hbs_plan::fixtures::{TEXT_CSV_ACTION_EVENT_CSV, TEXT_CSV_ACTION_EVENT_HBT};
    let reg = hbs_plan::fixtures::csv_action_event_registry();
    let table = Format::csv_table(&doc(TEXT_CSV_ACTION_EVENT_HBT), &reg).unwrap();
    assert_eq!(table.text(), TEXT_CSV_ACTION_EVENT_CSV);
    assert_eq!(
        convert(&doc(TEXT_CSV_ACTION_EVENT_HBT), Format::Hbt, &reg).unwrap(),
        TEXT_CSV_ACTION_EVENT_CSV
    );
    let rows: Vec<_> = table
        .rows
        .iter()
        .map(|r| (r.line, r.record.as_str(), r.source))
        .collect();
    let records: Vec<&str> = TEXT_CSV_ACTION_EVENT_CSV.lines().skip(1).collect();
    assert_eq!(
        rows,
        [
            (2, records[0], (4, 4)),
            (3, records[1], (6, 6)),
            (4, records[2], (8, 8)),
            (5, records[3], (10, 11)),
        ]
    );
    assert_eq!(
        table.rows[2].cells,
        ["1", "3", "Send", "text=;count=0;flag=false", "0", ""].map(String::from)
    );
    // A cell that CSV quotes: the cells are before quoting, the record after it.
    let quoted = "test 1\n  step 1\n    # say \"ok\", now\n    wait 2 ms\n";
    let table = Format::csv_table(&doc(quoted), &registry(false)).unwrap();
    assert_eq!(table.rows[0].cells[5], "say \"ok\", now");
    assert_eq!(
        table.rows[0].record,
        "1,1,Wait,waitTime=2,0,\"say \"\"ok\"\", now\""
    );
    assert_eq!(table.rows[0].source, (4, 4));
    // The refusals, by hand: a title that is not a number is that line's refusal, in both.
    let refused = "test one\n  step 1\n    wait 2 ms\n";
    let expected = vec![hbs_plan::scenario_csv::Refusal {
        line: 1,
        original: "test one".to_owned(),
        reason: Reason::Structure,
        detail:
            "the test title is not a decimal number above the one before (it is the TC# column)"
                .to_owned(),
        translated: Some((
            hbs_schema::language::Language::Korean,
            "테스트 제목이 앞의 것보다 큰 10진 번호가 아님(TC# 열)".to_owned(),
        )),
    }];
    assert_eq!(
        Format::csv_table(&doc(refused), &registry(false)).unwrap_err(),
        expected
    );
    assert_eq!(
        convert(&doc(refused), Format::Hbt, &registry(false)).unwrap_err(),
        expected
    );
}
