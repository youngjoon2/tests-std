//! Foreground presentation and lifetime ownership for the executor-neutral run model.

use crate::run::{ConnectionSnapshot, EventDriver, RunModel, RunSnapshot};
use futures::{
    SinkExt, StreamExt,
    channel::{mpsc, oneshot},
    future::BoxFuture,
};
use gpui::{App, AppContext, Context, Entity, Task};
use std::path::PathBuf;

type Operation = Box<dyn for<'a> FnOnce(&'a mut RunModel) -> BoxFuture<'a, ()> + Send>;

struct PreparedSnapshot {
    run: RunSnapshot,
    connection: ConnectionSnapshot,
    storage_error: Option<std::sync::Arc<crate::run::StoreError>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunServiceError {
    /// The service was released before the queued operation finished. Dropping
    /// a response future never sends a remote cancellation or retries a request.
    Closed,
}

impl std::fmt::Display for RunServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("run service closed")
    }
}

impl std::error::Error for RunServiceError {}

/// One entity per workspace. No timer, frame callback, rendering, automatic
/// connection, or remote request is created by opening this service.
pub struct RunService {
    workspace: PathBuf,
    snapshot: PreparedSnapshot,
    operations: mpsc::UnboundedSender<Operation>,
    _driver: Task<()>,
    _owner: Task<()>,
    _sampler: Task<()>,
    _publish: Task<()>,
    inspections: Option<Entity<crate::inspection::InspectionService>>,
}

impl RunService {
    /// Same storage and event-driver lifetime as `open`, with a process-free peer.
    pub fn open_with_backend(
        workspace: PathBuf,
        state_directory: Option<PathBuf>,
        backend: Box<dyn crate::run::backend::Backend>,
        cx: &mut App,
    ) -> Task<Entity<Self>> {
        let opened = cx.background_executor().spawn(async move {
            let (model, driver) =
                RunModel::with_backend(workspace, state_directory.as_deref(), backend);
            Self::prepare(model, driver)
        });
        cx.spawn(async move |cx| {
            let (model, driver, snapshot) = opened.await;
            cx.new(|cx| Self::from_prepared(model, driver, snapshot, cx))
        })
    }

    pub fn open(
        workspace: PathBuf,
        state_directory: Option<PathBuf>,
        cx: &mut App,
    ) -> Task<Entity<Self>> {
        let opened = cx.background_executor().spawn(async move {
            let (model, driver) = RunModel::open(workspace, state_directory.as_deref());
            Self::prepare(model, driver)
        });
        cx.spawn(async move |cx| {
            let (model, driver, snapshot) = opened.await;
            cx.new(|cx| Self::from_prepared(model, driver, snapshot, cx))
        })
    }

    /// Attach an already constructed model and its sole driver. Snapshot copying
    /// happens on the background executor, including for this injection surface.
    pub fn from_model(model: RunModel, driver: EventDriver, cx: &mut App) -> Task<Entity<Self>> {
        let prepared = cx
            .background_executor()
            .spawn(async move { Self::prepare(model, driver) });
        cx.spawn(async move |cx| {
            let (model, driver, snapshot) = prepared.await;
            cx.new(|cx| Self::from_prepared(model, driver, snapshot, cx))
        })
    }

    fn prepare(model: RunModel, driver: EventDriver) -> (RunModel, EventDriver, PreparedSnapshot) {
        let observer = model.observer();
        let snapshot = PreparedSnapshot {
            storage_error: model.storage_error().cloned().map(std::sync::Arc::new),
            run: observer.snapshot(),
            connection: observer.connection(),
        };
        (model, driver, snapshot)
    }

