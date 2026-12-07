//! `app_places` (`hbs_files.md` 30): the two `hbstudio\` folders from the known-folder call on
//! this system, the user pack place in the local one (contract change S3-CS), and the product
//! pack place beside the executable. The real folders are only
//! looked at for their form; no path of this PC is written into a value or a message here
//! (AGENTS 4): every assertion that sees one has a fixed message and prints no value, also when
//! it fails (the stage-wide review's private-1). The answer for a failed call is tested inside
//! the crate (`src/places.rs`), where the call can be replaced.

use std::path::{Component, Path, PathBuf};

use hbs_files::{APP_FOLDER, AppFolders, PRODUCT_PACKS, PRODUCT_TEMPLATES, USER_PACKS, app_places};

/// The known folders of the user running the test, read once. The failure of the call names
/// its folder and code and the system's text, never a path.
fn folders() -> AppFolders {
    match app_places(Path::new(r"C:\EXAMPLE\install\hbs.exe")).folders {
        Ok(folders) => folders,
        Err(error) => panic!("the known-folder call failed: {error:?}"),
    }
}

/// The two are not one folder, and each is `hbstudio` in an absolute folder that is there,
/// written without `.` or `..`; the user pack place is `packs` in the local one. Each check has
/// a fixed message and prints no value.
fn assert_form(folders: &AppFolders) {
    let AppFolders {
        roaming,
        local,
        user_packs,
    } = folders;
    assert!(roaming != local, "two folders");
    assert!(
        *user_packs == local.join(USER_PACKS),
        "the user pack place is packs in the local folder"
    );
    for folder in [roaming, local] {
        assert!(folder.is_absolute(), "an absolute folder");
        assert!(
            folder.file_name().and_then(|name| name.to_str()) == Some(APP_FOLDER),
            "the hbstudio folder"
        );
        assert!(
            folder
                .components()
                .all(|part| !matches!(part, Component::CurDir | Component::ParentDir)),
            "a plain path"
        );
        let Some(known) = folder.parent() else {
            panic!("an app folder has a parent");
        };
        assert!(known.is_dir(), "the known folder is there");
    }
}

#[test]
fn the_app_folders_are_hbstudio_in_the_roaming_and_the_local_known_folder() {
    assert_form(&folders());
    assert_eq!(APP_FOLDER, "hbstudio");
    assert_eq!(USER_PACKS, "packs");
}

/// The checks of the real folders print no path when they fail (AGENTS 4; the stage-wide
/// review's private-1): each is run on invented folders that break it, and what it says holds
/// none of their path. Catches a check that prints its values, such as `assert_ne!` of the two
/// folders or `assert_eq!` of a folder's name.
#[test]
fn a_failed_check_of_the_app_folders_prints_no_path() {
    let invented = |roaming: &str, local: &str| AppFolders {
        roaming: PathBuf::from(roaming),
        local: PathBuf::from(local),
        user_packs: PathBuf::from(local).join("packs"),
    };
    let cases = [
        (
            invented(r"C:\EXAMPLE0001\hbstudio", r"C:\EXAMPLE0001\hbstudio"),
            "two folders",
        ),
        (
            invented(r"EXAMPLE0001\a\hbstudio", r"EXAMPLE0001\b\hbstudio"),
            "an absolute folder",
        ),
        (
            invented(r"C:\EXAMPLE0001\a\other", r"C:\EXAMPLE0001\b\hbstudio"),
            "the hbstudio folder",
        ),
        (
            invented(
                r"C:\EXAMPLE0001\a\..\hbstudio",
                r"C:\EXAMPLE0001\b\hbstudio",
            ),
            "a plain path",
        ),
        (
            invented(r"C:\EXAMPLE0001\a\hbstudio", r"C:\EXAMPLE0001\b\hbstudio"),
            "the known folder is there",
        ),
        (
            AppFolders {
                user_packs: PathBuf::from(r"C:\EXAMPLE0001\b\packs"),
                ..invented(r"C:\EXAMPLE0001\a\hbstudio", r"C:\EXAMPLE0001\b\hbstudio")
            },
            "the user pack place is packs in the local folder",
        ),
    ];
    for (folders, check) in cases {
        let Err(failure) = std::panic::catch_unwind(|| assert_form(&folders)) else {
            panic!("invented folders passed the checks: {check}");
        };
        let said = match (
            failure.downcast_ref::<String>(),
            failure.downcast_ref::<&str>(),
        ) {
            (Some(said), _) => said.as_str(),
            (None, Some(said)) => said,
            (None, None) => panic!("a check said nothing: {check}"),
        };
        assert_eq!(said, check);
        assert!(!said.contains("EXAMPLE0001"), "{check}");
    }
}

