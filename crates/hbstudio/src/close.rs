//! One close policy for the native close request and the app menu.
//! Only model requests perform IO; document events drive save completion.
use gpui::{App, Context, Entity, EntityId, PromptButton, PromptLevel, Subscription, Window};
use hbs_project::{
    SaveError,
    connection::ConnectionService,
    conversation::ConversationService,
    run_control::RunControlService,
    service::{DocumentCommand, DocumentEvent, OpenDocument, OperationResult, Project},
    workspace::Workspace,
};
use hbs_view_slot::SlotPanel;
use hbs_view_source::SourceView;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

// ST-3: keep the native dialog readable at ordinary desktop sizes. The count of
// omitted documents stays explicit; this is only a presentation limit.
const DOCUMENT_LIMIT: usize = 8;
const SAVE: &str = "저장하고 닫기";
const DISCARD: &str = "저장하지 않고 닫기";
const CANCEL: &str = "취소";
const DRAFT: &str = "편집 중인 입력을 먼저 확정하거나 취소하고, 미리보기를 반영하거나 버리세요";

mod services;

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Confirming {
        saving: HashSet<EntityId>,
        issues: Vec<String>,
    },
    Waiting(Closing),
    Reporting(Option<Closing>),
    ServicesWaiting {
        prompt_open: bool,
    },
    ServicesReporting,
    Closed,
}

struct Closing {
    save: bool,
    pending: HashSet<EntityId>,
    issues: Vec<String>,
    failed: bool,
}

struct Watched {
    document: Entity<OpenDocument>,
    last_issue: Option<String>,
    _events: Subscription,
}

pub(super) struct CloseGuard {
    workspace: Entity<Workspace>,
    conversation: Entity<ConversationService>,
    control: Entity<RunControlService>,
    connection: Entity<ConnectionService>,
    services: Option<services::ClosingServices>,
    source: Option<Entity<SourceView>>,
    slot: Option<Entity<SlotPanel>>,
    project: Option<(Entity<Project>, Subscription)>,
    documents: HashMap<EntityId, Watched>,
    phase: Phase,
}

impl CloseGuard {
    pub fn new(
        workspace: Entity<Workspace>,
        conversation: Entity<ConversationService>,
        control: Entity<RunControlService>,
        connection: Entity<ConnectionService>,
    ) -> Self {
        Self {
            workspace,
            conversation,
            control,
            connection,
            services: None,
            source: None,
            slot: None,
            project: None,
            documents: HashMap::new(),
            phase: Phase::Idle,
        }
    }

    pub fn set_source(&mut self, source: Entity<SourceView>) {
        self.source = Some(source);
    }

    pub fn set_slot(&mut self, slot: Entity<SlotPanel>) {
        self.slot = Some(slot);
    }

    fn closed(&mut self) {
        self.phase = Phase::Closed;
        // A platform close callback can outlive its window. It must not retain
        // the old Project and its run-state lease after teardown is complete.
        self.project = None;
        self.documents.clear();
        self.source = None;
        self.slot = None;
        self.services = None;
    }

