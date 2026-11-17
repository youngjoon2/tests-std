# T057 r1 리뷰
- task: T057-rpc-stderr-overflow | round: 1 | reviewed_commit: 77380ecef5f53faa32421f56de62815da21dc64c
- main_at_review: 29ed7328b63d953ce145a53cefa464f9c2a1e26c | merge_tree: 3a2b6d8679207a3c49caf9122b983a2a29716c26
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- **요청 때의 main.** 9e22b2f(T049 병합 뒤)에 detached로 서서 77380ec를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 0aa5e07b7104588f40294f4154c3b7d46b603e14다. main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(13:04:45~13:08:33). PASS다. 시험 결과 줄 516개가 모두 ok, 합계 516 passed, FAILED 0이다. gate는 스스로 `-j 4`로 빌드한다.
- **판정 직전의 main.** 판정 직전에 main이 29ed732로 움직였다(T060 병합. `hbs_hilbench`의 시험 둘뿐이고 `hbs_rpc`는 건드리지 않는다). 그래서 29ed732에서도 같은 방식으로 시험 병합했다. 충돌은 없었고, 병합 트리는 3a2b6d8679207a3c49caf9122b983a2a29716c26이다. gate 결과는 아래 "gate 출력"에 적었다. 머리의 main_at_review와 merge_tree는 이쪽 값이다.
- **바뀐 경로.** 여섯이고 모두 수정 가능 경로 안이다.
  - 제품: `crates/hbs_rpc/src/lib.rs`, `queue.rs`, `rpc.rs`
  - 시험: `tests/transport.rs`, `tests/support/peer.rs`
  - 문서: `docs/interfaces/hbs_rpc.md`(허용된 보호 경로)
- **그 뒤의 main.** 두 번째 gate가 끝난 뒤 main은 다시 0984fe2로 움직였다(T052 병합. `hbs_plan`과 그 문서뿐이라 이 작업의 경로와 겹치지 않는다). 그 위에서는 시험 병합하지 않았다.
  - 매니페스트와 lock은 바뀌지 않았다. 시험 두 파일의 변경은 더한 줄뿐이고, 지운 줄이 없다. 그래서 기존 시험(`flood`의 `oversized_line_and_unread_events_are_bounded_and_fatal`, `rpc_stderr_is_separate_and_complete` 등)은 그대로다.
- **두 번째 맥락**(백업 권한이 켜진 실행)은 돌리지 않았다. 바뀐 제품 코드는 파이프와 큐이고, 파일을 열고 쓰고 지우는 코드가 아니다.

### 구현을 읽기 전에 지시서에서 센 기대(TS-5)

1. stderr만 넘칠 때: 연결이 끝나지 않고, 뒤따르는 메시지가 오고, (받은 stderr) + (알린 버린 양) = (쓴 stderr)다. 상대의 쓰기는 실패하지 않는다.
2. 버린 양은 그 뒤의 stderr 조각보다 먼저 오고, 마지막 사건 전에 그때까지의 양이 다 온다.
3. 메시지와 `Fault`의 넘침은 지금처럼 `Fault(QueueFull)`로 끝나고 `Ended`가 없다.
4. `Events`를 놓은 뒤와 전송이 끝난 뒤에도 stderr를 EOF까지 비운다. 두 종료 정책 모두다.
5. 넘치지 않을 때 stderr의 바이트와 순서는 그대로다.
6. 버린 데이터를 쌓지 않는다. 사건 큐 16, 조각 4096바이트 한도는 그대로이거나 이유가 있다.
7. 새 타이머·재시도·설정·환경 변수 읽기가 없다. `Cooperative`는 강제 종료되지 않는다.

### 코드 읽기

- **`queue.rs`.** 큐는 `Event` 전용이 되었다. 각 항목 앞에 고정 크기의 `before: StderrLoss`를 두고, 큐 뒤에 미통지 값 `pending_loss`, 누적 `total_loss`를 둔다.
  - `stderr()`는 닫혔거나, 받는 쪽이 없거나, 항목이 15개 이상이면 바이트를 저장하지 않고 센다. 아니면 조각을 넣는다(`EVENT_CAPACITY - 1`, 엄격한 사건 하나의 자리).
  - `send()`(메시지·`Fault`)는 지금처럼 16개에서 거절한다.
  - 항목을 넣을 때 그때까지의 `pending_loss`를 그 항목의 `before`로 옮긴다. 그래서 버린 양은 그 뒤의 어느 항목보다도 먼저 나온다.
  - `poll_next`의 순서는 셋이다: 앞 항목의 `before`(0이 아니면 `StderrDropped`), 그 항목, 큐가 비면 `pending_loss`. 그다음이 마지막 사건이고, 그것을 돌려줄 때 `terminal_delivered`를 세운다. 같은 잠금 안이라 stderr 계수와 마지막 사건의 경계가 선형화된다.
  - `Receiver::drop`은 남은 stderr 항목의 바이트를 버린 양에 더한다. 항목의 `before`와 `pending_loss`는 이미 `total_loss`에 들어 있으므로 다시 더하지 않는다.
  - 계수는 `checked_add`가 넘치면 `u64::MAX`와 `overflowed = true`다.
