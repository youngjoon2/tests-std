//! Projects evidence already received on a live connection. It never schedules reads.
use super::{error, observation};
use crate::CliError;
use hbs_record::{EventBody, LineOutcome, LineValue, StreamItemLine, StreamRef};
use hbs_schema::{ClockName, Name, Nanos, Origin, Source, TimeInterval};
use hbs_wire::{Known, control as c};
use std::collections::HashMap;

pub(super) struct Monitor {
    session: u64,
    sequence: u64,
    streams: HashMap<StreamRef, (Name, Name, u64)>,
}
impl Monitor {
    pub fn new(session: u64) -> Self {
        Self {
            session,
            sequence: 0,
            streams: HashMap::new(),
        }
    }
    pub fn start_run(&mut self) {
        self.streams.clear();
    }
    fn batch(&self, now: Nanos) -> c::MonitorUpdate {
        c::MonitorUpdate {
            session: self.session,
            sequence: 0,
            at: now,
            clock: Known::Known(ClockName::Engine),
            readings: Vec::new(),
            device: None,
            issues: Vec::new(),
            console: Vec::new(),
            lost: 0,
        }
    }
    fn number(&mut self, mut batch: c::MonitorUpdate) -> Result<c::MonitorUpdate, CliError> {
        self.sequence = self.sequence.checked_add(1).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Monitor sequence numbers exhausted",
                "모니터 순번 소진"
            ))
        })?;
        batch.sequence = self.sequence;
        Ok(batch)
    }
    pub fn diagnostic(
        &mut self,
        device: &Name,
        bytes: &[u8],
        now: Nanos,
    ) -> Result<c::MonitorUpdate, CliError> {
        let mut batch = self.batch(now);
        let content = std::str::from_utf8(bytes)
            .map(str::to_owned)
            .unwrap_or_else(|_| bytes.escape_ascii().to_string());
        batch.device = Some(device.as_str().into());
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
        match body {
            EventBody::Read(read) if observing => {
                let mut rows = Readings {
                    batch: &mut batch,
                    role: &read.role,
                    reading: &read.reading,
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
        let value = value.map(|v| match v {
            LineValue::Known(value) => observation::domain_value(value)
                .unwrap_or_else(|e| c::EvidenceValue::Text(crate::text::bench_error(&e))),
            LineValue::UnknownUnit(q) => c::EvidenceValue::Quantity {
                value: q.value,
                unit: q.symbol.clone(),
            },
            LineValue::UnknownUnitValue { symbol } => c::EvidenceValue::Text(symbol.clone()),
        });
        self.batch.readings.push(c::MonitorReading {
            role: self.role.as_str().into(),
            reading: self.reading.as_str().into(),
            field: field.into(),
            value,
            origin: Known::Known(origin),
            source: Known::Known(Source::Bench),
            clock: Known::Known(clock),
            interval,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_record::{ActionOutcome, ReadCause, ReadEvent, StreamEvent, SubscribeEvent};
    use hbs_schema::Detail;

    #[test]
    fn read_failures_and_stream_anomalies_are_structured_and_only_device_lines_enter_the_console() {
        let mut monitor = Monitor::new(7);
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
            .diagnostic(&role, b"example original\n", now)
            .unwrap();
        assert_eq!(bytes.device.as_deref(), Some("main"));
        assert_eq!(bytes.console, ["example original"]);
        assert!(bytes.issues.is_empty());
    }
}
