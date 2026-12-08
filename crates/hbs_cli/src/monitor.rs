//! Projects evidence already received in a session into monitor batches. It never schedules
//! reads. One projection serves both sessions (FX-SIMMON, FR judgment 97): a bench connection's
//! (`bench.monitor`, source bench, engine clock) and a simulation run's (`run.monitor`, source
//! simulated, the run's virtual clock). The bounded queue between a projection and the control
//! owner is shared too.
use crate::CliError;
use hbs_record::{EventBody, LineOutcome, LineValue, StreamItemLine, StreamRef};
use hbs_schema::{ClockName, Name, Nanos, Origin, Source, TimeInterval};
use hbs_wire::{Known, control as c};
use std::collections::{HashMap, VecDeque};

/// The unsent batches a queue keeps; an older one is evicted and counted in the next one's loss.
pub(crate) const QUEUED_BATCHES: usize = 8;

pub(crate) struct Monitor {
    session: c::MonitorSession,
    /// The source of every reading: what the host knows it runs (design 1, honesty rule 5).
    source: Source,
    /// The clock of the host's observation time `at` of a batch.
    clock: ClockName,
    sequence: u64,
    streams: HashMap<StreamRef, (Name, Name, u64)>,
}
impl Monitor {
    pub fn new(session: c::MonitorSession, source: Source, clock: ClockName) -> Self {
        Self {
            session,
            source,
            clock,
            sequence: 0,
            streams: HashMap::new(),
        }
    }
    /// A bench connection's monitor: its readings come from bench drivers and the host's time
    /// is the engine clock.
    pub fn bench(generation: u64) -> Self {
        Self::new(
            c::MonitorSession::Bench(generation),
            Source::Bench,
            ClockName::Engine,
        )
    }
    pub fn start_run(&mut self) {
        self.streams.clear();
    }
    fn batch(&self, now: Nanos) -> c::MonitorUpdate {
        c::MonitorUpdate {
            session: self.session.clone(),
            sequence: 0,
            at: now,
            clock: Known::Known(self.clock),
            readings: Vec::new(),
            device: None,
            issues: Vec::new(),
            console: Vec::new(),
            lost: 0,
        }
    }
    fn number(&mut self, mut batch: c::MonitorUpdate) -> Result<c::MonitorUpdate, CliError> {
        self.sequence = self.sequence.checked_add(1).ok_or_else(|| {
            crate::bench::error(hbs_schema::human_text!(
                "Monitor sequence numbers exhausted",
                "모니터 순번 소진"
            ))
        })?;
        batch.sequence = self.sequence;
        Ok(batch)
    }
    /// The lines a device's connection wrote besides its messages: its diagnostic bytes. A
    /// bench names the endpoint; a simulation's one connection is the simulator's and names
    /// none.
    pub fn diagnostic(
        &mut self,
        device: Option<&Name>,
        bytes: &[u8],
        now: Nanos,
    ) -> Result<c::MonitorUpdate, CliError> {
        let mut batch = self.batch(now);
        let content = std::str::from_utf8(bytes)
            .map(str::to_owned)
            .unwrap_or_else(|_| bytes.escape_ascii().to_string());
        batch.device = device.map(|d| d.as_str().into());
        for line in content.lines() {
            console(&mut batch, line.into());
        }
        self.number(batch)
    }
    pub fn record(
        &mut self,
        body: &EventBody,
        now: Nanos,
        observing: bool,
    ) -> Result<Option<c::MonitorUpdate>, CliError> {
        let mut batch = self.batch(now);
        let source = self.source;
        match body {
            EventBody::Read(read) if observing => {
                let mut rows = Readings {
                    batch: &mut batch,
                    role: &read.role,
                    reading: &read.reading,
                    source,
                };
                for field in &read.values {
                    rows.field(
                        field.field.as_str(),
                        Some(&field.value),
                        field.origin,
                        field.clock,
                        Some(field.t),
                    );
                }
                if read.values.is_empty() {
                    batch.issues.push(c::MonitorIssue {
                        kind: Known::Known(c::MonitorIssueKind::ReadUnavailable),
                        role: Some(read.role.as_str().into()),
                        reading: Some(read.reading.as_str().into()),
                        stream: None,
                        sequence: None,
                        previous: None,
                        detail: Some(read.detail.clone().unwrap_or_else(|| hbs_schema::Detail {
                            kind: read.outcome.as_str().into(),
                            text: None,
                        })),
                    });
                }
            }
            EventBody::Subscribe(s) if s.outcome == LineOutcome::Done => {
                self.streams
                    .insert(s.stream, (s.role.clone(), s.reading.clone(), 0));
                return Ok(None);
            }
            EventBody::Stream(event) => {
                let Some((role, reading, last)) = self.streams.get_mut(&event.stream) else {
                    if !observing {
                        return Ok(None);
                    }
                    batch.issues.push(stream_issue(
                        c::MonitorIssueKind::UnknownStream,
                        event,
                        None,
                        None,
                    ));
                    return self.number(batch).map(Some);
                };
                if !observing {
                    *last = event.seq;
                    return Ok(None);
                }
                if event.seq > *last {
                    batch.lost = (event.seq - *last) - 1;
                    *last = event.seq;
                } else {
                    batch.issues.push(stream_issue(
                        c::MonitorIssueKind::StreamOrder,
                        event,
                        Some(*last),
                        None,
                    ));
                }
                for item in &event.items {
                    match item {
                        StreamItemLine::Understood {
                            t,
                            clock,
                            origin,
                            data,
                        } => {
                            let mut rows = Readings {
                                batch: &mut batch,
                                role,
                                reading,
                                source,
                            };
                            for (name, value) in data {
                                rows.field(name.as_str(), Some(value), *origin, *clock, Some(*t));
                            }
                        }
                        StreamItemLine::Raw(raw) => {
                            if batch.issues.len() < c::MONITOR_BATCH_MAX {
                                batch.issues.push(stream_issue(
                                    c::MonitorIssueKind::RawItem,
                                    event,
                                    None,
                                    Some(hbs_schema::Detail {
                                        kind: "raw".into(),
                                        text: Some(raw.clone()),
                                    }),
                                ));
                            } else {
                                batch.lost = batch.lost.saturating_add(1);
                            }
                        }
                    }
                }
                if batch.readings.is_empty() && batch.issues.is_empty() && batch.lost == 0 {
                    return Ok(None);
                }
            }
            _ => return Ok(None),
        }
        self.number(batch).map(Some)
    }
}

