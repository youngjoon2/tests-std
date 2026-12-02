//! Package LB-N (contract change P2-C, ADR 0057; `hbs_files.md` 41.1): the place of a bench's
//! local layer and the read of both layers, in a scratch folder whose path holds Hangul and
//! spaces; and the hand files of `fixtures/s11/bench_layers/` read through the TOML reader of
//! this crate and the decoders of `hbs_bench`, as the command line reads them.

use std::path::{Path, PathBuf};

use hbs_bench::local::{decode_bench_local, layer_bench};
use hbs_files::bench_layers::{
    BenchLayerError, BenchLayerFiles, LocalExpect, bench_local_beside, read_bench_layers,
};
use hbs_files::{InputError, InputLimitExceeded, digest, parse_toml};

use crate::support::{make, remove, scratch, write};

const SHARED: &[u8] = include_bytes!("../../../../fixtures/s11/bench_layers/desk3.bench.toml");
const LOCAL: &[u8] = include_bytes!("../../../../fixtures/s11/bench_layers/desk3.bench.local.toml");
const LAYERED: &str = include_str!("../../../../fixtures/s11/bench_layers/layered.cases");

/// The refused local layers: the case folder, the file, its expected `hbs-diag 1` text.
const REFUSED: [(&str, &str, &str); 6] = [
    (
        "bench_name",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/bench_name/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/bench_name/expected.diag"),
    ),
    (
        "driver",
        include_str!("../../../../fixtures/s11/bench_layers/refused/driver/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/driver/expected.diag"),
    ),
    (
        "schema",
        include_str!("../../../../fixtures/s11/bench_layers/refused/schema/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/schema/expected.diag"),
    ),
    (
        "unknown_device",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/unknown_device/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/unknown_device/expected.diag"),
    ),
    (
        "unknown_key",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/unknown_key/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/unknown_key/expected.diag"),
    ),
    (
        "wiring",
        include_str!("../../../../fixtures/s11/bench_layers/refused/wiring/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/wiring/expected.diag"),
    ),
];

/// The local layer's place is the shared file's folder and name with `.bench.local.toml`, and
/// only a shared name `<name>.bench.toml` has one. Catches another folder, a guessed name for a
/// file of another form, a suffix matched without its letter case, and a local layer given a
/// local layer.
#[test]
fn the_local_layer_is_beside_the_shared_one_and_nowhere_else() {
    for (shared, local) in [
        ("benches/desk3.bench.toml", "benches/desk3.bench.local.toml"),
        ("desk3.bench.toml", "desk3.bench.local.toml"),
        (
            "C:\\EXAMPLE\\시험 폴더\\책상 3.bench.toml",
            "C:\\EXAMPLE\\시험 폴더\\책상 3.bench.local.toml",
        ),
        (
            "a.bench.toml/x.bench.toml",
            "a.bench.toml/x.bench.local.toml",
        ),
    ] {
        let place = bench_local_beside(Path::new(shared));
        assert_eq!(place, Ok(PathBuf::from(local)), "{shared}");
        // Written as the caller wrote the bench: its separators are kept.
        assert_eq!(
            place.map(|place| place.display().to_string()),
            Ok(local.to_owned()),
            "{shared}"
        );
    }
    for shared in [
        "desk3.toml",
        ".bench.toml",
        "desk3.BENCH.toml",
        "desk3.bench.local.toml",
        "desk3.bench.toml.bak",
        "benches/desk3.bench.toml/",
        "",
    ] {
        assert_eq!(
            bench_local_beside(Path::new(shared)),
            Err(BenchLayerError::NotBenchName {
                path: PathBuf::from(shared)
            }),
            "{shared:?}"
        );
    }
}

