use super::*;
use crate::{derived::DerivedModel, selection::SelectionModel, service::DocumentCommand};
use futures::{
    FutureExt, StreamExt,
    channel::{mpsc, oneshot},
    future::BoxFuture,
    lock::{Mutex as AsyncMutex, OwnedMutexGuard},
};
use gpui::{AppContext, Context, Entity, EventEmitter, Task};
use hbs_catalog::Catalog;
use hbs_doc::GeneratedDocument;
#[path = "slot_service.rs"]
mod slots;
pub use slots::AuthoringSlotPreviewState;

pub enum AuthoringCommand {
    Edit {
        base: Option<SourceStamp>,
        edits: Vec<hbs_script::Edit>,
    },
    /// Common undo/redo/save/detect/reload; CSV edits/proposals are explicitly rejected.
    Document(DocumentCommand),
    PreviewGeneration {
        base: SourceStamp,
    },
    Generate {
        preview: Arc<GenerationPreview>,
    },
}

impl From<DocumentCommand> for AuthoringCommand {
    fn from(value: DocumentCommand) -> Self {
        Self::Document(value)
    }
}

#[derive(Clone, Debug)]
pub enum AuthoringResult {
    Edited(Result<hbs_script::EditOutcome, AuthoringError>),
    Saving,
    Saved(Arc<SourceSaveResult>),
    Detected(Arc<ArtifactObservation>),
    Reloaded(Result<(), AuthoringError>),
    GenerationPreview(Result<Arc<GenerationPreview>, AuthoringError>),
    Generated(Result<Saved, SaveError>),
    Rejected(AuthoringError),
    #[cfg(test)]
    Controlled,
}

#[derive(Clone, Debug)]
pub struct AuthoringReceipt {
    pub source: SourceStamp,
    pub current: SourceStamp,
    pub result: AuthoringResult,
}

#[derive(Clone, Debug)]
pub struct AuthoringEvent(pub Arc<AuthoringReceipt>);
pub type AuthoringOperation = BoxFuture<'static, Result<Arc<AuthoringReceipt>, AuthoringError>>;
type Reply = oneshot::Sender<Arc<AuthoringReceipt>>;
struct Request {
    command: QueuedCommand,
    reply: Reply,
}
enum QueuedCommand {
    Command(AuthoringCommand),
    Slot(Arc<crate::slots::SlotPreview>),
}
struct Publication {
    snapshot: AuthoringSnapshot,
    receipt: AuthoringReceipt,
    reply: Option<Reply>,
    _file_turn: Option<OwnedMutexGuard<()>>,
}

pub(crate) struct Worker {
    id: DocumentId,
    editor_id: EditorId,
    editor: hbs_script::Editor,
    generated: Option<GeneratedDocument<LineId>>,
    // GeneratedDocument has no CSV editing history. Its initial read-only revision
    // comes from the first actual generated document; source_revision tracks every change.
    generated_revision: Option<hbs_doc::Revision>,
    plan: PlanState,
    saved_source: Arc<hbs_script::Document>,
    saved_plan: PlanState,
    disk: Arc<DiskSnapshot>,
    artifact: Arc<ArtifactObservation>,
    saving: bool,
    file_turn: Arc<AsyncMutex<()>>,
    #[cfg(test)]
    save_gate: Option<oneshot::Receiver<()>>,
}

impl Worker {
    pub(crate) fn open(
        path: &Path,
        file_turn: Arc<AsyncMutex<()>>,
    ) -> Result<Self, AuthoringError> {
        Self::load(path, DocumentId::new(), file_turn)
    }

    fn load(
        path: &Path,
        id: DocumentId,
        file_turn: Arc<AsyncMutex<()>>,
    ) -> Result<Self, AuthoringError> {
        if !is_authoring(path) {
            return Err(AuthoringError::NotAuthoringPath(path.to_path_buf()));
        }
        let opened = crate::open_file(path).map_err(AuthoringError::File)?;
        let editor =
            hbs_script::Editor::new(hbs_script::Document::from_text(opened.document.source()));
        let editor_id = EditorId::new();
        let stamp = SourceStamp {
            document: id.clone(),
            editor: editor_id.clone(),
            revision: editor.revision(),
        };
        let mut generated = None;
        let mut generated_revision = None;
        let plan = generate(&editor, &stamp, &mut generated, &mut generated_revision);
        // Extension already checked above; derive from the absolute IO path.
        let csv_path = opened
            .disk
            .path()
            .with_extension(hbs_script::GENERATED_EXTENSION);
        let artifact = Arc::new(io::observe(&opened.disk, &plan, &csv_path));
        Ok(Self {
            id,
            editor_id,
            saved_source: editor.snapshot(),
            saved_plan: plan.clone(),
            editor,
            generated,
            generated_revision,
            plan,
            disk: Arc::new(opened.disk),
            artifact,
            saving: false,
            file_turn,
            #[cfg(test)]
            save_gate: None,
        })
    }

