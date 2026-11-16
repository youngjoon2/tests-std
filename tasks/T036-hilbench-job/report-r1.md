# T036 r1 보고
- Instruction-Rev: 9
- task: T036-hilbench-job | round: 1 | status: blocked
- branch: task/T036-hilbench-job | commit: 5853efe6c0da34828e8f01e21e4fafc00b344e67 | gate: FAIL

## 변경 요약

지시서의 경로 목록 형식 때문에 gate가 inputs 단계에서 실패했다. 컴파일·clippy·시험·의존성·변경 경로 검증은 실행되지 않았다. AGENTS.md 7절의 막힘 절차에 따라 구현 초안을 중간 커밋하고 중단한다. 이 커밋은 완료본이나 병합 요청이 아니다.

- 검사 세션에서 연결·준비 부분을 `src/session.rs`로 분리하고 검사·시작·조회·취소의 도구 사용 가능 여부를 각각 보관하도록 초안을 작성했다.
- `src/job.rs`에 mock 입력, 불투명 JobId, 상태·진행 관측, 시작 세 갈래, 조회 결과, 취소 수락/거절/결과 불명, 요청·응답 기록 표면을 추가했다.
- `wire.rs`의 검사 carrier/envelope 읽기를 공유하도록 바꾸고 HC-215~222의 도구·인자·결과 읽기를 추가했다.
- F1/F3의 구체적 형태 오류 시험, F2의 예약 장치 이름 거절, job 해석 시험·가짜 서버 시나리오를 추가했다. 모두 아직 실행되지 않았다.
- 접점 설명 문서 갱신과 최종 검토는 미완료다.

## 수용 기준별 근거

아래는 **작성한 시험 위치**이며 통과 근거가 아니다. gate가 빌드 전에 중단되어 모든 실행 검증은 미확인이다.

| 기준 | 현재 상태 / 작성한 확인 자리 |
|---|---|
| 1, 3, 6, 9, 10 | `src/job_tests.rs::shared_session_prepares_once_interleaves_features_and_drives_ping`에 한 프로세스·준비 한 번·검사/job 혼합·ping·인자 기록 확인을 작성 |
| 2 | `unavailable_features_do_not_close_other_features_or_an_empty_session`, `feature_schemas_reject_independently_and_keep_original_list`. 초기화 실패는 기존 `inspect_tests::initialization_failures_remain_unavailable_with_original_mcp_reason` |
| 4, 13 | `start_preflight_and_reserved_devices_send_nothing`에 준비 전, 경로, 예약 이름, 선택 인자 property 및 required 거절 확인을 작성 |
| 5, 6 | `start_failure_records_are_complete_and_never_retried`, `tests/job_decode.rs::three_start_outcomes_preserve_opaque_identifiers_status_and_errors` |
| 7, 8 | `states_progress_and_exit_code_are_independent_observations`, `location_spelling_is_exact_and_record_sequence_never_becomes_position`, `query_rejection_tool_failure_and_cancel_acceptance_remain_distinct`, `carrier_envelope_duplicates_and_all_known_types_are_strict` |
| 9, 10 | `lost_get_and_cancel_responses_are_not_job_completion_or_retries`에 사건 장벽 뒤 무응답·닫기, JSON-RPC 거절 및 중복 결과 확인을 작성 |
| 11 | `saved_ids_reconnect_to_same_workspace_without_restart`에 A 시작 → 닫기 → 같은 workspace의 B 조회, 한글·공백·따옴표·빈 ID 확인을 작성 |
| 12, 14 | `tests/inspect_decode.rs::two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit`. 문서 갱신은 아직 안 됨 |
| 15, 18 | `arbitrary_small_job_results_are_total_deterministic_and_unverified`에 HC 목록과 작은 입력의 결정성 확인을 작성 |
| 16 | 기존 CLI 조회 시험은 변경하지 않음. 검사 시험은 새 준비 표면에 맞춰 호출과 준비 상태 기대를 변경했으나 실행 미확인 |
| 17 | 제품 연동 문자열을 `wire.rs`에 작성. 최종 전체 검색 검토는 미완료 |
| 19 | 지정 base에는 T030의 새 검사 세션 호출이 없음. 대역 패키지 파일 변경 없음 |
| 20 | 미완료. `docs/interfaces/hbs_hilbench.md`는 아직 변경하지 않음 |

## 설계 결정과 이유

