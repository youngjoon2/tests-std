//! The runner's part of the RSP virtual target (contract change REV-DBG-C, ADR 0068;
//! `conformance.md`, "RSP virtual target"; `hbs_link.md`): the inputs `[given]` puts first, the
//! declared call order and priming, the two error cases of `rsp`, the safety bytes by the RSP
//! rules and the model observation of the run state.
use super::super::{
    Parameter, Reading, Selection, declarations::GIVEN, peer_rsp, select_parameters,
};
use super::{Run, Subscription, observe};
use crate::conformance::Said;
use hbs_engine::CallKind;
use hbs_schema::{ClockName, Name, Value, language::Language};
use hbs_wire::{
    Known,
    device::{self, Method},
};

/// The `debugger@1` reading the run state of the virtual target is compared as
/// (`conformance.md`): a fact declared by the contract, since the RSP peer answers
/// `debugger@1` alone.
const STATE: &str = "state";
/// The grace of `safe_eof_noninterruptible` for an RSP driver, which has no descriptor
/// `reply_timeout` (`conformance.md`).
pub(super) const GRACE_MS: u64 = 50;

/// The selections of `params` with the given values first, in declared order: a given value
/// is checked against its parameter's type, the others follow the selection rule.
fn given_first(
    given: &[(Name, Value)],
    params: &[Parameter],
    units: &hbs_schema::UnitTable,
) -> Result<Vec<Selection>, Said> {
    if let Some((name, _)) = given
        .iter()
        .find(|(name, _)| !params.iter().any(|param| &param.name == name))
    {
        return Err(human!(
            "the given input {} is not a declared input",
            "적합성 입력 {}는 선언한 입력이 아니다",
            name.as_str()
        ));
    }
    let mut chosen = Vec::new();
    for param in params {
        match given.iter().find(|(name, _)| name == &param.name) {
            Some((_, value)) => {
                checked(value, param, units)?;
                chosen.push(Selection {
                    name: param.name.clone(),
                    value: value.clone(),
                    source: GIVEN.english,
                });
            }
            None => chosen.extend(select_parameters(std::slice::from_ref(param), units)?),
        }
    }
    Ok(chosen)
}

/// A given value is a value of its parameter's type, as a selected one is.
fn checked(value: &Value, param: &Parameter, units: &hbs_schema::UnitTable) -> Result<(), Said> {
    let given = |why: &dyn Fn(Language) -> String| {
        human!(
            |lang| "given {}: {}",
            "{}에 준 값: {}",
            param.name.as_str(),
            why(lang)
        )
    };
    let wire =
        device::value_to_wire(value).map_err(|error| given(&|lang| error.message_in(lang)))?;
    device::arg_from_wire(&wire, &param.value_type, units)
        .map_err(|error| given(&|lang| crate::words::value_fault_in(&error, lang)))?;
    Ok(())
}

