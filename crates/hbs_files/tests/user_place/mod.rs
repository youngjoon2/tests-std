//! The user pack place (contract change S3-CS, S3-C plan OD-12 (a), ADR 0032 H, `hbs_files.md`
//! 29.1 and `hbs_catalog.md` 23.4): in scratch folders with Hangul and a space in their path
//! (WU-4), the user place given as a value, never the one of this PC. Only the packs whose id
//! the project pins with `[pack]` are parts; each other one is one problem; the pin chooses the
//! version, and a pin two versions fit chooses none (FB-8); the registry content digest does not
//! depend on an unpinned user pack; one id with the same bytes in the user and the project place
//! is one pack, with other bytes a conflict.

use std::path::Path;

use hbs_bench::{PackPin, Project, VersionReq};
use hbs_catalog::{
    PackPart, PackPlace, PackState, PartProblem, PinFit, PlaceProblem, Registry, RegistryProblem,
};
use hbs_files::{PackPlaces, load_registry, registry_content_digest};
use hbs_schema::fixtures::type_name;
use hbs_schema::{DiagnosticKind, Digest, Spanned, TypeName, UnitTable};
use hbs_text::ByteRange;

use crate::support::{remove, scratch, write};

/// A pack whose manifest lists itself only, with `license` so that two packs of one id and
/// version can differ in their bytes.
fn pack_at(folder: &Path, id: &str, version: &str, license: &str) {
    write(
        &folder.join("pack.toml"),
        format!(
            "id = \"{id}\"\nversion = \"{version}\"\nhost_api = \"^1\"\nlicense = \"{license}\"\nfiles = [\"pack.toml\"]\n"
        ),
    );
}

/// A project file value with these `[pack]` pins and no `[type]` pin.
fn project(pins: &[(&str, &str)]) -> Project {
    Project {
        packs: pins
            .iter()
            .map(|(id, wanted)| PackPin {
                id: type_name(id),
                version: Spanned {
                    value: match VersionReq::parse(wanted) {
                        Some(requirement) => requirement,
                        None => panic!("not a requirement: {wanted}"),
                    },
                    range: ByteRange { start: 0, end: 0 },
                },
            })
            .collect(),
        types: Vec::new(),
    }
}

fn places(user: Option<&Path>, project: Option<&Path>) -> PackPlaces {
    PackPlaces {
        product: None,
        user: user.map(Path::to_path_buf),
        project: project.map(Path::to_path_buf),
    }
}

/// The parts' (place, folder, version, pin) in their order.
fn shape(parts: &[PackPart]) -> Vec<(PackPlace, String, Option<String>, PinFit)> {
    parts
        .iter()
        .map(|part| {
            (
                part.place,
                part.folder.clone(),
                part.manifest
                    .as_ref()
                    .map(|manifest| manifest.version.clone()),
                part.pin.clone(),
            )
        })
        .collect()
}

/// The registry's packs as (id, version, places, selected).
fn entries(registry: &Registry) -> Vec<(String, String, Vec<PackPlace>, bool)> {
    registry
        .packs()
        .iter()
        .map(|pack| {
            (
                pack.id.as_str().to_owned(),
                pack.version.clone(),
                pack.places.clone(),
                pack.selected,
            )
        })
        .collect()
}

/// The content digest of a registry, as its snapshot's supplier computes it.
fn content(registry: &Registry) -> Digest {
    let packs: Vec<(TypeName, String, Digest)> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
        .collect();
    registry_content_digest(&packs, registry.pins())
}

fn not_pinned(folder: &str) -> PlaceProblem {
    PlaceProblem::NotPinned {
        place: PackPlace::User,
        folder: folder.to_owned(),
    }
}

