use super::super::{peer_frame as frame, select_parameters};
use super::{Run, Subscription, observe};
use hbs_rpc::MessageKind;
use hbs_schema::{ClockName, Name};
use hbs_wire::{
    Known,
    device::{self, Body, Method},
};

impl Run<'_> {
    pub(super) fn subscribe(&mut self, member: &Name, channel: usize) -> Result<(), String> {
        if self.subscription.is_some() {
            return Err(human!(
                "conformance tests one stream before closing it",
                "적합성은 스트림 하나를 닫은 뒤에 다음을 시험한다"
            ));
        }
        let (record, params) = if let Some(stream) = self.kind.streams.iter().find(|stream| {
            &stream.name == member
                && stream
                    .group
                    .as_ref()
                    .is_none_or(|group| self.kind.groups.contains(group))
        }) {
            (stream.records.clone(), stream.params.clone())
        } else {
            (member.clone(), Vec::new())
        };
        if params
            .iter()
            .any(|param| param.required && param.default.is_none())
        {
            return Err(human!(
                "device.subscribe has no parameter fields; required stream inputs cannot be tested",
                "device.subscribe에는 인자 필드가 없어 스트림의 필수 입력을 시험할 수 없다"
            ));
        }
        let reading = self
            .kind
            .readings
            .iter()
            .find(|reading| {
                reading.name == record
                    && reading.event
                    && reading
                        .group
                        .as_ref()
                        .is_none_or(|group| self.kind.groups.contains(group))
            })
            .ok_or_else(|| {
                human!(
                    "stream record is not a declared event reading",
                    "스트림이 기록하는 것이 선언한 event 읽기가 아니다"
                )
            })?
            .clone();
        if self.rsp().is_some() {
            return self.subscribe_rsp(member, channel, reading);
        }
        let descriptor = self.descriptor()?;
        let template = descriptor
            .streams
            .iter()
            .find(|stream| &stream.name.value == member)
            .ok_or_else(|| {
                human!(
                    "stream byte template absent",
                    "스트림의 바이트 템플릿이 없다"
                )
            })?;
        let channel = self
            .channels
            .get(channel)
            .ok_or_else(|| human!("stream channel absent", "스트림의 채널이 없다"))?
            .clone();
        let mut inputs = self.inputs(&channel.channel)?;
        inputs.extend(
            select_parameters(&params, &self.request.declarations.units)?
                .into_iter()
                .map(|selection| (selection.name, selection.value)),
        );
        let binary = frame::binary(&descriptor.framing);
        let framing = &descriptor.framing;
        // Streams are line framing only (32.2): no frame of theirs takes a transaction number.
        let (start, stop, spontaneous) = match &template.commands {
            Some((start, stop)) => (
                frame::pack(&observe::template(start, &inputs, binary)?, framing, None)?,
                frame::pack(&observe::template(stop, &inputs, binary)?, framing, None)?,
                None,
            ),
            None => {
                let sample = descriptor
                    .sim
                    .as_ref()
                    .and_then(|sim| sim.samples.iter().find(|(name, _)| &name.value == member))
                    .ok_or_else(|| {
                        human!(
                            "passive subscription has no declared spontaneous sample",
                            "수동 구독에 선언한 자발 표본이 없다"
                        )
                    })?;
                (
                    Vec::new(),
                    Vec::new(),
                    Some(frame::pack(&sample.1.value, framing, None)?),
                )
            }
        };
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
        if self.driver.writes[writes..]
            .iter()
            .flat_map(|frame| frame.bytes.clone())
            .collect::<Vec<_>>()
            != start
        {
            return Err(human!(
                "stream start bytes differ",
                "스트림 시작 바이트가 다르다"
            ));
        }
        if let Some(sample) = spontaneous {
            self.driver.input(sample)?;
        }
        self.driver
            .until_activity(self.driver.writes.len(), Some(messages))?;
        let sample = self.driver.reads[reads..].concat();
        if sample.is_empty() {
            return Err(human!(
                "declared byte peer produced no stream sample",
                "선언한 바이트 상대가 스트림 표본을 내지 않았다"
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
            sample,
            stop,
        });
        self.observe_stream()?;
        if self
            .subscription
            .as_ref()
            .is_none_or(|subscription| subscription.items == 0)
        {
            return Err(human!(
                "stream barrier has no typed item",
                "스트림 장벽까지 타입 있는 항목이 없다"
            ));
        }
        self.note(human!(
            "Form only: stream {} uses the explicit [sim] sample; no claim that events timed by the DUT are equal",
            "형식만 본다: 스트림 {}은 명시한 [sim] 표본을 쓴다. DUT가 시각을 정한 사건이 같다고 주장하지 않는다",
            member.as_str()
        ));
        Ok(())
    }

    pub(super) fn observe_stream(&mut self) -> Result<(), String> {
        let Some(subscription) = self.subscription.as_mut() else {
            return Ok(());
        };
        for message in &self.driver.notifications[subscription.next_notification..] {
            if !matches!(&message.kind, MessageKind::Notification { method } if method == Method::DeviceEvent.as_str())
            {
                continue;
            }
            let raw = message.field("params").ok_or_else(|| {
                human!("stream event lacks params", "스트림 사건에 params가 없다")
            })?;
            let event = device::Event::decode(raw).map_err(|error| {
                human!(
                    "stream event: {}; {}",
                    "스트림 사건: {}. {}",
                    error.message_in(crate::text::language()),
                    raw.get()
                )
            })?;
            if !event.unknown_fields.is_empty()
                || event.value.subscription != subscription.id
                || event.value.seq != subscription.last_seq + 1
            {
                return Err(human!(
                    "stream id, sequence or fields differ",
                    "스트림의 id, 차례 번호나 필드가 다르다"
                ));
            }
            subscription.last_seq = event.value.seq;
            subscription.messages += 1;
            if subscription.messages > subscription.credit {
                return Err(human!(
                    "stream exceeded granted credit",
                    "스트림이 준 credit을 넘었다"
                ));
            }
            for item in event.value.items {
                let Known::Known(origin) = item.origin else {
                    return Err(human!("unknown stream origin", "스트림의 출처를 모른다"));
                };
                if !observe::as_declared(
                    origin,
                    &subscription.declaration.origin,
                    &item.clock,
                    ClockName::Adapter,
                    &item.t,
                ) || item.data.len() != subscription.declaration.fields.len()
                {
                    return Err(human!(
                        "stream origin, clock, interval or fields differ",
                        "스트림의 출처, 시계, 구간이나 필드가 다르다"
                    ));
                }
                for field in &subscription.declaration.fields {
                    let mut fields = item
                        .data
                        .iter()
                        .filter(|(name, _)| name == field.name.as_str());
                    let (_, value) = fields
                        .next()
                        .ok_or_else(|| human!("stream field absent", "스트림 필드가 없다"))?;
                    if fields.next().is_some() {
                        return Err(human!("duplicate stream field", "스트림 필드가 겹쳤다"));
                    }
                    device::data_from_wire(
                        value,
                        &field.value_type,
                        &self.request.declarations.units,
                    )
                    .map_err(|error| {
                        human!(
                            "stream field: {}",
                            "스트림 필드: {}",
                            crate::words::value_fault_in(&error, crate::text::language())
                        )
                    })?;
                }
                subscription.items += 1;
            }
        }
        subscription.next_notification = self.driver.notifications.len();
        Ok(())
    }

    pub(super) fn mark(&mut self) -> Result<(), String> {
        let id = self
            .subscription
            .as_ref()
            .ok_or_else(|| human!("mark without subscription", "구독 없이 mark다"))?
            .id
            .clone();
        let writes = self.driver.writes.len();
        let reads = self.driver.reads.len();
        let reply = self.exchange(Method::DeviceMark, &device::Mark { subscription: id })?;
        let marked: device::Marked = observe::result(&reply)?;
        self.remember(reply, writes, reads);
        self.observe_stream()?;
        let stream = self
            .subscription
            .as_ref()
            .ok_or_else(|| human!("subscription absent after mark", "mark 뒤에 구독이 없다"))?;
        if marked.mark_seq != stream.last_seq
            || marked.clock != Known::Known(ClockName::Adapter)
            || marked
                .t
                .earliest
                .is_some_and(|earliest| earliest > marked.t.latest)
        {
            return Err(human!(
                "stream barrier differs from received event prefix",
                "스트림 장벽이 받은 사건의 앞부분과 다르다"
            ));
        }
        Ok(())
    }

    pub(super) fn credit(&mut self) -> Result<(), String> {
        let stream = self
            .subscription
            .as_ref()
            .ok_or_else(|| human!("credit without subscription", "구독 없이 credit이다"))?;
        let sample = stream.sample.clone();
        let id = stream.id.clone();
        // Repeat the explicitly declared sample, not an invented measurement. Supply
        // exactly one message credit before the next mark: a mark may wait for queued
        // samples and cannot manufacture credit to deliver them. The RSP virtual target has
        // no sample to repeat: a stop of it is the only one (form only, `subscribe_rsp`).
        let rsp = self.rsp().is_some();
        if !rsp {
            self.driver.input(sample)?;
        }
        let before = self.driver.notifications.len();
        self.driver.notify(
            Method::DeviceCredit,
            &device::Credit {
                subscription: id,
                credit: 1,
            },
        )?;
        let stream = self.subscription.as_mut().ok_or_else(|| {
            human!(
                "subscription absent during credit",
                "credit 동안 구독이 없다"
            )
        })?;
        stream.credit = stream
            .credit
            .checked_add(1)
            .ok_or_else(|| human!("credit overflow", "credit이 넘쳤다"))?;
        if !rsp {
            self.driver
                .until_activity(self.driver.writes.len(), Some(before))?;
        }
        self.observe_stream()
    }
}
