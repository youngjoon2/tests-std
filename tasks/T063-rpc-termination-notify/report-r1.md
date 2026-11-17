# T063 r1 보고
- Instruction-Rev: 10
- task: T063-rpc-termination-notify | round: 1 | status: done
- branch: task/T063-rpc-termination-notify | commit: bf6ea0251b0c4be7c4edfa5cf6aafbff1a30f36d | gate: PASS

## 변경 요약

사건·대기 요청·자식 종료와 독립된 최초 전송 종료 신호를 추가하고 `Connection` → `McpClient` → `Session` → 기존 `EventDriver` → `RunChanges` → `RunService`의 포그라운드 게시로 연결했다. stdout만 닫힌 채 자식과 stderr가 살아 있어도 연결 끊김과 원래 이유가 게시되고 엔터티 알림이 나간다. job 상태·기록·영구 저장 바이트와 기존 사건 순서·끝·stderr 누락 규칙은 유지한다.

최종 gate의 `test result` 합계는 694개 통과, 실패 0개다. 새 제품 스레드·Task·타이머·폴링·의존성은 없다. 변경 19개 파일은 허용 범위 안이며 작업 트리는 커밋 후 깨끗하다.

## 수용 기준별 근거

| 기준 | 시험·관찰 근거 |
|---|---|
| 1·2 | `hbs_rpc/tests/transport/termination.rs::idle_stdout_termination_is_independent_of_events_and_reaping_for_both_policies`. Cooperative/OwnedTree × Events 유지/해제 네 조합. 시작 장벽 뒤 stdout만 닫고 자식·stderr를 해제 장벽에 남긴다. 대기 요청·사건 소비 없이 StdoutClosed, getter와 동일, 자식 생존·wait 미완료·Ended 부재를 확인한다(결정 1~3). |
| 3 | 같은 파일 `queue_full_notifies_without_consuming_events_and_preserves_the_terminal_fault`. QueueFull 신호와 getter·마지막 Fault의 이유가 같고, Ended 없이 스트림이 끝난다(결정 1~3). |
| 4 | `hbs_rpc/src/termination.rs::independent_waiters_late_waiters_and_dropped_waiters_keep_the_first_reason`. 두 관측자의 실제 wake를 각각 확인하고, 해제한 셋째 관측자는 다른 둘을 취소하지 않는다. 늦은 관측도 최초 이유를 받고 후속 이유는 덮지 않는다. `repoll_replaces_the_observers_waker_without_adding_registrations`는 waker 교체·중복 등록 방지를 확인한다(결정 4). |
| 5 | 첫 통합 시험에서 신호를 보관한 채 wait·마지막 Ended까지 회수한다. `retained_signal_does_not_retain_owned_tree_or_cooperative_stdin`은 아직 미완료인 신호를 보관하고 Connection을 해제한다. Cooperative는 stdin EOF 뒤에도 상대가 장벽에서 살아 있음을 확인한 후 자발적 종료를 허용하고, OwnedTree는 자손까지 회수한다. 신호는 두 경우 OwnerDropped이며 이후 사건도 끝까지 회수된다(결정 5, HB-1). |
| 6 | 기존 transport flood·stderr 누락·종료 위치 시험은 기대값 변경 없이 gate에서 통과했다. 기존 사건/큐 구현은 변경하지 않았다(결정 3). |
| 7 | `hbs_hilbench/src/termination_tests.rs::session_signal_forwards_idle_stdout_closure_before_process_exit`는 prepare를 끝낸 뒤 stdout만 닫고, 신호와 end_reason의 동일성·Ended 부재·보관한 신호와 close 완료를 확인한다. `retained_session_signal_does_not_keep_session_or_stdin_alive`는 stdout을 닫기 전 미완료 신호를 보관하고 Session을 해제하여 OwnerDropped와 stdin EOF, 마지막 Ended를 확인한다(결정 5·7). |
| 8 | `hbs_project/src/run/tests.rs::gpui_service_publishes_idle_termination_without_events_or_requests`. 모든 연결·시작 요청을 완료한 뒤 사건 송신자를 유지하고 종료 이유와 독립된 신호만 바꾼다. 포그라운드 Disconnected(Transport(StdoutClosed)), 게시 후 엔터티 알림, Running job을 포함한 전체 snapshot·저장 파일 바이트·사건 이력 불변을 확인한다. 추가 조회·취소·요약 요청도 없다(결정 8, T053 결정 7, HC-108). 아래에 통지 연결 제거 시 실패 증거를 붙였다. |
| 9 | 위 시험은 `TestAppContext::run_until_parked()`만 사용하고 시각 전진·sleep·타이머·주기적 조회가 없다. 기존 driver의 future 깨움이 기존 RunChanges를 깨운다(결정 6, PF-4). |
| 10 | `docs/interfaces/hbs_rpc.md`의 공개 표면·전송 종료 통지 절·MCP 표면·호출자가 가정하면 안 되는 것에 시점, 복제, 늦은 구독, 수명과 세 가지 금지 가정을 명시했다. |
| 11 | `docs/interfaces/hbs_hilbench.md` 9.1에 그대로 전달하는 표면을 추가했다. `hbs_project.md` 머리말·7절·9절·10.6·10.7에서 남은 통지 한계를 제거하고 실제 신호 경로를 기록했다. |
| 12 | 아래 매니저 요청에 `docs/architecture/interfaces.md` 4.10의 제안 문장을 적었다. 그 파일은 수정하지 않았다. |
| 13 | Cargo.toml·Cargo.lock 변경 없음. 기존 futures만 사용하며 최종 gate의 의존·경로 검사가 통과했다. |

