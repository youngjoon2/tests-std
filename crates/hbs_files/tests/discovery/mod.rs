//! `discover_packs` (`hbs_files.md` 19) over scratch folders with Hangul and spaces in their
//! path (WU-4): the product and the project place, a product-place folder without a manifest
//! (a problem) against a project-place one (not a pack), files and folders that are not packs,
//! the byte order of the folder names, the bounds on folders and manifest bytes, places that
//! cannot be read, and one folder given as both places, each problem with the place it was met
//! in. A folder name other than the manifest's `id` is not discovery's: the manifest is not
//! read as TOML here (the loader's case, `registry_load`). The user place (contract change
//! S3-CS and its fix round): its two levels `<id>\<version>\` of the pinned ids, a version
//! folder of a pinned id without a manifest (a problem, and a folder of unknown version), each
//! version folder of an unpinned id one problem and not read, a folder spelled otherwise than
//! the pin, a user place that is not there (no problem), the bound over the pinned version
//! folders and the bound apart from it over the entries the project does not pin. A link is not
//! made here: a junction needs a Win32 call this crate's tests do not have (the unit tests of
//! `discover.rs` and `load.rs` hold the rule of the entry kinds, the bound over links and the
//! names of a link; the package report says what is open).

use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;
use hbs_files::fixtures::{example_project, product_place};
use hbs_files::{
    Discovery, DiscoveryProblem, FoundPack, InputFile, MANIFEST_BYTES_MAX, PLACE_PACKS_MAX,
    PackPlaces, digest, discover_packs, project_pack_place,
};
use hbs_schema::TypeName;
use hbs_schema::fixtures::type_name;

use crate::support::{make, remove, scratch, write};

/// The pinned ids.
fn pins(ids: &[&str]) -> Vec<TypeName> {
    ids.iter().map(|id| type_name(id)).collect()
}

fn places(product: Option<&Path>, project: Option<&Path>) -> PackPlaces {
    PackPlaces {
        product: product.map(Path::to_path_buf),
        user: None,
        project: project.map(Path::to_path_buf),
    }
}

/// The user place alone.
fn user_place(user: &Path) -> PackPlaces {
    PackPlaces {
        product: None,
        user: Some(user.to_path_buf()),
        project: None,
    }
}

/// The pack found in `folder`, with the exact bytes of its manifest.
fn found(folder: PathBuf, manifest: &[u8]) -> FoundPack {
    let path = folder.join("pack.toml");
    FoundPack {
        folder,
        manifest: InputFile {
            path,
            bytes: manifest.to_vec(),
            digest: digest(manifest),
        },
    }
}

#[test]
fn the_folders_of_each_place_with_a_manifest_are_its_packs() {
    let (root, folder) = scratch("files-discover-places");
    let product = folder.join("제품 자리");
    let project = folder.join("프로젝트 자리");
    // Not TOML, and an `id` other than the folder name: discovery reads bytes only.
    write(&product.join("std").join("pack.toml"), "id = \"other\"\n");
    write(&product.join("깨진 팩").join("pack.toml"), b"\xFF not toml");
    make(&product.join("빈 폴더"));
    write(&product.join("readme.txt"), "not a folder");
    write(&project.join("acme").join("pack.toml"), "id = \"acme\"\n");
    make(&project.join("notes"));
    write(
        &project.join("pack.toml"),
        "a manifest in the place itself is no pack",
    );

    let discovery = discover_packs(&places(Some(&product), Some(&project)), &[]);
    assert_eq!(
        discovery,
        Discovery {
            product: vec![
                found(product.join("std"), b"id = \"other\"\n"),
                found(product.join("깨진 팩"), b"\xFF not toml"),
            ],
            user: Vec::new(),
            project: vec![found(project.join("acme"), b"id = \"acme\"\n")],
            user_unknown: Vec::new(),
            problems: vec![DiscoveryProblem::ManifestMissing {
                place: PackPlace::Product,
                folder: product.join("빈 폴더"),
            }],
        }
    );
    remove(&root);
}

