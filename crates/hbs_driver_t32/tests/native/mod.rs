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
    pack_image("standin")
}
fn pack_image(image: &str) -> Pack {
    pack_with_symbols(image, None)
}
fn pack_with_symbols(image: &str, symbols: Option<(&str, u16)>) -> Pack {
    let dir = hbs_testkit::scratch_dir("trace32-process");
    let dll = dir.join("standin.dll");
    fs::copy(
        std::env::current_exe()
            .unwrap()
            .with_file_name("hbs_testkit.dll"),
        &dll,
    )
    .unwrap();
    match image {
        "wrong_arch" => {
            let mut bytes = fs::read(&dll).unwrap();
            let pe = u32::from_le_bytes(bytes[0x3c..0x40].try_into().unwrap()) as usize;
            assert_eq!(&bytes[pe..pe + 4], b"PE\0\0");
            bytes[pe + 4..pe + 6].copy_from_slice(&0x01c4u16.to_le_bytes());
            fs::write(&dll, bytes).unwrap();
        }
        "missing_export" => {
            // Our local test executable has no Remote API exports.
            fs::copy(env!("CARGO_BIN_EXE_hbs-driver-t32"), &dll).unwrap();
        }
        _ => {}
    }
    let digest = hbs_files::digest(&fs::read(&dll).unwrap());
    let manifest = include_str!("../../../../fixtures/s5/debugger/native-t32/pack.toml")
        .replace("@LIBRARY_DIGEST@", digest.as_str());
    let manifest = symbol_manifest(&manifest, symbols);
    let layout = include_bytes!("../../../../fixtures/s5/debugger/native-t32/target.toml");
    let program = dir.join("debugger.exe");
    fs::write(dir.join("pack.toml"), &manifest).unwrap();
    fs::write(dir.join("target.toml"), layout).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-t32"), &program).unwrap();
    let mut members = vec![
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            "debugger.exe".into(),
            hbs_files::digest(&fs::read(&program).unwrap()),
        ),
        ("target.toml".into(), hbs_files::digest(layout)),
    ];
    if symbols.is_some() {
        let elf = include_bytes!("../../../../fixtures/s5/debugger/state-be64.elf");
        fs::write(dir.join("state.elf"), elf).unwrap();
        members.push(("state.elf".into(), hbs_files::digest(elf)));
    }
    let hash = hbs_files::pack_digest(&members).hex().to_owned();
    if image == "wrong_digest" {
        use std::io::Write;
        fs::OpenOptions::new()
            .append(true)
            .open(&dll)
            .unwrap()
            .write_all(b"EXAMPLE")
            .unwrap();
    }
    Pack { dir, program, hash }
}
fn opening(pack: &Pack, relative: bool) -> Started {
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
    let settings =
        item(T32, "settings").replace("@DLL@", if relative { "standin.dll" } else { &path });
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
    peer
}
fn start(pack: &Pack) -> Started {
    let mut peer = opening(pack, false);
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

/// One supervised case per session (package LOAD-9): the idle, active and refused sessions ran
/// one after another on one pack copy in one case of 45 s before, which the load of other builds
/// and tests brought near its limit. Each case has its own pack copy now.
fn the_native_driver_issues_the_saved_halt_once_on_eof(test: &str, case: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    assert_eq!(T32.lines().next(), Some("hbs-debugger-operations 1 t32"));
    let pack = pack();
    let journal = pack.dir.join("trace32-test.events");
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
        for op in [
            "read_memory 0x1000 0 2",
            "write_memory 0x1000 0 2",
            "read_register counter",
            "write_register counter 0x3412 0x0",
            "step",
            "break set",
            "break clear",
        ] {
            assert_eq!(
                lines.lines().filter(|s| *s == op).count(),
                1,
                "{op}: {lines}"
            );
        }
    } else if case == "refused" {
        assert!(
            !lines.lines().any(|s| s.starts_with("read_memory ")
                || s.starts_with("write_memory ")
                || s.starts_with("write_register ")),
            "{lines}"
        );
    }
    assert!(lines.ends_with("halt\nexit\nrelease_channel\n"), "{lines}");
    assert_eq!(lines.lines().filter(|l| *l == "halt").count(), 1, "{lines}");
    assert_eq!(
        lines.lines().filter(|l| *l == "attach 1").count(),
        1,
        "{lines}"
    );
    assert!(!lines.lines().any(|l| l == "reset"), "{lines}");
    assert_eq!(lines.lines().filter(|l| *l == "init").count(), 1, "{lines}");
}
#[test]
fn the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof_after_idle_operations()
{
    the_native_driver_issues_the_saved_halt_once_on_eof(
        "native::the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof_after_idle_operations",
        "idle",
    );
}
#[test]
fn the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt() {
    the_native_driver_issues_the_saved_halt_once_on_eof(
        "native::the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt",
        "active",
    );
}
#[test]
fn the_native_driver_issues_the_saved_halt_once_on_eof_after_refused_operations() {
    the_native_driver_issues_the_saved_halt_once_on_eof(
        "native::the_native_driver_issues_the_saved_halt_once_on_eof_after_refused_operations",
        "refused",
    );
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
        reply(&mut peer, id + 1, item(OPS, "base_state"));
    }
    send(&mut peer, 20, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 20, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    assert_eq!(
        fs::read_to_string(journal).unwrap(),
        "request_channel\nconfig NODE=127.0.0.1\nconfig PORT=32123\ninit\nattach 1\nstate 2\nstate 2\nstate 2\nhalt\nstate 2\nstate 2\nexit\nrelease_channel\n"
    );
}

