//! What the executable gives the assembly (`hbstudio.md` 49.2, 49.3, 49.20; S2-CG plan 7.4).

use hbs_workspace::{AppFolders, FolderError, PackPlaceInputs};
use std::path::PathBuf;

/// The independent roots supplied to a conversation. Resolving these paths
/// neither starts a server nor creates a workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationPlaces {
    pub knowledge_executable: PathBuf,
    /// The AI operation server (contract 59, 6.1): beside the installed engine, as the
    /// knowledge server is. When the file is not there the conversation opens with the
    /// knowledge server only and its operations are `쓸 수 없음(조작 서버 없음 {경로})`.
    pub operate_executable: PathBuf,
    pub conversations: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversationPlaceError {
    UnknownInstallation,
    AppFolders(FolderError),
    RelativeLocalFolder(PathBuf),
}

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

    /// Contract 49. Product binaries share one installation. Conversation
    /// copies and knowledge snapshots share only their per-conversation parent.
    pub fn conversation_places(&self) -> Result<ConversationPlaces, ConversationPlaceError> {
        let engine = self
            .engine()
            .ok_or(ConversationPlaceError::UnknownInstallation)?;
        let folders = self
            .folders()
            .as_ref()
            .map_err(|error| ConversationPlaceError::AppFolders(error.clone()))?;
        if !folders.local.is_absolute() {
            return Err(ConversationPlaceError::RelativeLocalFolder(
                folders.local.to_path_buf(),
            ));
        }
        Ok(ConversationPlaces {
            knowledge_executable: engine.path().with_file_name("hbs_knowledge_mcp.exe"),
            operate_executable: engine.path().with_file_name("hbs_control_mcp.exe"),
            conversations: folders.local.join("conversations"),
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_station::EnginePlace;
    use std::{path::Path, sync::Arc};

    /// Catches the operation server placed anywhere but beside the installed engine, or a
    /// conversation place without it (contract 59, 6.1).
    #[test]
    fn the_knowledge_server_follows_the_installed_engine_and_copies_follow_local_app_data() {
        let folders = AppFolders {
            local: Path::new(r"C:\EXAMPLE\Local\hbstudio").into(),
            roaming: Path::new(r"C:\EXAMPLE\Roaming\hbstudio").into(),
        };
        let engine = EnginePlace::new(Arc::<Path>::from(Path::new(
            r"C:\EXAMPLE\Product With Spaces\hbs.exe",
        )))
        .unwrap();
        let inputs = AppInputs::new(Ok(folders.clone()));
        assert_eq!(
            inputs.conversation_places(),
            Err(ConversationPlaceError::UnknownInstallation)
        );
        let expected = ConversationPlaces {
            knowledge_executable: PathBuf::from(
                r"C:\EXAMPLE\Product With Spaces\hbs_knowledge_mcp.exe",
            ),
            operate_executable: PathBuf::from(
                r"C:\EXAMPLE\Product With Spaces\hbs_control_mcp.exe",
            ),
            conversations: PathBuf::from(r"C:\EXAMPLE\Local\hbstudio\conversations"),
        };
        assert_eq!(
            inputs.with_engine(engine.clone()).conversation_places(),
            Ok(expected)
        );
        let missing = AppInputs::new(Err(FolderError::NoCall)).with_engine(engine.clone());
        assert_eq!(
            missing.conversation_places(),
            Err(ConversationPlaceError::AppFolders(FolderError::NoCall))
        );
        let relative = AppInputs::new(Ok(AppFolders {
            local: Path::new("relative").into(),
            ..folders
        }))
        .with_engine(engine);
        assert_eq!(
            relative.conversation_places(),
            Err(ConversationPlaceError::RelativeLocalFolder(
                "relative".into()
            ))
        );
    }
}
