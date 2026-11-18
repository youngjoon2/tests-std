# T111 r1 보고
- Instruction-Rev: 13
- task: T111-run-control | round: 1 | status: done
- branch: task/T111-run-control | commit: 803035843ee1527a0d6c2a39790c27a3a9f9acb9 | gate: PASS

## 변경 요약

연결 서비스가 연 유일한 실행 서비스 위에 RunControlService를 추가했다. 현재 보이는 저장 CSV의 mock 시작, 한 번 취소, 관찰 멈춤, 기록 해소, 현재 세션에서 보관 job 다시 관찰을 제공한다. 조회 예약·중복 거절·큐 대기·결과 불명은 모델이 소유하고, 화면은 준비된 스냅샷을 관찰한다.

RunModel에는 resume_observing 한 표면만 더했다. 기존 reconnect와 실행·연결·검사·결과 표면의 뜻은 바꾸지 않았다. 문서의 변경은 새 22절과 9.1·10.6절의 한 줄 참조뿐이다. 변경 경로는 지시서의 7개 파일뿐이다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | git diff 경로 검사와 gate paths. lib.rs는 pub mod 한 줄, run/mod.rs는 새 메서드 하나, run/tests.rs는 그 메서드 시험 두 개뿐이다. Cargo.toml/Cargo.lock, C2/T109 파일 및 문서 절은 그대로다. |
| 2 시작 | no_visible_document_disconnected_authoring_and_missing_tool_never_start, unsaved_and_external_changes_publish_separate_reasons_and_do_not_save, confirmed_optional_inputs_and_busy_are_preserved_without_automatic_retry, lost_start_response_keeps_unknown_and_retained_block_after_reconnect. 거절 상태에서 backend 시작 0회, 정상/거절/불명 응답에서 한 번만 요청, None과 빈 문자열 및 명시한 경로 보존을 단정한다. |
| 3 조회 | automatic_queries_follow_fake_time_unknown_status_and_terminal_summary_once. 첫 즉시 조회 후 가짜 시각 1초마다 한 번, active/모르는 상태 지속, terminal 이후 0회와 요약 한 번을 단정한다. stop_and_forget_are_local_and_remove_all_query_reservations, lost_cancel_response_stops_timer_on_disconnect_without_changing_job, 복원/찾지 못함 시험이 60~3600초 전진 뒤 예약 없음과 요청 수 불변을 확인한다. unanswered_query_shows_queued_cancel_and_stop_without_more_queries는 무응답 조회의 Waiting과 후속 취소 Queued를 구분한다. |
| 4 취소 | cancellation_waits_outside_queue_and_acceptance_is_not_terminal. 취소 대기 중 조회 가능, 중복 취소 거절, 수락 뒤 Watching, cancelled 조회 뒤 Terminal을 확인한다. lost_cancel_response_stops_timer_on_disconnect_without_changing_job은 유실 뒤 Unknown과 재전송 없음을 확인한다. |
| 5 다시 관찰 | restored_records_resume_on_connection_owner_with_exact_id_and_not_found_stays_unfinished. 같은 상태 폴더를 새 프로젝트 모델로 열어 Stopped 복원, 세션 없음 거절, 연결 후 정확한 JobId 한 번 조회, 추가 연결 0회, 실행 파일/대역/설정 적용 상태 불변, unknown_job/not_found의 비terminal 보존을 확인한다. 모델 단위 시험 resume_observing_uses_only_current_session_and_saved_identifier와 resume_observing_keeps_not_found_and_rejects_absent_job_without_connecting도 별도로 검증한다. |
| 6 게시 | 위 소비자 시험들이 모델 정의 갈래·한국어 문구·원문 status·1e2/reporting/01/002·시간·T101 다섯 단계·원래 기록을 단정한다. fixture와 소비자 시험에 금지된 두 IO 크레이트 경로 문자열이 없다. malformed_start_is_unknown_and_query_error_keeps_observation이 형태 오류의 불명과 이전 관찰 보존을 확인한다. |
| 7 기존 | 전체 gate의 기존 실행·연결·검사·결과 시험을 수정 없이 실행했다. |
| 8 문서·보고 | 22.1~22.6에 조립, 조작, 거절, 예약, 취소, 현재 세션 재관찰, 게시, fixture, 가정 금지를 문서화했다. 아래 검증 결과와 설계 표를 함께 제출한다. |