fn read(bench: &Path, shared: Option<&hbs_schema::Digest>, local: &LocalExpect) -> BenchLayerFiles {
    read_bench_layers(bench, shared, local).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Without a local file the layer is absent; with one its exact bytes and digest are read;
/// a folder of that name is an error, never an absent layer. Catches a missing file read as an
/// error, a failed read turned into an empty or absent layer (honesty 7), and bytes changed on
/// the way.
#[test]
fn absent_is_only_a_name_the_system_does_not_have() {
    let (root, folder) = scratch("lb-n-layers");
    let bench = folder.join("desk3.bench.toml");
    let local = folder.join("desk3.bench.local.toml");
    write(&bench, SHARED);

    let alone = read(&bench, None, &LocalExpect::Unchecked);
    assert_eq!(alone.shared.bytes, SHARED);
    assert_eq!(alone.shared.digest, digest(SHARED));
    assert_eq!(alone.local_path, local);
    assert_eq!(alone.local, None);

    let bytes = [b"\xef\xbb\xbf".as_slice(), LOCAL].concat();
    write(&local, &bytes);
    let both = read(&bench, None, &LocalExpect::Unchecked);
    let Some(read_local) = &both.local else {
        panic!("the local layer is there");
    };
    assert_eq!(read_local.path, local);
    assert_eq!(read_local.bytes, bytes);
    assert_eq!(read_local.digest, digest(&bytes));
    assert_eq!(both.shared, alone.shared);

    std::fs::remove_file(&local).unwrap_or_else(|e| panic!("{e}"));
    make(&local);
    match read_bench_layers(&bench, None, &LocalExpect::Unchecked) {
        Err(BenchLayerError::Local(InputError::Read { path, detail })) => {
            assert_eq!(path, local);
            assert!(!detail.is_empty());
        }
        other => panic!("a folder at the local layer's place: {other:?}"),
    }
    remove(&root);
}

/// Judgment J131 (fix round 1, F1): a name that is there and cannot be read is an error, never
/// an absent layer: a link without its target and a loop of links. A link to a file is read
/// through. Catches the shared layer used alone (and so the team file's address opened) because
/// the read of a dangling link answers `NotFound`.
#[cfg(windows)]
#[test]
fn a_link_that_cannot_be_read_is_an_error_and_a_link_to_a_file_is_read() {
    use std::os::windows::fs::symlink_file;
    let (root, folder) = scratch("lb-n-links");
    let bench = folder.join("desk3.bench.toml");
    let local = folder.join("desk3.bench.local.toml");
    write(&bench, SHARED);
    let unreadable = |what: &str| match read_bench_layers(&bench, None, &LocalExpect::Unchecked) {
        Err(BenchLayerError::Local(InputError::Read { path, detail })) => {
            assert_eq!(path, local, "{what}");
            assert!(!detail.is_empty(), "{what}");
        }
        other => panic!("{what}: {other:?}"),
    };

    let target = folder.join("이 PC 값.toml");
    write(&target, LOCAL);
    symlink_file(&target, &local).unwrap_or_else(|e| panic!("making a link: {e}"));
    let through = read(&bench, None, &LocalExpect::Unchecked);
    assert_eq!(
        through.local.map(|file| (file.path, file.bytes)),
        Some((local.clone(), LOCAL.to_vec()))
    );

    std::fs::remove_file(&target).unwrap_or_else(|e| panic!("{e}"));
    unreadable("a link without its target");
    // The same for a client that saw no local layer: the read fails before the expectation.
    assert!(matches!(
        read_bench_layers(&bench, None, &LocalExpect::Absent),
        Err(BenchLayerError::Local(InputError::Read { .. }))
    ));

    std::fs::remove_file(&local).unwrap_or_else(|e| panic!("{e}"));
    symlink_file(&local, &local).unwrap_or_else(|e| panic!("making a loop: {e}"));
    unreadable("a link to itself");
    remove(&root);
}

/// The caller's expectations: the shared digest, and the local layer's presence and digest.
/// Catches a local layer used although the client saw none (or saw another), a missing local
/// layer accepted when the client saw one, and a shared layer of other bytes let through.
#[test]
fn what_the_client_saw_must_be_what_is_read() {
    let (root, folder) = scratch("lb-n-expect");
    let bench = folder.join("desk3.bench.toml");
    let local = folder.join("desk3.bench.local.toml");
    write(&bench, SHARED);
    let shared = digest(SHARED);
    let other = digest(b"other");

    assert!(read_bench_layers(&bench, Some(&shared), &LocalExpect::Absent).is_ok());
    assert_eq!(
        read_bench_layers(&bench, Some(&shared), &LocalExpect::Present(digest(LOCAL))),
        Err(BenchLayerError::LocalPresence {
            expected_present: true
        })
    );
    assert_eq!(
        read_bench_layers(&bench, Some(&other), &LocalExpect::Absent),
        Err(BenchLayerError::Shared(InputError::DigestMismatch {
            path: bench.clone(),
            expected: other.clone(),
            actual: shared.clone(),
        }))
    );

    write(&local, LOCAL);
    assert_eq!(
        read_bench_layers(&bench, Some(&shared), &LocalExpect::Absent),
        Err(BenchLayerError::LocalPresence {
            expected_present: false
        })
    );
    assert_eq!(
        read_bench_layers(&bench, Some(&shared), &LocalExpect::Present(other.clone())),
        Err(BenchLayerError::Local(InputError::DigestMismatch {
            path: local.clone(),
            expected: other,
            actual: digest(LOCAL),
        }))
    );
    let both = read(&bench, Some(&shared), &LocalExpect::Present(digest(LOCAL)));
    assert_eq!(both.local.map(|file| file.bytes), Some(LOCAL.to_vec()));

    let gone = folder.join("gone.bench.toml");
    match read_bench_layers(&gone, None, &LocalExpect::Unchecked) {
        Err(BenchLayerError::Shared(InputError::Read { path, .. })) => assert_eq!(path, gone),
        other => panic!("a missing shared layer: {other:?}"),
    }
    assert_eq!(
        read_bench_layers(&folder.join("desk3.toml"), None, &LocalExpect::Unchecked),
        Err(BenchLayerError::NotBenchName {
            path: folder.join("desk3.toml")
        })
    );
    remove(&root);
}

/// A local layer over the text limits is refused with the exceeded limit as a value. Catches a
/// local layer read without limits or under another class's.
#[test]
fn the_local_layer_is_read_under_the_bench_text_limits() {
    let (root, folder) = scratch("lb-n-limit");
    let bench = folder.join("desk3.bench.toml");
    let local = folder.join("desk3.bench.local.toml");
    write(&bench, SHARED);
    let mut long = b"# ".to_vec();
    long.extend(std::iter::repeat_n(b'x', 65_535));
    long.push(b'\n');
    write(&local, &long);
    assert_eq!(
        read_bench_layers(&bench, None, &LocalExpect::Unchecked),
        Err(BenchLayerError::Local(InputError::Limit {
            path: local,
            exceeded: InputLimitExceeded::Line {
                line: 1,
                size: 65_537,
                limit: 65_536,
            },
        }))
    );
    remove(&root);
}

/// The hand files read with this crate's TOML reader and decoded and layered by `hbs_bench`:
/// `layered.cases` line by line, and each refused local layer its `expected.diag`. Catches a
/// range of the reader that is not the hand one, and a refusal that the hand trees of
/// `hbs_bench` hide.
#[test]
fn the_hand_layers_read_from_their_bytes_give_the_hand_answers() {
    let shared_tree = parse_toml(SHARED).unwrap_or_else(|e| panic!("{e:?}"));
    let decoded = hbs_bench::decode_bench(&shared_tree, Some("desk3"));
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    let Some(shared) = decoded.value else {
        panic!("the shared layer decodes");
    };
    let local_tree = parse_toml(LOCAL).unwrap_or_else(|e| panic!("{e:?}"));
    let local = decode_bench_local(&local_tree, Some("desk3"));
    assert!(local.diagnostics.is_empty(), "{:#?}", local.diagnostics);
    let layered = layer_bench(&shared, local.value.as_ref());
    assert!(layered.diagnostics.is_empty(), "{:#?}", layered.diagnostics);
    let Some(layered) = layered.value else {
        panic!("the layers make a bench");
    };
    let mut lines = LAYERED.lines();
    assert_eq!(lines.next(), Some("hbs-bench-layers 1"));
    for line in lines {
        let parts: Vec<&str> = line.split('|').collect();
        let [device, key, layer, value] = parts[..] else {
            panic!("a case line of four parts: {line}");
        };
        let index = layered
            .bench
            .devices
            .iter()
            .position(|d| d.name.as_str() == device)
            .unwrap_or_else(|| panic!("{device}"));
        let (d, layers) = (&layered.bench.devices[index], &layered.layers[index]);
        let (got_layer, got_value) = match key {
            "driver" => (Some("shared"), d.driver.value.as_str().to_owned()),
            "address" => (
                layers.address.map(|l| l.as_str()),
                d.address
                    .as_ref()
                    .map(|a| format!("{}:{}", a.value.transport.as_str(), a.value.rest))
                    .unwrap_or_default(),
            ),
            "expect" => (
                layers.expect.map(|l| l.as_str()),
                d.expect
                    .iter()
                    .map(|(k, v)| format!("{}={v}", k.as_str()))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            "settings" => (
                layers.settings.map(|l| l.as_str()),
                d.settings
                    .iter()
                    .flat_map(|t| &t.entries)
                    .map(|e| format!("{}={}", e.key, scalar(&e.value.kind)))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            other => panic!("a key of the cases: {other}"),
        };
        assert_eq!(got_layer.unwrap_or("none"), layer, "{line}");
        assert_eq!(got_value, value, "{line}");
    }

    for (case, file, expected) in REFUSED {
        let tree = parse_toml(file.as_bytes()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let decoded = decode_bench_local(&tree, Some("desk3"));
        let mut found = decoded.diagnostics.clone();
        if let Some(local) = &decoded.value {
            let layered = layer_bench(&shared, Some(local));
            assert!(layered.value.is_none(), "{case}");
            found.extend(layered.diagnostics);
        }
        let mut text = String::from("hbs-diag 1\n");
        for finding in &found {
            let before = &file[..finding.range.start];
            let line = before.matches('\n').count() + 1;
            let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
            text.push_str(&format!(
                "{line}:{column} {} {} {} {}..{}\n",
                finding.severity.as_str(),
                finding.layer.as_str(),
                finding.kind.0,
                finding.range.start,
                finding.range.end
            ));
        }
        assert_eq!(text, expected, "{case}");
    }
}

fn scalar(kind: &hbs_schema::TreeKind) -> String {
    match kind {
        hbs_schema::TreeKind::Text(text) => text.clone(),
        hbs_schema::TreeKind::Integer(number) => number.to_string(),
        hbs_schema::TreeKind::Bool(flag) => flag.to_string(),
        other => panic!("not a scalar of the fixture: {other:?}"),
    }
}
