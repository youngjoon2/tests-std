//! Contract 37 reference bytes on the engine's resident control service.
use super::*;
const BENCH: &str = include_str!("../../../../../fixtures/s4/control/bench.transcript");

fn fixture(case: &Case) -> hbs_schema::Digest {
    let pack = case.project.join(".hbstudio/packs/demo");
    let ty = pack.join("types/fan.type.toml");
    fs::write(
        &ty,
        fs::read_to_string(&ty)
            .unwrap()
            .replace("[reading.state]", "[group.feedback.reading.state]"),
    )
    .unwrap();
    let desc = pack.join("fan.driver.toml");
    let mut text = fs::read_to_string(&desc).unwrap();
    let begin = text.find("[reading.state]").unwrap();
    text.replace_range(begin..text[begin..].find("[safe]").unwrap() + begin, "");
    fs::write(&desc, text).unwrap();
    let mut diag = Vec::new();
    assert_eq!(
        hbs_cli::pack_enable(
            &hbs_cli::PackEnableRequest {
                folder: pack,
                interpreter: None
            },
            &case.install,
            &case.root,
            &mut &b"demo\n"[..],
            &mut Vec::new(),
            &mut diag
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&diag)
    );
    let trust = hbs_machine_store::read::TrustReader::open(case.root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    trust
        .entries
        .iter()
        .find(|e| e.pack.as_str() == "demo")
        .unwrap()
        .digest
        .clone()
}

fn same_bytes(expected: &str, actual: &str, method: &str) {
    if let Some(index) = expected
        .bytes()
        .zip(actual.bytes())
        .position(|(a, b)| a != b)
        .or_else(|| (expected.len() != actual.len()).then_some(expected.len().min(actual.len())))
    {
        let start = index.saturating_sub(42);
        panic!(
            "{method} differs at byte {index}\nreference {}\nengine    {}",
            String::from_utf8_lossy(&expected.as_bytes()[start..expected.len().min(index + 115)]),
            String::from_utf8_lossy(&actual.as_bytes()[start..actual.len().min(index + 115)])
        );
    }
}

#[test]
fn reference_bench_answers_match_the_resident_engine_bytes() {
    if support::supervised(
        "bench_run::interactive::transcript::reference_bench_answers_match_the_resident_engine_bytes",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let files = inputs(&case, case.bench(1));
    let digest = fixture(&case);
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let path = hbs_testkit::peer::script_path(exe);
    let discover = include_str!("../../../../../fixtures/s4/control/inventory.peer")
        .replace("HOST_VERSION", env!("CARGO_PKG_VERSION"))
        .replace("PACK_DIGEST", digest.hex())
        .replace(
            "CANDIDATES",
            include_str!("../../../../../fixtures/s4/control/serial.candidates").trim_end(),
        )
        .replace("EXIT_CODE", "0");
    fs::write(&path, discover).unwrap();
    let mut client = Client::start(&case.folder);
    let mut method = String::new();
    let mut observed_changes = Vec::new();
    let mut required_changes = Vec::new();
    for line in BENCH.lines().skip(1) {
        if let Some(input) = line.strip_prefix("> ") {
            let message = Message::parse(input.as_bytes()).unwrap();
            let MessageKind::Request { method: name, .. } = &message.kind else {
                panic!("{line}")
            };
            method.clone_from(name);
            let op = c::Method::parse(name).unwrap();
            if op == c::Method::Connect {
                fs::rename(
                    hbs_testkit::peer::journal_path(exe),
                    case.folder.join("inventory.journal"),
                )
                .unwrap();
                let peer =
                    include_str!("../../../../../fixtures/s4/control/unconfirmed-close.peer")
                        .replace("PACK_DIGEST", digest.hex());
                fs::write(&path, peer).unwrap();
            }
            let raw = if matches!(op, c::Method::Connect | c::Method::Inspect) {
                let body = message.field("params").unwrap();
                input.replace(body.get(), files.encode().unwrap().get())
            } else {
                input.to_owned()
            };
            same_bytes(input, &c::mask_transcript_line(&raw).unwrap(), name);
            client.child.write((raw + "\n").as_bytes());
        } else if let Some(expected) = line.strip_prefix("< ") {
            if matches!(
                Message::parse(expected.as_bytes()).unwrap().kind,
                MessageKind::Notification { .. }
            ) {
                required_changes.push(expected);
                continue;
            }
            loop {
                let got = client.read();
                let raw = c::mask_transcript_line(
                    got.raw()
                        .strip_suffix('\n')
                        .expect("missing frame terminator"),
                )
                .unwrap();
                if matches!(got.kind, MessageKind::Notification { .. }) {
                    observed_changes.push(raw);
                    continue;
                }
                same_bytes(expected, &raw, &method);
                break;
            }
        } else {
            panic!("unknown transcript record");
        }
    }
    // The reference ends with the bench still connected: its end is the end of the input.
    assert_eq!(client.child.finish().exit_code, LOST_WHILE_HELD);
    assert!(
        client
            .notices
            .windows(2)
            .all(|pair| pair[0].revision < pair[1].revision)
    );
    for checked in required_changes {
        assert!(
            observed_changes.iter().any(|line| line == checked),
            "missing final safety observation"
        );
    }
}
