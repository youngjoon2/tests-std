//! The cases of each step of `load_registry` (`hbs_files.md` 29.1, the list of 29.5) in scratch
//! folders with Hangul and spaces in their path (WU-4): a listed file that is not there or does
//! not read, a type file the manifest does not list (refused by the manifest's decoder, nothing
//! read), a folder name other than the manifest's `id`, a type file that is not TOML, a
//! manifest, a type file and a command file that are not UTF-8 (each problem with its file's
//! bytes, and its excerpt from them), a manifest that is not TOML or does not decode, a
//! manifest with code, the states, pins that do not fit or name no pack, the problems of the
//! two places moved with their place, and one id in both places (one pack, or a conflict, as
//! `build` judges with the pack digests).

use std::path::Path;

use hbs_bench::{PackPin, Project, TypePin, VersionReq};
use hbs_catalog::{
    CommandId, DriverSummary, ManifestPart, PackPart, PackPlace, PackState, PartProblem, PinFit,
    PlaceProblem, Registry, RegistryParts, RegistryProblem,
};
use hbs_files::{
    MANIFEST_BYTES_MAX, PLACE_PACKS_MAX, PackPlaces, TomlError, digest, load_registry, pack_digest,
    parse_toml,
};
use hbs_schema::fixtures::{type_id, type_name};
use hbs_schema::{DiagnosticKind, Spanned, UnitTable};
use hbs_text::ByteRange;

use crate::registry_load::excerpts_of;
use crate::support::{make, remove, scratch, write};

/// A type file in the namespace `acme`. It is no finding-free type: `build` reports findings on
/// it, among them `key-missing` (the level reading has no `poll_period`) and `origin-unknown`
/// (`readback` is no origin of the product). The tests here look at its bytes, tree and digest
/// and at the packs `build` makes of the parts, never at the type it decodes.
const TYPE_FILE: &str = "type = \"acme.x@1\"\nper_channel = false\nsafe = { verb = \"off\", confirm = \"state == off\" }\n\n[verb.off]\neffect = \"de_energize\"\nconfirmed_by = \"state\"\n\n[reading.state]\nclass = \"level\"\nvalues = [\"on\", \"off\"]\norigin = \"readback\"\n\n[twin]\nstate = { state = \"off\" }\n\n[twin.verb.off]\nset = { state = \"off\" }\n\n[twin.reading.state]\nvalue = \"state\"\n";

/// A command file with one group.
const COMMAND_FILE: &str = "group go\n  about 켠다\n";

/// The manifest of the pack `id`: the listed files, then the extra tables.
fn manifest(id: &str, files: &[&str], tables: &str) -> String {
    let listed: Vec<String> = files.iter().map(|file| format!("\"{file}\"")).collect();
    format!(
        "id = \"{id}\"\nversion = \"1.2.3\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{}]\n{tables}",
        listed.join(", ")
    )
}

/// The pack `acme.x` with one type file and one group command file, all listed.
fn whole_pack(folder: &Path) {
    write(
        &folder.join("pack.toml"),
        manifest(
            "acme.x",
            &["pack.toml", "types/x.type.toml", "commands/x 명령.hbt"],
            "\n[[type]]\nfile = \"types/x.type.toml\"\n\n[[command]]\nid = \"acme.x.go@1\"\nfile = \"commands/x 명령.hbt\"\n",
        ),
    );
    write(&folder.join("types").join("x.type.toml"), TYPE_FILE);
    write(&folder.join("commands").join("x 명령.hbt"), COMMAND_FILE);
}

fn places(product: Option<&Path>, project: Option<&Path>) -> PackPlaces {
    PackPlaces {
        product: product.map(Path::to_path_buf),
        user: None,
        project: project.map(Path::to_path_buf),
    }
}

/// The one part of a load of the project place `place`.
fn only_part(
    place: &Path,
    project: Option<&Project>,
    states: &[(hbs_schema::TypeName, PackState)],
) -> PackPart {
    let parts = load_registry(&places(None, Some(place)), project, states);
    assert_eq!(parts.problems, []);
    assert_eq!(parts.packs.len(), 1, "{parts:?}");
    match parts.packs.into_iter().next() {
        Some(part) => part,
        None => panic!("no part"),
    }
}

/// The kinds of the findings of a `Manifest` problem.
fn manifest_kinds(problem: &PartProblem) -> Vec<DiagnosticKind> {
    match problem {
        PartProblem::Manifest { diagnostics, .. } => {
            diagnostics.iter().map(|found| found.kind).collect()
        }
        other => panic!("not a manifest problem: {other:?}"),
    }
}

