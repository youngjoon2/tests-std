//! CX-c: hand-written mapping and layer cases, independent of the CLI and workspace.

use std::path::PathBuf;

use hbs_files::{
    ChainError, ImportRead, InputFile, ProfileChain, ProfileDecodeError, decode_profile_chain,
    import_source,
};
use hbs_plan::ImportSource;
use hbs_schema::{Severity, UnitTable};
use hbs_text::ByteRange;

fn file(name: &str, bytes: &[u8]) -> InputFile {
    InputFile {
        path: PathBuf::from("EXAMPLE/사슬 시험").join(name),
        bytes: bytes.to_vec(),
        // A supplied digest must pass through, not be recomputed from the bytes.
        digest: hbs_schema::fixtures::digest('a'),
    }
}

#[test]
fn every_import_answer_preserves_its_declared_plan_meaning() {
    let file = file("commands.hbt", b"\xef\xbb\xbf# exact\r\n");
    let formed = PathBuf::from("EXAMPLE/사슬 시험/../commands.hbt");
    let reads = [
        ImportRead::File {
            path: formed,
            file: file.clone(),
        },
        ImportRead::Missing,
        ImportRead::CaseMismatch {
            on_disk: "Commands.hbt".into(),
        },
        ImportRead::NotText {
            path: file.path.clone(),
            valid_up_to: 4,
            excerpt: None,
        },
        ImportRead::PathForm {
            text: "../commands\\bad.hbt".into(),
        },
        ImportRead::Unreadable {
            path: file.path.clone(),
            detail: "쓸 수 없음(입력 한도): 3행 길이 65537바이트, 한도 65536바이트".into(),
        },
    ];
    let expected = [
        ImportSource::File {
            path: "EXAMPLE/사슬 시험/../commands.hbt".into(),
            bytes: b"\xef\xbb\xbf# exact\r\n".to_vec(),
            digest: hbs_schema::fixtures::digest('a'),
        },
        ImportSource::Missing,
        ImportSource::CaseMismatch {
            on_disk: "Commands.hbt".into(),
        },
        ImportSource::NotText,
        ImportSource::PathForm {
            text: "../commands\\bad.hbt".into(),
        },
        ImportSource::Unreadable {
            detail: "쓸 수 없음(입력 한도): 3행 길이 65537바이트, 한도 65536바이트".into(),
        },
    ];
    for (read, expected) in reads.iter().zip(expected) {
        assert_eq!(import_source(read), expected);
    }
}

const LEAF: &str = "schema = 1\nname = \"leaf\"\nextends = \"middle\"\n";
const MIDDLE: &str = "schema = 1\nname = \"middle\"\nextends = \"root\"\n";
const ROOT: &str = "schema = 1\nname = \"root\"\n";

fn chain(texts: [&str; 3]) -> ProfileChain {
    ProfileChain {
        files: ["leaf.dut.toml", "middle.dut.toml", "root.dut.toml"]
            .into_iter()
            .zip(texts)
            .map(|(name, text)| file(name, text.as_bytes()))
            .collect(),
    }
}

#[test]
fn failed_middle_leaf_and_two_layers_keep_all_files_and_each_finding() {
    for broken in [
        [false, true, false],
        [true, false, false],
        [true, false, true],
        [false, true, true],
    ] {
        let texts = [LEAF, MIDDLE, ROOT].map(str::to_owned);
        let texts: Vec<_> = texts
            .into_iter()
            .zip(broken)
            .map(|(mut text, broken)| {
                if broken {
                    text.push_str("broken = true\n");
                }
                text
            })
            .collect();
        let chain = chain([&texts[0], &texts[1], &texts[2]]);
        let original = chain.clone();
        let decoded = decode_profile_chain(&chain, &UnitTable::product()).unwrap();
        assert_eq!(chain, original);
        assert!(decoded.profile.is_none());
        assert_eq!(decoded.layers.len(), 3);
        for (index, layer) in decoded.layers.iter().enumerate() {
            assert_eq!(layer.path, chain.files[index].path);
            assert_eq!(layer.name, ["leaf", "middle", "root"][index]);
            if broken[index] {
                assert_eq!(layer.diagnostics.len(), 1);
                let finding = &layer.diagnostics[0];
                assert_eq!(finding.kind.0, "key-unknown");
                assert_eq!(finding.severity, Severity::Error);
                let start = [44, 44, 25][index];
                assert_eq!(
                    finding.range,
                    ByteRange {
                        start,
                        end: start + 6
                    }
                );
            } else {
                assert!(layer.diagnostics.is_empty());
            }
        }
    }
}

