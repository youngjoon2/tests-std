//! The serving of bundle B (`hbs_sim.md` 20.1, 21.2, 22 and 23; annex C 3.5.2) on the example
//! project's `ecu_a`, beyond the reference sessions of `bundle_b`: what the simulator does while
//! a message waits for credit, the bound on held requests, the refusals of the three messages
//! of bundle B the host writes, an instant with more items than a message holds, the step bound
//! of an early-stopping `sim.advance`, and the twin's rating refusal.
//!
//! Requests are either lines of `sim_streams` written at once (`run_bounded`, never more than
//! fits the receive queue, as in `ends`) or typed bodies sent one by one over `hbs_rpc`. A
//! refusal is asserted by its kind and whether it has a `detail` (section 26).

use hbs_bench::decode_sim_model;
use hbs_files::parse_toml;
use hbs_rpc::{Id, Message, RawValue};
use hbs_schema::{ClockName, Nanos, TimeInterval, UnitTable};
use hbs_testkit::{Bounded, run_bounded};
use hbs_wire::Known;
use hbs_wire::device::{
    Body, Close, Credit, DeviceOpened, EVENT_ITEMS_MAX, Empty, ErrorKind, Event, Invoked, Mark,
    Marked, Method, Outcome, SimAdvance, SimAdvanced, Subscribe, Subscribed,
};

use crate::support::sessions::{
    Block, Live, assert_line, blocks, ecu_a, ecu_a_with_model, host_lines, request, session,
};
use crate::support::{
    Input, PROGRAM, SIM_REPLY, assert_error, assert_rejected, call, case_folder, changed, error,
    masked_lines, opening, program, result, store, supervised,
};

/// The blocks of `sim_streams`.
fn sim_streams() -> Vec<Block> {
    blocks("sim_streams", session("sim_streams"))
}

/// The blocks of the requests `rpc:<n>` of `sim_streams`, in the given order.
fn requests<'a>(all: &'a [Block], numbers: &[u64]) -> Vec<&'a Block> {
    numbers.iter().map(|n| request(all, *n)).collect()
}

/// The simulator lines under `blocks`, as the session writes them.
fn lines_under<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Vec<String> {
    blocks
        .into_iter()
        .flat_map(|block| block.adapter.iter().map(|(_, line)| line.raw().to_owned()))
        .collect()
}

/// `rpc:6` of `sim_streams` (the subscription of `uart.line`, credit 1) with another credit,
/// and its line end.
fn subscribe_line_with_credit(all: &[Block], credit: u64) -> Vec<u8> {
    let block = request(all, 6);
    let params = block.host.field("params").unwrap();
    let mut subscribe: Subscribe = Subscribe::decode(params).unwrap().value;
    subscribe.credit = credit;
    let new = subscribe.encode().unwrap();
    let mut line = changed(block.host.raw(), params.get(), new.get()).into_bytes();
    line.push(b'\n');
    line
}

/// The `device.credit` line of `sim_streams` for `u1`.
fn credit_for_u1(all: &[Block]) -> &Block {
    all.iter()
        .find(|block| {
            block.method() == Some(Method::DeviceCredit)
                && Credit::decode(block.host.field("params").unwrap())
                    .unwrap()
                    .value
                    .subscription
                    == "u1"
        })
        .unwrap()
}

/// Writes `stdin` at once to a simulator on `ecu_a` in a new folder of the case.
fn run(folder: &str, stdin: &[u8]) -> Bounded {
    let cwd = case_folder().join(folder);
    std::fs::create_dir(&cwd).unwrap();
    let args = store(&cwd.join("inputs"), &ecu_a());
    run_bounded(program(), &args, &cwd, stdin, PROGRAM)
}

