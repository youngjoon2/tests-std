// LN-3: failures in fixture construction/assertions should fail the test.
#![allow(clippy::unwrap_used)]
#[path = "support/fixture.rs"]
mod fixture;
use hbs_catalog::*;
use hbs_knowledge_mcp::*;

fn equal(a: &Snapshot, b: &Snapshot) {
    assert_eq!(a.catalog.commands(), b.catalog.commands());
    assert_eq!(a.catalog.versions(), b.catalog.versions());
    assert_eq!(a.surrogate, b.surrogate);
}

#[test]
fn independent_fixture_and_roundtrip_preserve_every_field() {
    // Contract §2 / AC1: literal fixture is independent of the codec.
    let mut expected = fixture::snapshot();
    equal(&decode_snapshot(fixture::BYTES).unwrap(), &expected);
    assert_eq!(
        encode_snapshot(&expected).unwrap(),
        fixture::BYTES.strip_suffix(b"\n").unwrap()
    );
    for surrogate in [
        Surrogate::NotDeclared,
        Surrogate::Declared {
            scenario: "".into(),
        },
    ] {
        expected.surrogate = surrogate;
        equal(
            &decode_snapshot(&encode_snapshot(&expected).unwrap()).unwrap(),
            &expected,
        );
    }
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed
}
fn arbitrary(seed: &mut u64) -> String {
    let chars = ['\0', '\r', '\n', ' ', '"', '\\', '가', '😀', 'A', 'a', 'é'];
    (0..next(seed) % 16)
        .map(|_| chars[(next(seed) % chars.len() as u64) as usize])
        .collect()
}
fn state<T>(value: T, n: u64) -> Knowledge<T> {
    match n % 3 {
        0 => Knowledge::NotProvided,
        1 => Knowledge::known(value),
        _ => fixture::unverified(value, &["HC-0004", "HC-004", "HC-0004"]),
    }
}
#[test]
fn small_generated_catalogs_roundtrip_all_variants_and_states() {
    // AC1: bounded generated inputs, no proptest dependency or large allocation.
    let mut seed = 43;
    for n in 0..180 {
        let mut s = fixture::snapshot();
        let mut c = Command::new(arbitrary(&mut seed), fixture::basis(&["HC-188", "HC-004"]));
        let value = arbitrary(&mut seed);
        c.aliases = state(vec![value.clone(), value.clone(), String::new()], n);
        c.allowed_params = state(vec![value.clone()], n + 1);
        c.effect = state(value.clone(), n + 2);
        c.lifecycle = Lifecycle {
            role: state(value.clone(), n),
            family: state(value.clone(), n + 1),
            context_param: state(value.clone(), n + 2),
        };
        c.kind = state(
            match n % 4 {
                0 => CommandKind::Action,
                1 => CommandKind::Expect,
                2 => CommandKind::Wait,
                _ => CommandKind::Other(value.clone()),
            },
            n / 4,
        );
        c.roles = state(
            vec![
                CommandRole::ResourceStart,
                CommandRole::ResourceStop,
                CommandRole::ContextDefinition,
                CommandRole::ContextReference,
                CommandRole::Other(value.clone()),
            ],
            n,
        );
        c.evidence_kind = state(
            match n % 4 {
                0 => EvidenceKind::ReceptionWindow,
                1 => EvidenceKind::StateCapture,
                2 => EvidenceKind::StoredResult,
                _ => EvidenceKind::Other(value.clone()),
            },
            n / 4,
        );
        c.wait_behavior = state(
            match n % 3 {
                0 => WaitBehavior::Direct,
                1 => WaitBehavior::Conditional {
                    timeout_param: value.clone(),
                },
                _ => WaitBehavior::Other(value.clone()),
            },
            n / 3,
        );
        c.kb_cards = state(
            vec![KbCard {
                id: state(value.clone(), n),
                body: arbitrary(&mut seed),
                sources: state(vec![value.clone()], n + 1),
                coverage: state(
                    if n % 2 == 0 {
                        Coverage::Complete
                    } else {
                        Coverage::Partial
                    },
                    n / 2,
                ),
            }],
            n / 6,
        );
        s.catalog = Catalog::new(
            Versions {
                runner: state(value.clone(), n),
                catalog: state(value.clone(), n + 1),
                kb: state(value, n + 2),
            },
            vec![c.clone(), c],
        );
        s.surrogate = if n % 2 == 0 {
            Surrogate::NotDeclared
        } else {
            Surrogate::Declared {
                scenario: arbitrary(&mut seed),
            }
        };
        equal(&decode_snapshot(&encode_snapshot(&s).unwrap()).unwrap(), &s);
    }
}