추가 경계 시험(`hbs_project/src/run/events.rs`):

- `termination_after_stream_end_still_notifies_and_next_connection_is_independent`: 사건 스트림이 먼저 끝나도 늦은 종료 신호가 RunChanges를 깨우고 원래 이유를 보존한다.
- `termination_is_observed_on_attachment_and_does_not_stop_event_drain`: 이미 끝난 신호를 붙여도 바로 관측하고, 이후 stderr를 계속 소비하며 스트림 해제는 앞당기지 않는다.
- `old_termination_cannot_overwrite_new_attachment_while_polling`: 이전 스트림의 종료 신호를 poll하는 도중 새 연결이 붙는 순서를 주입한다. 이전 이유가 새 연결의 Connected 상태를 덮지 않는다.

## 설계 결정과 이유

`TerminationSignal`은 `Future<Output = EndReason> + Clone + Send + 'static`이다. 별도 상태에는 최초 이유와 각 관측자의 weak waker 등록만 있고 Core·Connection·프로세스 소유자는 없다. 이유 검사와 waker 등록은 같은 잠금 아래에서 하여 깨움을 놓치지 않는다. 복제는 독립된 등록을 쓰고, 해제는 자기 등록만 제거한다. `Core::end`가 최초 이유를 저장한 뒤 통지 상태에 게시하며, 깨움은 잠금 밖에서 실행한다. 사건 큐의 용량·소비·해제와 무관하며 새 스레드를 만들지 않는다.

MCP와 hilbench는 같은 구체적 신호 타입을 그대로 돌려주므로 해석·상태 변환이나 일반 futures 의존 추가가 필요 없다. CLI 요청에는 표면을 붙이지 않았다. ACP 사용부는 범위 밖이라 변경하지 않았다.

프로젝트 내부 Backend의 연결 결과는 사건 스트림과 종료 future를 함께 넘긴다. 기존 EventDriver가 둘을 구동하며, 종료 신호는 연결 상태만 갱신하고 기존 RunChanges를 깨운다. RunService의 스냅샷 준비·합치기·포그라운드 교체·notify 구현은 그대로 사용한다. 신호 뒤에도 사건 소비를 계속하고, 스트림이 먼저 끝나도 종료 대기는 유지한다. 새 연결이 붙은 뒤 이전 종료가 준비되는 경쟁은 attach와 같은 잠금 안에서 새 pending 연결을 검사하여 막았다. 세션·프로세스를 붙잡는 추가 관측 작업은 없다.

자식 시험은 기존 T040/T056 감독 아래에서 수행한다. stdout 닫기와 종료 허용을 OS 사건 장벽으로 나눴으며 성공한 케이스 폴더는 기존 감독 정리 규칙을 따른다. 실제 hilbench·장비·네트워크·sleep은 사용하지 않았다. 제품 설정·환경 변수·fallback도 추가하지 않았다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T063-rpc-termination-notify\brief.md
```

첫 gate도 통과했으나 재연결 경계와 미완료 신호의 세션 해제 시험을 보강했으므로 최종 트리에서 다시 실행했다. 아래는 최종 gate의 모든 `test result` 행과 마지막 요약부 원문이다.

```text
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.20s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.60s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.66s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.94s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.39s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.97s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.65s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.74s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.26s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.23s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.79s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.41s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.31s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 87 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.50s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.87s
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.80s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-723dac8686f145c9b119ad6293753356.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

수용 기준 8의 수정 전 실패 확인: `EventDriver`의 두 `self.poll_termination(cx)` 호출만 임시 제거해, 종료 이유는 읽히지만 독립 신호는 소비하지 않는 이전 동작을 재현했다. 다른 사건·요청·시험은 그대로 두었다. 다음 명령은 exit 101로 실패했다.

