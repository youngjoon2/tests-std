#![cfg(test)]
use hbs_link::{LinkErrorKind, conformance::*};
use hbs_schema::{TypeId, Value};

const SAMPLE: &str = "hbs-vectors 1\nvector|example|relay@1|base|*\nopen\ninvoke|verb|open\narg|duration|quantity|2 s\nclose\nend\n";

#[test]
fn decoding_retains_types_order_and_explicit_byte_sources() {
    let decoded = decode_vectors(SAMPLE).unwrap();
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].id.as_str(), "example");
    assert!(
        matches!(&decoded[0].steps[1], VectorStep::Invoke { args, .. } if matches!(&args[0].1, Value::Quantity(q) if q.value.to_string() == "2" && q.unit.symbol == "s"))
    );
    for kind in ["relay@1", "supply@1", "example.external@2"] {
        let vectors = builtin_vectors(&TypeId::parse(kind).unwrap()).unwrap();
        assert!(vectors.iter().all(|v| v.kind.to_string() == kind));
        for id in [
            "safe_explicit",
            "safe_eof_idle",
            "safe_eof_blocked",
            "safe_eof_noninterruptible",
        ] {
            let vector = vectors.iter().find(|v| v.id.as_str() == id).unwrap();
            assert_eq!(vector.capability, Capability::SafetyEof);
        }
        assert!(matches!(
            vectors[0].steps.as_slice(),
            [
                VectorStep::Handshake(1),
                VectorStep::Open,
                VectorStep::CheckOpen,
                VectorStep::Declarations,
                VectorStep::Close
            ]
        ));
        for step in vectors.iter().flat_map(|v| &v.steps) {
            if let VectorStep::ExpectBytes { bytes, source } = step {
                assert!(!bytes.is_empty() && !source.is_empty());
            }
        }
    }
}

#[test]
fn malformed_data_is_not_empty_success_and_bounds_do_not_truncate() {
    for bad in [
        String::new(),
        SAMPLE.replace("hbs-vectors 1", "hbs-vectors 2"),
        SAMPLE.replace('\n', "\r\n"),
        SAMPLE.trim_end().into(),
        SAMPLE.replace("open\n", "unknown\n"),
        SAMPLE.replace("end\n", ""),
        SAMPLE.replace("|base|", "|mystery|"),
        SAMPLE.replace("2 s", "2 missing"),
        SAMPLE.replace("close\n", "bytes|aa zz|source\n"),
        SAMPLE.replace("close\n", "bytes|aa|\n"),
        SAMPLE.replace("close\n", "arg|duration|int|1\n"),
        SAMPLE.replace("open\ninvoke", "arg|x|int|1\ninvoke"),
        SAMPLE.replace("close\n", &"open\n".repeat(MAX_VECTOR_STEPS)),
        "x".repeat(MAX_VECTOR_BYTES + 1),
    ] {
        let error = decode_vectors(&bad).unwrap_err();
        assert_eq!(error.kind, LinkErrorKind::InvalidVector);
        assert!(error.detail.contains("line "));
    }
    let body = SAMPLE.strip_prefix("hbs-vectors 1\n").unwrap();
    assert!(decode_vectors(&format!("{SAMPLE}{body}")).is_err());
}

/// FU3-ENG E4, F6: a vector's quantity that does not parse is said in the parser's words, with
/// what was written, not in its `Debug` form. The slip: the parse error's variant and braces.
#[test]
fn a_quantity_the_vectors_cannot_read_is_said_in_words() {
    let error = decode_vectors(&SAMPLE.replace("2 s", "2 missing")).unwrap_err();
    // Line 5 is the `arg` line; no language is selected in this target, so the words are English.
    assert_eq!(error.detail, "vector line 5: Unknown unit missing");
}

#[test]
fn arguments_and_explicit_safe_entries_keep_the_written_types_and_plan() {
    let text = "hbs-vectors 1\nvector|values|raw@1|group:exchange|*\ninvoke|verb|write\narg|data|bytes|00 ff\narg|count|int|-2\narg|enabled|bool|false\narg|label|text|exact text\narg|mode|word|off\narg|at|address|18446744073709551615\nsafe-plan|7\nentry|0|off|10|20\nhealth\nkick\ncancel\nsubscribe|data\ncredit\nmark\nformat|no twin declaration\nreply|literal answer\nerror|outcome_unknown\nend\n";
    let vectors = decode_vectors(text).unwrap();
    let VectorStep::Invoke { args, .. } = &vectors[0].steps[0] else {
        panic!();
    };
    assert_eq!(
        args.iter()
            .map(|(_, value)| value.clone())
            .collect::<Vec<_>>(),
        [
            Value::Bytes(vec![0, 255]),
            Value::Int(-2),
            Value::Bool(false),
            Value::Text("exact text".into()),
            Value::Word(hbs_schema::Name::new("off").unwrap()),
            Value::Address(u64::MAX)
        ]
    );
    let VectorStep::StoreSafePlan { revision, entries } = &vectors[0].steps[1] else {
        panic!();
    };
    assert_eq!(*revision, 7);
    assert_eq!(entries[0].channel, "0");
    assert_eq!(entries[0].target.as_str(), "off");
    assert_eq!((entries[0].delay_ms, entries[0].grace_ms), (10, 20));
    for bad in [
        text.replace("|false", "|0"),
        text.replace("00 ff", "0ff"),
        text.replace("18446744073709551615", "18446744073709551616"),
        text.replace("entry|0|off|10|20", "entry|0|off|10|20\nentry|0|off|10|20"),
        text.replace("|group:exchange|", "|group:bad-name|"),
        text.replace("outcome_unknown", "passed"),
    ] {
        assert!(decode_vectors(&bad).is_err(), "{bad}");
    }
}
