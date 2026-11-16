# T014 r2 보고
- Instruction-Rev: 7
- task: T014-rpc-core | round: 2 | status: done
- branch: task/T014-rpc-core | commit: 93ce81f5d325c5a8ecae48afdccc54e7c5404fcc | gate: PASS
- base: r1 보고 커밋 ce638073222a07d16884dec6e6b2e31d76de0262. rebase 없이 새 커밋 하나를 쌓았다.

## 변경 요약

수정 전달의 F1~F4와 시험 전용 feature 분리를 처리했다. 변경은 허용된 6개 파일이며 Cargo.lock은 바뀌지 않았다. 커밋 후 dev-a 작업 트리는 깨끗하다.

- F1: Job completion port와 ACTIVE_PROCESS_ZERO 대기를 제거했다. 소유 Job의 구성원을 한 개씩 조회하고, 열린 핸들의 Job 소속을 확인한 뒤 해당 핸들로 종료·대기한다. 마지막 빈 목록까지 확인한다. terminate, 루트 정상 종료 뒤 wait, run이 같은 정리 경로를 쓴다.
- F2: 실제 실행을 검사하는 창 없는 콘솔 상속 대조 시험을 추가했다. 제품을 거치지 않는 부모 대역을 CREATE_NO_WINDOW로 띄워 독립된 창 없는 콘솔을 확보한다. 플래그 없는 대조 자식은 부모 콘솔을 공유하고, 제품의 Cooperative·OwnedTree 자식은 각각 독립된 콘솔을 가져야 한다. 자기 GetConsoleWindow=null도 함께 확인한다. 플래그를 없애면 PID 집합 비교가 실패하는 조건을 시험 안에서 보인다.
- F3: 루트는 정상 종료하고 자손은 stdout/stderr를 계속 보유하는 대역을 추가했다. Connection을 계속 보유한 채 wait·Ended와 자손 종료를 확인하고, run의 캡처 완료도 별도로 확인한다.
- F4: Events가 항상 Ended로 끝나는 것이 아님을 문서화했다. 수신 큐 초과 뒤 마지막 Fault(QueueFull), 스트림 None, 이후 프로세스 회수 뒤에도 None을 검사한다.
- Win32_System_Console은 Windows 개발 의존으로 옮겼다. 완료 포트 삭제로 제품에서 쓰지 않게 된 Win32_System_IO도 제거했다.

최종 gate PASS. hbs_rpc 단위 시험 5개, 공개 계약 시험 1개, Windows 통합 시험 21개(대역 진입점 1개 포함)가 통과했고 워크스페이스 기존 시험도 통과했다. release 라이브러리 빌드와 normal 의존 feature 확인도 성공했다.

## 수용 기준별 근거

| 기준 | 상태 | 증거 |
|---|---|---|
| 1 argv/특수 문자/entry 인자 | 이번에 테스트로 보임 | `argv_unicode_environment_and_hidden_console` |
| 2 한글·공백 실행 경로/CWD | 이번에 테스트로 보임 | 같은 시험, 대역 exe를 target 하위로 복사 |
| 3 실행 전 경로 거절 | 이번에 테스트로 보임 | `rejects_launch_before_spawn_and_keeps_original_paths` |
| 4 콘솔 없음 | 이번에 테스트로 보임 | argv 시험의 대역 자신 GetConsoleWindow=null, `both_policies_isolate_a_windowless_console_with_inheritance_control`. 창 없는 전용 콘솔을 가진 부모 대역에서 플래그 없는 자식은 콘솔을 공유함을 대조하고, 두 실제 실행 정책의 자식은 각자 독립된 콘솔과 GetConsoleWindow=null임을 확인 |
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
| 17 소유 트리 종료/drop/호스트 종료 | 이번에 테스트로 보임 | `owned_tree_explicit_drop_and_owner_process_exit_reap_descendants`, `owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended`, `owned_capture_reaps_stdout_holding_descendant_on_root_exit`. 완료 포트 없는 빈 Job도 단위 시험으로 확인 |
| 18 강제 종료 금지 | 이번에 테스트로 보임 | `cooperative_close_drop_and_caller_unwind_never_force_termination`, oversized/write-failure/stdout-close 시험, `cancelling_capture_future_obeys_the_launch_policy` |
| 19 정상 종료 | 이번에 테스트로 보임 | `close_stdin` 뒤 `wait`와 code=0 대조 |
| 20 남은 대역 없음 | 이번에 테스트로 보임 | Fixture Drop, 소유 Job 구성원 종료 대기와 빈 목록 확인, 직접 받은 PID의 프로세스 핸들에 대한 종료 사건. 이름 검색 없음 |
| 21 대역은 제품에서 제외 | 이번에 테스트로 보임 및 빌드 확인 | 대역은 integration test 내부. Cargo bin/example/feature/build script 없음. release 라이브러리 및 패키지 target 확인은 보고서 |
| 22 허용 의존과 gate | 이번에 테스트로 보임 및 gate 확인 | Cargo manifest/lock, 보고서의 normal tree·라이선스 |
| 23 비동기 대기 | 이번에 테스트로 보임 | 모든 transport 시험의 future/stream 대기. capture future 취소는 waker로 전달 |
| 24 설명 문서 | 이번 제안에 포함 | 이 문서와 컴파일되는 public surface/fixture |

