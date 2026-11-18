# T099 r2 보고
- Instruction-Rev: 13
- task: T099-inspect-service | round: 2 | status: done
- branch: task/T099-inspect-service | commit: f323b245b41d4c26076f28691383c857db4a5cfa | gate: PASS

## 변경 요약

저장된 CSV와 저작 형식의 생성 CSV를 실행 모델이 가진 MCP 세션으로 검사하는 모델 서비스를 추가했다. 검사 응답은 실행 조작 큐 밖에서 처리하고, 요청 당시 revision·디스크 바이트·원래 응답·근거와 함께 문서별 마지막 결과로 보관한다. 편집 후에도 결과를 남기고 낡음을 표시하며 T098의 행 연결을 사용한다. Studio 검사 상태는 바꾸지 않는다.

r1의 막힘은 fix-r2 결정대로 해결했다. `Session::inspect_availability`를 추가하고 기존 `inspect`와 비공개 준비 함수를 공유한다. 기존 검사 호출의 공개 표면·송신 동작과 기존 클라이언트 시험 파일은 그대로다. 새 사전 판정은 프로세스·송신 큐·연결/준비 상태를 바꾸지 않는다.

## 수용 기준별 근거

시험 이름은 별도 표시가 없으면 `crates/hbs_project/src/run/tests/inspection_tests.rs`에 있다.

| 기준 | 근거 |
|---|---|
| 1 | 최종 gate의 paths·dependencies·회귀 시험 PASS. 매니페스트·lock 변경 없음. 기존 실행/디버그/형식/Studio/T098 시험의 단정은 수정하지 않았고 실행 시험 상대에 검사 기능만 추가했다. |
| 2 | `inspection_uses_one_session_and_job_finishes_while_inspect_waits`: 연결 없음은 요청 0, 연결 후 검사 대기 중 job 종료까지 진행, 연결 수 1. `inspection_response_publishes_while_run_service_is_blocked_in_job_response`: 반대로 job 응답을 보류해도 검사 결과와 현재 행 연결 게시. `inspection_reconnect_finishes_old_pending_without_resending`: 이전 세션 종료를 원래 NoResponse로 보존하고 총 검사 요청 1. |
| 3 | `consumer_preserves_original_order_links_and_studio_analysis_then_marks_stale`: dirty에서 요청 수와 디스크 바이트 그대로, 명시적 Save 뒤 새 저장 바이트로 검사. `inspection_external_change_and_original_client_reasons_send_nothing`: 외부 변경은 원래 ExternalChange로 요청 0. |
| 4 | `authoring_inspection_keeps_both_files_and_reuses_all_authoring_gates`: Matches의 생성 CSV 경로·바이트와 원천 경로·바이트, UnsavedSource/NoPlan/Artifact/SourceChanged 보존. |
| 5 | `inspection_external_change_and_original_client_reasons_send_nothing`: 도구 부재·작업 폴더 밖 경로의 원래 이유/도구 목록/근거 동일, 요청 0. 소비자 시험은 진행 중 같은 문서 재요청을 별도 InProgress로 거절. 클라이언트 새 시험 2개가 실제 Session 사전 판정의 동일성·불변성 확인. |
| 6 | `consumer_keeps_all_outcome_kinds_truncation_unknown_and_no_retry`: 잘림 세 값, busy/모르는 code/isError/형태 오류/MCP 거절/응답 없는 종료를 원문·갈래 그대로 보존, 재전송 0, 매 결과 limitation. `late_inspection_keeps_sent_bytes_after_edit_and_external_write_and_notifies`: 요청 뒤 편집·외부 변경 후 늦은 응답도 원래 stamp/바이트를 유지하고 Stale 게시. |
| 7 | 소비자 순서/행 연결 시험: 문자열·좌표 없는 위치는 미연결, 반복 명령은 T098 Ambiguous, 현재 바이트가 다르면 현재 RowId 없음. `inspection_p4_is_bound_to_the_connected_executable_at_send_time`: 지식 없음/실행 파일 불일치면 Lookup과 이유, 동일 실행 파일의 Inspect capability면 P4. |
| 8 | `consumer_preserves_original_order_links_and_studio_analysis_then_marks_stale`: 모든 진단의 출처 확인, 기존 Studio analysis Arc 동일. |
| 9 | `InspectionService::with_backend`와 손작성 `fixtures/inspection.rs`; 소비자 시험에서 화면 없이 GPUI 엔터티 상태·통지·낡음·형식 결과 생성. `tests/inspection_consumer.rs::consumer_fixture_uses_only_model_types_and_preserves_the_response`는 모델의 공개 타입만으로 fixture를 컴파일하고 요청/원문/진단 순서·중복 확인. |
| 10 | 접점 2 문서 새 19절, 접점 7 문서 새 17절. 기존 문서 절은 변경하지 않았다. |
| 11 | 최종 시험 수·시간과 gate 시간은 다음 절에 기록. 모든 변경은 허용 경로 안이며 r1 커밋 다음에 새 커밋을 만들었다. |

