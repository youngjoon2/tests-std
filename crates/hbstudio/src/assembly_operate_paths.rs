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

/// `열린 프로젝트가 바뀜`: the open project the paths were checked in is no longer the open one
/// once the check ended (contract 59, 4.1; `ux.md` 3 「인자와 경로」).
pub(super) fn project_changed() -> Words {
    super::phrase("The open project changed", "열린 프로젝트가 바뀜")
}

/// Whether the paths `checked` names are still the open project's: a check of a project path
/// ran in the project whose root is `checked.project`; a project opened meanwhile (`now`) makes
/// them another project's, [`project_changed`].
pub(super) fn same_project(checked: &Checked, now: Option<&Path>) -> Result<(), Words> {
    match &checked.project {
        Some(root) if Some(root.as_path()) != now => Err(project_changed()),
        _ => Ok(()),
    }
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
    /// `Run record`, below this PC's store `PC store`, the installed engine and the folder it is
    /// started in by `hbs_view_run::engine_place`, any other location (another file of the
    /// install among them: judgment J96 7) by `role`.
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
        hbs_view_run::engine_place(lang, None, self.engine.as_deref(), path, role)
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
        hbs_workspace::HeldPathError::System(error) => not_checked(given, error),
        other => {
            let causes = super::spoken(|lang| other.cause_in(lang));
            not_checked_in(given, [&causes.en, &causes.ko])
        }
    }
}