/// Each place lists its packs in the byte order of the folder names: `Z` (5A) before `a` (61)
/// before `b` before `한글` (ED 95 9C ...).
#[test]
fn the_packs_of_a_place_are_in_the_byte_order_of_their_folder_names() {
    let (root, folder) = scratch("files-discover-order");
    for name in ["한글", "b", "Z", "a"] {
        write(&folder.join(name).join("pack.toml"), name);
    }
    let discovery = discover_packs(&places(None, Some(&folder)), &[]);
    let names: Vec<String> = discovery
        .project
        .iter()
        .map(|pack| {
            pack.folder
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["Z", "a", "b", "한글"]);
    assert_eq!(discovery.product, []);
    assert_eq!(discovery.problems, []);
    remove(&root);
}

/// A folder given as both places is looked at twice: each place finds the packs and only the
/// product place reports the folder without a manifest. The problems carry the place that met
/// them.
#[test]
fn one_folder_as_both_places_gives_each_place_its_own_answer() {
    let (root, folder) = scratch("files-discover-same");
    write(&folder.join("p").join("pack.toml"), "id = \"p\"\n");
    make(&folder.join("q"));
    let discovery = discover_packs(&places(Some(&folder), Some(&folder)), &[]);
    let pack = found(folder.join("p"), b"id = \"p\"\n");
    assert_eq!(discovery.product, std::slice::from_ref(&pack));
    assert_eq!(discovery.project, [pack]);
    assert_eq!(
        discovery.problems,
        [DiscoveryProblem::ManifestMissing {
            place: PackPlace::Product,
            folder: folder.join("q"),
        }]
    );

    let gone = folder.join("없는 자리");
    let discovery = discover_packs(&places(Some(&gone), Some(&gone)), &[]);
    let met: Vec<(PackPlace, PathBuf)> = discovery
        .problems
        .iter()
        .map(|problem| match problem {
            DiscoveryProblem::Unreadable {
                place,
                path,
                detail,
            } => {
                assert!(!detail.is_empty());
                (*place, path.clone())
            }
            other => panic!("not unreadable: {other:?}"),
        })
        .collect();
    assert_eq!(
        met,
        [
            (PackPlace::Product, gone.clone()),
            (PackPlace::Project, gone.clone())
        ]
    );
    assert_eq!((discovery.product, discovery.project), (vec![], vec![]));
    remove(&root);
}

/// No place given: nothing is looked at and nothing is a problem.
#[test]
fn no_place_given_is_no_problem() {
    assert_eq!(
        discover_packs(&places(None, None), &[]),
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
            user_unknown: Vec::new(),
            problems: Vec::new(),
        }
    );
}

/// A `pack.toml` that is a folder is no manifest; a manifest that cannot be read is
/// `Unreadable` with its path.
#[test]
fn a_manifest_that_is_not_a_file_is_missing() {
    let (root, folder) = scratch("files-discover-folder-manifest");
    make(&folder.join("x").join("pack.toml"));
    let discovery = discover_packs(&places(Some(&folder), Some(&folder)), &[]);
    assert_eq!(
        discovery.problems,
        [DiscoveryProblem::ManifestMissing {
            place: PackPlace::Product,
            folder: folder.join("x"),
        }]
    );
    assert_eq!((discovery.product, discovery.project), (vec![], vec![]));
    remove(&root);
}

/// A place holds at most `PLACE_PACKS_MAX` folders: at the bound every pack is found; one
/// folder more is `TooMany` and no pack of that place, not a silent cut. Files do not count.
#[test]
fn a_place_with_more_folders_than_the_bound_is_a_problem() {
    let (root, folder) = scratch("files-discover-many");
    for index in 0..PLACE_PACKS_MAX {
        write(
            &folder.join(format!("pack {index:03}")).join("pack.toml"),
            "",
        );
    }
    write(&folder.join("a file.txt"), "");
    let at_bound = discover_packs(&places(None, Some(&folder)), &[]);
    assert_eq!(at_bound.project.len(), PLACE_PACKS_MAX);
    assert_eq!(at_bound.problems, []);
    make(&folder.join("pack 256"));
    let over = discover_packs(&places(Some(&folder), Some(&folder)), &[]);
    assert_eq!(
        over,
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
            user_unknown: Vec::new(),
            problems: vec![
                DiscoveryProblem::TooMany {
                    place: PackPlace::Product,
                    limit: 256
                },
                DiscoveryProblem::TooMany {
                    place: PackPlace::Project,
                    limit: 256
                },
            ],
        }
    );
    remove(&root);
}