/// The end of stdin while a message waits for credit ends the session with code 0 after the
/// answers before it (section 23, H34, annex C 3.5.2), and the simulator sends nothing beyond
/// the credit it has (B6): the lines of `sim_streams` up to the `sim.advance` that waits
/// (`rpc:17`, the 600 ms banner of `u1`, whose one credit went to the 300 ms banner), written
/// at once without the credit that would free it. Stdout is the session's lines up to
/// `rpc:16`: no second message and no answer to `rpc:17`. With credit 0 from the start, the
/// first message waits and stdout ends with the answer before the `sim.advance`. The slips: a
/// message sent without credit, an answer to the waiting request without its message, a
/// session that waits on for ever or ends with another code at the end of stdin, an answer
/// before it lost.
#[test]
fn the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit() {
    if supervised(
        "streams::the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit",
    ) {
        return;
    }
    let all = sim_streams();
    // The refusals of `rpc:7`, `rpc:8` and `rpc:9` change nothing; they are left out so that
    // the lines fit the receive queue.
    let written = requests(&all, &[1, 2, 3, 4, 5, 6, 10, 11, 12, 13, 14, 15, 16, 17]);
    let one = run("one_credit", &host_lines(written.iter().copied()));
    assert_eq!(
        one.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&one.stderr)
    );
    assert_eq!(
        masked_lines(&one.stdout),
        lines_under(written[..written.len() - 1].iter().copied())
    );
    assert_eq!(
        one.stderr,
        crate::support::eof_without_plans(&["d1", "d2", "d3", "d4"]).as_bytes()
    );

    // Credit 0: the 300 ms banner waits at `rpc:13`.
    let mut stdin = host_lines(requests(&all, &[1, 2, 3, 4]));
    stdin.extend_from_slice(&subscribe_line_with_credit(&all, 0));
    stdin.extend_from_slice(&host_lines(requests(&all, &[10, 11, 12, 13])));
    let zero = run("no_credit", &stdin);
    assert_eq!(zero.exit_code, Some(0));
    // The answer to the subscription is the same with credit 0.
    assert_eq!(
        masked_lines(&zero.stdout),
        lines_under(requests(&all, &[1, 2, 3, 4, 6, 10, 11, 12]))
    );
}

/// Requests that come while a message waits for credit are held and answered after the one in
/// progress, in the order they came (20.1, V4): with credit 0, `sim.advance` (`rpc:13`) waits
/// for the 300 ms banner; the `device.close` of `uart` (`rpc:20`) and the barrier of `u1`
/// (`rpc:21`) come, then the credit of `u1`. Stdout is the banner, the answer 300 ms, the
/// close, and the barrier refused, since the close ended `u1` (B3). The slips: a held request
/// answered before the waiting one, held requests answered out of their order (the barrier
/// would be answered), a held request lost.
#[test]
fn requests_that_come_while_a_message_waits_are_answered_after_it_in_their_order() {
    if supervised(
        "streams::requests_that_come_while_a_message_waits_are_answered_after_it_in_their_order",
    ) {
        return;
    }
    let all = sim_streams();
    let mut stdin = host_lines(requests(&all, &[2, 3, 4]));
    stdin.extend_from_slice(&subscribe_line_with_credit(&all, 0));
    stdin.extend_from_slice(&host_lines(requests(&all, &[10, 11, 12, 13, 20, 21])));
    stdin.extend_from_slice(&host_lines([credit_for_u1(&all)]));
    let ran = run("held", &stdin);
    assert_eq!(
        ran.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let got = masked_lines(&ran.stdout);
    let expected: Vec<&(String, Message)> = requests(&all, &[2, 3, 4, 6, 10, 11, 12, 13, 20, 21])
        .into_iter()
        .flat_map(|block| block.adapter.iter())
        .collect();
    assert_eq!(got.len(), expected.len(), "{got:#?}");
    for (line, (context, reference)) in got.iter().zip(expected) {
        assert_line(
            &Message::parse(line.as_bytes()).unwrap(),
            reference,
            context,
        );
    }
    assert_eq!(
        ran.stderr,
        crate::support::eof_without_plans(&["d1", "d2"]).as_bytes()
    );
}

/// The subscription of `uart.line` on device `device` (channel `twin`) with `credit`.
fn line_of_uart(device: &str, credit: u64) -> Subscribe {
    Subscribe {
        device: device.to_owned(),
        endpoint: "twin".to_owned(),
        stream: "line".to_owned(),
        channel: Some("twin".to_owned()),
        credit,
    }
}

fn mark(subscription: &str) -> Mark {
    Mark {
        subscription: subscription.to_owned(),
    }
}

fn credit(subscription: &str, credit: u64) -> Credit {
    Credit {
        subscription: subscription.to_owned(),
        credit,
    }
}

fn close(device: &str) -> Close {
    Close {
        device: device.to_owned(),
    }
}

/// `[t, t]`.
fn at(t: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(t)),
        latest: Nanos(t),
    }
}

