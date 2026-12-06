use hbs_schema::Severity;
use hbs_schema::language::StatusWord;
use hbs_ui::icons::Icon;
use hbs_view_problems::{LAYERS, OPEN_DOCUMENTS, SEVERITIES, layer_reason_text_in};
use hbs_workspace::{CheckLayer, FindProjectError, LayerReason, LayerState, ProjectFileFault};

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
            (
                Severity::Unresolved,
                StatusWord::Unresolved,
                Icon::Unresolved
            ),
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
            section.contains(word) && PANEL.contains(&format!("| {word} | {icon:?} |")),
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
        (
            LayerReason::ProjectFile(ProjectFileFault::Search(FindProjectError::NotAbsolute)),
            "프로젝트 파일에 문제가 있음",
        ),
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
    let reason_of = |index: usize, layer: CheckLayer| {
        let LayerState::Unavailable(reason) = &examples.unavailable[index].layers[layer.index()]
        else {
            panic!("fixture layer")
        };
        reason.clone()
    };
    // The cause follows the words (FR-UXA-44).
    let profile = reason_of(3, CheckLayer::Bench);
    let text = hbs_workspace::layer_reason_with_cause_in(&profile, hbs_workspace::Language::Korean);
    assert!(
        text.starts_with("DUT 프로필을 읽지 못함 · ") && text.contains("운영체제 원문"),
        "{text}"
    );
    let english =
        hbs_workspace::layer_reason_with_cause_in(&profile, hbs_workspace::Language::English);
    assert!(
        english.starts_with("could not read the DUT profile · ") && english.contains("OS raw text"),
        "{english}"
    );
    // The project file's cause follows its words in both languages (FX-GEN-W; FX-UI1b request
    // 2: before, the reason carried none and the panel said only that there was a problem).
    let project = reason_of(1, CheckLayer::Registry);
    // The system's text stands after its raw marker (package UXR-FIN).
    let file = |marker: &str| {
        format!(
            r"C:\hbs-fixture\프로젝트 폴더\hbstudio.toml: {marker}: 액세스가 거부되었습니다. (os error 5)"
        )
    };
    assert_eq!(
        hbs_workspace::layer_reason_with_cause_in(&project, hbs_workspace::Language::Korean),
        format!("프로젝트 파일에 문제가 있음 · {}", file("운영체제 원문"))
    );
    assert_eq!(
        hbs_workspace::layer_reason_with_cause_in(&project, hbs_workspace::Language::English),
        format!("problem with the project file · {}", file("OS raw text"))
    );
}
