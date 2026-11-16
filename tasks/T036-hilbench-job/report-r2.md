# T036 r2 보고
- Instruction-Rev: 9
- task: T036-hilbench-job | round: 2 | status: done
- branch: task/T036-hilbench-job | commit: a90ed881ff3e3a9efafe803e55697aded323c043 | gate: PASS

## 변경 요약

`brief-v2.md`로 gate를 통과시켰다. r1 중간 커밋 위에 새 커밋으로 이어 작성했으며 rebase나 기존 커밋 수정은 하지 않았다. 전체 355개 시험이 통과했고 실패·무시 시험은 0개다. `hbs_hilbench`는 lib 16개, 기존 조회/중복/속성 23개, 검사 해석 9개, job 해석 7개로 총 55개다.

- 검사와 mock 시작·job 조회·취소가 한 MCP 연결을 공유한다. 준비와 기능별 도구 사용 가능 여부를 분리했다.
- 시작은 Started/NotStarted/Unknown, 조회는 상태·찾지 못함·envelope 오류·기타 실패, 취소는 요청 수락·거절·결과 불명으로 구분한다. 요청 기록과 받은 원문을 보존하며 재전송하지 않는다.
- 상태·종료 코드·진행·슬롯 위치를 분리하고, 모르는 값과 부재를 유지한다. 저장한 JobId를 그대로 복원해 같은 workspace의 새 세션에서 조회한다.
- T027 리뷰 F1~F3을 회귀 시험·공유 경로 판정·확장 가능한 ShapeProblem과 설명 문서로 해소했다.
- 접점 문서 4·9절을 고치고 10절 job 계약, fixture 설명을 추가했다. 실제 hilbench 연동은 미검증이다.

## 수용 기준별 근거

아래 시험은 최종 gate에서 모두 통과했다. `job_tests`는 `src/job_tests.rs`, 별도 표시 없는 해석 시험은 `tests/job_decode.rs`다.

