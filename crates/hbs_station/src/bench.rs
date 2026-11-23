//! Bench model contract 37. Requests carry their own authorization evidence. Only the
//! engine can supply an observation; an accepted local request grants no equipment access.
use super::*;
use futures::FutureExt;
pub use hbs_engine_client::{
    BenchApproval, BenchChannel, BenchConnection, BenchDevice, BenchEvidence, BenchFiles,
    BenchIdleTime, BenchObservation, BenchPermitRequest, BenchPhase, ChannelOutcome,
    DeviceIdentity, DevicePhase, DiscoveryCandidate, DiscoveryHint, DiscoveryQuery, Known,
};
use hbs_engine_client::{ClientError, DiscoveryResult, Reply};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchOperation {
    Discover,
    Preflight,
    Connect,
    Arm,
    Keep,
    MakeSafe,
    Close,
    IssuePermit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchRequest {
    Discover(DiscoveryQuery),
    Preflight(BenchFiles),
    Connect(BenchFiles),
    Arm(BenchApproval),
    Keep,
    MakeSafe,
    Close,
    IssuePermit(BenchPermitRequest),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchFault {
    Client(ClientError),
    SessionMismatch {
        expected: Option<u64>,
        reported: Arc<BenchObservation>,
    },
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BenchSnapshot {
    pub candidates: Option<Arc<[DiscoveryCandidate]>>,
    pub observation: Option<Arc<BenchObservation>>,
    /// Local receipt time of the current engine clock pair. Unrelated frames do not extend it.
    pub idle_received: Option<std::time::Instant>,
    pub preflight: Option<Arc<BenchObservation>>,
    pub connection: Option<u64>,
    pub pending: Option<BenchOperation>,
    pub error: Option<Arc<BenchFault>>,
    /// The last host observation is retained as historical evidence after a lost reply.
    pub stale: bool,
    /// A process notification can arrive before the connect reply future is polled.
    early: Option<Arc<BenchObservation>>,
}

impl BenchSnapshot {
    fn publish(&mut self, report: Arc<BenchObservation>) -> bool {
        if let Some(previous) = &self.observation
            && previous.session == report.session
            && let Some(revision) = previous.revision
            && report.revision.is_none_or(|n| n <= revision)
        {
            return false;
        }
        if report.idle_time.is_none() {
            self.idle_received = None;
        } else if self
            .observation
            .as_ref()
            .is_none_or(|old| old.session != report.session || old.idle_time != report.idle_time)
        {
            self.idle_received = Some(std::time::Instant::now());
        }
        if report.closed {
            self.connection = None;
        }
        self.observation = Some(report);
        self.stale = false;
        true
    }
    fn answered(
        &mut self,
        op: BenchOperation,
        requested: Option<u64>,
        report: Arc<BenchObservation>,
    ) {
        if op != BenchOperation::Connect && requested != Some(report.session) {
            self.stale = true;
            self.error = Some(Arc::new(BenchFault::SessionMismatch {
                expected: requested,
                reported: report,
            }));
            return;
        }
        // Closing is terminal for this session. Its close notification may have won the
        // race against a response even though that response arrived at the caller later.
        if self.connection.is_none()
            && self
                .observation
                .as_ref()
                .is_some_and(|old| old.session == report.session && old.closed)
        {
            return;
        }
        let session = report.session;
        if op == BenchOperation::Connect && !report.closed {
            self.connection = Some(session);
        }
        self.publish(report);
        if op == BenchOperation::Connect
            && let Some(early) = self.early.take()
            && early.session == session
        {
            self.publish(early);
        }
    }
    pub(super) fn observed(&mut self, report: Arc<BenchObservation>) -> bool {
        if report.revision.is_none() {
            return false;
        }
        if self.connection == Some(report.session) {
            return self.publish(report);
        }
        if self.pending == Some(BenchOperation::Connect)
            && self.early.as_ref().is_none_or(|held| {
                (report.session, report.revision) > (held.session, held.revision)
            })
        {
            self.early = Some(report);
        }
        false
    }
}

enum Response {
    Observation(BenchObservation),
    Discovery(DiscoveryResult),
}

impl Station {
    /// Accepts one request at a time. Safety may supersede an outstanding normal operation.
    pub fn request_bench(
        &mut self,
        request: BenchRequest,
        cx: &mut Context<Self>,
    ) -> Result<(), StationError> {
        if self.snapshot.session != SessionState::Ready {
            return Err(StationError::NoSession);
        }
        let bench = &self.snapshot.bench;
        if let Some(pending) = bench.pending
            && (!matches!(request, BenchRequest::MakeSafe)
                || matches!(pending, BenchOperation::MakeSafe | BenchOperation::Close))
        {
            return Err(StationError::SessionBusy);
        }
        if bench.stale
            && matches!(
                request,
                BenchRequest::Arm(_) | BenchRequest::Keep | BenchRequest::IssuePermit(_)
            )
        {
            return Err(StationError::BenchDataStale);
        }
        let requested_session = bench.connection;
        let port = self.bench_port.as_ref().ok_or(StationError::NoSession)?;
        let current = || {
            bench
                .connection
                .map(|session| BenchConnection { session })
                .ok_or(StationError::NoSession)
        };
        let serial = self
            .bench_serial
            .checked_add(1)
            .ok_or(StationError::GenerationExhausted)?;
        let generation = self.snapshot.generation;
        let mut control = port.borrow_mut();
        let observation = |reply: Reply<BenchObservation>| {
            reply
                .map(|result| result.map(Response::Observation))
                .boxed()
        };
        let (op, reply) = match &request {
            BenchRequest::Discover(query) => (
                BenchOperation::Discover,
                control
                    .discover(query)
                    .map(|r| r.map(Response::Discovery))
                    .boxed(),
            ),
            BenchRequest::Preflight(files) => (
                BenchOperation::Preflight,
                observation(control.preflight(files)),
            ),
            BenchRequest::Connect(files) if bench.connection.is_none() => {
                (BenchOperation::Connect, observation(control.connect(files)))
            }
            BenchRequest::Connect(_) => return Err(StationError::SessionBusy),
            BenchRequest::Arm(approval) if approval.session == current()?.session => {
                (BenchOperation::Arm, observation(control.arm(approval)))
            }
            BenchRequest::IssuePermit(data) if data.approval.session == current()?.session => (
                BenchOperation::IssuePermit,
                observation(control.issue_permit(data)),
            ),
            BenchRequest::Keep => (BenchOperation::Keep, observation(control.keep(&current()?))),
            BenchRequest::MakeSafe => (
                BenchOperation::MakeSafe,
                observation(control.make_safe(&current()?)),
            ),
            BenchRequest::Close => (
                BenchOperation::Close,
                observation(control.close_bench(&current()?)),
            ),
            BenchRequest::Arm(_) | BenchRequest::IssuePermit(_) => {
                return Err(StationError::NoSession);
            }
        };
        drop(control);
        self.bench_serial = serial;
        let data = Arc::make_mut(&mut self.snapshot);
        if op == BenchOperation::Connect {
            data.bench.early = None;
        }
        data.bench.pending = Some(op);
        data.bench.error = None;
        cx.emit(StationEvent::Changed(self.snapshot()));
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |station, cx| {
                if station.snapshot.generation != generation
                    || station.bench_serial != serial
                    || station.snapshot.bench.pending != Some(op)
                {
                    return;
                }
                let data = &mut Arc::make_mut(&mut station.snapshot).bench;
                data.pending = None;
                match result {
                    Ok(Response::Discovery(list)) => data.candidates = Some(list.candidates.into()),
                    Ok(Response::Observation(report)) if op == BenchOperation::Preflight => {
                        data.preflight = Some(Arc::new(report));
                    }
                    Ok(Response::Observation(report)) => {
                        data.answered(op, requested_session, Arc::new(report));
                    }
                    Err(error) => {
                        data.stale = true;
                        data.error = Some(Arc::new(BenchFault::Client(error)));
                    }
                }
                cx.emit(StationEvent::Changed(station.snapshot()));
            });
        })
        .detach();
        Ok(())
    }
    pub(super) fn bench_control_lost(&mut self) {
        self.bench_port = None;
        let data = &mut Arc::make_mut(&mut self.snapshot).bench;
        data.stale |= data.pending.is_some() || data.connection.is_some();
        data.pending = None;
        data.early = None;
    }
}

#[cfg(test)]
#[path = "../tests/bench/revisions.rs"]
mod revisions;
