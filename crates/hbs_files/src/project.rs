//! The project a test file belongs to: the nearest folder above it that holds `hbstudio.toml`
//! (design 2), and the place of the project's packs (design 4).

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// The file name of a project file.
pub const PROJECT_FILE: &str = "hbstudio.toml";

/// The folders below a project folder that hold its packs.
const PROJECT_PACKS: [&str; 2] = [".hbstudio", "packs"];

/// Why the project of a path could not be looked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindProjectError {
    /// The path is not absolute ([`Path::is_absolute`]): the folders above it would depend on
    /// the current folder of the process. Nothing was looked at.
    NotAbsolute,
    /// The path holds a `..` segment: a folder above it in the text need not be the folder
    /// above it on disk. Nothing was looked at.
    ParentSegment,
    /// Looking at `path` failed with something other than "not found". `detail` is the
    /// system's message, kept as written.
    Read { path: PathBuf, detail: String },
}

/// The project folder of `start`: the first folder, from the folder of `start` towards the
/// root, that holds a file named `hbstudio.toml`. `Ok(None)` is a value: there is no project,
/// so there is no project pack place and no pin.
///
/// `start` must be an absolute path without a `..` segment; the caller makes it so (contract
/// 50). Otherwise the answer would depend on the current folder or on how the path is
/// written, so it is refused before anything is looked at: [`FindProjectError::NotAbsolute`],
/// [`FindProjectError::ParentSegment`]. The path is not otherwise changed (no normalization,
/// no letter case change, no link resolution), and the walk is bounded by its segments. A
/// folder entry of that name that is not a file does not make a project. A failure other than
/// "not found" while looking is [`FindProjectError::Read`] with the path looked at. It reads
/// no environment and no setting.
pub fn find_project(start: &Path) -> Result<Option<PathBuf>, FindProjectError> {
    if !start.is_absolute() {
        return Err(FindProjectError::NotAbsolute);
    }
    if start
        .components()
        .any(|component| component == Component::ParentDir)
    {
        return Err(FindProjectError::ParentSegment);
    }
    let mut folder = start.parent();
    while let Some(at) = folder {
        let candidate = at.join(PROJECT_FILE);
        match fs::metadata(&candidate) {
            Ok(found) if found.is_file() => return Ok(Some(at.to_path_buf())),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                return Err(FindProjectError::Read {
                    path: candidate,
                    detail: error.to_string(),
                });
            }
        }
        folder = at.parent();
    }
    Ok(None)
}

/// The pack place of the project in `project`: `<project>\.hbstudio\packs` (design 4). The
/// path is formed, never looked up.
pub fn project_pack_place(project: &Path) -> PathBuf {
    PROJECT_PACKS
        .iter()
        .fold(project.to_path_buf(), |path, segment| path.join(segment))
}

/// The run store's parent folder: `<P>/.hbstudio/runs`, where P is the found project folder,
/// or the opened folder when project discovery succeeded with no project. Both inputs are
/// absolute folders. Discovery errors must be reported by the caller, not passed as None.
/// No path is inspected or created here (`hbs_files.md` 38).
pub fn run_folder_place(opened_folder: &Path, project: Option<&Path>) -> PathBuf {
    let parent = match project {
        Some(project) => project,
        None => opened_folder,
    };
    parent.join(".hbstudio").join("runs")
}