/// A manifest of `MANIFEST_BYTES_MAX` bytes is read; one byte more is `TooLarge` with its
/// path.
#[test]
fn a_manifest_over_the_byte_bound_is_too_large() {
    let (root, folder) = scratch("files-discover-large");
    let bound = usize::try_from(MANIFEST_BYTES_MAX).unwrap();
    let exact = vec![b'#'; bound];
    write(&folder.join("exact").join("pack.toml"), &exact);
    write(
        &folder.join("over").join("pack.toml"),
        vec![b'#'; bound + 1],
    );
    let discovery = discover_packs(&places(None, Some(&folder)), &[]);
    assert_eq!(discovery.project, [found(folder.join("exact"), &exact)]);
    assert_eq!(
        discovery.problems,
        [DiscoveryProblem::TooLarge {
            place: PackPlace::Project,
            path: folder.join("over").join("pack.toml"),
            limit: MANIFEST_BYTES_MAX,
        }]
    );
    remove(&root);
}

/// The places of the repository: the calc and the std pack in the product place (calc since
/// package CALC-N2, in the byte order of the folder names) and `acme.relay8` in the example
/// project's place.
#[test]
fn the_repository_s_places_hold_the_std_pack_and_the_example_s_pack() {
    let project = project_pack_place(&example_project());
    let discovery = discover_packs(&places(Some(&product_place()), Some(&project)), &[]);
    assert_eq!(discovery.problems, []);
    assert_eq!(
        discovery
            .product
            .iter()
            .map(|pack| pack.folder.clone())
            .collect::<Vec<_>>(),
        [product_place().join("calc"), product_place().join("std")]
    );
    assert_eq!(
        discovery
            .project
            .iter()
            .map(|pack| pack.manifest.path.clone())
            .collect::<Vec<_>>(),
        [project.join("acme.relay8").join("pack.toml")]
    );
    assert_eq!(
        discovery.project[0].manifest.bytes,
        hbs_bench::fixtures::TEXT_MANIFEST_RELAY8.as_bytes()
    );
}

/// The user place holds `<id>\<version>\` (contract change S3-CS, design 4): each version
/// folder of a pinned id with a manifest is a pack, in the byte order of the id folder and
/// then of the version folder; a version folder of a pinned id without one is `ManifestMissing`
/// (an install says so, as in the product place) and a folder of unknown version (review C4);
/// a version folder of an id the project does not pin is one `NotPinned` and its manifest is not
/// read (fix round); a file in the place or in an id folder, and an empty id folder, are no pack
/// and no problem; a manifest in an id folder itself is not read (it is not `<id>\<version>`).
/// Slips: one level read (the id folder taken as a pack), the version folder name read as a
/// version (here a name that is no version), a missing manifest dropped or its folder left out
/// of the unknown ones, an unpinned pack's manifest read.
#[test]
fn the_user_place_holds_a_version_folder_per_pinned_pack() {
    let (root, folder) = scratch("files-discover-user");
    let user = folder.join("사용자 자리");
    write(&user.join("demo").join("0.2.0").join("pack.toml"), "b");
    write(&user.join("demo").join("0.1.0").join("pack.toml"), "a");
    write(&user.join("demo").join("pack.toml"), "no pack");
    write(&user.join("demo").join("notes.txt"), "no pack");
    write(&user.join("acme.x").join("판 하나").join("pack.toml"), "c");
    make(&user.join("acme.x").join("빈 판"));
    write(&user.join("other").join("1.0.0").join("pack.toml"), "d");
    make(&user.join("empty"));
    write(&user.join("readme.txt"), "no pack");
    let discovery = discover_packs(&user_place(&user), &pins(&["demo", "acme.x"]));
    assert_eq!(
        discovery,
        Discovery {
            product: Vec::new(),
            user: vec![
                found(user.join("acme.x").join("판 하나"), b"c"),
                found(user.join("demo").join("0.1.0"), b"a"),
                found(user.join("demo").join("0.2.0"), b"b"),
            ],
            project: Vec::new(),
            user_unknown: vec![(type_name("acme.x"), user.join("acme.x").join("빈 판"))],
            problems: vec![
                DiscoveryProblem::ManifestMissing {
                    place: PackPlace::User,
                    folder: user.join("acme.x").join("빈 판"),
                },
                DiscoveryProblem::NotPinned {
                    place: PackPlace::User,
                    path: user.join("other").join("1.0.0"),
                },
            ],
        }
    );
    remove(&root);
}

