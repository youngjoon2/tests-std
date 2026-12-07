use super::{
    Capability, ConformanceReport, ConformanceRequest, FailureDetail, RspTarget, StepFailure,
    StepNote, TestPeer, TypeCase, Vector, VectorResult, VectorStep,
    connection::{BytePeer, Child},
    judge, observations as observe,
    peer::Peer,
    peer_rsp::VirtualTarget,
};
use crate::conformance::Said;
use hbs_bench::descriptor::Descriptor;
use hbs_engine::CallKind;
use hbs_rpc::{Environment, LaunchSpec, Message, Termination};
use hbs_schema::{Name, Value, language::Language};
use hbs_wire::device::{self, Body};
use std::time::Duration;

mod calls;
mod opening;
mod rsp;
mod safety;
mod streams;
#[cfg(all(test, feature = "fixtures"))]
#[path = "../../tests/conformance_process/mod.rs"]
mod tests;

#[derive(Clone)]
struct Channel {
    device: String,
    endpoint: String,
    channel: String,
}

struct Last {
    kind: Option<CallKind>,
    reply: Option<Message>,
    actual: Option<Vec<(Name, Value)>>,
    twin: Option<Vec<(Name, Value)>>,
    sent: Vec<u8>,
    received: Vec<u8>,
}

struct Subscription {
    id: String,
    declaration: crate::ReadingDeclaration,
    next_notification: usize,
    messages: u64,
    credit: u64,
    last_seq: u64,
    items: u64,
    sample: Vec<u8>,
    stop: Vec<u8>,
}

struct Run<'a> {
    reports: super::reports::Layouts,
    request: &'a ConformanceRequest,
    vector: &'a Vector,
    kind: &'a TypeCase,
    position: usize,
    driver: Child,
    twin: Option<Child>,
    channels: Vec<Channel>,
    twins: Vec<Channel>,
    opened: Option<device::DeviceOpened>,
    eof_limit: Option<Duration>,
    plan: Vec<device::SafePlanEntry>,
    revision: u64,
    serial: u64,
    last_call: Option<String>,
    last: Option<Last>,
    notes: Vec<StepNote>,
    step: usize,
    subscription: Option<Subscription>,
    eof: bool,
    safety_checked: bool,
}

pub(super) fn run(request: ConformanceRequest) -> Result<ConformanceReport, crate::LinkError> {
    let mut results = Vec::new();
    for vector in &request.vectors {
        let Some(kind) = request
            .declarations
            .types
            .iter()
            .find(|kind| kind.id == vector.kind)
        else {
            return Err(crate::LinkError {
                kind: crate::LinkErrorKind::InvalidVector,
                loss: None,
                detail: here!(
                    "vector type is not declared",
                    "벡터의 타입이 선언되지 않았다"
                ),
            });
        };
        let count = if vector.capability == Capability::SafetyEof {
            kind.safe.len().max(1)
        } else {
            1
        };
        let mut result = VectorResult {
            vector: vector.clone(),
            completed_steps: 0,
            failure: None,
            notes: Vec::new(),
        };
        for position in 0..count {
            let mut execution = match Run::new(&request, vector, kind, position) {
                Ok(run) => run,
                Err(detail) => {
                    result.failure = Some(failure(vector, 0, detail, Vec::new(), Vec::new()));
                    result.completed_steps = 0;
                    break;
                }
            };
            for (step, action) in vector.steps.iter().enumerate() {
                execution.step = step;
                let write_at = execution.driver.writes.len();
                let read_at = execution.driver.reads.len();
                let outcome = execution.step(action);
                let notes = execution.peer_notes();
                let outcome = outcome.and(notes);
                if let Err(detail) = outcome {
                    result.completed_steps = step;
                    let (sent, received) = execution.failure_bytes(action, write_at, read_at);
                    result.failure = Some(failure(vector, step, detail, sent, received));
                    break;
                }
                result.completed_steps = step + 1;
            }
            let driver_cleanup = execution.driver.cleanup();
            let twin_cleanup = execution.twin.as_mut().map_or(Ok(()), Child::cleanup);
            let cleanup = driver_cleanup.and(twin_cleanup);
            if let Err(detail) = cleanup {
                if let Some(failure) = &mut result.failure {
                    let text = &failure.detail.text;
                    failure.detail.text = human!(
                        |lang| "{}; cleanup: {}",
                        "{}; 정리: {}",
                        text.text(lang),
                        detail.text(lang)
                    );
                } else {
                    result.completed_steps = vector.steps.len() - 1;
                    result.failure = Some(failure(
                        vector,
                        result.completed_steps,
                        detail,
                        Vec::new(),
                        Vec::new(),
                    ));
                }
            }
            result.notes.extend(execution.notes);
            if result.failure.is_some() {
                break;
            }
        }
        results.push(result);
    }
    judge(request.key, &request.vectors, results)
}

