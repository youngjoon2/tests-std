# T077 r2 보고
- Instruction-Rev: 12
- task: T077-slot-view | round: 2 | status: done
- branch: task/T077-slot-view | commit: 3f0b1ca41846c30da7d11a3b15cd892927d04b61 | gate: PASS
- rebase: main@ba6351cc809b921c05d0010b41dc5afcdf865e8e
- r1 이전: da319ef6124023ffe440db9516e2e2c81fe4badf → rebase 뒤 c9375664a710df98ad0aacaa75d598ba8cf9878f

## 변경 요약

r1의 슬롯 패널을 지정한 기준 위로 옮겼고, 저장 중 스냅샷을 tick 뒤에 찾던 닫기 시험 넷을 저장 사건 콜백에서 전이를 실행하는 시험으로 고쳤다. 슬롯 제품 구현과 저장 제품 구현, 모델 공개 표면은 바꾸지 않았다. `Cargo.toml`의 rebase 충돌은 기준의 `hbs_view_knowledge`와 이번 `hbs_view_slot` member를 모두 유지해 해결했다. `Cargo.lock`은 자동 병합됐고 새 기준 대비 기존 T077의 로컬 연결 13줄만 추가됐다.

fix-r2가 허용한 `crates/hbstudio/src/close/tests.rs`만 r2에서 수정했다. 닫기 시험 16개 통과. 네 시험에 대응하는 결함 변이 넷과 추가 M19, 총 다섯 변이는 모두 해당 시험에서 실패했다. 각 변이 뒤 제품 소스의 원래 바이트를 복원했다. 최종 gate: 전체 918개 통과, 실패 0개, 무시 0개. 형식·clippy·의존성·경로 검사도 PASS.

## 수용 기준별 근거

| 기준 | 시험·검증 근거 |
|---|---|
| 1 의존 경계 | 승인된 일반 의존 6개. 아래 dependency tree와 최종 gate의 구조·의존 검사 |
| 2 모듈 경계 | 다른 뷰·IO 계층 의존 없음, 모델 변경 없음. 슬롯 제품 코드에 파일·프로세스 호출 없음. diff와 gate 경로 검사 |
| 3 순서·미배치 | `known_cards_use_numeric_order_and_all_children_keep_file_order`, `gaps_preserve_original_rows_and_mark_the_correct_scope` |
| 4 네 규칙 | `four_observation_rules_and_all_tied_winners_are_explicit`: Action 300 ms, Expect-only, 최소 5 ms, zero-cycle 및 동률 행 |
| 5 접힌 카드 | `collapsed_counts_do_not_merge_wait_and_unknown_into_action`: 목적 미정·각 분류 수·미확정 관측 |
| 6 원문 칸 | `raw_cells_keep_spaces_quotes_and_distinct_params_states`, `exact_cells_reach_paint_and_long_description_uses_the_kit_tooltip` |
| 7 대기 | `direct_wait_and_shared_cycle_remain_separate_plan_text`, `conditional_maximum_is_a_supplied_upper_bound_with_missing_reason`, `documented_context_example_keeps_minimum_and_direct_wait` |
| 8 출처·지식 | 시간 문구 시험과 `missing_and_supplied_empty_catalog_have_distinct_painted_status`, `unavailable_and_empty_catalog_have_distinct_header_text` |
| 9 결과의 때 | `first_preparation_and_edit_catalog_staleness_never_send_old_selection`: 계산 중·낡음·옛 선택 차단·catalog 세대 |
| 10 공유 선택 | `keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings`, `folded_external_row_is_revealed_without_expanding_and_missing_has_no_highlight` |
| 11 접힘 유지 | `collapse_keeps_the_slot_key_across_edit_and_reopens_only_its_rows`, `fold_projection_changes_only_the_selected_card` |
| 12 가상화 | `ten_thousand_rows_bound_drawing_in_expanded_and_collapsed_projections`: 데이터 1만 행, 펼침 20,001/접힘 10,001 표시 항목, 처음·중간·끝에서 생성 행 <40 및 paint+4 이하 |
| 13 준비 비용 | 준비 O(N log N + 원문·문구 크기), projection O(N log(C+1)). 준비·접힘·큰 결과 해제는 백그라운드. 아래 설계 설명 |
| 14 막대 | 위 1만 행 시험에서 `VirtualList::scrollbar_frame` 존재 단정 |
| 15 키·포커스 | 키/포인터 시험의 Enter·이동·접힘·TC/슬롯 이동·Tab 왕복. `local_card_cursor_survives_fold_without_revealing_unchanged_shared_selection` |
| 16 조립·회귀 | 패널/키 등록·의존 연결과 fix-r2가 허용한 닫기 시험만 변경. `workspace_switches_documents_and_close_releases_the_previous_entity`, `reload_does_not_rebind_a_local_row_cursor_to_a_new_editor`. 닫기 시험 넷의 수정·변이 결과는 아래. 전체 결과 PASS |
| 17 사용자 점검 | 아래 10분 점검표 |
| 18 수·시간·출처 | 슬롯 20개(순수 10 + GPUI 10), 닫기 16개. 아래 시간·변이·전체 gate 기록과 출처 고지 |
| 19 gate·경로 | PASS. `-ChangeBase ba6351cc809b921c05d0010b41dc5afcdf865e8e` 기준 검사. 14개 변경 경로가 모두 허용 범위임을 gate가 확인했다 |

