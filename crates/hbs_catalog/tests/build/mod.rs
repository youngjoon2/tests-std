//! `Registry::build` (`hbs_catalog.md` 23.4, 23.11): the std pack and the demo project from
//! their parts give the registries the contract writes; the lines the registry content digest
//! hashes are the hand-written lines of `registry.txt` and `demo.txt`; and a case for every
//! step: parts without a manifest, code, one id in two places (same bytes, other bytes, bytes
//! not all read, code on one side), a lone part without a digest, the pack pins, the unit
//! declarations, `twin = "none"`, the type pins, one type id twice, the command files and one
//! command id twice, and the order of the problems. Stage 3: the rule of the release verb
//! (`hbs_catalog.md` 26.2) where a pack place's type is taken.

use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_DIGESTS_DEMO, TEXT_DIGESTS_REGISTRY, TEXT_STD_CAN, TEXT_STD_CONSOLE,
    TEXT_STD_DEBUGGER, TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_demo_fan_type,
    digest_demo_pack, digest_std_can, digest_std_console, digest_std_debugger, digest_std_pack,
    digest_std_raw, digest_std_relay, digest_std_supply, registry_demo, std_registry,
};
use hbs_catalog::{
    CommandId, CommandLookup, Effects, GroupFilePart, ManifestPart, PackPart, PackPlace, PackState,
    PartProblem, PinFit, PlaceProblem, Registry, RegistryParts, RegistryProblem, ReleaseCause,
    ReleaseFault, TypeFilePart,
};
use hbs_schema::fixtures::{digest as fake, name, type_id, type_name};
use hbs_schema::{Digest, Dimension, TypeId, UnitProblem, UnitTable};
use hbs_script::fixtures::{TEXT_DEMO_SPIN_UP, digest_demo_spin_up};

use crate::support::tree_of;

/// The manifest declarations of a pack without drivers.
fn manifest(id: &str, version: &str, license: &str) -> ManifestPart {
    ManifestPart {
        csv_map: None,
        id: type_name(id),
        version: version.to_owned(),
        license: license.to_owned(),
        has_program_driver: false,
        code_commands: Vec::new(),
        drivers: Vec::new(),
    }
}

/// A part with its manifest, in a place, with its state and digest, unpinned, without files.
fn part(place: PackPlace, id: &str, digest: Option<Digest>) -> PackPart {
    PackPart {
        place,
        folder: id.to_owned(),
        manifest: Some(manifest(id, "1.0.0", "MIT")),
        state: match place {
            PackPlace::Product => PackState::ProductUnverified,
            _ => PackState::NotEnabled,
        },
        digest,
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    }
}

fn type_file(file: &str, text: &'static str, digest: Digest) -> TypeFilePart {
    TypeFilePart {
        file: file.to_owned(),
        digest,
        tree: tree_of(file, text),
        text: text.to_owned(),
    }
}

fn group_file(id: &str, major: u32, text: &str) -> GroupFilePart {
    GroupFilePart {
        id: CommandId {
            name: type_name(id),
            major: Some(major),
        },
        file: "commands/main.hbt".to_owned(),
        digest: fake('e'),
        text: text.to_owned(),
    }
}

fn parts(packs: Vec<PackPart>) -> RegistryParts {
    RegistryParts {
        packs,
        vendor: Vec::new(),
        type_pins: Vec::new(),
        unmatched_pins: Vec::new(),
        not_read: Vec::new(),
        problems: Vec::new(),
    }
}

/// The std pack in the product place as the loader reads `packs/std/`: the six
/// type files in the order of its manifest, `Product` (the bytes of the product pack table of
/// `hbs_files`, contract change S3-CS).
fn std_part() -> PackPart {
    PackPart {
        place: PackPlace::Product,
        folder: "std".to_owned(),
        manifest: Some(manifest("std", "0.3.0", "LicenseRef-hbstudio")),
        state: PackState::Product,
        digest: Some(digest_std_pack()),
        pin: PinFit::NotPinned,
        types: vec![
            type_file(
                "types/supply.type.toml",
                TEXT_STD_SUPPLY,
                digest_std_supply(),
            ),
            type_file("types/relay.type.toml", TEXT_STD_RELAY, digest_std_relay()),
            type_file(
                "types/debugger.type.toml",
                TEXT_STD_DEBUGGER,
                digest_std_debugger(),
            ),
            type_file(
                "types/console.type.toml",
                TEXT_STD_CONSOLE,
                digest_std_console(),
            ),
            type_file("types/can.type.toml", TEXT_STD_CAN, digest_std_can()),
            type_file("types/raw.type.toml", TEXT_STD_RAW, digest_std_raw()),
        ],
        groups: Vec::new(),
        problems: Vec::new(),
    }
}

/// 23.11: the std pack's parts without a project file give `std_registry()`.
#[test]
fn the_std_pack_s_parts_give_the_std_registry() {
    let built = Registry::build(
        RegistryParts {
            not_read: vec![PackPlace::User],
            ..parts(vec![std_part()])
        },
        UnitTable::product(),
    );
    assert_eq!(built, std_registry());
}

/// The demo project's parts: the std pack and the pack `demo` in the project place, pinned, with
/// its type and its group command, and the pin `demo.fan = 1`.
fn demo_parts() -> RegistryParts {
    RegistryParts {
        packs: vec![
            std_part(),
            PackPart {
                place: PackPlace::Project,
                folder: "demo".to_owned(),
                manifest: Some(manifest("demo", "0.1.0", "MIT")),
                state: PackState::NotEnabled,
                digest: Some(digest_demo_pack()),
                pin: PinFit::Fits,
                types: vec![type_file(
                    "types/fan.type.toml",
                    TEXT_DEMO_FAN_TYPE,
                    digest_demo_fan_type(),
                )],
                groups: vec![GroupFilePart {
                    file: "commands/fan.hbt".to_owned(),
                    digest: digest_demo_spin_up(),
                    ..group_file("demo.spin_up", 1, TEXT_DEMO_SPIN_UP)
                }],
                problems: Vec::new(),
            },
        ],
        vendor: Vec::new(),
        type_pins: vec![(type_name("demo.fan"), 1)],
        unmatched_pins: Vec::new(),
        not_read: vec![PackPlace::User],
        problems: Vec::new(),
    }
}

/// `demo-pack.md` 9: the std and demo parts give `registry_demo()`, the group command with its
/// derived effects included.
#[test]
fn the_demo_project_s_parts_give_the_demo_registry() {
    assert_eq!(
        Registry::build(demo_parts(), UnitTable::product()),
        registry_demo()
    );
}

