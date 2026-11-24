//! The tables of part 2 (contract 28 view share, row c2; S2-CG plan 5.3, OD-4, OD-32, OD-40;
//! `hbs_view_source.md` 9.3): which colour kind a token class of the analysis is drawn in,
//! which mark style and which word a diagnostic severity gets, the title of a quick fix, and
//! the rows the kit's menu shows for a completion item and a fix. Real and pure: no gpui call,
//! callable on the background executor.
//!
//! The widget knows no language and no severity (`hbs_ui.md` 28): these tables are the view's.

use hbs_schema::Severity;
use hbs_ui::editor::{Mark, MarkStyle, MenuItem, TokenKind};
use hbs_workspace::{CompletionItem, Finding, FixState, TokenClass, TomlTokenClass};

/// The words of the four diagnostic severities in counts and on marks (`ux.md` 3, the axis
/// "진단" and the fixed phrase `풀리지 않음`; plan OD-40, ADR 0028). In the order the strip
/// counts them. `오류` is a verdict word and is none of them.
pub const SEVERITY_LABELS: [(Severity, &str); 4] = [
    (Severity::Error, "문제"),
    (Severity::Warning, "경고"),
    (Severity::Unresolved, "풀리지 않음"),
    (Severity::Hint, "힌트"),
];

/// The menu title of the quick fix of each diagnostic kind that has one (`hbs_script.md` 24),
/// keyed by the kind's fixed spelling [출발점] (plan OD-32 (a)). A kind without a row is shown
/// by its own spelling ([`quick_fix_title`]).
pub const QUICK_FIX_TITLES: [(&str, &str); 6] = [
    ("tab-in-indent", "줄 머리의 탭을 모두 공백으로 바꾸기"),
    ("tab-in-line", "줄 안의 탭을 공백으로 바꾸기"),
    ("space-not-ascii", "특수 공백을 ASCII 공백으로 바꾸기"),
    ("quote-not-ascii", "따옴표를 ASCII 따옴표로 바꾸기"),
    ("unit-not-ascii", "단위를 ASCII 글자로 쓰기"),
    ("window-not-attached", "창을 한 단계 들여 쓰기"),
];

/// The help of a completion item whose declaration gives none (`ux.md` 3 and 4.8, CMD-7).
pub const HELP_NOT_GIVEN: &str = "제공 안 됨";

/// The colour kind of a token class (`ux.md` 9, "구문 색"; plan OD-4 (a)); `None`: the token is
/// drawn in `editor.foreground` like the text outside every token.
///
/// A class this version does not know (contract 22's class enumeration may grow) is `None`:
/// colour claims nothing, so an unknown class is drawn as plain text.
pub fn token_kind(class: &TokenClass) -> Option<TokenKind> {
    match class {
        TokenClass::Script(class) => script_kind(*class),
        TokenClass::Toml(class) => Some(toml_kind(*class)),
    }
}

/// The kind of a class of contract 22 (`hbs_script.md` 26.1).
fn script_kind(class: hbs_script::TokenClass) -> Option<TokenKind> {
    use hbs_script::TokenClass as Class;
    match class {
        Class::Keyword => Some(TokenKind::Keyword),
        // A role, an argument name, a handle (`ux.md` 9: 이름).
        Class::Role | Class::Argument | Class::Name => Some(TokenKind::Name),
        // `role.command` and a group name (`ux.md` 9: 명령).
        Class::Member => Some(TokenKind::Command),
        // A number with its unit, an enumeration word, a boolean (`ux.md` 9: 값).
        Class::Number | Class::Unit | Class::Word => Some(TokenKind::Literal),
        // A title, a quoted text, a path (`ux.md` 9: 글).
        Class::Text | Class::Title => Some(TokenKind::Text),
        Class::Comment => Some(TokenKind::Comment),
        // Not one of the six (plan OD-4 (a): everything else in `editor.foreground`); a token of
        // a broken line is never coloured as a guess.
        Class::Type | Class::Reference | Class::Operator | Class::Broken => None,
        _ => None,
    }
}

/// The kind of a TOML class (`ux.md` 9: a table header is 키워드, a key 이름, a value 값 or
/// 글). The tree gives no comment ranges, so no TOML token is a comment.
fn toml_kind(class: TomlTokenClass) -> TokenKind {
    match class {
        TomlTokenClass::TableKey => TokenKind::Keyword,
        TomlTokenClass::Key => TokenKind::Name,
        TomlTokenClass::Text => TokenKind::Text,
        // A number, a boolean, and a scalar of another kind (a float, a date): values.
        TomlTokenClass::Integer | TomlTokenClass::Bool | TomlTokenClass::Other => {
            TokenKind::Literal
        }
    }
}

/// The mark style of a severity: the status token of the same name (`ux.md` 9). An unresolved
/// line is drawn as an error: it refuses the plan that holds it [출발점]; its word
/// (`풀리지 않음`) tells it from a 문제.
pub fn mark_style(severity: Severity) -> MarkStyle {
    match severity {
        Severity::Error | Severity::Unresolved => MarkStyle::Error,
        Severity::Warning => MarkStyle::Warning,
        Severity::Hint => MarkStyle::Hint,
    }
}

/// The word of `severity` in [`SEVERITY_LABELS`].
pub fn severity_label(severity: Severity) -> &'static str {
    severity_label_in(hbs_ui::UiLanguage::Korean, severity)
}
pub fn severity_label_in(lang: hbs_ui::UiLanguage, severity: Severity) -> &'static str {
    match severity {
        Severity::Error => lang.label("Problem", SEVERITY_LABELS[0].1),
        Severity::Warning => lang.label("Warning", SEVERITY_LABELS[1].1),
        Severity::Unresolved => lang.label("Unresolved", SEVERITY_LABELS[2].1),
        Severity::Hint => lang.label("Hint", SEVERITY_LABELS[3].1),
    }
}

