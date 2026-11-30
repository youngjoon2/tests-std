//! Package AIC-F (contract 59): the facts the operations give are the values the person's screen
//! shows, and the same path as the person's commands. The app, the conversation's channel and
//! the real operation server are AIC-P's (`crate::aic_p::operated_as`); the lines the tests send
//! and the fragments of the facts they look for are the hand lines of `lines.txt`, and the
//! replay scripts are the hand `*.script` files of this folder.
//!
//! - `facts`: the facts of the look operations, `export_record`, `replay_plan` and a debug run's
//!   halt, each against the screen that shows the same value (acceptance 1, 2).
//! - `same`: an operation and its command give the same reason in the same state (acceptance 4).
//! - `bench`: a bench press of an operation ends with the person's path, its failures too
//!   (acceptance 5); `bench_preflight`'s problems are the panel's warned rows (fix round 1, G5).
//! - `pickers`: `list_profiles` and `list_benches` as the engine reads their files (fix round 1,
//!   G2, G3).
//! - `breakpoints`: `set_breakpoint`'s `stops_at` and the key judgments of `set_breakpoint` and
//!   `replay_plan` (fix round 1, G6, G8).
//! - `views`: `get_record` as the results view shows the record, `list_packs` as the pack
//!   manager lists the packs (fix round 2, H1, H2).
//! - `places`: the places an operation's words name, from an open folder below its project
//!   (review FU3 A-F1, judgment J84).

mod bench;
mod breakpoints;
mod facts;
mod pickers;
mod places;
mod same;
mod views;

use crate::aic_p::Operated;
use hbs_assist::operate::{CardAnswer, CardState, Outcome};
use std::fs;
use std::path::Path;

/// The hand line `name` of `lines.txt`, its `@KEY@` values put in from `values` (each one with
/// its backslashes escaped as in a JSON string).
pub fn hand(name: &str, values: &[(&str, &str)]) -> String {
    let escaped: Vec<(&str, String)> = values
        .iter()
        .map(|(key, value)| (*key, value.replace('\\', "\\\\")))
        .collect();
    let escaped: Vec<(&str, &str)> = escaped.iter().map(|(k, v)| (*k, v.as_str())).collect();
    hand_raw(name, &escaped)
}

/// The hand line `name` of `lines.txt`, its `@KEY@` values put in from `values` as they are (a
/// text value already a JSON string's content: [`json_text`]).
pub fn hand_raw(name: &str, values: &[(&str, &str)]) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/aic_f/lines.txt");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut line = text
        .lines()
        .skip(1)
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no hand line {name}"))
        .to_owned();
    for (key, value) in values {
        line = line.replace(&format!("@{key}@"), value);
    }
    assert!(!line.contains('@'), "a value left out of {name}: {line}");
    line
}

/// A hand replay script of this folder.
pub fn script(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/aic_f")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The text of `value` as a JSON string's content: what the facts hold of a text.
pub fn json_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The card `card` once it no longer checks: ended, or waiting for the person's answer, which
/// it gets when `allow`.
pub async fn settled(o: &mut Operated, card: u64, allow: bool) -> Option<Outcome> {
    o.until(card, |s| {
        matches!(s, CardState::AwaitingApproval | CardState::Ended(_))
    })
    .await;
    if matches!(o.card(card), Some(CardState::AwaitingApproval)) {
        if !allow {
            return None;
        }
        o.answer(card, CardAnswer::Allow);
    }
    Some(o.ended(card).await.0)
}

/// The facts of a performed outcome, as the app wrote them.
pub fn facts(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Performed { facts, .. } => facts.get().to_owned(),
        other => panic!("not performed: {other:?}"),
    }
}

/// The command `id` as the person runs it in the main window (the palette's path).
pub fn command(o: &mut Operated, id: &str) -> Result<(), hbs_shell::ShellError> {
    let shell = o.h.read(|a, _| a.shell().unwrap());
    let result =
        o.h.main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
    o.h.settle();
    result
}

/// The operation `line` is unavailable with the reason the command `id` gives in the same state,
/// both in Korean. Catches an operation judged by a judgment of its own.
pub async fn same_reason(o: &mut Operated, card: u64, line: &str, id: &str) {
    o.send(line);
    let outcome = settled(o, card, false).await;
    let Some(Outcome::Unavailable { reason, .. }) = outcome else {
        panic!("{line}: {outcome:?}");
    };
    let refused = command(o, id);
    let Err(hbs_shell::ShellError::Unavailable {
        reason: line_of, ..
    }) = refused
    else {
        panic!("{id}: {refused:?}");
    };
    assert_eq!(
        reason.ko,
        line_of.text_in(hbs_ui::UiLanguage::Korean),
        "{line} and {id}"
    );
}
