//! What the executable gives the assembly (`hbstudio.md` 49.2, 49.3, 49.20; S2-CG plan 7.4).

use hbs_workspace::{AppFolders, FolderError, PackPlaceInputs};

/// The inputs of one start: the app folders of the running user, or why they are not known
/// (`hbs_workspace.md` 27.7), and from contract row c2 the pack places the registry supply
/// reads (`hbs_workspace.md` 27.30). The fields are private (plan G-14): no caller's struct
/// literal breaks when a row adds one.
///
/// Tests give scratch folders. The executable gives the folders of the known-folder call and
/// the product pack place beside it, which reach it through `hbs_workspace` (plan OD-43;
/// `AppPlaces`). Nothing here reads a command line or an environment variable (ST-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInputs {
    folders: Result<AppFolders, FolderError>,
    packs: Option<PackPlaceInputs>,
    engine: Option<hbs_station::EnginePlace>,
}

impl AppInputs {
    /// The inputs over `folders`, without pack places. An `Err` is not refused: the assembly
    /// still opens its window and shows the problem there (49.3).
    pub fn new(folders: Result<AppFolders, FolderError>) -> AppInputs {
        AppInputs {
            folders,
            packs: None,
            engine: None,
        }
    }

    /// The same inputs with the pack places `places` (contract row c2, 49.20): the assembly
    /// then makes the registry supply over them and the analysis of the open documents. A
    /// second call replaces the places of the first.
    pub fn with_pack_places(self, places: PackPlaceInputs) -> AppInputs {
        AppInputs {
            packs: Some(places),
            ..self
        }
    }

    /// The engine of this installation. A second call replaces the first.
    pub fn with_engine(mut self, place: hbs_station::EnginePlace) -> Self {
        self.engine = Some(place);
        self
    }
    pub fn engine(&self) -> Option<&hbs_station::EnginePlace> {
        self.engine.as_ref()
    }

    /// The app folders, or why they are not known, as given.
    pub fn folders(&self) -> &Result<AppFolders, FolderError> {
        &self.folders
    }

    /// The pack places, as given; `None` when the inputs name none (49.20).
    pub fn pack_places(&self) -> Option<&PackPlaceInputs> {
        self.packs.as_ref()
    }
}
