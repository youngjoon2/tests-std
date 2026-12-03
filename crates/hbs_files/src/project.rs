//! The project a test file belongs to: the nearest folder above it that holds `hbstudio.toml`
//! (design 2), and the place of the project's packs (design 4).

// The folders below a project folder that hold its packs: the ones the next step of a pack
// refusal names (`hbs_schema::next_step`, package PKG-HINT-G), so the place formed here and the
// place those words write are one.
use hbs_schema::next_step::PROJECT_PACKS;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// The file name of a project file.
pub const PROJECT_FILE: &str = "hbstudio.toml";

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

/// The path of `path` from `root` when `path` names something below the folder `root`: the
/// names of `path` after those of `root`, as `path` writes them. Both are absolute paths of a
/// local drive or a share; the names are compared without letter case, and a verbatim prefix
/// (`\\?\C:\`, `\\?\UNC\`) is the same drive or share as its plain spelling (Windows names), so a
/// final name the system gives a handle is placed as the path it was asked by. Nothing is
/// looked at on disk: a link, a junction or a short name in one spelling and not in the other
/// is another place. `None` for `root` itself, for a path outside it, for a relative path or one
/// of another kind of prefix, and for a path of either with a `..` segment (its text need not
/// say where it is; a `.` segment is none, `Path::components`). The words of an AI operation
/// name a place in the open project by this path (contract 59, 7; judgment J84).
pub fn relative_in(root: &Path, path: &Path) -> Option<PathBuf> {
    let root = named(root)?;
    let path_names = named(path)?;
    if root.0 != path_names.0 || path_names.1.len() <= root.1.len() {
        return None;
    }
    let same = root
        .1
        .iter()
        .zip(&path_names.1)
        .all(|(a, b)| same_name(a, b));
    same.then(|| path_names.1[root.1.len()..].iter().collect())
}

/// The drive or share of an absolute path (its letter case folded) and its names, or `None` for
/// a path that is not absolute on a drive or a share, or that has a `..` segment.
fn named(path: &Path) -> Option<(String, Vec<&std::ffi::OsStr>)> {
    use std::path::Prefix;
    let mut components = path.components();
    let place = match components.next()? {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
                format!("{}:", char::from(letter).to_ascii_lowercase())
            }
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => format!(
                r"\\{}\{}",
                server.to_str()?.to_lowercase(),
                share.to_str()?.to_lowercase()
            ),
            _ => return None,
        },
        _ => return None,
    };
    if components.next()? != Component::RootDir {
        return None;
    }
    let mut names = Vec::new();
    for component in components {
        match component {
            Component::Normal(name) => names.push(name),
            _ => return None,
        }
    }
    Some((place, names))
}

/// Two names of a folder are the same without letter case; a name that is not Unicode only as
/// it is written.
fn same_name(a: &std::ffi::OsStr, b: &std::ffi::OsStr) -> bool {
    match (a.to_str(), b.to_str()) {
        (Some(a), Some(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => a == b,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a path beside the root (`project-2`) or above it taken for one inside, letter
    /// case or the verbatim prefix minded, the root itself given a path, a `..` segment that
    /// leaves the root taken by its text, another drive taken, and the remainder written in
    /// the root's letter case instead of the path's.
    #[cfg(windows)]
    #[test]
    fn a_path_below_the_root_is_named_from_it_and_any_other_is_not() {
        let root = Path::new(r"C:\EXAMPLE\Project");
        let inside = |path: &str| relative_in(root, Path::new(path));
        assert_eq!(
            inside(r"C:\EXAMPLE\Project\tests\A.hbt"),
            Some(PathBuf::from(r"tests\A.hbt"))
        );
        assert_eq!(
            inside(r"\\?\c:\example\PROJECT\.hbstudio\runs\r1\run.jsonl"),
            Some(PathBuf::from(r".hbstudio\runs\r1\run.jsonl"))
        );
        assert_eq!(
            relative_in(
                Path::new(r"\\?\C:\EXAMPLE\Project"),
                Path::new(r"C:\EXAMPLE\Project\a")
            ),
            Some(PathBuf::from("a"))
        );
        for outside in [
            r"C:\EXAMPLE\Project",
            r"C:\EXAMPLE\Project-2\a.hbt",
            r"C:\EXAMPLE\hbstudio.toml",
            r"C:\EXAMPLE\.hbstudio\runs\r1\run.jsonl",
            r"C:\EXAMPLE\Project\..\other\a.hbt",
            r"D:\EXAMPLE\Project\a.hbt",
            r"\\192.0.2.1\share\EXAMPLE\Project\a.hbt",
            r"\\.\COM1",
            r"tests\a.hbt",
            r"C:EXAMPLE\Project\a.hbt",
        ] {
            assert_eq!(inside(outside), None, "{outside}");
        }
        assert_eq!(
            relative_in(
                Path::new(r"\\?\UNC\192.0.2.1\Share\Project"),
                Path::new(r"\\192.0.2.1\share\project\a.hbt")
            ),
            Some(PathBuf::from("a.hbt"))
        );
    }
}
