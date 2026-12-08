#![cfg(test)]

mod mapping {
    pub use hbs_link::reply::{Advance, Closing, Opened, advanced, closed, initialized, stored};
    /// The reply of a device whose plan holds no session and one action at most.
    pub fn safe_done(
        message: &hbs_rpc::Message,
        endpoint: &str,
        channel: &str,
    ) -> (
        hbs_engine::ExchangeOutcome,
        Vec<hbs_engine::SafeChannelResult>,
    ) {
        let opened = [(endpoint, channel)];
        let (outcome, channels, _) = hbs_link::reply::safe_planned(message, &opened, &[]);
        (outcome, channels)
    }
    pub fn opened(
        message: &hbs_rpc::Message,
        kind: &hbs_catalog::DeviceType,
        units: &hbs_schema::UnitTable,
    ) -> Result<Opened, hbs_link::why::Why> {
        hbs_link::reply::opened(
            message,
            &hbs_link::TypeDeclaration {
                id: kind.id.clone(),
                per_channel: kind.per_channel,
            },
            units,
        )
    }
    pub fn invoked(
        message: &hbs_rpc::Message,
        kind: hbs_engine::CallKind,
        reading: Option<&hbs_catalog::Reading>,
        units: &hbs_schema::UnitTable,
    ) -> hbs_engine::CallReply {
        let reading = reading.map(|reading| hbs_link::ReadingDeclaration {
            origin: reading.origin,
            aggregate: false,
            fields: reading
                .fields
                .iter()
                .map(|field| hbs_link::FieldDeclaration {
                    name: field.name.clone(),
                    value_type: field.value_type.clone(),
                })
                .collect(),
        });
        hbs_link::reply::invoked(message, kind, reading.as_ref(), units)
    }
}

#[cfg(test)]
mod tests {
    //! The response table of `hbs_cli.md` 11 (`hbs_cli.md` 16, "표 시험"): every reply line of
    //! the session `a_peer_faults.transcript` and of the bundle-A `variants.lines` is put
    //! through the mapping of `crate::reply`, and what comes out is held against the
    //! expectation written here by hand from the table. The tests are in this module because
    //! they name the invoke method and decode its request body, which only `src/link.rs` may
    //! (`hbs_cli.md` 9).
    //!
    //! The sessions are the stage-2 re-issues `a_<id>` (package S2-C3 row j3): from S2-N16b on
    //! `hbs.exe` runs with the stage-2 std pack, and the stage-1 transcripts are retired from
    //! this crate's tests: they stay in place as frozen stage-1 references that other crates
    //! still read (plan W-5, `fixtures/README.md` addendum 5, S2-C decisions 52). The stage-1
    //! `variants.lines` and `peer_faults_results.lines` stay true. A reply is read against the
    //! declaration [`SUPPLY`] written here by hand, or a hand-made reading whose fields are the
    //! ones the line carries. A test under `src/` cannot take the std pack's bytes from their
    //! owner's fixture (the gate's layer rule, `tools/README.md` "Fixture paths"), and the files
    //! of the product place can change their bytes (the cutover S2-CX changed those of
    //! `types/supply.type.toml`), so no path of them is written here (`fixtures/README.md`
    //! addendum 1; S2-C decisions 51 C13 and F10).
    //! [`SUPPLY`] declares what of the stage-2 std pack's `supply@1` these replies are read
    //! against, as that file writes it: the id, the channels, the verbs `set`, `on`, `off` and
    //! the readings `setpoint` and `output` with their fields, values, origin and not-known
    //! value. The slips these catch:
    //! a reply mapped to another kind of result, a detail with another kind or text, a value,
    //! origin, time or clock of a done reading that differs from what was received, an unknown
    //! spelling, member, value or origin taken as understood, the groups or ratings of the open
    //! reply left out, and an empty `detail` taken as a text.

    use hbs_catalog::{DeviceType, Reading, ReadingClass, ReadingField, Registry, decode_type};
    use hbs_engine::{
        CallKind, CallReply, ExchangeOutcome, Observed, SafeChannelResult, UnknownCause,
    };
    use hbs_files::parse_toml;
    use hbs_rpc::{Message, MessageKind};
    use hbs_schema::{
        ClockName, Decimal, Detail, Dimension, Name, Nanos, Origin, Quantity, Rating, TimeInterval,
        TypeId, UnitTable, Value, ValueType,
    };
    use hbs_wire::device::{Body, ErrorKind, Invoke, Method, SimAdvance};

