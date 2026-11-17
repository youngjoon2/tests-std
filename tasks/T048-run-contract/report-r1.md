# T048 r1 보고
- Instruction-Rev: 10
- task: T048-run-contract | round: 1 | status: done
- branch: task/T048-run-contract | commit: bb15c20aa4ecaccf8ad1b9b9791debb4d0aa817a | gate: PASS

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 변경 요약

- `tests/run_contract.rs`: 정상과 기존 job 27개, 결정 6의 아홉 갈래, 결정 8의 요약 schema 하나를 공개 세션으로 검증한다. 시작·조회·진행·취소·요약·재연결과 원문/근거를 확인한다.
- 대역은 목록에 없는 실행 도구를 `-32602 Unknown tool`로 거절한다. 기존 직접 job 시험도 그 거절에 맞췄다. schema 오류 세 경우에는 기존 준비 경계/ping/수신 확인 순서를 더했다.
- 조회 계약·검사 계약·직접 job·실행 계약에 시험 프로세스 감독과 배타적 폴더 예약을 공통 적용했다. 제품의 시간 상한이나 프로세스 정책은 바꾸지 않았다.
- 준비 결과에 `summary_contracts`를 더했다. 다른 네 기능과 준비 전체의 근거 목록은 그대로다.

## 수용 기준별 근거

| 기준 | 시험 또는 확인 |
|---|---|
| 1 | `run_contract::Double::request`, `start_record`: 한글·공백 사본/작업 폴더/CSV, 네 argv, CWD, Cooperative, HC-210 송신 경로 |
| 2 | 정상 준비의 inspect/start/get/cancel/summary가 모두 사용 가능 |
| 3 | `every_run_scenario_obeys_the_independent_contract`: normal과 options 별도 세션. 실제 arguments의 키·값, queued→running 25→running 100/reporting→passed 0, 기록 순번과 슬롯 위치, summary 사실/여섯 획득 불가, terminal 전 로컬 거절, 명시적 두 번째 시작 busy |
| 4 | normal 취소 전용 세션: Accepted→cancelling→cancelled. exit_code 원문 0과 summary의 passed:true 및 JobNotPassed(cancelled)를 함께 유지 |
| 5 | job-reconnect: A 시작/close, 같은 작업 폴더 B에서 from_saved 후 시작 없이 running→passed. 한글·공백·따옴표 및 빈 ID의 실제 송신과 응답 echo 확인 |
| 6 | 각 세션의 close와 종료 코드, 사건 스트림 끝까지 회수. start-silent도 입력 닫기 후 Unknown/exit 0 |
| 7 | 기존 27개를 SCENARIOS에 독립 나열하고 결과 갈래/원문/사용 불가/진행을 단정. Unknown 뒤 살아 있는 세션의 다음 조회는 Snapshot이며 busy가 아님. 재전송 수를 서버 기록으로 계수하는 시험은 아님 |
| 8 | 공유 `support/raw.rs`: 겹친 ok/isError가 같은 객체의 직접 멤버임을 원래 응답에서 확인. 직접 job 시험의 기존 중첩 객체 반례도 유지 |
| 9 | README에 아홉 새 접미사와 고정 값을 기록. 시작 도구 오류의 두 envelope, 조회/요약 응답 유실, 취소 RPC 오류/거절, 조회 envelope 오류, error terminal, queued active 확인 |
| 10 | 검사 schema 세 행의 post-prepare ping 수신 확인. job-no-tools는 실제 inspect, job-no-start/job-extra-required는 inspect·cancel·get·summary를 호출. I9 변이가 세 검사 행에서 모두 실패 |
| 11 | 직접 `job::unadvertised_execution_tools_are_unknown_tools`: 지정된 네 시나리오에서 목록 밖 실행 도구를 호출해 -32602/Unknown tool 확인 |
| 12 | 조회·검사·실행 각각의 무응답 변이가 60초 상한에서 실패하고 남은 대역 0개. 아래 변이 표 |
| 13 | 네 integration binary가 같은 `directory::collision_preserves_previous_contents_and_success_removes_own_directory`를 실행. 기존 sentinel 보존, 새 폴더 배타 생성, 성공 폴더 삭제 확인 |
| 14 | 조회 기대값은 그대로. 검사도 기존 outcome·raw·근거 목록·경로·종료 값은 그대로이며 schema 세 행의 입력 유지 확인만 확대. `drive`를 공유하더라도 ping 사건 단정은 close 이후 스트림 전체 수집 뒤여서 T060과 같은 경합이 없음 |
| 15 | 아래 어긋남 표와 미포함 상황 |
| 16 | 새 실행 계약의 대역은 41개. 시나리오 38개 + 옵션 시작 1개 + 정상 취소 1개 + 재연결 B 1개. supervisor 출력 시험은 대역 없이 시험 작업자만 추가로 사용. gate 시간/잔류 확인은 아래 |
| 17 | 해석기의 `summary_schema_defects_disable_only_summary_and_preserve_all_other_calls`와 대역 job-summary-no-id 계약 시험. 준비의 ArgumentAbsent(job_id) 및 summary_contracts의 HC-223/224 등 확인 |
| 18 | 이 보고서와 새 계약 시험 머리에 연동 미검증 문구 |
| 19 | 매니페스트/lock 변경 없음. gate의 의존 검사 및 아래 cargo tree 원문 |

