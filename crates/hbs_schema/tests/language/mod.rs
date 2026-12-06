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

/// Package AIC-V: the words of `ux.md` 3 are in the two tables this file compares with
/// `StatusWord`, and no other table of status words stands in the section before its icons (the
/// AI operation words stood in a table of their own after the rules until they were moved).
/// Catches a word table put back after the rules, where the comparison above does not read it.
#[test]
fn no_table_of_words_stands_outside_the_two_compared_tables() {
    let section = UX.split_once("## 3. 상태 낱말").unwrap().1;
    let (_, after_rules) = section.split_once("규칙 [요구]").unwrap();
    let (before_icons, _) = after_rules.split_once("**라벨의 아이콘**").unwrap();
    let rows: Vec<_> = before_icons
        .lines()
        .filter(|line| line.starts_with('|'))
        .collect();
    assert!(rows.is_empty(), "{rows:?}");
    // The moved rows are read by the comparison: the first word of each AI axis is a word.
    for (korean, english) in [
        ("가용성 확인 중", "Checking availability"),
        ("허용됨", "Allowed"),
        (
            "AI 조작 · 쓸 수 없음(이유)",
            "AI operations · Unavailable (reason)",
        ),
        ("시작 · AI 에이전트", "Started · AI agent"),
    ] {
        assert!(
            StatusWord::ALL.iter().any(|word| {
                word.text(Language::Korean) == korean && word.text(Language::English) == english
            }),
            "{korean}"
        );
    }
}

/// Package CALC-G: each origin's word is the word of the origin axis of ux 3 in that axis's
/// order (`Origin::ALL` is the spelling table's order, the axis's too). Catches an origin given
/// another axis's word (`measured` as `기록`, `computed` as `알 수 없음`) and two origins
/// sharing a word.
#[test]
fn each_origin_has_the_word_of_its_place_on_the_origin_axis() {
    use hbs_schema::Origin;
    let row = UX
        .lines()
        .find(|line| line.starts_with("| 출처 |"))
        .unwrap();
    let cells: Vec<_> = row.split('|').collect();
    let korean: Vec<_> = cells[2].trim().split(" / ").collect();
    let english: Vec<_> = cells[3].trim().split(" / ").collect();
    // The axis also holds `사람의 답`, the origin of an `ask` line, which no record origin is.
    let words: Vec<_> = Origin::ALL
        .iter()
        .map(|origin| {
            (
                origin.word().text(Language::Korean),
                origin.word().text(Language::English),
            )
        })
        .collect();
    let axis: Vec<_> = korean
        .into_iter()
        .zip(english)
        .filter(|(ko, _)| *ko != "사람의 답")
        .collect();
    assert_eq!(words, axis);
}

#[test]
fn translated_arguments_can_change_order_but_not_names_or_counts() {
    use hbs_schema::language::matching_arguments;
    assert!(matching_arguments("{field}: {value}", "{value} ({field})"));
    assert!(!matching_arguments("{field}: {value}", "{field}"));
    assert!(!matching_arguments("{value}", "{value} {value}"));
    assert!(!matching_arguments("{field", "이름"));
}

/// Package UXR-L2: each sender of a text from outside has its own raw marker of `ux.md` 3's
/// table, and a marked text is the marker, `: ` and the text unchanged in both languages.
/// Catches two senders mapped to one marker (`Os` to the device's), or a marker re-typed apart
/// from the declaration (`OS message`).
#[test]
fn each_raw_sender_has_its_declared_marker() {
    use hbs_schema::language::{LocalizedText, RawSource};
    let senders = [
        (RawSource::Unnamed, "Raw text", "원문"),
        (RawSource::Os, "OS raw text", "운영체제 원문"),
        (RawSource::Device, "Device raw text", "장비 원문"),
        (RawSource::Parser, "Parser raw text", "해석기 원문"),
        (RawSource::Pack, "Pack raw text", "팩 원문"),
        (RawSource::Agent, "Agent raw text", "에이전트 원문"),
        (RawSource::Engine, "Engine raw text", "엔진 원문"),
    ];
    let words: std::collections::HashSet<_> =
        senders.iter().map(|(source, _, _)| source.word()).collect();
    assert_eq!(words.len(), senders.len());
    for (source, english, korean) in senders {
        assert_eq!(source.word().text(Language::English), english);
        assert_eq!(source.word().text(Language::Korean), korean);
        assert_eq!(
            LocalizedText::raw_marked(source, " access is denied "),
            LocalizedText {
                english: format!("{english}:  access is denied "),
                korean: format!("{korean}:  access is denied "),
            }
        );
    }
}
