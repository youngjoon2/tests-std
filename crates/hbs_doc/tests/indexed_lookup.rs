#![allow(clippy::unwrap_used)]
use hbs_doc::*;
use proptest::{prelude::*, test_runner::RngSeed};
use std::sync::Arc;

fn compare(source: &str, references: &[(String, String, Option<String>)]) {
    let document = Document::from_text(source);
    let index = document.lookup_index();
    for (tc, sequence, command) in references {
        let reference = ExternalReference {
            tc,
            sequence,
            command: command.as_deref(),
        };
        let indexed = index
            .lookup(reference)
            .map(|value| value.materialize())
            .map_err(|error| error.materialize());
        assert_eq!(
            indexed,
            document.lookup(reference),
            "{source:?}, {reference:?}"
        );
    }
}

fn field() -> impl Strategy<Value = String> {
    prop_oneof![
        (1u8..5).prop_map(|n| n.to_string()),
        prop::sample::select(vec![
            "",
            "-",
            "0",
            "01",
            "+1",
            " 1",
            "1 ",
            "-0",
            "18446744073709551616",
            "Fake",
            "fAKE",
            "Other",
            " Fake",
            "ÄFake",
            "äfake",
            "가짜",
            "\u{3000}Fake"
        ])
        .prop_map(str::to_owned),
        ".{0,12}",
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, failure_persistence: None, rng_seed: RngSeed::Fixed(0x98_02), ..ProptestConfig::default() })]
    #[test]
    fn indexed_matches_original_for_small_structured_and_broken_inputs(
        rows in prop::collection::vec((field(), field(), field()), 0..20),
        suffix in prop::sample::select(vec!["", "broken\n", "\"open\n#maybe\n\n", " \n", "#comment\r\n"]),
        references in prop::collection::vec((field(), field(), prop::option::of(field())), 0..20),
        header in prop::sample::select(vec!["TC#,Sequence,Command,Params,WindowTime,Description\n", "wrong,header\n", ""]),
    ) {
        let mut source = header.to_owned();
        for (tc, seq, name) in rows { source.push_str(&format!("{tc},{seq},{name},,,\n")); }
        source.push_str(suffix);
        compare(&source, &references);
    }

    #[test]
    fn indexed_matches_original_for_arbitrary_utf8(
        chars in prop::collection::vec(any::<char>(), 0..160),
        references in prop::collection::vec((field(), field(), prop::option::of(field())), 0..15),
    ) {
        compare(&chars.into_iter().collect::<String>(), &references);
    }
}

#[test]
fn partial_identities_and_unreadable_names_merge_in_file_order() {
    let source = "TC#,Sequence,Command,Params,WindowTime,Description\n1,,Bad,,,\n,1, Bad,,,\n,,Fake,,,\n1,1,Fake,,,\n2,,Fake,,,\n1,1, Fake,,,\n1,1,fAKE,,,\n";
    let references = [Some("Fake"), Some("Other"), None, Some(" Fake")]
        .into_iter()
        .map(|name| ("1".into(), "1".into(), name.map(str::to_owned)))
        .collect::<Vec<_>>();
    compare(source, &references);
    let document = Document::from_text(source);
    let index = document.lookup_index();
    let Err(IndexedLookupError::Incomplete { unresolved, .. }) = index.lookup(ExternalReference {
        tc: "1",
        sequence: "1",
        command: Some("Fake"),
    }) else {
        panic!()
    };
    assert_eq!(
        unresolved.iter().map(|row| row.line).collect::<Vec<_>>(),
        [2, 3, 4, 7]
    );
}

#[test]
fn repeated_ambiguous_queries_share_candidates_without_materializing() {
    let document = Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,\n1,1,fAKE,,,\n",
    );
    let index = document.lookup_index();
    let query = || {
        index
            .lookup(ExternalReference {
                tc: "1",
                sequence: "1",
                command: Some("Fake"),
            })
            .unwrap()
    };
    let IndexedRowLookup::Ambiguous { candidates: a, .. } = query() else {
        panic!()
    };
    let IndexedRowLookup::Ambiguous { candidates: b, .. } = query() else {
        panic!()
    };
    assert!(Arc::ptr_eq(&a, &b));
    assert_eq!(
        a.as_ref(),
        &document.rows().iter().map(|row| row.id).collect::<Vec<_>>()
    );
}