| 기준 | 근거 |
|---|---|
| 1 | `job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping`: 한 peer의 검사·시작·조회·취소, initialize/list 각 1회, 요청별 ping 답과 인자 기록 |
| 2 | `unavailable_features_do_not_close_other_features_or_an_empty_session`, `feature_schemas_reject_independently_and_keep_original_list`: 검사 부재 시 job 가능, 시작 부재 시 조회 가능, 기능별 이름·모호·properties·required·중복 거절. 전부 불가인 경우 목록 응답 뒤 ping에 답해 stdin 유지 확인. 기존 `inspect_tests::initialization_failures_remain_unavailable_with_original_mcp_reason`은 명시적 close 전에 서버 종료까지 확인 |
| 3 | `shared_session_prepares_once_interleaves_features_and_drives_ping`: 실제 arguments JSON 원문과 선택 입력을 확인. `start_failure_records_are_complete_and_never_retried`: 선택 인자 없는 경우 정확히 script와 mode만 전송 |
| 4 | `start_preflight_and_reserved_devices_send_nothing`: 준비 전, 상대/밖/폴더 자체인 script, 상대 bench_config/elf_path, 세 선택 인자 각각의 property 부재와 required 누락을 구분하고 송신 0회. 도구 사용 불가는 기준 2 시험 |
| 5 | `three_start_outcomes_preserve_opaque_identifiers_status_and_errors`, `start_failure_records_are_complete_and_never_retried`: 시작됨, busy/모르는 code, EOF·무응답·JSON-RPC 거절·job_id 누락·envelope/결과 중복·isError를 구별하고 요청·응답 기록 확인 |
| 6 | 위 송신 기록 시험과 `abandoning_pending_job_calls_sends_no_cancellation_or_retry`: 오류·무응답·future 포기에도 호출 한 번, 자동 취소/재시작 없음 |
| 7 | `states_progress_and_exit_code_are_independent_observations`, `query_rejection_tool_failure_and_cancel_acceptance_remain_distinct`, `carrier_envelope_duplicates_and_all_known_types_are_strict`, `lost_get_and_cancel_responses_are_not_job_completion_or_retries`: 상태 7종·Unknown, 원래 종료 토큰, not_found/unknown_job, 형태·도구·MCP 오류, ID 불일치 |
| 8 | 상태 시험에서 running + progress 100/reporting은 nonterminal, passed + 진행 필드 부재는 None. `location_spelling_is_exact_and_record_sequence_never_becomes_position`: sequence는 기록 순번 원문이며 두 위치 키가 있어야 행 참조를 제공. 큰 정수·-0·공백·빈 문자열 보존 |
| 9 | 한 세션의 실제 get_job 인자와 호출 1회 확인. 무응답/거절/중복/future 포기에서도 한 번뿐임을 별도 수신 기록으로 확인 |
| 10 | 취소 Accepted는 job 상태를 만들지 않음. ok:false 원문, 도구 실패, 무응답 결과 불명은 별도 갈래. `lost_get_and_cancel_responses_are_not_job_completion_or_retries`와 포기 시험에서 취소 재송신 없음 |
| 11 | `saved_ids_reconnect_to_same_workspace_without_restart`: A 시작 → ID 저장 → A 닫기 → 같은 workspace의 B 준비 → 복원한 ID로 조회. 한글·공백·따옴표/역슬래시/개행·빈 문자열 확인. 연결 종료 시 조회는 NoResponse |
| 12 | `tests/inspect_decode.rs::two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit`: 각각 유효한 text envelope 둘도 ExpectedSingleText. 첫 원소만 읽는 변이는 성공 결과를 만들므로 이 단정을 통과할 수 없음. 변이를 실제 실행한 것은 아님 |
| 13 | `start_preflight_and_reserved_devices_send_nothing`: NUL·sub/nul·확장자·대소문자·예약 장치 목록을 검사 path와 시작 script 양쪽에서 거절하고 송신 0회. 문서 9.2에 규칙과 근거 기재 |
| 14 | F1/F3 검사 시험은 기존 네 종류를 정확히 단정. job 해석 시험은 ExpectedNumber·JobIdMismatch 추가 종류를 단정. ShapeProblem은 non_exhaustive이며 문서 4절에 현재 전체 종류, 9.3에 검사 오류 구분 기재 |
| 15 | `arbitrary_small_job_results_are_total_deterministic_and_unverified`: 모든 job outcome의 HC 목록·미검증 상태 확인. 연결·준비는 검사와 job 근거의 합집합, 기능별 계약 목록과 오류에도 해당 근거 제공 |
| 16 | 기존 CLI 조회/중복/속성 시험 세 파일은 base 대비 변경 없음. 검사 해석 기존 8개를 유지하고 F1/F3 시험 하나 추가. 세션 시험의 변경 이유와 전후는 접점 절 참조 |
| 17 | 제품 wire 리터럴은 `src/wire.rs`에만 있음. 나머지 제품 파일을 검색해 job 도구 이름·인자·결과 키·상태 값·mock 문자열이 없음을 확인. EXIT_CODE 상수는 현재 wire.rs:100 |
| 18 | `arbitrary_small_job_results_are_total_deterministic_and_unverified`: 작은 잡음/구조화 입력 512회, fixture 접두사와 글자 손상, 세 decode의 panic 없음·결정성. 기존 조회·검사 속성 시험도 통과 |
| 19 | 수정 전달대로 T030은 지정 base에 없음. 대역 패키지 파일 변경 없음. 기존 대역 패키지 시험도 전체 gate에서 통과 |
| 20 | `docs/interfaces/hbs_hilbench.md` 4절·9절·10.1~10.6, `fixtures/job-README.md`: 세션, 시작 세 갈래, 조회 상태·진행, 취소·재연결, 사건 구동·근거·금지 가정과 fixture 안내 |

## 설계 결정과 이유

1. **연결 준비와 기능 가용성을 분리했다.** SessionReady는 네 기능의 `Result<RawJson, UnavailableReason>`와 목록 전체를 보관한다. 개별 도구 부재·schema 문제는 해당 기능만 막는다. 모든 도구가 없어도 준비를 마친 연결은 유지하고, 초기화·나열 자체가 실패하면 stdin을 닫는다. 한 작업 폴더의 세션 소유·중복 connect 방지는 호출자 책임으로 명시했다.
2. **시작 결과 불명을 보수적으로 보존한다.** 유효한 ok:false만 NotStarted다. isError에 그 envelope이 있으면 같은 규칙을 적용하고, isError + ok:true는 Unknown이다(HC-219). 검사·조회·취소는 기존 HC-207의 도구 실패 우선 규칙을 유지한다. 원문과 세부 원인은 버리지 않는다.
3. **전송과 보관 정책을 분리했다.** 각 메서드는 검증 후 최대 한 번 큐에 넣는다. 모델 계층은 Unknown과 요청 기록을 보관하고 새 실행을 막으며, 필요할 때 한 번씩 조회한다. 모듈 안에 타이머·재시도·재연결·결과 판정은 없다.
4. **관측값을 상태와 분리했다.** observed_exit_code는 숫자 토큰 그대로이고 terminal_exit_code()만 terminal일 때 제공한다. progress/phase로 상태를 승격하지 않는다. 모르는 status는 Unknown, 위치 키 하나가 없으면 row_reference()는 None이다.
5. **원문 해석을 공유했다.** 검사와 job의 carrier/envelope은 같은 함수이며 읽는 객체 중복도 hbs_rpc::object_fields를 쓴다. JobId는 해석하지 않는 UTF-8 문자열이고 JSON escape 처리 외에 바꾸지 않는다.
6. **F2는 문서화된 예약 이름을 보수적으로 거절한다.** 검사와 시작이 같은 판정기를 사용하며 파일이나 장치를 열어 확인하지 않는다. 실제 디스크·junction·8.3 경계 보장을 추가로 주장하지 않는다.

