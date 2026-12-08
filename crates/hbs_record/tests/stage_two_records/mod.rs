//! S2-C3 row j1 (`docs/interfaces/hbs_record.md` 16.5): the stage-2 reference record of
//! `demo_fan_limit` and the record variants of part B. Their bytes, the agreement of each line
//! with its typed form in kind and place, the digests the record cites, the place of its
//! refusal, its fold, and that the variants hold every spelling, member and value form of part
//! B.
//!
//! The comparison of every member of the bytes with the typed form is the codec's
//! (S2-N12): this crate reads no JSON. The refusal against the plan fixture is in
//! `hbs_engine`'s `tests/steps`, the one crate that sees both.

use std::collections::BTreeSet;

use hbs_bench::fixtures::{digest_dut_rig_a, digest_sim_rig_a};
use hbs_catalog::fixtures::{
    digest_demo_fan_type, digest_demo_pack, digest_demo_registry, digest_std_pack,
    digest_std_supply,
};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN_LIMIT, TEXT_VARIANTS_B, events_demo_fan_limit, exit_demo_fan_limit,
    line_variants_b, result_demo_fan_limit, run_input_digest_demo_fan_limit,
};
use hbs_record::{
    ActionEvent, ActionOutcome, Event, EventBody, ExitCode, Flow, InputKind, LimitRefusal,
    LineQuantity, LineThrough, LineValue, Mode, PackItem, PackPlace, PreconditionCause, ReadCause,
    RefusalError, RefusedAbout, ResourceOp, ResourceOutcome, ScopeKind, StreamItemLine,
    VerdictNote, exit_code, fold,
};
use hbs_schema::{ClockName, Digest, InconclusiveReason, Source, Value, Verdict};
use hbs_script::fixtures::{digest_demo_fan_limit, document_demo_fan_limit};
use hbs_text::Position;

use crate::support::lines;

/// LF line ends, no carriage return, no BOM, no tab, one final line feed, no empty line.
pub(crate) fn assert_plain_lines(name: &str, text: &str) {
    assert!(!text.starts_with('\u{feff}'), "{name}: BOM");
    assert!(!text.contains('\r'), "{name}: carriage return");
    assert!(!text.contains('\t'), "{name}: tab");
    assert!(text.ends_with('\n'), "{name}: no final line feed");
    assert!(
        lines(text).iter().all(|line| !line.is_empty()),
        "{name}: empty line"
    );
}

/// The `k` of a line of this body (`hbs_record.md` 4.2).
pub(crate) fn kind(body: &EventBody) -> &'static str {
    match body {
        EventBody::Header(_) => "header",
        EventBody::Refused(_) => "refused",
        EventBody::Fault(_) => "fault",
        EventBody::SafePlan(_) => "safe_plan",
        EventBody::Enter(_) => "enter",
        EventBody::Leave(_) => "leave",
        EventBody::Action(_) => "action",
        EventBody::Read(_) => "read",
        EventBody::Wait(_) => "wait",
        EventBody::Verdict(_) => "verdict",
        EventBody::Safe(_) => "safe",
        EventBody::EndState(_) => "end_state",
        EventBody::Tail => "tail",
        EventBody::Subscribe(_) => "subscribe",
        EventBody::Mark(_) => "mark",
        EventBody::Stream(_) => "event",
        EventBody::Let(_) => "let",
        EventBody::Resource(_) => "resource",
        other => panic!("a line kind this test does not know: {other:?}"),
    }
}

