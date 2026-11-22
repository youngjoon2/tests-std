//! The install layout beside `hbs.exe` (OD-7, `hbs_cli.md` 4): the simulator host and the
//! product pack place. Which type files a run loads is the registry's (the pack manifests of
//! that place, 20.4); the fixed list of stage-1 type files went in S2-N16b.

use std::path::Path;

use hbs_cli::Install;
use hbs_files::PRODUCT_PACKS;
use hbs_files::fixtures::product_place;

#[test]
fn the_simulator_host_and_the_product_pack_place_sit_beside_the_executable() {
    let folder = Path::new(r"C:\설치 폴더\hbs 1");
    let install = Install::beside(&folder.join("hbs.exe"));
    assert_eq!(install.sim_host(), folder.join("hbs-sim.exe"));
    assert_eq!(install.packs(), folder.join("packs"));
}

/// The product pack place of contract 50 (`hbs_cli.md` 20.4): the folder `packs` beside the
/// executable. The slips it catches: another folder name, a place below `std`.
#[test]
fn the_product_pack_place_is_the_packs_folder_beside_the_executable() {
    let folder = Path::new(r"C:\설치 폴더\hbs 1");
    let install = Install::beside(&folder.join("hbs.exe"));
    assert_eq!(install.packs(), folder.join("packs"));
    assert_eq!(
        Install::beside(Path::new("hbs.exe")).packs(),
        Path::new("packs")
    );
}

/// One product pack place for the two executables (package S2-C3 row i3, request 11):
/// `Install::packs` is the place `hbs_files::app_places` forms beside the same executable, so
/// `hbs.exe` and `hbstudio.exe` installed side by side read one place. The slip it catches: the
/// two spellings drifting apart (another folder name, another folder). `app_places` asks
/// Windows for the app folders as well; nothing is read on disk and nothing is created.
#[test]
fn the_product_pack_place_is_the_one_the_app_places_of_hbs_files_form() {
    for executable in [
        Path::new(r"C:\설치 폴더\hbs 1\hbs.exe"),
        Path::new(r"D:\b\hbs.exe"),
        Path::new("hbs.exe"),
    ] {
        assert_eq!(
            Install::beside(executable).packs(),
            hbs_files::app_places(executable).product_packs,
            "{}",
            executable.display()
        );
    }
}

#[test]
fn the_layout_follows_the_executable_and_nothing_else() {
    let one = Install::beside(Path::new(r"C:\a\hbs.exe"));
    let two = Install::beside(Path::new(r"D:\b\c\hbs.exe"));
    assert_ne!(one, two);
    assert_eq!(two.sim_host(), Path::new(r"D:\b\c\hbs-sim.exe"));
    assert_eq!(two.packs(), Path::new(r"D:\b\c\packs"));
    // The paths are formed, not looked up: a file name without a folder gives paths without
    // one, and whoever reads or launches them reports what is missing.
    let bare = Install::beside(Path::new("hbs.exe"));
    assert_eq!(bare.sim_host(), Path::new("hbs-sim.exe"));
    assert_eq!(bare.packs(), Path::new("packs"));
}

/// The tests install the product place they take from `hbs_files::fixtures::product_place()`
/// (plan W-5) as the `packs` folder of a layout: it is a folder named as the install names its
/// place, and it holds the std pack, a folder with its manifest and the type files the
/// manifest lists. The slips it catches: a product place of the tests that an install could not
/// be, and a std pack without its manifest (its types would be no part of the registry).
#[test]
fn the_product_place_of_the_tests_holds_the_std_pack_in_the_layout_the_install_expects() {
    let place = product_place();
    assert_eq!(place.file_name().unwrap(), PRODUCT_PACKS);
    let install = Install::beside(&place.with_file_name("hbs.exe"));
    assert_eq!(install.packs(), place);
    let std = install.packs().join("std");
    assert!(std.join("pack.toml").is_file(), "{}", std.display());
    for name in ["supply", "relay", "debugger", "console", "can", "raw"] {
        let file = std.join("types").join(format!("{name}.type.toml"));
        assert!(file.is_file(), "{} is missing", file.display());
    }
}

/// The user pack place (contract change S3-CS, `hbs_cli.md` 4): `beside` gives none, so a load
/// on that layout reads no user place and the registry says so; `with_user_packs` gives the one
/// place and changes nothing else of the layout. The slips it catches: a user place formed
/// beside the executable (a place that is not the user's), the product place or the simulator
/// host moved by it, a place other than the one given.
#[test]
fn the_user_pack_place_is_the_one_given_and_beside_gives_none() {
    let folder = Path::new(r"C:\설치 폴더\hbs 1");
    let beside = Install::beside(&folder.join("hbs.exe"));
    assert_eq!(beside.user_packs(), None);
    let user = Path::new(r"C:\EXAMPLE\사용자 자리\packs");
    let given = beside.clone().with_user_packs(user.to_path_buf());
    assert_eq!(given.user_packs(), Some(user));
    assert_eq!(given.packs(), beside.packs());
    assert_eq!(given.sim_host(), beside.sim_host());
}
