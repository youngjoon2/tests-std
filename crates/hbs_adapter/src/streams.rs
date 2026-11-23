use crate::{DeviceError, StreamSample, codec};
use hbs_rpc::Id;
use hbs_schema::{ClockName, Nanos, TimeInterval};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::collections::VecDeque;

struct Subscription {
    id: String,
    device: String,
    ready: bool,
    credit: u64,
    seq: u64,
    accepted: u64,
    sent: u64,
    latest: Option<Nanos>,
    pending: VecDeque<StreamSample>,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(credit: u64) -> device::Subscribe {
        device::Subscribe {
            device: "EXAMPLE".into(),
            endpoint: "supply".into(),
            stream: "alarm".into(),
            channel: Some("a".into()),
            credit,
        }
    }
    fn sample(subscription: &str, earliest: Option<u64>, arrived: u64) -> StreamSample {
        StreamSample {
            subscription: subscription.into(),
            earliest: earliest.map(crate::Stamp::injected),
            arrived: crate::Stamp::injected(arrived),
            origin: hbs_schema::Origin::Measured,
            data: Vec::new(),
        }
    }
    #[test]
    fn hand_stream_barriers_order_samples_and_distinguish_loss_from_dropped_logs() {
        use crate::{
            DriverOutput,
            dispatch::{Dispatch, Signal},
        };
        use futures::{FutureExt, executor::block_on};
        use hbs_wire::device::{Log, LogLevel};
        let mut lines = include_str!("../../../fixtures/s3/adapter/stream-barrier.cases").lines();
        assert_eq!(lines.next(), Some("hbs-adapter-stream-barrier 1"));
        for block in lines.collect::<Vec<_>>().join("\n").split("case ").skip(1) {
            let mut rows = block.lines();
            let case = rows.next().unwrap();
            let mut streams = Streams::default();
            let id = streams
                .subscribe(&request(u64::from(case != "no_credit")))
                .unwrap();
            streams.subscribed(&id, true).unwrap();
            let dispatch = Dispatch::<()>::new();
            let sender = dispatch.output_sender();
            let mut last_send = None;
            for row in rows {
                match row {
                    "fill output_queue" => {
                        for _ in 0..crate::DRIVER_OUTPUT_SLOTS {
                            sender
                                .try_send(DriverOutput::Sample(sample(&id, None, 1)))
                                .unwrap();
                        }
                    }
                    "send log one" => {
                        last_send = Some(sender.try_send(DriverOutput::Log(Log {
                            level: Known::Known(LogLevel::Info),
                            text: "one".into(),
                        })));
                    }
                    "send sample one" | "send sample two" => {
                        let stamp = if row == "send sample one" { 1 } else { 2 };
                        let item = sample(&id, None, stamp);
                        if case == "lossless_overflow" {
                            last_send = Some(sender.try_send(DriverOutput::Sample(item)));
                        } else {
                            streams.sample(item).unwrap();
                        }
                    }
                    "receive mark" => streams.mark(Id::Null, &id).unwrap(),
                    "receive credit one" => streams
                        .credit(device::Credit {
                            subscription: id.clone(),
                            credit: 1,
                        })
                        .unwrap(),
                    "expect no_event no_mark_reply" => assert!(streams.next().unwrap().is_none()),
                    "expect event one before mark_reply" | "expect event one then mark_reply" => {
                        let Some(Emission::Event(event)) = streams.next().unwrap() else {
                            panic!("{row}")
                        };
                        assert_eq!(event.items[0].t.latest, Nanos(1));
                        let Some(Emission::Mark(_, mark)) = streams.next().unwrap() else {
                            panic!("{row}")
                        };
                        assert_eq!(mark.mark_seq, event.seq);
                    }
                    "expect mark_reply excludes two" => {
                        let Some(Emission::Mark(_, mark)) = streams.next().unwrap() else {
                            panic!("{row}")
                        };
                        assert_eq!(mark.mark_seq, 0);
                        let Some(Emission::Event(event)) = streams.next().unwrap() else {
                            panic!("{row}")
                        };
                        assert_eq!(event.items[0].t.latest, Nanos(2));
                        assert!(event.seq > mark.mark_seq);
                    }
                    "expect send_error connection_lost stored_safety" => {
                        assert!(last_send.take().unwrap().is_err());
                        let Some(Signal::Loss(loss)) = dispatch.next(true).now_or_never() else {
                            panic!("{row}")
                        };
                        assert_eq!(loss.exit, crate::AdapterExit::Io);
                        assert_eq!(dispatch.begin_round(loss.at), loss.round);
                    }
                    "expect diagnostic_loss connection_kept" => {
                        last_send.take().unwrap().unwrap();
                        assert_eq!(dispatch.dropped_logs(), 1);
                        assert!(matches!(block_on(dispatch.next(true)), Signal::Output(_)));
                        sender
                            .try_send(DriverOutput::Sample(sample(&id, None, 2)))
                            .unwrap();
                    }
                    _ => panic!("unknown barrier row {row}"),
                }
            }
        }
    }

