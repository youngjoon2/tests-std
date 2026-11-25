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
        format!(
            "incomplete or unexpected EOF safety trace: {}",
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
            .ok_or("safe plan before open")?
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
            return Err("stored safety revision differs".into());
        }
        self.revision = revision;
        self.plan = plan;
        Ok(())
    }

    pub(super) fn declared_plan(&mut self, revision: u64, grace_ms: u64) -> Result<(), String> {
        let opened = self
            .opened
            .as_ref()
            .ok_or("declared safe plan before open")?;
        let mut plan = Vec::new();
        for endpoint in &opened.endpoints {
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or("safe plan type absent")?;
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
            .ok_or("safe verb declaration absent")?
            .clone();
        let args = self.parameters(&verb.params, &[])?;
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
            .ok_or("safe before open")?
            .device
            .clone();
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let numbered = self.driver.peer_transaction()?;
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
            return Err(format!(
                "explicit safety did not command the exact stored plan: {}",
                reply.raw()
            ));
        }
        self.check_safe_bytes(writes, numbered)?;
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
        if self.request.descriptor.channels.is_some() {
            values.push((
                Name::new("channel").ok_or("invalid product channel name")?,
                Value::Int(
                    channel
                        .parse()
                        .map_err(|_| "opened channel is not an integer")?,
                ),
            ));
        }
        Ok(values)
    }

    /// The written frames from `start` are the saved plan's bytes in order. `numbered` is the
    /// last Modbus TCP transaction before them: each safe request takes the next (32.5.1).
    fn check_safe_bytes(&self, start: usize, numbered: u16) -> Result<(), String> {
        let framing = &self.request.descriptor.framing;
        let frames = &self.driver.writes[start..];
        let mut at = 0;
        let mut number = numbered;
        for item in &self.plan {
            let verb = self
                .request
                .descriptor
                .verbs
                .iter()
                .find(|verb| verb.name.value.as_str() == item.target)
                .ok_or("safe verb has no byte template")?;
            let endpoint = self
                .opened
                .as_ref()
                .and_then(|opened| {
                    opened
                        .endpoints
                        .iter()
                        .find(|endpoint| endpoint.id == item.endpoint)
                })
                .ok_or("safe endpoint absent")?;
            let kind = self
                .request
                .declarations
                .types
                .iter()
                .find(|kind| kind.id.to_string() == endpoint.type_id)
                .ok_or("safe type absent")?;
            let member = kind
                .verbs
                .iter()
                .find(|verb| verb.name.as_str() == item.target)
                .ok_or("safe member absent")?;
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
                return Err(format!(
                    "saved safe bytes/order differ at {}/{}: expected {}",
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
            return Err("extra bytes outside the saved safety plan".into());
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
                let args = self.parameters(&reading.params, &[])?;
                let twin = self.twin_invoke(&reading.name, &args, channel)?;
                if observe::error(&twin) == Ok(device::ErrorKind::Unsupported) {
                    self.note(hbs_schema::human_format!(
                        crate::text::language(),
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
                let template = self
                    .request
                    .descriptor
                    .readings
                    .iter()
                    .find(|template| template.name.value == reading.name)
                    .ok_or("safe confirmation template absent")?;
                let mut inputs = self.inputs(&self.channels[channel].channel)?;
                inputs.extend(args);
                // The model query is the byte peer's next request; its answer echoes it.
                let framing = &self.request.descriptor.framing;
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
                    .ok_or("EOF byte peer has no confirmation response")?;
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
                            .ok_or("twin word has no declared response spelling")?;
                        *value = Value::Text(entry.written.value.clone());
                    }
                }
                let expected = frame::pack(
                    &observe::template(
                        &template.exchange.reply,
                        &expected_values,
                        frame::binary(&self.request.descriptor.framing),
                    )?,
                    &self.request.descriptor.framing,
                    number,
                )?;
                let expected = super::super::reports::envelope(self.reports.input, expected)?;
                if actual != expected {
                    return Err(format!(
                        "EOF state differs from independent twin at {}: expected {}, byte peer {}",
                        reading.name.as_str(),
                        frame::hex(&expected),
                        frame::hex(&actual)
                    ));
                }
                self.note(hbs_schema::human_format!(
                    crate::text::language(),
                    "EOF {}: the independent twin value agrees with the state of the byte peer; no device reply after EOF is claimed",
                    "EOF {}: 독립 쌍둥이 값이 바이트 상대의 상태와 같다. EOF 뒤의 장비 답은 주장하지 않는다",
                    reading.name.as_str()
                ));
            }
        }
        Ok(())
    }

    pub(super) fn eof_case(&mut self, blocked: bool, grace: bool) -> Result<(), String> {
        let limit = self.eof_limit.ok_or("EOF deadline is not declared")?;
        if limit.is_zero() || limit > LIMIT {
            return Err("declared EOF deadline exceeds the conformance host bound".into());
        }
        let grace_ms = if grace {
            ((self.request.descriptor.framing.reply_timeout.value.0 / 1_000_000) / 2).clamp(1, 100)
        } else {
            0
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
                .ok_or("safe revision overflow")?,
            plan,
        )?;
        let pending = if blocked {
            let reading = self.blocking_read()?;
            let args = self.parameters(&reading.params, &[])?;
            let start = self.driver.writes.len();
            let mut pending = self.begin_invoke(&reading.name, &args, 0)?;
            self.driver.until_write(&mut pending, start)?;
            Some(pending)
        } else {
            None
        };
        let start = self.driver.writes.len();
        let numbered = self.driver.peer_transaction()?;
        let (eof_at, exit) = self.driver.eof(limit)?;
        self.eof = true;
        self.check_safe_bytes(start, numbered)?;
        let needs_reply =
            !self.plan.is_empty()
                && (self.request.descriptor.framing.opc
                    || self.plan.iter().any(|item| {
                        self.request.descriptor.verbs.iter().any(|verb| {
                            verb.name.value.as_str() == item.target && verb.reply.is_some()
                        })
                    }));
        if exit != 0 {
            return Err(format!(
                "EOF exit code: {exit}; {}",
                String::from_utf8_lossy(&self.driver.diagnostics)
            ));
        }
        let device = &self
            .opened
            .as_ref()
            .ok_or("EOF without an opened device")?
            .device;
        eof_trace(&self.driver.diagnostics, device, &self.plan)?;
        if needs_reply {
            self.note(format!("L-CONF-EOF-REPLY: exit 0; saved-plan bytes checked, reply confirmation unavailable after stdin EOF; diagnostics={}",
                String::from_utf8_lossy(&self.driver.diagnostics)));
        }
        if grace
            && !self.plan.is_empty()
            && self.driver.writes.get(start).is_some_and(|first| {
                first.at.duration_since(eof_at) + Duration::from_millis(1)
                    < Duration::from_millis(grace_ms)
            })
        {
            return Err("safety started before the pending call's explicit grace".into());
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
