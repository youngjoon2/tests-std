//! The [sim] table is the sole authority for byte-peer state. This is not a type twin.
use super::{
    peer_frame as frame,
    peer_text::{self as text, Captures, State},
};
use crate::conformance::Said;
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
    ) -> Result<Self, Said> {
        let table = descriptor.sim.clone().ok_or_else(|| {
            human!(
                "peer: descriptor has no [sim]",
                "상대: 기술 파일에 [sim]이 없다"
            )
        })?;
        let count = if table.per_channel {
            descriptor
                .channels
                .as_ref()
                .ok_or_else(|| {
                    human!(
                        "peer: per_channel without channels",
                        "상대: channels 없이 per_channel이다"
                    )
                })?
                .count
                .value as usize
        } else {
            1
        };
        if count == 0 || count > 1024 {
            return Err(human!(
                "peer: channel state bound",
                "상대: 채널 상태의 수가 상한 밖이다"
            ));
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

    fn channel(&self, rule: &SimRule, captured: &Captures) -> Result<Option<usize>, Said> {
        if !self.table.per_channel {
            return Ok(Some(0));
        }
        let channels =
            self.descriptor.channels.as_ref().ok_or_else(|| {
                human!("peer: channel declaration absent", "상대: 채널 선언이 없다")
            })?;
        if let Some((name, raw)) = captured.iter().find(|(name, _)| name.as_str() == "channel") {
            let number = text::integer(&rule.request, name, raw)?;
            let index = number
                .checked_sub(i128::from(channels.first.value))
                .ok_or_else(|| {
                    human!("peer: channel underflow", "상대: 채널 번호의 계산이 넘쳤다")
                })?;
            if index < 0 || index >= i128::from(channels.count.value) {
                return Err(human!(
                    "peer: channel outside declaration",
                    "상대: 선언 밖의 채널이다"
                ));
            }
            Ok(Some(index as usize))
        } else if channels.count.value == 1 {
            Ok(Some(0))
        } else {
            Ok(None)
        }
    }

    pub(super) fn receive(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        let payload = super::reports::payload(self.reports.output, bytes)?;
        let body = frame::unpack(payload, &self.descriptor.framing)?;
        let number = frame::transaction(payload, &self.descriptor.framing)?;
        if let Some(number) = number {
            let expected = self.transaction.wrapping_add(1);
            if number != expected {
                return Err(human!(
                    "peer: Modbus TCP request transaction {number} is not {expected}, the next \
                     number since the open (contract 35, 32.5.1)",
                    "상대: Modbus TCP 요청의 트랜잭션 {number}은 열기 뒤의 다음 번호 \
                     {expected}가 아니다(계약 35, 32.5.1)"
                ));
            }
            self.transaction = number;
        }
        let binary = frame::binary(&self.descriptor.framing);
        let mut matched = None;
        for rule in &self.table.rules {
            if let Some(captured) = text::capture(&rule.request, &body, binary)? {
                if matched.is_some() {
                    return Err(human!(
                        "peer: request matches several rules",
                        "상대: 요청이 여러 규칙에 맞는다"
                    ));
                }
                matched = Some((rule, captured));
            }
        }
        let (rule, captured) = matched.ok_or_else(|| {
            human!(
                "peer: request matches no whole rule",
                "상대: 요청이 전체로 맞는 규칙이 없다"
            )
        })?;
        let index = self.channel(rule, &captured)?;
        let mut next = index.map_or_else(Vec::new, |index| self.states[index].clone());
        for (name, value) in &rule.set {
            assign(&mut next, &name.value, value.value.clone())?;
        }
        for (state_name, capture_name) in &rule.captures {
            let raw = &captured
                .iter()
                .find(|(name, _)| name == &capture_name.value)
                .ok_or_else(|| {
                    human!(
                        "peer: absent request capture",
                        "상대: 요청에 그 캡처가 없다"
                    )
                })?
                .1;
            let old = &next
                .iter()
                .find(|(name, _)| name == &state_name.value)
                .ok_or_else(|| human!("peer: absent assignment state", "상대: 대입할 상태가 없다"))?
                .1;
            let value = match old {
                SettingAtom::Text(_) => SettingAtom::Text(raw.clone()),
                SettingAtom::Integer(_) => {
                    SettingAtom::Integer(text::integer(&rule.request, &capture_name.value, raw)?)
                }
                SettingAtom::Bool(_) => SettingAtom::Bool(match raw.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(human!(
                            "peer: captured bool differs in type",
                            "상대: 캡처한 bool의 타입이 다르다"
                        ));
                    }
                }),
            };
            assign(&mut next, &state_name.value, value)?;
        }
        let reply = if let Some(branches) = &rule.reply_cases {
            let value = &next
                .iter()
                .find(|(name, _)| name == &branches.state.value)
                .ok_or_else(|| human!("peer: absent branch state", "상대: 갈래의 상태가 없다"))?
                .1;
            let SettingAtom::Text(value) = value else {
                return Err(human!(
                    "peer: branch state is not text",
                    "상대: 갈래의 상태가 글이 아니다"
                ));
            };
            Some(
                &branches
                    .cases
                    .iter()
                    .find(|(name, _)| &name.value == value)
                    .ok_or_else(|| {
                        human!(
                            "peer: no exact reply branch",
                            "상대: 정확히 맞는 답 갈래가 없다"
                        )
                    })?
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

fn assign(state: &mut State, name: &Name, value: SettingAtom) -> Result<(), Said> {
    let old = &mut state
        .iter_mut()
        .find(|(key, _)| key == name)
        .ok_or_else(|| {
            human!(
                "peer: assignment to absent state",
                "상대: 없는 상태에 대입한다"
            )
        })?
        .1;
    if std::mem::discriminant(old) != std::mem::discriminant(&value) {
        return Err(human!(
            "peer: assignment changes state type",
            "상대: 대입이 상태의 타입을 바꾼다"
        ));
    }
    *old = value;
    Ok(())
}
