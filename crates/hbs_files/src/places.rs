//! The places of the app (`hbs_files.md` 30, plan OD-43 (a)): the roaming and the local
//! `hbstudio\` folder, from the Windows known-folder call, the user pack place in the local one
//! (contract change S3-CS, S3-C plan OD-12 (a)), and the product pack place beside the
//! executable. One function for both executables (`hbs.exe`, `hbstudio.exe`), so the two read
//! the same places.
//!
//! Nothing is created: the writer that needs a folder makes it. No environment variable is
//! read and no other folder stands in when the call fails: the failure is the answer, with the
//! folder asked for and the system's code and text.

use std::path::{Path, PathBuf};

/// The app's folder under the roaming and the local known folder.
pub const APP_FOLDER: &str = "hbstudio";

/// The product pack place, beside the executable (`<install>\packs\`, design 4).
pub const PRODUCT_PACKS: &str = "packs";

/// The shipped pack templates, beside the executable (`<install>\templates\`, package
/// UXR-W3H): the folder `hbs.exe` places a template from (`pack.manage`'s `template`) and the
/// app lists them from.
pub const PRODUCT_TEMPLATES: &str = "templates";

/// The user pack place, in the local `hbstudio\` folder (`%LOCALAPPDATA%\hbstudio\packs\`,
/// design 4; ADR 0032 H).
pub const USER_PACKS: &str = "packs";

/// A known folder of Windows the app asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KnownFolder {
    /// `FOLDERID_RoamingAppData`.
    RoamingAppData,
    /// `FOLDERID_LocalAppData`.
    LocalAppData,
}

/// The two `hbstudio\` folders: under the roaming known folder (the settings) and under the
/// local one (the UI state, the AI workspace, the user pack place), `quality-rules.md` ST-6.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppFolders {
    pub roaming: PathBuf,
    pub local: PathBuf,
    /// `<local>\packs`: the user pack place (`PackPlaces::user`). Formed, not looked at.
    pub user_packs: PathBuf,
}

/// Why the app folders are not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppFolderError {
    /// The known-folder call failed for `folder`: its result code (an `HRESULT`) and the
    /// system's text for it, as the system gives it (not a contract).
    Call {
        folder: KnownFolder,
        code: i32,
        detail: String,
    },
    /// This system has no known-folder call (it is not Windows, `quality-rules.md` WU-8).
    NoCall { folder: KnownFolder },
}

/// The places of the app for one executable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPlaces {
    /// Both folders, or why they are not known. The roaming folder is asked for first; when it
    /// fails, that is the answer.
    pub folders: Result<AppFolders, AppFolderError>,
    /// `packs` beside the executable. Formed, not looked at.
    pub product_packs: PathBuf,
    /// `templates` beside the executable ([`PRODUCT_TEMPLATES`]). Formed, not looked at.
    pub templates: PathBuf,
}

/// The places of the app for `executable`, the path of the running executable
/// (`std::env::current_exe`): the two `hbstudio\` folders from the known-folder call with the
/// user pack place in the local one, and the product pack place beside it. Nothing is created or read on disk besides what the call
/// itself does.
pub fn app_places(executable: &Path) -> AppPlaces {
    places_with(executable, &known_folder)
}

/// The engine beside the running executable (`hbs_cli.md` 4): only a path construction,
/// independent of the known-folder call. The caller supplies the executable's full path.
pub fn engine_path(executable: &Path) -> PathBuf {
    executable.with_file_name("hbs.exe")
}

/// [`app_places`] with the known folders given by `known`.
fn places_with(
    executable: &Path,
    known: &dyn Fn(KnownFolder) -> Result<PathBuf, AppFolderError>,
) -> AppPlaces {
    let folders = known(KnownFolder::RoamingAppData).and_then(|roaming| {
        let local = known(KnownFolder::LocalAppData)?.join(APP_FOLDER);
        Ok(AppFolders {
            roaming: roaming.join(APP_FOLDER),
            user_packs: local.join(USER_PACKS),
            local,
        })
    });
    AppPlaces {
        folders,
        product_packs: executable.with_file_name(PRODUCT_PACKS),
        templates: executable.with_file_name(PRODUCT_TEMPLATES),
    }
}

/// The path of a known folder, from `SHGetKnownFolderPath` with no flag: the folder is not
/// created, and a folder that is not there is the call's failure.
#[cfg(windows)]
fn known_folder(folder: KnownFolder) -> Result<PathBuf, AppFolderError> {
    use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, FOLDERID_RoamingAppData};
    let id = match folder {
        KnownFolder::RoamingAppData => &FOLDERID_RoamingAppData,
        KnownFolder::LocalAppData => &FOLDERID_LocalAppData,
    };
    known_folder_path(folder, id)
}

