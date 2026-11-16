# T014 r1 보고
- Instruction-Rev: 7
- task: T014-rpc-core | round: 1 | status: done
- branch: task/T014-rpc-core | commit: ce638073222a07d16884dec6e6b2e31d76de0262 | gate: PASS
- base: main@f79d4d3357612d1112d30866fc7346a34175dc79

## 변경 요약

`hbs_rpc`에 절대 exe/argv 실행, 명시적인 환경·종료 정책, 비동기 전체 출력 캡처, 양방향 줄 단위 JSON-RPC, Windows Job Object 기반 소유 트리 정리를 구현했다. 허용 경로 17개만 변경했다. `docs/interfaces/hbs_rpc.md`에 접점 10을 제안했다. 작업 트리는 커밋 후 깨끗하다.

최종 gate는 PASS다. 이 크레이트의 시험은 단위 4개, 공개 원문 계약 1개, Windows 통합 18개가 통과했다(통합 18개에는 직접 호출 때 아무것도 하지 않는 대역 진입점 1개 포함). 전체 워크스페이스의 기존 시험도 통과했다. 추가로 지시서 21·22에 따라 release 라이브러리 빌드, 대역 분리, normal 의존 그래프를 확인했다.

실제 hilbench·AI 에이전트·node·셸을 시험 대역으로 실행하지 않았다. 시험에서 네트워크·sleep·데스크톱 입력·창 열거·화면 캡처를 쓰지 않았다. 콘솔 검사는 대역 자신에 대한 GetConsoleWindow=null 확인뿐이다. 의존 다운로드와 공식 API 문서 조회는 개발 과정에서 수행했다.

## 수용 기준별 근거

아래 시험 이름은 `crates/hbs_rpc/tests/transport.rs` 또는 접점 문서가 적은 단위 시험이다. 기대값에 AC 번호와 WU/HB/ER/HC 또는 문서 절·행 근거를 붙였다.

| 기준 | 상태 | 증거 |
|---|---|---|
| 1 argv/특수 문자/entry 인자 | 이번에 테스트로 보임 | `argv_unicode_environment_and_hidden_console` |
| 2 한글·공백 실행 경로/CWD | 이번에 테스트로 보임 | 같은 시험, 대역 exe를 target 하위로 복사 |
| 3 실행 전 경로 거절 | 이번에 테스트로 보임 | `rejects_launch_before_spawn_and_keeps_original_paths` |
| 4 콘솔 없음 | 이번에 테스트로 보임 | argv 시험의 대역 자신 GetConsoleWindow=null |
| 5 환경 두 정책 | 이번에 테스트로 보임 | argv 시험과 `inherited_environment_preserves_and_overrides` |
| 6 stdout/stderr 분리 | 이번에 테스트로 보임 | `captures_bytes_stderr_numeric_exit_and_true_empty_output`, `rpc_stderr_is_separate_and_complete` |
| 7 끝까지 실행/빈 출력/임의 바이트/종료 코드 | 이번에 테스트로 보임 | capture 시험, 4와 0xffffffff 원래 값, `capture_limit_is_explicit_and_drains_the_source` |
| 8 양방향 요청·알림·응답 | 이번에 테스트로 보임 | `reordered_responses_unique_ids_and_last_reply_survive_exit`, `duplex_ids_precision_extensions_and_explicit_notification` |
| 9 id 비재사용/종류 | 이번에 테스트로 보임 | 위 시험과 `pending_capacity_and_id_history_are_bounded` |
| 10 숫자/모르는 필드/error 보존 | 이번에 테스트로 보임 | duplex 시험, `raw_message_is_the_lossless_extension_surface`, pretty payload 단위 시험 |
| 11 잘못된 입력 구분 | 이번에 테스트로 보임 | `malformed_input_is_visible_and_connection_continues`, parser 단위 시험 |
| 12 길이/CRLF/LF | 이번에 테스트로 보임 | `bounded_frames_and_endings`, `oversized_line_and_unread_events_are_bounded_and_fatal` |
| 13 재전송 없음 | 이번에 테스트로 보임 | `requests_are_sent_once_and_dropping_wait_does_not_send_cancel`, `write_failure_ends_pending_without_retry`, 대역의 수신 journal |
| 14 EOF와 마지막 응답 | 이번에 테스트로 보임 | `all_pending_finish_on_stdout_eof_before_process_exit`, stdout-close/reordered 시험 |
| 15 future 포기가 취소를 보내지 않음 | 이번에 테스트로 보임 | requests-once 시험에서 수신 journal 전체 대조 |
| 16 실행 시 두 종류 | 이번에 테스트로 보임 | 종료·capture 취소 시험들 |
| 17 소유 트리 종료/drop/호스트 종료 | 이번에 테스트로 보임 | `owned_tree_explicit_drop_and_owner_process_exit_reap_descendants` |
| 18 강제 종료 금지 | 이번에 테스트로 보임 | `cooperative_close_drop_and_caller_unwind_never_force_termination`, oversized/write-failure/stdout-close 시험, `cancelling_capture_future_obeys_the_launch_policy` |
| 19 정상 종료 | 이번에 테스트로 보임 | `close_stdin` 뒤 `wait`와 code=0 대조 |
| 20 남은 대역 없음 | 이번에 테스트로 보임 | Fixture Drop, Job ACTIVE_PROCESS_ZERO, 직접 받은 PID의 프로세스 핸들에 대한 종료 사건. 이름 검색 없음 |
| 21 대역은 제품에서 제외 | 이번에 테스트로 보임 및 빌드 확인 | 대역은 integration test 내부. Cargo bin/example/feature/build script 없음. release 라이브러리 및 패키지 target 확인은 보고서 |
| 22 허용 의존과 gate | 이번에 테스트로 보임 및 gate 확인 | Cargo manifest/lock, 보고서의 normal tree·라이선스 |
| 23 비동기 대기 | 이번에 테스트로 보임 | 모든 transport 시험의 future/stream 대기. capture future 취소는 waker로 전달 |
| 24 설명 문서 | 이번 제안에 포함 | 이 문서와 컴파일되는 public surface/fixture |

