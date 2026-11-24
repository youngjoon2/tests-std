use hbs_schema::language::{Language, StatusWord};
use std::collections::BTreeSet;

const UX: &str = include_str!("../../../../docs/spec/ux.md");

#[test]
fn only_the_two_declared_language_codes_select_a_language() {
    assert_eq!(Language::default(), Language::English);
    assert_eq!(Language::ALL.map(Language::code), ["en", "ko"]);
    for language in Language::ALL {
        assert_eq!(Language::parse(language.code()), Some(language));
    }
    for invalid in ["", "KO", "en-US", " ko", "fr"] {
        assert_eq!(Language::parse(invalid), None);
    }
}

#[test]
fn each_word_in_both_ux_tables_has_its_declared_translation() {
    let section = UX
        .split_once("## 3. 상태 낱말")
        .unwrap()
        .1
        .split_once("규칙 [요구]")
        .unwrap()
        .0;
    let (axes, other) = section
        .split_once("그 밖에 고정해 쓰는 문구 [요구]")
        .unwrap();
    let mut specified = Vec::new();
    let mut seen = BTreeSet::new();
    for (table, header, korean) in [(axes, "| 축 |", 2), (other, "| 문구 |", 1)] {
        for line in table
            .lines()
            .filter(|line| line.starts_with("| ") && !line.starts_with(header))
        {
            let cells: Vec<_> = line.split('|').collect();
            let terms = |c: &str| {
                c.trim()
                    .replace("; ", " / ")
                    .split(" / ")
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            };
            let left = terms(cells[korean]);
            let right = terms(cells[korean + 1]);
            assert_eq!(left.len(), right.len(), "{line}");
            for (ko, en) in left.into_iter().zip(right) {
                assert!(!ko.is_empty() && !en.is_empty());
                let ko = ko.trim_end_matches("(검증 수준과 함께)").to_owned();
                if seen.insert((ko.clone(), en.clone())) {
                    specified.push((ko, en));
                }
            }
        }
    }
    let actual: Vec<_> = StatusWord::ALL
        .iter()
        .map(|word| {
            (
                word.text(Language::Korean).to_owned(),
                word.text(Language::English).to_owned(),
            )
        })
        .collect();
    assert_eq!(actual.len(), StatusWord::ALL.len());
    assert_eq!(actual, specified);
}

#[test]
fn translated_arguments_can_change_order_but_not_names_or_counts() {
    use hbs_schema::language::matching_arguments;
    assert!(matching_arguments("{field}: {value}", "{value} ({field})"));
    assert!(!matching_arguments("{field}: {value}", "{field}"));
    assert!(!matching_arguments("{value}", "{value} {value}"));
    assert!(!matching_arguments("{field", "이름"));
}
