use super::*;
use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};

#[path = "../../hbs_plan/fixtures/plan.rs"]
mod fixture;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn prepared(body: &str, catalog: Option<&Catalog>) -> PreparedSlots {
    prepare_analysis(&hbs_plan::calculate_analysis(
        &Document::from_text(body),
        catalog,
    ))
}

fn find_slot(prepared: &PreparedSlots, tc: u64, sequence: u64) -> &SlotRow {
    prepared
        .rows
        .iter()
        .find(|row| row.kind == SlotRowKind::Slot && row.slot == Some(SlotKey { tc, sequence }))
        .unwrap()
}

fn find_row(prepared: &PreparedSlots, line: usize) -> &SlotRow {
    prepared
        .rows
        .iter()
        .find(|row| row.title.as_ref() == format!("줄 {line}"))
        .unwrap()
}

#[test]
fn known_cards_use_numeric_order_and_all_children_keep_file_order() {
    let input = format!(
        "{HEADER}2,4,FakeAction,,100,a\n1,8,FakeExpect,,20,b\n1,2,FakeAction,,100,c\n2,4,FakeExpect,,300,d\n1,2,Wait,waitTime=50,0,e\n"
    );
    let result = prepared(&input, Some(&fixture::snapshot()));
    // 문서 03 §1 L8–9, HC-149: sort slots; separated row occurrences remain.
    let order: Vec<_> = result.rows.iter().map(|row| row.title.as_ref()).collect();
    assert_eq!(
        order,
        [
            "TC 1",
            "Sequence 2",
            "줄 4",
            "줄 6",
            "Sequence 8",
            "줄 3",
            "TC 2",
            "Sequence 4",
            "줄 2",
            "줄 5"
        ]
    );
}

#[test]
fn four_observation_rules_and_all_tied_winners_are_explicit() {
    let input = format!(
        "{HEADER}1,1,FakeAction,,100,a\n1,1,FakeAction,,300,b\n1,1,FakeExpect,,1000,c\n1,1,FakeAction,,300,tie\n1,2,FakeExpect,,20,d\n1,2,FakeExpect,,70,e\n1,3,FakeAction,,0,f\n1,3,FakeExpect,,0,g\n1,4,FakeAction,,0,h\n"
    );
    let result = prepared(&input, Some(&fixture::snapshot()));
    // 문서 03 §1 L14,L19–20: 300, not 1700; both maximum input rows.
    let maximum = &find_slot(&result, 1, 1).annotation;
    assert_eq!(
        maximum.as_ref(),
        "계획 공유 관측 300 ms · Action 최댓값 · 결정 줄 3, 5"
    );
    // 문서 03 §1 L15: longest Expect only.
    assert_eq!(
        find_slot(&result, 1, 2).annotation.as_ref(),
        "계획 공유 관측 70 ms · Expect-only 최장 · 결정 줄 7"
    );
    // 문서 03 §1 L16: zero Action plus Expect is minimum 5ms.
    assert!(
        find_slot(&result, 1, 3)
            .annotation
            .contains("계획 공유 관측 5 ms")
    );
    assert!(
        find_slot(&result, 1, 3)
            .annotation
            .contains("최소 관측(계획 5 ms)")
    );
    // 문서 03 §1 L17 and §3 L47: zero-cycle is not zero elapsed time.
    let zero = &find_slot(&result, 1, 4).annotation;
    assert!(zero.contains("계획: 추가 공유 대기 없음(inline 동작은 수행)"));
    assert!(zero.contains("zero-cycle"));
    assert!(!zero.contains("0 ms"));
}

#[test]
fn collapsed_counts_do_not_merge_wait_and_unknown_into_action() {
    let input = format!(
        "{HEADER}1,1,FakeAction,,100,a\n1,1,FakeExpect,,20,b\n1,1,Wait,waitTime=50,0,c\n1,1,FakeUnknown,,0,d\n"
    );
    let result = prepared(&input, Some(&fixture::snapshot()));
    let slot = find_slot(&result, 1, 1);
    // T077 decisions 6–7: four separate categories; no invented purpose.
    assert!(slot.collapsed_annotation.contains("목적: 정해지지 않음"));
    assert!(
        slot.collapsed_annotation
            .contains("Action 1 · Expect 1 · Wait 1 · 분류 미확정 1")
    );
    assert!(slot.collapsed_annotation.contains("계획 공유 관측 미확정"));
    assert!(slot.annotation.contains("줄 5"));
    assert!(!slot.annotation.contains("0 ms"));
    let folded = result.project(&BTreeSet::from([SlotKey { tc: 1, sequence: 1 }]));
    assert_eq!(folded.rows.len(), 2);
    for row in result
        .rows
        .iter()
        .filter(|row| row.kind == SlotRowKind::Row)
    {
        assert_eq!(folded.index_of(row.target), Some(1));
    }
    assert_eq!(result.project(&BTreeSet::new()).rows.len(), 6);
}

