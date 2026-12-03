//! Path selection and tab commands for test files. Conversion and disk IO
//! run outside the window update.
use super::{Assembly, bench::PathPurpose, folder_root};
use crate::NoticeLevel;
use gpui::{App, AppContext, Context, PathPromptOptions, Window};
use hbs_shell::CommandContext;
use hbs_ui::modal::ModalSpec;
use hbs_workspace::{
    NavTarget, RegistryState,
    scenario_file::{self, Format, RegistrySnapshot},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub(super) const SHOW_CSV: &str = "hbstudio.view.csv";
pub(super) const SWITCH: &str = "hbstudio.test.switch-format";
pub(super) const IMPORT: &str = "hbstudio.test.import";
pub(super) const EXPORT: &str = "hbstudio.test.export";
const PICK: &str = "hbstudio.test.export-choice";
/// The question of an import of a CSV file: the whole file, or a draft (package CSVD-G).
const IMPORT_PICK: &str = "hbstudio.test.import-choice";

#[derive(Clone)]
enum Input {
    External(PathBuf),
    /// A CSV file imported as a draft (ADR 0056 decision 1): the rows that do not convert stay
    /// as `unconverted` lines.
    Draft(PathBuf),
    Open(Arc<hbs_workspace::DocumentSnapshot>),
}

impl Assembly {
    fn project_folder(&self, cx: &App) -> Option<PathBuf> {
        folder_root(&self.models.project.read(cx).state()).map(|root| root.to_path_buf())
    }
    pub(super) fn format_registry(&self, cx: &App) -> Option<RegistrySnapshot> {
        match &*self.models.registries()?.read(cx).state() {
            RegistryState::Ready(r) => Some(r.snapshot().clone()),
            _ => None,
        }
    }
    pub(super) fn test_file_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            IMPORT => self.begin_file_path(PathPurpose::Import, cx),
            SWITCH | SHOW_CSV => {
                if let (Some(tab), Some(shell)) = (&context.active_tab, &self.shell) {
                    let show_original = match id {
                        SHOW_CSV => self.parts.tab_kind(tab) == Some(super::tabs::TabViews::Csv),
                        _ => context.active_subview.as_ref() == Some(&self.fixed.format_id),
                    };
                    let next = if show_original {
                        &self.fixed.view_ids[0]
                    } else {
                        &self.fixed.format_id
                    };
                    if let Err(e) = shell.update(cx, |s, cx| s.set_subview(tab, next, w, cx)) {
                        self.error_notice(NoticeLevel::Warning, &e, cx)
                    }
                }
            }
            EXPORT => {
                let Some(doc) = context
                    .active_tab
                    .as_ref()
                    .and_then(|t| self.document_of(t))
                else {
                    return true;
                };
                let spec = ModalSpec::bilingual(
                    ["Export test file".into(), "테스트 파일 내보내기".into()],
                    ["Choose a format".into(), "형식을 고르세요".into()],
                    None,
                    vec![
                        ["Cancel".into(), "취소".into()],
                        [".hbt".into(), ".hbt".into()],
                        ["CSV".into(), "CSV".into()],
                    ],
                    0,
                    0,
                );
                match spec {
                    Ok(spec) => {
                        if let Some(shell) = &self.shell {
                            match shell.update(cx, |s, cx| s.open_prompt(PICK, spec, w, cx)) {
                                Ok(_) => self.export_document = Some(doc),
                                Err(e) => self.error_notice(NoticeLevel::Warning, &e, cx),
                            }
                        }
                    }
                    Err(e) => self.error_notice(NoticeLevel::Error, &e, cx),
                }
            }
            _ => return false,
        }
        true
    }
    pub(super) fn format_answer(
        &mut self,
        id: &str,
        choice: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        if id == IMPORT_PICK {
            // 1 imports the whole file, 2 a draft; any other answer is the cancel.
            if let Some((path, root)) = self.import_source.take()
                && (choice == 1 || choice == 2)
            {
                self.begin_file_path(PathPurpose::ImportDestination(path, root, choice == 2), cx)
            }
            return true;
        }
        if id != PICK {
            return false;
        }
        if let Some(doc) = self.export_document.take() {
            let to = match choice {
                1 => Some(Format::Hbt),
                2 => Some(Format::Csv),
                _ => None,
            };
            if let Some(to) = to {
                self.begin_file_path(PathPurpose::Export(doc, to), cx)
            }
        }
        true
    }
    fn begin_file_path(&mut self, p: PathPurpose, cx: &mut Context<Self>) {
        if !self.before_path(p.clone(), cx) {
            self.file_path(p, cx)
        }
    }
    pub(super) fn file_path(&mut self, p: PathPurpose, cx: &mut Context<Self>) {
        match p {
            PathPurpose::Import => {
                let answer = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some(
                        self.parts
                            .look()
                            .language
                            .label("Import test file", "테스트 파일 가져오기")
                            .into(),
                    ),
                });
                let root = self.project_folder(cx);
                cx.spawn(async move |this, cx| {
                    let result = answer
                        .await
                        .map_err(|e| e.to_string())
                        .and_then(|r| r.map_err(|e| e.to_string()));
                    let _ = this.update(cx, |s, cx| match result {
                        Ok(Some(paths)) => {
                            if let Some(path) = paths.into_iter().next() {
                                match scenario_file::format_of(&path) {
                                    Err(error) => s.file_error(&error, cx),
                                    Ok(_) if s.project_folder(cx) != root => {}
                                    // A CSV file: the whole file or a draft (package CSVD-G).
                                    Ok(Format::Csv) => s.ask_import_kind(path, root, cx),
                                    Ok(Format::Hbt) => s.begin_file_path(
                                        PathPurpose::ImportDestination(path, root, false),
                                        cx,
                                    ),
                                }
                            }
                        }
                        Ok(None) => (),
                        Err(e) => s.notice(NoticeLevel::Error, e, cx),
                    });
                })
                .detach();
            }
            PathPurpose::ImportDestination(path, root, draft) => {
                if self.project_folder(cx) == root {
                    // An open CSV tab of the file shows what the import reads (FR-UXA-13).
                    let open = self.models.documents.read(cx).ids().into_iter().find(|id| {
                        self.models
                            .documents
                            .read(cx)
                            .snapshot(*id)
                            .is_some_and(|snapshot| *snapshot.path == *path)
                    });
                    if let Some(id) = open {
                        self.reload_csv(id, cx);
                    }
                    let input = if draft {
                        Input::Draft(path)
                    } else {
                        Input::External(path)
                    };
                    self.destination(input, Format::Hbt, cx)
                }
            }
            PathPurpose::Export(id, to) => {
                if let Some(doc) = self.models.documents.read(cx).snapshot(id) {
                    self.destination(Input::Open(doc), to, cx)
                }
            }
            _ => (),
        }
    }
    fn destination(&mut self, input: Input, to: Format, cx: &mut Context<Self>) {
        let root = self.project_folder(cx);
        let source = match &input {
            Input::External(p) | Input::Draft(p) => p.as_path(),
            Input::Open(d) => d.path.as_ref(),
        };
        let suggested = source.with_extension(to.extension());
        let answer = cx.prompt_for_new_path(
            root.as_deref().unwrap_or(Path::new("")),
            suggested.file_name().and_then(|s| s.to_str()),
        );
        cx.spawn(async move |this, cx| {
            let result = answer
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r.map_err(|e| e.to_string()));
            let _ = this.update(cx, |s, cx| match result {
                Ok(Some(path)) if s.project_folder(cx) == root => {
                    s.prepare_test_file(input, path, to, cx)
                }
                Ok(_) => (),
                Err(e) => s.notice(NoticeLevel::Error, e, cx),
            });
        })
        .detach();
    }
    fn prepare_test_file(
        &mut self,
        input: Input,
        path: PathBuf,
        to: Format,
        cx: &mut Context<Self>,
    ) {
        let registry = self.format_registry(cx);
        let generation = registry.as_ref().map(|r| r.generation);
        let open = match &input {
            Input::External(_) | Input::Draft(_) => None,
            Input::Open(d) => Some((d.id, d.revision)),
        };
        // The source of an import, which the `Timeout` header's line names (ADR 0066).
        let source = match &input {
            Input::External(p) | Input::Draft(p) => Some(p.clone()),
            Input::Open(_) => None,
        };
        let root = self.project_folder(cx);
        let work = cx.background_spawn(async move {
            let selected = registry.as_ref().map(|r| r.registry.as_ref());
            // An import reads its source once (`scenario_file::import`); an export converts the
            // open document's text.
            let prepared: Result<scenario_file::Imported, scenario_file::FileError> = match input {
                Input::External(p) => scenario_file::import(&p, false, selected),
                Input::Draft(p) => scenario_file::import(&p, true, selected),
                Input::Open(d) => scenario_file::prepare(
                    scenario_file::format_of(&d.path)?,
                    &d.text,
                    to,
                    selected,
                )
                .map(|(bytes, converted)| scenario_file::Imported {
                    bytes,
                    converted,
                    draft: None,
                    timeout_header: false,
                }),
            };
            prepared
        });
        cx.spawn(async move |this, cx| {
            let answer = work.await;
            let _ = this.update(cx, |s, cx| {
                let scenario_file::Imported {
                    bytes,
                    converted,
                    draft,
                    timeout_header,
                } = match answer {
                    Ok(v) => v,
                    Err(e) => {
                        s.file_error(&e, cx);
                        return;
                    }
                };
                let current = s.project_folder(cx) == root
                    && open.is_none_or(|(id, rev)| {
                        s.models
                            .documents
                            .read(cx)
                            .snapshot(id)
                            .is_some_and(|d| d.revision == rev)
                    })
                    && (!converted || s.format_registry(cx).map(|r| r.generation) == generation);
                if !current {
                    s.translated_notice(
                        NoticeLevel::Warning,
                        |l| {
                            l.label(
                                "Document or registry changed",
                                "문서 또는 레지스트리가 바뀜",
                            )
                        },
                        cx,
                    );
                    return;
                }
                let dest = path.clone();
                let write =
                    cx.background_spawn(async move { scenario_file::publish(&dest, to, &bytes) });
                cx.spawn(async move |this, cx| {
                    let done = write.await;
                    let _ = this.update(cx, |s, cx| match done {
                        Ok(()) => {
                            // A CSV whose time column is named `Timeout` was read as
                            // `WindowTime` (ADR 0066): said, as `hbs convert` says it.
                            if let Some(source) = source.as_ref().filter(|_| timeout_header) {
                                s.translated_notice(
                                    NoticeLevel::Warning,
                                    |lang| {
                                        scenario_file::timeout_header_text(
                                            source,
                                            crate::text::model_language(lang),
                                        )
                                    },
                                    cx,
                                );
                            }
                            // What the draft made: the rows that converted and the lines that
                            // did not, by reason (ADR 0056, package CSVD-G).
                            if let Some(draft) = &draft {
                                s.translated_notice(
                                    NoticeLevel::Warning,
                                    |lang| {
                                        scenario_file::draft_summary(
                                            draft,
                                            &path,
                                            crate::text::model_language(lang),
                                        )
                                    },
                                    cx,
                                );
                            }
                            if open.is_none() && s.project_folder(cx) == root {
                                s.open_document(&path, NavTarget::Start, cx);
                            }
                            if root.as_ref().is_some_and(|r| path.starts_with(r))
                                && s.project_folder(cx) == root
                                && let Err(e) = s.models.project.update(cx, |p, cx| p.rescan(cx))
                            {
                                s.error_notice(NoticeLevel::Warning, &e, cx)
                            }
                        }
                        Err(e) => s.file_error(&e, cx),
                    });
                })
                .detach();
            });
        })
        .detach();
    }
    /// Asks how to import the CSV file `path` (package CSVD-G, ADR 0056 decision 1): the whole
    /// file as before (`가져오기`), or a draft that keeps the rows that do not convert as
    /// `unconverted` lines (`초안으로 가져오기`). Cancel imports nothing.
    fn ask_import_kind(&mut self, path: PathBuf, root: Option<PathBuf>, cx: &mut Context<Self>) {
        let spec = ModalSpec::bilingual(
            ["Import test file".into(), "테스트 파일 가져오기".into()],
            [
                "Import the whole CSV, or a draft that keeps each row that does not convert as an unconverted line. A draft does not run while it has one.".into(),
                "CSV 전체를 가져오거나, 바뀌지 않는 행을 변환 안 된 줄로 남기는 초안으로 가져옵니다. 초안은 그 줄이 있는 동안 돌지 않습니다.".into(),
            ],
            None,
            vec![
                ["Cancel".into(), "취소".into()],
                ["Import".into(), "가져오기".into()],
                ["Import as draft".into(), "초안으로 가져오기".into()],
            ],
            0,
            0,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(e) => {
                self.error_notice(NoticeLevel::Error, &e, cx);
                return;
            }
        };
        match self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_prompt(IMPORT_PICK, spec, w, cx))
        }) {
            Some(Ok(_)) => self.import_source = Some((path, root)),
            Some(Err(e)) => self.error_notice(NoticeLevel::Warning, &e, cx),
            None => {}
        }
    }
    fn file_error(&mut self, e: &scenario_file::FileError, cx: &mut Context<Self>) {
        self.translated_notice(
            NoticeLevel::Error,
            |l| {
                e.message(match l {
                    hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
                    hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
                })
            },
            cx,
        );
    }
}
