# T037 r1 보고
- Instruction-Rev: 9
- task: T037-double-job | round: 1 | status: done
- branch: task/T037-double-job | commit: 2439bd6c9df1aca8f9d93a34288bcf6afcb40aa5 | gate: PASS
- base: 70fb9791845515d345a55ebdd91e8ffe1ab4dd86

## 변경 요약

`hbs_hilbench_double`에 MCP 실행 시작·job 조회·취소·결과 요약 도구 넷과 주입 시나리오 27개를 추가했다. 상태는 프로세스 메모리의 고정 상태 열이며, 조회·취소 사건만으로 진행한다. 파일·시계·네트워크·자식 프로세스를 쓰지 않는다. 실제 hilbench 실행이나 장비 조회는 하지 않았다.

정상 목록은 검사 도구 1개에서 검사 1개+실행 4개로 바뀐다. CLI 조회 응답과 기존 `mcp-*` 시나리오는 유지한다. 시작 인자는 알려진 문자열 키만 받고, `mode:"mock"` 이외는 대역의 JSON-RPC 오류로 거절한다.

## 수용 기준별 근거

경로는 저장소 루트 기준이다. 새 자체 시험은 해석기 없이 실제 대역 실행 파일의 stdout 원문을 읽는다.

| 기준 | 근거 |
|---|---|
| 1 도구 목록·schema | `tests/job.rs::normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary`, `assert_tools`; 검사 도구와 네 실행 도구의 이름·properties·required 검증. 기존 정상 목록 기대값 변경은 아래 표 |
| 2 시작 envelope·입력 불투명성 | `assert_started`, 정상 실행·취소 시험. `src/mcp.rs::tests::job_transcripts_repeat_bytes_and_ignore_opaque_start_values`가 정상+27개 시나리오에서 script 값과 선택 인자 유무를 바꿔 새 세션의 원문 출력·종료 코드 동일성 검증 |
| 3 한 프로세스의 두 번째 시작 | 정상 수명 시험에서 최초 시작 뒤와 terminal 뒤 모두 busy 검증. README에 한 번만 받아들이는 대역 정책 명시 |
| 4 조회 job_id·status·종료 코드 | 정상 수명 시험에서 한글·공백·따옴표·빈 문자열의 UTF-8 바이트 및 직렬화된 원문 필드 확인. `assert_terminal`로 정수 exit_code 검증 |
| 5 조회 상태 열 | 정상 수명 시험에서 running → running(100/reporting) → passed 및 마지막 원문 반복 확인 |
| 6 재연결 | `reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files`: A에서 시작·terminal 조회 후 닫고 B에서 그 ID로 시작 없이 running → passed. A 상태 상속 아님을 검증 |
| 7 취소 | `normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated`: 접수 → cancelling → cancelled. 반복 취소·terminal 후 취소로 되감지 않음, ID 값 무관성 검증 |
| 8 결과 요약 | `assert_summary`로 모든 고정 키·값 확인. 정상 수명·취소 시험에서 terminal 전 placeholder-job-not-terminal 거절 검증 |
| 9 주입 시나리오 | `each_job_injection_has_one_process_and_keeps_other_messages_normal`와 재연결 시험. 27개를 전부 실제 프로세스로 확인. 두 중복 키는 원문에서 같은 객체의 직접 멤버가 둘인지 확인하고 별도 oracle 시험으로 다른 객체의 키를 세지 않음 검증 |
| 10 입력 오류·연결 유지 | 정상 수명 시험: 네 도구 각각 객체 아닌 arguments·모르는 키·누락·문자열 아닌 값, mode hardware/빈 값, initialized 전 호출. 오류 뒤 ping 성공으로 연결 유지 확인 |
| 11 대역 자신의 오류 | README '대역 자신의 오류와 종료' 표의 code·message·exit와 시험 일치. 응답 유실 exit는 stdin을 열어 둔 상태에서 종료·무응답을 확인 |
| 12 기존 CLI·검사 유지 | gate의 기존 cli/contract/inspect_contract/mcp 시험 통과. 기대값 수정은 정상 목록 및 그 목록에 따른 기능 가용성만 |
| 13 의존 경계 | gate 아키텍처·의존·라이선스 통과. Cargo.toml/Cargo.lock 변경 없음. 아래 cargo tree 출력 |
| 14 필드 출처 | `src/job.rs`의 필드 묶음별 HC-215~224 주석, README '실행 응답의 출처' 표. 아래 수정 지점 예 |
| 15 README | 실행 도구 schema, 상태 순서, 재연결, 요약 고정값, 27개 시나리오·소비층 기대, 자체 오류, 파일 없음, TS-10 표기 |