    #[test]
    fn mark_waits_for_prior_samples_under_credit_and_excludes_later_samples() {
        let mut streams = Streams::default();
        let id = streams.subscribe(&request(0)).unwrap();
        streams.subscribed(&id, true).unwrap();
        streams.sample(sample(&id, None, 100)).unwrap();
        streams.mark(Id::Null, &id).unwrap();
        streams.sample(sample(&id, Some(110), 120)).unwrap();
        assert!(streams.next().unwrap().is_none());
        streams
            .credit(device::Credit {
                subscription: id.clone(),
                credit: 1,
            })
            .unwrap();
        let Some(Emission::Event(event)) = streams.next().unwrap() else {
            panic!("prior event");
        };
        assert_eq!(event.seq, 1);
        assert_eq!(event.items[0].t.earliest, None);
        assert!(event.through.is_none());
        let Some(Emission::Mark(_, marked)) = streams.next().unwrap() else {
            panic!("mark");
        };
        assert_eq!(marked.mark_seq, 1);
        assert!(streams.next().unwrap().is_none());
        streams
            .credit(device::Credit {
                subscription: id,
                credit: 1,
            })
            .unwrap();
        assert!(matches!(
            streams.next().unwrap(),
            Some(Emission::Event(device::Event { seq: 2, .. }))
        ));
    }
    #[test]
    fn stream_rejects_clock_reversal_credit_overflow_and_pending_overflow_and_never_reuses_ids() {
        let mut streams = Streams::default();
        let id = streams.subscribe(&request(u64::MAX)).unwrap();
        streams.subscribed(&id, true).unwrap();
        assert!(streams.sample(sample(&id, Some(200), 100)).is_err());
        streams.sample(sample(&id, None, 100)).unwrap();
        assert!(streams.sample(sample(&id, None, 99)).is_err());
        assert!(
            streams
                .credit(device::Credit {
                    subscription: id.clone(),
                    credit: 1
                })
                .is_err()
        );
        for _ in 1..crate::DRIVER_OUTPUT_SLOTS {
            streams.sample(sample(&id, None, 100)).unwrap();
        }
        assert!(streams.sample(sample(&id, None, 100)).is_err());
        streams.close("EXAMPLE");
        let second = streams.subscribe(&request(0)).unwrap();
        assert_ne!(id, second);
        assert!(streams.sample(sample(&id, None, 100)).is_err());
        streams.mark(Id::Null, &second).unwrap();
        assert!(matches!(
            streams.next().unwrap(),
            Some(Emission::Mark(_, device::Marked { mark_seq: 0, .. }))
        ));
    }
}
struct Barrier {
    id: Id,
    subscription: String,
    through: u64,
}
#[derive(Default)]
pub(crate) struct Streams {
    items: Vec<Subscription>,
    serial: u64,
    barrier: Option<Barrier>,
}
pub(crate) enum Emission {
    Event(device::Event),
    Mark(Id, device::Marked),
}