#[test]
fn bad_snapshot_kinds_and_no_panics_on_arbitrary_bytes() {
    // Contract §2.3 / AC2: no default catalog on invalid input.
    for (bytes, kind) in [
        (vec![0xff], SnapshotErrorKind::InvalidUtf8),
        (
            vec![b' '; MAX_SNAPSHOT_BYTES + 1],
            SnapshotErrorKind::TooLarge,
        ),
        (
            br#"{"format_version":2}"#.to_vec(),
            SnapshotErrorKind::UnsupportedVersion,
        ),
        (b"{}".to_vec(), SnapshotErrorKind::Shape),
        (
            br#"{"format_version":1,"format_version":2}"#.to_vec(),
            SnapshotErrorKind::Shape,
        ),
    ] {
        assert_eq!(decode_snapshot(&bytes).unwrap_err().kind, kind);
    }
    let source = std::str::from_utf8(fixture::BYTES).unwrap();
    for bad in [
        source.replace("\"status\":\"known\"", "\"status\":\"unverified\""),
        source.replace("\"contracts\":[\"HC-159\"]", "\"contracts\":[]"),
        source.replace("\"HC-159\"", "\"bad-id\""),
        source.replace("\"type\":\"Other\"", "\"type\":\"UnknownTag\""),
        source.replace("\"body\":", "\"body\":\"lost\",\"body\":"),
        source.replace(
            "\"status\":\"not_provided\"",
            "\"status\":\"not_provided\",\"value\":null",
        ),
    ] {
        assert_eq!(
            decode_snapshot(bad.as_bytes()).unwrap_err().kind,
            SnapshotErrorKind::Shape
        );
    }
    let mut seed = 430;
    for n in 0..1024 {
        let bytes: Vec<u8> = (0..n % 128)
            .map(|_| (next(&mut seed) >> 24) as u8)
            .collect();
        let _ = decode_snapshot(&bytes);
    }
    for end in 0..fixture::BYTES.len() - 1 {
        assert!(decode_snapshot(&fixture::BYTES[..end]).is_err());
    }
    let deep = format!("{}0{}", "[".repeat(256), "]".repeat(256));
    assert!(decode_snapshot(deep.as_bytes()).is_err());
}

#[test]
fn argv_has_one_shape_and_never_builds_a_shell_string() {
    // Contract §1 / WU-4: argv[1] stays one opaque native path.
    let path = std::path::Path::new(r"D:\fake root\가짜 knowledge.json");
    assert_eq!(parse_server_args(server_args(path).unwrap()).unwrap(), path);
    for args in [
        vec![],
        vec!["--snapshot"],
        vec!["--snapshot", "relative"],
        vec!["--other", r"D:\fake"],
        vec!["--snapshot", r"D:\fake", "extra"],
    ] {
        assert!(parse_server_args(args.into_iter().map(Into::into)).is_err());
    }
}

#[test]
fn snapshot_byte_limit_is_inclusive_and_writer_reports_excess() {
    // Interface §2.3: the cap measures bytes, no silent truncation on either API.
    let mut bytes = fixture::BYTES.to_vec();
    bytes.resize(MAX_SNAPSHOT_BYTES, b' ');
    equal(&decode_snapshot(&bytes).unwrap(), &fixture::snapshot());
    bytes.push(b' ');
    assert_eq!(
        decode_snapshot(&bytes).unwrap_err().kind,
        SnapshotErrorKind::TooLarge
    );
    let mut snapshot = fixture::snapshot();
    snapshot.surrogate = Surrogate::Declared {
        scenario: "x".repeat(MAX_SNAPSHOT_BYTES),
    };
    assert_eq!(
        encode_snapshot(&snapshot).unwrap_err().kind,
        SnapshotErrorKind::TooLarge
    );
}