/// A whole pack: the manifest's declarations, the pack digest of the three listed files, the
/// type file parsed with its text, the group command file's text with its id.
#[test]
fn a_whole_pack_gives_its_part() {
    let (root, place) = scratch("files-load-whole");
    let folder = place.join("acme.x");
    whole_pack(&folder);
    let part = only_part(&place, None, &[]);
    let manifest_bytes = std::fs::read(folder.join("pack.toml")).unwrap();
    assert_eq!(
        part.manifest,
        Some(ManifestPart {
            csv_map: None,
            id: type_name("acme.x"),
            version: "1.2.3".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        })
    );
    assert_eq!(
        part.digest,
        Some(pack_digest(&[
            ("pack.toml".to_owned(), digest(&manifest_bytes)),
            ("types/x.type.toml".to_owned(), digest(TYPE_FILE.as_bytes())),
            (
                "commands/x 명령.hbt".to_owned(),
                digest(COMMAND_FILE.as_bytes())
            ),
        ]))
    );
    assert_eq!(
        (part.place, part.folder.as_str()),
        (PackPlace::Project, "acme.x")
    );
    assert_eq!(
        (part.state, part.pin),
        (PackState::NotEnabled, PinFit::NotPinned)
    );
    assert_eq!(part.types.len(), 1);
    assert_eq!(part.types[0].file, "types/x.type.toml");
    assert_eq!(part.types[0].text, TYPE_FILE);
    assert_eq!(
        part.types[0].tree,
        parse_toml(TYPE_FILE.as_bytes()).unwrap()
    );
    assert_eq!(part.types[0].digest, digest(TYPE_FILE.as_bytes()));
    assert_eq!(part.groups.len(), 1);
    assert_eq!(
        part.groups[0].id,
        CommandId {
            name: type_name("acme.x.go"),
            major: Some(1)
        }
    );
    assert_eq!(part.groups[0].file, "commands/x 명령.hbt");
    assert_eq!(part.groups[0].text, COMMAND_FILE);
    assert_eq!(part.problems, []);
    remove(&root);
}

/// A listed file that is not there is `Missing`, one that is there and does not read (a
/// folder) `Unreadable`; the part has no digest and no entry for the type file that did not
/// read.
#[test]
fn a_listed_file_that_does_not_read_leaves_the_part_without_a_digest() {
    let (root, place) = scratch("files-load-missing");
    let folder = place.join("acme.x");
    whole_pack(&folder);
    std::fs::remove_file(folder.join("types").join("x.type.toml")).unwrap();
    let part = only_part(&place, None, &[]);
    assert_eq!(
        part.problems,
        [PartProblem::Missing {
            file: "types/x.type.toml".to_owned()
        }]
    );
    assert_eq!(
        (part.digest, part.types.len(), part.groups.len()),
        (None, 0, 1)
    );
    assert!(part.manifest.is_some());

    make(&folder.join("types").join("x.type.toml"));
    let part = only_part(&place, None, &[]);
    match part.problems.as_slice() {
        [PartProblem::Unreadable { file, detail }] => {
            assert_eq!(file, "types/x.type.toml");
            assert!(!detail.is_empty());
        }
        other => panic!("not one unreadable file: {other:?}"),
    }
    assert_eq!(part.digest, None);
    remove(&root);
}

/// A `[[type]]` file the manifest does not list is refused by the manifest's decoder
/// (`file-not-listed`): the part has no manifest, and nothing it lists is read (the missing
/// listed file gives no problem).
#[test]
fn a_type_file_that_is_not_listed_refuses_the_manifest_and_reads_nothing() {
    let (root, place) = scratch("files-load-unlisted");
    let folder = place.join("acme.x");
    let text = manifest(
        "acme.x",
        &["pack.toml", "gone.txt"],
        "\n[[type]]\nfile = \"types/x.type.toml\"\n",
    );
    write(&folder.join("pack.toml"), &text);
    write(&folder.join("types").join("x.type.toml"), b"\xFF not read");
    let part = only_part(&place, None, &[]);
    assert_eq!(part.manifest, None);
    assert_eq!(part.digest, None);
    assert_eq!((part.types.len(), part.groups.len()), (0, 0));
    assert_eq!(part.problems.len(), 1, "{:?}", part.problems);
    assert_eq!(
        manifest_kinds(&part.problems[0]),
        [DiagnosticKind("file-not-listed")]
    );
    let PartProblem::Manifest { text: carried, .. } = &part.problems[0] else {
        panic!("not a manifest problem: {:?}", part.problems[0]);
    };
    assert_eq!(carried, &text);
    // The excerpt is the `file` value of the `[[type]]`, line 8.
    let shown = excerpts_of(&part.problems[0]);
    assert_eq!(shown.len(), 1);
    let at = shown[0].clone().unwrap();
    assert_eq!(
        (at.line, at.text.as_str()),
        (8, "file = \"types/x.type.toml\"")
    );
    remove(&root);
}

