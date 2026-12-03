//! The next step of a refusal of a pack's install, permission or conformance test that the
//! person can fix (packages REV-HINT and PKG-HINT-G, review R-11): the reason stays as it was, and
//! after it the place to put the pack and the command that permits it,
//! `<reason> · Next step: <step>` / `<reason> · 다음 할 일: <step>`. The command line and the
//! engine's `pack.manage` (`hbs_cli`) and the pack manager's disabled buttons (`hbs_view_packs`)
//! take their words from here, so the same refusal names the same next step wherever it is shown.
//!
//! This module forms text only. Each folder comes in as the text of the path its caller formed
//! (the user pack place's `<id>\<version>`, a known project's `<project>\.hbstudio\packs\<id>`);
//! a project that is not known is named by its form, `<project folder>\.hbstudio\packs\<id>`.
//! Each command is a command of `hbs.exe` with its own arguments.
use crate::language::{Language, LocalizedText};

/// The folders below a project folder that hold its packs: `<project>\.hbstudio\packs`
/// (design 4). `hbs_files::project_pack_place` forms the place from these, and the form of an
/// unknown project's place below is written with them.
pub const PROJECT_PACKS: [&str; 2] = [".hbstudio", "packs"];

/// The one interpreter a pack's run declaration may name: `hbs_cli` refuses any other when it
/// reads the run, so the inspection of a pack that needs an interpreter is the inspection of a
/// pack that declares this one.
pub const INTERPRETER: &str = "python";

/// `reason`, then its next step: `<reason> · Next step: <step>` / `<reason> · 다음 할 일: <step>`.
pub fn then(reason: LocalizedText, step: impl Fn(Language) -> String) -> LocalizedText {
    LocalizedText::render(|lang| {
        crate::human_format!(
            lang,
            "{} · Next step: {}",
            "{} · 다음 할 일: {}",
            reason.text(lang),
            step(lang)
        )
    })
}

/// The command that records a permission of a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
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

/// What the person knows of the pack: its folder (the text of its path), its id and the
/// interpreters its run declarations name, each once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub folder: String,
    pub id: String,
    pub interpreters: Vec<String>,
}

impl Pack {
    /// `hbs pack <verb> <folder>`, with `--interpreter <…>` when the pack declares one.
    fn permit(&self, lang: Language, verb: Verb, folder: &str) -> String {
        self.permit_shown(lang, verb, &argument(folder))
    }

    /// [`Pack::permit`] of a folder already written as an argument (or a place's form).
    fn permit_shown(&self, lang: Language, verb: Verb, folder: &str) -> String {
        let mut text = format!("hbs pack {} {folder}", verb.word());
        if !self.interpreters.is_empty() {
            let names = self.interpreters.join(", ");
            text.push_str(&crate::human_format!(
                lang,
                " --interpreter <absolute path of interpreter {names}>",
                " --interpreter <인터프리터 {names}의 절대 경로>"
            ));
        }
        text
    }
}

/// The project pack place a step can name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Project {
    /// The pack's folder in the pack place of a known project, `<project>\.hbstudio\packs\<id>`,
    /// as the text of the path its caller formed.
    Folder(String),
    /// No project is known: the form `<project folder>\.hbstudio\packs\<id>`.
    Unknown,
}

impl Project {
    /// The pack's folder in this place as a command writes it: the known folder as one argument,
    /// the form as it reads (a placeholder, not a path to quote).
    fn shown(&self, lang: Language, id: &str) -> String {
        match self {
            Self::Folder(folder) => argument(folder),
            Self::Unknown => {
                let [hidden, packs] = PROJECT_PACKS;
                format!(
                    r"{}\{hidden}\{packs}\{id}",
                    lang.label("<project folder>", "<프로젝트 폴더>")
                )
            }
        }
    }
}

/// A path as one argument of a command line: quoted when it holds a space.
fn argument(path: &str) -> String {
    if path.chars().any(char::is_whitespace) {
        format!("\"{path}\"")
    } else {
        path.to_owned()
    }
}

