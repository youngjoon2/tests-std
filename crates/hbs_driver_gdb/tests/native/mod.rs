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
    let dir = hbs_testkit::scratch_dir("debugger-rsp");
    let program = dir.join("debugger.exe");
    let manifest = include_bytes!("../../../../fixtures/s5/debugger/native-rsp/pack.toml");
    fs::write(dir.join("pack.toml"), manifest).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-gdb"), &program).unwrap();
    // Fixture bytes for the executable depend on this build. Only its identity is
    // computed here. Every request, reply and expected RSP write is hand-authored.
    let hash = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest)),
        (
            "debugger.exe".into(),
            hbs_files::digest(&fs::read(&program).unwrap()),
        ),
    ])
    .hex()
    .to_owned();
    Pack { dir, program, hash }
}
fn start(pack: &Pack, port: u16) -> Started {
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
            .replace("@TARGET@", "halt")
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
                (b"$?#3f+$?#3f+\x03+".as_slice(), b"+\x03".as_slice())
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
            if case == "idle" { b"$S02#b5" } else { b"" },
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
            assert_eq!(lines[0], "hbs-adapter: eof-safe d1 1 halt commanded");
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
            exchange(b"+\x03", b"$S02#b5"),
            exchange(b"+$?#3f", b"+$S02#b5"),
        ],
        &journal,
        LIMITS.case,
    );
    let mut peer = start(&pack, remote.port());
    let vector = include_str!("../../../../conformance/debugger@1.vectors");
    let body = vector
        .trim_end()
        .strip_prefix("hbs-vectors 1\nvector|debugger_state|debugger@1|base|*\nhandshake|1\nopen\ncheck-open\n")
        .unwrap()
        .strip_suffix("\nclose\nend")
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
    check_peer(&journal, b"$?#3f+$?#3f+\x03+$?#3f+");
}