/// The pin `=0.1.0` chooses one of two versions; a pack of an id the project does not pin is
/// no part and one problem with its two folders. The parts are in the byte order of the id
/// folder, then of the version folder; the user packs are `NotEnabled` (no trust record is
/// given); the user place given is not said unread. Built, the chosen version is selected, the
/// other is an unselected entry and no problem. Slips: an unpinned user pack read or left out
/// silently, the first or the highest version chosen, the version folder name taken as the
/// version.
#[test]
fn the_pin_chooses_the_version_and_an_unpinned_user_pack_is_one_problem() {
    let (root, folder) = scratch("files-user-pin");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("demo").join("0.2.0"), "demo", "0.2.0", "MIT");
    pack_at(&user.join("demo").join("판 하나"), "demo", "0.1.0", "MIT");
    pack_at(&user.join("other").join("1.0.0"), "other", "1.0.0", "MIT");
    let pins = project(&[("demo", "=0.1.0")]);
    let parts = load_registry(&places(Some(&user), None), Some(&pins), &[]);
    assert_eq!(
        shape(&parts.packs),
        [
            (
                PackPlace::User,
                "demo\\0.2.0".to_owned(),
                Some("0.2.0".to_owned()),
                PinFit::Unfit {
                    wanted: "=0.1.0".to_owned()
                }
            ),
            (
                PackPlace::User,
                "demo\\판 하나".to_owned(),
                Some("0.1.0".to_owned()),
                PinFit::Fits
            ),
        ]
    );
    assert!(
        parts
            .packs
            .iter()
            .all(|part| part.state == PackState::NotEnabled && part.problems.is_empty())
    );
    assert_eq!(parts.problems, [not_pinned("other\\1.0.0")]);
    assert_eq!(parts.not_read, []);
    assert_eq!(parts.unmatched_pins, []);
    let registry = Registry::build(parts, UnitTable::product());
    assert_eq!(
        entries(&registry),
        [
            (
                "demo".to_owned(),
                "0.1.0".to_owned(),
                vec![PackPlace::User],
                true
            ),
            (
                "demo".to_owned(),
                "0.2.0".to_owned(),
                vec![PackPlace::User],
                false
            ),
        ]
    );
    assert_eq!(
        registry.problems(),
        [RegistryProblem::Place(not_pinned("other\\1.0.0"))]
    );
    remove(&root);
}

/// The registry content digest is the same whether or not the user place holds a pack the
/// project does not pin, and whether or not the user place is given at all (it is said unread
/// then). Slips: an unpinned user pack in the digest (it would differ per PC, ADR 0032 H).
#[test]
fn the_content_digest_does_not_depend_on_an_unpinned_user_pack() {
    let (root, folder) = scratch("files-user-digest");
    let user = folder.join("사용자 자리");
    let project_place = folder.join("프로젝트 자리");
    pack_at(&project_place.join("acme.x"), "acme.x", "1.0.0", "MIT");
    let pins = project(&[("acme.x", "=1.0.0")]);
    let digest_of = |user: Option<&Path>| {
        let parts = load_registry(&places(user, Some(&project_place)), Some(&pins), &[]);
        let not_read = parts.not_read.clone();
        (
            content(&Registry::build(parts, UnitTable::product())),
            not_read,
        )
    };
    let (alone, unread) = digest_of(None);
    assert_eq!(unread, [PackPlace::User]);
    let (empty, read) = digest_of(Some(&user));
    assert_eq!(read, []);
    pack_at(&user.join("other").join("1.0.0"), "other", "1.0.0", "MIT");
    let (with_unpinned, _) = digest_of(Some(&user));
    assert_eq!(alone, empty);
    assert_eq!(empty, with_unpinned);
    remove(&root);
}

/// Without a project file nothing is pinned: every user pack is one problem and no part.
#[test]
fn without_a_project_every_user_pack_is_not_pinned() {
    let (root, folder) = scratch("files-user-no-project");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("demo").join("0.1.0"), "demo", "0.1.0", "MIT");
    pack_at(&user.join("demo").join("0.2.0"), "demo", "0.2.0", "MIT");
    let parts = load_registry(&places(Some(&user), None), None, &[]);
    assert_eq!(parts.packs, []);
    assert_eq!(
        parts.problems,
        [not_pinned("demo\\0.1.0"), not_pinned("demo\\0.2.0")]
    );
    remove(&root);
}

/// One id in the user and the project place: with the same bytes it is one pack in both
/// places (no conflict, `PackEntry::places`); with other bytes it is a conflict and neither is
/// selected (FB-8). Slips: a conflict for the same bytes, a place winning silently.
#[test]
fn one_id_in_the_user_and_the_project_place_is_one_pack_or_a_conflict() {
    let (root, folder) = scratch("files-user-both");
    let user = folder.join("사용자 자리");
    let project_place = folder.join("프로젝트 자리");
    pack_at(&user.join("demo").join("0.1.0"), "demo", "0.1.0", "MIT");
    pack_at(&project_place.join("demo"), "demo", "0.1.0", "MIT");
    let pins = project(&[("demo", "=0.1.0")]);
    let build = || {
        Registry::build(
            load_registry(&places(Some(&user), Some(&project_place)), Some(&pins), &[]),
            UnitTable::product(),
        )
    };
    let same = build();
    assert_eq!(
        entries(&same),
        [(
            "demo".to_owned(),
            "0.1.0".to_owned(),
            vec![PackPlace::User, PackPlace::Project],
            true
        )]
    );
    assert_eq!(same.problems(), []);
    pack_at(&project_place.join("demo"), "demo", "0.1.0", "Apache-2.0");
    let other = build();
    assert_eq!(
        entries(&other),
        [
            (
                "demo".to_owned(),
                "0.1.0".to_owned(),
                vec![PackPlace::User],
                false
            ),
            (
                "demo".to_owned(),
                "0.1.0".to_owned(),
                vec![PackPlace::Project],
                false
            ),
        ]
    );
    assert_eq!(
        other.problems(),
        [RegistryProblem::PackConflict {
            id: type_name("demo"),
            places: vec![PackPlace::User, PackPlace::Project],
        }]
    );
    remove(&root);
}