/// The folder stands in neither the user nor a project pack place: install it in the user place
/// (its digest from `hbs pack digest`, then `hbs pack install --expect`) and permit the folder
/// that install makes, `user_folder` (`<user pack place>\<id>\<version>`, `None` when the user
/// place is not known), or copy it to the project place and permit it there. `pack dev` takes a
/// project's folder only, so `user_folder` is not named for [`Verb::Develop`].
pub fn outside_places(
    reason: LocalizedText,
    pack: &Pack,
    user_folder: Option<&str>,
    project: &Project,
    verb: Verb,
) -> LocalizedText {
    then(reason, |lang| {
        let project_folder = project.shown(lang, &pack.id);
        let copy = crate::human_format!(
            lang,
            "copy it to the project pack location {} and run {}",
            "프로젝트 팩 자리 {}에 복사한 뒤 {}",
            project_folder,
            pack.permit_shown(lang, verb, &project_folder)
        );
        match user_folder.filter(|_| verb == Verb::Enable) {
            Some(user_folder) => {
                let source = argument(&pack.folder);
                crate::human_format!(
                    lang,
                    "install it in the user pack location (hbs pack digest {source}, then hbs pack install {source} --expect <that digest>) and run {}, or {copy}",
                    "사용자 팩 자리에 설치(hbs pack digest {source}, 그 값으로 hbs pack install {source} --expect <다이제스트>)한 뒤 {}, 또는 {copy}",
                    pack.permit(lang, verb, user_folder)
                )
            }
            None => copy,
        }
    })
}

/// A permission is needed and none of this PC holds the current files of the folder.
pub fn not_permitted(reason: LocalizedText, pack: &Pack, in_project: bool) -> LocalizedText {
    then(reason, |lang| {
        let enable = crate::human_format!(
            lang,
            "record this PC's permission of the current files ({}), then run hbs pack test {} again",
            "이 PC에 지금 파일의 허용을 기록({})한 뒤 다시 hbs pack test {}",
            pack.permit(lang, Verb::Enable, &pack.folder),
            argument(&pack.folder)
        );
        if in_project {
            crate::human_format!(
                lang,
                "{enable} (while you edit the files: {})",
                "{enable}(파일을 고치는 동안에는 {})",
                pack.permit(lang, Verb::Develop, &pack.folder)
            )
        } else {
            enable
        }
    })
}

/// Development needs a project's pack folder: permit this folder as it is, or copy it to the
/// project place and mark that folder.
pub fn development_needs_project(
    reason: LocalizedText,
    pack: &Pack,
    project: &Project,
) -> LocalizedText {
    then(reason, |lang| {
        let project_folder = project.shown(lang, &pack.id);
        crate::human_format!(
            lang,
            "permit this folder as it is ({}), or copy it to the project pack location {} and run {}",
            "이 폴더를 그대로 허용({})하거나, 프로젝트 팩 자리 {}에 복사한 뒤 {}",
            pack.permit(lang, Verb::Enable, &pack.folder),
            project_folder,
            pack.permit_shown(lang, Verb::Develop, &project_folder)
        )
    })
}

/// The interpreter path given does not agree with the declaration: the command with the path the
/// declaration needs, or without one.
pub fn interpreter(reason: LocalizedText, pack: &Pack, verb: Verb) -> LocalizedText {
    then(reason, |lang| {
        if pack.interpreters.is_empty() {
            crate::human_format!(
                lang,
                "the pack declares no interpreter: run {} without --interpreter",
                "이 팩은 인터프리터를 선언하지 않는다. --interpreter 없이 {}",
                pack.permit(lang, verb, &pack.folder)
            )
        } else {
            crate::human_format!(
                lang,
                "the pack declares interpreter {}: give its absolute path, {}",
                "이 팩이 선언한 인터프리터: {}. 그 절대 경로와 함께 {}",
                pack.interpreters.join(", "),
                pack.permit(lang, verb, &pack.folder)
            )
        }
    })
}

/// The confirmation was not the pack id.
pub fn confirmation(reason: LocalizedText, id: &str) -> LocalizedText {
    then(reason, |lang| {
        crate::human_format!(
            lang,
            "enter the pack id exactly: {id}",
            "팩 id를 그대로 입력: {id}"
        )
    })
}

/// The user pack place holds this version already (`folder`): permit that folder, or install the
/// changed files as a new version.
pub fn installed(reason: LocalizedText, pack: &Pack, folder: &str) -> LocalizedText {
    then(reason, |lang| {
        crate::human_format!(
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