impl Streams {
    pub(crate) fn subscribe(&mut self, request: &device::Subscribe) -> Result<String, DeviceError> {
        if self.items.len() >= crate::MAX_STREAMS {
            return Err(codec::error(
                ErrorKind::OutOfRange,
                "subscription capacity reached",
            ));
        }
        self.serial = self.serial.checked_add(1).ok_or_else(|| {
            codec::error(ErrorKind::OutOfRange, "subscription id space exhausted")
        })?;
        let id = format!("s{}", self.serial);
        self.items.push(Subscription {
            id: id.clone(),
            device: request.device.clone(),
            ready: false,
            credit: request.credit,
            seq: 0,
            accepted: 0,
            sent: 0,
            latest: None,
            pending: VecDeque::new(),
        });
        Ok(id)
    }
    pub(crate) fn subscribed(&mut self, id: &str, succeeded: bool) -> Result<(), DeviceError> {
        let index = self.index(id)?;
        if succeeded {
            self.items[index].ready = true;
        } else {
            let item = self.items.remove(index);
            if !item.pending.is_empty() {
                return Err(codec::error(
                    ErrorKind::Io,
                    "driver emitted samples for a refused subscription",
                ));
            }
        }
        Ok(())
    }
    pub(crate) fn close(&mut self, device: &str) {
        self.items.retain(|item| item.device != device);
    }
    fn index(&self, id: &str) -> Result<usize, DeviceError> {
        self.items
            .iter()
            .position(|item| item.id == id)
            .ok_or_else(|| codec::error(ErrorKind::Rejected, format!("unknown subscription: {id}")))
    }
    pub(crate) fn sample(&mut self, sample: StreamSample) -> Result<(), DeviceError> {
        let index = self.index(&sample.subscription)?;
        if self
            .items
            .iter()
            .map(|item| item.pending.len())
            .sum::<usize>()
            >= crate::DRIVER_OUTPUT_SLOTS
        {
            return Err(codec::error(
                ErrorKind::Io,
                "lossless pending stream capacity exceeded",
            ));
        }
        let item = &mut self.items[index];
        let latest = sample.arrived.nanos();
        if sample.earliest.is_some_and(|early| early.nanos() > latest)
            || item.latest.is_some_and(|previous| previous > latest)
        {
            return Err(codec::error(
                ErrorKind::Io,
                "stream clock interval or arrival order went backwards",
            ));
        }
        item.accepted = item
            .accepted
            .checked_add(1)
            .ok_or_else(|| codec::error(ErrorKind::OutOfRange, "stream item counter exhausted"))?;
        item.latest = Some(latest);
        item.pending.push_back(sample);
        Ok(())
    }
    pub(crate) fn credit(&mut self, credit: device::Credit) -> Result<(), DeviceError> {
        let index = self.index(&credit.subscription)?;
        self.items[index].credit = self.items[index]
            .credit
            .checked_add(credit.credit)
            .ok_or_else(|| codec::error(ErrorKind::OutOfRange, "stream credit overflow"))?;
        Ok(())
    }
    pub(crate) fn mark(&mut self, id: Id, subscription: &str) -> Result<(), DeviceError> {
        if self.barrier.is_some() {
            return Err(codec::error(
                ErrorKind::Rejected,
                "another stream mark is pending",
            ));
        }
        let item = &self.items[self.index(subscription)?];
        self.barrier = Some(Barrier {
            id,
            subscription: subscription.into(),
            through: item.accepted,
        });
        Ok(())
    }
    pub(crate) fn marking(&self) -> bool {
        self.barrier.is_some()
    }
    pub(crate) fn next(&mut self) -> Result<Option<Emission>, DeviceError> {
        if let Some(barrier) = &self.barrier {
            let item = &self.items[self.index(&barrier.subscription)?];
            if item.sent >= barrier.through {
                let now = crate::stamp().map_err(codec::adapter)?.nanos();
                let result = device::Marked {
                    mark_seq: item.seq,
                    t: TimeInterval {
                        earliest: Some(now),
                        latest: now,
                    },
                    clock: Known::Known(ClockName::Adapter),
                };
                if let Some(barrier) = self.barrier.take() {
                    return Ok(Some(Emission::Mark(barrier.id, result)));
                }
            }
        }
        for item in &mut self.items {
            if !item.ready || item.credit == 0 || item.pending.is_empty() {
                continue;
            }
            let next = item
                .seq
                .checked_add(1)
                .ok_or_else(|| codec::error(ErrorKind::OutOfRange, "stream sequence exhausted"))?;
            let Some(sample) = item.pending.pop_front() else {
                continue;
            };
            item.credit -= 1;
            item.seq = next;
            item.sent += 1;
            return Ok(Some(Emission::Event(device::Event {
                subscription: item.id.clone(),
                seq: next,
                through: None,
                items: vec![device::EventItem {
                    t: TimeInterval {
                        earliest: sample.earliest.map(|time| time.nanos()),
                        latest: sample.arrived.nanos(),
                    },
                    clock: Known::Known(ClockName::Adapter),
                    origin: Known::Known(sample.origin),
                    data: sample.data,
                }],
            })));
        }
        Ok(None)
    }
}