/// `경로를 확인하지 못함 {path}: {까닭}` for a step that failed with `error`: its system's text
/// ([`system_text`]).
pub(super) fn not_checked(path: &str, error: &std::io::Error) -> Words {
    let [english, korean] = system_text(error);
    not_checked_in(path, [&english, &korean])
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
    std::fs::canonicalize(path).map_err(|e| not_checked(id, &e))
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

/// The cause a step that failed with `error` is said with, `[English, Korean]` (judgment J85):
/// the operating system's own text when the system gave the error (its message and code, as
/// the system writes it, after the operating system's raw marker of each language, `ux.md`
/// 13.1, package UXR-L3). An error no system gave (the standard library's own, as for a name it
/// refuses before it asks the system) has no system text, and its words are Rust's, never put
/// where the system's text belongs: `시스템의 글 없음`.
fn system_text(error: &std::io::Error) -> [String; 2] {
    use hbs_schema::language::{Language, RawSource};
    match error.raw_os_error() {
        Some(_) => [Language::English, Language::Korean]
            .map(|lang| RawSource::Os.marked_in(lang, &error.to_string())),
        None => ["No system text".to_owned(), "시스템의 글 없음".to_owned()],
    }
}

/// `경로를 확인하지 못함 {path}: 경로에 NUL 글자가 있음`: a path with a NUL character, which no
/// Windows name holds, refused before any step asks the system (which would answer with the
/// standard library's own words, [`system_text`]).
fn nul_refused(given: &str) -> Words {
    not_checked_in(
        given,
        ["The path holds a NUL character", "경로에 NUL 글자가 있음"],
    )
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
    /// Whether each absolute path names a folder that is there (its final path's), asked on the
    /// background executor with the rest of the check so that no judgment of the arguments asks
    /// the file system on the foreground (`AGENTS.md` 11; review BB3-UI F11); `false` for a path
    /// the check held as a file.
    pub(super) folders: Vec<bool>,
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
        if arg.given.contains('\0') {
            return Err(nul_refused(&arg.given));
        }
        let path = named(arg, rules.project.as_deref())?;
        if remote(&path) {
            return Err(remote_refused(&arg.given));
        }
        let failed = |e: std::io::Error| not_checked(&arg.given, &e);
        let outside = || with_path(StatusWord::PathOutsideTheProject, &arg.given);
        let project = if !Path::new(&arg.given).is_absolute() {
            checked.project.clone_from(&rules.project);
            Some(
                project_root
                    .as_ref()
                    .ok_or_else(outside)?
                    .as_ref()
                    .map_err(|e| not_checked(&arg.given, e))?,
            )
        } else {
            None
        };
        let validate = |resolved: &Path| {
            match &conversations {
                Some(Err(error)) => return Err(not_checked(&arg.given, error)),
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
            checked.folders.push(resolved.is_dir());
        } else {
            before_open();
            let held = hbs_workspace::HeldPath::open(&path, save)
                .map_err(|e| held_refused(&arg.given, &e))?;
            validate(held.path())?;
            // A file not there yet in a folder not there either: nothing is made in it (a new
            // file is published into an existing folder), so the argument itself is the
            // reason, before any approval (contract 59, 3, 4.1).
            if !held.parent_exists() {
                return Err(held_refused(
                    &arg.given,
                    &hbs_workspace::HeldPathError::NoParent,
                ));
            }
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
            checked.folders.push(false);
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
    /// and the folder it is started in by their roles (in any spelling of theirs), any other by
    /// the caller's role (another file of the install too: judgment J96 7); with no place known,
    /// by that role too. Catches an absolute path given back, a store named as a run input, a
    /// record folder above the open project named by its path, a file of the install called the
    /// engine's folder, and the order of the places (the project first: a store inside it is the
    /// project's file).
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
            (r"C:\EXAMPLE\install", ["Engine folder", "엔진 폴더"]),
            (
                r"\\?\c:\example\install\HBS.EXE",
                ["Engine program", "엔진 프로그램"],
            ),
            // Judgment J96 7: another file of the install is not the engine's folder.
            (
                r"C:\EXAMPLE\install\hbs-sim.exe",
                ["Run input", "실행 입력"],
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
    /// Review BB3-FN F11 (judgment J85): an error no system gave (the standard library's
    /// refusal of a name with a NUL) has no system text, and its words are not said as one.
    /// Catches `PermissionDenied`-like names, the root's absolute path in the reason, and the
    /// standard library's English in the system text's place.
    #[test]
    fn a_failure_names_the_argument_and_the_systems_text() {
        let error = std::io::Error::from_raw_os_error(5);
        assert_eq!(
            system_text(&error),
            [
                format!("OS raw text: {error}"),
                format!("운영체제 원문: {error}"),
            ]
        );
        assert_ne!(system_text(&error)[0], format!("{:?}", error.kind()));
        let rust = std::fs::canonicalize("C:\\EXAMPLE\u{0}").unwrap_err();
        assert!(rust.raw_os_error().is_none(), "{rust:?}");
        assert_eq!(
            system_text(&rust),
            ["No system text".to_owned(), "시스템의 글 없음".to_owned()]
        );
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
        assert_eq!(
            refused,
            Words {
                en: r"Could not check the path C:\EXAMPLE\given.hbt: No system text".into(),
                ko: r"경로를 확인하지 못함 C:\EXAMPLE\given.hbt: 시스템의 글 없음".into(),
            }
        );
        // A NUL in the argument is refused before any step asks the system.
        let given = "C:\\EXAMPLE\\a\u{0}b.hbt";
        let args = [PathArg {
            kind: PathKind::Either,
            given: given.to_owned(),
        }];
        let rules = PathRules {
            project: None,
            conversations: None,
            recent: None,
        };
        assert_eq!(
            check(&args, &rules, false).unwrap_err(),
            Words {
                en: format!("Could not check the path {given}: The path holds a NUL character"),
                ko: format!("경로를 확인하지 못함 {given}: 경로에 NUL 글자가 있음"),
            }
        );
    }

    /// Review BB3-FN F5 (contract 59, 3, 4.1): a project path whose folder is not there is the
    /// argument's own reason, said by the check (before any approval) in the words of judgment
    /// J85, `경로에 상위 폴더가 없음`; one in a folder that is there is held, and nothing is made.
    /// Catches the missing folder let through to the approval, and other words for it.
    #[cfg(windows)]
    #[test]
    fn a_path_whose_folder_is_not_there_is_refused_by_the_check() {
        let project = hbs_testkit::scratch_dir("operate-nodir-EXAMPLE");
        let rules = PathRules {
            project: Some(project.clone()),
            conversations: None,
            recent: None,
        };
        let arg = |given: &str| PathArg {
            kind: PathKind::Project,
            given: given.to_owned(),
        };
        assert_eq!(
            check(&[arg("nodir/new.hbt")], &rules, false).unwrap_err(),
            Words {
                en: "Could not check the path nodir/new.hbt: The path has no parent folder".into(),
                ko: "경로를 확인하지 못함 nodir/new.hbt: 경로에 상위 폴더가 없음".into(),
            }
        );
        assert!(!project.join("nodir").exists());
        let held = check(&[arg("new.hbt")], &rules, false).unwrap();
        assert!(held.first_file().is_some_and(|f| !f.existing()));
        assert_eq!(held.folders, [false]);
        drop(held);
        // Whether an absolute path is a folder there is the check's, asked off the foreground
        // (review BB3-UI F11): `open_folder`'s `폴더 없음` reads it.
        let absolute = |path: &Path| PathArg {
            kind: PathKind::Absolute,
            given: path.display().to_string(),
        };
        let folders = |path: &Path| check(&[absolute(path)], &rules, false).unwrap().folders;
        assert_eq!(folders(&project), [true]);
        assert_eq!(folders(&project.join("nodir")), [false]);
        std::fs::remove_dir_all(project).unwrap();
    }

    /// Contract 59, 4.1 (review BB3-UI F3): the paths checked in one open project are not the
    /// open project's once another opened meanwhile, said `열린 프로젝트가 바뀜`; the same project,
    /// or a check of no project path, goes on. Catches the reason in other words than `ux.md`'s,
    /// and a change of project let through.
    #[test]
    fn paths_checked_in_another_project_are_refused() {
        let before = Path::new(r"C:\EXAMPLE\before");
        let checked = Checked {
            project: Some(before.to_owned()),
            ..Checked::default()
        };
        assert_eq!(
            same_project(&checked, Some(Path::new(r"C:\EXAMPLE\after"))),
            Err(Words {
                en: "The open project changed".into(),
                ko: "열린 프로젝트가 바뀜".into(),
            })
        );
        assert_eq!(
            same_project(&checked, None),
            Err(project_changed()),
            "the project was closed meanwhile"
        );
        assert_eq!(same_project(&checked, Some(before)), Ok(()));
        assert_eq!(same_project(&Checked::default(), None), Ok(()));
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
                "Could not check the path a.hbt: OS raw text: {}",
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