20번의 확인 방법: 테스트가 직접 받은 PID를 즉시 프로세스 핸들로 열어 보관하고, 정리 뒤 종료 사건을 기다렸다. 손자도 같은 방법으로 확인했다. OwnedTree의 명시적 종료는 Job completion port의 ACTIVE_PROCESS_ZERO를 추가로 기다린다. Cooperative 대역은 시험용 named event로 자발적 종료시켰으며 제품 API는 강제 종료를 거절했다. Fixture 해제는 연결을 먼저 해제하고 사건으로 Cooperative 대역을 풀어 준 뒤 보관한 프로세스 핸들의 종료를 확인한다. 아래에 적은 대역 교착 실패 실행에서 멈춘 자기 대역/시험 실행기 2개도 경로와 PID를 확인해 정리했고, 수정 뒤 최종 시험은 전부 종료했다. 다른 프로세스를 이름으로 찾지 않았다.

21번의 분리 확인: 대역은 `tests/support/peer.rs`에만 있고 Cargo integration-test 실행 파일 자신을 선택 실행한다. `bin`, `example`, `custom-build` target이나 제품 feature를 추가하지 않았다. `cargo build --release --locked -p hbs_rpc --lib`가 성공했고 release rlib에서 `RPC_FIXTURE_MODE`, `support::peer::entry`, `received.jsonl`이 모두 없음을 확인했다. cargo metadata의 hbs_rpc targets는 `lib hbs_rpc`, `test contract`, `test transport`뿐이다. 제품이 참조하는 라이브러리 소스 그래프에 대역 코드가 없다. 이 기준 커밋에 제품 실행 파일·설치 구성은 아직 없으며, 이 변경이 제품에 설치될 별도 대역 executable target을 만들지 않았음을 확인했다.

## 설계 결정과 이유