/// Opens each role and returns nothing: every open is answered.
fn open_all(live: &mut Live, roles: &[&str]) {
    for role in roles {
        let id = live.send_body(Method::DeviceOpen, &opening(role));
        let _: DeviceOpened = result(&live.answer(&id));
    }
}

/// `main.set(12 V, 2 A)`, `main.on` and `ign.close` on the devices `main` and `ign`, each done.
fn boot(live: &mut Live, main: &str, ign: &str) {
    for request in [
        call(
            main,
            "set",
            &[("voltage", "12", Some("V")), ("limit", "2", Some("A"))],
        ),
        call(main, "on", &[]),
        call(ign, "close", &[]),
    ] {
        let id = live.send_body(Method::DeviceInvoke, &request);
        let invoked: Invoked = result(&live.answer(&id));
        assert_eq!(invoked.outcome, Known::Known(Outcome::Done));
    }
}

/// A session on `ecu_a` up to a `sim.advance` that waits for the 300 ms banner of `u1`
/// (credit 0): the opens of `main`, `ign` and `uart`, the subscription, `main.set`, `main.on`,
/// `ign.close`, and the `sim.advance` to 1 s, whose id is returned.
fn waiting(live: &mut Live) -> Id {
    open_all(live, &["main", "ign", "uart"]);
    let id = live.send_body(Method::DeviceSubscribe, &line_of_uart("d3", 0));
    let subscribed: Subscribed = result(&live.answer(&id));
    assert_eq!(subscribed.subscription, "u1");
    boot(live, "d1", "d2");
    live.send_body(
        Method::SimAdvance,
        &SimAdvance {
            to_ns: 1_000_000_000,
        },
    )
}

/// Holds `count` barriers of `u1` while the `sim.advance` waits. Each is followed by a credit
/// for the unknown `u99`, and the next is sent only once that credit's stderr line came: the
/// simulator took the barrier before it, so no more than two lines wait in its receive queue.
fn hold_barriers(live: &mut Live, count: usize) -> Vec<Id> {
    let mut held = Vec::new();
    for taken in 1..=count {
        held.push(live.send_body(Method::DeviceMark, &mark("u1")));
        live.notify_body(Method::DeviceCredit, &credit("u99", 1));
        live.stderr_lines(taken);
    }
    held
}