/// The lines of the registry content digest (`hbs_files.md` 29.2): `pack <id> <version>
/// <digest>` of every selected pack and `pin <name> <major>` of every type pin, sorted.
fn content_lines(registry: &Registry) -> Vec<String> {
    let mut lines: Vec<String> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| {
            format!(
                "pack {} {} {}",
                pack.id.as_str(),
                pack.version,
                pack.digest.as_str()
            )
        })
        .chain(
            registry
                .pins()
                .iter()
                .map(|(name, major)| format!("pin {} {major}", name.as_str())),
        )
        .collect();
    lines.sort();
    lines
}

/// The hashed lines of the block `label` of a digest file, and its digest.
fn block(text: &str, label: &str) -> (String, Vec<String>) {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some((digest, name)) = line.split_once("  ")
            && name == label
        {
            let hashed = lines
                .clone()
                .take_while(|line| line.starts_with("  "))
                .map(|line| line[2..].to_owned())
                .collect();
            return (digest.to_owned(), hashed);
        }
    }
    panic!("no block `{label}`")
}

/// Acceptance 3: what `build` selects is what the hand-computed content digests hash. The
/// lines of the built std and demo registries are the hashed lines of `registry std` in
/// `registry.txt` and of `registry demo` in `demo.txt` (the digests of those texts are the
/// test of `hbs_files`, `tests/registry_digests` and `tests/demo_files`).
#[test]
fn the_built_registries_select_what_the_hand_computed_content_digests_hash() {
    let std_built = Registry::build(
        RegistryParts {
            not_read: vec![PackPlace::User],
            ..parts(vec![std_part()])
        },
        UnitTable::product(),
    );
    let (digest, hashed) = block(TEXT_DIGESTS_REGISTRY, "registry std");
    assert_eq!(content_lines(&std_built), hashed);
    assert_eq!(
        digest,
        hbs_catalog::fixtures::digest_std_registry().as_str()
    );
    let demo_built = Registry::build(demo_parts(), UnitTable::product());
    let (digest, hashed) = block(TEXT_DIGESTS_DEMO, "registry demo");
    assert_eq!(content_lines(&demo_built), hashed);
    assert_eq!(
        digest,
        hbs_catalog::fixtures::digest_demo_registry().as_str()
    );
}

/// A small type of a pack, without a safe state and with an empty twin. Its one verb is
/// `stimulate`: an `energize` verb in no state pair would need a release verb (`hbs_catalog.md`
/// 26.2), which is not what these cases are about.
const FAN: &str = "type = \"acme.fan@1\"
per_channel = false
safe = \"none\"

[verb.spin]
effect = \"stimulate\"

[twin]
";

/// The same type id, another file.
const FAN_AGAIN: &str = "type = \"acme.fan@1\"
per_channel = false
safe = \"none\"

[verb.halt]
effect = \"de_energize\"

[twin]
";

/// A type without a twin.
const PORT: &str = "type = \"acme.port@1\"
per_channel = false
safe = \"none\"
twin = \"none\"

[verb.send]
effect = \"unguarded\"
";

/// A unit declaration of the form, which `with_units` refuses (its factor is zero), and a level
/// in that unit.
const METER_ZERO: &str = "type = \"acme.meter@1\"
per_channel = false
safe = \"none\"

[unit.krpm]
dimension = \"acme.speed\"
factor = \"0\"

[reading.speed]
class = \"level\"
unit = \"krpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// A unit declaration without its factor: a finding of the decoder, not given to `with_units`.
const METER_NO_FACTOR: &str = "type = \"acme.meter@1\"
per_channel = false
safe = \"none\"

[unit.krpm]
dimension = \"acme.speed\"

[reading.speed]
class = \"level\"
unit = \"krpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// A problem about the content of a file carries that file's bytes into the registry (contract
/// change S2-C4, `hbs_files.md` 16.1): the loader's problems of a part as they are given, and
/// the findings `build` makes of a type file and of a command file with the text of that file,
/// so that every range of a finding lies in bytes the problem holds.
#[test]
fn a_problem_about_a_file_carries_the_bytes_of_that_file() {
    let manifest_text = "id = \"loose\"\nversion = 1\n";
    let not_toml = "[verb\n";
    let not_text = b"type = \"acme.x@1\"\n\xFF\n".to_vec();
    let loose = PackPart {
        manifest: None,
        problems: vec![
            PartProblem::Manifest {
                diagnostics: Vec::new(),
                text: manifest_text.to_owned(),
            },
            PartProblem::NotToml {
                file: "types/x.type.toml".to_owned(),
                range: Some(hbs_text::ByteRange { start: 5, end: 6 }),
                detail: "expected `]`".to_owned(),
                text: not_toml.to_owned(),
            },
            PartProblem::NotText {
                file: "commands/x.hbt".to_owned(),
                valid_up_to: 18,
                bytes: not_text.clone(),
            },
        ],
        ..part(PackPlace::Project, "loose", None)
    };
    let group_text = "group bad\n  ???\n";
    let mut acme = with_types(
        part(PackPlace::Project, "acme", Some(fake('a'))),
        &[("types/meter.type.toml", METER_NO_FACTOR)],
    );
    acme.groups = vec![group_file("acme.bad", 1, group_text)];
    let built = Registry::build(parts(vec![loose.clone(), acme]), UnitTable::product());
    let [manifest, toml, text, type_findings, group_findings] = built.problems() else {
        panic!("{:?}", built.problems());
    };
    let given: Vec<&PartProblem> = [manifest, toml, text]
        .into_iter()
        .map(|problem| match problem {
            RegistryProblem::Pack { problem, .. } => problem,
            other => panic!("{other:?}"),
        })
        .collect();
    let expected: Vec<&PartProblem> = loose.problems.iter().collect();
    assert_eq!(given, expected);
    for (problem, file, written) in [
        (type_findings, "types/meter.type.toml", METER_NO_FACTOR),
        (group_findings, "commands/main.hbt", group_text),
    ] {
        let RegistryProblem::Pack {
            problem:
                PartProblem::Findings {
                    file: named,
                    diagnostics,
                    text,
                },
            ..
        } = problem
        else {
            panic!("{problem:?}");
        };
        assert_eq!((named.as_str(), text.as_str()), (file, written));
        assert!(!diagnostics.is_empty(), "{file}");
        for diagnostic in diagnostics {
            assert!(diagnostic.range.end <= text.len(), "{file}: {diagnostic:?}");
            assert!(
                text.is_char_boundary(diagnostic.range.start),
                "{file}: {diagnostic:?}"
            );
        }
    }
}

