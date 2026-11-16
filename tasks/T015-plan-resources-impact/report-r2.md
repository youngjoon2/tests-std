# T015 r2 보고
- Instruction-Rev: 8
- task: T015-plan-resources-impact | round: 2 | status: done
- branch: task/T015-plan-resources-impact | commit: 5c58006c35edd82b5c2003ddb19006123e418179 | gate: PASS

## 변경 요약

- 보고된 r1 커밋 `cdda5d590bb4848b3e12927f0933d72413606401` 위에 새 커밋을 쌓았다. rebase하지 않았다. r2 변경은 허용된 `crates/hbs_plan/**`, `docs/interfaces/hbs_plan.md`의 11개 파일이고 작업 트리는 깨끗하다.
- F1: 숫자 슬롯 순서는 유지하되 슬롯 안의 역할 사건을 모두 파일 순서로 처리하던 방식을 제거했다. Action/Wait 사이의 알려진 순서만 사용하고, Expect·분류 미확정·한 행의 복수 역할이 만드는 순서 미확정은 공유 후보 그룹과 이유로 남긴다. 앞 슬롯 정의와 같은 슬롯 정의 중 하나를 최신 정의로 고르거나, 모호한 시작 목록의 파일상 마지막 행을 선행 시작으로 고르지 않는다.
- F2: `EditSession::apply_diff`를 추가했다. 현재 문서의 복사본으로 별도 세션을 만들어 미리보는 사용법과, 원문 치환·폼 편집·행 비교 적용 모두에서 본 Editor의 원문·revision·행 ID·undo·redo가 유지되는 시험을 추가했다.
- 매니저 결정 1: T015-A1/A2를 HC-194/195로 바꾸고 설명을 지정 문장에 맞췄다. 결정 3: 슬롯 내부 영향의 미확정을 편집 전후 관련 슬롯과 그 슬롯에 들어갈 수 있는 미배치 행으로 제한하고 같은 원인의 반복을 제거했다. 자원/context 영향은 문서 전체의 미확정을 계속 반영한다.
- gate 전체 PASS. hbs_plan은 contract 25, impact 12, impact_scope 6, key_assumptions 2, preview 4, properties 2, relation_order 8, relations 10으로 합계 69개 시험이 통과했다. r1 대비 신규 20개다.

## 수용 기준별 근거

위치는 별도 표기가 없으면 `crates/hbs_plan/tests/`다. 이번 수정 전달의 수용 내용과 원 지시서 기준을 함께 적는다.

| r2 항목 | 근거 |
|---|---|
| F1: Expect가 정의 앞에 있거나 뒤에 있어도 평가 순서를 단정하지 않음 | `relation_order.rs::expect_reference_has_same_unresolved_order_on_either_side_of_definition`: 양쪽 파일 순서에서 유일 후보 정의를 보존하되 state는 RelationSlotOrderUnspecified. |
| F1: 앞 슬롯 정의와 같은 슬롯 새 정의 중 하나를 최신으로 고르지 않음 | `same_slot_redefinition_prevents_selecting_an_earlier_slot_as_latest`: 같은 슬롯 참조는 definition None와 후보 그룹, 다음 슬롯 참조는 유일한 새 정의 후보. |
| F1: 분류 미확정 및 다음 슬롯 전파 | `unknown_classification_cannot_supply_file_order_for_known_roles`, `multiple_unordered_definitions_propagate_until_a_later_definition`. |
| F1: Action/Wait 순서·근거 유지 | `known_action_and_wait_order_survives_unordered_references`: Expect가 끼어도 Action 정의/참조의 순서가 유지되며 Wait 정의에서 HC-153/041이 뒤 참조까지 남음. |
| F1: 자원 역할 Expect | `expect_resource_roles_never_create_ordered_same_slot_pairs_or_orphans`: 시작/끝의 양쪽 순서, Action/Expect 양쪽 역할 조합. `ambiguous_resource_group_does_not_choose_a_last_start_or_skip_prior_stops`: 모호한 마지막 시작을 고르지 않고 이전 슬롯 시작의 종료도 건너뛰지 않음. |
| F2 및 결정 2 | `preview.rs`의 raw_replacement/form_edit/selected_diff 세 시험: 사용자 undo와 redo가 모두 있는 Editor의 300→500 미리보기 뒤에도 사용자 redo는 원래 400 편집을 되살리고 undo 두 번도 유지됨. `inserted_preview_ids_are_local_to_the_preview_not_future_live_edits`는 신규 ID의 한계 고정. |
| 결정 1 | `key_assumptions.rs`: HC-194/195 literal이 키와 연결에 남음, 인용 해석, Unicode 비정규화, 외곽 공백 미확정. 기존 relations 시험의 case 구분·0/false·family 미사용도 통과. |
| 결정 3: 무관한 명령 없음 제외 / 같은 슬롯 포함 | `impact_scope.rs::unrelated_missing_command_does_not_poison_any_slot_local_edit`, `same_slot_missing_command_blocks_local_edits_once_per_cause`: Action 순서·시간, Expect 시간·이동, Wait 이동. Expect 이동은 슬롯 사실을 계산하고 원래 범위 밖인 EvidenceRangeNotModeled만 유지함. |
| 결정 3: 미배치 행·중복·ID 경계 | `unplaced_rows_only_block_slots_matching_their_known_identity_component`, `replacing_an_id_with_identical_source_still_limits_the_edit_scope`, `many_wait_positions_share_the_original_slot_order_cause`. 관계 그룹은 `unordered_definition_groups_remain_visible_in_persistent_impacts`에서 전후 참조와 이유가 유지됨. |