## 설계 결정과 이유

### 저장 전이 시험의 수정

- 사건은 기존 `DocumentEvent(Arc<OperationReceipt>)`의 `OperationResult::Saving`, `Saved`, `Rejected`다(접점 2 §10.2·§10.7). `until_saving`의 tick 반복을 삭제했다. `at_save_start`는 Saving 콜백 안에서 닫기 전이를 동기로 실행하고 그 뒤 Saved 순서를 기록한다. 각 문서의 최종 기록은 정확히 `[Saving, Saved]`여야 한다. 두 번째 Saving 또는 Rejected는 즉시 실패한다.
- 최신 스냅샷이 과거 사건과 같다는 일반 계약을 만들지 않았다. 이 시험의 Saving 콜백에서 `snapshot.saving`을 **시나리오 사전조건으로 단정**해, 실제로 완료된 저장을 진행 중인 것처럼 시험하는 허점을 막았다. 이후 콜백 안에서 `Waiting.pending`에 문서가 들어 있는지 확인한다. GPUI의 현재 사건 flush 지점을 이용하지만 그 지점이 바뀌어 진행 중 시나리오가 성립하지 않으면 시험도 실패한다.
- 앞의 세 시험은 `CloseGuard::request/answer` 전이를 직접 실행한다. 실제 native close·사용자 답의 배선은 기존 다른 닫기 시험들이 검증한다. 가짜 프롬프트 기록기는 기존 `PromptProbe`를 강한 참조로 유지한다. 원 확인 프롬프트가 교체되면서 sender가 해제되고 뒤늦은 취소 답이 한 번 더 처리되는 일을 막기 위해서다. 결과 안내의 확인은 실제 `PromptResponse` 사건으로 한다.
- 확인 대화 중 끝난 실패 시험은 Saving 때 request만 실행한다. Saved 실패 이후 실제 `PromptResponse`로 버리기를 고른다. 확인 대화가 하나만 유지됐는지, 실패 안내가 새로 생기는지, 확인 전 quit=0과 확인 후 quit=1인지 단정한다.
- 첫 문서 진행 중 저장과 두 번째 미저장 문서의 저장을 문서별로 각각 한 번씩 확인한다. 디스크 바이트·외부 변경 원문 보존·임시 파일 없음은 유지했다. seed·sleep·yield·제품 작업 추가·모델 시험 지원은 쓰지 않았다.

### 결함 변이

모든 변이는 `close.rs`에 한 개씩만 임시 적용하고 `finally`에서 원본 바이트로 복원했다. 명령은 `cargo test --locked -j 2 -p hbstudio close::tests::<시험 이름> -- --exact --nocapture`다. 실패가 기대 결과이며, 최종 소스에는 변이가 없다.

