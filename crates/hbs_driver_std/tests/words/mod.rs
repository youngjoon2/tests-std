#![cfg(test)]
//! UXR-L1: the driver's words in both languages. Every failure below is made by the driver's
//! own code (argument and configuration checks, codecs, the action binder, the device index
//! and the boundary to the adapter); no port, device or network is opened. The English half is
//! what reaches the wire and must keep its bytes; the Korean half must hold no English prose.
use crate::{action, config, driver::Driver, format, frame, io, load, slcan};
use hbs_adapter::DeviceError;
use hbs_bench::{TransportAddress, descriptor::FramingKind};
use hbs_schema::{Name, TreeKind, Value, language::LocalizedText};
use hbs_transport::{Channel, memory};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

/// Proper names that are one name in both languages.
const NAMES: [&str; 1] = ["Modbus TCP"];

/// Two ASCII words of two or more letters side by side, outside backticks, quotes, the listed
/// names and the part after a raw marker: the English prose a Korean text must not hold.
fn english_prose(text: &str) -> Option<String> {
    let mut text = text.split("원문:").next().unwrap_or_default().to_owned();
    for name in NAMES {
        text = text.replace(name, "");
    }
    let mut kept = String::new();
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if matches!(c, '`' | '"' | '\'') => quote = Some(c),
            None => kept.push(c),
        }
    }
    let words: Vec<&str> = kept
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| c.is_ascii_punctuation()))
        .collect();
    words
        .windows(2)
        .find(|pair| {
            pair.iter()
                .all(|word| word.len() >= 2 && word.chars().all(|c| c.is_ascii_alphabetic()))
        })
        .map(|pair| pair.join(" "))
}

/// The English half is exactly the text the driver wrote before the pairs; the Korean half is
/// its own sentence.
fn said(text: &LocalizedText, english: &str) {
    assert_eq!(text.english, english);
    assert_ne!(text.korean, text.english, "{english}");
    assert_eq!(english_prose(&text.korean), None, "{}", text.korean);
}

fn fault_said(fault: &io::Fault, english: &str) {
    said(fault.detail.as_ref().unwrap(), english);
}

fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

#[test]
fn startup_configuration_and_codec_failures_are_said_in_both_languages() {
    // Mutation: a Korean template reverted to the English sentence (or the same text written in
    // both), or an English half whose bytes changed on the way to the pair.
    for (given, english) in [
        (&[][..], "missing --descriptor"),
        (
            &["--x"][..],
            "expected --descriptor and --manifest exactly once",
        ),
        (&["--descriptor"][..], "option needs a relative path"),
        (
            &["--descriptor", "a/../b"][..],
            "expected a confined slash-separated relative file path",
        ),
        (
            &["--descriptor", "a", "--descriptor", "b"][..],
            "repeated option",
        ),
        (&["--descriptor", "a"][..], "missing --manifest"),
    ] {
        let Err(text) = load::arguments(args(given)) else {
            panic!("{given:?} accepted");
        };
        said(&text, english);
    }
    said(
        &config::unit(FramingKind::Ascii, Some("1"), false).unwrap_err(),
        "unit is only supported by modbus_rtu and modbus_tcp framing",
    );
    said(
        &config::unit(FramingKind::ModbusTcp, Some("1"), true).unwrap_err(),
        "Modbus TCP forbids target.unit; declare unit on this device in the bench file",
    );
    said(
        &config::unit(FramingKind::ModbusRtu, Some("0"), false).unwrap_err(),
        "RTU requires unit in 1..247 on this device in the bench file",
    );
    said(
        &config::carrier(FramingKind::ModbusTcp, &TransportAddress::Serial { com: 3 }).unwrap_err(),
        "Modbus TCP framing needs a tcp address",
    );
    said(
        &config::serial(&[]).unwrap_err(),
        "serial needs explicit baud",
    );
    said(
        &config::serial(&[(name("baud"), Value::Bool(true))]).unwrap_err(),
        "serial baud is not an integer",
    );
    said(
        &config::serial(&[(name("speed"), Value::Int(1))]).unwrap_err(),
        "unknown serial setting",
    );
    said(
        &config::hid(&[]).unwrap_err(),
        "HID needs explicit integer input_id",
    );
    said(
        &config::hid(&[
            (name("input_id"), Value::Int(256)),
            (name("input_bytes"), Value::Int(3)),
        ])
        .unwrap_err(),
        "input_id outside 0..255",
    );
    said(
        &format::unhex("0").unwrap_err(),
        "invalid hexadecimal bytes",
    );
    said(
        &format::named(&[], &name("level")).unwrap_err(),
        "missing value level",
    );
    said(
        &format::spell(
            &Value::Bool(true),
            &hbs_bench::template::ValueFormat::Hex { width: 2 },
        )
        .unwrap_err(),
        "value does not match its declared byte format",
    );
    said(&slcan::id("x").unwrap_err(), "expected SLCAN t or T");
    said(&slcan::data("9").unwrap_err(), "invalid SLCAN DLC");
    said(
        &frame::stamp(&[0; 3], 1).unwrap_err(),
        "request is no Modbus TCP frame",
    );
}

