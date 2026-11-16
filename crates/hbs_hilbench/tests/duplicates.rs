// Hand-written fake responses and expectations: HC-196(7), T022 fix-r2 decision 1.
// No process, production serializer or inferred hilbench behavior is involved.
#![allow(clippy::unwrap_used)]

use hbs_catalog::Coverage;
use hbs_hilbench::{ContractStatus, ErrorKind, KbId, Query, Reply, ShapeProblem};
use hbs_rpc::{Exit, Output};

fn search() -> Query {
    Query::KbSearch {
        query: "fake".into(),
        kind: "fake".into(),
        top_k: "5".into(),
    }
}

fn get() -> Query {
    Query::KbGet {
        id: KbId::supplied("fake:id"),
    }
}

fn output(text: &str, code: Option<i64>) -> Output {
    Output {
        stdout: text.as_bytes().to_vec(),
        stderr: b"fake stderr\xff".to_vec(),
        exit: Exit { code },
    }
}

fn assert_duplicate(query: &Query, text: &str, path: &str, key: &str, excerpt: &str) {
    // HC-196(7), HC-199, HC-204: whole response fails, before exit-code
    // handling. Diagnostics retain bytes, decoded key and element location.
    for code in [Some(0), Some(1), Some(0xffff_ffff), None] {
        let out = output(text, code);
        let error = query.decode(&out).unwrap_err();
        assert_eq!(query.decode(&out), Err(error.clone()));
        let ErrorKind::Shape {
            path: actual_path,
            problem,
            excerpt: actual_excerpt,
        } = &error.kind
        else {
            panic!("expected duplicate shape error: {error:?}");
        };
        assert_eq!(actual_path, path);
        assert_eq!(problem, &ShapeProblem::DuplicateKey { key: key.into() });
        assert_eq!(
            actual_excerpt.bytes,
            excerpt.as_bytes()[..excerpt.len().min(512)]
        );
        assert_eq!(actual_excerpt.truncated, excerpt.len() > 512);
        assert_eq!(error.diagnostics.exit, Some(out.exit));
        let stdout = error.diagnostics.stdout.as_ref().unwrap();
        assert_eq!(stdout.bytes, out.stdout[..out.stdout.len().min(512)]);
        assert_eq!(stdout.truncated, out.stdout.len() > 512);
        let stderr = error.diagnostics.stderr.as_ref().unwrap();
        assert_eq!(stderr.bytes, out.stderr);
        assert!(!stderr.truncated);
        assert!(
            error.contracts.iter().any(|row| {
                row.id == "HC-196" && row.status == ContractStatus::AssumedUnverified
            })
        );
    }
}

#[test]
fn review_eight_duplicate_responses_are_shape_errors() {
    // Exact eight stdout examples from fix-r2 F1. No last/first value wins,
    // including both ok orders and the formerly bypassed schema check.
    for (query, text, key) in [
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"ok":true,"data":{}}"#,
            "ok",
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"ok":false,"error":{"code":"x","message":"y"}}"#,
            "ok",
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":2,"schema_version":1,"ok":true,"data":{}}"#,
            "schema_version",
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"data":{"a":1},"data":{"b":2}}"#,
            "data",
        ),
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{},"hbstudio_surrogate":{"scenario":"a"},"hbstudio_surrogate":{"scenario":"b"}}"#,
            "hbstudio_surrogate",
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"A"}],"commands":[{"name":"B"}]}"#,
            "commands",
        ),
    ] {
        assert_duplicate(&query, text, "$", key, text);
    }
    assert_duplicate(
        &Query::Capabilities,
        r#"{"schema":1,"features":{"fake":true,"fake":false}}"#,
        "$.features",
        "fake",
        r#"{"fake":true,"fake":false}"#,
    );
    assert_duplicate(
        &Query::Catalog,
        r#"{"schema":1,"tool":1,"commands":[{"name":"A","name":"B"}]}"#,
        "$.commands[0]",
        "name",
        r#"{"name":"A","name":"B"}"#,
    );
}

#[test]
fn known_duplicates_cover_remaining_interpreted_objects() {
    // HC-196(7): all five roots; all structured inner objects, including
    // errors for all three KB queries and the Studio marker.
    for (query, text, path, key, excerpt) in [
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[]},"data":{"results":[]}}"#,
            "$",
            "data",
            r#"{"schema_version":1,"ok":true,"data":{"results":[]},"data":{"results":[]}}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"\u006fk":true,"data":{"body":""}}"#,
            "$",
            "ok",
            r#"{"schema_version":1,"ok":true,"\u006fk":true,"data":{"body":""}}"#,
        ),
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{},"hbstudio_surrogate":{"scenario":"a","scenario":"b"}}"#,
            "$.hbstudio_surrogate",
            "scenario",
            r#"{"scenario":"a","scenario":"b"}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"A","lifecycle":{"role":"a","role":"b"}}]}"#,
            "$.commands[0].lifecycle",
            "role",
            r#"{"name":"A","lifecycle":{"role":"a","role":"b"}}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[],"results":[]}}"#,
            "$.data",
            "results",
            r#"{"results":[],"results":[]}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{"id":"a","id":"b","snippet":""}]}}"#,
            "$.data.results[0]",
            "id",
            r#"{"id":"a","id":"b","snippet":""}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"a","body":"b"}}"#,
            "$.data",
            "body",
            r#"{"body":"a","body":"b"}"#,
        ),
    ] {
        assert_duplicate(&query, text, path, key, excerpt);
    }
    for query in [Query::KbStatus, search(), get()] {
        assert_duplicate(
            &query,
            r#"{"schema_version":1,"ok":false,"error":{"code":"a","code":"b","message":""}}"#,
            "$.error",
            "code",
            r#"{"code":"a","code":"b","message":""}"#,
        );
    }
}

