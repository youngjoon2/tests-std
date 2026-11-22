//! The CLI selects catalog declarations; reply interpretation belongs to hbs_link.
pub(crate) use hbs_link::reply::{
    Advance, Closing, Opened, advanced, closed, initialized, marked, received, safe_done, stored,
    subscribed,
};

pub(crate) fn opened(
    message: &hbs_rpc::Message,
    kind: &hbs_catalog::DeviceType,
    units: &hbs_schema::UnitTable,
) -> Result<Opened, hbs_link::why::Why> {
    hbs_link::reply::opened(message, &crate::link_schema::device(kind), units)
}

pub(crate) fn invoked(
    message: &hbs_rpc::Message,
    kind: hbs_engine::CallKind,
    reading: Option<&hbs_catalog::Reading>,
    units: &hbs_schema::UnitTable,
) -> hbs_engine::CallReply {
    hbs_link::reply::invoked(
        message,
        kind,
        reading.map(crate::link_schema::reading).as_ref(),
        units,
    )
}

#[cfg(test)]
mod tests {
    //! The open reply of stage 2 (`hbs_cli.md` 11.2 row j0, 11.3 `device.open`): what the
    //! endpoint reports reaches the engine typed, and a type without channels names its one
    //! channel by the endpoint id. The replies are those of the stage-2 twins in the reference
    //! session `s1_boot`. The slips these catch: the groups or the ratings left out (the guard
    //! would see an endpoint that reported none), a rating read in another order or with another
    //! value, a channel-less device whose channel is not its endpoint id taken, a group that is
    //! no name or a rating with a member this version does not know taken.

    use hbs_catalog::{DeviceType, decode_type};
    use hbs_engine::{ExchangeOutcome, UnknownCause};
    use hbs_files::parse_toml;
    use hbs_rpc::Message;
    use hbs_schema::{Detail, Name, Quantity, Rating, UnitTable};

    use super::{marked, opened, subscribed};
    use crate::why::Why;

    const S1_BOOT: &str = include_str!("../../../fixtures/s2/transcripts/s1_boot.transcript");
    const STREAM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/stream_faults.transcript");

