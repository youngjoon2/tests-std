//! Bench model contract 37. Requests carry their own authorization evidence. Only the
//! engine can supply an observation; an accepted local request grants no equipment access.
use super::*;
use futures::FutureExt;
pub use hbs_engine_client::{
    BenchApproval, BenchChannel, BenchConnection, BenchDevice, BenchEvidence, BenchFiles,
    BenchObservation, BenchPermitRequest, BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase,
    DiscoveryCandidate, DiscoveryHint, DiscoveryQuery, Known,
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
    pub preflight: Option<Arc<BenchObservation>>,
    pub connection: Option<u64>,
    pub pending: Option<BenchOperation>,
    pub error: Option<Arc<BenchFault>>,
    /// The last host observation is retained as historical evidence after a lost reply.
    pub stale: bool,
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
                        if op != BenchOperation::Connect && data.connection != Some(report.session)
                        {
                            data.stale = true;
                            data.error = Some(Arc::new(BenchFault::SessionMismatch {
                                expected: data.connection,
                                reported: Arc::new(report),
                            }));
                        } else {
                            if op == BenchOperation::Connect && !report.closed {
                                data.connection = Some(report.session);
                            }
                            if report.closed && data.connection == Some(report.session) {
                                data.connection = None;
                            }
                            data.observation = Some(Arc::new(report));
                            data.stale = false;
                        }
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
    }
}
