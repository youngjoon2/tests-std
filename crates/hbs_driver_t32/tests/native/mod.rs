#![cfg(test)]
use hbs_testkit::{Limits, Role, Started};
use std::{fs, path::PathBuf, time::Duration};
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
const OPS: &str = include_str!("../../../../fixtures/s5/debugger/operation.lines");
fn send(p: &mut Started, id: u32, method: &str, params: &str) {
    let line = item(RPC, "request")
        .replace("@ID@", &id.to_string())
        .replace("@METHOD@", method)
        .replace("@PARAMS@", params);
    p.write(format!("{line}\n").as_bytes());
}
fn reply(p: &mut Started, id: u32, key: &str) {
    let line = loop {
        let line = String::from_utf8(p.read_line()).unwrap();
        if !line.contains(item(RPC, "has_result")) && !line.contains(item(RPC, "has_error")) {
            continue;
        }
        break line;
    };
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
const T32: &str = include_str!("../../../../fixtures/s5/debugger/t32-actions.lines");
fn pack() -> Pack {
    let dir = hbs_testkit::scratch_dir("trace32-process");
    let dll = dir.join("standin.dll");
    fs::copy(
        std::env::current_exe()
            .unwrap()
            .with_file_name("hbs_testkit.dll"),
        &dll,
    )
    .unwrap();
    let digest = hbs_files::digest(&fs::read(&dll).unwrap());
    let manifest = include_str!("../../../../fixtures/s5/debugger/native-t32/pack.toml")
        .replace("@LIBRARY_DIGEST@", digest.as_str());
    let layout = include_bytes!("../../../../fixtures/s5/debugger/native-t32/target.toml");
    let program = dir.join("debugger.exe");
    fs::write(dir.join("pack.toml"), &manifest).unwrap();
    fs::write(dir.join("target.toml"), layout).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-t32"), &program).unwrap();
    let hash = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            "debugger.exe".into(),
            hbs_files::digest(&fs::read(&program).unwrap()),
        ),
        ("target.toml".into(), hbs_files::digest(layout)),
    ])
    .hex()
    .to_owned();
    Pack { dir, program, hash }
}
fn start(pack: &Pack) -> Started {
    let mut peer = hbs_testkit::start_bounded(&pack.program, &[], &pack.dir, &[], LIMITS);
    send(
        &mut peer,
        1,
        "initialize",
        &item(RPC, "initialize").replace("@HASH@", &pack.hash),
    );
    let init = String::from_utf8(peer.read_line()).unwrap();
    assert!(
        init.contains(item(RPC, "has_adapter"))
            && !init.contains(item(T32, "eof_bound"))
            && !init.contains(item(T32, "latency_bound")),
        "{init}"
    );
    let path = pack
        .dir
        .join("standin.dll")
        .to_str()
        .unwrap()
        .replace(char::from(92), "/");
    let settings = item(T32, "settings").replace("@DLL@", &path);
    send(
        &mut peer,
        2,
        "device.open",
        &item(RPC, "open")
            .replace("@DRIVER@", "example.t32")
            .replace("@ADDRESS@", "tcp:127.0.0.1:32123")
            .replace("@EXTRA@", "")
            .replace("{}", &settings),
    );
    reply(&mut peer, 2, item(OPS, "debugger_type"));
    send(
        &mut peer,
        3,
        "device.safe_plan",
        &item(RPC, "safe_plan")
            .replace("@TARGET@", "halt")
            .replace("@CHANNEL@", "ep1"),
    );
    reply(&mut peer, 3, item(RPC, "stored_ok"));
    peer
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

#[test]
fn the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof() {
    if hbs_testkit::supervise(
        "native::the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    assert_eq!(T32.lines().next(), Some("hbs-debugger-operations 1 t32"));
    let pack = pack();
    let journal = pack.dir.join("trace32-test.events");
    for case in ["idle", "active", "refused"] {
        fs::write(&journal, []).unwrap();
        let mut p = start(&pack);
        invoke(&mut p, 4, "state", "{}");
        reply(&mut p, 4, item(OPS, "state_halted"));
        match case {
            "idle" => {
                for (i, (verb, args, want)) in [
                    ("read16", item(OPS, "addr"), item(T32, "scalar")),
                    ("write16", item(T32, "write16"), item(RPC, "invoke_done")),
                    ("reg", item(T32, "reg_read"), item(T32, "scalar")),
                    (
                        "write_reg",
                        item(T32, "reg_write"),
                        item(RPC, "invoke_done"),
                    ),
                    ("break_set", item(OPS, "addr"), item(RPC, "invoke_done")),
                    ("break_clear", item(OPS, "addr"), item(RPC, "invoke_done")),
                    ("step", "{}", item(RPC, "invoke_done")),
                ]
                .into_iter()
                .enumerate()
                {
                    let id = 10 + i as u32;
                    invoke(&mut p, id, verb, args);
                    reply(&mut p, id, want);
                }
            }
            "active" => {
                invoke(&mut p, 5, "go", "{}");
                reply(&mut p, 5, item(RPC, "invoke_done"));
                invoke(&mut p, 6, "wait_halt", item(OPS, "wait"));
                // The second running-state response proves that wait_halt reached the DLL.
                hbs_testkit::wait_for_journal_line(&journal, LIMITS.case, |line| {
                    line == "wait running"
                })
                .unwrap();
            }
            _ => {
                for (i, (verb, args)) in [
                    ("read8", item(T32, "address_wide")),
                    ("write16", item(T32, "write_outside")),
                    ("write_reg", item(T32, "forbidden_register")),
                ]
                .into_iter()
                .enumerate()
                {
                    let id = 20 + i as u32;
                    invoke(&mut p, id, verb, args);
                    reply(&mut p, id, item(RPC, "has_error"));
                }
            }
        }
        let done = p.finish();
        let log = String::from_utf8(done.stderr).unwrap();
        assert_eq!(done.exit_code, Some(0), "{case}: {log}");
        assert_eq!(
            log.lines()
                .filter(|l| *l == "hbs-adapter: eof-safe d1 1 halt commanded")
                .count(),
            1,
            "{log}"
        );
        let lines = fs::read_to_string(&journal).unwrap();
        if case == "idle" {
            assert!(lines.contains("break set\nbreak clear\n"), "{lines}");
        }
        assert!(lines.ends_with("halt\nexit\n"), "{lines}");
        assert_eq!(lines.lines().filter(|l| *l == "halt").count(), 1, "{lines}");
        assert_eq!(lines.lines().filter(|l| *l == "init").count(), 1, "{lines}");
    }
}

#[test]
fn debugger_state_vector_checks_both_readings_and_closes_dll() {
    if hbs_testkit::supervise(
        "native::debugger_state_vector_checks_both_readings_and_closes_dll",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("trace32-test.events");
    fs::write(&journal, []).unwrap();
    let mut peer = start(&pack);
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
        reply(&mut peer, id + 1, item(OPS, "base_state"));
    }
    send(&mut peer, 20, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 20, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    assert_eq!(
        fs::read_to_string(journal).unwrap(),
        "init\nstate 2\nstate 2\nstate 2\nhalt\nstate 2\nstate 2\nexit\n"
    );
}
