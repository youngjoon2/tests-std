# T077 r1 보고
- Instruction-Rev: 12
- task: T077-slot-view | round: 1 | status: blocked
- branch: task/T077-slot-view | commit: da319ef6124023ffe440db9516e2e2c81fe4badf | gate: FAIL

## 변경 요약

새 `hbs_view_slot` 패널을 중앙 영역에 등록했다. 보이는 CSV 문서의 파생 계획을 TC → 슬롯 머리 → 파일 순서의 행으로 표시한다. 공유 선택, 접기/펴기, 문서 전환·해제, 낡음과 명령 지식 부재, 고정 높이 가상 목록과 막대를 연결했다. 문서 편집이나 계획 계산을 뷰에 추가하지 않았다.

차단 사유: 새 패널이 추가한 비동기 작업으로 기존 종료 시험의 고정 seed 실행 순서가 달라지며, 중간 Saving 스냅샷 관측을 전제한 시험 4개가 실패한다. 이 전제는 모델 접점이 보장하지 않는다. 지시서가 hbstudio 변경을 등록·키 호출로 한정하므로 해당 시험 helper를 수정하지 않고 보고한다.

## 수용 기준별 근거

아래 시험은 `crates/hbs_view_slot/src/presentation_tests.rs`와 `src/tests.rs`에 있다. 앞의 것은 순수 표시 자료 시험, 뒤의 것은 창 없는 GPUI 시험이다.

| 기준 | 근거 |
|---|---|
| 1–2 경계 | 일반 의존 6개만 사용. cargo tree와 diff로 대조. gate가 tests에서 멈춰 dependencies/paths 단계는 미실행. 제품 코드의 파일·프로세스·네트워크 호출 없음. 다른 뷰·모델·키트 변경 없음 |
| 3 순서·미배치 | `known_cards_use_numeric_order_and_all_children_keep_file_order`, `gaps_preserve_original_rows_and_mark_the_correct_scope`: 뒤섞인 TC/Sequence, 떨어진 같은 슬롯 행, TC/전체 미배치 범위, 간접 원인 줄 및 잘못된 TC 원문 |
| 4 네 규칙 | `four_observation_rules_and_all_tied_winners_are_explicit`: Action 100/300 + Expect 1000은 계획 300 ms, 동률 결정 줄 전부. Expect-only 70 ms, 최소 관측 5 ms, zero-cycle 뜻의 문구 |
| 5 접힌 요약 | `collapsed_counts_do_not_merge_wait_and_unknown_into_action`: 목적 미정, Action/Expect/Wait/미확정 각각 1, 미확정 창을 0으로 바꾸지 않음 |
| 6 원문 칸 | `raw_cells_keep_spaces_quotes_and_distinct_params_states`, `exact_cells_reach_paint_and_long_description_uses_the_kit_tooltip`: 한글·공백·인용, 키 생략/key=/0/false, 빈 WindowTime·dash·깨진 표기, 실제 제출 문구와 툴팁 |
| 7 Wait | `direct_wait_and_shared_cycle_remain_separate_plan_text`, `conditional_maximum_is_a_supplied_upper_bound_with_missing_reason`, `documented_context_example_keeps_minimum_and_direct_wait`: 직접 50/공유 100, 직접 100/zero-cycle, 조건 상한·더 짧을 수 있음·미확정 이유·미제공 수 |
| 8 출처·지식 | 위 시간 문구 시험 및 `missing_and_supplied_empty_catalog_have_distinct_painted_status`, `unavailable_and_empty_catalog_have_distinct_header_text`. 계획 출처를 붙이며 합계·총소요·프레임 수를 만들지 않음 |
| 9 낡음 | `first_preparation_and_edit_catalog_staleness_never_send_old_selection`: 첫 준비 중, DocumentEvent 게시 직후 낡음, 과거 선택 전송 거절, 새 값 450 ms, 같은 내용의 새 catalog Arc도 낡음 |
| 10 선택 | `keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings`, `folded_external_row_is_revealed_without_expanding_and_missing_has_no_highlight`: Row/Slot/TestCase, 현재 stamp, 접힌 자식 선택은 카드 강조·노출, Checking/Missing 구분 |
| 11 접힘 | `collapse_keeps_the_slot_key_across_edit_and_reopens_only_its_rows`, `fold_projection_changes_only_the_selected_card`: 해당 카드만 변함, SetCell 편집 뒤 같은 키 유지, 연속 토글 보존 |
| 12–14 비용·막대 | `ten_thousand_rows_bound_drawing_in_expanded_and_collapsed_projections`: 1만 데이터 행, 펼침 20,001행/접힘 10,001행. 처음·중간·끝 각각 생성 행 <40 및 paint+4 이하, 제출 행 <40, 목표 행 노출, scrollbar_frame 존재 |
| 15 키·포커스 | 키/포인터 시험: 등록 뒤 IME 보호 초기화 성공, Enter·슬롯/TC 이동·접힘·Tab 왕복. `local_card_cursor_survives_fold_without_revealing_unchanged_shared_selection`: 공유 선택을 바꾸지 않은 카드 커서 유지 |
| 16 조립·수명 | `workspace_switches_documents_and_close_releases_the_previous_entity`: 다른 문서 TC로 전환, close 후 weak 해제·보일 문서 없음. `reload_does_not_rebind_a_local_row_cursor_to_a_new_editor`: 새 Editor의 같은 숫자 RowId에 커서를 재연결하지 않음. 기존 셸/원문/탐색 시험은 gate에서 통과. hbstudio는 17개 통과·아래 4개 실패 |
| 17 점검표 | 아래 사용자 확인 필요 점검표 |
| 18 시험·시간·출처 | 슬롯 시험 20개(순수 10 + GPUI 10), 최종 gate의 슬롯 시험 0.48초, 별도 마지막 실행 0.51초; hbstudio와 함께 빌드 28.98초. 앞선 슬롯 단독 실행은 0.75초(빌드 9.66초). 최종 gate: 245.580초(앞선 전체 시도 279.195초). gate가 도달한 시험 결과: 896개 통과·4개 실패, 각 test result의 실행 시간 합계 190.46초(뒤 단계·doc-test 등 미도달). 출처는 아래 고지 |
| 19 gate·경로 | gate FAIL(tests), 수용 기준 미충족. 새 패키지, hbstudio 조립 두 지점과 의존, workspace member·lock만 변경 |