| 변이 | 변경한 실패 동작 | 대상 시험 | 실제로 잡은 단정 | 실행 전체 시간 |
|---|---|---|---|---|
| M14 | 이미 저장 중인 문서에 Save 재전송 | `save_all_sends_once_per_dirty_document_and_reuses_inflight_save` | `duplicate save start` | 12.070초 |
| M_WAIT | 버리기에서 pending 저장 대기를 생략 | `discard_waits_for_inflight_save_and_does_not_leave_temporary_files` | Saving 콜백의 `Waiting.pending` 단정 | 8.638초 |
| M12b | 대기 중 끝난 실패의 안내 본문 유실 | `discard_reports_inflight_failure_before_closing_on_acknowledgement` | 확인 전 `!f.closed()` | 11.812초 |
| M12a | 확인 대화 중 끝난 실패의 수집을 버림 | `discard_reports_save_failure_completed_while_confirmation_is_open` | `the save failure needs acknowledgement first` | 8.502초 |
| M19 | 버리기를 고를 때 이미 모은 실패를 버림 | 위와 같음 | 같은 확인 전 닫힘 단정 | 11.875초 |

각 변이는 exit=101, 시험 0 통과/1 실패였다. 테스트 본체 시간은 차례로 0.79/0.36/0.36/0.39/0.42초다. M12a·M19는 T073 리뷰에서 사용한 실패 방식과 같다. 변이 원문·실패 부분은 아래 gate 출력 뒤에 기록했다.

### 슬롯 설계 (r1 유지)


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

검증 명령:
```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T077-slot-view\brief.md -ChangeBase ba6351cc809b921c05d0010b41dc5afcdf865e8e
```

`tools/gate.ps1`을 수정 없이 실행했다. gate 내부 cargo는 원래의 `-j 4`이며 r1의 병렬 인자 wrapper를 쓰지 않았다. gate 밖의 직접 cargo 시험·tree는 `-j 2` 또는 빌드하지 않는 조회다. 시험 실행은 GPUI TestPlatform이고 실제 창·입력·화면 관찰을 쓰지 않았다.

- 최종 gate 전체 시간: 325.907초.
- 최종 gate: 전체 시험 918개 통과, 실패 0개, 무시 0개. 103개 result 요약(0개 시험 suite 포함)의 시험 시간 합은 206.34초다. 병렬 실행의 벽시계 시간과 다르다.
- 슬롯 시험: 순수 10개 + GPUI 10개 = 20개 통과, 0.58초.
- hbstudio 단위 시험: 21개 통과, 1.40초. 별도 region_focus 통합 시험도 최종 gate에 포함됐다.
- 직접 실행한 닫기 시험: 16개 통과, 6.85초(빌드 9.08초), `--test-threads=1`.
- gate의 clippy 완료 시간 19.41초, 시험 빌드 완료 시간 45.82초.
- 변이 시험은 위 표의 5회 모두 대상 시험 1개가 기대대로 실패했다. 최종 gate는 복원한 제품 코드로 실행했다.

마지막 요약부 원문:
```text
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_settings

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_slot

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_source

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 20 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-7255e8ffb4494995832956af6fa34352.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 14 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
[T077 r2] gate elapsed seconds: 325.907
```

변이 실행 요약 원문:
```text
M14 exit=101 seconds=12.070 test=save_all_sends_once_per_dirty_document_and_reuses_inflight_save
M_WAIT exit=101 seconds=8.638 test=discard_waits_for_inflight_save_and_does_not_leave_temporary_files
M12b exit=101 seconds=11.812 test=discard_reports_inflight_failure_before_closing_on_acknowledgement
M12a exit=101 seconds=8.502 test=discard_reports_save_failure_completed_while_confirmation_is_open
M19 exit=101 seconds=11.875 test=discard_reports_save_failure_completed_while_confirmation_is_open
```

