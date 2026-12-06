//! ADR 0066 (`scenario-csv.md`): the conventions of external CSV files the conversion reads (the
//! header `Timeout`, the numbers 0 and `0x`), the map of version 3 with `[roles]`, and map
//! entries that name a type of another pack. The registries are the two packs `alpha`
//! (`alpha.fan@1`) and `beta` (`beta.pump@1`) of `hbs_catalog::fixtures::parts_two_dimensions`
//! with hand maps. The slip each case catches is named on it.

use hbs_catalog::{CsvCommand, CsvKind, CsvRole, CsvRoles, Registry, RegistryProblem};
use hbs_plan::fixtures::{csv_key as key, csv_map as map, csv_wait_map as wait_map};
use hbs_plan::scenario_csv::{
    Format, HEADER, Reason, TimeHeader, convert, draft, time_header, unconverted_lines,
};
use hbs_plan::{DutInput, PlanInput, SourceFile, build};
use hbs_schema::fixtures::digest;
use hbs_schema::{Name, TypeId, UnitTable};
use hbs_script::UnconvertedReason;
use hbs_text::TextDocument;

fn doc(s: &str) -> TextDocument {
    TextDocument::parse(s.as_bytes()).unwrap_or_else(|e| panic!("invalid hand document: {e:?}"))
}

fn name(s: &str) -> Name {
    Name::new(s).unwrap_or_else(|| panic!("invalid hand name {s}"))
}

fn type_id(s: &str) -> TypeId {
    TypeId::parse(s).unwrap_or_else(|| panic!("invalid hand type id {s}"))
}

/// The CSV command `SetExample`: the verb `set_speed` of `alpha.fan@1`, the key `v` its
/// argument `speed`, the role as `role` says.
fn set(role: CsvRole) -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["SetExample".into()],
        kind: CsvKind::Action,
        device: Some(type_id("alpha.fan@1")),
        member: name("set_speed"),
        role,
        omit: Default::default(),
        params: vec![key("v", "speed")],
    }
}

/// The parts of two dimensions with `alpha` and `beta` mapping what is given.
fn registry(alpha: Option<Vec<CsvCommand>>, beta: Option<Vec<CsvCommand>>) -> Registry {
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    for (pack, entries) in parts.packs.iter_mut().zip([alpha, beta]) {
        if let Some(entries) = entries {
            pack.manifest
                .as_mut()
                .unwrap_or_else(|| panic!("hand pack has no manifest"))
                .csv_map = Some(map(entries));
        }
    }
    Registry::build(parts, UnitTable::product())
}

fn csv(rows: &str) -> String {
    format!("{HEADER}\n{rows}")
}

/// The CSV with the header `Timeout` converts to the bytes of the same CSV with `WindowTime`,
/// in the strict conversion and the draft, and its cell is the slot's time; `time_header` says
/// which header the file has. Both time headers together are refused on the header's line with
/// that cause. The conversion to CSV writes `WindowTime`. The slips: `Timeout` still refused,
/// its cell read as another column, the alias unseen by the caller, both headers taken, the
/// alias written back.
#[test]
fn the_header_timeout_reads_as_the_time_column() {
    let reg = registry(
        Some(vec![set(CsvRole::Parameter(name("device"))), wait_map()]),
        None,
    );
    let window = csv("1,1,SetExample,device=main;v=5rpm,0,apply\n1,2,Wait,,40,\n");
    let timeout = window.replacen("WindowTime", "Timeout", 1);
    let hbt = "uses alpha.fan main\ntest 1\n  on fail continue\n  step 1\n    # apply\n    main.set_speed speed=5rpm\n  step 2\n    wait 40 ms\n";
    for (source, header) in [
        (&window, TimeHeader::WindowTime),
        (&timeout, TimeHeader::Timeout),
    ] {
        assert_eq!(time_header(&doc(source)), Some(header));
        assert_eq!(convert(&doc(source), Format::Csv, &reg).as_deref(), Ok(hbt));
        let drafted = draft(&doc(source), &reg).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(drafted.text, hbt);
    }
    assert_eq!(
        convert(&doc(hbt), Format::Hbt, &reg).unwrap_or_else(|e| panic!("{e:?}")),
        csv("1,1,SetExample,device=main;v=5rpm,0,apply\n1,2,Wait,waitTime=40,0,\n")
    );
    // A comment and a blank line before the header, and a BOM, are not the header.
    let commented = format!("\u{feff}# from the bench\n\n{timeout}");
    assert_eq!(time_header(&doc(&commented)), Some(TimeHeader::Timeout));
    for header in [
        "TC#,Sequence,Command,Params,WindowTime,Timeout,Description",
        "TC#,Sequence,Command,Params,Timeout,WindowTime",
    ] {
        let both = format!("{header}\n1,2,Wait,,40,\n");
        assert_eq!(time_header(&doc(&both)), None);
        let refused = convert(&doc(&both), Format::Csv, &reg).unwrap_err();
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(
            (
                refused[0].line,
                &refused[0].reason,
                refused[0].original.as_str()
            ),
            (1, &Reason::Syntax, header)
        );
        assert_eq!(refused[0].detail, "WindowTime and Timeout together");
        assert!(draft(&doc(&both), &reg).is_err());
    }
    let other = "TC#,Sequence,Command,Params,Time,Description\n1,2,Wait,,40,\n";
    assert_eq!(time_header(&doc(other)), None);
    assert_eq!(
        convert(&doc(other), Format::Csv, &reg).unwrap_err()[0].detail,
        HEADER
    );
}

