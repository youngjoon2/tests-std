use super::*;

fn overwrite(store: &MachineStore, root: &StoreRoot, kind: FileKind) -> Result<(), StoreError> {
    match kind {
        FileKind::Trust => store.enable_pack(fixtures::trust_record().entries.remove(0)),
        FileKind::Conformance => store.record_conformance(fixtures::conformance()),
        FileKind::Permits => fixtures::write_permit(root, &fixtures::permit()),
        FileKind::Locks => store
            .release_device(&DeviceLock {
                key: fixtures::device_key(),
                owner: fixtures::owner(),
            })
            .map_err(|error| match error {
                LockError::Store(error) => error,
                other => panic!("wrong refusal: {other:?}"),
            }),
        FileKind::Energize => store.finish_image(&fixtures::channel(), &fixtures::owner()),
    }
}

/// Catches unknown revisions being rounded or accepted, and overwriting unrecognized files.
#[test]
fn unknown_revisions_keep_the_exact_raw_value_and_are_never_overwritten() {
    let (folder, root) = scratch();
    put_hand(&root);
    let store = writer(&root);
    for (kind, hand) in HAND {
        let path = root.as_path().join(kind.filename());
        let hand = std::str::from_utf8(hand).unwrap();
        for revision in [
            "2",
            "1.0",
            "1e0",
            "184467440737095516160001",
            "-1",
            "null",
            "\"future\\u0032\"",
            "{\"future\":[1, 2]}",
        ] {
            let text = hand.replacen(
                "\"store_revision\":1",
                &format!("\"store_revision\":{revision}"),
                1,
            );
            fs::write(&path, text.as_bytes()).unwrap();
            for result in [
                MachineStore::open_writer(root.clone()).map(|_| ()),
                overwrite(&store, &root, kind),
            ] {
                assert!(
                    matches!(result, Err(StoreError::VersionUnknown { ref found, excerpt: Some(_), .. }) if found == revision),
                    "{kind:?}, {revision}: {result:?}"
                );
            }
            assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
        }
        fs::write(path, hand).unwrap();
    }
    fs::remove_dir_all(folder).unwrap();
}

/// Catches last-key-wins, nullable fields becoming optional, and invalid semantic keys being saved.
#[test]
fn malformed_and_ambiguous_storage_is_preserved_with_a_visible_error() {
    let (folder, root) = scratch();
    put_hand(&root);
    let store = writer(&root);
    for (kind, hand) in HAND {
        let hand = std::str::from_utf8(hand).unwrap();
        let array_key = match kind {
            FileKind::Trust => "admissions",
            FileKind::Conformance => "reports",
            FileKind::Permits => "grants",
            FileKind::Locks => "owners",
            FileKind::Energize => "intentions",
        };
        let prefix = format!("\"{array_key}\":[");
        let first = hand.find(&prefix).unwrap() + prefix.len();
        let last = hand.rfind("]}").unwrap();
        let duplicated = format!(
            "{}{},{}{}",
            &hand[..first],
            &hand[first..last],
            &hand[first..last],
            &hand[last..]
        );
        let mut corruptions = vec![
            hand.replacen(
                "\"store_revision\":1",
                "\"store_revision\":1,\"store_revision\":1",
                1,
            ),
            hand.replacen(
                "\"store_revision\":1",
                "\"store_revision\":1,\"new_member\":0",
                1,
            ),
            hand.replacen("\"store_revision\":1,", "", 1),
            hand.replacen(
                &format!("\"{array_key}\":"),
                &format!("\"{array_key}\":[],\"{array_key}\":"),
                1,
            ),
            duplicated,
            hand[..hand.len() - 2].to_owned(),
            format!("{hand}{{}}"),
        ];
        match kind {
            FileKind::Trust => {
                corruptions.extend([
                    hand.replace(",\"interpreter_path\":null", ""),
                    hand.replace(
                        "\"interpreter_path\":null",
                        "\"interpreter_path\":\"relative.exe\"",
                    ),
                    hand.replace(
                        "\"pack_place\":\"project\"",
                        "\"pack_place\":\"development\"",
                    ),
                    hand.replace("\"pack_version\":\"1.0.0\"", "\"pack_version\":\"01.0.0\""),
                    hand.replace(
                        "\"pack_name\":\"example.device\"",
                        "\"pack_name\":\"bad name\"",
                    ),
                    hand.replace("sha256:", "sha1:"),
                    hand.replace(
                        "\"interpreter_path\":null",
                        "\"interpreter_path\":null,\"interpreter_path\":null",
                    ),
                ]);
            }
            FileKind::Conformance => {
                corruptions.extend([
                    hand.replace("self_simulation", "verified"),
                    hand.replace(
                        "\"conformance_level\":\"self_simulation\"",
                        "\"conformance_level\":\"declared\",\"conformance_level\":\"self_simulation\"",
                    ),
                    hand.replace(
                        "\"capability_name\":\"output\"",
                        "\"capability_name\":\"output\",\"new_member\":false",
                    ),
                ]);
            }
            FileKind::Permits => {
                corruptions.extend([
                    hand.replace(",\"test_bundle_digest\":null", ""),
                    hand.replace(
                        "\"identity_variant\":\"matched\"",
                        "\"identity_variant\":\"matched\",\"gaps\":[]",
                    ),
                    hand.replace(
                        "\"identity_variant\":\"fields\"",
                        "\"identity_variant\":\"fields\",\"identity_variant\":\"absent\"",
                    ),
                    hand.replace(
                        "\"expires_utc_seconds\":2000000000",
                        "\"expires_utc_seconds\":1.5",
                    ),
                ]);
            }
            FileKind::Locks => {
                corruptions.extend([
                    hand.replace("192.0.2.1:1234", "192.0.2.1:001234"),
                    hand.replace("tcp:192.0.2.1:1234", "tcp:localhost:1234"),
                    hand.replace(",\"eof_bound_millis\":5000", ""),
                    hand.replace(
                        "\"birth_marker\":1001",
                        "\"birth_marker\":1001,\"birth_marker\":1002",
                    ),
                ]);
            }
            FileKind::Energize => {
                corruptions.extend([
                    hand.replace("\"intent_kind\":\"energize\"", "\"intent_kind\":\"safe\""),
                    hand.replace(
                        "\"role_name\":\"main\"",
                        "\"role_name\":\"main\",\"role_name\":\"other\"",
                    ),
                    hand.replace("\"process_number\":100", "\"process_number\":-1"),
                ]);
            }
        }
        let path = root.as_path().join(kind.filename());
        for text in corruptions {
            fs::write(&path, text.as_bytes()).unwrap();
            let error = overwrite(&store, &root, kind);
            assert!(
                matches!(
                    error,
                    Err(StoreError::Malformed {
                        excerpt: Some(_),
                        ..
                    })
                ),
                "{kind:?}: {error:?}; {text}"
            );
            assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
        }
        fs::write(path, hand).unwrap();
    }
    fs::remove_dir_all(folder).unwrap();
}