#[test]
fn unknown_and_escaped_keys_are_checked_at_every_interpreted_object() {
    // HC-196(7): the rule covers unrecognized keys, after JSON decoding,
    // regardless of field order or whether the duplicated value is identical.
    for (query, text) in [
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{},"fake":null,"\u0066ake":null}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[],"fake":null,"\u0066ake":null}"#,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"data":{},"fake":null,"\u0066ake":null}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[]},"fake":null,"\u0066ake":null}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"data":{"body":""},"fake":null,"\u0066ake":null}"#,
        ),
    ] {
        assert_duplicate(&query, text, "$", "fake", text);
    }
    for (query, text, path, excerpt) in [
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{"fake":null,"\u0066ake":null}}"#,
            "$.features",
            r#"{"fake":null,"\u0066ake":null}"#,
        ),
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{},"hbstudio_surrogate":{"fake":null,"scenario":"a","\u0066ake":null}}"#,
            "$.hbstudio_surrogate",
            r#"{"fake":null,"scenario":"a","\u0066ake":null}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"fake":null,"name":"A","\u0066ake":null}]}"#,
            "$.commands[0]",
            r#"{"fake":null,"name":"A","\u0066ake":null}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"A","lifecycle":{"fake":null,"\u0066ake":null}}]}"#,
            "$.commands[0].lifecycle",
            r#"{"name":"A","lifecycle":{"fake":null,"\u0066ake":null}}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"fake":null,"results":[],"\u0066ake":null}}"#,
            "$.data",
            r#"{"fake":null,"results":[],"\u0066ake":null}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{"fake":null,"id":"","snippet":"","\u0066ake":null}]}}"#,
            "$.data.results[0]",
            r#"{"fake":null,"id":"","snippet":"","\u0066ake":null}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"data":{"fake":null,"body":"","\u0066ake":null}}"#,
            "$.data",
            r#"{"fake":null,"body":"","\u0066ake":null}"#,
        ),
    ] {
        assert_duplicate(&query, text, path, "fake", excerpt);
    }
    for query in [Query::KbStatus, search(), get()] {
        assert_duplicate(
            &query,
            r#"{"schema_version":1,"ok":false,"error":{"fake":null,"code":"a","message":"","\u0066ake":null}}"#,
            "$.error",
            "fake",
            r#"{"fake":null,"code":"a","message":"","\u0066ake":null}"#,
        );
    }
    for (text, key, excerpt) in [
        (
            r#"{"schema":1,"features":{"한글":1,"\ud55c\uae00":2}}"#,
            "한글",
            r#"{"한글":1,"\ud55c\uae00":2}"#,
        ),
        (
            r#"{"schema":1,"features":{"🧪":1,"\ud83e\uddea":2}}"#,
            "🧪",
            r#"{"🧪":1,"\ud83e\uddea":2}"#,
        ),
        (
            r#"{"schema":1,"features":{"":1,"":2}}"#,
            "",
            r#"{"":1,"":2}"#,
        ),
        (
            r#"{"schema":1,"features":{"a.\n[]":1,"a.\u000a[]":2}}"#,
            "a.\n[]",
            r#"{"a.\n[]":1,"a.\u000a[]":2}"#,
        ),
    ] {
        assert_duplicate(&Query::Capabilities, text, "$.features", key, excerpt);
    }
}

