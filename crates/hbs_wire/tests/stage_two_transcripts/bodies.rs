//! The codec of bundles A and B against the stage-2 reference transcripts (annex C 3.2.4;
//! `hbs_wire.md` 20.10, 21.3, 22): every `params`, `result` and `error` of every session, of the
//! re-issued sessions `a_<id>` and of the bundle-B `variants.lines` is read into its struct and
//! written back; the whole line, rebuilt from the written body and the envelope keys in sorted
//! order, is the line of the file byte for byte. The lines with a member this version does not
//! know are listed with their paths and are not written back as themselves (`stream_faults`
//! line 44, `variants.lines` lines 34, 35 and 41). The request of a method outside every
//! bundle (`fixture.no_such_method` of `a_sim_faults`) has no struct. The ratings of every open
//! reply are read with the unit table of the session, and the transcript mask leaves every line
//! as it is.

use super::data::{self, HEADER, HEADER_VARIANTS, Msg};
use crate::support::{File, lines, raw};
use hbs_record::PackUnit;
use hbs_schema::fixtures::{decimal, type_name};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, UnitDecl, UnitTable};
use hbs_wire::device::{
    Body, Close, Credit, DataValue, DeviceOpen, DeviceOpened, Empty, ErrorObject, Event, EventItem,
    Initialize, Initialized, Invoke, Invoked, Log, LogLevel, Mark, Marked, SafeDone, SafePlan,
    SafePlanStored, SimAdvance, SimAdvanced, Subscribe, Subscribed, Through, ValueKind,
    mask_transcript_line, ratings_from_wire,
};
use hbs_wire::record::pack_unit_table;
use hbs_wire::{Known, RawJson, Received};
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::fmt::Debug;

/// The body decoded, written back, and decoded again: the second reading is the first value
/// with no unknown member. Gives the written text and the unknown members of the first reading.
fn again<T: Body + PartialEq + Debug>(context: &str, body: &RawValue) -> (String, Vec<String>) {
    let received = match T::decode(body) {
        Ok(received) => received,
        Err(error) => panic!("{context}: {error:?}: {}", body.get()),
    };
    let written = match received.value.encode() {
        Ok(written) => written,
        Err(error) => panic!("{context}: {error:?}"),
    };
    assert_eq!(
        T::decode(&written),
        Ok(Received {
            value: received.value,
            unknown_fields: Vec::new(),
        }),
        "{context}: decode(encode(x)) == x"
    );
    (written.get().to_owned(), received.unknown_fields)
}

/// The struct of a body: the method of a request or a notification picks its `params`, the
/// method of the request a reply answers picks its `result`; `error` is the error object of any
/// method. `None` for a method outside bundles A and B.
fn written(
    context: &str,
    method: &str,
    member: &str,
    body: &RawValue,
) -> Option<(String, Vec<String>)> {
    let c = context;
    Some(match (member, method) {
        ("error", _) => again::<ErrorObject>(c, body),
        ("params", "initialize") => again::<Initialize>(c, body),
        ("result", "initialize") => again::<Initialized>(c, body),
        ("params", "device.open") => again::<DeviceOpen>(c, body),
        ("result", "device.open") => again::<DeviceOpened>(c, body),
        ("params", "device.safe_plan") => again::<SafePlan>(c, body),
        ("result", "device.safe_plan") => again::<SafePlanStored>(c, body),
        ("params", "device.invoke") => again::<Invoke>(c, body),
        ("result", "device.invoke") => again::<Invoked>(c, body),
        ("params", "device.safe") => again::<hbs_wire::device::Safe>(c, body),
        ("result", "device.safe") => again::<SafeDone>(c, body),
        ("params", "device.close") => again::<Close>(c, body),
        ("result", "device.close" | "shutdown") | ("params", "shutdown") => again::<Empty>(c, body),
        ("params", "sim.advance") => again::<SimAdvance>(c, body),
        ("result", "sim.advance") => again::<SimAdvanced>(c, body),
        ("params", "device.subscribe") => again::<Subscribe>(c, body),
        ("result", "device.subscribe") => again::<Subscribed>(c, body),
        ("params", "device.mark") => again::<Mark>(c, body),
        ("result", "device.mark") => again::<Marked>(c, body),
        ("params", "device.credit") => again::<Credit>(c, body),
        ("params", "device.event") => again::<Event>(c, body),
        ("params", "log") => again::<Log>(c, body),
        _ => return None,
    })
}

