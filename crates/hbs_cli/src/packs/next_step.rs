//! The next step of a refusal of a pack's install, permission or conformance test that the
//! person can fix (package REV-HINT, review R-11): the reason stays as it was, and after it the
//! place to put the pack and the command that permits it. Each place is the one the code uses
//! (the user pack place `hbs.exe` was given, `hbs_files::project_pack_place`); a project that is
//! not known is named by its form, `<project folder>\.hbstudio\packs\<id>`. Each command is a
//! command of `hbs.exe` with its own arguments. The command line and the engine's `pack.manage`
//! (what the pack manager shows of a refusal) take their words from here.
use hbs_bench::{CommandEntry, DriverBody, PackManifest, RunSpec};
use hbs_schema::language::{Language, LocalizedText};
use std::path::{Path, PathBuf};

/// `reason`, then its next step: `<reason> · Next step: <step>` / `<reason> · 다음 할 일: <step>`.
pub(super) fn then(reason: LocalizedText, step: impl Fn(Language) -> String) -> LocalizedText {
    LocalizedText::render(|lang| {
        hbs_schema::human_format!(
            lang,
            "{} · Next step: {}",
            "{} · 다음 할 일: {}",
            reason.text(lang),
            step(lang)
        )
    })
}

/// The interpreters the pack's run declarations name (drivers, then code commands), each once.
pub(super) fn interpreters(manifest: &PackManifest) -> Vec<String> {
    let runs = manifest
        .drivers
        .iter()
        .filter_map(|driver| match &driver.body {
            DriverBody::Run(run) => Some(run),
            _ => None,
        })
        .chain(
            manifest
                .commands
                .iter()
                .filter_map(|command| match command {
                    CommandEntry::Code(command) => Some(&command.run),
                    _ => None,
                }),
        );
    let mut names: Vec<String> = Vec::new();
    for run in runs {
        if let RunSpec::Interpreter { interpreter, .. } = run
            && !names.iter().any(|name| name == interpreter.as_str())
        {
            names.push(interpreter.as_str().to_owned());
        }
    }
    names
}

/// The command that records a permission of a folder.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Verb {
    /// `hbs pack enable`: the permission of the current files.
    Enable,
    /// `hbs pack dev`: the folder of a project in development.
    Develop,
}

impl Verb {
    fn word(self) -> &'static str {
        match self {
            Self::Enable => "enable",
            Self::Develop => "dev",
        }
    }
}

/// What the person knows of the pack: its folder, id, version and declared interpreters.
pub(super) struct Subject<'a> {
    pub folder: &'a Path,
    pub id: &'a str,
    pub version: String,
    pub interpreters: Vec<String>,
}

impl<'a> Subject<'a> {
    pub(super) fn of(folder: &'a Path, manifest: &'a PackManifest) -> Self {
        let v = manifest.version;
        Self {
            folder,
            id: manifest.id.as_str(),
            version: format!("{}.{}.{}", v.major, v.minor, v.patch),
            interpreters: interpreters(manifest),
        }
    }

    /// `hbs pack <verb> <folder>`, with `--interpreter <…>` when the pack declares one.
    fn permit(&self, lang: Language, verb: Verb, folder: &Path) -> String {
        self.permit_shown(lang, verb, &argument(folder))
    }

    /// [`Subject::permit`] of a folder already written as an argument (or a place's form).
    fn permit_shown(&self, lang: Language, verb: Verb, folder: &str) -> String {
        let mut text = format!("hbs pack {} {folder}", verb.word());
        if !self.interpreters.is_empty() {
            let names = self.interpreters.join(", ");
            text.push_str(&hbs_schema::human_format!(
                lang,
                " --interpreter <absolute path of interpreter {names}>",
                " --interpreter <인터프리터 {names}의 절대 경로>"
            ));
        }
        text
    }

    /// The folder of this version in the user pack place `user`, as an install publishes it.
    fn user_folder(&self, user: &Path) -> PathBuf {
        user.join(self.id).join(&self.version)
    }
}

/// The project pack place the refusal can name: the one of a known project, or its form.
pub(super) enum Project<'a> {
    /// The pack place of this project (`hbs_files::project_pack_place`).
    Place(&'a Path),
    /// No project is known: `<project folder>\.hbstudio\packs`.
    Unknown,
}

impl Project<'_> {
    /// The pack's folder in this place as a command writes it: the known place as one argument,
    /// the form as it reads (a placeholder, not a path to quote).
    fn shown(&self, lang: Language, id: &str) -> String {
        match self {
            Self::Place(place) => argument(&place.join(id)),
            Self::Unknown => self.folder(lang, id).display().to_string(),
        }
    }

    fn folder(&self, lang: Language, id: &str) -> PathBuf {
        match self {
            Self::Place(place) => place.join(id),
            Self::Unknown => hbs_files::project_pack_place(Path::new(
                lang.label("<project folder>", "<프로젝트 폴더>"),
            ))
            .join(id),
        }
    }
}

