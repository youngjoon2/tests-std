//! Foreground publication of background-owned document editing and explicit IO.
use crate::{
    Detection, DirectoryListing, DiskSnapshot, DiskState, FileError, OpenedFile, SaveError, Saved,
    derived::DerivedModel,
    revision::{DocumentId, EditorId, Freshness, RevisionStamp},
    selection::SelectionModel,
};
use futures::{
    FutureExt, StreamExt,
    channel::{mpsc, oneshot},
    future::BoxFuture,
    lock::{Mutex as AsyncMutex, OwnedMutexGuard},
};
use gpui::{AppContext, Context, Entity, EventEmitter, Task};
use hbs_agent::{ApplyError, Proposal};
use hbs_catalog::Catalog;
use hbs_doc::{Document, Edit, EditError, EditOutcome, Editor};
use std::{path::PathBuf, sync::Arc};

mod authoring;
mod slots;
pub use authoring::{OpenedSource, SourceOpenError};

/// Immutable, already prepared values. Reading this in render performs no IO or parsing.
#[derive(Clone, Debug)]
pub struct DocumentSnapshot {
    pub stamp: RevisionStamp,
    pub document: Arc<Document>,
    pub saved_document: Arc<Document>,
    pub disk: Arc<DiskSnapshot>,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub saving: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceError {
    Closed,
    File(FileError),
    SaveInProgress,
    RunOpening,
    Stale {
        requested: RevisionStamp,
        current: RevisionStamp,
    },
    Edit(EditError),
    Proposal(ApplyError),
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "model service: {self:?}")
    }
}
impl std::error::Error for ServiceError {}

/// Requests are applied in send order. Unbound edits address the state after all
/// preceding requests; use `base` for coordinates originating in a displayed snapshot.
pub enum DocumentCommand {
    Edit {
        base: Option<RevisionStamp>,
        edits: Vec<Edit>,
    },
    ApplyProposal {
        base: RevisionStamp,
        proposal: Arc<Proposal>,
        selected: Vec<usize>,
    },
    Undo,
    Redo,
    Save,
    DetectChange,
    Reload,
    #[cfg(test)]
    GateSave(oneshot::Receiver<()>),
    #[cfg(test)]
    Pause(oneshot::Receiver<()>),
}

#[derive(Clone, Debug)]
pub enum OperationResult {
    Edited(Result<EditOutcome, ServiceError>),
    Saving,
    Saved(Result<Saved, SaveError>),
    Detected(Detection),
    Reloaded(Result<(), FileError>),
    Rejected(ServiceError),
    #[cfg(test)]
    Controlled,
}

#[derive(Clone, Debug)]
pub struct OperationReceipt {
    /// For save completion this is the saved input; `current` includes intervening edits.
    pub source: RevisionStamp,
    pub current: RevisionStamp,
    pub result: OperationResult,
}

/// Unlike observe (which can coalesce), every completion carries its own revision.
#[derive(Clone, Debug)]
pub struct DocumentEvent(pub Arc<OperationReceipt>);

pub type Operation = BoxFuture<'static, Result<Arc<OperationReceipt>, ServiceError>>;
type Reply = oneshot::Sender<Arc<OperationReceipt>>;
struct Request {
    command: QueuedCommand,
    reply: Reply,
}
enum QueuedCommand {
    Document(DocumentCommand),
    Slot(Arc<crate::slots::SlotPreview>),
}
struct Publication {
    snapshot: DocumentSnapshot,
    receipt: OperationReceipt,
    reply: Option<Reply>,
    // Serializes our own file replacement with open dedup, through foreground publication.
    _file_turn: Option<OwnedMutexGuard<()>>,
}

struct Worker {
    id: DocumentId,
    editor_id: EditorId,
    editor: Editor,
    saved: Arc<Document>,
    disk: Arc<DiskSnapshot>,
    saving: bool,
    file_turn: Arc<AsyncMutex<()>>,
    #[cfg(test)]
    save_gate: Option<oneshot::Receiver<()>>,
}