#[test]
fn the_boundary_sends_the_english_half_and_keeps_debug_bytes() {
    // Mutation: the boundary sends the Korean half, a transport or adapter failure's English
    // half loses the `Debug` form records hold, or the adapter's prose loses its raw marker in
    // Korean.
    let (mut near, _far) = memory::pair();
    let failure = near.read(&mut [0; 1], Instant::now()).unwrap_err();
    let fault = io::transport(failure, false, Vec::new());
    fault_said(
        &fault,
        "memory read: Timeout; transferred=0, header_sent=false",
    );
    assert_eq!(
        fault.detail.as_ref().unwrap().korean,
        "통신 실패 · 메모리 읽기: 기한 지남"
    );
    let wire = DeviceError::from(fault);
    assert_eq!(wire.kind, ErrorKind::NotSent);
    assert_eq!(
        wire.detail.as_deref(),
        Some("memory read: Timeout; transferred=0, header_sent=false")
    );
    let adapter = DeviceError {
        kind: ErrorKind::Io,
        detail: Some("EXAMPLE adapter words".into()),
        received: Some(vec![1, 2]),
    };
    let fault = io::Fault::from(adapter.clone());
    assert_eq!(
        fault.detail.as_ref().unwrap().korean,
        "엔진 원문: EXAMPLE adapter words"
    );
    assert_eq!(DeviceError::from(fault.clone()), adapter);
    let summary = fault.summary();
    assert_eq!(summary.english, format!("{adapter:?}"));
    assert_eq!(
        summary.korean,
        "`io` 오류: 엔진 원문: EXAMPLE adapter words · 받은 바이트 0102"
    );
    assert_eq!(io::wire_text(summary), format!("{adapter:?}"));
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

/// The demo pack beside the product pack `std`, as an installed driver finds them.
fn demo(scratch: &Path) -> Arc<load::Loaded> {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    copy(&root.join("packs/std"), &scratch.join("packs/std"));
    copy(
        &root.join("fixtures/s3/demo/.hbstudio/packs/demo"),
        &scratch.join("pack"),
    );
    let given = load::arguments(args(&[
        "--descriptor",
        "pack/fan.driver.toml",
        "--manifest",
        "pack/pack.toml",
    ]))
    .unwrap();
    match load::load(given, scratch, &scratch.join("hbs-driver-std.exe")) {
        Ok(loaded) => loaded,
        Err(text) => panic!("{}", text.english),
    }
}

fn invoke(endpoint: &str, verb: &str, channel: Option<&str>) -> device::Invoke {
    device::Invoke {
        device: "d1".into(),
        endpoint: endpoint.into(),
        call: "c1".into(),
        verb: verb.into(),
        channel: channel.map(Into::into),
        args: Vec::new(),
        deadline_ms: 1000,
        artifact_dir: None,
    }
}

fn open_request(
    driver: &str,
    address: &str,
    settings: &[(String, TreeKind)],
) -> device::DeviceOpen {
    device::DeviceOpen {
        instance: "fan".into(),
        driver: driver.into(),
        address: address.into(),
        unit: None,
        settings: device::settings_to_wire(settings).unwrap(),
        target: None,
        mode: Known::Known(device::OpenMode::Normal),
        deadline_ms: 1000,
    }
}

#[test]
fn action_binding_configuration_and_device_index_failures_are_said_in_both_languages() {
    // Mutation: a Korean template of the action binder, the open configuration or the device
    // index reverted to the English sentence, or the pair lost before the trait boundary.
    let scratch = hbs_testkit::scratch_dir("driver-words");
    let loaded = demo(&scratch);
    for (call, english) in [
        (invoke("ep9", "start", None), "unknown endpoint"),
        (
            invoke("ep1", "nope", None),
            "member is not declared on this endpoint",
        ),
        (invoke("ep1", "set_speed", None), "missing argument speed"),
        (
            invoke("ep1", "alarm", None),
            "event reading requires subscribe",
        ),
        (
            invoke("ep1", "start", Some("ep2")),
            "channel does not belong to the endpoint",
        ),
    ] {
        let Err(text) = action::prepare(&loaded, &call, &[], None) else {
            panic!("{call:?} prepared");
        };
        said(&text, english);
    }
    let driver = loaded.driver.id.as_str().to_owned();
    for (request, english) in [
        (
            open_request("example.other", "tcp:192.0.2.1:1", &[]),
            "open names another driver".to_owned(),
        ),
        (
            open_request(&driver, "nope", &[]),
            "address needs an explicit transport".to_owned(),
        ),
        (
            open_request(&driver, "tcp:localhost:1", &[]),
            "address: HostName".to_owned(),
        ),
        (
            open_request(
                &driver,
                "tcp:192.0.2.1:1",
                &[("speedx".into(), TreeKind::Text("1".into()))],
            ),
            "undeclared setting speedx".to_owned(),
        ),
    ] {
        let Err(text) = config::open(&request, &loaded) else {
            panic!("{request:?} configured");
        };
        said(&text, &english);
    }
    let mut driver = Driver::new(Arc::clone(&loaded));
    let deadline = Instant::now() + Duration::from_secs(5);
    // A valid configuration, refused before any port is opened: the adapter output is absent.
    let Err(fault) = driver.open_device(
        &open_request(loaded.driver.id.as_str(), "tcp:192.0.2.1:1", &[]),
        deadline,
    ) else {
        panic!("opened without an adapter output");
    };
    fault_said(&fault, "adapter output was not attached");
    let Err(fault) = driver.invoke_call(&invoke("ep1", "start", None), deadline) else {
        panic!("invoked an unknown device");
    };
    fault_said(&fault, "unknown device");
    assert_eq!(fault.kind, ErrorKind::Rejected);
    assert_eq!(
        DeviceError::from(fault).detail.as_deref(),
        Some("unknown device")
    );
    let Err(fault) = driver.validate_plan(&device::SafePlan {
        device: "d9".into(),
        revision: 1,
        plan: Vec::new(),
    }) else {
        panic!("validated a plan of an unknown device");
    };
    fault_said(&fault, "unknown device");
    std::fs::remove_dir_all(scratch).unwrap();
}
