# S1-3 검토
- reviewed_commit: 9b86cd6b58b49bcc1381283822a84572bfff5640 | base: b1c98611c74f501f4da5f50f3f5f09b7ba33e7ee | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`(Rev 14), `brief.md`, `scope.txt`, `docs/interfaces/hbs_rpc.md` 전체("장비용 추가 (계약 20)" 포함), `docs/interfaces/hbs_testkit.md`, `docs/architecture/interfaces.md` 4.10절, `S1-C/decisions.md`, `S1-F1/report.md`.
- `git diff b1c9861...9b86cd6`의 20개 파일을 끝까지 읽었다.
  - 바뀐 경로는 모두 `crates/hbs_rpc/src/**`와 `crates/hbs_rpc/tests/**`다.
  - 보호 경로, `Cargo.toml`, lock, `docs/` 변경은 없다. private 값도 없다.
- `NotInThisStage`: 검토 커밋의 `hbs_rpc`에는 없다. base에는 6곳(device.rs, error.rs, rpc.rs 둘, server.rs 둘)이 있었다. base의 `hbs_rpc`에 그것을 단언하는 시험은 없었다.
- base와 검토 커밋의 `#[test]` 이름을 견줬다.
  - 없어진 9개는 모두 지운 자체 감독기의 시험(`tests/support/bounded_tests.rs`)이다.
  - 계약 10 시험의 본문은 감독 줄 말고는 바뀌지 않았다(`transport.rs`, `transport/termination.rs`, `mcp.rs`, `src/mcp/tests.rs`).
- 프로세스를 띄우는 시험을 하나씩 봤다. 모두 첫 문장에서 `hbs_testkit::supervise`를 부른다(`tests/support/kit.rs`의 `supervised`, 또는 `windows.rs` 시험의 같은 함수).
- 시간
  - `sleep`이 없다.
  - 한도가 실제로 지나는 것은 `device.rs`의 `SHORT`를 쓰는 두 시험뿐이다. `contract.rs`의 기존 프로세스 없는 시험은 바뀌지 않았다.
  - 걸린 시간을 단언하는 새 시험은 없다.
- 제품 코드
  - `unwrap`, `expect`, `panic!`이 없다.
  - 환경 변수를 읽지 않는다.
  - 새 `allow`가 없다.
- cargo와 gate는 돌리지 않았다(지시 없음). gate 결과는 worktree의 생성물 `target\s1-3-gate.log`로만 봤다.
  - 결과: `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`.
  - 선택: 바뀐 파일의 주인 `[hbs_rpc]`, crate 항목 `[hbs_simhost, hbs_cli]`.
  - 통과한 시험: transport 36, mcp 14, 단위 31, contract 6.

## 수용 기준 대조

1. "물결 1의 `hbs_rpc` 꾸러미가 닫는 것" 항목
   - `supervise` 아래의 사건 촉발 프로세스 시험: 충족.
   - 받는 쪽의 EOF를, 그 쪽 호출자의 스레드가 막혀 있는 동안 본다: `served::the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers`.
     - 상대의 주 스레드가 장벽에 막혀 있는 동안, stdin 읽기 스레드가 낸 종료 신호가 다른 스레드를 깨운다.
     - EOF 앞의 메시지가 먼저 오고, `Ended(InputClosed)`가 마지막이다.
     - 입력이 끝난 뒤에 `respond`로 답한다. `close_output` 뒤의 `respond`는 `Closed`다.
     - 부모가 상대 stdout의 EOF를 본다. `Server`를 놓은 뒤의 `serve_stdio`는 `AlreadyServing`이다.
   - 자식의 종료와 거절 경로
     - `device::a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones`: 긴급 요청이 `NoResponse(StdoutClosed)`로 끝나고, 두 칸 모두 `Closed`로 거절된다.
     - 홍수 시험의 `PendingLimit`(일반 33번째, 둘째 긴급)과 `QueueFull`(알림).
   - 홍수 속의 긴급 요청: `device::an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood`.
     - 홍수는 `log` 알림, 형식 위반 줄, stderr다.
     - 일반 요청 16개가 대기열에 있고 32개가 걸린 상태에서 긴급 요청을 쓴다.
     - 긴급 요청은 상대의 일지에서 쓰던 프레임의 다음(16번)이고, 그 응답이 온다.
     - 상대가 쓴 수는 전달한 수와 버린 수의 합과 같다. `dropped()`는 사건으로 받은 버린 수의 합과 같다.
   - 실제 시간 한도가 지나는 둘: `device::an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply`, `device::reap_within_reports_a_held_child_as_running_and_then_its_exit`.
     - 둘 다 장벽으로 순서를 단언하고 시간은 단언하지 않는다.
     - `StillRunning` 뒤에 자식이 살아 있고, stdin이 열려 있고, 종료 이유가 없음을 본다.
   - 옮김과 자체 감독기 삭제: 충족(`bounded.rs`, `bounded_tests.rs`, `worker_output.rs`를 지웠다). 새 시험은 `transport` 시험 대상의 모듈(`device`, `served`)이다.
   - 단위 시험
     - `queue.rs`: 예약 받는 칸, 손실 허용 여유, 버린 수 알림의 순서와 증분, 해제 뒤 계수, 포화.
     - `rpc.rs`: 긴급 프레임이 먼저, 칸마다 순서 유지, 긴급 송신 칸.
   - 속성 시험: `hbs_rpc`에는 없다(해당 없음).
2. `NotInThisStage` 없음: 충족. 그것을 확인하던 골격 시험은 원래 없었다.
3. 핵심 gate: 로그로는 PASS다. 직접 돌리지 않았다.
4. 옮김: 충족. 계약 10 시험의 본문은 그대로다.
5. 충족.
6. 이 검토다.
7. `drain_members`
   - (1) 고쳤다. 회차마다 목록 전체를 묻는다. 목록이 센 수보다 짧으면 버퍼를 넓혀 다시 묻는다. 그리고 끝내기 전에 모두 잡는다.
     - 시험 `platform::implementation::tests::every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it`은 주입한 목록으로 결정적이다.
     - 시험 `platform::implementation::tests::a_member_ended_by_the_end_of_another_member_is_waited_for`는 실제 중첩 kill-on-close Job을 쓴다.
   - (2) `Changing`의 `yield_now` 되풀이는 남겼다. 계약 10이 (0, 0)만 완료로 적으므로 계약과 맞다.
   - 다만 F1이 있다.

## 결함

F1 [주요] `crates/hbs_rpc/src/windows.rs`, `Job::drain_members`(`ended`와 `list(room)`). 어긴 요구는 계약 10의 정리 보장이다: `hbs_rpc.md` "두 종료 정책" 아래 91행 "목록과 핸들을 한 개씩 사용하므로 트리 크기만큼 메모리를 늘리지 않는다"와 ST-3.
   실패 방식
   - 상황: `OwnedTree`의 구성원이 정리(`terminate`, 또는 루트가 끝난 뒤의 같은 경로) 도중에도 새 프로세스를 계속 만든다. 계약이 "끝나지 않을 수 있다"고 적은 트리다.
   - 관찰: 정리는 끝낸 구성원마다 그 프로세스 핸들을 `ended`에 연 채로 쥐고, 정리가 돌아올 때까지 놓지 않는다. 끝낸 프로세스 수만큼 열린 핸들과 커널의 프로세스 객체(그 PID 포함)가 정리가 도는 동안 한없이 쌓인다. 회차마다 목록 버퍼도 센 수만큼 커진다.
   - 기대: 메모리가 트리 크기나 끝낸 수와 무관하다. base는 한 번에 핸들 하나를 썼다.
   - brief 7번이 "끝내기 전에 모두 핸들로 잡고"를 가리켰으므로, 한 회차 안의 O(구성원)은 지시에서 온 것이다. 회차를 넘어 끝낸 핸들을 모두 쥐는 것은 brief 7번 (1)의 결함과 무관하다.
   - 계약 문장과 다르다는 기록이나 요청이 없다(`report.md` 없음).

F2 [경미] `crates/hbs_rpc/src/rpc.rs`, `Writer::push`와 `Writer::run`. 요구하지 않은 변경이다(9절 "계약": 요구하지 않은 변경).
   실패 방식
   - 관찰: `connect`나 `connect_device` 연결에서 자식 stdin 쓰기가 실패하면 `Error { kind: Write, operation: "write" }`가 온다. base에서는 `operation: "stdin"`이었다.
   - 관찰: 닫힌 뒤 송신 거절의 detail은 base의 "stdin closed"에서 "output closed"로 바뀌었다.
   - 같은 커밋이 읽기 오류에는 `stream` 인자로 "stdout"과 "stdin"을 남겼다. 그래서 쓰기 오류만 어느 파이프의 실패인지 잃는다.
   - brief에는 이 변경을 요구한 곳이 없다.

F3 [경미] `crates/hbs_rpc/src/windows.rs`의 시험 모듈, `LIMITS`와 `supervised`. 어긴 요구는 중복 구현이다(10절).
   실패 방식
   - 관찰: 같은 값(120 s, 30 s)과 같은 함수가 `tests/support/kit.rs`에도 있다. `src/mcp/tests.rs`는 `kit.rs`를 `#[path]`로 가져다 쓰는데, `windows.rs`의 시험은 따로 정의한다.
   - 결과: `kit.rs`의 한도를 바꿔도 `windows.rs`의 세 프로세스 시험은 옛 값으로 돈다.
   - 기대: 크레이트의 감독 한도가 한 곳에 있다.

## 계약의 문제

1. `hbs_rpc.md` 91행과 93행이 새 정리 방식을 적지 않는다. brief 7번의 고침을 받아들이면 주도 세션이 고칠 문장이다.
   - 맞지 않는 문장: "PID 한 개를 읽고", "목록과 핸들을 한 개씩".
   - 맞지 않는 문장: "반환 PID가 하나 있으면 배정 수와 무관하게 그 PID를 처리한다". 지금은 목록이 센 수보다 짧으면 아무것도 끝내기 전에 넓혀 다시 묻는다.
   - 맞지 않는 문장: "ERROR_MORE_DATA는 PID 한 개가 실제 반환된 경우만".
   - 새로 생긴 되풀이 조건이 없다: 목록의 구성원이 모두 이미 끝남을 본 것이면 `yield_now` 뒤 다시 묻는다.
2. 이제 사실이 아닌 문장
   - `hbs_rpc.md` "이 단계의 상태" 표(212~218행)와 "넓힌 열거"의 `NotInThisStage`(236행).
   - 188행 `target/rpc-tests/`와 442행 `target/mcp-tests/`는 지운 감독기의 자리다. 지금 시험 파일은 `target\testkit\case-*` 사례 폴더 안에 있고, 사례가 통과하면 지워진다.
3. 계약이 정하지 않은 받는 쪽 동작을 구현이 정했다. 보고가 없어 결정의 이유를 볼 수 없다.
   - `Server`를 놓으면, `close_output`처럼 받아 둔 답을 쓴 뒤 출력을 닫는다.
   - 출력을 닫을 때 이 프로세스의 표준 출력 핸들을 닫고 `SetStdHandle`로 비운다. 그 뒤의 `print!`는 오류 없이 버려진다.
   - stderr가 stdout과 같은 핸들이면 stderr도 비운다. 그러면 그 뒤의 panic 문구와 `eprintln!`도 보이지 않고 버려진다.
   - `serve_stdio`는 표준 핸들이 없으면 `OperatingSystem`으로 거절한다. stdin을 잡기 전에 시작이 실패하면 다음 호출이 다시 시도할 수 있다.
   - `LOSSY_HEADROOM = EVENT_CAPACITY / 2`(빈 큐에 9개까지)이고, 이유는 소스 주석에 있다. 결정 6절 10이 이 상수를 계약 밖에 두었다.
   - Windows 밖의 `ServedOutput`은 닫지 않고 쓰기만 멈춘다.
4. `architecture/interfaces.md` 4.10의 "어긋난 입력은 버리지 않고"는 아직 장비 연결의 예외를 적지 않는다(결정 OD-37, 주도 세션의 몫).

## 확인하지 못한 것

- `report.md`가 `D:\hbstudio-wt\coord\packages\S1-3\`에 없다(검토 시점 기준). 그래서 다음을 대조하지 못했다.
  - 수용 기준별 근거, 설계 결정과 이유, gate 요약, 리드에게 요청.
  - 특히 brief 7번 (2)를 결함이 아니라고 본 이유, 그리고 계약 문장과 다른 점에 대한 요청.
- cargo와 gate를 돌리지 않았다.
  - gate 통과는 생성물 로그로만 봤다.
  - 그 로그가 검토 커밋과 같은 트리에서 나왔는지는 두 가지로만 짐작했다: 시각(로그 10:07, 커밋 10:07:48)과 깨끗한 작업 트리.
- `a_member_ended_by_the_end_of_another_member_is_waited_for`가 base의 한 개씩 정리에서 실제로 실패하는지 돌려 보지 않았다.
  - 실패 여부는 Job 목록의 순서와 커널 정리의 시점에 달려 있다.
  - 결정적인 잡기는 `every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it`(주입 목록)이 맡는다.
- 다음 받는 쪽 동작에는 프로세스 시험이 없다("닫는 것" 목록 밖이다).
  - 받는 쪽이 `respond`를 부른 순서대로 쓰는 것.
  - 받는 쪽의 `UnknownId`.
  - 받는 쪽에서 형식 위반 줄을 손실 허용으로 다루는 것.
- Windows 밖의 동작은 검증하지 않았다.

REVIEW S1-3 9b86cd6b58b49bcc1381283822a84572bfff5640 verdict=수정 필요