impl Worker {
    fn new(opened: OpenedFile, file_turn: Arc<AsyncMutex<()>>) -> Self {
        let editor = Editor::new(opened.document);
        Self {
            id: DocumentId::new(),
            editor_id: EditorId::new(),
            saved: editor.snapshot(),
            editor,
            disk: Arc::new(opened.disk),
            saving: false,
            file_turn,
            #[cfg(test)]
            save_gate: None,
        }
    }
    fn stamp(&self) -> RevisionStamp {
        RevisionStamp::new(
            self.id.clone(),
            self.editor_id.clone(),
            self.editor.revision(),
        )
    }
    fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot {
            stamp: self.stamp(),
            document: self.editor.snapshot(),
            saved_document: self.saved.clone(),
            disk: self.disk.clone(),
            dirty: !self.editor.document().same_content(&self.saved),
            can_undo: self.editor.can_undo(),
            can_redo: self.editor.can_redo(),
            saving: self.saving,
        }
    }
    fn check(&self, base: &RevisionStamp) -> Result<(), ServiceError> {
        let current = self.stamp();
        if base.freshness(&current) == Freshness::Current {
            Ok(())
        } else {
            Err(ServiceError::Stale {
                requested: base.clone(),
                current,
            })
        }
    }
    fn publish(
        &self,
        sender: &mpsc::UnboundedSender<Publication>,
        source: RevisionStamp,
        result: OperationResult,
        reply: Option<Reply>,
        file_turn: Option<OwnedMutexGuard<()>>,
    ) -> bool {
        sender
            .unbounded_send(Publication {
                snapshot: self.snapshot(),
                receipt: OperationReceipt {
                    source,
                    current: self.stamp(),
                    result,
                },
                reply,
                _file_turn: file_turn,
            })
            .is_ok()
    }

    async fn run(
        mut self,
        mut requests: mpsc::UnboundedReceiver<Request>,
        publications: mpsc::UnboundedSender<Publication>,
        executor: gpui::BackgroundExecutor,
    ) {
        // A save owns a snapshot, not the Editor. Edits continue while its IO is suspended.
        let mut save = futures::future::pending::<SaveCompletion>().boxed().fuse();
        loop {
            futures::select_biased! {
                completed = save => {
                    self.saving = false;
                    if let Ok(saved) = &completed.result {
                        self.saved = completed.document;
                        self.disk = Arc::new(saved.disk.clone());
                    }
                    if !self.publish(&publications, completed.source,
                        OperationResult::Saved(completed.result), Some(completed.reply), Some(completed.file_turn)) { break; }
                },
                request = requests.next().fuse() => {
                    let Some(Request { command, reply }) = request else { break; };
                    let source = self.stamp();
                    let command = match command {
                        QueuedCommand::Document(command) => command,
                        QueuedCommand::Slot(preview) => {
                            let result = self.check(&preview.stamp).and_then(|()|
                                self.editor.apply(&preview.edits).map_err(ServiceError::Edit));
                            if !self.publish(&publications, source, OperationResult::Edited(result), Some(reply), None) { break; }
                            continue;
                        }
                    };
                    let mut file_turn = None;
                    let result = match command {
                        DocumentCommand::Edit { base, edits } => {
                            let result = base.as_ref().map_or(Ok(()), |base| self.check(base))
                                .and_then(|()| self.editor.apply(&edits).map_err(ServiceError::Edit));
                            OperationResult::Edited(result)
                        }
                        DocumentCommand::ApplyProposal { base, proposal, selected } => {
                            let result = self.check(&base).and_then(|()|
                                proposal.apply(&mut self.editor, &selected).map_err(ServiceError::Proposal));
                            OperationResult::Edited(result)
                        }
                        DocumentCommand::Undo => OperationResult::Edited(self.editor.undo().map_err(ServiceError::Edit)),
                        DocumentCommand::Redo => OperationResult::Edited(self.editor.redo().map_err(ServiceError::Edit)),
                        DocumentCommand::Save if self.saving => OperationResult::Rejected(ServiceError::SaveInProgress),
                        DocumentCommand::Save => {
                            self.saving = true;
                            let document = self.editor.snapshot();
                            let disk = self.disk.clone();
                            let saved_source = source.clone();
                            let turn = self.file_turn.clone();
                            #[cfg(test)]
                            let gate = self.save_gate.take();
                            let task = executor.spawn(async move {
                                let file_turn = turn.lock_owned().await;
                                #[cfg(test)]
                                if let Some(gate) = gate { let _ = gate.await; }
                                let result = crate::save_file(&disk, &document);
                                SaveCompletion { document, source: saved_source, result, reply, file_turn }
                            });
                            save = task.boxed().fuse();
                            if !self.publish(&publications, source, OperationResult::Saving, None, None) { break; }
                            continue;
                        }
                        DocumentCommand::DetectChange => OperationResult::Detected(crate::detect_change(&self.disk)),
                        DocumentCommand::Reload if self.saving => OperationResult::Rejected(ServiceError::SaveInProgress),
                        DocumentCommand::Reload => {
                            file_turn = Some(self.file_turn.clone().lock_owned().await);
                            let result = crate::open_file(self.disk.path()).map(|opened| {
                                self.editor = Editor::new(opened.document);
                                self.editor_id = EditorId::new();
                                self.saved = self.editor.snapshot();
                                self.disk = Arc::new(opened.disk);
                            });
                            OperationResult::Reloaded(result)
                        }
                        #[cfg(test)]
                        DocumentCommand::GateSave(gate) => { self.save_gate = Some(gate); OperationResult::Controlled }
                        #[cfg(test)]
                        DocumentCommand::Pause(gate) => { let _ = gate.await; OperationResult::Controlled }
                    };
                    if !self.publish(&publications, source, result, Some(reply), file_turn) { break; }
                },
            }
        }
    }
}

