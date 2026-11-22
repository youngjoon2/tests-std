//! `device.event` params as the host receives them (`hbs_wire.md` 23, package S2-RF-N, the
//! stage-wide review's arch-1): `event_from_wire` gives what `Event`'s reading gives, each item
//! with its JSON text as it stands in the message and the unknown members inside it, and the
//! unknown members outside every item. The host keeps a raw item as that text and trusts no
//! part of a message with an unknown member of its own (`hbs_cli.md` 21.3 items 4 and 5).
//!
//! Each test names the slips it catches in its comment.

use crate::stage_two_transcripts::{session_texts, variants_text};
use crate::support::raw;
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval};
use hbs_wire::device::{
    Body, DataValue, Event, EventItem, ReceivedEvent, Through, ValueKind, event_from_wire,
};
use hbs_wire::{Known, RawJson, WireError};
use serde_json::value::RawValue;
use std::collections::BTreeMap;

fn received(params: &str) -> ReceivedEvent {
    match event_from_wire(&raw(params)) {
        Ok(event) => event,
        Err(error) => panic!("{error:?}: {params}"),
    }
}

/// Catches normalization, reordered metadata and prefix-based item classification.
#[test]
fn unknown_message_metadata_keeps_order_escapes_and_nested_bytes() {
    let event = received(
        r#"{"subscription":"s1","seq":1,"items":[],"vendor": { "text":"\u0041", "items":[1, 2] },"items.0.note":"\u0042"}"#,
    );
    assert_eq!(
        event.unknown_fields,
        [
            hbs_record::UnknownMember {
                path: "vendor".to_owned(),
                raw: r#"{ "text":"\u0041", "items":[1, 2] }"#.to_owned()
            },
            hbs_record::UnknownMember {
                path: "items.0.note".to_owned(),
                raw: r#""\u0042""#.to_owned()
            },
        ]
    );
}

