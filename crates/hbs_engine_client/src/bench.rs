//! The engine is the only authority for bench observations. A lost reply is not retried.
use crate::{EngineControl, Reply, requests::done};
use hbs_rpc::Lane;
use hbs_wire::{control as c, device::Body};

/// An asynchronous engine control port shared by the real client and the barrier fixture.
pub trait BenchControl {
    fn observe(&mut self, connection: &c::BenchConnection) -> Reply<c::BenchConnection>;
    fn manual(&mut self, data: &c::ManualRequest) -> Reply<c::ManualResult>;
    fn discover(&mut self, data: &c::DiscoveryQuery) -> Reply<c::DiscoveryResult>;
    fn preflight(&mut self, data: &c::BenchFiles) -> Reply<c::BenchObservation>;
    fn connect(&mut self, data: &c::BenchFiles) -> Reply<c::BenchObservation>;
    fn arm(&mut self, data: &c::BenchApproval) -> Reply<c::BenchObservation>;
    fn keep(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation>;
    fn make_safe(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation>;
    fn close_bench(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation>;
    /// The ledger's channels of a bench file made safe without a connection (FX-SAFE,
    /// `hbs_wire.md` 29.1). Urgent, as a safety request; a lost answer is not retried.
    fn recover(&mut self, data: &c::BenchRecovery) -> Reply<c::RecoveryReport>;
    fn issue_permit(&mut self, data: &c::BenchPermitRequest) -> Reply<c::BenchObservation>;
    /// This PC's unattended permits listed, or one revoked (`permit.manage`, UXR-W3I): on the
    /// connection that takes `pack.manage`, no bench connection needed. A lost answer, a revoke's
    /// too, is not sent again: listing again says what the store holds.
    fn manage_permit(&mut self, data: &c::PermitAction) -> Reply<c::PermitReport>;
}

impl EngineControl {
    pub fn manage_pack(&self, data: &c::PackAction) -> Reply<c::PackReport> {
        self.bench_reply(c::Method::ManagePack, data, Lane::Normal)
    }

    fn bench_reply<T: Body + Send + 'static>(
        &self,
        method: c::Method,
        data: &impl Body,
        lane: Lane,
    ) -> Reply<T> {
        self.bench_reply_if(method, data, lane, |_| true)
    }

    /// [`EngineControl::bench_reply`] that takes only an answer `taken` takes; any other is a
    /// protocol end with its raw line.
    fn bench_reply_if<T: Body + Send + 'static>(
        &self,
        method: c::Method,
        data: &impl Body,
        lane: Lane,
        taken: impl FnOnce(&T) -> bool + Send + 'static,
    ) -> Reply<T> {
        if let Err(error) = self.session.lock().available() {
            return done(Err(error));
        }
        if !self
            .session
            .lock()
            .targets
            .contains(&crate::Known::Known(crate::Target::Bench))
        {
            return done(Err(crate::ClientError::NotReady));
        }
        self.simple_if(method, data, lane, taken)
    }
}

impl BenchControl for EngineControl {
    fn observe(&mut self, connection: &c::BenchConnection) -> Reply<c::BenchConnection> {
        self.bench_reply(c::Method::Observe, connection, Lane::Normal)
    }
    fn manual(&mut self, data: &c::ManualRequest) -> Reply<c::ManualResult> {
        // UXR-C4: the values a read read come only to a request that asked for them (a verb's
        // cannot: the codec refuses `values` there).
        let asked = data.values == Some(true);
        self.bench_reply_if(
            c::Method::Manual,
            data,
            Lane::Normal,
            move |answer: &c::ManualResult| asked || answer.readings.is_none(),
        )
    }
    fn discover(&mut self, data: &c::DiscoveryQuery) -> Reply<c::DiscoveryResult> {
        self.bench_reply(c::Method::Discover, data, Lane::Normal)
    }

    fn preflight(&mut self, data: &c::BenchFiles) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::Inspect, data, Lane::Normal)
    }

    fn connect(&mut self, data: &c::BenchFiles) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::Connect, data, Lane::Normal)
    }

    fn arm(&mut self, data: &c::BenchApproval) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::Arm, data, Lane::Normal)
    }

    fn keep(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::Keep, data, Lane::Normal)
    }

    fn make_safe(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::MakeSafe, data, Lane::Urgent)
    }

    fn close_bench(&mut self, data: &c::BenchConnection) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::CloseBench, data, Lane::Urgent)
    }

    fn recover(&mut self, data: &c::BenchRecovery) -> Reply<c::RecoveryReport> {
        self.bench_reply(c::Method::Recover, data, Lane::Urgent)
    }

    fn issue_permit(&mut self, data: &c::BenchPermitRequest) -> Reply<c::BenchObservation> {
        self.bench_reply(c::Method::IssuePermit, data, Lane::Normal)
    }
    fn manage_permit(&mut self, data: &c::PermitAction) -> Reply<c::PermitReport> {
        self.bench_reply(c::Method::PermitManage, data, Lane::Normal)
    }
}