/// A pin two versions of the user place fit (`^0`) chooses neither, not the first and not the
/// highest: one `PackPinAmbiguous` with the versions; a pin no version fits is one
/// `PackPinUnsatisfied`. No part of the id is selected in either. Slips: a first match, a
/// highest version, the problem said once per version.
#[test]
fn a_pin_two_versions_fit_selects_none_and_a_pin_none_fits_is_unsatisfied() {
    let (root, folder) = scratch("files-user-ambiguous");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("demo").join("0.1.0"), "demo", "0.1.0", "MIT");
    pack_at(&user.join("demo").join("0.2.0"), "demo", "0.2.0", "MIT");
    for (wanted, problem) in [
        (
            "^0",
            RegistryProblem::PackPinAmbiguous {
                id: type_name("demo"),
                versions: vec!["0.1.0".to_owned(), "0.2.0".to_owned()],
            },
        ),
        (
            "=0.3.0",
            RegistryProblem::PackPinUnsatisfied {
                id: type_name("demo"),
                wanted: "=0.3.0".to_owned(),
            },
        ),
    ] {
        let pins = project(&[("demo", wanted)]);
        let registry = Registry::build(
            load_registry(&places(Some(&user), None), Some(&pins), &[]),
            UnitTable::product(),
        );
        assert_eq!(registry.problems(), [problem], "{wanted}");
        assert!(
            registry.packs().iter().all(|pack| !pack.selected),
            "{wanted}"
        );
        assert_eq!(registry.packs().len(), 2, "{wanted}");
    }
    remove(&root);
}

/// A user pack's manifest is decoded with its id folder as the expected id, not its version
/// folder: an `id` other than the id folder is `name-mismatch` on the part `<id>\<version>`.
#[test]
fn a_user_pack_s_id_is_held_against_its_id_folder() {
    let (root, folder) = scratch("files-user-id");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("demo").join("0.1.0"), "other", "0.1.0", "MIT");
    pack_at(&user.join("good").join("good"), "good", "1.0.0", "MIT");
    let pins = project(&[("demo", "=0.1.0"), ("good", "=1.0.0")]);
    let parts = load_registry(&places(Some(&user), None), Some(&pins), &[]);
    let [demo, good] = parts.packs.as_slice() else {
        panic!("two parts: {:?}", parts.packs);
    };
    assert_eq!(demo.folder, "demo\\0.1.0");
    assert_eq!(demo.manifest, None);
    let kinds: Vec<DiagnosticKind> = match demo.problems.as_slice() {
        [PartProblem::Manifest { diagnostics, .. }] => {
            diagnostics.iter().map(|found| found.kind).collect()
        }
        other => panic!("not one manifest problem: {other:?}"),
    };
    assert_eq!(kinds, [DiagnosticKind("name-mismatch")]);
    assert_eq!(good.folder, "good\\good");
    assert!(good.manifest.is_some() && good.problems.is_empty());
    remove(&root);
}

/// The registry and its content digest are the same whether the user place holds no pack the
/// project does not pin or more of them than the bound (review F3, ADR 0032 H): the pinned pack
/// is chosen either way; past the bound the unpinned ones are one problem, not one each, and are
/// not read. Slips: the bound counting unpinned folders (the pinned pack dropped, `TooMany`),
/// a line per unpinned folder past the bound (review F4).
#[test]
fn many_unpinned_user_packs_change_neither_the_registry_nor_its_digest() {
    let (root, folder) = scratch("files-user-many");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("beta").join("1.0.0"), "beta", "1.0.0", "MIT");
    let pins = project(&[("beta", "=1.0.0")]);
    let build = || {
        Registry::build(
            load_registry(&places(Some(&user), None), Some(&pins), &[]),
            UnitTable::product(),
        )
    };
    let alone = build();
    assert_eq!(alone.problems(), []);
    let chosen = [(
        "beta".to_owned(),
        "1.0.0".to_owned(),
        vec![PackPlace::User],
        true,
    )];
    assert_eq!(entries(&alone), chosen);
    for index in 0..hbs_files::PLACE_PACKS_MAX {
        let id = format!("u{index:03}");
        pack_at(&user.join(&id).join("1.0.0"), &id, "1.0.0", "MIT");
    }
    let crowded = build();
    assert_eq!(entries(&crowded), chosen);
    assert_eq!(content(&crowded), content(&alone));
    assert_eq!(
        crowded.problems(),
        [RegistryProblem::Place(PlaceProblem::NotPinnedTooMany {
            place: PackPlace::User,
            limit: hbs_files::PLACE_PACKS_MAX,
        })]
    );
    remove(&root);
}