fn failure(
    vector: &Vector,
    step: usize,
    text: Said,
    sent: Vec<u8>,
    received: Vec<u8>,
) -> StepFailure {
    StepFailure {
        vector: vector.id.clone(),
        kind: vector.kind.clone(),
        capability: vector.capability.clone(),
        step,
        detail: FailureDetail {
            kind: "conformance_failed".into(),
            text,
        },
        sent,
        received,
    }
}

impl<'a> Run<'a> {
    fn new(
        request: &'a ConformanceRequest,
        vector: &'a Vector,
        kind: &'a TypeCase,
        position: usize,
    ) -> Result<Self, Said> {
        let spec = LaunchSpec {
            executable: request.executable.clone(),
            cwd: request.pack_dir.clone(),
            args: match &request.program {
                super::DriverProgram::Descriptor(file) => vec![
                    "--descriptor".into(),
                    file.into(),
                    "--manifest".into(),
                    "pack.toml".into(),
                ],
                super::DriverProgram::Executable(args) => args.clone(),
            },
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::SafeOnEof,
        };
        let (reports, peer) = match &request.peer {
            TestPeer::Descriptor(descriptor) => {
                let settings = super::select_parameters(
                    &request.declarations.settings,
                    &request.declarations.units,
                )?;
                let reports = super::reports::Layouts::read(descriptor, &settings)?;
                (
                    reports,
                    BytePeer::Descriptor(Box::new(Peer::new(descriptor, reports)?)),
                )
            }
            TestPeer::Rsp(target) => (
                super::reports::Layouts::default(),
                BytePeer::Rsp(VirtualTarget::new(&target.peer.virtual_target)),
            ),
        };
        let driver = Child::launch(spec, Some(peer))?;
        Ok(Self {
            reports,
            request,
            vector,
            kind,
            position,
            driver,
            twin: None,
            channels: Vec::new(),
            twins: Vec::new(),
            opened: None,
            eof_limit: None,
            plan: Vec::new(),
            revision: 0,
            serial: 0,
            last_call: None,
            last: None,
            notes: Vec::new(),
            step: 0,
            subscription: None,
            eof: false,
            safety_checked: false,
        })
    }