이번 회차에서 직접 보강한 기준은 4, 17, 20, 22, 24다. 그 밖의 기준은 기존 시험을 최종 gate에서 다시 통과했다. 기대값의 AC·WU·ER·HC 근거는 각 시험 주석과 접점 문서에 있다.

기준 20: 대역이 알려 준 PID를 프로세스 핸들로 보관하고, 완료 API가 반환한 직후 이미 종료 상태인지 확인했다. F3 시험은 연결 해제에 의한 kill-on-close를 근거로 삼지 않으며, Connection을 살아 있게 둔 상태에서 검사한다. run 시험은 루트/자손 PID 파일과 준비 사건으로 핸들을 먼저 확보한 뒤 루트 종료를 허용한다. 기존 Fixture Drop은 실패 시에도 연결을 해제하고 Cooperative 대역에는 시험용 release 사건을 보내 종료를 기다린다.

초기 두 번째 gate에서는 종료 중인 프로세스에 대한 TerminateProcess의 ACCESS_DENIED를 처리하지 못해 실패했다. stdout을 보유한 자손 두 개 때문에 새 시험이 대기하여, 해당 실행의 descendant.txt가 기록한 PID 61412·49676만 종료했다. 종료 전 두 PID의 실행 파일이 이 worktree의 target/debug/deps/transport-028bd93efd0a24e7.exe인지 확인했다. 시스템 프로세스/창 목록이나 이름 검색을 사용하지 않았다. 대역을 종료한 뒤 시험 실행기가 실패 결과를 내고 정상적으로 끝났다. 최종 실행에서는 별도 프로세스 정리가 필요하지 않았다.

기준 21: 대역은 계속 integration test 내부에만 있다. bin/example/build script나 제품 feature를 더하지 않았다. `cargo build --release --locked -p hbs_rpc --lib` 성공 후 release rlib에서 RPC_FIXTURE_MODE, console_parent, capture_root_exits, support::peer::entry, received.jsonl 문자열이 모두 없음을 확인했다.

## 설계 결정과 이유

1. 완료 포트 알림을 다른 알림으로 대체하지 않았다. Microsoft는 Job 알림 전달을 보장하지 않으므로 해당 핸들과 대기를 모두 제거했다. 빈 Job도 알림 없이 완료하는 단위 시험이 있다.
2. 먼저 Job 전체를 종료한 다음 PID를 모으면 그 사이 사라진 구성원의 핸들을 확보할 수 없다. 따라서 Job 목록의 PID를 먼저 열고 IsProcessInJob으로 소속을 확인한 뒤 종료한다. PID 재사용 시 다른 프로세스를 종료·대기하지 않는다. 전체 시스템의 프로세스 이름/경로나 창을 읽지 않는다.
3. Job 목록은 windows 바인딩의 JOBOBJECT_BASIC_PROCESS_ID_LIST 한 슬롯만 사용한다. ERROR_MORE_DATA일 때 실제로 한 PID가 반환된 부분 목록만 처리하고, 종료 사건 뒤 다음 구성원을 조회한다. 부분 목록을 전체 목록처럼 간주하지 않는다. 트리 크기만큼 버퍼나 핸들 배열을 늘리지 않는다. 시간 기반 폴링·타임아웃·요청 재전송은 없다.
4. OpenProcess에서 TERMINATE·SYNCHRONIZE·QUERY_LIMITED_INFORMATION 권한을 확보한다. 자연 종료와 겹쳐 TerminateProcess가 ACCESS_DENIED를 반환하면, 이미 확보한 핸들의 종료 신호를 기다린다. 이 오류만으로 완료했다고 처리하지 않으며 종료 요청을 다시 보내지도 않는다. OpenProcess의 접근 실패와 그 밖의 OS 오류는 OperatingSystem이다. 최종 성공은 종료 신호 및 빈 Job 확인에 달려 있다.
5. 종료 시각의 상한을 보장하지 않는다. OS가 미완료 IO 정리를 마치지 못하면 프로세스 종료 대기가 남을 수 있다. 핸들 drop/앱 종료의 kill-on-close는 종료를 시작하는 정책이고, 그 순간 모든 자손 정리 완료를 기다리는 호출은 아니다. 이 제한과 완료 확인 방법을 문서에 적었다.
6. 콘솔 검사는 눈에 보이는 창을 만들 필요가 없다. 전용 창 없는 콘솔의 프로세스 목록을 읽어 상속을 비교한다. 플래그 없는 대조군에서 부모·자식 두 PID, 제품 경로에서 자식 자기 PID 하나를 확인했다. 네이티브 생성 경로를 가짜 함수로 대체하는 시험은 최종 구현에 남기지 않았다. 테스트는 창 생성·창 열거·스크린샷·입력 합성 없이 동작한다.
7. 매니저 결정 1의 스레드 스냅샷 범위는 바꾸지 않았다. 최초 스레드 재개는 기존처럼 스레드 ID·소유 PID만 읽고 정지 상태의 자기 자식 스레드만 연다. Cooperative의 강제 종료 금지, 사건 큐 한도 16, EOF 무시 시 대기는 유지했다.

