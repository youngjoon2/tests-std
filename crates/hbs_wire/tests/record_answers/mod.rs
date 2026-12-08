//! What package S2-C3 row j0 and the S2-C3 fix round added to the record codec, as S2-N12 writes
//! and reads it (`hbs_wire.md` 19, 22, `hbs_record.md` 18, 19). Row j0 wrote these as refusal
//! tests; S2-N12 turned them into body tests:
//!
//! - the labels row j0 added (`ReadCause::Identity`, `FaultKind::IdentityMismatch`) are read and
//!   written with their spellings, through the closed tables of `hbs_record`;
//! - every member row j0 added (a refused read, the refusals of preflight, the reason of a safe
//!   plan that sends nothing, the refusals of a stage-2 check) and the data of a refusing
//!   diagnostic (`fix.md` C3) are written in their place, in hand-written bytes, and read back;
//!   what an error, an outcome or a plan leaves out is neither written nor read;
//! - the simulator's units input is the spelling of the header's `units` member, and its unit
//!   table is the record's.
//!
//! Each test names the slip it catches in its comment.

use hbs_record::fixtures::{TEXT_RUN_DEMO_FAN_LIMIT, TEXT_RUN_LIMIT_STATIC, TEXT_RUN_SIM_LOST};
use hbs_record::{
    ActionOutcome, Event, EventBody, FaultKind, IdentityCause, IdentityNote, ImageCause, PackUnit,
    PreconditionCause, PreflightRefusal, ReadCause, RefusalError, RefusedAbout, RefusedPlace,
    RegionNote, SafeNothing, UnfitArg,
};
use hbs_schema::fixtures::{decimal, digest, name, type_name};
use hbs_schema::{AddressRange, Digest, EffectClass, UnitDecl, UnitTable, Value};
use hbs_text::{ByteRange, Position};
use hbs_wire::WireError;
use hbs_wire::record::{
    decode_line, decode_units, encode_line, encode_units, pack_unit_table, unit_table,
};

/// Line `number` (1-based) of the reference record `sim_lost`, read with the product table.
fn sim_lost(number: usize) -> (&'static str, Event) {
    let Some(line) = TEXT_RUN_SIM_LOST.lines().nth(number - 1) else {
        panic!("sim_lost has no line {number}");
    };
    match decode_line(line, &UnitTable::product()) {
        Ok(received) => (line, received.value),
        Err(error) => panic!("{error:?}: {line}"),
    }
}

fn refused_to_write(event: &Event) -> bool {
    matches!(
        encode_line(event, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    )
}

/// The event is written as `line` and `line` is read as the event, with no unknown member.
fn both_ways(context: &str, event: &Event, line: &str) {
    assert_eq!(
        encode_line(event, &UnitTable::product()).as_deref(),
        Ok(line),
        "{context}: written"
    );
    match decode_line(line, &UnitTable::product()) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{context}");
            assert_eq!(&received.value, event, "{context}: read");
        }
        Err(error) => panic!("{context}: {error:?}: {line}"),
    }
}

/// The two labels row j0 added go through the closed tables both ways.
/// Catches: a spelling missing from `hbs_record`'s table (the line would not read), a writer
/// that spells the label another way.
#[test]
fn the_labels_row_j0_added_are_read_and_written_with_their_spellings() {
    let (line, _) = sim_lost(8);
    let changed = line.replacen("\"port_lost\"", "\"identity_mismatch\"", 1);
    let received = match decode_line(&changed, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {changed}"),
    };
    let EventBody::Fault(fault) = &received.value.body else {
        panic!("line 8 of sim_lost is a fault");
    };
    assert_eq!(fault.kind, FaultKind::IdentityMismatch);
    assert_eq!(
        encode_line(&received.value, &UnitTable::product()).as_deref(),
        Ok(changed.as_str())
    );

    let (line, _) = sim_lost(5);
    let changed = line.replacen("\"precondition\"", "\"identity\"", 1);
    let received = match decode_line(&changed, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {changed}"),
    };
    let EventBody::Read(read) = &received.value.body else {
        panic!("line 5 of sim_lost is a read");
    };
    assert_eq!(read.cause, ReadCause::Identity);
    assert_eq!(
        encode_line(&received.value, &UnitTable::product()).as_deref(),
        Ok(changed.as_str())
    );
}

