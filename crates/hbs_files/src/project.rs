//! The project a test file belongs to: the nearest folder above it that holds `hbstudio.toml`
//! (design 2), and the place of the project's packs (design 4).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::input::InputError;

/// The file name of a project file.
pub const PROJECT_FILE: &str = "hbstudio.toml";

/// The folders below a project folder that hold its packs.
const PROJECT_PACKS: [&str; 2] = [".hbstudio", "packs"];

/// The project folder of `start`: the first folder, from the folder of `start` towards the
/// root of the path as given, that holds a file named `hbstudio.toml`. `Ok(None)` is a value:
/// there is no project, so there is no project pack place and no pin.
///
/// The walk follows the path as written: it is not made absolute, normalized or resolved, so
/// a relative `start` is walked up to its first segment. A folder entry of that name that is
/// not a file does not make a project. A failure other than "not found" while looking is
/// [`InputError::Read`] with the path looked at. It reads no environment and no setting.
pub fn find_project(start: &Path) -> Result<Option<PathBuf>, InputError> {
    let mut folder = start.parent();
    while let Some(at) = folder {
        let candidate = at.join(PROJECT_FILE);
        match fs::metadata(&candidate) {
            Ok(found) if found.is_file() => return Ok(Some(at.to_path_buf())),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                return Err(InputError::Read {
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
