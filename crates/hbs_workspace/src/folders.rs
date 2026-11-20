//! The two `hbstudio\` folders of the app (contract 27; ST-6): settings in the roaming one, the
//! UI state in the local one.

use std::path::Path;
use std::sync::Arc;

/// The roaming and the local `hbstudio\` folder. A plain value: the assembly passes what the
/// known-folder call of `hbs_files` gave (S2-CG plan OD-43), tests pass scratch folders. The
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
    /// The known-folder call failed with this system code.
    Unavailable { os_code: i32 },
}
