use crate::{
    ActionState, BENCH_UNAVAILABLE, ConfirmState, ImageFileWanted, RunPanelError, RunServices,
    RunSettingsEvent, RunSettingsFrame, STAGE, ScopeChoice, SuiteChoice, WorkStep,
    launch::{self, Launch, LaunchChoice, LaunchEvent, SuiteLaunch, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, div, prelude::*,
};
use hbs_runs::{RunImage, RunScope};
use hbs_schema::Name;
use hbs_schema::language::LocalizedText;
use hbs_ui::{Button, FocusRegion, UiAppearance, focus_handle, icons::Icon, list::VirtualList};
use hbs_workspace::{
    AnalysisEvent, ContextEvent, DocumentAnalysis, DocumentEvent, DocumentId, DocumentSnapshot,
    FileIndex, FileKind, NavigatorEvent, ProjectEvent, ProjectState, ProjectSuite,
    SelectionSnapshot, SuiteEntryFacts, SuiteFacts, Tags, Target, TestKey,
};
use std::{collections::HashSet, path::Path, rc::Rc, sync::Arc};

/// The images a DUT profile declares, or why they are not known (FX-START).
type ImageNames = Result<Arc<[Name]>, Arc<str>>;

/// Tests and files, images and the target/profile choices, then runtime options.
enum Row<'a> {
    Section(&'static str),
    Scope(&'a ScopeChoice),
    File(&'a Arc<Path>),
    /// A run suite file of the project (ADR 0058).
    Suite(&'a SuiteChoice),
    /// An entry of the chosen run suite: its test file and selection, read only.
    Entry(&'a SuiteEntryFacts),
    /// An image the first chosen profile declares; `None` is the row that says why there is
    /// none to choose.
    Image(Option<&'a Name>),
    RealTime,
    Profiles(&'a [Arc<Path>], usize),
    Target,
    Debug,
    PauseOnFailure,
}

#[derive(Default, Clone)]
struct Choices {
    lang: hbs_ui::UiLanguage,
    scopes: Arc<[ScopeChoice]>,
    /// The project's test files and its folder, for the rows' names.
    files: Arc<[Arc<Path>]>,
    titles: Arc<std::collections::HashMap<Arc<Path>, gpui::SharedString>>,
    root: Option<Arc<Path>>,
    chosen_files: Arc<[Arc<Path>]>,
    /// `None` before the answer.
    images: Option<ImageNames>,
    overrides: Arc<[RunImage]>,
    real_time: bool,
    profiles: Arc<[Arc<Path>]>,
    chosen_profiles: Arc<[Arc<Path>]>,
    /// The project's run suite files (ADR 0058).
    suites: Arc<[SuiteChoice]>,
    /// The chosen suite and, when it is read, its entries.
    chosen_suite: Option<Arc<Path>>,
    entries: Arc<[SuiteEntryFacts]>,
    profiles_set_by_suite: bool,
    generation: u64,
    selected: Option<RunScope>,
    selected_target: Option<Target>,
    connected: bool,
    debug: bool,
    pause_on_failure: bool,
}
impl Choices {
    fn image_rows(&self) -> usize {
        match &self.images {
            Some(Ok(names)) if !names.is_empty() => names.len(),
            _ => 1,
        }
    }
    /// The rows of the tests: the chosen suite's entries, or the files and the scopes over them.
    fn test_rows(&self) -> usize {
        if self.chosen_suite.is_some() {
            self.entries.len()
        } else {
            self.files.len() + self.scopes.len()
        }
    }
    /// The rows of the run suites: a section and one row each, none when the project has none.
    fn suite_rows(&self) -> usize {
        if self.suites.is_empty() {
            0
        } else {
            1 + self.suites.len()
        }
    }
    fn row_of(&self, index: usize) -> Option<Row<'_>> {
        let lang = self.lang;
        let tests_end = 1 + self.test_rows();
        let target = tests_end + self.suite_rows();
        let profiles = target + 2;
        let image = profiles + self.profiles.len().div_ceil(2);
        let options = image + self.image_rows();
        match index {
            0 => Some(Row::Section(lang.label("Tests", "테스트"))),
            i if i < tests_end && self.chosen_suite.is_some() => {
                self.entries.get(i - 1).map(Row::Entry)
            }
            i if i < tests_end => match self.files.get(i - 1) {
                Some(file) => Some(Row::File(file)),
                None => self.scopes.get(i - 1 - self.files.len()).map(Row::Scope),
            },
            i if i == tests_end && i < target => {
                Some(Row::Section(lang.label("Run suites", "실행 묶음")))
            }
            i if i < target => self.suites.get(i - tests_end - 1).map(Row::Suite),
            i if i == target => Some(Row::Section(
                lang.label("Target and profiles", "대상과 프로필"),
            )),
            i if i == target + 1 => Some(Row::Target),
            i if i < image => {
                let start = (i - profiles) * 2;
                Some(Row::Profiles(
                    &self.profiles[start..(start + 2).min(self.profiles.len())],
                    start,
                ))
            }
            i if i < options => Some(Row::Image(
                self.images
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .and_then(|names| names.get(i - image)),
            )),
            i if i == options => Some(Row::Section(lang.label("Options", "옵션"))),
            i if i == options + 1 => Some(Row::RealTime),
            i if i == options + 2 => Some(Row::Debug),
            i if i == options + 3 => Some(Row::PauseOnFailure),
            _ => None,
        }
    }
    fn keyboard_row(&self, key: &str, selected: Option<usize>) -> Option<usize> {
        let action = |i: &usize| !matches!(self.row_of(*i), Some(Row::Section(_)) | None);
        match key {
            "home" => (0..self.len()).find(action),
            "end" => (0..self.len()).rfind(action),
            "down" => (selected.map_or(0, |i| i + 1)..self.len()).find(action),
            "up" => (0..selected.unwrap_or(self.len())).rfind(action),
            _ => None,
        }
    }
    /// A project file's name in its row: its path from the project folder with `/`.
    fn file_name(&self, path: &Path) -> String {
        display_path(self.root.as_deref(), path)
    }
}
fn display_path(root: Option<&Path>, path: &Path) -> String {
    match root.and_then(|root| path.strip_prefix(root).ok()) {
        Some(rest) => rest
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        None => path.display().to_string(),
    }
}
/// The name a run suite row shows: the suite's own, or its file's name when it is not read.
fn suite_name(choice: &SuiteChoice) -> String {
    match &choice.suite {
        ProjectSuite::Ready(facts) => facts.name.to_string(),
        ProjectSuite::Unavailable(_) => choice.path.file_name().map_or_else(
            || choice.path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ),
    }
}
/// What an entry of a run suite selects of its file, as the suite writes it (ADR 0058): its tags
/// and its tests, or the whole file.
fn entry_selection(lang: hbs_ui::UiLanguage, entry: &SuiteEntryFacts) -> String {
    let mut parts = Vec::new();
    if !entry.tags.is_empty() {
        let tags: Vec<&str> = entry.tags.iter().map(Name::as_str).collect();
        parts.push(hbs_ui::ui_format!(
            lang,
            "Tag · {}",
            "태그 · {}",
            tags.join(", ")
        ));
    }
    if !entry.tests.is_empty() {
        let tests: Vec<&str> = entry.tests.iter().map(AsRef::as_ref).collect();
        parts.push(hbs_ui::ui_format!(
            lang,
            "Test · {}",
            "테스트 · {}",
            tests.join(", ")
        ));
    }
    if parts.is_empty() {
        hbs_schema::language::StatusWord::File
            .label_with(lang.labels())
            .to_owned()
    } else {
        parts.join(" · ")
    }
}
/// What the chosen suite `chosen` is among `suites`: its facts when the scan read it, or why the
/// run cannot be its run.
fn chosen_facts(
    suites: &[SuiteChoice],
    chosen: &Path,
) -> Result<Arc<SuiteFacts>, hbs_schema::language::LocalizedText> {
    match suites.iter().find(|c| c.path.as_ref() == chosen) {
        Some(SuiteChoice {
            suite: ProjectSuite::Ready(facts),
            ..
        }) => Ok(facts.clone()),
        Some(SuiteChoice {
            suite: ProjectSuite::Unavailable(words),
            ..
        }) => Err(words.clone()),
        None => Err(crate::words(|lang| {
            hbs_schema::language::StatusWord::NoSuchFileInTheProject
                .label_with(lang.labels())
                .to_owned()
        })),
    }
}
/// `묶음이 정함` / `Set by the suite`: what the chosen run suite decides, the person does not.
const SET_BY_SUITE: (&str, &str) = ("Set by the suite", "묶음이 정함");
fn switch(lang: hbs_ui::UiLanguage, on: bool) -> Option<gpui::SharedString> {
    Some(if on {
        lang.label("Selected", "선택됨").into()
    } else {
        lang.label("Not selected", "선택 안 됨").into()
    })
}
impl Choices {
    fn len(&self) -> usize {
        self.test_rows()
            + self.suite_rows()
            + self.image_rows()
            + self.profiles.len().div_ceil(2)
            + 7
    }
    fn labels(&self, row: Row<'_>) -> (String, Option<gpui::SharedString>) {
        let lang = self.lang;
        match row {
            Row::Section(name) => (name.to_owned(), None),
            Row::Scope(c) => {
                let detail = match &c.availability {
                    ActionState::Unavailable(reason) => Some(
                        hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                            .into(),
                    ),
                    ActionState::Enabled if self.selected.is_some() && c.scope == self.selected => {
                        Some(lang.label("Selected", "선택됨").into())
                    }
                    _ => None,
                };
                (c.title.to_string(), detail)
            }
            Row::File(path) => (self.file_name(path), self.titles.get(path).cloned()),
            Row::Suite(c) => {
                let detail = match &c.suite {
                    ProjectSuite::Unavailable(words) => {
                        let reason = words.text(crate::model_language(lang));
                        hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                    }
                    _ if self.chosen_suite.as_ref() == Some(&c.path) => {
                        lang.label("Selected", "선택됨").to_owned()
                    }
                    ProjectSuite::Ready(facts) => {
                        let n = facts.entries.len();
                        let noun = hbs_ui::english_noun(n, "entry", "entries");
                        hbs_ui::ui_format!(lang, "{n} {noun}", "항목 {n}")
                    }
                };
                (
                    hbs_ui::ui_format!(lang, "Run suite · {}", "실행 묶음 · {}", suite_name(c)),
                    Some(detail.into()),
                )
            }
            Row::Entry(entry) => (
                self.file_name(&entry.file),
                Some(entry_selection(lang, entry).into()),
            ),
            Row::Image(Some(name)) => {
                let chosen = self.overrides.iter().find(|o| o.name == *name);
                (
                    hbs_ui::ui_format!(lang, "Image · {}", "이미지 · {}", name.as_str()),
                    Some(match chosen {
                        Some(o) => o.path.display().to_string().into(),
                        None => lang
                            .label("The DUT profile's file", "DUT 프로필의 파일")
                            .into(),
                    }),
                )
            }
            Row::Image(None) => (
                lang.label("Image", "이미지").to_owned(),
                Some(match &self.images {
                    None => lang.label("Searching", "찾는 중").into(),
                    Some(Err(reason)) => {
                        hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                            .into()
                    }
                    Some(Ok(_)) => lang
                        .label(
                            "Unavailable (the DUT profile declares no image)",
                            "쓸 수 없음(DUT 프로필에 선언한 이미지 없음)",
                        )
                        .into(),
                }),
            ),
            Row::RealTime => (
                lang.label("Real speed", "실제 속도").to_owned(),
                if self.selected_target == Some(Target::Bench) {
                    Some(
                        lang.label(
                            "Unavailable (a bench run is in real time)",
                            "쓸 수 없음(벤치 실행은 실제 시간)",
                        )
                        .into(),
                    )
                } else {
                    switch(lang, self.real_time)
                },
            ),
            Row::Profiles(_, _) => (lang.label("DUT profiles", "DUT 프로필").to_owned(), None),
            Row::Debug => (
                lang.label("Debug run", "디버그 실행").to_owned(),
                switch(lang, self.debug),
            ),
            Row::PauseOnFailure => (
                lang.label(
                    "Pause before cleanup on failure or error",
                    "실패나 오류가 나면 정리 전에 멈춤",
                )
                .to_owned(),
                switch(lang, self.pause_on_failure),
            ),
            Row::Target => (lang.label("Target", "대상").to_owned(), None),
        }
    }
}
fn option(title: impl Into<Arc<str>>, scope: RunScope) -> ScopeChoice {
    ScopeChoice {
        title: title.into(),
        scope: Some(scope),
        availability: ActionState::Enabled,
    }
}
fn no(title: &str, reason: &str) -> ScopeChoice {
    ScopeChoice {
        title: title.into(),
        scope: None,
        availability: ActionState::Unavailable(reason.into()),
    }
}
/// The name that selects exactly the test `key` names among `tests` (title, design 6.7 name)
/// of one file: its `id` when it has one, else its title (decision D-16). The engine selects a
/// test whose title or `id` is the name, so a name that is also another test's title or `id`
/// would run that test too: it is refused with the reason, and no first match is taken.
pub(crate) fn one_test(
    lang: hbs_ui::UiLanguage,
    tests: &[(Arc<str>, hbs_workspace::TestKey)],
    key: &hbs_workspace::TestKey,
) -> Result<Arc<str>, String> {
    use hbs_workspace::TestKey;
    let name = match key {
        TestKey::Id(id) | TestKey::Title(id) => id.clone(),
    };
    let named = tests
        .iter()
        .filter(|(title, key)| **title == *name || matches!(key, TestKey::Id(id) if **id == *name))
        .count();
    if named == 1 {
        Ok(name)
    } else {
        Err(hbs_ui::ui_format!(
            lang,
            "name also selects another test · {name}",
            "다른 테스트도 고르는 이름 · {name}"
        ))
    }
}
/// What the settings' list is made of (FX-START), made on the background executor.
struct Computed {
    scopes: Arc<[ScopeChoice]>,
    files: Arc<[Arc<Path>]>,
    titles: Arc<std::collections::HashMap<Arc<Path>, gpui::SharedString>>,
    root: Option<Arc<Path>>,
    profiles: Arc<[Arc<Path>]>,
    images: ImageNames,
    /// The project's run suite files (ADR 0058), each with what the scan read of it.
    suites: Arc<[SuiteChoice]>,
}
/// The scope that runs exactly the test `key` of the test file `path` (package UXR-TEST: a
/// test row, a run marker or the test at the cursor), from the project's test index of that file's
/// saved bytes (`ux.md` 2.1.3: the index is what a run reads). `Err` with the reason in `lang`
/// when the index does not hold the file's tests or the name would also select another test.
pub(crate) fn test_scope(
    lang: hbs_ui::UiLanguage,
    project: &ProjectState,
    path: &Path,
    key: &hbs_workspace::TestKey,
) -> Result<RunScope, String> {
    let Some(FileIndex::Tests(tests)) = index_of(project, path) else {
        return Err(lang.label("Searching", "찾는 중").into());
    };
    let named: Vec<(Arc<str>, hbs_workspace::TestKey)> = tests
        .iter()
        .map(|test| (test.title.clone(), test.key.clone()))
        .collect();
    if !named.iter().any(|(_, named)| named == key) {
        return Err(lang
            .label("no such test in the file", "파일에 없는 테스트")
            .into());
    }
    one_test(lang, &named, key).map(RunScope::Test)
}
/// The entry of the project's test index of `path`.
fn index_of<'p>(project: &'p ProjectState, path: &Path) -> Option<&'p FileIndex> {
    let ProjectState::Ready(p) = project else {
        return None;
    };
    p.files().iter().find_map(|f| {
        let entry = p.entries().get(f.entry as usize)?;
        (p.root().join(&entry.path) == path)
            .then(|| p.index(f.entry))
            .flatten()
    })
}
/// The name of the leaf [`image_names`] gives the workspace's reader: no file has it, and a
/// profile of the project named so meets the reader's cycle check, which says so.
const IMAGE_PROBE: &str = "run_settings_image_names";

/// The images the DUT profile `profile` declares (FR-FNB-27, design 7 "가드와 한계"): the names
/// to choose an override for, from its saved file and its saved ancestors as the engine reads
/// them. The view reads no file (AGENTS 5, `fix.md` F5): the workspace's reader
/// (`DutDocumentReader`, the model's bounded reads of the chain, `hbs_files::read_profile_chain`)
/// is given a leaf of its own that only extends `profile`, so the chain it reads is `profile`'s
/// and the leaf declares nothing. Blocking: on the background executor.
fn image_names(lang: hbs_ui::UiLanguage, profile: Option<&Path>) -> ImageNames {
    let Some(path) = profile else {
        return Err(lang
            .label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            .into());
    };
    let Some(name) = path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix(".dut.toml"))
        .and_then(Name::new)
    else {
        let shown = path.display().to_string();
        return Err(hbs_ui::ui_format!(
            lang,
            "not the file name of a DUT profile · {shown}",
            "DUT 프로필의 파일 이름이 아님 · {shown}"
        )
        .into());
    };
    let leaf = path.with_file_name(format!("{IMAGE_PROBE}.dut.toml"));
    let bytes = format!(
        "schema = 1\nname = \"{IMAGE_PROBE}\"\nextends = \"{}\"\n",
        name.as_str()
    );
    let language = match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    };
    hbs_workspace::DutDocumentReader::default()
        .resolve(
            &leaf,
            bytes.as_bytes(),
            &hbs_schema::UnitTable::product(),
            language,
        )
        .map(|(_, profile)| {
            profile
                .images
                .iter()
                .map(|image| image.name.clone())
                .collect()
        })
        .map_err(Arc::from)
}
/// The chosen test files other than the active one that are open, with their analyses.
type OpenChosen = Vec<(Arc<DocumentSnapshot>, Option<Arc<DocumentAnalysis>>)>;

#[expect(
    clippy::too_many_arguments,
    reason = "the snapshots the settings' list is made of, taken on the foreground and read on the background executor"
)]
fn choices(
    lang: hbs_ui::UiLanguage,
    project: &ProjectState,
    doc: Option<&DocumentSnapshot>,
    analysis: Option<&DocumentAnalysis>,
    others: &OpenChosen,
    selection: Option<&SelectionSnapshot>,
    chosen: &[Arc<Path>],
    profile: Option<&Path>,
    images: Option<ImageNames>,
) -> Computed {
    let mut profiles = Vec::new();
    let mut files: Vec<Arc<Path>> = Vec::new();
    let mut suites: Vec<SuiteChoice> = Vec::new();
    let mut titles = std::collections::HashMap::new();
    let mut root = None;
    if let ProjectState::Ready(p) = project {
        root = Some(p.root().clone());
        for f in p.files().iter() {
            let Some(entry) = p.entries().get(f.entry as usize) else {
                continue;
            };
            let path = p.root().join(&entry.path);
            match p.kind(f.entry) {
                Some(FileKind::DutProfile) => profiles.push(Arc::from(path.as_path())),
                // A suite file the scan has not read is said so, never left out (ADR 0058).
                Some(FileKind::Suite) => suites.push(SuiteChoice {
                    path: Arc::from(path.as_path()),
                    suite: p.suite(f.entry).cloned().unwrap_or_else(|| {
                        ProjectSuite::Unavailable(crate::words(|lang| {
                            lang.label("Searching", "찾는 중").to_owned()
                        }))
                    }),
                }),
                Some(FileKind::Test) => {
                    let path: Arc<Path> = path.into();
                    if let Some(FileIndex::Tests(tests)) = p.index(f.entry) {
                        if tests.is_empty() && !chosen.contains(&path) {
                            continue;
                        }
                        let summary = tests
                            .iter()
                            .map(|t| t.title.as_ref())
                            .collect::<Vec<_>>()
                            .join(" · ");
                        if !summary.is_empty() {
                            titles.insert(path.clone(), summary.into());
                        }
                    }
                    files.push(path);
                }
                _ => {}
            }
        }
    }
    // The active test file can be chosen though the project does not list it.
    if let Some(d) = doc
        && hbs_workspace::kind_of(&d.path) == FileKind::Test
        && !files.contains(&d.path)
    {
        files.push(d.path.clone());
    }
    Computed {
        scopes: scopes(lang, project, doc, analysis, others, selection, chosen),
        files: files.into(),
        titles: Arc::new(titles),
        root,
        profiles: profiles.into(),
        images: images.unwrap_or_else(|| image_names(lang, profile)),
        suites: suites.into(),
    }
}
/// The scopes over the chosen test files (FX-START, FR-UXB-25, FR-GAP-10 (2)): all of them, one
/// test of any of them, a tag across them all, the test at the cursor of the active one. A file
/// open in a tab gives the tests of its current analysis (its open text, which the run saves and
/// runs, `fix.md` F6); while that analysis is not of its current text, the scopes are not known
/// yet. A file no tab holds gives the project's test index of its saved bytes. A name selects
/// across every file of the run, so a test's name is offered only when no other test of the
/// chosen files has it (judgment D-16).
fn scopes(
    lang: hbs_ui::UiLanguage,
    project: &ProjectState,
    doc: Option<&DocumentSnapshot>,
    analysis: Option<&DocumentAnalysis>,
    others: &OpenChosen,
    selection: Option<&SelectionSnapshot>,
    chosen: &[Arc<Path>],
) -> Arc<[ScopeChoice]> {
    let unavailable = |reason: &str| -> Arc<[ScopeChoice]> {
        [
            hbs_schema::language::StatusWord::File.label_with(lang.labels()),
            lang.label("Test", "테스트"),
            lang.label("Tag", "태그"),
            lang.label("Test at cursor", "커서 위치의 테스트"),
        ]
        .map(|title| no(title, reason))
        .into()
    };
    if chosen.is_empty() {
        return unavailable(lang.label("no test file chosen", "고른 테스트 파일 없음"));
    }
    let name_of = |path: &Path| {
        path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    };
    // Every test of the chosen files with its file, and the tags across them.
    let mut tests: Vec<(Arc<str>, TestKey, String)> = Vec::new();
    let mut tags = Vec::new();
    let mut unique = HashSet::new();
    let mut unknown = false;
    let mut cursor_of: Option<(&DocumentSnapshot, &DocumentAnalysis)> = None;
    let mut add_tag = |n: Name, tags: &mut Vec<Name>| {
        if unique.insert(n.clone()) {
            tags.push(n);
        }
    };
    for path in chosen {
        let file = name_of(path);
        let active = doc.filter(|d| d.path == *path);
        let open = match active {
            Some(d) => Some((d, analysis)),
            None => others
                .iter()
                .find(|(d, _)| d.path == *path)
                .map(|(d, a)| (d.as_ref(), a.as_deref())),
        };
        if let Some((d, analysis)) = open {
            // The cause names the file when it is not the active one.
            let named = |reason: &str| -> String {
                if active.is_some() {
                    reason.to_owned()
                } else {
                    format!("{file} · {reason}")
                }
            };
            let a = match analysis {
                Some(a) if a.kind != FileKind::Test => {
                    return unavailable(&named(
                        lang.label("not a test file", "테스트 파일이 아님"),
                    ));
                }
                Some(a) if a.key.revision == d.revision => a,
                Some(_) => return unavailable(&named(lang.label("stale analysis", "분석이 낡음"))),
                None => {
                    return unavailable(&named(
                        lang.label("no current analysis", "현재 분석이 없음"),
                    ));
                }
            };
            tests.extend(
                a.outline
                    .iter()
                    .filter_map(|e| Some((e.title.clone()?, e.test.clone()?, file.clone()))),
            );
            if let Some(plan) = &a.plan {
                for t in plan.tests() {
                    for n in &t.tags {
                        add_tag(n.clone(), &mut tags);
                    }
                }
            } else if !d.dirty
                && let Some(FileIndex::Tests(saved)) = index_of(project, path)
            {
                for test in saved.iter() {
                    match &test.tags {
                        Tags::Known(values) => {
                            for v in values.iter() {
                                if let Some(n) = Name::new(v) {
                                    add_tag(n, &mut tags);
                                }
                            }
                        }
                        Tags::Unknown => unknown = true,
                    }
                }
            } else {
                unknown = true;
            }
            if active.is_some() {
                cursor_of = Some((d, a));
            }
            continue;
        }
        match index_of(project, path) {
            Some(FileIndex::Tests(saved)) => {
                for test in saved.iter() {
                    tests.push((test.title.clone(), test.key.clone(), file.clone()));
                    match &test.tags {
                        Tags::Known(values) => {
                            for v in values.iter() {
                                if let Some(n) = Name::new(v) {
                                    add_tag(n, &mut tags);
                                }
                            }
                        }
                        Tags::Unknown => unknown = true,
                    }
                }
            }
            Some(FileIndex::NotIndexed) => return unavailable(lang.label("searching", "찾는 중")),
            Some(FileIndex::Unreadable(e)) => {
                let cause = hbs_workspace::document_words::open_error_system_text_in(
                    crate::model_language(lang),
                    e,
                );
                return unavailable(&format!("{file} · {cause}"));
            }
            Some(FileIndex::NotATest) => {
                return unavailable(lang.label("not a test file", "테스트 파일이 아님"));
            }
            // The words of the fixed vocabulary (ux 3), the AI operation's reason too.
            None => {
                return unavailable(
                    hbs_schema::language::StatusWord::NoSuchFileInTheProject
                        .label_with(lang.labels()),
                );
            }
        }
    }
    let several = chosen.len() > 1;
    let file_label = if several {
        chosen
            .iter()
            .map(|path| name_of(path))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        let root = match project {
            ProjectState::Ready(project) => Some(project.root().as_ref()),
            ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
                Some(root.as_ref())
            }
            _ => None,
        };
        display_path(root, &chosen[0])
    };
    let mut items = vec![option(
        hbs_ui::ui_format!(lang, "File · {}", "파일 · {}", file_label),
        RunScope::File,
    )];
    let named: Vec<(Arc<str>, TestKey)> = tests
        .iter()
        .map(|(title, key, _)| (title.clone(), key.clone()))
        .collect();
    for (title, key, file) in &tests {
        let label = if several {
            hbs_ui::ui_format!(lang, "Test · {title} · {file}", "테스트 · {title} · {file}")
        } else {
            hbs_ui::ui_format!(lang, "Test · {title}", "테스트 · {title}")
        };
        items.push(match one_test(lang, &named, key) {
            Ok(name) => option(label, RunScope::Test(name)),
            Err(reason) => no(&label, &reason),
        });
    }
    if items.len() == 1 {
        items.push(no(
            lang.label("Test", "테스트"),
            lang.label("no tests to select", "고를 테스트 없음"),
        ));
    }
    let tests = named;
    let Some((doc, a)) = cursor_of else {
        if tags.is_empty() || unknown {
            items.push(no(
                lang.label("Tag", "태그"),
                if unknown {
                    lang.label("cannot verify the tag", "태그를 확인할 수 없음")
                } else {
                    lang.label("no tags to select", "고를 태그 없음")
                },
            ));
        }
        for n in tags {
            items.push(option(
                hbs_ui::ui_format!(lang, "Tag · {}", "태그 · {}", n.as_str()),
                RunScope::Tag(n),
            ));
        }
        items.push(no(
            lang.label("Test at cursor", "커서 위치의 테스트"),
            lang.label(
                "the cursor's file is not chosen",
                "커서가 있는 파일을 고르지 않음",
            ),
        ));
        return items.into();
    };
    if tags.is_empty() || unknown {
        items.push(no(
            lang.label("Tag", "태그"),
            if unknown {
                lang.label("cannot verify the tag", "태그를 확인할 수 없음")
            } else {
                lang.label("no tags to select", "고를 태그 없음")
            },
        ));
    }
    for n in tags {
        items.push(option(
            hbs_ui::ui_format!(lang, "Tag · {}", "태그 · {}", n.as_str()),
            RunScope::Tag(n),
        ));
    }
    let cursor = selection
        .filter(|s| s.document == doc.id)
        .and_then(|s| doc.text.line(s.line))
        .and_then(|line| {
            let entry = a
                .outline
                .iter()
                .rfind(|e| e.depth == 0 && e.range.start <= line.content.end)?;
            let found = (entry.title.clone()?, entry.test.clone()?);
            let mut last = a
                .script
                .as_ref()?
                .nodes
                .iter()
                .find(|n| n.line == entry.line)?;
            while let Some(child) = last.children.last() {
                last = child;
            }
            (line.content.start <= last.range.end).then_some(found)
        });
    items.push(match cursor {
        Some((t, key)) => {
            let label =
                hbs_ui::ui_format!(lang, "Test at cursor · {t}", "커서 위치의 테스트 · {t}");
            match one_test(lang, &tests, &key) {
                Ok(name) => option(label, RunScope::Test(name)),
                Err(reason) => no(&label, &reason),
            }
        }
        None => no(
            lang.label("Test at cursor", "커서 위치의 테스트"),
            lang.label("cursor outside a test", "커서가 테스트 밖에 있음"),
        ),
    });
    items.into()
}

