use crate::support::Scratch;
use hbs_catalog::{CsvCommand, CsvKind, CsvRole, Registry, TypeFilePart};
use hbs_schema::fixtures::{digest, name, type_id};
use hbs_workspace::scenario_file::{self, FileError, Format};

#[test]
fn a_test_case_must_release_each_role_before_its_boundary_in_both_formats() {
    // The type `supply` comes in a pack of id `std`: an unqualified type id is the std pack's
    // alone (GEN-R-15: a type id is of its pack's name space). Before package FX-GEN-W it was
    // put in the pack `alpha`, which the registry now refuses.
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    let mut std_pack = parts.packs[0].clone();
    std_pack.folder = "std".into();
    if let Some(manifest) = std_pack.manifest.as_mut() {
        manifest.id = hbs_schema::TypeName::new("std").unwrap();
    }
    let ty = hbs_catalog::fixtures::TEXT_STD_SUPPLY;
    std_pack.types = vec![TypeFilePart {
        file: "supply.type.toml".into(),
        digest: digest('e'),
        tree: hbs_files::parse_toml(ty.as_bytes()).unwrap(),
        text: ty.into(),
    }];
    parts.packs.push(std_pack);
    let pack = parts.packs.last_mut().unwrap();
    let command = |alias: &str, verb: &str| CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec![alias.into()],
        kind: CsvKind::Action,
        device: Some(type_id("supply", 1)),
        member: name(verb),
        role: CsvRole::Parameter(name("device")),
        omit: Default::default(),
        params: vec![],
    };
    pack.manifest.as_mut().unwrap().csv_map = Some(hbs_catalog::CsvMapFile {
        text: String::new(),
        declarations: Ok(vec![command("Enable", "on"), command("Disable", "off")]),
    });
    let reg = Registry::build(parts, hbs_schema::UnitTable::product());
    let scratch = Scratch::new("csv-scope-end");
    let head = hbs_plan::scenario_csv::HEADER;
    let on = "1,1,Enable,device=main,0,";
    let off = "1,2,Disable,device=main,0,";
    let script = "uses supply main\ntest 1\n  on fail continue\n  step 1\n    main.on\n";
    let cross = format!("{head}\n{on}\n2,1,Disable,device=main,0,\n");
    let other_role = format!("{head}\n{on}\n1,2,Disable,device=other,0,\n");
    for (from, to, source, line, raw) in [
        ("test.hbt", Format::Csv, script, 5, "    main.on"),
        ("test.csv", Format::Hbt, cross.as_str(), 2, on),
        ("test.csv", Format::Hbt, other_role.as_str(), 2, on),
    ] {
        let input = scratch.write(&[from], source.as_bytes());
        let target = scratch.root().join(format!("out.{}", to.extension()));
        let err = scenario_file::read(&input, to, Some(&reg))
            .and_then(|(bytes, _)| scenario_file::publish(&target, to, &bytes))
            .unwrap_err();
        let FileError::Conversion(errors) = err else {
            panic!("{err:?}")
        };
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!((errors[0].line, errors[0].original.as_str()), (line, raw));
        assert!(errors[0].detail.contains("main.off"), "{errors:?}");
        assert!(!target.exists());
    }
    let balanced = format!("{head}\n{on}\n{off}\n");
    let hbt = format!("{script}  step 2\n    main.off\n");
    for (from, to, input, expected) in [
        ("balanced.csv", Format::Hbt, &balanced, &hbt),
        ("balanced.hbt", Format::Csv, &hbt, &balanced),
    ] {
        let path = scratch.write(&[from], input.as_bytes());
        assert_eq!(
            scenario_file::read(&path, to, Some(&reg)).unwrap().0,
            expected.as_bytes()
        );
    }
    scratch.finish();
}

#[test]
fn an_existing_destination_at_publication_has_the_same_two_language_reason() {
    use hbs_workspace::{IoFailure, Language, SaveError, SaveStep, scenario_file::FileError};
    let error = FileError::Write(SaveError::Io {
        step: SaveStep::Replace,
        failure: IoFailure {
            kind: std::io::ErrorKind::AlreadyExists,
            os_code: None,
            message: "example".into(),
        },
        leftover: None,
    });
    assert_eq!(
        error.message(Language::English),
        "Destination already exists"
    );
    assert_eq!(error.message(Language::Korean), "대상 파일이 이미 있음");
}
