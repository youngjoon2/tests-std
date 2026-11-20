//! The two masks (`hbs_wire.md` 8 and 9.3): a line that holds real values at the masked places
//! becomes the reference line, every other byte stays as it is, every other line comes back
//! unchanged, and a line that is not one JSON object is refused.

use crate::support::{lines, transcripts, variants};
use hbs_record::fixtures::{
    TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN, TEXT_RUN_FOREIGN_SETPOINT,
    TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING, TEXT_RUN_PASS,
    TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST, TEXT_VARIANTS,
};
use hbs_wire::WireError;
use hbs_wire::device::mask_transcript_line;
use hbs_wire::record::mask_header;

fn masked_message(line: &str) -> String {
    match mask_transcript_line(line) {
        Ok(masked) => masked,
        Err(error) => panic!("{error:?}: {line}"),
    }
}

fn masked_record(line: &str) -> String {
    match mask_header(line) {
        Ok(masked) => masked,
        Err(error) => panic!("{error:?}: {line}"),
    }
}

#[test]
fn a_session_line_with_real_versions_masks_to_its_reference_line() {
    let mut versions = 0;
    for file in transcripts() {
        for (index, line) in lines(&file).into_iter().enumerate().skip(1) {
            let context = format!("{} line {}", file.name, index + 1);
            let Some(json) = line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")) else {
                continue;
            };
            // What a build writes in place of the mask: a version, quoted and escaped.
            let real = json.replace(r#""version":"*""#, r#""version":"0.1.0-dev+g1a2b \"x\"""#);
            if real != json {
                versions += 1;
            }
            assert_eq!(masked_message(&real), json, "{context}");
            assert_eq!(masked_message(json), json, "{context}: masking twice");
        }
    }
    // The host version and the adapter version of each of the eight sessions.
    assert_eq!(versions, 16);
}

#[test]
fn the_variants_mask_their_versions_and_nothing_else() {
    for (index, line) in lines(&variants()).into_iter().enumerate().skip(1) {
        let json = &line[2..];
        let expected = json.replace(r#""version":"0.0.0""#, r#""version":"*""#);
        assert_eq!(
            masked_message(json),
            expected,
            "variants line {}",
            index + 1
        );
    }
}

#[test]
fn the_transcript_mask_keeps_every_other_byte_and_looks_only_where_it_should() {
    // White space and member order stay as they are; only the value is replaced.
    assert_eq!(
        masked_message(
            r#"{ "method" : "initialize" , "params" : { "host" : { "version" : 7 , "name" : "h" } } }"#
        ),
        r#"{ "method" : "initialize" , "params" : { "host" : { "version" : "*" , "name" : "h" } } }"#
    );
    // Another method's host version is not masked, nor a version elsewhere in a reply.
    for line in [
        r#"{"method":"device.open","params":{"host":{"version":"1"}}}"#,
        r#"{"method":"Initialize","params":{"host":{"version":"1"}}}"#,
        r#"{"result":{"adapter":"x","version":"1"}}"#,
        r#"{"result":{"device":{"version":"1"}}}"#,
        r#"{"error":{"data":{"adapter":{"version":"1"}}}}"#,
        r#"{"params":{"adapter":{"version":"1"}}}"#,
    ] {
        assert_eq!(masked_message(line), line);
    }
    assert_eq!(
        masked_message(r#"{"result":{"adapter":{"version":{"major":1}}}}"#),
        r#"{"result":{"adapter":{"version":"*"}}}"#
    );
    for line in ["", "[]", "\"x\"", "{", "{} x"] {
        assert_eq!(
            mask_transcript_line(line),
            Err(WireError::NotObject),
            "{line:?}"
        );
    }
    assert_eq!(
        mask_transcript_line(r#"{"result":{"adapter":{"version":"1","version":"2"}}}"#),
        Err(WireError::DuplicateKey {
            key: "version".to_owned()
        })
    );
}

/// Every reference record with the record `variants.lines`.
fn records() -> Vec<(&'static str, Vec<&'static str>)> {
    let Some(variants) = TEXT_VARIANTS.strip_prefix("hbs-lines 1 record\n") else {
        panic!("variants.lines: format line");
    };
    [
        ("pass", TEXT_RUN_PASS),
        ("fail_current", TEXT_RUN_FAIL_CURRENT),
        ("fail_teardown", TEXT_RUN_FAIL_TEARDOWN),
        ("limit_static", TEXT_RUN_LIMIT_STATIC),
        ("foreign_setpoint", TEXT_RUN_FOREIGN_SETPOINT),
        ("nothing", TEXT_RUN_NOTHING),
        ("no_verdict", TEXT_RUN_NO_VERDICT),
        ("peer_faults", TEXT_RUN_PEER_FAULTS),
        ("sim_lost", TEXT_RUN_SIM_LOST),
        ("variants", variants),
    ]
    .into_iter()
    .map(|(name, text)| (name, text.lines().collect()))
    .collect()
}

/// A header line as a run writes it: real values at the four masked places, every input path
/// its own.
fn real_header(line: &str) -> String {
    let line = line
        .replacen(r#""version":"*""#, r#""version":"0.1.0 (g1a2b3c4)""#, 1)
        .replacen(r#""run":"*""#, r#""run":"20261120T093000Z-0001""#, 1)
        .replacen(
            r#""started_utc":"*""#,
            r#""started_utc":"2026-11-20T09:30:00Z""#,
            1,
        );
    let mut out = String::new();
    let mut rest = line.as_str();
    let mut input = 0;
    while let Some(at) = rest.find(r#""path":"*""#) {
        input += 1;
        out.push_str(&rest[..at]);
        out.push_str(&format!(r#""path":"project\\inputs\\file {input}.toml""#));
        rest = &rest[at + r#""path":"*""#.len()..];
    }
    out.push_str(rest);
    out
}

#[test]
fn a_header_with_real_values_masks_to_its_reference_line() {
    for (name, all) in records() {
        let header = all[0];
        let real = real_header(header);
        assert!(!real.contains("\"*\""), "{name}: {real}");
        assert_eq!(masked_record(&real), header, "{name}");
        // Every other line comes back unchanged.
        for (index, line) in all.iter().enumerate().skip(1) {
            assert_eq!(masked_record(line), *line, "{name} line {}", index + 1);
        }
    }
}

#[test]
fn the_header_mask_keeps_every_other_byte() {
    assert_eq!(
        masked_record(
            r#"{ "k" : "header", "run" : "r1", "tool" : {"name":"hbs","version":"1"}, "inputs" : [ {"path":"a"}, {"kind":"dut"}, {"path":"b", "in":"x"} ], "started_utc":"t" }"#
        ),
        r#"{ "k" : "header", "run" : "*", "tool" : {"name":"hbs","version":"*"}, "inputs" : [ {"path":"*"}, {"kind":"dut"}, {"path":"*", "in":"x"} ], "started_utc":"*" }"#
    );
    // Only a header line is masked.
    let tail = r#"{"k":"tail","n":1,"run":"r1","source":"simulated"}"#;
    assert_eq!(masked_record(tail), tail);
    let other = r#"{"run":"r1"}"#;
    assert_eq!(masked_record(other), other);
    for line in ["", "[]", "{", "null"] {
        assert_eq!(mask_header(line), Err(WireError::NotObject), "{line:?}");
    }
}