클라이언트 새 시험은 `crates/hbs_hilbench/src/inspect_availability_tests.rs`의 `preflight_is_inert_before_and_after_prepare_and_shares_all_rejections`, `missing_tool_preflight_preserves_list_and_never_sends_or_closes`다. 기존 fake peer와 TS-11 감독을 사용하며 실제 hilbench를 실행하지 않는다.

## 설계 결정과 이유

1. `RunService::inspections`는 실행 서비스당 하나의 검사 레지스트리를 반환한다. 연결을 새로 만들지 않고 기존 `RunModel`의 backend/Session으로 보낸다. 조작 큐는 송신까지만 담당하고, 소유권을 분리한 `PendingInspection`의 응답·해석·행 연결은 독립 백그라운드 Task가 맡는다. 응답 지연이 서로의 처리를 막지 않는다.
2. 저장 상태는 실행의 기존 규칙을 공용 함수로 추출해 그대로 재사용했다. 저작 형식의 dirty/계획/산출물/원천 외부 변경 규칙도 실행과 검사에 하나뿐이다. 검사는 저장 API를 호출하지 않는다. 화면은 명시적 Save 성공 receipt 뒤 현재 상태를 다시 대상으로 검사한다.
3. 송신 직전 디스크를 읽어 저장본 일치 여부를 확인하고 그 관찰 바이트를 보관한다. 저작 형식은 생성 CSV의 계획 stamp에 묶고 저장된 원천도 함께 보관한다. 그 뒤 hilbench가 실제로 읽은 바이트의 동일성을 보증하지 않는다.
4. 문서별 진행 중 요청 1개와 마지막 결과 1개를 둔다. 진행 중 재요청은 줄 세우지 않는다. 새 응답 전까지 기존 결과를 유지하고, 응답 유실은 원래 MCP 오류인 결과 불명으로 게시한다. 새 연결에 재전송하지 않는다. 명시적 untrack/서비스 종료로 메모리를 해제한다.
5. 결과 자체에는 검사 당시 행만 두고, 현재 문서 행 연결은 별도 stamp와 함께 준비한다. 소비자가 현재 stamp로 `current_links`를 읽어야 하므로 이전 UI 스냅샷의 RowId를 새 문서에 사용할 수 없다. 현재 행 연결과 사전 판정은 각각 진행 작업 하나와 교체 가능한 최신 입력을 가지며, 오래된 작업 결과는 게시하지 않는다. 현재 행 연결은 실행 조작 큐 대기와도 독립적이다.
6. P4 판정은 요청 당시 지식 공급과 연결 실행 파일의 PathBuf가 같은 경우만 사용한다. 지식 없음·불일치를 별도로 보존하고, 해석은 기존 `SourceLocatorAvailability`와 T098에 맡긴다. 프로토콜·행 판독기를 새로 만들지 않았다.
7. 사용 불가 이유·원래 응답·잘림·contracts를 감싸서 유지하고, 화면/fixture가 IO 크레이트에 직접 의존하지 않도록 검사 관련 타입을 모델에서 공개한다. 파일 IO, 해석, 행 연결, 큰 보관 값 해제는 백그라운드에서 수행한다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief-v2.md
```

- 최종 gate: PASS, 종료 코드 0, 전체 벽시계 시간 363.877초(측정값 363.8765941초).
- 전체 시험: 결과 요약 125개(0개인 doc-test 묶음 포함), 1,208 passed / 0 failed / 0 ignored. 각 시험 묶음이 출력한 시간의 합 237.83초. 이 합은 빌드·의존성 검사 등을 포함하는 gate 전체 시간과 다르다. 최종 clippy 9.04초, 시험 빌드 1분 15초.
- 새 T099 시험 12개: 클라이언트 사전 판정 2개, 모델/소비자 상태 9개, 공개 모델 타입 소비자 컴파일/응답 검증 1개. 기존 기준의 1,196개 시험에 더했다.
- 모델 시험 직접 재검증: 9 passed / 0 failed, 시험 시간 0.07초, 빌드 등 포함 21.289초. 공개 소비자 시험 직접 검증: 1 passed / 0 failed, 시험 시간 0.00초, 빌드 등 포함 22.485초. 클라이언트 새 시험 2개도 최종 전체 gate에서 통과했다.
- 공개 타입 소비자 정리 전 중간 gate도 1,207 passed / 0 failed, 412.125초로 통과했다. 최종 판정은 위 1,208개 시험을 실행한 뒤의 gate다.
- 검증한 17개 파일을 그대로 커밋했다. 작업 트리는 깨끗하며 매니페스트·lock 변경은 없다. 로그·시간 측정·보고서 초안 등 커밋하지 않는 생성물은 자기 worktree의 target 아래에 있다.

마지막 요약부 원문:

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 실패한 부분 원문:

```text
error[E0277]: `(dyn std::ops::FnOnce() + 'static)` cannot be sent between threads safely
   --> crates\hbs_project\src\inspection\service.rs:124:18
    |