/// `TC#` and `Sequence` take 0 and `0x` with hexadecimal digits: the same number is the same
/// test or slot whatever its spelling, `.hbt` writes the decimal number (`test 0`, `step 0`),
/// the plan builds that file without a finding, and the conversion to CSV writes 0 back. A sign,
/// a decimal leading zero, `0X`, `0x` alone, a letter that is no hexadecimal digit and a number
/// past `u32` stay refused on their line. The slips: 0 or `0x` still refused, a hexadecimal
/// number read as decimal, two spellings of one number made two slots, a negative number taken,
/// `test 0` refused back to CSV or by the plan.
#[test]
fn zero_and_hexadecimal_numbers_are_plain_numbers() {
    let reg = registry(Some(vec![wait_map()]), None);
    let rows = csv("0,0,Wait,waitTime=5,0,\n0,1,Wait,waitTime=6,0,\n16,0,Wait,waitTime=7,0,\n");
    let hbt = "test 0\n  on fail continue\n  step 0\n    wait 5 ms\n  step 1\n    wait 6 ms\ntest 16\n  on fail continue\n  step 0\n    wait 7 ms\n";
    assert_eq!(convert(&doc(&rows), Format::Csv, &reg).as_deref(), Ok(hbt));
    assert_eq!(
        convert(&doc(hbt), Format::Hbt, &reg).as_deref(),
        Ok(rows.as_str())
    );
    let hex =
        csv("0x0,0x0,Wait,waitTime=5,0,\n0,0x01,Wait,waitTime=6,0,\n0x10,0,Wait,waitTime=7,0,\n");
    assert_eq!(convert(&doc(&hex), Format::Csv, &reg).as_deref(), Ok(hbt));
    let joined = csv("1,1,Wait,waitTime=5,0,\n0x1,0x1,Wait,waitTime=6,0,\n");
    assert_eq!(
        convert(&doc(&joined), Format::Csv, &reg).as_deref(),
        Ok("test 1\n  on fail continue\n  step 1\n    wait 5 ms\n    wait 6 ms\n")
    );
    let upper = csv("0xFF,0xa,Wait,waitTime=5,0,\n");
    assert_eq!(
        convert(&doc(&upper), Format::Csv, &reg).as_deref(),
        Ok("test 255\n  on fail continue\n  step 10\n    wait 5 ms\n")
    );
    let source = doc(hbt);
    let script = hbs_script::parse(&source);
    let profile = hbs_bench::fixtures::dut_board_a();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&source, &script, &digest('a'))],
        registry: &reg,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        pack_groups: &[],
        listed: &[],
    });
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    for (row, cell) in [
        ("-1,1,Wait,,5,", "TC#"),
        ("1,-2,Wait,,5,", "Sequence"),
        ("+1,1,Wait,,5,", "TC#"),
        ("00,1,Wait,,5,", "TC#"),
        ("1,01,Wait,,5,", "Sequence"),
        ("0X1,1,Wait,,5,", "TC#"),
        ("0x,1,Wait,,5,", "TC#"),
        ("1,0x1g,Wait,,5,", "Sequence"),
        ("0x100000000,1,Wait,,5,", "TC#"),
        ("4294967296,1,Wait,,5,", "TC#"),
    ] {
        let refused = convert(&doc(&csv(&format!("{row}\n"))), Format::Csv, &reg).unwrap_err();
        assert_eq!(
            refused
                .iter()
                .map(|r| (r.line, &r.reason, r.detail.as_str(), r.original.as_str()))
                .collect::<Vec<_>>(),
            [(2, &Reason::Syntax, cell, row)]
        );
    }
}

