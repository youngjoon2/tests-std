# T086 r1 보고
- Instruction-Rev: 13
- task: T086-script-model-2 | round: 1 | status: done
- branch: task/T086-script-model-2 | commit: 75c769e5e63479608bee1cd9876862dd3902a6e2 | gate: PASS

## 변경 요약

형식 원천에 T075의 모든 SlotCommand를 연결했다. 같은 SlotPreviewStatus·SlotPreview·SlotError를 쓰며, 형식 줄의 전후 원문·삽입·삭제·이동·reparented와 실제 반영 뒤 생성될 CSV 바이트를 추가한다. 준비된 형식 편집은 기존 원천 worker 큐에서 기준을 다시 검사하고 한 이력 단계로 반영한다.

현재 생성 계획과 형식 줄 사이의 양방향 위치 조회, 형식 원천을 함께 보관하는 실행 기록과 실행 당시 줄 조회, 분류·대기 근거·창 출처를 함께 검사하는 Studio Wait 경고를 추가했다. 실행 상태 파일은 판 2로 쓰고 기존 판 1도 읽는다.

변경한 19개 경로는 `crates/hbs_project/**`와 `docs/interfaces/hbs_project.md`뿐이다. 문서는 허용된 14.1 형식 열, 15.4 SlotPreview 행과 15.9~15.13 추가로 제한했다. 기준 커밋은 지시서의 `4c4520c39c4a7997e7ecff5029b7edb639d57117`이다. 커밋 뒤 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 이름의 앞부분은 별도 표기가 없으면 `authoring::tests`다. 전체 gate에서 기존 CSV·선택·실행·T082 형식 시험도 통과했다.

| 기준 | 근거 |
|---|---|
| 1 경계·기존 동작 | gate paths에서 19개 경로 승인, dependencies 통과. 매니페스트·lock·다른 모듈 변경 없음. 기존 CSV 공개 메서드는 유지했다. 결정 2가 허용한 자리표 제거 예외는 아래에 기록했다. |
| 2 모든 명령, 전체 바이트, undo | `slot_tests::every_authoring_slot_command_previews_exact_bytes_applies_and_undoes_once`: 21개 사례로 모든 명령, SetRow 필드, Params 변형을 다룬다. 손으로 쓴 전체 형식·CSV 기대 바이트, 미리보기 CSV와 실제 CSV 일치, 한 번 undo를 단정한다. fixture는 떨어진 같은 키 블록·자기 @·주석·빈 줄·raw·CRLF·끝 줄바꿈 없음을 포함한다. |
| 3 SetWindow | `slot_tests::authoring_window_overrides_row_renumber_and_move_impacts_keep_id_correspondence`: 모든 같은 키 slot 머리말을 바꾸되 @와 raw를 보존하고, cells에는 실제 CSV 변경 행만 나타나는지 단정한다. |
| 4 행 번호 변경 | 같은 시험에서 지정 행의 TC·Sequence 변경과 다른 행·순서 보존, reparented를 검사한다. `slot_tc_renumber_and_new_block_preserve_siblings_behind_comments`는 공유 TC 아래 다른 슬롯·주석이 있는 경계도 전체 바이트로 검사한다. |
| 5 이동 영향 | 같은 영향 시험에서 생성 CSV를 CSV 서비스의 MoveRow로 옮긴 영향 목록과 전체 동등 비교한다. source moved 전후 ID·줄 번호와 CSV 행 ID 보존을 검사한다. |
| 6 Params | `slot_tests::params_use_the_csv_pair_editor_decoded_value`: SetValue/Rename/Insert/Remove의 생성 CSV Params 해제 값이 같은 CSV 쌍 편집 결과와 같다. 세미콜론·등호 값도 포함한다. |
| 7 거절·낡음 | `slot_tests::preview_rejection_staleness_supersession_and_queued_recheck_leave_source_intact`: 최초 NoPlan, 형식 편집 오류, Stale·Superseded·NotReady·AlreadySubmitted, 앞선 큐 편집 뒤 기준 재검사와 원천 보존. `latest_preview_wins_and_catalog_generation_alone_invalidates_ready_result`는 최신 요청과 catalog 세대 교체를 따로 검사한다. |
| 8 현재 위치 | `model_tests::locations_use_current_source_ids_within_a_lifetime_and_never_retarget`: 행·raw·떨어진 슬롯 머리말·역방향, NoPlan, 삭제 후 NotInCurrentPlan, undo 복구, 같은 수명의 옛 stamp, Reload 뒤 NoCorrespondence. |
| 9 실행·기록 | `run::tests::authoring_start_checks_all_source_states_and_persists_both_files_before_reopening`: 실제 형식 모델의 편집·저장 뒤 시작, dirty/NoPlan/artifact 거절, 두 파일 경로·바이트, 원천 revision r1, 다시 연 기록과 실행 당시 줄 번호. 기존 test-only 실행 상대만 사용한다. `run::codec::tests::version_two_retains_authoring_bytes_and_strictly_reads_both_versions`는 판 1/2와 추가 키·잘못된 값 거절을 검사한다. `model_tests::run_source_mapping_regenerates_bytes_and_returns_historical_numbers_only_when_changed`는 모호한 두 후보, 현재 원천 불일치, CSV 재생성 불일치와 형식 없음 상태를 검사한다. |
| 10 Wait | `model_tests::inherited_wait_warning_uses_supplied_classification_origin_and_exact_analysis_stamp`: 공급 분류 Wait + WindowTime + Slot만 경고, @·명시 waitTime·비Wait 제외, 지식 없음 확인 못 함, NoPlan·stamp 불일치. 이름에 Wait가 있어도 Action 분류면 경고가 아니다. catalog 교체 직후의 비동기 조회 Stale도 별도 시험한다. |
| 11 설계·측정 보고 | 아래 명령 표, 영향·위치·기록·경고 설계 및 측정표와 접점 문서 15.9~15.13. |
| 12 수·시간·gate·커밋 | 최종 gate PASS, 전체 출력의 통과 수 합계 1,043개(결과 요약 111개, 0개인 그룹 포함). hbs_project 단위 시험 197개/5.36초, script_generation_contract 통합 시험 4개/0.00초. gate 경과 00:03:22.4532635. 커밋 변경은 승인 경로 19개뿐이다. |