124 |                 .spawn(async move { drop(entries) })
    |                  ^^^^^ `(dyn std::ops::FnOnce() + 'static)` cannot be sent between threads safely
error: future cannot be sent between threads safely
   --> crates\hbs_project\src\inspection\service.rs:181:18
    |
181 |                 .spawn(async move { drop(entry) })
    |                  ^^^^^ future created by async block is not `Send`
[gate] FAIL [clippy]: cargo failed (exit 101)

error[E0599]: no method named `result` found for reference `&std::result::Result<hbs_doc::IndexedRowLookup, hbs_doc::In
dexedLookupError>` in the current scope
error[E0164]: expected tuple struct or tuple variant, found struct variant `hbs_doc::IndexedRowLookup::Ambiguous`
[gate] FAIL [clippy]: cargo failed (exit 101)

thread 'run::tests::inspection_tests::inspection_response_publishes_while_run_service_is_blocked_in_job_response' (76024) panicked at crates\hbs_project\src\run\tests.rs:504:17:
run fixture cleanup: 다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다. (os error 32)
test result: FAILED. 247 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.19s
[gate] FAIL [tests]: cargo failed (exit 101)

thread 'run::tests::inspection_tests::inspection_response_publishes_while_run_service_is_blocked_in_job_response' (67984) panicked at crates\hbs_project\src\run\tests.rs:504:17:
run fixture cleanup: 다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다. (os error 32)
test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 240 filtered out; finished in 0.06s