/// A version 3 `param:` role reads its cell through the map file's `[roles]`: a spelling of the
/// table is its role, a role name is itself, both ways; one role from two spellings in one
/// conversion is a conflict on the later row (the draft keeps it as a `conflict` line); without
/// the table, or outside it, a spelling that is no role name is a parameter error that names
/// the cell. The slips: the table not read, the role name written back instead of the spelling,
/// `FAN-1` and `fan_1` joined into one role, a spelling guessed (`-` made `_`).
#[test]
fn the_roles_table_reads_spellings_both_ways() {
    let table = CsvRoles::new(vec![("FAN-1".into(), name("fan_1"))]);
    let reg = registry(
        Some(vec![set(CsvRole::Spelled(name("device"), table))]),
        None,
    );
    let spelled = csv("1,1,SetExample,device=FAN-1;v=5rpm,0,apply\n");
    let hbt = "uses alpha.fan fan_1\ntest 1\n  on fail continue\n  step 1\n    # apply\n    fan_1.set_speed speed=5rpm\n";
    assert_eq!(
        convert(&doc(&spelled), Format::Csv, &reg).as_deref(),
        Ok(hbt)
    );
    assert_eq!(
        convert(&doc(hbt), Format::Hbt, &reg).as_deref(),
        Ok(spelled.as_str())
    );
    let bare = csv("1,1,SetExample,device=main;v=5rpm,0,\n");
    let main = "uses alpha.fan main\ntest 1\n  on fail continue\n  step 1\n    main.set_speed speed=5rpm\n";
    assert_eq!(convert(&doc(&bare), Format::Csv, &reg).as_deref(), Ok(main));
    assert_eq!(
        convert(&doc(main), Format::Hbt, &reg).as_deref(),
        Ok(bare.as_str())
    );
    let mixed =
        csv("1,1,SetExample,device=FAN-1;v=5rpm,0,\n1,2,SetExample,device=fan_1;v=5rpm,0,\n");
    let refused = convert(&doc(&mixed), Format::Csv, &reg).unwrap_err();
    assert_eq!(
        refused
            .iter()
            .map(|r| (r.line, &r.reason, r.detail.as_str()))
            .collect::<Vec<_>>(),
        [(3, &Reason::Conflict, "fan_1 · FAN-1 / fan_1")]
    );
    let drafted = draft(&doc(&mixed), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        drafted.text,
        "uses alpha.fan fan_1\ntest 1\n  on fail continue\n  step 1\n    fan_1.set_speed speed=5rpm\n  step 2\n    unconverted conflict '1,2,SetExample,device=fan_1;v=5rpm,0,'\n"
    );
    assert_eq!(drafted.unconverted, [(UnconvertedReason::Conflict, 1)]);
    let outside = csv("1,1,SetExample,device=FAN-2;v=5rpm,0,\n");
    let plain = registry(Some(vec![set(CsvRole::Parameter(name("device")))]), None);
    for (registry, source, cell) in [
        (&reg, &outside, "device=FAN-2"),
        (&plain, &spelled, "device=FAN-1"),
    ] {
        let refused = convert(&doc(source), Format::Csv, registry).unwrap_err();
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(refused[0].reason, Reason::Params);
        assert_eq!(
            refused[0].detail,
            format!("{cell} · not a role name and not in [roles]")
        );
    }
}

