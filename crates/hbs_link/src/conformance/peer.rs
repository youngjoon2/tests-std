//! The [sim] table is the sole authority for byte-peer state. This is not a type twin.
use super::{
    peer_frame as frame,
    peer_text::{self as text, Captures, State},
};
use hbs_bench::descriptor::{Descriptor, SettingAtom, SimRule, SimTable};
use hbs_schema::Name;

pub(super) struct Peer {
    descriptor: Descriptor,
    reports: super::reports::Layouts,
    table: SimTable,
    states: Vec<State>,
    /// The last Modbus TCP transaction number accepted since the device was opened: the
    /// next request must carry the one after it (32.5.1, numbers 1, 2, 3, … without a gap).
    transaction: u16,
}

impl Peer {
    pub(super) fn new(
        descriptor: &Descriptor,
        reports: super::reports::Layouts,
    ) -> Result<Self, String> {
        let table = descriptor
            .sim
            .clone()
            .ok_or("peer: descriptor has no [sim]")?;
        let count = if table.per_channel {
            descriptor
                .channels
                .as_ref()
                .ok_or("peer: per_channel without channels")?
                .count
                .value as usize
        } else {
            1
        };
        if count == 0 || count > 1024 {
            return Err("peer: channel state bound".into());
        }
        let initial = table
            .state
            .iter()
            .map(|(name, value)| (name.value.clone(), value.value.clone()))
            .collect();
        Ok(Self {
            descriptor: descriptor.clone(),
            reports,
            table,
            states: vec![initial; count],
            transaction: 0,
        })
    }

    /// The runner opens the device anew: a new connection whose first Modbus TCP request is
    /// numbered 1. The declared device state stays, as a real device's does.
    pub(super) fn opened(&mut self) {
        self.transaction = 0;
    }

    /// The last Modbus TCP transaction number accepted since the open (0 before the first).
    pub(super) fn transaction(&self) -> u16 {
        self.transaction
    }

    fn channel(&self, rule: &SimRule, captured: &Captures) -> Result<Option<usize>, String> {
        if !self.table.per_channel {
            return Ok(Some(0));
        }
        let channels = self
            .descriptor
            .channels
            .as_ref()
            .ok_or("peer: channel declaration absent")?;
        if let Some((name, raw)) = captured.iter().find(|(name, _)| name.as_str() == "channel") {
            let number = text::integer(&rule.request, name, raw)?;
            let index = number
                .checked_sub(i128::from(channels.first.value))
                .ok_or("peer: channel underflow")?;
            if index < 0 || index >= i128::from(channels.count.value) {
                return Err("peer: channel outside declaration".into());
            }
            Ok(Some(index as usize))
        } else if channels.count.value == 1 {
            Ok(Some(0))
        } else {
            Ok(None)
        }
    }

    pub(super) fn receive(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let payload = super::reports::payload(self.reports.output, bytes)?;
        let body = frame::unpack(payload, &self.descriptor.framing)?;
        let number = frame::transaction(payload, &self.descriptor.framing)?;
        if let Some(number) = number {
            let expected = self.transaction.wrapping_add(1);
            if number != expected {
                return Err(format!(
                    "peer: Modbus TCP request transaction {number} is not {expected}, the next \
                     number since the open (contract 35, 32.5.1)"
                ));
            }
            self.transaction = number;
        }
        let binary = frame::binary(&self.descriptor.framing);
        let mut matched = None;
        for rule in &self.table.rules {
            if let Some(captured) = text::capture(&rule.request, &body, binary)? {
                if matched.is_some() {
                    return Err("peer: request matches several rules".into());
                }
                matched = Some((rule, captured));
            }
        }
        let (rule, captured) = matched.ok_or("peer: request matches no whole rule")?;
        let index = self.channel(rule, &captured)?;
        let mut next = index.map_or_else(Vec::new, |index| self.states[index].clone());
        for (name, value) in &rule.set {
            assign(&mut next, &name.value, value.value.clone())?;
        }
        for (state_name, capture_name) in &rule.captures {
            let raw = &captured
                .iter()
                .find(|(name, _)| name == &capture_name.value)
                .ok_or("peer: absent request capture")?
                .1;
            let old = &next
                .iter()
                .find(|(name, _)| name == &state_name.value)
                .ok_or("peer: absent assignment state")?
                .1;
            let value = match old {
                SettingAtom::Text(_) => SettingAtom::Text(raw.clone()),
                SettingAtom::Integer(_) => {
                    SettingAtom::Integer(text::integer(&rule.request, &capture_name.value, raw)?)
                }
                SettingAtom::Bool(_) => SettingAtom::Bool(match raw.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => return Err("peer: captured bool differs in type".into()),
                }),
            };
            assign(&mut next, &state_name.value, value)?;
        }
        let reply = if let Some(branches) = &rule.reply_cases {
            let value = &next
                .iter()
                .find(|(name, _)| name == &branches.state.value)
                .ok_or("peer: absent branch state")?
                .1;
            let SettingAtom::Text(value) = value else {
                return Err("peer: branch state is not text".into());
            };
            Some(
                &branches
                    .cases
                    .iter()
                    .find(|(name, _)| &name.value == value)
                    .ok_or("peer: no exact reply branch")?
                    .1,
            )
        } else {
            rule.reply.as_ref()
        };
        let reply = reply
            .map(|template| {
                text::render(template, &next, &rule.map, binary)
                    .and_then(|text| frame::pack(&text, &self.descriptor.framing, number))
                    .and_then(|bytes| super::reports::envelope(self.reports.input, bytes))
            })
            .transpose()?;
        if let Some(index) = index {
            self.states[index] = next;
        }
        Ok(reply)
    }
}

fn assign(state: &mut State, name: &Name, value: SettingAtom) -> Result<(), String> {
    let old = &mut state
        .iter_mut()
        .find(|(key, _)| key == name)
        .ok_or("peer: assignment to absent state")?
        .1;
    if std::mem::discriminant(old) != std::mem::discriminant(&value) {
        return Err("peer: assignment changes state type".into());
    }
    *old = value;
    Ok(())
}
