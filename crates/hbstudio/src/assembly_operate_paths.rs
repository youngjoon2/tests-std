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
pub(super) fn missing_parent(given: &str) -> Words {
    not_checked_in(given, ["Parent folder missing", "상위 폴더 없음"])
}

/// How an AI operation's words name a host location (contract 59, 7; judgment J84): its path
/// from the open project's root when it is below it (`hbs_workspace::relative_in`), else
/// `role`. The project is the folder the app opened: a project file found above it, and the
/// records beside that, are outside it.
pub(super) fn shown(root: Option<&Path>, path: &Path, role: &str) -> String {
    root.and_then(|root| hbs_workspace::relative_in(root, path))
        .map_or_else(
            || role.to_owned(),
            |relative| relative.display().to_string(),
        )
}

/// The roles an AI operation's words name a location outside the open project by, each
/// `[English, Korean]`.
pub(super) mod role {
    pub(in crate::assembly) const RUN_RECORD: [&str; 2] = ["Run record", "실행 기록"];
    pub(in crate::assembly) const TEMPORARY_FILE: [&str; 2] = ["Temporary file", "임시 파일"];
    pub(in crate::assembly) const RUN_INPUT: [&str; 2] = ["Run input", "실행 입력"];
    pub(in crate::assembly) const PROJECT_FILE: [&str; 2] = ["Project file", "프로젝트 파일"];
    pub(in crate::assembly) const PROFILE_INPUT: [&str; 2] = ["Profile input", "프로필 입력"];
    pub(in crate::assembly) const DUT_PROFILE: [&str; 2] = ["DUT profile", "DUT 프로필"];
    pub(in crate::assembly) const BENCH_INPUT: [&str; 2] = ["Bench input", "벤치 입력"];
    /// This PC's store (`hbs_machine_store`: the pack trust record, the energization ledger, the
    /// permits), which the engine's words can name (judgment J91).
    pub(in crate::assembly) const PC_STORE: [&str; 2] = ["PC store", "PC 저장소"];
}

/// The host places outside the open project the engine's own words can name and the app knows
/// (judgment J91): this PC's store and the installed engine, with the open project's root.
#[derive(Clone, Debug, Default)]
pub(super) struct HostPlaces {
    pub(super) root: Option<PathBuf>,
    pub(super) store: Option<PathBuf>,
    pub(super) engine: Option<PathBuf>,
}

