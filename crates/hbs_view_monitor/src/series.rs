//! Prepare fixed-height observation rows and numeric levels on the background executor.
use hbs_schema::{ClockName, Origin, Source};
use hbs_station::{
    EvidenceValue as V, Known,
    monitor::{MonitorReading, MonitorSnapshot},
};
use hbs_ui::debug_display::{STRIP_SAMPLES_MAX, StripSample, StripSeries};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingInfo {
    pub level: bool,
    pub verification: String,
}
pub type Levels = BTreeMap<(String, String), ReadingInfo>;
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub strip: Option<StripSeries>,
}
#[derive(Default)]
struct Series {
    label: String,
    unit: Option<String>,
    provenance: Option<(Known<Origin>, Known<Source>, Known<ClockName>)>,
    samples: VecDeque<StripSample>,
    trimmed: bool,
    last_batch: u64,
}
impl Series {
    fn add(&mut self, sample: StripSample) {
        if self.samples.len() == STRIP_SAMPLES_MAX {
            self.samples.pop_front();
            self.trimmed = true;
        }
        self.samples.push_back(sample);
    }
    fn gap(&mut self) {
        if self.samples.back().is_some_and(|s| *s != StripSample::Gap) {
            self.add(StripSample::Gap);
        }
    }
}
fn known<T>(
    lang: hbs_ui::UiLanguage,
    value: &Known<T>,
    word: impl FnOnce(&T) -> &'static str,
) -> String {
    match value {
        Known::Known(v) => word(v).to_string(),
        Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    }
}
fn clock(lang: hbs_ui::UiLanguage, c: &ClockName) -> &'static str {
    match c {
        ClockName::Engine => hbs_schema::language::StatusWord::Engine.label_with(lang.labels()),
        ClockName::Virtual => lang.label("Virtual", "가상"),
        ClockName::Adapter => lang.label("Adapter", "어댑터"),
        ClockName::Device => lang.label("Device", "장비"),
    }
}
fn value(lang: hbs_ui::UiLanguage, value: Option<&V>) -> String {
    match value {
        None => hbs_schema::language::StatusWord::Unknown
            .label_with(lang.labels())
            .into(),
        Some(V::Text(s)) => s.clone(),
        Some(V::Integer(n)) => n.to_string(),
        Some(V::Quantity { value, unit }) => format!("{value} {unit}"),
        Some(V::Bool(b)) => if *b {
            lang.label("Yes", "예")
        } else {
            lang.label("No", "아니요")
        }
        .into(),
        Some(V::List(items)) => items.join(" · "),
        Some(V::Range { first, last }) => format!("{first}..{last}"),
        Some(V::Unrecognized { kind, raw }) => {
            hbs_ui::ui_format!(
                lang,
                "Value unknown to this version {kind} · {}",
                "이 버전이 모르는 값 {kind} · {}",
                raw.get()
            )
        }
    }
}
fn origin(lang: hbs_ui::UiLanguage, o: &Origin) -> &'static str {
    match o {
        Origin::Measured => hbs_schema::language::StatusWord::Measurement.label_with(lang.labels()),
        Origin::Commanded => hbs_schema::language::StatusWord::Commanded.label_with(lang.labels()),
        Origin::CommandedUnconfirmed => {
            hbs_schema::language::StatusWord::CommandedUnconfirmed.label_with(lang.labels())
        }
        Origin::Acknowledged => {
            hbs_schema::language::StatusWord::Acknowledged.label_with(lang.labels())
        }
        Origin::SetpointReadback => {
            hbs_schema::language::StatusWord::SetpointReadback.label_with(lang.labels())
        }
        Origin::Unknown => hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()),
    }
}
fn level(r: &MonitorReading) -> Option<(String, f64)> {
    match r.value.as_ref()? {
        V::Integer(n) => Some((String::new(), *n as f64)),
        V::Quantity { value, unit } => Some((
            unit.clone(),
            value.mantissa() as f64 / 10f64.powi(i32::from(value.scale())),
        )),
        _ => None,
    }
}
pub fn rows(lang: hbs_ui::UiLanguage, s: &MonitorSnapshot, levels: &Levels) -> Vec<Row> {
    let mut series: BTreeMap<(String, String, String), Series> = BTreeMap::new();
    let Some(latest) = s.batches.back() else {
        return Vec::new();
    };
    let mut sequence: Option<u64> = None;
    let mut lost_at = 0;
    let mut failed_at = BTreeMap::new();
    let mut console = Vec::new();
    for batch in &s.batches {
        if batch.lost != 0 || sequence.is_some_and(|n| n.checked_add(1) != Some(batch.sequence)) {
            lost_at = batch.sequence;
        }
        sequence = Some(batch.sequence);
        for r in &batch.readings {
            let group = (r.role.clone(), r.reading.clone());
            let entry = series
                .entry((group.0.clone(), group.1.clone(), r.field.clone()))
                .or_default();
            if entry.last_batch < lost_at
                || failed_at
                    .get(&group)
                    .is_some_and(|&n| entry.last_batch <= n)
            {
                entry.gap();
            }
            entry.last_batch = batch.sequence;
            let mut src = known(lang, &r.source, |s| match s {
                Source::Bench => {
                    hbs_schema::language::StatusWord::BenchDriver.label_with(lang.labels())
                }
                Source::Simulated => {
                    hbs_schema::language::StatusWord::Simulation.label_with(lang.labels())
                }
            });
            if r.source == Known::Known(Source::Bench) {
                src.push_str(" · ");
                src.push_str(levels.get(&group).map_or(
                    lang.label("Verification level unknown", "검증 수준 알 수 없음"),
                    |r| r.verification.as_str(),
                ));
            }
            let age = match &latest.clock {
                Known::Known(clock) => r.age(*clock, latest.at),
                _ => None,
            }
            .map_or_else(
                || {
                    hbs_schema::language::StatusWord::Unknown
                        .label_with(lang.labels())
                        .into()
                },
                |n| format!("{} ns", n.0),
            );
            let interval = r.interval.map_or_else(
                || lang.label("Interval unknown", "구간 알 수 없음").into(),
                |t| {
                    format!(
                        "{}..{} ns",
                        t.earliest.map_or_else(
                            || hbs_schema::language::StatusWord::Unknown
                                .label_with(lang.labels())
                                .into(),
                            |n| n.0.to_string()
                        ),
                        t.latest.0
                    )
                },
            );
            entry.label = hbs_ui::ui_format!(
                lang,
                "{}.{}.{} · {} · {} · {} · {} clock {} · Age {} (from {} clock {} ns)",
                "{}.{}.{} · {} · {} · {} · {} 시계 {} · 나이 {} ({} 시계 {} ns 기준)",
                r.role,
                r.reading,
                r.field,
                value(lang, r.value.as_ref()),
                known(lang, &r.origin, |v| origin(lang, v)),
                src,
                known(lang, &r.clock, |v| clock(lang, v)),
                interval,
                age,
                known(lang, &latest.clock, |v| clock(lang, v)),
                latest.at.0
            );
            let provenance = (r.origin.clone(), r.source.clone(), r.clock.clone());
            if entry.provenance.as_ref().is_some_and(|v| v != &provenance) {
                entry.gap();
            }
            entry.provenance = Some(provenance);
            if levels.get(&group).is_some_and(|r| r.level)
                && let Some((unit, n)) = level(r)
            {
                if entry.unit.as_ref().is_some_and(|v| v != &unit) {
                    entry.samples.clear();
                    entry.trimmed = true;
                }
                entry.unit = Some(unit);
                entry.add(StripSample::Level(n));
            } else {
                entry.gap();
            }
        }
        for issue in &batch.issues {
            use hbs_station::monitor::MonitorIssueKind as I;
            let title = known(lang, &issue.kind, |k| match k {
                I::ReadUnavailable => lang.label("No reading", "읽기 결과 없음"),
                I::RawItem => hbs_schema::language::StatusWord::ValueUnknownToThisVersion
                    .label_with(lang.labels()),
                I::UnknownStream => lang.label(
                    "Subscription role or reading unknown",
                    "구독의 역할·읽기 알 수 없음",
                ),
                I::StreamOrder => lang.label(
                    "Subscription sequence reversed or repeated",
                    "구독 순번 역전 또는 중복",
                ),
            });
            let mut parts = vec![title];
            if let (Some(role), Some(reading)) = (&issue.role, &issue.reading) {
                parts.push(format!("{role}.{reading}"));
                if issue.kind == Known::Known(I::ReadUnavailable) {
                    failed_at.insert((role.clone(), reading.clone()), batch.sequence);
                }
            }
            if let Some(stream) = &issue.stream {
                parts.push(stream.clone());
            }
            if let Some(seq) = issue.sequence {
                parts.push(hbs_ui::ui_format!(
                    lang,
                    "Received sequence {seq}",
                    "수신 순번 {seq}"
                ));
            }
            if let Some(seq) = issue.previous {
                parts.push(hbs_ui::ui_format!(
                    lang,
                    "Previous sequence {seq}",
                    "앞선 순번 {seq}"
                ));
            }
            if let Some(d) = &issue.detail {
                parts.push(d.kind.clone());
                parts.extend(d.text.iter().cloned());
            }
            console.push(Row {
                label: parts.join(" · "),
                strip: None,
            });
        }
        for line in &batch.console {
            let device = batch
                .device
                .as_deref()
                .map_or_else(String::new, |d| format!("{d} · "));
            console.push(Row {
                label: hbs_ui::ui_format!(
                    lang,
                    "Console · {device}{} clock {} ns · {line}",
                    "콘솔 · {device}{} 시계 {} ns · {line}",
                    known(lang, &batch.clock, |v| clock(lang, v)),
                    batch.at.0
                ),
                strip: None,
            });
        }
    }
    let mut out = Vec::new();
    if s.evicted != 0 || s.missing_batches != 0 || s.reported_loss != 0 {
        out.push(Row {
            label: hbs_ui::ui_format!(
                lang,
                "Monitor · Lost batches {} · Reported loss {} · Batches outside retention {}",
                "모니터 · 유실된 배치 {} · 보고된 유실 {} · 보관 범위 밖 배치 {}",
                s.missing_batches,
                s.reported_loss,
                s.evicted
            ),
            strip: None,
        });
    }
    for ((role, reading, _), mut series) in series {
        if series.last_batch < lost_at
            || failed_at
                .get(&(role, reading))
                .is_some_and(|&n| series.last_batch <= n)
        {
            series.gap();
        }
        if series.trimmed {
            series.label.push_str(lang.label(
                " · Some samples outside strip retention",
                " · 일부 표본은 띠의 보관 범위 밖",
            ));
        }
        let strip = if series.samples.is_empty() {
            None
        } else {
            match StripSeries::new(Arc::from(series.samples.into_iter().collect::<Vec<_>>())) {
                Ok(s) => Some(s),
                Err(e) => {
                    series.label.push_str(match e {
                        hbs_ui::debug_display::StripError::TooManySamples => lang.label(
                            " · Strip unavailable (sample limit exceeded)",
                            " · 띠를 쓸 수 없음(표본 한도 초과)",
                        ),
                        hbs_ui::debug_display::StripError::NonFinite => lang.label(
                            " · Strip unavailable (non-finite number)",
                            " · 띠를 쓸 수 없음(유한한 수가 아님)",
                        ),
                    });
                    None
                }
            }
        };
        out.push(Row {
            label: series.label,
            strip,
        });
    }
    out.extend(console);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::{Nanos, TimeInterval};
    use hbs_station::monitor::MonitorUpdate;
    fn batch(seq: u64, at: u64, clock: ClockName, value: i128) -> Arc<MonitorUpdate> {
        Arc::new(MonitorUpdate {
            session: hbs_station::monitor::MonitorSession::Bench(2),
            sequence: seq,
            clock: Known::Known(ClockName::Engine),
            at: Nanos(at),
            lost: 0,
            device: None,
            issues: Vec::new(),
            console: Vec::new(),
            readings: vec![MonitorReading {
                role: "cooler".into(),
                reading: "speed".into(),
                field: "level".into(),
                value: Some(V::Integer(value)),
                origin: Known::Known(Origin::Measured),
                source: Known::Known(Source::Bench),
                clock: Known::Known(clock),
                interval: Some(TimeInterval {
                    earliest: None,
                    latest: Nanos(at - 2),
                }),
            }],
        })
    }
    #[test]
    fn missing_batch_breaks_the_strip_and_cross_clock_age_stays_unknown() {
        let levels = Levels::from([(
            ("cooler".into(), "speed".into()),
            ReadingInfo {
                level: true,
                verification: "자기 시뮬레이션과 일치".into(),
            },
        )]);
        let mut snap = MonitorSnapshot {
            session: Some(hbs_station::monitor::MonitorSession::Bench(2)),
            missing_batches: 1,
            ..Default::default()
        };
        snap.batches.extend([
            batch(1, 10, ClockName::Engine, 8),
            batch(3, 24, ClockName::Engine, 11),
        ]);
        let built = rows(hbs_ui::UiLanguage::Korean, &snap, &levels);
        assert!(built[0].label.contains("유실된 배치 1"));
        let row = &built[1];
        assert!(
            row.label
                .contains("측정 · 벤치 드라이버 · 자기 시뮬레이션과 일치")
                && row.label.contains("나이 2 ns")
                && row.label.contains("알 수 없음..22 ns")
        );
        assert_eq!(
            row.strip.as_ref().unwrap().samples(),
            &[
                StripSample::Level(8.),
                StripSample::Gap,
                StripSample::Level(11.)
            ]
        );
        snap.batches.push_back(batch(4, 27, ClockName::Device, 22));
        let changed = rows(hbs_ui::UiLanguage::Korean, &snap, &levels);
        assert!(
            changed[1].label.contains("장비 시계") && changed[1].label.contains("나이 알 수 없음")
        );
        assert_eq!(
            &changed[1].strip.as_ref().unwrap().samples()[3..],
            &[StripSample::Gap, StripSample::Level(22.)]
        );
        assert!(
            rows(hbs_ui::UiLanguage::Korean, &snap, &Levels::new())[1]
                .strip
                .is_none()
        );
    }
}
