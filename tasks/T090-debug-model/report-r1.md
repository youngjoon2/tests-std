# T090 r1 보고
- Instruction-Rev: 13
- task: T090-debug-model | round: 1 | status: done
- branch: task/T090-debug-model | commit: 03797bbfb2dfbd7ac80cabb582627a2bca978d1c | gate: PASS

## 변경 요약

- `hbs_project::run`에 지식/실행 파일/연결/T087 판정에 따른 디버그 지원 상태, CSV·저작 형식의 mock 디버그 시작, live 제어와 breakpoint 교체를 추가했다. 기존 공개 메서드 서명과 정식 시작·취소·요약 경로는 유지했다.
- 기존 RunService의 백그라운드 소유·직렬 작업·observer 게시 경로에 `Session<Live>`와 소유 스냅샷을 연결했다. 실행 복사본의 CSV로 계산한 계획을 고정하고, 현재 문서와의 바이트 일치 여부를 별도로 관측한다.
- `debug_bridge.rs` 한 곳에서 T087/T088 사이의 번호·상태·이벤트·제어를 옮긴다. 원문·미제공·변환 오류를 구별하며, 이벤트 이음 오류 후 같은 실행의 이벤트 읽기를 중단한다.
- 상태 파일 판 3에 최초 디버그 옵션과 슬롯 집합을 intent부터 보관한다. 판 1·2 읽기를 유지한다. 접점 문서 16절과 컴파일되는 소비자 fixture를 추가했다.

## 수용 기준별 근거

아래 새 순수 조율 시험은 `crates/hbs_project/src/run/tests/debug_tests.rs`에 있다. 기존 `run/tests.rs`의 test-only Backend/FakeState를 확장해 사용하며 프로세스·장비·네트워크·sleep을 사용하지 않는다.

| 기준 | 근거 |
|---|---|
| 1 | 최종 gate의 clippy·전체 시험·의존 방향·경로 검사 PASS. 허용된 13개 파일만 변경. 새 일반 의존은 hbs_debug 한 개다. hbs_project 단위 시험 213개 PASS에는 기존 정식/형식 실행 시험이 포함된다. |
| 2 | `support_preserves_each_reason_and_document_start_requirements`: 지식 없음, 연결 없음, 다른 실행 파일, capability 없음, mock 없음, 도구 없음, 미저장, 외부 변경, 기존 실행 차단, 지원을 각각 검사. 기존 `authoring_start_checks_all_source_states_and_persists_both_files_before_reopening`도 PASS. |
| 3 | `debug_start_three_results_keep_existing_intent_and_retention_rules`: 응답 대기 중 디스크 intent·디버그 옵션, 시작됨/거절/불명과 1회 송신 확인. `authoring_debug_uses_generated_csv_and_keeps_source_bytes`: 생성 CSV 실행, 형식 CRLF 바이트 보관. `live_setup_error_keeps_the_accepted_job_and_start_block`: live 생성 실패도 수락된 job과 차단을 보존. |
| 4 | `query_timing_cursor_terminal_drain_and_snapshot_fields_use_observations_only`: 0/999/1000/1999/2000ms, 빈 이벤트 요청 없음, 커서 0→1, terminal 후 추가 상태 조회 없음. `rejected_event_batch_stops_only_events_and_bad_slot_tokens_stay_raw`: 묶음 원자적 거절 후 상태 조회만 계속. `gpui_service_publishes_live_state_on_executor_time_without_idle_polling`: GPUI 시험 실행기의 시각을 전진하고, 유휴 50초 동안 자발적 조회가 없음을 확인. |
| 4-1 | 위 시점 시험에서 시작 응답의 정지 위치·시간을 첫 조회 전에 확인. `controls_correlate_unknown_is_not_resent_and_stop_uses_existing_cancel`에서 해당 RequestId의 결과 적용·거절 종류/code/message/원문 확인. 문자열/음수/소수 슬롯 이벤트는 slot=None이며 fields/raw/source_line 보존. `invalid_number_rejects_whole_snapshot_and_preserves_cause`는 손으로 만든 음수 슬롯 번호 관측 전체를 거절하고 이전 pause_seq와 오류 원문을 보존. |
| 5 | `src/run/tests/double_contract.rs::proposal_double_entry_step_continue_breakpoint_pause_and_terminal`: 실제 대역의 job-debug 시나리오를 실행. 진입→step over→continue→breakpoint→pause 예약→추가 breakpoint→terminal, 제어 수신 7회, 이벤트 순번 1~30, verified:false, source_line 원문, terminal 뒤 조회 중단 확인. 기존 TS-11 감독과 소유 Job 정리를 사용. |
| 6 | `current_row_breakpoints_translate_once_and_never_rebind_execution_plan`: 알려진 Action 행을 현재 계획의 9/9 슬롯으로 한 번 송신. 미배치 행 거절, 실행 복사본 불변, 현재 문서 불일치, received verified:false 및 breakpoint 차이 확인. |
| 7 | `controls_correlate_unknown_is_not_resent_and_stop_uses_existing_cancel`: Pause/StepIn 불가 시 송신 없음, Unknown 및 같은 pause_seq 재조회 후 재송신 없음, 새 정지 관측 뒤만 새 제어, Stop은 CancelThroughModel이고 기존 취소 1회. |
| 8 | `reconnect_keeps_cursor_and_pause_but_reopened_service_replays_from_zero`: 끊김 동안 paused 유지, 같은 앱에서 기존 job·커서 1로 재연결, 새 모델은 커서 0부터 재생하며 시작 송신 없음. |
| 9 | 시점/제어/breakpoint/GPUI 시험에서 위치, 모든 조작 이유, 해소·받은 목록·차이, 이벤트/커서/버린 수, 마지막 제어, 오류, 받은 경과·한도, 현재 문서 일치 정보를 검사. 경과는 받은 4200을 유지하며 시험 시각으로 증가시키지 않는다. |
| 10 | 최종 gate PASS, 아래 실행 시간 기록. `format_three_reads_old_versions_and_preserves_exact_initial_set`에서 판 1·2 읽기 및 판 3의 슬롯 자료형·중복·음수 거절을 확인. `absent_initial_breakpoints_do_not_become_an_empty_sent_set`에서 누락한 과거 집합을 기본값으로 만들지 않음을 확인. |