/// While a message waits for credit the simulator holds up to `EVENT_CAPACITY` (16) requests
/// and answers each after the waiting one (H28); one more ends the session as a broken
/// transport, code 1, without the answers that wait (20.1, 23). The slips: a bound below 16
/// (the sixteenth ends the session), no bound or a larger one (the seventeenth is held and the
/// session goes on to code 0), held barriers answered before the message they wait behind or
/// with another `mark_seq`.
#[test]
fn sixteen_requests_are_held_while_a_message_waits_and_the_seventeenth_ends_the_session() {
    if supervised(
        "streams::sixteen_requests_are_held_while_a_message_waits_and_the_seventeenth_ends_the_session",
    ) {
        return;
    }
    let case = case_folder();
    let folder = case.join("sixteen");
    std::fs::create_dir(&folder).unwrap();
    let mut live = Live::on(&folder, &ecu_a());
    let advance = waiting(&mut live);
    let held = hold_barriers(&mut live, hbs_rpc::EVENT_CAPACITY);
    live.notify_body(Method::DeviceCredit, &credit("u1", 1));
    let event: Event = Event::decode(live.message().field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!((event.subscription.as_str(), event.seq), ("u1", 1));
    let advanced: SimAdvanced = result(&live.answer(&advance));
    assert_eq!(advanced.delivered_through_ns, 300_000_000);
    for id in &held {
        let marked: Marked = result(&live.answer(id));
        assert_eq!(
            marked,
            Marked {
                mark_seq: 1,
                t: at(300_000_000),
                clock: Known::Known(ClockName::Virtual),
            }
        );
    }
    let ended = live.finish();
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    let held_diagnostics = "hbs-sim: a device.credit is not taken: subscription u99 is not live\n"
        .repeat(hbs_rpc::EVENT_CAPACITY);
    let expected = held_diagnostics + &crate::support::eof_without_plans(&["d1", "d2", "d3"]);
    ended.stderr.assert_bytes(&expected);

    let folder = case.join("seventeen");
    std::fs::create_dir(&folder).unwrap();
    let mut live = Live::on(&folder, &ecu_a());
    let _advance = waiting(&mut live);
    let _held = hold_barriers(&mut live, hbs_rpc::EVENT_CAPACITY);
    let before = live.received.len();
    let refused = live.send_body(Method::DeviceMark, &mark("u1"));
    let ended = live.finish();
    assert_eq!(ended.code, Some(1), "{}", ended.stderr);
    assert_eq!(
        ended.received.len(),
        before,
        "no message and no answer after the seventeenth: {:?}",
        &ended.received[before..]
    );
    let error = format!(
        "hbs-sim: The transport broke while serving · 서빙 중에 전송이 끊김: more than 16 requests came while a stream message waited for credit; request {refused:?} is not taken\n"
    );
    ended.stderr.assert_bytes(expected + &error);
}

/// `body` with one more member this version does not know.
fn with_unknown_member(body: &impl Body) -> Box<RawValue> {
    let text = body.encode().unwrap();
    let text = text.get();
    assert!(text.starts_with('{') && text.len() > 2, "{text}");
    RawValue::from_string(format!("{{\"extra\":1,{}", &text[1..])).unwrap()
}

fn raw(text: &str) -> Box<RawValue> {
    RawValue::from_string(text.to_owned()).unwrap()
}

/// A `device.credit` that is not taken leaves one stderr line and changes nothing (21.2, H25):
/// no params, params that do not read, a member this version does not know, a subscription
/// that does not exist, one that ended. With credit 0 and those five, the `sim.advance` still
/// waits, and at the end of stdin the simulator exits with code 0 without its message or
/// answer. The slips: a credit taken from params with an unknown member or for another
/// subscription (the banner would be sent), a fault answered (a notification has no answer),
/// no stderr line, serving that stops.
#[test]
fn a_credit_that_is_not_taken_leaves_one_stderr_line_and_changes_nothing() {
    if supervised("streams::a_credit_that_is_not_taken_leaves_one_stderr_line_and_changes_nothing")
    {
        return;
    }
    let case = case_folder();
    let mut live = Live::on(&case, &ecu_a());
    // `u1` on `bus.frame`, ended by closing `bus` (`d1`); `uart.line` is then `u2`.
    open_all(&mut live, &["bus"]);
    let mut frame = line_of_uart("d1", 1);
    frame.stream = "frame".to_owned();
    let id = live.send_body(Method::DeviceSubscribe, &frame);
    let _: Subscribed = result(&live.answer(&id));
    let id = live.send_body(Method::DeviceClose, &close("d1"));
    let _: Empty = result(&live.answer(&id));
    open_all(&mut live, &["main", "ign", "uart"]);
    let id = live.send_body(Method::DeviceSubscribe, &line_of_uart("d4", 0));
    let subscribed: Subscribed = result(&live.answer(&id));
    assert_eq!(subscribed.subscription, "u2");
    let method = Method::DeviceCredit.as_str();
    live.notify(method, None);
    live.notify(method, Some(&raw("[1]")));
    live.notify(method, Some(&with_unknown_member(&credit("u2", 1))));
    live.notify_body(Method::DeviceCredit, &credit("u9", 1));
    live.notify_body(Method::DeviceCredit, &credit("u1", 1));
    let mut expected = live.stderr_lines(5).to_vec();
    assert_eq!(expected.iter().filter(|&&byte| byte == b'\n').count(), 5);
    expected.extend_from_slice(crate::support::eof_without_plans(&["d2", "d3", "d4"]).as_bytes());
    boot(&mut live, "d2", "d3");
    let before = live.received.len();
    live.send_body(
        Method::SimAdvance,
        &SimAdvance {
            to_ns: 1_000_000_000,
        },
    );
    let ended = live.finish();
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert_eq!(
        ended.received.len(),
        before,
        "the banner waits for credit: {:?}",
        &ended.received[before..]
    );
    ended.stderr.assert_bytes(expected);
}

/// The refusals of `device.subscribe` and `device.mark` in the order of section 22: params,
/// device, endpoint and channel (`rejected`), then the stream (`unsupported`: a level reading,
/// a verb, a stream the twin does not produce, a name the type does not have, a text that is
/// not a name; a derived event reading, which no twin produces, with its reason in `detail`,
/// H50), then a live subscription of the same stream (`rejected`, B4); the barrier of a
/// subscription that is not live (`rejected`). None takes a subscription number (B2) or changes
/// anything: the first subscription is `u1`, and its barrier answers `mark_seq` 0 at [0, 0] on
/// clock `virtual`. A produced stream (`uart.capture`, which records `line`) and an event
/// reading of a group (`main.trip`) are taken. `device.close` ends the device's subscriptions
/// and not the others (B3). The slips: a check out of order (a wrong channel with a stream the
/// type does not have answered `unsupported`), a refusal that takes a number, a level reading
/// or an unproduced stream taken, a second subscription of one stream, a closed device's
/// subscription still live, another device's subscription ended, a derived event reading taken
/// (its subscription would never get an item) or refused without its reason.
#[test]
fn subscribe_and_mark_refuse_in_the_order_of_section_22_and_a_refusal_changes_nothing() {
    if supervised(
        "streams::subscribe_and_mark_refuse_in_the_order_of_section_22_and_a_refusal_changes_nothing",
    ) {
        return;
    }
    let case = case_folder();
    let mut live = Live::on(&case, &ecu_a());
    open_all(&mut live, &["uart", "main"]);
    // `uart` is `d1` (no channels: channel `twin`), `main` is `d2` (channel `1`).
    let on_uart = |change: fn(&mut Subscribe)| {
        let mut body = line_of_uart("d1", 1);
        change(&mut body);
        body
    };
    let on_main = |stream: &str| Subscribe {
        device: "d2".to_owned(),
        endpoint: "twin".to_owned(),
        stream: stream.to_owned(),
        channel: Some("1".to_owned()),
        credit: 1,
    };
    let ask = |live: &mut Live, params: Option<&RawValue>| {
        let id = live.send(Method::DeviceSubscribe.as_str(), params);
        live.answer(&id)
    };
    let mut trip_on_twin = on_main("trip");
    trip_on_twin.channel = Some("twin".to_owned());
    let refused: Vec<(&str, Option<Box<RawValue>>)> = vec![
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        ("params that are an array", Some(raw("[]"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&on_uart(|_| {}))),
        ),
        (
            "a device not open",
            Some(on_uart(|b| b.device = "d9".to_owned()).encode().unwrap()),
        ),
        (
            "another endpoint",
            Some(
                on_uart(|b| b.endpoint = "board".to_owned())
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "no channel",
            Some(on_uart(|b| b.channel = None).encode().unwrap()),
        ),
        (
            "channel 1 of a type without channels",
            Some(
                on_uart(|b| b.channel = Some("1".to_owned()))
                    .encode()
                    .unwrap(),
            ),
        ),
        (
            "channel twin of a type with channels",
            Some(trip_on_twin.encode().unwrap()),
        ),
        (
            "another channel and a stream the type does not have",
            Some(
                on_uart(|b| {
                    b.channel = Some("2".to_owned());
                    b.stream = "nothing".to_owned();
                })
                .encode()
                .unwrap(),
            ),
        ),
    ];
    for (name, params) in &refused {
        let reply = ask(&mut live, params.as_deref());
        assert_rejected(&reply, name);
    }
    let unsupported = [
        (
            "a level reading",
            on_uart(|b| b.stream = "state".to_owned()),
        ),
        ("a verb", on_uart(|b| b.stream = "send_line".to_owned())),
        (
            "a name the type does not have",
            on_uart(|b| b.stream = "nothing".to_owned()),
        ),
        (
            "a text that is not a name",
            on_uart(|b| b.stream = "1x".to_owned()),
        ),
        ("a stream the twin does not produce", on_main("telemetry")),
    ];
    for (name, body) in &unsupported {
        let reply = ask(&mut live, Some(&body.encode().unwrap()));
        assert_error(&reply, ErrorKind::Unsupported, name);
    }
    // A derived event reading (`uart.number`, from `line`) is produced by no twin: `unsupported`
    // with its reason (S2-C decisions 48 item 4, H50).
    let reply = ask(
        &mut live,
        Some(
            &on_uart(|b| b.stream = "number".to_owned())
                .encode()
                .unwrap(),
        ),
    );
    let refused = error(&reply);
    assert_eq!(
        (refused.code, refused.message.as_str(), &refused.data.kind),
        (
            ErrorKind::Unsupported.code(),
            ErrorKind::Unsupported.as_str(),
            &Known::Known(ErrorKind::Unsupported)
        ),
        "{}",
        reply.raw()
    );
    assert!(
        refused
            .data
            .detail
            .as_ref()
            .is_some_and(|detail| !detail.is_empty()),
        "the reason: {}",
        reply.raw()
    );
    // No refusal took a number.
    let subscribed: Subscribed = result(&ask(&mut live, Some(&on_uart(|_| {}).encode().unwrap())));
    assert_eq!(subscribed.subscription, "u1");
    let reply = ask(&mut live, Some(&on_uart(|_| {}).encode().unwrap()));
    assert_rejected(&reply, "a second subscription of one stream");
    for (body, expected) in [
        (on_uart(|b| b.stream = "capture".to_owned()), "u2"),
        (on_main("trip"), "u3"),
    ] {
        let subscribed: Subscribed = result(&ask(&mut live, Some(&body.encode().unwrap())));
        assert_eq!(subscribed.subscription, expected, "{}", body.stream);
    }

    let barrier = |live: &mut Live, params: Option<&RawValue>| {
        let id = live.send(Method::DeviceMark.as_str(), params);
        live.answer(&id)
    };
    for (name, params) in [
        ("no params", None),
        ("empty params", Some(raw("{}"))),
        (
            "a member this version does not know",
            Some(with_unknown_member(&mark("u1"))),
        ),
        (
            "a subscription that does not exist",
            Some(mark("u9").encode().unwrap()),
        ),
    ] {
        let reply = barrier(&mut live, params.as_deref());
        assert_rejected(&reply, name);
    }
    let marked: Marked = result(&barrier(&mut live, Some(&mark("u1").encode().unwrap())));
    assert_eq!(
        marked,
        Marked {
            mark_seq: 0,
            t: at(0),
            clock: Known::Known(ClockName::Virtual),
        }
    );
    let id = live.send_body(Method::DeviceClose, &close("d1"));
    let _: Empty = result(&live.answer(&id));
    for ended in ["u1", "u2"] {
        let reply = barrier(&mut live, Some(&mark(ended).encode().unwrap()));
        assert_rejected(&reply, "a subscription its device's close ended");
    }
    let marked: Marked = result(&barrier(&mut live, Some(&mark("u3").encode().unwrap())));
    assert_eq!(marked.mark_seq, 0, "another device's subscription stays");
    let reply = ask(&mut live, Some(&on_uart(|_| {}).encode().unwrap()));
    assert_rejected(&reply, "a subscription on a closed device");
    let ended = live.finish();
    assert_eq!(ended.code, Some(0));
    ended
        .stderr
        .assert_bytes(crate::support::eof_without_plans(&["d2"]));
}

/// A model of `ecu_a` whose `count` rules each emit one line on `uart` the moment `main` is
/// on, `L1` to `L<count>` in file order.
fn lines_model(count: usize) -> String {
    let mut text = String::from("schema = 1\n");
    for line in 1..=count {
        text.push_str(&format!(
            "\n[[rule]]\nwhen = [\"main.output == on\"]\nafter = \"0 s\"\nemit = {{ role = \"uart\", line = \"L{line}\" }}\n"
        ));
    }
    text
}

/// The texts of the items of a message.
fn texts(event: &Event) -> Vec<String> {
    event
        .items
        .iter()
        .map(|item| {
            assert_eq!(item.data.len(), 1);
            item.data[0].1.value.get().to_owned()
        })
        .collect()
}

/// A verb whose instant has more items than one message holds sends them before its answer
/// (V2) in two messages, in the order they were produced, each costing one credit, and only the
/// last carries the watermark (H27, `EVENT_ITEMS_MAX` = 32): 33 lines at `main.on` give a
/// message of 32 items without `through_ns` and one of the last item with `through_ns` 0. The
/// slips: one message over the bound, a watermark on the first message, items out of their
/// order, the answer before the messages.
#[test]
fn an_instant_with_more_items_than_a_message_holds_is_split_and_only_its_last_message_carries_the_watermark()
 {
    if supervised(
        "streams::an_instant_with_more_items_than_a_message_holds_is_split_and_only_its_last_message_carries_the_watermark",
    ) {
        return;
    }
    let count = EVENT_ITEMS_MAX + 1;
    let model = lines_model(count);
    let tree = parse_toml(model.as_bytes()).unwrap();
    assert!(
        decode_sim_model(&tree, &UnitTable::product())
            .value
            .is_some()
    );
    let case = case_folder();
    let mut live = Live::on(&case, &ecu_a_with_model(Input::made("sim", model)));
    open_all(&mut live, &["main", "uart"]);
    let id = live.send_body(Method::DeviceSubscribe, &line_of_uart("d2", 2));
    let _: Subscribed = result(&live.answer(&id));
    let id = live.send_body(
        Method::DeviceInvoke,
        &call(
            "d1",
            "set",
            &[("voltage", "12", Some("V")), ("limit", "2", Some("A"))],
        ),
    );
    let _: Invoked = result(&live.answer(&id));
    let on = live.send_body(Method::DeviceInvoke, &call("d1", "on", &[]));
    let first: Event = Event::decode(live.message().field("params").unwrap())
        .unwrap()
        .value;
    let second: Event = Event::decode(live.message().field("params").unwrap())
        .unwrap()
        .value;
    let invoked: Invoked = result(&live.answer(&on));
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done));
    let quoted = |line: usize| format!("\"L{line}\"");
    assert_eq!((first.seq, first.through.is_none()), (1, true));
    assert_eq!(texts(&first), (1..count).map(quoted).collect::<Vec<_>>());
    assert_eq!(second.seq, 2);
    assert_eq!(texts(&second), vec![quoted(count)]);
    assert_eq!(second.through.map(|through| through.ns), Some(0));
    for item in first.items.iter().chain(&second.items) {
        assert_eq!(item.t, at(0));
    }
    let ended = live.finish();
    assert_eq!(ended.code, Some(0));
    ended
        .stderr
        .assert_bytes(crate::support::eof_without_plans(&["d1", "d2"]));
}