pub struct RunSettingsView {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    target_focus: [FocusHandle; 2],
    option_focus: [FocusHandle; 3],
    image_focus: Vec<FocusHandle>,
    profile_focus: Vec<FocusHandle>,
    profile_column: usize,
    focus: [FocusHandle; 2],
    region: FocusRegion,
    launch: Entity<Launch>,
    document: Option<DocumentId>,
    frame: RunSettingsFrame,
    choices: Rc<Choices>,
    /// The test a direct start's choice gave ([`RunSettingsView::preset`]), chosen once the
    /// choices are computed.
    preset_test: Option<RunScope>,
    generation: u64,
    /// The declared images of the first chosen profile as last read, with that profile, the
    /// project's state and the window's language they were read in (`fix.md` F5; the reason
    /// why they are not known is in that language, review I9).
    images: Option<(Arc<Path>, Arc<ProjectState>, hbs_ui::UiLanguage, ImageNames)>,
    /// The message line in both languages; `frame.message` is its half of the window's
    /// language (review I9).
    message: Option<LocalizedText>,
    _subscriptions: Vec<Subscription>,
}
pub fn create_run_settings(
    document: Option<DocumentId>,
    s: RunServices,
    a: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RunSettingsView> {
    let lang = a.read(cx).snapshot().language;
    let launch = s.launch(cx);
    cx.new(|cx| {
        let weak = cx.weak_entity();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                lang.label("Searching", "찾는 중"),
                a.clone(),
                tab_index,
                move |i, style, _, cx| {
                    let Some(view) = weak.upgrade() else {
                        return div().into_any_element();
                    };
                    let panel: &RunSettingsView = view.read(cx);
                    panel.choice_element(i, style, view.downgrade())
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let subs = vec![
            cx.observe(&a, |v: &mut RunSettingsView, look, cx| {
                let lang = look.read(cx).snapshot().language;
                if lang != v.frame.language {
                    v.list.update(cx, |tree, cx| {
                        tree.set_empty_label(lang.label("Searching", "찾는 중"), cx)
                    });
                    v.refresh(cx);
                }
            }),
            cx.subscribe(
                &s.station,
                |this: &mut RunSettingsView, _, event: &hbs_station::StationEvent, cx| {
                    if matches!(event, hbs_station::StationEvent::Changed(_)) {
                        this.refresh(cx);
                    }
                },
            ),
            cx.subscribe(
                &s.analysis,
                |this: &mut RunSettingsView, _, e: &AnalysisEvent, cx| match e {
                    AnalysisEvent::Updated { id, .. }
                    | AnalysisEvent::Stale { id }
                    | AnalysisEvent::UnsavedInputs { id, .. }
                        if Some(*id) == this.document || this.chosen_document(*id, cx) =>
                    {
                        this.refresh(cx)
                    }
                    _ => {}
                },
            ),
            cx.subscribe(
                &s.project,
                |this: &mut RunSettingsView, _, _: &ProjectEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.context,
                |this: &mut RunSettingsView, _, _: &ContextEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.documents,
                |this: &mut RunSettingsView, _, _: &DocumentEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.navigator,
                |this: &mut RunSettingsView, _, e: &NavigatorEvent, cx| {
                    if matches!(e, NavigatorEvent::SelectionChanged(_)) {
                        this.refresh(cx);
                    }
                },
            ),
            cx.subscribe_in(
                &launch,
                window,
                |this: &mut RunSettingsView, _, e: &LaunchEvent, window, cx| {
                    match e {
                        LaunchEvent::State(w) => {
                            if *w == WorkStep::Review && !this.launch.read(cx).review_for_rerun {
                                this.focus[1].focus(window, cx);
                            }
                            this.frame.confirm = Some(ConfirmState::Working(w.clone()))
                        }
                        LaunchEvent::Started => cx.emit(RunSettingsEvent::Close),
                        LaunchEvent::Failed(reason) => {
                            this.say(Some(reason.clone()));
                            this.refresh(cx);
                        }
                        LaunchEvent::Idle => this.refresh(cx),
                        // A rerun's confirmation is the run panel's (judgment J133); the run
                        // settings start no rerun.
                        LaunchEvent::ConfirmBenchRerun(_) => this.refresh(cx),
                        // The run panel shows it as a notice (package UXR-W3M); the start goes
                        // on, so the settings have nothing to say.
                        LaunchEvent::Notice(_) => {}
                    }
                    cx.notify();
                },
            ),
        ];
        // The active tab's test file is the run's at first (FX-START): the person chooses others.
        let chosen_files: Arc<[Arc<Path>]> = document
            .and_then(|id| s.documents.read(cx).snapshot(id))
            .filter(|d| hbs_workspace::kind_of(&d.path) == FileKind::Test)
            .map(|d| Arc::from([d.path.clone()]))
            .unwrap_or_else(|| Arc::from([]));
        let mut view = RunSettingsView {
            document,
            services: s,
            list,
            image_focus: Vec::new(),
            profile_focus: Vec::new(),
            profile_column: 0,
            option_focus: std::array::from_fn(|i| focus_handle(tab_index + 5 + i as isize, cx)),
            target_focus: std::array::from_fn(|i| focus_handle(tab_index + 3 + i as isize, cx)),
            appearance: a,
            launch,
            region: FocusRegion::new(tab_index, cx),
            focus: [
                focus_handle(tab_index + 2, cx),
                focus_handle(tab_index + 1, cx),
            ],
            frame: RunSettingsFrame {
                language: lang,
                debug: false,
                pause_on_failure: false,
                choices: None,
                scope: None,
                profiles: None,
                dut: None,
                target: lang.label("Simulation run", STAGE),
                bench: lang.label("Unavailable (no connected bench)", BENCH_UNAVAILABLE),
                confirm: None,
                message: None,
                saves: Arc::from([]),
                files: None,
                chosen_files,
                chosen_profiles: Arc::from([]),
                images: None,
                image_overrides: Arc::from([]),
                real_time: false,
                suites: None,
                chosen_suite: None,
                profiles_set_by_suite: false,
            },
            choices: Rc::default(),
            preset_test: None,
            generation: 0,
            images: None,
            message: None,
            _subscriptions: subs,
        };
        view.refresh(cx);
        view
    })
}
impl RunSettingsView {
    pub fn frame(&self) -> RunSettingsFrame {
        self.frame.clone()
    }
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    /// The words of each row of the choices as the list draws them, in order: its title and the
    /// words beside it (a state, a reason, what a suite's entry selects). Empty before the
    /// choices are known.
    pub fn row_words(&self) -> Vec<(String, Option<String>)> {
        (0..self.choices.len())
            .filter_map(|i| self.choices.row_of(i))
            .map(|row| {
                let (title, detail) = self.choices.labels(row);
                (title, detail.map(|d| d.to_string()))
            })
            .collect()
    }
    pub fn document(&self) -> Option<DocumentId> {
        self.document
    }
    /// The message line, `None` for none, in the window's language of the moment.
    fn say(&mut self, message: Option<LocalizedText>) {
        self.message = message;
        self.frame.message = self.message.as_ref().map(|message| {
            message
                .text(crate::model_language(self.frame.language))
                .to_owned()
                .into()
        });
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        self.frame.language = lang;
        // The message line said at an event is said again in the window's language.
        self.say(self.message.clone());
        self.generation += 1;
        let generation = self.generation;
        let p = self.services.project.read(cx).state();
        let selection = self.services.navigator.read(cx).selection();
        let doc = self
            .document
            .and_then(|id| self.services.documents.read(cx).snapshot(id));
        let analysis = self
            .document
            .and_then(|id| self.services.analysis.read(cx).snapshot(id));
        let context = self.services.context.read(cx).snapshot();
        let connected = self
            .services
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        let selected = context.target;
        self.frame.target = if selected == Some(Target::Bench) {
            hbs_schema::language::StatusWord::BenchRun.label_with(lang.labels())
        } else {
            lang.label("Simulation run", STAGE)
        };
        self.frame.bench = if connected {
            lang.label("Bench connection", "벤치 연결")
        } else {
            lang.label("Unavailable (no connected bench)", BENCH_UNAVAILABLE)
        };
        self.frame.dut = context.dut.clone();
        // The first chosen DUT profile is the workspace's (its analysis is the run's inputs);
        // when the workspace's changes elsewhere, the choice is that one again.
        if self.frame.chosen_profiles.first() != context.dut.as_ref()
            && !self.frame.profiles_set_by_suite
        {
            self.frame.chosen_profiles = context.dut.iter().cloned().collect();
        }
        self.set_confirm(cx);
        let chosen = self.frame.chosen_files.clone();
        // The chosen files open in a tab besides the active one: their scopes are their open
        // texts' (`fix.md` F6).
        let others: OpenChosen = {
            let docs = self.services.documents.read(cx);
            let analyses = self.services.analysis.read(cx);
            chosen
                .iter()
                .filter_map(|path| {
                    let id = docs.ids().into_iter().find(|id| {
                        docs.snapshot(*id)
                            .is_some_and(|d| d.path.as_ref() == path.as_ref())
                    })?;
                    (Some(id) != self.document)
                        .then(|| docs.snapshot(id))?
                        .map(|d| (d, analyses.snapshot(id)))
                })
                .collect()
        };
        let first = self.frame.chosen_profiles.first().cloned();
        // The declared images are read again only for another profile or another scan of the
        // project (its files may have changed), not at every analysis.
        let cached = match (&self.images, &first) {
            (Some((path, project, read_in, names)), Some(first))
                if path == first && Arc::ptr_eq(project, &p) && *read_in == lang =>
            {
                Some(names.clone())
            }
            _ => None,
        };
        let project = p.clone();
        let task = cx.background_spawn(async move {
            choices(
                lang,
                &p,
                doc.as_deref(),
                analysis.as_deref(),
                &others,
                selection.as_deref(),
                &chosen,
                first.as_deref(),
                cached,
            )
        });
        let first = self.frame.chosen_profiles.first().cloned();
        cx.spawn(async move |this, cx| {
            let computed = task.await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                let Computed {
                    scopes,
                    files,
                    titles,
                    root,
                    profiles,
                    images,
                    suites,
                } = computed;
                if !scopes
                    .iter()
                    .any(|c| c.scope.is_some() && c.scope == this.frame.scope)
                {
                    this.frame.scope = scopes.iter().find_map(|c| c.scope.clone());
                }
                // A direct start's test (package UXR-TEST), once these choices are of its files.
                if let Some(wanted) = this.preset_test.take() {
                    if scopes.iter().any(|c| {
                        c.scope.as_ref() == Some(&wanted) && c.availability == ActionState::Enabled
                    }) {
                        if let Some(doc) = this.document {
                            this.services.documents.update(cx, |docs, cx| {
                                docs.select_debug_scope(doc, launch::debug_selection(&wanted), cx)
                            });
                        }
                        this.frame.scope = Some(wanted);
                    } else {
                        let name = match &wanted {
                            RunScope::Test(name) => name.clone(),
                            _ => Arc::from(""),
                        };
                        this.say(Some(crate::words(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Scope unavailable · {name}",
                                "고를 수 없는 범위 · {name}"
                            )
                        })));
                    }
                }
                // A run suite's entries are the run's files, each whole (ADR 0058): what the
                // scan read of the suite now. A suite the scan no longer reads keeps its choice
                // and says why it cannot run (`set_confirm`).
                let entries = this.follow_suite(&suites, cx);
                this.frame.suites = Some(suites.clone());
                this.images = first
                    .clone()
                    .map(|first| (first, project.clone(), lang, images.clone()));
                // An override of an image the profile does not declare is not the run's.
                if let Ok(names) = &images {
                    this.frame.image_overrides = this
                        .frame
                        .image_overrides
                        .iter()
                        .filter(|o| names.contains(&o.name))
                        .cloned()
                        .collect();
                }
                this.frame.choices = Some(scopes.clone());
                this.frame.profiles = Some(profiles.clone());
                this.frame.files = Some(files.clone());
                this.frame.images = Some(images.clone());
                this.publish(
                    Choices {
                        lang,
                        scopes,
                        files,
                        titles,
                        root,
                        chosen_files: this.frame.chosen_files.clone(),
                        images: Some(images),
                        overrides: this.frame.image_overrides.clone(),
                        real_time: this.frame.real_time,
                        profiles,
                        chosen_profiles: this.frame.chosen_profiles.clone(),
                        suites,
                        chosen_suite: this.frame.chosen_suite.clone(),
                        entries,
                        profiles_set_by_suite: this.frame.profiles_set_by_suite,
                        generation,
                        selected: this.frame.scope.clone(),
                        debug: this.frame.debug,
                        pause_on_failure: this.frame.pause_on_failure,
                        selected_target: selected,
                        connected,
                    },
                    cx,
                );
                this.set_confirm(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
    /// Whether `id` is the document of a chosen test file.
    fn chosen_document(&self, id: DocumentId, cx: &App) -> bool {
        self.services
            .documents
            .read(cx)
            .snapshot(id)
            .is_some_and(|d| self.frame.chosen_files.contains(&d.path))
    }
    /// The documents of the chosen files that are open, in the chosen order.
    fn chosen_documents(&self, cx: &App) -> Vec<DocumentId> {
        let documents = self.services.documents.read(cx);
        self.frame
            .chosen_files
            .iter()
            .filter_map(|path| {
                documents.ids().into_iter().find(|id| {
                    documents
                        .snapshot(*id)
                        .is_some_and(|d| d.path.as_ref() == path.as_ref())
                })
            })
            .collect()
    }
    fn publish(&mut self, choices: Choices, cx: &mut Context<Self>) {
        self.profile_focus
            .resize_with(choices.profiles.len(), || cx.focus_handle());
        self.image_focus
            .resize_with(choices.image_rows(), || cx.focus_handle());
        self.choices = Rc::new(choices);
        self.list
            .update(cx, |list, cx| list.set_count(self.choices.len(), cx));
        cx.notify();
    }
    fn set_confirm(&mut self, cx: &Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let state = if let Some(w) = &self.launch.read(cx).work {
            ConfirmState::Working(w.clone())
        } else if self.choices.generation != self.generation {
            ConfirmState::Working(WorkStep::Inputs)
        } else if let Some(Err(why)) = self
            .frame
            .chosen_suite
            .as_deref()
            .map(|chosen| chosen_facts(&self.choices.suites, chosen))
        {
            ConfirmState::Unavailable(why.text(crate::model_language(lang)).into())
        } else if self.frame.chosen_suite.is_some() && self.frame.debug {
            ConfirmState::Unavailable(
                lang.label(
                    "a run suite has no debug run",
                    "실행 묶음은 디버그 실행이 없음",
                )
                .into(),
            )
        } else if self.frame.chosen_files.is_empty() {
            ConfirmState::Unavailable(
                lang.label("no test file chosen", "고른 테스트 파일 없음")
                    .into(),
            )
        } else if self.frame.scope.is_some() {
            let context = self.services.context.read(cx).snapshot();
            match launch::authorized_target(self.services.station.read(cx), &context) {
                Ok(_)
                    if self.frame.debug
                        && (self.frame.chosen_files.len() > 1
                            || self.frame.chosen_profiles.len() > 1) =>
                {
                    ConfirmState::Unavailable(
                        lang.label(
                            "a debug run takes one test file and one DUT profile",
                            "디버그 실행은 테스트 파일 하나와 DUT 프로필 하나로 돈다",
                        )
                        .into(),
                    )
                }
                Ok(hbs_runs::RunTarget::Bench { .. }) if self.frame.chosen_profiles.len() > 1 => {
                    ConfirmState::Unavailable(
                        lang.label(
                            "a bench run takes one DUT profile",
                            "벤치 실행은 DUT 프로필 하나로 돈다",
                        )
                        .into(),
                    )
                }
                Ok(_) => {
                    // Each chosen file that is open says what its inputs are; one that is not
                    // open is opened and analysed when the run starts (FX-START). The documents
                    // [Save and run] writes are named beside it (FR-UXB-27).
                    let mut saves: Vec<Arc<Path>> = Vec::new();
                    let mut state = ConfirmState::Run;
                    // The suite file and its scope file are saved first too (ADR 0058): the run
                    // reads their saved bytes.
                    for path in self.suite_files() {
                        if self.dirty_document(&path, cx) {
                            saves.push(path);
                            state = ConfirmState::SaveAndRun;
                        }
                    }
                    for id in self.chosen_documents(cx) {
                        match launch::confirm_state(
                            lang,
                            self.services.analysis.read(cx).run_inputs(id),
                        ) {
                            ConfirmState::Run => {}
                            ConfirmState::SaveAndRun => {
                                if let hbs_workspace::RunInputsState::Unavailable(
                                    hbs_workspace::RunInputsReason::Unsaved(paths),
                                ) = self.services.analysis.read(cx).run_inputs(id)
                                {
                                    for path in paths.iter() {
                                        if !saves.contains(path) {
                                            saves.push(path.clone());
                                        }
                                    }
                                }
                                if state == ConfirmState::Run {
                                    state = ConfirmState::SaveAndRun;
                                }
                            }
                            other => {
                                state = other;
                                break;
                            }
                        }
                    }
                    self.frame.saves = saves.into();
                    state
                }
                Err(RunPanelError::Unavailable(reason)) => {
                    ConfirmState::Unavailable(reason.text(crate::model_language(lang)).into())
                }
            }
        } else {
            ConfirmState::Unavailable(
                lang.label("no test scope selected", "고른 테스트 범위 없음")
                    .into(),
            )
        };
        self.frame.confirm = Some(state);
    }
    /// The run is the run suite `suite` (ADR 0058, `hbs_view_run.md` "P2-C"), or the files the
    /// person chooses again (`None`): the suite's entries are the test files, each whole, read
    /// only; a suite that declares its DUT profiles sets them (`묶음이 정함`). The suite is one of
    /// the project's that the scan read.
    pub fn select_suite(
        &mut self,
        suite: Option<Arc<Path>>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.choosable(cx)?;
        let Some(path) = suite else {
            if self.frame.chosen_suite.take().is_some() {
                self.frame.profiles_set_by_suite = false;
                let context = self.services.context.read(cx).snapshot();
                self.frame.chosen_profiles = context.dut.iter().cloned().collect();
                self.frame.chosen_files = self
                    .document
                    .and_then(|id| self.services.documents.read(cx).snapshot(id))
                    .filter(|d| hbs_workspace::kind_of(&d.path) == FileKind::Test)
                    .map(|d| Arc::from([d.path.clone()]))
                    .unwrap_or_else(|| Arc::from([]));
                self.frame.scope = None;
            }
            self.refresh(cx);
            return Ok(());
        };
        let facts = chosen_facts(&self.choices.suites, &path).map_err(error)?;
        if let Some(duts) = &facts.duts {
            if let Some(outside) = duts.iter().find(|p| !self.choices.profiles.contains(p)) {
                let outside = outside.display().to_string();
                return Err(error(crate::words(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "DUT profile outside this project · {outside}",
                        "프로젝트에 없는 DUT 프로필 · {outside}"
                    )
                })));
            }
            if duts.len() > 1
                && self.services.context.read(cx).snapshot().target == Some(Target::Bench)
            {
                return Err(error(crate::words(|lang| {
                    lang.label(
                        "a bench run takes one DUT profile",
                        "벤치 실행은 DUT 프로필 하나로 돈다",
                    )
                })));
            }
            if let Some(first) = duts.first() {
                self.choose_dut(first.clone(), cx)?;
            }
            self.frame.chosen_profiles = duts.clone();
            self.frame.profiles_set_by_suite = true;
        } else {
            self.frame.profiles_set_by_suite = false;
        }
        self.frame.chosen_suite = Some(path);
        self.frame.chosen_files = facts.entries.iter().map(|e| e.file.clone()).collect();
        self.frame.scope = Some(RunScope::File);
        self.refresh(cx);
        Ok(())
    }
    /// What the chosen run suite is now among the scan's `suites`: its entries become the run's
    /// files, each whole, and the profiles it declares the run's. Nothing without a chosen suite.
    fn follow_suite(
        &mut self,
        suites: &[SuiteChoice],
        cx: &mut Context<Self>,
    ) -> Arc<[SuiteEntryFacts]> {
        let Some(chosen) = self.frame.chosen_suite.clone() else {
            return Arc::from([]);
        };
        self.frame.scope = Some(RunScope::File);
        let Ok(facts) = chosen_facts(suites, &chosen) else {
            return Arc::from([]);
        };
        self.frame.chosen_files = facts.entries.iter().map(|e| e.file.clone()).collect();
        match &facts.duts {
            Some(duts) => {
                self.frame.chosen_profiles = duts.clone();
                self.frame.profiles_set_by_suite = true;
            }
            None if self.frame.profiles_set_by_suite => {
                self.frame.profiles_set_by_suite = false;
                let context = self.services.context.read(cx).snapshot();
                self.frame.chosen_profiles = context.dut.iter().cloned().collect();
            }
            None => {}
        }
        facts.entries.clone()
    }
    /// The chosen run suite's own files: the suite file and its scope file.
    fn suite_files(&self) -> Vec<Arc<Path>> {
        let Some(chosen) = &self.frame.chosen_suite else {
            return Vec::new();
        };
        let mut files = vec![chosen.clone()];
        if let Ok(facts) = chosen_facts(&self.choices.suites, chosen)
            && let Some(scope) = &facts.scope
        {
            files.push(scope.clone());
        }
        files
    }
    /// Whether the file at `path` is open with unsaved edits.
    fn dirty_document(&self, path: &Path, cx: &App) -> bool {
        let documents = self.services.documents.read(cx);
        documents.ids().into_iter().any(|id| {
            documents
                .snapshot(id)
                .is_some_and(|d| d.path.as_ref() == path && d.dirty)
        })
    }
    /// Fills the window with a direct start's choice (package UXR-TEST; `ux.md` 7 「직행 시작」:
    /// a bench target or unsaved inputs open this window with the start's choice): `files` are
    /// the run's test files and `test` the one test of a test row, a run marker or the cursor.
    /// The test is chosen once the window's choices are computed for those files; a test that
    /// cannot be chosen then leaves the window's own scope with the reason in its message line.
    /// Nothing starts: the person's [시작] there does.
    pub fn preset(
        &mut self,
        files: Vec<Arc<Path>>,
        test: Option<hbs_workspace::TestKey>,
        cx: &mut Context<Self>,
    ) {
        let mut chosen: Vec<Arc<Path>> = Vec::new();
        for file in files {
            if !chosen.contains(&file) {
                chosen.push(file);
            }
        }
        self.frame.chosen_files = chosen.into();
        self.preset_test = test.map(|key| match &key {
            hbs_workspace::TestKey::Id(name) | hbs_workspace::TestKey::Title(name) => {
                RunScope::Test(name.clone())
            }
        });
        self.refresh(cx);
    }
    pub fn select_scope(
        &mut self,
        scope: RunScope,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let lang = self.appearance.read(cx).snapshot().language;
        if self.launch.read(cx).work.is_some() {
            return Err(error(crate::words(|lang| {
                crate::panel::PREPARING.text(lang)
            })));
        }
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        if self.frame.chosen_suite.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)
            })));
        }
        if !self
            .choices
            .scopes
            .iter()
            .any(|c| c.scope.as_ref() == Some(&scope) && c.availability == ActionState::Enabled)
        {
            return Err(error(crate::words(|lang| {
                lang.label("Scope unavailable", "고를 수 없는 범위")
            })));
        }
        if let Some(doc) = self.document {
            self.services.documents.update(cx, |docs, cx| {
                docs.select_debug_scope(doc, launch::debug_selection(&scope), cx)
            });
        }
        self.frame.scope = Some(scope.clone());
        self.publish(
            Choices {
                lang,
                selected: Some(scope),
                ..self.choices.as_ref().clone()
            },
            cx,
        );
        self.set_confirm(cx);
        Ok(())
    }
    pub fn select_dut(
        &mut self,
        profile: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.profiles_free()?;
        self.choose_dut(profile, cx)
    }
    /// The DUT profiles are the person's to choose: no chosen run suite declares them.
    fn profiles_free(&self) -> Result<(), RunPanelError> {
        if self.frame.profiles_set_by_suite {
            return Err(error(crate::words(|lang| {
                lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)
            })));
        }
        Ok(())
    }
    fn choose_dut(
        &mut self,
        profile: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if self.launch.read(cx).work.is_some() {
            return Err(error(crate::words(|lang| {
                crate::panel::PREPARING.text(lang)
            })));
        }
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        if !self.choices.profiles.contains(&profile) {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "DUT profile outside this project",
                    "프로젝트에 없는 DUT 프로필",
                )
            })));
        }
        if self
            .services
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
        {
            return Err(error(crate::words(|lang| {
                hbs_schema::language::StatusWord::Running.label_with(lang.labels())
            })));
        }
        let context = self.services.context.read(cx).snapshot();
        if context.dut.as_ref() != Some(&profile)
            && !self
                .services
                .station
                .read(cx)
                .snapshot()
                .bench
                .outgoing_wiring_confirmed()
        {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "Outgoing wiring safety unconfirmed · Confirm the DUT change in the status bar",
                    "나가는 배선의 안전 미확인 · 상태 표시줄에서 DUT 변경을 확인하세요",
                )
            })));
        }
        self.frame.chosen_profiles = Arc::from([profile.clone()]);
        self.services.context.update(cx, |s, cx| {
            s.set(
                Some(profile),
                context.bench.clone(),
                context.target.or(Some(Target::Simulation)),
                cx,
            )
        });
        Ok(())
    }
    /// The run's other choices cannot change while a run starts or before the list is known.
    fn choosable(&self, cx: &Context<Self>) -> Result<(), RunPanelError> {
        if self.launch.read(cx).work.is_some() {
            return Err(error(crate::words(|lang| {
                crate::panel::PREPARING.text(lang)
            })));
        }
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        Ok(())
    }
    /// The test files of the run (FX-START, FR-UXB-25, FR-GAP-10 (2)), in this order: each one
    /// of the project's. The scopes are then theirs.
    pub fn select_files(
        &mut self,
        files: Vec<Arc<Path>>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.choosable(cx)?;
        if self.frame.chosen_suite.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)
            })));
        }
        if let Some(outside) = files.iter().find(|f| !self.choices.files.contains(f)) {
            let outside = outside.display().to_string();
            return Err(error(crate::words(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "not a test file of the project · {outside}",
                    "프로젝트의 테스트 파일이 아님 · {outside}"
                )
            })));
        }
        let mut chosen: Vec<Arc<Path>> = Vec::new();
        for file in files {
            if !chosen.contains(&file) {
                chosen.push(file);
            }
        }
        self.frame.chosen_files = chosen.into();
        self.refresh(cx);
        Ok(())
    }
    /// The file is chosen for the run when it was not, and no longer when it was.
    pub fn toggle_file(
        &mut self,
        file: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let mut chosen = self.frame.chosen_files.to_vec();
        match chosen.iter().position(|f| *f == file) {
            Some(at) => {
                chosen.remove(at);
            }
            None => chosen.push(file),
        }
        self.select_files(chosen, cx)
    }
    /// The DUT profiles of a simulation (judgment D-28): one run each, in the list's order. The
    /// first is the workspace's (its analysis is the run's inputs). A bench run takes one.
    pub fn select_duts(
        &mut self,
        profiles: Vec<Arc<Path>>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.profiles_free()?;
        self.choosable(cx)?;
        let Some(first) = profiles.first().cloned() else {
            return Err(error(crate::words(|lang| {
                lang.label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            })));
        };
        if profiles.len() > 1
            && self.services.context.read(cx).snapshot().target == Some(Target::Bench)
        {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "a bench run takes one DUT profile",
                    "벤치 실행은 DUT 프로필 하나로 돈다",
                )
            })));
        }
        if let Some(outside) = profiles.iter().find(|p| !self.choices.profiles.contains(p)) {
            let outside = outside.display().to_string();
            return Err(error(crate::words(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "DUT profile outside this project · {outside}",
                    "프로젝트에 없는 DUT 프로필 · {outside}"
                )
            })));
        }
        // In the list's order, each once.
        let chosen: Vec<Arc<Path>> = self
            .choices
            .profiles
            .iter()
            .filter(|p| profiles.contains(p))
            .cloned()
            .collect();
        let first = if chosen.first() == Some(&first) {
            first
        } else {
            chosen.first().cloned().unwrap_or(first)
        };
        self.choose_dut(first, cx)?;
        self.frame.chosen_profiles = chosen.into();
        self.refresh(cx);
        Ok(())
    }
    /// The profile is one of the runs when it was not, and no longer when it was and is not the
    /// only one.
    pub fn toggle_dut(
        &mut self,
        profile: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.profiles_free()?;
        let mut chosen = self.frame.chosen_profiles.to_vec();
        match chosen.iter().position(|p| *p == profile) {
            Some(_) if chosen.len() == 1 => return Ok(()),
            Some(at) => {
                chosen.remove(at);
            }
            None => chosen.push(profile),
        }
        self.select_duts(chosen, cx)
    }
    /// The file to run with in place of the DUT profile's image `name` (FX-START, FR-FNB-27):
    /// the command line's `--image <name>=<path>`. The name is one the first chosen profile
    /// declares.
    pub fn set_image(
        &mut self,
        name: Name,
        path: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.choosable(cx)?;
        if !matches!(&self.frame.images, Some(Ok(names)) if names.contains(&name)) {
            let shown = name.as_str().to_owned();
            return Err(error(crate::words(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "The DUT profile declares no image · {shown}",
                    "DUT 프로필에 선언한 이미지가 아님 · {shown}"
                )
            })));
        }
        let mut overrides: Vec<RunImage> = self
            .frame
            .image_overrides
            .iter()
            .filter(|o| o.name != name)
            .cloned()
            .collect();
        overrides.push(RunImage { name, path });
        self.frame.image_overrides = overrides.into();
        self.refresh(cx);
        Ok(())
    }
    /// The run takes the DUT profile's own file of the image `name` again.
    pub fn clear_image(
        &mut self,
        name: &Name,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.choosable(cx)?;
        self.frame.image_overrides = self
            .frame
            .image_overrides
            .iter()
            .filter(|o| o.name != *name)
            .cloned()
            .collect();
        self.refresh(cx);
        Ok(())
    }
    /// Real speed of a simulation run (FX-START, FR-GAP-14): its virtual time does not go
    /// ahead of the wall clock. A bench run is in real time.
    pub fn set_real_time(&mut self, on: bool, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        self.choosable(cx)?;
        if on && self.services.context.read(cx).snapshot().target == Some(Target::Bench) {
            return Err(error(crate::words(|lang| {
                lang.label("A bench run is in real time", "벤치 실행은 실제 시간")
            })));
        }
        self.frame.real_time = on;
        self.refresh(cx);
        Ok(())
    }
    /// Turns the debug run on or off, as the row `디버그` does (package UXR-FLOW: the welcome
    /// guide's step 디버그 opens the run settings with it on). Off also turns the pause on failure
    /// off. The person still confirms the run.
    pub fn set_debug(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.frame.debug == on || self.launch.read(cx).work.is_some() {
            return;
        }
        let lang = self.appearance.read(cx).snapshot().language;
        self.frame.debug = on;
        if !on {
            self.frame.pause_on_failure = false;
        }
        self.publish(
            Choices {
                lang,
                debug: self.frame.debug,
                pause_on_failure: self.frame.pause_on_failure,
                ..(*self.choices).clone()
            },
            cx,
        );
        self.set_confirm(cx);
    }
    pub fn select_target(
        &mut self,
        target: Target,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if self.launch.read(cx).work.is_some()
            || self
                .services
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
        {
            return Err(error(crate::words(|lang| {
                hbs_schema::language::StatusWord::Running.label_with(lang.labels())
            })));
        }
        let connected = self
            .services
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        if (target == Target::Bench) != connected {
            return Err(error(crate::words(|lang| {
                if connected {
                    lang.label(
                        "Close bench connection before simulation",
                        "시뮬레이션 전에 벤치 연결을 닫아야 함",
                    )
                } else {
                    lang.label("No connected bench", "연결된 벤치 없음")
                }
            })));
        }
        let current = self.services.context.read(cx).snapshot();
        self.services.context.update(cx, |s, cx| {
            s.set(current.dut.clone(), current.bench.clone(), Some(target), cx)
        });
        Ok(())
    }
    pub fn confirm(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        if self.frame.chosen_files.is_empty() {
            return Err(error(crate::words(|lang| {
                lang.label("no test file chosen", "고른 테스트 파일 없음")
            })));
        }
        let scope = self.frame.scope.clone().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No scope selected", "고른 범위 없음")
            }))
        })?;
        self.say(None);
        let bench = self.services.context.read(cx).snapshot().target == Some(Target::Bench);
        let suite = match &self.frame.chosen_suite {
            Some(path) => {
                let facts = chosen_facts(&self.choices.suites, path).map_err(error)?;
                Some(SuiteLaunch {
                    path: path.clone(),
                    files: facts.entries.iter().map(|e| e.file.clone()).collect(),
                    scope: facts.scope.clone(),
                })
            }
            None => None,
        };
        let choice = LaunchChoice {
            suite,
            files: self.frame.chosen_files.to_vec(),
            scope,
            profiles: self.frame.chosen_profiles.to_vec(),
            images: self.frame.image_overrides.clone(),
            // A bench run is in real time: the switch is a simulation's.
            real_time: self.frame.real_time && !bench,
            mode: self.frame.debug.then_some(self.frame.pause_on_failure),
            direct: false,
        };
        self.launch.update(cx, |l, cx| l.confirm(choice, cx))
    }
    fn traverse_controls(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "escape" && modifiers == gpui::Modifiers::default() {
            self.launch
                .update(cx, |launch, cx| launch.dismiss_review(cx));
            cx.emit(RunSettingsEvent::Close);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key != "tab"
            || modifiers.control
            || modifiers.alt
            || modifiers.platform
            || modifiers.function
        {
            return;
        }
        let choices = self.list.focus_handle(cx);
        let confirm = &self.focus[0];
        let close = &self.focus[1];
        let can_confirm = matches!(
            self.frame.confirm,
            Some(ConfirmState::Run | ConfirmState::SaveAndRun)
        );
        let next = if choices.is_focused(window) {
            if modifiers.shift && can_confirm {
                confirm
            } else {
                close
            }
        } else if close.is_focused(window) {
            if !modifiers.shift && can_confirm {
                confirm
            } else {
                &choices
            }
        } else if modifiers.shift {
            close
        } else {
            &choices
        };
        window.focus(next, cx);
        cx.stop_propagation();
    }
    fn choose_target(&mut self, target: Target, cx: &mut Context<Self>) {
        if let Err(error) = self.select_target(target, cx) {
            self.say(Some(crate::words(|lang| error.text(lang))));
            cx.notify();
        }
    }
    fn choice_element(
        &self,
        i: usize,
        style: hbs_ui::UiStyle,
        view: gpui::WeakEntity<Self>,
    ) -> gpui::AnyElement {
        let Some(row) = self.choices.row_of(i) else {
            return div().into_any_element();
        };
        let lang = style.language;
        if let Row::Section(name) = row {
            let mut heading = style
                .section(name)
                .size_full()
                .flex_row()
                .items_center()
                .bg(style.theme.color(hbs_ui::theme::Token::TabBarBackground))
                .pr(gpui::px(style.metrics.padding()))
                .justify_between();
            if i == 0 {
                let n = self.choices.chosen_files.len();
                let total = self.choices.files.len();
                let noun = hbs_ui::english_noun(total, "file", "files");
                let count = hbs_ui::ui_format!(
                    lang,
                    "{n} of {total} {noun} chosen",
                    "{total}개 파일 중 {n}개 선택"
                );
                heading = heading.child(
                    div().max_w(gpui::relative(0.65)).child(
                        hbs_ui::TruncatedLabel::new(
                            "run-file-count",
                            count,
                            self.appearance.clone(),
                        )
                        .secondary()
                        .color(hbs_ui::theme::Token::TextMuted),
                    ),
                );
            }
            return heading.into_any_element();
        }
        if let Row::Profiles(paths, start) = row {
            let mut group = div()
                .flex()
                .size_full()
                .items_center()
                .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap));
            if start == 0 {
                group = group.child(hbs_ui::painted_text(
                    lang.label("DUT profiles", "DUT 프로필"),
                ));
            }
            for (column, path) in paths.iter().enumerate() {
                let selected = self.choices.chosen_profiles.contains(path);
                let title = path
                    .file_name()
                    .and_then(|p| p.to_str())
                    .map(|p| p.strip_suffix(".dut.toml").unwrap_or(p))
                    .map_or_else(|| path.display().to_string(), str::to_owned);
                let handle = &self.profile_focus[start + column];
                let weak = view.clone();
                let generation = self.choices.generation;
                group = group.child(
                    div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .child(style.checkbox_mark(selected))
                        .child(
                            Button::new(
                                ("run-profile-choice", start + column),
                                title,
                                handle,
                                self.appearance.clone(),
                            )
                            .kind(hbs_ui::ButtonKind::Text)
                            .tooltip_label(path.display().to_string())
                            .on_activate(move |_, cx| {
                                let _ = weak.update(cx, |v, cx| {
                                    if v.choices.generation == generation {
                                        v.profile_column = column;
                                        v.activate_choice(i, cx);
                                    }
                                });
                            }),
                        ),
                );
            }
            if start == 0 && self.choices.profiles_set_by_suite {
                group = group.child(
                    div()
                        .text_size(gpui::px(style.metrics.body_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)),
                );
            } else if start == 0 && self.choices.selected_target == Some(Target::Simulation) {
                group = group.child(
                    div()
                        .text_size(gpui::px(style.metrics.body_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(lang.label("One run per profile", "프로필마다 한 번 실행")),
                );
            }
            return group.into_any_element();
        }
        if matches!(row, Row::Target) {
            return div()
                .px(gpui::px(style.metrics.padding()))
                .flex()
                .items_center()
                .gap(gpui::px(style.metrics.padding()))
                .child(hbs_ui::painted_text(lang.label("Target", "대상")))
                .child(
                    style.segment_group().children(
                        [Target::Simulation, Target::Bench]
                            .into_iter()
                            .enumerate()
                            .map(|(offset, target)| {
                                let view = view.clone();
                                let generation = self.choices.generation;
                                let label = if target == Target::Bench {
                                    lang.label("Bench", "벤치")
                                } else {
                                    lang.label("Simulation", "시뮬레이션")
                                };
                                let reason = (target == Target::Bench && !self.choices.connected)
                                    .then(|| {
                                        lang.label(
                                            "Unavailable (no connected bench)",
                                            BENCH_UNAVAILABLE,
                                        )
                                        .into()
                                    });
                                Button::new(
                                    ("run-target", offset),
                                    label,
                                    &self.target_focus[offset],
                                    self.appearance.clone(),
                                )
                                .kind(hbs_ui::ButtonKind::Segment)
                                .selected(self.choices.selected_target == Some(target))
                                .unavailable(reason)
                                .on_activate(move |_, cx| {
                                    let _ = view.update(cx, |v, cx| {
                                        if v.choices.generation == generation {
                                            v.choose_target(target, cx);
                                        }
                                    });
                                })
                            }),
                    ),
                )
                .when(!self.choices.connected, |d| {
                    d.child(crate::label(
                        lang,
                        self.frame.bench,
                        Icon::Warning,
                        &self.appearance,
                    ))
                })
                .into_any_element();
        }
        let option = match row {
            Row::RealTime => Some((
                0,
                self.choices.real_time,
                lang.label(
                    "Use real elapsed time in simulation",
                    "시뮬레이션에서 실제 경과 시간을 사용한다",
                ),
            )),
            Row::Debug => Some((
                1,
                self.choices.debug,
                lang.label(
                    "Inspect a single test file and DUT profile",
                    "테스트 파일 하나와 DUT 프로필 하나를 디버깅한다",
                ),
            )),
            Row::PauseOnFailure => Some((
                2,
                self.choices.pause_on_failure,
                lang.label(
                    "Inspect the failure before cleanup runs",
                    "정리를 실행하기 전에 실패 상태를 확인한다",
                ),
            )),
            _ => None,
        };
        if let Some((slot, on, help)) = option {
            let (label, detail) = self.choices.labels(row);
            let disabled = (slot == 0 && self.choices.selected_target == Some(Target::Bench))
                || matches!(self.frame.confirm, Some(ConfirmState::Working(_)));
            let generation = self.choices.generation;
            return div()
                .size_full()
                .flex()
                .items_center()
                .gap(gpui::px(style.metrics.space()))
                .when(slot == 1, |d| {
                    d.debug_selector(|| "run-debug-option".into())
                })
                .child(
                    hbs_ui::Toggle::new(
                        ("run-option", slot),
                        label,
                        on,
                        &self.option_focus[slot],
                        self.appearance.clone(),
                    )
                    .disabled(disabled)
                    .on_toggle(move |_, _, cx| {
                        let _ = view.update(cx, |v, cx| {
                            if v.choices.generation == generation {
                                v.activate_choice(i, cx);
                            }
                        });
                    }),
                )
                .child(
                    hbs_ui::TruncatedLabel::new(
                        ("run-option-help", slot),
                        if disabled {
                            detail.unwrap_or_else(|| help.into())
                        } else {
                            help.into()
                        },
                        self.appearance.clone(),
                    )
                    .secondary(),
                )
                .into_any_element();
        }
        if let Row::Image(image) = row {
            let (label, value) = self.choices.labels(Row::Image(image));
            let index = i - (self.choices.len() - 4 - self.choices.image_rows());
            let generation = self.choices.generation;
            let mut element = div()
                .size_full()
                .flex()
                .items_center()
                .gap(gpui::px(style.metrics.space()))
                .child(hbs_ui::TruncatedLabel::new(
                    ("image-name", index),
                    label,
                    self.appearance.clone(),
                ))
                .child(div().flex_1().min_w_0().children(value.clone().map(|v| {
                    hbs_ui::TruncatedLabel::new(("image-choice", index), v, self.appearance.clone())
                        .secondary()
                })));
            if let Some(focus) = self.image_focus.get(index) {
                element = element.child(
                    Button::new(
                        ("image-browse", index),
                        lang.label("Browse…", "찾아보기…"),
                        focus,
                        self.appearance.clone(),
                    )
                    .disabled_reason(if image.is_none() { value } else { None })
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |v, cx| {
                            if v.choices.generation == generation {
                                v.activate_choice(i, cx);
                            }
                        });
                    }),
                );
            }
            return element.into_any_element();
        }
        let radio = matches!(row, Row::Scope(_) | Row::Suite(_));
        let file = matches!(row, Row::File(_) | Row::Entry(_));
        let chosen = match row {
            Row::File(path) => Some(self.choices.chosen_files.contains(path)),
            Row::Scope(c) => Some(c.scope.is_some() && c.scope == self.choices.selected),
            Row::Suite(c) => Some(self.choices.chosen_suite.as_ref() == Some(&c.path)),
            _ => None,
        };
        let (label, detail) = self.choices.labels(row);
        let detail = detail.filter(|v| !radio || v != lang.label("Selected", "선택됨"));
        let generation = self.choices.generation;
        div()
            .id(("run-setting", i))
            .size_full()
            .flex()
            .items_center()
            .gap(gpui::px(style.metrics.padding()))
            .px(gpui::px(style.metrics.padding()))
            .border_b_1()
            .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
            .on_click(move |event, window, cx| {
                let _ = view.update(cx, |v, cx| {
                    if v.choices.generation == generation {
                        v.list.update(cx, |list, cx| {
                            let _ = list.select(i, cx);
                            list.focus_handle(cx).focus(window, cx);
                        });
                        if event.click_count() == 1 {
                            v.activate_choice(i, cx);
                        }
                    }
                });
            })
            .children(chosen.map(|on| {
                let size = gpui::px(style.metrics.body_size());
                let token = hbs_ui::theme::Token::TextAccent;
                if radio {
                    return div()
                        .w(size)
                        .flex_shrink_0()
                        .text_color(style.theme.color(if on {
                            token
                        } else {
                            hbs_ui::theme::Token::TextMuted
                        }))
                        .child(if on { "●" } else { "○" })
                        .into_any_element();
                }
                style.checkbox_mark(on).into_any_element()
            }))
            .child(
                div()
                    .min_w_0()
                    .when(!file, |d| d.flex_1())
                    .child(hbs_ui::TruncatedLabel::new(
                        ("run-choice-title", i),
                        label,
                        self.appearance.clone(),
                    )),
            )
            .children(detail.map(|reason| {
                div().min_w_0().max_w(gpui::relative(0.55)).child(
                    hbs_ui::TruncatedLabel::new(
                        ("run-choice-detail", i),
                        reason,
                        self.appearance.clone(),
                    )
                    .map(|label| if file { label } else { label.secondary() })
                    .color(hbs_ui::theme::Token::TextMuted),
                )
            }))
            .into_any_element()
    }
    fn activate_choice(&mut self, i: usize, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let choices = self.choices.clone();
        let result = match choices.row_of(i) {
            None | Some(Row::Section(_)) => return,
            Some(Row::Scope(c)) => match &c.scope {
                Some(scope) => self.select_scope(scope.clone(), cx),
                None => Err(error(crate::words(|lang| match &c.availability {
                    ActionState::Unavailable(r) => r.clone(),
                    _ => lang.label("Scope unavailable", "고를 수 없는 범위").into(),
                }))),
            },
            Some(Row::File(file)) => self.toggle_file(file.clone(), cx),
            Some(Row::Suite(c)) => {
                let path = c.path.clone();
                if self.frame.chosen_suite.as_ref() == Some(&path) {
                    self.select_suite(None, cx)
                } else {
                    self.select_suite(Some(path), cx)
                }
            }
            Some(Row::Entry(_)) => Err(error(crate::words(|lang| {
                lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)
            }))),
            Some(Row::Image(Some(name))) => {
                if self.frame.image_overrides.iter().any(|o| o.name == *name) {
                    self.clear_image(name, cx)
                } else {
                    // The host's system path window chooses the file (FR-FNB-27).
                    cx.emit(ImageFileWanted { name: name.clone() });
                    Ok(())
                }
            }
            Some(Row::Image(None)) => Err(error(crate::words(|lang| match &choices.images {
                Some(Err(reason)) => reason.to_string(),
                None => lang.label("Searching", "찾는 중").to_owned(),
                Some(Ok(_)) => lang
                    .label(
                        "The DUT profile declares no image",
                        "DUT 프로필에 선언한 이미지 없음",
                    )
                    .to_owned(),
            }))),
            Some(Row::RealTime) => self.set_real_time(!self.frame.real_time, cx),
            Some(Row::Profiles(..)) if self.frame.profiles_set_by_suite => {
                Err(error(crate::words(|lang| {
                    lang.label(SET_BY_SUITE.0, SET_BY_SUITE.1)
                })))
            }
            Some(Row::Profiles(paths, _)) => {
                let p = &paths[self.profile_column.min(paths.len() - 1)];
                // A simulation runs each chosen profile; a bench run takes one (judgment D-28).
                if self.services.context.read(cx).snapshot().target == Some(Target::Bench) {
                    self.select_dut(p.clone(), cx)
                } else {
                    self.toggle_dut(p.clone(), cx)
                }
            }
            Some(Row::Debug | Row::PauseOnFailure) if self.launch.read(cx).work.is_some() => {
                Err(error(crate::words(|lang| {
                    lang.label("Preparing run", "실행 준비 중")
                })))
            }
            Some(row @ (Row::Debug | Row::PauseOnFailure)) => {
                if matches!(row, Row::Debug) {
                    self.frame.debug = !self.frame.debug;
                    if !self.frame.debug {
                        self.frame.pause_on_failure = false;
                    }
                } else {
                    self.frame.pause_on_failure = !self.frame.pause_on_failure;
                    if self.frame.pause_on_failure {
                        self.frame.debug = true;
                    }
                }
                self.publish(
                    Choices {
                        lang,
                        debug: self.frame.debug,
                        pause_on_failure: self.frame.pause_on_failure,
                        ..(*self.choices).clone()
                    },
                    cx,
                );
                self.set_confirm(cx);
                Ok(())
            }
            Some(Row::Target) => {
                let target = if choices.selected_target == Some(Target::Simulation) {
                    Target::Bench
                } else {
                    Target::Simulation
                };
                self.select_target(target, cx)
            }
        };
        if let Err(e) = result {
            self.say(Some(crate::words(|lang| e.text(lang))));
            cx.notify();
        }
    }
}
impl EventEmitter<RunSettingsEvent> for RunSettingsView {}
impl EventEmitter<ImageFileWanted> for RunSettingsView {}
impl Focusable for RunSettingsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl RunSettingsFrame {
    /// The words of the confirm button: the operation it runs (`Run`, `Save and run`), or why
    /// it cannot run in the form `쓸 수 없음(이유)`. While the operation works, or before the
    /// choices are known, the button is off and still names the operation; what it is doing
    /// is [`RunSettingsFrame::confirm_status`] beside it. A state word never names the button
    /// (ux.md 3: a button is an operation, a state word is a state).
    pub fn confirm_label(&self) -> String {
        let lang = self.language;
        match &self.confirm {
            Some(ConfirmState::SaveAndRun | ConfirmState::Working(WorkStep::Saving)) => {
                lang.label("Save and run", "저장하고 실행").into()
            }
            Some(ConfirmState::Unavailable(r)) => {
                hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})")
            }
            Some(ConfirmState::Run | ConfirmState::Working(_)) | None => {
                lang.label("Run", "실행").into()
            }
        }
    }

    /// The documents [Save and run] saves before it runs, beside the button (FR-UXB-27): the
    /// test, its imports and the DUT profile, whichever are unsaved. `None` when the button
    /// saves nothing.
    pub fn save_list(&self) -> Option<String> {
        let lang = self.language;
        if !matches!(
            self.confirm,
            Some(ConfirmState::SaveAndRun | ConfirmState::Working(WorkStep::Saving))
        ) || self.saves.is_empty()
        {
            return None;
        }
        let names = self
            .saves
            .iter()
            .map(|p| {
                p.file_name().map_or_else(
                    || p.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        Some(hbs_ui::ui_format!(
            lang,
            "Documents to save · {names}",
            "저장할 문서 · {names}"
        ))
    }

    /// What the confirm operation is doing, beside its button: the review it waits for, the
    /// state words `저장 중` and `세션 시작 중` (ux.md 3, from their declared pairs), or the
    /// message `찾는 중` while an answer has not come; `None` while it is not working.
    pub fn confirm_status(&self) -> Option<String> {
        let lang = self.language;
        let model = crate::model_language(lang);
        Some(match &self.confirm {
            Some(ConfirmState::Working(w)) => match w {
                WorkStep::Review => lang
                    .label("Review accepted lines", "수락한 변경 줄 확인")
                    .to_owned(),
                WorkStep::Saving => hbs_schema::language::StatusWord::Saving
                    .text(model)
                    .to_owned(),
                WorkStep::Analysis | WorkStep::Inputs => {
                    lang.label("Searching", "찾는 중").to_owned()
                }
                WorkStep::Session => hbs_schema::language::StatusWord::OpeningSession
                    .text(model)
                    .to_owned(),
            },
            None => lang.label("Searching", "찾는 중").to_owned(),
            Some(_) => return None,
        })
    }
}
impl Render for RunSettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let style = self.appearance.read(cx).snapshot();
        if let Some(surface) = crate::review::surface(
            false,
            &self.launch,
            &self.appearance,
            &self.focus[0],
            &self.focus[1],
            cx,
        ) {
            return surface;
        }
        let weak = cx.weak_entity();
        let confirm = Button::new(
            "run-confirm",
            self.frame.confirm_label(),
            &self.focus[0],
            self.appearance.clone(),
        )
        .kind(hbs_ui::ButtonKind::Primary)
        .disabled_reason(match self.frame.confirm.as_ref() {
            Some(ConfirmState::Unavailable(r)) => {
                Some(hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})").into())
            }
            _ => None,
        })
        .disabled(!matches!(
            self.frame.confirm,
            Some(ConfirmState::Run | ConfirmState::SaveAndRun)
        ))
        .on_activate(move |w, cx| {
            let _ = weak.update(cx, |v, cx| {
                if let Err(e) = v.confirm(w, cx) {
                    v.say(Some(crate::words(|lang| e.text(lang))));
                    cx.notify();
                }
            });
        });
        let weak = cx.weak_entity();
        let close = Button::new(
            "run-close",
            lang.label("Cancel", "취소"),
            &self.focus[1],
            self.appearance.clone(),
        )
        .on_activate(move |_, cx| {
            let _ = weak.update(cx, |_, cx| cx.emit(RunSettingsEvent::Close));
        });
        let body = div()
            .on_key_down(cx.listener(Self::traverse_controls))
            .w_full()
            .h((window
                .viewport_size()
                .height
                .min(gpui::px(style.metrics.rem_pixels(DIALOG_HEIGHT_REM)))
                * 0.85
                - gpui::px(style.metrics.rem_pixels(DIALOG_CHROME_REM)))
            .max(gpui::px(style.metrics.row_height())))
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "run-settings-choices".into())
                    .min_h_0()
                    .flex_1()
                    .capture_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, window, cx| {
                        if e.keystroke.modifiers != gpui::Modifiers::default()
                            || !v.list.read(cx).focus_handle(cx).is_focused(window)
                        {
                            return;
                        }
                        let selected = v.list.read(cx).selected();
                        let key = e.keystroke.key.as_str();
                        match key {
                            "left" | "right"
                                if selected.is_some_and(|i| {
                                    matches!(v.choices.row_of(i), Some(Row::Profiles(..)))
                                }) =>
                            {
                                v.profile_column = usize::from(key == "right");
                                if let Some(Row::Profiles(paths, start)) =
                                    selected.and_then(|i| v.choices.row_of(i))
                                {
                                    v.profile_focus[start + v.profile_column.min(paths.len() - 1)]
                                        .focus(window, cx);
                                }
                                cx.stop_propagation();
                            }
                            "home" | "end" | "up" | "down" => {
                                v.profile_column = 0;
                                if let Some(i) = v.choices.keyboard_row(key, selected) {
                                    let _ = v.list.update(cx, |list, cx| list.select(i, cx));
                                }
                                cx.stop_propagation();
                            }
                            "enter" | "space" => {
                                if let Some(i) = selected {
                                    v.activate_choice(i, cx);
                                }
                                cx.stop_propagation();
                            }
                            _ => {}
                        }
                    }))
                    .child(self.list.clone()),
            )
            .children(
                self.frame
                    .message
                    .clone()
                    .map(|text| crate::label(lang, text, Icon::Warning, &self.appearance)),
            )
            .children(self.frame.save_list().map(hbs_ui::painted_text));
        let view = cx.weak_entity();
        let dialog = hbs_ui::modal::DialogFrame::new(
            style,
            lang.label("Run setup", "실행 설정"),
            body,
            move |_, cx| {
                let _ = view.update(cx, |_, cx| cx.emit(RunSettingsEvent::Close));
            },
        )
        .right(close)
        .right(confirm);
        let footer = match &self.frame.confirm {
            Some(ConfirmState::Unavailable(reason)) => Some(hbs_ui::ui_format!(
                lang,
                "Unavailable ({reason})",
                "쓸 수 없음({reason})"
            )),
            Some(ConfirmState::Run) => Some(
                lang.label("No documents to save", "저장할 문서 없음")
                    .to_owned(),
            ),
            _ => self.frame.confirm_status(),
        };
        let dialog = if let Some(status) = footer {
            dialog.status(status)
        } else {
            dialog
        };
        self.region
            .element("run-settings", style, dialog)
            .w(window
                .viewport_size()
                .width
                .min(gpui::px(style.metrics.rem_pixels(DIALOG_WIDTH_REM))))
            .max_w_full()
            .h(window
                .viewport_size()
                .height
                .min(gpui::px(style.metrics.rem_pixels(DIALOG_HEIGHT_REM)))
                * 0.85)
            .into_any_element()
    }
}