- 실행 입력의 환경 정책과 종료 정책은 필수 enum이다. 기본값이 없고 실행 뒤 정책 변경도 없다. argv는 표준 Command에 개별 전달하며 경로를 탐색하거나 셸 문자열을 만들지 않는다.
- Cooperative에는 Job 자체가 없다. 강제 종료는 OwnedTree의 Job 또는 정지 상태 OwnedTree 실행 실패 회수 분기에만 있다. 핸들 해제·IO 오류·호출자 panic·run future 취소를 Cooperative 대역으로 시험했다.
- OwnedTree는 CREATE_NO_WINDOW | CREATE_SUSPENDED로 생성하고 Job 등록 후 해당 PID의 스레드를 재개한다. 자손 생성 전 소유권을 정한다. 비상속 KILL_ON_JOB_CLOSE 핸들로 앱 종료도 처리한다. 일반 자식 종료 뒤 남은 Job 구성원도 정리한다. 이 동작은 프로토콜 취소와 별개다.
- 라이브러리는 futures 채널/future/Stream과 표준 worker 스레드만 쓴다. IO·생성·대기는 worker에서 한다. RPC는 stdin, stdout, stderr, 회수 worker를 나누고 종료 시 join한다. gpui나 비동기 런타임에 의존하지 않는다. futures executor는 dev feature뿐이다.
- 원문은 RawValue로 받아 큰 정수·긴 소수·알 수 없는 필드를 보존한다. ID는 문자열과 숫자가 구분된다. 송신 시 문자열 밖 JSON 공백만 제거하므로 pretty RawValue도 한 줄이 되고 숫자는 바뀌지 않는다. 원문 전체와 키별 접근을 둘 다 제공한다.
- 프레임 256 KiB, 사건/송신 큐 16개, 요청 및 도착했지만 미소비인 응답 32개, CLI 스트림별 캡처 8 MiB를 코드 상수로 정했다. 초과를 정상 누락으로 바꾸지 않는다. 응답 슬롯은 registry와 future가 함께 소유해, future를 먼저 버리거나 응답이 도착해도 아직 읽지 않는 경우가 한도를 우회하지 못한다.
- 무효한 한 줄은 진단 후 다음 줄을 계속 읽는다. 프레임 초과/잘린 마지막 줄/IO 실패/큐 초과는 전송을 종료한다. EOF와 자식 종료는 별개다. 마지막 stdout 응답을 읽기 전에 프로세스 종료 사건만으로 대기 요청을 실패시키지 않는다.
- 생성 ID는 단조 카운터다. 완료 ID 목록을 무한히 쌓지 않는다. 요청 future 해제는 메시지를 보내지 않고, 쓰기 실패에도 해당 메시지를 처음부터 재전송하지 않는다. 성공/JSON-RPC error/NoResponse가 구분된다.
- Exit는 Option<i64>로 Windows unsigned 32-bit 코드를 그대로 담는다. 4와 0xffffffff, 빈 stdout, 비 UTF-8 stdout/stderr를 시험했다. 코드의 도메인 의미를 해석하지 않는다.

## gate 출력

최종 실행: `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md`.
전체 로컬 출력: `target/T014-gate.log`. 아래는 최종 RPC 통합 시험 및 gate 마지막 부분의 원문이다.

```text
     Running tests\transport.rs (target\debug\deps\transport-e572f2a6a6384e48.exe)

running 18 tests
test rejects_launch_before_spawn_and_keeps_original_paths ... ok
test support::peer::entry ... ok
test all_pending_finish_on_stdout_eof_before_process_exit ... ok
test inherited_environment_preserves_and_overrides ... ok
test rpc_stderr_is_separate_and_complete ... ok
test stdout_close_finishes_pending_without_killing_cooperative_child ... ok
test write_failure_ends_pending_without_retry ... ok
test argv_unicode_environment_and_hidden_console ... ok
test oversized_line_and_unread_events_are_bounded_and_fatal ... ok
test malformed_input_is_visible_and_connection_continues ... ok
test reordered_responses_unique_ids_and_last_reply_survive_exit ... ok
test requests_are_sent_once_and_dropping_wait_does_not_send_cancel ... ok
test cancelling_capture_future_obeys_the_launch_policy ... ok
test captures_bytes_stderr_numeric_exit_and_true_empty_output ... ok
test cooperative_close_drop_and_caller_unwind_never_force_termination ... ok
test pending_capacity_and_id_history_are_bounded ... ok
test duplex_ids_precision_extensions_and_explicit_notification ... ok
test owned_tree_explicit_drop_and_owner_process_exit_reap_descendants ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.48s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-977239a18e2f42f99f6f8930a973f77c.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

구현 중 수정한 실패:

1. 첫 clippy에서 중첩 if 한 건이 거절됐다. 조건을 합쳐 해결했다. 당시 출력 일부:

```text
error: this `if` statement can be collapsed
   --> crates\hbs_rpc\src\protocol.rs:113:13
