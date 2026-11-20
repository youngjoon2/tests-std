# S2-N2 검토
- reviewed_commit: 1b6bf104318b9b4c61cd07070858b023aa8012cb | base: 54acab9764bccdfebac7de1dd08c6bbbc9a46329 | verdict: PASS

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, 필독 문서를 읽었다: `docs/interfaces/hbs_rpc.md` 전체(커밋의 판), `hbs_testkit.md`의 감독기 절, `S2-C\part-proto.md` 3.1, `S2-C\plan.md` 0절과 7.2의 S2-N2 행, `S2-C\decisions.md` 9절 행 a의 6과 17절, `S2-C1\report.md`의 a2 소절과 요청 9~13.
- `git diff 54acab9...1b6bf10`를 끝까지 읽었다(7개 파일, +790/-99). 맥락을 보려고 커밋의 `rpc.rs` 전체(Core, Writer, Connection, 시험 도우미), `server.rs` 전체, `tests/support/mod.rs`(Fixture, 전주부와 `ready` 소비), `tests/support/peer.rs`의 `rpc`·`entry`·`lanes`, `tests/support/kit.rs`, `src/queue.rs`의 `poll_next`, `src/device.rs`의 `Lane`, `src/lib.rs`의 `FLOW_SEND_SLOTS`도 읽었다.
- 커밋의 트리를 `git grep`으로 보았다: `crates/hbs_rpc`에 `NotInThisStage`, `stub`, `skeleton`, `this stage`가 없다. `ErrorKind::NotInThisStage`를 부르는 곳이 워크스페이스에 없다. 하류(`hbs_simhost`, `hbs_cli`, `hbs_testkit`)는 `notify_in`과 `Server::notify`를 부르지 않는다.
- 추가한 줄에서 `allow`, `expect(`, `#[ignore]`, sleep, 환경 변수 읽기, `unsafe`, `dbg!`, `todo!`를 찾았다. 없다(주석의 "sleeps"뿐).
- 바뀐 경로 7개가 모두 `scope.txt`의 `path` 줄 안이다. 보호 경로와 manifest의 변경은 없다. 커밋 메시지는 `S2-N2: ...` 꼴이다. 가지 `pkg/S2-N2`의 머리가 보고된 커밋이고, base 위의 커밋 하나다.
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조

1. 프로세스 시험(둘 다 `supervised(..)` 아래, 사건과 장벽으로 촉발, sleep 없음)
   - 답 사이의 알림이 쓴 차례로 온다: `served::a_served_child_s_notifications_between_its_answers_arrive_in_write_order`. 첫 답이 준비된 때 사건이 정확히 알림 0~4이고(자식은 장벽에 있다), 둘째 답이 준비된 때 첫 사건이 알림 5다. 받는 차례(문서의 다섯째 항목)도 이 시험이 본다. 충족. 다만 마지막 알림과 둘째 답의 차례는 이 시험이 못 본다(F1).
   - 보통 요청 16개가 대기 중일 때 `Flow` 알림이 `Urgent` 다음 프레임이다: `device::a_flow_notification_is_the_next_frame_after_an_urgent_one_and_a_full_flow_lane_refuses_before_sending`. 상대의 기록 전체를 같음으로 단언한다(큰 프레임, `urgent`, `flow` 0~7, `normal` 0~15). 큰 프레임이 끊기지 않았음도 params 비교로 본다. 충족.
   - `Flow`가 차면 보내기 전에 거절: 같은 시험. 아홉째 알림과 `request_in(Lane::Flow)`가 `QueueFull`이고, 뒤의 긴급 요청이 `rpc:18`이라 거절한 요청이 id를 쓰지 않았고, 기록에 `"refused"`가 없다. 충족.
   - `close_output` 뒤의 `notify`는 `Closed`: 자식이 kind와 detail(`stdout closed`)을 단언한다. 실패하면 자식이 panic하고, 부모의 `alive` 단언이나 종료 코드 단언에서 시험이 실패한다. 충족.
