use super::*;
use futures::{
    FutureExt, StreamExt,
    channel::{mpsc, oneshot},
    future::BoxFuture,
};
use gpui::{AppContext, Context, Task};

pub type SettingsOperation = BoxFuture<'static, Result<Arc<SettingsSnapshot>, SettingsProblem>>;
struct Request {
    command: SettingsCommand,
    reply: oneshot::Sender<Arc<SettingsSnapshot>>,
    #[cfg(test)]
    hold: Option<(oneshot::Sender<()>, oneshot::Receiver<()>)>,
}
struct Publication {
    snapshot: Arc<SettingsSnapshot>,
    reply: Option<oneshot::Sender<Arc<SettingsSnapshot>>>,
    applied: Option<oneshot::Sender<()>>,
}
/// One service per settings file; retain it beyond the panel's lifetime. Its
/// FIFO worker survives closing a panel and performs no idle filesystem work.
pub struct SettingsService {
    snapshot: Arc<SettingsSnapshot>,
    requests: mpsc::UnboundedSender<Request>,
    _worker: Task<()>,
    _publisher: Task<()>,
}
impl SettingsService {
    /// Does not read or create files. Caller explicitly submits Reload.
    pub fn new(locations: SettingsLocations, cx: &mut Context<Self>) -> Self {
        let snapshot = Arc::new(SettingsSnapshot::loading(&locations));
        let (requests, mut receiver) = mpsc::unbounded::<Request>();
        let (publications, mut updates) = mpsc::unbounded::<Publication>();
        let mut worker = Worker {
            locations,
            snapshot: (*snapshot).clone(),
            document: None,
            disk: None,
        };
        let task = cx.background_spawn(async move {
            while let Some(request) = receiver.next().await {
                let command = match request.command {
                    SettingsCommand::StepFont(key, step) => {
                        if matches!(key, SettingKey::UiFont | SettingKey::ContentFont)
                            && matches!(step, -1 | 1)
                            && matches!(
                                worker.snapshot.item(key),
                                ItemState::Empty | ItemState::Value(SettingValue::Font(_))
                            )
                        {
                            SettingsCommand::Set(
                                key,
                                Some(SettingValue::Font(worker.snapshot.font(key) + step)),
                            )
                        } else {
                            worker.snapshot.save = SaveState::NotSaved(SettingsProblem::new(
                                ProblemKind::InvalidValue,
                                "현재 글꼴 값에서 한 걸음 조작을 할 수 없음",
                            ));
                            let _ = publications.unbounded_send(Publication {
                                snapshot: Arc::new(worker.snapshot.clone()),
                                reply: Some(request.reply),
                                applied: None,
                            });
                            continue;
                        }
                    }
                    command => command,
                };
                match command {
                    SettingsCommand::Reload => worker.reload(),
                    SettingsCommand::Set(key, value) => {
                        if worker.prepare_edit(key, value.as_ref()) {
                            let (applied, acknowledged) = oneshot::channel();
                            if publications
                                .unbounded_send(Publication {
                                    snapshot: Arc::new(worker.snapshot.clone()),
                                    reply: None,
                                    applied: Some(applied),
                                })
                                .is_err()
                            {
                                break;
                            }
                            // Publish the applied value/Saving on the foreground
                            // before disk IO. A slow write cannot delay appearance.
                            if acknowledged.await.is_err() {
                                break;
                            }
                            #[cfg(test)]
                            if let Some((reached, release)) = request.hold {
                                let _ = reached.send(());
                                if release.await.is_err() {
                                    break;
                                }
                            }
                            worker.save(key);
                        }
                    }
                    SettingsCommand::StepFont(_, _) => unreachable!("step converted above"),
                }
                if publications
                    .unbounded_send(Publication {
                        snapshot: Arc::new(worker.snapshot.clone()),
                        reply: Some(request.reply),
                        applied: None,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        let publisher = cx.spawn(async move |entity, cx| {
            while let Some(publication) = updates.next().await {
                if entity
                    .update(cx, |this, cx| {
                        this.snapshot = publication.snapshot.clone();
                        cx.notify();
                        if let Some(applied) = publication.applied {
                            let _ = applied.send(());
                        }
                        if let Some(reply) = publication.reply {
                            let _ = reply.send(publication.snapshot);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            snapshot,
            requests,
            _worker: task,
            _publisher: publisher,
        }
    }
    pub fn snapshot(&self) -> &Arc<SettingsSnapshot> {
        &self.snapshot
    }
    /// Enqueued immediately, even if the caller drops the receipt future. The
    /// receipt resolves only after foreground publication. No retry on error.
    pub fn submit(&self, command: SettingsCommand) -> SettingsOperation {
        let (reply, response) = oneshot::channel();
        let closed = || SettingsProblem::new(ProblemKind::Closed, "설정 서비스가 닫힘");
        if self
            .requests
            .unbounded_send(Request {
                command,
                reply,
                #[cfg(test)]
                hold: None,
            })
            .is_err()
        {
            return futures::future::ready(Err(closed())).boxed();
        }
        async move { response.await.map_err(|_| closed()) }.boxed()
    }
    #[cfg(test)]
    pub(super) fn submit_held(
        &self,
        command: SettingsCommand,
        reached: oneshot::Sender<()>,
        release: oneshot::Receiver<()>,
    ) -> SettingsOperation {
        let (reply, response) = oneshot::channel();
        let sent = self.requests.unbounded_send(Request {
            command,
            reply,
            hold: Some((reached, release)),
        });
        async move {
            sent.map_err(|_| SettingsProblem::new(ProblemKind::Closed, "test worker closed"))?;
            response
                .await
                .map_err(|_| SettingsProblem::new(ProblemKind::Closed, "test worker closed"))
        }
        .boxed()
    }
}

pub(super) struct Worker {
    pub locations: SettingsLocations,
    pub snapshot: SettingsSnapshot,
    pub document: Option<document::Document>,
    pub disk: Option<Vec<u8>>,
}
impl Worker {
    pub fn reload(&mut self) {
        let discarded = self
            .snapshot
            .item_save
            .iter()
            .any(|save| matches!(save, SaveState::NotSaved(_)));
        self.snapshot.revision += 1;
        self.snapshot.item_save = std::array::from_fn(|_| SaveState::Unchanged);
        self.snapshot.save = if discarded {
            SaveState::ReloadDiscarded
        } else {
            SaveState::Unchanged
        };
        self.document = None;
        self.disk = None;
        self.snapshot.unknown = Arc::from([]);
        match &self.snapshot.file_path {
            Err(problem) => {
                self.snapshot.file = SettingsFileState::LocationUnavailable(problem.clone());
                self.snapshot.items = std::array::from_fn(|_| ItemState::Empty);
                self.document = Some(document::Document::empty());
            }
            Ok(path) => match storage::read(path) {
                Ok(None) => {
                    self.snapshot.file = SettingsFileState::Missing;
                    self.snapshot.items = std::array::from_fn(|_| ItemState::Empty);
                    self.document = Some(document::Document::empty());
                }
                Ok(Some(bytes)) => {
                    match document::Document::parse(&bytes) {
                        Ok(document) => {
                            (self.snapshot.items, self.snapshot.unknown) = document.states();
                            self.document = Some(document);
                            self.snapshot.file = SettingsFileState::Ready;
                        }
                        Err(problem) => self.fail_read(problem, true),
                    }
                    self.disk = Some(bytes);
                }
                Err(problem) => {
                    let broken = problem.kind == ProblemKind::TooLarge;
                    self.fail_read(problem, broken);
                }
            },
        }
        storage::observe_paths(&mut self.snapshot, &self.locations, None);
    }
    fn fail_read(&mut self, problem: SettingsProblem, broken: bool) {
        self.snapshot.file = if broken {
            SettingsFileState::Broken(problem.clone())
        } else {
            SettingsFileState::Unavailable(problem.clone())
        };
        self.snapshot.items = std::array::from_fn(|_| ItemState::FileError(problem.clone()));
    }
    pub fn prepare_edit(&mut self, key: SettingKey, value: Option<&SettingValue>) -> bool {
        self.snapshot.revision += 1;
        if value.is_none()
            && self.snapshot.file == SettingsFileState::Missing
            && *self.snapshot.item(key) == ItemState::Empty
        {
            return false;
        }
        let result = if self.snapshot.editable() {
            match &self.document {
                Some(document) => document.edit(key, value),
                None => Err(SettingsProblem::new(
                    ProblemKind::Blocked,
                    "파일을 먼저 읽어야 함",
                )),
            }
        } else {
            Err(SettingsProblem::new(
                ProblemKind::Blocked,
                "설정 파일 오류를 고친 뒤 파일 다시 읽기 필요",
            ))
        };
        match result {
            Ok(document) => {
                (self.snapshot.items, self.snapshot.unknown) = document.states();
                self.document = Some(document);
                self.snapshot.save = SaveState::Saving;
                self.snapshot.item_save[key.index()] = SaveState::Saving;
                if key.is_path() {
                    storage::observe_paths(&mut self.snapshot, &self.locations, Some(key));
                }
                true
            }
            Err(problem) => {
                self.snapshot.save = SaveState::NotSaved(problem.clone());
                self.snapshot.item_save[key.index()] = SaveState::NotSaved(problem);
                false
            }
        }
    }
    pub fn save(&mut self, key: SettingKey) {
        let result = match (&self.snapshot.file_path, &self.document) {
            (Ok(path), Some(document)) => storage::write(path, &self.disk, document.bytes()),
            (Err(problem), _) => storage::WriteResult::Failed(problem.clone()),
            _ => storage::WriteResult::Failed(SettingsProblem::new(
                ProblemKind::Blocked,
                "저장할 설정 문서가 없음",
            )),
        };
        match result {
            storage::WriteResult::Saved => {
                if let Some(document) = &self.document {
                    self.disk = Some(document.bytes().to_vec());
                }
                self.snapshot.file = SettingsFileState::Ready;
                self.snapshot.save = SaveState::Saved;
                // A later successful write includes earlier unsaved edits too.
                for state in &mut self.snapshot.item_save {
                    if matches!(state, SaveState::Saving)
                        || matches!(state, SaveState::NotSaved(problem) if matches!(problem.kind, ProblemKind::Io | ProblemKind::Location))
                    {
                        *state = SaveState::Saved;
                    }
                }
            }
            storage::WriteResult::Conflict => {
                self.reload();
                self.snapshot.save = SaveState::ExternalChange;
                self.snapshot.item_save[key.index()] = SaveState::ExternalChange;
            }
            storage::WriteResult::Failed(problem) => {
                self.snapshot.save = SaveState::NotSaved(problem.clone());
                self.snapshot.item_save[key.index()] = SaveState::NotSaved(problem);
            }
        }
    }
}