/// The batches a projection made that the control owner has not sent yet, and the one it sent
/// whose credit has not come: at most one batch is unconfirmed, and at most
/// [`QUEUED_BATCHES`] wait. A full queue evicts its oldest batch and adds it, and the loss it
/// carried, to the next one's `lost`, so the consumer sees the eviction as a gap.
#[derive(Default)]
pub(crate) struct MonitorQueue {
    queued: VecDeque<c::MonitorUpdate>,
    in_flight: Option<(c::MonitorSession, u64)>,
}
impl MonitorQueue {
    pub fn push(&mut self, batch: c::MonitorUpdate) {
        if self
            .queued
            .back()
            .is_some_and(|last| last.session != batch.session)
        {
            self.queued.clear();
        }
        if self.queued.len() == QUEUED_BATCHES
            && let Some(evicted) = self.queued.pop_front()
            && let Some(next) = self.queued.front_mut()
        {
            next.lost = next.lost.saturating_add(evicted.lost).saturating_add(1);
        }
        self.queued.push_back(batch);
    }
    /// The next batch to send, once the one sent before it was credited.
    pub fn next(&mut self) -> Option<c::MonitorUpdate> {
        if self.in_flight.is_some() {
            return None;
        }
        let batch = self.queued.pop_front()?;
        self.in_flight = Some((batch.session.clone(), batch.sequence));
        Some(batch)
    }
    /// The next batch to send without waiting for a credit: a run that ended sends what it
    /// kept before its end (`run.monitor` before `run.finished`, FX-SIMMON).
    pub fn flush(&mut self) -> Option<c::MonitorUpdate> {
        let batch = self.queued.pop_front()?;
        self.in_flight = Some((batch.session.clone(), batch.sequence));
        Some(batch)
    }
    /// Takes a credit; only the batch in flight's session and sequence count. `true` when it
    /// lets the next batch go.
    pub fn credit(&mut self, credit: &c::MonitorCredit) -> bool {
        if self.in_flight.as_ref() == Some(&(credit.session.clone(), credit.sequence)) {
            self.in_flight = None;
            return true;
        }
        false
    }
}

fn stream_issue(
    kind: c::MonitorIssueKind,
    event: &hbs_record::StreamEvent,
    previous: Option<u64>,
    detail: Option<hbs_schema::Detail>,
) -> c::MonitorIssue {
    c::MonitorIssue {
        kind: Known::Known(kind),
        role: None,
        reading: None,
        stream: Some(event.stream.as_text()),
        sequence: Some(event.seq),
        previous,
        detail,
    }
}
fn console(batch: &mut c::MonitorUpdate, line: String) {
    if batch.console.len() < c::MONITOR_BATCH_MAX {
        batch.console.push(line);
    } else {
        batch.lost = batch.lost.saturating_add(1);
    }
}
struct Readings<'a> {
    batch: &'a mut c::MonitorUpdate,
    role: &'a Name,
    reading: &'a Name,
    source: Source,
}
impl Readings<'_> {
    fn field(
        &mut self,
        field: &str,
        value: Option<&LineValue>,
        origin: Origin,
        clock: ClockName,
        interval: Option<TimeInterval>,
    ) {
        if self.batch.readings.len() >= c::MONITOR_BATCH_MAX {
            self.batch.lost = self.batch.lost.saturating_add(1);
            return;
        }
        self.batch.readings.push(c::MonitorReading {
            role: self.role.as_str().into(),
            reading: self.reading.as_str().into(),
            field: field.into(),
            value: value.map(evidence),
            origin: Known::Known(origin),
            source: Known::Known(self.source),
            clock: Known::Known(clock),
            interval,
        });
    }
}