변이 실패 부분 원문:
```text
M14
thread 'close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save' (73368) panicked at crates\hbstu
dio\src\close\tests.rs:171:25:
duplicate save start
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save ... FAILED

failures:

failures:
    close::tests::save_all_sends_once_per_dirty_document_and_reuses_inflight_save

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.79s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
M_WAIT
thread 'close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files' (78156) panicked at crates\hb
studio\src\close\tests.rs:393:13:
assertion failed: matches!(&guard.phase, Phase::Waiting(closing) if !closing.save &&
    closing.pending.contains(&document.entity_id()))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files ... FAILED

failures:

failures:
    close::tests::discard_waits_for_inflight_save_and_does_not_leave_temporary_files

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.36s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
M12b
thread 'close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement' (76268) panicked at crates\hb
studio\src\close\tests.rs:467:5:
assertion failed: !f.closed()
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement ... FAILED

failures:

failures:
    close::tests::discard_reports_inflight_failure_before_closing_on_acknowledgement

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.36s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
M12a
thread 'close::tests::discard_reports_save_failure_completed_while_confirmation_is_open' (73844) panicked at crates\hbs
tudio\src\close\tests.rs:518:5:
the save failure needs acknowledgement first
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test close::tests::discard_reports_save_failure_completed_while_confirmation_is_open ... FAILED

failures:

failures:
    close::tests::discard_reports_save_failure_completed_while_confirmation_is_open

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.39s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
M19
thread 'close::tests::discard_reports_save_failure_completed_while_confirmation_is_open' (56348) panicked at crates\hbs
tudio\src\close\tests.rs:518:5:
the save failure needs acknowledgement first
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test close::tests::discard_reports_save_failure_completed_while_confirmation_is_open ... FAILED

failures:

failures:
    close::tests::discard_reports_save_failure_completed_while_confirmation_is_open

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.42s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
```

## 접점

기존 공개 접점 변경·제안 없음. 모델에 시험 장치나 공개 API를 더하지 않았다. 슬롯 조립 표면은 `create(workspace, appearance, window, cx)`, `install_keymap(cx)`로 유지한다. M2-C가 편집을 얹을 자리는 README와 위 설계 설명에 적었다.

## 지시서와 다른 점, 남은 것

- fix-r2가 허용한 시험 파일 변경 외에 r2 범위를 넓히지 않았다. 제품 저장 코드와 실행 순서는 그대로다.
- 조건 대기는 공급 `wait_behavior=Conditional`인 모든 행에 표시한다. hbs_plan 접점 §6.1에서 Wait는 직접 대기 분류라 Wait+Conditional은 불일치이며, Action/Expect/미분류+Conditional에 정상 상한이 있을 수 있다. 지시서 결정8의 “조건 대기인 행”을 이 기존 계약대로 표시했다. fix-r2 결정5대로 유지했다.
- 새 기준에 명령 지식 공급 모델과 상태 뷰는 있지만, 실행 파일에서 이 공급을 잇는 조립은 여전히 조립 2차다. 등록 시 기본 UiAppearance를 넘겨 설정 테마·글꼴도 이 패널에 아직 닿지 않는다.
- 실제 Windows 화면·한글 글꼴 fallback·높은 DPI·스크롤 느낌은 사용자 확인 필요다. release 성능 목표 수치는 측정하지 않았다. 백그라운드 배치와 가시 행 생성 상한을 시험했다.
- 실패한 변이 시험의 가짜 파일은 worktree의 `target/t073-close-*` 아래에 남았다. 도구 실행 기록·변이 스크립트는 `target/t077` 아래에 두었다. 툴체인 설치·삭제, 실제 AI·hilbench 실행은 하지 않았다.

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


r2는 추가 의존성이나 lock 변경이 없다. 닫기 시험의 사건 처리·프롬프트 sender 수명을 확인하려고 같은 GPUI 고정 커밋의 `app.rs`, `window/prompts.rs`, TestPlatform 구현을 읽었다. Apache-2.0인 gpui만 참고했으며 외부 구현 코드를 옮기지 않았다.

## "연동 미검증"으로 둔 가정


새 hilbench 계약 가정 제안 없음. 기존 계획의 판독·분류·관측 가정 HC-146–154, HC-187–191 및 조건 대기 HC-213/214에 기대는 표시를 연동 미검증으로 둔다. dash는 HC-148을 그 행에 명시한다. 실제 hilbench·HW 동작을 시험하지 않았다. 목적은 정해지지 않은 값으로 남겼다.


## 매니저에게 요청

없음. r1의 저장 시험 막힘은 fix-r2의 허용 범위에서 해소했다. 명령 지식·모양 객체의 조립 2차와 실제 화면 사용자 점검은 기존 후속 범위로 남는다.

## 사용자 지시

> [dev-b] T077 r2: D:\hbstudio-wt\coord\tasks\T077-slot-view\fix-r2.md를 읽고 수행