/// Each line opens with its kind and its place and closes with the source of a simulated run,
/// as its typed event says; the typed events are numbered from 0 without a gap.
///
/// The member names are the codec's (`hbs_wire`, design 11 rule 5): this test reads the
/// first two values of a line by their places (`{"<kind>","<n>":` split at the quotes: the
/// fourth piece is the kind, the seventh begins with the number) and the last value, never a
/// member name.
pub(crate) fn assert_kinds_and_places(name: &str, written: &[&str], events: &[Event]) {
    assert_eq!(written.len(), events.len(), "{name}: lines");
    for ((line, event), place) in written.iter().zip(events).zip(0u64..) {
        assert_eq!(event.n, place, "{name}: typed line {place}");
        assert_eq!(event.source, Source::Simulated, "{name}: line {place}");
        let pieces: Vec<&str> = line.split('"').collect();
        assert_eq!(
            pieces.get(3).copied(),
            Some(kind(&event.body)),
            "{name}: kind of line {place}"
        );
        let number = pieces.get(6).map(|piece| {
            piece
                .trim_start_matches(':')
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or_default()
        });
        assert_eq!(
            number,
            Some(place.to_string().as_str()),
            "{name}: place of line {place}"
        );
        assert!(
            line.ends_with("\"simulated\"}"),
            "{name}: line {place} does not end with its source"
        );
    }
}

/// Every `sha256:` digest a text holds, in order.
pub(crate) fn cited(text: &str) -> Vec<&str> {
    let prefix = "sha256:";
    text.match_indices(prefix)
        .map(|(at, _)| {
            text.get(at..at + prefix.len() + 64)
                .unwrap_or_else(|| panic!("a digest is cut at byte {at}"))
        })
        .collect()
}

#[test]
fn the_demo_fan_limit_record_is_three_lines_that_fold_to_a_refused_run() {
    assert_plain_lines("demo_fan_limit", TEXT_RUN_DEMO_FAN_LIMIT);
    let events = events_demo_fan_limit();
    assert_kinds_and_places("demo_fan_limit", &lines(TEXT_RUN_DEMO_FAN_LIMIT), &events);
    let kinds: Vec<&str> = events.iter().map(|event| kind(&event.body)).collect();
    assert_eq!(kinds, ["header", "refused", "tail"]);
    // The stage-1 fold already folds this record: the header members of part B and the
    // pack-unit quantity of the refusal change nothing (`hbs_record.md` 6.4).
    assert_eq!(fold(&events), Ok(result_demo_fan_limit()));
    assert_eq!(exit_code(&result_demo_fan_limit()), exit_demo_fan_limit());
    assert_eq!(exit_demo_fan_limit(), ExitCode::Errored);
}