#[test]
fn raw_cells_keep_spaces_quotes_and_distinct_params_states() {
    let input = format!(
        "{HEADER}1,1, FakeAction ,\"text=\"\"한글; 값\"\";empty=;zero=0;flag=false\",,\"  한글 설명  \"\n1,2,FakeAction,,-,dash\n1,3,FakeAction,,bad,bad window\n1,4,,omitted,\"30\",quoted window\n"
    );
    let result = prepared(&input, Some(&fixture::snapshot()));
    // 문서 02 §2 L35–45: CSV decode first, preserve Params pair spelling.
    let row = find_row(&result, 2);
    assert_eq!(row.command.as_deref(), Some(" FakeAction "));
    assert_eq!(
        row.params.as_deref(),
        Some("text=\"한글; 값\";empty=;zero=0;flag=false")
    );
    assert_eq!(row.description.as_deref(), Some("  한글 설명  "));
    assert_eq!(row.window_time.as_deref(), Some(""));
    assert!(row.annotation.contains("빈 값: 0으로 읽음(문서 02 §1)"));
    assert!(row.annotation.contains("둘레 공백 의미 미확정"));
    let dash = find_row(&result, 3);
    assert_eq!(dash.window_time.as_deref(), Some("-"));
    assert!(dash.annotation.contains("가정 HC-148, 연동 미검증"));
    let invalid = find_row(&result, 4);
    assert_eq!(invalid.window_time.as_deref(), Some("bad"));
    assert!(invalid.annotation.contains("WindowTime 읽지 못함"));
    let quoted = find_row(&result, 5);
    assert_eq!(quoted.command.as_deref(), Some(""));
    assert_eq!(quoted.params.as_deref(), Some("omitted"));
    assert_eq!(quoted.window_time.as_deref(), Some("\"30\""));
    assert!(quoted.annotation.contains("명령 이름 비어 있음"));
}

#[test]
fn direct_wait_and_shared_cycle_remain_separate_plan_text() {
    let result = prepared(fixture::DOCUMENT, Some(&fixture::snapshot()));
    // 문서 03 §3 L45: direct 50ms and shared 100ms are separate facts.
    assert!(
        find_row(&result, 5)
            .annotation
            .contains("직접 대기 50 ms(계획) · 근거 waitTime")
    );
    assert!(
        find_slot(&result, 1, 2)
            .annotation
            .contains("계획 공유 관측 100 ms")
    );
    // 문서 03 §3 L46–47: 100ms direct Wait survives a zero-cycle.
    assert!(
        find_row(&result, 6)
            .annotation
            .contains("직접 대기 100 ms(계획)")
    );
    assert!(!find_slot(&result, 1, 3).annotation.contains("0 ms"));
    assert_eq!(result.unknown_waits, 5);
    assert!(
        result
            .status
            .iter()
            .any(|text| text.contains("조건 대기인지 모름"))
    );
    assert!(
        result
            .rows
            .iter()
            .filter(|row| row.kind == SlotRowKind::Row)
            .all(|row| !row.annotation.contains("대기 성격"))
    );
}

fn conditional_catalog() -> Catalog {
    // Fabricated supplier values, hbs_plan.md §6.1; HC-154 and HC-213.
    let contract = |id| ContractId::new(id).unwrap();
    let mut conditional = Command::new("FakeConditional", Evidence::unverified(contract("HC-159")));
    conditional.kind = Knowledge::unverified(CommandKind::Action, contract("HC-154"));
    conditional.wait_behavior = Knowledge::unverified(
        WaitBehavior::Conditional {
            timeout_param: "maximum".into(),
        },
        contract("HC-213"),
    );
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![conditional],
    )
}

#[test]
fn conditional_maximum_is_a_supplied_upper_bound_with_missing_reason() {
    let input =
        format!("{HEADER}1,1,FakeConditional,maximum=70,0,known\n1,2,FakeConditional,,0,missing\n");
    let result = prepared(&input, Some(&conditional_catalog()));
    // 문서 03 §3 L49; hbs_plan.md §6.1: Action may carry supplied
    // conditional behavior; maximum is not actual duration or shared cycle.
    assert!(
        find_row(&result, 2)
            .annotation
            .contains("최대 70 ms(계획 상한. 조건이 먼저 충족되면 더 짧을 수 있음)")
    );
    assert!(
        find_row(&result, 3)
            .annotation
            .contains("조건 대기 미확정 — 줄 3: 조건 대기 키 없음: maximum")
    );
    assert!(!find_row(&result, 2).annotation.contains("직접 대기"));
    assert_eq!(result.unknown_waits, 0);
    assert!(
        find_slot(&result, 1, 1)
            .annotation
            .contains("조건 대기의 cycle 기여 미정")
    );
}