/// A folder named other than the manifest's `id`: `name-mismatch` at the `id` value, line 1.
#[test]
fn a_folder_named_other_than_the_id_refuses_the_manifest() {
    let (root, place) = scratch("files-load-name");
    let folder = place.join("acme.y");
    whole_pack(&folder);
    let part = only_part(&place, None, &[]);
    assert_eq!(
        (part.folder.as_str(), part.manifest.clone()),
        ("acme.y", None)
    );
    assert_eq!(
        manifest_kinds(&part.problems[0]),
        [DiagnosticKind("name-mismatch")]
    );
    let at = excerpts_of(&part.problems[0])[0].clone().unwrap();
    assert_eq!(
        (at.line, at.column, at.text.as_str()),
        (1, 6, "id = \"acme.x\"")
    );
    // No state and no pin by the id: the part has no manifest.
    let project = Project {
        packs: vec![pin("acme.x", "=1.2.3")],
        types: Vec::new(),
    };
    let parts = load_registry(
        &places(None, Some(&place)),
        Some(&project),
        &[(type_name("acme.x"), PackState::Enabled)],
    );
    assert_eq!(parts.packs[0].state, PackState::NotEnabled);
    assert_eq!(parts.packs[0].pin, PinFit::NotPinned);
    assert_eq!(
        parts.unmatched_pins,
        [(type_name("acme.x"), "=1.2.3".to_owned())]
    );
    remove(&root);
}

/// A manifest or a type file that is UTF-8 and not TOML is `NotToml` with the parser's range
/// and the file's text (its excerpt the one `parse_toml` gives); one that is not UTF-8 is
/// `NotText` with its bytes, as is a command file that is not UTF-8.
#[test]
fn a_file_that_is_not_toml_or_not_text_carries_its_bytes() {
    let (root, place) = scratch("files-load-text");
    let folder = place.join("acme.x");
    whole_pack(&folder);
    let broken_type = "type = \"acme.x@1\"\n[verb\n";
    write(&folder.join("types").join("x.type.toml"), broken_type);
    let Err(TomlError::Syntax {
        range,
        detail,
        excerpt: parsed,
    }) = parse_toml(broken_type.as_bytes())
    else {
        panic!("the text is TOML");
    };
    let part = only_part(&place, None, &[]);
    let problem = PartProblem::NotToml {
        file: "types/x.type.toml".to_owned(),
        range,
        detail,
        text: broken_type.to_owned(),
    };
    assert_eq!(part.problems, std::slice::from_ref(&problem));
    assert_eq!(excerpts_of(&problem), [parsed.map(|parsed| *parsed)]);
    assert_eq!(part.types, []);
    assert!(part.digest.is_some());

    let bytes: &[u8] = b"type = \"acme.\xFF\"\n";
    write(&folder.join("types").join("x.type.toml"), bytes);
    write(
        &folder.join("commands").join("x 명령.hbt"),
        b"group go\n  \xC3\n",
    );
    let part = only_part(&place, None, &[]);
    assert_eq!(
        part.problems,
        [
            PartProblem::NotText {
                file: "types/x.type.toml".to_owned(),
                valid_up_to: 13,
                bytes: bytes.to_vec(),
            },
            PartProblem::NotText {
                file: "commands/x 명령.hbt".to_owned(),
                valid_up_to: 11,
                bytes: b"group go\n  \xC3\n".to_vec(),
            },
        ]
    );
    assert_eq!((part.types.len(), part.groups.len()), (0, 0));
    let shown: Vec<(usize, usize)> = part
        .problems
        .iter()
        .map(|problem| {
            let at = excerpts_of(problem)[0].clone().unwrap();
            (at.line, at.column)
        })
        .collect();
    assert_eq!(shown, [(1, 14), (2, 3)]);

    let manifest_bytes: &[u8] = b"id = \"acme.x\xFF\"\n";
    write(&folder.join("pack.toml"), manifest_bytes);
    let part = only_part(&place, None, &[]);
    assert_eq!(
        part.problems,
        [PartProblem::NotText {
            file: "pack.toml".to_owned(),
            valid_up_to: 12,
            bytes: manifest_bytes.to_vec(),
        }]
    );
    assert_eq!((part.manifest, part.digest), (None, None));

    write(&folder.join("pack.toml"), "id = \n");
    let part = only_part(&place, None, &[]);
    assert!(matches!(
        part.problems.as_slice(),
        [PartProblem::NotToml { file, range: Some(_), text, .. }] if file == "pack.toml" && text == "id = \n"
    ));

    write(&folder.join("pack.toml"), "id = \"acme.x\"\n");
    let part = only_part(&place, None, &[]);
    assert_eq!(part.manifest, None);
    assert!(manifest_kinds(&part.problems[0]).contains(&DiagnosticKind("key-missing")));
    remove(&root);
}

