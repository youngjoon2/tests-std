//! `ScriptKind::as_str`: the fixed names of the findings, against a list written by hand
//! from the description document (`docs/interfaces/hbs_script.md`, section 7).

use hbs_script::ScriptKind;

/// Every kind with its fixed name. The names of design 6.9 (`orphan-indent`, `tab-in-line`)
/// keep their spelling; `not-supported-yet` is the one name of the subset boundary.
pub const NAMES: [(ScriptKind, &str); 17] = [
    (ScriptKind::VersionUnknown, "version-unknown"),
    (ScriptKind::TitleDuplicate, "title-duplicate"),
    (ScriptKind::SectionOrder, "section-order"),
    (ScriptKind::UnknownKeyword, "unknown-keyword"),
    (ScriptKind::NumberInvalid, "number-invalid"),
    (ScriptKind::LineInvalid, "line-invalid"),
    (ScriptKind::TabInIndent, "tab-in-indent"),
    (ScriptKind::TabInLine, "tab-in-line"),
    (ScriptKind::SpaceNotAscii, "space-not-ascii"),
    (ScriptKind::QuoteNotAscii, "quote-not-ascii"),
    (ScriptKind::ConflictMarker, "conflict-marker"),
    (ScriptKind::IndentNotMultiple, "indent-not-multiple"),
    (ScriptKind::IndentJump, "indent-jump"),
    (ScriptKind::OrphanIndent, "orphan-indent"),
    (ScriptKind::ChildNotAllowed, "child-not-allowed"),
    (ScriptKind::NotSupportedYet, "not-supported-yet"),
    (ScriptKind::NotInThisStage, "not-in-this-stage"),
];

/// The match has no wildcard arm: a kind added to the enumeration stops the compilation
/// here, so the table above cannot fall behind unnoticed.
fn listed(kind: ScriptKind) -> bool {
    match kind {
        ScriptKind::VersionUnknown
        | ScriptKind::TitleDuplicate
        | ScriptKind::SectionOrder
        | ScriptKind::UnknownKeyword
        | ScriptKind::NumberInvalid
        | ScriptKind::LineInvalid
        | ScriptKind::TabInIndent
        | ScriptKind::TabInLine
        | ScriptKind::SpaceNotAscii
        | ScriptKind::QuoteNotAscii
        | ScriptKind::ConflictMarker
        | ScriptKind::IndentNotMultiple
        | ScriptKind::IndentJump
        | ScriptKind::OrphanIndent
        | ScriptKind::ChildNotAllowed
        | ScriptKind::NotSupportedYet
        | ScriptKind::NotInThisStage => NAMES.iter().any(|(named, _)| *named == kind),
    }
}

#[test]
fn every_kind_has_its_fixed_name() {
    for (kind, name) in NAMES {
        assert_eq!(kind.as_str(), name, "{kind:?}");
        assert!(listed(kind), "{kind:?}");
    }
}

#[test]
fn no_two_kinds_share_a_name() {
    for (index, (kind, name)) in NAMES.iter().enumerate() {
        for (other, other_name) in &NAMES[index + 1..] {
            assert_ne!(kind, other);
            assert_ne!(name, other_name, "{kind:?} and {other:?}");
        }
    }
}

#[test]
fn a_name_is_lowercase_words_joined_by_hyphens() {
    for (kind, _) in NAMES {
        let name = kind.as_str();
        let words_only = name
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
        assert!(words_only, "{name}");
    }
}
