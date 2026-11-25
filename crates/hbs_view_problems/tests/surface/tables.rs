use hbs_schema::Severity;
use hbs_schema::language::StatusWord;
use hbs_ui::icons::Icon;
use hbs_view_problems::{LAYERS, OPEN_DOCUMENTS, SEVERITIES, layer_reason_text_in};
use hbs_workspace::{CheckLayer, LayerReason, LayerState};

const UX: &str = include_str!("../../../../docs/spec/ux.md");
const SOURCE: &str = include_str!("../../../../docs/interfaces/hbs_view_source.md");
const PANEL: &str = include_str!("../../../../docs/interfaces/hbs_view_problems.md");

#[test]
fn severity_layer_and_scope_words_match_the_hand_table() {
    assert_eq!(
        SEVERITIES,
        [
            (Severity::Error, StatusWord::Problem, Icon::Error),
            (Severity::Warning, StatusWord::Warning, Icon::Warning),
            (Severity::Unresolved, StatusWord::Unresolved, Icon::Error),
            (Severity::Hint, StatusWord::Hint, Icon::Info)
        ]
    );
    assert_eq!(
        SEVERITIES.map(|(_, word, _)| (word.phrase().english, word.phrase().korean)),
        [
            ("Problem", "문제"),
            ("Warning", "경고"),
            ("Unresolved", "풀리지 않음"),
            ("Hint", "힌트")
        ]
    );
    assert_eq!(
        LAYERS,
        [
            (CheckLayer::Text, "Text", "텍스트"),
            (CheckLayer::Registry, "Registry", "레지스트리"),
            (
                CheckLayer::Bench,
                "DUT profile and bench",
                "DUT 프로필과 벤치"
            )
        ]
    );
    assert_eq!(OPEN_DOCUMENTS, ("Open documents", "열린 문서"));
}
#[test]
fn each_label_and_reason_has_its_contract_source() {
    let section = UX
        .split("## 3. ")
        .nth(1)
        .unwrap_or_else(|| panic!("ux §3"))
        .split("## 4. ")
        .next()
        .unwrap_or_default();
    let source_table = SOURCE
        .split("### 9.9 ")
        .nth(1)
        .unwrap_or_else(|| panic!("source §9.9"))
        .split("### 9.10")
        .next()
        .unwrap_or_default();
    for (_, word, icon) in SEVERITIES {
        let word = word.phrase().korean;
        assert!(
            section.contains(word) && section.contains(&format!("`{icon:?}`")),
            "{word}: {icon:?}"
        );
        assert_ne!(word, "오류");
    }
    for (_, _, word) in LAYERS {
        assert!(source_table.contains(&format!("`{word}`")));
    }
    assert!(PANEL.contains(&format!("`{}`", OPEN_DOCUMENTS.1)));
    for (reason, expected) in [
        (LayerReason::NotThisKind, "이 파일 종류에는 없음"),
        (LayerReason::NotToml, "TOML로 읽지 못함"),
        (LayerReason::RegistryLoading, "레지스트리를 읽는 중"),
        (LayerReason::ProjectFile, "프로젝트 파일에 문제가 있음"),
        (LayerReason::NoDutProfile, "DUT 프로필을 고르지 않음"),
        (
            LayerReason::PathNotUnicode,
            "들여올 파일을 읽지 못함: 경로가 유니코드가 아님",
        ),
    ] {
        assert_eq!(
            layer_reason_text_in(&reason, hbs_workspace::Language::Korean),
            expected
        );
        assert!(source_table.contains(expected), "{expected}");
    }
    let examples = hbs_workspace::fixtures::analysis_example();
    // The cause follows the words (FR-UXA-44).
    for (index, expected) in [
        (3, "DUT 프로필을 읽지 못함 · "),
        (4, "프로필을 읽지 못함: ecu_b · "),
    ] {
        let LayerState::Unavailable(reason) =
            &examples.unavailable[index].layers[CheckLayer::Bench.index()]
        else {
            panic!("fixture layer")
        };
        let text =
            hbs_workspace::layer_reason_with_cause_in(reason, hbs_workspace::Language::Korean);
        assert!(
            text.starts_with(expected) && text.contains("운영체제 원문"),
            "{text}"
        );
    }
    // The two reasons that carry a name are worded in English too (S7-LANG3).
    let LayerState::Unavailable(reason) =
        &examples.unavailable[4].layers[CheckLayer::Bench.index()]
    else {
        panic!("fixture layer")
    };
    let english =
        hbs_workspace::layer_reason_with_cause_in(reason, hbs_workspace::Language::English);
    assert!(
        english.starts_with("Could not read profile: ecu_b · ") && english.contains("OS message"),
        "{english}"
    );
}