/// A user place that is not there holds no pack and is no problem, with or without a pin: it
/// is the place of a PC where no user pack was installed (the references of stages 1 and 2 are
/// that PC's answer). A product place that is not there stays `Unreadable`. Slips: the absent
/// user place said unreadable (a line on every PC without user packs), the absent folder of a
/// pinned id said unknown, or an absent product place said empty.
#[test]
fn an_absent_user_place_is_empty_and_an_absent_product_place_is_unreadable() {
    let (root, folder) = scratch("files-discover-user-absent");
    let gone = folder.join("없는 사용자 자리");
    for pinned in [pins(&[]), pins(&["demo"])] {
        assert_eq!(
            discover_packs(&user_place(&gone), &pinned),
            Discovery {
                product: Vec::new(),
                user: Vec::new(),
                project: Vec::new(),
                user_unknown: Vec::new(),
                problems: Vec::new(),
            }
        );
    }
    let discovery = discover_packs(
        &PackPlaces {
            product: Some(gone.clone()),
            user: Some(gone.clone()),
            project: None,
        },
        &[],
    );
    assert!(
        matches!(
            discovery.problems.as_slice(),
            [DiscoveryProblem::Unreadable { place: PackPlace::Product, path, .. }] if *path == gone
        ),
        "{:?}",
        discovery.problems
    );
    remove(&root);
}

/// The bound of the user place counts the version folders of the pinned ids, all of them
/// together, and nothing else: at the bound every pinned pack is found, whatever the place holds
/// of an id the project does not pin; one pinned version folder more is `TooMany`, no pack of
/// the place and no other problem of it, and every pinned id's version unknown (fail-closed).
/// Slips: the unpinned folders counted (review F3), the cut packs given, the pins left fitting
/// the other places' packs.
#[test]
fn the_bound_of_the_user_place_counts_the_pinned_version_folders() {
    let (root, folder) = scratch("files-discover-user-many");
    for index in 0..PLACE_PACKS_MAX {
        let id = if index % 2 == 0 { "a" } else { "b" };
        write(
            &folder
                .join(id)
                .join(format!("0.{index}.0"))
                .join("pack.toml"),
            "",
        );
    }
    make(&folder.join("z").join("1.0.0"));
    let pinned = pins(&["a", "b", "c"]);
    let at_bound = discover_packs(&user_place(&folder), &pinned);
    assert_eq!(at_bound.user.len(), PLACE_PACKS_MAX);
    assert_eq!(at_bound.user_unknown, []);
    assert_eq!(
        at_bound.problems,
        [DiscoveryProblem::NotPinned {
            place: PackPlace::User,
            path: folder.join("z").join("1.0.0"),
        }]
    );
    make(&folder.join("c").join("1.0.0"));
    let over = discover_packs(&user_place(&folder), &pinned);
    assert_eq!(over.user, []);
    assert_eq!(
        over.problems,
        [DiscoveryProblem::TooMany {
            place: PackPlace::User,
            limit: PLACE_PACKS_MAX
        }]
    );
    assert_eq!(
        over.user_unknown,
        [
            (type_name("a"), folder.join("a")),
            (type_name("b"), folder.join("b")),
            (type_name("c"), folder.join("c")),
        ]
    );
    remove(&root);
}