| 원 기준 | 근거 |
|---|---|
| 1 | `relations.rs::resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain`: 역할·키·끝점·Candidate·근거. 새 key_assumptions 시험으로 HC-194/195 검증. |
| 2 | 같은 자원 시험의 TC 경계 연결, `unplaced_rows_and_hidden_roles_taint_pairing_without_losing_endpoints`. r2에서는 relation_order 시험으로 슬롯 내부의 미정 순서도 분리. |
| 3 | `keys_never_fall_back_and_keep_ambiguity_and_notation_reasons`, `exact_values_are_case_sensitive_without_coercion_and_family_is_ignored`, key_assumptions 2개. 문서 10.1절. |
| 4 | `roles_unknown_empty_other_missing_command_and_no_catalog_remain_visible`: 미제공·빈 목록·Other·명령 없음·Catalog 없음 구분. |
| 5 | 기존 resource_order/long_overlap 시험, 새 Expect 자원 역할 2개와 연속 모호 슬롯 선형 크기 시험. 모호한 슬롯에서 StopWithoutStart/ClosedCandidate를 확정하지 않음. |
| 6 | 기존 `context_persists_and_references_use_latest_preceding_supplied_definition`과 새 relation_order의 전파·해소·선행 후보 비선택 시험. |
| 7 | `doc02_context_roles_make_candidates_and_retain_supplier_assumptions`: 문서 02 §3 두 행의 counter 연결 후보와 근거 유지. r2 F1에 따라 평가 순서 state는 미확정으로 수정. 역할 미제공 결과는 그대로. |
| 8 | 기존 context_persists 시험은 같은 슬롯에 경쟁 정의가 없는 참조의 ReferenceWithoutDefinition을 확인. 새 Expect 양순서 시험은 근거 없는 정의 전 참조 확정을 금지. |
| 9 | impact의 전후 사실·행·슬롯·근거 시험과 preview의 세 편집 경로. |
| 10 | 기존 impact 12개와 새 impact_scope 6개. 복제된 같은 슬롯 정의는 파일상 마지막 정의로 바꾸지 않고 후보 그룹이 2→3개 사건으로 늘어난 것을 검증하도록 기대 수정. |
| 11 | `expect_reordering_keeps_consumption_notice_without_guessing_channel_keys`: HC-066·소비 관계 안내·ChannelIdentityNotProvided 유지. |
| 12 | `doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner`: Expect 1000→2000에도 300, Action 300→400은 400. Expect 슬롯 이동과 문서 02 Wait 100ms 이동 시험도 통과. |
| 13 | `unknown_facts_do_not_become_no_effect_even_when_unchanged`, impact_scope. Description-only는 모든 사실을 계산할 수 있는 별도 키 사례에서 NoChange, 기존 모호한 context가 있는 사례에서는 미확정 유지로 구분. |
| 14 | `unrelated_editors_and_changed_catalog_content_never_produce_row_impacts`: 다른 세션·catalog 거절 유지. preview의 현재 행 ID 보존·신규 ID 지역성 시험 추가. |
| 15 | 기존 240개 작은 임의 문서/역할 계산 및 properties 2개 통과. 원문 보존·결정성·실패 없는 계산 유지. |
| 16 | Fact basis/rows와 공급 근거 유지. 새 그룹은 order Fact에 이벤트 근거와 HC-041을 보관하며 관계 영향까지 참조됨. |
| 17 | `docs/interfaces/hbs_plan.md` 4·10·11·12절: 미배치 범위, 미정 순서 그룹, HC-194/195, 미리보기·apply_diff·ID 한계·비용. |
| 18 | gate PASS. 기존 T013 contract 25와 properties 2의 기대값은 바꾸지 않음. Cargo.toml/Cargo.lock 변경 없음. |
| 19 | 아래 r2 release 측정과 선형 저장 구조 시험. |
| 20 | 기존 `single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis`: 200/100, 17/3, 8/8, 7/91 그대로 통과. |
| 21 | 같은 시험에서 action_order와 observation 각각 HC-153을 확인하며 통과. |