fn with_types(mut part: PackPart, files: &[(&str, &'static str)]) -> PackPart {
    part.types = files
        .iter()
        .map(|(file, text)| type_file(file, text, fake('f')))
        .collect();
    part
}

fn type_ids(registry: &Registry) -> Vec<TypeId> {
    registry
        .types()
        .iter()
        .map(|kind| kind.id.clone())
        .collect()
}

/// Step 1: a part without a manifest has no id and no entry; its problems are the registry's,
/// before the problems of the ids. Step 9 and the place problems come first of all.
#[test]
fn a_part_without_a_manifest_gives_its_problems_only() {
    let nameless = PackPart {
        manifest: None,
        problems: vec![PartProblem::Manifest {
            diagnostics: Vec::new(),
            text: "id = 1
"
            .to_owned(),
        }],
        ..part(PackPlace::Project, "broken", Some(fake('a')))
    };
    let built = Registry::build(
        RegistryParts {
            not_read: vec![PackPlace::User],
            problems: vec![PlaceProblem::ManifestMissing {
                place: PackPlace::Product,
                folder: "loose".to_owned(),
            }],
            ..parts(vec![
                nameless,
                with_types(
                    part(PackPlace::Project, "acme", Some(fake('b'))),
                    &[("types/fan.type.toml", FAN)],
                ),
            ])
        },
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [
            RegistryProblem::PlaceNotRead {
                place: PackPlace::User
            },
            RegistryProblem::Place(PlaceProblem::ManifestMissing {
                place: PackPlace::Product,
                folder: "loose".to_owned(),
            }),
            RegistryProblem::Pack {
                place: PackPlace::Project,
                folder: "broken".to_owned(),
                problem: PartProblem::Manifest {
                    diagnostics: Vec::new(),
                    text: "id = 1
"
                    .to_owned(),
                },
            },
        ]
    );
    let ids: Vec<&str> = built.packs().iter().map(|pack| pack.id.as_str()).collect();
    assert_eq!(ids, ["acme"]);
    assert_eq!(type_ids(&built), [type_id("acme.fan", 1)]);
}

/// Static metadata from an executable driver remains visible before run admission.
#[test]
fn an_executable_driver_pack_keeps_its_static_types_and_explicit_state() {
    let mut coded = with_types(
        part(PackPlace::Project, "acme", Some(fake('a'))),
        &[("types/fan.type.toml", FAN)],
    );
    if let Some(manifest) = &mut coded.manifest {
        manifest.has_program_driver = true;
    }
    let state = coded.state;
    let built = Registry::build(parts(vec![coded]), UnitTable::product());
    assert_eq!(built.packs().len(), 1);
    assert_eq!(built.packs()[0].state, state);
    assert!(built.packs()[0].selected);
    assert_eq!(type_ids(&built), [type_id("acme.fan", 1)]);
    assert!(built.problems().is_empty());
}

/// Step 2: one id in two places with equal digests is one pack, in both places, with the
/// state of the earlier place; it is selected and contributes once.
#[test]
fn one_id_with_one_digest_in_two_places_is_one_pack() {
    let files = [("types/fan.type.toml", FAN)];
    let built = Registry::build(
        parts(vec![
            with_types(part(PackPlace::Project, "acme", Some(fake('a'))), &files),
            with_types(part(PackPlace::Product, "acme", Some(fake('a'))), &files),
        ]),
        UnitTable::product(),
    );
    assert_eq!(built.problems(), []);
    let [pack] = built.packs() else {
        panic!("{:?}", built.packs());
    };
    assert_eq!(pack.places, [PackPlace::Product, PackPlace::Project]);
    assert_eq!(pack.state, PackState::ProductUnverified);
    assert!(pack.selected);
    assert_eq!(pack.types, [type_id("acme.fan", 1)]);
    assert_eq!(type_ids(&built), [type_id("acme.fan", 1)]);
}

/// Step 2: other digests, or a digest that is not there, or code on one side, are a conflict:
/// neither side is selected, the sides that have an entry stand in `packs()` unselected, and
/// nothing of the id is in the registry.
#[test]
fn one_id_with_other_bytes_in_two_places_is_a_conflict_and_neither_is_chosen() {
    let files = [("types/fan.type.toml", FAN)];
    let product = |digest| with_types(part(PackPlace::Product, "acme", digest), &files);
    let project = |digest| with_types(part(PackPlace::Project, "acme", digest), &files);
    let conflict = RegistryProblem::PackConflict {
        id: type_name("acme"),
        places: vec![PackPlace::Product, PackPlace::Project],
    };
    // Other digests: both entries, unselected.
    let built = Registry::build(
        parts(vec![product(Some(fake('a'))), project(Some(fake('b')))]),
        UnitTable::product(),
    );
    assert_eq!(built.problems(), std::slice::from_ref(&conflict));
    let places: Vec<(&[PackPlace], bool)> = built
        .packs()
        .iter()
        .map(|pack| (pack.places.as_slice(), pack.selected))
        .collect();
    assert_eq!(
        places,
        [
            (&[PackPlace::Product][..], false),
            (&[PackPlace::Project][..], false)
        ]
    );
    assert!(built.types().is_empty());
    // A side whose files were not all read: no digest, no entry; still a conflict.
    let mut unread = project(None);
    unread.problems = vec![PartProblem::Missing {
        file: "types/fan.type.toml".to_owned(),
    }];
    let built = Registry::build(
        parts(vec![product(Some(fake('a'))), unread]),
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [
            conflict.clone(),
            RegistryProblem::Pack {
                place: PackPlace::Project,
                folder: "acme".to_owned(),
                problem: PartProblem::Missing {
                    file: "types/fan.type.toml".to_owned()
                },
            }
        ]
    );
    assert_eq!(built.packs().len(), 1);
    assert!(!built.packs()[0].selected);
    assert!(built.types().is_empty());
    // Executable code does not mask a content conflict or select either provider.
    let mut coded = project(Some(fake('b')));
    coded.manifest.as_mut().unwrap().has_program_driver = true;
    let built = Registry::build(
        parts(vec![product(Some(fake('a'))), coded]),
        UnitTable::product(),
    );
    assert_eq!(built.problems(), [conflict]);
    assert_eq!(built.packs().len(), 2);
    assert!(built.packs().iter().all(|p| !p.selected));
    assert!(built.types().is_empty());
}

/// Step 3: a lone part whose files were not all read has no entry and no problem of its own:
/// its `Missing` says why.
#[test]
fn a_lone_part_without_a_digest_has_no_entry() {
    let mut unread = with_types(
        part(PackPlace::Project, "acme", None),
        &[("types/fan.type.toml", FAN)],
    );
    unread.problems = vec![PartProblem::Unreadable {
        file: "types/fan.type.toml".to_owned(),
        detail: "x".to_owned(),
    }];
    let built = Registry::build(parts(vec![unread]), UnitTable::product());
    assert!(built.packs().is_empty());
    assert!(built.types().is_empty());
    assert_eq!(
        built.problems(),
        [RegistryProblem::Pack {
            place: PackPlace::Project,
            folder: "acme".to_owned(),
            problem: PartProblem::Unreadable {
                file: "types/fan.type.toml".to_owned(),
                detail: "x".to_owned()
            },
        }]
    );
}

/// Step 4: a pin the version fits selects; one it does not fit leaves the pack in `packs()`
/// unselected, and nothing of it is decoded; a pin of an id no part has is a problem at that
/// id's place among the ids.
#[test]
fn the_pack_pins_select_or_leave_a_pack_and_a_pin_of_no_pack_is_a_problem() {
    let files = [("types/fan.type.toml", FAN)];
    let fits = PackPart {
        pin: PinFit::Fits,
        ..with_types(part(PackPlace::Project, "acme", Some(fake('a'))), &files)
    };
    let unfit = PackPart {
        pin: PinFit::Unfit {
            wanted: "=2.0.0".to_owned(),
        },
        ..with_types(
            part(PackPlace::Project, "zeta", Some(fake('b'))),
            &[("types/port.type.toml", PORT)],
        )
    };
    let built = Registry::build(
        RegistryParts {
            unmatched_pins: vec![(type_name("beta"), "^1".to_owned())],
            ..parts(vec![fits, unfit])
        },
        UnitTable::product(),
    );
    let selected: Vec<(&str, bool)> = built
        .packs()
        .iter()
        .map(|pack| (pack.id.as_str(), pack.selected))
        .collect();
    assert_eq!(selected, [("acme", true), ("zeta", false)]);
    assert_eq!(type_ids(&built), [type_id("acme.fan", 1)]);
    // `beta` sorts between `acme` and `zeta`; the unselected `zeta` is not decoded (its
    // `twin = "none"` outside the product place would be a problem).
    assert_eq!(
        built.problems(),
        [
            RegistryProblem::PackPinUnsatisfied {
                id: type_name("beta"),
                wanted: "^1".to_owned()
            },
            RegistryProblem::PackPinUnsatisfied {
                id: type_name("zeta"),
                wanted: "=2.0.0".to_owned()
            },
        ]
    );
}

/// Step 2 in the user place (contract change S3-CS, S3-C plan OD-12 (a)): the pin chooses the
/// version. The one user version it fits is selected with its types and the other is an
/// unselected entry with nothing decoded; a project part with the bytes of the chosen version is
/// one pack in both places; a pin two user versions fit is one `PackPinAmbiguous` with the
/// versions in the parts' order and no part of the id selected. Slips: the first or the highest
/// version chosen, the other version said to conflict, a problem per version.
#[test]
fn in_the_user_place_the_pin_chooses_the_version() {
    let files = [("types/fan.type.toml", FAN)];
    let user = |version: &str, pin: PinFit, digest: char| PackPart {
        folder: format!("acme\\{version}"),
        manifest: Some(manifest("acme", version, "MIT")),
        pin,
        ..with_types(part(PackPlace::User, "acme", Some(fake(digest))), &files)
    };
    let unfit = || PinFit::Unfit {
        wanted: "=1.0.0".to_owned(),
    };
    let summary = |built: &Registry| -> Vec<(String, Vec<PackPlace>, bool)> {
        built
            .packs()
            .iter()
            .map(|pack| (pack.version.clone(), pack.places.clone(), pack.selected))
            .collect()
    };
    let built = Registry::build(
        parts(vec![
            user("1.0.0", PinFit::Fits, 'a'),
            user("2.0.0", unfit(), 'b'),
        ]),
        UnitTable::product(),
    );
    assert_eq!(built.problems(), []);
    assert_eq!(
        summary(&built),
        [
            ("1.0.0".to_owned(), vec![PackPlace::User], true),
            ("2.0.0".to_owned(), vec![PackPlace::User], false),
        ]
    );
    assert_eq!(type_ids(&built), [type_id("acme.fan", 1)]);

    let project = PackPart {
        manifest: Some(manifest("acme", "1.0.0", "MIT")),
        pin: PinFit::Fits,
        ..with_types(part(PackPlace::Project, "acme", Some(fake('a'))), &files)
    };
    let built = Registry::build(
        parts(vec![
            user("1.0.0", PinFit::Fits, 'a'),
            user("2.0.0", unfit(), 'b'),
            project,
        ]),
        UnitTable::product(),
    );
    assert_eq!(built.problems(), []);
    assert_eq!(
        summary(&built),
        [
            (
                "1.0.0".to_owned(),
                vec![PackPlace::User, PackPlace::Project],
                true
            ),
            ("2.0.0".to_owned(), vec![PackPlace::User], false),
        ]
    );

    let built = Registry::build(
        parts(vec![
            user("1.0.0", PinFit::Fits, 'a'),
            user("2.0.0", PinFit::Fits, 'b'),
        ]),
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [RegistryProblem::PackPinAmbiguous {
            id: type_name("acme"),
            versions: vec!["1.0.0".to_owned(), "2.0.0".to_owned()],
        }]
    );
    assert!(built.packs().iter().all(|pack| !pack.selected));
    assert_eq!(type_ids(&built), []);
}

/// Step 2 with a pin whose fit is not known (contract change S3-CS, fix round, review C4): the
/// loader says that the user place holds a version of the pinned id whose manifest did not
/// read (`PlaceProblem::PinFitUnknown`). The pin then selects no part of the id, the user
/// version it fits and a project part with the same bytes alike; the place problem is shown
/// once among the place's, the id has no other pin problem, the entries stay, unselected, and no
/// type is decoded. A pin of an id with only such a folder is that one problem, not also
/// `PackPinUnsatisfied`. Slips: the version that could be read chosen silently (the folder that
/// could not be read left out of the candidates), the id's other place chosen, the unknown pin
/// said unsatisfied or ambiguous.
#[test]
fn a_pin_whose_fit_is_not_known_selects_no_part_of_its_id() {
    let files = [("types/fan.type.toml", FAN)];
    let fits = PackPart {
        folder: "acme\\1.0.0".to_owned(),
        manifest: Some(manifest("acme", "1.0.0", "MIT")),
        pin: PinFit::Fits,
        ..with_types(part(PackPlace::User, "acme", Some(fake('a'))), &files)
    };
    let broken = PackPart {
        folder: "acme\\2.0.0".to_owned(),
        manifest: None,
        problems: vec![PartProblem::Missing {
            file: "pack.toml".to_owned(),
        }],
        ..part(PackPlace::User, "acme", None)
    };
    let project = PackPart {
        pin: PinFit::Fits,
        ..with_types(part(PackPlace::Project, "acme", Some(fake('a'))), &files)
    };
    let unknown = |id: &str, folder: &str| PlaceProblem::PinFitUnknown {
        place: PackPlace::User,
        id: type_name(id),
        folders: vec![folder.to_owned()],
    };
    let built = Registry::build(
        RegistryParts {
            problems: vec![unknown("acme", "acme\\2.0.0")],
            ..parts(vec![fits, broken, project])
        },
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [
            RegistryProblem::Place(unknown("acme", "acme\\2.0.0")),
            RegistryProblem::Pack {
                place: PackPlace::User,
                folder: "acme\\2.0.0".to_owned(),
                problem: PartProblem::Missing {
                    file: "pack.toml".to_owned(),
                },
            },
        ]
    );
    let entries: Vec<(Vec<PackPlace>, bool)> = built
        .packs()
        .iter()
        .map(|pack| (pack.places.clone(), pack.selected))
        .collect();
    assert_eq!(
        entries,
        [
            (vec![PackPlace::User], false),
            (vec![PackPlace::Project], false)
        ]
    );
    assert_eq!(type_ids(&built), []);

    let built = Registry::build(
        RegistryParts {
            unmatched_pins: vec![(type_name("zeta"), "=1.0.0".to_owned())],
            problems: vec![unknown("zeta", "zeta")],
            ..parts(Vec::new())
        },
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [RegistryProblem::Place(unknown("zeta", "zeta"))]
    );
    assert_eq!(built.packs(), []);

    // Two user versions the pin fits, and one whose fit is not known: not ambiguous either.
    let user = |version: &str, digest: char| PackPart {
        folder: format!("acme\\{version}"),
        manifest: Some(manifest("acme", version, "MIT")),
        pin: PinFit::Fits,
        ..part(PackPlace::User, "acme", Some(fake(digest)))
    };
    let built = Registry::build(
        RegistryParts {
            problems: vec![unknown("acme", "acme\\3.0.0")],
            ..parts(vec![user("1.0.0", 'a'), user("2.0.0", 'b')])
        },
        UnitTable::product(),
    );
    assert_eq!(
        built.problems(),
        [RegistryProblem::Place(unknown("acme", "acme\\3.0.0"))]
    );
    assert!(built.packs().iter().all(|pack| !pack.selected));
}

/// Step 5: a declaration of the form that `with_units` refuses is one `Unit` problem, and the
/// type that writes its symbol does not decode (`unit-unknown`); a declaration not of the form
/// is a finding of the decoder only, and is not given to `with_units`.
#[test]
fn the_unit_declarations_of_the_selected_packs_make_the_table() {
    let built = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "acme", Some(fake('a'))),
            &[("types/meter.type.toml", METER_ZERO)],
        )]),
        UnitTable::product(),
    );
    assert_eq!(built.units(), &UnitTable::product());
    let [unit, findings] = built.problems() else {
        panic!("{:?}", built.problems());
    };
    assert_eq!(
        unit,
        &RegistryProblem::Unit(UnitProblem::FactorNotPositive {
            pack: type_name("acme"),
            symbol: "krpm".to_owned()
        })
    );
    let RegistryProblem::Pack {
        problem:
            PartProblem::Findings {
                file,
                diagnostics,
                text,
            },
        ..
    } = findings
    else {
        panic!("{findings:?}");
    };
    assert_eq!(file, "types/meter.type.toml");
    assert_eq!(text, METER_ZERO);
    let kinds: Vec<&str> = diagnostics.iter().map(|d| d.kind.0).collect();
    assert_eq!(kinds, ["unit-unknown"]);
    assert!(built.types().is_empty());

    let built = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "acme", Some(fake('a'))),
            &[("types/meter.type.toml", METER_NO_FACTOR)],
        )]),
        UnitTable::product(),
    );
    let [findings] = built.problems() else {
        panic!("{:?}", built.problems());
    };
    let RegistryProblem::Pack {
        problem: PartProblem::Findings { diagnostics, .. },
        ..
    } = findings
    else {
        panic!("{findings:?}");
    };
    let kinds: Vec<&str> = diagnostics.iter().map(|d| d.kind.0).collect();
    assert_eq!(kinds, ["key-missing", "unit-unknown"]);
}

