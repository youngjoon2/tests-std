//! The engine keywords as catalogue entries (contract 27 row b, `hbs_catalog.md` 25): the
//! constant table against its rows in the description document (evidence), the spelling and
//! order of the keywords against the line of design 6.2 (evidence) and against a copy written
//! here (copy), the form of the words, and the command kind of a keyword.

use hbs_catalog::{CommandKind, KEYWORD_ENTRIES, keyword_entry};
use hbs_script::Keyword;

const DOCUMENT: &str = include_str!("../../../../docs/interfaces/hbs_catalog.md");
const DESIGN: &str = include_str!("../../../../docs/design/06-script-format.md");

/// The 33 keywords in the order of design 6.2, written here by hand: the 29, the two of the
/// person lines (FX-ASK2) and the two of the slot forms (ADR 0067).
const ORDER: [Keyword; 33] = [
    Keyword::Hbt,
    Keyword::Uses,
    Keyword::Import,
    Keyword::Group,
    Keyword::Param,
    Keyword::Test,
    Keyword::About,
    Keyword::Id,
    Keyword::Tags,
    Keyword::Duts,
    Keyword::Needs,
    Keyword::On,
    Keyword::Watch,
    Keyword::Setup,
    Keyword::Teardown,
    Keyword::Step,
    Keyword::Slot,
    Keyword::Within,
    Keyword::Expect,
    Keyword::Then,
    Keyword::Always,
    Keyword::Never,
    Keyword::Wait,
    Keyword::Let,
    Keyword::Call,
    Keyword::Start,
    Keyword::Stop,
    Keyword::Attach,
    Keyword::Repeat,
    Keyword::For,
    Keyword::In,
    Keyword::Ask,
    Keyword::Operator,
];

/// The rows of the keyword table of section 25: (spelling, title, help), in document order.
fn document_rows() -> Vec<(String, String, String)> {
    let Some((_, section)) = DOCUMENT.split_once("## 25. ") else {
        panic!("hbs_catalog.md has no section 25");
    };
    let Some((_, table)) = section.split_once("| 키워드 | 제목 | 도움말 | 설계 |") else {
        panic!("section 25 has no keyword table");
    };
    table
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with("| `"))
        .map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            let [spelling, title, help, _design] = cells.as_slice() else {
                panic!("a row of four cells: {line}");
            };
            (
                spelling.trim_matches('`').to_owned(),
                (*title).to_owned(),
                (*help).to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_table_is_the_one_of_the_description_document() {
    let rows = document_rows();
    let constant: Vec<(String, String, String)> = KEYWORD_ENTRIES
        .iter()
        .map(|entry| {
            (
                entry.keyword.as_str().to_owned(),
                entry.title.to_owned(),
                entry.help.to_owned(),
            )
        })
        .collect();
    assert_eq!(rows, constant);
}

#[test]
fn the_keywords_are_those_of_design_6_2_in_its_order() {
    let Some((_, after)) = DESIGN.split_once("줄 머리 키워드: `") else {
        panic!("design 6.2 lists the line-head keywords");
    };
    let Some((list, _)) = after.split_once('`') else {
        panic!("the list of design 6.2 ends with a back quote");
    };
    // Contract change P3-C1 (ADR 0061) wrote `update` into the list of design 6.2: package P3-N1
    // adds its `Keyword` with the authoring list of `hbs_workspace` and removes this filter.
    let designed: Vec<&str> = list.split(' ').filter(|word| *word != "update").collect();
    assert_eq!(designed.len(), 33);
    assert!(list.split(' ').any(|word| word == "update"));
    let constant: Vec<&str> = KEYWORD_ENTRIES
        .iter()
        .map(|entry| entry.keyword.as_str())
        .collect();
    assert_eq!(constant, designed);
    let copied: Vec<&str> = ORDER.iter().map(Keyword::as_str).collect();
    assert_eq!(copied, designed);
}

#[test]
fn every_keyword_has_its_own_row() {
    for (at, keyword) in ORDER.into_iter().enumerate() {
        let entry = keyword_entry(keyword);
        assert_eq!(entry.keyword, keyword);
        assert_eq!(entry, &KEYWORD_ENTRIES[at]);
    }
}

#[test]
fn every_title_and_help_is_one_short_line() {
    let mut titles: Vec<&str> = Vec::new();
    for entry in KEYWORD_ENTRIES {
        for text in [entry.title, entry.help] {
            assert!(!text.trim().is_empty(), "{}", entry.keyword.as_str());
            assert_eq!(text.trim(), text, "{}", entry.keyword.as_str());
            assert!(!text.contains(['\n', '\r', '|']), "{text}");
        }
        assert!(!titles.contains(&entry.title), "{}", entry.title);
        titles.push(entry.title);
    }
}

#[test]
fn a_keyword_is_a_command_kind_of_its_own() {
    assert_eq!(
        CommandKind::Keyword(Keyword::Wait),
        CommandKind::Keyword(Keyword::Wait)
    );
    assert_ne!(
        CommandKind::Keyword(Keyword::Wait),
        CommandKind::Keyword(Keyword::Within)
    );
    assert_ne!(CommandKind::Keyword(Keyword::Call), CommandKind::Group);
}