최종 gate의 hbs_project 단위 시험은 **213 passed / 0 failed / 0 ignored, 5.45초**다. 새 모델 시험 13개와 대역 전체 흐름 시험 1개가 포함된다. 전체 gate는 **279.132428초**였고, 로그의 성공 test-result 합계는 1097개다. 실행 시간은 이 PC에서 측정한 검증 시간이며 제품 성능 보장이 아니다.

## 설계 결정과 이유

1. **기존 서비스 소유권 유지.** Session<Live>는 RunModel 안에 직접 소유한다. RunService의 Send 백그라운드 작업과 GPUI 시험을 통해 이동 가능한 타입임을 확인했다. 새로운 실행기·스레드·폴링 루프를 두지 않았다.
2. **지식 원본 재사용.** LoadedKnowledge Arc를 명시적으로 공급하고, 지식/연결 변경에만 T087 판정을 갱신한다. capabilities를 별도로 조회하거나 복사 캐시하지 않는다. 연결 종료 시 observer가 사용 불가를 게시한다.
3. **한 번 발급한 제어와 응답 대기 분리.** request/finish 표면으로 응답 대기 중에도 기존 조회를 실행할 수 있다. 편의 async 메서드를 한 서비스 작업에서 기다리는 경우에는 기존 직렬 큐 규칙을 따른다. 요청을 재전송 자료로 쓰지 않는다.
4. **판 3.** 재시작 뒤 최초로 실제 전송한 breakpoint 집합을 복원하려고 최소 메타데이터를 intent에 더했다. 이벤트·제어 요청·사용한 정지 순번은 저장하거나 재전송하지 않는다. 판 1·2에서 초기 집합이 없는 채 debug를 관측하면 InitialBreakpointsAbsent로 보이며, 빈 집합을 과거 전송 증거로 만들지 않는다. 기존 조회·취소는 유지한다.
5. **관측 전체의 실패.** 번호 변환 실패는 이전 live 상태를 유지하고 원인을 남긴다. 이벤트 묶음 오류는 커서도 변경하지 않으며 그 실행의 이벤트 요청을 중단한다. 상태 조회를 취소나 terminal로 바꾸지 않는다.
6. **원문과 판정의 분리.** 정지 시간은 받은 값만, 위치는 Live 근거만 보인다. terminal은 조회 status/data 그대로다. summary나 HW 판정을 만들어 내지 않는다.