/// One line rebuilt around its written body: `{`, the envelope keys in sorted order with their
/// received text, the body in place of its received text, `}`.
fn rebuilt(envelope: &BTreeMap<String, Box<RawValue>>, member: &str, body: &str) -> String {
    let members: Vec<String> = envelope
        .iter()
        .map(|(key, value)| {
            let text = if key == member { body } else { value.get() };
            format!("\"{key}\":{text}")
        })
        .collect();
    format!("{{{}}}", members.join(","))
}

/// One message line of a file: its number, the line, and the line rebuilt with its written
/// body with the unknown members of the body (`None` for a body without a struct).
struct Rewritten {
    number: usize,
    line: &'static str,
    method: String,
    again: Option<(String, Vec<String>)>,
}

fn rewrite(file: &File, header: &str) -> Vec<Rewritten> {
    let all = lines(file);
    assert_eq!(all[0], header, "{}: format line", file.name);
    let mut request = String::new();
    let mut out = Vec::new();
    for (index, line) in all.iter().enumerate().skip(1) {
        let number = index + 1;
        let context = format!("{} line {number}", file.name);
        let Some(json) = line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")) else {
            continue;
        };
        let envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
            Ok(envelope) => envelope,
            Err(error) => panic!("{context}: {error}"),
        };
        let method = match envelope.get("method") {
            Some(name) => match serde_json::from_str::<String>(name.get()) {
                Ok(name) => name,
                Err(error) => panic!("{context}: {error}"),
            },
            None => request.clone(),
        };
        if envelope.contains_key("id") && envelope.contains_key("method") {
            request = method.clone();
        }
        let member = ["params", "result", "error"]
            .into_iter()
            .find(|member| envelope.contains_key(*member));
        let Some(member) = member else {
            panic!("{context}: no body");
        };
        let again = envelope.get(member).and_then(|body| {
            written(&context, &method, member, body)
                .map(|(body, unknown)| (rebuilt(&envelope, member, &body), unknown))
        });
        out.push(Rewritten {
            number,
            line: json,
            method,
            again,
        });
    }
    out
}

/// Every line of a file read and written back as itself, but for the lines `unknown` names with
/// their unknown members, and the lines without a struct `outside` names by method.
fn round_trips(file: &File, header: &str, unknown: &[(usize, &[&str])], outside: &[&str]) -> usize {
    let mut bodies = 0;
    let mut listed = 0;
    for line in rewrite(file, header) {
        let context = format!("{} line {}", file.name, line.number);
        let Some((written, found)) = &line.again else {
            assert!(
                outside.contains(&line.method.as_str()),
                "{context}: no struct for {}",
                line.method
            );
            continue;
        };
        bodies += 1;
        match unknown.iter().find(|(number, _)| *number == line.number) {
            Some((_, members)) => {
                listed += 1;
                assert_eq!(found, members, "{context}: unknown members");
                assert_ne!(written, line.line, "{context}: written without them");
            }
            None => {
                assert_eq!(found, &Vec::<String>::new(), "{context}");
                assert_eq!(written, line.line, "{context}: written back");
            }
        }
    }
    assert_eq!(listed, unknown.len(), "{}: listed lines", file.name);
    bodies
}

/// Catches: a member of a bundle-B body read into the wrong field or not read, one written in
/// another order or spelling, an unknown member that is dropped without being named, and an
/// unknown spelling of `clock`, `origin`, `level` or `as` replaced by a known one.
#[test]
fn every_stage_two_session_body_is_read_and_written_back_to_the_same_bytes() {
    let mut bodies = 0;
    for session in data::sessions() {
        let unknown: &[(usize, &[&str])] = if session.file.name == "stream_faults" {
            &[(44, &["items.0.note"])]
        } else {
            &[]
        };
        bodies += round_trips(&session.file, HEADER, unknown, &[]);
    }
    assert!(bodies > 400, "{bodies} bodies");
}

