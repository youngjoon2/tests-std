//! Package UXR-NAV (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9;
//! `hbs_plan.md` 19): the names of a test file with the declaration the binding finds for each,
//! and the declared names of a kind in the order of their declarations. Written over hand-made
//! files with the std registry and the DUT profile `ecu_a`.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    Declared, DutInput, ImportTarget, NameKind, NameUse, PlanInput, ProcedureLayers, ProfilePlace,
    SourceFile, declared_names, name_uses,
};
use hbs_schema::fixtures::digest;
use hbs_script::Script;
use hbs_text::TextDocument;

const TEST: &str = "import 'lib.hbt'
uses supply main
group zeta
  main.off
group power_up
  param psu supply
  psu.on
  dev.on
test Boot
  call power_up psu=main
  call lib_group
  call powr_up
  call dut.reset
  expect main.voltage <= $dut.rail.vbat.max
  expect main.voltage <= $dut.role.main.rail.max
  expect main.voltage <= $dut.rail.vbatt.max
  ign.close
  mian.on
";

const LIB: &str = "group lib_group
  wait 1 s
";

const PROCEDURES: &str = "group reset
  wait 1 s
";

fn document(text: &str) -> TextDocument {
    match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("{error:?}"),
    }
}

/// The three documents with their parses.
struct Files {
    documents: Vec<TextDocument>,
    scripts: Vec<Script>,
}

impl Files {
    fn new() -> Files {
        let documents: Vec<TextDocument> = [TEST, LIB, PROCEDURES].map(document).into();
        let scripts = documents.iter().map(hbs_script::parse).collect();
        Files { documents, scripts }
    }

    /// The uses of the test file, with the profile when `profile`, and the candidates of each.
    fn uses(&self, profile: bool) -> (Vec<NameUse>, Vec<Vec<String>>) {
        let digest = digest('d');
        let registry = std_registry();
        let ecu_a = dut_ecu_a();
        let import = self.documents[0].lines()[0].id;
        let mut files: Vec<SourceFile<'_>> = self
            .documents
            .iter()
            .zip(&self.scripts)
            .map(|(document, script)| SourceFile::new(document, script, &digest))
            .collect();
        files[0].imports = vec![(import, ImportTarget::File(1))];
        let input = PlanInput {
            files: &files,
            pack_groups: &[],
            registry: &registry,
            dut: profile.then_some(DutInput {
                profile: &ecu_a,
                procedures: Some(2),
            }),
            listed: &[],
        };
        let uses = name_uses(&input, ProcedureLayers::default(), 0);
        let candidates = uses
            .iter()
            .map(|found| {
                declared_names(&input, ProcedureLayers::default(), 0, found)
                    .into_iter()
                    .map(|name| name.name)
                    .collect()
            })
            .collect();
        (uses, candidates)
    }

    /// The line number (from 1) of `line` of file `file`.
    fn number(&self, file: usize, line: hbs_text::LineId) -> usize {
        match self.documents[file]
            .lines()
            .iter()
            .position(|found| found.id == line)
        {
            Some(index) => index + 1,
            None => panic!("no line {line:?} in file {file}"),
        }
    }
}

/// The use written `name` on line `line` (from 1) of the test file.
fn find<'u>(files: &Files, uses: &'u [NameUse], name: &str, line: usize) -> (usize, &'u NameUse) {
    match uses
        .iter()
        .enumerate()
        .find(|(_, found)| found.name == name && files.number(0, found.line) == line)
    {
        Some(found) => found,
        None => panic!("no use {name} on line {line}: {uses:#?}"),
    }
}

/// `(file, line from 1, declared name)` of a `Line` declaration.
fn line_of(files: &Files, declared: &Declared) -> (usize, usize, String) {
    match declared {
        Declared::Line { file, line, name } => (*file, files.number(*file, *line), name.clone()),
        other => panic!("not a line: {other:?}"),
    }
}

fn place(item: &str, keys: &[&str]) -> Declared {
    Declared::Profile(ProfilePlace {
        item: item.to_owned(),
        keys: keys.iter().map(|key| (*key).to_owned()).collect(),
    })
}

/// A call goes to the `group` line the binding resolves it to: the file's own, an imported
/// file's, the profile's procedure file's (`ux.md` 4.9, the first row of the table). Catches a
/// call resolved by its name in the wrong file or to the wrong line.
#[test]
fn a_call_goes_to_the_group_line_the_binding_resolves() {
    let files = Files::new();
    let (uses, _) = files.uses(true);
    let (_, own) = find(&files, &uses, "power_up", 10);
    assert_eq!(
        line_of(&files, &own.declared),
        (0, 5, "power_up".to_owned())
    );
    assert_eq!(own.kind, NameKind::Group);
    assert!(!own.declaration);
    let (_, imported) = find(&files, &uses, "lib_group", 11);
    assert_eq!(
        line_of(&files, &imported.declared),
        (1, 1, "lib_group".to_owned())
    );
    let (_, procedure) = find(&files, &uses, "dut.reset", 13);
    assert_eq!(
        line_of(&files, &procedure.declared),
        (2, 1, "reset".to_owned())
    );
    // The `group` line itself is listed as the declaration, for 「쓰는 곳 찾기」 from it.
    let (_, declaration) = find(&files, &uses, "power_up", 5);
    assert!(declaration.declaration);
    assert_eq!(declaration.declared, own.declared);
}