-    assert_eq!(
-        response.response.unwrap().raw().as_bytes(),
-        fixture::MIXED
-    );
+    assert_eq!(response.response.unwrap().raw().as_bytes(), fixture::MIXED);
[gate] FAIL [format]: cargo failed (exit 1)
```

수정: Send가 아닌 GPUI 구독은 포그라운드에서 해제하고 큰 상태/작업만 백그라운드로 넘겼다. 신규 시험의 T098 Result·구조체 variant 사용을 바로잡았다. job 대기 시험의 정리 실패는 파일 잠금 소유 엔터티의 해제가 App update 경계에서 처리되도록 고쳤으며, weak owner 소멸을 단정한다. 마지막 한 줄 포맷 차이는 cargo fmt로 고쳤다. 시험을 무시하거나 기존 계약을 축소하지 않았다.

## 접점

- 접점 7 추가 제안: `Session::inspect_availability(&Path)`; `docs/interfaces/hbs_hilbench.md` 17절.
- 접점 2 추가 제안: `RunModel::{inspection_availability, request_inspection}`, `RunService::inspections`, `InspectionService`, 상태/결과/명시적 요청/현재 행 연결과 주입 backend; `docs/interfaces/hbs_project.md` 19절.
- UI 소비자 fixture: `crates/hbs_project/fixtures/inspection.rs`. 문자열/위치/반복 명령, 잘림 셋, busy·모르는 code·isError·형태 오류·MCP 거절·결과 불명, 형식 원천/CSV, P4 응답과 capability를 제공한다. 낡음·형식 상태를 만드는 headless 사용 예는 `src/run/tests/inspection_tests.rs`, 공개 타입만 쓰는 포함 예는 `tests/inspection_consumer.rs`다.

## 지시서와 다른 점, 남은 것

미완료 구현 없음. r2 결정대로 r1 커밋에 이어서 작업했고 rebase하지 않았다. brief-v2의 남아 있는 r1 보고 경로와 클라이언트 범위 밖 문구는 fix-r2의 명시적 허용·보고 지시를 따랐다.

문제 목록 화면·제품 조립·형식 원천 줄 연결·영구 보관·Batch/CLI 검사는 범위 밖이다. 이 작업은 관찰 가능한 모델 표면과 fixture까지 제공한다. 실제 화면의 눈으로 보는 확인은 사용자 확인 필요이며 화면/창을 읽거나 입력을 합성하지 않았다. 검사 상대가 응답이나 전송 종료를 내지 않으면 검사 완료 시간을 보장하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml·Cargo.lock 및 설정 변경 없음. 외부 코드를 가져오지 않았다. 기존 허용 의존성의 공개 API와 저장소의 검사·행 연결 구현을 사용했다.

## "연동 미검증"으로 둔 가정

새 wire 계약이나 가정 목록 추가 제안은 없다. 기존 HC-086·087·166·168·207~211·236·237 및 응답에 붙은 기존 contracts의 미검증 상태를 유지했다.

- 검사 범위·Batch 참조 제한·errors 형태와 잘림은 문서 02 §5·§6, 문서 04 §3의 범위대로 제공한다. 빈 진단·ok:true·NotTruncated를 실행 가능/build/HW PASS로 올리지 않는다.
- 위치 객체의 `line`은 행 번호로 사용하지 않는다. P4 제안의 사용 조건과 원문은 T098을 그대로 따른다.
- 요청 시 붙잡은 바이트와 hilbench가 실제 읽은 바이트가 같다는 보장은 없다. `input_notice()`와 접점 문서에 명시했다.
- 실제 hilbench·장비·네트워크를 사용하지 않았고, 실제 연동은 미검증이다. 시험은 손작성 응답과 기존 개발 전용 상대다.

## 매니저에게 요청

추가 권한·의존성·외부 접점 변경 요청 없음. 접점 2·7의 추가 표면을 전체 리뷰 대상으로 제출한다.

## 사용자 지시

> [dev-a] T099 r1: D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief.md를 읽고 수행

> [dev-a] T099 r2: D:\hbstudio-wt\coord\tasks\T099-inspect-service\fix-r2.md를 읽고 수행