/// Catches: the same slips on the shapes no session holds, and a line with an unknown member
/// written back as if it had none.
#[test]
fn every_bundle_b_variant_is_read_and_written_back_but_the_three_with_unknown_members() {
    let unknown: [(usize, &[&str]); 3] = [
        (34, &["items.0.quality"]),
        (35, &["items.0.data.text.lang", "dropped"]),
        (41, &["source"]),
    ];
    let bodies = round_trips(&data::variants(), HEADER_VARIANTS, &unknown, &[]);
    assert_eq!(bodies, 40);
}

/// Catches: a re-issued session body that the codec does not read as stage 1 wrote it (bundle A
/// is frozen), and a body given to the method outside every bundle.
#[test]
fn every_reissued_session_body_is_read_and_written_back_to_the_same_bytes() {
    for (name, text, count) in crate::reissues::reissued_sessions() {
        let file = File {
            name,
            text,
            lines: count,
        };
        let outside: &[&str] = if name == "a_sim_faults" {
            &["fixture.no_such_method"]
        } else {
            &[]
        };
        round_trips(&file, HEADER, &[], outside);
    }
}

/// The body of line `number` of a file, as the JSON text of `member`.
fn body_at(file: &File, number: usize, member: &str) -> Box<RawValue> {
    let line = lines(file)[number - 1];
    let Some(json) = line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")) else {
        panic!("{} line {number}: no message", file.name);
    };
    let envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
        Ok(envelope) => envelope,
        Err(error) => panic!("{error}"),
    };
    match envelope.get(member) {
        Some(body) => raw(body.get()),
        None => panic!("{} line {number}: no {member}", file.name),
    }
}

fn decoded<T: Body>(file: &File, number: usize, member: &str) -> Received<T> {
    match T::decode(&body_at(file, number, member)) {
        Ok(received) => received,
        Err(error) => panic!("{} line {number}: {error:?}", file.name),
    }
}

fn at(earliest: Option<u64>, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: earliest.map(Nanos),
        latest: Nanos(latest),
    }
}

fn text_value(text: &str) -> DataValue {
    let json = match serde_json::to_string(text) {
        Ok(json) => json,
        Err(error) => panic!("{error}"),
    };
    DataValue {
        value: RawJson::new(raw(&json)),
        unit: None,
        kind: Some(Known::Known(ValueKind::Text)),
    }
}