/// A path as one argument of a command line: quoted when it holds a space.
fn argument(path: &Path) -> String {
    let text = path.display().to_string();
    if text.chars().any(char::is_whitespace) {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// The folder stands in neither the user nor a project pack place: install it in the user place
/// (its digest from `hbs pack digest`, then `hbs pack install --expect`) or copy it to the project
/// place, then permit it there. `pack dev` takes a project's folder only.
pub(super) fn outside_places(
    reason: LocalizedText,
    pack: &Subject<'_>,
    user: Option<&Path>,
    project: &Project<'_>,
    verb: Verb,
) -> LocalizedText {
    then(reason, |lang| {
        let project_folder = project.shown(lang, pack.id);
        let copy = hbs_schema::human_format!(
            lang,
            "copy it to the project pack location {} and run {}",
            "프로젝트 팩 자리 {}에 복사한 뒤 {}",
            project_folder,
            pack.permit_shown(lang, verb, &project_folder)
        );
        match user.filter(|_| verb == Verb::Enable) {
            Some(user) => {
                let source = argument(pack.folder);
                hbs_schema::human_format!(
                    lang,
                    "install it in the user pack location (hbs pack digest {source}, then hbs pack install {source} --expect <that digest>) and run {}, or {copy}",
                    "사용자 팩 자리에 설치(hbs pack digest {source}, 그 값으로 hbs pack install {source} --expect <다이제스트>)한 뒤 {}, 또는 {copy}",
                    pack.permit(lang, verb, &pack.user_folder(user))
                )
            }
            None => copy,
        }
    })
}

/// A permission is needed and none of this PC holds the current files of the folder.
pub(super) fn not_permitted(
    reason: LocalizedText,
    pack: &Subject<'_>,
    in_project: bool,
) -> LocalizedText {
    then(reason, |lang| {
        let enable = hbs_schema::human_format!(
            lang,
            "record this PC's permission of the current files ({}), then run hbs pack test {} again",
            "이 PC에 지금 파일의 허용을 기록({})한 뒤 다시 hbs pack test {}",
            pack.permit(lang, Verb::Enable, pack.folder),
            argument(pack.folder)
        );
        if in_project {
            hbs_schema::human_format!(
                lang,
                "{enable} (while you edit the files: {})",
                "{enable}(파일을 고치는 동안에는 {})",
                pack.permit(lang, Verb::Develop, pack.folder)
            )
        } else {
            enable
        }
    })
}

/// Development needs a project's pack folder: permit this folder as it is, or copy it to the
/// project place and mark that folder.
pub(super) fn development_needs_project(
    reason: LocalizedText,
    pack: &Subject<'_>,
    project: &Project<'_>,
) -> LocalizedText {
    then(reason, |lang| {
        let project_folder = project.shown(lang, pack.id);
        hbs_schema::human_format!(
            lang,
            "permit this folder as it is ({}), or copy it to the project pack location {} and run {}",
            "이 폴더를 그대로 허용({})하거나, 프로젝트 팩 자리 {}에 복사한 뒤 {}",
            pack.permit(lang, Verb::Enable, pack.folder),
            project_folder,
            pack.permit_shown(lang, Verb::Develop, &project_folder)
        )
    })
}

/// The interpreter path given does not agree with the declaration: the command with the path the
/// declaration needs, or without one.
pub(super) fn interpreter(reason: LocalizedText, pack: &Subject<'_>, verb: Verb) -> LocalizedText {
    then(reason, |lang| {
        if pack.interpreters.is_empty() {
            hbs_schema::human_format!(
                lang,
                "the pack declares no interpreter: run {} without --interpreter",
                "이 팩은 인터프리터를 선언하지 않는다. --interpreter 없이 {}",
                pack.permit(lang, verb, pack.folder)
            )
        } else {
            hbs_schema::human_format!(
                lang,
                "the pack declares interpreter {}: give its absolute path, {}",
                "이 팩이 선언한 인터프리터: {}. 그 절대 경로와 함께 {}",
                pack.interpreters.join(", "),
                pack.permit(lang, verb, pack.folder)
            )
        }
    })
}

/// The confirmation was not the pack id.
pub(super) fn confirmation(reason: LocalizedText, id: &str) -> LocalizedText {
    then(reason, |lang| {
        hbs_schema::human_format!(
            lang,
            "enter the pack id exactly: {id}",
            "팩 id를 그대로 입력: {id}"
        )
    })
}

/// The user pack place holds this version already (`folder`): permit that folder, or install the
/// changed files as a new version.
pub(super) fn installed(reason: LocalizedText, pack: &Subject<'_>, folder: &Path) -> LocalizedText {
    then(reason, |lang| {
        hbs_schema::human_format!(
            lang,
            "installed version: {}; permit that folder ({}), or raise the version in pack.toml to install changed files",
            "설치된 판: {}. 그 폴더를 허용({})하거나, 바뀐 파일은 pack.toml의 version을 올려 설치",
            argument(folder),
            pack.permit(lang, Verb::Enable, folder)
        )
    })
}

#[cfg(test)]
mod tests;