```text
cargo test --locked -j 4 -p hbs_project --lib run::tests::gpui_service_publishes_idle_termination_without_events_or_requests -- --exact --nocapture
running 1 test

thread 'run::tests::gpui_service_publishes_idle_termination_without_events_or_requests' (68500) panicked at crates\hbs_
project\src\run\tests.rs:667:9:
assertion `left == right` failed: idle termination must publish to the foreground
  left: Connected
 right: Disconnected(Transport(StdoutClosed))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
run fixture cleanup: 다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다. (os error 32)
test run::tests::gpui_service_publishes_idle_termination_without_events_or_requests ... FAILED

failures:

failures:
    run::tests::gpui_service_publishes_idle_termination_without_events_or_requests

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 85 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p hbs_project --lib`
```

임시 변경은 finally에서 원래 바이트로 복원했고 복원 전후 SHA256 일치를 확인했다(`11B026B61B6491B8DF2989720D0ACF8DF306BCB5B2CA38DD0106E63A889DC2A6`). 이후 최종 gate는 복원된 정상 연결과 추가 경계 시험을 사용했다. 임시 변경은 커밋하지 않았다. 의도적 실패 때 fixture 정리가 파일 공유 오류를 기록했으며, 실패 진단 산출물은 TS-12에 따라 자기 target 아래에 남겼다. 자식 프로세스 없는 창 없는 시험이었다.

## 접점

| 접점 | 전 | 후 | 소비자 fixture |
|---|---|---|---|
| 10 프로세스·JSON-RPC | Connection과 McpClient에 동기 `end_reason()`만 제공 | 각각 `termination() -> TerminationSignal` 추가. 최초 이유 자체를 기다리고 복제·늦은 대기를 지원하며 소유권을 늘리지 않음. 기존 Events와 wait 계약 유지 | `crates/hbs_rpc/tests/transport/termination.rs`, `tests/support/peer.rs`, `tests/contract.rs` |
| 7 hilbench 세션 | `Session::end_reason()`만 제공 | `Session::termination() -> hbs_rpc::TerminationSignal` 추가. 같은 신호·같은 값 그대로 전달. CLI 변화 없음 | `crates/hbs_hilbench/src/termination_tests.rs`와 inspect_tests의 test-only peer |
| 2 실행 상태·gpui 서비스 | 사건 없이 종료 getter만 변하면 RunObserver 직접 조회에는 보이지만 자동 포그라운드 통지가 없었음 | 공개 타입·메서드는 그대로. 독립 신호가 기존 EventDriver/RunChanges에 연결되어 같은 RunService snapshot/notify로 게시됨. job 기록·게시 순서·변화 합치기 유지 | `crates/hbs_project/src/run/tests.rs`의 새 gpui 회귀 시험과 events.rs의 세 경계 시험 |

세 접점 문서에 전과 후와 보장을 반영했다. 확정 접점에 더하는 변경으로 리뷰·병합 승인을 요청한다.

## 지시서와 다른 점, 남은 것

없음. 수용 기준 1~13을 구현·검증했다. 창 실행·화면/창 상태 읽기·데스크톱 입력 합성은 하지 않았다. 실제 외부 AI 실행 파일이나 hilbench를 찾거나 실행하지 않았다. 새 UI 그리기와 실제 입력 검증은 이번 범위에 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. hbs_hilbench 일반 futures 의존의 승인은 사용할 필요가 없어 적용하지 않았다. 기존 hbs_rpc/hbs_project의 futures와 기존 시험용 의존만 사용했다. 외부 코드를 가져오지 않았으며 새 코드와 test-only Win32 장벽은 직접 작성했다. Zed의 비허용 모듈은 열거나 복사하지 않았다. gate의 라이선스·출처 검사가 통과했다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. stdout을 닫고 남는 일이 실제 hilbench에서 언제 생기는지는 주장하지 않는다. 기존 연동 미검증과 MCP mock/HW 결과 구분을 유지한다. 대역 통과를 실제 연동 완료로 세지 않는다.

## 매니저에게 요청

`docs/architecture/interfaces.md` 4.10은 범위 밖이므로 수정하지 않았다. 병합 시 다음 한 줄을 독립 보장으로 추가하는 것을 제안한다.

> 연결의 종료 이유가 처음 정해지면 사건 스트림·자식 회수·대기 요청과 독립된 복제 가능한 종료 신호가 관측자를 깨운다. 값은 end_reason과 같고, 늦게 기다려도 같은 이유를 받으며 한 관측자의 해제는 다른 관측자에 영향을 주지 않는다. 신호는 연결·세션·프로세스 소유권을 늘리지 않고 폴링·타이머·새 스레드를 만들지 않는다. MCP 클라이언트와 hilbench 세션은 이 신호를 그대로 전달한다(T063).

같은 절의 “호출자가 가정하면 안 되는 것” 끝에 다음을 추가하는 것을 제안한다.

> 종료 신호가 오면 프로세스가 끝났다. 종료 신호 뒤에 Ended가 곧 온다. 종료 신호가 오면 사건을 모두 받았다.

그 밖의 요청 없음.

## 사용자 지시

> [dev-b] T063 r1: D:\hbstudio-wt\coord\tasks\T063-rpc-termination-notify\brief.md를 읽고 수행
