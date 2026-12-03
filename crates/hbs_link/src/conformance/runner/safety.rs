use super::super::{connection::LIMIT, peer_frame as frame, select_parameters};
use super::{Run, observe};
use hbs_engine::CallKind;
use hbs_schema::{ClockName, Name, Value};
use hbs_wire::device::{self, Method};
use std::time::Duration;

/// Contract 34r reports one EOF line for each stored item, in plan order, and an end
/// line. Commanded-with-reason is still only a command report; the tunnel bytes and the
/// independent twin's readback are checked elsewhere.
fn eof_trace(raw: &[u8], device: &str, plan: &[device::SafePlanEntry]) -> Result<(), String> {
    const PREFIX: &str = "hbs-adapter: eof-safe ";
    let device = device.replace('\r', "␍").replace('\n', "␊");
    let mut lines = raw
        .split_inclusive(|&b| b == b'\n')
        .filter(|line| line.starts_with(PREFIX.as_bytes()));
    let mut next = || {
        lines
            .next()
            .and_then(|line| line.strip_suffix(b"\n"))
            .and_then(|line| std::str::from_utf8(line).ok())
            .and_then(|line| line.strip_prefix(PREFIX))
    };
    let invalid = || {
        human!(
            "incomplete or unexpected EOF safety trace: {}",
            "EOF 안전화의 진단이 모자라거나 예상과 다르다: {}",
            String::from_utf8_lossy(raw)
        )
    };
    if plan.is_empty() && next() != Some(format!("{device} empty plan").as_str()) {
        return Err(invalid());
    }
    for (index, item) in plan.iter().enumerate() {
        let expected = format!("{device} {} {} commanded", index + 1, item.target);
        let line = next().ok_or_else(invalid)?;
        if line != expected
            && !line
                .strip_prefix(&expected)
                .is_some_and(|reason| reason.starts_with(" (") && reason.contains("): "))
        {
            return Err(invalid());
        }
    }
    if next() != Some("end") || lines.next().is_some() {
        return Err(invalid());
    }
    Ok(())
}
impl Run<'_> {
    pub(super) fn store_plan(
        &mut self,
        revision: u64,
        plan: Vec<device::SafePlanEntry>,
    ) -> Result<(), String> {
        let device = self
            .opened
            .as_ref()
            .ok_or_else(|| human!("safe plan before open", "열기 전에 안전 계획을 보낸다"))?
            .device
            .clone();
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let reply = self.exchange(
            Method::DeviceSafePlan,
            &device::SafePlan {
                device,
                revision,
                plan: plan.clone(),
            },
        )?;
        let stored: device::SafePlanStored = observe::result(&reply)?;
        self.remember(reply, writes, reads);
        if stored.stored != revision {
            return Err(human!(
                "stored safety revision differs",
                "저장한 안전 계획의 판이 다르다"
            ));
        }
        self.revision = revision;
        self.plan = plan;
        Ok(())
    }

    pub(super) fn declared_plan(&mut self, revision: u64, grace_ms: u64) -> Result<(), String> {
        let opened = self.opened.as_ref().ok_or_else(|| {
            human!(
                "declared safe plan before open",
                "열기 전에 선언한 안전 계획을 보낸다"
            )
        })?;
        let mut plan = Vec::new();
        for endpoint in &opened.endpoints {
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or_else(|| human!("safe plan type absent", "안전 계획의 타입이 없다"))?;
            let position = if kind.id == self.kind.id {
                self.position
            } else {
                0
            };
            if let Some(verb) = kind.safe.get(position).and_then(|safe| safe.verb.as_ref()) {
                for channel in &endpoint.channels {
                    plan.push(device::SafePlanEntry {
                        endpoint: endpoint.id.clone(),
                        channel: channel.clone(),
                        target: verb.as_str().into(),
                        delay_ms: (plan.len() * 2) as u64,
                        grace_ms,
                    });
                }
            }
        }
        if self.kind.safe.is_empty() {
            self.note(crate::text::language().label(
                "the type declares no safe action; an explicit empty part of the device plan",
                "타입이 안전 동작을 선언하지 않는다. 장비 계획에 빈 몫을 명시한다",
            ));
        }
        self.store_plan(revision, plan)
    }

    pub(super) fn prime_safety(&mut self) -> Result<(), String> {
        let target = self
            .kind
            .safe
            .get(self.position)
            .and_then(|safe| safe.verb.clone());
        if target.is_none() {
            return Ok(());
        }
        // An RSP virtual target is primed by the pack's declared order for the position
        // (`[order].prime.<position>`), not by every other verb (ADR 0068, decision 4).
        if let Some(verbs) = self.prime_verbs(self.position)? {
            for channel in 0..self.channels.len() {
                for verb in &verbs {
                    self.invoke(CallKind::Verb, verb, &[], channel)?;
                }
            }
            return Ok(());
        }
        let verbs = self
            .kind
            .verbs
            .iter()
            .filter(|verb| {
                verb.group
                    .as_ref()
                    .is_none_or(|group| self.kind.groups.contains(group))
                    && Some(&verb.name) != target.as_ref()
            })
            .map(|verb| verb.name.clone())
            .collect::<Vec<_>>();
        for channel in 0..self.channels.len() {
            for verb in &verbs {
                self.invoke(CallKind::Verb, verb, &[], channel)?;
            }
        }
        Ok(())
    }

    fn twin_safe(&mut self) -> Result<(), String> {
        let Some(safe_verb) = self
            .kind
            .safe
            .get(self.position)
            .and_then(|safe| safe.verb.clone())
        else {
            return Ok(());
        };
        let verb = self
            .kind
            .verbs
            .iter()
            .find(|verb| verb.name == safe_verb)
            .ok_or_else(|| human!("safe verb declaration absent", "안전 동작의 선언이 없다"))?
            .clone();
        let args = self.parameters(&safe_verb, &verb.params, &[])?;
        for channel in 0..self.twins.len() {
            let reply = self.twin_invoke(&safe_verb, &args, channel)?;
            observe::values(
                &reply,
                &verb.output,
                ClockName::Virtual,
                &self.request.declarations.units,
            )?;
        }
        Ok(())
    }

    pub(super) fn safe(&mut self) -> Result<(), String> {
        let device = self
            .opened
            .as_ref()
            .ok_or_else(|| human!("safe before open", "열기 전에 안전화한다"))?
            .device
            .clone();
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let numbered = self.driver.peer_transaction()?;
        // The RSP bytes are made from the virtual target as it is before the safety.
        let rsp_expected = if self.rsp().is_some() {
            Some(self.rsp_safe_bytes(true)?)
        } else {
            None
        };
        let reply = self.exchange(
            Method::DeviceSafe,
            &device::Safe {
                device,
                deadline_ms: LIMIT.as_millis() as u64,
            },
        )?;
        let done: device::SafeDone = observe::result(&reply)?;
        if done.channels.len() != self.plan.len()
            || done
                .channels
                .iter()
                .zip(&self.plan)
                .any(|(item, expected)| {
                    item.endpoint != expected.endpoint
                        || item.channel != expected.channel
                        || !item.commanded
                        || item.reason.is_some()
                })
        {
            return Err(human!(
                "explicit safety did not command the exact stored plan: {}",
                "명시한 안전화가 저장한 계획을 그대로 지령하지 않았다: {}",
                reply.raw()
            ));
        }
        match &rsp_expected {
            Some(expected) => self.check_rsp_safe_bytes(writes, expected)?,
            None => self.check_safe_bytes(writes, numbered)?,
        }
        self.remember(reply, writes, reads);
        let safety_observation = self.last.take();
        self.twin_safe()?;
        self.confirm_safe(false)?;
        self.last = safety_observation;
        self.safety_checked = true;
        Ok(())
    }

    pub(super) fn inputs(&self, channel: &str) -> Result<Vec<(Name, Value)>, String> {
        let mut values = select_parameters(
            &self.request.declarations.target,
            &self.request.declarations.units,
        )?
        .into_iter()
        .map(|selection| (selection.name, selection.value))
        .collect::<Vec<_>>();
        if self.descriptor()?.channels.is_some() {
            values.push((
                Name::new("channel").ok_or_else(|| {
                    human!(
                        "invalid product channel name",
                        "제품의 채널 이름이 올바르지 않다"
                    )
                })?,
                Value::Int(channel.parse().map_err(|_| {
                    human!(
                        "opened channel is not an integer",
                        "연 채널이 정수가 아니다"
                    )
                })?),
            ));
        }
        Ok(values)
    }

    /// The written frames from `start` are the saved plan's bytes in order. `numbered` is the
    /// last Modbus TCP transaction before them: each safe request takes the next (32.5.1).
    fn check_safe_bytes(&self, start: usize, numbered: u16) -> Result<(), String> {
        let descriptor = self.descriptor()?;
        let framing = &descriptor.framing;
        let frames = &self.driver.writes[start..];
        let mut at = 0;
        let mut number = numbered;
        for item in &self.plan {
            let verb = descriptor
                .verbs
                .iter()
                .find(|verb| verb.name.value.as_str() == item.target)
                .ok_or_else(|| {
                    human!(
                        "safe verb has no byte template",
                        "안전 동작에 바이트 템플릿이 없다"
                    )
                })?;
            let endpoint = self
                .opened
                .as_ref()
                .and_then(|opened| {
                    opened
                        .endpoints
                        .iter()
                        .find(|endpoint| endpoint.id == item.endpoint)
                })
                .ok_or_else(|| human!("safe endpoint absent", "안전화할 끝점이 없다"))?;
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or_else(|| human!("safe type absent", "안전화할 타입이 없다"))?;
            let member = kind
                .verbs
                .iter()
                .find(|verb| verb.name.as_str() == item.target)
                .ok_or_else(|| human!("safe member absent", "안전 동작의 멤버가 없다"))?;
            let mut inputs = self.inputs(&item.channel)?;
            inputs.extend(
                select_parameters(&member.params, &self.request.declarations.units)?
                    .into_iter()
                    .map(|selection| (selection.name, selection.value)),
            );
            if let Some(drain) = &framing.error_drain {
                let expected = frame::pack(
                    &observe::template(&drain.query, &inputs, frame::binary(framing))?,
                    framing,
                    None,
                )?;
                let expected = super::super::reports::envelope(self.reports.output, expected)?;
                if frames.get(at).is_some_and(|frame| frame.bytes == expected) {
                    at += 1;
                }
            }
            number = number.wrapping_add(1);
            let expected = frame::pack(
                &observe::template(&verb.send, &inputs, frame::binary(framing))?,
                framing,
                frame::numbered(framing, number),
            )?;
            let expected = super::super::reports::envelope(self.reports.output, expected)?;
            if frames.get(at).is_none_or(|frame| frame.bytes != expected) {
                return Err(human!(
                    "saved safe bytes/order differ at {}/{}: expected {}",
                    "{}/{}에서 저장한 안전 바이트나 차례가 다르다: 기대 {}",
                    item.endpoint,
                    item.channel,
                    frame::hex(&expected)
                ));
            }
            at += 1;
            if framing.opc {
                let opc = super::super::reports::envelope(
                    self.reports.output,
                    frame::pack("*OPC?", framing, None)?,
                )?;
                // EOF prevents tunnel replies. Only the first pending OPC may be written;
                // subsequent safety writes must not trust an unassociated late answer.
                if frames.get(at).is_some_and(|frame| frame.bytes == opc) {
                    at += 1;
                }
            }
        }
        if at != frames.len() {
            return Err(human!(
                "extra bytes outside the saved safety plan",
                "저장한 안전 계획 밖의 바이트가 더 있다"
            ));
        }
        Ok(())
    }

    fn confirm_safe(&mut self, after_eof: bool) -> Result<(), String> {
        let readings = self
            .kind
            .readings
            .iter()
            .filter(|reading| {
                !reading.event
                    && reading
                        .group
                        .as_ref()
                        .is_none_or(|group| self.kind.groups.contains(group))
            })
            .cloned()
            .collect::<Vec<_>>();
        if self.rsp().is_some() {
            // The RSP virtual target: after the explicit safety the driver's confirming reading
            // of the safe verb (its declared `confirmed_by`) is compared with the twin; a
            // detached target answers no memory reading, so the other level readings are not
            // confirmations here. After EOF no byte is sent and the run state alone is
            // observed. Both see the run state through the declared correspondence
            // (`conformance.md`, "model observation").
            if !after_eof {
                let confirming = self
                    .kind
                    .safe
                    .get(self.position)
                    .and_then(|safe| safe.verb.as_ref())
                    .and_then(|verb| {
                        self.kind
                            .verbs
                            .iter()
                            .find(|declared| &declared.name == verb)
                    })
                    .and_then(|verb| verb.confirmed_by.clone());
                for channel in 0..self.channels.len() {
                    for reading in readings
                        .iter()
                        .filter(|reading| confirming.as_ref() == Some(&reading.name))
                    {
                        self.invoke(CallKind::Reading, &reading.name, &[], channel)?;
                        self.compare_twin()?;
                    }
                }
            }
            return self.observe_run_state();
        }
        if readings.is_empty() {
            self.note(crate::text::language().label(
                "Form only: no provided level reading can confirm the declared safe verbs; the proof of bytes and order stays",
                "형식만 본다: 선언한 안전 동작을 확인할 제공 읽기가 없다. 바이트와 차례의 증명은 남는다",
            ));
        }
        for channel in 0..self.channels.len() {
            for reading in &readings {
                if !after_eof {
                    self.invoke(CallKind::Reading, &reading.name, &[], channel)?;
                    self.compare_twin()?;
                    continue;
                }
                let args = self.parameters(&reading.name, &reading.params, &[])?;
                let twin = self.twin_invoke(&reading.name, &args, channel)?;
                if observe::error(&twin) == Ok(device::ErrorKind::Unsupported) {
                    self.note(human!(
                        "Form only: EOF state reading {} has no independent twin value",
                        "형식만 본다: EOF 상태 읽기 {}에는 독립 쌍둥이 값이 없다",
                        reading.name.as_str()
                    ));
                    continue;
                }
                let values = observe::values(
                    &twin,
                    &reading.output,
                    ClockName::Virtual,
                    &self.request.declarations.units,
                )?;
                let descriptor = self.descriptor()?;
                let template = descriptor
                    .readings
                    .iter()
                    .find(|template| template.name.value == reading.name)
                    .ok_or_else(|| {
                        human!(
                            "safe confirmation template absent",
                            "안전 확인의 템플릿이 없다"
                        )
                    })?;
                let mut inputs = self.inputs(&self.channels[channel].channel)?;
                inputs.extend(args);
                // The model query is the byte peer's next request; its answer echoes it.
                let framing = &descriptor.framing;
                let number =
                    frame::numbered(framing, self.driver.peer_transaction()?.wrapping_add(1));
                let query = frame::pack(
                    &observe::template(&template.exchange.query, &inputs, frame::binary(framing))?,
                    framing,
                    number,
                )?;
                let actual = self
                    .driver
                    .inspect_peer(&super::super::reports::envelope(
                        self.reports.output,
                        query,
                    )?)?
                    .ok_or_else(|| {
                        human!(
                            "EOF byte peer has no confirmation response",
                            "EOF 뒤 바이트 상대에 확인 응답이 없다"
                        )
                    })?;
                let mut expected_values = values;
                for (_, value) in &mut expected_values {
                    if let Value::Word(word) = value
                        && !template.exchange.map.is_empty()
                    {
                        let entry = template
                            .exchange
                            .map
                            .iter()
                            .find(|entry| entry.value.value == word.as_str())
                            .ok_or_else(|| {
                                human!(
                                    "twin word has no declared response spelling",
                                    "쌍둥이의 낱말에 선언한 응답 철자가 없다"
                                )
                            })?;
                        *value = Value::Text(entry.written.value.clone());
                    }
                }
                let expected = frame::pack(
                    &observe::template(
                        &template.exchange.reply,
                        &expected_values,
                        frame::binary(&descriptor.framing),
                    )?,
                    &descriptor.framing,
                    number,
                )?;
                let expected = super::super::reports::envelope(self.reports.input, expected)?;
                if actual != expected {
                    return Err(human!(
                        "EOF state differs from independent twin at {}: expected {}, byte peer {}",
                        "{}에서 EOF 뒤 상태가 독립 쌍둥이와 다르다: 기대 {}, 바이트 상대 {}",
                        reading.name.as_str(),
                        frame::hex(&expected),
                        frame::hex(&actual)
                    ));
                }
                self.note(human!(
                    "EOF {}: the independent twin value agrees with the state of the byte peer; no device reply after EOF is claimed",
                    "EOF {}: 독립 쌍둥이 값이 바이트 상대의 상태와 같다. EOF 뒤의 장비 답은 주장하지 않는다",
                    reading.name.as_str()
                ));
            }
        }
        Ok(())
    }

    pub(super) fn eof_case(&mut self, blocked: bool, grace: bool) -> Result<(), String> {
        let limit = self
            .eof_limit
            .ok_or_else(|| human!("EOF deadline is not declared", "EOF 기한이 선언되지 않았다"))?;
        if limit.is_zero() || limit > LIMIT {
            return Err(human!(
                "declared EOF deadline exceeds the conformance host bound",
                "선언한 EOF 기한이 적합성 호스트의 상한을 넘는다"
            ));
        }
        let grace_ms = match (grace, self.descriptor()) {
            (false, _) => 0,
            (true, Ok(descriptor)) => {
                ((descriptor.framing.reply_timeout.value.0 / 1_000_000) / 2).clamp(1, 100)
            }
            // An RSP driver has no descriptor reply timeout: a code constant (`conformance.md`).
            (true, Err(_)) => super::rsp::GRACE_MS,
        };
        let mut plan = self.plan.clone();
        plan.reverse();
        for (index, item) in plan.iter_mut().enumerate() {
            item.delay_ms = (index * 2) as u64;
            item.grace_ms = grace_ms;
        }
        self.store_plan(
            self.revision
                .checked_add(1)
                .ok_or_else(|| human!("safe revision overflow", "안전 계획의 판이 넘쳤다"))?,
            plan,
        )?;
        let pending = if blocked && self.rsp().is_some() {
            Some(self.rsp_blocked_call()?)
        } else if blocked {
            let reading = self.blocking_read()?;
            let args = self.parameters(&reading.name, &reading.params, &[])?;
            let start = self.driver.writes.len();
            let mut pending = self.begin_invoke(&reading.name, &args, 0)?;
            self.driver.until_write(&mut pending, start)?;
            Some(pending)
        } else {
            None
        };
        let start = self.driver.writes.len();
        let numbered = self.driver.peer_transaction()?;
        let rsp_expected = if self.rsp().is_some() {
            Some(self.rsp_safe_bytes(false)?)
        } else {
            None
        };
        let (eof_at, exit) = self.driver.eof(limit)?;
        self.eof = true;
        let needs_reply = match &rsp_expected {
            Some(expected) => {
                self.check_rsp_safe_bytes(start, expected)?;
                // Every RSP safe verb waits for the target's answer, which EOF leaves out.
                !self.plan.is_empty()
            }
            None => {
                self.check_safe_bytes(start, numbered)?;
                let descriptor = self.descriptor()?;
                !self.plan.is_empty()
                    && (descriptor.framing.opc
                        || self.plan.iter().any(|item| {
                            descriptor.verbs.iter().any(|verb| {
                                verb.name.value.as_str() == item.target && verb.reply.is_some()
                            })
                        }))
            }
        };
        if exit != 0 {
            return Err(human!(
                "EOF exit code: {exit}; {}",
                "EOF 뒤 종료 코드: {exit}. {}",
                String::from_utf8_lossy(&self.driver.diagnostics)
            ));
        }
        let device = &self
            .opened
            .as_ref()
            .ok_or_else(|| human!("EOF without an opened device", "연 장비 없이 EOF다"))?
            .device;
        eof_trace(&self.driver.diagnostics, device, &self.plan)?;
        if needs_reply {
            self.note(human!(
                "L-CONF-EOF-REPLY: exit 0; saved-plan bytes checked, reply confirmation unavailable after stdin EOF; diagnostics={}",
                "L-CONF-EOF-REPLY: 종료 0. 저장한 계획의 바이트는 확인했고 stdin EOF 뒤에는 답을 확인할 수 없다. 진단={}",
                String::from_utf8_lossy(&self.driver.diagnostics)
            ));
        }
        if grace
            && !self.plan.is_empty()
            && self.driver.writes.get(start).is_some_and(|first| {
                first.at.duration_since(eof_at) + Duration::from_millis(1)
                    < Duration::from_millis(grace_ms)
            })
        {
            return Err(human!(
                "safety started before the pending call's explicit grace",
                "기다리는 호출의 명시한 유예 전에 안전화가 시작됐다"
            ));
        }
        // EOF itself ends the request; dropping it cannot resend or cancel anything.
        drop(pending);
        self.twin_safe()?;
        self.confirm_safe(true)?;
        self.safety_checked = true;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../tests/eof_trace/mod.rs"]
mod trace_tests;
