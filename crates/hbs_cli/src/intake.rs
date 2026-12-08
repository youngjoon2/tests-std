pub(crate) use hbs_link::intake::*;

#[cfg(test)]
mod tests {
    //! The intake of `hbs_cli.md` 21.3 without a process: the lines are those of the reference
    //! sessions and of the bundle-B `variants.lines`, the declarations those of the stage-2 std
    //! pack. The expectations are written here by hand from the steps of 21.3.
    //!
    //! The slips these catch: a receive class other than the table's (a `log` or a host-side
    //! name taken as `Normal`, a `device.event` taken as lossy, an adapter's request taken as
    //! `Normal`); a message kind mistaken (a `log` that does not read shown as a log, a request
    //! not answered); an unknown subscription or one without credit handed to the engine; a
    //! credit not used or not given back; an item with an unknown member, an unknown origin or
    //! clock, an origin above the declared one, a value that does not fit, a field missing or
    //! more, taken as understood, or a raw item not as received; a message-level unknown
    //! member or an unknown clock whose watermark is handed over as understood, or not kept;
    //! and the instant of the message taken from another clock or another bound. The texts of
    //! the items and which unknown members are an item's are `hbs_wire`'s (its
    //! `tests/received_events`); the raw items here are held against `stream_faults_raw.lines`.

    use hbs_catalog::{DeviceType, Reading, decode_type};
    use hbs_engine::{ItemIn, StreamBatch, StreamItem};
    use hbs_files::parse_toml;
    use hbs_record::{LineThrough, StreamRef};
    use hbs_rpc::{Intake, Message};
    use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, UnitTable, Value};
    use hbs_wire::device::Method;

    use super::{Received, Subscriptions, Taken, Unpassed, Unserved, classify, received};
    use crate::limits::{STREAM_BUDGET, STREAM_CREDIT};
    use crate::why::Why;

    const S1_BOOT: &str = include_str!("../../../fixtures/s2/transcripts/s1_boot.transcript");
    const STREAM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/stream_faults.transcript");
    const VARIANTS: &str = include_str!("../../../fixtures/s2/transcripts/variants.lines");
    const RAW_ITEMS: &str = include_str!("../../../fixtures/s2/runs/stream_faults_raw.lines");
    // The two event readings the stream messages of the reference sessions are read against:
    // `line` of the std pack's `console@1` and `frame` of its `can@1`, declared by hand as
    // `hbs_catalog.md` 16 gives them, in types that declare nothing else. The tests do not name
    // a path in the product place, whose files can change their bytes (plan W-5,
    // `fixtures/README.md` addendum 1), and a fixture module serves `tests/` only (the layer
    // rule), so no pack file is read here.
    const CONSOLE: &str = "type = \"console@1\"
per_channel = false
safe = \"none\"

[reading.line]
class = \"event\"
origin = \"measured\"
[reading.line.field.text]
type = \"text\"

[twin]
";
    const CAN: &str = "type = \"can@1\"
per_channel = false
safe = \"none\"

[reading.frame]
class = \"event\"
origin = \"measured\"
default_field = \"data\"
[reading.frame.param.id]
type = \"int\"
filter = \"id\"
[reading.frame.field.id]
type = \"int\"
[reading.frame.field.data]
type = \"bytes\"
[reading.frame.field.dlc]
type = \"int\"

