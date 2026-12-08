use super::super::{
    Capability, Parameter, TunnelCall, VectorStep, connection::Pending, peer_frame as frame,
    select_parameters,
};
use super::{Channel, Run, observe};
use crate::conformance::Said;
use hbs_bench::descriptor::{Framing, FramingKind};
use hbs_engine::CallKind;
use hbs_schema::{ClockName, Name, Value};
use hbs_wire::{
    Known,
    device::{self, Method},
};

fn vector_argument(error: hbs_wire::WireError) -> Said {
    human!(
        |lang| "vector argument: {}",
        "벡터 인자: {}",
        error.message_in(lang)
    )
}

impl Run<'_> {
    /// The arguments of `member`: the vector's own first, then the RSP virtual target's given
    /// inputs, then the selection rule (`conformance.md` 7).
    pub(super) fn parameters(
        &mut self,
        member: &Name,
        params: &[Parameter],
        explicit: &[(Name, Value)],
    ) -> Result<Vec<(Name, Value)>, Said> {
        for (index, (name, _)) in explicit.iter().enumerate() {
            if explicit[..index].iter().any(|(prior, _)| prior == name)
                || !params.iter().any(|param| &param.name == name)
            {
                return Err(human!(
                    "duplicate or undeclared vector argument",
                    "벡터 인자가 겹쳤거나 선언되지 않았다"
                ));
            }
        }
        let mut selected = Vec::new();
        for param in params {
            let (value, source) =
                if let Some((_, value)) = explicit.iter().find(|(name, _)| name == &param.name) {
                    (value.clone(), super::super::declarations::LITERAL.english)
                } else if let Some(value) = self.given_input(member, &param.name) {
                    (value, super::super::declarations::GIVEN.english)
                } else {
                    let choices = select_parameters(
                        std::slice::from_ref(param),
                        &self.request.declarations.units,
                    )?;
                    let Some(choice) = choices.into_iter().next() else {
                        continue;
                    };
                    (choice.value, choice.source)
                };
            let raw = device::value_to_wire(&value).map_err(vector_argument)?;
            device::arg_from_wire(&raw, &param.value_type, &self.request.declarations.units)
                .map_err(|error| {
                    human!(
                        |lang| "vector argument type: {}",
                        "벡터 인자의 타입: {}",
                        crate::words::value_fault_in(&error, lang)
                    )
                })?;
            self.note(human!(
                |lang| "argument {}: {} ({})",
                "인자 {}: {} ({})",
                param.name.as_str(),
                super::super::declarations::source_words(source, lang),
                Self::shown(&value, lang)
            ));
            selected.push((param.name.clone(), value));
        }
        Ok(selected)
    }

    fn authority(
        &mut self,
        channel: &Channel,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<TunnelCall, Said> {
        self.serial = self.serial.checked_add(1).ok_or_else(|| {
            human!(
                "conformance call serial exhausted",
                "적합성 호출의 일련번호가 다 떨어졌다"
            )
        })?;
        let call = format!("c{}", self.serial);
        self.last_call = Some(call.clone());
        Ok(TunnelCall {
            invoke: device::Invoke {
                device: channel.device.clone(),
                endpoint: channel.endpoint.clone(),
                channel: Some(channel.channel.clone()),
                call,
                verb: member.as_str().into(),
                args: args
                    .iter()
                    .map(|(name, value)| {
                        device::value_to_wire(value)
                            .map(|value| (name.as_str().into(), value.into()))
                            .map_err(vector_argument)
                    })
                    .collect::<Result<_, _>>()?,
                // Leave one second for the adapter's typed deadline answer within the host cap.
                deadline_ms: 4000,
                artifact_dir: None,
            },
        })
    }

    pub(super) fn begin_invoke(
        &mut self,
        member: &Name,
        args: &[(Name, Value)],
        channel: usize,
    ) -> Result<Pending, Said> {
        let channel = self
            .channels
            .get(channel)
            .ok_or_else(|| human!("driver channel absent", "드라이버 채널이 없다"))?
            .clone();
        let call = self.authority(&channel, member, args)?;
        self.driver.invoke(call)
    }

    pub(super) fn twin_invoke(
        &mut self,
        member: &Name,
        args: &[(Name, Value)],
        channel: usize,
    ) -> Result<hbs_rpc::Message, Said> {
        let channel = self
            .twins
            .get(channel)
            .ok_or_else(|| {
                human!(
                    "independent twin channel absent",
                    "독립 쌍둥이의 채널이 없다"
                )
            })?
            .clone();
        let driver_call = self.last_call.clone();
        let call = self.authority(&channel, member, args)?;
        self.last_call = driver_call;
        let twin = self
            .twin
            .as_mut()
            .ok_or_else(|| human!("independent twin absent", "독립 쌍둥이가 없다"))?;
        let mut pending = twin.invoke(call)?;
        twin.wait(&mut pending, true)
    }

    pub(super) fn invoke(
        &mut self,
        kind: CallKind,
        member: &Name,
        explicit: &[(Name, Value)],
        channel: usize,
    ) -> Result<(), Said> {
        let (group, params, output) = match kind {
            CallKind::Verb => {
                let declaration = self
                    .kind
                    .verbs
                    .iter()
                    .find(|verb| &verb.name == member)
                    .ok_or_else(|| {
                        human!(
                            "vector verb is not declared",
                            "벡터의 동작이 선언되지 않았다"
                        )
                    })?;
                (
                    declaration.group.clone(),
                    declaration.params.clone(),
                    declaration.output.clone(),
                )
            }
            CallKind::Reading => {
                let declaration = self
                    .kind
                    .readings
                    .iter()
                    .find(|reading| &reading.name == member && !reading.event)
                    .ok_or_else(|| {
                        human!(
                            "vector reading is not a declared level",
                            "벡터의 읽기가 선언한 level 읽기가 아니다"
                        )
                    })?;
                (
                    declaration.group.clone(),
                    declaration.params.clone(),
                    declaration.output.clone(),
                )
            }
            // The vectors call verbs and readings only.
            _ => {
                return Err(human!(
                    "a vector calls no session",
                    "벡터는 세션을 부르지 않는다"
                ));
            }
        };
        if group
            .as_ref()
            .is_some_and(|group| !self.kind.groups.contains(group))
        {
            return Err(human!(
                "vector member is not in a provided group",
                "벡터의 멤버가 제공하는 그룹에 없다"
            ));
        }
        let args = self.parameters(member, &params, explicit)?;
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let mut pending = self.begin_invoke(member, &args, channel)?;
        let reply = self.driver.wait(&mut pending, true)?;
        self.remember(reply.clone(), writes, reads);
        self.safety_checked = false;
        if matches!(
            self.vector.steps.get(self.step + 1),
            Some(VectorStep::ExpectError(_))
        ) {
            return Ok(());
        }
        let actual = observe::values(
            &reply,
            &output,
            ClockName::Adapter,
            &self.request.declarations.units,
        )?;
        let twin_reply = self.twin_invoke(member, &args, channel)?;
        let twin = if kind == CallKind::Verb
            && self.rsp().is_some()
            && observe::error(&twin_reply) == Ok(device::ErrorKind::Unsupported)
        {
            // The twin of debugger@1 has no entry for the writes, the breakpoints, step and
            // wait_halt: the virtual target's answer and the hand bytes judge them, not the twin
            // (`conformance.md`, "independent twin").
            self.note(human!(
                "Form only: {} has no independent twin entry; {}",
                "형식만 본다: {}에는 독립 쌍둥이 항목이 없다. {}",
                member.as_str(),
                twin_reply.raw()
            ));
            None
        } else if kind == CallKind::Reading
            && observe::error(&twin_reply) == Ok(device::ErrorKind::Unsupported)
        {
            self.note(human!(
                "Form only: {} has no independent twin value; {}",
                "형식만 본다: {}에는 독립 쌍둥이 값이 없다. {}",
                member.as_str(),
                twin_reply.raw()
            ));
            None
        } else {
            Some(observe::values(
                &twin_reply,
                &output,
                ClockName::Virtual,
                &self.request.declarations.units,
            )?)
        };
        let last = self
            .last
            .as_mut()
            .ok_or_else(|| human!("call observation absent", "호출의 관찰이 없다"))?;
        last.kind = Some(kind);
        last.actual = Some(actual);
        last.twin = twin;
        Ok(())
    }

    pub(super) fn compare_twin(&mut self) -> Result<(), Said> {
        if self.safety_checked {
            return Ok(());
        }
        let last = self.last.as_ref().ok_or_else(|| {
            human!(
                "no reading before twin comparison",
                "쌍둥이와 견주기 전에 읽기가 없다"
            )
        })?;
        if last.kind != Some(CallKind::Reading) {
            return Err(human!(
                "twin comparison must follow a level reading or safety check",
                "쌍둥이와 견주기는 level 읽기나 안전 확인 뒤에 와야 한다"
            ));
        }
        let actual = last
            .actual
            .as_ref()
            .ok_or_else(|| human!("no typed driver reading", "타입 있는 드라이버 읽기가 없다"))?;
        if let Some(expected) = &last.twin {
            if !observe::equal(actual, expected) {
                // Each value as the wire spells it (`Run::shown`), not its `Debug` form (E4).
                let values = |values: &[(Name, Value)], lang| {
                    values
                        .iter()
                        .map(|(name, value)| {
                            format!("{}={}", name.as_str(), Self::shown(value, lang))
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                return Err(human!(
                    |lang| "independent twin differs: expected {}, actual {}; received {}",
                    "독립 쌍둥이와 다르다: 기대 {}, 실제 {}. 받은 바이트 {}",
                    values(expected, lang),
                    values(actual, lang),
                    frame::hex(&last.received)
                ));
            }
        } else {
            self.note(human!(
                "Form only: the twin reports the reading unsupported on its own; no claim that the values are equal",
                "형식만 본다: 쌍둥이가 그 읽기를 지원하지 않는다고 따로 답했다. 값이 같다고 주장하지 않는다",
            ));
        }
        Ok(())
    }

    fn selected(&self, group: Option<&Name>) -> bool {
        match &self.vector.capability {
            Capability::Base => group.is_none(),
            Capability::Group(expected) => group == Some(expected),
            Capability::SafetyEof => false,
        }
    }

    pub(super) fn declarations(&mut self) -> Result<(), Said> {
        // An RSP virtual target is stateful: its verbs run in the order the pack declares
        // (`[order].declarations`), never the type's declaration order (ADR 0068, decision 4).
        let verbs = self
            .ordered_verbs()?
            .unwrap_or_else(|| self.kind.verbs.clone())
            .into_iter()
            .filter(|member| self.selected(member.group.as_ref()))
            .collect::<Vec<_>>();
        let readings = self
            .kind
            .readings
            .iter()
            .filter(|member| !member.event && self.selected(member.group.as_ref()))
            .cloned()
            .collect::<Vec<_>>();
        let mut streams = self
            .kind
            .streams
            .iter()
            .filter(|member| self.selected(member.group.as_ref()))
            .map(|member| member.name.clone())
            .collect::<Vec<_>>();
        streams.extend(
            self.kind
                .readings
                .iter()
                .filter(|member| member.event && self.selected(member.group.as_ref()))
                .map(|member| member.name.clone()),
        );
        for channel in 0..self.channels.len() {
            for verb in &verbs {
                self.invoke(CallKind::Verb, &verb.name, &[], channel)?;
                if let Some(confirm) = &verb.confirmed_by {
                    if self.kind.readings.iter().any(|reading| {
                        &reading.name == confirm
                            && reading
                                .group
                                .as_ref()
                                .is_none_or(|group| self.kind.groups.contains(group))
                    }) {
                        self.invoke(CallKind::Reading, confirm, &[], channel)?;
                        self.compare_twin()?;
                    } else {
                        self.note(human!(
                            "confirmation {} is not in the provided groups",
                            "확인 읽기 {}는 제공하는 그룹에 없다",
                            confirm.as_str()
                        ));
                    }
                }
            }
            for reading in &readings {
                self.invoke(CallKind::Reading, &reading.name, &[], channel)?;
                self.compare_twin()?;
            }
            for stream in &streams {
                self.subscribe(stream, channel)?;
                self.mark()?;
                self.credit()?;
                self.mark()?;
                self.close_driver()?;
                self.open()?;
            }
        }
        self.kick()?;
        self.health()?;
        self.failure_cases()?;
        Ok(())
    }

    pub(super) fn kick(&mut self) -> Result<(), Said> {
        let reads = self.driver.reads.len();
        let before = self.driver.writes.len();
        let Ok(descriptor) = self.descriptor() else {
            self.remember(None, before, reads);
            self.note(human!(
                "Not provided: the RSP virtual target declares no kick",
                "제공 안 됨: RSP 가상 타깃에 kick 선언 없음",
            ));
            return Ok(());
        };
        let Some(template) = descriptor.kick.as_ref() else {
            self.remember(None, before, reads);
            self.note(human!(
                "Not provided: the descriptor declares no kick",
                "제공 안 됨: 기술 파일에 kick 선언 없음",
            ));
            return Ok(());
        };
        let target = select_parameters(
            &self.request.declarations.target,
            &self.request.declarations.units,
        )?
        .into_iter()
        .map(|selection| (selection.name, selection.value))
        .collect::<Vec<_>>();
        let framing = &descriptor.framing;
        let expected = frame::pack(
            &observe::template(template, &target, frame::binary(framing))?,
            framing,
            frame::numbered(framing, self.driver.peer_transaction()?.wrapping_add(1)),
        )?;
        let device = self
            .opened
            .as_ref()
            .ok_or_else(|| human!("kick before open", "열기 전에 kick을 보낸다"))?
            .device
            .clone();
        self.driver
            .notify(Method::DeviceKick, &device::Kick { device })?;
        self.driver.until_activity(before, None)?;
        let actual = self.driver.writes[before..]
            .iter()
            .flat_map(|frame| frame.bytes.clone())
            .collect::<Vec<_>>();
        let expected = super::super::reports::envelope(self.reports.output, expected)?;
        if actual != expected {
            return Err(human!(
                "declared kick bytes differ",
                "선언한 kick의 바이트가 다르다"
            ));
        }
        self.remember(None, before, reads);
        Ok(())
    }

    pub(super) fn health(&mut self) -> Result<(), Said> {
        let device = self
            .opened
            .as_ref()
            .ok_or_else(|| human!("health before open", "열기 전에 health를 묻는다"))?
            .device
            .clone();
        let reads = self.driver.reads.len();
        let writes = self.driver.writes.len();
        let reply = self.exchange(Method::DeviceHealth, &device::Health { device })?;
        self.remember(reply.clone(), writes, reads);
        let descriptor = self.descriptor().ok();
        let Some(health) = descriptor.and_then(|descriptor| descriptor.health.as_ref()) else {
            let body: device::HealthDone = observe::result(&reply)?;
            if body.status != Known::Known(device::HealthStatus::Unknown)
                || body.detail.as_ref().is_none_or(|detail| detail.is_empty())
                || self.driver.writes.len() != writes
                || self.driver.reads.len() != reads
            {
                return Err(human!(
                    "absent health must report unknown with a reason and no device IO",
                    "선언 없는 health는 장비 IO 없이 이유와 함께 unknown이어야 한다"
                ));
            }
            self.note(if descriptor.is_some() {
                human!(
                    "Not provided: the descriptor declares no health",
                    "제공 안 됨: 기술 파일에 health 선언 없음",
                )
            } else {
                human!(
                    "Not provided: the RSP virtual target declares no health",
                    "제공 안 됨: RSP 가상 타깃에 health 선언 없음",
                )
            });
            return Ok(());
        };
        let descriptor = self.descriptor()?;
        let body: device::HealthDone = observe::result(&reply)?;
        let bytes = self.driver.reads[reads..].concat();
        let raw = frame::unpack(
            super::super::reports::payload(self.reports.input, &bytes)?,
            &descriptor.framing,
        )?;
        let captures = super::super::peer_text::capture(
            &health.exchange.reply,
            &raw,
            frame::binary(&descriptor.framing),
        )?
        .ok_or_else(|| {
            human!(
                "health reply does not match its template",
                "health 답이 그 템플릿에 맞지 않는다"
            )
        })?;
        let [(_, status)] = captures.as_slice() else {
            return Err(human!(
                "health does not have one status capture",
                "health의 상태 캡처가 하나가 아니다"
            ));
        };
        let expected = match health
            .exchange
            .map
            .iter()
            .find(|entry| &entry.written.value == status)
        {
            None => device::HealthStatus::Unknown,
            Some(entry) => match entry.value.value.as_str() {
                "healthy" => device::HealthStatus::Healthy,
                "unhealthy" => device::HealthStatus::Unhealthy,
                _ => {
                    return Err(human!(
                        "health map destination is not declared healthy/unhealthy",
                        "health map의 값이 선언한 healthy·unhealthy가 아니다"
                    ));
                }
            },
        };
        if body.status != Known::Known(expected)
            || !body
                .detail
                .as_ref()
                .is_some_and(|detail| detail.contains(&frame::hex(&bytes)))
        {
            return Err(human!(
                "health differs from its declared map or loses raw bytes",
                "health가 선언한 map과 다르거나 원문 바이트를 잃었다"
            ));
        }
        Ok(())
    }

    pub(super) fn blocking_read(&self) -> Result<super::super::Reading, Said> {
        self.kind
            .readings
            .iter()
            .find(|reading| {
                !reading.event
                    && reading
                        .group
                        .as_ref()
                        .is_none_or(|group| self.kind.groups.contains(group))
            })
            .cloned()
            .ok_or_else(|| {
                human!(
                    "no declared provided reading can establish a blocked byte exchange",
                    "막힌 바이트 교환을 세울 선언된 제공 읽기가 없다"
                )
            })
    }

    fn failure_cases(&mut self) -> Result<(), Said> {
        let reading = self.blocking_read()?;
        let mut faults = vec!["malformed", "cancel", "no_reply"];
        if self
            .descriptor()
            .is_ok_and(|descriptor| descriptor.framing.kind == FramingKind::ModbusTcp)
        {
            // Contract 35, 32.5.1: the answer to another transaction loses the response
            // association; an exception reply is the device's refusal and keeps it.
            faults.extend(["another_transaction", "exception"]);
        }
        if self.rsp().is_some() {
            // `conformance.md`, "RSP virtual target": a reply with a wrong checksum.
            faults.push("bad_checksum");
        }
        for fault in faults {
            self.fault(&reading, fault)?;
            self.close_driver()?;
            self.open()?;
        }
        if self.rsp().is_some() {
            self.no_stop_reply()?;
            self.close_driver()?;
            self.open()?;
        }
        Ok(())
    }

    /// One wrong case of a blocked byte exchange of `reading` on an opened device: the request
    /// is written once, its held answer is corrupted, cancelled or withheld, and the driver's
    /// answer is judged. The caller closes and reopens the device after it.
    pub(super) fn fault(
        &mut self,
        reading: &super::super::Reading,
        fault: &str,
    ) -> Result<(), Said> {
        let args = self.parameters(&reading.name, &reading.params, &[])?;
        let start = self.driver.writes.len();
        let mut pending = self.begin_invoke(&reading.name, &args, 0)?;
        self.driver.until_write(&mut pending, start)?;
        let wrong = if matches!(fault, "cancel" | "no_reply") {
            None
        } else {
            let held = self.driver.held.pop().ok_or_else(|| {
                human!(
                    "byte peer has no reading reply to corrupt",
                    "바이트 상대에 망가뜨릴 읽기 답이 없다"
                )
            })?;
            let bytes = match self.descriptor() {
                Ok(descriptor) => wrong_answer(fault, held, &descriptor.framing)?,
                Err(_) => super::rsp::wrong_answer(fault, held)?,
            };
            self.driver.input(bytes.clone())?;
            Some(bytes)
        };
        if fault == "cancel" {
            let call = self.last_call.clone().ok_or_else(|| {
                human!(
                    "pending call serial absent",
                    "기다리는 호출의 일련번호가 없다"
                )
            })?;
            self.driver
                .notify(Method::DeviceCancel, &device::Cancel { call })?;
        }
        if self.rsp().is_some() {
            let reply = self.rsp_fault_wait(fault, start, &mut pending)?;
            return self.rsp_fault_answer(fault, start, &reply, wrong.as_deref());
        }
        let reply = self.driver.wait(&mut pending, false)?;
        if self.driver.writes.len() != start + 1 {
            return Err(human!(
                "{fault} resent the byte request",
                "{fault}에서 바이트 요청을 다시 보냈다"
            ));
        }
        if fault == "exception" {
            let refused = observe::invoked(&reply)
                .is_ok_and(|answer| answer.outcome == Known::Known(device::Outcome::Rejected));
            if !refused {
                return Err(human!(
                    "a Modbus TCP exception reply is not the device's refusal (outcome \
                     rejected): {}",
                    "Modbus TCP 예외 답이 장비의 거부(outcome rejected)가 아니다: {}",
                    reply.raw()
                ));
            }
            // The refusal keeps the association: the next exchange reads its own answer.
            self.invoke(CallKind::Reading, &reading.name, &[], 0)
                .and_then(|()| self.compare_twin())
                .map_err(|error| {
                    human!(
                        |lang| "the exchange after a Modbus TCP exception reply did not read its own \
                         answer: {}",
                        "Modbus TCP 예외 답 뒤의 교환이 자기 답을 읽지 못했다: {}",
                        error.text(lang)
                    )
                })?;
            self.note(human!(
                "Modbus TCP exception reply: the device's refusal (outcome rejected); the next exchange read its own answer",
                "Modbus TCP 예외 답: 장비의 거부(outcome rejected)이고 다음 교환은 자기 답을 읽었다",
            ));
            return Ok(());
        }
        if observe::error(&reply)? != device::ErrorKind::OutcomeUnknown {
            return Err(human!(
                "{fault} did not preserve unknown outcome: {}",
                "{fault}에서 outcome_unknown을 지키지 않았다: {}",
                reply.raw()
            ));
        }
        if let Some(bytes) = wrong
            && !reply.raw().contains(&frame::hex(&bytes))
        {
            return Err(human!(
                "{fault} response lost its raw bytes",
                "{fault}의 응답이 원문 바이트를 잃었다"
            ));
        }
        if fault == "another_transaction" {
            // The lost association refuses the next normal exchange without a write.
            let writes = self.driver.writes.len();
            let mut next = self.begin_invoke(&reading.name, &args, 0)?;
            let refused = self.driver.wait(&mut next, true)?;
            if observe::error(&refused).is_err() || self.driver.writes.len() != writes {
                return Err(human!(
                    "an exchange after the answer to another transaction was not refused \
                     before its write: {}",
                    "다른 트랜잭션의 답 뒤의 교환이 쓰기 전에 거부되지 않았다: {}",
                    refused.raw()
                ));
            }
            self.note(human!(
                "Modbus TCP answer to another transaction: outcome_unknown with its raw bytes; the next exchange was refused before its write",
                "Modbus TCP 다른 트랜잭션의 답: 원문과 함께 outcome_unknown이고 다음 교환은 쓰기 전에 거부됐다",
            ));
        }
        Ok(())
    }
}

/// A wrong answer made from the held reply of a blocked reading alone, never from the
/// driver's bytes: one byte short (binary) or a changed first byte (line); for Modbus TCP
/// also the same reply numbered as the next transaction, and the exception reply (code 4,
/// MODBUS Application Protocol V1.1b3 7) of the request's function code.
pub(super) fn wrong_answer(
    fault: &str,
    mut bytes: Vec<u8>,
    framing: &Framing,
) -> Result<Vec<u8>, Said> {
    match fault {
        "malformed" if frame::binary(framing) => {
            bytes.pop();
        }
        "malformed" => {
            if let Some(first) = bytes.first_mut() {
                *first = 0xff;
            }
        }
        "another_transaction" => {
            let other = frame::transaction(&bytes, framing)?
                .ok_or_else(|| {
                    human!(
                        "another transaction needs a Modbus TCP reply",
                        "다른 트랜잭션의 답에는 Modbus TCP 답이 필요하다"
                    )
                })?
                .wrapping_add(1);
            bytes[..2].copy_from_slice(&other.to_be_bytes());
        }
        "exception" => {
            let function = *bytes.get(frame::MBAP_BYTES).ok_or_else(|| {
                human!(
                    "an exception needs the reply's function code",
                    "예외 답에는 답의 기능 코드가 필요하다"
                )
            })?;
            bytes.truncate(frame::MBAP_BYTES);
            bytes[4..6].copy_from_slice(&3_u16.to_be_bytes());
            bytes.extend([function | 0x80, 4]);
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
