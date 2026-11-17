# T075 r2 보고
- Instruction-Rev: 12
- task: T075-slot-edits | round: 2 | status: done
- branch: task/T075-slot-edits | commit: c29d767b08426d8cec12c2b63cf1e76a1a39228f | gate: PASS

## 변경 요약

형식에 중립인 슬롯 명령, 백그라운드 미리보기, 현재 미리보기의 한 이력 단계 반영을 구현했다. `slots::SlotCommand`가 행 칸·Params 쌍·슬롯 창·행 추가/삭제/복제/순서·번호·슬롯/TC 복제/삭제·새 슬롯/TC를 받는다. 화면은 `hbs_doc::Edit`을 만들거나 받지 않는다.

`OpenDocument`에 `request_slot_preview`, `slot_preview`, `slot_preview_freshness`, `apply_slot_preview`를 더했다. 실제 반영은 T061의 기존 Worker 큐와 Editor 하나를 사용한다. 기존 DocumentCommand·Operation·Workspace의 공개 서명은 바꾸지 않았다.

접점 2 문서 14절에 명령·원천별 옮기기 표, 호출 순서, 현재/낡음, 거절, 새 ID의 한계와 비용을 추가했다. 이전 1~13절은 그대로다. 새 파일 IO·의존성·설정·환경 변수·실행기는 없다.

## 수용 기준별 근거

새 모델 수용 시험은 `crates/hbs_project/src/service/tests/slot_commands.rs`, 줄바꿈 내부 단위 시험은 `src/slots.rs::tests`다. 아래 이름은 이 두 위치를 기준으로 한다.