/// Step 6: a type without a twin from a pack outside the product place is not in the
/// registry; from the product place it is.
#[test]
fn twin_none_is_for_a_pack_of_the_product_place_only() {
    let files = [("types/port.type.toml", PORT)];
    let outside = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "acme", Some(fake('a'))),
            &files,
        )]),
        UnitTable::product(),
    );
    assert!(outside.types().is_empty());
    assert_eq!(
        outside.problems(),
        [RegistryProblem::TwinNoneOutsideProduct {
            id: type_id("acme.port", 1),
            pack: type_name("acme"),
            file: "types/port.type.toml".to_owned(),
        }]
    );
    assert!(outside.packs()[0].types.is_empty());
    let inside = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Product, "acme", Some(fake('a'))),
            &files,
        )]),
        UnitTable::product(),
    );
    assert_eq!(inside.problems(), []);
    assert_eq!(type_ids(&inside), [type_id("acme.port", 1)]);
}

/// Step 6: one type id from two packs is in the registry from neither; step 8: a type pin
/// whose type is not there is a problem, and stays a pin.
#[test]
fn one_type_id_twice_is_neither_and_a_pin_of_no_type_is_a_problem() {
    let built = Registry::build(
        RegistryParts {
            vendor: Vec::new(),
            type_pins: vec![(type_name("acme.fan"), 1), (type_name("acme.fan"), 2)],
            ..parts(vec![
                with_types(
                    part(PackPlace::Project, "acme", Some(fake('a'))),
                    &[("types/fan.type.toml", FAN)],
                ),
                // Of the name space `acme` too (GEN-R-15: a type id is of its pack's).
                with_types(
                    part(PackPlace::Project, "acme.two", Some(fake('b'))),
                    &[("types/fan.type.toml", FAN_AGAIN)],
                ),
            ])
        },
        UnitTable::product(),
    );
    assert!(built.types().is_empty());
    assert_eq!(
        built.problems(),
        [
            RegistryProblem::DuplicateType {
                id: type_id("acme.fan", 1),
                packs: vec![type_name("acme"), type_name("acme.two")],
            },
            RegistryProblem::TypePinUnsatisfied {
                name: type_name("acme.fan"),
                major: 1
            },
            RegistryProblem::TypePinUnsatisfied {
                name: type_name("acme.fan"),
                major: 2
            },
        ]
    );
    assert_eq!(
        built.pins(),
        [(type_name("acme.fan"), 1), (type_name("acme.fan"), 2)]
    );
    assert!(built.packs().iter().all(|pack| pack.types.is_empty()));
}

