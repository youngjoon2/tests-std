# S2-N2 보고
- rev: 14 | package: S2-N2 | status: done
- branch: pkg/S2-N2 | commit: 1b6bf104318b9b4c61cd07070858b023aa8012cb | gate: PASS

## 변경 요약

### 행 1

- 커밋: `1b6bf104318b9b4c61cd07070858b023aa8012cb` (`S2-N2: hbs_rpc 29a 본문 (받는 쪽의 알림, Flow 칸, 받는 차례의 프로세스 시험, 골격 없앰)`). base `54acab9764bccdfebac7de1dd08c6bbbc9a46329` 위의 커밋 하나다. 작업 트리는 깨끗하다.
- 한 일
  - `crates/hbs_rpc/src/rpc.rs`
    - `Writer`의 `Writes`에 `Flow` 칸(`flow`)을 따로 두었다. 칸 수는 `FLOW_SEND_SLOTS`(8)이고, 찼으면 넣기 전에 `QueueFull`(detail `flow send slots are full`)로 거절한다. 칸은 서로의 자리를 쓰지 않는다.
    - 꺼내는 차례(`Writes::pop`)는 `Urgent`, `Flow`, `Normal`이고, 한 칸 안에서는 넣은 차례다. `is_empty`가 `Flow` 칸도 본다. 버리는 닫기(`close(true)`)는 `Flow` 프레임에도 `Closed`로 답한다.
    - `Writer::push`의 `NotInThisStage` 갈래를 없앴다. 그래서 `request_in(Lane::Flow, ..)`은 `Flow` 칸으로 보낸다. 대기 한도는 그대로 `Normal`과 함께 센다.
    - `Connection::notify_in`의 본문은 `Core::notify(writer, lane, method, params)`다. `Connection::notify`는 `notify_in(Lane::Normal, ..)`이다.
    - 전의 `Connection::send`는 `Core::send`로 옮겼다(전송이 끝났으면 `Closed`, 그다음 칸에 넣는다). `respond`가 그것을 쓴다.
    - `method_message`를 `pub(crate)`로 했다.
  - `crates/hbs_rpc/src/server.rs`: `Server::notify`는 알림 프레임을 `respond`와 같은 송신 대기열(`Normal`)에 넣는다.
  - `crates/hbs_rpc/src/error.rs`: `ErrorKind::NotInThisStage`를 지웠다. 이제 크레이트에 `NotInThisStage`가 하나도 없다.
  - 단위 시험
    - `src/rpc.rs`에 새로 다섯을 더했다: `each_lane_has_its_own_send_slots_and_a_full_lane_refuses_before_queueing`, `the_writer_takes_urgent_then_flow_then_normal_frames_each_in_push_order`, `the_writer_writes_the_lanes_in_their_order_and_a_discarding_close_refuses_every_lane`, `a_flow_frame_alone_wakes_the_writer`, `a_notification_takes_its_lane_s_send_slot_and_no_id_or_pending_slot`.
    - 골격을 단언하던 셋은 고쳐 썼다. 둘은 이름이 골격을 말해서 이름도 바꿨다.
      - `a_flow_request_meets_the_refusals_of_request_before_the_stage_stub` → `a_flow_request_meets_the_refusals_of_request_and_is_queued_in_the_flow_lane`
      - `a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot`(이름 그대로)
      - `the_writer_refuses_a_flow_frame_as_closed_first_and_queues_none` → `a_closed_writer_refuses_the_flow_lane_and_queues_nothing_more`
    - `src/server.rs`에 새 시험 모듈과 시험 둘을 두었다: `notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`, `a_notification_is_refused_before_queueing_in_a_full_queue_and_after_a_failed_write`.
  - 프로세스 시험(`hbs_testkit::supervise` 아래, 사건으로 촉발)
    - `tests/transport/served.rs`의 `a_served_child_s_notifications_between_its_answers_arrive_in_write_order`
    - `tests/transport/device.rs`의 `a_flow_notification_is_the_next_frame_after_an_urgent_one_and_a_full_flow_lane_refuses_before_sending`
    - 시험 상대 `tests/support/peer.rs`에 방식 `serve_notes`와 `flow_lanes`, 상수 `NOTES_BEFORE_FIRST`를 더했다.
  - `docs/interfaces/hbs_rpc.md`(S2-C 결정 17절의 범위)
    - 끝낸 골격과 단계의 문장을 고쳤다: 계약 20 절 "이 단계의 상태"의 끝 문장, "받는 쪽 연결"의 `Server::notify` 문장, "이 단계에 없는 것"의 29a 줄, 29a 절의 "이 단계의 상태" 표와 그 아래 문장.
    - 공개 표면 표의 `NotInThisStage` 행을 지웠다.
    - "보내는 칸 (넓힘)"의 `request_in(Lane::Flow)` 문장을 고치고, 정한 읽기 둘을 더했다(아래 설계 결정 2와 3).
    - "시험"에 단위 시험 목록과, 이 꾸러미가 닫은 것을 적었다.