추가 경합 검증:
- project_replacement_drops_pending_work_and_never_publishes_old_completion: 시작 응답 대기 중 프로젝트를 교체하면 이전 완료를 적용하지 않으며, 다시 연 intent는 Unknown/Stopped다.
- queued_availability_never_overwrites_a_newly_hidden_document: 무응답 조회 뒤 조건 확인이 대기할 때 문서를 숨겨도 이전 확인이 NoDocument를 덮지 않는다.
- connection_action_rejects_start_and_resume_and_disconnect_removes_timer: 연결 서비스의 진행 중 상태를 관찰 통지 전에도 읽어 거절한다.
- forgetting_during_cancel_wait_cannot_resurrect_the_record: 취소 응답 전 해소 후 늦은 응답이 기록을 되살리지 않는다.
- resume_wait_uses_the_same_action_rejections_as_the_published_buttons: 다시 관찰의 응답 대기 중 버튼 상태와 관찰 멈춤 API의 거절이 일치한다.
- disconnect_before_queued_resume_keeps_the_actual_last_query_time: 다시 관찰이 큐에서 기다리는 동안 끊기면 조회 0회이고 마지막 조회 시각도 보존된다.

시험 수와 시간:
- 새 소비자 시험: 17 passed, 0 failed, 0 ignored, 0.38초.
- 새 모델 단위 시험: 2개. hbs_project 단위 시험 전체 259개와 함께 통과했으며 그 묶음은 14.96초다.
- 새 시험 합계: 19개. 기존 시험의 의미를 변경하지 않았다.
- 최종 전체 gate: 136개 결과 묶음의 합계 1,409 passed, 0 failed, 0 ignored. 0개 시험 묶음과 doctest를 포함한다.
- 최종 gate: 705.5844906초(약 11분 46초). clippy 25.55초, test 빌드 4분 13초가 포함된다.
- 앞선 전체 gate도 PASS(649.5133519초)였다. 마지막 검토에서 관찰 멈춤의 거절 조건과 큐 대기 중 끊김의 조회 시각 보존을 보완하고 두 회귀 시험을 더한 뒤 최종 gate를 다시 통과시켰다.
- 앞선 소비자 시험 12개 직접 확인은 0.28초였다. 최종 근거는 마지막 전체 gate다.
- 지정된 PowerShell gate와 MSVC 1.98.1, -j 2를 사용했다. 새 툴체인·의존성 설치는 없었다.

## 설계 결정과 이유

1. 같은 Workspace와 ConnectionService만 받는다. 현재 Project의 run과 ConnectionService::run이 일치할 때 사용해 연결 모델의 프로젝트 교체 통지 순서에도 이전 세션을 잡지 않는다. 별도 open_run·connect 호출은 없다.
2. 시작 버튼은 현재 DocumentSnapshot의 disk/document/stamp를 한 묶음으로 캡처한다. 직렬 큐가 실제 처리할 때 기존 start의 저장/외부 변경/보관/세션/도구 조건을 다시 검사한다. 사용자 선택 입력은 ConfirmedInputs의 세 Option만 전달한다.
3. GPUI 실행기의 now/timer를 사용한다. 제품은 단조 시각이고 시험은 기존 TestAppContext의 가짜 시각이다. 새 시계·설정·환경 변수나 실제 sleep을 넣지 않았다.
4. 관찰 가능 조건에서 예약 하나만 유지하고 조회가 진행 중이면 추가 예약을 없앤다. 큐에서 query_due를 다시 확인한다. 유휴 상태의 파일 감지·조건 확인 폴링은 없으며 통지와 명시적 refresh_availability로 갱신한다.
5. 취소는 request_cancel을 큐에 넣고 PendingCancel 대기는 큐 밖 백그라운드에서 수행한다. finish_cancel만 다시 같은 큐에 넣는다. 제출 시 즉시 중복을 거절하고 모델의 영구 시도 표시도 그대로 사용한다.
6. 화면 분기용 StartDisplay/ObservationDisplay/CancelDisplay/SummaryDisplay와 기존 모델의 JobClass를 사용한다. 원래 RunResult Arc를 함께 주어 원문 응답·입력·소스·요약·결과 단계는 지우거나 재해석하지 않는다. 문구/기록 투영은 백그라운드이고 render에는 IO·해석·문구 생성이 없다.
7. ProjectGeneration으로 구독·대기·예약·게시를 교체한다. 파일 조건 확인은 하나의 진행 작업과 재확인 표시로 합치고, 문서/연결 조건이 바뀌면 늦은 옛 결과를 그대로 적용하지 않는다.
8. fixture는 손으로 쓴 MCP 응답 JSON을 공개 decode에 통과시키고, 연결 부분만 기존 fixture를 재사용한다. 요청 횟수·입력·불투명 JobId를 상대에서 직접 센다. 실제 프로세스를 실행하지 않는다.

## gate 출력

최종 명령:
```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T111-run-control\brief.md
```

