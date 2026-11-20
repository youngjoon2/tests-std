//! `ScriptKind::as_str`: the fixed names of the findings, against a list written by hand
//! from the description document (`docs/interfaces/hbs_script.md`, sections 7 and 20).

use hbs_script::ScriptKind;

/// Every kind with its fixed name. The names of design 6.9 (`orphan-indent`, `tab-in-line`,
/// `window-not-attached`) keep their spelling; `not-supported-yet` is the one name of the
/// subset boundary. The fourteen kinds after it are those contract 22 adds.
pub const NAMES: [(ScriptKind, &str); 30] = [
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
    (ScriptKind::AlwaysNeedsWindow, "always-needs-window"),
    (ScriptKind::EmptyWindow, "empty-window"),
    (ScriptKind::UnitNotAscii, "unit-not-ascii"),
    (ScriptKind::UnitOnRadix, "unit-on-radix"),
    (ScriptKind::EscapeInvalid, "escape-invalid"),
    (ScriptKind::ThenReserved, "then-reserved"),
    (ScriptKind::WindowNotAttached, "window-not-attached"),
    (ScriptKind::NeverNeedsWindow, "never-needs-window"),
    (ScriptKind::HoldNeedsWindow, "hold-needs-window"),
    (ScriptKind::HoldNotAllowed, "hold-not-allowed"),
    (ScriptKind::EmptyBlock, "empty-block"),
    (ScriptKind::StepInStep, "step-in-step"),
    (ScriptKind::IdDuplicate, "id-duplicate"),
    (ScriptKind::DepthLimit, "depth-limit"),
];

/// The kinds of contract 15: the first entries of [`NAMES`]. The stage-1 corpus has one case
/// for each of them.
pub const STAGE_ONE_KINDS: usize = 16;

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
        | ScriptKind::AlwaysNeedsWindow
        | ScriptKind::EmptyWindow
        | ScriptKind::UnitNotAscii
        | ScriptKind::UnitOnRadix
        | ScriptKind::EscapeInvalid
        | ScriptKind::ThenReserved
        | ScriptKind::WindowNotAttached
        | ScriptKind::NeverNeedsWindow
        | ScriptKind::HoldNeedsWindow
        | ScriptKind::HoldNotAllowed
        | ScriptKind::EmptyBlock
        | ScriptKind::StepInStep
        | ScriptKind::IdDuplicate
        | ScriptKind::DepthLimit => NAMES.iter().any(|(named, _)| *named == kind),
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