/// A manifest that declares `run` (a driver or a code command) has code; its program drivers contribute static summaries as well.
#[test]
fn a_manifest_with_code_preserves_its_program_driver_and_checks_its_descriptor() {
    let (root, place) = scratch("files-load-code");
    let folder = place.join("acme.x");
    let drivers = "\n[[driver]]\nid = \"acme.x\"\nimplements = [\"relay@1\"]\ngroups = [\"readback\"]\ntransports = [\"serial\"]\ndescriptor = \"x.driver.toml\"\n\n[[driver]]\nid = \"acme.run\"\nimplements = [\"relay@1\"]\nrun = { program = \"bin/x.exe\" }\n";
    write(
        &folder.join("pack.toml"),
        manifest(
            "acme.x",
            &["pack.toml", "x.driver.toml", "bin/x.exe"],
            drivers,
        ),
    );
    write(&folder.join("x.driver.toml"), "schema = 1\n");
    write(&folder.join("bin").join("x.exe"), b"MZ\x00");
    let part = only_part(&place, None, &[]);
    // This isolated folder supplies neither relay@1 nor a complete descriptor.
    // Its failed descriptor stays out while the native declaration is preserved.
    assert!(!part.problems.is_empty());
    assert_eq!(
        part.manifest,
        Some(ManifestPart {
            csv_map: None,
            id: type_name("acme.x"),
            version: "1.2.3".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: true,
            code_commands: Vec::new(),
            drivers: vec![DriverSummary {
                id: type_name("acme.run"),
                implements: vec![type_id("relay", 1)],
                groups: vec![],
                transports: vec![],
            }],
        })
    );
    let command = "\n[[command]]\nid = \"acme.x.read@1\"\nrun = { program = \"bin/x.exe\" }\n";
    write(
        &folder.join("pack.toml"),
        manifest("acme.x", &["pack.toml", "bin/x.exe"], command),
    );
    let part = only_part(&place, None, &[]);
    assert_eq!(part.problems, []);
    let manifest = part.manifest.unwrap();
    assert!(!manifest.has_program_driver);
    assert_eq!(manifest.code_commands.len(), 1);
    assert_eq!(manifest.code_commands[0].id.value, "acme.x.read@1");
    assert_eq!(manifest.drivers, []);
    assert_eq!(part.groups, []);
    remove(&root);
}

fn pin(id: &str, wanted: &str) -> PackPin {
    PackPin {
        id: type_name(id),
        version: Spanned {
            value: match VersionReq::parse(wanted) {
                Some(requirement) => requirement,
                None => panic!("not a requirement: {wanted}"),
            },
            range: ByteRange { start: 0, end: 0 },
        },
    }
}