/// A few variant lines decoded into hand-written values, so that a codec that reads a member
/// into the wrong field fails here and not only in a byte comparison.
/// Catches: `through_ns` read as `seq`, the message clock taken for the item clock, an item's
/// origin or clock replaced, the order of the data fields lost, `channel` made up.
#[test]
fn variant_bodies_read_into_their_hand_written_values() {
    let file = data::variants();
    let subscribe: Received<Subscribe> = decoded(&file, 11, "params");
    assert_eq!(
        subscribe.value,
        Subscribe {
            device: "d3".to_owned(),
            endpoint: "twin".to_owned(),
            stream: "line".to_owned(),
            channel: None,
            credit: 1,
        }
    );
    let marked: Received<Marked> = decoded(&file, 19, "result");
    assert_eq!(
        marked.value,
        Marked {
            mark_seq: 7,
            t: at(None, 1500),
            clock: Known::Known(ClockName::Adapter),
        }
    );
    let wall: Received<Marked> = decoded(&file, 22, "result");
    assert_eq!(wall.value.clock, Known::Unrecognized("wall".to_owned()));
    let credit: Received<Credit> = decoded(&file, 25, "params");
    assert_eq!(
        credit.value,
        Credit {
            subscription: "frames-7".to_owned(),
            credit: 3,
        }
    );
    let watermark: Received<Event> = decoded(&file, 26, "params");
    assert_eq!(
        watermark.value,
        Event {
            subscription: "u1".to_owned(),
            seq: 2,
            items: Vec::new(),
            through: Some(Through {
                ns: 2000,
                clock: Known::Known(ClockName::Virtual),
            }),
        }
    );
    let nothing: Received<Event> = decoded(&file, 27, "params");
    assert_eq!(nothing.value.through, None);
    let item: Received<Event> = decoded(&file, 28, "params");
    assert_eq!(
        item.value.items,
        [EventItem {
            t: at(None, 1500),
            clock: Known::Known(ClockName::Device),
            origin: Known::Known(Origin::CommandedUnconfirmed),
            data: vec![("text".to_owned(), text_value("ready"))],
        }]
    );
    let two: Received<Event> = decoded(&file, 30, "params");
    let fields: Vec<(&str, Option<&str>)> = two.value.items[0]
        .data
        .iter()
        .map(|(name, value)| (name.as_str(), value.unit.as_deref()))
        .collect();
    assert_eq!(fields, [("code", None), ("supply", Some("V"))]);
    assert_eq!(two.value.items[1].data[0].1.kind, None);
    let estimated: Received<Event> = decoded(&file, 31, "params");
    assert_eq!(
        estimated.value.items[2].origin,
        Known::Unrecognized("estimated".to_owned())
    );
    let float: Received<Event> = decoded(&file, 33, "params");
    assert_eq!(
        float.value.items[0].data[0].1.kind,
        Some(Known::Unrecognized("float".to_owned()))
    );
    assert_eq!(
        float.value.through.map(|through| through.clock),
        Some(Known::Unrecognized("wall".to_owned()))
    );
    let trace: Received<Log> = decoded(&file, 40, "params");
    assert_eq!(trace.value.level, Known::Unrecognized("trace".to_owned()));
    let debug: Received<Log> = decoded(&file, 39, "params");
    assert_eq!(debug.value.level, Known::Known(LogLevel::Debug));
    assert_eq!(debug.value.text, "twin debug message");
    let args: Received<Invoke> = decoded(&file, 8, "params");
    let kinds: Vec<(&str, Option<Known<ValueKind>>)> = args
        .value
        .args
        .iter()
        .map(|(name, arg)| (name.as_str(), arg.value().and_then(|arg| arg.kind.clone())))
        .collect();
    assert_eq!(
        kinds,
        [
            ("addr", Some(Known::Known(ValueKind::Address))),
            ("value", Some(Known::Known(ValueKind::Int))),
            ("data", Some(Known::Known(ValueKind::Bytes))),
            ("text", Some(Known::Known(ValueKind::Text))),
            ("role", Some(Known::Known(ValueKind::Role))),
            ("ratio", Some(Known::Unrecognized("float".to_owned()))),
        ]
    );
    let load: Received<Invoke> = decoded(&file, 6, "params");
    let load = crate::bundle_b::argument(&load.value, 1);
    assert_eq!(load.value.get(), "true");
    assert_eq!(load.kind, Some(Known::Known(ValueKind::Bool)));
}

/// The unit table of a run on the demo project: the product table with the demo pack's `rpm`
/// (the units input of `demo_fan`, `hbs_wire.md` 20.1).
fn demo_units() -> UnitTable {
    pack_unit_table(&[PackUnit {
        pack: type_name("demo"),
        unit: UnitDecl {
            symbol: "rpm".to_owned(),
            dimension: "demo.rotation".to_owned(),
            factor: decimal(1, 0),
        },
    }])
    .0
}

/// A quantity of a `ratings` element as the file spells it: its number text and its symbol.
type PlainQuantity = (String, String);

/// The ratings of one `ratings` content as the file spells them, read as plain JSON and not by
/// the codec under test: `(kind, min, max)` of each element of `items`, in file order.
fn plain_ratings(
    context: &str,
    ratings: &serde_json::Value,
) -> Vec<(String, Option<PlainQuantity>, PlainQuantity)> {
    let text = |value: &serde_json::Value, key: &str| match value
        .get(key)
        .and_then(serde_json::Value::as_str)
    {
        Some(text) => text.to_owned(),
        None => panic!("{context}: no text {key} in {value}"),
    };
    let quantity = |value: &serde_json::Value| (text(value, "value"), text(value, "unit"));
    let Some(items) = ratings.get("items") else {
        return Vec::new();
    };
    let Some(items) = items.as_array() else {
        panic!("{context}: items is no array: {items}");
    };
    items
        .iter()
        .map(|item| {
            let Some(max) = item.get("max") else {
                panic!("{context}: no max in {item}");
            };
            (
                text(item, "kind"),
                item.get("min").map(quantity),
                quantity(max),
            )
        })
        .collect()
}