/// A recorded value as the monitor carries it.
fn evidence(value: &LineValue) -> c::EvidenceValue {
    match value {
        LineValue::Known(value) => crate::bench::domain_value(value)
            .unwrap_or_else(|e| c::EvidenceValue::Text(crate::text::bench_error(&e))),
        LineValue::UnknownUnit(q) => c::EvidenceValue::Quantity {
            value: q.value,
            unit: q.symbol.clone(),
        },
        LineValue::UnknownUnitValue { symbol } => c::EvidenceValue::Text(symbol.clone()),
        LineValue::Secret(marker) => c::EvidenceValue::Text(marker.as_text()),
    }
}

/// One field of a read of `role.reading` as the monitor carries it, with the source the host
/// knows it runs (FX-LIVE: a debugger target's last `state` at a halt; UXR-C4: the values of a
/// manual read's answer).
pub(crate) fn observed(
    role: &Name,
    reading: &Name,
    field: &hbs_record::ReadValue,
    source: Source,
) -> c::MonitorReading {
    c::MonitorReading {
        role: role.as_str().into(),
        reading: reading.as_str().into(),
        field: field.field.as_str().into(),
        value: Some(evidence(&field.value)),
        origin: Known::Known(field.origin),
        source: Known::Known(source),
        clock: Known::Known(field.clock),
        interval: Some(field.t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_record::{ActionOutcome, ReadCause, ReadEvent, ReadValue, StreamEvent, SubscribeEvent};
    use hbs_schema::Detail;

    #[test]
    fn read_failures_and_stream_anomalies_are_structured_and_only_device_lines_enter_the_console() {
        let mut monitor = Monitor::bench(7);
        let now = Nanos(30);
        let (role, reading) = (Name::new("main").unwrap(), Name::new("current").unwrap());
        let reason = Detail {
            kind: "device_rejected".into(),
            text: Some("example line".into()),
        };
        let read = EventBody::Read(ReadEvent {
            step: None,
            role: role.clone(),
            reading: reading.clone(),
            cause: ReadCause::Manual,
            t: None,
            clock: None,
            outcome: ActionOutcome::Issued(LineOutcome::DeviceRejected),
            values: vec![],
            detail: Some(reason.clone()),
            args: vec![],
            handle: None,
            basis: None,
        });
        let failed = monitor.record(&read, now, true).unwrap().unwrap();
        assert!(failed.console.is_empty() && failed.readings.is_empty());
        assert_eq!(failed.issues[0].detail.as_ref(), Some(&reason));
        let stream = StreamRef(3);
        let sample = EventBody::Stream(StreamEvent {
            stream,
            seq: 1,
            at: now,
            clock: ClockName::Engine,
            items: vec![StreamItemLine::Raw("42".into())],
            through: None,
            unknown_fields: vec![],
        });
        let unknown = monitor.record(&sample, now, true).unwrap().unwrap();
        assert!(unknown.console.is_empty());
        assert_eq!(
            unknown.issues[0].kind,
            Known::Known(c::MonitorIssueKind::UnknownStream)
        );
        let subscription = EventBody::Subscribe(SubscribeEvent {
            stream,
            role: role.clone(),
            reading,
            t: None,
            clock: None,
            outcome: LineOutcome::Done,
            detail: None,
        });
        assert!(monitor.record(&subscription, now, true).unwrap().is_none());
        let first = monitor.record(&sample, now, true).unwrap().unwrap();
        assert_eq!(
            first.issues[0].kind,
            Known::Known(c::MonitorIssueKind::RawItem)
        );
        assert_eq!(
            first.issues[0].detail.as_ref().unwrap().text.as_deref(),
            Some("42")
        );
        let duplicate = monitor.record(&sample, now, true).unwrap().unwrap();
        assert!(duplicate.console.is_empty());
        assert_eq!(
            duplicate.issues[0].kind,
            Known::Known(c::MonitorIssueKind::StreamOrder)
        );
        assert_eq!(
            (duplicate.issues[0].previous, duplicate.issues[0].sequence),
            (Some(1), Some(1))
        );
        let bytes = monitor
            .diagnostic(Some(&role), b"example original\n", now)
            .unwrap();
        assert_eq!(bytes.device.as_deref(), Some("main"));
        assert_eq!(bytes.console, ["example original"]);
        assert!(bytes.issues.is_empty());
    }

    /// FX-SIMMON, judgment 1: a simulation run's evidence goes through the same projection, and
    /// only the host's facts differ: the batch names the run, every reading the source
    /// `simulated`, the host's time the run's clock, and the simulator's diagnostic lines name no
    /// device. The slips: a run batch with the bench's source or the engine clock (a second
    /// projection that copied the bench's constants), a reading's own clock replaced by the
    /// host's, the simulator's lines put under a device name nobody declared.
    #[test]
    fn a_run_projects_its_reads_and_lines_with_the_hosts_source_and_clock() {
        let mut monitor = Monitor::new(
            c::MonitorSession::Run("00000001".into()),
            Source::Simulated,
            ClockName::Virtual,
        );
        let at = Nanos(300_000_000);
        let read = EventBody::Read(ReadEvent {
            step: None,
            role: Name::new("main").unwrap(),
            reading: Name::new("current").unwrap(),
            cause: ReadCause::Window,
            t: None,
            clock: Some(ClockName::Virtual),
            outcome: ActionOutcome::Issued(LineOutcome::Done),
            values: vec![ReadValue {
                field: Name::new("current").unwrap(),
                value: LineValue::Known(hbs_schema::Value::Int(3)),
                origin: Origin::Measured,
                t: TimeInterval {
                    earliest: Some(at),
                    latest: at,
                },
                clock: ClockName::Virtual,
            }],
            detail: None,
            args: vec![],
            handle: None,
            basis: None,
        });
        let batch = monitor.record(&read, at, true).unwrap().unwrap();
        assert_eq!(batch.session, c::MonitorSession::Run("00000001".into()));
        assert_eq!(
            (batch.sequence, batch.at, batch.clock.clone()),
            (1, at, Known::Known(ClockName::Virtual))
        );
        let reading = &batch.readings[0];
        assert_eq!(reading.source, Known::Known(Source::Simulated));
        assert_eq!(reading.clock, Known::Known(ClockName::Virtual));
        assert_eq!(reading.value, Some(c::EvidenceValue::Integer(3)));
        let lines = monitor.diagnostic(None, b"hbs-sim: a note\n", at).unwrap();
        assert_eq!((lines.sequence, lines.device.as_deref()), (2, None));
        assert_eq!(lines.console, ["hbs-sim: a note"]);
    }

    fn batch(session: c::MonitorSession, sequence: u64) -> c::MonitorUpdate {
        c::MonitorUpdate {
            session,
            sequence,
            at: Nanos(0),
            clock: Known::Known(ClockName::Virtual),
            readings: vec![],
            device: None,
            console: vec![],
            issues: vec![],
            lost: 0,
        }
    }

    /// The queue the bench session and a run share (FX-SIMMON): one batch unconfirmed, eight
    /// kept, an eviction counted in the next batch's loss, a credit of another session or
    /// sequence of no effect, and a run's end sending what it kept without credits. The
    /// slips: a second batch sent before the first's credit, an eviction that loses its count,
    /// a credit of a bench connection taken for a run's batch of the same number.
    #[test]
    fn one_batch_is_unconfirmed_and_an_eviction_is_a_counted_loss() {
        let run = || c::MonitorSession::Run("00000001".into());
        let mut queue = MonitorQueue::default();
        for n in 1..=10 {
            queue.push(batch(run(), n));
        }
        // 1 and 2 were evicted: 3 carries both.
        let first = queue.next().unwrap();
        assert_eq!((first.sequence, first.lost), (3, 2));
        assert!(queue.next().is_none());
        let bench = c::MonitorCredit {
            session: c::MonitorSession::Bench(3),
            sequence: 3,
        };
        assert!(!queue.credit(&bench));
        assert!(!queue.credit(&c::MonitorCredit {
            session: run(),
            sequence: 4
        }));
        assert!(queue.next().is_none());
        assert!(queue.credit(&c::MonitorCredit {
            session: run(),
            sequence: 3
        }));
        assert_eq!(queue.next().map(|b| b.sequence), Some(4));
        let flushed: Vec<u64> = std::iter::from_fn(|| queue.flush())
            .map(|b| b.sequence)
            .collect();
        assert_eq!(flushed, [5, 6, 7, 8, 9, 10]);
        // A batch of another session drops what the queue kept of the previous one.
        queue.push(batch(run(), 11));
        queue.push(batch(c::MonitorSession::Bench(4), 1));
        assert!(queue.credit(&c::MonitorCredit {
            session: run(),
            sequence: 10
        }));
        let next = queue.next().unwrap();
        assert_eq!(
            (next.session, next.sequence),
            (c::MonitorSession::Bench(4), 1)
        );
    }
}