/// A pinned id with a version folder whose version cannot be read (review C4, S3-C decisions
/// 20, fail-closed): with the pin `^0`, `demo\0.1.0` and a `demo\0.2.0` whose manifest is not
/// TOML, the pin does not choose 0.1.0: whether 0.2.0 fits is not known. The parts say so with
/// one `PinFitUnknown` naming the folder; the registry selects no part of the id, in no place (a
/// project copy of 0.1.0 neither), and shows that line first, then the folder's own problem,
/// and no other pin problem. A version folder without `pack.toml` is the same. With the
/// manifest mended the answer is the one that was hidden: two versions fit. Slips: the folder
/// that could not be read left out of the candidates silently (0.1.0 chosen), the other place's
/// copy chosen, the unknown fit said also as ambiguous or unsatisfied.
#[test]
fn a_pinned_version_that_cannot_be_read_leaves_the_pin_choosing_nothing() {
    let (root, folder) = scratch("files-user-unknown");
    let user = folder.join("사용자 자리");
    let project_place = folder.join("프로젝트 자리");
    pack_at(&user.join("demo").join("0.1.0"), "demo", "0.1.0", "MIT");
    pack_at(&project_place.join("demo"), "demo", "0.1.0", "MIT");
    write(
        &user.join("demo").join("0.2.0").join("pack.toml"),
        "id = \n",
    );
    let pins = project(&[("demo", "^0")]);
    let load = || load_registry(&places(Some(&user), Some(&project_place)), Some(&pins), &[]);
    let unknown = PlaceProblem::PinFitUnknown {
        place: PackPlace::User,
        id: type_name("demo"),
        folders: vec!["demo\\0.2.0".to_owned()],
    };
    let parts = load();
    assert_eq!(parts.problems, std::slice::from_ref(&unknown));
    let registry = Registry::build(parts, UnitTable::product());
    assert!(registry.packs().iter().all(|pack| !pack.selected));
    assert_eq!(registry.packs().len(), 2);
    let [first, second] = registry.problems() else {
        panic!("two problems: {:?}", registry.problems());
    };
    assert_eq!(first, &RegistryProblem::Place(unknown.clone()));
    assert!(
        matches!(
            second,
            RegistryProblem::Pack { place: PackPlace::User, folder, problem: PartProblem::NotToml { .. } }
                if folder == "demo\\0.2.0"
        ),
        "{second:?}"
    );

    remove_file(&user.join("demo").join("0.2.0").join("pack.toml"));
    let parts = load();
    assert_eq!(
        parts.problems,
        [
            PlaceProblem::ManifestMissing {
                place: PackPlace::User,
                folder: "demo\\0.2.0".to_owned(),
            },
            unknown,
        ]
    );
    let registry = Registry::build(parts, UnitTable::product());
    assert!(registry.packs().iter().all(|pack| !pack.selected));

    pack_at(&user.join("demo").join("0.2.0"), "demo", "0.2.0", "MIT");
    let registry = Registry::build(load(), UnitTable::product());
    assert_eq!(
        registry.problems(),
        [RegistryProblem::PackPinAmbiguous {
            id: type_name("demo"),
            versions: vec!["0.1.0".to_owned(), "0.2.0".to_owned()],
        }]
    );
    remove(&root);
}

/// The trust record's states reach a pinned user pack by its id (`Enabled` here), never the
/// default of the place. Slip: the states applied to the product place only, or to no place.
#[test]
fn the_states_name_a_pinned_user_pack() {
    let (root, folder) = scratch("files-user-states");
    let user = folder.join("사용자 자리");
    pack_at(&user.join("demo").join("0.1.0"), "demo", "0.1.0", "MIT");
    let pins = project(&[("demo", "=0.1.0")]);
    let parts = load_registry(
        &places(Some(&user), None),
        Some(&pins),
        &[(type_name("demo"), PackState::Enabled)],
    );
    let states: Vec<PackState> = parts.packs.iter().map(|part| part.state).collect();
    assert_eq!(states, [PackState::Enabled]);
    remove(&root);
}

/// Removes the file at `path`.
fn remove_file(path: &Path) {
    if let Err(error) = std::fs::remove_file(path) {
        panic!("removing {} failed: {error}", path.display());
    }
}