#[test]
fn the_demo_fan_limit_record_cites_exactly_its_inputs_its_registry_and_its_packs() {
    let mut expected: Vec<Digest> = vec![
        digest_demo_fan_limit(),
        digest_dut_rig_a(),
        digest_sim_rig_a(),
        digest_demo_registry(),
        run_input_digest_demo_fan_limit(),
        digest_demo_fan_type(),
        digest_std_supply(),
        digest_demo_pack(),
        digest_std_pack(),
    ];
    expected.sort_by(|left, right| left.as_str().cmp(right.as_str()));
    let mut found = cited(TEXT_RUN_DEMO_FAN_LIMIT);
    found.sort_unstable();
    found.dedup();
    let expected: Vec<&str> = expected.iter().map(Digest::as_str).collect();
    assert_eq!(found, expected);

    let events = events_demo_fan_limit();
    let EventBody::Header(header) = &events[0].body else {
        panic!("the first line is not the header");
    };
    assert_eq!(header.dut.name.as_str(), "rig_a");
    assert_eq!(header.dut.input, digest_dut_rig_a());
    assert_eq!(header.sim_model, Some(digest_sim_rig_a()));
    assert_eq!(header.registry, digest_demo_registry());
    assert_eq!(header.input_digest, run_input_digest_demo_fan_limit());
    // `hbs_cli.md` 20.8: test, profile, model, then the type files the simulator would be
    // given, one per role of the profile in its order (`cooler` of the pack, `main` of std).
    let inputs: Vec<(InputKind, Digest)> = header
        .inputs
        .iter()
        .map(|input| (input.kind, input.input.clone()))
        .collect();
    assert_eq!(
        inputs,
        [
            (InputKind::Test, digest_demo_fan_limit()),
            (InputKind::Dut, digest_dut_rig_a()),
            (InputKind::Sim, digest_sim_rig_a()),
            (InputKind::Type, digest_demo_fan_type()),
            (InputKind::Type, digest_std_supply()),
        ]
    );
    // The selected packs by (id, version); the states of `demo-pack.md` 3.7 (the std pack
    // verified since the contract change S3-CS, and no item of the user place, which the run
    // read and found empty).
    let packs: Vec<String> = header
        .packs
        .iter()
        .map(|item| match item {
            PackItem::Pack(pack) => format!(
                "{} {} {} {}",
                pack.id.as_str(),
                pack.version,
                pack.digest.as_str(),
                pack.state
            ),
            PackItem::NotRead { place } => format!("{} not_read", place.as_str()),
        })
        .collect();
    assert_eq!(
        packs,
        [
            format!("demo 0.1.0 {} not_enabled", digest_demo_pack().as_str()),
            format!("std 0.3.0 {} product", digest_std_pack().as_str()),
        ]
    );
    let units: Vec<(&str, &str, &str)> = header
        .units
        .iter()
        .map(|unit| {
            (
                unit.pack.as_str(),
                unit.unit.symbol.as_str(),
                unit.unit.dimension.as_str(),
            )
        })
        .collect();
    assert_eq!(units, [("demo", "rpm", "demo.rotation")]);
    assert!(header.selection.is_empty());
    assert!(header.images.is_empty());
    assert_eq!(header.tool.version, "*");
    assert_eq!(header.run, "*");
    assert_eq!(header.started_utc, "*");
    assert!(header.inputs.iter().all(|input| input.path == "*"));
}

#[test]
fn the_refusal_of_demo_fan_limit_stands_at_the_speed_of_line_5() {
    let events = events_demo_fan_limit();
    let EventBody::Refused(refused) = &events[1].body else {
        panic!("the second line is not the refusal");
    };
    let [diagnostic] = refused.diagnostics.as_slice() else {
        panic!("one refusing diagnostic: {refused:?}");
    };
    let document = document_demo_fan_limit();
    assert_eq!(
        document
            .as_str()
            .get(diagnostic.range.start..diagnostic.range.end),
        Some("3500rpm")
    );
    assert_eq!(
        document.position(diagnostic.range.start),
        Some(Position {
            line: 5,
            column: 26
        })
    );
    assert_eq!(
        diagnostic.position,
        Position {
            line: 5,
            column: 26
        }
    );
    let Some(note) = &diagnostic.exceeded else {
        panic!("the refusal names no limit");
    };
    // Both quantities are in the pack's unit, which the header declares, so a reader that
    // builds the table from the header reads them as known quantities.
    for quantity in [&note.bound, &note.got] {
        let LineQuantity::Known(quantity) = quantity else {
            panic!("a quantity of the refusal is not known: {quantity:?}");
        };
        assert_eq!(quantity.unit.symbol, "rpm");
    }
    // The bytes hold the same range; the member names around it are the codec's to check
    // (S2-N12).
    assert!(TEXT_RUN_DEMO_FAN_LIMIT.contains("[176,183]"));
}

#[test]
fn variants_b_has_its_version_line_and_one_line_per_typed_variant() {
    assert_plain_lines("variants.lines of part B", TEXT_VARIANTS_B);
    let all = lines(TEXT_VARIANTS_B);
    assert_eq!(all[0], "hbs-lines 1 record");
    assert_kinds_and_places("variants.lines of part B", &all[1..], &line_variants_b());
    assert_eq!(line_variants_b().len(), 57);
}

