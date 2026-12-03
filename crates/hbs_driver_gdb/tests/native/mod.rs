#![cfg(test)]
use hbs_testkit::{Exchange, Limits, Role, Started};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
const LIMITS: Limits = Limits {
    case: Duration::from_secs(45),
    reap: Duration::from_secs(8),
};
fn item<'a>(lines: &'a str, key: &str) -> &'a str {
    lines
        .lines()
        .skip(1)
        .find_map(|line| {
            line.split_once('|')
                .filter(|(k, _)| *k == key)
                .map(|(_, v)| v)
        })
        .unwrap()
}
const RPC: &str = include_str!("../../../../fixtures/s3/driver_std/runtime.lines");
const RSP: &str = include_str!("../../../../fixtures/s5/debugger/operation.lines");
fn send(p: &mut Started, id: u32, method: &str, params: &str) {
    let line = item(RPC, "request")
        .replace("@ID@", &id.to_string())
        .replace("@METHOD@", method)
        .replace("@PARAMS@", params);
    p.write(format!("{line}\n").as_bytes());
}
fn reply(p: &mut Started, id: u32, key: &str) {
    let line = String::from_utf8(p.read_line()).unwrap();
    assert!(
        line.contains(&item(RPC, "reply_id").replace("@ID@", &id.to_string()))
            && line.contains(key),
        "{line}"
    );
}
struct Pack {
    dir: PathBuf,
    program: PathBuf,
    hash: String,
}
fn pack() -> Pack {
    pack_with_symbols(None)
}
fn pack_with_symbols(symbols: Option<(&str, u16)>) -> Pack {
    let dir = hbs_testkit::scratch_dir("debugger-rsp");
    let program = dir.join("debugger.exe");
    let manifest = include_str!("../../../../fixtures/s5/debugger/native-rsp/pack.toml");
    let manifest = symbol_manifest(manifest, symbols);
    fs::write(dir.join("pack.toml"), &manifest).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-gdb"), &program).unwrap();
    // Fixture bytes for the executable depend on this build. Only its identity is
    // computed here. Every request, reply and expected RSP write is hand-authored.
    let layout = include_bytes!("../../../../fixtures/s5/debugger/target-layout.toml");
    fs::write(dir.join("target.toml"), layout).unwrap();
    let mut members = vec![
        ("target.toml".into(), hbs_files::digest(layout)),
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            "debugger.exe".into(),
            hbs_files::digest(&fs::read(&program).unwrap()),
        ),
    ];
    if symbols.is_some() {
        let elf = include_bytes!("../../../../fixtures/s5/debugger/state-be64.elf");
        fs::write(dir.join("state.elf"), elf).unwrap();
        members.push(("state.elf".into(), hbs_files::digest(elf)));
    }
    let hash = hbs_files::pack_digest(&members).hex().to_owned();
    Pack { dir, program, hash }
}
fn start(pack: &Pack, port: u16) -> Started {
    start_with_target(pack, port, "halt")
}
fn start_with_target(pack: &Pack, port: u16, safe_target: &str) -> Started {
    let mut p = hbs_testkit::start_bounded(&pack.program, &[], &pack.dir, &[], LIMITS);
    send(
        &mut p,
        1,
        "initialize",
        &item(RPC, "initialize").replace("@HASH@", &pack.hash),
    );
    reply(&mut p, 1, item(RPC, "has_adapter"));
    send(
        &mut p,
        2,
        "device.open",
        &item(RPC, "open")
            .replace("@DRIVER@", "example.rsp")
            .replace("@ADDRESS@", &format!("tcp:127.0.0.1:{port}"))
            .replace("@EXTRA@", ""),
    );
    reply(&mut p, 2, item(RSP, "debugger_type"));
    send(
        &mut p,
        3,
        "device.safe_plan",
        &item(RPC, "safe_plan")
            .replace("@TARGET@", safe_target)
            .replace("@CHANNEL@", "ep1"),
    );
    reply(&mut p, 3, item(RPC, "stored_ok"));
    p
}
fn invoke(p: &mut Started, id: u32, name: &str, args: &str) {
    send(
        p,
        id,
        "device.invoke",
        &item(RPC, "invoke")
            .replace("@ID@", &id.to_string())
            .replace("@CHANNEL@", "ep1")
            .replace("@VERB@", name)
            .replace("@ARGS@", args),
    );
}
fn exchange(wanted: &[u8], answer: &[u8]) -> Exchange {
    Exchange {
        receive: wanted.len(),
        reply: answer.to_vec(),
    }
}
fn check_peer(journal: &Path, expected: &[u8]) {
    let bytes = fs::read(journal).unwrap();
    let header = bytes.iter().position(|b| *b == b'\n').unwrap();
    assert_eq!(&bytes[header + 1..], expected);
}
#[test]
fn adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof() {
    if hbs_testkit::supervise(
        "native::adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    assert_eq!(RSP.lines().next(), Some("hbs-debugger-operations 1"));
    let pack = pack();
    for case in ["idle", "active", "bad"] {
        let journal = pack.dir.join(format!("{case}.journal"));
        let mut script = vec![exchange(b"$?#3f", b"+$S05#b8")];
        let (expected, safety) = match case {
            "idle" => {
                script.push(exchange(b"+$?#3f", b"+$S05#b8"));
                (b"$?#3f+$?#3f+$?#3f+".as_slice(), b"+$?#3f".as_slice())
            }
            "active" => {
                script.push(exchange(b"+$?#3f", b"+"));
                (b"$?#3f+$?#3f\x03".as_slice(), b"\x03".as_slice())
            }
            _ => {
                script.push(exchange(b"+$m1000,1#8b", b"+$21#00"));
                (b"$?#3f+$m1000,1#8b\x03".as_slice(), b"\x03".as_slice())
            }
        };
        script.push(exchange(
            safety,
            if case == "idle" { b"+$S05#b8" } else { b"" },
        ));
        let peer = hbs_testkit::loopback_peer(script, &journal, LIMITS.case);
        let mut p = start(&pack, peer.port());
        invoke(&mut p, 4, "connect", "{}");
        reply(&mut p, 4, item(RPC, "invoke_done"));
        match case {
            "idle" => {
                invoke(&mut p, 5, "state", "{}");
                reply(&mut p, 5, item(RSP, "state_halted"));
            }
            "active" => {
                invoke(&mut p, 6, "wait_halt", item(RSP, "wait"));
                peer.wait_received(b"$?#3f+$?#3f".len());
            }
            _ => {
                invoke(&mut p, 5, "read8", item(RSP, "addr"));
                reply(&mut p, 5, item(RPC, "has_error"));
            }
        }
        let ended = p.finish();
        peer.finish();
        check_peer(&journal, expected);
        let trace = String::from_utf8(ended.stderr).unwrap();
        assert_eq!(ended.exit_code, Some(0), "{case}: {trace}");
        let lines: Vec<_> = trace
            .lines()
            .filter(|s| {
                s.starts_with("hbs-adapter: eof-safe ") && *s != "hbs-adapter: eof-safe end"
            })
            .collect();
        assert_eq!(lines.len(), 1, "{case}: {trace}");
        assert_eq!(trace.lines().last(), Some("hbs-adapter: eof-safe end"));
        if case != "idle" {
            assert!(
                lines[0].starts_with("hbs-adapter: eof-safe d1 1 halt commanded (io)"),
                "{trace}"
            );
        } else {
            assert_eq!(
                lines[0],
                "hbs-adapter: eof-safe d1 1 halt not commanded (already_at_target)"
            );
        }
    }
}

#[test]
fn debugger_state_vector_checks_both_readings_and_closes_rsp() {
    if hbs_testkit::supervise(
        "native::debugger_state_vector_checks_both_readings_and_closes_rsp",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("base-vector.journal");
    let remote = hbs_testkit::loopback_peer(
        vec![
            exchange(b"$?#3f", b"+$S05#b8"),
            exchange(b"+$?#3f", b"+$S05#b8"),
            exchange(b"+$?#3f", b"+$S05#b8"),
            exchange(b"+$?#3f", b"+$S02#b5"),
        ],
        &journal,
        LIMITS.case,
    );
    let mut peer = start(&pack, remote.port());
    let vector = include_str!("../../../../conformance/debugger@1.vectors");
    // The file's first vector, debugger_state; the file goes on with the RSP template's hand
    // bytes (rsp_hand_bytes, contract change REV-DBG-C), which this case does not run.
    let (first, _) = vector.split_once("\nend\n").unwrap();
    let body = first
        .strip_prefix("hbs-vectors 1\nvector|debugger_state|debugger@1|base|*\nhandshake|1\nopen\ncheck-open\n")
        .unwrap()
        .strip_suffix("\nclose")
        .unwrap();
    for (index, check) in body.lines().collect::<Vec<_>>().chunks(3).enumerate() {
        let [action, reading, "twin"] = check else {
            panic!("incomplete vector checkpoint: {check:?}")
        };
        let verb = action.strip_prefix("invoke|verb|").unwrap();
        let name = reading.strip_prefix("invoke|reading|").unwrap();
        assert_eq!(name, "state");
        let id = 4 + 2 * index as u32;
        invoke(&mut peer, id, verb, "{}");
        reply(&mut peer, id, item(RPC, "invoke_done"));
        invoke(&mut peer, id + 1, name, "{}");
        reply(&mut peer, id + 1, item(RSP, "base_state"));
    }
    send(&mut peer, 20, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 20, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    remote.finish();
    check_peer(&journal, b"$?#3f+$?#3f+$?#3f+$?#3f+");
}

/// One supervised case per fault (package LOAD-9): the four faults ran one after another on one
/// pack copy in one case of 45 s before, which the load of other builds and tests brought near
/// its limit. Each case has its own pack copy and peer now.
fn an_rsp_exchange_fault_preserves_its_outcome_and_bytes(test: &str, fault: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join(format!("{fault}.bytes"));
    let mut script = vec![exchange(b"$?#3f", b"+$S05#b8")];
    let (op, args, request) = if fault == "cancel" {
        ("wait_halt", item(RSP, "wait"), b"+$?#3f".as_slice())
    } else {
        ("read8", item(RSP, "addr"), b"+$m1000,1#8b".as_slice())
    };
    let reply_bytes: &[u8] = match fault {
        "remote_error" => b"+$E01#a6",
        "disconnect" => b"",
        _ => b"+",
    };
    script.push(exchange(request, reply_bytes));
    if fault == "cancel" {
        script.push(exchange(b"", b"$S02#b5"));
    } else if fault == "remote_error" {
        script.push(exchange(b"+$c#63", b"+"));
        script.push(exchange(b"\x03", b"$S02#b5"));
    }
    let remote = if fault == "disconnect" {
        hbs_testkit::loopback_disconnect(script, &journal, LIMITS.case)
    } else {
        hbs_testkit::loopback_peer(script, &journal, LIMITS.case)
    };
    if fault == "cancel" {
        remote.hold_exchange(2);
    }
    let mut p = start(&pack, remote.port());
    invoke(&mut p, 4, "connect", "{}");
    reply(&mut p, 4, item(RPC, "invoke_done"));
    let mut body = item(RPC, "invoke")
        .replace("@CHANNEL@", "ep1")
        .replace("@VERB@", op)
        .replace("@ARGS@", args)
        .replace("@ID@", "20");
    if fault == "deadline" {
        body = body.replace("5000", "150");
    }
    send(&mut p, 20, "device.invoke", &body);
    remote.wait_received(5 + request.len());
    if fault == "cancel" {
        p.write(format!("{}\n", item(RPC, "cancel")).as_bytes());
    }
    if fault == "remote_error" {
        // FR-FNB-17: the stub answered `E01`: its bytes are logged first, then the call's
        // outcome is the device's refusal, not an error that it was refused before it
        // reached the device.
        let log = String::from_utf8(p.read_line()).unwrap();
        assert!(
            log.contains("RSP refusal of read8: received_hex=453031"),
            "{log}"
        );
        reply(
            &mut p,
            20,
            &item(RPC, "invoke_done").replace("done", "rejected"),
        );
        invoke(&mut p, 21, "go", "{}");
        reply(&mut p, 21, item(RPC, "invoke_done"));
    } else {
        reply(&mut p, 20, "outcome_unknown");
        if fault == "cancel" {
            remote.release_reply();
            invoke(&mut p, 21, "read8", item(RSP, "addr"));
            reply(&mut p, 21, "RSP: State");
        }
    }
    let ended = p.finish();
    remote.finish();
    let trace = String::from_utf8(ended.stderr).unwrap();
    let (bytes, line): (&[u8], &str) = match fault {
        "remote_error" => (b"$?#3f+$m1000,1#8b+$c#63\x03+", "halt commanded"),
        "deadline" => (b"$?#3f+$m1000,1#8b\x03", "halt commanded (io)"),
        "cancel" => (b"$?#3f+$?#3f\x03", "halt commanded (io)"),
        _ => (b"$?#3f+$m1000,1#8b", "halt not commanded (rejected)"),
    };
    check_peer(&journal, bytes);
    let outcomes: Vec<_> = trace
        .lines()
        .filter(|l| l.starts_with("hbs-adapter: eof-safe d1 1 "))
        .collect();
    assert_eq!(outcomes.len(), 1, "{fault}: {trace}");
    assert!(
        outcomes[0].starts_with(&format!("hbs-adapter: eof-safe d1 1 {line}")),
        "{fault}: {trace}"
    );
}

#[test]
fn a_refused_rsp_read_preserves_its_outcome_and_bytes() {
    an_rsp_exchange_fault_preserves_its_outcome_and_bytes(
        "native::a_refused_rsp_read_preserves_its_outcome_and_bytes",
        "remote_error",
    );
}

#[test]
fn a_lost_rsp_read_preserves_its_outcome_and_bytes() {
    an_rsp_exchange_fault_preserves_its_outcome_and_bytes(
        "native::a_lost_rsp_read_preserves_its_outcome_and_bytes",
        "deadline",
    );
}

#[test]
fn a_cancelled_rsp_wait_preserves_its_outcome_and_bytes() {
    an_rsp_exchange_fault_preserves_its_outcome_and_bytes(
        "native::a_cancelled_rsp_wait_preserves_its_outcome_and_bytes",
        "cancel",
    );
}

#[test]
fn a_disconnected_rsp_read_preserves_its_outcome_and_bytes() {
    an_rsp_exchange_fault_preserves_its_outcome_and_bytes(
        "native::a_disconnected_rsp_read_preserves_its_outcome_and_bytes",
        "disconnect",
    );
}
/// A reply cut short on the bench's TCP route ends the call with `outcome_unknown` and the
/// bytes received (review F1 of REV-DBG-N): here the peer ends the connection after the cut
/// bytes, so the driver's answer comes with that end and races no deadline. Catches a TCP route
/// that loses the received bytes on the way to the host and a driver that writes the read again.
/// That the exchange of a cut reply ends `ANSWER_MARGIN` before the call's deadline, so that the
/// driver's answer comes before the adapter's answer of the deadline, the unit test
/// `backend::tests::a_cut_reply_ends_the_exchange_100_ms_before_the_call_deadline_with_its_bytes`
/// sees on exact deadlines (package LOAD-10). Before, this test let the peer fall silent after
/// the cut bytes with a call deadline of 400 ms, and the two answers raced 100 ms apart in real
/// time; a loaded machine lost the race in up to a third of its rounds (package LOAD-9).
#[test]
fn a_cut_reply_on_tcp_ends_unknown_with_its_bytes() {
    if hbs_testkit::supervise(
        "native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("cut.bytes");
    let remote = hbs_testkit::loopback_disconnect(
        vec![
            exchange(b"$?#3f", b"+$S05#b8"),
            // The answer `$01#61` without its last checksum digit, then the connection's end.
            exchange(b"+$m1000,1#8b", b"+$01#6"),
        ],
        &journal,
        LIMITS.case,
    );
    let mut p = start(&pack, remote.port());
    invoke(&mut p, 4, "connect", "{}");
    reply(&mut p, 4, item(RPC, "invoke_done"));
    invoke(&mut p, 20, "read8", item(RSP, "addr"));
    let line = String::from_utf8(p.read_line()).unwrap();
    assert!(
        line.contains("outcome_unknown") && line.contains("received_hex=2430312336"),
        "{line}"
    );
    p.finish();
    remote.finish();
    check_peer(&journal, b"$?#3f+$m1000,1#8b");
}

#[test]
fn running_state_retains_its_command_origin_across_console_output_until_a_real_stop() {
    if hbs_testkit::supervise(
        "native::running_state_retains_its_command_origin_across_console_output_until_a_real_stop",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("running.bytes");
    let remote = hbs_testkit::loopback_peer(
        vec![
            exchange(b"$?#3f", b"+$S05#b8"),
            exchange(b"+$c#63", b"+$O41#b4"),
            exchange(b"+", b""),
            exchange(b"", b"$O42#b5$S02#b5"),
        ],
        &journal,
        LIMITS.case,
    );
    remote.hold_exchange(3);
    let mut peer = start(&pack, remote.port());
    invoke(&mut peer, 4, "connect", "{}");
    reply(&mut peer, 4, item(RPC, "invoke_done"));
    invoke(&mut peer, 5, "go", "{}");
    reply(&mut peer, 5, item(RPC, "invoke_done"));
    invoke(&mut peer, 6, "state", "{}");
    reply(&mut peer, 6, item(RSP, "state_running"));
    remote.wait_received(b"$?#3f+$c#63+".len());
    invoke(&mut peer, 7, "state", "{}");
    reply(&mut peer, 7, item(RSP, "state_running"));
    remote.release_reply();
    invoke(&mut peer, 8, "wait_halt", item(RSP, "wait"));
    reply(&mut peer, 8, item(RPC, "invoke_done"));
    send(&mut peer, 20, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 20, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    remote.finish();
    check_peer(&journal, b"$?#3f+$c#63+++");
}

#[test]
fn target_write_guards_refuse_the_crossing_span_and_pc_before_any_rsp_write() {
    if hbs_testkit::supervise(
        "native::target_write_guards_refuse_the_crossing_span_and_pc_before_any_rsp_write",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("guard.bytes");
    let remote = hbs_testkit::loopback_peer(
        vec![
            exchange(b"$?#3f", b"+$S05#b8"),
            exchange(b"+$M1000,2:3412#70", b"+$OK#9a"),
        ],
        &journal,
        LIMITS.case,
    );
    let mut peer = start(&pack, remote.port());
    invoke(&mut peer, 4, "connect", "{}");
    reply(&mut peer, 4, item(RPC, "invoke_done"));
    let args = include_str!("../../../../fixtures/s5/debugger/t32-actions.lines");
    invoke(&mut peer, 5, "write16", item(args, "write_outside"));
    reply(&mut peer, 5, "out_of_range");
    invoke(&mut peer, 6, "write_reg", item(args, "forbidden_register"));
    reply(&mut peer, 6, "rejected");
    invoke(&mut peer, 7, "write16", item(args, "write16"));
    reply(&mut peer, 7, item(RPC, "invoke_done"));
    send(&mut peer, 20, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 20, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    remote.finish();
    check_peer(&journal, b"$?#3f+$M1000,2:3412#70+");
}

#[test]
fn disconnect_records_the_interrupt_even_if_the_final_detach_is_never_sent() {
    if hbs_testkit::supervise(
        "native::disconnect_records_the_interrupt_even_if_the_final_detach_is_never_sent",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("disconnect.bytes");
    let remote = hbs_testkit::loopback_disconnect(
        vec![
            exchange(b"$?#3f", b"+$S05#b8"),
            exchange(b"+$c#63", b"+"),
            exchange(b"\x03", b""),
        ],
        &journal,
        LIMITS.case,
    );
    let mut peer = start_with_target(&pack, remote.port(), "disconnect");
    invoke(&mut peer, 4, "connect", "{}");
    reply(&mut peer, 4, item(RPC, "invoke_done"));
    invoke(&mut peer, 5, "go", "{}");
    reply(&mut peer, 5, item(RPC, "invoke_done"));
    let ended = peer.finish();
    remote.finish();
    let trace = String::from_utf8(ended.stderr).unwrap();
    assert_eq!(ended.exit_code, Some(0), "{trace}");
    let items = trace
        .lines()
        .filter(|line| line.starts_with("hbs-adapter: eof-safe d1 "))
        .collect::<Vec<_>>();
    assert_eq!(items.len(), 1, "{trace}");
    assert!(
        items[0].starts_with("hbs-adapter: eof-safe d1 1 disconnect commanded (io)"),
        "{trace}"
    );
    check_peer(&journal, b"$?#3f+$c#63\x03");
}

fn symbol_manifest(base: &str, symbols: Option<(&str, u16)>) -> String {
    let Some((order, machine)) = symbols else {
        return base.to_owned();
    };
    let mut manifest = base
        .replace("groups = []", "groups = [\"symbols\"]")
        .replace("\"target.toml\"]", "\"target.toml\", \"state.elf\"]")
        .replace(
            "type = \"(little|big)\", default = \"little\"",
            &format!("type = \"(little|big)\", default = \"{order}\""),
        );
    manifest.push_str(&format!("\nsymbol_file = {{ type = \"path\", default = \"'state.elf'\" }}\nelf_machine = {{ type = \"int\", default = \"{machine}\" }}\n"));
    manifest
}
fn halted_event_and_reply(peer: &mut Started, id: u32, hand: &str) {
    let frames = [
        String::from_utf8(peer.read_line()).unwrap(),
        String::from_utf8(peer.read_line()).unwrap(),
    ];
    let events = frames
        .iter()
        .filter(|l| l.contains(item(RSP, "event_method")))
        .collect::<Vec<_>>();
    assert_eq!(events.len(), 1, "{frames:?}");
    assert!(
        events[0].contains(hand)
            && events[0].contains(item(RSP, "origin_measured"))
            && events[0].contains(item(RPC, "subscription_one")),
        "{frames:?}"
    );
    let reply_id = item(RPC, "reply_id").replace("@ID@", &id.to_string());
    assert!(
        frames
            .iter()
            .any(|l| l.contains(&reply_id) && l.contains(item(RPC, "invoke_done"))),
        "{frames:?}"
    );
}

/// One supervised case per ELF (package LOAD-9): the three ELF selections ran one after another
/// in one case of 45 s before, each with its own pack copy, peer and driver start, which the load
/// of other builds and tests brought near its limit.
fn native_symbols_and_halted_pc_use_the_selected_elf(test: &str, order: &str, machine: u16) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let pack = pack_with_symbols(Some((order, machine)));
    let journal = pack.dir.join("symbol.bytes");
    let valid = order == "big" && machine == 40;
    let mut turns = vec![exchange(b"$?#3f", b"+$S05#b8")];
    if valid {
        turns.extend([
            exchange(b"+$m1000,2#8c", b"+$1234#ca"),
            exchange(
                b"+$qSupported:swbreak+;hwbreak+#d5",
                b"+$hwbreak+;swbreak+#64",
            ),
            exchange(b"+$c#63", b"+"),
            exchange(b"\x03", b"$T05hwbreak:;07:00001234;#78"),
        ]);
    }
    let remote = hbs_testkit::loopback_peer(turns, &journal, LIMITS.case);
    let mut peer = start(&pack, remote.port());
    invoke(&mut peer, 4, "connect", "{}");
    reply(&mut peer, 4, item(RPC, "invoke_done"));
    invoke(&mut peer, 5, "var", item(RSP, "var_state"));
    reply(
        &mut peer,
        5,
        if valid {
            item(RSP, "var_measured")
        } else {
            "symbol file differs from the declared target"
        },
    );
    if valid {
        send(
            &mut peer,
            6,
            "device.subscribe",
            &item(RPC, "subscribe_alarm").replace("alarm", "halted"),
        );
        reply(&mut peer, 6, item(RPC, "subscription_one"));
        invoke(&mut peer, 7, "go", "{}");
        reply(&mut peer, 7, item(RPC, "invoke_done"));
        invoke(&mut peer, 8, "halt", "{}");
        halted_event_and_reply(&mut peer, 8, item(RSP, "rsp_stop"));
    }
    send(&mut peer, 9, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 9, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    remote.finish();
    check_peer(
        &journal,
        if valid {
            b"$?#3f+$m1000,2#8c+$qSupported:swbreak+;hwbreak+#d5+$c#63\x03+"
        } else {
            b"$?#3f+"
        },
    );
}

#[test]
fn native_symbols_and_halted_pc_use_the_selected_elf_layout_and_negotiated_stop() {
    native_symbols_and_halted_pc_use_the_selected_elf(
        "native::native_symbols_and_halted_pc_use_the_selected_elf_layout_and_negotiated_stop",
        "big",
        40,
    );
}

#[test]
fn a_little_endian_elf_against_a_big_endian_target_reads_no_symbol() {
    native_symbols_and_halted_pc_use_the_selected_elf(
        "native::a_little_endian_elf_against_a_big_endian_target_reads_no_symbol",
        "little",
        40,
    );
}

#[test]
fn an_elf_of_another_machine_reads_no_symbol() {
    native_symbols_and_halted_pc_use_the_selected_elf(
        "native::an_elf_of_another_machine_reads_no_symbol",
        "big",
        62,
    );
}