/// A model whose one rule re-arms itself 1 ns after each activation (as in `session`): the
/// output of `main` is on from the start and the rule's draw makes its own condition false, so
/// every nanosecond is a change instant.
const RE_ARMING_MODEL: &str = "schema = 1\n\n[initial.main]\noutput = \"on\"\n\n[[rule]]\nwhen = [\"main.current < 100 mA\"]\nafter = \"1 ns\"\ndraw = { role = \"main\", current = \"250 mA\" }\n";

/// With a live subscription `sim.advance` goes from change instant to change instant, and a
/// host bound on those steps refuses an advance over more of them in time (21.2 step 4, H29):
/// 10 s of a rule that re-arms every nanosecond is `rejected` within the limit `hbs.exe` waits,
/// and afterwards the clock is where it was ([0, 0]) with the current as at time 0; an advance
/// of 1 000 ns is taken. None of the instants gave an item, so no message came. The slips: no
/// bound on the steps (the advance takes hours and the test fails at the limit), a refused
/// advance that keeps the time or the world it reached, a message from a refused advance.
#[test]
fn an_advance_in_steps_past_the_step_bound_is_refused_in_time_and_changes_nothing() {
    if supervised(
        "streams::an_advance_in_steps_past_the_step_bound_is_refused_in_time_and_changes_nothing",
    ) {
        return;
    }
    let tree = parse_toml(RE_ARMING_MODEL.as_bytes()).unwrap();
    assert!(
        decode_sim_model(&tree, &UnitTable::product())
            .value
            .is_some()
    );
    let case = case_folder();
    let mut live = Live::on(
        &case,
        &ecu_a_with_model(Input::made("sim", RE_ARMING_MODEL)),
    );
    open_all(&mut live, &["main", "uart"]);
    let id = live.send_body(Method::DeviceSubscribe, &line_of_uart("d2", 1));
    let _: Subscribed = result(&live.answer(&id));
    let id = live.send_body(
        Method::SimAdvance,
        &SimAdvance {
            to_ns: 10_000_000_000,
        },
    );
    let Some(reply) = live.answer_within(&id, SIM_REPLY) else {
        panic!("no answer to the advance within {SIM_REPLY:?}, the limit hbs.exe waits");
    };
    assert_rejected(&reply, "an advance past the step bound");
    let id = live.send_body(Method::DeviceInvoke, &call("d1", "current", &[]));
    let current: Invoked = result(&live.answer(&id));
    let (_, value) = &current.values[0];
    assert_eq!(value.value.get(), "\"0\"");
    assert_eq!(value.t, at(0), "the refused advance did not move the clock");
    let bound = u64::from(hbs_sim::MAX_ACTIVATIONS);
    let id = live.send_body(Method::SimAdvance, &SimAdvance { to_ns: bound + 1 });
    assert_rejected(&live.answer(&id), "one instant above the exported bound");
    let id = live.send_body(Method::SimAdvance, &SimAdvance { to_ns: bound });
    let advanced: SimAdvanced = result(&live.answer(&id));
    assert_eq!(advanced.delivered_through_ns, bound);
    let ended = live.finish();
    assert_eq!(ended.code, Some(0));
}

