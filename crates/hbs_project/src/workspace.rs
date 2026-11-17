//! The app's opened project and visible document. Views share this entity.
use crate::service::{OpenDocument, Project, ServiceError};
use gpui::{AppContext, Context, Entity, Subscription, Task};
use std::{path::PathBuf, sync::Arc};

mod folders;
pub use folders::{DiscardDocument, FolderChange, FolderStatus};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceError {
    AbsoluteFileRequired(PathBuf),
    RelativeFileRequired(PathBuf),
    ProjectNotOpen,
    DocumentNotOpen,
    Superseded,
    FilePicker(String),
    Service(ServiceError),
}
impl std::fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AbsoluteFileRequired(path) => {
                write!(f, "파일의 절대 경로가 필요합니다: {}", path.display())
            }
            Self::RelativeFileRequired(path) => write!(
                f,
                "프로젝트 아래 상대 파일 경로가 필요합니다: {}",
                path.display()
            ),
            Self::ProjectNotOpen => f.write_str("열린 폴더 없음"),
            Self::DocumentNotOpen => f.write_str("현재 프로젝트에서 열지 않은 문서입니다"),
            Self::Superseded => f.write_str("그사이 프로젝트 또는 열기 요청이 바뀌었습니다"),
            Self::FilePicker(reason) => write!(f, "파일 고르기 실패: {reason}"),
            Self::Service(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for WorkspaceError {}

#[derive(Default)]
pub struct Workspace {
    pub(crate) conversation: Option<Entity<crate::conversation::ConversationService>>,
    project: Option<Entity<Project>>,
    project_generation: ProjectGeneration,
    visible: Option<Entity<OpenDocument>>,
    observation: Option<Subscription>,
    opening: Option<Arc<()>>,
    open_error: Option<WorkspaceError>,
    folder_change: Option<FolderChange>,
    folder_request: Option<Arc<()>>,
}
/// Tracks replacements even when GPUI coalesces A -> B -> A notifications.
#[derive(Clone, Debug, Default)]
pub struct ProjectGeneration(Arc<()>);
impl PartialEq for ProjectGeneration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ProjectGeneration {}
impl Workspace {
    pub fn project_generation(&self) -> &ProjectGeneration {
        &self.project_generation
    }
    pub fn project(&self) -> Option<&Entity<Project>> {
        self.project.as_ref()
    }
    pub fn visible(&self) -> Option<&Entity<OpenDocument>> {
        self.visible.as_ref()
    }
    pub fn is_opening(&self) -> bool {
        self.opening.is_some()
    }
    pub fn open_error(&self) -> Option<&WorkspaceError> {
        self.open_error.as_ref()
    }
    pub fn report_open_error(&mut self, error: WorkspaceError, cx: &mut Context<Self>) {
        self.open_error = Some(error);
        cx.notify();
    }

    pub fn set_project(&mut self, project: Option<Entity<Project>>, cx: &mut Context<Self>) {
        if self.project == project {
            return;
        }
        self.observation = project.as_ref().map(|project| {
            cx.observe(project, |this, project, cx| {
                if this
                    .visible
                    .as_ref()
                    .is_some_and(|doc| !project.read(cx).documents().contains(doc))
                {
                    this.visible = None;
                    cx.notify();
                }
            })
        });
        self.project = project;
        self.folder_change = None;
        self.folder_request = None;
        self.project_generation = ProjectGeneration::default();
        self.visible = None;
        self.opening = None;
        self.open_error = None;
        cx.notify();
    }

    pub fn show_document(
        &mut self,
        document: Option<Entity<OpenDocument>>,
        cx: &mut Context<Self>,
    ) -> Result<(), WorkspaceError> {
        if let Some(document) = &document
            && !self
                .project
                .as_ref()
                .is_some_and(|p| p.read(cx).documents().contains(document))
        {
            return Err(WorkspaceError::DocumentNotOpen);
        }
        if self.visible != document {
            self.visible = document;
            cx.notify();
        }
        Ok(())
    }

    /// Opens through T061 only. Latest explicit open chooses the visible document;
    /// no failed open replaces an existing document with an invented blank file.
    pub fn open_path(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<OpenDocument>, WorkspaceError>> {
        if !path.is_absolute() || path.parent().is_none() || path.file_name().is_none() {
            let error = WorkspaceError::AbsoluteFileRequired(path);
            self.opening = None;
            self.open_error = Some(error.clone());
            cx.notify();
            return Task::ready(Err(error));
        }
        let project = match &self.project {
            Some(project) => project.clone(),
            None => {
                // Validated above. No filesystem access or inferred fallback root.
                let Some(root) = path.parent() else {
                    return Task::ready(Err(WorkspaceError::AbsoluteFileRequired(path)));
                };
                let project = cx.new(|cx| Project::new(root.to_path_buf(), cx));
                self.set_project(Some(project.clone()), cx);
                project
            }
        };
        self.open_document(project, path, cx)
    }

    /// T065: preserve the tree's root-relative OsString path. Both file-opening
    /// entry points use the same latest-request publication and error state.
    pub fn open_entry(
        &mut self,
        relative: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<OpenDocument>, WorkspaceError>> {
        let error = if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|part| !matches!(part, std::path::Component::Normal(_)))
        {
            Some(WorkspaceError::RelativeFileRequired(relative.clone()))
        } else if self.project.is_none() {
            Some(WorkspaceError::ProjectNotOpen)
        } else {
            None
        };
        if let Some(error) = error {
            self.opening = None;
            self.report_open_error(error.clone(), cx);
            return Task::ready(Err(error));
        }
        let Some(project) = self.project.clone() else {
            return Task::ready(Err(WorkspaceError::ProjectNotOpen));
        };
        self.open_document(project, relative, cx)
    }

    fn open_document(
        &mut self,
        project: Entity<Project>,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<OpenDocument>, WorkspaceError>> {
        let token = Arc::new(());
        self.opening = Some(token.clone());
        self.open_error = None;
        cx.notify();
        let task = project.update(cx, |project, cx| project.open(path, cx));
        cx.spawn(async move |entity, cx| {
            let result = task.await.map_err(WorkspaceError::Service);
            entity
                .update(cx, |this, cx| {
                    if this.project.as_ref() != Some(&project)
                        || !this
                            .opening
                            .as_ref()
                            .is_some_and(|current| Arc::ptr_eq(current, &token))
                    {
                        return Err(WorkspaceError::Superseded);
                    }
                    this.opening = None;
                    match &result {
                        Ok(document) => {
                            this.show_document(Some(document.clone()), cx)?;
                        }
                        Err(error) => this.open_error = Some(error.clone()),
                    }
                    cx.notify();
                    result
                })
                .map_err(|_| WorkspaceError::Service(ServiceError::Closed))?
        })
    }
}

#[cfg(test)]
mod tests;