/// One supervised case per DLL fault (package LOAD-9): the four images ran one after another in
/// one case of 45 s before, each with its own pack copy and driver start, which the load of other
/// builds and tests brought near its limit.
fn dll_admission_fails_before_any_target_operation(test: &str, image: &str, evidence: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let pack = pack_image(image);
    let journal = pack.dir.join("trace32-test.events");
    fs::write(&journal, []).unwrap();
    let mut p = opening(&pack, image == "relative");
    reply(&mut p, 2, evidence);
    let outcome = p.finish();
    assert_eq!(
        outcome.exit_code,
        Some(0),
        "{image}: {}",
        String::from_utf8_lossy(&outcome.stderr)
    );
    assert!(fs::read(journal).unwrap().is_empty(), "{image}");
}
#[test]
fn a_dll_of_another_digest_fails_admission_before_any_target_operation() {
    dll_admission_fails_before_any_target_operation(
        "native::a_dll_of_another_digest_fails_admission_before_any_target_operation",
        "wrong_digest",
        "vendor DLL identity",
    );
}
#[test]
fn a_relative_dll_path_fails_admission_before_any_target_operation() {
    dll_admission_fails_before_any_target_operation(
        "native::a_relative_dll_path_fails_admission_before_any_target_operation",
        "relative",
        "must be absolute",
    );
}
#[test]
fn a_dll_without_the_exports_fails_admission_before_any_target_operation() {
    dll_admission_fails_before_any_target_operation(
        "native::a_dll_without_the_exports_fails_admission_before_any_target_operation",
        "missing_export",
        "Missing",
    );
}
#[test]
fn a_dll_of_another_machine_fails_admission_before_any_target_operation() {
    dll_admission_fails_before_any_target_operation(
        "native::a_dll_of_another_machine_fails_admission_before_any_target_operation",
        "wrong_arch",
        "Load",
    );
}
/// One supervised case per failing Remote API call (package LOAD-9): the four calls ran one after
/// another in one case of 45 s before, which the load of other builds and tests brought near its
/// limit. Each case has its own pack copy now.
fn a_selected_dll_error_preserves_the_status_and_is_not_retried(
    test: &str,
    selected: &str,
    verb: &str,
    args: &str,
    entered: &str,
) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("trace32-test.events");
    let faults = pack.dir.join("trace32-test.fault");
    fs::write(&journal, []).unwrap();
    if selected == "attach" {
        fs::write(&faults, "attach return -23").unwrap();
        let mut p = opening(&pack, false);
        reply(&mut p, 2, "-23");
        assert_eq!(p.finish().exit_code, Some(0));
    } else {
        let mut p = start(&pack);
        fs::write(&faults, format!("{selected} return -23")).unwrap();
        invoke(&mut p, 4, verb, args);
        reply(&mut p, 4, "-23");
        let ended = p.finish();
        let diag = String::from_utf8(ended.stderr).unwrap();
        if selected == "halt" {
            assert!(
                diag.lines()
                    .any(|l| l.contains("halt commanded (io)") && l.contains("-23")),
                "{diag}"
            );
        } else {
            assert!(
                diag.lines()
                    .any(|l| l == "hbs-adapter: eof-safe d1 1 halt commanded"),
                "{diag}"
            );
        }
    }
    let lines = fs::read_to_string(&journal).unwrap();
    let count = match selected {
        "state" | "halt" => 2,
        _ => 1,
    };
    assert_eq!(
        lines.lines().filter(|l| *l == entered).count(),
        count,
        "{selected}: {lines}"
    );
    fs::remove_file(&faults).unwrap();
}
#[test]
fn an_attach_error_preserves_the_status_and_is_not_retried() {
    a_selected_dll_error_preserves_the_status_and_is_not_retried(
        "native::an_attach_error_preserves_the_status_and_is_not_retried",
        "attach",
        "connect",
        "{}",
        "attach 1",
    );
}
#[test]
fn a_state_error_preserves_the_status_and_is_not_retried() {
    a_selected_dll_error_preserves_the_status_and_is_not_retried(
        "native::a_state_error_preserves_the_status_and_is_not_retried",
        "state",
        "state",
        "{}",
        "state 2",
    );
}
#[test]
fn a_read_memory_error_preserves_the_status_and_is_not_retried() {
    a_selected_dll_error_preserves_the_status_and_is_not_retried(
        "native::a_read_memory_error_preserves_the_status_and_is_not_retried",
        "read_memory",
        "read8",
        item(OPS, "addr"),
        "read_memory 0x1000 0 1",
    );
}
#[test]
fn a_halt_error_preserves_the_status_and_is_not_retried() {
    a_selected_dll_error_preserves_the_status_and_is_not_retried(
        "native::a_halt_error_preserves_the_status_and_is_not_retried",
        "halt",
        "halt",
        "{}",
        "halt",
    );
}
#[test]
fn eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt() {
    if hbs_testkit::supervise(
        "native::eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let pack = pack();
    let journal = pack.dir.join("trace32-test.events");
    fs::write(&journal, []).unwrap();
    let mut p = start(&pack);
    let blocked = hbs_testkit::TestSignal::new().unwrap();
    fs::write(
        pack.dir.join("trace32-test.fault"),
        format!("read_memory hold {}", blocked.name()),
    )
    .unwrap();
    invoke(&mut p, 4, "read8", item(OPS, "addr"));
    hbs_testkit::wait_for_journal_line(&journal, LIMITS.case, |l| l == "read_memory 0x1000 0 1")
        .unwrap();
    p.close_input();
    let ended = p.finish();
    let stderr = String::from_utf8(ended.stderr).unwrap();
    assert_ne!(ended.exit_code, Some(0), "{stderr}");
    assert!(
        !stderr
            .lines()
            .any(|l| l == "hbs-adapter: eof-safe d1 1 halt commanded"),
        "{stderr}"
    );
    let lines = fs::read_to_string(journal).unwrap();
    assert!(
        !lines.lines().any(|l| l == "halt" || l == "reset"),
        "{lines}"
    );
}

fn symbol_manifest(base: &str, symbols: Option<(&str, u16)>) -> String {
    let Some((order, machine)) = symbols else {
        return base.to_owned();
    };
    let mut manifest = base
        .replace("groups = []", "groups = [\"symbols\"]")
        .replace("\"target.toml\"]", "\"target.toml\", \"state.elf\"]")
        .replace(
            "type = \"(little|big)\", default = \"big\"",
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
        .filter(|l| l.contains(item(OPS, "event_method")))
        .collect::<Vec<_>>();
    assert_eq!(events.len(), 1, "{frames:?}");
    assert!(
        events[0].contains(hand)
            && events[0].contains(item(OPS, "origin_measured"))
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
/// in one case of 45 s before, each with its own pack copy and driver start, which the load of
/// other builds and tests brought near its limit.
fn native_symbols_and_halted_pc_use_the_selected_elf(test: &str, order: &str, machine: u16) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let pack = pack_with_symbols("standin", Some((order, machine)));
    let journal = pack.dir.join("trace32-test.events");
    fs::write(&journal, b"").unwrap();
    let mut peer = start(&pack);
    invoke(&mut peer, 4, "connect", "{}");
    reply(&mut peer, 4, item(RPC, "invoke_done"));
    let valid = order == "big" && machine == 40;
    invoke(&mut peer, 5, "var", item(OPS, "var_state"));
    reply(
        &mut peer,
        5,
        if valid {
            item(OPS, "var_measured")
        } else {
            "ELF differs from declared target"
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
        halted_event_and_reply(&mut peer, 8, item(OPS, "dll_stop"));
    }
    send(&mut peer, 9, "device.close", item(RPC, "device_d1"));
    reply(&mut peer, 9, item(RPC, "empty_result"));
    assert_eq!(peer.finish().exit_code, Some(0));
    let trace = fs::read_to_string(journal).unwrap();
    let data = trace
        .lines()
        .filter(|l| l.starts_with("read_memory") || l.starts_with("read_register"))
        .collect::<Vec<_>>();
    assert_eq!(
        data,
        if valid {
            vec!["read_memory 0x1000 0 2", "read_register position"]
        } else {
            vec![]
        }
    );
}
#[test]
fn native_symbols_and_halted_pc_use_the_selected_elf_and_named_register() {
    native_symbols_and_halted_pc_use_the_selected_elf(
        "native::native_symbols_and_halted_pc_use_the_selected_elf_and_named_register",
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
