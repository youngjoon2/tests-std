# S1-3 보고
- rev: 14 | package: S1-3 | status: done
- branch: pkg/S1-3 | commit: 9b86cd6b58b49bcc1381283822a84572bfff5640 | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S1-3\report.md`를 쓰지 못하게 막아서, brief의 "보고" 절대로 같은 내용을 이 메시지에 넣는다. 그 파일은 만들어지지 않았다.)

## 변경 요약

계약 20의 골격 자리를 모두 채웠다. `hbs_rpc`에 `NotInThisStage`가 없다(갈래와 다섯 자리 모두).

- `connect_device`: `connect`와 같은 실행과 스레드 넷에 받는 쪽 분류를 더한다(`rpc::start(spec, Some(policy))`).
- 보내는 칸(`Connection::request_in`, `rpc.rs`):
  - 송신 대기열 16칸 밖에 `Urgent` 송신 칸 1, `MAX_PENDING_REQUESTS` 밖에 긴급 대기 칸 1을 둔다.
  - 쓰는 스레드는 프레임과 프레임 사이에서만 칸을 고르고, `Urgent`를 먼저 꺼낸다.
  - `request`, `notify`, `respond`, `Server::respond`는 `Normal`이다.
  - 긴급 대기 칸이 차 있으면 `PendingLimit`, 긴급 송신 칸이 차 있으면 `QueueFull`이다. 둘 다 보내기 전이고 id를 쓰지 않는다. id 열은 하나다.
- `reap_within`: `wait`의 완료 future를 복제해 `wait_until`로 호출 스레드에서 기다린다. `StillRunning`이면 복제본만 놓는다.
- 받는 쪽 분류(`queue.rs`):
  - `Normal`은 16칸, `Urgent`는 17칸까지 넣는다. 도착 순서는 바꾸지 않는다.
  - `Lossy` 메시지와, `Message::parse`가 거절한 줄의 사건은 빈칸이 `LOSSY_HEADROOM`(8) 이상일 때만 넣는다. 아니면 버리고 센다.
  - 버린 수는 다음 사건 앞과 마지막 사건 앞에 `Event::Dropped`로 알린다. 칸을 쓰지 않는다.
  - `dropped()`는 누적값이다. 넘치면 `u64::MAX`에 머물고 `overflowed`가 유지된다.
  - `connect`로 만든 연결은 분류가 없다. 예전 규칙 그대로이고 아무것도 버리지 않는다.
- `serve_stdio`와 `Server`(`server.rs`):
  - 프로세스마다 한 번 성공한다. 스레드는 둘이다(stdin 읽기, stdout 쓰기).
  - EOF는 읽기 스레드가 본다. 그 스레드가 `InputClosed`를 처음 이유로 정하고, 종료 신호를 깨우고, `Ended(InputClosed)`를 마지막 사건으로 낸다.
  - 입력이 끝나도 출력은 `close_output()`이나 쓰기 실패까지 열려 있다.
  - `close_output()`은 받아 둔 답을 다 쓴 뒤 이 프로세스의 stdout 핸들을 실제로 닫는다. 그래서 부모가 EOF를 본다.
- 수용 기준 7: `windows.rs`의 `drain_members` 결함 (1)을 고쳤다. 회차마다 구성원 목록 전체를 받고, 목록의 구성원을 모두 핸들로 잡은 뒤에 끝내고 기다린다. (2)는 계약 10대로 뒀다. 근거는 "수용 기준별 근거" 7에 있다.
- 시험:
  - 자체 감독기를 지웠다: `tests/support/bounded.rs`, `bounded_tests.rs`, `worker_output.rs`.
  - 프로세스를 띄우는 시험은 모두 `hbs_testkit::supervise` 아래에서 돈다. 공통 부분은 `tests/support/kit.rs`에 있다(한도, `supervised(name)`, `directory(prefix)`).
  - 새 시험 모듈: `tests/transport/device.rs`(5개), `served.rs`(2개).
  - 새 단위 시험: `queue.rs` 4개, `rpc.rs` 2개, `windows.rs` 2개. `windows.rs`의 기존 시험 2개는 새 목록 표현에 맞췄다.
  - 시험 상대 `tests/support/peer.rs`에 모드 `lanes`, `serve_eof`, `serve_intake`, `held_reply`를 더했다.
- 그 밖:
  - `framing::line`이 오류에 적을 스트림 이름을 받는다. 받는 쪽은 `stdin`으로 적는다.
  - `queue::Sender::send`는 거절한 사건을 돌려준다. 그래서 `QueueFull` 발췌는 거절할 때만 만든다(전에는 사건마다 512바이트를 복사했다).

## 수용 기준별 근거

1. 계약 문서의 "물결 1의 `hbs_rpc` 꾸러미가 닫는 것(ACC-1.3)" 항목.
   - 사건으로 촉발하는 프로세스 시험이 `hbs_testkit::supervise` 아래에서 돈다. 모든 프로세스 시험의 첫 줄이 `if supervised("<전체 이름>") { return; }`이다. 감독기는 작업자가 바로 그 시험에 들어갔는지 기록으로 확인한다.
   - 받는 쪽의 EOF를, 받는 스레드가 막혀 있는 동안 본다: `served::the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers`.
     - 상대의 주 스레드는 release 사건에 막혀 있고, 사건을 하나도 꺼내지 않는다.
     - 그동안 상대의 감시 스레드가 `server.termination()`으로 `InputClosed`를 받고 eof 사건을 켠다. 시험은 상대가 살아 있는 동안 그것을 본다.
     - 풀린 뒤 상대가 단언하는 사건 순서: `Message(work)`, `Message(note)`, `Ended(InputClosed)`, `None`.
     - 상대는 EOF 뒤에 `work`에 답하고, 시험이 그 답을 받는다.
     - `close_output` 뒤에 시험의 종료 신호는 `StdoutClosed`이고, 이때 상대는 아직 살아 있다.
     - `close_output` 뒤의 `respond`는 `Closed`다. `Server`를 놓은 뒤의 `serve_stdio`는 `AlreadyServing`이다.
   - 자식의 종료와 거절 경로.
     - `device::a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones`: 긴급 요청이 `NoResponse(StdoutClosed)`로 끝나고, `reap_within`은 `Exited(0)`이며, 그 뒤 두 칸 모두 `Closed`다. 상대의 수신 기록에 요청은 한 번 있다.
     - 거절(홍수 시험): 33번째 `Normal` 요청은 `PendingLimit`, 대기열이 찬 때의 `notify`는 `QueueFull`, 두 번째 긴급 요청은 `PendingLimit`이다.
     - 기한이 지난 긴급 요청은 긴급 칸을 지킨다(`Elapsed` 시험).
     - served 시험의 `Closed`와 `AlreadyServing`(위).
   - 홍수 속의 `Urgent` 요청: `device::an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood`.
     - 상대가 stdout(`log` 알림, JSON이 아닌 줄)과 stderr로 홍수를 내는 동안, 시험은 사건을 하나도 꺼내지 않는다.
     - 상대는 요청 15개를 읽은 뒤, 250 KiB인 16번째 프레임의 첫 바이트를 받고 멈춘다. 이 프레임은 파이프보다 커서 쓰는 스레드가 그 안에 머문다.
     - 시험이 `Normal` 요청 16개를 더 넣으면 32개가 걸린다(대기열 16, 쓰는 중 1, 읽힌 15).
     - 그다음 넣은 긴급 요청(`rpc:33`)은 상대의 수신 기록에서 17번째 줄, 즉 쓰던 프레임 바로 다음이다. 그 응답이 홍수를 지나 온다. 일반 요청 32개는 그대로 대기 중이다.
   - 버린 것을 센다.
     - 홍수 시험: 상대가 쓴 수와 아래 세 합이 각각 정확히 같다. `log` 사건 + `dropped.messages`, 형식 위반 사건 + `dropped.faults`, stderr 바이트 + `StderrDropped`. `Dropped` 사건의 합은 `dropped()`와 같고, 두 수 모두 0보다 크다.
     - `device::each_receive_class_meets_its_own_limit_in_an_unread_queue`: 꺼내지 않은 큐에 알림 24개를 보낸다.
       - `Lossy`: 9개가 오고, 그다음 `Dropped{15}`, `Ended(StdoutClosed)`다. `dropped()`는 15다.
       - `Normal`: 16개가 오고, 마지막 `Fault(QueueFull)`로 끝난다.
       - `Urgent`: 17개가 오고, 마지막 `Fault(QueueFull)`로 끝난다.
     - `served::the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one`: 받는 쪽에서 `n0`..`n15`, `Dropped{5}`, 긴급 요청(예약 칸), `Dropped{3}`, `Ended(InputClosed)` 순이다. 상대가 단언하고 답한다.
   - "속성 시험은 `failure_persistence: None`": 이 꾸러미에는 속성 시험이 없다. 계약 20이 요구하지 않고, `hbs_rpc`는 proptest에 의존하지 않는다(의존성 변경도 없음).
2. `NotInThisStage`는 `crates/hbs_rpc`에서 0건이다. 이 크레이트에는 그것을 확인하던 골격 시험이 없었다. `tests/contract.rs`의 시그니처 시험은 그대로이고, 동작은 위의 새 시험이 본다.
3. 핵심 gate PASS. 선택은 `hbs_rpc`와 `crate` 항목인 `hbs_simhost`, `hbs_cli`다(아래 출력).
4. 시험 옮기기.
   - 기존의 감독받던 프로세스 시험 42개는 감독 줄만 바꿨다: transport 25, termination 3, mcp 13, `src/mcp/tests.rs` 1. 단언과 기대값은 그대로이고 모두 통과한다.
   - `windows.rs`의 `changing_membership_is_neither_an_error_nor_completion`은 전에 감독 없이 프로세스를 띄웠다. 이제 감독 아래에서 돈다.
   - 지운 것은 자체 감독기의 회귀 시험 10개(`bounded_tests.rs`)다. 지운 감독기 자신을 시험하던 것이고, 같은 성질은 `hbs_testkit`의 시험이 본다(`hbs_testkit.md` 11절).
   - `block_on`의 "waiting at" 진단과 그 시험도 지웠다. `supervise`의 실패 문구가 무엇을 기다렸는지와 작업자 출력의 꼬리를 담는다.
5. 실제 시간 한도가 지나는 프로세스 시험은 둘뿐이다.
   - `device::an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply`.
     - 상대가 요청을 받았다고 알린 뒤, 답을 장벽 뒤에 잡는다.
     - 그동안 `wait_until(100 ms)`는 `Elapsed`다. 요청은 대기 중이고 긴급 칸을 지킨다.
     - 장벽이 열리면 같은 future가 응답을 받는다. 수신 기록은 `held`, `after`뿐이다.
   - `device::reap_within_reports_a_held_child_as_running_and_then_its_exit`.
     - 처음에는 `StillRunning`이다. 이때 자식은 살아 있고, EOF를 보지 않았고, 연결은 끝나지 않았다.
     - `close_stdin`과 release 뒤에는 `Exited(0)`이다.
   - 두 시험 모두 관측한 순서로 단언하고, 걸린 시간은 단언하지 않는다. sleep은 없다.
   - 그 밖의 대기 한도는 60 s다. 결과가 이미 오는 중이라 지나지 않는다. `contract.rs`의 프로세스 없는 시험은 계약이 적은 그대로다.
6. 별도 검토는 주도 세션의 몫이다.
7. `drain_members`. 계약 10의 보장은 "완료 확인은 오류 없이 끝난 terminate 또는 wait로 한다"와 "구성원을 핸들로 고정해 종료·대기하고 빈 Job을 확인한 뒤"다.
   - (1)은 결함이다.
     - 실패 방식: 한 칸 목록에서 하나를 끝내고 다시 묻는다. 그 구성원이 중첩 kill-on-close Job의 마지막 핸들을 쥐었다면, 같이 끝나는 구성원은 신호되기 전에 목록에서 빠진다. 그래서 `(0,0)`이 나오고 `terminate`가 Ok를 돌려줄 때 그 구성원은 아직 끝나지 않았다.
     - 재현: `a_member_ended_by_the_end_of_another_member_is_waited_for`(실제 목록만 쓴다). 옛 방식으로 바꿔 5회 돌렸더니 5회 모두 `assertion failed: inner.signaled()`로 실패했다. 고친 코드는 통과한다.
     - 결정적 시험: `every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it`. 다음 목록이 구성원을 빼먹는 상황을 주입한다. 옛 방식에서는 칸 질의가 `[1,1,1]`(기대 `[1,2,2]`)이고 두 번째 구성원이 살아 있다.
   - (2)는 결함이 아니라고 봤다. 계약 10이 그 동작을 정한다: Changing이면 yield_now 뒤 다시 묻고, 두 수가 모두 0인 성공 결과에서만 완료로 표시한다. 그래서 유지했다.
     - 새 구조에서 `Changing`은 잡을 것이 없는 회차다. 세었지만 목록에 없는 구성원, 또는 목록에 있지만 이미 끝남을 본 구성원뿐인 경우다.
     - 완료는 여전히 `(0,0)`뿐이다.
   - 계약 10의 나머지 성질은 그대로다: `IsProcessInJob` 확인, 재사용된 id는 건드리지 않음, 중간 OS 오류에서 멈춤, 완료 포트·타이머·sleep 없음, 다시 부르면 Ok.

## 설계 결정과 이유

- **여유 칸 8(`EVENT_CAPACITY / 2`).** 넣기 전에 빈칸이 8 이상일 때만 넣는다("이만큼 칸이 비어 있을 때만 넣는다"를 글자대로 읽었다). 그래서 빈 큐에는 lossy 항목이 9개까지 들어간다.
  - 이유: lossy 항목만으로는 큐가 절반 남짓까지만 찬다. 그래서 넘치면 연결을 끝내는 `Normal` 사건은 언제나 계약 10 연결의 절반 이상의 칸을 가진다.
- **예약 칸은 순서를 바꾸지 않는다.** 받는 쪽은 사건을 도착 순서대로 낸다.
- **`Events`를 놓은 뒤.**
  - 그 뒤 도착한 lossy 항목은 누적값에만 세고, 연결을 끝내지 않는다.
  - `Normal`·`Urgent`는 계약 10처럼 `QueueFull`로 끝난다.
  - 놓을 때 큐에 남은 lossy 항목은 `dropped()`에 세지 않는다. 분류 규칙이 버린 것이 아니고, 호출자가 스트림과 함께 놓은 것이기 때문이다.
- **같은 사건 앞에 보고가 둘이면** `StderrDropped`를 먼저 낸다. 계약은 이 순서를 정하지 않는다.
- **받는 쪽의 끝.**
  - 받는 쪽 `Core`에는 writer가 없다. 그래서 입력의 끝(EOF, 읽기 오류, 큐 초과)이 출력을 닫지 않는다.
  - 받는 쪽의 쓰기 실패는 계약 10처럼 전송을 끝낸다. 그것이 처음 이유이면 끝난 이유는 `Fault(Write)`다.
  - 읽기 스레드가 unwind하면(예: `classify`가 panic) 가드가 `Fault(Worker)`와 `Ended`로 스트림을 끝낸다.
- **`close_output`이 stdout을 닫는 방법(Windows).**
  - std의 stdout 잠금 아래에서 flush한다.
  - `SetStdHandle(STD_OUTPUT_HANDLE, NULL)`로 std에게서 핸들을 거두고, stderr가 같은 핸들이면 그것도 거둔다. 그다음 `CloseHandle`한다.
  - 이유: std는 쓸 때마다 `GetStdHandle`을 부른다. 거두지 않으면 그 뒤의 `print!`가 재사용된 핸들 값에 쓸 수 있다. 거둔 뒤의 `print!`는 아무것도 쓰지 않는다.
  - `SetStdHandle`은 자체 extern 선언이다. windows 크레이트에서는 `Win32_System_Console` 기능이 필요한데, 그 기능은 dev 의존에만 있다. manifest는 바꿀 수 없다. `@spawn` 크레이트라 extern 블록이 허용된다.
  - 프레임은 stdout 잠금 하나 안에서 쓰고 flush한다. 그래서 다른 스레드의 `print!`가 프레임 가운데를 끊지 못한다.
- **`serve_stdio` 시작.**
  - stdin과 stdout 핸들이 없으면 `OperatingSystem` 오류다. 그대로 두면 std가 EOF를 돌려주거나 쓰기를 조용히 버리기 때문이다.
  - 한 번만 성공하게 하는 표시는 `AtomicBool`이다. 읽기 스레드를 띄우기 전에 실패하면 표시를 풀어 둔다. 쓰기 스레드에서 실패하면 잡힌 채로 둔다(stdin은 이미 쓰였다).
- **`Server`를 놓으면 `close_output`과 같다.** 계약에 없는 동작이다. 놓을 때 닫지 않으면 쓰기 스레드가 stdout을 쥔 채 남는다.
- **`drain_members`.**
  - 목록 버퍼의 머리 크기는 `offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList)`로 정한다.
  - `ERROR_MORE_DATA`는 id가 하나 이상 왔을 때만 부분 목록으로 받는다. 그 목록은 몇 개인지를 알 때만 쓰고, 칸을 키워 다시 묻기 전에는 아무것도 끝내지 않는다.
  - 끝남을 본 핸들은 정리가 끝날 때까지 쥔다. 그래서 그동안 목록에 같은 id가 보이면 같은 프로세스다.
- **시험 한도**는 case 120 s, reap 30 s다. `supervise`에 넘기는 이름은 문자 그대로 적는다.
- **홍수 시험이 스케줄링에 기대지 않게 한 것.**
  - 상대는 16번째 프레임의 바이트를 받은 뒤에 멈춘다. 그래서 쓰는 스레드가 그 프레임을 이미 꺼냈다는 것이 확인된다.
  - 상대는 홍수가 종류마다 32개(큐 전체보다 많음)를 쓴 뒤에야 시험을 풀어 준다.
- **추가 검증.**
  - 전체 `hbs_rpc` 시험을 6회 연속 돌렸고 모두 통과했다.
  - 시험 실행 파일을 4개씩 동시에 3회 띄웠고, 12회 모두 통과했다.
  - 변이 시험: 쓰는 스레드가 `Normal`을 먼저 꺼내게 하면 홍수 시험이 실패한다("frame 16: normal != urgent"). 받는 쪽 `Core`에 writer를 주면 served 시험 둘이 실패한다. 두 변이 모두 되돌렸다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-3\scope.txt base=b1c98611c74f501f4da5f50f3f5f09b7ba33e7ee; 20 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 20 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 389 files outside legacy/ (389 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 43 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_rpc]; crate entries [hbs_simhost, hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 224 file(s) from 24 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

43건의 `NotInThisStage`는 다른 크레이트에 있다(`hbs_bench`, `hbs_catalog`, `hbs_files`, `hbs_script`).

## 계약과 다른 점, 남은 것

- `docs/interfaces/hbs_rpc.md`에서 이제 코드와 다른 곳(범위 밖이라 고치지 않았다):
  - "이 단계의 상태" 표의 골격 행들과, 넓힌 열거의 `NotInThisStage`.
  - 계약 10 정리 절차의 세 문장:
    - "PID 한 개를 읽고"
    - "목록과 핸들을 한 개씩 사용하므로 트리 크기만큼 메모리를 늘리지 않는다"
    - "ERROR_MORE_DATA는 PID 한 개가 실제 반환된 경우만 부분 목록으로 사용"
  - 지금 코드는 회차마다 목록 전체를 받고, 구성원마다 핸들을 하나씩 잡고, 끝남을 본 핸들을 정리가 끝날 때까지 쥔다. 그래서 메모리가 트리 크기에 비례한다.
- `docs/architecture/quality-rules.md` TS-11은 본보기로 `crates/hbs_rpc/tests/support/bounded.rs`를 가리킨다. 그 파일은 지웠다.
- Windows 밖에서는 `close_output`이 쓰기만 멈춘다. fd는 프로세스가 끝날 때 닫힌다(`platform.rs`에 적었다).
- 남은 좁은 경쟁(S1-F1 보고에 적힌 것과 같다): 목록을 받은 뒤 끝내기 전에 새로 생긴 프로세스가, 잡힌 구성원과 함께 끝나는 경우다. 시험으로 만들지 못했다.
- 시험하지 못한 분기:
  - 긴급 송신 칸이 차서 `QueueFull`이 나는 경로를 프로세스로는 시험하지 못했다(단위 시험만 있다).
  - `serve_stdio`의 핸들 없음 오류와 스레드 생성 실패.
  - 받는 쪽의 쓰기 실패.
  - stdout과 stderr가 같은 핸들인 경우.
  - 끝남을 본 구성원이 목록에 남는 `Changing`.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `docs/interfaces/hbs_rpc.md` 수정: 정리 절차의 세 문장, "이 단계의 상태" 표, `NotInThisStage` 언급.
2. `quality-rules.md` TS-11의 본보기를 `hbs_testkit`(계약 47)으로 바꿔 달라.
3. 계약이 정하지 않아 이 꾸러미가 정한 여섯 가지를 확인해 달라.
   - (a) 여유 칸은 넣기 전에 빈칸이 8 이상인지로 판단한다.
   - (b) `Events`를 놓을 때 남은 lossy 항목은 `dropped()`에 세지 않는다.
   - (c) `Events`를 놓은 뒤 도착한 lossy 항목은 연결을 끝내지 않고 누적값에만 센다.
   - (d) `Server`를 놓으면 `close_output`과 같다.
   - (e) 받는 쪽의 쓰기 실패는 `Fault(Write)`로 전송을 끝낸다.
   - (f) `serve_stdio`가 실패했을 때 한 번만 성공하게 하는 표시를 언제 풀어 두는가(위 "설계 결정").
4. `Changing`의 완료 조건이 `hbs_rpc`(`(0,0)`만 완료)와 `hbs_testkit`(목록 칸이 넉넉한데 목록이 센 수보다 짧아도 완료)에서 다르다. 이 꾸러미는 계약 10을 따랐다. 어느 쪽으로 맞출지 정해 달라.