근거 문서: [Job 알림 전달 조건](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), [Job PID 목록](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list), [IsProcessInJob](https://learn.microsoft.com/en-us/windows/win32/api/jobapi/nf-jobapi-isprocessinjob), [TerminateProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess), [프로세스 접근 권한](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights), [GetConsoleProcessList](https://learn.microsoft.com/en-us/windows/console/getconsoleprocesslist). 공개 API 계약을 참고했으며 외부 구현 코드는 복사하지 않았다.

## gate 출력

명령: `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md`.

최종 로컬 원문은 target/T014-r2-gate.log다. 아래는 최종 hbs_rpc 시험부터 마지막 요약부까지 그대로다.

```text
     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-26a693def189fedf.exe)

running 5 tests
test framing::tests::bounded_frames_and_endings ... ok
test process::tests::capture_limit_is_explicit_and_drains_the_source ... ok
test platform::implementation::tests::empty_job_finishes_without_any_completion_notification ... ok
test protocol::tests::pretty_payload_is_one_line_without_number_or_string_changes ... ok
test protocol::tests::external_shapes_and_deep_values_never_panic ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\contract.rs (target\debug\deps\contract-7ef5e690280e3a34.exe)

running 1 test
test raw_message_is_the_lossless_extension_surface ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\transport.rs (target\debug\deps\transport-028bd93efd0a24e7.exe)

running 21 tests
test rejects_launch_before_spawn_and_keeps_original_paths ... ok
test inherited_environment_preserves_and_overrides ... ok
test all_pending_finish_on_stdout_eof_before_process_exit ... ok
test both_policies_isolate_a_windowless_console_with_inheritance_control ... ok
test support::peer::entry ... ok
test owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended ... ok
test owned_capture_reaps_stdout_holding_descendant_on_root_exit ... ok
test argv_unicode_environment_and_hidden_console ... ok
test stdout_close_finishes_pending_without_killing_cooperative_child ... ok
test rpc_stderr_is_separate_and_complete ... ok
test write_failure_ends_pending_without_retry ... ok
test oversized_line_and_unread_events_are_bounded_and_fatal ... ok
test cancelling_capture_future_obeys_the_launch_policy ... ok
test malformed_input_is_visible_and_connection_continues ... ok
test reordered_responses_unique_ids_and_last_reply_survive_exit ... ok
test requests_are_sent_once_and_dropping_wait_does_not_send_cancel ... ok
test captures_bytes_stderr_numeric_exit_and_true_empty_output ... ok
test cooperative_close_drop_and_caller_unwind_never_force_termination ... ok
test duplex_ids_precision_extensions_and_explicit_notification ... ok
test pending_capacity_and_id_history_are_bounded ... ok
test owned_tree_explicit_drop_and_owner_process_exit_reap_descendants ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.78s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s


running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

all doctests ran in 1.34s; merged doctests compilation took 0.39s
   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-87aa89fe7c7f40de8a5fe2fb1a772374.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 gate의 clippy 실패 부분(target/T014-r2-gate-first.log):

```text
error: this `if` statement can be collapsed
   --> crates\hbs_rpc\src\windows.rs:95:17
    |
 95 | /                 if let Err(error) = query {
 96 | |                     if error.code() != ERROR_MORE_DATA.to_hresult()
 97 | |                         || list.NumberOfProcessIdsInList != 1
...   |
101 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
help: collapse nested if block
    |
 95 ~                 if let Err(error) = query
 96 ~                     && (error.code() != ERROR_MORE_DATA.to_hresult()
 97 ~                         || list.NumberOfProcessIdsInList != 1)
 98 |                     {
 99 |                         return Err(os("query owned tree", error));
100 ~                     }
    |

error: could not compile `hbs_rpc` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_rpc` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

두 번째 gate의 시험 실패 부분(target/T014-r2-gate-second.log). 위 기준 20에 PID 정리를 기록했다.

```text
failures:

---- duplex_ids_precision_extensions_and_explicit_notification stdout ----

thread 'duplex_ids_precision_extensions_and_explicit_notification' (49012) panicked at crates\hbs_rpc\tests\transport.rs:219:34:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- pending_capacity_and_id_history_are_bounded stdout ----

thread 'pending_capacity_and_id_history_are_bounded' (37884) panicked at crates\hbs_rpc\tests\transport.rs:428:34:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- reordered_responses_unique_ids_and_last_reply_survive_exit stdout ----

thread 'reordered_responses_unique_ids_and_last_reply_survive_exit' (73320) panicked at crates\hbs_rpc\tests\transport.rs:164:45:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- requests_are_sent_once_and_dropping_wait_does_not_send_cancel stdout ----

thread 'requests_are_sent_once_and_dropping_wait_does_not_send_cancel' (59480) panicked at crates\hbs_rpc\tests\transport.rs:310:37:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- malformed_input_is_visible_and_connection_continues stdout ----

thread 'malformed_input_is_visible_and_connection_continues' (78660) panicked at crates\hbs_rpc\tests\transport.rs:269:34:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- owned_tree_explicit_drop_and_owner_process_exit_reap_descendants stdout ----

thread 'owned_tree_explicit_drop_and_owner_process_exit_reap_descendants' (51764) panicked at crates\hbs_rpc\tests\transport.rs:580:47:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- rpc_stderr_is_separate_and_complete stdout ----

thread 'rpc_stderr_is_separate_and_complete' (66280) panicked at crates\hbs_rpc\tests\transport.rs:471:34:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- oversized_line_and_unread_events_are_bounded_and_fatal stdout ----

thread 'oversized_line_and_unread_events_are_bounded_and_fatal' (35008) panicked at crates\hbs_rpc\tests\transport.rs:544:39:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- owned_capture_reaps_stdout_holding_descendant_on_root_exit stdout ----

thread 'owned_capture_reaps_stdout_holding_descendant_on_root_exit' (22796) panicked at crates\hbs_rpc\tests\transport.rs:685:41:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }

---- owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended stdout ----

thread 'owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended' (47372) panicked at crates\hbs_rpc\tests\transport.rs:651:45:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "terminate owned process", detail: "액세스가 거부되었습니다. (0x80070005)", path: None, excerpt: [] }