/// The call creates nothing: whether each `hbstudio` folder is there is the same before and
/// after it, and the same each time it is asked.
#[test]
fn asking_for_the_places_creates_no_folder() {
    let first = folders();
    let there = (first.roaming.exists(), first.local.exists());
    let again = folders();
    assert!(again == first, "the same folders each time");
    assert!(
        (again.roaming.exists(), again.local.exists()) == there,
        "no folder was made"
    );
}

/// The product pack place is `packs` beside the executable, formed from the path as given
/// (a folder with Hangul and a space too), and nothing is looked at for it.
#[test]
fn the_product_pack_place_is_packs_beside_the_executable() {
    for (executable, packs) in [
        (r"C:\EXAMPLE\install\hbs.exe", r"C:\EXAMPLE\install\packs"),
        (
            r"C:\EXAMPLE\설치 폴더\hbstudio.exe",
            r"C:\EXAMPLE\설치 폴더\packs",
        ),
    ] {
        assert_eq!(
            app_places(Path::new(executable)).product_packs,
            PathBuf::from(packs)
        );
    }
    assert_eq!(PRODUCT_PACKS, "packs");
}

/// Package UXR-W3H: the shipped templates are `templates` beside the executable, the folder
/// both executables read, formed from the path as given. Catches the folder formed beside the
/// pack place or under it.
#[test]
fn the_templates_are_beside_the_executable() {
    for (executable, templates) in [
        (
            r"C:\EXAMPLE\install\hbs.exe",
            r"C:\EXAMPLE\install\templates",
        ),
        (
            r"C:\EXAMPLE\설치 폴더\hbstudio.exe",
            r"C:\EXAMPLE\설치 폴더\templates",
        ),
    ] {
        assert_eq!(
            app_places(Path::new(executable)).templates,
            PathBuf::from(templates)
        );
    }
    assert_eq!(PRODUCT_TEMPLATES, "templates");
}

fn value<T: Clone + std::fmt::Debug + PartialEq + Eq>() {}
fn copied<T: Copy + std::hash::Hash>() {}

/// The surface of 30: the types are plain data with public members (every member named, so a
/// lost one does not compile), and the function and constants have their listed shape.
#[test]
fn the_places_have_their_listed_shape() {
    use hbs_files::{AppFolderError, AppPlaces, KnownFolder};
    value::<AppPlaces>();
    value::<AppFolders>();
    value::<AppFolderError>();
    value::<KnownFolder>();
    copied::<KnownFolder>();
    let _: fn(&Path) -> AppPlaces = app_places;
    let _: (&str, &str, &str) = (APP_FOLDER, PRODUCT_PACKS, PRODUCT_TEMPLATES);
    let places = AppPlaces {
        folders: Err(AppFolderError::Call {
            folder: KnownFolder::RoamingAppData,
            code: -1,
            detail: String::new(),
        }),
        product_packs: PathBuf::new(),
        templates: PathBuf::new(),
    };
    let AppPlaces {
        folders,
        product_packs: _,
        templates: _,
    } = places;
    match folders {
        Ok(AppFolders {
            roaming: _,
            local: _,
            user_packs: _,
        }) => panic!("made as an error"),
        Err(AppFolderError::Call {
            folder,
            code: _,
            detail: _,
        })
        | Err(AppFolderError::NoCall { folder }) => {
            assert_eq!(folder, KnownFolder::RoamingAppData);
        }
    }
    assert_ne!(KnownFolder::RoamingAppData, KnownFolder::LocalAppData);
}
