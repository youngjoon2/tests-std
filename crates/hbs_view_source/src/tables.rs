//! The tables of part 2 (contract 28 view share, row c2; S2-CG plan 5.3, OD-4, OD-32, OD-40;
//! `hbs_view_source.md` 9.3): which colour kind a token class of the analysis is drawn in,
//! which mark style and which word a diagnostic severity gets, the title of a quick fix, and
//! the rows the kit's menu shows for a completion item and a fix. Real and pure: no gpui call,
//! callable on the background executor.
//!
//! The widget knows no language and no severity (`hbs_ui.md` 28): these tables are the view's.

use hbs_schema::{Severity, language::StatusWord};
use hbs_ui::UiPhrase;
use hbs_ui::editor::{Mark, MarkStyle, MenuItem, TokenKind};
use hbs_workspace::{CompletionItem, Finding, FixState, TokenClass, TomlTokenClass};

/// The structure item of the source's context menu (package FX-AUTH, FR-UXA-53;
/// `hbs_view_source.md`, "원문의 문맥 메뉴"): it opens the scenario structure editor at the
/// menu's line, as a press of the right button did before the menu.
pub const CONTEXT_EDIT_STRUCTURE: UiPhrase = UiPhrase::new("Edit structure", "구조 편집");
/// The context menu's item that turns the breakpoint of its line off, and the one that turns
/// it on (package UXR-W3M, `ux.md` 7.2).
pub const CONTEXT_BREAKPOINT_OFF: UiPhrase = UiPhrase::new("Disable breakpoint", "중단점 끄기");
pub const CONTEXT_BREAKPOINT_ON: UiPhrase = UiPhrase::new("Enable breakpoint", "중단점 켜기");
/// Why the structure item cannot be chosen: the document is no test file.
pub const CONTEXT_NOT_A_TEST_FILE: UiPhrase =
    UiPhrase::new("not a test file", "테스트 파일이 아님");

/// The words of the four diagnostic severities in counts and on marks (`ux.md` 3, the axis
/// "진단" and the fixed phrase `풀리지 않음`; plan OD-40, ADR 0028). In the order the strip
/// counts them. `오류` is a verdict word and is none of them.
pub const SEVERITY_LABELS: [(Severity, StatusWord); 4] = [
    (Severity::Error, StatusWord::Problem),
    (Severity::Warning, StatusWord::Warning),
    (Severity::Unresolved, StatusWord::Unresolved),
    (Severity::Hint, StatusWord::Hint),
];

/// The menu title of the quick fix of each diagnostic kind that has one (`hbs_script.md` 24),
/// keyed by the kind's fixed spelling [출발점] (plan OD-32 (a)), in both languages. A kind
/// without a row is shown by its own spelling ([`quick_fix_title_in`]).
pub const QUICK_FIX_TITLES: [(&str, UiPhrase); 7] = [
    (
        "tab-in-indent",
        UiPhrase::new(
            "Replace leading tabs with spaces",
            "줄 머리의 탭을 모두 공백으로 바꾸기",
        ),
    ),
    (
        "tab-in-line",
        UiPhrase::new(
            "Replace the tab with spaces",
            "줄 안의 탭을 공백으로 바꾸기",
        ),
    ),
    (
        "space-not-ascii",
        UiPhrase::new(
            "Replace with an ASCII space",
            "특수 공백을 ASCII 공백으로 바꾸기",
        ),
    ),
    (
        "quote-not-ascii",
        UiPhrase::new(
            "Replace with ASCII quotes",
            "따옴표를 ASCII 따옴표로 바꾸기",
        ),
    ),
    (
        "unit-not-ascii",
        UiPhrase::new(
            "Use ASCII characters for the unit",
            "단위를 ASCII 글자로 쓰기",
        ),
    ),
    (
        "window-not-attached",
        UiPhrase::new("Indent the window one level", "창을 한 단계 들여 쓰기"),
    ),
    // The `unconverted-line` of a CSV draft's row line (ADR 0056 decision 9, package CSVD-G):
    // `hbs_plan`'s finding, whose fix converts the line again with the packs' maps of the moment.
    (
        "unconverted-line",
        UiPhrase::new("Convert this line again", "이 줄 다시 변환"),
    ),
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

/// The editor severity matches the Problems and Command markers (ux §3, J45).
pub fn mark_style(severity: Severity) -> MarkStyle {
    match severity {
        Severity::Error => MarkStyle::Error,
        Severity::Unresolved => MarkStyle::Unresolved,
        Severity::Warning => MarkStyle::Warning,
        Severity::Hint => MarkStyle::Hint,
    }
}

/// The word of `severity` in [`SEVERITY_LABELS`].
pub fn severity_label_in(lang: hbs_ui::UiLanguage, severity: Severity) -> &'static str {
    let place = match severity {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Unresolved => 2,
        Severity::Hint => 3,
    };
    SEVERITY_LABELS[place].1.text(crate::model_language(lang))
}

