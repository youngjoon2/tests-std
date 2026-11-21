//! `AppInputs` (`hbstudio.md` 49.2).

use std::path::Path;
use std::sync::Arc;

use hbs_workspace::{AppFolders, FolderError, KnownFolder, PackPlaceInputs};
use hbstudio::AppInputs;

/// Catches inputs that drop, replace or refuse the folders, or that turn a failed known-folder
/// call into folders.
#[test]
fn app_inputs_keep_the_folders_or_the_error_as_given() {
    let folders = AppFolders {
        roaming: Arc::from(Path::new(r"C:\hbs-fixture\roaming")),
        local: Arc::from(Path::new(r"C:\hbs-fixture\local")),
    };
    let inputs = AppInputs::new(Ok(folders.clone()));
    assert_eq!(inputs.folders(), &Ok(folders));
    let error = FolderError::Unavailable {
        folder: KnownFolder::LocalAppData,
        os_code: 5,
        message: "EXAMPLE".to_owned(),
    };
    let inputs = AppInputs::new(Err(error.clone()));
    assert_eq!(inputs.folders(), &Err(error));
    assert_eq!(inputs.clone(), inputs);
}

/// Catches inputs that drop or replace the pack places, that invent places when none were
/// given, or whose places change the folders (contract row c2, `hbstudio.md` 49.20).
#[test]
fn app_inputs_keep_the_pack_places_as_given() {
    let folders = AppFolders {
        roaming: Arc::from(Path::new(r"C:\hbs-fixture\roaming")),
        local: Arc::from(Path::new(r"C:\hbs-fixture\local")),
    };
    let inputs = AppInputs::new(Ok(folders.clone()));
    assert_eq!(inputs.pack_places(), None);
    let places = PackPlaceInputs::new(Arc::from(Path::new(r"C:\hbs-fixture\packs")));
    let with = inputs.clone().with_pack_places(places.clone());
    assert_eq!(with.pack_places(), Some(&places));
    assert_eq!(with.folders(), &Ok(folders));
    assert_ne!(with, inputs);
    let other = PackPlaceInputs::new(Arc::from(Path::new(r"C:\hbs-fixture\다른 팩")));
    let again = with.with_pack_places(other.clone());
    assert_eq!(again.pack_places(), Some(&other));
}