- **`rpc.rs`.** stderr 읽기 스레드는 `core.event` 대신 `core.events.stderr()`를 부르고, 넘침이나 받는 쪽 해제에서 멈추지 않는다. EOF나 읽기 오류까지 같은 4 KiB 버퍼로 읽는다.
  - 마지막 `Ended`는 `rpc-reap`이 자식 종료와 세 IO 스레드의 join 뒤에 낸다. 그래서 보통의 끝에서 stderr가 `Ended` 뒤에 남지 않는다.
  - 메시지의 넘침은 지금처럼 `core.event`의 실패 → `end(Fault(QueueFull))` → `finish(Fault)`다.
  - 새 스레드, 타이머, 재시도, 환경 변수 읽기는 없다. `terminate`와 `Cooperative`의 처리는 바뀌지 않았다.
- **공개 표면.** `Event::StderrDropped(StderrLoss)`, `StderrLoss { bytes, overflowed }`, `Connection::stderr_loss()`가 더해졌다.
  - `hbs_hilbench`의 `McpEvent::Transport`와 `hbs_agent`의 `Event::Transport`는 고치지 않았는데도 빌드되고 시험이 통과했다(gate).
  - T060이 고친 `hbs_hilbench` 시험의 `drive`도 새 사건을 다른 transport 사건과 같이 받는다(29ed732 위의 gate).

### 변이

