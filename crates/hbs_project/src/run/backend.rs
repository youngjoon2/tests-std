use super::*;
use futures::{Stream, future::BoxFuture};
use hbs_hilbench::{Session, SessionRequest};
use hbs_rpc::mcp::McpEvent;
use std::{pin::Pin, sync::MutexGuard};

pub(super) type EventStream = Pin<Box<dyn Stream<Item = McpEvent> + Send>>;
pub(super) type EndMonitor = Arc<dyn Fn() -> Option<hbs_rpc::EndReason> + Send + Sync>;

pub(super) struct Connected {
    pub events: EventStream,
    pub termination: BoxFuture<'static, hbs_rpc::EndReason>,
}

// The only production implementation delegates protocol and process ownership to
// the established client. The second implementation exists only in unit tests.
pub(super) trait Backend: Send {
    fn connect(
        &mut self,
        executable: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>>;
    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>>;
    fn feature(&self, feature: Feature) -> Result<(), Unavailable>;
    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable>;
    fn get(&mut self, id: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable>;
    fn cancel(&mut self, id: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable>;
    fn summary(
        &mut self,
        job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable>;
    fn close(&mut self) -> BoxFuture<'_, Result<(), hbs_rpc::Error>>;
    fn end_reason(&self) -> Option<hbs_rpc::EndReason>;
    fn monitor(&self) -> Option<EndMonitor> {
        None
    }
}

pub(super) struct Client {
    session: Arc<Mutex<Option<Session>>>,
    workspace: PathBuf,
}

fn lock(session: &Mutex<Option<Session>>) -> MutexGuard<'_, Option<Session>> {
    match session.lock() {
        Ok(owner) => owner,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Preparation borrows Session across awaits. Temporarily own it without
/// holding a mutex; abandoning the future restores ownership for close().
struct PrepareLease {
    shared: Arc<Mutex<Option<Session>>>,
    session: Option<Session>,
}

impl Drop for PrepareLease {
    fn drop(&mut self) {
        if let Some(session) = self.session.take() {
            *lock(&self.shared) = Some(session);
        }
    }
}

impl Client {
    pub fn new(workspace: PathBuf) -> Self {
        Self {
            session: Arc::new(Mutex::new(None)),
            workspace,
        }
    }
    fn missing(&self) -> Unavailable {
        Unavailable {
            reason: Box::new(hbs_hilbench::UnavailableReason::NotPrepared),
            workspace: self.workspace.clone(),
            requested_path: None,
            tool_list: None,
            contracts: Feature::Start.contracts(),
        }
    }
}

impl Backend for Client {
    fn connect(
        &mut self,
        executable: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>> {
        Box::pin(async move {
            let (session, events) = SessionRequest::new(executable, workspace)?
                .connect()
                .await?;
            let termination = Box::pin(session.termination());
            *lock(&self.session) = Some(session);
            Ok(Connected {
                events: Box::pin(events),
                termination,
            })
        })
    }
    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>> {
        Box::pin(async move {
            let session = lock(&self.session).take().ok_or_else(|| self.missing())?;
            let mut lease = PrepareLease {
                shared: Arc::clone(&self.session),
                session: Some(session),
            };
            let result = match lease.session.as_mut() {
                Some(session) => session.prepare().await.map(|_| ()),
                None => Err(self.missing()),
            };
            drop(lease);
            result
        })
    }
    fn feature(&self, feature: Feature) -> Result<(), Unavailable> {
        let owner = lock(&self.session);
        let ready = owner
            .as_ref()
            .and_then(Session::ready)
            .ok_or_else(|| self.missing())?;
        let result = match feature {
            Feature::Start => &ready.start,
            Feature::Get => &ready.get,
            Feature::Cancel => &ready.cancel,
            Feature::Summary => &ready.summary,
            Feature::Inspect => &ready.inspect,
        };
        result.as_ref().map(|_| ()).map_err(|reason| Unavailable {
            reason: Box::new(reason.clone()),
            workspace: self.workspace.clone(),
            requested_path: None,
            tool_list: Some(Arc::clone(&ready.tool_list)),
            contracts: feature.contracts(),
        })
    }
    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        lock(&self.session)
            .as_mut()
            .ok_or_else(|| self.missing())?
            .start_mock(input)
    }
    fn get(&mut self, id: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        lock(&self.session)
            .as_mut()
            .ok_or_else(|| self.missing())?
            .get_job(id)
    }
    fn cancel(&mut self, id: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        lock(&self.session)
            .as_mut()
            .ok_or_else(|| self.missing())?
            .cancel_job(id)
    }
    fn summary(
        &mut self,
        job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        lock(&self.session)
            .as_mut()
            .ok_or_else(|| self.missing())?
            .result_summary(job)
    }
    fn close(&mut self) -> BoxFuture<'_, Result<(), hbs_rpc::Error>> {
        Box::pin(async move {
            let pending = lock(&self.session).as_mut().map(Session::close);
            if let Some(pending) = pending {
                pending.await?;
            }
            *lock(&self.session) = None;
            Ok(())
        })
    }
    fn end_reason(&self) -> Option<hbs_rpc::EndReason> {
        lock(&self.session).as_ref().and_then(Session::end_reason)
    }
    fn monitor(&self) -> Option<EndMonitor> {
        // Observers do not extend the process owner's lifetime. Retaining a UI
        // observer after dropping the model must not keep the session alive.
        let session = Arc::downgrade(&self.session);
        Some(Arc::new(move || {
            let shared = session.upgrade()?;
            let owner = lock(&shared);
            owner.as_ref().and_then(Session::end_reason)
        }))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn connection_monitor_does_not_extend_session_ownership() {
        // The observer must not keep an app-closed transport/process alive.
        let client = Client::new(PathBuf::from("C:/fake-workspace"));
        let owner = Arc::downgrade(&client.session);
        let monitor = client.monitor().unwrap();
        assert_eq!(monitor(), None);
        drop(client);
        assert!(owner.upgrade().is_none());
        assert_eq!(monitor(), None);
    }

    #[test]
    fn connection_monitor_preserves_access_after_internal_mutex_poison() {
        // ER-5: cleanup and observation must not introduce a second panic.
        let client = Client::new(PathBuf::from("C:/fake-workspace"));
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _owner = lock(&client.session);
            panic!("fake internal interruption");
        }));
        assert!(failure.is_err());
        assert_eq!(client.monitor().unwrap()(), None);
    }
}