/// The menu title of the quick fix of the diagnostic kind `kind`: its row of
/// [`QUICK_FIX_TITLES`], or the kind's own spelling when it has no row (an unknown kind stays
/// visible as its value, FB-2).
pub fn quick_fix_title(kind: &str) -> &str {
    QUICK_FIX_TITLES
        .iter()
        .find(|(spelling, _)| *spelling == kind)
        .map_or(kind, |(_, title)| title)
}

/// Whether the mark of `finding` offers a quick fix to the widget (`Mark::has_fix`): it has
/// one (`FixState::Fix`), or its fix was refused for a reason other than "no fix"
/// (`FixState::Refused`), so that asking for it reaches the view, which reports the refusal
/// (`SourceNotice::FixRefused`, ER-4).
pub fn offers_fix(finding: &Finding) -> bool {
    matches!(finding.fix, FixState::Fix(_) | FixState::Refused(_))
}

/// The mark of `finding` (`hbs_view_source.md` 9.3): over the diagnostic's range, in the style
/// and with the word of its severity ([`mark_style`], [`severity_label`]), with the
/// diagnostic's message as written (it may hold line breaks), and [`offers_fix`].
pub fn finding_mark(finding: &Finding) -> Mark {
    finding_mark_in(hbs_ui::UiLanguage::Korean, finding)
}
pub fn finding_mark_in(lang: hbs_ui::UiLanguage, finding: &Finding) -> Mark {
    let diagnostic = &finding.diagnostic;
    Mark {
        range: diagnostic.range.start..diagnostic.range.end,
        style: mark_style(diagnostic.severity),
        label: severity_label_in(lang, diagnostic.severity).into(),
        message: diagnostic
            .message_in(super::model_language(lang))
            .to_owned()
            .into(),
        has_fix: offers_fix(finding),
    }
}

/// The menu row of a completion item (`hbs_view_source.md` 9.5): its label, its help or
/// [`HELP_NOT_GIVEN`], and the note of its pack ([`crate::item_note`]). No detail: contract 25's
/// candidate carries no second text.
pub fn completion_menu_item(item: &CompletionItem) -> MenuItem {
    completion_menu_item_in(hbs_ui::UiLanguage::Korean, item)
}
pub fn completion_menu_item_in(lang: hbs_ui::UiLanguage, item: &CompletionItem) -> MenuItem {
    let keyword_help = (item.kind == hbs_workspace::CandidateKind::Keyword)
        .then(|| {
            hbs_catalog::KEYWORD_ENTRIES
                .iter()
                .find(|entry| entry.keyword.as_str() == item.label.as_ref())
        })
        .flatten()
        .map(|entry| entry.words_in(super::model_language(lang)).1);
    MenuItem {
        label: item.label.to_string().into(),
        detail: None,
        help: Some(match keyword_help.or(item.help.as_deref()) {
            Some(help) => help.to_owned().into(),
            None => lang.label("Not provided", HELP_NOT_GIVEN).into(),
        }),
        note: crate::strip::item_note_in(lang, &item.pack).map(Into::into),
    }
}

/// The menu row of the quick fix of a diagnostic of kind `kind`: its title
/// ([`quick_fix_title`]) and nothing else.
pub fn quick_fix_menu_item(kind: &str) -> MenuItem {
    quick_fix_menu_item_in(hbs_ui::UiLanguage::Korean, kind)
}
pub fn quick_fix_menu_item_in(lang: hbs_ui::UiLanguage, kind: &str) -> MenuItem {
    MenuItem {
        label: match lang {
            hbs_ui::UiLanguage::Korean => quick_fix_title(kind),
            hbs_ui::UiLanguage::English => match kind {
                "tab-in-indent" => "Replace leading tabs with spaces",
                "tab-in-line" => "Replace the tab with spaces",
                "space-not-ascii" => "Replace with an ASCII space",
                "quote-not-ascii" => "Replace with ASCII quotes",
                "unit-not-ascii" => "Use ASCII characters for the unit",
                "window-not-attached" => "Indent the window one level",
                other => other,
            },
        }
        .to_owned()
        .into(),
        detail: None,
        help: None,
        note: None,
    }
}

#[cfg(test)]
mod translated_mark {
    #[test]
    fn a_parsed_finding_keeps_its_range_and_changes_its_explanation() {
        let doc = hbs_text::TextDocument::parse(b"test Example\n  strange.command\t1\n").unwrap();
        let diagnostic = hbs_script::parse(&doc)
            .diagnostics
            .into_iter()
            .find(|d| d.kind.0 == "tab-in-line")
            .unwrap();
        let finding = hbs_workspace::Finding {
            diagnostic,
            layer: hbs_workspace::CheckLayer::Text,
            fix: hbs_workspace::FixState::NoFix,
        };
        let en = super::finding_mark_in(hbs_ui::UiLanguage::English, &finding);
        let ko = super::finding_mark_in(hbs_ui::UiLanguage::Korean, &finding);
        assert_eq!(en.range, ko.range);
        assert_eq!(
            en.message.as_ref(),
            "Replace the tab between tokens with a space. (Quick fix)"
        );
        assert_eq!(
            ko.message.as_ref(),
            "토큰 사이에 탭이 있다. 공백으로 바꿔라. (빠른 수정)"
        );
    }
}