/// The group file of the pack `acme` in the tests of step 7 (line numbers on the left).
///
/// ```text
///  1 group power_up
///  2   about Turns the supply on.
///  3   param psu supply
///  4   psu.set voltage=12V limit=1A
///  5   psu.on
///  6 group cycle
///  7   param psu supply
///  8   call acme.power_up psu=$psu
///  9   psu.off
/// 10 group loop_a
/// 11   call acme.loop_b
/// 12 group loop_b
/// 13   call acme.loop_a
/// 14 group stray
/// 15   param psu supply
/// 16   main.on
/// 17   psu.fly
/// 18   psu.acme.fly
/// 19   call acme.nothing
/// 20   call supply.off
/// 21 group twice
/// 22 group twice
/// ```
const GROUPS: &str = "group power_up
  about Turns the supply on.
  param psu supply
  psu.set voltage=12V limit=1A
  psu.on
group cycle
  param psu supply
  call acme.power_up psu=$psu
  psu.off
group loop_a
  call acme.loop_b
group loop_b
  call acme.loop_a
group stray
  param psu supply
  main.on
  psu.fly
  psu.acme.fly
  call acme.nothing
  call supply.off
group twice
group twice
";

fn id(name: &str) -> CommandId {
    CommandId {
        name: type_name(name),
        major: Some(1),
    }
}

