//! Explicit, read-first folder replacement. No UI or automatic persistence.
use super::Workspace;
use crate::{revision::RevisionStamp, service::Project};
use gpui::{App, AppContext, Context, Entity, EntityId, Task};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscardDocument {
    pub path: PathBuf,
    pub stamp: RevisionStamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderStatus {
    Reading,
    Confirmation(Arc<Vec<DiscardDocument>>),
    Failed(String),
}

pub struct FolderChange {
    pub path: PathBuf,
    pub status: FolderStatus,
    candidate: Option<Entity<Project>>,
    original: Option<EntityId>,
}

impl Workspace {
    pub fn folder_change(&self) -> Option<&FolderChange> {
        self.folder_change.as_ref()
    }

    pub fn report_folder_error(&mut self, message: String, cx: &mut Context<Self>) {
        self.folder_request = None;
        self.folder_change = Some(FolderChange {
            path: PathBuf::new(),
            status: FolderStatus::Failed(message),
            candidate: None,
            original: self.project.as_ref().map(Entity::entity_id),
        });
        cx.notify();
    }

    pub fn cancel_folder_change(&mut self, cx: &mut Context<Self>) {
        self.folder_request = None;
        self.folder_change = None;
        cx.notify();
    }

    /// Cancellation of the picker calls no method. Exactly equal root path
    /// values refresh the current project; other spellings are new projects.
    pub fn prepare_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Task<()> {
        if !path.is_absolute() {
            self.report_folder_error("폴더의 절대 경로가 필요합니다".into(), cx);
            return Task::ready(());
        }
        let original = self.project.as_ref().map(Entity::entity_id);
        let same = self
            .project
            .as_ref()
            .filter(|p| p.read(cx).root() == path)
            .cloned();
        let candidate = same
            .clone()
            .unwrap_or_else(|| cx.new(|cx| Project::new(path.clone(), cx)));
        let token = Arc::new(());
        self.folder_request = Some(token.clone());
        self.folder_change = Some(FolderChange {
            path,
            status: FolderStatus::Reading,
            candidate: None,
            original,
        });
        cx.notify();
        let read = candidate.update(cx, |p, cx| p.refresh_directory(cx));
        cx.spawn(async move |entity, cx| {
            let result = read.await;
            let _ = entity.update(cx, |this, cx| {
                if !this
                    .folder_request
                    .as_ref()
                    .is_some_and(|t| Arc::ptr_eq(t, &token))
                    || this.project.as_ref().map(Entity::entity_id) != original
                {
                    return;
                }
                this.folder_request = None;
                if let Err(error) = result {
                    if let Some(change) = &mut this.folder_change {
                        change.status = FolderStatus::Failed(error.to_string());
                    }
                } else if same.is_some() {
                    this.folder_change = None;
                } else if let Some(change) = &mut this.folder_change {
                    change.candidate = Some(candidate);
                    this.finish_folder(false, cx);
                }
                cx.notify();
            });
        })
    }

    pub fn confirm_folder_change(&mut self, cx: &mut Context<Self>) {
        self.finish_folder(true, cx);
    }

    fn discard_documents(&self, cx: &App) -> Result<Vec<DiscardDocument>, String> {
        let mut dirty = Vec::new();
        if let Some(project) = &self.project {
            for document in project.read(cx).documents() {
                let snapshot = document.read(cx).snapshot();
                if snapshot.saving {
                    return Err(format!(
                        "저장 중인 문서가 있어 바꾸지 않았습니다: {} · 저장이 끝난 뒤 다시 여세요",
                        snapshot.disk.path().display()
                    ));
                }
                if snapshot.dirty {
                    dirty.push(DiscardDocument {
                        path: snapshot.disk.path().to_path_buf(),
                        stamp: snapshot.stamp.clone(),
                    });
                }
            }
        }
        Ok(dirty)
    }

    fn finish_folder(&mut self, confirmed: bool, cx: &mut Context<Self>) {
        let Some(change) = &self.folder_change else {
            return;
        };
        if change.candidate.is_none()
            || change.original != self.project.as_ref().map(Entity::entity_id)
        {
            return;
        }
        let dirty = self.discard_documents(cx);
        let Some(change) = &mut self.folder_change else {
            return;
        };
        match dirty {
            Err(reason) => {
                change.status = FolderStatus::Failed(reason);
                change.candidate = None;
            }
            Ok(dirty) => {
                let approved = confirmed
                    && matches!(&change.status, FolderStatus::Confirmation(shown) if shown.as_ref() == &dirty);
                if !dirty.is_empty() && !approved {
                    change.status = FolderStatus::Confirmation(Arc::new(dirty));
                } else if let Some(project) = change.candidate.take() {
                    self.set_project(Some(project), cx);
                }
            }
        }
        cx.notify();
    }
}