    pub fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_in(&self.conversation, window, |this, _, window, cx| {
            this.services_changed(window, cx);
        })
        .detach();
        cx.observe_in(&self.control, window, |this, _, window, cx| {
            this.services_changed(window, cx);
        })
        .detach();
        cx.observe_in(&self.workspace, window, |this, _, window, cx| {
            this.sync_documents(window, cx);
        })
        .detach();
        self.sync_documents(window, cx);
    }

    fn open_documents(&self, cx: &App) -> Vec<Entity<OpenDocument>> {
        self.workspace
            .read(cx)
            .project()
            .map(|project| project.read(cx).documents().to_vec())
            .unwrap_or_default()
    }

    fn drafts(&self, cx: &App) -> Vec<Entity<OpenDocument>> {
        let mut documents = self
            .source
            .as_ref()
            .map(|source| source.read(cx).uncommitted_documents())
            .unwrap_or_default();
        if let Some(slot) = &self.slot {
            for document in slot.read(cx).uncommitted_documents() {
                if !documents.contains(&document) {
                    documents.push(document);
                }
            }
        }
        documents
    }

    fn sync_documents(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let project = self.workspace.read(cx).project().cloned();
        if self.project.as_ref().map(|(project, _)| project) != project.as_ref() {
            self.project = project.map(|project| {
                let subscription = cx.observe_in(&project, window, |this, _, window, cx| {
                    this.sync_documents(window, cx);
                });
                (project, subscription)
            });
        }
        let documents = self.open_documents(cx);
        let current: HashSet<_> = documents.iter().map(|d| d.entity_id()).collect();
        self.documents.retain(|id, watched| {
            current.contains(id)
                || watched.document.read(cx).snapshot().saving
                || matches!(&self.phase, Phase::Waiting(closing) if closing.pending.contains(id))
        });
        for document in documents {
            self.documents
                .entry(document.entity_id())
                .or_insert_with(|| {
                    let last_issue = document
                        .read(cx)
                        .disk_observation()
                        .and_then(|receipt| save_issue(&receipt.result))
                        .map(|(_, text)| text);
                    let events = cx.subscribe_in(
                        &document,
                        window,
                        |this, document, event: &DocumentEvent, window, cx| {
                            this.document_event(document, &event.0.result, window, cx);
                        },
                    );
                    Watched {
                        document,
                        last_issue,
                        _events: events,
                    }
                });
        }
    }

    /// True permits synchronous native closing. Async answers close explicitly.
    pub fn request(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if matches!(self.phase, Phase::ServicesWaiting { prompt_open: false }) {
            self.repeat_services_close(window, cx);
            return false;
        }
        if !matches!(self.phase, Phase::Idle) {
            return false;
        }
        self.sync_documents(window, cx);
        let mut documents = self.open_documents(cx);
        let drafts = self.drafts(cx);
        let draft = !drafts.is_empty();
        for document in &drafts {
            if !documents.contains(document) {
                documents.push(document.clone());
            }
        }
        let unsaved: Vec<_> = documents
            .iter()
            .filter(|d| {
                let snapshot = d.read(cx).snapshot();
                snapshot.dirty || snapshot.saving || drafts.contains(d)
            })
            .collect();
        if unsaved.is_empty() && !draft {
            return self.close_services(window, cx);
        }
        let paths: Vec<_> = unsaved
            .iter()
            .map(|d| d.read(cx).snapshot().disk.path().to_owned())
            .collect();
        let rows: Vec<_> = unsaved
            .iter()
            .zip(&paths)
            .map(|(document, path)| {
                let snapshot = document.read(cx).snapshot();
                let mut line = format!(
                    "• {} · {}",
                    document_label(path, &paths),
                    if snapshot.saving {
                        "저장 중"
                    } else if snapshot.dirty {
                        "미저장"
                    } else {
                        "확정 전 입력·미반영 미리보기"
                    }
                );
                if let Some(issue) = self
                    .documents
                    .get(&document.entity_id())
                    .and_then(|d| d.last_issue.as_ref())
                {
                    line.push_str(&format!("\n  마지막 저장: {issue}"));
                }
                line
            })
            .collect();
        let mut detail = limited_lines(&rows);
        if draft {
            detail.push_str(&format!("\n\n{DRAFT}."));
        }
        self.phase = Phase::Confirming {
            saving: unsaved
                .iter()
                .filter(|d| d.read(cx).snapshot().saving)
                .map(|d| d.entity_id())
                .collect(),
            issues: Vec::new(),
        };
        let answers = close_buttons(draft);
        let response = window.prompt(
            PromptLevel::Warning,
            "저장하지 않은 편집이 있습니다.",
            Some(&detail),
            &answers,
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            // A dropped sender, unsupported dialog, or any non-answer is Cancel.
            let answer = response
                .await
                .ok()
                .and_then(|index| answers.get(index))
                .map(|b| b.label().to_string());
            let _ = entity.update_in(cx, |this, window, cx| {
                this.answer(answer.as_deref(), window, cx)
            });
        })
        .detach();
        false
    }

    fn answer(&mut self, answer: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Confirming { issues, .. } = std::mem::take(&mut self.phase) else {
            return;
        };
        let save = match answer {
            Some(SAVE) => true,
            Some(DISCARD) => false,
            _ => return,
        };
        if save && !self.drafts(cx).is_empty() {
            self.report(DRAFT, None, window, cx);
            return;
        }
        self.sync_documents(window, cx);
        let mut closing = Closing {
            save,
            pending: HashSet::new(),
            issues: if save { Vec::new() } else { issues },
            failed: false,
        };
        let mut requests = Vec::new();
        for watched in self.documents.values() {
            let document = &watched.document;
            let snapshot = document.read(cx).snapshot();
            if snapshot.saving {
                closing.pending.insert(document.entity_id());
            } else if save && snapshot.dirty {
                closing.pending.insert(document.entity_id());
                requests.push(document.clone());
            }
        }
        self.phase = Phase::Waiting(closing);
        for document in requests {
            let operation = document.read(cx).submit(DocumentCommand::Save);
            cx.spawn_in(window, async move |entity, cx| {
                let result = operation.await;
                // Saved is handled by its lossless DocumentEvent. A rejected or
                // closed request has no Saved event, so keep that cause as well.
                let error = match result {
                    Err(error) => Some(error.to_string()),
                    Ok(receipt) => match &receipt.result {
                        OperationResult::Saved(_) => None,
                        other => Some(format!("저장 요청 거절: {other:?}")),
                    },
                };
                if let Some(error) = error {
                    let _ = entity.update_in(cx, |this, window, cx| {
                        if let Phase::Waiting(closing) = &mut this.phase
                            && closing.pending.remove(&document.entity_id())
                        {
                            closing.failed = true;
                            closing.issues.push(format!(
                                "{}: {error}",
                                document.read(cx).snapshot().disk.path().display()
                            ));
                        }
                        this.finish(window, cx);
                    });
                }
            })
            .detach();
        }
        self.finish(window, cx);
    }

    fn document_event(
        &mut self,
        document: &Entity<OpenDocument>,
        result: &OperationResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = document.entity_id();
        if matches!(
            result,
            OperationResult::Saved(_) | OperationResult::Reloaded(Ok(()))
        ) && let Some(watched) = self.documents.get_mut(&id)
        {
            watched.last_issue = save_issue(result).map(|(_, text)| text);
        }
        let issue = save_issue(result).map(|(failed, text)| {
            (
                failed,
                format!(
                    "{}: {text}",
                    document.read(cx).snapshot().disk.path().display()
                ),
            )
        });
        match &mut self.phase {
            Phase::Confirming { saving, issues } => {
                if matches!(result, OperationResult::Saving) {
                    saving.insert(id);
                }
                if matches!(result, OperationResult::Saved(_))
                    && saving.remove(&id)
                    && let Some((_, text)) = issue
                {
                    issues.push(text);
                }
            }
            Phase::Waiting(closing) | Phase::Reporting(Some(closing)) => {
                if matches!(result, OperationResult::Saving) {
                    closing.pending.insert(id);
                }
                if matches!(result, OperationResult::Saved(_))
                    && closing.pending.remove(&id)
                    && let Some((failed, text)) = issue
                {
                    closing.failed |= failed;
                    closing.issues.push(text);
                }
            }
            _ => {}
        }
        self.finish(window, cx);
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Waiting(closing) = &mut self.phase else {
            return;
        };
        // Also retain saves started while the confirmation/result dialog was up.
        for watched in self.documents.values() {
            if watched.document.read(cx).snapshot().saving {
                closing.pending.insert(watched.document.entity_id());
            }
        }
        if !closing.pending.is_empty() {
            return;
        }
        let Phase::Waiting(mut closing) = std::mem::take(&mut self.phase) else {
            return;
        };
        let new_unsaved = closing.save
            && (!self.drafts(cx).is_empty()
                || self
                    .open_documents(cx)
                    .iter()
                    .any(|d| d.read(cx).snapshot().dirty));
        if new_unsaved && !closing.failed {
            closing
                .issues
                .push("새 미저장 편집이 있습니다. 창을 닫지 않았습니다.".into());
        }
        let may_close = !closing.save || (!closing.failed && !new_unsaved);
        if !closing.issues.is_empty() {
            let detail = limited_lines(&closing.issues);
            self.report(&detail, may_close.then_some(closing.save), window, cx);
        } else if may_close && self.close_services(window, cx) {
            window.remove_window();
        }
    }

    fn report(
        &mut self,
        detail: &str,
        close_after: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.phase = Phase::Reporting(close_after.map(|save| {
            Closing {
                save,
                pending: self
                    .documents
                    .values()
                    .filter(|watched| watched.document.read(cx).snapshot().saving)
                    .map(|watched| watched.document.entity_id())
                    .collect(),
                issues: Vec::new(),
                failed: false,
            }
        }));
        let response = window.prompt(
            PromptLevel::Warning,
            "닫기 전 저장 결과",
            Some(detail),
            &[PromptButton::ok("확인")],
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            let acknowledged = matches!(response.await, Ok(0));
            let _ = entity.update_in(cx, |this, window, cx| {
                let Phase::Reporting(closing) = std::mem::take(&mut this.phase) else {
                    return;
                };
                if acknowledged && let Some(closing) = closing {
                    this.sync_documents(window, cx);
                    this.phase = Phase::Waiting(closing);
                    this.finish(window, cx);
                }
            });
        })
        .detach();
    }
}