failures:
    duplex_ids_precision_extensions_and_explicit_notification
    malformed_input_is_visible_and_connection_continues
error: test failed, to rerun pass `-p hbs_rpc --test transport`
    oversized_line_and_unread_events_are_bounded_and_fatal
    owned_capture_reaps_stdout_holding_descendant_on_root_exit
    owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended
    owned_tree_explicit_drop_and_owner_process_exit_reap_descendants
    pending_capacity_and_id_history_are_bounded
    reordered_responses_unique_ids_and_last_reply_survive_exit
    requests_are_sent_once_and_dropping_wait_does_not_send_cancel
    rpc_stderr_is_separate_and_complete

test result: FAILED. 10 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 58.73s

[gate] FAIL [tests]: cargo failed (exit 101)
```

이후 세 번째·네 번째 gate도 PASS였으며, 최종 코드 정리 뒤 다섯 번째 gate가 위 최종 결과다. 각각의 로컬 기록은 target/T014-r2-gate-third.log, target/T014-r2-gate-fourth.log다. 병렬 cargo 실행은 하지 않았다.

## 접점

공개 타입·함수 시그니처 변경은 없다. 접점 10의 설명을 실제 동작과 맞췄다.

| 항목 | 전 | 후 |
|---|---|---|
| OwnedTree 종료 완료 | TerminateJobObject 뒤 ACTIVE_PROCESS_ZERO 대기 | 소속을 확인한 프로세스 핸들별 종료·대기 및 빈 Job 확인. 완료 포트 없음 |
| Events의 마지막 항목 | 공개 표면 표가 마지막 Ended로 기술 | 보통 Ended. 수신 큐 초과는 마지막 Fault(QueueFull) 뒤 None이며 Ended 없음 |
| 호출자가 가정하면 안 되는 것 | 완료 시각/drop 완료 의미 및 Events 예외가 불명확 | OS IO 종료 지연, drop의 비동기 종료, 스트림 종료와 프로세스 종료의 분리 명시. 프로세스 회수 결과는 wait |

fixture 위치는 crates/hbs_rpc/tests/support/peer.rs다. 추가 모드는 console_parent·console_probe, root_exits·capture_root_exits·pipe_holder이며 모두 기존 Cargo integration-test 실행 파일 안에 있다. 상대 트랙의 호출 표면 예시는 기존 tests/contract.rs와 tests/transport.rs를 그대로 쓸 수 있다.

## 지시서와 다른 점, 남은 것

범위 밖 변경 없음. 수정 전달이 리뷰어에게 남긴 변이(큐 한도 제거, kill-on-close 제거, Job 등록/재개 순서 변경)는 수행하지 않았다. F2는 플래그 없는 대조군을 실제 대역으로 실행하는 회귀 시험으로 검증했다.

실제 hilbench·AI 에이전트·node·장비는 실행하지 않았다. 실제 데스크톱에서 눈으로 보는 검증은 수행하지 않았으며 그런 검증이 필요하면 사용자 확인 필요다. 이 회차 시험에 화면 관찰이나 실제 입력은 필요하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

추가 패키지·버전 변경·Cargo.lock 변경 없음. 기존 futures =0.3.31(일반: default-features=false, std·async-await; 개발: executor 추가), serde_json =1.0.154(default와 raw_value), windows =0.62.2를 유지했다. 기존 라이선스는 MIT OR Apache-2.0이며 gate가 Windows 그래프의 외부 50개 패키지 라이선스·출처를 통과했다.

일반 windows 의존의 명시 feature와 제품 사용처는 다음과 같다. 사용처는 모두 crates/hbs_rpc/src/windows.rs다.

| feature | 제품 사용처 |
|---|---|
| Win32_Foundation | HANDLE, WAIT_OBJECT_0, ERROR_ACCESS_DENIED·INVALID_PARAMETER·MORE_DATA |
| Win32_Security | CreateJobObjectW의 SECURITY_ATTRIBUTES 인자 바인딩을 활성화. 제품은 None을 전달하여 비상속 Job을 생성 |
| Win32_System_Diagnostics_ToolHelp | CreateToolhelp32Snapshot, THREADENTRY32, Thread32First/Next로 자기 정지 자식의 최초 스레드 선택 |
| Win32_System_JobObjects | Job 생성·제한 설정·프로세스 할당·구성원 목록 조회·핸들 소속 확인 |
| Win32_System_Threading | CREATE_NO_WINDOW·CREATE_SUSPENDED, OpenThread/ResumeThread, OpenProcess/TerminateProcess/WaitForSingleObject |

windows 기본 feature std는 유지했다(Win32 오류/핸들 바인딩 사용). 상위 Win32·Win32_System·Win32_System_Diagnostics는 위 feature의 전이 feature다. Win32_System_Console은 Windows dev-dependencies로 이동했고, 시험의 GetConsoleWindow·GetConsoleProcessList·GetStdHandle에서만 쓴다. Win32_System_IO는 완료 포트 제거로 더 이상 요구하지 않는다. `cargo tree --locked -p hbs_rpc -e normal,features`에서 일반 그래프에 Console·IO가 없음을 확인했다.

외부 구현 코드를 가져온 것은 없음. Win32는 승인된 windows 크레이트 바인딩만 사용했고 손으로 FFI나 Win32 구조체 배치를 선언하지 않았다.

요청된 `cargo tree --locked -p hbs_rpc -e normal` 출력:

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

## "연동 미검증"으로 둔 가정

새 가정 제안 없음. r1의 HC-005·155·156에 해당하는 실제 서버 전송·argv·인코딩 연동 미검증을 유지했다. 대역 통과를 실제 연동 확인으로 바꾸지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T014 r2: D:\hbstudio-wt\coord\tasks\T014-rpc-core\fix-r2.md를 읽고 수행