### 시나리오 목록

`job-busy`, `job-start-exit`, `job-start-silent`, `job-start-no-id`,
`job-start-duplicate-envelope`, `job-start-duplicate-result`,
`job-start-rpc-error`, `job-start-tool-error-text`, `job-reconnect`,
`job-reporting`, `job-no-location`, `job-cancel-passed`, `job-cancel-exit`,
`job-empty-tc`, `job-report-incomplete`, `job-summary-not-found`,
`job-summary-empty`, `job-unknown-status`, `job-unknown-error`,
`job-unknown-job`, `job-not-found`, `job-access-denied`, `job-id-mismatch`,
`job-exit-code`, `job-no-tools`, `job-no-start`, `job-extra-required`.

대상·응답·HC 근거·받는 층의 기대는 `crates/hbs_hilbench_double/README.md`의 'job 시나리오' 표에 있다.

### 상태의 순서

| 조건 | 조회 1 | 조회 2 | 조회 3 이후 |
|---|---|---|---|
| 정상 | running, progress 25, placeholder-running | running, progress 100, reporting | passed, exit_code 0; 마지막 값 반복 |
| 취소 접수 뒤 | cancelling | cancelled, exit_code 0 | 같은 terminal 반복 |
| job-cancel-passed 취소 뒤 | cancelling | passed, exit_code 0 | 같은 terminal 반복 |
| job-reconnect | running, progress 25 | passed, exit_code 0 | 같은 terminal 반복 |
| job-reporting | running, progress 100, reporting | 동일 | 동일 |
| job-exit-code | 정상 running | 정상 reporting | failed, exit_code 17 |

정상 시작은 queued를 반환한다. current_tc는 "007", current_sequence는 3이며 기록 순번 sequence(11·12)와 구분했다. unknown-status는 placeholder-status로 고정한다. 이 순서·값은 모두 대역의 선택이며 실제 hilbench의 진행 속도·종료 코드 뜻이 아니다.

### 응답 표 위치와 가정 변경 예

- `src/job.rs:48`: 네 도구 descriptor·schema(HC-216·217).
- `src/job.rs:105`: content/envelope 포장(HC-215), `success`·`failure`.
- `src/job.rs:157`: 시작과 응답 유실·형태 주입(HC-218·219).
- `src/job.rs:200`: 조회·진행(HC-220·221).
- `src/job.rs:258`: 취소(HC-222).
- `src/job.rs:272`: SUMMARY(HC-223·224).
- README '실행 응답의 출처': 필드 묶음과 문서 절·줄의 대응.

예를 들어 HC-220의 exit_code 이름이 바뀌면 `src/job.rs:236`의 terminal 키, `tests/job.rs`의 `assert_terminal`과 active에서의 누락 확인, README 상태·시나리오·출처 표를 함께 검토한다. 대역 시험 통과를 실제 hilbench 확인으로 올리지 않는다.

### 바뀐 기존 기대값(매니저 결정 1)

| 자리 | 전 | 후 |
|---|---|---|
| `tests/mcp.rs::normal_session_enforces_order_preserves_ids_and_reports_own_errors` | 정상 tools.len() = 1 | 5 |
| `tests/inspect_contract.rs::assert_ready` | 정상 tools.len() = 1 | 5; mcp-* 기대값은 그대로 |
| 같은 함수의 정상 가용성 관찰 | start/get/cancel = ToolAbsent | 세 기능 모두 available; 실행 도구 호출을 추가하지 않음 |

CLI·검사 응답 자체의 기존 기대값은 바꾸지 않았다.

### 프로세스 수와 시험 시간

새 `tests/job.rs`는 총 **30개** 대역 프로세스를 띄운다: 정상 완료와 취소 각각 1개(분기 두 개를 따로 검증), 재연결 2개, 나머지 주입 26개 각각 1개. 메모리 스트림 결정성 시험은 추가 프로세스가 없다. 모든 대역 응답·EOF 대기는 시험 쪽 10초 상한이 있고, 실패 시 Drop이 자신이 띄운 child PID만 정리한다.

최종 gate에서 이 패키지의 30개 테스트가 모두 통과했다. libtest가 출력한 각 실행 파일의 경과 시간 합계는 **61.19초**다(컴파일 및 다른 패키지 제외).

