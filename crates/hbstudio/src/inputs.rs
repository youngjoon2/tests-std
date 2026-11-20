//! What the executable gives the assembly (`hbstudio.md` 49.2, 49.3; S2-CG plan 7.4).

use hbs_workspace::{AppFolders, FolderError};

/// The inputs of one start: the app folders of the running user, or why they are not known
/// (`hbs_workspace.md` 27.7). The fields are private (plan G-14): contract row c2 adds the
/// pack places with `AppInputs::with_pack_places`, and no caller's struct literal breaks.
///
/// Tests give scratch folders. The executable gives the folders of the known-folder call,
/// which reaches it through `hbs_workspace` (plan OD-43). Nothing here reads a command line or
/// an environment variable (ST-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInputs {
    folders: Result<AppFolders, FolderError>,
}

impl AppInputs {
    /// The inputs over `folders`. An `Err` is not refused: the assembly still opens its window
    /// and shows the problem there (49.3).
    pub fn new(folders: Result<AppFolders, FolderError>) -> AppInputs {
        AppInputs { folders }
    }

    /// The app folders, or why they are not known, as given.
    pub fn folders(&self) -> &Result<AppFolders, FolderError> {
        &self.folders
    }
}
