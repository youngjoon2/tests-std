//! The paths an AI operation gives (contract 59, 3's paths and 4.4): a project path stays in
//! the open project, and no path reaches into the conversation folders' root, judged by the
//! final path the OS resolves (links, junctions and short names resolved; for a path not there
//! yet, its nearest existing ancestor's). `open_folder` takes a recent folder only. The checks
//! that read the disk run on the background executor ([`check`]).
use super::Words;
use hbs_schema::language::StatusWord;
use std::path::{Component, Path, PathBuf};

/// How an argument names a path (3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PathKind {
    /// A project path: names joined with `/` from the open project's root.
    Project,
    /// An absolute path (a folder outside the project the table allows).
    Absolute,
    /// A project path or an absolute path.
    Either,
}

/// One path argument as the operation gave it.
#[derive(Clone, Debug)]
pub(super) struct PathArg {
    pub(super) kind: PathKind,
    pub(super) given: String,
}

/// What the background check needs: the open project's root, the conversation folders' root,
/// and for `open_folder` the recent folders.
#[derive(Clone, Debug)]
pub(super) struct PathRules {
    pub(super) project: Option<PathBuf>,
    pub(super) conversations: Option<PathBuf>,
    pub(super) recent: Option<Vec<PathBuf>>,
}

/// `{word} {path}` in both languages: a reason of 4.4 with the path as the operation gave it.
pub(super) fn with_path(word: StatusWord, path: &str) -> Words {
    let phrase = word.phrase();
    Words {
        en: format!("{} {path}", phrase.english),
        ko: format!("{} {path}", phrase.korean),
    }
}

/// `경로를 확인하지 못함 {path}: {시스템의 글}`, the system's text the same in both.
fn not_checked(path: &str, system: &str) -> Words {
    not_checked_in(path, [system, system])
}

/// `경로를 확인하지 못함 {path}: {글}` with the text of each language.
fn not_checked_in(path: &str, [english, korean]: [&str; 2]) -> Words {
    let phrase = StatusWord::CouldNotCheckThePath.phrase();
    Words {
        en: format!("{} {path}: {english}", phrase.english),
        ko: format!("{} {path}: {korean}", phrase.korean),
    }
}

/// The project path `given` under `root`, or `프로젝트 밖의 경로 {path}`: a project path is plain
/// names joined with `/`, without a drive, a root, `\`, `..`, `.` or an empty name.
pub(super) fn project_path(root: &Path, given: &str) -> Result<PathBuf, Words> {
    let outside = || with_path(StatusWord::PathOutsideTheProject, given);
    if given.is_empty() || given.contains('\\') || given.contains(':') {
        return Err(outside());
    }
    let mut path = root.to_path_buf();
    for name in given.split('/') {
        if name.is_empty() || name == "." || name == ".." {
            return Err(outside());
        }
        path.push(name);
    }
    Ok(path)
}

/// The path an argument names: a project path under the project's root, an absolute path as
/// given.
fn named(arg: &PathArg, project: Option<&Path>) -> Result<PathBuf, Words> {
    let absolute = Path::new(&arg.given).is_absolute();
    match (arg.kind, absolute) {
        (PathKind::Absolute | PathKind::Either, true) => Ok(PathBuf::from(&arg.given)),
        (PathKind::Absolute, false) => Err(not_checked_in(
            &arg.given,
            ["Not an absolute path", "절대 경로가 아님"],
        )),
        (PathKind::Project | PathKind::Either, _) => match project {
            Some(root) => project_path(root, &arg.given),
            None => Err(with_path(StatusWord::PathOutsideTheProject, &arg.given)),
        },
    }
}

/// The final path of `path`: the OS's for the nearest existing ancestor (itself when it is
/// there), with the names after it as they are.
fn final_path(path: &Path) -> std::io::Result<PathBuf> {
    let mut rest = Vec::new();
    let mut at = path;
    loop {
        match std::fs::canonicalize(at) {
            Ok(mut resolved) => {
                for name in rest.iter().rev() {
                    resolved.push(name);
                }
                return Ok(resolved);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let (Some(parent), Some(name)) = (at.parent(), at.file_name()) else {
                    return Err(error);
                };
                rest.push(name.to_owned());
                at = parent;
            }
            Err(error) => return Err(error),
        }
    }
}

