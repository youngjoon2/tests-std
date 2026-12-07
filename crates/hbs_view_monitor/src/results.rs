//! The manual results of the bench connection (UXR-C4, `ux.md` 7.2 「수동 결과」): the newest
//! first, each with its request, its outcome word and its place in the record, and under a
//! completed read every field it read as the monitor's rows say a value. Made when the station's
//! list changes, never while drawing. A result without a value shows none: no zero and no value
//! of another result stands in its place.
use crate::series::{Levels, clock_interval, known, reading_parts};
use gpui::SharedString;
use hbs_schema::language::StatusWord as W;
use hbs_station::{
    Known,
    monitor::{
        ManualArgument, ManualCompletion, ManualEntry, ManualKind, ManualResults, ManualTarget,
        ValueKind,
    },
};
use hbs_ui::UiLanguage;

/// One row under the manual line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualRow {
    /// The cells, in the readings table's columns: the request, the outcome (the place of a
    /// value) and the record's event; or a field read with its value, origin, source, clock and
    /// interval. `None` is a line of its own.
    pub cells: Option<[SharedString; 6]>,
    /// The row's whole words: its tooltip and what Ctrl+C copies.
    pub label: SharedString,
    /// A field a read read: its second cell is a value, drawn in the code face.
    pub value: bool,
}

/// The rows of `results`; empty without a result.
pub(crate) fn rows(lang: UiLanguage, results: &ManualResults, levels: &Levels) -> Vec<ManualRow> {
    let mut out = Vec::new();
    for entry in results.kept.iter().rev() {
        result_rows(lang, entry, levels, &mut out);
    }
    if results.dropped != 0 {
        let n = results.dropped;
        let label = if n == 1 {
            lang.label(
                "1 earlier manual result · in the record",
                "앞의 수동 결과 1건 · 기록에 있음",
            )
            .to_owned()
        } else {
            hbs_ui::ui_format!(
                lang,
                "{n} earlier manual results · in the record",
                "앞의 수동 결과 {n}건 · 기록에 있음"
            )
        };
        out.push(note(label));
    }
    out
}

fn note(label: String) -> ManualRow {
    ManualRow {
        cells: None,
        label: label.into(),
        value: false,
    }
}

fn result_rows(lang: UiLanguage, entry: &ManualEntry, levels: &Levels, out: &mut Vec<ManualRow>) {
    let (request, result) = (&entry.request, &entry.result);
    let asked = request_text(lang, entry);
    let mut outcome = match &result.outcome {
        Known::Known(v) => hbs_ui::debug_display::manual_outcome_in(lang, v.as_str()),
        Known::Unrecognized(raw) => hbs_ui::debug_display::manual_outcome_in(lang, raw),
    };
    if let Some(detail) = &result.detail {
        outcome.push_str(" · ");
        outcome.push_str(&detail.kind);
        if let Some(text) = &detail.text {
            outcome.push_str(" · ");
            outcome.push_str(text);
        }
    }
    let event = hbs_ui::ui_format!(lang, "Event {}", "사건 {}", result.number);
    out.push(ManualRow {
        label: format!("{asked} · {outcome} · {event} · {}", result.directory).into(),
        cells: Some([
            asked.into(),
            outcome.into(),
            SharedString::default(),
            SharedString::default(),
            SharedString::default(),
            event.into(),
        ]),
        value: false,
    });
    let read = request.kind == Known::Known(ManualKind::Read)
        && result.outcome == Known::Known(ManualCompletion::Done);
    match &result.readings {
        None if read => out.push(note(format!(
            "{} · {}",
            target_text(entry),
            hbs_ui::ui_format!(
                lang,
                "{} (the engine reported no values read)",
                "{}(엔진이 읽은 값을 알리지 않음)",
                W::Unknown.label_with(lang.labels())
            )
        ))),
        None => {}
        Some(readings) if readings.is_empty() => out.push(note(format!(
            "{} · {}",
            target_text(entry),
            lang.label("No fields read", "읽은 필드 없음")
        ))),
        Some(readings) => {
            for r in readings {
                let info = levels.get(&(r.role.clone(), r.reading.clone()));
                let (place, words, value, label) = reading_parts(lang, r, info);
                out.push(ManualRow {
                    label: label.into(),
                    cells: Some([
                        place.into(),
                        value,
                        words.origin.into(),
                        words.source.into(),
                        clock_interval(lang, r).into(),
                        SharedString::default(),
                    ]),
                    value: true,
                });
            }
        }
    }
}

/// `<role>.<member>`, or the endpoint a direct selection names: what the request addressed.
fn target_text(entry: &ManualEntry) -> String {
    let member = &entry.request.member;
    match &entry.request.target {
        ManualTarget::Role(role) => format!("{role}.{member}"),
        ManualTarget::Endpoint {
            device,
            endpoint,
            channel,
            ..
        } => format!("{device}.{endpoint}.{channel}.{member}"),
    }
}

/// `읽기 · cooler.speed`, `동사 · main.set · voltage 12 V`: the request as it was sent.
fn request_text(lang: UiLanguage, entry: &ManualEntry) -> String {
    let kind = known(lang, &entry.request.kind, |kind| match kind {
        ManualKind::Read => lang.label("Read", "읽기"),
        ManualKind::Invoke => lang.label("Verb", "동사"),
    });
    let mut text = format!("{kind} · {}", target_text(entry));
    for (name, value) in &entry.request.args {
        text.push_str(&format!(" · {name} {}", argument_text(value)));
    }
    text
}

/// An argument as the request spelled it: a quantity with its unit, a text in its quotes.
fn argument_text(value: &ManualArgument) -> String {
    let raw = value.value.get();
    let bare = raw
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|inner| value.kind != Some(Known::Known(ValueKind::Text)) && !inner.contains('\\'))
        .unwrap_or(raw);
    match &value.unit {
        Some(unit) => format!("{bare} {unit}"),
        None => bare.to_owned(),
    }
}

#[cfg(test)]
#[path = "../tests/results/mod.rs"]
mod tests;