2. 칸과 거절 규칙의 단위 시험: `src/rpc.rs` 새 시험 다섯과 고쳐 쓴 셋, `src/server.rs` 새 시험 둘. 칸 수와 칸의 독립(16, 1, 8), 꺼내는 차례와 칸 안의 차례, 쓰는 스레드의 실제 차례와 `Receipt`, 버리는 닫기, `Flow`만 있을 때 깨움, 알림이 id와 대기 칸을 쓰지 않음, 긴급 알림이 긴급 송신 칸을 씀, 끝난 전송의 `Closed`와 그보다 먼저인 프레임 검사, `request_in(Flow)`의 접수와 대기 한도, 닫힌 쓰개, `Server::notify`의 차례·입력 끝 뒤 접수·`close_output` 뒤와 쓰기 실패 뒤의 `Closed`·찬 대기열. 충족. "쓰고 있는 프레임을 끊지 않음"은 단위 시험이 아니라 프로세스 시험의 기록(첫 줄의 큰 프레임)이 본다. 이 규칙은 계약 20에서 온 것이고 쓰는 자리가 프레임 사이뿐인 구조라 결함으로 올리지 않았다.
3. `NotInThisStage`: `crates/hbs_rpc`에 없다. `ErrorKind`에서 갈래를 지웠고 하류에 그 이름을 부르는 곳이 없다. 충족.
4. 핵심 gate: 보고의 출력은 `[gate] PASS (core: ...)`이고 선택이 `owners [hbs_rpc]; crate entries [hbs_simhost, hbs_cli, hbs_testkit]`다. 다시 돌려 확인하지는 않았다(아래 "확인하지 못한 것").

시험마다 잡는 변이(검토자가 이름 붙인 것)
- `each_lane_has_its_own_send_slots_..`: `Writer::push`의 `Flow` 갈래가 `state.items`를 쓰는 것(`lanes`가 `(0, 8, 0)`이 아니다).
- `the_writer_takes_urgent_then_flow_then_normal_..`: `Writes::pop`에서 `flow`와 `items`의 차례를 바꾸는 것.
- `the_writer_writes_the_lanes_in_their_order_..`: 버리는 닫기가 `flow`를 비우지 않는 것(`lanes`가 `(0, 0, 0)`이 아니고 그 `Receipt`가 `Closed`가 아니다).
- `a_flow_frame_alone_wakes_the_writer`: `Writes::is_empty`가 `flow`를 보지 않는 것(`Elapsed`).
- `a_notification_takes_its_lane_s_send_slot_..`: `Core::notify`가 프레임보다 `Closed`를 먼저 보는 것(끝난 뒤의 긴 메서드가 `LineLimit`이 아니다), 알림이 id를 쓰는 것(`registry`의 첫 값).
- `a_flow_request_meets_the_refusals_of_request_..`: `Lane::Flow` 요청이 다른 칸에 드는 것(`lanes`가 `(0, 1, 0)`이 아니다).
- `a_flow_request_counts_against_the_normal_pending_limit_..`: `Core::request`가 `Flow`를 긴급 대기 칸으로 세는 것.
- `a_closed_writer_refuses_the_flow_lane_..`: 닫힌 검사가 `Flow` 갈래 뒤에 있는 것(`Closed` 대신 넣음).
- `server::tests::notifications_and_answers_..`: `Server::notify`가 `Lane::Flow`나 `Lane::Urgent`를 쓰는 것(쓴 바이트의 차례가 다르다), `Server::notify`가 `Core::send`를 지나 입력이 끝난 뒤 `Closed`인 것.
- `server::tests::a_notification_is_refused_..`: 쓰기 실패 뒤의 `notify`가 넣어지는 것.
- 받는 쪽 프로세스 시험: 응답 future를 그 앞 줄의 사건보다 먼저 준비하는 읽기(첫 답이 준비된 때 알림이 다섯보다 적다. 경쟁에 기대므로 언제나 잡히지는 않는다), `close_output` 뒤에 `notify`가 받아지는 것.
- 장비 쪽 프로세스 시험: `Flow`가 보통 칸을 쓰는 것, 거절한 `Flow` 요청이 id를 쓰는 것.

## 결함

F1 [경미] `crates/hbs_rpc/tests/transport/served.rs` 156~179행, 그리고 같은 내용을 적은 `docs/interfaces/hbs_rpc.md` 417행("장벽이 열리면 알림, 둘째 답, 알림이 오고")과 `report.md`의 변이 목록("받는 쪽 프로세스 시험: … 답을 앞지르는 알림"). 시험이 잡는다고 적은 변이를 이 시험이 잡지 못한다(AGENTS 9절 "시험의 질", 보고의 정확성).
   실패 방식: 자식이 알림 6을 둘째 답보다 먼저 쓰거나 부모가 그 차례로 받아도(예: `Server::notify`가 `respond`보다 먼저 꺼내는 칸에 넣는 변이), 둘째 답이 준비된 때 시험은 첫 사건 하나(알림 5)만 꺼내고 나머지(알림 6)는 끝에서 `rest`로 받으므로 통과한다. 알림 0~5는 장벽과 쓴 차례 때문에 답보다 먼저 쓰여서 앞지름이 일어날 자리가 없다. 그래서 이 프로세스 시험은 "답을 앞지르는 알림"을 보지 못하고, 그 변이는 `server::tests::notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`만 잡는다. 기대: 문서와 보고가 이 시험이 보인다고 적은 것(둘째 답 뒤의 알림, 답을 앞지르는 알림)을 이 시험이 실제로 확인한다.