/// The twin's rating refusal is the device's refusal: `outcome` `rejected` with no values, and
/// the world does not change (21.2, H40); an argument the member's declaration does not take
/// is the error `rejected`. On std `supply@1` (`max` 30 V and 5 A): `set(31 V, 2 A)` and
/// `set(12 V, 6 A)` are refused by the device, `set(31 V)` without its limit is the error, and
/// the setpoint stays 0 V, 0 A; `set(30 V, 5 A)`, at the ratings, is done. The slips: a rating
/// refusal as an error answer or as `done`, an argument refusal as the device's refusal, a
/// refused call that changes the setpoint, an end value refused.
#[test]
fn the_twin_s_rating_refusal_is_the_device_s_refusal_and_an_argument_refusal_is_an_error() {
    if supervised(
        "streams::the_twin_s_rating_refusal_is_the_device_s_refusal_and_an_argument_refusal_is_an_error",
    ) {
        return;
    }
    let case = case_folder();
    let mut live = Live::on(&case, &ecu_a());
    open_all(&mut live, &["main"]);
    let set = |live: &mut Live, args: &[(&str, &str, Option<&str>)]| {
        let id = live.send_body(Method::DeviceInvoke, &call("d1", "set", args));
        live.answer(&id)
    };
    for args in [
        [("voltage", "31", Some("V")), ("limit", "2", Some("A"))],
        [("voltage", "12", Some("V")), ("limit", "6", Some("A"))],
    ] {
        let invoked: Invoked = result(&set(&mut live, &args));
        assert_eq!(
            invoked,
            Invoked {
                outcome: Known::Known(Outcome::Rejected),
                values: Vec::new(),
                basis: None,
                artifacts: None,
            },
            "{args:?}"
        );
    }
    let reply = set(&mut live, &[("voltage", "31", Some("V"))]);
    assert_rejected(&reply, "a required argument missing");
    let id = live.send_body(Method::DeviceInvoke, &call("d1", "setpoint", &[]));
    let setpoint: Invoked = result(&live.answer(&id));
    let values: Vec<String> = setpoint
        .values
        .iter()
        .map(|(_, value)| value.value.get().to_owned())
        .collect();
    assert_eq!(values, ["\"0\"", "\"0\""]);
    let invoked: Invoked = result(&set(
        &mut live,
        &[("voltage", "30", Some("V")), ("limit", "5", Some("A"))],
    ));
    assert_eq!(invoked.outcome, Known::Known(Outcome::Done));
    let ended = live.finish();
    assert_eq!(ended.code, Some(0));
    ended
        .stderr
        .assert_bytes(crate::support::eof_without_plans(&["d1"]));
}
