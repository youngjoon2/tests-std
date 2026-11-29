//! S3-CX a: each test names the mutation in its contract, with hand-written bounds.

use std::fs;

use hbs_files::{
    IMAGE_BYTES_MAX, INPUT_LIMITS, ImportRead, InputClass, InputError, InputLimitExceeded,
    InputLimits, MANIFEST_BYTES_MAX, PACK_PAYLOAD_LIMITS, check_input_limits, digest, read_import,
    read_input_limited, read_profile_chain,
};

use crate::support::{remove, scratch, write};

#[test]
fn all_fifteen_budgets_match_the_hand_table() {
    use InputClass::*;
    let classes = [
        Test,
        Import,
        Procedure,
        DutLayer,
        SimModel,
        Bench,
        Project,
        Manifest,
        TypeFile,
        CommandFile,
        Image,
        MachineStore,
        DriverDescriptor,
        ConformanceVector,
        DriverTemplate,
    ];
    let expected = classes.map(|class| {
        (
            class,
            match class {
                Manifest => InputLimits {
                    bytes: 1_048_576,
                    line: Some(1_048_576),
                },
                Image => InputLimits {
                    bytes: 67_108_864,
                    line: None,
                },
                _ => InputLimits {
                    bytes: 2_097_152,
                    line: Some(65_536),
                },
            },
        )
    });
    assert_eq!(INPUT_LIMITS, expected);
    for (class, limits) in expected {
        assert_eq!(class.limits(), limits);
    }
    assert_eq!(Manifest.limits().bytes, MANIFEST_BYTES_MAX);
    assert_eq!(Image.limits().bytes, IMAGE_BYTES_MAX);
    assert_eq!(
        PACK_PAYLOAD_LIMITS,
        InputLimits {
            bytes: 67_108_864,
            line: None
        }
    );
}

#[test]
fn every_byte_boundary_reads_exact_bytes_and_one_more_refuses_before_decoding() {
    let (root, folder) = scratch("files-budget-bytes");
    let path = folder.join("입력 바이트");
    for (class, limits) in INPUT_LIMITS {
        let mut bytes = vec![b' '; limits.bytes as usize];
        for at in (1023..bytes.len()).step_by(1024) {
            bytes[at] = b'\n';
        }
        write(&path, &bytes);
        let file = read_input_limited(&path, None, limits).unwrap();
        assert_eq!(file.bytes, bytes, "{class:?}");
        assert_eq!(file.path, path);
        assert_eq!(file.digest, digest(&bytes));
        bytes.push(0xff);
        write(&path, bytes);
        let error = read_input_limited(&path, None, limits).unwrap_err();
        // Package FU-LIM: the exceeded limit is the value, not words in a system's message.
        assert_eq!(
            error,
            InputError::Limit {
                path: path.clone(),
                exceeded: InputLimitExceeded::Bytes {
                    size: limits.bytes + 1,
                    limit: limits.bytes,
                },
            },
            "{class:?}"
        );
    }
    remove(&root);
}

/// Package FU-LIM (acceptance 1 and 3 in this crate): the error of an exceeded limit says the
/// limit's words in the language asked for, after the file, and does not call them the system's
/// message; the error of a read the system refused still names its words so. The words are
/// written by hand. Catches the limit said in one language whatever the language asked for (the
/// `Display`), its words named `운영체제 원문` / `OS message` (the error of before FU-LIM), the
/// path left out, the two limits' words swapped, and the system's words no longer named.
#[test]
fn an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so() {
    use hbs_schema::language::Language::{English, Korean};
    let path = std::path::PathBuf::from(r"C:\hbs-fixture\프로필\base.dut.toml");
    let bytes = InputError::Limit {
        path: path.clone(),
        exceeded: InputLimitExceeded::Bytes {
            size: 2_097_153,
            limit: 2_097_152,
        },
    };
    let line = InputError::Limit {
        path: path.clone(),
        exceeded: InputLimitExceeded::Line {
            line: 3,
            size: 65_537,
            limit: 65_536,
        },
    };
    let system = InputError::Read {
        path,
        detail: "EXAMPLE system words".to_owned(),
    };
    assert_eq!(
        bytes.message_in(Korean),
        r"C:\hbs-fixture\프로필\base.dut.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트"
    );
    assert_eq!(
        bytes.message_in(English),
        r"C:\hbs-fixture\프로필\base.dut.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes"
    );
    assert_eq!(
        line.message_in(Korean),
        r"C:\hbs-fixture\프로필\base.dut.toml · 쓸 수 없음(입력 한도): 3행 길이 65537바이트, 한도 65536바이트"
    );
    assert_eq!(
        line.message_in(English),
        r"C:\hbs-fixture\프로필\base.dut.toml · Unavailable (input limit): line 3 is 65537 bytes, limit 65536 bytes"
    );
    assert_eq!(
        system.message_in(Korean),
        r"C:\hbs-fixture\프로필\base.dut.toml · 운영체제 원문: EXAMPLE system words"
    );
    assert_eq!(
        system.message_in(English),
        r"C:\hbs-fixture\프로필\base.dut.toml · OS message: EXAMPLE system words"
    );
    // The chain carries the same words of its file.
    assert_eq!(
        hbs_files::ChainError::Input(bytes.clone()).message_in(Korean),
        bytes.message_in(Korean)
    );
}