/// The folder of a pinned id is found by the id, so no number of entries the project does not
/// pin hides it or cuts it (review F3): with as many of them as the bound (unpinned id folders
/// and their version folders counted together) each is one `NotPinned` in path order; with one
/// more they are one `NotPinnedTooMany` and none of them is named, and the pinned pack is found
/// all the same. Slips: the pinned pack lost behind many unpinned folders, a line per unpinned
/// folder past the bound (review F4), the listing collected whole before the bound.
#[test]
fn many_unpinned_entries_do_not_hide_a_pinned_pack() {
    let (root, folder) = scratch("files-discover-user-unpinned");
    write(&folder.join("beta").join("1.0.0").join("pack.toml"), "beta");
    let unpinned = PLACE_PACKS_MAX / 2;
    for index in 0..unpinned {
        make(&folder.join(format!("u{index:03}")).join("1.0.0"));
    }
    let pinned = pins(&["beta"]);
    let beta = found(folder.join("beta").join("1.0.0"), b"beta");
    let at_bound = discover_packs(&user_place(&folder), &pinned);
    assert_eq!(at_bound.user, std::slice::from_ref(&beta));
    let named: Vec<DiscoveryProblem> = (0..unpinned)
        .map(|index| DiscoveryProblem::NotPinned {
            place: PackPlace::User,
            path: folder.join(format!("u{index:03}")).join("1.0.0"),
        })
        .collect();
    assert_eq!(at_bound.problems, named);
    make(&folder.join("u000").join("2.0.0"));
    let over = discover_packs(&user_place(&folder), &pinned);
    assert_eq!(over.user, [beta]);
    assert_eq!(over.user_unknown, []);
    assert_eq!(
        over.problems,
        [DiscoveryProblem::NotPinnedTooMany {
            place: PackPlace::User,
            limit: PLACE_PACKS_MAX
        }]
    );
    remove(&root);
}

/// A folder spelled otherwise than the pin (`Beta` for the pin `beta`: names tell letter case
/// apart, ADR 0032 H, `hbs_schema` names) is not the pinned id's folder, also where the system
/// finds it by the other spelling: it is one `NotPinned` per version folder and its manifest is
/// not read. Slips: a folder found by a lookup that ignores letter case taken as the pinned one
/// (a pack under a name the project does not pin), or named both as found and as not pinned.
#[test]
fn a_folder_spelled_otherwise_than_the_pin_is_not_pinned() {
    let (root, folder) = scratch("files-discover-user-case");
    write(&folder.join("Beta").join("1.0.0").join("pack.toml"), "beta");
    let discovery = discover_packs(&user_place(&folder), &pins(&["beta"]));
    assert_eq!(
        discovery,
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
            user_unknown: Vec::new(),
            problems: vec![DiscoveryProblem::NotPinned {
                place: PackPlace::User,
                path: folder.join("Beta").join("1.0.0"),
            }],
        }
    );
    remove(&root);
}

/// A version folder of a pinned id whose manifest cannot be taken is of unknown version (review
/// C4), whatever the reason: no `pack.toml`, a `pack.toml` that is a folder, one over the byte
/// bound. Each is its problem, and the folders with a manifest are packs as before. Slips: such
/// a folder left out of the candidates silently (the pin would choose among the others).
#[test]
fn a_pinned_version_folder_without_a_manifest_to_read_is_of_unknown_version() {
    let (root, folder) = scratch("files-discover-user-unknown");
    write(&folder.join("demo").join("0.1.0").join("pack.toml"), "a");
    make(&folder.join("demo").join("0.2.0"));
    make(&folder.join("demo").join("0.3.0").join("pack.toml"));
    let bound = usize::try_from(MANIFEST_BYTES_MAX).unwrap();
    write(
        &folder.join("demo").join("0.4.0").join("pack.toml"),
        vec![b'#'; bound + 1],
    );
    let discovery = discover_packs(&user_place(&folder), &pins(&["demo"]));
    assert_eq!(
        discovery.user,
        [found(folder.join("demo").join("0.1.0"), b"a")]
    );
    let demo = |version: &str| (type_name("demo"), folder.join("demo").join(version));
    assert_eq!(
        discovery.user_unknown,
        [demo("0.2.0"), demo("0.3.0"), demo("0.4.0")]
    );
    assert_eq!(
        discovery.problems,
        [
            DiscoveryProblem::ManifestMissing {
                place: PackPlace::User,
                folder: folder.join("demo").join("0.2.0"),
            },
            DiscoveryProblem::ManifestMissing {
                place: PackPlace::User,
                folder: folder.join("demo").join("0.3.0"),
            },
            DiscoveryProblem::TooLarge {
                place: PackPlace::User,
                path: folder.join("demo").join("0.4.0").join("pack.toml"),
                limit: MANIFEST_BYTES_MAX,
            },
        ]
    );
    remove(&root);
}