#[test]
fn unavailable_and_empty_catalog_have_distinct_header_text() {
    let input = format!("{HEADER}1,1,FakeAction,,100,a\n");
    let absent = prepared(&input, None);
    assert_eq!(
        absent.catalog_status.as_deref(),
        Some("명령 지식 없음: 분류·창을 정할 수 없음")
    );
    let empty = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        Vec::new(),
    );
    let empty = prepared(&input, Some(&empty));
    assert_eq!(
        empty.catalog_status.as_deref(),
        Some("명령 지식에 조회할 명령이 없음")
    );
    assert_ne!(absent.status, empty.status);
    assert!(find_slot(&absent, 1, 1).annotation.contains("미확정"));
    assert!(!find_slot(&absent, 1, 1).annotation.contains("0 ms"));
}

#[test]
fn gaps_preserve_original_rows_and_mark_the_correct_scope() {
    let local = format!(
        "{HEADER}1,1,FakeAction,,100,a\n2,,FakeAction,,100,missing sequence\n2,1,FakeAction,,100,b\n"
    );
    let result = prepared(&local, Some(&fixture::snapshot()));
    // hbs_plan.md §4, T077 decision 5: missing Sequence affects TC 2.
    assert!(!result.incomplete_order);
    assert!(
        !result
            .rows
            .iter()
            .find(|row| row.title.as_ref() == "TC 1")
            .unwrap()
            .annotation
            .contains("순서가 불완전함")
    );
    assert!(
        result
            .rows
            .iter()
            .find(|row| row.title.as_ref() == "TC 2")
            .unwrap()
            .annotation
            .contains("순서가 불완전함")
    );
    let gap = find_row(&result, 3);
    assert_eq!(gap.kind, SlotRowKind::Unplaced);
    // hbs_doc identity reading retains EmptyIdentity (not an accepted empty
    // number), hbs_plan.md §4: no slot number is invented for an empty cell.
    assert!(
        gap.annotation
            .contains("줄 3: Sequence 소속 미확정: 번호가 비어 있음")
    );
    let global = format!(
        "{local},1,FakeAction,,100,missing tc\nbroken raw 한글\nx,1,FakeAction,,300,bad tc\n"
    );
    let result = prepared(&global, Some(&fixture::snapshot()));
    assert!(result.incomplete_order);
    assert!(
        result
            .status
            .iter()
            .any(|text| text.contains("순서가 불완전함: 전체 TC 범위"))
    );
    assert!(
        find_slot(&result, 1, 1)
            .cause_lines
            .iter()
            .any(|text| text.contains('5'))
    );
    assert!(
        find_slot(&result, 2, 1)
            .cause_lines
            .iter()
            .any(|text| text.contains('3'))
    );
    assert!(
        find_row(&result, 6)
            .raw
            .as_ref()
            .unwrap()
            .contains("broken raw 한글")
    );
    assert_eq!(find_row(&result, 6).kind, SlotRowKind::Unplaced);
    // T077 decision 13, AGENTS §2.6: even a six-cell row can have unreadable
    // identity. Keep that original identity, not just its numeric parse error.
    assert_eq!(
        find_row(&result, 7).raw.as_deref(),
        Some("x,1,FakeAction,,300,bad tc")
    );
    assert_eq!(find_row(&result, 7).command.as_deref(), Some("FakeAction"));
}

#[test]
fn fold_projection_changes_only_the_selected_card() {
    let result = prepared(fixture::DOCUMENT, Some(&fixture::snapshot()));
    let key = SlotKey { tc: 1, sequence: 2 };
    let folded = result.project(&BTreeSet::from([key]));
    // T077 decisions 10–11: a hidden child maps to its card without expansion.
    assert_eq!(folded.rows.len(), result.rows.len() - 1);
    let hidden = find_row(&result, 5);
    assert_eq!(
        folded.index_of(hidden.target),
        folded.index_of(slot_target(key))
    );
    let visible = find_row(&result, 6);
    let index = folded.index_of(visible.target).unwrap();
    assert_eq!(folded.rows[index].target, visible.target);
    assert_eq!(folded.slots.len(), 3);
    assert_eq!(folded.cases.len(), 1);
}

#[test]
fn documented_context_example_keeps_minimum_and_direct_wait() {
    let result = prepared(fixture::CONTEXT_DOCUMENT, Some(&fixture::snapshot()));
    // 문서 02 §3 L52–58: shared minimum 5ms, then 100ms direct Wait.
    assert!(
        find_slot(&result, 1, 1)
            .annotation
            .contains("계획 공유 관측 5 ms")
    );
    assert!(
        find_row(&result, 4)
            .annotation
            .contains("직접 대기 100 ms(계획)")
    );
}