#[test]
fn resolution_findings_belong_to_the_leaf_and_warnings_keep_the_profile() {
    let chain = chain([LEAF, MIDDLE, ROOT]);
    let decoded = decode_profile_chain(&chain, &UnitTable::product()).unwrap();
    let profile = decoded.profile.unwrap();
    assert_eq!(profile.name.as_str(), "leaf");
    assert_eq!(profile.extends.unwrap().value.as_str(), "middle");
    assert_eq!(decoded.layers[0].diagnostics.len(), 1);
    assert_eq!(decoded.layers[0].diagnostics[0].kind.0, "sim-model-missing");
    assert_eq!(decoded.layers[0].diagnostics[0].severity, Severity::Warning);
    assert!(
        decoded.layers[1..]
            .iter()
            .all(|layer| layer.diagnostics.is_empty())
    );

    let mut chain = chain;
    chain.files[0]
        .bytes
        .extend_from_slice(b"sim = \"model.toml\"\nsafe_order = [\"missing\"]\n");
    let decoded = decode_profile_chain(&chain, &UnitTable::product()).unwrap();
    assert!(decoded.profile.is_none());
    assert_eq!(decoded.layers[0].diagnostics.len(), 1);
    assert_eq!(decoded.layers[0].diagnostics[0].kind.0, "role-unknown");
    assert_eq!(decoded.layers[0].diagnostics[0].severity, Severity::Error);
    assert!(
        decoded.layers[1..]
            .iter()
            .all(|layer| layer.diagnostics.is_empty())
    );
}

#[test]
fn caller_built_invalid_chains_return_their_actual_failure() {
    assert_eq!(
        decode_profile_chain(&ProfileChain { files: vec![] }, &UnitTable::product()),
        Err(ProfileDecodeError::EmptyChain)
    );
    for bytes in [&b"\xff"[..], b"name = ["] {
        let file = file("leaf.dut.toml", bytes);
        let result = decode_profile_chain(
            &ProfileChain {
                files: vec![file.clone()],
            },
            &UnitTable::product(),
        );
        match result {
            Err(ProfileDecodeError::File(ChainError::NotText {
                path,
                valid_up_to,
                excerpt,
            })) if bytes == b"\xff" => {
                assert_eq!(path, file.path);
                assert_eq!(valid_up_to, 0);
                assert_eq!(
                    excerpt,
                    hbs_files::excerpt(bytes, ByteRange { start: 0, end: 0 }).map(Box::new)
                );
            }
            Err(ProfileDecodeError::File(ChainError::Toml { path, .. }))
                if bytes == b"name = [" =>
            {
                assert_eq!(path, file.path)
            }
            other => panic!("the actual parse failure was lost: {other:?}"),
        }
    }
    let mut file = file("wrong.txt", LEAF.as_bytes());
    let result = decode_profile_chain(
        &ProfileChain {
            files: vec![file.clone()],
        },
        &UnitTable::product(),
    );
    assert!(matches!(
        result,
        Err(ProfileDecodeError::File(ChainError::Input(_)))
    ));
    file.path.set_file_name("different.dut.toml");
    let decoded =
        decode_profile_chain(&ProfileChain { files: vec![file] }, &UnitTable::product()).unwrap();
    assert!(decoded.profile.is_none());
    assert_eq!(decoded.layers[0].diagnostics[0].kind.0, "name-mismatch");
}
