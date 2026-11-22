//! `discover_packs` (`hbs_files.md` 19) over scratch folders with Hangul and spaces in their
//! path (WU-4): the product and the project place, a product-place folder without a manifest
//! (a problem) against a project-place one (not a pack), files and folders that are not packs,
//! the byte order of the folder names, the bounds on folders and manifest bytes, places that
//! cannot be read, and one folder given as both places, each problem with the place it was met
//! in. A folder name other than the manifest's `id` is not discovery's: the manifest is not
//! read as TOML here (the loader's case, `registry_load`). The user place (contract change
//! S3-CS): its two levels `<id>\<version>\`, a version folder without a manifest (a problem),
//! a user place that is not there (no problem), and the bound over its version folders. A link
//! is not made here: a junction needs a Win32 call this crate's tests do not have (the unit test
//! of `discover.rs` holds the rule of the entry kinds; the package report says what is open).

use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;
use hbs_files::fixtures::{example_project, product_place};
use hbs_files::{
    Discovery, DiscoveryProblem, FoundPack, InputFile, MANIFEST_BYTES_MAX, PLACE_PACKS_MAX,
    PackPlaces, digest, discover_packs, project_pack_place,
};

use crate::support::{make, remove, scratch, write};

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

    let discovery = discover_packs(&places(Some(&product), Some(&project)));
    assert_eq!(
        discovery,
        Discovery {
            product: vec![
                found(product.join("std"), b"id = \"other\"\n"),
                found(product.join("깨진 팩"), b"\xFF not toml"),
            ],
            user: Vec::new(),
            project: vec![found(project.join("acme"), b"id = \"acme\"\n")],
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
    let discovery = discover_packs(&places(None, Some(&folder)));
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
    let discovery = discover_packs(&places(Some(&folder), Some(&folder)));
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
    let discovery = discover_packs(&places(Some(&gone), Some(&gone)));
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
        discover_packs(&places(None, None)),
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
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
    let discovery = discover_packs(&places(Some(&folder), Some(&folder)));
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
    let at_bound = discover_packs(&places(None, Some(&folder)));
    assert_eq!(at_bound.project.len(), PLACE_PACKS_MAX);
    assert_eq!(at_bound.problems, []);
    make(&folder.join("pack 256"));
    let over = discover_packs(&places(Some(&folder), Some(&folder)));
    assert_eq!(
        over,
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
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
    let discovery = discover_packs(&places(None, Some(&folder)));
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

/// The places of the repository: the std pack in the product place and `acme.relay8`
/// in the example project's place.
#[test]
fn the_repository_s_places_hold_the_std_pack_and_the_example_s_pack() {
    let project = project_pack_place(&example_project());
    let discovery = discover_packs(&places(Some(&product_place()), Some(&project)));
    assert_eq!(discovery.problems, []);
    assert_eq!(
        discovery
            .product
            .iter()
            .map(|pack| pack.folder.clone())
            .collect::<Vec<_>>(),
        [product_place().join("std")]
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
/// folder with a manifest is a pack, in the byte order of the id folder and then of the version
/// folder; a version folder without one is `ManifestMissing` (an install says so, as in the
/// product place); a file in the place or in an id folder, and an empty id folder, are no pack
/// and no problem; a manifest in an id folder itself is not read (it is not `<id>\<version>`).
/// Slips: one level read (the id folder taken as a pack), the version folder name read as a
/// version (here a name that is no version), a missing manifest dropped.
#[test]
fn the_user_place_holds_a_version_folder_per_pack() {
    let (root, folder) = scratch("files-discover-user");
    let user = folder.join("사용자 자리");
    write(&user.join("demo").join("0.2.0").join("pack.toml"), "b");
    write(&user.join("demo").join("0.1.0").join("pack.toml"), "a");
    write(&user.join("demo").join("pack.toml"), "no pack");
    write(&user.join("demo").join("notes.txt"), "no pack");
    write(&user.join("acme.x").join("판 하나").join("pack.toml"), "c");
    make(&user.join("acme.x").join("빈 판"));
    make(&user.join("empty"));
    write(&user.join("readme.txt"), "no pack");
    let discovery = discover_packs(&user_place(&user));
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
            problems: vec![DiscoveryProblem::ManifestMissing {
                place: PackPlace::User,
                folder: user.join("acme.x").join("빈 판"),
            }],
        }
    );
    remove(&root);
}

/// A user place that is not there holds no pack and is no problem: it is the place of a PC
/// where no user pack was installed (the references of stages 1 and 2 are that PC's answer).
/// A product place that is not there stays `Unreadable`. Slips: the absent user place said
/// unreadable (a line on every PC without user packs), or an absent product place said empty.
#[test]
fn an_absent_user_place_is_empty_and_an_absent_product_place_is_unreadable() {
    let (root, folder) = scratch("files-discover-user-absent");
    let gone = folder.join("없는 사용자 자리");
    assert_eq!(
        discover_packs(&user_place(&gone)),
        Discovery {
            product: Vec::new(),
            user: Vec::new(),
            project: Vec::new(),
            problems: Vec::new(),
        }
    );
    let discovery = discover_packs(&PackPlaces {
        product: Some(gone.clone()),
        user: Some(gone.clone()),
        project: None,
    });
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

/// The bound of a place counts the user place's version folders, all ids together: at the
/// bound every pack is found, one more is `TooMany` and no pack of the place.
#[test]
fn the_bound_of_the_user_place_counts_its_version_folders() {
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
    let at_bound = discover_packs(&user_place(&folder));
    assert_eq!(at_bound.user.len(), PLACE_PACKS_MAX);
    assert_eq!(at_bound.problems, []);
    make(&folder.join("c").join("1.0.0"));
    let over = discover_packs(&user_place(&folder));
    assert_eq!(over.user, []);
    assert_eq!(
        over.problems,
        [DiscoveryProblem::TooMany {
            place: PackPlace::User,
            limit: PLACE_PACKS_MAX
        }]
    );
    remove(&root);
}