/// The run settings dialog's greatest width and height in rem, and the room its header and
/// footer take from the height: dialog sizes, not spacing steps.
const DIALOG_WIDTH_REM: f32 = 48.;
const DIALOG_HEIGHT_REM: f32 = 44.;
const DIALOG_CHROME_REM: f32 = 8.;

#[cfg(test)]
mod confirm_words {
    //! The confirm button's words while it works (S7-LANG2, ux.md 3 and 7.1): the button names
    //! its operation and the state word beside it is the declared pair.
    use super::*;
    use hbs_schema::language::{Language, StatusWord};

    fn frame(language: hbs_ui::UiLanguage, step: WorkStep) -> RunSettingsFrame {
        RunSettingsFrame {
            language,
            debug: false,
            pause_on_failure: false,
            choices: None,
            scope: None,
            profiles: None,
            dut: None,
            target: "",
            bench: "",
            confirm: Some(ConfirmState::Working(step)),
            message: None,
            saves: Arc::from([]),
            files: None,
            chosen_files: Arc::from([]),
            chosen_profiles: Arc::from([]),
            images: None,
            image_overrides: Arc::from([]),
            real_time: false,
            suites: None,
            chosen_suite: None,
            profiles_set_by_suite: false,
        }
    }

    /// Catches a confirm button named `Saving` or `Opening session` (a state word) while it
    /// saves or opens a session, or a state beside it that is not its declared pair.
    #[test]
    fn the_button_names_its_operation_and_the_state_stands_beside_it() {
        for (kit, language) in [
            (hbs_ui::UiLanguage::English, Language::English),
            (hbs_ui::UiLanguage::Korean, Language::Korean),
        ] {
            for (step, operation, state) in [
                (
                    WorkStep::Saving,
                    kit.label("Save and run", "저장하고 실행"),
                    StatusWord::Saving,
                ),
                (
                    WorkStep::Session,
                    kit.label("Run", "실행"),
                    StatusWord::OpeningSession,
                ),
            ] {
                let words = frame(kit, step);
                assert_eq!(words.confirm_label(), operation);
                assert_ne!(words.confirm_label(), state.text(language));
                assert_eq!(
                    words.confirm_status().as_deref(),
                    Some(state.text(language))
                );
            }
        }
    }
}