## 설계 결정과 이유

- **조립 순서**: 기존 원문을 첫 중앙 탭으로 유지하고 슬롯을 그다음 등록했다. 셸은 모든 패널을 만들지만 첫 중앙 탭만 처음 표시한다. 기존 원문 기반 편집·종료 시험의 초기 화면을 유지한다.
- **행 종류**: TC 머리, 슬롯 머리, 슬롯의 원문 데이터 행, 미배치 행. 모두 키트의 한 행 높이다. 미배치 행은 원래 TC/Sequence 값을 잃지 않도록 전체 원문도 제공한다. 열 이름을 고정 머리에 두고 각 셀은 TruncatedLabel과 툴팁으로 표시한다.
- **준비**: 결과 원문 `plan.inputs.document_source`와 원래 계획의 RowId·span을 연결한다. CSV 셀 판독만 재사용하며 분류·시간을 다시 계산하지 않는다. 명령/Params/Description은 CSV에서 읽힌 글자, WindowTime은 셀 span 원문이다.
- **비용**: 준비는 O(N log N + 원문·문구 크기), 접힘 projection은 O(N log(C+1)), 선택 lookup은 준비한 HashMap의 기대 O(1), 슬롯/TC 이동은 정렬된 머리 index의 이진 탐색이다. N은 표시 원형 행 수, C는 접힌 키 수다. 준비·접힘·대용량 해제를 모두 백그라운드에 두었으므로 1만 행에서 1 ms를 넘는 준비가 포그라운드에 남지 않는다. 이 작업은 release 지연 목표를 측정했다고 주장하지 않는다.
- **공유 원인**: 미배치 원인 줄은 전역·TC별·Sequence별 문자열을 한 번 준비하고 슬롯이 최대 세 문자열을 공유한다. 슬롯마다 모든 gap 원문을 복제하지 않는다.
- **게시**: worker 하나에 새 Analysis를 최신 결과로 합치고, 접힘 요청은 순서대로 보존한다. 결과는 stamp와 catalog 세대, 문서 전환 토큰으로 검증한다. 다음 접힘 상태와 화면의 현재 projection을 분리하여 화면에는 일치하는 묶음을 게시한다.
- **수명**: Workspace를 관찰하고 문서는 weak 참조만 둔다. 전환 때 문서·파생·선택 구독을 해제한다. 공유 선택의 존재 검사가 끝나기 전은 확인 중이며, 사라진 항목을 이웃으로 바꾸지 않는다.
- **접힘**: 처음 모두 펼침. 슬롯 키로 기억하고 같은 문서의 편집 결과에 유지한다. 문서 전환 때 초기화하며 디스크에 저장하지 않는다.
- **커서와 공유 선택**: 이동 키는 로컬 커서만 옮긴다. Enter/클릭이 공유 선택을 보낸다. 외부 선택은 별도로 강조·노출한다. 공유 선택이 그대로인 로컬 접힘은 커서를 이전 공유 선택으로 옮기지 않는다.
- **포커스**: 행별 handle을 만들지 않고 목록 handle 하나를 쓴다. 새 결과로 커서 대상이 없어지면 목록 선택을 비우고 `restore_hidden_focus` 경로로 목록 포커스를 유지한다. FocusRegion 안에서 목록/토글 버튼만 순환한다.