## 설계 결정과 이유

1. **슬롯 내부의 부분 순서.** 같은 슬롯·영역·키를 기준으로 묶는다. 서로 다른 Action/Wait 행은 문서 03 §1 L9와 HC-153의 순서를 쓰지만, Expect나 분류 미확정 행을 파일 위치로 순서화하지 않는다. 순서와 무관한 context 참조들끼리는 순서를 만들 필요가 없다. 새 hilbench 순서 가정은 추가하지 않았다.
2. **모호한 후보 집합을 한 번 저장.** `RelationOrderGroup`은 실행 가능한 짝의 전수 열거가 아니다. 단일 후보로 정할 수 없는 사건을 공유하며, 연결에는 대표 원인 슬롯 하나를 남긴다. 같은 키·영역의 이전 슬롯 후보도 전체 이벤트 표에서 조회할 수 있다. 모호한 끝점의 None을 없음 경고로 해석하면 안 된다.
3. **후속 슬롯의 상태.** context 정의가 하나이거나 정의들끼리 Action 순서가 알려져 있으면 다음 슬롯의 마지막 정의 후보는 계산 가능하다. 여러 정의의 순서가 미정이면 다음 새 정의까지 전파한다. 모호한 자원 시작은 이후 슬롯의 종료와 연결되어도 앞선 모호 종료 가능성을 지우지 않는다. 자원 그룹 내부의 일부 알려진 Action 관계도 보수적으로 미확정으로 둔다.
4. **미리보기 이력 분리.** 기존 Editor를 수정 후 undo하면 redo가 바뀌므로 현재 Document를 clone해 새 세션에서 비교한다. 기존 행 ID는 보존하지만 신규 ID는 본 Editor의 과거 발급 이력과 다를 수 있다. 실제 수락 후 다시 계산하며 모델 계층은 revision/catalog 최신 여부를 확인한다. hbs_doc 변경은 필요 없다.
5. **원인이 닿는 범위만 전파.** 실제 바뀐 행의 내용·ID·슬롯·슬롯 안 위치로 전후 범위를 정한다. TC 또는 Sequence 중 읽힌 하나가 다르면 해당 슬롯에 들 수 없는 미배치 행이다. 이 요구를 만족하기 위해 T013 calculate의 미배치 전파도 최소 수정했으며 공개 필드는 바꾸지 않았다. OrderScope는 전체 실행 순서의 미확정 범위를 그대로 보존한다.
6. **중복과 동일 상태.** 영향별 Issue의 row/reason 중복을 제거한다. 이미 원래 gap/슬롯 원인을 포함한 지역 영향에서는 UnplacedRows/SlotActionOrderIncomplete 간접 사유를 반복하지 않는다. 원문·행 대응이 모두 같으면 기존 전체 미확정 비교 계약을 유지한다. 주석만 바뀌고 데이터 행의 내용·ID·슬롯 안 위치가 그대로면 지역 편집 범위는 비어 있다. 같은 바이트라도 삭제·삽입으로 ID가 바뀌면 실제 편집이다.