struct SaveCompletion {
    source: RevisionStamp,
    document: Arc<Document>,
    result: Result<Saved, SaveError>,
    reply: Reply,
    file_turn: OwnedMutexGuard<()>,
}

pub struct OpenDocument {
    snapshot: DocumentSnapshot,
    last_operation: Option<Arc<OperationReceipt>>,
    /// Last explicit disk observation or save conflict/failure, retained across edits.
    disk_observation: Option<Arc<OperationReceipt>>,
    requests: mpsc::UnboundedSender<Request>,
    derived: Entity<DerivedModel>,
    selection: Entity<SelectionModel>,
    catalog: Option<Arc<Catalog>>,
    slots: slots::SlotPreviews,
    replay: Entity<crate::replay::ReplayModel>,
    _worker: Task<()>,
    _publications: Task<()>,
}

impl EventEmitter<DocumentEvent> for OpenDocument {}

impl OpenDocument {
    fn new(
        worker: Worker,
        snapshot: DocumentSnapshot,
        selection: Entity<SelectionModel>,
        catalog: Option<Arc<Catalog>>,
        replay: Entity<crate::replay::ReplayModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let derived = cx.new(|cx| {
            DerivedModel::new(
                snapshot.stamp.clone(),
                snapshot.document.clone(),
                catalog.clone(),
                cx,
            )
        });
        let (sender, receiver) = mpsc::unbounded();
        let (publications, mut updates) = mpsc::unbounded::<Publication>();
        let executor = cx.background_executor().clone();
        let task = executor.spawn(worker.run(receiver, publications, executor.clone()));
        let update_task = cx.spawn(async move |entity, cx| {
            while let Some(publication) = updates.next().await {
                if entity
                    .update(cx, |this, cx| this.publish(publication, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            snapshot,
            last_operation: None,
            disk_observation: None,
            requests: sender,
            derived,
            selection,
            catalog,
            slots: slots::SlotPreviews::default(),
            replay,
            _worker: task,
            _publications: update_task,
        }
    }

    fn publish(&mut self, publication: Publication, cx: &mut Context<Self>) {
        let Publication {
            snapshot,
            receipt,
            reply,
            _file_turn,
        } = publication;
        let retired = std::mem::replace(&mut self.snapshot, snapshot);
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        let receipt = Arc::new(receipt);
        if matches!(
            receipt.result,
            OperationResult::Saved(_) | OperationResult::Detected(_) | OperationResult::Reloaded(_)
        ) {
            self.disk_observation = Some(receipt.clone());
        }
        self.last_operation = Some(receipt.clone());
        self.derived.update(cx, |model, cx| {
            model.update_input(
                self.snapshot.stamp.clone(),
                self.snapshot.document.clone(),
                self.catalog.clone(),
                cx,
            )
        });
        self.selection.update(cx, |model, cx| {
            model.refresh(
                self.snapshot.stamp.clone(),
                self.snapshot.document.clone(),
                cx,
            )
        });
        self.replay.update(cx, |model, cx| {
            model.observe_document(
                &self.snapshot,
                self.derived.read(cx).catalog_generation().clone(),
                cx,
            );
        });
        cx.notify();
        cx.emit(DocumentEvent(receipt.clone()));
        if let Some(reply) = reply {
            let _ = reply.send(receipt);
        }
        drop(_file_turn);
    }

    pub fn snapshot(&self) -> &DocumentSnapshot {
        &self.snapshot
    }
    pub fn last_operation(&self) -> Option<&Arc<OperationReceipt>> {
        self.last_operation.as_ref()
    }
    pub fn disk_observation(&self) -> Option<&Arc<OperationReceipt>> {
        self.disk_observation.as_ref()
    }
    pub fn derived(&self) -> &Entity<DerivedModel> {
        &self.derived
    }

    /// Dropping the returned future does not retract an already submitted request.
    /// A receipt becomes ready only after its completed state is published.
    pub fn submit(&self, command: DocumentCommand) -> Operation {
        self.enqueue(QueuedCommand::Document(command))
    }

    fn enqueue(&self, command: QueuedCommand) -> Operation {
        let (reply, response) = oneshot::channel();
        if self
            .requests
            .unbounded_send(Request { command, reply })
            .is_err()
        {
            return futures::future::ready(Err(ServiceError::Closed)).boxed();
        }
        async move { response.await.map_err(|_| ServiceError::Closed) }.boxed()
    }

    fn set_catalog(&mut self, catalog: Option<Arc<Catalog>>, cx: &mut Context<Self>) {
        self.catalog = catalog;
        self.derived.update(cx, |model, cx| {
            model.update_input(
                self.snapshot.stamp.clone(),
                self.snapshot.document.clone(),
                self.catalog.clone(),
                cx,
            )
        });
        self.replay.update(cx, |model, cx| {
            model.observe_document(
                &self.snapshot,
                self.derived.read(cx).catalog_generation().clone(),
                cx,
            );
        });
        cx.notify();
    }
}

/// Owns one opened folder, its opened documents and the single shared selection.
pub struct Project {
    root: PathBuf,
    documents: Vec<Entity<OpenDocument>>,
    authoring_documents: Vec<Entity<crate::authoring::OpenAuthoring>>,
    import_identity: Arc<()>,
    selection: Entity<SelectionModel>,
    replay: Entity<crate::replay::ReplayModel>,
    catalog: Option<Arc<Catalog>>,
    directory: Option<Result<Arc<DirectoryListing>, FileError>>,
    run: Option<Entity<crate::run_service::RunService>>,
    opening_run: bool,
    run_task: Option<Task<()>>,
    file_turn: Arc<AsyncMutex<()>>,
    #[cfg(test)]
    next_open_pause: Option<(oneshot::Sender<()>, oneshot::Receiver<()>)>,
}

impl Project {
    pub fn new(root: PathBuf, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            documents: Vec::new(),
            authoring_documents: Vec::new(),
            import_identity: Arc::new(()),
            selection: cx.new(|_| SelectionModel::default()),
            replay: cx.new(|_| crate::replay::ReplayModel::default()),
            catalog: None,
            directory: None,
            run: None,
            opening_run: false,
            run_task: None,
            file_turn: Arc::new(AsyncMutex::new(())),
            #[cfg(test)]
            next_open_pause: None,
        }
    }
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }
    pub fn documents(&self) -> &[Entity<OpenDocument>] {
        &self.documents
    }
    pub fn selection(&self) -> &Entity<SelectionModel> {
        &self.selection
    }
    pub fn replay(&self) -> &Entity<crate::replay::ReplayModel> {
        &self.replay
    }
    pub fn directory(&self) -> Option<&Result<Arc<DirectoryListing>, FileError>> {
        self.directory.as_ref()
    }
    pub fn run(&self) -> Option<&Entity<crate::run_service::RunService>> {
        self.run.as_ref()
    }
    /// Open the workspace run model and start its event driver for its entity lifetime.
    pub fn open_run(
        &mut self,
        state_directory: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<crate::run_service::RunService>, ServiceError>> {
        self.open_run_using(state_directory, None, cx)
    }

    /// Consumer-test injection; retains the same single-owner/opening contract.
    pub fn open_run_with_backend(
        &mut self,
        state_directory: Option<PathBuf>,
        backend: Box<dyn crate::run::backend::Backend>,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<crate::run_service::RunService>, ServiceError>> {
        self.open_run_using(state_directory, Some(backend), cx)
    }

    fn open_run_using(
        &mut self,
        state_directory: Option<PathBuf>,
        backend: Option<Box<dyn crate::run::backend::Backend>>,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<crate::run_service::RunService>, ServiceError>> {
        if let Some(run) = self.run.clone() {
            return cx.spawn(async move |_, _| Ok(run));
        }
        if self.opening_run {
            return cx.spawn(async move |_, _| Err(ServiceError::RunOpening));
        }
        self.opening_run = true;
        let task = match backend {
            Some(backend) => crate::run_service::RunService::open_with_backend(
                self.root.clone(),
                state_directory,
                backend,
                cx,
            ),
            None => crate::run_service::RunService::open(self.root.clone(), state_directory, cx),
        };
        let (reply, response) = oneshot::channel();
        self.run_task = Some(cx.spawn(async move |entity, cx| {
            let run = task.await;
            let result = entity
                .update(cx, |this, cx| {
                    this.opening_run = false;
                    this.run_task = None;
                    this.run = Some(run.clone());
                    cx.notify();
                    run
                })
                .map_err(|_| ServiceError::Closed);
            let _ = reply.send(result);
        }));
        cx.spawn(async move |_, _| response.await.map_err(|_| ServiceError::Closed)?)
    }

    /// The exact knowledge snapshot supplied through `set_catalog`; no lookup or copy.
    pub fn catalog(&self) -> Option<&Arc<Catalog>> {
        self.catalog.as_ref()
    }

    pub fn set_catalog(&mut self, catalog: Option<Arc<Catalog>>, cx: &mut Context<Self>) {
        self.catalog = catalog;
        for document in &self.documents {
            document.update(cx, |document, cx| {
                document.set_catalog(self.catalog.clone(), cx)
            });
        }
        for document in &self.authoring_documents {
            document.update(cx, |document, cx| {
                document.set_catalog(self.catalog.clone(), cx)
            });
        }
    }

    pub fn refresh_directory(
        &self,
        cx: &mut Context<Self>,
    ) -> Task<Result<Arc<DirectoryListing>, ServiceError>> {
        let root = self.root.clone();
        let task = cx
            .background_executor()
            .spawn(async move { crate::list_directory(&root).map(Arc::new) });
        cx.spawn(async move |entity, cx| {
            let result = task.await;
            entity
                .update(cx, |this, cx| {
                    this.directory = Some(result.clone());
                    cx.notify();
                })
                .map_err(|_| ServiceError::Closed)?;
            result.map_err(ServiceError::File)
        })
    }

    /// T065: read a descendant folder off the foreground. The caller owns the
    /// returned task and its result; no cache, polling, or root publication.
    pub fn read_subdirectory(
        &self,
        relative: PathBuf,
        cx: &Context<Self>,
    ) -> Task<Result<Arc<DirectoryListing>, FileError>> {
        let root = self.root.clone();
        cx.background_executor().spawn(async move {
            if relative.as_os_str().is_empty()
                || relative
                    .components()
                    .any(|part| !matches!(part, std::path::Component::Normal(_)))
            {
                return Err(FileError {
                    path: relative,
                    operation: "read subdirectory: root-relative path required",
                    kind: crate::FileErrorKind::InvalidPath,
                });
            }
            crate::list_directory(&root.join(relative)).map(Arc::new)
        })
    }

    /// A relative path is rooted in this project. The file layer validates the path.
    /// Concurrent opens deduplicate on the foreground by volume/file identity.
    pub fn open(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Entity<OpenDocument>, ServiceError>> {
        let path = self.root.join(path);
        let file_turn = self.file_turn.clone();
        #[cfg(test)]
        let pause = self.next_open_pause.take();
        let task = cx.background_executor().spawn(async move {
            let turn = file_turn.clone().lock_owned().await;
            let result = crate::open_file(&path).map(|opened| {
                let worker = Worker::new(opened, file_turn);
                let snapshot = worker.snapshot();
                (worker, snapshot, turn)
            });
            #[cfg(test)]
            if let Some((started, release)) = pause {
                let _ = started.send(());
                let _ = release.await;
            }
            result
        });
        cx.spawn(async move |entity, cx| {
            let (worker, snapshot, file_turn) = task.await.map_err(ServiceError::File)?;
            let result = entity
                .update(cx, |this, cx| {
                    let identity = file_identity(&snapshot.disk);
                    for existing in &this.documents {
                        if identity.is_some()
                            && identity == file_identity(&existing.read(cx).snapshot.disk)
                        {
                            // Release the unused parsed document and editor off the foreground.
                            cx.background_executor()
                                .spawn(async move {
                                    drop(worker);
                                    drop(snapshot);
                                })
                                .detach();
                            return existing.clone();
                        }
                    }
                    let document = cx.new(|cx| {
                        OpenDocument::new(
                            worker,
                            snapshot,
                            this.selection.clone(),
                            this.catalog.clone(),
                            this.replay.clone(),
                            cx,
                        )
                    });
                    this.documents.push(document.clone());
                    this.replay.update(cx, |model, cx| {
                        let document = document.read(cx);
                        model.open_document(
                            document.snapshot(),
                            document.derived().read(cx).catalog_generation().clone(),
                        );
                        cx.notify();
                    });
                    cx.notify();
                    document
                })
                .map_err(|_| ServiceError::Closed);
            drop(file_turn);
            result
        })
    }

    /// Closing releases the project's ownership. Views must release their handles too.
    pub fn close(&mut self, document: &Entity<OpenDocument>, cx: &mut Context<Self>) {
        self.documents.retain(|candidate| candidate != document);
        self.replay.update(cx, |model, cx| {
            let id = document.read(cx).snapshot().stamp.document_id().clone();
            model.close_document(&id, cx);
        });
        cx.notify();
    }
}

fn file_identity(disk: &DiskSnapshot) -> Option<(u32, u64)> {
    match disk.state() {
        DiskState::File { contents, .. } => {
            Some((contents.identity.volume, contents.identity.index))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