추가 경계 시험 `source_eof_duplication_and_noop_preserve_history_and_both_bytes`는 끝 줄바꿈 없는 행·슬롯 복제, 인접 줄바꿈 선택과 명시적 줄바꿈, 무변경 시 revision·redo 보존을 검사한다. 미리보기의 새 ID가 실제 반영 ID라고 가정하지 않도록 반복 편집 이력에서도 바이트 계약을 검사한다.

## 설계 결정과 이유

### 명령별 형식 편집

번역은 `authoring/slot_edits.rs` 한 곳에 두고 원천의 hbs_script 편집 묶음을 만든다. 번호·명령·줄바꿈을 자동 생성하거나 보정하지 않는다.

| 명령 | 형식 편집 |
|---|---|
| SetRow | 생성 RowId의 원천 줄에서 Command·자기 @·Description만 SetField. raw는 임시 CSV 편집의 결과를 raw payload에 반영한다. |
| Param | 같은 생성 CSV 셀에 기존 hbs_doc 쌍 편집을 하고, 해제된 Params 전체를 형식 SetField로 쓴다. raw도 같은 CSV 편집 결과를 보관한다. |
| SetWindow | 해당 키의 모든 slot 머리말을 SetWindow. 자기 @와 raw payload는 그대로다. |
| InsertRow | 지정 행 앞 또는 해당 슬롯 마지막 행 뒤에 형식 행을 삽입한다. 빈 Command는 hbs_script의 구조 행 문법으로 표현할 수 없으므로 해당 CSV 한 행을 raw로 보존한다. 가짜 명령을 넣지 않는다. |
| DeleteRow / DuplicateRow | 대응하는 형식 줄 하나를 DeleteLine / DuplicateLine. |
| MoveRow | 같은 물리 slot 블록 안에서 MoveLine. 떨어진 다른 블록을 가리키면 DifferentSlotBlock. 지시서의 "같은 슬롯 블록 안" 경계를 명시적으로 유지한다. |
| Renumber(Row) | 구조 행 앞에 새 tc·slot 머리말, 행 뒤에 기존 tc·slot 번호와 기존 window 머리말을 삽입한다. 자기 @·Params·Description은 그대로다. raw 대상은 그 raw CSV 행의 두 번호만 바꾼다. |
| Renumber(Slot) | 모든 일치 slot의 sequence를 쓴다. TC를 바꾸면 선택 블록 앞의 새 TC와 다음 기존 형제를 위한 기존 TC 복원으로 공유 부모 아래 다른 슬롯을 보존한다. |
| Renumber(TestCase) | 일치 tc 머리말과 요청된 경우 그 블록의 slot 번호를 바꾼다. |
| DuplicateSlot / DuplicateTestCase | 떨어진 블록까지 원문 줄 전체를 복사해 마지막 원본 블록 뒤에 주어진 번호로 삽입한다. 필요한 경우 다음 기존 블록의 TC를 복원한다. 마지막 원문 줄의 끝 줄바꿈 없음도 보존한다. |
| DeleteSlot / DeleteTestCase | 해당 물리 블록 전체 줄을 삭제한다. 그 블록의 주석·빈 줄·raw도 포함한다. |
| NewSlot / NewTestCase | 주어진 번호의 tc·slot 머리말과 빈 Command의 CSV raw 행 하나를 삽입한다. 뒤 기존 내용의 소속·창을 복원한다. |