[gate] FAIL [clippy]: cargo failed (exit 101)
```

2. 첫 경로 시험은 Windows가 반환한 경로에서 verbatim 접두사 `\\?\`가 생략되어 실패했다. 인자 전달에는 문제가 없었다. 실제 경로를 canonicalize해 같은 파일/폴더인지 대조하도록 수정했다. 당시 실패 부분:

```text
---- argv_unicode_environment_and_hidden_console stdout ----

thread 'argv_unicode_environment_and_hidden_console' (47376) panicked at crates\hbs_rpc\tests\transport.rs:39:9:
assertion `left == right` failed
  left: String("D:\\hbstudio-wt\\dev-a\\target\\rpc-tests\\case-64120-4\\한글 공백 🦀\\대역 실행.exe")
 right: String("\\\\?\\D:\\hbstudio-wt\\dev-a\\target\\rpc-tests\\case-64120-4\\한글 공백 🦀\\대역 실행.exe")
[gate] FAIL [tests]: cargo failed (exit 101)
```

3. 추가한 stdout-only EOF 대역이 stdin line iterator의 잠금을 가진 채 다시 stdin을 읽어 교착했다. 제품 전송 코드의 교착이 아니었다. 테스트 journal과 pid.txt가 가리키는 자기 대역 및 시험 실행기의 실제 executable 경로를 확인한 뒤 그 PID 2개만 끝냈다. iterator 루프를 나온 뒤 EOF를 읽도록 수정했고, 해당 시험 및 최종 gate가 통과했다. 실패 출력 원문(`target/T014-gate-fixture-deadlock.log`):

```text
test all_pending_finish_on_stdout_eof_before_process_exit has been running for over 60 seconds
error: test failed, to rerun pass `-p hbs_rpc --test transport`

Caused by:
  process didn't exit successfully: `D:\hbstudio-wt\dev-a\target\debug\deps\transport-e572f2a6a6384e48.exe` (exit code:
 0xffffffff)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
[gate] FAIL [tests]: cargo failed (exit -1)
```

지시서 요구 추가 확인의 출력:

```text
    Finished `release` profile [optimized] target(s) in 13.48s
