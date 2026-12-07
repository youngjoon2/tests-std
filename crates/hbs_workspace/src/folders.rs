//! The two `hbstudio\` folders of the app (contract 27; ST-6): settings in the roaming one, the
//! UI state in the local one; and the places of the app for the running executable, passed on
//! from `hbs_files` (S2-CG plan OD-43 (a), decisions 21 item 1; `hbs_workspace.md` 27.27).

use std::path::Path;
use std::sync::Arc;

use hbs_files::{AppFolderError, KnownFolder};

/// The roaming and the local `hbstudio\` folder. A plain value: the assembly passes what the
/// known-folder call of `hbs_files` gave ([`app_places`]), tests pass scratch folders. The
/// paths are private values (AGENTS 4): they are never logged or put into fixtures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppFolders {
    /// Where `settings.toml` is.
    pub roaming: Arc<Path>,
    /// Where `ui-state.json` is.
    pub local: Arc<Path>,
}

/// Why the app folders are not known.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FolderError {
    /// The known-folder call for `folder` failed: its result code (an `HRESULT`) and the
    /// system's text for that code, as the system gives it (not a contract). The values of
    /// `hbs_files::AppFolderError::Call`; `folder` and `message` were added by package S2-G3b
    /// (S2-CG decisions 22, `hbs_workspace.md` 27.27).
    Unavailable {
        folder: KnownFolder,
        os_code: i32,
        message: String,
    },
    /// This system has no known-folder call: it is not Windows (`quality-rules.md` WU-8).
    /// Contract change of package S2-G3b (`hbs_workspace.md` 27.27).
    NoCall,
}

/// The places of the app for one executable: the two app folders, or why they are not known,
/// and the product pack place beside the executable (`hbs_workspace.md` 27.27).
///
/// `#[non_exhaustive]`: a later contract row may add a place (the user pack place, S2-CG plan
/// 4.2 `PackPlaceInputs`) without breaking a reader. Only [`app_places`] makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AppPlaces {
    /// The roaming and the local `hbstudio\` folder. Neither is created here or checked to be
    /// there: the settings write and the UI state save make the one they write into (27.27).
    pub folders: Result<AppFolders, FolderError>,
    /// `packs` beside the executable. Formed from the path, not looked at.
    pub product_packs: Arc<Path>,
    /// `templates` beside the executable: the pack templates the bench setup wizard lists
    /// (package UXR-W3H). Formed from the path, not looked at.
    pub templates: Arc<Path>,
    /// The user pack place supplied by the known-folder call.
    pub user_packs: Result<Arc<Path>, FolderError>,
    /// The engine installed beside this executable.
    pub engine: Arc<Path>,
    /// The result of the machine store's single product root rule.
    pub machine_root: Result<crate::StoreRoot, crate::StoreError>,
}

/// The places of the app for `executable`, the path of the running executable
/// (`std::env::current_exe`): `hbs_files::app_places` passed on, the one function `hbs.exe`
/// and `hbstudio.exe` both use (OD-43 (a)). This crate makes no known-folder call of its own.
/// Nothing is created; the call is made once at the start and its value kept.
pub fn app_places(executable: &Path) -> AppPlaces {
    places_of(hbs_files::app_places(executable), executable)
}

/// The value of this crate for the places `hbs_files` gave. A failed known-folder call keeps
/// the folder it asked for, its system code and the system's text for the code (27.27).
fn places_of(places: hbs_files::AppPlaces, executable: &Path) -> AppPlaces {
    let machine_root = hbs_machine_store::read::product_root(places.folders.as_ref());
    let user_packs = places
        .folders
        .as_ref()
        .map(|f| Arc::from(f.user_packs.as_path()))
        .map_err(|e| folder_error(e.clone()));
    AppPlaces {
        folders: places
            .folders
            .map(|folders| AppFolders {
                roaming: Arc::from(folders.roaming),
                local: Arc::from(folders.local),
            })
            .map_err(folder_error),
        engine: Arc::from(hbs_files::engine_path(executable)),
        user_packs,
        machine_root,
        product_packs: Arc::from(places.product_packs),
        templates: Arc::from(places.templates),
    }
}

fn folder_error(error: AppFolderError) -> FolderError {
    match error {
        AppFolderError::Call {
            folder,
            code,
            detail,
        } => FolderError::Unavailable {
            folder,
            os_code: code,
            message: detail,
        },
        AppFolderError::NoCall { .. } => FolderError::NoCall,
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use hbs_files::{AppFolderError, KnownFolder};

    use super::{AppFolders, FolderError, places_of};

    fn places(folders: Result<hbs_files::AppFolders, AppFolderError>) -> hbs_files::AppPlaces {
        hbs_files::AppPlaces {
            folders,
            product_packs: PathBuf::from(r"C:\EXAMPLE\설치 폴더\packs"),
            templates: PathBuf::from(r"C:\EXAMPLE\설치 폴더\templates"),
        }
    }

    /// The folders and the product pack place are the ones `hbs_files` gave, unchanged.
    #[test]
    fn the_places_are_passed_on() {
        let given = places(Ok(hbs_files::AppFolders {
            roaming: PathBuf::from(r"C:\EXAMPLE\Roaming\hbstudio"),
            local: PathBuf::from(r"C:\EXAMPLE\Local\hbstudio"),
            user_packs: PathBuf::from(r"C:\EXAMPLE\Local\hbstudio\packs"),
        }));
        let passed = places_of(given, Path::new(r"C:\EXAMPLE\studio.exe"));
        assert_eq!(passed.engine.as_ref(), Path::new(r"C:\EXAMPLE\hbs.exe"));
        assert_eq!(
            passed.user_packs.as_deref(),
            Ok(Path::new(r"C:\EXAMPLE\Local\hbstudio\packs"))
        );
        assert_eq!(
            passed.machine_root.as_ref().unwrap().as_path(),
            Path::new(r"C:\EXAMPLE\Local\hbstudio\station")
        );
        assert_eq!(
            passed.folders,
            Ok(AppFolders {
                roaming: Arc::from(Path::new(r"C:\EXAMPLE\Roaming\hbstudio")),
                local: Arc::from(Path::new(r"C:\EXAMPLE\Local\hbstudio")),
            })
        );
        assert_eq!(
            &*passed.product_packs,
            Path::new(r"C:\EXAMPLE\설치 폴더\packs")
        );
    }

    /// A failed call keeps the folder it asked for, its code and the system's text, for either
    /// folder; a system without the call is `NoCall`. The product pack place is there in both
    /// cases.
    #[test]
    fn a_failed_call_keeps_its_folder_code_and_text() {
        for (folder, detail) in [
            (KnownFolder::RoamingAppData, "EXAMPLE 로밍 폴더의 글"),
            (KnownFolder::LocalAppData, "EXAMPLE 로컬 폴더의 글"),
        ] {
            let passed = places_of(
                places(Err(AppFolderError::Call {
                    folder,
                    code: -2_147_024_894,
                    detail: detail.to_owned(),
                })),
                Path::new(r"C:\EXAMPLE\studio.exe"),
            );
            assert_eq!(
                passed.folders,
                Err(FolderError::Unavailable {
                    folder,
                    os_code: -2_147_024_894,
                    message: detail.to_owned(),
                })
            );
            assert_eq!(
                &*passed.product_packs,
                Path::new(r"C:\EXAMPLE\설치 폴더\packs")
            );
            let passed = places_of(
                places(Err(AppFolderError::NoCall { folder })),
                Path::new(r"C:\EXAMPLE\studio.exe"),
            );
            assert_eq!(passed.folders, Err(FolderError::NoCall));
        }
    }
}