/// An unresolved call is `알 수 없음`, never the similar `power_up` (`ux.md` 4.9 「풀리지 않은
/// 이름」), and its candidates are the groups the file can call in the order of their
/// declarations: its own, then the import's, then the procedures; the first is not the
/// similar name. Catches a lookup that picks the nearest name, and candidates sorted by
/// likeness or by name.
#[test]
fn an_unresolved_call_is_unknown_and_its_candidates_are_in_declaration_order() {
    let files = Files::new();
    let (uses, candidates) = files.uses(true);
    let (index, unknown) = find(&files, &uses, "powr_up", 12);
    assert_eq!(unknown.declared, Declared::Unknown);
    assert_eq!(
        candidates[index],
        ["zeta", "power_up", "lib_group", "dut.reset"]
    );
    assert_ne!(candidates[index][0], "power_up");
}

/// A role of a file level goes to the profile's role; in a group, to the group's role
/// parameter; a role neither declares is `알 수 없음`, and without a profile a file level role
/// is `NeedsProfile` (`ux.md` 4.9: `쓸 수 없음(DUT 프로필을 고르지 않음)`). The candidates of a
/// role are the profile's roles in its order, of a role in a group the group's parameters.
/// Catches a role resolved without the profile, a parameter missed, a role of another profile
/// order.
#[test]
fn a_role_goes_to_the_profile_or_to_the_groups_parameter() {
    let files = Files::new();
    let (uses, candidates) = files.uses(true);
    let (_, uses_line) = find(&files, &uses, "main", 2);
    assert_eq!(uses_line.kind, NameKind::Role);
    assert_eq!(uses_line.declared, place("role.main", &["role", "main"]));
    let (_, action) = find(&files, &uses, "ign", 17);
    assert_eq!(action.declared, place("role.ign", &["role", "ign"]));
    let (_, param) = find(&files, &uses, "psu", 7);
    assert_eq!(
        line_of(&files, &param.declared),
        (0, 6, "power_up.psu".to_owned())
    );
    let (index, missing) = find(&files, &uses, "dev", 8);
    assert_eq!(missing.declared, Declared::Unknown);
    assert_eq!(candidates[index], ["psu"]);
    let (index, typo) = find(&files, &uses, "mian", 18);
    assert_eq!(typo.declared, Declared::Unknown);
    assert_eq!(candidates[index], ["main", "ign", "probe", "uart", "bus"]);

    let (uses, candidates) = files.uses(false);
    let (index, without) = find(&files, &uses, "ign", 17);
    assert_eq!(without.declared, Declared::NeedsProfile);
    assert!(candidates[index].is_empty());
    let (_, procedure) = find(&files, &uses, "dut.reset", 13);
    assert_eq!(procedure.declared, Declared::NeedsProfile);
}

/// A `$dut.` value goes to its item in the profile: a rail's field to the rail, a role's rail
/// value to the rail the role feeds; a path the profile does not answer is `알 수 없음` and its
/// candidates are the profile's values in its order. The name's range is the path after
/// `$dut.`. Catches a role's rail read as a role item, an unknown path given a place, a range
/// that takes in `$dut.`.
#[test]
fn a_dut_value_goes_to_its_item_in_the_profile() {
    let files = Files::new();
    let (uses, candidates) = files.uses(true);
    let (_, rail) = find(&files, &uses, "rail.vbat.max", 14);
    assert_eq!(rail.kind, NameKind::DutValue);
    assert_eq!(rail.declared, place("rail.vbat", &["rail", "vbat", "max"]));
    assert_eq!(files.documents[0].text(rail.range), Some("rail.vbat.max"));
    let (_, fed) = find(&files, &uses, "role.main.rail.max", 15);
    assert_eq!(fed.declared, place("rail.vbat", &["rail", "vbat", "max"]));
    let (index, unknown) = find(&files, &uses, "rail.vbatt.max", 16);
    assert_eq!(unknown.declared, Declared::Unknown);
    assert_eq!(
        candidates[index].first().map(String::as_str),
        Some("rail.vbat.nominal")
    );
    assert!(candidates[index].iter().any(|name| name == "var.alive_id"));
    assert!(
        !candidates[index]
            .iter()
            .any(|name| name == "rail.vbatt.max")
    );
}

/// An `import` line goes to the file it reaches. Catches an import listed with no file.
#[test]
fn an_import_goes_to_its_file() {
    let files = Files::new();
    let (uses, candidates) = files.uses(true);
    let (index, import) = find(&files, &uses, "lib.hbt", 1);
    assert_eq!(import.kind, NameKind::Import);
    assert_eq!(import.declared, Declared::File { file: 1 });
    assert!(candidates[index].is_empty());
}

/// The uses are in the order of the file's bytes and name no keyword, verb, reading, unit or
/// type (`ux.md` 4.9: those have no declaration to go to). Catches a verb or a type listed as a
/// name to go to.
#[test]
fn only_names_with_a_declaration_are_listed() {
    let files = Files::new();
    let (uses, _) = files.uses(true);
    let starts: Vec<usize> = uses.iter().map(|found| found.range.start).collect();
    let mut sorted = starts.clone();
    sorted.sort_unstable();
    assert_eq!(starts, sorted);
    for word in ["supply", "off", "on", "voltage", "close", "call", "expect"] {
        assert!(
            uses.iter().all(|found| found.name != word),
            "{word} is listed: {uses:#?}"
        );
    }
}