    fn from_prepared(
        mut model: RunModel,
        driver: EventDriver,
        snapshot: PreparedSnapshot,
        cx: &mut Context<Self>,
    ) -> Self {
        let workspace = model.workspace().to_owned();
        let observer = model.observer();
        let mut changes = observer.changes();
        let (operations, mut requests) = mpsc::unbounded::<Operation>();
        // A slow foreground consumer can retain only one queued snapshot. The
        // separate driver remains runnable and the signal coalesces later changes.
        let (mut send, mut receive) = mpsc::channel(0);
        let driver = cx.background_executor().spawn(driver);
        let owner = cx.background_executor().spawn(async move {
            while let Some(operation) = requests.next().await {
                operation(&mut model).await;
            }
        });
        let sampler = cx.background_executor().spawn(async move {
            loop {
                changes.changed().await;
                let run = observer.snapshot();
                let snapshot = PreparedSnapshot {
                    storage_error: run.storage_error.clone().map(std::sync::Arc::new),
                    run,
                    connection: observer.connection(),
                };
                if send.send(snapshot).await.is_err() {
                    break;
                }
            }
        });
        let publish = cx.spawn(async move |entity, cx| {
            while let Some(snapshot) = receive.next().await {
                if entity
                    .update(cx, |service, cx| {
                        let retired = std::mem::replace(&mut service.snapshot, snapshot);
                        cx.background_executor()
                            .spawn(async move { drop(retired) })
                            .detach();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        cx.on_release(|service, cx| {
            let retired = std::mem::take(&mut service.snapshot.run);
            cx.background_executor()
                .spawn(async move { drop(retired) })
                .detach();
        })
        .detach();
        Self {
            workspace,
            snapshot,
            operations,
            _driver: driver,
            _owner: owner,
            _sampler: sampler,
            _publish: publish,
            inspections: None,
        }
    }

    pub fn workspace(&self) -> &std::path::Path {
        &self.workspace
    }

    pub fn snapshot(&self) -> &RunSnapshot {
        &self.snapshot.run
    }

    pub fn connection(&self) -> &ConnectionSnapshot {
        &self.snapshot.connection
    }

    /// Shared error bytes prepared in the background, for foreground status views.
    pub fn storage_error(&self) -> Option<&std::sync::Arc<crate::run::StoreError>> {
        self.snapshot.storage_error.as_ref()
    }

    /// Prepared per-run result; observe this entity for record and selection changes.
    pub fn result(
        &self,
        id: crate::run::RunId,
    ) -> Option<&std::sync::Arc<crate::results::RunResult>> {
        self.snapshot.run.result(id)
    }

    pub fn select_result(
        &self,
        id: crate::run::RunId,
        path: PathBuf,
        current: Option<std::sync::Arc<hbs_doc::Document>>,
        cx: &App,
    ) -> Task<Result<(), crate::run::ResultRequestError>> {
        self.result_operation(move |model| model.request_result(id, path), current, cx)
    }

    pub fn reread_result(
        &self,
        id: crate::run::RunId,
        current: Option<std::sync::Arc<hbs_doc::Document>>,
        cx: &App,
    ) -> Task<Result<(), crate::run::ResultRequestError>> {
        self.result_operation(move |model| model.reread_result(id), current, cx)
    }

    pub fn relink_result(
        &self,
        id: crate::run::RunId,
        current: Option<std::sync::Arc<hbs_doc::Document>>,
        cx: &App,
    ) -> Task<Result<(), crate::run::ResultRequestError>> {
        self.result_operation(move |model| model.relink_result(id), current, cx)
    }

    fn result_operation<F>(
        &self,
        begin: F,
        current: Option<std::sync::Arc<hbs_doc::Document>>,
        cx: &App,
    ) -> Task<Result<(), crate::run::ResultRequestError>>
    where
        F: FnOnce(
                &mut RunModel,
            ) -> Result<crate::run::PendingResult, crate::run::ResultRequestError>
            + Send
            + 'static,
    {
        use crate::run::ResultRequestError;
        let start = enqueue(&self.operations, move |model| {
            Box::pin(async move { begin(model) })
        });
        let operations = self.operations.clone();
        let executor = cx.background_executor().clone();
        let (send, receive) = oneshot::channel();
        // A caller dropping its receipt does not abandon an in-flight selection.
        // The model is borrowed only for begin/finish, never during file IO/linking.
        cx.background_executor()
            .spawn(async move {
                let result = async {
                    let pending = start
                        .await
                        .map_err(|_| ResultRequestError::ServiceClosed)??;
                    let reply = pending.complete(&executor, current).await;
                    enqueue(&operations, move |model| {
                        Box::pin(async move { model.finish_result(reply) })
                    })
                    .await
                    .map_err(|_| ResultRequestError::ServiceClosed)?
                }
                .await;
                let _ = send.send(result);
            })
            .detach();
        cx.spawn(async move |_| {
            receive
                .await
                .unwrap_or(Err(ResultRequestError::ServiceClosed))
        })
    }

    /// One inspection registry for this workspace/session owner. Opening it
    /// neither connects nor saves, and does not send any inspection.
    pub fn inspections(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Entity<crate::inspection::InspectionService> {
        if let Some(service) = &self.inspections {
            return service.clone();
        }
        let backend = std::sync::Arc::new(RunInspectionBackend(self.operations.clone()));
        let run = cx.entity();
        let service = cx.new(|cx| crate::inspection::InspectionService::for_run(backend, &run, cx));
        self.inspections = Some(service.clone());
        service
    }

    /// Queue one service operation in request order. The operation and all its
    /// synchronous IO run on the background executor. Dropping the returned Task
    /// only stops waiting for its reply; it does not retry or remotely cancel it.
    /// The execution panel decides which explicit operations to enqueue.
    pub fn execute<R, F>(&self, operation: F, cx: &App) -> Task<Result<R, RunServiceError>>
    where
        R: Send + 'static,
        F: for<'a> FnOnce(&'a mut RunModel) -> BoxFuture<'a, R> + Send + 'static,
    {
        let pending = enqueue(&self.operations, operation);
        cx.spawn(async move |_| pending.await)
    }
}

fn enqueue<R, F>(
    operations: &mpsc::UnboundedSender<Operation>,
    operation: F,
) -> BoxFuture<'static, Result<R, RunServiceError>>
where
    R: Send + 'static,
    F: for<'a> FnOnce(&'a mut RunModel) -> BoxFuture<'a, R> + Send + 'static,
{
    let (send, receive) = oneshot::channel();
    let queued: Operation = Box::new(move |model| {
        Box::pin(async move {
            let result = operation(model).await;
            // The caller may have stopped waiting. The operation still ran
            // once, and observer snapshots remain the authoritative state.
            let _ = send.send(result);
        })
    });
    let sent = operations.unbounded_send(queued).is_ok();
    Box::pin(async move {
        if sent {
            receive.await.map_err(|_| RunServiceError::Closed)
        } else {
            Err(RunServiceError::Closed)
        }
    })
}

struct RunInspectionBackend(mpsc::UnboundedSender<Operation>);
impl crate::inspection::InspectionBackend for RunInspectionBackend {
    fn availability(
        &self,
        target: crate::inspection::InspectionTarget,
    ) -> BoxFuture<'static, Result<(), crate::inspection::InspectionUnavailable>> {
        let pending = enqueue(&self.0, move |model| {
            Box::pin(async move { model.inspection_availability(&target) })
        });
        Box::pin(async move {
            pending
                .await
                .map_err(|_| crate::inspection::InspectionUnavailable::ServiceClosed)?
        })
    }
    fn request(
        &self,
        target: crate::inspection::InspectionTarget,
        knowledge: Option<std::sync::Arc<crate::knowledge::LoadedKnowledge>>,
    ) -> BoxFuture<
        'static,
        Result<crate::inspection::PendingInspection, crate::inspection::InspectionUnavailable>,
    > {
        let pending = enqueue(&self.0, move |model| {
            Box::pin(async move { model.request_inspection(&target, knowledge.as_deref()) })
        });
        Box::pin(async move {
            pending
                .await
                .map_err(|_| crate::inspection::InspectionUnavailable::ServiceClosed)?
        })
    }
}
