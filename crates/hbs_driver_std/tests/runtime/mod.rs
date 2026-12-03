#![cfg(test)]
mod modbus_tcp;
mod relay_eof;
mod slcan;
use hbs_testkit::{Limits, Role, Started};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};
const LIMITS: Limits = Limits {
    case: Duration::from_secs(30),
    reap: Duration::from_secs(10),
};
const DEMO_HASH: &str = "af8f0d56880cf731fc209d50dea50db96a6d910ff1eb2d4b9eddd9d2bcc14f9d";

/// Hand-authored protocol text is data, not a second JSON codec in this crate.
fn data(name: &str) -> &'static str {
    let source = include_str!("../../../../fixtures/s3/driver_std/runtime.lines");
    let mut lines = source.lines();
    assert_eq!(lines.next(), Some("hbs-driver-runtime 1"));
    lines
        .find_map(|line| {
            line.split_once('|')
                .filter(|(key, _)| *key == name)
                .map(|(_, value)| value)
        })
        .unwrap()
}
fn line_data(name: &str) -> String {
    format!("{}\n", data(name))
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let destination = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &destination);
        } else {
            std::fs::copy(entry.path(), destination).unwrap();
        }
    }
}
struct Layout {
    scratch: PathBuf,
    program: PathBuf,
    pack: PathBuf,
    descriptor: &'static str,
    driver: String,
    hash: String,
}
impl Layout {
    fn new(family: &str) -> Self {
        let scratch = hbs_testkit::scratch_dir("driver-runtime");
        let program = scratch.join("hbs-driver-std.exe");
        std::fs::copy(env!("CARGO_BIN_EXE_hbs-driver-std"), &program).unwrap();
        copy(&root().join("packs/std"), &scratch.join("packs/std"));
        let (source, descriptor, driver, hash) = if family == "demo" {
            (
                root().join("fixtures/s3/demo/.hbstudio/packs/demo"),
                "fan.driver.toml",
                "demo.fan_ascii".into(),
                DEMO_HASH.into(),
            )
        } else if family == "register" {
            let driver = "example.register_supply";
            let prefix = format!("pack|{driver}|sha256:");
            (
                root().join("fixtures/s9/register/pack"),
                "supply.driver.toml",
                driver.into(),
                include_str!("../../../../fixtures/s9/register/pack.digest")
                    .lines()
                    .find_map(|line| line.strip_prefix(&prefix))
                    .unwrap()
                    .into(),
            )
        } else if family == "health" || family == "drain" {
            let hashes = if family == "health" {
                include_str!("../../../../fixtures/s3/driver_std/health.digest")
            } else {
                include_str!("../../../../fixtures/s3/driver_std/drain.digest")
            };
            let driver = format!("example.{family}_relay");
            (
                root().join("fixtures/s3/driver_std").join(family),
                "relay.driver.toml",
                driver.clone(),
                hashes
                    .lines()
                    .find_map(|line| line.strip_prefix(&format!("pack|{driver}|sha256:")))
                    .unwrap()
                    .into(),
            )
        } else {
            let driver = format!("example.{family}");
            let prefix = format!("pack|{driver}|sha256:");
            let hashes = include_str!("../../../../fixtures/s4/transport/templates.digests");
            let hash = hashes
                .lines()
                .find_map(|line| line.strip_prefix(&prefix))
                .unwrap()
                .to_owned();
            (
                root().join("templates").join(family),
                if family == "slcan_can" {
                    "can.driver.toml"
                } else if family == "scpi_supply" {
                    "supply.driver.toml"
                } else {
                    "relay.driver.toml"
                },
                driver,
                hash,
            )
        };
        let pack = scratch.join("pack");
        copy(&source, &pack);
        Self {
            scratch,
            program,
            pack,
            descriptor,
            driver,
            hash,
        }
    }
    fn start(&self) -> Started {
        hbs_testkit::start_bounded(
            &self.program,
            &[
                OsString::from("--descriptor"),
                self.descriptor.into(),
                "--manifest".into(),
                "pack.toml".into(),
            ],
            &self.pack,
            b"",
            LIMITS,
        )
    }
    /// [`Layout::new`] with the descriptor's reply deadline (`reply_timeout`, 200 ms or 250 ms)
    /// raised to 30 s, and the digest of that copy from [`PATIENT`] (package LOAD-10, as
    /// `Case::patient_driver` of `hbs_cli` since package LOAD-2). The call's deadline (5 s, the
    /// open's and the invoke's `deadline_ms`) then bounds each exchange. The short deadline
    /// covered the test's own steps: reading the `tunnel.write` line and writing the
    /// `tunnel.read` line, or the loopback peer's answer. On a loaded machine they took longer
    /// than 250 ms now and then, and the exchange ended `absolute exchange deadline` before the
    /// bytes came. Only for cases whose result rests on the bytes the device sends, never on the
    /// reply deadline running out.
    fn patient(family: &str) -> Self {
        let mut layout = Self::new(family);
        let file = layout.pack.join(layout.descriptor);
        let source = std::fs::read_to_string(&file).unwrap();
        let changed = ["200 ms", "250 ms"]
            .iter()
            .fold(source.clone(), |text, short| {
                text.replace(
                    &format!("reply_timeout = \"{short}\""),
                    "reply_timeout = \"30 s\"",
                )
            });
        assert_ne!(changed, source, "{family}");
        assert_eq!(changed.matches("reply_timeout").count(), 1, "{family}");
        std::fs::write(file, changed).unwrap();
        layout.hash = PATIENT
            .iter()
            .find(|(name, _)| *name == family)
            .unwrap()
            .1
            .into();
        layout
    }
    fn remove(self) {
        assert!(self.scratch.starts_with(root().join("target")));
        std::fs::remove_dir_all(self.scratch).unwrap();
    }
}
/// The pack digest of each patient copy ([`Layout::patient`]): the sorted lines
/// `file <path> sha256:<file>` of the pack's listed files, with the descriptor's
/// `reply_timeout` written `"30 s"`. Computed by hand with two tools, `sha256sum` over a `sed`
/// edit in Git Bash and .NET's SHA-256 in PowerShell; both give the recorded digests of the
/// unchanged packs (`templates.digests`, [`DEMO_HASH`]). The demo one is that of `hbs_cli`'s
/// `Case::patient_driver` (package LOAD-10).
const PATIENT: [(&str, &str); 5] = [
    (
        "demo",
        "9b0d8d478553ec46f6863804864e7f7217756222189dc31bdf0aed6705fd6b53",
    ),
    (
        "hex_relay",
        "cab7ab9d75c772ffaa0ebfe678233873d87013cd787d093f07537eab04dd75e0",
    ),
    (
        "modbus_relay",
        "261d112b948295161f6886385e63ef1ccf26cf618ef67b8a18b59d21c67aff56",
    ),
    (
        "scpi_supply",
        "0d4957704c504f2c312fa565faccdf5f0348d804d7b4458fb170aaa905692721",
    ),
    (
        "slcan_can",
        "7d63891856527a3ac97a9a1747cbffc3e3d4d7665b807090c6aa4b104bd05d1f",
    ),
];
fn line(process: &mut Started) -> String {
    String::from_utf8(process.read_line()).unwrap()
}
fn send(process: &mut Started, id: u32, method: &str, params: &str) {
    process.write(
        (data("request")
            .replace("@ID@", &id.to_string())
            .replace("@METHOD@", method)
            .replace("@PARAMS@", params)
            + "\n")
            .as_bytes(),
    );
}
fn reply(process: &mut Started, id: u32) -> String {
    let text = line(process);
    assert!(
        text.contains(&data("reply_id").replace("@ID@", &id.to_string())),
        "{text}"
    );
    text
}
fn initialize(process: &mut Started, hash: &str) -> String {
    send(
        process,
        1,
        "initialize",
        &data("initialize").replace("@HASH@", hash),
    );
    reply(process, 1)
}
fn open(process: &mut Started, layout: &Layout, address: &str, extra: &str) {
    send(
        process,
        2,
        "device.open",
        &data("open")
            .replace("@DRIVER@", &layout.driver)
            .replace("@ADDRESS@", address)
            .replace("@EXTRA@", extra),
    );
}
fn safe_plan(process: &mut Started, channel: &str, target: &str) {
    send(
        process,
        3,
        "device.safe_plan",
        &data("safe_plan")
            .replace("@CHANNEL@", channel)
            .replace("@TARGET@", target),
    );
    assert!(reply(process, 3).contains(data("stored_ok")));
}
fn invoke(process: &mut Started, id: u32, verb: &str, channel: &str, args: &str) {
    send(
        process,
        id,
        "device.invoke",
        &data("invoke")
            .replace("@ID@", &id.to_string())
            .replace("@VERB@", verb)
            .replace("@CHANNEL@", channel)
            .replace("@ARGS@", args),
    );
}
fn finish(mut process: Started) {
    send(&mut process, 99, "device.close", data("device_d1"));
    assert!(reply(&mut process, 99).contains(data("empty_result")));
    send(&mut process, 100, "shutdown", "{}");
    assert!(reply(&mut process, 100).contains(data("empty_result")));
    let result = process.finish();
    assert_eq!(
        result.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest() {
    if hbs_testkit::supervise(
        "runtime::five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for family in [
        "ascii_relay",
        "hex_relay",
        "modbus_relay",
        "scpi_supply",
        "demo",
    ] {
        let layout = Layout::new(family);
        let mut process = layout.start();
        let answer = initialize(&mut process, &layout.hash);
        assert!(answer.contains(data("adapter_name")), "{family}: {answer}");
        assert!(answer.contains(&layout.hash));
        send(&mut process, 2, "shutdown", "{}");
        assert!(reply(&mut process, 2).contains(data("empty_result")));
        assert_eq!(process.finish().exit_code, Some(0));
        let mut process = layout.start();
        let answer = initialize(&mut process, &"a".repeat(64));
        assert!(answer.contains(data("has_error")), "{answer}");
        assert!(!answer.contains(data("has_adapter")));
        open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
        assert!(reply(&mut process, 2).contains("initialize must be first"));
        assert_eq!(process.finish().exit_code, Some(0));
        layout.remove();
    }
}

#[test]
fn failed_pre_action_error_check_refuses_without_sending_the_main_action() {
    if hbs_testkit::supervise(
        "runtime::failed_pre_action_error_check_refuses_without_sending_the_main_action",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new("drain");
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    reply(&mut process, 2);
    safe_plan(&mut process, "1", "open");
    invoke(&mut process, 4, "close", "1", "{}");
    tunnel_write(&mut process, "4552524f523f0a");
    tunnel_input(&mut process, "4641554c540a");
    let answer = reply(&mut process, 4);
    assert!(
        answer.contains("rejected") && answer.contains("4641554c540a"),
        "{answer}"
    );
    assert!(answer.contains("main action not sent") && !answer.contains("outcome_unknown"));
    invoke(&mut process, 5, "close", "1", "{}");
    tunnel_write(&mut process, "4552524f523f0a");
    tunnel_input(&mut process, "4e4f4e450a");
    tunnel_write(&mut process, "4f4e20310a");
    assert!(reply(&mut process, 5).contains(data("invoke_done")));
    let mut drain = include_str!("../../../../fixtures/s3/driver_std/safe-drain.lines").lines();
    assert_eq!(drain.next(), Some("hbs-safe-drain 1"));
    send(&mut process, 6, "device.safe", data("safe_request"));
    tunnel_write(&mut process, drain.next().unwrap());
    tunnel_input(&mut process, drain.next().unwrap());
    let safe = reply(&mut process, 6);
    assert!(
        safe.contains(drain.next().unwrap()) && safe.contains(drain.next().unwrap()),
        "{safe}"
    );
    assert!(drain.next().is_none());
    finish(process);
    layout.remove();
}

#[test]
fn actual_loopback_identify_readings_and_safe_verbs_match_hand_bytes() {
    if hbs_testkit::supervise(
        "runtime::actual_loopback_identify_readings_and_safe_verbs_match_hand_bytes",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("demo");
    let journal = layout.scratch.join("raw.journal");
    let peer = hbs_testkit::loopback_peer(
        vec![
            hbs_testkit::Exchange {
                receive: 4,
                reply: b"DEMO,EXAMPLE0001\n".to_vec(),
            },
            hbs_testkit::Exchange {
                receive: 6,
                reply: b"1200\n".to_vec(),
            },
            hbs_testkit::Exchange {
                receive: 7,
                reply: b"RUNNING\n".to_vec(),
            },
        ],
        &journal,
        Duration::from_secs(25),
    );
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(
        &mut process,
        &layout,
        &format!("tcp:127.0.0.1:{}", peer.port()),
        "",
    );
    let answer = reply(&mut process, 2);
    assert!(answer.contains(data("identity_demo")), "{answer}");
    assert!(answer.contains(data("sent_identify")));
    assert!(answer.contains(data("received_demo")), "{answer}");
    assert!(!answer.contains("control_lines"));
    safe_plan(&mut process, "ep1", "stop");
    invoke(&mut process, 4, "speed", "ep1", "{}");
    let answer = reply(&mut process, 4);
    assert!(answer.contains(data("speed_1200")), "{answer}");
    invoke(&mut process, 5, "state", "ep1", "{}");
    assert!(reply(&mut process, 5).contains(data("state_running")));
    send(&mut process, 6, "device.safe", data("safe_request"));
    assert!(reply(&mut process, 6).contains(data("safe_commanded")));
    finish(process);
    peer.finish();
    let journal = std::fs::read_to_string(journal).unwrap();
    assert_eq!(
        journal.lines().skip(1).collect::<Vec<_>>().join("\n"),
        "ID?\nSPEED?\nSTATE?\nSTOP"
    );
    layout.remove();
}

#[test]
fn mismatched_and_absent_replies_preserve_failure_and_never_resend() {
    if hbs_testkit::supervise(
        "runtime::mismatched_and_absent_replies_preserve_failure_and_never_resend",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for response in [b"nonsense\n".to_vec(), Vec::new()] {
        let layout = Layout::new("ascii_relay");
        let journal = layout.scratch.join("raw.journal");
        let peer = hbs_testkit::loopback_peer(
            vec![hbs_testkit::Exchange {
                receive: 12,
                reply: response.clone(),
            }],
            &journal,
            Duration::from_secs(25),
        );
        let mut process = layout.start();
        assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
        open(
            &mut process,
            &layout,
            &format!("tcp:127.0.0.1:{}", peer.port()),
            "",
        );
        let answer = reply(&mut process, 2);
        assert!(answer.contains(data("no_identity")));
        assert!(answer.contains(data("no_sent")));
        safe_plan(&mut process, "1", "open");
        invoke(&mut process, 4, "state", "1", "{}");
        let answer = reply(&mut process, 4);
        assert!(answer.contains("outcome_unknown"), "{answer}");
        assert!(!answer.contains(data("has_values")));
        if !response.is_empty() {
            assert!(answer.contains("6e6f6e73656e73650a"), "{answer}");
        }
        send(&mut process, 5, "device.safe", data("safe_request"));
        assert!(reply(&mut process, 5).contains(data("safe_commanded")));
        finish(process);
        peer.finish();
        let raw = std::fs::read_to_string(journal).unwrap();
        assert_eq!(
            raw.lines().skip(1).collect::<Vec<_>>(),
            ["relay read 1", "relay off 1"]
        );
        layout.remove();
    }
}

#[test]
fn rtu_requires_bench_unit_and_rejects_target_before_any_tunnel_write() {
    if hbs_testkit::supervise(
        "runtime::rtu_requires_bench_unit_and_rejects_target_before_any_tunnel_write",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("modbus_relay");
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    for extra in [
        "",
        data("unit_zero"),
        data("unit_reserved"),
        data("unit_duplicate"),
    ] {
        open(&mut process, &layout, "tunnel:EXAMPLE0001", extra);
        let answer = reply(&mut process, 2);
        assert!(answer.contains(data("has_error")), "{answer}");
        assert!(answer.contains("bench file"), "{answer}");
    }
    open(
        &mut process,
        &layout,
        "tunnel:EXAMPLE0001",
        data("unit_one"),
    );
    let answer = reply(&mut process, 2);
    assert!(answer.contains(data("device_opened")), "{answer}");
    assert!(!answer.contains(data("received_key")), "{answer}");
    safe_plan(&mut process, "0", "open");
    invoke(&mut process, 4, "close", "0", "{}");
    let bytes = line(&mut process);
    assert!(bytes.contains("01050000ff008c3a"), "{bytes}");
    process.write(line_data("rtu_echo").as_bytes());
    assert!(reply(&mut process, 4).contains(data("invoke_done")));
    finish(process);
    layout.remove();
}

fn tunnel_input(process: &mut Started, bytes: &str) {
    process.write((data("tunnel_input").replace("@BYTES@", bytes) + "\n").as_bytes());
}
fn tunnel_write(process: &mut Started, expected: &str) {
    let output = line(process);
    assert!(output.contains(data("tunnel_notice")), "{output}");
    assert!(
        output.contains(&data("tunnel_bytes").replace("@EXPECTED@", expected)),
        "{output}"
    );
}

#[test]
fn health_uses_only_its_map_and_control_interrupts_a_blocked_read() {
    if hbs_testkit::supervise(
        "runtime::health_uses_only_its_map_and_control_interrupts_a_blocked_read",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new("health");
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    assert!(reply(&mut process, 2).contains(data("device_opened")));
    safe_plan(&mut process, "1", "open");
    for (id, raw, status) in [
        (10, "52454144590a", "healthy"),
        (11, "4641554c540a", "unhealthy"),
        (12, "6865616c7468790a", "unknown"),
        (13, "474f4f440a", "healthy"),
    ] {
        send(
            &mut process,
            id,
            hbs_wire::device::Method::DeviceHealth.as_str(),
            data("device_d1"),
        );
        tunnel_write(&mut process, "4845414c54483f0a");
        tunnel_input(&mut process, raw);
        let answer = reply(&mut process, id);
        assert!(
            answer.contains(&data("health_status").replace("@STATUS@", status)),
            "{answer}"
        );
        assert!(answer.contains(raw), "{answer}");
    }
    // The health reply and the safe request use independent adapter lanes but
    // the same device bytes. The safe bytes come after the health exchange.
    send(
        &mut process,
        14,
        hbs_wire::device::Method::DeviceHealth.as_str(),
        data("device_d1"),
    );
    tunnel_write(&mut process, "4845414c54483f0a");
    send(
        &mut process,
        15,
        hbs_wire::device::Method::DeviceSafe.as_str(),
        data("safe_request"),
    );
    tunnel_input(&mut process, "52454144590a");
    let mut health_answer = false;
    let mut safe_answer = false;
    let mut safe_write = false;
    for _ in 0..3 {
        let seen = line(&mut process);
        if seen.contains(&data("reply_id").replace("@ID@", "14")) {
            health_answer = seen.contains(&data("health_status").replace("@STATUS@", "healthy"));
        } else if seen.contains(&data("reply_id").replace("@ID@", "15")) {
            safe_answer = seen.contains(data("safe_commanded"));
        } else {
            safe_write = seen.contains(data("tunnel_notice"))
                && seen.contains(&data("tunnel_bytes").replace("@EXPECTED@", "4f464620310a"));
        }
    }
    assert!(health_answer && safe_write && safe_answer);
    invoke(&mut process, 20, "state", "2", "{}");
    tunnel_write(&mut process, "53544154453f20320a");
    process.write(line_data("kick").as_bytes());
    tunnel_write(&mut process, "4b49434b0a");
    process.write(line_data("cancel").as_bytes());
    let answer = reply(&mut process, 20);
    assert!(answer.contains("call cancelled"), "{answer}");
    send(&mut process, 23, "device.safe", data("safe_request"));
    tunnel_write(&mut process, "4f464620310a");
    assert!(reply(&mut process, 23).contains(data("safe_commanded")));
    finish(process);
    layout.remove();
}

#[test]
fn stream_samples_mark_and_stop_use_declared_bytes_and_adapter_clock() {
    if hbs_testkit::supervise(
        "runtime::stream_samples_mark_and_stop_use_declared_bytes_and_adapter_clock",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("demo");
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut process, "49443f0a");
    tunnel_input(&mut process, "44454d4f2c4558414d504c45303030310a");
    assert!(reply(&mut process, 2).contains(data("device_opened")));
    safe_plan(&mut process, "ep1", "stop");
    send(&mut process, 4, "device.subscribe", data("subscribe_alarm"));
    tunnel_write(&mut process, "414c41524d204f4e0a");
    let answer = reply(&mut process, 4);
    assert!(answer.contains(data("subscription_one")), "{answer}");
    tunnel_input(&mut process, "414c41524d2037206f76657273706565640a");
    let event = line(&mut process);
    assert!(event.contains("device.event"), "{event}");
    assert!(event.contains(data("adapter_clock")));
    assert!(event.contains(data("alarm_text")));
    send(&mut process, 5, "device.mark", data("mark_request"));
    assert!(reply(&mut process, 5).contains(data("mark_one")));
    send(&mut process, 99, "device.close", data("device_d1"));
    tunnel_write(&mut process, "414c41524d204f46460a");
    assert!(reply(&mut process, 99).contains(data("empty_result")));
    send(&mut process, 100, "shutdown", "{}");
    reply(&mut process, 100);
    assert_eq!(process.finish().exit_code, Some(0));
    layout.remove();
}

#[test]
fn eof_after_timeout_runs_the_alternate_saved_safe_verb() {
    if hbs_testkit::supervise(
        "runtime::eof_after_timeout_runs_the_alternate_saved_safe_verb",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new("health");
    let journal = layout.scratch.join("eof.journal");
    let peer = hbs_testkit::loopback_peer(
        vec![hbs_testkit::Exchange {
            receive: 9,
            reply: Vec::new(),
        }],
        &journal,
        Duration::from_secs(25),
    );
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(
        &mut process,
        &layout,
        &format!("tcp:127.0.0.1:{}", peer.port()),
        "",
    );
    reply(&mut process, 2);
    safe_plan(&mut process, "2", "close");
    // A tunnel notification is the event proving the pending read in the control test;
    // here EOF follows a completed call's reply and starts the saved alternate safe verb.
    invoke(&mut process, 4, "state", "1", "{}");
    assert!(reply(&mut process, 4).contains("outcome_unknown"));
    let result = process.finish();
    assert_eq!(
        result.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    peer.finish();
    let raw = std::fs::read_to_string(journal).unwrap();
    assert_eq!(
        raw.lines().skip(1).collect::<Vec<_>>(),
        ["STATE? 1", "ON 2"]
    );
    layout.remove();
}

#[test]
fn eof_during_a_proven_pending_read_runs_saved_safety() {
    if hbs_testkit::supervise(
        "runtime::eof_during_a_proven_pending_read_runs_saved_safety",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new("health");
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    reply(&mut process, 2);
    safe_plan(&mut process, "2", "close");
    invoke(&mut process, 4, "state", "1", "{}");
    tunnel_write(&mut process, "53544154453f20310a");
    // Receipt of the query is the trigger: do not reply, close stdin while read is pending.
    let result = process.finish();
    assert_eq!(
        result.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output = String::from_utf8(result.stdout).unwrap();
    assert_eq!(output.matches(data("state_query_bytes")).count(), 1);
    assert_eq!(output.matches(data("alternate_safe_bytes")).count(), 1);
    layout.remove();
}

#[test]
fn scpi_requires_opc_and_hex_replies_validate_checksum_and_whole_length() {
    if hbs_testkit::supervise(
        "runtime::scpi_requires_opc_and_hex_replies_validate_checksum_and_whole_length",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::patient("scpi_supply");
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut process, "2a49444e3f0a");
    tunnel_input(
        &mut process,
        "4558414d504c452c535550504c592c4558414d504c45303030312c310a",
    );
    reply(&mut process, 2);
    safe_plan(&mut process, "1", "off");
    invoke(&mut process, 4, "on", "1", "{}");
    tunnel_write(&mut process, "3a4f55545020310a");
    tunnel_write(&mut process, "2a4f50433f0a");
    tunnel_input(&mut process, "300a");
    let answer = reply(&mut process, 4);
    assert!(
        answer.contains("outcome_unknown") && answer.contains("300a"),
        "{answer}"
    );
    send(&mut process, 5, "device.safe", data("safe_request"));
    tunnel_write(&mut process, "3a4f55545020300a");
    tunnel_write(&mut process, "2a4f50433f0a");
    tunnel_input(&mut process, "310a");
    assert!(reply(&mut process, 5).contains(data("safe_commanded")));
    finish(process);
    layout.remove();
    let layout = Layout::patient("hex_relay");
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    reply(&mut process, 2);
    safe_plan(&mut process, "0", "open");
    for (id, raw, okay) in [
        (4, "ab01ac", true),
        (5, "ab01ad", false),
        (6, "ab01acff", false),
    ] {
        invoke(&mut process, id, "state", "0", "{}");
        tunnel_write(&mut process, "aa0300ad");
        tunnel_input(&mut process, raw);
        let answer = reply(&mut process, id);
        if okay {
            assert!(answer.contains(data("state_closed")), "{answer}");
        } else {
            assert!(
                answer.contains("outcome_unknown") && answer.contains(raw),
                "{answer}"
            );
        }
    }
    finish(process);
    layout.remove();
}

/// FR-FNB-1: `on` is written whole, then the `*OPC?` write cannot start before its exchange
/// deadline (a declared command interval of 1000 ms against the 250 ms reply timeout). The
/// action reached the device, so the answer is `outcome_unknown` with the cause, never
/// `not_sent`. Before the fix the answer was `not_sent` ("absolute exchange deadline").
#[test]
fn an_opc_step_that_fails_after_the_main_write_keeps_the_sent_action_unknown() {
    if hbs_testkit::supervise(
        "runtime::an_opc_step_that_fails_after_the_main_write_keeps_the_sent_action_unknown",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let mut layout = Layout::new("scpi_supply");
    let file = layout.pack.join(layout.descriptor);
    let source = std::fs::read_to_string(&file).unwrap();
    let changed = source
        .replace(
            "opc = true }",
            r#"command_interval = "1000 ms", opc = true }"#,
        )
        .replace(
            r#"identify = { query = "*IDN?", reply = "{maker},{model},{serial},{firmware}" }"#,
            r#"identify = "none""#,
        );
    assert_ne!(changed, source);
    std::fs::write(file, changed).unwrap();
    // Independent SHA-256 over the two sorted file-digest lines of this test pack (sha256sum
    // over the edited descriptor and the unchanged manifest).
    layout.hash = "85d494e07017dd0c1d7e4a2a6823a2387110a734e92510eb5c7a4599181a3cda".into();
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    reply(&mut process, 2);
    safe_plan(&mut process, "1", "off");
    invoke(&mut process, 4, "on", "1", "{}");
    tunnel_write(&mut process, "3a4f55545020310a");
    let answer = reply(&mut process, 4);
    assert!(
        answer.contains("outcome_unknown")
            && !answer.contains("not_sent")
            && answer.contains("main action sent; OPC confirmation failed"),
        "{answer}"
    );
    finish(process);
    layout.remove();
}

#[test]
fn full_safe_write_with_failed_opc_retains_command_and_raw_reason_on_explicit_safe_and_eof() {
    if hbs_testkit::supervise(
        "runtime::full_safe_write_with_failed_opc_retains_command_and_raw_reason_on_explicit_safe_and_eof",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let transcript = include_str!("../../../../fixtures/s3/driver_std/safe-opc.lines");
    let mut rows = transcript.lines();
    assert_eq!(rows.next(), Some("hbs-safe-opc 1"));
    let layout = Layout::new("scpi_supply");
    let mut process = layout.start();
    initialize(&mut process, &layout.hash);
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    tunnel_write(&mut process, rows.next().unwrap());
    tunnel_input(&mut process, rows.next().unwrap());
    reply(&mut process, 2);
    safe_plan(&mut process, "1", "off");
    send(&mut process, 5, "device.safe", data("safe_request"));
    let off = rows.next().unwrap();
    let query = rows.next().unwrap();
    tunnel_write(&mut process, off);
    tunnel_write(&mut process, query);
    tunnel_input(&mut process, rows.next().unwrap());
    let safe = reply(&mut process, 5);
    assert!(
        safe.contains(rows.next().unwrap()) && safe.contains(rows.next().unwrap()),
        "{safe}"
    );
    let result = process.finish();
    assert_eq!(
        result.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(stdout.contains(off) && stdout.contains(query), "{stdout}");
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains(rows.next().unwrap()), "{stderr}");
    assert!(rows.next().is_none());
    layout.remove();
}

/// A2 F10: the actual RTU exception frame survives on the rejected open reply,
/// even though there is no parsed identity. The peer supplies all five bytes.
#[test]
fn rejected_identification_retains_the_exact_exception_frame_in_the_open_error() {
    if hbs_testkit::supervise(
        "runtime::rejected_identification_retains_the_exact_exception_frame_in_the_open_error",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let mut layout = Layout::patient("modbus_relay");
    let file = layout.pack.join(layout.descriptor);
    let source = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        file,
        source.replace(
            r#"identify = "none""#,
            r#"identify = { query = "01 00 00 00 01", reply = "01 01 {serial:hex(2)}" }"#,
        ),
    )
    .unwrap();
    // Independent SHA-256 over the two sorted file-digest lines of this test pack: the patient
    // copy (`reply_timeout = "30 s"`, package LOAD-10) with this identify, computed by hand as
    // [`PATIENT`] is. The template with this identify alone is
    // 27380a5cec30496a82e8e66810f8d670914629e41ee1e1c4a75d55aeacb51e1f, which both tools give.
    layout.hash = "39281ee39db97defe0a7893a536d6fcbf012a9547a59d9b0ff92ea671369379c".into();
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    open(
        &mut process,
        &layout,
        "tunnel:EXAMPLE0001",
        data("unit_one"),
    );
    tunnel_write(&mut process, "010100000001fdca");
    tunnel_input(&mut process, "018102c191");
    let id = data("reply_id").replace("@ID@", "2");
    let answer = loop {
        let seen = line(&mut process);
        if seen.contains(&id) {
            break seen;
        }
    };
    assert!(answer.contains(data("has_error")), "{answer}");
    assert!(answer.contains("received_hex=018102c191"), "{answer}");
    send(&mut process, 100, "shutdown", "{}");
    assert!(reply(&mut process, 100).contains(data("empty_result")));
    assert_eq!(process.finish().exit_code, Some(0));
    layout.remove();
}
