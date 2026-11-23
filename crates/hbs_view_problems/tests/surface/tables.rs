use hbs_schema::Severity;
use hbs_ui::icons::Icon;
use hbs_view_problems::{LAYERS, OPEN_DOCUMENTS, SEVERITIES, layer_reason_text};
use hbs_workspace::{CheckLayer, LayerReason, LayerState};

const UX: &str = include_str!("../../../../docs/spec/ux.md");
const SOURCE: &str = include_str!("../../../../docs/interfaces/hbs_view_source.md");
const PANEL: &str = include_str!("../../../../docs/interfaces/hbs_view_problems.md");

#[test]
fn severity_layer_and_scope_words_match_the_hand_table() {
    assert_eq!(
        SEVERITIES,
        [
            (Severity::Error, "문제", Icon::Error),
            (Severity::Warning, "경고", Icon::Warning),
            (Severity::Unresolved, "풀리지 않음", Icon::Error),
            (Severity::Hint, "힌트", Icon::Info)
        ]
    );
    assert_eq!(
        LAYERS,
        [
            (CheckLayer::Text, "텍스트"),
            (CheckLayer::Registry, "레지스트리"),
            (CheckLayer::Bench, "DUT 프로필과 벤치")
        ]
    );
    assert_eq!(OPEN_DOCUMENTS, "열린 문서");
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
        assert!(
            section.contains(word) && section.contains(&format!("`{icon:?}`")),
            "{word}: {icon:?}"
        );
        assert_ne!(word, "오류");
    }
    for (_, word) in LAYERS {
        assert!(source_table.contains(&format!("`{word}`")));
    }
    assert!(PANEL.contains(&format!("`{OPEN_DOCUMENTS}`")));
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
        assert_eq!(layer_reason_text(&reason), expected);
        assert!(source_table.contains(expected), "{expected}");
    }
    let examples = hbs_workspace::fixtures::analysis_example();
    for (index, expected) in [
        (3, "DUT 프로필을 읽지 못함"),
        (4, "프로필을 읽지 못함: ecu_b"),
    ] {
        let LayerState::Unavailable(reason) =
            &examples.unavailable[index].layers[CheckLayer::Bench.index()]
        else {
            panic!("fixture layer")
        };
        assert_eq!(layer_reason_text(reason), expected);
    }
}