| 실행 파일 | 테스트 수 | 시간 |
|---|---:|---:|
| bin 단위 시험 | 3 | 0.03초 |
| cli.rs | 10 | 26.90초 |
| contract.rs | 4 | 9.10초 |
| inspect_contract.rs | 2 | 5.28초 |
| job.rs | 5 | 8.97초 |
| mcp.rs | 6 | 10.91초 |
| 합계 | 30 | 61.19초 |

## 설계 결정과 이유

1. 새 job 구현을 `src/job.rs`에 모았다. 기존 MCP 수명·framing은 재사용하되, 해석기·RPC 클라이언트 구현과 fixture를 읽어서 응답을 맞추지 않았다. 기존 계약 시험은 승인된 정상 목록 관련 단정만 확인·수정했다.
2. job_id별 저장소를 만들지 않았다. 프로세스마다 started/step/cancelling/terminal 값만 유지한다. 조회 ID는 불투명하게 되돌려 주고, 재연결은 새 고정 상태 열이다(M6 결정 5).
3. 두 번째 시작은 terminal 뒤에도 busy다. 반복 취소·terminal 후 취소는 성공 응답을 내되 상태를 되감지 않는다. terminal 전 SUMMARY는 자리표시 오류로 답한다. 모두 대역 정책이며 실제 hilbench 계약이라고 주장하지 않는다.
4. `run.passed:true`는 고정 fixture 값이다. 취소·빈 TC·보고 누락과 별도로 보게 하며 그것만으로 실행 PASS가 되지 않음을 README에 적었다.
5. 중복 키는 Value로 객체를 재직렬화하지 않고 raw JSON으로 직접 썼다. 시험도 원문 직접 멤버를 확인한다.
6. `mcp-*`의 기존 도구 목록은 유지한다. 정상·CLI·job 시나리오만 실행 도구를 알리므로 과거 검사 주입의 응답 바이트를 바꾸지 않는다.

## gate 출력

최초 gate도 PASS였다. 실행 중 마지막 자체 시험 보강이 반영되어 최종 파일 상태에서 format 후 gate를 다시 실행했다. 아래는 최종 실행 마지막 요약부 원문이다. 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-96ca4803107047af8406f4d1caef3230.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

새 공개 접점이나 기존 제품 접점 변경 없음. 개발 전용 대역의 계약은 README와 `src/job.rs`, 자체 시험 `tests/job.rs`에 있다. R7에서 사용할 실행 파일 이름 27개와 응답은 README에 명시했다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 정상 완료와 취소의 서로 다른 상태 열을 검증하려 normal만 프로세스 2개를 썼고, 재연결은 지시서대로 2개다. 시작 응답 유실·취소 응답 유실은 caller EOF 전 종료까지 확인하도록 보강했다.

R7의 실행 도구 클라이언트 계약 시험, 실제 hilbench 확인, artifact/log·Batch 시작·hardware·준비/Flash·결과 파일 작성은 범위 밖으로 남겼다. UI·화면·사용자 입력 검증은 해당 작업에 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

외부 의존·manifest·lock 변경 없음. 다른 저장소에서 가져온 코드 없음. 자체 시험의 stdio harness는 이 패키지의 기존 `tests/mcp.rs` 방식이며, 응답/기대값은 가정 대장과 작업 지시서에서 따로 옮겼다. 일반 의존은 serde_json뿐이다.

`cargo tree --locked -p hbs_hilbench_double -e normal` 출력:

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
└── serde_json v1.0.154
    ├── itoa v1.0.19
    ├── memchr v2.8.3
    ├── serde_core v1.0.229
    └── zmij v1.0.23
```

## "연동 미검증"으로 둔 가정

HC-165·168~174·177·196·207·208·215~224 및 관련 Q-28~34·37·55~58의 실제 응답/상태/재연결/요약 형식은 미검증이다. 직접 사실로 쓴 흐름과 구분은 문서 04 §3~§6, 문서 05 §4~§5에 근거를 붙였다. 새 가정 행 제안 없음. 모든 placeholder 값, 시간 없는 상태 열, 대역 오류·종료 코드는 hilbench의 동작을 뜻하지 않는다. **실제 hilbench가 아니며 대역 통과는 연동 완료가 아니다(TS-10).**

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T037 r1: D:\hbstudio-wt\coord\tasks\T037-double-job\brief.md를 읽고 수행