/// The names of a final path, without its verbatim prefix and case-folded, for a comparison
/// without case (Windows names, 4.4).
fn folded(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|c| match c {
            Component::Prefix(prefix) => Some(match prefix.kind() {
                std::path::Prefix::VerbatimDisk(d) | std::path::Prefix::Disk(d) => {
                    format!("{}:", char::from(d).to_ascii_lowercase())
                }
                std::path::Prefix::VerbatimUNC(server, share)
                | std::path::Prefix::UNC(server, share) => format!(
                    r"\\{}\{}",
                    server.to_string_lossy().to_lowercase(),
                    share.to_string_lossy().to_lowercase()
                ),
                _ => prefix.as_os_str().to_string_lossy().to_lowercase(),
            }),
            Component::RootDir => None,
            Component::Normal(name) => Some(name.to_string_lossy().to_lowercase()),
            Component::CurDir | Component::ParentDir => None,
        })
        .collect()
}

fn inside(path: &[String], root: &[String]) -> bool {
    path.len() >= root.len() && path[..root.len()] == *root
}

fn system_text(error: &std::io::Error) -> String {
    format!("{:?}", error.kind())
}

/// Checks `args` under `rules` (4.4) and gives the path each names, in their order: the joined
/// path of a project path, the absolute path as given. Reads the disk: run it in the background.
pub(super) fn check(args: &[PathArg], rules: &PathRules) -> Result<Vec<PathBuf>, Words> {
    let root =
        match &rules.conversations {
            Some(conversations) => Some(folded(&final_path(conversations).map_err(|e| {
                not_checked(&conversations.display().to_string(), &system_text(&e))
            })?)),
            None => None,
        };
    let mut paths = Vec::new();
    for arg in args {
        let path = named(arg, rules.project.as_deref())?;
        let resolved = final_path(&path).map_err(|e| not_checked(&arg.given, &system_text(&e)))?;
        let names = folded(&resolved);
        if root.as_ref().is_some_and(|root| inside(&names, root)) {
            return Err(with_path(
                StatusWord::PathInsideAConversationFolder,
                &arg.given,
            ));
        }
        if let Some(recent) = &rules.recent {
            let known = recent
                .iter()
                .any(|folder| final_path(folder).is_ok_and(|resolved| folded(&resolved) == names));
            if !known {
                return Err(with_path(StatusWord::NotARecentFolder, &arg.given));
            }
        }
        paths.push(path);
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a project path that leaves the project (`..`, a drive, a root, `\`, an empty or
    /// `.` name) taken, and a nested plain name refused.
    #[test]
    fn a_project_path_is_plain_names_inside_the_project() {
        let root = Path::new(r"C:\EXAMPLE\example");
        assert_eq!(
            project_path(root, "tests/old.hbt"),
            Ok(root.join("tests").join("old.hbt"))
        );
        for given in [
            "../outside.hbt",
            "tests/../../x.hbt",
            r"C:\EXAMPLE\x.hbt",
            "C:x.hbt",
            r"tests\old.hbt",
            "/root.hbt",
            "tests//old.hbt",
            "./old.hbt",
            "",
        ] {
            assert_eq!(
                project_path(root, given),
                Err(with_path(StatusWord::PathOutsideTheProject, given)),
                "{given}"
            );
        }
    }

    /// Catches a comparison that minds the case or the verbatim prefix, and a path beside the
    /// root taken for one inside it.
    #[test]
    fn inside_compares_names_without_case() {
        let root = folded(Path::new(r"\\?\C:\Example\Conversations"));
        assert!(inside(
            &folded(Path::new(
                r"c:\example\conversations\session-1-1\edits\a.csv"
            )),
            &root
        ));
        assert!(!inside(
            &folded(Path::new(r"C:\Example\Conversations-2\a.csv")),
            &root
        ));
        assert!(!inside(&folded(Path::new(r"C:\Example")), &root));
    }
}