최종 소비자 시험, 모델 단위 시험, gate 마지막 출력 원문:

```text
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
test result: ok. 259 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.96s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d36b92f2582346e2862cd6f52a8cd734.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T111 gate seconds: 705.5844906
```

## 접점

| 공개 표면 | 용도 |
|---|---|
| RunControlService::new(workspace, connection, cx) | 동일 Workspace/연결 서비스의 실행 조작 모델 조립 |
| snapshot() | 시작 가능 여부, 기록·조작·예약·오류가 준비된 Arc 스냅샷 |
| start(ConfirmedInputs, cx) | 현재 게시 CSV의 명시적 mock 시작 한 번 |
| cancel(id, cx) | 취소 요청 한 번, 분리된 응답 대기·적용 |
| stop_observing(cx), forget(id, cx) | 원격 요청 없는 관찰 멈춤과 기록 해소 |
| resume_observing(id, cx) | 연결된 세션에서 보관 JobId 다시 관찰 |
| refresh_availability(cx) | 통지 밖의 명시적 파일/시작 조건 재확인 |
| ControlSnapshot, RecordView, RecordActions, Rejection | 모델의 갈래·문구·원래 오류와 T101 결과 보존 |
| RunModel::resume_observing(id, now) | 세션 재연결 없이 동일 JobId 한 번 조회. 세션 없음은 원인 있는 거절 |

실행 패널 조립 순서:
1. 기존 설정 서비스, Workspace, 지식 공급, ConnectionService를 21.1절대로 만든다.
2. 같은 Workspace/ConnectionService로 RunControlService 하나를 만들고 조립부가 보관한다.
3. 패널은 엔터티를 observe하고 snapshot만 읽는다.
4. 연결/다시 연결은 ConnectionService에서 사용자 동작으로 수행한다.
5. 시작 버튼은 확정한 세 선택 입력만 넘긴다. 보관 기록은 연결 후 별도의 다시 관찰 버튼에서 resume_observing을 요청한다.

새 resume_observing은 현재 준비된 세션만 사용하며 connect를 부르지 않는다. 기존 reconnect는 이전 세션 회수와 새 세션 연결을 포함하는 종전 의미 그대로다. C1 뒤의 앱 조립은 새 표면을 사용한다.

공유 fixture: crates/hbs_project/fixtures/run_control.rs. 공개 소비자 시험: crates/hbs_project/tests/run_control_consumer.rs. 기존 fixtures/connection.rs는 수정하지 않았다.

## 지시서와 다른 점, 남은 것

범위·의존성·기존 접점의 의미 변경 없음. 실행 패널 뷰·실행 파일 조립·live 위치 연결·M7은 지시서대로 범위 밖이다. 형식 문서 실행은 제공하지 않는다. 현재 Workspace의 visible 타입은 OpenDocument이며 `.hbtc` 경로는 명시적으로 거절한다.

새 시험과 별도 점검에서는 실제 hilbench, 대역 실행 파일, 실제 AI 에이전트, 데스크톱 입력, 화면/창 조회를 사용하지 않았다. 눈으로 보는 화면 확인은 이 모델 작업의 검증 대상이 아니다. 전체 gate에는 원래 있던 대역·가짜 서버 프로세스 시험도 포함되며 이를 수정 없이 실행했다.

조회/요약/close가 응답하지 않을 때의 시간 한도는 없다. 실행 큐에 앞선 무응답 조작이 있으면 후속 조작도 기다린다. 마지막 조회 경과는 게시 시점의 단조 경과이며 유휴 때 별도 타이머로 갱신하지 않는다. 원래 값의 부재는 None으로 남긴다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 gpui/futures 및 프로젝트 타입을 사용했다. 외부 코드를 가져오지 않았다. 기존 저장소의 연결 fixture를 path 모듈로 재사용하고 실행 상대와 소비자 시험은 새로 작성했다.

## "연동 미검증"으로 둔 가정

HC-097·169·215~224의 기존 경계를 유지한다. MCP mock 입력/도구/응답은 연동 미검증이고 새 HC 제안은 없다. 메모리 상대의 응답은 실제 hilbench 동작의 증거가 아니다. 연결 종료, 취소 요청 수락, progress=100/reporting, ok:true/Started/passed/빈 이유 목록을 종합 PASS나 완료로 올리지 않는다. 1초 조회 간격은 Studio 결정(Q-58)이다.

## 매니저에게 요청

없음. 접점 2의 새 22절과 공유 fixture를 실행 패널 작업에서 사용하면 된다.

## 사용자 지시

> [dev-a] T111 r1: D:\hbstudio-wt\coord\tasks\T111-run-control\brief.md를 읽고 수행