lib hbs_rpc
test contract
test transport
Release library fixture marker scan PASS; artifacts=1
New locked packages: 34
```

## 접점

접점 10의 공개 설명: `docs/interfaces/hbs_rpc.md`. 핵심은 `LaunchSpec`, `run`, `connect`, `Connection`, `Events`, `PendingResponse`, `Receipt`, `Message`, `Id`, `Outcome`, `Error`, `RequestError`다. CLI 조회는 run/Cooperative, stdio는 connect와 두 정책 중 명시적 선택을 사용한다. 이벤트 스트림과 응답 future를 동시에 소비해야 상대 요청에 답할 수 있다. 종료 정책·오류 종류·크기 한도·환경 규칙·미검증 범위를 문서에 적었다.

대역/fixture 위치와 사용법:

- `tests/support/peer.rs`: 같은 integration-test exe의 `support::peer::entry`를 `--exact ... --nocapture --quiet --`로 선택한다. 진입점 모드와 named event는 가짜 시험 환경값이다. libtest 시작 두 줄도 실제 수신 오류 사건으로 확인한다. 제품의 stdout 처리에 예외 분기를 넣지 않았다.
- `tests/support/mod.rs`: target 하위 작업 폴더, 가짜 환경, 자기 PID 핸들/종료 사건, RAII 정리.
- `tests/transport.rs`: 실행·EOF·오류·재전송·프로세스 트리의 컴파일되는 공개 표면 사용 예.
- `tests/contract.rs`: 다른 모듈에서 사용할 RawValue/Message 접근의 작은 공개 계약 예.

타 모듈 접점을 바꾸지 않았다. 접점의 확정은 리뷰/병합 대상이다.

## 지시서와 다른 점, 남은 것

수정 범위·의존 제한·공개 접점 범위에서 벗어난 변경은 없다. 시험 전용 실행 파일은 별도 Cargo bin target 대신 integration-test 실행 파일 자신으로 구현했다. 따라서 Cargo.toml에는 승인된 의존 추가만 있고 제품에 포함될 대역 target은 없다.

실제 연동·node·다른 OS 실행은 이번 작업 범위 밖이다. Windows 외에서는 Cooperative 표준 동작을 제공하고 OwnedTree는 실행 전에 UnsupportedTreeTermination을 반환한다. 대체 kill 경로는 없다.

Cooperative가 stdin을 읽지 않거나 EOF를 무시하거나 자손이 파이프를 유지하면 대기가 끝나지 않을 수 있다. 현재 막힌 OS 쓰기 호출을 강제 취소하지 않으며 그 worker도 자식의 읽기/종료까지 유지될 수 있다. 호출 스레드는 막지 않고 메모리는 한도 안이다. 타임아웃/재시도/강제 종료를 지어내지 않았다. 이 제한과 프로세스 종료가 응답 성공을 뜻하지 않는 점을 문서에 명시했다.

운영체제 자원 고갈로 worker 생성이 실패하는 상황을 강제로 재현하지는 않았다. 오류 반환과 setup 해제 경로는 코드로 확인했다. 최종 실행 이후 자기 대역은 프로세스 핸들의 종료 사건과 Job ACTIVE_PROCESS_ZERO로 정리 완료를 확인했다. 로컬 실행 기록·시험 파일·산출물은 target 아래에만 남았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

직접 일반 의존:

| 크레이트 | 고정 버전 | feature |
|---|---|---|
| futures | =0.3.31 | default-features=false, std, async-await |
| serde_json | =1.0.154 | 기본 std + raw_value |
| windows (Windows target만) | =0.62.2 | 기본 std + Win32_Foundation, Win32_Security, Win32_System_Console, Win32_System_Diagnostics_ToolHelp, Win32_System_IO, Win32_System_JobObjects, Win32_System_Threading |

개발 의존: 동일 futures =0.3.31에 executor만 추가한다. 제품 normal tree에는 futures-executor가 없다. serde/log/proptest는 직접 추가하지 않았다. windows의 Console feature는 대역 자신의 콘솔 없음/표준 핸들 시험에 쓴다. 나머지는 Job/프로세스/스레드/완료 사건에 필요한 바인딩이다. 다른 hbs_* 의존, tokio, SDK, 직접 Win32 함수 선언은 없다.

기존 lock 패키지의 버전 변경/삭제는 없다. 새 패키지 34개와 각 manifest의 license 원문은 다음과 같다. gate가 전체 외부 패키지 50개의 license/source를 통과시켰다.

| 패키지 | 버전 | 라이선스 |
|---|---|---|
| futures | 0.3.31 | MIT OR Apache-2.0 |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 |
| futures-io | 0.3.34 | MIT OR Apache-2.0 |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| memchr | 2.8.3 | Unlicense OR MIT |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| serde | 1.0.229 | MIT OR Apache-2.0 |
| serde_core | 1.0.229 | MIT OR Apache-2.0 |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 |
| serde_json | 1.0.154 | MIT OR Apache-2.0 |
| slab | 0.4.12 | MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| windows | 0.62.2 | MIT OR Apache-2.0 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 |
| zmij | 1.0.23 | MIT |

`cargo tree --locked -p hbs_rpc -e normal` 원문:

```text
hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
├── futures v0.3.31
│   ├── futures-channel v0.3.34
│   │   ├── futures-core v0.3.34
│   │   └── futures-sink v0.3.34
│   ├── futures-core v0.3.34
│   ├── futures-io v0.3.34
│   ├── futures-sink v0.3.34
│   ├── futures-task v0.3.34
│   └── futures-util v0.3.34
│       ├── futures-channel v0.3.34 (*)
│       ├── futures-core v0.3.34
│       ├── futures-io v0.3.34
│       ├── futures-macro v0.3.34 (proc-macro)
│       │   ├── proc-macro2 v1.0.107
│       │   │   └── unicode-ident v1.0.27
│       │   ├── quote v1.0.47
│       │   │   └── proc-macro2 v1.0.107 (*)
│       │   └── syn v3.0.10
│       │       ├── proc-macro2 v1.0.107 (*)
│       │       ├── quote v1.0.47 (*)
│       │       └── unicode-ident v1.0.27
│       ├── futures-sink v0.3.34
│       ├── futures-task v0.3.34
│       ├── memchr v2.8.3
│       ├── pin-project-lite v0.2.17
│       └── slab v0.4.12
├── serde_json v1.0.154
│   ├── itoa v1.0.19
│   ├── memchr v2.8.3
│   ├── serde_core v1.0.229
│   └── zmij v1.0.23
└── windows v0.62.2
    ├── windows-collections v0.3.2
    │   └── windows-core v0.62.2
    │       ├── windows-implement v0.60.2 (proc-macro)
    │       │   ├── proc-macro2 v1.0.107 (*)
    │       │   ├── quote v1.0.47 (*)
    │       │   └── syn v2.0.119
    │       │       ├── proc-macro2 v1.0.107 (*)
    │       │       ├── quote v1.0.47 (*)
    │       │       └── unicode-ident v1.0.27
    │       ├── windows-interface v0.59.3 (proc-macro)
    │       │   ├── proc-macro2 v1.0.107 (*)
    │       │   ├── quote v1.0.47 (*)
    │       │   └── syn v2.0.119 (*)
    │       ├── windows-link v0.2.1
    │       ├── windows-result v0.4.1
    │       │   └── windows-link v0.2.1
    │       └── windows-strings v0.5.1
    │           └── windows-link v0.2.1
    ├── windows-core v0.62.2 (*)
    ├── windows-future v0.3.2
    │   ├── windows-core v0.62.2 (*)
    │   ├── windows-link v0.2.1
    │   └── windows-threading v0.2.1
    │       └── windows-link v0.2.1
    └── windows-numerics v0.3.1
        ├── windows-core v0.62.2 (*)
        └── windows-link v0.2.1