## gate 출력

최종 실행 명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief-v2.md
```

이번 회차의 첫 두 gate는 초안의 컴파일/clippy 오류로 멈췄다. 수정한 실패 진단과 마지막 실패 줄은 다음과 같다.

```text
error: unused import: `pin::Pin`
error[E0502]: cannot borrow `list` as immutable because it is also borrowed as mutable
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
error: match expression looks like `matches!` macro
[gate] FAIL [clippy]: cargo failed (exit 101)
```

세 번째 gate에서는 새 가짜 서버의 목록 fixture 마지막 LF가 JSON-RPC 한 메시지 안에 들어가 일부 시험이 계속 응답을 기다렸다. 자기 worktree의 현재 libtest 실행 파일임을 확인한 후 **그 시험 실행 프로세스 하나만 PID로 중단**했다. 실제 hilbench나 다른 앱을 종료한 것이 아니다. 자식 peer는 부모 파이프 EOF로 종료했고 남은 자기 시험 프로세스가 없음을 확인했다. 도구 목록 원문 끝 공백을 시험 harness에서 제거해 한 줄로 보내도록 수정했다. 제품의 무응답 정책을 타임아웃으로 바꾸거나 잘못된 입력을 받아들이게 하지 않았다.

```text
error: test failed, to rerun pass `-p hbs_hilbench --lib`
note: test exited abnormally; to see the full output pass --no-capture to the harness.
[gate] FAIL [tests]: cargo failed (exit -1)
```

네 번째 gate가 최종 PASS다. 다음은 최종 출력의 마지막 요약부 원문이다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a20f2fc0fb54446f8610dd080f5ff0c0.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최종 exit code는 0이다. 전체 출력은 자기 worktree `target/t036-r2-gate-4.log`에 있다. cargo는 한 번에 하나만 실행했고 gate 밖에서 별도 cargo test/clippy를 돌리지 않았다. `git diff --check`도 통과했다. 커밋 후 자기 worktree는 깨끗하다.

## 접점

접점 7의 다음 변경을 제안한다. 컴파일되는 표면과 시험은 위 커밋에 있고 설명은 `docs/interfaces/hbs_hilbench.md`다.

| 전 | 후 |
|---|---|
| InspectRequest / InspectSession / InspectReady | SessionRequest / Session / SessionReady. 검사는 같은 Session::inspect 호출로 유지 |
| InspectUnavailable / InspectUnavailableReason | Unavailable / UnavailableReason. PathArgumentAbsent는 ArgumentAbsent(key)로 일반화하고 MissingRequired와 InputPath를 추가 |
| prepare에서 검사 도구 하나 필수, 실패 시 stdin 닫기 | initialize/list가 성공하면 준비 완료. inspect/start/get/cancel을 각각 Result로 제공. 도구 실패는 해당 기능만 불가, 초기화/list 실패만 전체 준비 실패 |
| InspectReady.tool | SessionReady.inspect의 Ok(tool). 나머지 세 기능도 같은 형태 |
| 검사 전용 준비 근거 | 연결·준비는 검사/job 근거의 HC ID 정렬 합집합. 검사 응답·검사 불가는 기존 검사 목록, job 응답·job 불가는 job 목록. Feature::contracts()도 제공 |
| exhaustive ShapeProblem | non_exhaustive. 기존 종류 유지, ExpectedNumber와 JobIdMismatch 추가. 외부 exhaustive match는 wildcard가 필요 |

추가 표면은 `Session::start_mock`, `get_job`, `cancel_job`, `MockRun`, `JobId::as_str/from_saved`, `JobStatus/JobSnapshot/JobProgress`, `StartOutcome/GetJobOutcome/CancelOutcome`, `JobRecord/StartRecord/JobResponse/JobPending`이다. `Inspection`, `InspectRecord`, `InspectResponse`, `InspectOutcome`의 결과 의미는 유지한다. 폐기 이름의 alias나 이전 세션 호환 분기는 남기지 않았다.

기존 검사 세션 시험에서 바뀐 기대는 승인된 세션 변경에 해당한다. 도구 부재·도메인 schema 오류·같은 이름 둘은 prepare 실패 대신 prepare 후 inspect의 사용 불가로 관찰한다. 이때 ready는 Some이다. MCP 목록 오류는 여전히 prepare 실패·ready None이다. 검사 응답의 기존 기대값과 조회의 기존 기대값은 바꾸지 않았다. 초기화 실패가 자동으로 stdin을 닫는다는 기존 계약에는 종료 사건 확인을 보강했다.

- 가짜 서버: `crates/hbs_hilbench/src/inspect_tests.rs::peer_entry`. job 시나리오와 독립 기대값은 `src/job_tests.rs`에 있다.
- 상대 트랙용 fixture: `fixtures/job-tools.json`, `job-start.json`, `job-running.json`, `job-busy.json`, `job-README.md`. 바이트 성질도 시험한다.
- 연동 문자열의 한 모듈: `src/wire.rs`. HC-220의 exit_code 철자 변경은 현재 **wire.rs:100의 EXIT_CODE 상수**와 독립 fixture/기대값을 고친다. 공개 observed_exit_code 이름을 wire 철자에 종속시키지 않았다.
- 대역 패키지 시험의 호출 자리 변경: 없음. 수정 전달에서 T030은 아직 base에 없다고 명시했으며 이 작업은 그 패키지를 수정하지 않았다.

## 지시서와 다른 점, 남은 것

요청 범위의 미완료 항목 없음. `fix-r2.md`에 따라 brief-v2로 검증하고 report-r2를 썼다. 별도의 rebase는 없고 r1 커밋 위에 새 커밋을 추가했다.

실제 연동 확인, R3/R4 결과 읽기, R5 모델의 보관·새 실행 차단·조회 간격·입력 확정 UI, R6/R7 대역·계약 시험은 원래 범위 밖이다. mock 지원 명령·취소 시간·응답 유실 뒤 실행 여부는 추측하지 않았다.

기존 `target/inspect-tests` 53개에 이번 실패 실행 52개와 최종 실행 76개가 더해져 **181개 폴더**가 남는다. 수신 기록은 커밋하지 않으며 지시서대로 누적 폴더 정리는 하지 않았다. 마지막 확인에서 자기 worktree 아래 hbs_hilbench 시험 실행 프로세스는 없었다.

데스크톱 입력·화면 읽기, 실제 hilbench·장비 탐색/실행, 실제 AI 에이전트 실행은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

Cargo.toml과 Cargo.lock 변경 없음. 허용된 일반 futures 의존 추가도 필요하지 않아 사용하지 않았다. 제품은 std Future·Box::pin으로 처리하고 시험은 기존 futures dev 의존을 사용한다. 외부 코드를 가져오지 않았다.

장치 이름의 근거는 Microsoft Learn [Naming Files, Paths, and Namespaces — Naming Conventions](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file#naming-conventions)이다. 거절 목록은 CON, PRN, AUX, NUL, COM1~9, LPT1~9, COM/LPT 뒤 위첨자 ¹·²·³ 및 확장자 결합 이름이다. 대소문자를 무시하고 확장자 앞 공백까지 거절하는 것은 보수적인 Studio 선택이다. 실제 포트나 장비를 조사해 얻은 이름이 아니다.

T027 r2 리뷰의 이 PC GetFullPathNameW 관측에서는 NUL/nul이 장치 경로로 바뀌었고 일부 다른 예약 이름은 문자열 그대로 남았다. 이번 작업에서는 OS 탐침을 다시 하지 않았다. 그 한 PC의 관측과 Microsoft의 예약 파일 이름 규칙은 구분하며 모든 Windows API가 같은 문자열 변환을 한다고 주장하지 않는다.

## "연동 미검증"으로 둔 가정

기존 검사 근거는 유지한다. job의 가정 목록은 HC-163·165·167·168·169·170·171·173·192·193·196·200·207·208·209·210·212·215~222이며, 문서 명시 행도 DocumentedUnverified다. 정확한 전체 목록과 각 상태는 접점 문서 9.5·10.6과 코드 contracts()에 있다.

특히 mock 표기·지원 범위, 도구 schema, envelope 위치, ok:false의 시작되지 않음 해석, 같은 workspace의 실제 재연결 가능 여부, 진행 필드 공급과 취소 동작은 실제 hilbench로 확인되지 않았다. 대역 시험 통과를 연동 확인으로 세지 않는다. 새 hilbench 가정 행 제안은 없다.

## 매니저에게 요청

없음. T030의 세션 호출 자리 조정은 수정 전달의 기존 결정대로 늦게 병합하는 쪽에서 수행하면 된다.

## 사용자 지시

> [dev-a] T036 r2: D:\hbstudio-wt\coord\tasks\T036-hilbench-job\fix-r2.md를 읽고 수행
