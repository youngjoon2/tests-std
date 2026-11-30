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
                // A dangling link is an existing entry with an unresolved destination.
                match std::fs::symlink_metadata(at) {
                    Ok(_) => return Err(error),
                    Err(missing) if missing.kind() == std::io::ErrorKind::NotFound => {}
                    Err(other) => return Err(other),
                }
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

/// The OS's own text of `error` (its message, as the system writes it).
fn system_text(error: &std::io::Error) -> String {
    error.to_string()
}

/// Judgment C1 (4.4 (a)): a path on another host (`\\server\share`, `\\?\UNC\…`) or a device
/// path (`\\.\…`, a verbatim path that is no local drive's) is refused as written, before any
/// final path is asked for: nothing connects to another host before the person's answer.
fn remote(path: &Path) -> bool {
    match path.components().next() {
        Some(Component::Prefix(prefix)) => !matches!(
            prefix.kind(),
            std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
        ),
        _ => false,
    }
}

/// `원격 경로를 받지 않음 {path}` with the path as given.
fn remote_refused(given: &str) -> Words {
    super::render(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Remote paths are not accepted {given}",
            "원격 경로를 받지 않음 {given}"
        )
    })
}

/// Checks `args` under `rules` (4.4) and gives the path each names, in their order: the joined
/// path of a project path, the absolute path as given. Reads the disk: run it in the background.
/// A failure to check names the argument as given (never the conversation folders' own path).
pub(super) fn check(args: &[PathArg], rules: &PathRules) -> Result<Vec<PathBuf>, Words> {
    check_with(args, rules, final_path)
}

fn check_with(
    args: &[PathArg],
    rules: &PathRules,
    final_path: impl Fn(&Path) -> std::io::Result<PathBuf>,
) -> Result<Vec<PathBuf>, Words> {
    let root = rules.conversations.as_ref().map(|c| final_path(c));
    let mut paths = Vec::new();
    for arg in args {
        let path = named(arg, rules.project.as_deref())?;
        if remote(&path) {
            return Err(remote_refused(&arg.given));
        }
        let root = match &root {
            Some(Ok(root)) => Some(folded(root)),
            Some(Err(e)) => return Err(not_checked(&arg.given, &system_text(e))),
            None => None,
        };
        let resolved = final_path(&path).map_err(|e| not_checked(&arg.given, &system_text(&e)))?;
        let names = folded(&resolved);
        if root.as_ref().is_some_and(|root| inside(&names, root)) {
            return Err(with_path(
                StatusWord::PathInsideAConversationFolder,
                &arg.given,
            ));
        }
        if !Path::new(&arg.given).is_absolute() {
            let outside = || with_path(StatusWord::PathOutsideTheProject, &arg.given);
            let project = rules.project.as_ref().ok_or_else(outside)?;
            let project =
                final_path(project).map_err(|e| not_checked(&arg.given, &system_text(&e)))?;
            if !resolved.starts_with(project) {
                return Err(outside());
            }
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

    #[test]
    fn project_arguments_check_the_resolved_destination_including_new_files() {
        let root = PathBuf::from(r"C:\EXAMPLE\project");
        let outside = PathBuf::from(r"C:\EXAMPLE\project-other");
        let rules = PathRules {
            project: Some(root.clone()),
            conversations: None,
            recent: None,
        };
        let resolve = |path: &Path| {
            Ok(match path.strip_prefix(root.join("alias")) {
                Ok(suffix) => outside.join(suffix),
                Err(_) => path.to_owned(),
            })
        };
        for kind in [PathKind::Project, PathKind::Either] {
            for given in ["alias/existing.hbt", "alias/new/sub/test.hbt"] {
                let arg = PathArg {
                    kind,
                    given: given.to_owned(),
                };
                assert_eq!(
                    check_with(&[arg], &rules, resolve),
                    Err(with_path(StatusWord::PathOutsideTheProject, given))
                );
            }
            let arg = PathArg {
                kind,
                given: "tests/a.hbt".into(),
            };
            assert_eq!(
                check_with(&[arg], &rules, resolve),
                Ok(vec![root.join("tests/a.hbt")])
            );
        }
        for kind in [PathKind::Absolute, PathKind::Either] {
            let arg = PathArg {
                kind,
                given: outside.display().to_string(),
            };
            assert_eq!(
                check_with(&[arg], &rules, resolve),
                Ok(vec![outside.clone()])
            );
        }
    }

    /// Judgment C1: a UNC path, its verbatim form and a device path are refused before any final
    /// path is asked for (nothing connects), with the path as given; a local drive's path is not.
    /// Catches a remote path resolved (the OS would connect to the host) and a local one refused.
    #[test]
    fn remote_and_device_paths_are_refused_without_resolving() {
        let rules = PathRules {
            project: None,
            conversations: None,
            recent: None,
        };
        for given in [
            r"\\192.0.2.1\share\a.hbt",
            r"\\?\UNC\192.0.2.1\share\a.hbt",
            r"\\.\COM1",
            r"\\?\Volume{00000000-0000-0000-0000-000000000000}\a.hbt",
        ] {
            let args = [PathArg {
                kind: PathKind::Absolute,
                given: given.to_owned(),
            }];
            let refused = check(&args, &rules).unwrap_err();
            assert_eq!(refused.ko, format!("원격 경로를 받지 않음 {given}"));
            assert_eq!(refused.en, format!("Remote paths are not accepted {given}"));
        }
        assert!(!remote(Path::new(r"C:\EXAMPLE\a.hbt")));
        assert!(!remote(Path::new(r"\\?\C:\EXAMPLE\a.hbt")));
    }

    /// F10: a path the OS cannot resolve says the OS's text, not a Rust name, and the
    /// conversation folders' root that cannot be resolved is not named: the argument is.
    /// Catches `PermissionDenied`-like names and the root's absolute path in the reason.
    #[test]
    fn a_failure_names_the_argument_and_the_systems_text() {
        let error = std::io::Error::from_raw_os_error(5);
        assert_eq!(system_text(&error), error.to_string());
        assert_ne!(system_text(&error), format!("{:?}", error.kind()));
        let rules = PathRules {
            project: None,
            // A root the OS refuses to resolve (a NUL in a name).
            conversations: Some(PathBuf::from(
                "C:\\EXAMPLE\\root-EXAMPLE\u{0}\\conversations",
            )),
            recent: None,
        };
        let args = [PathArg {
            kind: PathKind::Absolute,
            given: r"C:\EXAMPLE\given.hbt".to_owned(),
        }];
        let refused = check(&args, &rules).unwrap_err();
        assert!(
            refused.ko.contains(r"C:\EXAMPLE\given.hbt"),
            "{}",
            refused.ko
        );
        assert!(!refused.ko.contains("root-EXAMPLE"), "{}", refused.ko);
    }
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
