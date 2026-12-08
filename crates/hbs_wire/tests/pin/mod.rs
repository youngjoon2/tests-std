//! The frozen surface held against hand-written literals (ACC-1.8): the protocol and record
//! versions, the version lines of the reference files, the method names and their lanes, the
//! closed spelling tables, the error codes and the mask lists. A drift of any of them fails
//! here.

use crate::support::{HEADER_TRANSCRIPT, HEADER_VARIANTS, lines, transcripts, variants};
use hbs_record::RECORD_VERSION;
use hbs_wire::PROTOCOL;
use hbs_wire::device::{
    ErrorKind, MASKED_TRANSCRIPT_FIELDS, MessageClass, Method, OpenMode, Outcome,
};
use hbs_wire::record::{MASK, MASKED_HEADER_FIELDS};

/// FX-STOP raised the record version to 2 (the lines of a person's stop) and FX-GEN2 to 3 (the
/// header's `procedure` inputs name every procedure file the run used, `hbs_record.md` "기록 판
/// 3"); the protocol stays.
/// FX-ASK1 raised it to 4 (the person lines `ask` and `operator`), and contract change P2-C to 5
/// once (CALC-N1: the origin `computed` and the inputs of a computed value; LB-N: the bench layers
/// in a bench run's header, `hbs_record.md` "기록 판 5"); the protocol stays 1.
/// Contract change SLOT-C raised it to 6 (package SLOT-N2: a step's slot, ADR 0067), contract
/// change P3-C2 to 7 (package P3-N3R: sessions, artifacts, secrets, ADR 0061 and 0062).
/// Catches: a drift of the protocol or of the record version from its hand-written value.
#[test]
fn the_protocol_is_version_1_and_the_record_version_7() {
    assert_eq!(PROTOCOL, 1);
    assert_eq!(RECORD_VERSION, 7);
}

#[test]
fn every_reference_file_starts_with_its_version_line() {
    assert_eq!(HEADER_TRANSCRIPT, "hbs-transcript 1 bundle A");
    assert_eq!(HEADER_VARIANTS, "hbs-lines 1 bundle A");
    for file in transcripts() {
        assert_eq!(
            lines(&file)[0],
            "hbs-transcript 1 bundle A",
            "{}",
            file.name
        );
    }
    assert_eq!(lines(&variants())[0], "hbs-lines 1 bundle A");
}

/// The methods of bundle A: the first eight of [`Method::ALL`] (contract 29b appended the
/// methods of bundle B after them, `hbs_wire.md` 17.1).
fn bundle_a() -> &'static [Method] {
    &Method::ALL[..8]
}

#[test]
fn the_methods_of_bundle_a_are_spelled_as_frozen() {
    let spelled: Vec<&str> = bundle_a().iter().map(Method::as_str).collect();
    assert_eq!(
        spelled,
        [
            "initialize",
            "device.open",
            "device.safe_plan",
            "device.invoke",
            "device.safe",
            "device.close",
            "shutdown",
            "sim.advance",
        ]
    );
    for method in Method::ALL {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
}

#[test]
fn a_name_outside_bundles_a_b_and_c_is_no_method() {
    // The names of bundle B left this list with contract 29b; `tests/bundle_b/` holds them.
    for text in [
        "",
        "Initialize",
        "device.Open",
        "driver.Discover",
        "command.run",
        " initialize",
        "initialize ",
        "device_open",
    ] {
        assert_eq!(Method::parse(text), None, "{text:?}");
    }
}

#[test]
fn only_device_safe_is_urgent() {
    // Bundle A; the classes of bundle B are in `tests/bundle_b/`.
    for method in bundle_a().iter().copied() {
        let expected = if method == Method::DeviceSafe {
            MessageClass::Urgent
        } else {
            MessageClass::Normal
        };
        assert_eq!(method.class(), expected, "{}", method.as_str());
    }
}

#[test]
fn error_kinds_have_fixed_codes_and_spellings() {
    let table: Vec<(i64, &str)> = ErrorKind::ALL
        .iter()
        .map(|kind| (kind.code(), kind.as_str()))
        .collect();
    assert_eq!(
        table,
        [
            (1, "not_sent"),
            (2, "rejected"),
            (3, "outcome_unknown"),
            (4, "io"),
            (5, "unsupported"),
            (6, "out_of_range"),
        ]
    );
    for kind in ErrorKind::ALL {
        assert_eq!(ErrorKind::parse(kind.as_str()), Some(kind));
    }
    for text in ["", "NotSent", "not-sent", "Rejected", "busy", "unknown"] {
        assert_eq!(ErrorKind::parse(text), None, "{text:?}");
    }
}

#[test]
fn open_modes_and_outcomes_are_closed_tables() {
    for (mode, text) in [
        (OpenMode::Normal, "normal"),
        (OpenMode::SafeOnly, "safe_only"),
    ] {
        assert_eq!(mode.as_str(), text);
        assert_eq!(OpenMode::parse(text), Some(mode));
    }
    for text in ["", "Normal", "safe-only", "standby"] {
        assert_eq!(OpenMode::parse(text), None, "{text:?}");
    }
    for (outcome, text) in [
        (Outcome::Done, "done"),
        (Outcome::Rejected, "rejected"),
        (Outcome::Failed, "failed"),
    ] {
        assert_eq!(outcome.as_str(), text);
        assert_eq!(Outcome::parse(text), Some(outcome));
    }
    for text in ["", "Done", "partial", "unknown", "device_rejected"] {
        assert_eq!(Outcome::parse(text), None, "{text:?}");
    }
}

#[test]
fn the_mask_lists_are_the_contracted_members() {
    assert_eq!(
        MASKED_TRANSCRIPT_FIELDS,
        ["host.version", "adapter.version", "artifact_dir"]
    );
    assert_eq!(
        MASKED_HEADER_FIELDS,
        [
            "tool.version",
            "run",
            "started_utc",
            "inputs[].path",
            "inputs[].path_kind"
        ]
    );
    assert_eq!(MASK, "*");
}

/// The version lines of the stage-2 reference files (annex C 3.2.4, `hbs_wire.md` 17.8, 20.1):
/// bundle B's sessions and variants, and record part B's variants; and the five methods bundle
/// B adds after the eight of bundle A.
/// Catches: a drift of a version line or of a method spelling of bundle B.
#[test]
fn the_stage_two_reference_files_start_with_their_version_lines() {
    let first = |text: &str| text.lines().next().map(str::to_owned);
    for session in crate::stage_two_transcripts::session_texts() {
        assert_eq!(first(session).as_deref(), Some("hbs-transcript 1 bundle B"));
    }
    assert_eq!(
        first(crate::stage_two_transcripts::variants_text()).as_deref(),
        Some("hbs-lines 1 bundle B")
    );
    assert_eq!(
        first(hbs_record::fixtures::TEXT_VARIANTS_B).as_deref(),
        Some("hbs-lines 1 record")
    );
    let bundle_b: Vec<&str> = Method::ALL[8..13].iter().map(Method::as_str).collect();
    assert_eq!(
        bundle_b,
        [
            "device.subscribe",
            "device.mark",
            "device.credit",
            "device.event",
            "log"
        ]
    );
}
