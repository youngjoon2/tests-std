//! Package UXR-W3I (contract change UXR-C4, ADR 0072 decision 1; `hbs_station.md` "꾸러미
//! UXR-W3I"): this PC's unattended permits as the engine read them (`permit.manage` `list`), and
//! one revoked by a person (`revoke`). The station reads the PC store only through the engine.
//!
//! - It reads when it is asked to: a person opens the list, presses [새로 고침], or a revoke's
//!   answer comes. It does not poll, and an issue does not read again. The listing is the one
//!   of its `listed_utc` and stays until the next answer replaces it.
//! - A revoke changes nothing here until the engine answers: the answer's list is the listing.
//!   A refusal stays with its words; a lost answer is not sent again.
//! - Nothing here arms, disarms, keeps or stops: the bench's state, its idle limit and a run
//!   are not touched, and neither are the permits issued in this app run
//!   ([`BenchSnapshot::permits`]: what was issued, not what is valid).
use super::*;
/// The engine's error reply a refused permit request holds (`ClientError::Remote`), so that a
/// view can tell an id the engine does not hold from a store it could not read.
pub use hbs_engine_client::{ControlErrorKind, ErrorData, ErrorObject};
pub use hbs_engine_client::{
    PERMIT_UNKNOWN, PermitAction, PermitDevice, PermitEntry as ListedPermit, PermitOperation,
    PermitReport,
};
use hbs_schema::language::LocalizedText;

/// This PC's permits as the engine read them: the moment it made its answer (UTC seconds;
/// `None` when its clock gave none, and then no permit says whether it has expired) and every
/// permit of the permit file in its order, the engine's answer as it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitListing {
    pub listed_utc: Option<i64>,
    pub permits: Arc<[ListedPermit]>,
}

/// A request of this PC's permits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermitRequest {
    List,
    /// The permit's id: a person confirmed its revoke.
    Revoke(Arc<str>),
}

/// A request that did not come to an answer: the request and the client's error (the engine's
/// refusal with its words, or the end that lost the answer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitFailure {
    pub request: PermitRequest,
    pub error: ClientError,
}

/// What the station holds of this PC's permits. A new engine session keeps it: it is about this
/// PC's store, not about a session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PcPermits {
    /// `None` before any answer: not an empty list.
    pub listing: Option<Arc<PermitListing>>,
    /// The request sent whose answer has not come.
    pub pending: Option<PermitRequest>,
    /// The last request that did not come to an answer; a later answer clears it.
    pub failure: Option<Arc<PermitFailure>>,
    /// The ids the engine answered as revoked in this app run, in that order.
    pub revoked: Arc<[Arc<str>]>,
}

impl PcPermits {
    /// The engine session ended with a request waiting: its answer is lost.
    pub(super) fn lost(&mut self, end: &SessionState) {
        let Some(request) = self.pending.take() else {
            return;
        };
        let end = match end {
            SessionState::ControlEnded(end) => end.clone(),
            _ => hbs_engine_client::EngineEnd::Unknown,
        };
        self.failure = Some(Arc::new(PermitFailure {
            request,
            error: ClientError::Ended(end),
        }));
    }
}

impl Station {
    /// Sends `permit.manage` for `request` once. Refused with the reason in both languages when
    /// no engine session is ready or another permit request waits for its answer. The caller of
    /// [`PermitRequest::Revoke`] is the assembly after a person's confirmation, never an AI
    /// operation (`hbs_station.md` "AI 조작과 벤치").
    pub fn request_permits(
        &mut self,
        request: PermitRequest,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        if self.snapshot.session != SessionState::Ready {
            return Err(hbs_schema::human_text!(
                "no open engine session",
                "열린 엔진 세션 없음"
            ));
        }
        if self.snapshot.bench.pc_permits.pending.is_some() {
            return Err(hbs_schema::human_text!(
                "awaiting engine response",
                "엔진 응답 대기"
            ));
        }
        let Some(port) = self.bench_port.as_ref() else {
            return Err(hbs_schema::human_text!(
                "no open engine session",
                "열린 엔진 세션 없음"
            ));
        };
        let Some(number) = self.permit_number.checked_add(1) else {
            return Err(hbs_schema::human_text!(
                "permit request numbers exhausted",
                "허가 요청 번호를 모두 사용함"
            ));
        };
        let action = match &request {
            PermitRequest::List => PermitAction {
                operation: Known::Known(PermitOperation::List),
                permit: None,
            },
            PermitRequest::Revoke(id) => PermitAction {
                operation: Known::Known(PermitOperation::Revoke),
                permit: Some(id.to_string()),
            },
        };
        let reply = port.borrow_mut().manage_permit(&action);
        self.permit_number = number;
        let permits = &mut Arc::make_mut(&mut self.snapshot).bench.pc_permits;
        permits.pending = Some(request);
        permits.failure = None;
        cx.emit(StationEvent::Changed(self.snapshot()));
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |station, cx| {
                station.permits_answered(number, result, cx)
            });
        })
        .detach();
        Ok(())
    }

    /// The answer of permit request `number`. One that an engine end already called lost, or of
    /// an earlier request, changes nothing.
    fn permits_answered(
        &mut self,
        number: u64,
        result: Result<PermitReport, ClientError>,
        cx: &mut Context<Self>,
    ) {
        if self.permit_number != number || self.snapshot.bench.pc_permits.pending.is_none() {
            return;
        }
        let permits = &mut Arc::make_mut(&mut self.snapshot).bench.pc_permits;
        let Some(request) = permits.pending.take() else {
            return;
        };
        match result {
            Ok(report) => {
                if let Some(id) = &report.revoked
                    && !permits.revoked.iter().any(|known| known.as_ref() == id)
                {
                    let mut revoked = permits.revoked.to_vec();
                    revoked.push(Arc::from(id.as_str()));
                    permits.revoked = revoked.into();
                }
                permits.listing = Some(Arc::new(PermitListing {
                    listed_utc: report.listed_utc,
                    permits: report.permits.into(),
                }));
            }
            Err(error) => {
                permits.failure = Some(Arc::new(PermitFailure { request, error }));
            }
        }
        cx.emit(StationEvent::Changed(self.snapshot()));
    }
}