/// The states name a pack of the user or the project place by its id; the default of each place
/// is never `Enabled`. A pack of the product place has the check's answer whatever the states
/// name (contract change S3-CS, fix round, review F1: here `acme.x` is in no product pack table,
/// so `ProductUnverified` even when the states say `Changed`). A pin is held against the
/// manifest's version: it fits or is unfit with the requirement as written; a pin of no pack and
/// the `[type]` pins are kept in file order.
#[test]
fn the_states_and_the_pins_are_the_given_ones() {
    let (root, folder) = scratch("files-load-pins");
    let product = folder.join("제품");
    let project = folder.join("프로젝트");
    whole_pack(&product.join("acme.x"));
    whole_pack(&project.join("acme.x"));
    let parts = load_registry(&places(Some(&product), Some(&project)), None, &[]);
    let states: Vec<PackState> = parts.packs.iter().map(|part| part.state).collect();
    assert_eq!(
        states,
        [PackState::ProductUnverified, PackState::NotEnabled]
    );
    assert_eq!((parts.type_pins, parts.unmatched_pins), (vec![], vec![]));

    let given = [
        (type_name("acme.other"), PackState::Enabled),
        (type_name("acme.x"), PackState::Changed),
    ];
    let parts = load_registry(&places(Some(&product), Some(&project)), None, &given);
    let states: Vec<PackState> = parts.packs.iter().map(|part| part.state).collect();
    assert_eq!(states, [PackState::ProductUnverified, PackState::Changed]);

    for (wanted, fit) in [
        ("=1.2.3", PinFit::Fits),
        ("^1", PinFit::Fits),
        ("^1.2", PinFit::Fits),
        (
            "^1.3",
            PinFit::Unfit {
                wanted: "^1.3".to_owned(),
            },
        ),
        (
            "^0.2.0",
            PinFit::Unfit {
                wanted: "^0.2.0".to_owned(),
            },
        ),
        (
            "=9.9.9",
            PinFit::Unfit {
                wanted: "=9.9.9".to_owned(),
            },
        ),
    ] {
        let project_file = Project {
            packs: vec![
                pin("acme.z", "^2"),
                pin("acme.x", wanted),
                pin("acme.a", "=0.1.0"),
            ],
            types: vec![
                TypePin {
                    name: type_name("supply"),
                    major: 1,
                },
                TypePin {
                    name: type_name("acme.x"),
                    major: 1,
                },
            ],
        };
        let parts = load_registry(&places(None, Some(&project)), Some(&project_file), &[]);
        assert_eq!(parts.packs[0].pin, fit, "{wanted}");
        assert_eq!(
            parts.unmatched_pins,
            [
                (type_name("acme.z"), "^2".to_owned()),
                (type_name("acme.a"), "=0.1.0".to_owned())
            ]
        );
        assert_eq!(
            parts.type_pins,
            [(type_name("supply"), 1), (type_name("acme.x"), 1)]
        );
    }
    remove(&root);
}

/// The problems of discovery become problems of their place, the place each was met in, paths
/// and folder names as text.
#[test]
fn the_problems_of_the_two_places_keep_their_place() {
    let (root, folder) = scratch("files-load-places");
    let product = folder.join("제품 자리");
    make(&product.join("빈 폴더"));
    write(
        &product.join("큰 팩").join("pack.toml"),
        vec![b'#'; usize::try_from(MANIFEST_BYTES_MAX).unwrap() + 1],
    );
    let gone = folder.join("없는 자리");
    let parts = load_registry(&places(Some(&product), Some(&gone)), None, &[]);
    assert_eq!(parts.packs, []);
    assert_eq!(parts.not_read, [PackPlace::User]);
    assert_eq!(parts.problems.len(), 3, "{:?}", parts.problems);
    assert_eq!(
        parts.problems[..2],
        [
            PlaceProblem::ManifestMissing {
                place: PackPlace::Product,
                folder: "빈 폴더".to_owned(),
            },
            PlaceProblem::TooLarge {
                place: PackPlace::Product,
                folder: "큰 팩".to_owned(),
                limit: MANIFEST_BYTES_MAX,
            },
        ]
    );
    match &parts.problems[2] {
        PlaceProblem::Unreadable {
            place,
            path,
            detail,
        } => {
            assert_eq!(*place, PackPlace::Project);
            assert_eq!(path, &gone.to_string_lossy());
            assert!(!detail.is_empty());
        }
        other => panic!("not unreadable: {other:?}"),
    }
    // A folder without a manifest is no pack in the project place.
    let parts = load_registry(&places(None, Some(&product)), None, &[]);
    assert_eq!(
        parts.problems,
        [PlaceProblem::TooLarge {
            place: PackPlace::Project,
            folder: "큰 팩".to_owned(),
            limit: MANIFEST_BYTES_MAX,
        }]
    );
    for index in 0..=PLACE_PACKS_MAX {
        make(&product.join(format!("p{index}")));
    }
    let parts = load_registry(&places(None, Some(&product)), None, &[]);
    assert_eq!(
        parts.problems,
        [PlaceProblem::TooMany {
            place: PackPlace::Project,
            limit: PLACE_PACKS_MAX
        }]
    );
    remove(&root);
}