## gate 출력

명령: `. .\ops\env.ps1`에 해당하는 환경 준비 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T090-debug-model\brief.md`.

최종 실행의 마지막 요약부 원문이며 실패 부분은 없다. 마지막 보강 전 전체 gate도 PASS였고, 보강 뒤 아래 최종 gate를 다시 완료했다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-30be1c9e396741df9e1c7f162db9c0d9.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

전체 실행 로그와 소요 시간은 이 worktree의 `target/t090-gate-final.log`, `target/t090-gate-seconds.txt`에 있다. 커밋하지 않는 생성물이다.

## 접점

- 접점 2 추가 제안: `docs/interfaces/hbs_project.md` 16절. 기존 절은 변경하지 않았다.
- 소비자 fixture: `crates/hbs_project/fixtures/live_run.rs`. 호출자가 공개 BreakpointInput/DebugStart를 가져온 모듈 아래에서 포함하며, 대역 계약 시험에서도 컴파일한다.
- UI 조립부는 지식 변경을 set_debug_knowledge에 전달하고, 현재 문서 변경을 observe_debug_document에 전달한다. 실행 조작은 기존 RunService::execute를 사용한다. 별도 UI 변경은 하지 않았다.

## 지시서와 다른 점, 남은 것

- 수정 범위·수용 기준에서 남긴 작업은 없다. 상태 파일 판 변경은 결정 3-1이 허용한 선택이다.
- 이벤트 수신의 해석 실패·원격 거절도 같은 반복을 피하려고 events_stopped에 보존하고 해당 세션의 이벤트 읽기를 중단한다. 상태 조회는 계속한다.
- terminal의 이벤트 요청은 지시대로 한 번이다. 서버가 more=true인 일부 페이지만 주면 전체 수집 완료라고 표시하지 않는다. 자동 페이지 반복은 없다.
- 실제 화면 조립·사용자 입력·눈으로 확인하는 작업은 이번 범위 밖이다. 데스크톱 입력 합성·창/화면 읽기를 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 일반 의존: `hbs_debug = { path = "../hbs_debug" }` 한 줄. Cargo.lock의 hbs_project 의존 목록에 hbs_debug 한 줄만 추가. 새 외부 패키지 없음.
- 대역과의 Cargo 의존은 추가하지 않았다. 시험만 명시한 worktree target의 대역 실행 파일을 사용한다.
- 시험 감독/폴더 예약은 저장소의 기존 `hbs_hilbench_double/tests/support/{bounded,directory,job_object}.rs`를 경로 모듈로 재사용했다. 해당 파일은 변경하지 않았다.
- 외부 구현을 복사하지 않았다. 시험 시각은 기존 허용 의존 gpui의 공개 BackgroundExecutor::now/TestAppContext 실행기 API를 사용했다(gpui, Apache-2.0, 고정 rev e8bc16acee5ae1937600d571d441c4b5d7b0d288).

## "연동 미검증"으로 둔 가정

- mock 표기 HC-169, 디버그 capability/시작/제어/상태/이벤트 HC-231~235는 P1 제안·연동 미검증 그대로다. Live 위치와 지원 판정에 근거가 남는다.
- 동일 workspace 재연결은 문서 04 §5 및 HC-097·HC-168의 경계 그대로다. 이 PC의 실제 hilbench·장비를 찾거나 실행하지 않았다.
- 슬롯 경계 정지가 판정에 영향을 주지 않는다고 판단하지 않는다(P1 13절 1). 1초는 Studio 조회 정책이며 hilbench 권장 간격으로 주장하지 않는다(Q-58). 이벤트 t_ms와 TIMING 시계가 같다고 보지 않는다(P1 13절 7).
- 새로운 hilbench 동작 가정의 추가 제안은 없다.

## 매니저에게 요청

- 추가 경로·의존성·접점 변경 요청 없음. 접점 2의 추가 표면과 fixture를 리뷰 후 확정하면 후속 UI가 연결할 수 있다.

## 사용자 지시

> [dev-a] T090 r1: D:\hbstudio-wt\coord\tasks\T090-debug-model\brief.md를 읽고 수행