    fn stamp(&self) -> SourceStamp {
        SourceStamp {
            document: self.id.clone(),
            editor: self.editor_id.clone(),
            revision: self.editor.revision(),
        }
    }

    pub(crate) fn snapshot(&self) -> AuthoringSnapshot {
        AuthoringSnapshot {
            stamp: self.stamp(),
            source: self.editor.snapshot(),
            plan: self.plan.clone(),
            saved_source: self.saved_source.clone(),
            saved_plan: self.saved_plan.clone(),
            disk: self.disk.clone(),
            artifact: self.artifact.clone(),
            dirty: !self.editor.document().same_content(&self.saved_source),
            can_undo: self.editor.can_undo(),
            can_redo: self.editor.can_redo(),
            saving: self.saving,
        }
    }

    fn check(&self, base: &SourceStamp) -> Result<(), AuthoringError> {
        let current = self.stamp();
        if *base == current {
            Ok(())
        } else {
            Err(AuthoringError::Stale {
                requested: base.clone(),
                current,
            })
        }
    }

    fn edited(
        &mut self,
        result: Result<hbs_script::EditOutcome, AuthoringError>,
    ) -> AuthoringResult {
        if result.as_ref().is_ok_and(|outcome| outcome.changed) {
            self.plan = generate(
                &self.editor,
                &self.stamp(),
                &mut self.generated,
                &mut self.generated_revision,
            );
        }
        AuthoringResult::Edited(result)
    }