- 계획과 달라진 곳과 이유
  1. 프로세스 시험은 넷이 아니라 둘이다.
     - `Flow` 칸이 차는 것(셋째 항목)을 보이려면 쓰는 스레드가 프레임 안에 잡혀 있어야 한다. 이것은 "`Urgent` 다음이 `Flow`"(둘째 항목)의 차림과 같아서 한 시험에 두었다.
     - 받는 쪽의 알림 차례(첫째), `close_output` 뒤의 `notify`(넷째), 받는 차례(문서의 다섯째)는 같은 자식 하나로 보여서 다른 한 시험에 두었다.
  2. `Flow` 알림 8개는 `Urgent` 요청보다 먼저 넣었다. 기록의 차례가 넣은 차례가 아니라 칸의 차례에서 온다는 것을 보이려는 것이다. 계획의 단언("`Flow` 알림이 `Urgent` 다음의 프레임")은 그대로다.
  3. 시험 도우미 `queued()`(긴급과 보통의 합)는 칸별 수를 주는 `lanes()`로 바꿨다.
- 주도 세션에 넘길 요청: 아래 "리드에게 요청".

## 수용 기준별 근거

1. 프로세스 시험이 닫는다.
   - 받는 쪽 자식이 답 사이에 보낸 알림을 부모가 쓴 차례로 받는다: `served::a_served_child_s_notifications_between_its_answers_arrive_in_write_order`
     - 자식(`serve_notes`, `serve_stdio`)은 알림 `note` 0~4, 첫 답, (장벽), 알림 5, 둘째 답, 알림 6을 쓴다.
     - 부모는 사건을 비우지 않고 첫 답을 기다린다. 첫 답이 오면 기다리지 않고 꺼낸 사건이 정확히 알림 0~4다. 이것이 받는 차례(문서의 다섯째 항목)다. 그 밖의 사건은 없다(자식은 장벽에 있다).
     - 장벽을 연 뒤 둘째 답이 준비되면 알림 5가 이미 있다. 스트림의 나머지는 알림 6과 `Ended(StdoutClosed)`뿐이다.
   - 보통 요청 16개가 대기 중일 때 `Flow` 알림이 `Urgent` 다음의 프레임이다: `device::a_flow_notification_is_the_next_frame_after_an_urgent_one_and_a_full_flow_lane_refuses_before_sending`
     - 250 KiB 프레임이 쓰이는 동안 차례로 넣는다: `Normal` 요청 16개, `Flow` 알림 8개, `Urgent` 요청. 보통 대기열이 찬 뒤 `notify`와 `notify_in(Lane::Normal)`은 `QueueFull`이다.
     - 상대의 기록은 큰 프레임, `urgent`, `flow` 0~7, `normal` 0~15의 차례다.
   - `Flow`가 차면 보내기 전에 거절한다: 같은 시험.
     - 아홉째 `Flow` 알림과 `request_in(Lane::Flow)`가 `QueueFull`이다.
     - 거절한 요청은 id를 쓰지 않았다. 뒤의 `Urgent` 요청이 `rpc:18`이다.
     - 기록에 거절한 프레임이 없다. 기록 전체를 같음으로 단언한다.
   - `close_output` 뒤의 `notify`는 `Closed`다.
     - 자식이 `close_output()` 뒤의 `notify("late")`가 `Closed`(detail `stdout closed`)임을 단언한다. 실패하면 종료 코드가 0이 아니고 부모가 그 stderr를 보인다.
     - 부모는 알림 6 뒤에 `Ended`만 받는다.
     - 프로세스 없이는 `server::tests::notifications_and_answers_..`가 같은 규칙을 본다.