### release 측정

명령: `cargo run --release --locked -j 4 -p hbs_plan --example measure_relations`.

- 기존 example은 수정하지 않았다. Rust 1.98.1 MSVC release, 메모리의 가짜 1만 행·1만 슬롯·402,005바이트. 자원 시작/정의/참조/종료 4행 묶음 2,500개다.
- warmup 1회 뒤 7표본. 파싱/편집은 제외하고, 관계 진입점에는 Plan과 결과 할당/해제를 포함한다. 셀 한 개 편집 후 snapshot 계산과 영향 비교를 따로 측정한다. 각 표본의 문서/이력은 해제한다.
- 중앙값: 자원/context 92.7524ms, 편집 후 전체 snapshot 76.0893ms, 영향 비교 22.2275ms. 통과 기준이 아니라 백그라운드 조율을 위한 측정값이다.

```text
rows=10000 events=10000 resources=2500 contexts=5000 bytes=402005
release; warmup=1 samples=7; parse/edit excluded; relations includes T013 plan and drop; compare includes allocation/drop; snapshots shared
relations_ns min=84766700 median=92752400 max=99052700
after_snapshot_ns min=74877900 median=76089300 max=87439300
compare_ns min=20096200 median=22227500 max=24695200
overlap_rows=5000 events=5000 resources=5000 overlaps=4999 state_row_refs=9999
overlap_rows=10000 events=10000 resources=10000 overlaps=9999 state_row_refs=19999
```

RSS는 재지 않았다. 구조와 원소 수로 확인했다. 5천→1만 시작에서 이벤트/연결/근거 행 참조가 선형이고, `repeated_ambiguous_resource_slots_keep_linear_shared_provenance`는 모호 슬롯 64/128/256개에서 그룹당 2개 사건, 전체 2N개 자원 연결, 연결당 대표 슬롯 원인 1개·근거 행 최대 3개를 검증한다. 그룹의 전체 이벤트/원인 행 수는 O(R), 활성 시작은 종료 처리에서 한 번 소비한다. 시작×종료나 링크×전체 모호 원인 목록을 보관하지 않는다. 공급 목록 자체가 커져 생기는 역할 전개 R은 입력 크기로 센다.

## gate 출력

최종 호출은 `.\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\brief.md`다. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-90d732de44ed4250868173aa4c8b75aa.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최초 gate는 r1의 두 시험이 같은 슬롯 Expect 순서를 확정하는 기대를 갖고 있어 실패했다. 제품 동작을 되돌리지 않고 이번 F1 계약에 맞게 시험을 고친 뒤 전체 gate를 다시 통과했다. 실패 부분 원문:

```text
---- description_edits_and_undo_report_no_change_when_semantics_are_known stdout ----

thread 'description_edits_and_undo_report_no_change_when_semantics_are_known' (76472) panicked at crates\hbs_plan\tests\impact.rs:371:5:
assertion failed: result.impacts.iter().all(|impact|
        impact.change.value() == Some(&ImpactChange::NoChange))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- duplication_reports_new_overlap_and_changed_context_source_with_evidence stdout ----

thread 'duplication_reports_new_overlap_and_changed_context_source_with_evidence' (53692) panicked at crates\hbs_plan\tests\impact.rs:313:5:
assertion `left == right` failed
  left: None
 right: Some(Changed)


failures:
    description_edits_and_undo_report_no_change_when_semantics_are_known
    duplication_reports_new_overlap_and_changed_context_source_with_evidence

test result: FAILED. 10 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p hbs_plan --test impact`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