/// The read of line 7 of `sim_lost`, refused by the guard with `refusal`.
fn refused_read(refusal: RefusalError) -> Event {
    let (_, mut event) = sim_lost(7);
    let EventBody::Read(read) = &mut event.body else {
        panic!("line 7 of sim_lost is a read");
    };
    read.outcome = ActionOutcome::Refused(refusal);
    read.t = None;
    read.clock = None;
    read.detail = None;
    event
}

const STEP_9: &str = r#""step":{"in":"sha256:c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e","line":9,"path":["file","test:1"]}"#;

/// A read the guard refused is a `read` line with the outcome `refused`, the `error` of an
/// action line and its member (`detail` {`kind`} for `effect_refused`), and no time, values or
/// detail of the other side (`hbs_record.md` 18.1).
/// Catches: a refused read written without its refusal or with a time, read as some outcome of
/// an exchange, read with values or a detail of the other side, or an `effect_refused` read
/// written or read without the class its `detail` carries.
#[test]
fn a_refused_read_is_read_and_written_with_its_refusal() {
    let event = refused_read(RefusalError::GroupNotOffered {
        group: name("protection"),
    });
    both_ways(
        "a refused read",
        &event,
        &format!(
            r#"{{"k":"read","n":6,{STEP_9},"reading":"main.current","cause":"window","outcome":"refused","error":"group_not_offered","group":"protection","source":"simulated"}}"#
        ),
    );
    // A read the guard refused by its effect class carries what a refused action carries:
    // `error` and the class in `detail` {`kind`} (`hbs_record.md` 4.6, 18.1; S2-C decisions 44
    // C2). It is still no detail of the other side: `ReadEvent::detail` stays `None`.
    both_ways(
        "a read refused by its effect class",
        &refused_read(RefusalError::EffectRefused {
            effect: EffectClass::Destructive,
        }),
        &format!(
            r#"{{"k":"read","n":6,{STEP_9},"reading":"main.current","cause":"window","outcome":"refused","error":"effect_refused","detail":{{"kind":"destructive"}},"source":"simulated"}}"#
        ),
    );
    let mut timed = event.clone();
    if let EventBody::Read(read) = &mut timed.body {
        read.t = Some(hbs_schema::TimeSpan {
            start: hbs_schema::Nanos(0),
            end: hbs_schema::Nanos(0),
        });
        read.clock = Some(hbs_schema::ClockName::Virtual);
    }
    assert!(refused_to_write(&timed));
    let (line, _) = sim_lost(7);
    for (from, to, field) in [
        (
            r#""outcome":"unknown","detail":{"kind":"reply_lost"}"#,
            r#""outcome":"refused","error":"group_not_offered","group":"protection""#,
            "t",
        ),
        (
            r#""t":[0,0],"clock":"virtual","outcome":"unknown","detail":{"kind":"reply_lost"}"#,
            r#""outcome":"refused","error":"group_not_offered","group":"protection","values":{"current":{"value":"0","unit":"A","origin":"measured","t":[0,0],"clock":"virtual"}}"#,
            "values",
        ),
        (
            r#""t":[0,0],"clock":"virtual","outcome":"unknown","detail":{"kind":"reply_lost"}"#,
            r#""outcome":"refused","error":"group_not_offered","group":"protection","detail":{"kind":"reply_lost"}"#,
            "detail",
        ),
        (
            r#""t":[0,0],"clock":"virtual","outcome":"unknown","detail":{"kind":"reply_lost"}"#,
            r#""outcome":"refused""#,
            "error",
        ),
        (
            r#""outcome":"unknown""#,
            r#""outcome":"unknown","group":"protection""#,
            "group",
        ),
    ] {
        assert_eq!(line.matches(from).count(), 1, "{from}");
        let changed = line.replacen(from, to, 1);
        let error = decode_line(&changed, &UnitTable::product()).err();
        let expected = if field == "error" {
            WireError::Missing { field }
        } else {
            WireError::WrongType { field }
        };
        assert_eq!(error, Some(expected), "{changed}");
    }
}

