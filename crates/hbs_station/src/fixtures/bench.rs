//! Hand-driven control barriers. A receiver records even an identical repeated request.
//! Dropping its answer models a lost response without completing the operation locally.
use futures::channel::oneshot;
use hbs_engine_client::{
    BenchApproval, BenchConnection, BenchControl, BenchFiles, BenchObservation, BenchPermitRequest,
    BenchRecovery, ClientError, DiscoveryQuery, DiscoveryResult, EngineEnd, PermitAction,
    PermitReport, RecoveryReport, Reply,
};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

pub type BenchAnswer<T> = oneshot::Sender<Result<T, ClientError>>;
pub enum BenchCall {
    Observe(BenchConnection, BenchAnswer<BenchConnection>),
    Manual(
        hbs_engine_client::ManualRequest,
        BenchAnswer<hbs_engine_client::ManualResult>,
    ),
    Discover(DiscoveryQuery, BenchAnswer<DiscoveryResult>),
    Inspect(BenchFiles, BenchAnswer<BenchObservation>),
    Connect(BenchFiles, BenchAnswer<BenchObservation>),
    Arm(BenchApproval, BenchAnswer<BenchObservation>),
    Keep(BenchConnection, BenchAnswer<BenchObservation>),
    MakeSafe(BenchConnection, BenchAnswer<BenchObservation>),
    CloseBench(BenchConnection, BenchAnswer<BenchObservation>),
    IssuePermit(BenchPermitRequest, BenchAnswer<BenchObservation>),
    Recover(BenchRecovery, BenchAnswer<RecoveryReport>),
    /// UXR-W3I: `permit.manage`.
    ManagePermit(PermitAction, BenchAnswer<PermitReport>),
}
#[derive(Clone, Default)]
pub struct BenchBarrier(Rc<RefCell<VecDeque<BenchCall>>>);
impl BenchBarrier {
    pub fn next_call(&self) -> Option<BenchCall> {
        self.0.borrow_mut().pop_front()
    }
    fn send<T: Send + 'static>(&self, make: impl FnOnce(BenchAnswer<T>) -> BenchCall) -> Reply<T> {
        let (tx, rx) = oneshot::channel();
        self.0.borrow_mut().push_back(make(tx));
        Box::pin(async move {
            rx.await
                .unwrap_or(Err(ClientError::Ended(EngineEnd::Unknown)))
        })
    }
}
impl BenchControl for BenchBarrier {
    fn observe(&mut self, connection: &BenchConnection) -> Reply<BenchConnection> {
        self.send(|reply| BenchCall::Observe(connection.clone(), reply))
    }
    fn manual(
        &mut self,
        data: &hbs_engine_client::ManualRequest,
    ) -> Reply<hbs_engine_client::ManualResult> {
        self.send(|answer| BenchCall::Manual(data.clone(), answer))
    }
    fn discover(&mut self, data: &DiscoveryQuery) -> Reply<DiscoveryResult> {
        self.send(|answer| BenchCall::Discover(data.clone(), answer))
    }
    fn preflight(&mut self, data: &BenchFiles) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::Inspect(data.clone(), answer))
    }
    fn connect(&mut self, data: &BenchFiles) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::Connect(data.clone(), answer))
    }
    fn arm(&mut self, data: &BenchApproval) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::Arm(data.clone(), answer))
    }
    fn keep(&mut self, data: &BenchConnection) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::Keep(data.clone(), answer))
    }
    fn make_safe(&mut self, data: &BenchConnection) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::MakeSafe(data.clone(), answer))
    }
    fn close_bench(&mut self, data: &BenchConnection) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::CloseBench(data.clone(), answer))
    }
    fn issue_permit(&mut self, data: &BenchPermitRequest) -> Reply<BenchObservation> {
        self.send(|answer| BenchCall::IssuePermit(data.clone(), answer))
    }
    fn recover(&mut self, data: &BenchRecovery) -> Reply<RecoveryReport> {
        self.send(|answer| BenchCall::Recover(data.clone(), answer))
    }
    fn manage_permit(&mut self, data: &PermitAction) -> Reply<PermitReport> {
        self.send(|answer| BenchCall::ManagePermit(data.clone(), answer))
    }
}
