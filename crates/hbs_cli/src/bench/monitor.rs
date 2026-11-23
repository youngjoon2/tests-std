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
            console: Vec::new(),
            lost: 0,
        }
    }
    fn number(&mut self, mut batch: c::MonitorUpdate) -> Result<c::MonitorUpdate, CliError> {
        self.sequence = self
            .sequence
            .checked_add(1)
            .ok_or_else(|| error("모니터 순번 소진"))?;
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
        for line in content.lines() {
            console(&mut batch, format!("{} · {line}", device.as_str()));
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
                    rows.field("", None, Origin::Unknown, ClockName::Engine, None);
                    let detail = read.detail.as_ref().map_or_else(
                        || read.outcome.as_str().to_owned(),
                        |d| format!("{} · {}", d.kind, d.text.as_deref().unwrap_or("")),
                    );
                    console(
                        &mut batch,
                        format!(
                            "{}.{} · {detail}",
                            read.role.as_str(),
                            read.reading.as_str()
                        ),
                    );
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
                    console(
                        &mut batch,
                        format!(
                            "{} · 구독의 역할·읽기 알 수 없음 · {}",
                            event.stream.as_text(),
                            event.seq
                        ),
                    );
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
                    console(
                        &mut batch,
                        format!(
                            "{} · 수신 순번 {} · 앞선 순번 {}",
                            event.stream.as_text(),
                            event.seq,
                            last
                        ),
                    );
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
                            console(&mut batch, format!("이 버전이 모르는 값 · {raw}"))
                        }
                    }
                }
                if batch.readings.is_empty() && batch.console.is_empty() && batch.lost == 0 {
                    return Ok(None);
                }
            }
            _ => return Ok(None),
        }
        self.number(batch).map(Some)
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
            LineValue::UnknownUnit(q) => {
                c::EvidenceValue::Text(format!("이 버전이 모르는 값 · {} {}", q.value, q.symbol))
            }
            LineValue::UnknownUnitValue { symbol } => {
                c::EvidenceValue::Text(format!("이 버전이 모르는 값 · {symbol}"))
            }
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