/// The action of `sim_lost` (its first), refused by the guard with `refusal`.
fn refused_action(refusal: RefusalError) -> Event {
    let Some(index) = TEXT_RUN_SIM_LOST
        .lines()
        .position(|line| line.contains("\"k\":\"action\""))
    else {
        panic!("sim_lost has an action line");
    };
    let (_, mut event) = sim_lost(index + 1);
    let EventBody::Action(line) = &mut event.body else {
        panic!("an action line");
    };
    line.outcome = ActionOutcome::Refused(refusal);
    line.t = None;
    line.clock = None;
    line.detail = None;
    event
}

const STEP_6: &str = r#""step":{"in":"sha256:c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e","line":6,"path":["file","test:1","setup"]}"#;
const ARGS: &str =
    r#""args":{"voltage":{"value":"12","unit":"V"},"limit":{"value":"2","unit":"A"}}"#;

/// The refusals of the stage-2 guard in the members of `hbs_record.md` 18.1, written by hand;
/// the addresses of `outside_region` are address values, as the line's `args` spell an address
/// (F32 of the S2-C3 review).
/// Catches: a member written in another place, order or spelling, an address written as a bare
/// number, the optional image name written when absent, a cause of one table read as another,
/// a unit value taken for an address or refused with another field when the table does not
/// hold its symbol (`V` of the product table and `rpm` outside it give the same answer).
#[test]
fn every_refusal_of_the_stage_two_guard_is_written_in_its_members_and_read_back() {
    let line = |members: &str| {
        format!(
            r#"{{"k":"action","n":3,{STEP_6},"verb":"main.set",{ARGS},"outcome":"refused",{members},"source":"simulated"}}"#
        )
    };
    let cases = [
        (
            RefusalError::GroupNotOffered {
                group: name("flash"),
            },
            r#""error":"group_not_offered","group":"flash""#.to_owned(),
        ),
        (
            RefusalError::OutsideRegion(vec![
                RegionNote {
                    from: "arg:addr".to_owned(),
                    range: AddressRange {
                        first: 536_805_376,
                        last: 536_805_376,
                    },
                },
                RegionNote {
                    from: "arg:image".to_owned(),
                    range: AddressRange {
                        first: 134_217_728,
                        last: 134_283_263,
                    },
                },
            ]),
            r#""error":"outside_region","region":[{"from":"arg:addr","first":{"value":"536805376","as":"address"},"last":{"value":"536805376","as":"address"}},{"from":"arg:image","first":{"value":"134217728","as":"address"},"last":{"value":"134283263","as":"address"}}]"#.to_owned(),
        ),
        (
            RefusalError::ImageUnavailable {
                from: "arg:image".to_owned(),
                image: Some(name("app")),
                cause: ImageCause::Unreadable,
            },
            r#""error":"image_unavailable","image":{"from":"arg:image","name":"app","cause":"unreadable"}"#.to_owned(),
        ),
        (
            RefusalError::ImageUnavailable {
                from: "arg:image".to_owned(),
                image: None,
                cause: ImageCause::NoEntry,
            },
            r#""error":"image_unavailable","image":{"from":"arg:image","cause":"no_entry"}"#
                .to_owned(),
        ),
        (
            RefusalError::ImageUnavailable {
                from: "arg:image".to_owned(),
                image: Some(name("app")),
                cause: ImageCause::NoSegments,
            },
            r#""error":"image_unavailable","image":{"from":"arg:image","name":"app","cause":"no_segments"}"#.to_owned(),
        ),
        (
            RefusalError::IdentityMismatch(Box::new(IdentityNote {
                check: 2,
                field: name("read32"),
                expected: vec![Value::Int(10).into(), Value::Int(20).into()],
                got: Value::Int(30).into(),
            })),
            r#""error":"identity_mismatch","identity":{"check":2,"field":"read32","expected":[{"value":"10","as":"int"},{"value":"20","as":"int"}],"got":{"value":"30","as":"int"}}"#.to_owned(),
        ),
        (
            RefusalError::IdentityUnverified {
                check: 1,
                cause: IdentityCause::ReadRefused,
            },
            r#""error":"identity_unverified","identity":{"check":1,"cause":"read_refused"}"#
                .to_owned(),
        ),
        (
            RefusalError::PreconditionUnverified {
                reading: name("setpoint"),
                cause: PreconditionCause::ReadRefused,
            },
            r#""error":"precondition_unverified","precondition":{"reading":"setpoint","cause":"read_refused"}"#.to_owned(),
        ),
        // Decision 47's C9 (package S2-N14's fix round): each argument whose value its
        // parameter does not declare, in argument order, with the value as the call held it.
        (
            RefusalError::ArgUnfit(vec![
                UnfitArg {
                    from: "arg:addr".to_owned(),
                    got: Value::Int(536_870_912).into(),
                },
                UnfitArg {
                    from: "arg:image".to_owned(),
                    got: Value::Text("app.elf".to_owned()).into(),
                },
            ]),
            r#""error":"arg_unfit","refusal":[{"from":"arg:addr","got":{"value":"536870912","as":"int"}},{"from":"arg:image","got":{"value":"app.elf","as":"text"}}]"#.to_owned(),
        ),
    ];
    for (refusal, members) in cases {
        both_ways(
            refusal.as_str(),
            &refused_action(refusal.clone()),
            &line(&members),
        );
    }
    // An `outside_region` or an `arg_unfit` without an entry says nothing and is not written.
    assert!(refused_to_write(&refused_action(
        RefusalError::OutsideRegion(Vec::new())
    )));
    assert!(refused_to_write(&refused_action(RefusalError::ArgUnfit(
        Vec::new()
    ))));
    // A member another error carries is the wrong one; an address that is no address value
    // is no address.
    for (members, error) in [
        (
            r#""error":"group_not_offered","group":"flash","region":[]"#,
            WireError::WrongType { field: "region" },
        ),
        (
            r#""error":"identity_unverified","identity":{"check":1,"cause":"read_refused"},"group":"flash""#,
            WireError::WrongType { field: "group" },
        ),
        (
            r#""error":"outside_region","region":[{"from":"arg:addr","first":{"value":"5","as":"int"},"last":{"value":"5","as":"address"}}]"#,
            WireError::WrongType { field: "as" },
        ),
        (
            r#""error":"outside_region","region":[{"from":"arg:addr","first":{"value":"5"},"last":{"value":"5","as":"address"}}]"#,
            WireError::Missing { field: "as" },
        ),
        // A unit value is no address, whether the table holds its symbol or not
        // (`hbs_wire.md` 16 row 56): both give the answer of a value of the wrong kind.
        (
            r#""error":"outside_region","region":[{"from":"arg:addr","first":{"value":"V","as":"unit"},"last":{"value":"5","as":"address"}}]"#,
            WireError::WrongType { field: "as" },
        ),
        (
            r#""error":"outside_region","region":[{"from":"arg:addr","first":{"value":"5","as":"address"},"last":{"value":"rpm","as":"unit"}}]"#,
            WireError::WrongType { field: "as" },
        ),
        (
            r#""error":"outside_region","region":[]"#,
            WireError::WrongType { field: "region" },
        ),
        (
            r#""error":"identity_unverified","identity":{"check":1,"cause":"read_lost"}"#,
            WireError::WrongType { field: "cause" },
        ),
        (
            r#""error":"group_not_offered""#,
            WireError::Missing { field: "group" },
        ),
        (
            r#""error":"arg_unfit","refusal":[]"#,
            WireError::WrongType { field: "refusal" },
        ),
        (
            r#""error":"arg_unfit","region":[{"from":"arg:addr","first":{"value":"5","as":"address"},"last":{"value":"5","as":"address"}}]"#,
            WireError::WrongType { field: "region" },
        ),
        (
            r#""error":"arg_unfit","refusal":[{"from":"arg:addr"}]"#,
            WireError::Missing { field: "got" },
        ),
    ] {
        assert_eq!(
            decode_line(&line(members), &UnitTable::product()).err(),
            Some(error),
            "{members}"
        );
    }
}