Renumber(Row)의 구조는 `새 tc → 새 slot(window는 기존 값) → 원래 행 → 기존 tc → 기존 slot(window는 기존 값) → 기존 나머지 내용`이다. 그래서 해당 행의 TC·Sequence 외 CSV 셀이나 다음 행의 소속을 바꾸지 않는다. hbs_script가 돌려주는 reparented를 미리보기에 그대로 담는다.

줄바꿈은 삽입 자리의 바로 앞 물리 줄, 바로 뒤 물리 줄, 명시한 Newline 순서로만 선택한다. 인접 줄에 없으면 멀리 있는 CRLF 머리말을 대신 고르지 않는다. 끝에 개행이 없는 복제에서 이 규칙을 별도로 시험했다.

### 미리보기·이력·영향

OpenAuthoring에 `request_slot_preview`, `slot_preview`, `slot_preview_freshness`, `apply_slot_preview`를 추가했다. 하나의 계산과 교체 가능한 다음 요청 하나를 유지하며 번역·원천 편집 복사본·생성·영향 계산은 백그라운드다. 준비된 편집은 Arc로 큐에 보내 포그라운드 대형 복사를 피한다. worker는 앞선 편집이 끝난 뒤 SourceStamp를 재검사하고 Editor::apply 한 번으로 적용한다.

기준은 원천 SourceStamp와 catalog 세대다. 처음부터 계획이 없으면 가짜 RevisionStamp를 만들지 않고 PlanError를 담아 실패한다. 미리보기 source/CSV의 새 ID는 미리보기 안에서만 유효하며 실제 반영 뒤에는 새 snapshot에서 다시 읽는다.

원천 복사본에 실제 편집을 적용하고 다시 생성한 CSV가 미리보기의 정답 바이트다. 현재 생성 문서를 복제한 단일 hbs_plan::EditSession에서 전후 snapshot과 compare_edits를 만든다. MoveRow는 먼저 실제 CSV MoveRow를 적용해 행 정체성을 유지한다. 나머지 차이는 원천 줄 키를 기준으로 맞춘 물리 CSV 패치를 한 묶음으로 적용한다. 같은 키의 변경은 개별 Replace, 삭제·삽입은 별도 간격으로 만들어 삭제된 행의 ID가 새 행에 넘어가지 않게 한다. 마지막 CSV 바이트가 원천에서 다시 생성한 바이트와 정확히 같지 않으면 SourceCorrespondence 오류다.

이 방법은 기존 hbs_doc/hbs_plan 접점을 바꾸지 않고 이동 영향을 보존한다. 다만 한 묶음 안의 CSV 패치마다 기존 Editor가 문서를 다시 파싱하므로 변경 패치 M개, 문서 N행에서 그 부분은 O(M*N) 시간이다. 편집을 패치마다 별도 history에 넣지 않아 큰 중간 문서를 M개 보관하지 않는다. 비용을 단순히 "계획 두 번"으로만 설명하지 않았으며 아래 측정과 접점 문서에 드러냈다.

### 위치 대응