| 전 | 후 |
|---|---|
| Relations에 events/unknown_roles/gaps/resources/contexts만 있음 | `unordered_groups: Vec<RelationOrderGroup>` 추가. 그룹은 slot/domain/key/events/order를 제공하고 `RelationDomain::{Resource, Context}`로 영역을 구분. |
| Reason에 슬롯 내 역할 순서 미정이 없음 | `RelationSlotOrderUnspecified(SlotKey)` 추가. 링크의 영역·키와 슬롯으로 공유 그룹을 조회. |
| ImpactFactRef에 순서 미정 그룹 참조 없음 | `RelationOrderGroup(usize)` 추가. PersistentRelations에서 전후 공유 그룹의 근거·미확정을 보존. |
| EditSession이 apply/undo/redo만 전달 | `apply_diff(&DocumentDiff, &[usize]) -> Result<EditOutcome, DiffApplyError>` 추가. 나머지 서명은 유지. |
| CONTEXT_PARAM_KEY_ASSUMPTION/EXACT_RESOURCE_VALUE_ASSUMPTION 값 T015-A1/A2 | 이름은 유지하고 값은 HC-194/195로 교체. |
| TC 미확정이면 모든 슬롯 내부 사실이 미확정 | 읽힌 Sequence가 다른 슬롯에는 전파하지 않음. Plan/OrderGap/OrderScope 기존 필드·서명은 유지. r2 결정 3에 따른 계산 범위 보완. |

다른 트랙의 fixture는 기존 `crates/hbs_plan/fixtures/relations.rs`와 `fixtures/plan.rs`다. 새 소비 예와 경계 사례는 `tests/relation_order.rs`, `tests/preview.rs`, `tests/impact_scope.rs`, `tests/key_assumptions.rs`에서 실행된다. 설명 문서 10~12절에 공개 표면과 사용법을 반영했다. hbs_doc/hbs_catalog 접점은 수정하지 않았다.

## 지시서와 다른 점, 남은 것

- 범위 밖 변경 없음. r2 결정 3을 위해 calculate의 슬롯별 미배치 전파를 좁혔다. 기존 T013 시험 기대값은 유지했다.
- 문서가 정하지 않은 슬롯 내부 순서는 가정으로 채우지 않고 미확정으로 남긴다. 자원 모호 그룹 내부의 일부 Action 관계도 보수적으로 미확정일 수 있다. 모든 가능한 짝을 열거하는 API는 아니다.
- 신규 preview ID는 실제 적용 ID로 재사용할 수 없으며, 수락 뒤 본 Editor에서 다시 계산해야 한다.
- 실제 hilbench·장비·데스크톱·AI 실행은 하지 않았다. UI 변경이 없어 별도의 사용자 화면 확인 항목은 없다. 증거 종류·판정 시점·조건 대기·Studio 경고 표시는 원 지시서대로 T017 범위다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml/Cargo.lock 변경 없음. 새 외부 코드나 크레이트를 가져오지 않았다. 기존 표준 라이브러리, hbs_doc, hbs_catalog만 사용한다. gate가 순수 계층·의존 방향·라이선스 검사를 통과했다.

## "연동 미검증"으로 둔 가정

- HC-194: context_param을 Params 키 이름으로 사용하고 그 값 하나가 지속 자원과 context를 함께 가른다. family는 구분하지 않는다. 실제 의미, 경로/간접 참조, 두 영역이 같은 키를 쓰는지와 자원 종류 구분은 미정이다. 틀리면 키·연결 후보가 달라진다.
- HC-195: HC-150으로 푼 글자를 대소문자 구분·Unicode 정규화 없음·수치 변환 없음으로 견준다. 인용값은 해석한 값, 0/false도 글자다. HC-150에서 외곽 공백이 미확정이면 비교하지 않는다. 실제 대소문자·공백·정규화·타입 규칙은 미정이다. 틀리면 분리/겹침 후보가 달라진다.
- 두 번호는 수정 전달에서 확정한 번호다. 대장 행 자체는 매니저가 후속 문서 커밋에 넣도록 되어 있어 이 작업에서 수정하지 않았다. 새로운 순서 가정 후보는 없음.
- HC-149/150/151/152/153/154/188/189/190 및 공급자의 HC-159 등 기존 근거는 결과에 계속 남는다. Candidate나 Determined가 실제 연동 검증을 의미하지 않는다.

## 매니저에게 요청

추가 요청 없음. HC-194/195 대장 행은 수정 전달에 적힌 예정된 문서 커밋에서 반영하면 된다. hbs_doc 변경 요청이나 새 의존성 요청은 없다.

## 사용자 지시

> [dev-b] T015 r2: D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\fix-r2.md를 읽고 수행