1. 준비 성공과 각 기능의 사용 가능 여부를 분리했다. initialize·전체 tools/list가 성공하면 세션은 준비 상태이며, 네 도구가 모두 사용 불가여도 stdin을 유지한다. 초기화·나열 자체가 실패하면 기존과 같이 stdin을 닫는다. 목록·초기화 재전송은 없다.
2. `SessionReady`의 각 기능은 `Result<RawJson, UnavailableReason>`다. 같은 목록 원문과 서버 정보를 공유하며 한 기능의 문제로 다른 기능을 닫지 않는다.
3. 시작 결과는 `Started`, `NotStarted`, `Unknown`이다. 형태가 맞는 `ok:false`만 NotStarted로 분류하는 초안이며 isError에 그 envelope이 실린 경우도 이 규칙을 적용한다(HC-219). 조회와 취소의 isError는 별도 도구 실패 증거로 남긴다. 원문 응답이나 McpError 내부 응답을 보존한다.
4. 진행은 원래 숫자 토큰과 문자열을 보관하고, 상태만 active/terminal/unknown으로 구별한다. `observed_exit_code`와 terminal일 때만 값을 주는 `terminal_exit_code()`를 구분했다. 값의 의미를 bench 종료 코드나 TC 판정으로 바꾸지 않는다.
5. 세션마다 스케줄러나 재연결 정책을 넣지 않았다. 결과 불명 보관과 새 실행 차단은 R5의 일이다.
6. 검사와 시작은 같은 `inspect_path` 판정기를 사용한다. F2를 NUL 한 개의 관측에 한정하지 않고, Microsoft의 예약 파일 이름 목록을 보수적으로 거절하도록 작성했다.

## gate 출력

실행 명령:

```text
. .\ops\env.ps1
cargo fmt --all
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief.md
```

환경 확인과 format은 종료 코드 0이었다. gate는 종료 코드 1이었다. gate 출력 전체는 다음과 같다. inputs에서 끝나므로 뒤 단계나 마지막 PASS 요약은 없다.

```text
[gate] START inputs
[gate] FAIL [inputs]: Invalid brief path entry in '수정 가능 경로': - crates/hbs_hilbench_double/tests/** — **호출 자리 맞추기로만**(결정 5). 이 작업이 세션 표면을 바꾸고 T030이 먼저 병합된 경우, T030의 시험이 부르는 자리를 새 표면에 맞춘다. 기대값, 시나리오, 대역의 소스와 README는 바꾸지 않는다.
```

추가로 `git diff --check`는 통과했고, 중간 커밋 뒤 자기 worktree의 `git status --porcelain=v1`은 비어 있다. cargo test/clippy를 gate 밖에서 별도로 실행하지 않았다. 컴파일 오류나 시험 오류가 남아 있을 수 있으며 다음 회차에서 확인해야 한다.

## 접점

아래 표면은 초안이며 컴파일 확인·설명 문서 갱신·접점 확정 전이다.

- 전: `InspectRequest`, `InspectSession`, `InspectReady`, `InspectUnavailable`, `InspectUnavailableReason`.
- 후: `SessionRequest`, `Session`, `SessionReady`, `Unavailable`, `UnavailableReason`. 폐기 이름의 호환 alias는 남기지 않았다.
- 전의 `InspectReady.tool`은 준비 중 검사 도구 하나를 필수로 선택했다. 후의 `SessionReady.inspect/start/get/cancel`은 기능별 결과를 보관한다. 도구 문제는 prepare 전체 실패에서 해당 기능의 사용 불가로 이동했다.
- 검사 `Inspection`, `InspectRecord`, `InspectResponse`, `InspectOutcome`의 의미는 유지하는 설계다. 기존 도구 거절 시험에서는 prepare 실패를 기대하던 자리를 준비 후 inspect 거절로 옮겼고, 도메인 도구 문제에서 ready가 Some인 것이 의도된 새 계약이다. 목록의 MCP 형태 오류는 여전히 준비 실패다.
- 추가: `Session::start_mock`, `get_job`, `cancel_job`; `MockRun`, `JobId::from_saved/as_str`, `JobSnapshot`, `JobProgress`, `StartOutcome`, `GetJobOutcome`, `CancelOutcome`, 요청 기록과 독립 future.
- `ShapeProblem`: 기존 exhaustive enum에 `#[non_exhaustive]`를 붙이고 `ExpectedNumber`, `JobIdMismatch`를 추가했다. 외부 호출자는 wildcard match가 필요하다. T027의 네 오류 종류 시험도 추가했다. 설명 문서의 전 종류 목록은 아직 갱신하지 않았다.
- 가짜 서버: `src/inspect_tests.rs::peer_entry`. 기존 검사의 transport harness에 도구별 손으로 쓴 응답 선택을 더했다. job 시나리오는 `src/job_tests.rs`, 독립 바이트는 `fixtures/job-{tools,start,running,busy}.json`, 해석 시험은 `tests/job_decode.rs`다. 실행 시 자기 libtest 실행 파일만 사용하도록 작성했다.
- 연동 문자열: `src/wire.rs` 한 모듈. 예를 들어 HC-220의 `exit_code` 키 변경 위치는 현재 `wire.rs:100`의 `EXIT_CODE` 상수와 독립 fixture/시험 기대값이다.
- 대역 패키지 시험의 호출 자리 변경 없음.