| 키 | 동작 |
|---|---|
| ↑/↓, Home/End, PageUp/PageDown | VirtualList 커서 이동 |
| Enter/클릭 | 현재 결과의 행·슬롯·TC 선택 |
| Alt+Enter | 커서가 있는 카드 접기/펴기 |
| Alt+↑/↓ | 이전/다음 슬롯 |
| Alt+PageUp/PageDown | 이전/다음 TC |
| Tab/Shift+Tab | 목록 ↔ 접기/펴기 버튼 |

모든 바인딩은 HbsSlot/HbsSlotList 문맥에 있고 생성자/render에서 등록하지 않는다. F5/F6/F9/F10/F11 및 셸 Ctrl+Alt 키를 사용하지 않는다.

### 문구 표와 근거

실제 상수 match는 `src/presentation.rs`의 `rule_label`, `reason_label`, `uncertainty_label`이다. Reason의 원문 payload와 모든 직접 Issue 줄 번호를 유지한다.

| 규칙/상태 | 문구 | 근거 |
|---|---|---|
| ActionMaximum | 계획 공유 관측 N ms · Action 최댓값 · 결정 줄 … | Rule::reference(), 문서 03 §1 L14, L19–20 |
| ExpectMaximum | 계획 공유 관측 N ms · Expect-only 최장 · 결정 줄 … | 문서 03 §1 L15 |
| ActionExpectZeroMinimum | 계획 공유 관측 5 ms · 최소 관측(계획 5 ms) | 문서 03 §1 L16 |
| ActionOnlyZero | 계획: 추가 공유 대기 없음(inline 동작은 수행) · zero-cycle | 문서 03 §1 L17, §3 L47 |
| 관측 미확정 | 계획 공유 관측 미확정 — 이유 전부 | 접점6 §4–5, §7 |
| 직접 Wait | 직접 대기 N ms(계획) · 근거 waitTime/WindowTime | 문서 03 §3 L42–46, 접점6 §6 |
| 조건 상한 | 최대 N ms(계획 상한. 조건이 먼저 충족되면 더 짧을 수 있음) | 문서 03 §3 L49, 접점6 §6.1 |
| WindowTime Empty | 빈 값: 0으로 읽음(문서 02 §1) | 문서 02 §1 L20 |
| WindowTime DashAsEmpty | `-`: 빈 값으로 보고 0으로 읽음(가정 HC-148, 연동 미검증) | HC-148 |
| WindowTime Unresolved | WindowTime 읽지 못함: 원래 판독 이유 | 접점6 §5 |
| 목적 | 목적: 정해지지 않음 | 지시서 결정7, ux §10 |