/// The std pack with its supply, and the pack `acme` with the groups of [`GROUPS`] it names.
fn group_registry(names: &[&str]) -> Registry {
    let mut product = std_part();
    product.types.truncate(1);
    product.digest = Some(fake('c'));
    let mut acme = part(PackPlace::Project, "acme", Some(fake('a')));
    acme.groups = names
        .iter()
        .map(|name| group_file(&format!("acme.{name}"), 1, GROUPS))
        .collect();
    Registry::build(parts(vec![product, acme]), UnitTable::product())
}

fn effects(registry: &Registry, name: &str) -> Effects {
    match registry.command(&type_name(name)) {
        CommandLookup::Found(command) => command.effects.clone(),
        other => panic!("{name}: {other:?}"),
    }
}

/// 23.6 in `build`: the effects of a group are those of its lines in line order, a nested
/// `call` gives the called group's, and a line that does not resolve (a role that is no role
/// parameter, a verb the type does not have, a vendor action, a group not in the registry) is
/// one of the lines of `NotDerivable`; a call of a member command gives its effects. Two
/// groups that call each other are recursion and neither is derivable.
#[test]
fn the_effects_of_the_groups_of_a_pack_are_derived_from_their_lines() {
    use hbs_schema::EffectClass::{DeEnergize, Energize, Setpoint};
    let registry = group_registry(&["power_up", "cycle", "loop_a", "loop_b", "stray"]);
    assert_eq!(
        effects(&registry, "acme.power_up"),
        Effects::Derived(vec![Setpoint, Energize])
    );
    assert_eq!(
        effects(&registry, "acme.cycle"),
        Effects::Derived(vec![Setpoint, Energize, DeEnergize])
    );
    assert_eq!(
        effects(&registry, "acme.loop_a"),
        Effects::NotDerivable { lines: vec![11] }
    );
    assert_eq!(
        effects(&registry, "acme.loop_b"),
        Effects::NotDerivable { lines: vec![13] }
    );
    assert_eq!(
        effects(&registry, "acme.stray"),
        Effects::NotDerivable {
            lines: vec![16, 17, 18, 19]
        }
    );
    assert_eq!(
        registry.problems(),
        [RegistryProblem::GroupRecursion {
            ids: vec![id("acme.loop_a"), id("acme.loop_b"), id("acme.loop_a")]
        }]
    );
    let CommandLookup::Found(power_up) = registry.command(&type_name("acme.power_up")) else {
        panic!("no power_up");
    };
    assert_eq!(power_up.help.as_deref(), Some("Turns the supply on."));
    assert_eq!(power_up.title, None);
}

