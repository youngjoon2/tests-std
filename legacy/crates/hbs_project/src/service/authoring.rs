use super::*;
use crate::authoring::{
    self, AuthoringError, ImportError, ImportPreview, ImportResult, OpenAuthoring,
};

#[derive(Clone)]
pub enum OpenedSource {
    Csv(Entity<OpenDocument>),
    Authoring(Entity<OpenAuthoring>),
}

impl OpenedSource {
    /// The common close-confirmation facts, without manufacturing a CSV snapshot.
    pub fn dirty(&self, cx: &gpui::App) -> bool {
        match self {
            Self::Csv(document) => document.read(cx).snapshot().dirty,
            Self::Authoring(document) => document.read(cx).snapshot().dirty,
        }
    }
    pub fn saving(&self, cx: &gpui::App) -> bool {
        match self {
            Self::Csv(document) => document.read(cx).snapshot().saving,
            Self::Authoring(document) => document.read(cx).snapshot().saving,
        }
    }
}

#[derive(Clone, Debug)]
pub enum SourceOpenError {
    Csv(ServiceError),
    Authoring(AuthoringError),
}
impl std::fmt::Display for SourceOpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "open source: {self:?}")
    }
}
impl std::error::Error for SourceOpenError {}

impl Project {
    /// Additive, format-aware entry point for F4. Existing `open` remains the CSV API.
    pub fn open_source(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<OpenedSource, SourceOpenError>> {
        if authoring::is_authoring(&path) {
            let task = self.open_authoring(path, cx);
            cx.spawn(async move |_, _| {
                task.await
                    .map(OpenedSource::Authoring)
                    .map_err(SourceOpenError::Authoring)
            })
        } else {
            let task = self.open(path, cx);
            cx.spawn(async move |_, _| {
                task.await
                    .map(OpenedSource::Csv)
                    .map_err(SourceOpenError::Csv)
            })
        }
    }

    pub fn authoring_documents(&self) -> &[Entity<OpenAuthoring>] {
        &self.authoring_documents
    }

    pub fn open_authoring(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<OpenAuthoring>, AuthoringError>> {
        let path = self.root.join(path);
        let file_turn = self.file_turn.clone();
        let task = cx.background_executor().spawn(async move {
            let turn = file_turn.clone().lock_owned().await;
            let worker = authoring::Worker::open(&path, file_turn)?;
            let snapshot = worker.snapshot();
            Ok::<_, AuthoringError>((worker, snapshot, turn))
        });
        cx.spawn(async move |entity, cx| {
            let (worker, snapshot, file_turn) = task.await?;
            let result = entity
                .update(cx, |this, cx| {
                    let identity = file_identity(&snapshot.disk);
                    for existing in &this.authoring_documents {
                        if identity.is_some()
                            && identity == file_identity(&existing.read(cx).snapshot().disk)
                        {
                            cx.background_executor()
                                .spawn(async move {
                                    drop((worker, snapshot));
                                })
                                .detach();
                            return existing.clone();
                        }
                    }
                    let document = cx.new(|cx| {
                        OpenAuthoring::new(
                            worker,
                            snapshot,
                            this.selection.clone(),
                            this.catalog.clone(),
                            cx,
                        )
                    });
                    this.authoring_documents.push(document.clone());
                    cx.notify();
                    document
                })
                .map_err(|_| AuthoringError::Closed);
            drop(file_turn);
            result
        })
    }

    pub fn close_authoring(&mut self, document: &Entity<OpenAuthoring>, cx: &mut Context<Self>) {
        self.authoring_documents
            .retain(|candidate| candidate != document);
        cx.notify();
    }

    pub fn close_source(&mut self, source: &OpenedSource, cx: &mut Context<Self>) {
        match source {
            OpenedSource::Csv(document) => self.close(document, cx),
            OpenedSource::Authoring(document) => self.close_authoring(document, cx),
        }
    }

    /// Reads only a relative CSV path inside this project's root. Does not open the result.
    pub fn preview_import(
        &self,
        relative: PathBuf,
        cx: &Context<Self>,
    ) -> Task<Result<Arc<ImportPreview>, ImportError>> {
        let root = self.root.clone();
        let identity = self.import_identity.clone();
        let turn = self.file_turn.clone();
        cx.background_executor().spawn(async move {
            let _turn = turn.lock_owned().await;
            authoring::prepare_import(&root, &relative, identity)
        })
    }

    /// Consumes the exact preview bytes. No automatic open, retry or rollback deletion.
    pub fn apply_import(
        &self,
        preview: Arc<ImportPreview>,
        cx: &Context<Self>,
    ) -> Task<Result<ImportResult, ImportError>> {
        let identity = self.import_identity.clone();
        let turn = self.file_turn.clone();
        cx.background_executor().spawn(async move {
            let _turn = turn.lock_owned().await;
            authoring::apply_import(&preview, &identity)
        })
    }
}
