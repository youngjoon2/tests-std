#![allow(clippy::unwrap_used)]
use hbs_hilbench::{
    BuildInspection, ErrorKind, InspectDiagnostic, InspectOutcome, InspectTruncation, Inspection,
    InspectionScope, ShapeProblem,
};
use hbs_rpc::Message;
use serde_json::json;

fn decode_result(result: &str) -> InspectOutcome {
    let message =
        Message::parse(format!(r#"{{"jsonrpc":"2.0","id":1,"result":{result}}}"#).as_bytes())
            .unwrap();
    let result = Inspection::decode(&message);
    // AC11: every branch of the process-free surface also exposes its basis.
    assert!(result.contracts().iter().any(|row| row.id == "HC-211"));
    result
}
fn envelope(text: &str) -> InspectOutcome {
    decode_result(&json!({"content":[{"type":"text","text":text}]}).to_string())
}
fn inspect(text: &str) -> hbs_hilbench::Inspection {
    let InspectOutcome::Inspection(value) = envelope(text) else {
        panic!("{text}")
    };
    value
}
fn invalid(text: &str) -> ErrorKind {
    let InspectOutcome::Invalid(error) = envelope(text) else {
        panic!("{text}")
    };
    error
}

#[test]
fn mixed_errors_keep_order_spelling_raw_and_limited_scope() {
    // HC-207/208/211; document 02 §5 L85–87, document 04 §3 L44–45.
    let value = inspect(include_str!("../fixtures/inspect-mixed.json"));
    assert_eq!(value.scope, InspectionScope::LimitedStatic);
    assert_eq!(value.build, BuildInspection::NotProvided);
    assert_eq!(value.truncation, InspectTruncation::Truncated);
    assert!(
        value
            .limitation()
            .contains("필수값·build·HW 준비를 보장하지 않는다")
    );
    assert!(
        value
            .limitation()
            .contains("모든 참조 script/include를 따라 검사하지 않는다")
    );
    assert_eq!(value.errors.len(), 4);
    assert_eq!(
        value.errors[0],
        InspectDiagnostic::Text("초기 실패: 원문\n그대로".into())
    );
    let InspectDiagnostic::Location(location) = &value.errors[1] else {
        panic!()
    };
    assert_eq!(location.message.as_deref(), Some("위치 오류"));
    assert_eq!(location.line.as_deref(), Some("-0"));
    assert_eq!(
        location.row_reference(),
        (
            Some("184467440737095516160123"),
            Some(" 002 "),
            Some("FakeCommand")
        )
    );
    assert!(location.raw.as_str().contains(r#""extra":{"x":1,"x":2}"#));
    let InspectDiagnostic::Location(no_message) = &value.errors[2] else {
        panic!()
    };
    assert_eq!(no_message.message, None);
    assert_eq!(no_message.row_reference(), (Some("0001"), Some("-0"), None));
    assert_eq!(no_message.raw.as_str(), r#"{"tc":"0001","sequence":-0}"#);
    let InspectDiagnostic::Location(empty) = &value.errors[3] else {
        panic!()
    };
    assert_eq!(empty.raw.as_str(), "{}");
    assert_eq!(empty.message, None);
    assert_eq!(empty.row_reference(), (None, None, None));
    assert_eq!(
        value.command_samples.unwrap().as_str(),
        r#"{"sample":1e-999,"sample":2}"#
    );
    for error in &value.errors {
        assert_eq!(error.source(), "hilbench 검사(inspect)");
    }
}

#[test]
fn empty_errors_and_three_truncation_states_never_claim_pass() {
    // HC-086/109/211: neither ok:true nor an empty list is a verdict.
    let base = include_str!("../fixtures/inspect-empty.json").trim();
    let absent = inspect(base);
    assert!(absent.errors.is_empty());
    assert_eq!(absent.truncation, InspectTruncation::Unknown);
    assert_eq!(absent.command_samples, None);
    assert_eq!(absent.scope, InspectionScope::LimitedStatic);
    assert_eq!(absent.build, BuildInspection::NotProvided);
    for (suffix, expected) in [
        ("true", InspectTruncation::Truncated),
        ("false", InspectTruncation::NotTruncated),
    ] {
        let value = inspect(&format!(
            r#"{{"schema_version":1,"ok":true,"data":{{"errors":[],"truncated":{suffix}}}}}"#
        ));
        assert_eq!(value.truncation, expected);
        assert_eq!(value.build, BuildInspection::NotProvided);
    }
}

#[test]
fn failure_classes_are_distinct_and_tool_failure_retains_envelope_detail() {
    // HC-103/107/207/208: arbitrary error codes remain verbatim.
    for code in ["busy", "unknown-future-code", "", "한글\n code"] {
        let source =
            json!({"schema_version":1,"ok":false,"error":{"code":code,"message":" reason "}})
                .to_string();
        assert!(
            matches!(envelope(&source), InspectOutcome::Envelope { code: c, message: m } if c == code && m == " reason ")
        );
        let failure = decode_result(
            &json!({"isError":true,"content":[{"type":"text","text":source}]}).to_string(),
        );
        let InspectOutcome::ToolFailure { envelope } = failure else {
            panic!()
        };
        assert!(
            matches!(*envelope, Err(ErrorKind::Envelope { code: c, message: m }) if c == code && m == " reason ")
        );
    }
    let InspectOutcome::ToolFailure { envelope } =
        decode_result(r#"{"isError":true,"content":[]}"#)
    else {
        panic!()
    };
    assert!(matches!(*envelope, Err(ErrorKind::Shape { .. })));
    let source = include_str!("../fixtures/inspect-empty.json");
    let InspectOutcome::ToolFailure { envelope } = decode_result(
        &json!({"isError":true,"content":[{"type":"text","text":source}]}).to_string(),
    ) else {
        panic!()
    };
    assert!(envelope.is_ok()); // Still a tool failure, never Inspection.
    for flag in [None, Some(false)] {
        let mut result = json!({"content":[{"type":"text","text":include_str!("../fixtures/inspect-busy.json")}],"structuredContent":{"schema_version":1,"ok":true,"data":{"errors":[]}}});
        if let Some(value) = flag {
            result["isError"] = value.into();
        }
        assert!(matches!(
            decode_result(&result.to_string()),
            InspectOutcome::Envelope { .. }
        ));
    }
}

#[test]
fn strict_carrier_envelope_and_known_field_types() {
    // HC-196 1–7 / HC-207–211: no coercion or partial success.
    for result in [
        r#"{}"#,
        r#"{"content":null}"#,
        r#"{"content":[]}"#,
        r#"{"content":[{},{}]}"#,
        r#"{"content":[{"type":"image","text":"{}"}]}"#,
        r#"{"content":[{"type":"text"}]}"#,
        r#"{"content":[{"type":"text","text":null}]}"#,
        r#"{"content":[17]}"#,
        r#"{"content":[],"isError":null}"#,
    ] {
        assert!(
            matches!(decode_result(result), InspectOutcome::Invalid(_)),
            "{result}"
        );
    }
    for text in [
        "",
        "{} {}",
        "{} log",
        "\u{feff}{}",
        "null",
        "[]",
        "{}",
        r#"{"schema_version":null,"ok":true,"data":{"errors":[]}}"#,
        r#"{"schema_version":1,"data":{"errors":[]}}"#,
        r#"{"schema_version":1,"ok":null,"data":{"errors":[]}}"#,
        r#"{"schema_version":1,"ok":"true","data":{"errors":[]}}"#,
        r#"{"schema_version":1,"ok":true}"#,
        r#"{"schema_version":1,"ok":true,"data":null}"#,
        r#"{"schema_version":1,"ok":true,"data":[]}"#,
        r#"{"schema_version":1,"ok":true,"data":{"errors":[]},"error":null}"#,
        r#"{"schema_version":1,"ok":false,"error":{}}"#,
        r#"{"schema_version":1,"ok":false,"error":{"code":null,"message":"x"}}"#,
        r#"{"schema_version":1,"ok":false,"error":{"code":"x","message":1}}"#,
        r#"{"schema_version":1,"ok":false,"error":{"code":"x","message":"x"},"data":{}}"#,
    ] {
        assert!(
            matches!(envelope(text), InspectOutcome::Invalid(_)),
            "{text}"
        );
    }
    for version in ["2", "\"1\"", "1.0", "1e0", "true", "{}"] {
        assert!(matches!(
            invalid(&format!(
                r#"{{"schema_version":{version},"ok":true,"data":{{"errors":[]}}}}"#
            )),
            ErrorKind::UnknownSchema { .. }
        ));
    }
    for data in [
        "{}",
        r#"{"errors":null}"#,
        r#"{"errors":{}}"#,
        r#"{"errors":[],"truncated":null}"#,
        r#"{"errors":[],"truncated":1}"#,
        r#"{"errors":[],"command_samples":null}"#,
    ] {
        assert!(matches!(
            invalid(&format!(
                r#"{{"schema_version":1,"ok":true,"data":{data}}}"#
            )),
            ErrorKind::Shape { .. }
        ));
    }
}

#[test]
fn bad_element_rejects_whole_list_with_index_and_original_element() {
    // HC-211: index refers to the original ordered list, no dropped entries.
    for element in [
        "null",
        "12",
        "true",
        "[]",
        r#"{"message":null}"#,
        r#"{"message":12}"#,
        r#"{"line":"1"}"#,
        r#"{"line":1.0}"#,
        r#"{"line":1e0}"#,
        r#"{"line":null}"#,
        r#"{"tc":false}"#,
        r#"{"tc":1.0}"#,
        r#"{"sequence":null}"#,
        r#"{"command":1}"#,
    ] {
        let text = format!(
            r#"{{"schema_version":1,"ok":true,"data":{{"errors":["before",{element},"after"]}}}}"#
        );
        let ErrorKind::Shape { path, excerpt, .. } = invalid(&text) else {
            panic!("{element}")
        };
        assert!(path.starts_with("$.data.errors[1]"), "{path}");
        assert_eq!(excerpt.bytes, element.as_bytes());
    }
}

#[test]
fn duplicate_read_objects_fail_and_opaque_interiors_remain_raw() {
    // HC-196 7 / HC-208/211; decoded keys, including unknown keys, collide.
    for (source, expected_path, key) in [
        (
            r#"{"schema_version":1,"ok":false,"ok":true,"data":{"errors":[]}}"#,
            "$",
            "ok",
        ),
        (
            r#"{"schema_version":1,"ok":true,"data":{"errors":[],"\u0065rrors":[]}}"#,
            "$.data",
            "errors",
        ),
        (
            r#"{"schema_version":1,"ok":false,"error":{"code":"busy","code":"x","message":"x"}}"#,
            "$.error",
            "code",
        ),
        (
            r#"{"schema_version":1,"ok":true,"data":{"errors":[{"unknown":1,"unknown":2}]}}"#,
            "$.data.errors[0]",
            "unknown",
        ),
    ] {
        let ErrorKind::Shape { path, problem, .. } = invalid(source) else {
            panic!()
        };
        assert_eq!(path, expected_path);
        assert_eq!(problem, ShapeProblem::DuplicateKey { key: key.into() });
    }
    // Unknown value interiors and samples are deliberately not reinterpreted.
    let value = inspect(
        r#"{"schema_version":1,"ok":true,"data":{"errors":[{"extension":{"a":1,"a":2}}],"command_samples":{"z":1,"z":2}},"extra":{"n":1,"n":2}}"#,
    );
    assert_eq!(value.command_samples.unwrap().as_str(), r#"{"z":1,"z":2}"#);
}

#[test]
fn arbitrary_small_tool_results_are_total_and_deterministic() {
    // ER-5 / AC14. Noise plus structured neighborhoods exercise inner readers.
    let mut seed = 27_u64;
    for case in 0..1024 {
        let mut text = String::new();
        for _ in 0..(case % 193) {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            text.push(char::from((seed >> 32) as u8));
        }
        let result = match case % 4 {
            0 => json!({"content":[{"type":"text","text":text}]}).to_string(),
            1 => json!({"content":[text],"isError":case % 2 == 0}).to_string(),
            2 => json!({"content":[{"type":"text","text":json!({"schema_version":1,"ok":true,"data":{"errors":[text]}}).to_string()}]}).to_string(),
            _ => json!({"content":text}).to_string(),
        };
        assert_eq!(
            format!("{:?}", decode_result(&result)),
            format!("{:?}", decode_result(&result))
        );
    }
    for fixture in [
        include_str!("../fixtures/inspect-empty.json"),
        include_str!("../fixtures/inspect-mixed.json"),
        include_str!("../fixtures/inspect-busy.json"),
    ] {
        for boundary in fixture
            .char_indices()
            .map(|(i, _)| i)
            .chain([fixture.len()])
        {
            let part = &fixture[..boundary];
            assert_eq!(
                format!("{:?}", envelope(part)),
                format!("{:?}", envelope(part))
            );
        }
        for (index, _) in fixture.char_indices() {
            let mut damaged = fixture.to_owned();
            let end = index + fixture[index..].chars().next().unwrap().len_utf8();
            damaged.replace_range(index..end, "!");
            assert_eq!(
                format!("{:?}", envelope(&damaged)),
                format!("{:?}", envelope(&damaged))
            );
        }
    }
}

#[test]
fn inspect_fixture_bytes_are_utf8_lf_without_bom() {
    // TS-8: the hand-authored fixtures are not platform-newline conversions.
    for bytes in [
        include_bytes!("../fixtures/inspect-tool.json").as_slice(),
        include_bytes!("../fixtures/inspect-mixed.json").as_slice(),
        include_bytes!("../fixtures/inspect-empty.json").as_slice(),
        include_bytes!("../fixtures/inspect-busy.json").as_slice(),
    ] {
        assert!(std::str::from_utf8(bytes).is_ok());
        assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(!bytes.contains(&b'\r'));
        assert!(bytes.ends_with(b"\n"));
    }
}

#[test]
fn two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit() {
    // T027 F1/F3; HC-207 cardinality must fail even if first text is valid.
    let valid = include_str!("../fixtures/inspect-empty.json");
    for second in [valid, include_str!("../fixtures/inspect-busy.json")] {
        let result =
            json!({"content":[{"type":"text","text":valid},{"type":"text","text":second}]});
        assert!(matches!(
            decode_result(&result.to_string()),
            InspectOutcome::Invalid(ErrorKind::Shape {
                problem: ShapeProblem::ExpectedSingleText,
                ..
            })
        ));
    }
    // HC-211; changing these public distinctions must fail a test.
    for (element, expected) in [
        (r#"{"line":"1"}"#, ShapeProblem::ExpectedInteger),
        (r#"{"tc":1.5}"#, ShapeProblem::ExpectedStringOrInteger),
        (r#"17"#, ShapeProblem::ExpectedStringOrObject),
    ] {
        let ErrorKind::Shape { problem, .. } = invalid(&format!(
            r#"{{"schema_version":1,"ok":true,"data":{{"errors":[{element}]}}}}"#
        )) else {
            panic!()
        };
        assert_eq!(problem, expected);
    }
}