| 미확정 Reason | 문구(변수는 원문 유지) | 근거 |
|---|---|---|
| CatalogUnavailable | 명령 지식 없음 | 접점6 §2·7 |
| CommandMissing | 공급된 명령 지식에 일치하는 명령 없음 | 접점6 §7 |
| AmbiguousCommand | 명령 후보가 여럿: 지식 항목 번호(0부터) … | 접점6 §3·7 |
| ClassificationNotProvided / OtherClassification | 분류 제공 안 됨 / 이 버전이 모르는 분류: … | 접점6 §7 |
| CommandCellUnavailable / CommandCellEmpty | Command 셀을 읽을 수 없음 / Command 셀이 비어 있음 | 접점6 §7 |
| DocumentInput | 원래 Uncertainty의 한국어 이유 | 접점6 §7·8 |
| IdentityUnavailable | TC#/Sequence 소속 미확정: 원래 입력 이유 | 접점6 §4 |
| UnplacedRows | 자리 못 정한 행의 영향(범위); 미배치 원인 줄 참조 | 접점6 §4, 원인 줄 별도 공유 표시 |
| LegacyTimeoutMeaning | legacy Timeout 시간 의미 미정 | HC-147, 접점6 §5 |
| AmbiguousWaitTime / EmptyWaitTime | waitTime 키가 여럿 / 명시 waitTime 값이 비어 있음 | 접점6 §6·7 |
| WaitTimeNotation / WaitTimeOverflow | waitTime 숫자 표기 미확정 / waitTime이 Studio 표현 범위를 넘음 | HC-189 |
| NonPositiveWaitTime | 명시 waitTime이 양수가 아님 | 문서 03 §3 L48 |
| WaitCompositionUnspecified | Wait와 공유 cycle의 합성 미정 | HC-153, 접점6 §6 |
| WaitBehaviorNotProvided | 대기 성격 제공 안 됨: 조건 대기인지 모름 | 접점6 §6.1, 패널 집계로 표시 |
| OtherWaitBehavior | 이 버전이 모르는 대기 성격: … | 접점6 §6.1 |
| ClassificationWaitMismatch | 분류와 대기 성격이 맞지 않음 | 접점6 §6.1 조합 표 |
| DirectWaitHasNoConditionalMaximum | 직접 대기는 별도 사실; 조건 대기 상한 없음 | 접점6 §6.1 |
| MissingConditionalWaitParam / AmbiguousConditionalWaitParam | 조건 대기 키 없음 / 조건 대기 키 후보가 여럿: … | 접점6 §6.1 |
| EmptyConditionalWaitMaximum | 조건 대기 최대값이 비어 있음 | 접점6 §6.1 |
| ConditionalWaitMaximumNotation / Overflow | 조건 대기 최대값의 숫자 표기 미확정 / Studio 표현 범위를 넘음 | HC-214 |
| NonPositiveConditionalWaitMaximum | 조건 대기 최대값이 양수가 아님 | HC-214 |
| ConditionalWaitCycleUnspecified | 조건 대기의 cycle 기여 미정 | 문서 03 §3 L50, 접점6 §6.1 |

Uncertainty는 헤더 불가·깨진 행·CSV 인용 위치/미종료/인용 안 줄바꿈, 혼합 줄끝/단독 CR/공백 행, dash/빈/0/앞자리0/부호/비십진/overflow 번호, WindowTime 표기·legacy, Params 작은따옴표/인용문법/둘레공백/빈 쌍/중복키/대소문자/쌍 형식을 서로 다른 문구로 보존한다. 표의 근거는 접점6 §7–8과 hbs_doc 공개 Uncertainty이며, 숫자나 빈 기본값으로 바꾸지 않는다.

## gate 출력

검증은 저장소 gate 하나로 수행했다. 지시서의 `-j 2`와 gate에 고정된 `-j 4`가 달라, 커밋하지 않는 `target/t077/gate-j2.ps1`에서 cargo 호출의 병렬 인자만 2로 낮췄다. gate 소스, 검사 옵션, 단계와 경로 판정은 변경하지 않았다.

실행:
```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\t077\gate-j2.ps1 -Brief D:\hbstudio-wt\coord\tasks\T077-slot-view\brief.md
```

최종 실패 부분과 마지막 출력 원문:
```text
failures:

---- close::tests::discard_reports_save_failure_completed_while_confirmation_is_open stdout ----

thread 'close::tests::discard_reports_save_failure_completed_while_confirmation_is_open' (68652) panicked at crates\hbstudio\src\close\tests.rs:163:13:
save never entered saving
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files stdout ----

thread 'close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files' (32988) panicked at crates\hbstudio\src\close\tests.rs:163:13:
save never entered saving

---- close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement stdout ----

thread 'close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement' (70288) panicked at crates\hbstudio\src\close\tests.rs:163:13:
save never entered saving

---- close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save stdout ----

thread 'close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save' (68540) panicked at crates\hbstudio\src\close\tests.rs:163:13:
save never entered saving


failures:
    close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement
    close::tests::discard_reports_save_failure_completed_while_confirmation_is_open
    close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files
    close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save

test result: FAILED. 17 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
[gate] FAIL [tests]: cargo failed (exit 101)
[T077] gate elapsed seconds: 245.580
```

