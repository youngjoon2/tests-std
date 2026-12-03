//! The next step of a refusal of a pack's install, permission or conformance test that the
//! person can fix (package REV-HINT, review R-11): the reason stays as it was, and after it the
//! place to put the pack and the command that permits it. The words are those of
//! `hbs_schema::next_step`, which the pack manager's disabled buttons use too (package
//! PKG-HINT-G); this module gives them the places the code uses (the user pack place `hbs.exe`
//! was given, `hbs_files::project_pack_place`) as the text of their paths, and the interpreters
//! the manifest declares. A project that is not known is named by its form,
//! `<project folder>\.hbstudio\packs\<id>`.
use hbs_bench::{CommandEntry, DriverBody, PackManifest, RunSpec};
use hbs_schema::language::LocalizedText;
pub(super) use hbs_schema::next_step::Verb;
use hbs_schema::next_step::{self as words, Pack};
use std::path::{Path, PathBuf};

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

    /// The pack as the shared words take it.
    fn pack(&self) -> Pack {
        Pack {
            folder: text(self.folder),
            id: self.id.to_owned(),
            interpreters: self.interpreters.clone(),
        }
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
    /// The place as the shared words take it: the pack's folder in a known place.
    fn words(&self, id: &str) -> words::Project {
        match self {
            Self::Place(place) => words::Project::Folder(text(&place.join(id))),
            Self::Unknown => words::Project::Unknown,
        }
    }
}

/// The text of a path as a command line shows it.
fn text(path: &Path) -> String {
    path.display().to_string()
}

/// The folder stands in neither the user nor a project pack place: install it in the user place
/// or copy it to the project place, then permit it there (`hbs_schema::next_step::outside_places`).
pub(super) fn outside_places(
    reason: LocalizedText,
    pack: &Subject<'_>,
    user: Option<&Path>,
    project: &Project<'_>,
    verb: Verb,
) -> LocalizedText {
    let user_folder = user.map(|user| text(&pack.user_folder(user)));
    words::outside_places(
        reason,
        &pack.pack(),
        user_folder.as_deref(),
        &project.words(pack.id),
        verb,
    )
}

/// A permission is needed and none of this PC holds the current files of the folder.
pub(super) fn not_permitted(
    reason: LocalizedText,
    pack: &Subject<'_>,
    in_project: bool,
) -> LocalizedText {
    words::not_permitted(reason, &pack.pack(), in_project)
}

/// Development needs a project's pack folder: permit this folder as it is, or copy it to the
/// project place and mark that folder.
pub(super) fn development_needs_project(
    reason: LocalizedText,
    pack: &Subject<'_>,
    project: &Project<'_>,
) -> LocalizedText {
    words::development_needs_project(reason, &pack.pack(), &project.words(pack.id))
}

/// The interpreter path given does not agree with the declaration: the command with the path the
/// declaration needs, or without one.
pub(super) fn interpreter(reason: LocalizedText, pack: &Subject<'_>, verb: Verb) -> LocalizedText {
    words::interpreter(reason, &pack.pack(), verb)
}

/// The confirmation was not the pack id.
pub(super) fn confirmation(reason: LocalizedText, id: &str) -> LocalizedText {
    words::confirmation(reason, id)
}

/// The user pack place holds this version already (`folder`): permit that folder, or install the
/// changed files as a new version.
pub(super) fn installed(reason: LocalizedText, pack: &Subject<'_>, folder: &Path) -> LocalizedText {
    words::installed(reason, &pack.pack(), &text(folder))
}

#[cfg(test)]
mod tests;