/// The ratings of every open reply of every session and variant line, read with the unit
/// table of its run, are the elements the file spells, one for one and in file order, each
/// quantity in the unit the table gives its symbol; the variant with members
/// `ratings_from_wire` does not know names them by their path from `ratings` (line 5:
/// `items.0.quality`, `source`).
/// Catches: a rating dropped, added or read in another order, a kind, a number or a symbol read
/// as another, `min` and `max` swapped, a missing `min` read as one, a quantity in a unit other
/// than the table's for its symbol, a pack unit read with the product table, unknown members of
/// the content dropped or reported with another path.
#[test]
fn the_ratings_of_every_open_reply_are_read_with_the_unit_table_of_the_run() {
    let mut read = 0;
    let mut all = Vec::new();
    for session in data::sessions() {
        let units = if session.file.name == "demo_fan" {
            demo_units()
        } else {
            UnitTable::product()
        };
        all.push((session.file, HEADER, units));
    }
    all.push((data::variants(), HEADER_VARIANTS, demo_units()));
    for (file, header, units) in all {
        let lines = data::read(&file, header);
        let mut last = String::new();
        for line in lines {
            match &line.msg {
                Msg::Request { method, .. } => last = method.clone(),
                Msg::Reply { body, .. }
                    if last == "device.open" && body.get("result").is_some() =>
                {
                    let opened: Received<DeviceOpened> = decoded(&file, line.number, "result");
                    for (index, endpoint) in opened.value.endpoints.iter().enumerate() {
                        let ratings = match ratings_from_wire(&endpoint.ratings, &units) {
                            Ok(ratings) => ratings,
                            Err(error) => panic!("{}: {error:?}", line.context),
                        };
                        let expected: &[&str] = if file.name == "variants_b" && line.number == 5 {
                            &["items.0.quality", "source"]
                        } else {
                            &[]
                        };
                        assert_eq!(ratings.unknown_fields, expected, "{}", line.context);
                        let plain = &body["result"]["endpoints"][index]["ratings"];
                        let spelled = |quantity: &hbs_schema::Quantity| {
                            assert_eq!(
                                units.lookup(&quantity.unit.symbol),
                                Some(&quantity.unit),
                                "{}: the table's unit of {}",
                                line.context,
                                quantity.unit.symbol
                            );
                            (quantity.value.to_string(), quantity.unit.symbol.clone())
                        };
                        let got: Vec<_> = ratings
                            .value
                            .iter()
                            .map(|rating| {
                                (
                                    rating.kind.as_str().to_owned(),
                                    rating.min.as_ref().map(spelled),
                                    spelled(&rating.max),
                                )
                            })
                            .collect();
                        assert_eq!(got, plain_ratings(&line.context, plain), "{}", line.context);
                        read += ratings.value.len();
                    }
                }
                _ => {}
            }
        }
    }
    assert!(read > 0);
}

/// Catches: a mask that changes anything but the two versions of `initialize` (which the
/// references already hold as `*`) on a stage-2 line.
#[test]
fn the_transcript_mask_leaves_every_stage_two_line_as_it_is() {
    let mut files: Vec<File> = data::sessions().into_iter().map(|s| s.file).collect();
    files.push(data::variants());
    for file in files {
        for (index, line) in lines(&file).iter().enumerate().skip(1) {
            let Some(json) = line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")) else {
                continue;
            };
            assert_eq!(
                mask_transcript_line(json).as_deref(),
                Ok(json),
                "{} line {}",
                file.name,
                index + 1
            );
        }
    }
}