/// One id in both places: the loader gives both parts; with the same bytes `build` makes one
/// pack of both places, with other bytes a conflict that chooses neither.
#[test]
fn one_id_in_both_places_is_one_pack_or_a_conflict() {
    let (root, folder) = scratch("files-load-both");
    let product = folder.join("제품");
    let project = folder.join("프로젝트");
    whole_pack(&product.join("acme.x"));
    whole_pack(&project.join("acme.x"));
    let both = places(Some(&product), Some(&project));
    let parts = load_registry(&both, None, &[]);
    assert_eq!(parts.packs.len(), 2);
    assert_eq!(parts.packs[0].digest, parts.packs[1].digest);
    let registry = Registry::build(parts, UnitTable::product());
    assert_eq!(registry.packs().len(), 1);
    assert_eq!(
        registry.packs()[0].places,
        [PackPlace::Product, PackPlace::Project]
    );
    assert!(registry.packs()[0].selected);

    write(
        &project.join("acme.x").join("commands").join("x 명령.hbt"),
        "group go\n",
    );
    let parts = load_registry(&both, None, &[]);
    assert_ne!(parts.packs[0].digest, parts.packs[1].digest);
    let registry = Registry::build(parts, UnitTable::product());
    assert!(registry.packs().iter().all(|pack| !pack.selected));
    assert!(
        registry
            .problems()
            .contains(&RegistryProblem::PackConflict {
                id: type_name("acme.x"),
                places: vec![PackPlace::Product, PackPlace::Project],
            })
    );
    remove(&root);
}

/// The parts of a load are the given places only: no project, no pin; the user place is the one
/// place not read.
#[test]
fn nothing_given_reads_nothing_and_says_the_user_place_was_not_read() {
    assert_eq!(
        load_registry(&places(None, None), None, &[]),
        RegistryParts {
            packs: Vec::new(),
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: vec![PackPlace::User],
            problems: Vec::new(),
        }
    );
}

#[test]
fn only_a_listed_csv_map_contributes_verified_bytes_and_aliases_to_the_registry() {
    let (root, place) = scratch("csv-pack-selection");
    let folder = place.join("sample");
    let text = include_str!("../../../../packs/std/csv-map.toml");
    write(&folder.join("csv-map.toml"), text);
    write(
        &folder.join("pack.toml"),
        manifest("sample", &["pack.toml"], ""),
    );
    let load = || load_registry(&places(None, Some(&place)), None, &[]);
    let before = load();
    assert!(before.packs[0].manifest.as_ref().unwrap().csv_map.is_none());
    write(
        &folder.join("pack.toml"),
        manifest("sample", &["pack.toml", "csv-map.toml"], ""),
    );
    let parts = load();
    let listed = parts.packs[0].digest.clone().unwrap();
    let reg = Registry::build(parts, UnitTable::product());
    let mapped = reg.csv_commands().named("wAiTtImE").unwrap();
    assert_eq!(mapped.kind, hbs_catalog::CsvKind::Wait);
    assert_eq!(mapped.params[0].1.as_str(), "duration_ms");
    let invalid = text.replace("role = \"none\"", "role = \"fixed:invented\"");
    write(&folder.join("csv-map.toml"), invalid);
    let changed = load();
    assert_ne!(changed.packs[0].digest.as_ref(), Some(&listed));
    let declared = &changed.packs[0].problems;
    assert!(declared.iter().any(|p| matches!(p,hbs_catalog::PartProblem::Findings{file,text,diagnostics} if file=="csv-map.toml" && diagnostics.iter().any(|d| d.kind.0=="csv-map" && text[d.range.start..d.range.end].contains("fixed:invented") && d.message_in(hbs_schema::language::Language::Korean).contains("잘못된 선언")))));
    let reg = Registry::build(changed, UnitTable::product());
    assert!(reg.problems().iter().any(|p|matches!(p,hbs_catalog::RegistryProblem::Pack{problem:hbs_catalog::PartProblem::Findings{file,..},..} if file=="csv-map.toml")));
    assert!(!reg.csv_commands().errors().is_empty());
    assert!(reg.csv_commands().named("Wait").is_err());
    let example = include_bytes!("../../../../fixtures/s7/csv/example-map.toml");
    let hand = hbs_catalog::decode_csv_map(&parse_toml(example).unwrap()).unwrap();
    assert_eq!(hand.len(), 2);
    assert_eq!(hand[1].kind, hbs_catalog::CsvKind::LevelEnd);
    assert_eq!(
        hand[0]
            .params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>(),
        [("volts", "voltage"), ("amps", "limit")]
    );
    remove(&root);
}