```

외부 소스 코드 복사/변형 도입은 없다. 자체 구현이며 API 계약 참고 자료는 [Rust Command](https://doc.rust-lang.org/std/process/struct.Command.html), [Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects), [CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw), [serde_json RawValue](https://docs.rs/serde_json/1.0.154/serde_json/value/struct.RawValue.html)다. Rust의 spawn_with_attributes는 조사한 공개 문서에서 nightly API이므로 사용하지 않았다. Zed 소스를 열거나 옮기지 않았다.

## "연동 미검증"으로 둔 가정

| 항목 | 내용과 미정 | 틀렸을 때 영향 |
|---|---|---|
| HC-005 | 실제 MCP 서버가 이 모듈의 LF 줄 단위 JSON-RPC 형식을 따른다는 것은 아직 미검증. 문서 04 §1 L20은 stdio와 일반 stdout 로그 금지만 명시 | 실제 연결에서 프레임/JSON 오류. 조용히 다른 전송으로 바꾸지 않음 |
| HC-155 | 실제 실행 파일의 표준 Windows argv 동작. 대역만 검증 | 실제 인자 해석이 달라질 수 있음 |
| HC-156 | 실제 CLI 출력 인코딩/JSON 문서 형식. 이 계층은 바이트만 반환 | 상위 클라이언트가 명시적으로 해석 오류를 드러내야 함 |

추가 등록을 요청할 hilbench 동작 가정은 없다. EOF 때 종료한다는 가정을 도입하지 않았고 종료 코드 의미도 도입하지 않았다. 실제 MCP/ACP 초기화와 개정 협상, 사용자 MCP 서버 상속 차단은 후속 계층의 작업이다.

## 매니저에게 요청

접점 10 제안과 이 커밋의 리뷰/병합을 요청한다. 추가 의존·범위 변경·결정 대기 질문은 없다. 실제 연동 검증은 다음 작업에서 수행해야 한다.

## 사용자 지시

> [dev-a] T014 r1: D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md를 읽고 수행

사용자가 제공한 AGENTS.md Instruction-Rev 7과 선행 작업 원칙을 적용했다. 지시서 외 별도 변경 지시는 없었다.