/// A map entry names the type of any selected pack: `beta`'s map of `alpha.fan@1` converts both
/// ways with no error of the index. An entry whose type no selected pack gives (none of that
/// name, or another major) leaves the other maps working: its pack has a finding, and only its
/// rows are refused as a pack declaration error (the draft keeps them as `declaration` lines).
/// The map's summary names each type of another pack with the pack that gives it. The slips:
/// another pack's type refused, one missing type refusing every conversion, the row's refusal
/// without the type, a summary without the giver.
#[test]
fn a_map_entry_names_a_type_of_any_selected_pack() {
    let gone = |alias: &str, id: &str| CsvCommand {
        names: vec![alias.into()],
        device: Some(type_id(id)),
        member: name("go"),
        role: CsvRole::Fixed(name("main")),
        params: Vec::new(),
        ..set(CsvRole::Fixed(name("main")))
    };
    let reg = registry(
        None,
        Some(vec![
            set(CsvRole::Parameter(name("device"))),
            gone("Gone", "gamma.none@1"),
            gone("Later", "alpha.fan@2"),
        ]),
    );
    assert!(reg.csv_commands().errors().is_empty());
    let finding = |id: &str| {
        reg.problems().iter().any(|problem| {
            matches!(problem, RegistryProblem::Pack { folder, problem: hbs_catalog::PartProblem::Findings { diagnostics, .. }, .. }
                if folder == "beta" && diagnostics.iter().any(|d| d.message_in(hbs_schema::language::Language::English).contains(id)))
        })
    };
    assert!(finding("gamma.none@1") && finding("alpha.fan@2"));
    let good = csv("1,1,SetExample,device=main;v=5rpm,0,\n");
    let hbt = "uses alpha.fan main\ntest 1\n  on fail continue\n  step 1\n    main.set_speed speed=5rpm\n";
    assert_eq!(convert(&doc(&good), Format::Csv, &reg).as_deref(), Ok(hbt));
    assert_eq!(
        convert(&doc(hbt), Format::Hbt, &reg).as_deref(),
        Ok(good.as_str())
    );
    let partly = csv("1,1,SetExample,device=main;v=5rpm,0,\n1,2,Gone,,0,\n1,3,Later,,0,\n");
    let refused = convert(&doc(&partly), Format::Csv, &reg).unwrap_err();
    assert_eq!(
        refused
            .iter()
            .map(|r| (r.line, &r.reason, r.detail.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                3,
                &Reason::Declaration,
                "csv-map.toml · Gone · No selected pack gives the type gamma.none@1"
            ),
            (
                4,
                &Reason::Declaration,
                "csv-map.toml · Later · No selected pack gives the type alpha.fan@2"
            ),
        ]
    );
    let drafted = draft(&doc(&partly), &reg).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        drafted.text,
        "uses alpha.fan main\ntest 1\n  on fail continue\n  step 1\n    main.set_speed speed=5rpm\n  step 2\n    unconverted declaration '1,2,Gone,,0,'\n  step 3\n    unconverted declaration '1,3,Later,,0,'\n"
    );
    assert_eq!(
        unconverted_lines(&hbs_script::parse(&doc(&drafted.text))).len(),
        2
    );
    let maps = reg.csv_maps();
    assert_eq!(maps.len(), 1, "{maps:?}");
    assert_eq!(maps[0].origin.pack.as_str(), "beta");
    assert_eq!(maps[0].commands, 3);
    assert_eq!(
        maps[0]
            .outside
            .iter()
            .map(|(id, giver)| (
                id.to_string(),
                giver.as_ref().map(|p| p.as_str().to_owned())
            ))
            .collect::<Vec<_>>(),
        [
            ("alpha.fan@1".to_owned(), Some("alpha".to_owned())),
            ("alpha.fan@2".to_owned(), None),
            ("gamma.none@1".to_owned(), None),
        ]
    );
}

/// One alias in the maps of two packs is a conflict that names both packs, from CSV and back
/// (one member that two entries map). The slips: a conflict without its packs, one pack's entry
/// chosen.
#[test]
fn an_alias_of_two_packs_is_a_conflict_that_names_both() {
    let fixed = || set(CsvRole::Fixed(name("main")));
    let reg = registry(Some(vec![fixed()]), Some(vec![fixed()]));
    let rows = csv("1,1,SetExample,v=5rpm,0,\n");
    let refused = convert(&doc(&rows), Format::Csv, &reg).unwrap_err();
    assert_eq!(
        refused
            .iter()
            .map(|r| (&r.reason, r.detail.as_str()))
            .collect::<Vec<_>>(),
        [(&Reason::Conflict, "SetExample · alpha 1.0.0, beta 1.0.0")]
    );
    let hbt = "uses alpha.fan main\ntest 1\n  on fail continue\n  step 1\n    main.set_speed speed=5rpm\n";
    let refused = convert(&doc(hbt), Format::Hbt, &reg).unwrap_err();
    assert_eq!(
        refused
            .iter()
            .map(|r| (&r.reason, r.detail.as_str()))
            .collect::<Vec<_>>(),
        [(&Reason::Conflict, "set_speed · alpha 1.0.0, beta 1.0.0")]
    );
}