2. 문서의 칸과 거절 규칙마다 단위 시험이 있다.
   - 칸 수와 칸의 독립(16, 긴급 1, `Flow` 8, 서로의 자리를 쓰지 않음): `each_lane_has_its_own_send_slots_..`
   - 꺼내는 차례와 칸 안의 차례: `the_writer_takes_urgent_then_flow_then_normal_..`. 실제 `run`은 `the_writer_writes_the_lanes_in_their_order_..`가, `Flow` 프레임 하나만 있을 때 깨는 것은 `a_flow_frame_alone_wakes_the_writer`가 본다.
   - 쓰고 있는 프레임을 끊지 않음: 꺼내는 자리는 프레임 사이뿐이다. 프로세스 시험 기록의 첫 줄이 끊기지 않은 큰 프레임이다.
   - 찬 `Flow` 칸의 `QueueFull`(아무것도 넣지 않음): `each_lane_..`, `a_notification_takes_its_lane_s_send_slot_..`
   - 요청과 알림의 같은 송신 규칙, 알림은 대기 칸을 쓰지 않음, `notify_in(Normal)` = `notify`, 긴급 알림은 긴급 송신 칸: `a_notification_takes_its_lane_s_send_slot_and_no_id_or_pending_slot`
   - `request_in(Flow)`를 받고 대기 한도는 `Normal`과 함께 셈: `a_flow_request_meets_the_refusals_of_request_and_is_queued_in_the_flow_lane`, `a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot`
   - 끝난 전송과 닫힌 쓰개의 `Closed`: `a_notification_takes_..`(세 칸 모두, 프레임 검사가 먼저), `a_closed_writer_refuses_the_flow_lane_and_queues_nothing_more`
   - `Server::notify`(`respond`와 같은 대기열과 부른 차례, `close_output()` 뒤와 쓰기 실패 뒤의 `Closed`, 찬 대기열): `server::tests::notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`, `server::tests::a_notification_is_refused_before_queueing_in_a_full_queue_and_after_a_failed_write`
   - `Receipt`: `the_writer_writes_..`가 완료와 `Closed`를 본다.
3. `NotInThisStage`가 크레이트에서 사라졌다: `crates/hbs_rpc` 안에 하나도 없다. gate가 센 63개는 다른 크레이트의 것이다.
4. 핵심 gate가 통과했다. 선택은 `owners [hbs_rpc]; crate entries [hbs_simhost, hbs_cli, hbs_testkit]`이고, 하류 시험도 모두 통과했다.

잡는 변이: `Writes::pop`에서 `Flow`와 `Normal`의 차례를 바꿔 실제로 돌렸다. 단위 시험 넷과 `device::a_flow_..` 프로세스 시험이 실패했고, 되돌린 뒤 통과했다. 나머지 시험이 잡는 변이는 이렇다.
- `each_lane_..`: `Flow`가 보통 칸을 함께 쓰는 것, 칸 수가 틀린 것, 거절하면서 넣는 것
- `the_writer_takes_..`: `Urgent`와 `Normal` 사이가 아닌 차례
- `the_writer_writes_..`: 버리는 닫기가 `Flow`를 빼먹는 것
- `a_flow_frame_alone_..`: `is_empty`가 `Flow`를 보지 않는 것(60초 한도의 `Elapsed`)
- `a_notification_takes_..`: 알림이 id나 대기 칸을 쓰는 것, 긴급 알림의 칸이 틀린 것, 칸별로 `Closed`를 빼먹는 것, `Closed`가 프레임 검사보다 먼저인 것
- `a_flow_request_meets_..`: 거절이 id를 쓰는 것, 요청이 틀린 칸에 드는 것
- `a_flow_request_counts_..`: 긴급 대기 칸으로 세는 것, 세지 않는 것
- `a_closed_writer_..`: `Flow`의 닫힘 검사를 건너뛰는 것
- `server::notifications_..`: `respond`와 다른 칸, 입력이 끝난 뒤의 거절, `close_output` 뒤의 쓰기
- `server::a_notification_is_refused_..`: 쓰기 실패 뒤에도 받는 것, 16칸이 아닌 칸
- 받는 쪽 프로세스 시험: 그 앞의 줄을 큐에 넣기 전에 응답 future를 준비하는 읽기, `close_output` 뒤의 쓰기, 답을 앞지르는 알림
- 장비 쪽 프로세스 시험: 칸 차례, 보통 칸을 쓰는 `Flow`, 거절한 프레임을 쓰는 것, 거절한 요청이 id를 쓰는 것

## 설계 결정과 이유