초기 검증 중 수정한 실패:
- 새 모듈 컴파일의 GPUI 인자/대여 오류를 고쳤다.
- 첫 슬롯 시험은 19개 중 18개 통과. 빈 Sequence의 기대 문구를 hbs_doc의 실제 계약 `Input::Unresolved(EmptyIdentity)`에 맞게 고쳤다. 빈 번호를 슬롯 번호로 받아들이는 동작은 추가하지 않았다.
- 첫 전체 gate는 슬롯을 원문 앞에 등록한 조립 순서 때문에 기존 종료 확인 시험 13개에서 원문 버튼의 debug_bounds가 None이었다. 등록 순서를 원문 → 슬롯으로 고쳤으며 기존 시험을 수정하지 않았다. 이후 17개 통과·4개 실패는 아래 별도 차단 원인이다.
- gate 호출 보조 스크립트의 PowerShell script scope 문제로 첫 시도는 format 단계에서 실제 cargo 호출 전에 실패했다. 보조 변수 scope를 고친 뒤 전 gate를 실행했다.

```text
test result: FAILED. 8 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
[gate] FAIL [tests]: cargo failed (exit 101)
[T077] gate elapsed seconds: 279.195
[gate] FAIL [format]: The variable '$script:TaskCargoPath' cannot be retrieved because it has not been set.
```

## 접점

기존 접점 변경·제안 없음. 종료 시험의 전이 관측 보완은 매니저에게 요청했다. 조립 표면은 `create(workspace, appearance, window, cx)`, `install_keymap(cx)`다. frame은 제출 문구 관측이며 OS 화면 읽기가 아니다.

M2-C는 원형 Row의 명령·Params·WindowTime·Description 칸과 고정 높이 투영을 확장할 수 있다. Params 쌍별 보조 행을 같은 projection에 넣고 편집은 OpenDocument의 revision 연결 명령으로 보내면 된다. 입력창 제거 때 목록으로 포커스를 되돌리는 자리는 panel의 apply 경로다. 이번에는 편집 입력창과 슬롯 명령을 만들지 않았다.

## 지시서와 다른 점, 남은 것

- gate의 병렬 인자 조정은 위와 같다. 허용 범위 밖 변경은 없다. 수용기준16의 기존 hbstudio 시험 및 19의 gate 통과는 미충족이다.
- 조건 대기는 공급 `wait_behavior=Conditional`인 모든 행에 표시한다. hbs_plan 접점 §6.1에서 Wait는 직접 대기 분류라 Wait+Conditional은 불일치이며, Action/Expect/미분류+Conditional에 정상 상한이 있을 수 있다. 지시서 결정8의 “조건 대기인 행”을 이 기존 계약대로 표시했다.
- 실행 파일에는 명령 지식 공급이 없고, 등록 시 기본 UiAppearance를 넘긴다. 설정 테마·글꼴 연결은 조립 2차다.
- 실제 Windows 화면·글꼴 fallback·높은 DPI·스크롤 느낌은 확인하지 않았다. 앱 실행·데스크톱 입력 합성·창/화면 읽기는 하지 않았다.
- release 성능 목표 수치는 이번에 측정하지 않았다. 준비와 접힘의 백그라운드 배치, 가시 행 생성 상한을 검사했다.

### 사용자 확인 필요 점검표 (10분)

실행 명령(사용자가 이 worktree에서 실행):
```powershell
. .\ops\env.ps1; cargo run --locked -j 2 -p hbstudio
```

1. 파일 열기 메뉴로 가짜 CSV를 열고 중앙 “슬롯” 탭으로 이동한다(1분).
2. TC/Sequence 순서, 각 행의 네 칸, 미배치 행의 원문·이유를 확인한다(1분).
3. 슬롯 또는 그 행을 고르고 접기/펴기 버튼과 Alt+Enter를 사용한다. 접힌 카드에 목적 미정·Sequence·관측·네 분류 수가 남는지 본다(1분).
4. ↑/↓, Home/End, PageUp/PageDown, Alt+↑/↓, Alt+PageUp/PageDown으로 이동하고 Enter로 선택한다. Tab으로 버튼과 목록을 왕복한다(1분).
5. 원문 탭에서 행을 선택한 뒤 슬롯 탭으로 돌아와 강조를 확인한다. 접힌 행이면 카드가 강조되고 자동으로 펼쳐지지 않는지 본다. 슬롯의 행을 선택한 뒤 원문 탭도 확인한다(2분).
6. 긴 한글·인용·공백 값을 가진 셀에 포인터를 올려 잘림과 전체 툴팁을 확인한다. 큰 파일에서 막대를 끌고 창 크기를 바꾸며 높은 DPI의 가독성과 끊김을 본다(3분).
7. 현재 실행 파일은 명령 지식이 없어 분류·대표 시간이 “명령 지식 없음”으로 미확정임을 확인한다. 시험의 가짜 catalog는 제품에서 공급하지 않는다. 설정의 테마·글꼴도 조립 2차 전에는 이 패널에 연결되지 않는 점을 확인한다(1분).

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