/// The menu title of the quick fix of the diagnostic kind `kind`: its row of
/// [`QUICK_FIX_TITLES`], or the kind's own spelling when it has no row (an unknown kind stays
/// visible as its value, FB-2), in `lang`.
pub fn quick_fix_title_in(lang: hbs_ui::UiLanguage, kind: &str) -> &str {
    QUICK_FIX_TITLES
        .iter()
        .find(|(spelling, _)| *spelling == kind)
        .map_or(kind, |(_, title)| title.text(lang))
}

/// Whether the mark of `finding` offers a quick fix to the widget (`Mark::has_fix`): it has
/// one (`FixState::Fix`, or `FixState::ConvertAgain`, the fix of a CSV draft's row line, worked
/// out when it is chosen), or its fix was refused for a reason other than "no fix"
/// (`FixState::Refused`), so that asking for it reaches the view, which reports the refusal
/// (`SourceNotice::FixRefused`, ER-4).
pub fn offers_fix(finding: &Finding) -> bool {
    matches!(
        finding.fix,
        FixState::Fix(_)
            | FixState::ConvertAgain(_)
            | FixState::Refused(_)
            | FixState::ChooseDeclared(_)
    )
}

/// The title of the quick fix of an unresolved name whose kind has declared names (`ux.md` 4.9
/// 「빠른 수정」, package UXR-FIN).
pub const CHOOSE_DECLARED: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Choose from declared names…", "선언된 이름에서 고르기…");

/// The mark of `finding` (`hbs_view_source.md` 9.3): over the diagnostic's range, in the style
/// and with the word of its severity ([`mark_style`], [`severity_label_in`]), with the
/// diagnostic's message as written (it may hold line breaks), and [`offers_fix`]. A finding
/// whose data names the DUT profile it was found against (`DiagnosticData::Profile`) has one
/// more line after its message that names it (FX-DOC1 request 6b, package FX-GEN-W2).
pub fn finding_mark_in(lang: hbs_ui::UiLanguage, finding: &Finding) -> Mark {
    let diagnostic = &finding.diagnostic;
    let mut message = diagnostic
        .message_in(super::model_language(lang))
        .to_owned();
    if let hbs_schema::DiagnosticData::Profile { profile, .. } = &diagnostic.data {
        let profile = profile.as_str();
        message.push('\n');
        message.push_str(&hbs_ui::ui_format!(
            lang,
            "DUT profile {profile}",
            "DUT 프로필 {profile}"
        ));
    }
    Mark {
        range: diagnostic.range.start..diagnostic.range.end,
        style: mark_style(diagnostic.severity),
        label: severity_label_in(lang, diagnostic.severity).into(),
        message: message.into(),
        has_fix: offers_fix(finding),
    }
}

/// The menu row of a completion item (`hbs_view_source.md` 9.5): its label, its help or
/// [`HELP_NOT_GIVEN`], and the note of its pack ([`crate::item_note`]). No detail: contract 25's
/// candidate carries no second text.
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
/// ([`quick_fix_title_in`]) and nothing else.
pub fn quick_fix_menu_item_in(lang: hbs_ui::UiLanguage, kind: &str) -> MenuItem {
    MenuItem {
        label: quick_fix_title_in(lang, kind).to_owned().into(),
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