`AuthoringSnapshot::{locate_row, locate_slot, rows_for_line}`를 추가했다. 같은 DocumentId·EditorId 수명의 행은 현재 plan에 그 RowId가 남아 있을 때만 현재 형식 LineId·1부터의 물리 줄 번호로 간다. 없어진 행은 NotInCurrentPlan, 다른 수명은 NoCorrespondence, 현재 계획 오류는 NoPlan이다. raw 행도 source_lines로 원천에 대응하며 의미를 추정하지 않는다. 슬롯은 그 키의 모든 slot 머리말을 돌려준다.

기록의 대응은 별도 수명이다. `RunSource::authoring_map`은 기록된 형식을 재파싱·재생성하고 전체 CSV 바이트가 기록과 일치할 때만 RecordedAuthoringMap을 만든다. `lookup`은 기존 RowLookup의 정확함·모호함·슬롯·없음·오류를 보존한다. `locate_row`는 실행 당시 물리 줄 번호를 돌려주며, 현재 원천 바이트가 완전히 같을 때만 current_line을 제공한다. 다르면 "지금 원천과 다름: 실행 당시 줄만"이다. 재파싱한 LineId를 현재 편집기 LineId와 비교하지 않는다.

### 실행 상태 파일과 시작

`RunSource.authoring: Option<RunAuthoringSource>`에 형식 경로와 당시 saved_source 바이트를 넣었다. 기존 path·bytes는 실행한 CSV다. `RunModel::{authoring_start_availability,start_authoring}`는 dirty=false, plan Ok, artifact Matches, 원천 디스크 변경 없음과 기존 CSV 시작 조건을 검사한다. 실제 시작은 기존 시작 intent 흐름을 쓴다. revision_label은 SourceStamp 표시이며, CSV 전용 revision 칸에는 원천 revision을 넣지 않는다.

상태 파일은 판 2로 쓴다. 판 1은 기존 스키마 그대로 읽고 authoring=None이다. 판 2의 선택적 authoring 객체는 path/text만 허용하며 타입·필수/추가 키·절대 경로·크기 검사와 기존 상태 검사를 유지한다. 모르는 판은 계속 거절한다. 다시 연 기록에서는 편집기 수명을 복원하지 않는다.

### Wait 경고

`AuthoringSnapshot::wait_warnings`와 백그라운드 `OpenAuthoring::request_wait_warnings`를 추가했다. 동일 stamp의 파생 계획에서 RowKind::Wait, DirectWaitSource::WindowTime, GeneratedRow의 WindowOrigin::Slot을 모두 만족할 때만 경고다. 생성 RowId, 형식 행·slot 줄, 물려받은 창 글자와 근거를 담는다.

근거는 (문서 03 §3 L43~L44), 분류는 HC-154 연동 미검증이다. 이름으로 Wait를 추론하지 않는다(문서 03 §3 L51). 지식·분류·대기 해석을 확인할 수 없는 행은 cannot_check로 따로 보인다. NoPlan·Pending·Stale·Ready를 구별하며 비동기 결과를 화면에 게시할 때도 호출자가 stamp와 catalog 세대를 확인해야 한다. hbs_plan::StudioCheck는 바꾸지 않았다.

### 1만 행 측정

Windows/MSVC Rust 1.98.1, debug test profile, 창 없는 TestAppContext에서 한 번 관찰했다. 원천은 101,997바이트·10,101물리 줄·데이터 10,000행이며 100개 슬롯에 각 100행이다. 미리보기 요청부터 Ready까지 측정하고 fixture 준비·열기·컴파일 시간은 제외했다. 별도 warm-up은 없으며 시간 단정 시험은 없다.

| 명령 | 대상 | 미리보기 경과 |
|---|---|---:|
| SetWindow | 첫 슬롯 100행, 창 "20" | 4.197575초 |
| Renumber(Row) | 첫 행, TC "2"·Sequence "3" | 447.939밀리초 |