## 설계 결정과 이유

- `summary_contracts`를 공용 근거와 분리해 추가했다. 준비에서 이미 드러난 요약 사용 불가를 설명하면서, 기존 준비/다른 네 기능의 근거 계약을 바꾸지 않는다.
- 시험 감독은 Windows Job에 작업자를 배정하고 stdin 장벽을 연다. 작업자는 장벽 전에 대역을 만들 수 없다. 따라서 초기화/동기 대기/Drop에서 막혀도 감독이 자기 트리를 회수한다. 기존 hbs_rpc 시험 감독의 직접 의존을 새로 추가하지 않았다.
- 작업자 stdout/stderr는 파일로 직접 보내고, 감독은 종료 뒤 각 마지막 64 KiB만 진단으로 읽는다. RPC 사건 큐와 출력량을 연결하지 않았다. `worker_output_is_independent_of_supervisor_consumption`은 각 스트림에 256 KiB를 쓰고도 통과한다. `failed_diagnostic_write_does_not_change_the_future_result`는 BrokenPipe에서도 future 결과가 유지됨을 확인한다.
- 상한은 작업자 전체 60초, Job 회수 10초다. `WaitForSingleObject`와 Job completion 사건으로 기다리며 sleep 고리가 없다. 실제 시험 이름의 진입 파일이 없으면 exit 0도 실패다. 직접 job 시험의 기존 줄당 10초 상한도 유지했다.
- 폴더 이름의 소유권은 create_dir 성공으로만 정한다. 이름이 겹치면 기존 폴더를 읽지 않고 다음 접미사를 시도한다. 실패한 시험 폴더는 진단용으로 남길 수 있다.
- 사건 순서 점검: 검사 시험의 `mcp-ping` 응답 사건 단정과 stderr/fault 단정은 close와 스트림 수집 이후에만 한다. 준비 경계에서는 준비 반환까지 사건 소비를 멈추고, 그 뒤 실제 ping 수신 확인을 기다린다. 새 실행 시험도 사건 단정 전 스트림을 끝까지 수집한다. 응답 readiness와 ping 쓰기 완료 사건 사이의 도착 순서를 가정하지 않는다.

### 어긋남

| 시나리오 | 조작 | 행 | 해석기의 결과 | 대역의 출력 | 판정 | 처리 |
|---|---|---|---|---|---|---|
| job-no-tools, job-no-start, mcp-no-tools, mcp-busy | 시작 직접 호출 | HC-216, README 모르는 도구 | 목록 부재는 로컬 사용 불가 | 기존에는 목록 밖 start도 ok:true/queued | T037 F1의 대역 계약 위반 | 대역 수정: -32602 Unknown tool |
| job-summary-no-id | 준비 | HC-216·223·224, 접점 7 §11.5 | 기존에는 ArgumentAbsent(job_id)와 공용 근거만 제공 | 요약 descriptor properties:{} | T041 F1의 준비 근거 누락 | 결정 8 예외로 해석기에 summary_contracts 추가 |

이 밖에 가정 행과 두 구현 사이의 새 어긋남은 발견하지 못했다.

### 넣지 않은 주입 상황

- 조회·요약 data의 타입 오류, 알려진 키 null/누락/중복, files 내부 오류: 결정 6대로 기존 job_decode/summary_decode의 해석 시험에 맡겼다.
- 조회·취소 도구 각각의 부재/schema 오류: 결정 6 및 범위 밖 항목이다. 요약의 job_id property 부재만 결정 8에 따라 더했다.
- 결정 6의 아홉 행 밖의 RPC/도구 오류 조합: 이미 같은 결과 갈래를 해석 시험이 덮으며 승인된 시나리오 범위를 넓히지 않았다.
- 모델의 새 실행 차단/job 보관·조회 간격, hardware·Batch·artifact/log·파일 읽기는 수행하지 않았다.