/// The reason of a safe plan that sends nothing (`hbs_record.md` 18.1), and the refusals of
/// preflight with and without a place.
/// Catches: the reason dropped or written in another form, a position on `none_declared`, a
/// reason on a plan with entries, a refusal's place written in part or read in part.
#[test]
fn a_plan_that_sends_nothing_and_the_refusals_of_preflight_are_written_and_read_back() {
    let (line, plan) = sim_lost(2);
    let mut leave = plan.clone();
    let EventBody::SafePlan(safe_plan) = &mut leave.body else {
        panic!("line 2 of sim_lost is a safe plan");
    };
    safe_plan.plan.clear();
    safe_plan.nothing = Some(SafeNothing::Position(name("leave")));
    let empty = line.replacen(
        r#""plan":[{"channel":"1","target":"off","delay_ms":0,"grace_ms":0}]"#,
        r#""plan":[]"#,
        1,
    );
    let end = ",\"source\":\"simulated\"}";
    let with = |members: &str| empty.replacen(end, &format!("{members}{end}"), 1);
    both_ways(
        "position",
        &leave,
        &with(r#","nothing":{"reason":"position","position":"leave"}"#),
    );
    let mut none = leave.clone();
    if let EventBody::SafePlan(safe_plan) = &mut none.body {
        safe_plan.nothing = Some(SafeNothing::NoneDeclared);
    }
    both_ways(
        "none declared",
        &none,
        &with(r#","nothing":{"reason":"none_declared"}"#),
    );
    let mut entries = plan;
    if let EventBody::SafePlan(safe_plan) = &mut entries.body {
        safe_plan.nothing = Some(SafeNothing::NoneDeclared);
    }
    assert!(refused_to_write(&entries));
    for (text, field) in [
        (
            line.replacen(
                end,
                &format!(r#","nothing":{{"reason":"none_declared"}}{end}"#),
                1,
            ),
            "nothing",
        ),
        (
            with(r#","nothing":{"reason":"none_declared","position":"leave"}"#),
            "position",
        ),
        (with(r#","nothing":{"reason":"later"}"#), "reason"),
        (with(r#","nothing":{}"#), "nothing"),
    ] {
        assert_eq!(
            decode_line(&text, &UnitTable::product()).err(),
            Some(WireError::WrongType { field }),
            "{text}"
        );
    }

    let input = digest('5');
    let refused = Event {
        n: 1,
        source: hbs_schema::Source::Simulated,
        body: EventBody::Refused(hbs_record::Refused {
            session: None,
            stage: hbs_record::RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: vec![
                PreflightRefusal {
                    kind: "image-missing".to_owned(),
                    subject: "app".to_owned(),
                    place: None,
                },
                PreflightRefusal {
                    kind: "twin-missing".to_owned(),
                    subject: "probe".to_owned(),
                    place: Some(RefusedPlace {
                        input: input.clone(),
                        position: Position { line: 4, column: 3 },
                        range: ByteRange { start: 40, end: 52 },
                    }),
                },
            ],
        }),
        redacted: None,
    };
    let text = format!(
        r#"{{"k":"refused","n":1,"stage":"preflight","diagnostics":[],"refusals":[{{"kind":"image-missing","subject":"app"}},{{"kind":"twin-missing","subject":"probe","in":"{}","line":4,"column":3,"range":[40,52]}}],"source":"simulated"}}"#,
        input.as_str()
    );
    both_ways("refusals", &refused, &text);
    let part = text.replacen(r#","column":3,"range":[40,52]"#, "", 1);
    assert_eq!(
        decode_line(&part, &UnitTable::product()).err(),
        Some(WireError::Missing { field: "column" })
    );
    let alone = text.replacen(&format!(r#""in":"{}","#, input.as_str()), "", 1);
    assert_eq!(
        decode_line(&alone, &UnitTable::product()).err(),
        Some(WireError::Missing { field: "in" })
    );
}

/// The data of a refusing diagnostic besides its limit note (`hbs_record.md` 19.2: `profile`,
/// `safe_order`, `file`; package S2-C3's fix round, `fix.md` C3), after `exceeded`, in its three
/// forms; the other combinations are no form.
/// Catches: a writer that drops the profile, the name or the file from the bytes (the line would
/// read back as a diagnostic that names none), writes them in another place, a reader that
/// takes `safe_order` without its profile or a file beside a profile.
#[test]
fn the_data_of_a_refusing_diagnostic_is_written_after_its_note_and_read_back() {
    let Some(line) = TEXT_RUN_LIMIT_STATIC.lines().nth(1) else {
        panic!("limit_static has a refused line");
    };
    let received = match decode_line(line, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {line}"),
    };
    let earlier = match Digest::new(&format!("sha256:{}", "d".repeat(64))) {
        Some(earlier) => earlier,
        None => panic!("a digest"),
    };
    let close = "\"from\":\"arg:voltage\"}";
    assert_eq!(line.matches(close).count(), 1);
    let with = |members: &str| line.replacen(close, &format!("{close}{members}"), 1);
    for (about, members) in [
        (
            RefusedAbout::Profile(name("ecu_b")),
            r#","profile":"ecu_b""#.to_owned(),
        ),
        (
            RefusedAbout::SafeOrder {
                profile: name("ecu_a"),
                name: name("fan"),
            },
            r#","profile":"ecu_a","safe_order":"fan""#.to_owned(),
        ),
        (
            RefusedAbout::File(earlier.clone()),
            format!(r#","file":"{}""#, earlier.as_str()),
        ),
    ] {
        let mut event = received.value.clone();
        let EventBody::Refused(refused) = &mut event.body else {
            panic!("line 2 of limit_static is a refused line");
        };
        let Some(diagnostic) = refused.diagnostics.first_mut() else {
            panic!("the refused line of limit_static has a diagnostic");
        };
        diagnostic.about = Some(about.clone());
        both_ways(&format!("{about:?}"), &event, &with(&members));
    }
    for (members, error) in [
        (
            r#","safe_order":"fan""#.to_owned(),
            WireError::Missing { field: "profile" },
        ),
        (
            format!(r#","profile":"ecu_b","file":"{}""#, earlier.as_str()),
            WireError::WrongType { field: "file" },
        ),
        (
            r#","file":"ecu_b""#.to_owned(),
            WireError::WrongType { field: "file" },
        ),
        (
            r#","profile":"ecu b""#.to_owned(),
            WireError::WrongType { field: "profile" },
        ),
    ] {
        assert_eq!(
            decode_line(&with(&members), &UnitTable::product()).err(),
            Some(error),
            "{members}"
        );
    }
}

fn rpm_of(pack: &str, symbol: &str) -> PackUnit {
    PackUnit {
        pack: type_name(pack),
        unit: UnitDecl {
            symbol: symbol.to_owned(),
            dimension: format!("{pack}.rotation"),
            factor: decimal(1, 0),
        },
    }
}

/// The units input is the header's `units` member as one JSON array and one LF (`hbs_wire.md`
/// 19.2): the bytes of `demo_fan_limit`'s header member, read back in the order written.
/// Catches: another spelling than the header's (the simulator and the record would read other
/// bytes), a lost order, a missing line ending.
#[test]
fn the_units_input_is_the_spelling_of_the_headers_units_member() {
    let Some(header) = TEXT_RUN_DEMO_FAN_LIMIT.lines().next() else {
        panic!("demo_fan_limit has a header");
    };
    let start = "\"units\":";
    let Some(at) = header.find(start) else {
        panic!("the header of demo_fan_limit declares units");
    };
    let rest = &header[at + start.len()..];
    let Some(end) = rest.find(']') else {
        panic!("the units member ends");
    };
    let member = &rest[..=end];
    let EventBody::Header(read) = (match decode_line(header, &UnitTable::product()) {
        Ok(received) => received.value.body,
        Err(error) => panic!("{error:?}"),
    }) else {
        panic!("the first line is the header");
    };
    assert_eq!(
        encode_units(&read.units).as_deref(),
        Ok(format!("{member}\n").as_str())
    );
    assert_eq!(decode_units(&format!("{member}\n")), Ok(read.units.clone()));
    let two = vec![rpm_of("zeta", "zrpm"), rpm_of("alpha", "arpm")];
    let text = r#"[{"pack":"zeta","symbol":"zrpm","dimension":"zeta.rotation","factor":"1"},{"pack":"alpha","symbol":"arpm","dimension":"alpha.rotation","factor":"1"}]
"#;
    assert_eq!(encode_units(&two).as_deref(), Ok(text));
    assert_eq!(decode_units(text), Ok(two));
    assert_eq!(encode_units(&[]).as_deref(), Ok("[]\n"));
    assert_eq!(decode_units("[]\n"), Ok(Vec::new()));
}

/// A units input is read as written or not at all (`hbs_wire.md` 19.2): a member this version
/// does not know, a pack that is no type name and a factor that is no decimal in its standard
/// spelling are `WrongType`; a declaration `with_units` would leave out is read as written.
/// Catches: an input read with a member dropped, a factor rewritten, a declaration checked here
/// that the table must report.
#[test]
fn a_units_input_is_read_as_written_or_refused() {
    for (text, error) in [
        ("[]", WireError::WrongType { field: "units" }),
        ("[]\n\n", WireError::WrongType { field: "units" }),
        (" []\n", WireError::WrongType { field: "units" }),
        ("{}\n", WireError::WrongType { field: "units" }),
        ("[1]\n", WireError::WrongType { field: "units" }),
        ("not json\n", WireError::WrongType { field: "units" }),
        (
            "[{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\",\"note\":1}]\n",
            WireError::WrongType { field: "units" },
        ),
        (
            "[{\"pack\":\"two words\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\"}]\n",
            WireError::WrongType { field: "pack" },
        ),
        (
            "[{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"+1\"}]\n",
            WireError::WrongType { field: "factor" },
        ),
        (
            "[{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\"}]\n",
            WireError::Missing { field: "factor" },
        ),
        (
            "[{\"pack\":\"demo\",\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\"}]\n",
            WireError::DuplicateKey {
                key: "pack".to_owned(),
            },
        ),
    ] {
        assert_eq!(decode_units(text).err(), Some(error), "{text:?}");
    }
    let kept =
        "[{\"pack\":\"demo\",\"symbol\":\"r pm\",\"dimension\":\"nowhere\",\"factor\":\"-1\"}]\n";
    match decode_units(kept) {
        Ok(units) => {
            assert_eq!(units[0].unit.symbol, "r pm");
            assert_eq!(pack_unit_table(&units).1.len(), 1);
        }
        Err(error) => panic!("{error:?}"),
    }
}

/// The table of the simulator's units is the table a record header with the same declarations
/// gives.
/// Catches: a simulator table built another way than a record's.
#[test]
fn the_units_input_gives_the_table_of_a_record() {
    let units = vec![rpm_of("demo", "rpm")];
    let (_, header) = sim_lost(1);
    let EventBody::Header(mut header) = header.body else {
        panic!("line 1 of sim_lost is the header");
    };
    assert_eq!(pack_unit_table(&[]), unit_table(&header));
    assert_eq!(pack_unit_table(&[]).0, UnitTable::product());
    header.units = units.clone();
    let (table, problems) = pack_unit_table(&units);
    assert_eq!((table.clone(), problems), unit_table(&header));
    assert!(table.lookup("rpm").is_some());
}

#[test]
fn the_session_refusal_preserves_its_stage_kind_and_detail() {
    use hbs_record::{BenchRefusal, BenchRefusalKind, RefusalStage, Refused};
    for (kind, spelling) in [
        (
            BenchRefusalKind::PreparationCancelled,
            "preparation_cancelled",
        ),
        (BenchRefusalKind::ArmLost, "arm_lost"),
        (BenchRefusalKind::InputsChanged, "inputs_changed"),
        (
            BenchRefusalKind::StreamReconnectRequired,
            "stream_reconnect_required",
        ),
        (BenchRefusalKind::SelectionRejected, "selection_rejected"),
        (BenchRefusalKind::SessionEnded, "session_ended"),
    ] {
        let event = Event {
            n: 1,
            source: hbs_schema::Source::Bench,
            body: EventBody::Refused(Refused {
                stage: RefusalStage::BenchSession,
                diagnostics: vec![],
                preflight: vec![],
                session: Some(BenchRefusal {
                    kind,
                    detail: "detail from session".into(),
                }),
            }),
            redacted: None,
        };
        let text = format!(
            r#"{{"k":"refused","n":1,"stage":"bench_session","diagnostics":[],"reason":{{"kind":"{spelling}","detail":"detail from session"}},"source":"bench"}}"#
        );
        both_ways(spelling, &event, &text);
        let mixed = text.replace("bench_session", "preflight");
        assert!(decode_line(&mixed, &UnitTable::product()).is_err());
    }
    let missing =
        r#"{"k":"refused","n":1,"stage":"bench_session","diagnostics":[],"source":"bench"}"#;
    assert_eq!(
        decode_line(missing, &UnitTable::product()).err(),
        Some(WireError::Missing { field: "reason" })
    );
}