측정 명령은 `cargo test -p hbs_project -j 2 --locked --offline measure_t086_authoring_slot_previews -- --nocapture`이다. 시험 실행 1개 PASS/4.86초, 컴파일 22.53초이며 나머지 단위 시험 196개와 통합 시험 4개는 필터됐다. 이는 1만 행 전체가 하나의 슬롯인 SetWindow 측정이 아니며 release·UI 지연·실제 실행 시간으로 일반화하지 않는다. 대규모 슬롯의 추가 최적화가 필요하다면 별도 hbs_doc/hbs_plan 접점 작업으로 배치 편집 비용을 줄이는 방안을 검토할 수 있다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T086-script-model-2\brief.md
```

최종 gate는 종료 코드 0이며 실패 부분이 없다. 아래는 최종 로그의 마지막 요약부 원문이다. 마지막 경과 줄은 gate 호출을 감싼 Stopwatch의 출력이다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a7a59c6ed91242f2a5180428e840dc77.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T086 gate elapsed: 00:03:22.4532635
```

최종 검증 전에 시험에서 찾은 문제는 수정했다. Params fixture의 잘못된 인용부호, 상태 파일의 이전 판 기대값, EOF 인접 줄에 개행이 없을 때 명시한 LF 기대값이다. 제품에 숨은 보정을 더하지 않고 유효한 입력과 현재 계약을 검증하도록 고쳤다. clippy 경고도 최종 gate에서 0건이다.

## 接点

- 접점 2 추가 제안은 `docs/interfaces/hbs_project.md` 15.9~15.13이다. SlotPreview의 기존 CSV 정보를 유지하고 authoring 정보를 추가했다.
- 공개 표면은 `authoring.rs`의 재공개, `authoring/slot_service.rs`, `authoring/locations.rs`, `authoring/warnings.rs`, `run/authoring.rs`에 있다.
- 상대 트랙용 손으로 쓴 fixture는 `crates/hbs_project/fixtures/authoring_slots.rs`다. 원문과 생성 CSV 상수를 제공한다.
- `AuthoringCommand::SlotPreview`와 `AuthoringError::SlotCommandsPending`을 제거하고 전용 request/apply 메서드로 바꿨다. 결정 2가 명시적으로 허용한 설계 선택이며, 기존 거절을 기대하던 lifecycle 시험은 Ready와 원문 불변을 검사하도록 바꿨다.
- RunSource에 authoring 필드를 추가하고 SlotError와 RunError에 타입으로 구별되는 원인을 추가했다. 기존 CSV 시작·저장·해석 메서드의 서명은 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

미구현 수용 항목은 없다. 화면 구현·시각 확인은 F4, AI 변경 제안은 F5, 진행·결과 화면은 M6 범위에 남는다. 실제 장비·hilbench로 확인하지 않았다.

표현상 선택으로 빈 Command는 raw로 나타내고, 물리 slot 블록을 넘는 MoveRow는 명시적으로 거절한다. 공유 TC 아래 슬롯의 TC 번호 변경과 NewSlot 삽입에서는 인접 기존 블록의 소속을 보존하는 머리말을 더한다. 접점과 시험에 이 동작을 적었다.

gate·측정 로그와 기존 시험의 진단용 잔여 fixture는 자기 target 아래에만 있다. 새 설정·환경 변수·fallback·ignore는 추가하지 않았다. 데스크톱 입력, 창 열거, 화면 읽기, 실제 AI 프로세스 실행은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성과 lock 변경은 없다. 외부 코드를 가져오지 않았다. 기존 hbs_plan 시험용 지식 fixture 참조를 hbs_project의 cfg(test) 안 한 곳으로 모아 기존 시험과 추가 시험에서 재사용했다. 원본 fixture 파일은 바꾸지 않았다.

## "연동 미검증"으로 둔 가정

Wait는 Studio 경고이며 hilbench 판정으로 표시하지 않는다. 공급 분류 HC-154, 기존 실행 경계 HC-146, 결과 행 대응 HC-166·제안 P4의 검증 상태를 높이지 않았다. 생성 CSV 영향은 모델 비교이고 실제 장비에서의 변화를 증명하지 않는다. 새로운 hilbench 동작을 가정하지 않았으며 assumed-contract에 새 항목을 추가하자는 제안은 없다.

## 매니저에게 요청

접점 2 추가 제안과 위 성능 조건의 리뷰를 요청한다. 작업을 멈추는 질문, 다른 모듈의 필수 변경, 새 의존성 승인 요청은 없다.

## 사용자 지시

> [dev-a] T086 r1: D:\hbstudio-wt\coord\tasks\T086-script-model-2\brief.md를 읽고 수행