F2 [경미] `crates/hbs_rpc/src/server.rs` 178행 `Recorded`, 195행 `Broken`. 같은 크레이트의 `src/rpc.rs` 시험 모듈에 같은 일을 하는 `Recorded`(1007행, 이 꾸러미가 더함)와 `Broken`(861행)이 있다(AGENTS 10절 "중복 구현").
   실패 방식: 쓰개 시험용 출력의 규칙(예: `Sink::finish`의 동작)을 한쪽에서 고치면 다른 쪽 시험은 옛 대역으로 계속 돈다. 기대: 같은 일을 하는 시험 대역이 크레이트 안에 두 벌 있지 않다.

F3 [경미] `crates/hbs_rpc/src/rpc.rs` 1308~1309행의 주석("both lanes are refused by the normal limit, before their send slots")과 `hbs_rpc.md` 384행이 새로 적은 `request_in(Lane::Flow, ..)`의 거절 차례("… 프레임(`LineLimit`), 마지막으로 `Flow`의 송신 칸(`QueueFull`)"). 주석이 말하는 차례를 시험이 보지 않는다.
   실패 방식: `a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot`는 매 요청 뒤에 `drain`하므로 `PendingLimit` 거절 때 `Flow` 송신 칸이 비어 있다. 대기 한도와 송신 칸이 둘 다 찬 상태가 없어서 "송신 칸보다 먼저"가 시험되지 않고, 거절 뒤의 `lanes`도 보지 않는다. `Flow` 송신 칸이 찬 상태에서 `PendingLimit`, `IdExhausted`, `LineLimit`이 `QueueFull`보다 먼저인지 보는 시험이 이 크레이트에 없다(골격 시절에는 `NotInThisStage`보다 먼저임을 보았다). 기대: 주석과 문서가 적은 거절 차례가 시험으로 확인된다.

## 계약의 문제

- 정한 읽기 (a) `notify_in`의 거절 차례. 29a 절의 기존 문장 "칸의 송신 규칙(칸 수, 꺼내는 차례, 보내기 전 거절)은 요청과 알림에 같다"를 "거절의 차례까지 같다"로 읽으면, 알림은 프레임 → `Closed`이고 요청은 `Closed` → … → 프레임이어서 어긋난다. 구현은 계약 10의 `notify`(프레임 먼저)를 지켰고 그 읽기를 384행 앞 문장에 적었으며 리드에게 요청 1로 올렸다. 계약 10의 동작을 바꾸지 않는 쪽이라 결함으로 보지 않았다. 판정은 리드의 몫이다.
- 정한 읽기 (b) `Server::notify`가 `InputClosed` 뒤에도 받는 것: 계약 20의 "입력의 끝은 출력을 닫지 않는다"와 29a의 "`close_output()` 뒤와 쓰기 실패 뒤에는 `Closed`"에서 따라 나오며 `respond`와 같다. 문제 없음.
- `docs/architecture/interfaces.md` 4.10은 이 꾸러미가 고치지 않았다(S2-C 결정 9절 행 a의 7대로 S2-D2의 몫). 범위대로다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 보고의 gate 출력(PASS)과 하류 `hbs_simhost`, `hbs_cli`, `hbs_testkit`의 통과, 보고가 적은 실제 변이 실행(`Writes::pop`의 `Flow`·`Normal` 바꿈)은 다시 보지 않았다.
- 장비 쪽 프로세스 시험은 S1-3의 `lanes`처럼 250 KiB 프레임이 파이프와 상대의 읽기 버퍼보다 크다는 가정에 기댄다. Windows의 파이프 버퍼 크기는 확인하지 않았다. 가정이 깨지면 기록의 단언이 실패하고 거짓 통과는 없다(보고와 같은 판단).
- 받는 쪽 프로세스 시험이 받는 차례의 변이를 잡는 것은 읽기 스레드와 시험 스레드의 경쟁에 기댄다. 그 변이가 몇 번에 한 번 잡히는지는 재지 않았다.

REVIEW S2-N2 1b6bf104318b9b4c61cd07070858b023aa8012cb verdict=PASS