workspace member에 hbs_view_slot 한 줄, hbstudio의 일반 의존에 hbs_view_slot 한 항목을 추가했다. lock은 새 패키지의 로컬 의존 목록과 hbstudio 연결만 13줄 추가되었다. 외부 패키지/버전 변화 없음.

```text
hbs_view_slot v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_slot)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_plan v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_plan)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

GPUI 공개 API 기준: zed-industries/zed `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, crates/gpui, Apache-2.0. 저장소 hbs_ui/diagram/source의 공개 API·관찰·시험 패턴을 참고했고 GPUI 구현 및 GPL 소스를 복사하지 않았다. 새 패키지 NOTICE.md에 기록했다. 기존 키트의 아이콘·테마 고지는 그 패키지에 있다.

## "연동 미검증"으로 둔 가정

새 hilbench 계약 가정 제안 없음. 기존 계획의 판독·분류·관측 가정 HC-146–154, HC-187–191 및 조건 대기 HC-213/214에 기대는 표시를 연동 미검증으로 둔다. dash는 HC-148을 그 행에 명시한다. 실제 hilbench·HW 동작을 시험하지 않았다. 목적은 정해지지 않은 값으로 남겼다.

## 매니저에게 요청

지시서 결정2의 “hbstudio에서 바꾸는 것 … 그 밖은 없다”, 수용기준16의 “패널 등록 한 줄과 키 등록 함수 호출 한 줄뿐”에 대한 예외로 `crates/hbstudio/src/close/tests.rs`의 실행 순서 제어 보완을 허용하는 수정 전달이 필요하다. 제품 저장 동작을 바꾸자는 요청은 아니다. GPUI dispatcher에 foreground-only 제어가 없어, 결정적으로 저장을 멈추는 시험용 장치 또는 시나리오 재설계를 별도 범위로 정해야 한다. 필요하면 모델의 시험 지원 접점도 그 지시서에서 허용해야 한다.

실패 시험:
- `save_all_sends_once_per_dirty_document_and_reuses_inflight_save`
- `discard_waits_for_inflight_save_and_does_not_leave_temporary_files`
- `discard_reports_inflight_failure_before_closing_on_acknowledgement`
- `discard_reports_save_failure_completed_while_confirmation_is_open`

네 시험 모두 `until_saving`의 “save never entered saving”에서 실패한다. helper는 `TestDispatcher::new(0)`의 한 tick 사이에 `snapshot.saving=true`가 반드시 나타난다고 전제한다. 그러나 `hbs_project/src/service.rs`의 publication 작업은 준비된 게시를 while 루프로 연속 처리하고, Saving/Saved가 함께 준비되면 그 tick 뒤의 최신 snapshot은 이미 saving=false다. 모델 문서 §10.2·§10.7은 알림 합침 및 최신 snapshot과 과거 이벤트의 차이를 명시한다. 기존 close/tests.rs의 다른 전이 시험에도 이벤트 게시 순서로 관측해야 한다는 주석이 있다.

비교 실행은 현재 main.rs를 target에 보관한 뒤 조립부만 기준 커밋 내용으로 잠깐 되돌려 `cargo test --locked -j 2 -p hbstudio close::tests:: -- --test-threads=1`로 진행했고, finally에서 최종 소스를 복원했다. 이 경우 16개 종료 시험이 모두 통과(6.96초, 빌드 11.57초)했다. 새 패널을 켠 실행에서는 위 네 시험이 실패한다. seed를 바꾸거나 불필요한 yield/작업을 넣어 제품 실행 순서를 시험에 맞추지 않았다.

실패한 종료 시험이 보존한 가짜 파일 폴더는 이 worktree의 target/t073-close-* 아래에 남는다. 성공한 새 슬롯 시험의 자기 폴더는 삭제됐다. 제품 실행 파일과 실제 AI·hilbench를 띄우지 않았고 툴체인 설치·삭제도 하지 않았다.

조립 2차의 명령 지식 공급·창 UiAppearance 연결과 실제 화면 점검도 남아 있다.

## 사용자 지시

> [dev-b] T077 r1: D:\hbstudio-wt\coord\tasks\T077-slot-view\brief.md를 읽고 수행