    /// The byte descriptor of the request; the RSP virtual target has none.
    fn descriptor(&self) -> Result<&'a Descriptor, Said> {
        let request: &'a ConformanceRequest = self.request;
        match &request.peer {
            TestPeer::Descriptor(descriptor) => Ok(descriptor.as_ref()),
            TestPeer::Rsp(_) => Err(human!(
                "the RSP virtual target has no byte descriptor",
                "RSP 가상 타깃에는 바이트 기술 파일이 없다"
            )),
        }
    }

    /// The RSP virtual target of the request, if it is one.
    fn rsp(&self) -> Option<&'a RspTarget> {
        let request: &'a ConformanceRequest = self.request;
        match &request.peer {
            TestPeer::Rsp(target) => Some(target.as_ref()),
            TestPeer::Descriptor(_) => None,
        }
    }

    /// The notes of the RSP virtual target (packets outside its list) as notes of this step.
    fn peer_notes(&mut self) -> Result<(), Said> {
        if self.rsp().is_none() {
            return Ok(());
        }
        for text in self.driver.rsp()?.take_notes() {
            self.note(text);
        }
        Ok(())
    }

    /// A value of a vector as its wire text and unit, as the protocol sends it; one it cannot
    /// send by the codec's words in `lang`.
    fn shown(value: &Value, lang: Language) -> String {
        match device::value_to_wire(value) {
            Ok(arg) => match arg.unit {
                Some(unit) => format!("{} {unit}", arg.value.get()),
                None => arg.value.get().to_owned(),
            },
            Err(error) => error.message_in(lang),
        }
    }

    fn note(&mut self, text: Said) {
        self.notes.push(StepNote {
            vector: self.vector.id.clone(),
            kind: self.vector.kind.clone(),
            capability: self.vector.capability.clone(),
            step: self.step,
            text,
        });
    }

    fn exchange<B: Body>(&mut self, method: device::Method, body: &B) -> Result<Message, Said> {
        let mut pending = self.driver.request(method, body)?;
        self.driver.wait(&mut pending, true)
    }

    fn twin_exchange<B: Body>(
        &mut self,
        method: device::Method,
        body: &B,
    ) -> Result<Message, Said> {
        let twin = self.twin.as_mut().ok_or_else(|| {
            human!(
                "independent twin has not been opened",
                "독립 쌍둥이를 아직 열지 않았다"
            )
        })?;
        let mut pending = twin.request(method, body)?;
        twin.wait(&mut pending, true)
    }

    fn failure_bytes(
        &self,
        action: &VectorStep,
        writes: usize,
        reads: usize,
    ) -> (Vec<u8>, Vec<u8>) {
        if matches!(
            action,
            VectorStep::CheckOpen
                | VectorStep::ExpectBytes { .. }
                | VectorStep::ExpectTwin
                | VectorStep::ExpectReply(_)
                | VectorStep::ExpectError(_)
                | VectorStep::ExpectFormat(_)
        ) && let Some(last) = &self.last
        {
            return (last.sent.clone(), last.received.clone());
        }
        (
            self.driver.writes[writes..]
                .iter()
                .flat_map(|frame| frame.bytes.clone())
                .collect(),
            self.driver.reads[reads..].concat(),
        )
    }

    /// The observation of the exchange an expectation step looks at.
    fn preceding(&self) -> Result<&Last, Said> {
        self.last
            .as_ref()
            .ok_or_else(|| human!("no preceding exchange", "앞선 교환이 없다"))
    }

    /// The response of that exchange.
    fn response(last: &Last) -> Result<&Message, Said> {
        last.reply.as_ref().ok_or_else(|| {
            human!(
                "preceding action has no response",
                "앞선 동작에 응답이 없다"
            )
        })
    }

    fn remember(&mut self, reply: impl Into<Option<Message>>, writes: usize, reads: usize) {
        self.last = Some(Last {
            kind: None,
            reply: reply.into(),
            actual: None,
            twin: None,
            sent: self.driver.writes[writes..]
                .iter()
                .flat_map(|frame| frame.bytes.clone())
                .collect(),
            received: self.driver.reads[reads..].concat(),
        });
    }

    fn step(&mut self, action: &VectorStep) -> Result<(), Said> {
        match action {
            VectorStep::Handshake(protocol) => self.handshake(*protocol),
            VectorStep::Open => self.open(),
            VectorStep::CheckOpen => self.check_open(),
            VectorStep::Declarations => self.declarations(),
            VectorStep::Invoke { kind, member, args } => self.invoke(*kind, member, args, 0),
            VectorStep::DeclaredSafePlan(revision) => {
                self.prime_safety()?;
                self.declared_plan(*revision, 0)
            }
            VectorStep::StoreSafePlan { revision, entries } => self.store_plan(
                *revision,
                entries
                    .iter()
                    .map(|entry| device::SafePlanEntry {
                        endpoint: self
                            .channels
                            .first()
                            .map_or(String::new(), |channel| channel.endpoint.clone()),
                        channel: entry.channel.clone(),
                        target: entry.target.as_str().into(),
                        delay_ms: entry.delay_ms,
                        grace_ms: entry.grace_ms,
                        session_id: None,
                    })
                    .collect(),
            ),
            VectorStep::Safe => self.safe(),
            VectorStep::ExpectTwin => self.compare_twin(),
            VectorStep::ExpectFormat(reason) => {
                if reason.is_empty()
                    || self
                        .last
                        .as_ref()
                        .and_then(|last| last.actual.as_ref())
                        .is_none()
                {
                    return Err(human!(
                        "format-only step has no typed value or reason",
                        "형식만 보는 단계에 타입 있는 값이나 이유가 없다"
                    ));
                }
                self.note(human!("Form only: {reason}", "형식만 본다: {reason}"));
                Ok(())
            }
            VectorStep::ExpectBytes { bytes, source } => {
                let last = self.preceding()?;
                if &last.sent != bytes {
                    return Err(human!(
                        "whole sent bytes differ ({source}): expected {}, actual {}",
                        "보낸 바이트 전체가 다르다({source}): 기대 {}, 실제 {}",
                        super::peer_frame::hex(bytes),
                        super::peer_frame::hex(&last.sent)
                    ));
                }
                Ok(())
            }
            VectorStep::ExpectReply(expected) => {
                let reply = Self::response(self.preceding()?)?;
                if crate::reply::received(reply) != *expected {
                    return Err(human!("reply differs: {}", "답이 다르다: {}", reply.raw()));
                }
                Ok(())
            }
            VectorStep::ExpectError(expected) => {
                let reply = Self::response(self.preceding()?)?;
                if observe::error(reply)?.as_str() != expected {
                    return Err(human!(
                        "error differs: {}",
                        "오류가 다르다: {}",
                        reply.raw()
                    ));
                }
                Ok(())
            }
            VectorStep::Cancel => {
                let call = self
                    .last_call
                    .clone()
                    .ok_or_else(|| human!("no call to cancel", "취소할 호출이 없다"))?;
                self.driver
                    .notify(device::Method::DeviceCancel, &device::Cancel { call })
            }
            VectorStep::Kick => self.kick(),
            VectorStep::Health => self.health(),
            VectorStep::Subscribe { member } => self.subscribe(member, 0),
            VectorStep::Credit => self.credit(),
            VectorStep::Mark => self.mark(),
            VectorStep::EofIdle => self.eof_case(false, false),
            VectorStep::EofBlocked => self.eof_case(true, false),
            VectorStep::EofNonInterruptible => self.eof_case(true, true),
            VectorStep::Close => self.close(),
        }
    }
}