fn close_buttons(draft: bool) -> Vec<PromptButton> {
    if draft {
        // Never make discard the default when saving is unavailable.
        vec![PromptButton::cancel(CANCEL), PromptButton::new(DISCARD)]
    } else {
        vec![
            PromptButton::ok(SAVE),
            PromptButton::new(DISCARD),
            PromptButton::cancel(CANCEL),
        ]
    }
}

fn document_label(path: &Path, paths: &[PathBuf]) -> String {
    if paths
        .iter()
        .filter(|p| p.file_name() == path.file_name())
        .count()
        > 1
    {
        path.display().to_string()
    } else {
        path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

fn limited_lines(lines: &[String]) -> String {
    let mut text = lines
        .iter()
        .take(DOCUMENT_LIMIT)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    if lines.len() > DOCUMENT_LIMIT {
        text.push_str(&format!("\n외 {}개", lines.len() - DOCUMENT_LIMIT));
    }
    text
}

/// Do not Debug-format DiskSnapshot: it contains the entire document's bytes.
fn save_issue(result: &OperationResult) -> Option<(bool, String)> {
    match result {
        OperationResult::Saved(Err(SaveError::Conflict {
            observed,
            cleanup_errors,
        })) => Some((
            true,
            format!(
                "바깥 변경으로 저장하지 않았습니다: {}{}",
                observed.path().display(),
                cleanup_detail(cleanup_errors)
            ),
        )),
        OperationResult::Saved(Err(SaveError::Failed {
            cause,
            original_path,
            cleanup_errors,
        })) => Some((
            true,
            format!(
                "저장 실패: {cause} · 원본 위치: {}{}",
                original_path.display(),
                cleanup_detail(cleanup_errors)
            ),
        )),
        OperationResult::Saved(Ok(saved)) => saved
            .remaining_backup
            .as_ref()
            .map(|error| (false, format!("저장됨 · 백업 정리 실패: {error}"))),
        _ => None,
    }
}

fn cleanup_detail(errors: &[hbs_project::FileError]) -> String {
    if errors.is_empty() {
        String::new()
    } else {
        format!(
            " · 정리 실패: {}",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        )
    }
}

#[cfg(test)]
mod tests;