/// Step 7: a file whose `group` line of the id's last segment is not there, or is there twice,
/// makes no command (`GroupNotDefinedOnce` with the lines); a file with an error makes no
/// command and one problem with its findings; a file with a warning only makes its command
/// and the problem with the warning; one command id from two packs is neither.
#[test]
fn the_command_files_make_a_command_only_from_one_group_line_and_no_error() {
    let registry = group_registry(&["twice", "absent"]);
    assert!(registry.command(&type_name("acme.twice")) == CommandLookup::Missing);
    assert_eq!(
        registry.problems(),
        [
            RegistryProblem::GroupNotDefinedOnce {
                id: id("acme.twice"),
                pack: type_name("acme"),
                file: "commands/main.hbt".to_owned(),
                lines: vec![21, 22],
            },
            RegistryProblem::GroupNotDefinedOnce {
                id: id("acme.absent"),
                pack: type_name("acme"),
                file: "commands/main.hbt".to_owned(),
                lines: Vec::new(),
            },
        ]
    );

    let mut product = std_part();
    product.types.truncate(1);
    let mut acme = part(PackPlace::Project, "acme", Some(fake('a')));
    acme.groups = vec![
        group_file("acme.bad", 1, "group bad\n  ???\n"),
        group_file(
            "acme.warned",
            1,
            "group warned\n  param psu supply\n  psu.on\n  within 1 s\n    expect psu.output == on\n",
        ),
    ];
    let mut other = part(PackPlace::Project, "acme2", Some(fake('b')));
    other.groups = vec![group_file("acme.warned", 1, "group warned\n")];
    let registry = Registry::build(parts(vec![product, acme, other]), UnitTable::product());
    let problems: Vec<String> = registry
        .problems()
        .iter()
        .map(|problem| match problem {
            RegistryProblem::Pack {
                problem: PartProblem::Findings { diagnostics, .. },
                folder,
                ..
            } => format!(
                "{folder}: {}",
                diagnostics
                    .iter()
                    .map(|d| d.kind.0)
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            RegistryProblem::DuplicateCommand { id, packs } => format!(
                "duplicate {} {}",
                id.as_text(),
                packs
                    .iter()
                    .map(|p| p.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(
        problems,
        [
            "acme: unknown-keyword",
            "acme: window-not-attached",
            "duplicate acme.warned@1 acme acme2"
        ]
    );
    assert_eq!(
        registry.command(&type_name("acme.bad")),
        CommandLookup::Missing
    );
    assert_eq!(
        registry.command(&type_name("acme.warned")),
        CommandLookup::Missing
    );
}

/// A chain of calls nests one deeper per call: from a group whose calls nest deeper than
/// `MAX_CALL_DEPTH` it is `CallTooDeep` and not derivable; the groups below it are derived.
/// A group two others call (a diamond) is derived once: its problem is there once.
#[test]
fn calls_nest_at_most_max_call_depth_and_a_group_is_derived_once() {
    use hbs_catalog::MAX_CALL_DEPTH;
    let deepest = MAX_CALL_DEPTH + 1;
    let mut text = String::new();
    for level in 0..deepest {
        text.push_str(&format!("group g{level}\n  call acme.g{}\n", level + 1));
    }
    text.push_str(&format!("group g{deepest}\n  param psu supply\n  psu.on\n"));
    // A diamond over the deepest chain: `top` calls `left` and `right`, both call `g0`.
    text.push_str("group top\n  call acme.left\n  call acme.right\n");
    text.push_str("group left\n  call acme.g0\n");
    text.push_str("group right\n  call acme.g0\n");
    let mut product = std_part();
    product.types.truncate(1);
    let mut acme = part(PackPlace::Project, "acme", Some(fake('a')));
    let mut names: Vec<String> = (0..=deepest).map(|level| format!("g{level}")).collect();
    names.extend(["top", "left", "right"].map(str::to_owned));
    acme.groups = names
        .iter()
        .map(|name| group_file(&format!("acme.{name}"), 1, &text))
        .collect();
    let registry = Registry::build(parts(vec![product, acme]), UnitTable::product());
    assert_eq!(
        registry.problems(),
        [RegistryProblem::CallTooDeep {
            id: id("acme.g0"),
            limit: MAX_CALL_DEPTH
        }]
    );
    assert_eq!(
        effects(&registry, "acme.g0"),
        Effects::NotDerivable { lines: vec![2] }
    );
    assert_eq!(
        effects(&registry, "acme.g1"),
        Effects::Derived(vec![hbs_schema::EffectClass::Energize])
    );
    let left_line = u32::try_from(2 * deepest + 3 + 3 + 2).unwrap_or(0);
    assert_eq!(
        effects(&registry, "acme.left"),
        Effects::NotDerivable {
            lines: vec![left_line]
        }
    );
    assert!(matches!(
        effects(&registry, "acme.top"),
        Effects::NotDerivable { .. }
    ));
}

/// A debugger-like type of a pack: `power_on` turns the target's power on outside every state
/// pair and names its release verb `power_off` in the same group.
const PROBE: &str = "type = \"acme.probe@1\"
per_channel = false
safe = \"none\"

[group.target_power.verb.power_on]
effect = \"energize\"
released_by = \"power_off\"
[group.target_power.verb.power_off]
effect = \"de_energize\"

[twin]
";

/// [`PROBE`] without `released_by`.
const PROBE_UNRELEASED: &str = "type = \"acme.probe@1\"
per_channel = false
safe = \"none\"

[group.target_power.verb.power_on]
effect = \"energize\"
[group.target_power.verb.power_off]
effect = \"de_energize\"

[twin]
";

/// Step 6, the rule of the release verb (26.2): a pack's type whose unpaired `energize` verb
/// names a release verb is taken, and the pair is read from the registry; the same type
/// without the declaration is a problem per fault and not in the registry, though it decodes
/// without a finding (the rule is the registry's, not the decoder's). Catches: the rule left
/// out of `build`, held in the decoder, or a refused type kept.
#[test]
fn an_unpaired_energize_verb_is_taken_only_with_its_release_verb() {
    let taken = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "acme", Some(fake('a'))),
            &[("types/probe.type.toml", PROBE)],
        )]),
        UnitTable::product(),
    );
    assert_eq!(taken.problems(), []);
    let probe = taken
        .type_by_id(&type_id("acme.probe", 1))
        .unwrap_or_else(|| panic!("the probe is not in the registry"));
    let power_on = probe
        .verb(&name("power_on"))
        .unwrap_or_else(|| panic!("no power_on"));
    assert_eq!(power_on.released_by, Some(name("power_off")));
    assert_eq!(
        probe
            .verb(&name("power_off"))
            .map(|verb| verb.released_by.clone()),
        Some(None)
    );

    let refused = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "acme", Some(fake('a'))),
            &[("types/probe.type.toml", PROBE_UNRELEASED)],
        )]),
        UnitTable::product(),
    );
    assert!(refused.types().is_empty());
    assert!(refused.packs()[0].types.is_empty());
    assert_eq!(
        refused.problems(),
        [RegistryProblem::ReleaseUnfit {
            id: type_id("acme.probe", 1),
            pack: type_name("acme"),
            file: "types/probe.type.toml".to_owned(),
            fault: ReleaseFault {
                verb: name("power_on"),
                cause: ReleaseCause::Undeclared,
            },
        }]
    );
    // Not the decoder's rule: the text decodes as it did.
    let decoded =
        hbs_catalog::decode_type(&tree_of("probe", PROBE_UNRELEASED), &UnitTable::product());
    assert_eq!(decoded.diagnostics, []);
    assert!(decoded.value.is_some());
}

/// The rule of the release verb is held only where a pack place's type is taken: a registry of
/// hand-given types (`Registry::new`, the stage-1 file's `supply@1` whose `on` is in no pair)
/// holds it not. Catches: the rule moved into `new`.
#[test]
fn a_registry_of_given_types_does_not_hold_the_release_rule() {
    let stage_one = hbs_catalog::fixtures::supply_v1();
    let on = stage_one
        .verb(&name("on"))
        .unwrap_or_else(|| panic!("no on"));
    assert_eq!((on.pair.clone(), on.released_by.clone()), (None, None));
    let registry = Registry::new(vec![stage_one], UnitTable::product())
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(type_ids(&registry), [type_id("supply", 1)]);
}

/// A pressure cell type that declares the pack's units of the product dimension `pressure`
/// (judgment D-24) and reads `psi` (GEN-X-11).
const CELL: &str = "type = \"lab.cell@1\"
per_channel = false
safe = \"none\"

[unit.kPa]
dimension = \"pressure\"
factor = \"1000\"

[unit.psi]
dimension = \"pressure\"
factor = \"6894.757\"

[reading.pressure]
class = \"level\"
unit = \"psi\"
origin = \"measured\"
poll_period = \"10 ms\"

