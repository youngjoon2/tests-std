//! `AppInputs` (`hbstudio.md` 49.2).

use std::path::Path;
use std::sync::Arc;

use hbs_workspace::{AppFolders, FolderError, KnownFolder};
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