#[test]
fn catalog_duplicate_after_stdout_prefix_keeps_element_index_and_excerpt() {
    // HC-199 / FB-1: preceding good elements cannot conceal an invalid one.
    let prefix = " ".repeat(600);
    for (element, path, key) in [
        (r#"{"name":"a","name":"b"}"#, "$.commands[1]", "name"),
        (
            r#"{"name":"b","lifecycle":{"family":"a","family":"b"}}"#,
            "$.commands[1].lifecycle",
            "family",
        ),
    ] {
        let text =
            format!(r#"{{"schema":1,"tool":1,"commands":[{{"name":"fake"}} ,{prefix}{element}]}}"#);
        assert_duplicate(&Query::Catalog, &text, path, key, element);
    }
}

#[test]
fn opaque_values_keep_duplicate_keys_and_exact_json_tokens() {
    // HC-196(7), HC-197/198/201/203: RawJson interiors are exempt, including
    // duplicate escape-equivalent keys, nested arrays, spacing and huge numbers.
    let Reply::Capabilities(caps) = Query::Capabilities
        .decode(&output(
            r#"{"schema":{ "x":1, "\u0078":2 },"features":{"fake":[{ "x":1, "\u0078":2 }]}}"#,
            Some(0),
        ))
        .unwrap()
    else {
        panic!("capabilities");
    };
    assert_eq!(caps.schema.as_str(), r#"{ "x":1, "\u0078":2 }"#);
    assert_eq!(caps.features.len(), 1);
    assert_eq!(caps.features["fake"].as_str(), r#"[{ "x":1, "\u0078":2 }]"#);

    let Reply::Catalog(catalog) = Query::Catalog.decode(&output(
        r#"{"schema":{ "x":1, "\u0078":2 },"tool":{"v":123456789012345678901234567890,"v":1e99},"commands":[]}"#, Some(0)
    )).unwrap() else { panic!("catalog"); };
    assert_eq!(catalog.schema.as_str(), r#"{ "x":1, "\u0078":2 }"#);
    assert_eq!(
        catalog.tool.as_str(),
        r#"{"v":123456789012345678901234567890,"v":1e99}"#
    );

    let Reply::KbStatus(status) = Query::KbStatus.decode(&output(
        r#"{"schema_version":1,"ok":true,"data":{"results":[],"results":[{ "x":1, "\u0078":2 }]}}"#, Some(0)
    )).unwrap() else { panic!("status"); };
    assert_eq!(
        status.data.as_str(),
        r#"{"results":[],"results":[{ "x":1, "\u0078":2 }]}"#
    );

    let Reply::KbGet(card) = get().decode(&output(
        r#"{"schema_version":1,"ok":true,"data":{"body":"fake","next_part":{ "x":1, "\u0078":2 },"next_offset":[{"x":1,"x":2}]}}"#, Some(0)
    )).unwrap() else { panic!("get"); };
    assert_eq!(
        card.continuation.next_part.unwrap().as_str(),
        r#"{ "x":1, "\u0078":2 }"#
    );
    assert_eq!(
        card.continuation.next_offset.unwrap().as_str(),
        r#"[{"x":1,"x":2}]"#
    );
    assert_eq!(card.card.coverage.value(), Some(&Coverage::Partial));
}

#[test]
fn unparsed_extensions_and_distinct_decoded_keys_remain_allowed() {
    // HC-196(5),(7): do not recurse into unparsed extension values, normalize
    // Unicode, fold case, or treat the same key in different objects as duplicate.
    for (query, text) in [
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{"fake":true,"Fake":false,"é":1,"e\u0301":2,"\\u0061":3,"a":4},"hbstudio_surrogate":{"scenario":"fake","extra":{"x":1,"x":2}},"extra":{"x":1,"x":2}}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"A","extra":{"x":1,"x":2},"lifecycle":{"extra":{"x":1,"x":2}}},{"name":"A"}],"extra":{"x":1,"x":2}}"#,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":true,"data":{},"extra":{"x":1,"x":2}}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{"id":"a","snippet":"","extra":{"x":1,"x":2}},{"id":"a","snippet":""}],"extra":{"x":1,"x":2}},"extra":{"x":1,"x":2}}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"","extra":{"x":1,"x":2}},"extra":{"x":1,"x":2}}"#,
        ),
    ] {
        assert!(query.decode(&output(text, Some(0))).is_ok(), "{text}");
    }
    for query in [Query::KbStatus, search(), get()] {
        let error = query.decode(&output(
            r#"{"schema_version":1,"ok":false,"error":{"code":"a","message":"b","extra":{"x":1,"x":2}}}"#, Some(0)
        )).unwrap_err();
        assert_eq!(
            error.kind,
            ErrorKind::Envelope {
                code: "a".into(),
                message: "b".into()
            }
        );
    }
}

#[test]
fn duplicate_input_prefixes_and_corruptions_are_total_and_deterministic() {
    // ER-5 / T022 AC18–19: exercise the new visitor's failure neighborhoods
    // with small fixed inputs, complementing tests/properties.rs random bytes.
    for (query, text) in [
        (
            Query::Capabilities,
            r#"{"schema":1,"features":{"a":1,"\u0061":2}}"#,
        ),
        (
            Query::Catalog,
            r#"{"schema":1,"tool":1,"commands":[{"name":"a","name":"b"}]}"#,
        ),
        (
            Query::KbStatus,
            r#"{"schema_version":1,"ok":false,"error":{"code":"a","code":"b","message":""}}"#,
        ),
        (
            search(),
            r#"{"schema_version":1,"ok":true,"data":{"results":[{"id":"a","id":"b","snippet":""}]}}"#,
        ),
        (
            get(),
            r#"{"schema_version":1,"ok":true,"data":{"body":"a","body":"b"}}"#,
        ),
    ] {
        let original = output(text, Some(0));
        for length in 0..=original.stdout.len() {
            let mut out = original.clone();
            out.stdout.truncate(length);
            assert_eq!(query.decode(&out), query.decode(&out));
        }
        for index in 0..original.stdout.len() {
            let mut out = original.clone();
            out.stdout[index] = b'!';
            assert_eq!(query.decode(&out), query.decode(&out));
        }
    }
}