하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_rpc`를 돌렸다. PowerShell에서 직접 돌렸고, 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록(`target\zz-t057-*.log`)은 지웠다. 시험 병합 트리는 9e22b2f 위의 것이다.

| # | 변이 | 결과 |
|---|---|---|
| Q1 | stderr도 16칸을 다 쓰게 함(엄격한 사건의 자리를 남기지 않음) | 잡힘(6개): 큐 단위 시험 다섯과 `stderr_overflow_preserves_rpc_and_reports_every_discarded_byte` |
| Q2 | 버린 바이트를 누적에만 더하고 알림용 값에는 더하지 않음 | 잡힘(6개): `mixed_overflow_reports_stderr_before_the_terminal_fault`와 큐 단위 시험들 |
| Q3 | 큐가 빈 뒤의 미통지 누락을 마지막 사건 앞에 내지 않음 | 잡힘(3개): 큐 단위 시험 |
| Q4 | 받는 쪽을 놓을 때 남은 stderr 항목을 세지 않고 지움 | 잡힘(1개): `receiver_drop_counts_unconsumed_payload_once_and_keeps_no_data` |
| Q5 | stderr 읽기 스레드가 전송이 끝나면 멈춤(결정 2 위반) | 잡힘(1개): `stderr_is_drained_after_receiver_drop_and_terminal_event` |
| Q6 | 버린 양을 다음 항목 앞에 붙이지 않음 | 잡힘(1개): `loss_precedes_later_stderr_without_using_strict_event_slots` |
| Q7 | 계수가 넘칠 때 감싸 돎(하한 대신) | 잡힘(1개): `counter_overflow_is_explicit_and_delta_can_be_exact_again` |

Q3·Q4·Q6·Q7은 프로세스 없는 큐 단위 시험만 잡는다. 통합 시험의 시나리오(받는 쪽을 쓰기 전에 놓음, 넘친 뒤 큐가 비는 경우 등)가 그 경계를 지나지 않기 때문이다. 단위 시험이 같은 큐 코드를 직접 보므로 빠진 것은 아니다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 stderr 넘침에도 연결 유지 | 확인됨 | `stderr_overflow_preserves_rpc_and_reports_every_discarded_byte`(두 정책): 쓰기를 마칠 때까지 사건을 꺼내지 않는다. 쓰기 실패 없음, 종료 원인 없음, 메시지 하나, 받은+버린=쓴 바이트(128 KiB), `Ended`. Q1·Q2 |
| 2 알리는 순서 | 확인됨 | 큐 단위 시험 둘과 통합 시험의 마지막 사건 자리의 합계 대조. Q3·Q6 |
| 3 메시지의 엄격함 | 확인됨 | 기존 `flood` 시험이 그대로 통과한다. `mixed_overflow_…`가 두 정책에서 메시지 쪽 규칙(미완료 요청 `NoResponse(QueueFull)`, 마지막 `Fault(QueueFull)`, 뒤 `None`)과 합계를 본다 |
| 4 결정 2 | 확인됨 | `stderr_is_drained_after_receiver_drop_and_terminal_event`: 두 정책 × (사건 해제 / 마지막 사건 뒤). 상대의 쓰기 성공과 누적값 128 KiB. Q5 |
| 5 넘치지 않을 때 | 확인됨 | 기존 `rpc_stderr_is_separate_and_complete`가 그대로 통과한다 |
| 6 버린 데이터를 쌓지 않음 | 확인됨 | 코드: 버린 바이트는 계수에만 더한다. 시험: `dropped_payload_storage_is_constant_for_a_sustained_burst`(4 KiB × 10,000번에도 항목 15개). 통합 시험의 입력은 128 KiB다 |
| 7 접점 10 문서 | 확인됨 | 지시서가 든 다섯 자리와 "호출자가 가정하면 안 되는 것"의 세 문장이 있다. 문서의 계수 보관 설명(항목 앞 고정 값, 미통지 하나, 누적 하나)이 코드와 같다 |
| 8 `interfaces.md` 4.10 제안 | 확인됨 | 보고서 "접점" 절 끝. 아래 관찰 2 |
| 9 매니페스트·lock, gate | 확인됨 | 변경 없음. 두 main 위에서 모두 gate PASS |

## 결함

없음.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **stderr가 큐의 15칸까지 쓰므로, 사건을 늦게 비우면 메시지 둘로도 연결이 끝난다.**
   - 고치기 전보다 나빠진 경우는 없다. stderr는 이제 연결을 끝내지 않고, 같은 입력에서 큐의 항목 수는 늘 전과 같거나 적다.
   - 그래도 stderr가 15칸을 채운 채 호출자가 비우지 않으면, 메시지가 쓸 수 있는 자리는 하나다. 그 사이 메시지가 둘 오면 `QueueFull`로 끝난다. stderr가 없었다면 16칸이다.
   - 지시서 "문제"의 제품 위험(화면을 그리느라 사건을 늦게 비우면 실행 관찰이나 AI 대화가 끊긴다)은 이 몫만큼 남는다.
   - 접점 문서는 "아직 stderr 누락이 없다는 이유로 사건을 늦게 비워도 된다고 가정하지 않는다"고 적었다. 사건을 비우는 책임은 받는 쪽(T053 결정 7의 모델 계층)에 있다.
2. **`interfaces.md` 4.10의 제안 문장은 구현과 맞는다.** 다만 두 가지를 덧붙여 둔다.
   - 지금 4.10의 둘째 줄 "받은 값은 바꾸지 않고 넘긴다. 어긋난 입력은 버리지 않고 구분되는 오류로 올린다."는 stderr를 버리는 새 약속과 함께 읽힌다. 제안 문장은 그 줄을 고치지 않고 새 문장을 더한다. 그 줄에 stderr의 예외를 적을지는 매니저가 정할 일이다.
   - 제안의 "누락 알림은 뒤이어 전달하는 stderr 조각과 마지막 사건보다 먼저 온다"는 사실이다. 구현은 그보다 넓어서, 뒤이어 오는 메시지·`Fault` 앞에도 그때까지의 누락을 먼저 낸다.
3. **개발자 보고의 첫 gate 실패**(`job_tests.rs:112`)는 T060이 고친 경쟁과 같은 단정이다. 이 리뷰의 gate에서는 두 main 모두에서 나지 않았다.

## 확인하지 못한 것과 이유

- 실제 hilbench와 에이전트 어댑터가 stderr에 얼마나 쓰는지, 받는 쪽이 닫힌 stderr에 어떻게 하는지: 문서에 없다(지시서의 추측 금지). 이 작업은 이제 받는 쪽을 닫지 않는다.
- 받는 쪽(`hbs_hilbench`, `hbs_agent`, 모델 계층)이 `StderrDropped`를 보이는 일: 범위 밖이다.
- 백업 권한이 켜진 맥락: 위 "시험 병합과 gate"의 이유로 돌리지 않았다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 줄은 줄였다.

요청 때의 main 9e22b2f, 시험 병합 트리 0aa5e07b, `-ChangeBase 9e22b2fa153b2bc16cc60adb830f0865f64409f7`, 13:04:45~13:08:33. 시험 결과 줄 516개 모두 ok, 합계 516 passed, FAILED 0:

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\brief.md; change-base=9e22b2fa153b2bc16cc60adb830f0865f64409f7
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

판정 직전의 main 29ed732, 시험 병합 트리 3a2b6d86, `-ChangeBase 29ed7328b63d953ce145a53cefa464f9c2a1e26c`:

13:11:09~13:12:48. 시험 결과 줄 519개 모두 ok, 합계 519 passed, FAILED 0:

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\brief.md; change-base=29ed7328b63d953ce145a53cefa464f9c2a1e26c
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