    fn publish(
        &self,
        sender: &mpsc::UnboundedSender<Publication>,
        source: SourceStamp,
        result: AuthoringResult,
        reply: Option<Reply>,
        file_turn: Option<OwnedMutexGuard<()>>,
    ) -> bool {
        sender
            .unbounded_send(Publication {
                snapshot: self.snapshot(),
                receipt: AuthoringReceipt {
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
        let mut save = futures::future::pending::<SaveCompletion>().boxed().fuse();
        loop {
            futures::select_biased! {
                completed = save => {
                    self.saving = false;
                    if let Ok(saved) = &completed.result.source {
                        self.saved_source = completed.snapshot.source;
                        self.saved_plan = completed.snapshot.plan;
                        self.disk = Arc::new(saved.disk.clone());
                    }
                    self.artifact = completed.result.artifact.clone();
                    if !self.publish(&publications, completed.snapshot.stamp, AuthoringResult::Saved(completed.result),
                        Some(completed.reply), Some(completed.file_turn)) { break; }
                },
                request = requests.next().fuse() => {
                    let Some(Request { command, reply }) = request else { break; };
                    let command = match command {
                        QueuedCommand::Command(command) => command,
                        QueuedCommand::Slot(preview) => {
                            let Some(source) = preview.authoring() else { break; };
                            AuthoringCommand::Edit { base: Some(source.base.clone()), edits: source.edits.clone() }
                        }
                    };
                    let source = self.stamp();
                    let mut file_turn = None;
                    let result = match command {
                        AuthoringCommand::Edit { base, edits } => {
                            let result = base.as_ref().map_or(Ok(()), |base| self.check(base))
                                .and_then(|()| self.editor.apply(&edits).map_err(AuthoringError::Edit));
                            self.edited(result)
                        }
                        AuthoringCommand::Document(DocumentCommand::Undo) => {
                            let result = self.editor.undo().map_err(AuthoringError::Edit);
                            self.edited(result)
                        }
                        AuthoringCommand::Document(DocumentCommand::Redo) => {
                            let result = self.editor.redo().map_err(AuthoringError::Edit);
                            self.edited(result)
                        }
                        AuthoringCommand::Document(DocumentCommand::Edit { .. } | DocumentCommand::ApplyProposal { .. }) => {
                            AuthoringResult::Rejected(AuthoringError::GeneratedCsvNotEditable)
                        }
                        AuthoringCommand::Document(DocumentCommand::Save | DocumentCommand::Reload)
                            | AuthoringCommand::Generate { .. } | AuthoringCommand::PreviewGeneration { .. }
                            if self.saving => AuthoringResult::Rejected(AuthoringError::SaveInProgress),
                        AuthoringCommand::Document(DocumentCommand::Save) => {
                            self.saving = true;
                            let snapshot = self.snapshot();
                            let turn = self.file_turn.clone();
                            #[cfg(test)] let gate = self.save_gate.take();
                            save = executor.spawn(async move {
                                let file_turn = turn.lock_owned().await;
                                #[cfg(test)] if let Some(gate) = gate { let _ = gate.await; }
                                let result = Arc::new(io::save_source(&snapshot));
                                SaveCompletion { snapshot, result, reply, file_turn }
                            }).boxed().fuse();
                            if !self.publish(&publications, source, AuthoringResult::Saving, None, None) { break; }
                            continue;
                        }
                        AuthoringCommand::Document(DocumentCommand::DetectChange) => {
                            self.artifact = Arc::new(io::observe(&self.disk, &self.saved_plan, &self.artifact.path));
                            AuthoringResult::Detected(self.artifact.clone())
                        }
                        AuthoringCommand::Document(DocumentCommand::Reload) => {
                            file_turn = Some(self.file_turn.clone().lock_owned().await);
                            let result = Self::load(self.disk.path(), self.id.clone(), self.file_turn.clone())
                                .map(|worker| self = worker);
                            AuthoringResult::Reloaded(result)
                        }
                        AuthoringCommand::PreviewGeneration { base } => {
                            file_turn = Some(self.file_turn.clone().lock_owned().await);
                            AuthoringResult::GenerationPreview(self.check(&base).and_then(|()| io::preview(&self.snapshot())))
                        }
                        AuthoringCommand::Generate { preview } => {
                            match self.check(&preview.stamp) {
                                Err(error) => AuthoringResult::Rejected(error),
                                Ok(()) => {
                                    file_turn = Some(self.file_turn.clone().lock_owned().await);
                                    let result = io::write_observed(&preview.disk, preview.diff.after());
                                    self.artifact = Arc::new(io::observe(&self.disk, &self.saved_plan, &self.artifact.path));
                                    AuthoringResult::Generated(result)
                                }
                            }
                        }
                        #[cfg(test)] AuthoringCommand::Document(DocumentCommand::GateSave(gate)) => {
                            self.save_gate = Some(gate); AuthoringResult::Controlled
                        }
                        #[cfg(test)] AuthoringCommand::Document(DocumentCommand::Pause(gate)) => {
                            let _ = gate.await; AuthoringResult::Controlled
                        }
                    };
                    if !self.publish(&publications, source, result, Some(reply), file_turn) { break; }
                },
            }
        }
    }
}

fn generate(
    editor: &hbs_script::Editor,
    stamp: &SourceStamp,
    generated: &mut Option<GeneratedDocument<LineId>>,
    revision: &mut Option<hbs_doc::Revision>,
) -> PlanState {
    let prepare = || -> Result<_, PlanError> {
        let csv = editor
            .document()
            .generate()
            .map_err(PlanError::Diagnostics)?;
        let keys = csv
            .map
            .csv_to_source
            .iter()
            .map(|line| match line.source_line {
                None => Ok(None),
                Some(number) => editor
                    .document()
                    .line_id(number)
                    .map(Some)
                    .ok_or(PlanError::MissingSourceLine(number)),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((csv, keys))
    };
    let (csv, keys) = prepare().map_err(Arc::new)?;
    let document = match generated {
        Some(document) => {
            document
                .regenerate(&csv.bytes, &keys)
                .map_err(|e| Arc::new(PlanError::Generated(e)))?;
            document.snapshot()
        }
        None => {
            let document = GeneratedDocument::new(&csv.bytes, &keys)
                .map_err(|e| Arc::new(PlanError::Generated(e)))?;
            let snapshot = document.snapshot();
            *generated = Some(document);
            snapshot
        }
    };
    let revision =
        *revision.get_or_insert_with(|| hbs_doc::Editor::new(document.as_ref().clone()).revision());
    Ok(Arc::new(GeneratedPlan {
        stamp: stamp.plan_stamp(revision),
        document,
        csv: Arc::new(csv),
        source_lines: keys.into(),
    }))
}

struct SaveCompletion {
    snapshot: AuthoringSnapshot,
    result: Arc<SourceSaveResult>,
    reply: Reply,
    file_turn: OwnedMutexGuard<()>,
}

pub struct OpenAuthoring {
    snapshot: AuthoringSnapshot,
    last_operation: Option<Arc<AuthoringReceipt>>,
    disk_observation: Option<Arc<AuthoringReceipt>>,
    requests: mpsc::UnboundedSender<Request>,
    derived: Option<Entity<DerivedModel>>,
    selection: Entity<SelectionModel>,
    catalog: Option<Arc<Catalog>>,
    slots: slots::SlotPreviews,
    _worker: Task<()>,
    _publications: Task<()>,
}
impl EventEmitter<AuthoringEvent> for OpenAuthoring {}

impl OpenAuthoring {
    pub(crate) fn new(
        worker: Worker,
        snapshot: AuthoringSnapshot,
        selection: Entity<SelectionModel>,
        catalog: Option<Arc<Catalog>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let derived = snapshot.plan.as_ref().ok().map(|plan| {
            cx.new(|cx| {
                DerivedModel::new(
                    plan.stamp.clone(),
                    plan.document.clone(),
                    catalog.clone(),
                    cx,
                )
            })
        });
        let (requests, receiver) = mpsc::unbounded();
        let (sender, mut updates) = mpsc::unbounded::<Publication>();
        let executor = cx.background_executor().clone();
        let task = executor.spawn(worker.run(receiver, sender, executor.clone()));
        let publications = cx.spawn(async move |entity, cx| {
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
            requests,
            derived,
            selection,
            catalog,
            slots: slots::SlotPreviews::default(),
            _worker: task,
            _publications: publications,
        }
    }

    fn refresh_derived(&mut self, cx: &mut Context<Self>) {
        match (&self.snapshot.plan, &self.derived) {
            (Ok(plan), Some(derived)) => derived.update(cx, |model, cx| {
                model.update_input(
                    plan.stamp.clone(),
                    plan.document.clone(),
                    self.catalog.clone(),
                    cx,
                )
            }),
            (Ok(plan), None) => {
                self.derived = Some(cx.new(|cx| {
                    DerivedModel::new(
                        plan.stamp.clone(),
                        plan.document.clone(),
                        self.catalog.clone(),
                        cx,
                    )
                }))
            }
            (Err(_), Some(derived)) => derived.update(cx, |model, cx| model.suspend(cx)),
            (Err(_), None) => {}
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
        let receipt = Arc::new(receipt);
        let old_receipt = self.last_operation.replace(receipt.clone());
        let old_observation = if matches!(
            receipt.result,
            AuthoringResult::Saved(_)
                | AuthoringResult::Detected(_)
                | AuthoringResult::Generated(_)
                | AuthoringResult::Reloaded(_)
        ) {
            self.disk_observation.replace(receipt.clone())
        } else {
            None
        };
        cx.background_executor()
            .spawn(async move {
                drop((retired, old_receipt, old_observation));
            })
            .detach();
        self.refresh_derived(cx);
        self.selection
            .update(cx, |selection, cx| match &self.snapshot.plan {
                Ok(plan) => selection.refresh(plan.stamp.clone(), plan.document.clone(), cx),
                Err(_) => selection.suspend_document(self.snapshot.stamp.document_id(), cx),
            });
        cx.notify();
        cx.emit(AuthoringEvent(receipt.clone()));
        if let Some(reply) = reply {
            let _ = reply.send(receipt);
        }
        drop(_file_turn);
    }

    pub fn snapshot(&self) -> &AuthoringSnapshot {
        &self.snapshot
    }
    pub fn last_operation(&self) -> Option<&Arc<AuthoringReceipt>> {
        self.last_operation.as_ref()
    }
    pub fn disk_observation(&self) -> Option<&Arc<AuthoringReceipt>> {
        self.disk_observation.as_ref()
    }
    /// None until the first valid plan; a retained model is suspended on source errors.
    pub fn derived(&self) -> Option<&Entity<DerivedModel>> {
        self.derived.as_ref()
    }
    /// Capture analysis and source together; full warning traversal stays off the foreground.
    pub fn request_wait_warnings(&self, cx: &gpui::App) -> Task<WaitWarnings> {
        let snapshot = self.snapshot.clone();
        let derived = self.derived.as_ref().map(|derived| derived.read(cx));
        let current =
            derived.is_some_and(|derived| derived.last_freshness() == Some(Freshness::Current));
        let result = derived.and_then(|derived| derived.last_applied()).cloned();
        cx.background_executor().spawn(async move {
            if snapshot.plan.is_ok() && result.is_some() && !current {
                WaitWarnings::Stale
            } else {
                snapshot.wait_warnings(result.as_ref())
            }
        })
    }
    pub fn submit(&self, command: impl Into<AuthoringCommand>) -> AuthoringOperation {
        self.enqueue(QueuedCommand::Command(command.into()))
    }
    fn enqueue(&self, command: QueuedCommand) -> AuthoringOperation {
        let (reply, response) = oneshot::channel();
        if self
            .requests
            .unbounded_send(Request { command, reply })
            .is_err()
        {
            return futures::future::ready(Err(AuthoringError::Closed)).boxed();
        }
        async move { response.await.map_err(|_| AuthoringError::Closed) }.boxed()
    }
    pub(crate) fn set_catalog(&mut self, catalog: Option<Arc<Catalog>>, cx: &mut Context<Self>) {
        self.catalog = catalog;
        self.refresh_derived(cx);
        cx.notify();
    }
}
