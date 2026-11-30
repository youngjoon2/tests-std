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

#[derive(Clone)]
enum Input {
    External(PathBuf),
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
                                if let Err(error) = scenario_file::format_of(&path) {
                                    s.file_error(&error, cx)
                                } else if s.project_folder(cx) == root {
                                    s.begin_file_path(
                                        PathPurpose::ImportDestination(path, root),
                                        cx,
                                    )
                                }
                            }
                        }
                        Ok(None) => (),
                        Err(e) => s.notice(NoticeLevel::Error, e, cx),
                    });
                })
                .detach();
            }
            PathPurpose::ImportDestination(path, root) => {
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
                    self.destination(Input::External(path), Format::Hbt, cx)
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
            Input::External(p) => p.as_path(),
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
            Input::External(_) => None,
            Input::Open(d) => Some((d.id, d.revision)),
        };
        let root = self.project_folder(cx);
        let work = cx.background_spawn(async move {
            let selected = registry.as_ref().map(|r| r.registry.as_ref());
            match input {
                Input::External(p) => scenario_file::read(&p, to, selected),
                Input::Open(d) => scenario_file::prepare(
                    scenario_file::format_of(&d.path)?,
                    &d.text,
                    to,
                    selected,
                ),
            }
        });
        cx.spawn(async move |this, cx| {
            let answer = work.await;
            let _ = this.update(cx, |s, cx| {
                let (bytes, converted) = match answer {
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