## 지시서와 다른 점, 남은 것

- 지시서의 경로 항목에 설명이 같은 줄로 붙어 gate 입력이 거절됐다. 지시서나 gate를 임의 수정하거나 검사를 우회하지 않았다.
- 구현·시험은 초안이다. 컴파일, clippy, 시험 실행, 수용 기준 누락 검토, 접점 문서 4·9·job 절, fixture 설명 문서, 최종 gate가 남아 있다.
- 기존 검사 시험의 준비 상태 변경 이유는 위 접점 절에 적었다. 검사의 결과 해석 기대값과 기존 CLI 조회 시험은 유지했다.
- 이 회차의 가짜 서버 실행은 0회다. 기존 `target/inspect-tests` 하위 폴더는 53개이며 이번 gate는 시험까지 가지 않아 새 폴더를 만들지 않았다. 기존 폴더를 정리하지 않았다.
- 실제 hilbench·장비·AI 에이전트를 찾거나 실행하지 않았고, 데스크톱 입력·화면 읽기도 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

Cargo.toml과 Cargo.lock 변경 없음. 새 일반 의존성을 쓰지 않고 기존 std Future와 Box::pin으로 초안을 작성했다. 시험은 기존 dev 의존 futures를 사용한다. 외부 소스 코드를 가져오지 않았다.

예약 장치 이름의 근거는 Microsoft Learn [Naming Files, Paths, and Namespaces — Naming Conventions](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file#naming-conventions)이다. 문서의 CON, PRN, AUX, NUL, COM1~9, LPT1~9, COM/LPT의 위첨자 ¹·²·³와 확장자 결합 이름을 적용한다. 확장자 앞 공백도 보수적으로 거절하는 Studio 선택이다. 이 목록은 실제 포트나 장비를 조사해 얻은 값이 아니다.

T027 r2 리뷰에 기록된 이 PC의 GetFullPathNameW 관측은 NUL/nul이 장치 경로로 바뀌었다는 것뿐이며, 같은 리뷰에서 COM1 등의 일부는 문자열 그대로 남았다. 이번 회차에 OS 탐침을 다시 실행하지 않았다. Microsoft의 예약 이름 규칙과 해당 리뷰의 제한된 관측을 구분하며, 한 PC의 관측을 모든 Windows 버전의 GetFullPathNameW 동작으로 일반화하지 않는다.

## "연동 미검증"으로 둔 가정

HC-163·165·167~171·173·192·193·196·200·207~210·212·215~222에 기대는 형식과 동작은 미검증이다. 문서 명시 HC 행도 실제 설치본으로 확인된 것은 아니다. job 결과에 근거 목록을 부착하는 초안과 이를 확인하는 시험을 작성했으나 아직 실행하지 못했다.

새 hilbench 가정 추가 제안 없음. mock 지원 명령의 범위, 취소 소요 시간, 응답 유실 뒤 실제 시작 여부, 실제 state-dir·worker 수명은 확정하지 않았다. `sequence`는 타입을 지어내지 않고 원문으로 보관한다.

## 매니저에게 요청

gate가 받을 수 있도록 새 지시서 또는 수정 전달에서 경로 항목을 다음처럼 **경로만 한 줄**로 주고, 제한 설명은 별도 문단으로 분리해 달라.

```text
- crates/hbs_hilbench_double/tests/**
```

현재 설명의 의미(호출 자리 맞추기만 허용, 기대값·시나리오·대역 소스·README 변경 금지)는 유지하면 된다. 질문: 이 입력 형식을 고친 지시서 경로로 다음 회차에서 미완료 구현·검증·문서 작업을 계속해도 되는가? 이번 커밋은 검증 전 초안이므로 병합하지 않는다.

## 사용자 지시

> [dev-a] T036 r1: D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief.md를 읽고 수행