/// The path of the known folder `id`, which is `folder`'s.
#[cfg(windows)]
fn known_folder_path(
    folder: KnownFolder,
    id: &windows::core::GUID,
) -> Result<PathBuf, AppFolderError> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};

    // SAFETY: `id` points to a GUID for the whole call; no token is given (the current user).
    let path = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.map_err(|error| {
        AppFolderError::Call {
            folder,
            code: error.code().0,
            detail: error.message(),
        }
    })?;
    // SAFETY: the call succeeded, so `path` is a NUL-terminated wide string it allocated; it is
    // read once here, before it is freed.
    let wide = OsString::from_wide(unsafe { path.as_wide() });
    // SAFETY: the string was allocated by the call with the COM allocator and is freed once.
    unsafe { CoTaskMemFree(Some(path.0.cast_const().cast())) };
    Ok(PathBuf::from(wide))
}

/// Not Windows: there is no known-folder call.
#[cfg(not(windows))]
fn known_folder(folder: KnownFolder) -> Result<PathBuf, AppFolderError> {
    Err(AppFolderError::NoCall { folder })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    use super::{AppFolderError, AppFolders, AppPlaces, KnownFolder, places_with};

    /// A failure of the call as a hand-made value (the code is `E_FAIL`).
    fn failed(folder: KnownFolder) -> AppFolderError {
        AppFolderError::Call {
            folder,
            code: -2_147_467_259,
            detail: "failed".to_owned(),
        }
    }

    /// The places with known folders that answer from `answer`, and the folders asked for.
    fn places_from(
        answer: &dyn Fn(KnownFolder) -> Result<PathBuf, AppFolderError>,
    ) -> (AppPlaces, Vec<KnownFolder>) {
        let asked = RefCell::new(Vec::new());
        let places = places_with(Path::new(r"C:\EXAMPLE\install\hbs.exe"), &|folder| {
            asked.borrow_mut().push(folder);
            answer(folder)
        });
        (places, asked.into_inner())
    }

    #[test]
    fn the_folders_are_hbstudio_under_each_known_folder() {
        let (places, asked) = places_from(&|folder| {
            Ok(PathBuf::from(match folder {
                KnownFolder::RoamingAppData => r"C:\EXAMPLE\Roaming",
                KnownFolder::LocalAppData => r"C:\EXAMPLE\Local",
            }))
        });
        assert_eq!(
            places,
            AppPlaces {
                folders: Ok(AppFolders {
                    roaming: PathBuf::from(r"C:\EXAMPLE\Roaming\hbstudio"),
                    local: PathBuf::from(r"C:\EXAMPLE\Local\hbstudio"),
                    user_packs: PathBuf::from(r"C:\EXAMPLE\Local\hbstudio\packs"),
                }),
                product_packs: PathBuf::from(r"C:\EXAMPLE\install\packs"),
                templates: PathBuf::from(r"C:\EXAMPLE\install\templates"),
            }
        );
        assert_eq!(
            asked,
            [KnownFolder::RoamingAppData, KnownFolder::LocalAppData]
        );
    }

    /// A failed call is the answer, with its folder: no other folder stands in, the local
    /// folder is not asked for after the roaming one failed, and the product place is still
    /// formed.
    #[test]
    fn a_failed_call_is_the_answer_and_the_product_place_stays() {
        let (places, asked) = places_from(&|folder| Err(failed(folder)));
        assert_eq!(places.folders, Err(failed(KnownFolder::RoamingAppData)));
        assert_eq!(asked, [KnownFolder::RoamingAppData]);
        assert_eq!(
            places.product_packs,
            PathBuf::from(r"C:\EXAMPLE\install\packs")
        );

        let (places, asked) = places_from(&|folder| match folder {
            KnownFolder::RoamingAppData => Ok(PathBuf::from(r"C:\EXAMPLE\Roaming")),
            KnownFolder::LocalAppData => Err(failed(folder)),
        });
        assert_eq!(places.folders, Err(failed(KnownFolder::LocalAppData)));
        assert_eq!(
            asked,
            [KnownFolder::RoamingAppData, KnownFolder::LocalAppData]
        );
    }

    /// The real call with a folder id Windows does not know fails, and the failure carries the
    /// folder, a failure code and the system's text.
    #[cfg(windows)]
    #[test]
    fn the_call_for_an_unknown_folder_id_is_its_failure() {
        let unknown = windows::core::GUID::from_u128(0x0bad_f01d_0000_4000_8000_0000_0000_0001);
        let Err(AppFolderError::Call {
            folder,
            code,
            detail,
        }) = super::known_folder_path(KnownFolder::LocalAppData, &unknown)
        else {
            panic!("an unknown folder id gave a path");
        };
        assert_eq!(folder, KnownFolder::LocalAppData);
        assert!(code < 0, "a failure code has its high bit set: {code:#x}");
        assert!(!detail.is_empty());
    }
}
