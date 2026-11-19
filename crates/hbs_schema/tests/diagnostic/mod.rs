//! `Severity`, `Layer`, `Diagnostic` and the two carriers.

use hbs_schema::fixtures::{limit_note, volts};
use hbs_schema::{Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Spanned};
use hbs_text::ByteRange;

#[test]
fn severities_have_their_spellings() {
    let table = [
        (Severity::Error, "error"),
        (Severity::Warning, "warning"),
        (Severity::Unresolved, "unresolved"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(Severity::parse(spelling), Some(label));
    }
    for text in ["", "Error", "warn", "info", "error ", "unresolved-command"] {
        assert_eq!(Severity::parse(text), None, "{text:?}");
    }
}

#[test]
fn layers_have_their_spellings() {
    let table = [
        (Layer::Syntax, "syntax"),
        (Layer::Structure, "structure"),
        (Layer::Binding, "binding"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(Layer::parse(spelling), Some(label));
    }
    for text in ["", "Syntax", "structural", "bind", "syntax "] {
        assert_eq!(Layer::parse(text), None, "{text:?}");
    }
}

/// `limit-exceeded` on bytes 30..33, with the limit it names.
fn finding() -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind("limit-exceeded"),
        range: ByteRange { start: 30, end: 33 },
        message: "20 V is above rail.vbat.max (16 V)".to_owned(),
        data: DiagnosticData::Limit(limit_note(
            "rail.vbat.max",
            "voltage",
            volts(16, 0),
            volts(20, 0),
            "arg:voltage",
        )),
    }
}

#[test]
fn the_message_is_not_part_of_the_equality() {
    let reworded = Diagnostic {
        message: "another wording".to_owned(),
        ..finding()
    };
    assert_eq!(finding(), reworded);
    let silent = Diagnostic {
        message: String::new(),
        ..finding()
    };
    assert_eq!(finding(), silent);
}

#[test]
fn every_other_field_is_part_of_the_equality() {
    let warning = Diagnostic {
        severity: Severity::Warning,
        ..finding()
    };
    let syntax = Diagnostic {
        layer: Layer::Syntax,
        ..finding()
    };
    let other_kind = Diagnostic {
        kind: DiagnosticKind("limit-negative"),
        ..finding()
    };
    let one_byte_later = Diagnostic {
        range: ByteRange { start: 31, end: 34 },
        ..finding()
    };
    let longer = Diagnostic {
        range: ByteRange { start: 30, end: 34 },
        ..finding()
    };
    let without_data = Diagnostic {
        data: DiagnosticData::None,
        ..finding()
    };
    let other_bound = Diagnostic {
        data: DiagnosticData::Limit(limit_note(
            "rail.vbat.max",
            "voltage",
            volts(17, 0),
            volts(20, 0),
            "arg:voltage",
        )),
        ..finding()
    };
    for (name, different) in [
        ("severity", warning),
        ("layer", syntax),
        ("kind", other_kind),
        ("range start", one_byte_later),
        ("range end", longer),
        ("data absent", without_data),
        ("data differs", other_bound),
    ] {
        assert_ne!(finding(), different, "{name}");
    }
}

#[test]
fn a_kind_is_its_fixed_name() {
    let name = String::from("unit-missing");
    // Equal by text, not by where the text is stored.
    assert_eq!(DiagnosticKind("unit-missing").0, name);
    assert_eq!(
        DiagnosticKind("unit-missing"),
        DiagnosticKind("unit-missing")
    );
    assert_ne!(
        DiagnosticKind("unit-missing"),
        DiagnosticKind("unit-unknown")
    );
}

#[test]
fn a_decoded_result_compares_its_value_and_its_findings() {
    let decoded = Decoded {
        value: Some(7_u32),
        diagnostics: vec![finding()],
    };
    assert_eq!(decoded, decoded.clone());
    assert_ne!(
        decoded,
        Decoded {
            value: None,
            diagnostics: vec![finding()],
        }
    );
    assert_ne!(
        decoded,
        Decoded {
            value: Some(7_u32),
            diagnostics: Vec::new(),
        }
    );
    // The findings compare as findings do: without their wording.
    let reworded = Diagnostic {
        message: "another wording".to_owned(),
        ..finding()
    };
    assert_eq!(
        decoded,
        Decoded {
            value: Some(7_u32),
            diagnostics: vec![reworded],
        }
    );
}

#[test]
fn a_spanned_value_compares_its_value_and_its_range() {
    let spanned = Spanned {
        value: "12V",
        range: ByteRange { start: 4, end: 7 },
    };
    assert_eq!(spanned, spanned.clone());
    assert_ne!(
        spanned,
        Spanned {
            value: "12V",
            range: ByteRange { start: 5, end: 8 },
        }
    );
    assert_ne!(
        spanned,
        Spanned {
            value: "13V",
            range: ByteRange { start: 4, end: 7 },
        }
    );
}