1. **본문을 `Core`에 두었다.** `notify_in`의 본문은 `Core::notify`다. S2-C1 수정 회차가 `request_in`을 `Core::request`로 옮긴 것과 같다. `Connection`은 자식 프로세스 없이 지을 수 없어서, 단위 시험이 공개 표면과 같은 길을 지나게 하려는 것이다. 받는 쪽 단위 시험은 시험 모듈 안에서 stdio 없이 `Server { core, writer }`를 짓는다. `serve_stdio`와 `SERVING`은 건드리지 않는다.
2. **`notify_in`의 거절 차례(정한 읽기, 문서에 적음).** 어느 칸에서나 계약 10의 `notify`와 같다: 프레임(`LineLimit`, `InvalidMessage`), 끝난 전송의 `Closed`(`transport ended`), 칸(`QueueFull`, 닫힌 쓰개의 `Closed`). `notify_in(Normal)`이 `notify`와 같아야 하기 때문이다. 요청과 차례가 다르지만, 맞추면 계약 10의 동작이 바뀐다.
3. **`Server::notify`는 입력이 끝난 뒤에도 받는다(정한 읽기, 문서에 적음).** `respond`처럼 쓰개만 본다. 계약은 `close_output()` 뒤와 쓰기 실패 뒤만 `Closed`라고 적었고, 계약 20에서 입력의 끝은 출력을 닫지 않는다.
4. **`Flow` 칸은 따로 된 `VecDeque`다.** 칸 수는 `FLOW_SEND_SLOTS`다. 다른 칸과 세는 값을 나누지 않는다. 거절 detail은 다른 칸의 말투에 맞췄다.
5. **프로세스 시험의 차림.**
   - 장비 쪽은 S1-3의 `lanes` 시험처럼 파이프보다 큰 프레임 안에 쓰는 스레드를 잡는다.
   - 받는 쪽은 장벽(`RPC_FIXTURE_RELEASE`)으로 "첫 답 뒤에는 아무것도 쓰지 않음"을 만든다. 그래서 받는 차례를 시간 없이 단언한다.
   - 부모 쪽은 `Fixture::device`(`connect_device`)다. 묶음 B의 호스트가 쓰는 길이다.

## gate 출력

커밋 전 작업 트리에서 돌렸다(`cargo fmt --all` 뒤). 커밋은 통과한 그대로다.

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n4 scope=D:\hbstudio-wt\coord\packages\S2-N2\scope.txt base=54acab9764bccdfebac7de1dd08c6bbbc9a46329; 7 changed path(s)
[gate] policy from D:\hbstudio-wt\n4\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 7 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 222 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 294 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 879 files outside legacy/ (879 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 63 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_rpc]; crate entries [hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 498 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 190 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

같은 실행에서 `hbs_rpc`는 lib 43, contract 6, mcp 14, transport 38(새 프로세스 시험 둘 포함)이 통과했다. 하류 `hbs_simhost`, `hbs_cli`, `hbs_testkit`의 시험도 실패가 0이다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 문서에서 고친 것은 골격과 단계의 문장, 그리고 정한 읽기 둘뿐이다.
- 남은 것
  - `request_in(Lane::Flow)`는 단위 시험만 있다. 2단계의 호출자는 쓰지 않는다. 프로세스 시험은 찬 칸에서의 거절만 본다.
  - 장비 쪽 프로세스 시험은 S1-3의 `lanes`와 같은 가정에 기댄다: 250 KiB 프레임이 파이프와 상대의 버퍼보다 크다. 가정이 깨지면 기록의 단언이 실패한다. 거짓으로 통과하지는 않는다.
  - 하류는 아직 `notify_in`과 `Server::notify`를 부르지 않는다. S2-N15와 S2-N16b가 쓴다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 정한 읽기 둘을 받아들일지 정해 달라. 둘 다 문서 29a 절 "보내는 칸 (넓힘)"에 적었다.
   - (a) `notify_in`의 거절 차례는 어느 칸에서나 계약 10의 `notify`와 같다.
   - (b) `Server::notify`는 `InputClosed` 뒤에도 출력이 닫힐 때까지 받는다.
2. `docs/architecture/interfaces.md` 4.10(받는 쪽의 알림, `Flow` 칸, 받는 차례)은 S2-C 결정 9절 행 a의 7대로 S2-D2의 몫이다. 이 꾸러미는 고치지 않았다.
3. S2-N15와 S2-N16b의 지시에 넘길 것: 받는 차례에 기대는 호출자는 응답 future가 준비된 뒤 `Events`를 기다리지 않고 비워야 한다. 그래야 그 응답 앞의 사건을 모두 본다. 예는 `tests/transport/served.rs`의 `queued` 도우미다.

ROW 행 1 1b6bf104318b9b4c61cd07070858b023aa8012cb gate=PASS