    /// A type that declares only what an open reply is read against: the std pack's type
    /// `name@1`, with channels or without as the std pack declares it (`hbs_catalog.md` 16).
    /// Written by hand, as the loader's cases write their types.
    fn std_type(name: &str) -> DeviceType {
        let per_channel = !matches!(name, "console" | "can" | "debugger" | "raw");
        let text = format!(
            "type = \"{name}@1\"
per_channel = {per_channel}
safe = \"none\"

[verb.spin]
effect = \"energize\"

[twin]
"
        );
        let tree = parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    /// The reply line of `s1_boot` with the id `rpc:<id>`.
    fn reply(id: u32) -> Message {
        let quoted = format!("\"rpc:{id}\"");
        let line = S1_BOOT
            .lines()
            .find(|line| line.starts_with("< ") && line.contains(&quoted))
            .unwrap();
        Message::parse(&line.as_bytes()[2..]).unwrap()
    }

    /// `message` with `from` replaced by `to` once.
    fn changed(message: &Message, from: &str, to: &str) -> Message {
        let raw = message.raw();
        assert_eq!(raw.matches(from).count(), 1, "{from}");
        Message::parse(raw.replace(from, to).as_bytes()).unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    #[test]
    fn the_groups_and_the_ratings_of_the_endpoint_are_taken_in_their_order() {
        let units = UnitTable::product();
        let main = opened(&reply(2), &std_type("supply"), &units).unwrap();
        assert_eq!(main.device, "d1");
        assert_eq!(
            (main.endpoint.as_str(), main.channel.as_str()),
            ("twin", "1")
        );
        assert_eq!(
            main.groups,
            [name("protection"), name("watchdog"), name("remote_sense")]
        );
        assert_eq!(
            main.ratings,
            [
                Rating {
                    kind: name("voltage"),
                    min: None,
                    max: Quantity::parse("30 V", &units).unwrap(),
                },
                Rating {
                    kind: name("current"),
                    min: None,
                    max: Quantity::parse("5 A", &units).unwrap(),
                },
            ]
        );
        // `{}`: an endpoint that reports no rating.
        let ign = opened(&reply(3), &std_type("relay"), &units).unwrap();
        assert_eq!(ign.groups, [name("readback"), name("pulse")]);
        assert!(ign.ratings.is_empty());
    }

    #[test]
    fn a_device_without_channels_names_its_channel_by_its_endpoint_id() {
        let units = UnitTable::product();
        let console = std_type("console");
        assert!(!console.per_channel);
        let uart = opened(&reply(4), &console, &units).unwrap();
        assert_eq!(
            (uart.endpoint.as_str(), uart.channel.as_str()),
            ("twin", "twin")
        );
        assert!(uart.groups.is_empty());
        // The member names are `hbs_wire`'s (design 11 rule 5): only the values are written.
        let other = changed(&reply(4), "[\"twin\"]", "[\"1\"]");
        assert_eq!(
            opened(&other, &console, &units),
            Err(Why::NotUnderstood(super::received(&other)))
        );
        // A type with channels takes another name for its one channel.
        let supply = std_type("supply");
        let named = changed(&reply(2), "[\"1\"]", "[\"twin\"]");
        assert_eq!(opened(&named, &supply, &units).unwrap().channel, "twin");
    }

    #[test]
    fn a_group_that_is_no_name_or_a_rating_this_version_does_not_know_is_not_understood() {
        let units = UnitTable::product();
        let supply = std_type("supply");
        // The member names are `hbs_wire`'s (design 11 rule 5): the changes are made at the
        // values. A group that is no name; a member of the first rating this version does not know
        // (after its maximum); a unit the table does not know.
        for (from, to) in [
            ("\"watchdog\"", "\"watch dog\""),
            ("\"V\"}},{", "\"V\"},\"rated_by\":\"vendor\"},{"),
            ("\"V\"}},{", "\"parsec\"}},{"),
        ] {
            let other = changed(&reply(2), from, to);
            assert_eq!(
                opened(&other, &supply, &units),
                Err(Why::NotUnderstood(super::received(&other))),
                "{to}"
            );
        }
    }

    /// The reply line of `transcript` with the id `rpc:<id>`.
    fn reply_of(transcript: &str, id: u32) -> Message {
        let quoted = format!("\"rpc:{id}\"");
        let line = transcript
            .lines()
            .find(|line| line.starts_with("< ") && line.contains(&quoted))
            .unwrap();
        Message::parse(&line.as_bytes()[2..]).unwrap()
    }

    fn not_understood(message: &Message) -> ExchangeOutcome {
        ExchangeOutcome::Unknown {
            cause: UnknownCause::NotUnderstood,
            detail: Detail {
                kind: "not_understood".to_owned(),
                text: Some(super::received(message)),
            },
        }
    }

    // `hbs_cli.md` 11.3, `device.subscribe`. The slips this catches: an id the connection already
    // gave, or an empty one, taken as a new subscription; an error reply mapped to another
    // outcome or without its detail.
    #[test]
    fn a_subscription_is_done_with_an_id_not_seen_before() {
        let done = reply_of(S1_BOOT, 11);
        assert_eq!(
            subscribed(&done, |_| false),
            (ExchangeOutcome::Done, Some("u1".to_owned()))
        );
        assert_eq!(
            subscribed(&done, |id| id == "u1"),
            (not_understood(&done), None)
        );
        let empty = changed(&done, "\"u1\"", "\"\"");
        assert_eq!(
            subscribed(&empty, |_| false),
            (not_understood(&empty), None)
        );
        let refused = reply_of(STREAM_FAULTS, 21);
        assert_eq!(
            subscribed(&refused, |_| false),
            (
                ExchangeOutcome::AdapterRejected {
                    detail: Detail {
                        kind: "rejected".to_owned(),
                        text: Some("subscription refused".to_owned()),
                    },
                },
                None
            )
        );
    }

    // `hbs_cli.md` 11.3, `device.mark`. The slips this catches: another `mark_seq`, a clock this
    // version does not know taken, an error reply with a `mark_seq`.
    #[test]
    fn a_barrier_is_done_with_its_mark_seq_and_a_clock_this_version_knows() {
        assert_eq!(
            marked(&reply_of(S1_BOOT, 12)),
            (ExchangeOutcome::Done, Some(0))
        );
        assert_eq!(
            marked(&reply_of(STREAM_FAULTS, 11)),
            (ExchangeOutcome::Done, Some(1))
        );
        let wall = changed(&reply_of(S1_BOOT, 12), "\"virtual\"", "\"wall\"");
        assert_eq!(marked(&wall), (not_understood(&wall), None));
        let refused = reply_of(STREAM_FAULTS, 23);
        assert_eq!(
            marked(&refused),
            (
                ExchangeOutcome::AdapterRejected {
                    detail: Detail {
                        kind: "rejected".to_owned(),
                        text: Some("mark refused".to_owned()),
                    },
                },
                None
            )
        );
    }
}