| 기준 | 근거 |
|---|---|
| 1 | `every_slot_command_preserves_local_bytes_ids_and_one_history_step`: 23개 명령 사례의 손으로 쓴 전체 기대 바이트, 미리보기 중 원문·stamp 불변, 삽입/삭제 목록, 기존·신규 ID, 한 번 undo와 이력 없음 단정. BOM·CRLF/LF 혼합·주석·빈 줄·끝 줄바꿈 없음·떨어진 슬롯/TC 행을 포함한다. `duplication_at_unterminated_eof_preserves_original_spelling_and_undo`는 EOF 복제의 인용·Params·줄바꿈과 undo를 추가 검증한다. |
| 2 | `window_preview_lists_exact_cells_and_noop_keeps_revision_and_redo`: 문서 03 §1 L19~22의 100·300·1000→500 세 셀, 300 재사용 행 제외, 모두 같은 값의 changed=false·revision 유지·redo 유지. |
| 3 | `reordering_and_renumbering_the_same_action_have_different_previews`: 같은 Action의 순서 변경은 셀 변경 없음·이동 목록·한 슬롯의 Action 순서, 번호 변경은 Sequence 셀·두 슬롯 소속으로 구분. |
| 4 | 23사례 표의 `01`·빈 번호, `newline_neighbors_explicit_choice_and_missing_choice_are_observable`의 명시 LF/CRLF·선택 필요·먼 헤더 줄바꿈 비사용, `separator_uses_following_physical_line_when_there_is_no_preceding_line`의 뒤 물리 줄 우선. 표의 삽입은 앞 물리 줄을 명시 선택보다 우선한다. |
| 5 | `boundary_errors_and_invalid_targets_leave_source_and_history_untouched`: 인용 안 줄바꿈의 UnresolvedRowBoundary와 존재하지 않는 슬롯/TC, 슬롯 밖 행 거절. 원인 값·원문·stamp·이력 불변. |
| 6 | `five_impact_kinds_keep_plan_facts_and_uncertainty_without_promotion`: 다섯 편집의 결과·관련 행/슬롯·전후 시간/순서/Wait/자원 링크·notice 단정. Expect 이동은 EvidenceRangeNotModeled만 든 Undetermined다. `context_duplication_keeps_undetermined_definition_candidates`는 context 순서 미확정도 보존한다. `absent_knowledge_keeps_cells_but_preserves_unavailable_reason`는 지식 미제공 이유와 동일 셀 목록, 공급 후 300→400 공유 시간을 검증한다. |
| 7 | `queued_edit_rejects_preview_at_worker_stamp_check_without_touching_history`, `latest_request_wins_and_catalog_generation_invalidates_without_retargeting`, `changing_document_and_catalog_during_calculation_keeps_result_stale`: oneshot과 창 없는 gpui 실행기로 큐 앞 편집·계산 중 새 요청·문서/지식 변경·동일/새 catalog Arc·낡은 입력 자체를 재현한다. sleep 없음. `inserted_preview_ids_are_not_used_as_live_edit_coordinates_and_accept_is_once`는 실제/미리보기 새 ID 차이와 중복 제출 거절을 검증한다. |
| 8 | 번역·준비는 `src/slots.rs::prepare/translate`, 시작은 `src/service/slots.rs::start_slot_preview`의 background_executor다. 포그라운드는 Arc·토큰 복사와 상태 교체·큐 전송·알림만 한다. 교체한 큰 입력/결과도 백그라운드에서 해제한다. 1만 행 시간은 아래 기록. |
| 9 | 23사례의 공개 SlotCommand와 OpenDocument 메서드만으로 모든 편집을 요청한다. 반영 후 undo는 기존 DocumentCommand를 사용한다. 소비자 fixture: `fixtures/slot_edits.rs`. |
| 10 | `docs/interfaces/hbs_project.md` 14.1~14.5: 명령/원천 표, 묶임/대신하기, 결과/이유, 반영/거절, 비용, 금지 추론, M2-C 사용 순서와 공개 호출 예제. |
| 11 | 기존 T061·T064·T065·T074 표면은 유지하고 전체 workspace gate로 기존 시험까지 검증. |
| 12 | gate 결과·시험 수·시간은 아래. 변경은 crates/hbs_project/**와 docs/interfaces/hbs_project.md뿐이며 새 기준 대비 Cargo.toml/Cargo.lock 변경 없음. |

## 설계 결정과 이유

### 결정 B1: 정확한 행 바로 뒤

슬롯 끝·행 복제·슬롯/TC 복제는 `RowPosition::After`다. 주석·빈 줄을 넘기지 않는다. 마지막 원본 행 After를 고정하고 그룹 복제의 InsertRow를 역순으로 준비하면 결과는 원래 파일 순서다. 좌표는 원래 행 ID뿐이므로 미리보기 Editor가 발급한 새 ID를 실제 Editor에 재사용하지 않는다. TC의 떨어진 행은 test_cases()의 슬롯 목록을 합친 뒤 물리 줄 순서로 정렬한다.

행 칸·Params는 해당 셀 편집, 슬롯 창과 번호는 해당 행의 SetCell 묶음, 삭제는 DeleteRow 묶음이다. 줄 이동은 번호를 바꾸지 않는다. 줄바꿈은 삽입 경계의 앞 물리 줄 → 뒤 물리 줄 → 명시 선택이며 헤더·주석·빈 줄도 물리 줄에 포함한다. 단독 CR은 원래 거절로 남기고 다른 후보로 대체하지 않는다. 기존 EOF와 복제·이동의 줄바꿈 정책은 접점 1 그대로다.

### 결정 B2: 계획의 영향 그대로

`EditSession`으로 문서 복사본에서 전후 계획을 계산하고 `compare_edits` 결과를 그대로 소유한다. 별도 해석·명령 이름 추론·Changed 승격은 없다. Expect 이동은 미확정 이유와 EvidenceScopeChanges, 양쪽 슬롯을 함께 반환한다. 관련 행에는 편집 행 외에도 공유 Action 순서/관측 사실을 뒷받침하는 행이 포함된다(접점 6 §11).

### 미리보기·반영의 수명

문서 stamp와 기존 DerivedModel의 CatalogGeneration을 그대로 쓴다. 한 계산과 최신 대기 입력 하나만 두며 뒤 요청이 앞 요청을 대신한다. 계산 중 문서/지식 변경은 원래 입력에 묶인 낡은 결과로 드러나고 자동으로 좌표를 재해석하지 않는다.

반영 호출 시 최신 ID·Ready·stamp·세대를 검사한다. 성공적으로 제출하면 Submitted이며, 실제 성공 여부는 기존 Operation receipt다. 세대와 최신 요청의 수락 시점은 제출 호출이다. 그 뒤 새 요청이나 지식 공급이 이미 제출한 편집을 철회하지 않는다. Worker는 큐 앞의 편집이 끝난 뒤 stamp를 다시 검사하고 준비된 묶음을 한 번 적용한다. 무변경은 revision·undo·redo를 유지한다.

포그라운드에서 큰 edits 벡터를 복제하지 않도록 내부 큐는 준비된 결과의 Arc를 전달한다. 큐·Editor·이력은 늘 하나이며 본 Editor에 미리보기 편집/undo를 하지 않는다. 준비 실패에는 SlotError, 실제 반영 실패에는 기존 ServiceError가 있다. 다른 편집이나 원문 치환으로 재시도하지 않는다.

### 원천별 표와 M2-C 순서

| 묶음 | CSV | 형식 원천의 뜻 (F3 예정) |
|---|---|---|
| 행 값·Params | 해당 셀·쌍 | 형식의 대응 행 한 줄 |
| 슬롯 창 | 모든 해당 WindowTime, 같은 값 제외 | slot의 window 하나, 행의 자기 @ 유지 |
| 행 추가/삭제/복제/순서 | Insert/Delete/Duplicate/MoveRow | 형식 행의 추가/삭제/복제/이동 |
| 번호 | 대상 행들의 TC/Sequence 셀, 위치 유지 | tc·slot 번호 글자/소속 |
| 슬롯/TC 복제·삭제 | 떨어진 모든 행, 파일 순서 유지 | 해당 형식 묶음 |
| 새 슬롯/TC | 지정 번호와 나머지 빈 네 칸인 행 하나 | 해당 묶음과 빈 행 |

M2-C: 현재 stamp·대상 읽기 → 슬롯 명령 요청 → 계산 중/실패/낡음 표시 → 셀·행 변화와 다섯 영향 표시 → 그 ID 반영 → Operation receipt 확인 → 거절 뒤 새 입력으로 미리보기 요청. 형식 구현이나 UI 구현은 이번 범위 밖이다.

### 비용과 측정

행 위치는 기존 RowId 색인과 물리 줄 인덱스로 O(1), 슬롯 내부 목적지 확인은 해당 슬롯 K행 순회다. TC는 해당 행 정렬 O(K log K). 전체 문서를 다시 해석해 대상을 찾지 않는다. 전체 미리보기는 문서 복사, 편집, 계획 두 번, 영향과 변경 목록 계산이다. hbs_doc의 현재 실제 Edit마다 전체 문서를 재해석하는 비용이 있으므로 큰 슬롯의 K개 Edit 비용을 숨기지 않았다(접점 1 §6.3). 1만 행의 모든 행 변경을 빠르다고 주장하지 않는다.

`ten_thousand_row_preview_measurement_without_timing_assertion`: Windows 11, Rust 1.98.1 MSVC, debug 시험, 가짜 1만 행·1만 슬롯에서 한 슬롯의 한 행 WindowTime 100→400. 파일 열기 완료 뒤 공개 요청부터 Ready 게시까지 **766,462µs (766.462ms)**를 측정했다. 두 계획·번역·편집·변경 목록과 gpui 게시를 포함하며 파일 열기는 제외한다. 입력·출력 행 수와 원문 불변만 단정하고 시간은 단정하지 않는다.

### rebase와 r1 재현 시험

- rebase 전 r1: `906238a5b452b6e5fbc9c0cd4ad0ec621b6151d9`.
- 지정 기준: `93c83413f65ad598046ba4ca2642bcd0c77fd823`.
- rebase 직후 r1: `49b2e8356e70f4adfb8abc73830a488ffe7f2541`.
- 최종 r2: `c29d767b08426d8cec12c2b63cf1e76a1a39228f`.
- 충돌 없음. 지정한 task/T075-slot-edits 브랜치만 rebase했고 그 위에 이번 구현을 커밋했다.
- r1의 `slot_edit_contract_gaps.rs`는 삭제했다. “Before/End만으로 After를 표현하지 못함” 시험은 새 접점에서 차단 근거가 아니며, Expect 이동 재현은 실제 모델 표면의 B2 수용 시험으로 대체했다. 오래된 차단 설명·중복 시험을 남기지 않았다.

## gate 출력

검증 명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md -ChangeBase 93c83413f65ad598046ba4ca2642bcd0c77fd823`.

- 전체 gate: **PASS**, Stopwatch **455.4569974초**. gate 스크립트와 내부 `-j 4`는 변경하지 않았다.
- 로그의 단위·통합·문서 시험 요약 102개 합계 **919 passed**, 실패·무시 0. 시험 실행기 시간 합 **259.96초**(빌드·기타 gate 단계 제외).
- `hbs_project` 단위 시험: **134 passed**, **3.60초**. 새 슬롯 검증 **15개**가 모두 포함된다(서비스 14개 + 줄바꿈 단위 1개).
- 사전 집중 시험은 직접 cargo `-j 2`로 수행했다. 당시 슬롯 검증 13개 **1.18초**, 그 출력의 1만 행 미리보기 측정 **766,462µs**를 위에 기록했다. 이후 같은 행 순서/번호 비교와 EOF 복제 2개를 추가했고 최종 gate에서 둘 다 통과했다.
- 원본 로그: 자기 worktree의 `target/T075-r2-gate.log`. gate 이후 제품/시험/문서 변경 없이 커밋했으며 작업 트리는 깨끗하다.

최종 hbs_project 시험 요약 그대로:

~~~text
test result: ok. 134 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.60s
~~~

gate 마지막 요약부 그대로(실패 부분 없음):

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-f3327899e25548e499fd0585b69a9ce3.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

gate 시점의 경로 9개에는 rebase된 r1 시험 파일의 이번 삭제가 들어 있다. 최종 트리와 새 기준의 순수 차이는 8개 파일이다.

## 접점

접점 2에 14절과 컴파일되는 `slots` 표면, `OpenDocument`의 네 메서드를 제안한다. 소비자 fixture는 `crates/hbs_project/fixtures/slot_edits.rs`, 모든 명령 사용 예제는 `src/service/tests/slot_commands.rs`다. 사용하는 접점 1·5·6의 공개 표면은 변경하지 않았다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 번호/줄바꿈 선택과 미검증 영향은 기존 계약대로이며 형식 원천 변환(F3)·슬롯 화면(M2-C)은 범위 밖으로 남는다. 눈으로 보는 UI·실제 키 입력은 구현하지도 확인하지도 않았다. 큰 그룹의 여러 Edit 비용은 위와 같이 공개했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

이번 구현의 의존성·매니페스트·lock 변경 없음. rebase 전 r1과 직후 사이의 lock은 **21줄 추가/0줄 삭제**다. 지정 기준 main에 이미 있던 `hbs_view_explorer`, `hbs_view_knowledge` 패키지와 hbstudio의 explorer 의존 항목을 받아온 차이다. 새 기준 `93c8341` 대비 Cargo.lock은 동일하다. lock을 손으로 합치거나 재생성하지 않았다.

외부 코드 복사 없음. 저장소의 기존 gpui 서비스 패턴과 hbs_plan의 테스트 전용 `fixtures/relations.rs`를 사용했다. 새 일반·개발 의존은 없다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. CSV/Params 편집의 HC-146/150 등 기존 가정, 가짜 지식 공급의 HC-154/159/190과 계획 결과의 근거를 그대로 유지했다. 접점 6의 EvidenceRangeNotModeled·RelationSlotOrderUnspecified 등을 숨기거나 확정하지 않았다. 실제 hilbench·네트워크·장비·AI 에이전트를 실행하지 않았다.

## 매니저에게 요청

없음. 접점 제안과 M2-C 소비 순서는 위와 접점 문서 14절을 참고하면 된다.

## 사용자 지시

> [dev-a] T075 r2: D:\hbstudio-wt\coord\tasks\T075-slot-edits\fix-r2.md를 읽고 수행