impl Run<'_> {
    /// The open settings and target keys: the given values first for an RSP virtual target,
    /// the selection rule for the rest (`conformance.md`, "how the required set is covered").
    pub(super) fn open_inputs(&self) -> Result<(Vec<Selection>, Vec<Selection>), Said> {
        let declarations = &self.request.declarations;
        let units = &declarations.units;
        match self.rsp() {
            None => Ok((
                select_parameters(&declarations.settings, units)?,
                select_parameters(&declarations.target, units)?,
            )),
            Some(rsp) => Ok((
                given_first(&rsp.settings, &declarations.settings, units)?,
                given_first(&rsp.target, &declarations.target, units)?,
            )),
        }
    }

    /// The given value of `member.parameter`, if the RSP virtual target gives one.
    pub(super) fn given_input(&self, member: &Name, parameter: &Name) -> Option<Value> {
        self.rsp()?
            .inputs
            .iter()
            .find(|input| &input.member == member && &input.parameter == parameter)
            .map(|input| input.value.clone())
    }

    /// The declared verbs of `[order].declarations`, in that order.
    pub(super) fn ordered_verbs(&self) -> Result<Option<Vec<super::super::Verb>>, Said> {
        let Some(rsp) = self.rsp() else {
            return Ok(None);
        };
        rsp.peer
            .order
            .declarations
            .iter()
            .map(|name| {
                self.kind
                    .verbs
                    .iter()
                    .find(|verb| verb.name == name.value)
                    .cloned()
                    .ok_or_else(|| {
                        human!(
                            "the order names {}, which is not a declared verb",
                            "차례가 선언한 동작이 아닌 {}를 부른다",
                            name.value.as_str()
                        )
                    })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    /// The verbs of `[order].prime.<position>` for the safe position at `position`; `None`
    /// for a descriptor peer. An RSP order without the position is a refusal.
    pub(super) fn prime_verbs(&self, position: usize) -> Result<Option<Vec<Name>>, Said> {
        let Some(rsp) = self.rsp() else {
            return Ok(None);
        };
        let Some(safe) = self.kind.safe.get(position) else {
            return Ok(Some(Vec::new()));
        };
        if safe.verb.is_none() {
            return Ok(Some(Vec::new()));
        }
        let word = safe.position.as_ref().ok_or_else(|| {
            human!(
                "an RSP order primes named safe positions only",
                "RSP 차례는 이름 있는 안전 위치만 준비한다"
            )
        })?;
        rsp.peer
            .order
            .prime
            .iter()
            .find(|(key, _)| &key.value == word)
            .map(|(_, names)| Some(names.iter().map(|name| name.value.clone()).collect()))
            .ok_or_else(|| {
                human!(
                    "the RSP order has no prime for the safe position {}",
                    "RSP 차례에 안전 위치 {}의 prime이 없다",
                    word.as_str()
                )
            })
    }

    /// The bytes the driver must write for the saved plan on the virtual target as it is now,
    /// by the RSP rules; with `answered` each reply packet of the target is acknowledged.
    pub(super) fn rsp_safe_bytes(&mut self, answered: bool) -> Result<Vec<u8>, Said> {
        let mut bytes = Vec::new();
        for item in self.plan.clone() {
            bytes.extend(self.driver.rsp()?.safe_bytes(&item.target, answered)?);
        }
        Ok(bytes)
    }

    /// The written frames from `start` are exactly `expected` (the RSP safety bytes).
    pub(super) fn check_rsp_safe_bytes(&self, start: usize, expected: &[u8]) -> Result<(), Said> {
        let written = self.driver.writes[start..]
            .iter()
            .flat_map(|frame| frame.bytes.clone())
            .collect::<Vec<_>>();
        if written != expected {
            let at = self.plan.first().map_or_else(String::new, |item| {
                format!("{}/{}", item.endpoint, item.channel)
            });
            return Err(human!(
                "saved safe bytes/order differ at {}: expected {}, actual {}",
                "{}에서 저장한 안전 바이트나 차례가 다르다: 기대 {}, 실제 {}",
                at,
                super::super::peer_frame::hex(expected),
                super::super::peer_frame::hex(&written)
            ));
        }
        Ok(())
    }

    /// The model observation (no bytes, outside the journal): the virtual target's run state
    /// compared, by the declared correspondence, with the independent twin's `state`.
    pub(super) fn observe_run_state(&mut self) -> Result<(), Said> {
        let state = Name::new(STATE).ok_or_else(|| {
            human!(
                "invalid product reading name",
                "제품의 읽기 이름이 올바르지 않다"
            )
        })?;
        let reading = self
            .kind
            .readings
            .iter()
            .find(|reading| reading.name == state && !reading.event)
            .cloned()
            .ok_or_else(|| {
                human!(
                    "the type has no state reading for the virtual target",
                    "가상 타깃을 견줄 state 읽기가 타입에 없다"
                )
            })?;
        let args = self.parameters(&state, &reading.params, &[])?;
        let twin = self.twin_invoke(&state, &args, 0)?;
        let values = observe::values(
            &twin,
            &reading.output,
            ClockName::Virtual,
            &self.request.declarations.units,
        )?;
        let expected = values
            .iter()
            .find(|(name, _)| name == &state)
            .map(|(_, value)| value.clone());
        let run = self.driver.rsp()?.run_state();
        let agrees = matches!(&expected, Some(Value::Word(word)) if word.as_str() == run.word());
        if !agrees {
            let word = |lang| match &expected {
                Some(value) => Self::shown(value, lang),
                None => String::new(),
            };
            return Err(human!(
                |lang| "EOF state differs from independent twin at state: expected {}, virtual target {}",
                "state에서 EOF 뒤 상태가 독립 쌍둥이와 다르다: 기대 {}, 가상 타깃 {}",
                word(lang),
                run.as_str()
            ));
        }
        if self.eof {
            self.note(human!(
                "EOF {}: the independent twin value agrees with the run state of the virtual target; no device reply after EOF is claimed",
                "EOF {}: 독립 쌍둥이 값이 가상 타깃의 실행 상태와 같다. EOF 뒤의 장비 답은 주장하지 않는다",
                STATE
            ));
        }
        Ok(())
    }

    /// A subscription to the event reading `member` of the RSP virtual target: id, barrier
    /// and credit are checked as for every peer; a sample comes only when the target stops, so
    /// the items are form only.
    pub(super) fn subscribe_rsp(
        &mut self,
        member: &Name,
        channel: usize,
        reading: Reading,
    ) -> Result<(), Said> {
        let channel = self
            .channels
            .get(channel)
            .ok_or_else(|| human!("stream channel absent", "스트림의 채널이 없다"))?
            .clone();
        let messages = self.driver.notifications.len();
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let reply = self.exchange(
            Method::DeviceSubscribe,
            &device::Subscribe {
                device: channel.device,
                endpoint: channel.endpoint,
                channel: Some(channel.channel),
                stream: member.as_str().into(),
                credit: 1,
            },
        )?;
        let subscribed: device::Subscribed = observe::result(&reply)?;
        self.remember(reply, writes, reads);
        if subscribed.subscription.is_empty() {
            return Err(human!(
                "empty stream subscription id",
                "스트림 구독 id가 비었다"
            ));
        }
        self.subscription = Some(Subscription {
            id: subscribed.subscription,
            declaration: reading.output,
            next_notification: messages,
            messages: 0,
            credit: 1,
            last_seq: 0,
            items: 0,
            sample: Vec::new(),
            stop: Vec::new(),
        });
        self.observe_stream()?;
        self.note(human!(
            "Form only: event {} has a sample only when the virtual target stops; subscription, barrier and credit checked",
            "형식만 본다: 사건 {}의 표본은 가상 타깃이 멈출 때만 온다. 구독, 장벽, credit은 확인했다",
            member.as_str()
        ));
        Ok(())
    }

    /// The error case `no_stop_reply` (`conformance.md`): the first safe position with a verb
    /// is left by its prime, its verb is called while the target withholds the stop reply, and
    /// neither the call nor the next confirming reading may confirm the stop. The twin, given
    /// the same verb, says what the confirmation would read.
    pub(super) fn no_stop_reply(&mut self) -> Result<(), Said> {
        let Some((index, verb)) = self
            .kind
            .safe
            .iter()
            .enumerate()
            .find_map(|(index, safe)| safe.verb.clone().map(|verb| (index, verb)))
        else {
            return Err(human!(
                "no safe position with a verb for no_stop_reply",
                "no_stop_reply에 쓸 동작 있는 안전 위치가 없다"
            ));
        };
        for name in self.prime_verbs(index)?.unwrap_or_default() {
            self.invoke(CallKind::Verb, &name, &[], 0)?;
        }
        let declaration = self
            .kind
            .verbs
            .iter()
            .find(|candidate| candidate.name == verb)
            .cloned()
            .ok_or_else(|| human!("safe verb declaration absent", "안전 동작의 선언이 없다"))?;
        let confirm = declaration
            .confirmed_by
            .clone()
            .and_then(|name| {
                self.kind
                    .readings
                    .iter()
                    .find(|reading| reading.name == name && !reading.event)
                    .cloned()
            })
            .ok_or_else(|| {
                human!(
                    "the safe verb has no confirming level reading",
                    "안전 동작에 확인하는 level 읽기가 없다"
                )
            })?;
        self.driver.rsp()?.withhold_stops();
        let args = self.parameters(&verb, &declaration.params, &[])?;
        let mut pending = self.begin_invoke(&verb, &args, 0)?;
        let called = self.driver.wait(&mut pending, true)?;
        let done = observe::result::<device::Invoked>(&called)
            .is_ok_and(|answer| answer.outcome == Known::Known(device::Outcome::Done));
        let reading_args = self.parameters(&confirm.name, &confirm.params, &[])?;
        let mut pending = self.begin_invoke(&confirm.name, &reading_args, 0)?;
        let read = self.driver.wait(&mut pending, true)?;
        let request = self.request;
        let units = &request.declarations.units;
        self.twin_invoke(&verb, &args, 0)?;
        let twin = self.twin_invoke(&confirm.name, &reading_args, 0)?;
        let stopped = observe::values(&twin, &confirm.output, ClockName::Virtual, units)?;
        let confirmed = observe::values(&read, &confirm.output, ClockName::Adapter, units)
            .is_ok_and(|values| observe::equal(&values, &stopped));
        if done || confirmed {
            return Err(human!(
                "a stop was confirmed without a stop reply (an acknowledgment is transport evidence): {}; {}",
                "정지 답 없이 정지를 확인했다(확인 응답은 전달의 증거일 뿐이다): {}. {}",
                called.raw(),
                read.raw()
            ));
        }
        self.note(human!(
            "RSP halt without a stop reply: not confirmed",
            "정지 답 없는 RSP 정지: 확인하지 않았다",
        ));
        Ok(())
    }

    /// The bytes written from `start` and the length of the first packet among them (the
    /// blocked exchange's request: `$`, its body, `#` and two checksum digits).
    fn written_since(&self, start: usize) -> (Vec<u8>, usize) {
        let written = self.driver.writes[start..]
            .iter()
            .flat_map(|frame| frame.bytes.clone())
            .collect::<Vec<_>>();
        let request = match (
            written.first(),
            written.iter().position(|byte| *byte == b'#'),
        ) {
            (Some(b'$'), Some(end)) => (end + 3).min(written.len()),
            _ => written.len(),
        };
        (written, request)
    }

    /// The answer of the outstanding call of a wrong case, failing at once on a write the case
    /// does not allow: the request written again, or an acknowledgment of a reply with a wrong
    /// checksum. A `-` after a wrong checksum is allowed and waited past.
    pub(super) fn rsp_fault_wait(
        &mut self,
        fault: &str,
        start: usize,
        pending: &mut super::super::connection::Pending,
    ) -> Result<hbs_rpc::Message, Said> {
        loop {
            let seen = self.driver.writes.len();
            if let Some(reply) = self.driver.until_answer_or_write(pending, seen)? {
                return Ok(reply);
            }
            let (written, request) = self.written_since(start);
            let after = &written[request..];
            if fault == "bad_checksum" && after == b"-" {
                continue;
            }
            if fault == "bad_checksum" && after.contains(&b'+') {
                return Err(human!(
                    "an RSP reply with a wrong checksum was acknowledged or its value taken: {}",
                    "합계가 틀린 RSP 답을 확인 응답했거나 그 값을 받아들였다: {}",
                    super::super::peer_frame::hex(after)
                ));
            }
            return Err(human!(
                "{fault} resent the byte request",
                "{fault}에서 바이트 요청을 다시 보냈다"
            ));
        }
    }

    /// The driver's answer to a wrong case of a blocked exchange with the RSP virtual target:
    /// `outcome_unknown` with the raw reply packet, the request written once, no
    /// acknowledgment of a reply with a wrong checksum (a `-` after it is allowed).
    pub(super) fn rsp_fault_answer(
        &mut self,
        fault: &str,
        start: usize,
        reply: &hbs_rpc::Message,
        wrong: Option<&[u8]>,
    ) -> Result<(), Said> {
        let (written, request) = self.written_since(start);
        let after = &written[request..];
        let unknown = observe::error(reply) == Ok(device::ErrorKind::OutcomeUnknown);
        if fault == "bad_checksum" && (!unknown || after.contains(&b'+')) {
            return Err(human!(
                "an RSP reply with a wrong checksum was acknowledged or its value taken: {}",
                "합계가 틀린 RSP 답을 확인 응답했거나 그 값을 받아들였다: {}",
                reply.raw()
            ));
        }
        if !(after.is_empty() || (fault == "bad_checksum" && after == b"-")) {
            return Err(human!(
                "{fault} resent the byte request",
                "{fault}에서 바이트 요청을 다시 보냈다"
            ));
        }
        if !unknown {
            return Err(human!(
                "{fault} did not preserve unknown outcome: {}",
                "{fault}에서 outcome_unknown을 지키지 않았다: {}",
                reply.raw()
            ));
        }
        if let Some(bytes) = wrong
            && !reply
                .raw()
                .contains(&super::super::peer_frame::hex(reply_packet(bytes)))
        {
            return Err(human!(
                "{fault} response lost its raw bytes: {}",
                "{fault}의 응답이 원문 바이트를 잃었다: {}",
                reply.raw()
            ));
        }
        if fault == "malformed" {
            self.note(human!(
                "Truncated RSP reply: outcome_unknown with its raw bytes; the request was not written again",
                "잘린 RSP 답: 원문과 함께 outcome_unknown이고 요청을 다시 쓰지 않았다",
            ));
        }
        if fault == "bad_checksum" {
            self.note(human!(
                "RSP reply with a wrong checksum: outcome_unknown with its raw bytes, no acknowledgment",
                "합계가 틀린 RSP 답: 원문과 함께 outcome_unknown이고 확인 응답이 없다",
            ));
        }
        Ok(())
    }

    /// The blocked call of the safety vectors for an RSP virtual target: the first provided
    /// verb the type declares `timing = "blocks"`. On a halted target its request is written
    /// and its answer held. On a running one the call writes nothing, and a request only
    /// before EOF on the same stdin is no proof that the adapter started it (it ends serving
    /// at EOF before a request still queued): the target sends one console output packet and
    /// the driver's acknowledgment of it, its only write, shows the call reading the tunnel.
    pub(super) fn rsp_blocked_call(&mut self) -> Result<super::super::connection::Pending, Said> {
        let verb = self
            .rsp()
            .and_then(|rsp| rsp.blocking.clone())
            .ok_or_else(|| {
                human!(
                    "the type declares no provided verb with timing blocks",
                    "타입에 timing blocks인 제공 동작이 없다"
                )
            })?;
        let declaration = self
            .kind
            .verbs
            .iter()
            .find(|candidate| candidate.name == verb)
            .cloned()
            .ok_or_else(|| {
                human!(
                    "the blocking verb is not declared",
                    "막는 동작이 선언되지 않았다"
                )
            })?;
        let args = self.parameters(&verb, &declaration.params, &[])?;
        let halted = self.driver.rsp()?.run_state() == peer_rsp::RunState::Halted;
        let start = self.driver.writes.len();
        let mut pending = self.begin_invoke(&verb, &args, 0)?;
        if !halted {
            let console = self.driver.rsp()?.console().ok_or_else(|| {
                human!(
                    "the virtual target neither halts nor runs before the blocked call",
                    "막힌 호출 전에 가상 타깃이 멈춰 있지도 돌고 있지도 않다"
                )
            })?;
            self.driver.input(console)?;
        }
        self.driver.until_write(&mut pending, start)?;
        if !halted {
            let (written, _) = self.written_since(start);
            if written != b"+" {
                return Err(human!(
                    "the blocked call on a running target wrote {} for the target's console output, not its acknowledgment",
                    "도는 타깃의 막힌 호출이 타깃의 콘솔 출력에 확인 응답이 아닌 {}를 썼다",
                    super::super::peer_frame::hex(&written)
                ));
            }
        }
        Ok(pending)
    }
}

/// A wrong answer made from the held answer of a blocked exchange alone, never from the
/// driver's bytes: one byte short (`malformed`), or the last checksum digit changed
/// (`bad_checksum`).
pub(super) fn wrong_answer(fault: &str, mut bytes: Vec<u8>) -> Result<Vec<u8>, Said> {
    match fault {
        "malformed" => {
            bytes.pop();
        }
        "bad_checksum" => {
            let last = bytes.last_mut().ok_or_else(|| {
                human!(
                    "a wrong checksum needs a held reply",
                    "틀린 합계에는 붙잡은 답이 필요하다"
                )
            })?;
            *last = match *last {
                b'0'..=b'8' | b'a'..=b'e' => *last + 1,
                b'9' => b'a',
                b'f' => b'0',
                _ => {
                    return Err(human!(
                        "the held reply does not end in a checksum digit",
                        "붙잡은 답이 합계 숫자로 끝나지 않는다"
                    ));
                }
            };
        }
        _ => {
            return Err(human!(
                "unknown conformance fault {fault}",
                "모르는 적합성 고장 {fault}"
            ));
        }
    }
    Ok(bytes)
}

/// The reply packet of an answer: the answer without the acknowledgments before its `$`.
pub(super) fn reply_packet(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|byte| *byte != b'+')
        .unwrap_or(bytes.len());
    &bytes[start..]
}