#[test]
fn lines_count_bytes_not_scalars_and_exclude_only_first_bom_and_line_endings() {
    let limits = InputClass::Test.limits();
    for ending in ["\n", "\r\n", ""] {
        let text = format!("\u{feff}{}{ending}", "가".repeat(21_845) + "a");
        assert_eq!(check_input_limits(text.as_bytes(), limits), Ok(()));
        let text = format!("\u{feff}{}{ending}", "가".repeat(21_845) + "ab");
        assert_eq!(
            check_input_limits(text.as_bytes(), limits),
            Err(InputLimitExceeded::Line {
                line: 1,
                size: 65_537,
                limit: 65_536,
            })
        );
    }
    let single_cr = format!("{}\r{}\n", "a".repeat(40_000), "b".repeat(40_000));
    assert_eq!(
        check_input_limits(single_cr.as_bytes(), limits),
        Err(InputLimitExceeded::Line {
            line: 1,
            size: 80_001,
            limit: 65_536
        })
    );
    let trailing_cr = format!("{}\r", "a".repeat(65_536));
    assert_eq!(
        check_input_limits(trailing_cr.as_bytes(), limits),
        Err(InputLimitExceeded::Line {
            line: 1,
            size: 65_537,
            limit: 65_536
        })
    );
    let second = format!(
        "ok\r\n\u{feff}{}\n{}",
        "a".repeat(65_534),
        "b".repeat(65_538)
    );
    assert_eq!(
        check_input_limits(second.as_bytes(), limits),
        Err(InputLimitExceeded::Line {
            line: 2,
            size: 65_537,
            limit: 65_536,
        })
    );
    // Invalid UTF-8 remains the decoder's error even with an overlong earlier line.
    let mut invalid = vec![b'a'; 65_537];
    invalid.push(0xff);
    assert_eq!(check_input_limits(&invalid, limits), Ok(()));
    assert_eq!(
        check_input_limits(&invalid, InputClass::Image.limits()),
        Ok(())
    );
}

#[test]
fn all_text_classes_enforce_their_line_limit_and_images_do_not_interpret_lines() {
    for (class, limits) in INPUT_LIMITS {
        if let Some(limit) = limits.line {
            assert_eq!(check_input_limits(&vec![b'a'; limit], limits), Ok(()));
            let error = check_input_limits(&vec![b'a'; limit + 1], limits).unwrap_err();
            if class == InputClass::Manifest {
                assert_eq!(
                    error,
                    InputLimitExceeded::Bytes {
                        size: 1_048_577,
                        limit: 1_048_576
                    }
                );
            } else {
                assert_eq!(
                    error,
                    InputLimitExceeded::Line {
                        line: 1,
                        size: limit + 1,
                        limit
                    }
                );
            }
        }
    }
    assert_eq!(
        check_input_limits(&vec![b'a'; 65_537], InputClass::Image.limits()),
        Ok(())
    );
}

#[test]
fn import_and_each_chain_layer_use_the_same_budget_without_losing_error_paths() {
    let (root, folder) = scratch("files-budget-nested");
    let base = folder.join("test.hbt");
    let imported = folder.join("명령 파일.hbt");
    write(&imported, vec![b'x'; 65_537]);
    assert_eq!(
        read_import(&base, "명령 파일.hbt"),
        ImportRead::Unreadable {
            path: imported.clone(),
            detail: "Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes"
                .to_owned(),
        }
    );
    // The same file read whole: the line limit as the value (package FU-LIM).
    assert_eq!(
        read_input_limited(&imported, None, InputClass::Import.limits()),
        Err(InputError::Limit {
            path: imported.clone(),
            exceeded: InputLimitExceeded::Line {
                line: 1,
                size: 65_537,
                limit: 65_536,
            },
        })
    );
    assert_eq!(
        hbs_files::read_import_in(
            &base,
            "명령 파일.hbt",
            hbs_schema::language::Language::Korean
        ),
        ImportRead::Unreadable {
            path: imported,
            detail: "쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트".to_owned(),
        }
    );
    let leaf = folder.join("leaf.dut.toml");
    let ancestor = folder.join("base.dut.toml");
    write(&leaf, "schema = 1\nname = \"leaf\"\nextends = \"base\"\n");
    write(&ancestor, vec![b'x'; 2_097_153]);
    // Package FU-LIM: the ancestor's exceeded limit is the value, with its path.
    let refused = read_profile_chain(&leaf, &[]);
    assert_eq!(
        refused,
        Err(hbs_files::ChainError::Input(InputError::Limit {
            path: ancestor,
            exceeded: InputLimitExceeded::Bytes {
                size: 2_097_153,
                limit: 2_097_152,
            },
        }))
    );
    // The reader kept for the assembly gives the same answer whatever language it is given.
    for lang in hbs_schema::language::Language::ALL {
        assert_eq!(hbs_files::read_profile_chain_in(&leaf, &[], lang), refused);
    }
    remove(&root);
}

#[test]
fn accepted_inputs_still_check_expected_digest_and_keep_invalid_utf8_bytes() {
    let (root, folder) = scratch("files-budget-exact");
    let path = folder.join("그대로 입력");
    let bytes = b"\xef\xbb\xbf#\r\n\xff";
    write(&path, bytes);
    let expected = digest(bytes);
    let limits = InputClass::Test.limits();
    assert_eq!(
        read_input_limited(&path, Some(&expected), limits)
            .unwrap()
            .bytes,
        bytes
    );
    let wrong = digest(b"other");
    assert_eq!(
        read_input_limited(&path, Some(&wrong), limits),
        Err(InputError::DigestMismatch {
            path: path.clone(),
            expected: wrong,
            actual: expected,
        })
    );
    fs::remove_file(&path).unwrap();
    assert!(
        matches!(read_input_limited(&path, None, limits), Err(InputError::Read { path: named, .. }) if named == path)
    );
    remove(&root);
}