[twin]
input = { p = \"0 Pa\" }
[twin.reading.pressure]
value = \"p\"
";

/// A gauge type of the same pack that reads `kPa` without declaring it.
const GAUGE: &str = "type = \"lab.gauge@1\"
per_channel = false
safe = \"none\"

[reading.pressure]
class = \"level\"
unit = \"kPa\"
origin = \"measured\"
poll_period = \"10 ms\"

[twin]
input = { p = \"0 Pa\" }
[twin.reading.pressure]
value = \"p\"
";

/// Judgment D-24 (GEN-X-11, GEN-V-05 (A)): a unit one type file of a pack declares is the
/// pack's in its other type files: the gauge reads `kPa` without declaring it again. Catches:
/// `unit-foreign` on the gauge's `kPa` (the file rule of before).
#[test]
fn a_unit_of_one_type_file_is_the_packs_in_its_other_files() {
    {
        let gauge = GAUGE;
        let built = Registry::build(
            parts(vec![with_types(
                part(PackPlace::Project, "lab", Some(fake('a'))),
                &[
                    ("types/cell.type.toml", CELL),
                    ("types/gauge.type.toml", gauge),
                ],
            )]),
            UnitTable::product(),
        );
        assert_eq!(built.problems(), [], "{gauge}");
        assert_eq!(
            type_ids(&built),
            [type_id("lab.cell", 1), type_id("lab.gauge", 1)],
            "{gauge}"
        );
        let pressure: Vec<&str> = built
            .units_of(&Dimension::Pressure)
            .iter()
            .map(|unit| unit.symbol.as_str())
            .collect();
        assert_eq!(pressure, ["Pa", "kPa", "psi"], "{gauge}");
    }
    // A unit of another pack is still not this pack's.
    let built = Registry::build(
        parts(vec![
            with_types(
                part(PackPlace::Project, "lab", Some(fake('a'))),
                &[("types/cell.type.toml", CELL)],
            ),
            with_types(
                part(PackPlace::Project, "other", Some(fake('b'))),
                &[("types/gauge.type.toml", OTHER_GAUGE)],
            ),
        ]),
        UnitTable::product(),
    );
    assert_eq!(type_ids(&built), [type_id("lab.cell", 1)]);
    let foreign = built.problems().iter().any(|problem| match problem {
        RegistryProblem::Pack {
            problem: PartProblem::Findings { diagnostics, .. },
            ..
        } => diagnostics
            .iter()
            .any(|found| found.kind.0 == "unit-foreign"),
        _ => false,
    });
    assert!(foreign, "{:?}", built.problems());
}

/// `GAUGE` declaring `kPa` again, with the same dimension and factor as `CELL`.
const GAUGE_DECLARING: &str = "type = \"lab.gauge@1\"
per_channel = false
safe = \"none\"

[unit.kPa]
dimension = \"pressure\"
factor = \"1000\"

[reading.pressure]
class = \"level\"
unit = \"kPa\"
origin = \"measured\"
poll_period = \"10 ms\"

[twin]
input = { p = \"0 Pa\" }
[twin.reading.pressure]
value = \"p\"
";

/// FX-BENCH (the FX-DOC1 finding on `hbs_catalog.md` 16.7): a symbol two type files of one
/// pack declare with the same meaning is `SymbolTaken` all the same (`hbs_schema.md` 4.6: the
/// D-24 merging of equal declarations is not in this version), and the place that writes it is
/// told so in words that hold: declared more than once, by the pack named. Catches the old words
/// "the packs declare it with different meanings", which were false here.
#[test]
fn a_symbol_declared_twice_with_one_meaning_is_ambiguous_in_true_words() {
    let built = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Project, "lab", Some(fake('a'))),
            &[
                ("types/cell.type.toml", CELL),
                ("types/gauge.type.toml", GAUGE_DECLARING),
            ],
        )]),
        UnitTable::product(),
    );
    assert_eq!(built.ambiguous_unit("kPa"), Some(&[type_name("lab")][..]));
    let words: Vec<(String, String)> = built
        .problems()
        .iter()
        .filter_map(|problem| match problem {
            RegistryProblem::Pack {
                problem: PartProblem::Findings { diagnostics, .. },
                ..
            } => Some(diagnostics),
            _ => None,
        })
        .flatten()
        .filter(|found| found.kind.0 == "unit-unknown")
        .map(|found| {
            (
                found
                    .message_in(hbs_schema::language::Language::Korean)
                    .to_owned(),
                found
                    .message_in(hbs_schema::language::Language::English)
                    .to_owned(),
            )
        })
        .collect();
    assert_eq!(
        words,
        [(
            "`kPa` 단위는 모호하다: 팩 lab에서 두 번 이상 선언되어 어느 선언도 받지 않았다"
                .to_owned(),
            "Unit kPa is ambiguous: it is declared more than once (packs lab), so no \
             declaration of it was taken"
                .to_owned()
        )],
        "{:?}",
        built.problems()
    );
}

/// `GAUGE` in the pack `other`.
const OTHER_GAUGE: &str = "type = \"other.gauge@1\"
per_channel = false
safe = \"none\"

[reading.pressure]
class = \"level\"
unit = \"kPa\"
origin = \"measured\"
poll_period = \"10 ms\"

[twin]
input = { p = \"0 Pa\" }
[twin.reading.pressure]
value = \"p\"
";

/// GEN-R-15: a type id is of the name space of its pack (the first segment of the pack id
/// and a dot); the exception is exactly the pack `std`. A type outside is refused with
/// `type-id-invalid` on its `type` value and does not take a type of another pack away.
/// Catches: a project pack's bare `supply@1` that removes the std supply (`DuplicateType`),
/// and a pack `std.extra` read as `std`.
#[test]
fn a_type_id_outside_its_packs_name_space_is_refused() {
    let bare = "type = \"fan@1\"
per_channel = false
safe = \"none\"

[verb.spin]
effect = \"stimulate\"

[twin]
";
    for pack in ["acme", "std.extra"] {
        let built = Registry::build(
            parts(vec![with_types(
                part(PackPlace::Project, pack, Some(fake('a'))),
                &[("types/fan.type.toml", bare), ("types/ok.type.toml", FAN)],
            )]),
            UnitTable::product(),
        );
        let refused: Vec<(&str, &str)> = built
            .problems()
            .iter()
            .filter_map(|problem| match problem {
                RegistryProblem::Pack {
                    problem:
                        PartProblem::Findings {
                            file, diagnostics, ..
                        },
                    ..
                } => diagnostics
                    .first()
                    .map(|found| (file.as_str(), found.kind.0)),
                _ => None,
            })
            .collect();
        // `std.extra` is of the name space `std`: `acme.fan` is outside it too.
        let (outside, inside) = if pack == "acme" {
            (
                vec![("types/fan.type.toml", "type-id-invalid")],
                vec![type_id("acme.fan", 1)],
            )
        } else {
            (
                vec![
                    ("types/fan.type.toml", "type-id-invalid"),
                    ("types/ok.type.toml", "type-id-invalid"),
                ],
                Vec::new(),
            )
        };
        assert_eq!(refused, outside, "{pack}");
        assert_eq!(type_ids(&built), inside, "{pack}");
    }
    // The pack `std` declares bare ids.
    let built = Registry::build(
        parts(vec![with_types(
            part(PackPlace::Product, "std", Some(fake('a'))),
            &[("types/fan.type.toml", bare)],
        )]),
        UnitTable::product(),
    );
    assert_eq!(type_ids(&built), [type_id("fan", 1)]);
}