### 변이 확인

모두 자기 worktree에서 원본 바이트를 보관한 뒤 try/finally로 되돌렸다. 변이와 실행 스크립트는 target 아래 생성물이며 커밋하지 않는다.

| 변이 | 시험 | 실패와 시간 | 남은 대역 |
|---|---|---|---|
| I9: inspect schema의 Shape/ArgumentAbsent/UnsupportedRequired일 때 준비 안에서 stdin 닫기 | inspect_contract | 세 행 모두 `double must receive the post-prepare ping reply before explicit close`. contract failures는 mcp-no-path, mcp-extra-required, mcp-duplicate-properties. 시험 4.03초, cargo 포함 6.30초 | 최종 확인 0 |
| 대역 진입 직후 수신 없는 channel에서 대기, 응답/종료 없음 | contract | `waiting for every_scenario_runs_all_five_queries_against_independent_contract_expectations ... limit=60s`, elapsed 60.022초, worker exit 99. cargo 포함 62.18초 | 0 |
| 같은 진입 무응답 | inspect_contract | `waiting for every_mcp_scenario_obeys_the_independent_inspection_contract ... limit=60s`, elapsed 60.017초. 마지막 대기는 SessionReady. cargo 포함 61.88초 | 0 |
| normal start의 답을 Reply::Silent로 숨김 | run_contract | `waiting for every_run_scenario_obeys_the_independent_contract ... limit=60s`, elapsed 60.021초. 마지막 대기는 StartOutcome. cargo 포함 62.29초 | 0 |
| supervisor가 존재하지 않는 정확한 시험 이름으로 작업자를 실행 | run_contract의 출력 시험 | `supervised test must actually enter`, 0.06초, exit 101. 작업자 exit 0/시험 0개로 통과하지 않음 | 대역 실행 없음 |

## gate 출력

지시서의 gate를 그대로 실행해 PASS, exit 0. 전체 시간은 261.74초(첫 전체 빌드 포함), gate에 표시된 통과 시험 수는 522개다. 대역 패키지는 main 0.05초 + cli 14.64초 + contract 8.37초 + inspect_contract 4.31초 + job 3.67초 + mcp 4.71초 + run_contract 5.36초 = 41.11초다. 아래는 그 패키지 출력과 gate의 마지막 검사/요약 원문이다.