[twin]
";

    fn kind(text: &str) -> DeviceType {
        let tree = parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    fn reading(kind: &DeviceType, name: &str) -> Reading {
        kind.readings
            .iter()
            .find(|reading| reading.name.as_str() == name)
            .unwrap()
            .clone()
    }

    /// The `< ` lines of a transcript that hold `text`, as messages.
    fn lines_with(transcript: &str, text: &str) -> Vec<Message> {
        transcript
            .lines()
            .filter_map(|line| line.strip_prefix("< "))
            .filter(|line| line.contains(text))
            .map(|line| Message::parse(line.as_bytes()).unwrap())
            .collect()
    }

    /// The line `number` (1 from the format line) of `variants.lines`, as a message.
    fn variant(number: usize) -> Message {
        let line = VARIANTS.lines().nth(number - 1).unwrap();
        let text = line
            .strip_prefix("< ")
            .or_else(|| line.strip_prefix("> "))
            .unwrap();
        Message::parse(text.as_bytes()).unwrap()
    }

    fn text_value(text: &str) -> Value {
        Value::Text(text.to_owned())
    }

    fn at(ns: u64) -> TimeInterval {
        TimeInterval {
            earliest: Some(Nanos(ns)),
            latest: Nanos(ns),
        }
    }

    /// `line` with the text `from` replaced by `to` once. The member names are `hbs_wire`'s
    /// (design 11 rule 5): the tests change values only.
    fn changed(line: &Message, from: &str, to: &str) -> Message {
        let raw = line.raw();
        assert_eq!(raw.matches(from).count(), 1, "{from} in {raw}");
        Message::parse(raw.replacen(from, to, 1).as_bytes()).unwrap()
    }

    /// The banner notification of `s1_boot`.
    fn banner() -> Message {
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        banner
    }

    /// The request `device.mark` of `s1_boot` (a message with an id).
    fn mark_request() -> Message {
        let line = S1_BOOT
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .find(|line| line.contains("\"device.mark\""))
            .unwrap();
        Message::parse(line.as_bytes()).unwrap()
    }

    #[test]
    fn a_device_event_is_normal_a_session_s_event_has_its_places_and_everything_else_is_lossy() {
        let notification =
            |method: &str| changed(&banner(), "\"device.event\"", &format!("\"{method}\""));
        let request =
            |method: &str| changed(&mark_request(), "\"device.mark\"", &format!("\"{method}\""));
        for method in Method::ALL {
            let expected = match method {
                Method::DeviceEvent => Intake::Normal,
                Method::DeviceSessionEvent => Intake::Budgeted { places: 64 },
                _ => Intake::Lossy,
            };
            assert_eq!(
                classify(&notification(method.as_str())),
                expected,
                "{method:?}"
            );
            // A request of the adapter is lossy whatever its method.
            assert_eq!(
                classify(&request(method.as_str())),
                Intake::Lossy,
                "{method:?}"
            );
        }
        assert_eq!(classify(&notification("vendor.status")), Intake::Lossy);
    }

    #[test]
    fn a_message_is_a_stream_message_a_log_a_request_or_another() {
        assert_eq!(received(&banner()), Received::Stream);
        let [log] = lines_with(STREAM_FAULTS, "\"log\"").try_into().unwrap();
        assert_eq!(
            received(&log),
            Received::Log {
                level: "warn".to_owned(),
                text: "u1: 1 message dropped".to_owned()
            }
        );
        // `trace`, a level this version does not know, as received (line 40).
        assert!(matches!(
            received(&variant(40)),
            Received::Log { level, .. } if level == "trace"
        ));
        // A `log` whose text is no string does not read as one.
        let bare = changed(&log, "\"u1: 1 message dropped\"", "7");
        assert_eq!(received(&bare), Received::Other);
        let unknown = changed(&banner(), "\"device.event\"", "\"vendor.status\"");
        assert_eq!(received(&unknown), Received::Other);
        // A `device.event` with an id is a request of the adapter.
        let asked = changed(&mark_request(), "\"device.mark\"", "\"device.event\"");
        assert!(matches!(received(&asked), Received::Request(_)));
        assert!(matches!(received(&mark_request()), Received::Request(_)));
    }

    fn console() -> (Subscriptions, StreamRef) {
        let mut table = Subscriptions::default();
        let stream = StreamRef(1);
        table.add(
            "u1".to_owned(),
            stream,
            Some(crate::link_schema::reading(&reading(
                &kind(CONSOLE),
                "line",
            ))),
        );
        (table, stream)
    }

    #[test]
    fn a_message_of_a_subscription_with_credit_goes_to_the_engine_and_uses_one_credit() {
        let (mut table, stream) = console();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        let units = UnitTable::product();
        let taken = table.take(&banner, &units, ClockName::Virtual);
        let Taken::Message {
            subscription,
            stream: taken_stream,
            batch,
            instant,
            raw,
        } = taken
        else {
            panic!("{taken:?}");
        };
        assert_eq!(subscription, "u1");
        assert_eq!(taken_stream, stream);
        assert_eq!(
            batch,
            StreamBatch {
                unknown_fields: Vec::new(),
                seq: 1,
                items: vec![ItemIn::Understood(StreamItem {
                    values: vec![(Name::new("text").unwrap(), text_value("BOOT OK"))],
                    origin: Origin::Measured,
                    t: at(300_000_000),
                    clock: ClockName::Virtual,
                })],
                through: Some(LineThrough::Understood {
                    ns: Nanos(300_000_000),
                    clock: ClockName::Virtual,
                }),
            }
        );
        assert_eq!(instant, Some(Nanos(300_000_000)));
        assert_eq!(raw, banner.field("params").unwrap().get());
        // The one credit is used: the next message finds none until it is given back.
        assert_eq!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Lost(Why::CreditExceeded("u1".to_owned()))
        );
        table.credited("u1");
        assert!(matches!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Message { .. }
        ));
    }

    #[test]
    fn a_message_of_an_unknown_subscription_or_one_that_does_not_read_loses_the_port() {
        let (mut table, _) = console();
        let units = UnitTable::product();
        let [bye] = lines_with(STREAM_FAULTS, "BYE").try_into().unwrap();
        assert_eq!(
            table.take(&bye, &units, ClockName::Virtual),
            Taken::Lost(Why::SubscriptionUnknown("u3".to_owned()))
        );
        // The unknown subscription used no credit of another.
        let banner = banner();
        // A subscription that is no string: the message does not read; the params as received.
        let unread = changed(&banner, "\"u1\"", "1");
        assert_eq!(
            table.take(&unread, &units, ClockName::Virtual),
            Taken::Lost(Why::NotUnderstood(
                unread.field("params").unwrap().get().to_owned()
            ))
        );
        assert!(matches!(
            table.take(&banner, &units, ClockName::Virtual),
            Taken::Message { .. }
        ));
    }

    #[test]
    fn items_that_do_not_fit_their_reading_are_raw_as_received() {
        let mut table = Subscriptions::default();
        table.add(
            "u2".to_owned(),
            StreamRef(2),
            Some(crate::link_schema::reading(&reading(&kind(CAN), "frame"))),
        );
        let units = UnitTable::product();
        let [frames] = lines_with(STREAM_FAULTS, "replayed").try_into().unwrap();
        let Taken::Message { batch, instant, .. } = table.take(&frames, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        let raws: Vec<ItemIn> = RAW_ITEMS
            .lines()
            .skip(1)
            .map(|line| ItemIn::Raw(line.to_owned()))
            .collect();
        assert_eq!(batch.items, raws);
        // A watermark on a clock this version knows is handed over as received, whatever the
        // clock (B15); it is no instant of the run clock, and no item is understood.
        assert_eq!(
            batch.through,
            Some(LineThrough::Understood {
                ns: Nanos(3_000_000_000),
                clock: ClockName::Adapter,
            })
        );
        assert_eq!(instant, None);
    }

    #[test]
    fn an_origin_above_the_declared_one_or_a_missing_field_is_raw() {
        let units = UnitTable::product();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        let mut lowered = reading(&kind(CONSOLE), "line");
        lowered.origin = Origin::CommandedUnconfirmed;
        let mut more = reading(&kind(CONSOLE), "line");
        more.fields.push(more.fields[0].clone());
        more.fields[1].name = Name::new("extra").unwrap();
        for declared in [lowered, more] {
            let mut table = Subscriptions::default();
            table.add(
                "u1".to_owned(),
                StreamRef(1),
                Some(crate::link_schema::reading(&declared)),
            );
            let Taken::Message { batch, instant, .. } =
                table.take(&banner, &units, ClockName::Virtual)
            else {
                panic!("not taken");
            };
            assert!(
                matches!(batch.items.as_slice(), [ItemIn::Raw(_)]),
                "{declared:?}"
            );
            // The watermark on the run clock still gives the instant.
            assert_eq!(instant, Some(Nanos(300_000_000)));
        }
        // A stream that records no reading understands no item.
        let mut table = Subscriptions::default();
        table.add("u1".to_owned(), StreamRef(1), None);
        let Taken::Message { batch, .. } = table.take(&banner, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert!(matches!(batch.items.as_slice(), [ItemIn::Raw(_)]));
    }

    #[test]
    fn a_member_unknown_at_message_level_or_an_unknown_clock_keeps_the_watermark_raw() {
        let units = UnitTable::product();
        // Line 35 (subscription `u1`): the unknown members `items.0.data.text.lang` and, at
        // message level, `dropped`. Its item would fit `line` but for its unknown member; the
        // watermark is on the run clock and still not handed over.
        let line35 = variant(35);
        let mut table = Subscriptions::default();
        table.add(
            "u1".to_owned(),
            StreamRef(1),
            Some(crate::link_schema::reading(&reading(
                &kind(CONSOLE),
                "line",
            ))),
        );
        let Taken::Message { batch, instant, .. } = table.take(&line35, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        // The item's text as it stands in the message: an object holding the unknown `lang`,
        // without the message's own members.
        let params = line35.field("params").unwrap().get();
        let [ItemIn::Raw(text)] = batch.items.as_slice() else {
            panic!("{batch:?}");
        };
        assert!(params.contains(text.as_str()), "{text}");
        assert!(text.starts_with('{') && text.ends_with('}'), "{text}");
        assert!(
            text.contains("\"lang\"") && !text.contains("dropped"),
            "{text}"
        );
        assert_eq!(
            batch.through,
            Some(LineThrough::Raw {
                ns: Nanos(7000),
                clock: "virtual".to_owned()
            })
        );
        assert_eq!(instant, None);
        // Line 34 (`u1`): an item's own unknown member makes that item raw, not the watermark.
        let line34 = variant(34);
        let mut table = Subscriptions::default();
        table.add(
            "u1".to_owned(),
            StreamRef(1),
            Some(crate::link_schema::reading(&reading(
                &kind(CONSOLE),
                "line",
            ))),
        );
        let Taken::Message { batch, .. } = table.take(&line34, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert!(matches!(batch.items.as_slice(), [ItemIn::Raw(_)]));
        assert_eq!(batch.through, None);
        // Line 33 (`frames-7`): the clock `wall` this version does not know, as received.
        let line33 = variant(33);
        let mut table = Subscriptions::default();
        table.add("frames-7".to_owned(), StreamRef(1), None);
        let Taken::Message { batch, .. } = table.take(&line33, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert_eq!(
            batch.through,
            Some(LineThrough::Raw {
                ns: Nanos(5000),
                clock: "wall".to_owned()
            })
        );
        // Line 41: a `log` with a member this version does not know is still a log.
        assert_eq!(
            received(&variant(41)),
            Received::Log {
                level: "info".to_owned(),
                text: "with source".to_owned()
            }
        );
    }

    #[test]
    fn the_instant_of_a_message_without_a_run_clock_watermark_is_its_latest_run_clock_item() {
        let units = UnitTable::product();
        let (mut table, _) = console();
        // Line 28 (`u1`): no watermark, one item on the device clock. Its item three times:
        // two on the run clock ([5, 7] and [4, 9]) and the device one ([1, 20]).
        let line28 = variant(28);
        let params = line28.field("params").unwrap();
        let read = hbs_wire::device::event_from_wire(params).unwrap();
        let [item] = read.items.try_into().unwrap();
        let item = item.text.get();
        let on = |interval: &str| {
            item.replace("[null,1500]", interval)
                .replace("\"device\"", "\"virtual\"")
        };
        let three = format!(
            "{},{},{}",
            on("[5,7]"),
            on("[4,9]"),
            item.replace("[null,1500]", "[1,20]")
        );
        let without = changed(&line28, item, &three);
        let Taken::Message { instant, batch, .. } =
            table.take(&without, &units, ClockName::Virtual)
        else {
            panic!("not taken");
        };
        // The device-clock item is understood but is no instant of the run clock.
        assert_eq!(batch.items.len(), 3);
        assert!(
            batch
                .items
                .iter()
                .all(|item| matches!(item, ItemIn::Understood(_)))
        );
        assert_eq!(instant, Some(Nanos(9)));
        // On the device clock only: no instant.
        let (mut table, _) = console();
        let Taken::Message { instant, .. } = table.take(&line28, &units, ClockName::Virtual) else {
            panic!("not taken");
        };
        assert_eq!(instant, None);
    }

    #[test]
    fn on_the_abort_path_a_message_that_passes_the_checks_uses_a_credit_and_gets_it_back() {
        // The slips this catches: a message that fails a check taken as passed, or said to fail
        // another check than its own (the counts of 21.9 item 5 would be of another check).
        let (mut table, _) = console();
        let [banner] = lines_with(S1_BOOT, "BOOT OK").try_into().unwrap();
        assert_eq!(table.passed(&banner), Ok("u1".to_owned()));
        // No credit left: check 3.
        assert_eq!(
            table.passed(&banner),
            Err(Unpassed::Uncredited("u1".to_owned()))
        );
        table.credited("u1");
        assert_eq!(table.passed(&banner), Ok("u1".to_owned()));
        // A subscription the table does not hold: check 2.
        let [bye] = lines_with(STREAM_FAULTS, "BYE").try_into().unwrap();
        assert_eq!(table.passed(&bye), Err(Unpassed::Unknown("u3".to_owned())));
        // A message that does not read (its subscription a number): check 1, with the text of its
        // params.
        let unread = changed(&banner, "\"u1\"", "1");
        let params = unread.field("params").unwrap().get().to_owned();
        assert_eq!(table.passed(&unread), Err(Unpassed::Unread(params)));
    }

    #[test]
    fn the_messages_no_engine_took_are_counted_by_the_check_they_failed() {
        // The slip this catches: a message counted under another check (S2-C decisions 51, C7).
        let mut unserved = Unserved::default();
        for unpassed in [
            Unpassed::Unknown("u3".to_owned()),
            Unpassed::Unread("{}".to_owned()),
            Unpassed::Unknown("u4".to_owned()),
        ] {
            unserved.count(&unpassed);
        }
        assert_eq!(
            unserved,
            Unserved {
                unread: 1,
                unknown: 2,
                uncredited: 0,
            }
        );
        unserved.count(&Unpassed::Uncredited("u1".to_owned()));
        assert_eq!(unserved.uncredited, 1);
    }

    #[test]
    fn the_table_is_full_at_the_stream_budget() {
        let mut table = Subscriptions::default();
        for index in 0..STREAM_BUDGET {
            assert!(!table.full(), "{index}");
            table.add(
                format!("u{index}"),
                StreamRef(u32::try_from(index).unwrap() + 1),
                None,
            );
        }
        assert!(table.full());
        assert!(table.knows("u0"));
        assert!(!table.knows("u99"));
        assert_eq!(table.of(StreamRef(2)), Some("u1"));
        assert_eq!(STREAM_CREDIT, 1);
    }
}
