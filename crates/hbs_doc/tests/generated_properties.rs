#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use hbs_doc::*;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

fn generated_text() -> impl Strategy<Value = String> {
    prop_oneof![
        proptest::collection::vec(any::<char>(), 0..128)
            .prop_map(|chars| chars.into_iter().collect()),
        proptest::collection::vec(
            prop_oneof![
                Just("TC#,Sequence,Command,Params,WindowTime,Description\n"),
                Just("1,1,Fake,key=false,300,fake\r\n"),
                Just("2,1,FakeOther,,,fake\n"),
                Just("\u{feff}"),
                Just("\"open\n"),
                Just("# fake\n"),
                Just(" \r"),
                Just("\n"),
                Just("broken,too,few\n"),
                Just("한글😀\0"),
                Just("\"\""),
            ],
            0..20
        )
        .prop_map(|pieces| pieces.concat()),
    ]
}

fn assert_integrity(document: &Document, bytes: &[u8]) {
    assert_eq!(document.serialize(), bytes);
    let mut ids = HashSet::new();
    for row in document.rows() {
        assert!(ids.insert(row.id));
        assert_eq!(document.row(row.id).unwrap().line, row.line);
        match document.lines()[row.line - 1].kind {
            LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => assert_eq!(id, row.id),
            _ => panic!("a data candidate must be referenced by its physical line"),
        }
    }
    support::assert_reparsed(document);
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(0x83_01),
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_utf8_with_partial_correspondence_is_lossless_and_unique(
        source in generated_text(),
        mapped in proptest::collection::vec(any::<bool>(), 0..24),
    ) {
        let parsed = Document::from_text(&source);
        let sources: Vec<_> = parsed.lines().iter().enumerate().map(|(i, _)| {
            mapped.get(i).copied().unwrap_or(false).then_some(i)
        }).collect();
        let mut generated = GeneratedDocument::new(source.as_bytes(), &sources).unwrap();
        assert_integrity(generated.document(), source.as_bytes());
        let before = generated.snapshot();
        let old_ids: HashSet<_> = before.rows().iter().map(|row| row.id).collect();
        generated.regenerate(source.as_bytes(), &sources).unwrap();
        assert_integrity(generated.document(), source.as_bytes());
        for (old, new) in before.rows().iter().zip(generated.document().rows()) {
            if sources[old.line - 1].is_some() {
                prop_assert_eq!(old.id, new.id);
            } else {
                prop_assert!(!old_ids.contains(&new.id));
            }
        }
    }

    #[test]
    fn arbitrary_generation_sequences_keep_first_key_id_pairs_one_to_one(
        steps in proptest::collection::vec((
            generated_text(),
            proptest::collection::vec(proptest::option::of(0u8..12), 0..24),
            any::<bool>(),
        ), 1..9),
    ) {
        let mut generated = GeneratedDocument::<u8>::new(b"", &[]).unwrap();
        let mut first_ids = HashMap::new();
        let mut issued = HashSet::new();
        for (source, mut sources, exact_length) in steps {
            let parsed = Document::from_text(&source);
            if exact_length {
                sources.resize(parsed.lines().len(), None);
            }
            let mut keys = HashSet::new();
            let unique = sources.iter().flatten().all(|key| keys.insert(*key));
            let valid = sources.len() == parsed.lines().len() && unique;
            let before = generated.snapshot();
            let result = generated.regenerate(source.as_bytes(), &sources);
            if !valid {
                prop_assert!(result.is_err());
                prop_assert!(Arc::ptr_eq(&before, &generated.snapshot()));
                continue;
            }
            result.unwrap();
            assert_integrity(generated.document(), source.as_bytes());
            for row in generated.document().rows() {
                let key = sources[row.line - 1];
                if let Some(previous) = key.and_then(|key| first_ids.get(&key)) {
                    prop_assert_eq!(row.id, *previous);
                } else {
                    prop_assert!(issued.insert(row.id));
                    if let Some(key) = key {
                        first_ids.insert(key, row.id);
                    }
                }
            }
        }
    }

    #[test]
    fn arbitrary_valid_snapshots_replayed_back_and_forth_keep_first_key_id_pairs(
        steps in proptest::collection::vec(
            proptest::collection::vec((0u8..12, 0u8..5), 0..12), 1..17,
        ),
    ) {
        let mut snapshots = vec![(String::new(), Vec::new())];
        for step in steps {
            let mut keys = HashSet::new();
            let mut source = String::from(
                "TC#,Sequence,Command,Params,WindowTime,Description\n",
            );
            let mut sources = vec![None];
            for (key, kind) in step {
                if !keys.insert(key) {
                    continue;
                }
                source.push_str(match kind {
                    0 => "1,1,Fake,,300,fake\n",
                    1 => " \n",
                    2 => "# fake\n",
                    3 => "\n",
                    _ => "broken\n",
                });
                sources.push((kind != 4).then_some(key));
            }
            snapshots.push((source, sources));
        }
        let mut generated = GeneratedDocument::<u8>::new(b"", &[]).unwrap();
        let mut first_ids = HashMap::new();
        let mut owners = HashMap::new();
        // Initial edits, then source undo and redo: no generator state is rewound.
        for (source, sources) in snapshots.iter()
            .chain(snapshots.iter().rev())
            .chain(snapshots.iter())
        {
            generated.regenerate(source.as_bytes(), sources).unwrap();
            assert_integrity(generated.document(), source.as_bytes());
            for row in generated.document().rows() {
                match sources[row.line - 1] {
                    Some(key) => {
                        let first = first_ids.entry(key).or_insert(row.id);
                        prop_assert_eq!(row.id, *first);
                        let owner = owners.entry(row.id).or_insert(Some(key));
                        prop_assert_eq!(*owner, Some(key));
                    }
                    None => prop_assert_eq!(owners.insert(row.id, None), None),
                }
            }
        }
    }

    #[test]
    fn arbitrary_bytes_are_exact_or_an_atomic_utf8_error(
        bytes in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let mut generated = GeneratedDocument::new(b"old\n", &[Some(0usize)]).unwrap();
        let before = generated.snapshot();
        match std::str::from_utf8(&bytes) {
            Ok(source) => {
                let parsed = Document::from_text(source);
                let sources: Vec<_> = (0..parsed.lines().len()).map(Some).collect();
                generated.regenerate(&bytes, &sources).unwrap();
                assert_integrity(generated.document(), &bytes);
            }
            Err(error) => {
                prop_assert_eq!(generated.regenerate(&bytes, &[]), Err(
                    GeneratedDocumentError::Parse(ParseError::InvalidUtf8 {
                        valid_up_to: error.valid_up_to(), error_len: error.error_len(),
                    })
                ));
                prop_assert!(Arc::ptr_eq(&before, &generated.snapshot()));
            }
        }
    }
}