/// Catches identity inference from non-string values and lost declaration order/escapes.
#[test]
fn identity_is_an_ordered_string_object_or_an_explicit_error() {
    let identity = RawJson::new(raw(r#"{"serial":"EXAMPLE0001","model":"\u0041"}"#));
    assert_eq!(
        hbs_wire::device::identity_from_wire(&identity).unwrap(),
        [
            ("serial".to_owned(), "EXAMPLE0001".to_owned()),
            ("model".to_owned(), "A".to_owned())
        ]
    );
    for text in [
        r#"{"serial":1}"#,
        r#"{"serial":{"value":"EXAMPLE0001"}}"#,
        "[]",
        r#"{"serial":"A","serial":"B"}"#,
    ] {
        assert!(
            hbs_wire::device::identity_from_wire(&RawJson::new(raw(text))).is_err(),
            "{text}"
        );
    }
}

/// The texts of the items, in their order.
fn texts(event: &ReceivedEvent) -> Vec<&str> {
    event.items.iter().map(|item| item.text.get()).collect()
}

/// The unknown members of each item, in their order.
fn unknown_of_items(event: &ReceivedEvent) -> Vec<Vec<&str>> {
    event
        .items
        .iter()
        .map(|item| item.unknown_fields.iter().map(String::as_str).collect())
        .collect()
}

fn text_item(earliest: Option<u64>, latest: u64, value: &str) -> EventItem {
    EventItem {
        t: TimeInterval {
            earliest: earliest.map(Nanos),
            latest: Nanos(latest),
        },
        clock: Known::Known(ClockName::Virtual),
        origin: Known::Known(Origin::Measured),
        data: vec![(
            "text".to_owned(),
            DataValue {
                value: RawJson::new(raw(value)),
                unit: None,
                kind: Some(Known::Known(ValueKind::Text)),
            },
        )],
    }
}

/// The items as written, white space around them, values that hold commas, brackets, braces,
/// quotes and escapes: each text is its element byte for byte, without the white space around
/// it, and the escapes are as received (`\u0041` stays, it is not `A`). The items, the
/// subscription, the sequence number and the watermark are those of `Event`'s reading.
/// Catches: a split that cuts a string or a nested value, white space kept around an element,
/// a text written again rather than kept as received, texts in another order or given to
/// another item.
#[test]
fn each_item_comes_with_its_text_as_it_stands_in_the_message() {
    let first = r#"{"t":[1,2],"clock":"virtual","origin":"measured","data":{"text":{"value":"a,]}\"[{","as":"text"}}}"#;
    let second = r#"{ "t" : [null,4] , "clock":"virtual","origin":"measured","data":{"text":{"value":"\u0041 \\ ,","as":"text"}} }"#;
    let params = format!(
        "{{\"subscription\":\"u1\",\"seq\":3,\"items\":[ {first} ,\n\t{second}\r\n ],\"through_ns\":4,\"clock\":\"virtual\"}}"
    );
    let event = received(&params);
    assert_eq!(texts(&event), [first, second]);
    assert_eq!(
        event
            .items
            .iter()
            .map(|item| &item.item)
            .collect::<Vec<_>>(),
        [
            &text_item(Some(1), 2, r#""a,]}\"[{""#),
            &text_item(None, 4, r#""\u0041 \\ ,""#),
        ]
    );
    assert_eq!(
        (event.subscription.as_str(), event.seq, &event.through),
        (
            "u1",
            3,
            &Some(Through {
                ns: 4,
                clock: Known::Known(ClockName::Virtual),
            })
        )
    );
    assert!(event.unknown_fields.is_empty());
    assert_eq!(unknown_of_items(&event), [Vec::<&str>::new(), Vec::new()]);
    let decoded = Event::decode(&raw(&params)).unwrap();
    assert_eq!(
        decoded.value.items,
        event
            .items
            .iter()
            .map(|item| item.item.clone())
            .collect::<Vec<_>>()
    );
    // No item, and no text.
    let none = received(r#"{"subscription":"u1","seq":1,"items":[ ]}"#);
    assert!(none.items.is_empty());
}

/// An unknown member is an item's when the reading found it inside that item, whatever its
/// name, and the message's otherwise: `variants.lines` lines 34 (`items.0.quality`, the item's)
/// and 35 (`items.0.data.text.lang`, the item's; `dropped`, the message's), and a message that
/// holds, beside `items`, a member named as the path of a member of its second item. By path
/// alone the two cannot be told apart: `Event`'s reading names both `items.0.note` and
/// `items.1.note`. Catches: unknown members given to the message or the items by the prefix of
/// their path (the message's `items.1.note` would be the second item's, and the message's
/// watermark would be trusted), an item's unknown member given to another item or to none.
#[test]
fn an_unknown_member_is_an_item_s_or_the_message_s_by_where_it_stands() {
    let variants: Vec<&str> = variants_text().lines().collect();
    let params_of = |line: &str| params(line).unwrap_or_else(|| panic!("no params: {line}"));
    let line34 = received(&params_of(variants[33]));
    assert_eq!(unknown_of_items(&line34), [["items.0.quality"]]);
    assert!(line34.unknown_fields.is_empty());
    let line35 = received(&params_of(variants[34]));
    assert_eq!(unknown_of_items(&line35), [["items.0.data.text.lang"]]);
    assert_eq!(
        line35.unknown_fields,
        [hbs_record::UnknownMember {
            path: "dropped".to_owned(),
            raw: "2".to_owned()
        }]
    );

    let item = r#"{"t":[1,1],"clock":"virtual","origin":"measured","data":{}"#;
    let named = format!(
        "{{\"subscription\":\"u1\",\"seq\":1,\"items\":[{item},\"note\":1}},{item}}}],\"items.1.note\":2}}"
    );
    let event = received(&named);
    assert_eq!(unknown_of_items(&event), [vec!["items.0.note"], Vec::new()]);
    assert_eq!(
        event.unknown_fields,
        [hbs_record::UnknownMember {
            path: "items.1.note".to_owned(),
            raw: "2".to_owned()
        }]
    );
    assert_eq!(
        Event::decode(&raw(&named)).unwrap().unknown_fields,
        ["items.0.note", "items.1.note"]
    );
}

/// What `Event`'s reading refuses is refused here with the same error, and nothing else is: too
/// many items, a watermark without its clock, an item that is no object, a key twice inside an
/// item, a missing member, a text that is no object. Catches: the host's reading taking what
/// the body's reading refuses, or refusing it for another reason.
#[test]
fn what_does_not_read_as_an_event_does_not_read_here() {
    let item = r#"{"t":[1,1],"clock":"virtual","origin":"measured","data":{}}"#;
    let many = vec![item; 33].join(",");
    let cases = [
        (
            format!("{{\"subscription\":\"u1\",\"seq\":1,\"items\":[{many}]}}"),
            WireError::WrongType { field: "items" },
        ),
        (
            format!("{{\"subscription\":\"u1\",\"seq\":1,\"items\":[{item}],\"through_ns\":1}}"),
            WireError::Missing { field: "clock" },
        ),
        (
            r#"{"subscription":"u1","seq":1,"items":[7]}"#.to_owned(),
            WireError::WrongType { field: "items" },
        ),
        (
            r#"{"subscription":"u1","seq":1,"items":[{"t":[1,1],"clock":"virtual","origin":"measured","data":{},"data":{}}]}"#.to_owned(),
            WireError::DuplicateKey {
                key: "data".to_owned(),
            },
        ),
        (
            format!("{{\"subscription\":\"u1\",\"items\":[{item}]}}"),
            WireError::Missing { field: "seq" },
        ),
        ("[]".to_owned(), WireError::NotObject),
    ];
    for (params, error) in cases {
        assert_eq!(
            Event::decode(&raw(&params)).map(drop),
            Err(error.clone()),
            "{params}"
        );
        assert_eq!(event_from_wire(&raw(&params)), Err(error), "{params}");
    }
    // 32 items read.
    let most = vec![item; 32].join(",");
    let event = received(&format!(
        "{{\"subscription\":\"u1\",\"seq\":1,\"items\":[{most}]}}"
    ));
    assert_eq!(texts(&event), vec![item; 32]);
}

/// The `params` of a `device.event` line of a transcript or of `variants.lines`, as written.
fn params(line: &str) -> Option<String> {
    let json = line
        .strip_prefix("< ")
        .or_else(|| line.strip_prefix("> "))?;
    let envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
        Ok(envelope) => envelope,
        Err(error) => panic!("{error}: {line}"),
    };
    let method = envelope.get("method")?;
    if method.get() != "\"device.event\"" {
        return None;
    }
    Some(envelope.get("params")?.get().to_owned())
}

/// Every `device.event` of the stage-2 sessions and of bundle B's `variants.lines`: it reads
/// here exactly when `Event`'s reading reads it, with the same members; the texts of its items,
/// joined by commas, are its `items` array as written; and the unknown members of the items
/// and of the message together are the ones `Event`'s reading names. Catches: an item's text
/// that is not its element, an item or a member lost or added, unknown members lost.
#[test]
fn every_event_of_the_references_reads_as_its_body_with_its_items_texts() {
    let mut seen = 0;
    for text in session_texts().into_iter().chain([variants_text()]) {
        for line in text.lines() {
            let Some(params) = params(line) else {
                continue;
            };
            seen += 1;
            let body = raw(&params);
            let Ok(decoded) = Event::decode(&body) else {
                assert!(event_from_wire(&body).is_err(), "{line}");
                continue;
            };
            let event = received(&params);
            assert_eq!(
                (&event.subscription, event.seq, &event.through),
                (
                    &decoded.value.subscription,
                    decoded.value.seq,
                    &decoded.value.through
                ),
                "{line}"
            );
            assert_eq!(
                event
                    .items
                    .iter()
                    .map(|item| item.item.clone())
                    .collect::<Vec<_>>(),
                decoded.value.items,
                "{line}"
            );
            let array = format!("\"items\":[{}]", texts(&event).join(","));
            assert!(params.contains(&array), "{array} in {line}");
            let mut mine: Vec<String> = event
                .items
                .iter()
                .flat_map(|item| item.unknown_fields.clone())
                .chain(
                    event
                        .unknown_fields
                        .iter()
                        .map(|member| member.path.clone()),
                )
                .collect();
            let mut theirs = decoded.unknown_fields.clone();
            mine.sort();
            theirs.sort();
            assert_eq!(mine, theirs, "{line}");
        }
    }
    // The sessions hold many stream messages; `variants.lines` holds those of lines 26 to 35.
    assert!(seen >= 20, "{seen} device.event lines");
}