```text
Running unittests src\main.rs (target\debug\deps\hbs_hilbench_double-77a8a93494dd116f.exe)

running 3 tests
test mcp::tests::duplicate_scan_compares_keys_within_each_object_after_json_validation ... ok
test mcp::tests::rejected_initialization_cannot_be_retried ... ok
test mcp::tests::job_transcripts_repeat_bytes_and_ignore_opaque_start_values ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests\cli.rs (target\debug\deps\cli-e3b4b1d7c5648228.exe)

running 10 tests
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test search_rejects_type_in_the_fourth_argument_position ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test unknown_names_include_original_name_in_the_error ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.64s

     Running tests\contract.rs (target\debug\deps\contract-75de00e271102d5e.exe)

running 6 tests
test bounded::failed_diagnostic_write_does_not_change_the_future_result ... ok
test directory::collision_preserves_previous_contents_and_success_removes_own_directory ... ok
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.37s

     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-b76fac3f41e7bb74.exe)

running 4 tests
test bounded::failed_diagnostic_write_does_not_change_the_future_result ... ok
test directory::collision_preserves_previous_contents_and_success_removes_own_directory ... ok
test invalid_executables_are_rejected_before_any_mcp_process_launch ... ok
test every_mcp_scenario_obeys_the_independent_inspection_contract ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.31s

     Running tests\job.rs (target\debug\deps\job-327620865107e0cb.exe)

running 8 tests
test bounded::failed_diagnostic_write_does_not_change_the_future_result ... ok
test directory::collision_preserves_previous_contents_and_success_removes_own_directory ... ok
test duplicate_oracle_counts_only_direct_members_in_the_same_object ... ok
test normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary ... ok
test normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated ... ok
test reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files ... ok
test unadvertised_execution_tools_are_unknown_tools ... ok
test each_job_injection_has_one_process_and_keeps_other_messages_normal ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.67s

     Running tests\mcp.rs (target\debug\deps\mcp-c673c77642358e9c.exe)

running 6 tests
test raw_member_checks_distinguish_nested_objects_and_array_elements ... ok
test normal_session_enforces_order_preserves_ids_and_reports_own_errors ... ok
test notifications_and_unmatched_responses_are_diagnostic_without_replies ... ok
test argv_shape_is_exact_while_workspace_is_opaque ... ok
test mcp_scenario_names_leave_all_five_cli_responses_normal ... ok
test each_injection_uses_one_process_with_its_own_ordered_session ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.71s

     Running tests\run_contract.rs (target\debug\deps\run_contract-eb5fb8bb0ab0e8a9.exe)

running 4 tests
test bounded::failed_diagnostic_write_does_not_change_the_future_result ... ok
test directory::collision_preserves_previous_contents_and_success_removes_own_directory ... ok
test worker_output_is_independent_of_supervisor_consumption ... ok
test every_run_scenario_obeys_the_independent_contract ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.36s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-29c978f7b068471ab68f796079dafe78.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 16 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 전: `SessionReady.summary: Result<RawJson, UnavailableReason>`와 준비 공용 `contracts`만 있었다. 요약 사용 불가의 전체 근거를 준비 결과 자체에서 얻을 수 없었다.
- 후: 기존 필드를 유지하고 `pub summary_contracts: &'static [Contract]`를 추가했다. 요약 성공/사용 불가 모두 접점 7 §11.5의 요약 근거 목록을 가진다. `ready.contracts`와 다른 네 기능의 사용 불가/근거는 그대로다.
- 설명 문서: `docs/interfaces/hbs_hilbench.md` §11.1·§11.5. 상대 트랙이 볼 수 있는 실행 fixture는 대역 `job-summary-no-id`와 새 계약 시험이다. 새 fixture 파일이나 의존성은 없다.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. 조회/검사 계약의 기존 기대값과 공용 근거 목록을 바꾸지 않았다.
- 실행 계약의 별도 정상 세션 두 개는 지시서가 요구한 선택 인자 시작과 정상 취소를 위해 필요하다. 재연결은 명시한 대로 프로세스 둘이다.
- gate 이후 자기 target 아래 실행 파일 경로로 확인한 남은 대역 프로세스는 0개다. 창 목록이나 창 상태는 읽지 않았다.
- 자기 시험 폴더의 gate 전후 이름 집합을 비교해 새로 남은 폴더는 0개다. 선행 실패/변이 실행의 진단 폴더 15개는 target 아래 그대로 보존했다. 성공한 gate 실행의 폴더와 구별했다.
- 새 계약 시험은 대역 41개를 띄운다. 패키지 전체 시험 시간은 41.11초이고, 새 실행 계약 binary는 5.36초다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- Cargo.toml/Cargo.lock 변경 없음. 일반 의존은 serde_json 하나이며 제품이 대역에 의존하지 않는다.
- 중복 키 직접 멤버 oracle은 저장소의 기존 tests/job.rs에서 공용 support/raw.rs로 옮겼다. 외부 소스를 복사하지 않았다.
- Windows 시험 감독 FFI는 Microsoft의 [SetInformationJobObject](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-setinformationjobobject), [completion port 구조](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), [TerminateJobObject](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-terminatejobobject)의 공개 API를 확인해 직접 작성했다. 코드 반입/추가 크레이트/라이선스 변경 없음. completion 통지가 도착하지 않거나 OS 호출이 실패하면 회수 상한 안에서 시험 실패로 드러낸다.

`cargo tree --locked -p hbs_hilbench_double -e normal`

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench_double)
└── serde_json v1.0.154
    ├── foldhash v0.2.0
    ├── indexmap v2.14.2
    │   ├── equivalent v1.0.3
    │   └── hashbrown v0.17.1
    ├── itoa v1.0.19
    ├── memchr v2.8.3
    ├── serde_core v1.0.229
    └── zmij v1.0.23
```

`cargo tree --locked -p hbs_hilbench_double -e dev`

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench_double)
[dev-dependencies]
├── futures v0.3.34
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_catalog)
├── hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench)
└── serde_json v1.0.154
```

## "연동 미검증"으로 둔 가정

HC-215~224와 관련 HC-165·168~174·177·196·200·207~210의 기존 가정을 그대로 사용했다. 상태 열의 속도/순서, mock 입력, 재연결 가능 여부, 결과 JSON 모양, 실제 도구/schema는 실제 hilbench로 확인한 것이 아니다. 새 가정 제안은 없다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T048 r1: D:\hbstudio-wt\coord\tasks\T048-run-contract\brief.md를 읽고 수행