/// Catches unbounded input reads, truncation into a valid empty store, and erased invalid UTF-8.
#[test]
fn common_input_budgets_and_invalid_utf8_fail_without_replacement() {
    let (folder, root) = scratch();
    let store = writer(&root);
    fs::create_dir_all(root.as_path()).unwrap();
    let path = root.as_path().join(FileKind::Trust.filename());
    let limits = hbs_files::InputClass::MachineStore.limits();
    let mut at_limit = b"{\"store_revision\":1,\"admissions\":[]}\n".to_vec();
    while at_limit.len() < limits.bytes as usize {
        at_limit.push(if at_limit.len().is_multiple_of(1024) {
            b'\n'
        } else {
            b' '
        });
    }
    fs::write(&path, &at_limit).unwrap();
    assert!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries
            .is_empty()
    );
    let mut too_big = at_limit;
    too_big.push(b' ');
    let too_long = vec![b' '; limits.line.unwrap() + 1];
    for bytes in [
        too_big,
        too_long,
        b"{\"store_revision\":1,\"admissions\":\xff}".to_vec(),
    ] {
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            overwrite(&store, &root, FileKind::Trust),
            Err(StoreError::Malformed { .. })
        ));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::remove_dir_all(folder).unwrap();
}

/// Catches writing invalid caller values even though the previous file passed validation.
#[test]
fn invalid_incoming_values_cannot_replace_valid_records() {
    let (folder, root) = scratch();
    put_hand(&root);
    let store = writer(&root);
    let before: Vec<_> = HAND
        .iter()
        .map(|(kind, _)| fs::read(root.as_path().join(kind.filename())).unwrap())
        .collect();
    let mut relative = fixtures::trust_record().entries.remove(0);
    relative.interpreter = Some("relative.exe".into());
    let mut duplicate_trust = fixtures::trust_record();
    duplicate_trust
        .entries
        .push(duplicate_trust.entries[0].clone());
    let mut duplicate_ability = fixtures::conformance();
    duplicate_ability
        .capabilities
        .push(duplicate_ability.capabilities[0].clone());
    let mut duplicate_device = fixtures::permit();
    duplicate_device
        .binding
        .identities
        .push(duplicate_device.binding.identities[0].clone());
    let mut duplicate_adapter = fixtures::owner();
    duplicate_adapter
        .adapters
        .push(duplicate_adapter.adapters[0].clone());
    let results = [
        store.enable_pack(relative),
        fixtures::write_trust(&root, &duplicate_trust),
        store.record_conformance(duplicate_ability),
        fixtures::write_permit(&root, &duplicate_device),
        store.record_intent(
            fixtures::channel(),
            &duplicate_adapter,
            IntentKind::ImageChange,
            None,
        ),
    ];
    for result in results {
        assert!(
            matches!(result, Err(StoreError::Malformed { .. })),
            "{result:?}"
        );
    }
    for ((kind, _), bytes) in HAND.iter().zip(before) {
        assert_eq!(
            fs::read(root.as_path().join(kind.filename())).unwrap(),
            bytes
        );
    }
    fs::remove_dir_all(folder).unwrap();
}
