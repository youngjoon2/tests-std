use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry};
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
fn map(entries: Vec<CsvCommand>) -> hbs_catalog::CsvMapFile {
    hbs_catalog::CsvMapFile {
        declarations: Ok(entries),
        text: String::new(),
    }
}
fn wait_map() -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["Wait".into(), "WaitTime".into()],
        kind: CsvKind::Wait,
        device: None,
        member: hbs_schema::fixtures::name("wait"),
        role: CsvRole::None,
        omit: Default::default(),
        params: vec![("waitTime".into(), hbs_schema::fixtures::name("duration_ms"))],
    }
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
    assert_eq!(timeline(HBT, &reg), timeline(&converted, &reg));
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

#[test]
fn events_that_consume_shared_evidence_cannot_be_converted() {
    use hbs_schema::fixtures::{TreeBuilder, TreeItem};
    const TYPE: &str = "type = \"example.pulse@1\"\nper_channel = false\nsafe = \"none\"\n[reading.edge]\nclass = \"event\"\norigin = \"measured\"\n[reading.edge.field.text]\ntype = \"text\"\n[twin]\n";
    let tree = TreeBuilder::new("pulse", TYPE)
        .pair("type", TreeItem::text("example.pulse@1"))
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
    let name = |s| Name::new(s).unwrap();
    pack.manifest.as_mut().unwrap().csv_map = Some(map(vec![CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["Receive".into()],
        kind: CsvKind::Event,
        device: hbs_schema::TypeId::parse("example.pulse@1"),
        member: name("edge"),
        role: CsvRole::Fixed(name("input")),
        omit: ["text".to_owned()].into(),
        params: vec![("text".into(), name("expected"))],
    }]));
    let reg = Registry::build(parts, UnitTable::product());
    let header = hbs_plan::scenario_csv::HEADER;
    let csv = format!("{header}\n1,1,Receive,text=second,8,\n1,1,Receive,,11,\n");
    let hbt = "uses example.pulse input\ntest 1\n  step 1\n    within 11 ms full\n      expect input.edge == \"second\"\n      expect input.edge\n";
    let errors = convert(&doc(&csv), Format::Csv, &reg).unwrap_err();
    assert_eq!(errors.iter().map(|e| e.line).collect::<Vec<_>>(), [2, 3]);
    assert!(errors.iter().all(|e| e.reason == Reason::Timing));
    assert!(convert(&doc(hbt), Format::Hbt, &reg).is_err());
    let single = format!("{header}\n1,1,Receive,text=second,11,\n");
    let projected = convert(&doc(&single), Format::Csv, &reg).unwrap();
    assert_window(&projected, &reg, "input", "example.pulse", None, 11, 1);
    assert_eq!(
        convert(&doc(&projected), Format::Hbt, &reg).unwrap(),
        single
    );
}