/// The kinds of `as` a value of a line can carry, by the value it holds.
fn value_kind(value: &LineValue) -> &'static str {
    match value {
        LineValue::Known(Value::Quantity(_)) => "quantity",
        LineValue::Known(Value::Word(_)) => "word",
        LineValue::Known(Value::Text(_)) => "text",
        LineValue::Known(Value::Int(_)) => "int",
        LineValue::Known(Value::Bool(_)) => "bool",
        LineValue::Known(Value::Bytes(_)) => "bytes",
        LineValue::Known(Value::Address(_)) => "address",
        LineValue::Known(Value::Path(_)) => "path",
        LineValue::Known(Value::Role(_)) => "role",
        LineValue::Known(other) => panic!("a value without a record spelling: {other:?}"),
        LineValue::UnknownUnit(_) => "unknown unit",
        LineValue::UnknownUnitValue { .. } => "unknown unit value",
        LineValue::Secret(_) => "secret marker",
    }
}

fn args_of(action: &ActionEvent) -> impl Iterator<Item = &LineValue> {
    action.args.iter().map(|(_, value)| value)
}

/// Every spelling, member and value form of part B (`hbs_record.md` 4.2, 4.3, 4.5) is held by
/// at least one variant, so that the codec of S2-N12 reads and writes each one against a hand
/// form. A variant dropped or turned into another spelling fails here.
#[test]
fn variants_b_hold_every_spelling_member_and_value_form_of_part_b() {
    let mut found: BTreeSet<String> = BTreeSet::new();
    let mut see = |what: String| {
        found.insert(what);
    };
    for event in line_variants_b() {
        match &event.body {
            EventBody::Header(header) => {
                for input in &header.inputs {
                    see(format!("input {}", input.kind.as_str()));
                }
                for item in &header.packs {
                    match item {
                        PackItem::Pack(_) => see("pack".to_owned()),
                        PackItem::NotRead { place } => {
                            see(format!("not read {}", place.as_str()));
                        }
                    }
                }
                if !header.units.is_empty() {
                    see("units".to_owned());
                }
                if !header.selection.tests.is_empty() {
                    see("selection tests".to_owned());
                }
                if !header.selection.tags.is_empty() {
                    see("selection tags".to_owned());
                }
                if !header.images.is_empty() {
                    see("images".to_owned());
                }
            }
            EventBody::Enter(enter) => {
                see(format!("enter {}", enter.scope.as_str()));
                if enter.title.is_none() {
                    see(format!("untitled {}", enter.scope.as_str()));
                }
                if let Some(iter) = &enter.iter {
                    see(format!("iter count {}", iter.count.is_some()));
                    for (_, value) in &iter.vars {
                        see(format!("value {}", value_kind(value)));
                    }
                }
            }
            EventBody::Leave(leave) => {
                see(format!("leave {}", leave.scope.as_str()));
                see(format!("flow {}", leave.flow.as_str()));
                if let Some(reason) = leave.reason {
                    see(format!("reason {}", reason.as_str()));
                }
            }
            EventBody::Action(action) => {
                if action.engine_release {
                    see("action release".to_owned());
                }
                for value in args_of(action) {
                    see(format!("value {}", value_kind(value)));
                }
                if let ActionOutcome::Refused(RefusalError::PreconditionUnverified {
                    cause, ..
                }) = &action.outcome
                {
                    see(format!("precondition {}", cause.as_str()));
                }
                if let ActionOutcome::Refused(RefusalError::LimitRefused(refusals)) =
                    &action.outcome
                {
                    for refusal in refusals {
                        if let LimitRefusal::AboveMax(note) = refusal
                            && matches!(note.bound, LineQuantity::UnknownUnit(_))
                            && matches!(note.got, LineQuantity::UnknownUnit(_))
                        {
                            see("limit in an unknown unit".to_owned());
                        }
                    }
                }
            }
            EventBody::Read(read) => {
                see(format!("cause {}", read.cause.as_str()));
                for (_, value) in &read.args {
                    see(format!("value {}", value_kind(value)));
                }
                for value in &read.values {
                    see(format!("value {}", value_kind(&value.value)));
                }
            }
            EventBody::Wait(wait) => {
                if wait.until_met && wait.late.is_none() {
                    see("wait until met".to_owned());
                }
            }
            EventBody::Verdict(verdict) => {
                see(format!("mode {}", verdict.mode.as_str()));
                if verdict.hold.is_some() {
                    see("hold".to_owned());
                }
                if verdict.through.is_some() {
                    see("through".to_owned());
                }
                for note in &verdict.notes {
                    see(format!("note {}", note.as_str()));
                }
                if let Some(value) = &verdict.value {
                    see(format!("value {}", value_kind(value)));
                }
                if verdict.mode == Mode::Let
                    && verdict.verdict == Verdict::Inconclusive(InconclusiveReason::ObservationGap)
                {
                    see("let inconclusive".to_owned());
                }
            }
            EventBody::Subscribe(subscribe) => {
                see(format!("subscribe {}", subscribe.outcome.as_str()));
            }
            EventBody::Mark(mark) => {
                see(format!(
                    "mark {} {}",
                    mark.outcome.as_str(),
                    mark.mark_seq.is_some()
                ));
            }
            EventBody::Stream(stream) => {
                if stream.items.is_empty() {
                    see("event without items".to_owned());
                }
                for item in &stream.items {
                    match item {
                        StreamItemLine::Raw(_) => see("raw item".to_owned()),
                        StreamItemLine::Understood { t, data, .. } => {
                            if t.earliest.is_none() {
                                see("item without an earlier bound".to_owned());
                            }
                            for (_, value) in data {
                                see(format!("value {}", value_kind(value)));
                            }
                        }
                    }
                }
                match &stream.through {
                    Some(LineThrough::Understood {
                        clock: ClockName::Virtual,
                        ..
                    }) => see("through on the run clock".to_owned()),
                    Some(LineThrough::Understood { .. }) => {
                        see("through on another clock".to_owned());
                    }
                    Some(LineThrough::Raw { clock, .. }) => {
                        // The clock of a watermark the host did not hand on is kept as text;
                        // here it is one no label spells.
                        assert_eq!(ClockName::parse(clock), None, "{clock}");
                        see("through the host did not hand on".to_owned());
                    }
                    None => see("event without through".to_owned()),
                }
            }
            EventBody::Let(binding) => {
                see(format!("value {}", value_kind(&binding.value)));
                match &binding.evidence {
                    Some(evidence) if evidence.earliest.is_none() => {
                        see("let evidence without an earlier bound".to_owned());
                    }
                    Some(_) => see("let evidence".to_owned()),
                    None => see("let without evidence".to_owned()),
                }
            }
            EventBody::Resource(resource) => {
                see(format!(
                    "resource {} {}",
                    resource.op.as_str(),
                    resource.outcome.as_str()
                ));
                if resource.engine_release && resource.step.is_none() {
                    see("resource release".to_owned());
                }
            }
            EventBody::Refused(refused) => {
                for diagnostic in &refused.diagnostics {
                    match &diagnostic.about {
                        Some(RefusedAbout::Profile(_)) if diagnostic.exceeded.is_some() => {
                            see("refused limit of a profile".to_owned());
                        }
                        Some(RefusedAbout::Profile(_)) => see("refused profile".to_owned()),
                        Some(RefusedAbout::SafeOrder { .. }) => {
                            see("refused safe_order".to_owned())
                        }
                        Some(RefusedAbout::File(_)) => see("refused file".to_owned()),
                        None => see("refused without data".to_owned()),
                    }
                }
            }
            other => panic!("a variant of part B of another kind: {other:?}"),
        }
    }
    let mut expected: Vec<String> = Vec::new();
    for kind in [
        InputKind::Import,
        InputKind::Procedure,
        InputKind::ListedDut,
    ] {
        expected.push(format!("input {}", kind.as_str()));
    }
    for place in [PackPlace::Product, PackPlace::User, PackPlace::Project] {
        expected.push(format!("not read {}", place.as_str()));
    }
    for scope in [
        ScopeKind::FileSetup,
        ScopeKind::FileTeardown,
        ScopeKind::Step,
        ScopeKind::Call,
        ScopeKind::Iteration,
    ] {
        expected.push(format!("enter {}", scope.as_str()));
    }
    for scope in [
        ScopeKind::FileSetup,
        ScopeKind::FileTeardown,
        ScopeKind::Step,
        ScopeKind::Call,
        ScopeKind::Iteration,
        ScopeKind::Test,
    ] {
        expected.push(format!("leave {}", scope.as_str()));
    }
    for flow in [Flow::StoppedOnWatch, Flow::Skipped, Flow::FileSetupFailed] {
        expected.push(format!("flow {}", flow.as_str()));
    }
    for cause in [ReadCause::Watch, ReadCause::Let, ReadCause::WaitUntil] {
        expected.push(format!("cause {}", cause.as_str()));
    }
    for mode in [
        Mode::Never,
        Mode::WatchAlways,
        Mode::WatchNever,
        Mode::Let,
        Mode::WaitUntil,
    ] {
        expected.push(format!("mode {}", mode.as_str()));
    }
    expected.push(format!(
        "note {}",
        VerdictNote::StimulusUnconfirmed.as_str()
    ));
    // The cause the fix round of package S2-C3 added (F8).
    expected.push(format!(
        "precondition {}",
        PreconditionCause::ReadRefused.as_str()
    ));
    for op in [ResourceOp::Start, ResourceOp::Stop, ResourceOp::Attach] {
        expected.push(format!(
            "resource {} {}",
            op.as_str(),
            ResourceOutcome::Done.as_str()
        ));
    }
    for (op, outcome) in [
        (ResourceOp::Stop, ResourceOutcome::NotStarted),
        (ResourceOp::Start, ResourceOutcome::Failed),
    ] {
        expected.push(format!("resource {} {}", op.as_str(), outcome.as_str()));
    }
    for value in [
        "text",
        "int",
        "bool",
        "bytes",
        "address",
        "path",
        "role",
        "unknown unit",
    ] {
        expected.push(format!("value {value}"));
    }
    for what in [
        "pack",
        "units",
        "selection tests",
        "selection tags",
        "images",
        "untitled file_setup",
        "untitled step",
        "iter count true",
        "iter count false",
        "reason not_applicable",
        "reason feature_missing",
        "action release",
        "limit in an unknown unit",
        "wait until met",
        "hold",
        "through",
        "let inconclusive",
        "subscribe done",
        "subscribe adapter_rejected",
        "subscribe not_sent",
        "mark done true",
        "mark unknown false",
        "event without items",
        "raw item",
        "item without an earlier bound",
        "through on the run clock",
        "through on another clock",
        "event without through",
        "through the host did not hand on",
        "let evidence",
        "let evidence without an earlier bound",
        "let without evidence",
        "resource release",
        // The data of a refusing diagnostic the fix round of package S2-C3 added (C3).
        "refused limit of a profile",
        "refused safe_order",
        "refused file",
    ] {
        expected.push(what.to_owned());
    }
    let missing: Vec<&String> = expected
        .iter()
        .filter(|what| !found.contains(*what))
        .collect();
    assert!(missing.is_empty(), "no variant holds: {missing:?}");
    // The bytes hold the seven spellings of `as` (`hbs_record.md` 4.5). `as` is the last
    // member of a value, so each spelling stands before the brace that closes the value; no
    // other member of these lines ends a value with one of these words.
    for spelling in ["text", "int", "bool", "bytes", "address", "path", "role"] {
        assert!(
            TEXT_VARIANTS_B.contains(&format!("\"{spelling}\"}}")),
            "`as` {spelling}"
        );
    }
}