impl HostPlaces {
    /// How an AI operation's words name a host location the engine's own words hold (contract
    /// 59, 7; judgment J91: `hbs.exe` is the product, so its words are the host's): below the open
    /// project by its path from its root, below `records` (the record folder a run writes into)
    /// `Run record`, below this PC's store `PC store`, the installed engine and its folder by
    /// `hbs_view_run::engine_place`, any other location by `role`.
    pub(super) fn place(
        &self,
        lang: hbs_schema::language::Language,
        records: Option<&Path>,
        path: &Path,
        role: [&'static str; 2],
    ) -> String {
        if let Some(relative) = self
            .root
            .as_deref()
            .and_then(|root| hbs_workspace::relative_in(root, path))
        {
            return relative.display().to_string();
        }
        // `path` is `place` or below it: a name below `path` is below `place`.
        let below = |place: &Path| hbs_workspace::relative_in(place, &path.join("_")).is_some();
        if records.is_some_and(below) {
            return role_in(lang, role::RUN_RECORD).to_owned();
        }
        if self.store.as_deref().is_some_and(below) {
            return role_in(lang, role::PC_STORE).to_owned();
        }
        if let Some(engine) = &self.engine
            && engine.parent().is_some_and(below)
        {
            return hbs_view_run::engine_place(lang, None, Some(engine), path);
        }
        role_in(lang, role).to_owned()
    }
}

/// `role` in `lang`.
pub(super) fn role_in(
    lang: hbs_schema::language::Language,
    [english, korean]: [&'static str; 2],
) -> &'static str {
    lang.label(english, korean)
}

/// [`shown`] with `role` in `lang`: the place a location is named by in an AI operation's words
/// of that language.
pub(super) fn place_in(
    lang: hbs_schema::language::Language,
    root: Option<&Path>,
    path: &Path,
    role: [&'static str; 2],
) -> String {
    shown(root, path, role_in(lang, role))
}

/// Why `HeldPath::open` refused the path `given` (judgment J85): `경로를 확인하지 못함 {path}:
/// {까닭}`, the system's text for a step it refused, the check's own words in each language for
/// what it found (a name that changed while it was checked, a root, no file name, a part that is
/// no folder); never a Rust error kind's words.
fn held_refused(given: &str, error: &hbs_workspace::HeldPathError) -> Words {
    match error {
        hbs_workspace::HeldPathError::System(error) => not_checked(given, &system_text(error)),
        other => {
            let causes = super::spoken(|lang| other.cause_in(lang));
            not_checked_in(given, [&causes.en, &causes.ko])
        }
    }
}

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

/// Resolve the existing record folder into the same namespace as the operation's output.
pub(super) fn record_directory(path: &Path, id: &str) -> Result<PathBuf, Words> {
    std::fs::canonicalize(path).map_err(|e| not_checked(id, &system_text(&e)))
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

/// Physical names for model lookups, and the corresponding opened objects for disk work.
#[derive(Default, Debug)]
pub(super) struct Checked {
    pub(super) names: Vec<PathBuf>,
    pub(super) files: Vec<Option<std::sync::Arc<hbs_workspace::HeldPath>>>,
    pub(super) project: Option<PathBuf>,
}

impl Checked {
    pub(super) fn first_file(&self) -> Option<&hbs_workspace::HeldPath> {
        self.files.first()?.as_deref()
    }

    pub(super) fn require_run_file(&self, given: &str) -> Result<(), Words> {
        if self
            .first_file()
            .is_some_and(hbs_workspace::HeldPath::is_file)
        {
            Ok(())
        } else {
            Err(with_path(StatusWord::NoSuchFileInTheProject, given))
        }
    }
}

pub(super) fn check(args: &[PathArg], rules: &PathRules, save: bool) -> Result<Checked, Words> {
    checked_with(args, rules, save, || {})
}

fn checked_with(
    args: &[PathArg],
    rules: &PathRules,
    save: bool,
    before_open: impl Fn(),
) -> Result<Checked, Words> {
    let mut checked = Checked::default();
    let conversations = rules.conversations.as_ref().map(|c| final_path(c));
    let project_root = rules.project.as_deref().map(std::fs::canonicalize);
    for arg in args {
        let path = named(arg, rules.project.as_deref())?;
        if remote(&path) {
            return Err(remote_refused(&arg.given));
        }
        let failed = |e: std::io::Error| not_checked(&arg.given, &system_text(&e));
        let outside = || with_path(StatusWord::PathOutsideTheProject, &arg.given);
        let project = if !Path::new(&arg.given).is_absolute() {
            checked.project.clone_from(&rules.project);
            Some(
                project_root
                    .as_ref()
                    .ok_or_else(outside)?
                    .as_ref()
                    .map_err(|e| not_checked(&arg.given, &system_text(e)))?,
            )
        } else {
            None
        };
        let validate = |resolved: &Path| {
            match &conversations {
                Some(Err(error)) => return Err(not_checked(&arg.given, &system_text(error))),
                Some(Ok(root)) if inside(&folded(resolved), &folded(root)) => {
                    return Err(with_path(
                        StatusWord::PathInsideAConversationFolder,
                        &arg.given,
                    ));
                }
                _ => {}
            }
            if project
                .as_ref()
                .is_some_and(|root| !resolved.starts_with(root))
            {
                return Err(outside());
            }
            Ok(())
        };
        let resolved = final_path(&path).map_err(failed)?;
        validate(&resolved)?;
        let names = folded(&resolved);
        if let Some(recent) = &rules.recent {
            let known = recent
                .iter()
                .any(|folder| final_path(folder).is_ok_and(|resolved| folded(&resolved) == names));
            if !known {
                return Err(with_path(StatusWord::NotARecentFolder, &arg.given));
            }
        }
        if arg.kind == PathKind::Absolute {
            checked.names.push(path);
            checked.files.push(None);
        } else {
            before_open();
            let held = hbs_workspace::HeldPath::open(&path, save)
                .map_err(|e| held_refused(&arg.given, &e))?;
            validate(held.path())?;
            // Keep the workspace spelling of the root for tab and scan lookups.
            // IO receives the held object and its physical destination.
            let shown = match (&rules.project, &project) {
                (Some(root), Some(physical)) => {
                    root.join(held.path().strip_prefix(physical).map_err(|_| outside())?)
                }
                _ => held.path().to_owned(),
            };
            checked.names.push(shown);
            checked.files.push(Some(std::sync::Arc::new(held)));
        }
    }
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Judgment J91: a host location the engine's own words hold is named by its place: in the
    /// open project by its path from there (its final name and its letter case too), below the
    /// run's record folder `Run record`, below this PC's store `PC store`, the installed engine
    /// and its folder by their roles, any other by the caller's role; with no place known, by
    /// that role too. Catches an absolute path given back, a store named as a run input, a
    /// record folder above the open project named by its path, and the order of the places
    /// (the project first: a store inside it is the project's file).
    #[test]
    fn a_location_of_the_engines_words_is_named_by_its_place() {
        let places = HostPlaces {
            root: Some(PathBuf::from(r"C:\EXAMPLE\project\sub")),
            store: Some(PathBuf::from(r"C:\EXAMPLE\local\machine")),
            engine: Some(PathBuf::from(r"C:\EXAMPLE\install\hbs.exe")),
        };
        let records = Path::new(r"C:\EXAMPLE\project\.hbstudio\runs");
        let english = hbs_schema::language::Language::English;
        let korean = hbs_schema::language::Language::Korean;
        for (path, [en, ko]) in [
            (
                r"\\?\c:\example\project\sub\tests\a.hbt",
                [r"tests\a.hbt"; 2],
            ),
            (
                r"C:\EXAMPLE\project\.hbstudio\runs\r1",
                ["Run record", "실행 기록"],
            ),
            (
                r"C:\EXAMPLE\project\.hbstudio\runs",
                ["Run record", "실행 기록"],
            ),
            (
                r"C:\EXAMPLE\local\machine\trust.json",
                ["PC store", "PC 저장소"],
            ),
            (r"\\?\C:\EXAMPLE\local\machine", ["PC store", "PC 저장소"]),
            (
                r"C:\EXAMPLE\install\hbs.exe",
                ["Engine program", "엔진 프로그램"],
            ),
            (
                r"C:\EXAMPLE\install\hbs-sim.exe",
                ["Engine folder", "엔진 폴더"],
            ),
            (r"C:\EXAMPLE\local\machine-2\x", ["Run input", "실행 입력"]),
            (
                r"C:\EXAMPLE\project\hbstudio.toml",
                ["Run input", "실행 입력"],
            ),
        ] {
            let path = Path::new(path);
            assert_eq!(
                places.place(english, Some(records), path, role::RUN_INPUT),
                en,
                "{}",
                path.display()
            );
            assert_eq!(
                places.place(korean, Some(records), path, role::RUN_INPUT),
                ko
            );
        }
        let inside = HostPlaces {
            store: Some(PathBuf::from(r"C:\EXAMPLE\project\sub\store")),
            ..places.clone()
        };
        assert_eq!(
            inside.place(
                english,
                None,
                Path::new(r"C:\EXAMPLE\project\sub\store\a"),
                role::BENCH_INPUT
            ),
            r"store\a"
        );
        assert_eq!(
            places.place(english, None, records, role::BENCH_INPUT),
            "Bench input"
        );
        assert_eq!(
            HostPlaces::default().place(korean, None, Path::new(r"C:\EXAMPLE\a"), role::RUN_INPUT),
            "실행 입력"
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_run_requires_the_file_handle_even_if_the_name_now_exists() {
        let project = hbs_testkit::scratch_dir("run-input-EXAMPLE");
        let rules = PathRules {
            project: Some(project.clone()),
            conversations: None,
            recent: None,
        };
        let given = "sample.hbt";
        let args = [PathArg {
            kind: PathKind::Project,
            given: given.into(),
        }];
        let parent_only = check(&args, &rules, false).unwrap();
        std::fs::write(project.join(given), b"EXAMPLE").unwrap();
        let refused = Err(with_path(StatusWord::NoSuchFileInTheProject, given));
        assert_eq!(parent_only.require_run_file(given), refused);
        drop(parent_only);
        assert_eq!(
            check(&args, &rules, false).unwrap().require_run_file(given),
            Ok(())
        );
        std::fs::remove_file(project.join(given)).unwrap();
        std::fs::create_dir(project.join(given)).unwrap();
        assert_eq!(
            check(&args, &rules, false).unwrap().require_run_file(given),
            refused
        );
        std::fs::remove_dir_all(project).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn project_reads_use_the_object_checked_after_open() {
        use std::{fs, io::Read, os::windows::fs::symlink_dir};
        let scratch = hbs_testkit::scratch_dir("operate-held-EXAMPLE");
        let project = scratch.join("project");
        let inner = project.join("inner");
        let other = scratch.join("other");
        fs::create_dir_all(&inner).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(inner.join("example.hbt"), b"project fixture").unwrap();
        fs::write(other.join("example.hbt"), b"other fixture").unwrap();
        let link = project.join("alias");
        let rules = PathRules {
            project: Some(project.clone()),
            conversations: None,
            recent: None,
        };
        for kind in [PathKind::Project, PathKind::Either] {
            symlink_dir(&inner, &link).unwrap();
            let arg = PathArg {
                kind,
                given: "alias/example.hbt".into(),
            };
            let redirect = || {
                fs::remove_dir(&link).unwrap();
                symlink_dir(&other, &link).unwrap();
            };
            let checked = check(std::slice::from_ref(&arg), &rules, false).unwrap();
            redirect();
            for _ in 0..2 {
                let mut bytes = Vec::new();
                checked.files[0]
                    .as_ref()
                    .unwrap()
                    .reader()
                    .unwrap()
                    .read_to_end(&mut bytes)
                    .unwrap();
                assert_eq!(bytes, b"project fixture");
            }
            drop(checked);
            fs::remove_dir(&link).unwrap();
            symlink_dir(&inner, &link).unwrap();
            let denied =
                checked_with(std::slice::from_ref(&arg), &rules, false, redirect).unwrap_err();
            assert_eq!(
                denied,
                with_path(StatusWord::PathOutsideTheProject, &arg.given)
            );
            let new = PathArg {
                kind,
                given: "alias/new.hbt".into(),
            };
            assert_eq!(
                check(&[new], &rules, false).unwrap_err(),
                with_path(StatusWord::PathOutsideTheProject, "alias/new.hbt")
            );
            fs::remove_dir(&link).unwrap();
        }
        fs::remove_dir_all(scratch).unwrap();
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
            let refused = check(&args, &rules, false).unwrap_err();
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
        let refused = check(&args, &rules, false).unwrap_err();
        assert!(
            refused.ko.contains(r"C:\EXAMPLE\given.hbt"),
            "{}",
            refused.ko
        );
        assert!(!refused.ko.contains("root-EXAMPLE"), "{}", refused.ko);
    }
    /// Judgment J85 (review FU3 A-F2): a path the check refuses says why in both languages, the
    /// check's own words for what it found and the system's text for a step the system refused,
    /// never a Rust error kind's words (`invalid input parameter`); a drive's root is one. And a
    /// location an operation's words name is a path from the open project's root or its role.
    /// Catches the refusal said as `ErrorKind::InvalidInput`, the two languages the same words
    /// for the check's finding, and an absolute path in a place.
    #[test]
    fn a_refused_path_says_why_in_both_languages() {
        let rust = std::io::Error::from(std::io::ErrorKind::InvalidInput).to_string();
        for (error, english, korean) in [
            (
                hbs_workspace::HeldPathError::NameChanged,
                "The name changed while it was checked",
                "확인하는 동안 이름이 바뀜",
            ),
            (
                hbs_workspace::HeldPathError::NoParent,
                "The path has no parent folder",
                "경로에 상위 폴더가 없음",
            ),
        ] {
            let words = held_refused("tests/a.hbt", &error);
            assert_eq!(
                words.en,
                format!("Could not check the path tests/a.hbt: {english}")
            );
            assert_eq!(
                words.ko,
                format!("경로를 확인하지 못함 tests/a.hbt: {korean}")
            );
            assert!(!words.en.contains(&rust), "{}", words.en);
        }
        let system = std::io::Error::from_raw_os_error(5);
        let words = held_refused("a.hbt", &hbs_workspace::HeldPathError::System(system));
        assert_eq!(
            words.en,
            format!(
                "Could not check the path a.hbt: {}",
                std::io::Error::from_raw_os_error(5)
            )
        );
        let scratch = hbs_testkit::scratch_dir("operate-root-EXAMPLE");
        let root = scratch.ancestors().last().unwrap().to_owned();
        let rules = PathRules {
            project: None,
            conversations: None,
            recent: None,
        };
        let args = [PathArg {
            kind: PathKind::Either,
            given: root.display().to_string(),
        }];
        let refused = check(&args, &rules, false).unwrap_err();
        assert!(
            refused.ko.ends_with("경로에 상위 폴더가 없음"),
            "{}",
            refused.ko
        );
        std::fs::remove_dir_all(scratch).unwrap();
        let project = Path::new(r"C:\EXAMPLE\project");
        assert_eq!(
            shown(Some(project), &project.join("a.hbt"), "Role"),
            "a.hbt"
        );
        assert_eq!(
            shown(
                Some(project),
                Path::new(r"C:\EXAMPLE\hbstudio.toml"),
                "Role"
            ),
            "Role"
        );
        assert_eq!(shown(None, &project.join("a.hbt"), "Role"), "Role");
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
