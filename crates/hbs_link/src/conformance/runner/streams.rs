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
            return Err("conformance tests one stream before closing it".into());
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
            return Err(
                "device.subscribe has no parameter fields; required stream inputs cannot be tested"
                    .into(),
            );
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
            .ok_or("stream record is not a declared event reading")?
            .clone();
        let template = self
            .request
            .descriptor
            .streams
            .iter()
            .find(|stream| &stream.name.value == member)
            .ok_or("stream byte template absent")?;
        let channel = self
            .channels
            .get(channel)
            .ok_or("stream channel absent")?
            .clone();
        let mut inputs = self.inputs(&channel.channel)?;
        inputs.extend(
            select_parameters(&params, &self.request.declarations.units)?
                .into_iter()
                .map(|selection| (selection.name, selection.value)),
        );
        let binary = frame::binary(&self.request.descriptor.framing);
        let framing = &self.request.descriptor.framing;
        // Streams are line framing only (32.2): no frame of theirs takes a transaction number.
        let (start, stop, spontaneous) = match &template.commands {
            Some((start, stop)) => (
                frame::pack(&observe::template(start, &inputs, binary)?, framing, None)?,
                frame::pack(&observe::template(stop, &inputs, binary)?, framing, None)?,
                None,
            ),
            None => {
                let sample = self
                    .request
                    .descriptor
                    .sim
                    .as_ref()
                    .and_then(|sim| sim.samples.iter().find(|(name, _)| &name.value == member))
                    .ok_or("passive subscription has no declared spontaneous sample")?;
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
            return Err("empty stream subscription id".into());
        }
        if self.driver.writes[writes..]
            .iter()
            .flat_map(|frame| frame.bytes.clone())
            .collect::<Vec<_>>()
            != start
        {
            return Err("stream start bytes differ".into());
        }
        if let Some(sample) = spontaneous {
            self.driver.input(sample)?;
        }
        self.driver
            .until_activity(self.driver.writes.len(), Some(messages))?;
        let sample = self.driver.reads[reads..].concat();
        if sample.is_empty() {
            return Err("declared byte peer produced no stream sample".into());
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
            return Err("stream barrier has no typed item".into());
        }
        self.note(hbs_schema::human_format!(
            crate::text::language(),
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
            let raw = message.field("params").ok_or("stream event lacks params")?;
            let event = device::Event::decode(raw)
                .map_err(|error| format!("stream event: {error:?}; {}", raw.get()))?;
            if !event.unknown_fields.is_empty()
                || event.value.subscription != subscription.id
                || event.value.seq != subscription.last_seq + 1
            {
                return Err("stream id, sequence or fields differ".into());
            }
            subscription.last_seq = event.value.seq;
            subscription.messages += 1;
            if subscription.messages > subscription.credit {
                return Err("stream exceeded granted credit".into());
            }
            for item in event.value.items {
                let Known::Known(origin) = item.origin else {
                    return Err("unknown stream origin".into());
                };
                if origin.rank() > subscription.declaration.origin.rank()
                    || item.clock != Known::Known(ClockName::Adapter)
                    || item
                        .t
                        .earliest
                        .is_some_and(|earliest| earliest > item.t.latest)
                    || item.data.len() != subscription.declaration.fields.len()
                {
                    return Err("stream origin, clock, interval or fields differ".into());
                }
                for field in &subscription.declaration.fields {
                    let mut fields = item
                        .data
                        .iter()
                        .filter(|(name, _)| name == field.name.as_str());
                    let (_, value) = fields.next().ok_or("stream field absent")?;
                    if fields.next().is_some() {
                        return Err("duplicate stream field".into());
                    }
                    device::data_from_wire(
                        value,
                        &field.value_type,
                        &self.request.declarations.units,
                    )
                    .map_err(|error| format!("stream field: {error:?}"))?;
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
            .ok_or("mark without subscription")?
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
            .ok_or("subscription absent after mark")?;
        if marked.mark_seq != stream.last_seq
            || marked.clock != Known::Known(ClockName::Adapter)
            || marked
                .t
                .earliest
                .is_some_and(|earliest| earliest > marked.t.latest)
        {
            return Err("stream barrier differs from received event prefix".into());
        }
        Ok(())
    }

    pub(super) fn credit(&mut self) -> Result<(), String> {
        let stream = self
            .subscription
            .as_ref()
            .ok_or("credit without subscription")?;
        let sample = stream.sample.clone();
        let id = stream.id.clone();
        // Repeat the explicitly declared sample, not an invented measurement. Supply
        // exactly one message credit before the next mark: a mark may wait for queued
        // samples and cannot manufacture credit to deliver them.
        self.driver.input(sample)?;
        let before = self.driver.notifications.len();
        self.driver.notify(
            Method::DeviceCredit,
            &device::Credit {
                subscription: id,
                credit: 1,
            },
        )?;
        let stream = self
            .subscription
            .as_mut()
            .ok_or("subscription absent during credit")?;
        stream.credit = stream.credit.checked_add(1).ok_or("credit overflow")?;
        self.driver
            .until_activity(self.driver.writes.len(), Some(before))?;
        self.observe_stream()
    }
}
