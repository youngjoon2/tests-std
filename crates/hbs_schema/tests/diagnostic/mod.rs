//! `Severity`, `Layer`, `Diagnostic` and the two carriers.

use hbs_schema::fixtures::{digest, limit_note, name, volts};
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, LimitNote, Severity, Spanned,
};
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
    Diagnostic::paired(
        Severity::Error,
        Layer::Binding,
        DiagnosticKind("limit-exceeded"),
        ByteRange { start: 30, end: 33 },
        hbs_schema::human_text!(
            "20 V is above rail.vbat.max (16 V)",
            "rail.vbat.max(16 V)를 넘는 값 20 V"
        ),
        DiagnosticData::Limit(limit_note(
            "rail.vbat.max",
            "voltage",
            volts(16, 0),
            volts(20, 0),
            "arg:voltage",
        )),
    )
}

/// [`finding`] changed by `change`: the words are private, so a test changes a copy.
fn with(change: impl FnOnce(&mut Diagnostic)) -> Diagnostic {
    let mut found = finding();
    change(&mut found);
    found
}

/// UXR-L3: a finding holds its words in both languages, and `message_in` gives each; `reword` puts both in place of both;
/// a text from outside the product is carried by its words' type, after its sender's raw
/// marker in each language. Catches: a constructor that puts the Korean in `message` (the
/// English screen would show Korean), a `reword` that leaves one language behind, and a raw
/// finding whose marker is in one language for both.
#[test]
fn a_finding_holds_its_words_in_both_languages() {
    use hbs_schema::language::{Language, LocalizedText, RawSource};
    let mut found = finding();
    assert_eq!(
        found.message_in(Language::English),
        "20 V is above rail.vbat.max (16 V)"
    );
    assert_eq!(
        found.message_in(Language::Korean),
        "rail.vbat.max(16 V)를 넘는 값 20 V"
    );
    found.reword(hbs_schema::human_text!("other words", "다른 글"));
    assert_eq!(
        [Language::English, Language::Korean].map(|l| found.message_in(l).to_owned()),
        ["other words", "다른 글"]
    );
    assert_eq!(found, finding());
    let parser = Diagnostic::paired(
        Severity::Error,
        Layer::Syntax,
        DiagnosticKind("toml-syntax"),
        ByteRange { start: 0, end: 1 },
        LocalizedText::raw_marked(RawSource::Parser, "invalid key"),
        DiagnosticData::None,
    );
    assert_eq!(
        [Language::English, Language::Korean].map(|l| parser.message_in(l).to_owned()),
        ["Parser raw text: invalid key", "해석기 원문: invalid key"]
    );
}

#[test]
fn presentation_words_in_either_language_are_outside_diagnostic_identity() {
    let reworded = with(|d| d.reword(hbs_schema::human_text!("another wording", "다른 문구")));
    assert_eq!(finding(), reworded);
    let silent = with(|d| {
        d.reword(hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        })
    });
    assert_eq!(finding(), silent);
}

#[test]
fn every_other_field_is_part_of_the_equality() {
    let warning = with(|d| {
        d.severity = Severity::Warning;
    });
    let syntax = with(|d| {
        d.layer = Layer::Syntax;
    });
    let other_kind = with(|d| {
        d.kind = DiagnosticKind("limit-negative");
    });
    let one_byte_later = with(|d| {
        d.range = ByteRange { start: 31, end: 34 };
    });
    let longer = with(|d| {
        d.range = ByteRange { start: 30, end: 34 };
    });
    let without_data = with(|d| {
        d.data = DiagnosticData::None;
    });
    let other_bound = with(|d| {
        d.data = DiagnosticData::Limit(limit_note(
            "rail.vbat.max",
            "voltage",
            volts(17, 0),
            volts(20, 0),
            "arg:voltage",
        ));
    });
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
    let reworded = with(|d| d.reword(hbs_schema::human_text!("another wording", "다른 문구")));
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

#[test]
fn a_hint_has_its_spelling_and_is_a_severity_of_its_own() {
    assert_eq!(Severity::Hint.as_str(), "hint");
    assert_eq!(Severity::parse("hint"), Some(Severity::Hint));
    for text in ["Hint", "hints", "hint ", "info", "note"] {
        assert_eq!(Severity::parse(text), None, "{text:?}");
    }
    for other in [Severity::Error, Severity::Warning, Severity::Unresolved] {
        assert_ne!(Severity::Hint, other);
        assert_ne!(Severity::Hint.as_str(), other.as_str());
    }
    let hint = with(|d| {
        d.severity = Severity::Hint;
    });
    assert_ne!(finding(), hint);
}

#[test]
fn the_profile_a_finding_was_found_in_is_part_of_the_equality() {
    let note = || {
        limit_note(
            "rail.vbat.max",
            "voltage",
            volts(16, 0),
            volts(20, 0),
            "arg:voltage",
        )
    };
    let in_profile = |profile: &str, limit: Option<LimitNote>| {
        with(|d| {
            d.data = DiagnosticData::Profile {
                profile: name(profile),
                limit,
            };
        })
    };
    let found = in_profile("ecu_a", Some(note()));
    assert_eq!(found, in_profile("ecu_a", Some(note())));
    assert_ne!(found, in_profile("ecu_b", Some(note())));
    assert_ne!(found, in_profile("ecu_a", None));
    // The profile is not the plain limit note, and no profile is not an absent one.
    assert_ne!(found, finding());
    assert_ne!(
        in_profile("ecu_a", None),
        with(|d| {
            d.data = DiagnosticData::None;
        })
    );
}

#[test]
fn the_role_of_a_safe_order_and_an_earlier_file_are_part_of_the_equality() {
    let order = |profile: &str, role: &str| {
        with(|d| {
            d.data = DiagnosticData::SafeOrder {
                profile: name(profile),
                role: name(role),
            };
        })
    };
    let found = order("check_order", "fan");
    assert_eq!(found, order("check_order", "fan"));
    // Two names of one order are two findings, and the profile is part of each.
    assert_ne!(found, order("check_order", "pump"));
    assert_ne!(found, order("ecu_a", "fan"));
    // A role of an order is not a profile alone.
    assert_ne!(
        found,
        with(|d| {
            d.data = DiagnosticData::Profile {
                profile: name("check_order"),
                limit: None,
            };
        })
    );
    let earlier = |fill: char| {
        with(|d| {
            d.data = DiagnosticData::File {
                input: digest(fill),
            };
        })
    };
    assert_eq!(earlier('a'), earlier('a'));
    assert_ne!(earlier('a'), earlier('b'));
    assert_ne!(
        earlier('a'),
        with(|d| {
            d.data = DiagnosticData::None;
        })
    );
}
