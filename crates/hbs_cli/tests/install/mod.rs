//! The install layout beside `hbs.exe` (OD-7, `hbs_cli.md` 4).

use std::path::{Path, PathBuf};

use hbs_cli::Install;

use crate::support::{in_repository, repository};

#[test]
fn the_simulator_host_and_the_std_type_files_sit_beside_the_executable() {
    let folder = Path::new(r"C:\설치 폴더\hbs 1");
    let install = Install::beside(&folder.join("hbs.exe"));
    assert_eq!(install.sim_host(), folder.join("hbs-sim.exe"));
    assert_eq!(
        install.type_files(),
        [folder
            .join("packs")
            .join("std")
            .join("types")
            .join("supply.type.toml")]
    );
}

/// The product pack place of contract 50 (`hbs_cli.md` 20.4): the folder `packs` beside the
/// executable, the folder the std pack of the layout sits in. The slips it catches: another
/// folder name, a place below `std`, and a place that is not the parent of the type files.
#[test]
fn the_product_pack_place_is_the_packs_folder_beside_the_executable() {
    let folder = Path::new(r"C:\설치 폴더\hbs 1");
    let install = Install::beside(&folder.join("hbs.exe"));
    assert_eq!(install.packs(), folder.join("packs"));
    for file in install.type_files() {
        assert!(
            file.starts_with(install.packs().join("std")),
            "{}",
            file.display()
        );
    }
    assert_eq!(
        Install::beside(Path::new("hbs.exe")).packs(),
        Path::new("packs")
    );
}

#[test]
fn the_layout_follows_the_executable_and_nothing_else() {
    let one = Install::beside(Path::new(r"C:\a\hbs.exe"));
    let two = Install::beside(Path::new(r"D:\b\c\hbs.exe"));
    assert_ne!(one, two);
    assert_eq!(two.sim_host(), Path::new(r"D:\b\c\hbs-sim.exe"));
    // The paths are formed, not looked up: a file name without a folder gives paths without
    // one, and whoever reads or launches them reports what is missing.
    let bare = Install::beside(Path::new("hbs.exe"));
    assert_eq!(bare.sim_host(), Path::new("hbs-sim.exe"));
    assert_eq!(
        bare.type_files(),
        [PathBuf::from("packs")
            .join("std")
            .join("types")
            .join("supply.type.toml")]
    );
}

#[test]
fn the_repository_holds_the_std_pack_in_the_layout_the_install_expects() {
    // A test installs `hbs.exe` with `packs\std\` beside it (ACC-1.6). The layout names files
    // that the repository has at the same relative place.
    let install = Install::beside(&repository().join("hbs.exe"));
    assert_eq!(
        install.type_files(),
        [in_repository("packs/std/types/supply.type.toml")]
    );
    for file in install.type_files() {
        assert!(file.is_file(), "{} is missing", file.display());
    }
}