    use super::mapping::{
        Advance, Closing, Opened, advanced, closed, initialized, invoked, opened, safe_done, stored,
    };
    use hbs_link::why::Why;

    const SESSION: &str =
        include_str!("../../../../fixtures/s2/transcripts/a_peer_faults.transcript");
    const VARIANTS: &str = include_str!("../../../../fixtures/s1/transcripts/variants.lines");
    const RAW_RESULTS: &str =
        include_str!("../../../../fixtures/s1/runs/peer_faults_results.lines");
    /// What the replies of the sessions are read against: the members of the stage-2 std
    /// pack's `supply@1` they name, written by hand from that declaration (the verbs' effects
    /// and confirmations, the readings' fields, units, values, not-known value and origin; a
    /// twin that answers them). Its groups, ratings and other members are left out: an open
    /// reply is read against the id and the channels only (`reply::opened`).
    const SUPPLY: &str = "type = \"supply@1\"
per_channel = true
safe = { verb = \"off\", confirm = \"output == off\" }

[verb.set]
effect = \"setpoint\"
confirmed_by = \"setpoint\"
[verb.set.param.voltage]
type = \"voltage\"
[verb.set.param.limit]
type = \"current\"

[verb.on]
effect = \"energize\"
requires_fresh = [\"setpoint\"]
confirmed_by = \"output\"
pair = \"output\"

[verb.off]
effect = \"de_energize\"
confirmed_by = \"output\"
pair = \"output\"

[reading.setpoint]
class = \"level\"
origin = \"setpoint_readback\"
poll_period = \"100 ms\"
[reading.setpoint.field.voltage]
unit = \"V\"
[reading.setpoint.field.limit]
unit = \"A\"

[reading.output]
class = \"level\"
values = [\"on\", \"off\", \"tripped\", \"unknown\"]
not_known = [\"unknown\"]
origin = \"setpoint_readback\"
poll_period = \"100 ms\"

[twin]
state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }
[twin.verb.set]
set = { voltage = \"{voltage}\", limit = \"{limit}\" }
[twin.verb.on]
set = { output = \"on\" }
[twin.verb.off]
set = { output = \"off\" }
[twin.reading.setpoint]
fields = { voltage = \"voltage\", limit = \"limit\" }
[twin.reading.output]
value = \"output\"
";
    /// The format line of the re-issued sessions `a_<id>`: the transcript format of bundle B,
    /// although the sessions hold bundle-A methods only (S2-C3 row j3).
    const SESSION_FORMAT: &str = "hbs-transcript 1 bundle B";

    /// One request line and the reply lines under it, with the line number of each reply.
    struct Exchange {
        request: Message,
        replies: Vec<(usize, Message)>,
    }

    impl Exchange {
        fn method(&self) -> Method {
            let MessageKind::Request { method, .. } = &self.request.kind else {
                panic!("not a request: {}", self.request.raw());
            };
            Method::parse(method).unwrap()
        }

        /// The params of an invoke request, read with the codec.
        fn invoke(&self) -> Invoke {
            assert_eq!(self.method(), Method::DeviceInvoke);
            Invoke::decode(self.request.field("params").unwrap())
                .unwrap()
                .value
        }
    }

    /// The exchanges of a file of `> ` and `< ` lines after its format line: each reply answers
    /// the nearest request above it.
    fn exchanges(text: &str, format: &str) -> Vec<Exchange> {
        let mut lines = text.lines().enumerate();
        assert_eq!(lines.next().map(|(_, line)| line), Some(format));
        let mut all: Vec<Exchange> = Vec::new();
        for (index, line) in lines {
            if let Some(request) = line.strip_prefix("> ") {
                all.push(Exchange {
                    request: Message::parse(request.as_bytes()).unwrap(),
                    replies: Vec::new(),
                });
            } else if let Some(reply) = line.strip_prefix("< ") {
                all.last_mut()
                    .unwrap()
                    .replies
                    .push((index + 1, Message::parse(reply.as_bytes()).unwrap()));
            } else {
                panic!("line {}: {line}", index + 1);
            }
        }
        all
    }

    fn supply() -> DeviceType {
        let tree = parse_toml(SUPPLY.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    fn detail(kind: &str, text: Option<&str>) -> Detail {
        Detail {
            kind: kind.to_owned(),
            text: text.map(str::to_owned),
        }
    }

    fn unknown(cause: UnknownCause, kind: &str, text: Option<&str>) -> CallReply {
        CallReply::Unknown {
            cause,
            detail: detail(kind, text),
        }
    }

    /// Not understood, with the received `result` or `error` member as its text.
    fn not_understood(text: &str) -> CallReply {
        unknown(UnknownCause::NotUnderstood, "not_understood", Some(text))
    }

    fn quantity(text: &str, units: &UnitTable) -> Value {
        Value::Quantity(Quantity::parse(text, units).unwrap())
    }

    fn at(earliest: Option<u64>, latest: u64) -> TimeInterval {
        TimeInterval {
            earliest: earliest.map(Nanos),
            latest: Nanos(latest),
        }
    }

    /// The `result` member of a reply line as `hbs_rpc` reads it from the line: what a record
    /// keeps of a reply it does not understand.
    fn result_member(line: &Message) -> &str {
        line.field("result").unwrap().get()
    }

    /// The `error` member of a reply line as `hbs_rpc` reads it from the line.
    fn error_member(line: &Message) -> &str {
        line.field("error").unwrap().get()
    }

    /// The only reply to the first request of `method` in the re-issued session `text`.
    fn first_reply(text: &str, method: Method) -> (Message, Message) {
        let exchange = exchanges(text, SESSION_FORMAT)
            .into_iter()
            .find(|exchange| exchange.method() == method)
            .unwrap();
        let [(_, reply)] = exchange.replies.as_slice() else {
            panic!("one reply per request in a session");
        };
        let reply = reply.clone();
        (exchange.request, reply)
    }

    #[test]
    fn every_reply_of_the_peer_faults_session_maps_as_the_table_says() {
        let supply = supply();
        let registry = Registry::new(vec![supply.clone()], UnitTable::product()).unwrap();
        let units = registry.units();
        // The type-set digest of `board_a` (`fixtures/s2/digests/runs.txt`, `types board_a`).
        let manifest = "b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91";
        let raw: Vec<&str> = RAW_RESULTS.lines().skip(1).collect();
        let readback = |field: &str, value: &str| Observed {
            name: name(field),
            value: quantity(value, units),
            origin: Origin::SetpointReadback,
            t: at(Some(0), 0),
            clock: ClockName::Virtual,
        };
        let output = |earliest: Option<u64>| Observed {
            name: name("output"),
            value: Value::Word(name("on")),
            origin: Origin::SetpointReadback,
            t: at(earliest, 0),
            clock: ClockName::Virtual,
        };
        // The invoke replies of the session in order, each with the verb or reading it answers.
        let calls = [
            ("set", CallReply::Done { values: vec![] }),
            (
                "setpoint",
                CallReply::Done {
                    values: vec![readback("voltage", "12 V"), readback("limit", "2 A")],
                },
            ),
            ("on", CallReply::Done { values: vec![] }),
            // The engine's release of the output the first test left held (the stage-2 std
            // pack's `supply` pairs `on` with `off`, S2-C decisions 31 items 5 and 6).
            ("off", CallReply::Done { values: vec![] }),
            (
                "set",
                CallReply::DeviceRejected {
                    detail: detail("rejected", None),
                },
            ),
            (
                "set",
                CallReply::Failed {
                    detail: detail("failed", None),
                },
            ),
            (
                "set",
                CallReply::NotSent {
                    detail: detail("not_sent", Some("port closed")),
                },
            ),
            (
                "set",
                CallReply::AdapterRejected {
                    detail: detail("rejected", Some("channel 1 is locked")),
                },
            ),
            (
                "off",
                unknown(
                    UnknownCause::AdapterSaidUnknown,
                    "outcome_unknown",
                    Some("no answer from the device"),
                ),
            ),
            ("off", unknown(UnknownCause::Io, "io", Some("read failed"))),
            ("output", not_understood(raw[0])),
            ("output", not_understood(raw[1])),
            (
                "output",
                CallReply::Done {
                    values: vec![output(None)],
                },
            ),
            (
                "output",
                CallReply::Done {
                    values: vec![output(Some(0))],
                },
            ),
        ];
        let mut calls = calls.into_iter();
        // The stage-2 twin reports the groups and ratings of the std pack's `supply`
        // (`hbs_cli.md` 11.3): in the order of the reply.
        let rating = |kind: &str, max: &str| Rating {
            kind: name(kind),
            min: None,
            max: Quantity::parse(max, units).unwrap(),
        };
        let twin = Opened {
            device: "d1".to_owned(),
            endpoint: "twin".to_owned(),
            channel: "1".to_owned(),
            ratings: vec![rating("voltage", "30 V"), rating("current", "5 A")],
            groups: vec![name("protection"), name("watchdog"), name("remote_sense")],
        };
        let mut seen = 0;
        for exchange in exchanges(SESSION, SESSION_FORMAT) {
            let [(_, reply)] = exchange.replies.as_slice() else {
                panic!("one reply per request in a session");
            };
            seen += 1;
            match exchange.method() {
                Method::Initialize => assert_eq!(initialized(reply, manifest), Ok(())),
                Method::DeviceOpen => {
                    assert_eq!(opened(reply, &supply, units), Ok(twin.clone()));
                }
                Method::DeviceSafePlan => assert_eq!(stored(reply, 1), ExchangeOutcome::Done),
                Method::DeviceInvoke => {
                    let request = exchange.invoke();
                    let (member, expected) = calls.next().unwrap();
                    assert_eq!(request.verb, member, "{}", exchange.request.raw());
                    let reading = supply
                        .readings
                        .iter()
                        .find(|reading| reading.name.as_str() == member);
                    let kind = match reading {
                        Some(_) => CallKind::Reading,
                        None => CallKind::Verb,
                    };
                    assert_eq!(
                        invoked(reply, kind, reading, units),
                        expected,
                        "{}",
                        reply.raw()
                    );
                }
                Method::DeviceSafe => assert_eq!(
                    safe_done(reply, "twin", "1"),
                    (
                        ExchangeOutcome::Done,
                        vec![SafeChannelResult {
                            channel: "1".to_owned(),
                            commanded: Some(false),
                        }]
                    )
                ),
                Method::DeviceClose | Method::Shutdown => assert_eq!(closed(reply), Closing::Done),
                Method::SimAdvance => panic!("the replay session has no sim.advance"),
                // Bundle B (contract 29b): the session of a stage-1 test file holds none of its
                // methods.
                Method::DeviceSubscribe
                | Method::DeviceMark
                | Method::DeviceCredit
                | Method::DeviceEvent
                | Method::Log => panic!("a session without a stream has no bundle-B method"),
                Method::DeviceCancel
                | Method::DeviceKick
                | Method::DeviceHealth
                | Method::TunnelWrite
                | Method::TunnelRead
                | Method::DriverDiscover => panic!("a stage-1 session has no bundle-C method"),
                Method::DeviceSessionStart
                | Method::DeviceSessionUpdate
                | Method::DeviceSessionRead
                | Method::DeviceSessionStop
                | Method::DeviceSessionEvent => {
                    panic!("a stage-1 session has no bundle-E method")
                }
            }
        }
        assert!(calls.next().is_none(), "every invoke reply was seen");
        assert_eq!(seen, 20);
    }

    /// A reading declared by hand with the fields of the done line of `variants.lines`.
    fn level(origin: Origin) -> Reading {
        let field = |field: &str, value_type: ValueType, unit: Option<&str>| ReadingField {
            name: name(field),
            value_type,
            unit: unit.map(|symbol| UnitTable::product().lookup(symbol).unwrap().clone()),
            limit: None,
            not_known: Vec::new(),
        };
        Reading {
            name: name("level"),
            group: None,
            class: ReadingClass::Level,
            origin,
            fields: vec![
                field("level", ValueType::Quantity(Dimension::Voltage), Some("V")),
                field(
                    "level_mv",
                    ValueType::Quantity(Dimension::Voltage),
                    Some("mV"),
                ),
                field("enabled", ValueType::Bool, None),
                field("count", ValueType::Int, None),
            ],
            default_field: None,
            params: Vec::new(),
            poll_period: Some(Nanos(100_000_000)),
            derived: None,
            title: None,
            help: None,
        }
    }

    #[test]
    fn every_reply_of_the_variants_maps_as_the_table_says() {
        let units = UnitTable::product();
        let supply = supply();
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let replies = |method: Method| -> Vec<(usize, Message)> {
            all.iter()
                .filter(|exchange| exchange.method() == method)
                .flat_map(|exchange| exchange.replies.iter().cloned())
                .collect()
        };
        let line = |method: Method, number: usize| -> Message {
            replies(method)
                .into_iter()
                .find(|(at, _)| *at == number)
                .map(|(_, message)| message)
                .unwrap_or_else(|| panic!("no reply at line {number}"))
        };

        // `initialize`: another protocol; an unknown member.
        let manifest = "1".repeat(64);
        assert_eq!(
            initialized(&line(Method::Initialize, 3), &manifest),
            Err(Why::Protocol("2".to_owned()))
        );
        let features = line(Method::Initialize, 4);
        assert_eq!(
            initialized(&features, &manifest),
            Err(Why::NotUnderstood(result_member(&features).to_owned()))
        );
        // The session's reply against another registry: another digest, by its text; and the
        // same reply with an empty digest, which no record can hold as a text.
        let (_, session) = first_reply(SESSION, Method::Initialize);
        let cited = "b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91";
        assert_eq!(
            initialized(&session, &manifest),
            Err(Why::Manifest(cited.to_owned()))
        );
        let empty = reply_like(session.raw(), cited, "");
        assert_eq!(
            initialized(&empty, &manifest),
            Err(Why::NotUnderstood(result_member(&empty).to_owned()))
        );

        // `device.open`: two channels is not a stage-1 answer.
        let two = line(Method::DeviceOpen, 6);
        assert_eq!(
            opened(&two, &supply, &UnitTable::product()),
            Err(Why::NotUnderstood(result_member(&two).to_owned()))
        );

        // `device.safe_plan`: the revision sent, and another one.
        let stored_two = line(Method::DeviceSafePlan, 9);
        assert_eq!(stored(&stored_two, 2), ExchangeOutcome::Done);
        assert_eq!(
            stored(&stored_two, 1),
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                detail: detail("not_understood", Some(result_member(&stored_two))),
            }
        );

        // `device.invoke` replies as the reply to a verb and to a reading.
        let invoke = |number: usize| line(Method::DeviceInvoke, number);
        let as_verb = |number: usize| invoked(&invoke(number), CallKind::Verb, None, &units);
        let measured = level(Origin::Acknowledged);
        let as_reading = |number: usize, reading: &Reading| {
            invoked(&invoke(number), CallKind::Reading, Some(reading), &units)
        };
        let unknown_result = |number: usize| not_understood(result_member(&invoke(number)));
        let unknown_error = |number: usize| not_understood(error_member(&invoke(number)));

        assert_eq!(as_verb(11), CallReply::Done { values: vec![] });
        assert_eq!(
            as_reading(11, &measured),
            unknown_result(11),
            "fields missing"
        );
        assert_eq!(
            as_verb(12),
            CallReply::DeviceRejected {
                detail: detail("rejected", None)
            }
        );
        assert_eq!(
            as_verb(13),
            CallReply::Failed {
                detail: detail("failed", None)
            }
        );
        assert_eq!(as_verb(14), unknown_result(14), "unknown outcome `partial`");
        assert_eq!(as_verb(15), unknown_result(15), "values in a verb's reply");
        let observed = |field: &str, value: Value, origin, t, clock| Observed {
            name: name(field),
            value,
            origin,
            t,
            clock,
        };
        assert_eq!(
            as_reading(15, &measured),
            CallReply::Done {
                values: vec![
                    observed(
                        "level",
                        Value::Quantity(Quantity {
                            value: Decimal::from_parts(150, 2).unwrap(),
                            unit: units.lookup("V").unwrap().clone(),
                        }),
                        Origin::Commanded,
                        at(Some(10), 20),
                        ClockName::Engine
                    ),
                    observed(
                        "level_mv",
                        quantity("1500 mV", &units),
                        Origin::Acknowledged,
                        at(None, 20),
                        ClockName::Adapter
                    ),
                    observed(
                        "enabled",
                        Value::Bool(true),
                        Origin::CommandedUnconfirmed,
                        at(Some(30), 40),
                        ClockName::Device
                    ),
                    observed(
                        "count",
                        Value::Int(-7),
                        Origin::Unknown,
                        at(Some(50), 50),
                        ClockName::Virtual
                    ),
                ]
            }
        );
        assert_eq!(
            as_reading(15, &level(Origin::Commanded)),
            unknown_result(15),
            "an origin above the declared one"
        );
        assert_eq!(
            as_reading(16, &measured),
            unknown_result(16),
            "an unknown origin and clock"
        );
        assert_eq!(
            as_reading(17, &measured),
            unknown_result(17),
            "an unknown member"
        );
        assert_eq!(as_verb(18), unknown_result(18), "an unknown member");
        assert_eq!(
            as_verb(19),
            CallReply::NotSent {
                detail: detail("not_sent", None)
            }
        );
        assert_eq!(
            as_verb(20),
            CallReply::AdapterRejected {
                detail: detail("rejected", None)
            }
        );
        assert_eq!(
            as_verb(21),
            unknown(UnknownCause::AdapterSaidUnknown, "outcome_unknown", None)
        );
        assert_eq!(as_verb(22), unknown(UnknownCause::Io, "io", None));
        assert_eq!(
            as_verb(23),
            CallReply::AdapterRejected {
                detail: detail("unsupported", Some("no member select"))
            }
        );
        assert_eq!(
            as_verb(24),
            CallReply::AdapterRejected {
                detail: detail("out_of_range", Some("count above 2"))
            }
        );
        assert_eq!(as_verb(25), unknown_error(25), "an unknown kind `busy`");
        assert_eq!(as_verb(26), unknown_error(26), "an unknown member");
        // The mapping does not depend on why the engine asked: an error reply maps the same for
        // a reading.
        assert_eq!(as_reading(23, &measured), as_verb(23));

        // `device.safe`: no channel; two channels where the role opened one.
        assert_eq!(
            safe_done(&line(Method::DeviceSafe, 28), "out1", "1"),
            (ExchangeOutcome::Done, vec![])
        );
        let both = line(Method::DeviceSafe, 29);
        assert_eq!(
            safe_done(&both, "out1", "1"),
            (
                ExchangeOutcome::Unknown {
                    cause: UnknownCause::NotUnderstood,
                    detail: detail("not_understood", Some(result_member(&both))),
                },
                vec![]
            )
        );
    }

    #[test]
    fn a_safe_reply_that_names_the_opened_channel_twice_is_not_understood() {
        // The session's reply to `device.safe` with its one entry twice: as it came, and with
        // the second entry saying the opposite, in both orders (FB-8: what the reply says of
        // the channel must not depend on which entry is taken).
        let (_, reply) = first_reply(SESSION, Method::DeviceSafe);
        let raw = result_member(&reply).to_owned();
        let entry = &raw[raw.find('[').unwrap() + 1..raw.rfind(']').unwrap()];
        assert_eq!(entry.matches("false").count(), 1, "{entry}");
        let opposite = entry.replace("false", "true");
        let one = format!("[{entry}]");
        for (first, second) in [(entry, entry), (entry, &*opposite), (&*opposite, entry)] {
            let twice = reply_like(reply.raw(), &one, &format!("[{first},{second}]"));
            assert_eq!(
                safe_done(&twice, "twin", "1"),
                (
                    ExchangeOutcome::Unknown {
                        cause: UnknownCause::NotUnderstood,
                        detail: detail("not_understood", Some(result_member(&twice))),
                    },
                    vec![]
                ),
                "{}",
                twice.raw()
            );
        }
        // Each entry alone is understood.
        let alone = reply_like(reply.raw(), &one, &format!("[{opposite}]"));
        assert_eq!(
            safe_done(&alone, "twin", "1"),
            (
                ExchangeOutcome::Done,
                vec![SafeChannelResult {
                    channel: "1".to_owned(),
                    commanded: Some(true),
                }]
            )
        );
    }

    /// A reply line of a request, built from the session's text with one member changed by
    /// hand.
    fn reply_like(line: &str, from: &str, to: &str) -> Message {
        assert_eq!(line.matches(from).count(), 1, "{from} once in {line}");
        Message::parse(line.replacen(from, to, 1).as_bytes()).unwrap()
    }

    #[test]
    fn an_error_reply_with_an_empty_detail_is_not_understood() {
        // Decision 12 of package S1-C (S1-12 2): a record cannot hold an empty text.
        let units = UnitTable::product();
        let session = exchanges(SESSION, SESSION_FORMAT);
        let refusal = session
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .map(|(_, reply)| reply.raw())
            .find(|raw| raw.contains("channel 1 is locked"))
            .unwrap();
        let empty = reply_like(refusal, "channel 1 is locked", "");
        assert_eq!(
            invoked(&empty, CallKind::Verb, None, &units),
            not_understood(error_member(&empty))
        );
        assert_eq!(
            stored(&empty, 1),
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                detail: detail("not_understood", Some(error_member(&empty))),
            }
        );
        assert_eq!(
            closed(&empty),
            Closing::NotUnderstood(error_member(&empty).to_owned())
        );
        assert_eq!(
            closed(&reply_like(refusal, "channel 1 is locked", "busy")),
            Closing::Answered {
                kind: "rejected",
                detail: Some("busy".to_owned())
            }
        );
    }

    const PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");

    #[test]
    fn a_time_reply_counts_only_when_it_delivered_the_time_asked_for() {
        // The reply to the first advance of the `pass` session, for the time it was asked for
        // and for another one; and an error reply. A session without a subscription
        // (`hbs_cli.md` 11.2).
        let (request, reply) = first_reply(PASS, Method::SimAdvance);
        let to_ns = SimAdvance::decode(request.field("params").unwrap())
            .unwrap()
            .value
            .to_ns;
        let plain = |to: u64| Advance {
            from: Nanos(0),
            to: Nanos(to),
            now: Nanos(0),
            subscribed: false,
            streams: 0,
        };
        assert_eq!(advanced(&reply, &plain(to_ns)), Ok(Nanos(to_ns)));
        let lost = Err(Why::NotUnderstood(result_member(&reply).to_owned()));
        assert_eq!(advanced(&reply, &plain(to_ns + 1)), lost);
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let refusal = all
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .find(|(number, _)| *number == 24)
            .map(|(_, reply)| reply.clone())
            .unwrap();
        assert_eq!(
            advanced(&refusal, &plain(to_ns)),
            Err(Why::NotUnderstood(error_member(&refusal).to_owned()))
        );
    }

    #[test]
    fn a_session_with_a_subscription_takes_an_early_stop_only_after_a_message() {
        // V5 (`hbs_wire.md` 6.1, `hbs_cli.md` 11.3) on the same reply, `x` its time: the slips
        // this catches are an early stop taken without a message under it, a time not later
        // than the one before, a time past the one asked for, and a time before the instant of
        // a message handed over under it (the engine's clock would go back).
        let (request, reply) = first_reply(PASS, Method::SimAdvance);
        let x = SimAdvance::decode(request.field("params").unwrap())
            .unwrap()
            .value
            .to_ns;
        let lost = Err(Why::NotUnderstood(result_member(&reply).to_owned()));
        let with = |from: u64, to: u64, now: u64, streams: usize| Advance {
            from: Nanos(from),
            to: Nanos(to),
            now: Nanos(now),
            subscribed: true,
            streams,
        };
        assert_eq!(advanced(&reply, &with(0, x, 0, 0)), Ok(Nanos(x)));
        assert_eq!(advanced(&reply, &with(0, x + 5, x, 1)), Ok(Nanos(x)));
        assert_eq!(advanced(&reply, &with(0, x + 5, 0, 0)), lost);
        assert_eq!(advanced(&reply, &with(x, x, x, 0)), lost);
        assert_eq!(advanced(&reply, &with(0, x - 1, 0, 1)), lost);
        assert_eq!(advanced(&reply, &with(0, x + 5, x + 1, 1)), lost);
    }

    #[test]
    fn multiple_reported_endpoints_keep_separate_facts_and_missing_wiring_names_the_device() {
        let (_, original) = first_reply(SESSION, Method::DeviceOpen);
        let transcript = include_str!("../../../../fixtures/s4/control/endpoint-open.lines");
        let mut lines = transcript.lines();
        assert_eq!(lines.next(), Some("hbs-lines 1 bundle C"));
        let other =
            Message::parse(lines.next().unwrap().strip_prefix("< ").unwrap().as_bytes()).unwrap();
        assert!(lines.next().is_none());
        let declaration = hbs_link::TypeDeclaration {
            id: supply().id,
            per_channel: true,
        };
        let parse = |msg: &Message, wired: &[&str]| {
            hbs_link::reply::opened_device(
                msg,
                &name("example_device"),
                wired,
                &declaration,
                &UnitTable::product(),
            )
        };
        let err = parse(&original, &["twin", "other"]);
        assert!(
            matches!(err,Err(Why::NotUnderstood(ref reason)) if ["example_device","twin","other"].iter().all(|v|reason.contains(v)))
        );
        for wired in [vec!["twin"], vec!["twin", "other"]] {
            let facts = parse(&other, &wired).expect("two named endpoints");
            let first = facts.endpoint(&name("other")).unwrap();
            assert_eq!(first.groups, [name("protection")]);
            assert_eq!(first.ratings.len(), 1);
            assert_eq!(first.ratings[0].kind, name("voltage"));
            assert_eq!(first.ratings[0].max.value.to_string(), "7");
            let second = facts.endpoint(&name("twin")).unwrap();
            assert!(second.groups.is_empty() && second.ratings.is_empty());
            assert_eq!(
                facts
                    .endpoints
                    .iter()
                    .map(|e| (e.id.as_str(), e.channels.as_slice()))
                    .collect::<Vec<_>>(),
                [
                    ("other", ["1".to_owned()].as_slice()),
                    ("twin", ["1".to_owned()].as_slice())
                ]
            );
        }
        let old = include_str!("../../../../fixtures/s3/transcripts/multiple-endpoints.lines");
        let invalid_ratings = Message::parse(
            old.lines()
                .nth(1)
                .unwrap()
                .strip_prefix("< ")
                .unwrap()
                .as_bytes(),
        )
        .unwrap();
        assert!(parse(&invalid_ratings, &["twin", "other"]).is_err());
        let duplicate = reply_like(other.raw(), "other", "twin");
        assert!(parse(&duplicate, &["twin"]).is_err());
    }

    #[test]
    fn safety_replies_with_equal_local_channels_must_match_both_endpoints() {
        let bytes = include_str!("../../../../fixtures/s4/control/endpoint-safety.lines");
        let mut lines = bytes.lines();
        assert_eq!(lines.next(), Some("hbs-lines 1 bundle C"));
        let replies: Vec<_> = lines
            .map(|l| Message::parse(l.strip_prefix("< ").unwrap().as_bytes()).unwrap())
            .collect();
        let addresses = [
            ("left".to_owned(), "1".to_owned()),
            ("right".to_owned(), "1".to_owned()),
        ];
        let (outcome, results) = hbs_link::reply::session_safe(&replies[0], &addresses);
        assert_eq!(outcome, ExchangeOutcome::Done);
        assert_eq!(
            results
                .iter()
                .map(|e| (e.endpoint.as_str(), e.channel.as_str(), e.commanded))
                .collect::<Vec<_>>(),
            [("right", "1", Some(false)), ("left", "1", Some(true))]
        );
        for reply in &replies[1..] {
            let (outcome, results) = hbs_link::reply::session_safe(reply, &addresses);
            assert!(matches!(outcome, ExchangeOutcome::Unknown { .. }));
            assert!(results.is_empty());
        }
    }
    #[test]
    fn the_open_reply_must_be_one_endpoint_of_the_role_type_with_one_channel() {
        let (_, message) = first_reply(SESSION, Method::DeviceOpen);
        let units = UnitTable::product();
        let mut other = supply();
        other.id = TypeId::parse("supply@2").unwrap();
        assert_eq!(
            opened(&message, &other, &units),
            Err(Why::NotUnderstood(result_member(&message).to_owned()))
        );
        let none = reply_like(message.raw(), "[\"1\"]", "[]");
        assert_eq!(
            opened(&none, &supply(), &units),
            Err(Why::NotUnderstood(result_member(&none).to_owned()))
        );
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let refusal = all
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .find(|(number, _)| *number == 23)
            .map(|(_, reply)| reply.clone())
            .unwrap();
        assert_eq!(
            opened(&refusal, &supply(), &units),
            Err(Why::Answered {
                kind: ErrorKind::Unsupported,
                text: Some("no member select".to_owned())
            })
        );
    }
}
