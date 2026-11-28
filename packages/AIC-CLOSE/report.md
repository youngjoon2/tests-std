# AIC-CLOSE 보고
- rev: 18 | package: AIC-CLOSE | status: done
- branch: pkg/AIC-CLOSE | commit: 8e4d01e7f5c3b51f1614b1798f398428bff58cab | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약
- **`hbs_control_mcp::host`(앱 쪽 끝)**
  - `Channel::closer(&self) -> Closer`. `Closer`는 `Clone`, `Send`, `Sync`이고 `close(&self) -> Result<(), ChannelError>`를 가진다. 채널을 가져가지 않고 다른 스레드에서 닫는다. 기다리지 않는다(쓰기가 잡는 잠금을 잡지 않고, 읽는 스레드를 join하지 않는다).
    - 닫으면 서버를 기다리던 `reply`가 줄을 온전히 쓰지 않고 곧 `Err(Ended(Closed))`로 돌아온다.
    - 닫은 뒤의 `reply`와 `reply_without_waiting`은 줄을 쓰지 않고 `Err(Ended(Closed))`다.
    - 사건은 그때까지 온 것 뒤의 `Ended(Closed)` 하나로 끝난다. 읽는 스레드는 멈추며 파이프를 닫는다.
    - 두 번째 닫기(닫는 이, `close`, `Drop`)는 처음의 닫기와 같고 오류가 없다.
  - `Channel::reply_without_waiting`: 서버를 기다리지 않는 답이다.
    - 파이프가 줄을 곧바로 다 받으면 쓰고 채널은 이어 간다.
    - 받지 않으면 줄을 온전히 쓰지 않고, 닫는 이처럼 채널을 닫고 `Err(Ended(Closed))`다.
    - 대화의 닫기가 보내는 마지막 답에 쓴다.
  - 안쪽 변경
    - 사건을 끝내는 일을 `end_events`로 나눴다(`finish`와 닫는 이가 함께 쓴다).
    - "끝난 채널은 줄을 쓰지 않음"을 쓰기의 잠금 안에서 본다. 파이프가 아직 열려 있어도 쓰지 않는다.
    - 읽는 스레드는 멈춘 때에도 스스로 파이프를 닫는다. 앞의 판에서는 `close`가 join한 뒤에 닫았다.
    - 처음부터 켜진 사건 `at_once`가 기다리지 않는 쓰기의 기다림이다.
  - `open`, `next_event`, `reply`, `close(self)`, `Drop`의 서명과 뜻은 그대로다. `reply`에는 "닫는 이가 그 기다림을 끝낸다"만 더해졌다.
- **`hbs_assist::operate::link`(배경의 일)**
  - 채널마다 스레드 하나(`hbs_assist operation channel`)가 채널을 지닌다. 그 스레드는 일이 넘긴 답을 차례대로 `reply`로 쓰고, 쓰기 사이에 다음 사건의 future(`next_event`)를 일에 준다.
  - 일(gpui 배경 실행기)은 파이프를 기다리지 않는다. 늘 모델의 명령을 받는다.
  - 모델의 닫기(줄의 끝, 또는 마지막 답 `Command::Close`)에서:
    - 넘긴 답 가운데 아직 쓰이지 않은 것이 있으면(스레드가 센 수 < 넘긴 수) 일이 `Closer::close`를 부른다. 그 답과 그 뒤의 답과 마지막 답은 가지 않는다.
    - 없으면 마지막 답을 `Order::Last`로 넘기고 스레드가 `reply_without_waiting`으로 쓴다.
    - 그다음 스레드가 채널을 닫고(`close`의 join) 끝나며, 일도 그 보고가 끝나면 끝난다.
    - 모델의 닫기 뒤에는 사건을 넘기지 않는다.
  - 일이 버려지면(실행기가 놓음) 지닌 닫는 이(`Closing`)가 채널을 닫는다.
- **`hbs_assist::operate::cards`**: 대화의 닫기가 끝내는 열린 카드의 답(`Refused(ConversationClosed)`)을 `Command::Close`로 넘긴다(`Ending::Closing`). 그래서 일이 그 답을 앞의 답과 가른다. 다른 답은 `Command::Reply` 그대로다.
- **계약 문서**
  - `docs/interfaces/hbs_control_mcp.md`(계약 59): 상태 줄, 5절 「대화의 끝」, 9절(AIC-A 줄에 바뀐 시험 표시, AIC-CLOSE 시험 줄), 10절(골격 블록, 404행 글을 채널을 가져가지 않는 닫기와 기다리지 않는 답으로 고침, 409행 `reply`의 끝).
  - `docs/interfaces/hbs_assist.md` 「AI 조작」: 「통로의 답」, 새 항목 「닫기는 서버를 기다리지 않는다」와 「막힌 답이 있던 카드」, 「턴 취소와 대화의 끝」의 한 줄, 시험 줄.
- **시험**
  - 새 시험은 아홉이다: host 통합 셋, host 소스 안 하나, `operate::link::tests` 다섯.
  - `tests/operate.rs`의 시험 하나를 바꿨다. `operate::tests`의 한 시험은 닫기의 답이 `Command::Close`임을 보게 강화했다.

## 수용 기준별 근거
1. **AC 1**: `hbs_control_mcp` `tests/control_mcp.rs`의 `host::a_closer_ends_a_reply_the_guest_does_not_read`.
   - 손님은 인사 뒤 읽지 않는다.
   - 파이프 버퍼(64 KB)보다 긴 답(약 240 KB)을 쓰는 `reply`를 다른 스레드에서 시작한다.
   - 손님은 0바이트 읽기로 바이트가 온 것을 사건으로 본다. 바이트를 가져가지 않으니 쓰기가 시작되었고 끝날 수 없다. sleep이 없다.
   - 닫는 이로 닫으면 `reply`가 `Err(Ended(Closed))`이고, 사건은 `Ended(Closed)` 다음 `Err(Ended(Closed))`다.
2. **AC 2**: 같은 시험이다.
   - 손님의 파이프 끝은 `reply`가 돌아오고 사건이 끝날 때까지 열려 있다. 그래서 파이프의 끝이 끝낸 것이 아니다.
   - 그 뒤 손님은 소유자의 `close` 전에 온전한 줄 없이 파이프의 끝을 읽는다. 앱의 닫기가 파이프를 닫았다는 뜻이다.
3. **AC 3**
   - `host::a_closed_channel_writes_no_reply_and_closes_once`
     - 닫은 뒤의 `reply`와 `reply_without_waiting`이 `Ended(Closed)`이고, `Ended`는 하나다.
     - 손님은 줄 없이 끝을 읽는다.
     - 두 번 닫기(복사본), `close` 뒤의 닫기, 손님 없는 채널을 닫고 `Drop`에 오류가 없다.
     - 닫는 이는 `Send + Sync`다.
   - 소스 안 시험 `host::tests::a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open`: 읽는 스레드가 아직 파이프를 닫지 않은 동안에도 끝난 채널은 쓰지 않는다. 경합 없이 본다.
4. **AC 4**
   - 모델이 링크를 버림: `operate::link::tests::a_dropped_link_does_not_wait_for_an_answer_the_server_does_not_read`.
     - 서버가 읽지 않는 긴 답을 쓰는 동안 명령의 줄을 끊으면 일의 future가 끝난다.
     - 손님은 온전한 줄 없이 끝을 읽는다.
   - 대화의 닫기: `tests/operate.rs`의 `a_long_answer_the_server_does_not_read_ends_with_the_close`.
     - 실제 모델, 실제 채널, 파이프 손님으로 돈다.
     - `finish_operation`의 긴 답이 쓰이기 시작한 뒤(손님이 첫 바이트만 가져감) `closing`을 부른다.
     - `closing`은 전경에서 곧 돌아오고 통로는 `Ended(Closed)`다.
     - 손님이 끝을 닫지도 더 읽지도 않았는데 파이프의 끝이 오고, 그 답의 온전한 줄은 없다.
   - `the_last_answer_is_not_written_after_an_answer_the_close_ended`: 막힌 답과 닫기의 마지막 답이 함께 있으면 일이 끝나고 어떤 줄도 온전히 가지 않는다.
   - 전경이 막히지 않는다는 것: 닫기에서 모델은 줄에 넣고 끊을 뿐이다. 그 시험은 쓰기가 막힌 동안 `closing`을 부르고 다음 줄로 간다.
5. **AC 5**: 지금의 시험은 모두 통과한다. 수는 gate의 cargo test 결과다.
   - `hbs_control_mcp`: 소스 안 6, 통합 28. 손 기준 열여덟의 server 시험과 M·M2의 host 시험이 그 안에 있다.
   - `hbs_assist`: 소스 안 48, 통합 4.
   - `hbstudio`: 통합 353과 1, 소스 안 18. AIC-P의 `cards::closing_the_conversation_refuses_its_card_and_closes_the_channel`(`channel-closed.operate`의 닫기 답이 손 바이트로 감)도 통과한다.
   - `hbs_view_conversation` 26, `hbs_bench` 5와 251.
   - 예외 하나: AIC-A의 `tests/operate.rs::a_long_answer_is_written_whole_before_the_close`. 이 꾸러미의 목표와 반대를 단언했으므로 AC 4의 시험으로 바꿨다(「계약과 다른 점」 1).
6. **AC 6**: 핵심 gate PASS(아래). 새 시험이 잡는 변이는 아래 표다.
   - 시험 이름의 머리: H는 `hbs_control_mcp`의 `tests/control_mcp.rs::host::`, S는 `hbs_control_mcp`의 `host::tests::`, L은 `hbs_assist`의 `operate::link::tests::`다.
   - 「실제로 넣어 봄」 칸의 결과는 변이를 넣은 판에서 시험이 실패했다는 뜻이다. 모두 넣어 본 뒤 되돌렸다.
   - 변이 이름
     - MH1: 닫는 이가 멈춤 사건을 켜지 않음.
     - MH2: 멈춘 읽는 스레드가 파이프를 닫지 않음(앞의 판).
     - MH3: 기다리지 않는 답이 `stop`으로 기다림.
     - MH4b: `write_line`이 끝을 묻지 않음.
     - MA1: 쓰이지 않은 답이 있는데 닫는 이를 부르지 않음.
     - MA2: 마지막 답을 기다리는 `reply`로 씀.
     - MA3: 닫기의 답을 `Command::Reply`로 넘김.
     - MA4: 닫기가 마지막 답을 버림.

   | 시험 | 잡는 변이 | 실제로 넣어 봄 |
   |---|---|---|
   | H `a_closer_ends_a_reply_the_guest_does_not_read` | MH1, MH2 | 둘 다 감독기의 사례 한도(60초)에서 실패 |
   | H `a_closed_channel_writes_no_reply_and_closes_once` | MH1, MH2 | 둘 다 실패. MH4(닫은 뒤 쓰기의 검사 셋을 모두 뺌)는 이 시험만으로는 잡지 못함: 읽는 스레드가 먼저 파이프를 닫으면 쓰기가 실패해서 |
   | S `a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open` | MH4b | 단언 실패 |
   | H `an_answer_that_does_not_wait_is_written_only_when_the_pipe_takes_it` | MH3 (MH1, MH2도) | 모두 실패 |
   | L `a_dropped_link_does_not_wait_for_an_answer_the_server_does_not_read` | MA1 | gpui 시험 실행기의 멈춤 한도(15초)에서 실패 |
   | L `the_close_writes_its_last_answer_when_the_pipe_takes_it` | MA4 | 단언 실패 |
   | L `the_last_answer_is_not_written_after_an_answer_the_close_ended` | MA1 | 15초에서 실패 |
   | L `a_last_answer_the_pipe_does_not_take_at_once_is_not_waited_for` | MA2 | 15초에서 실패 |
   | L `answers_taken_are_written_without_the_tasks_next_turn` | 넘긴 답이 일의 다음 차례를 기다리는 꼴(설계 결정 5의 답마다 스레드 판) | 넣어 보지 않음. 그 판에서는 둘째 답이 오지 않아 시험이 끝나지 않는다(이 크레이트의 시험에는 사례 한도가 없다). 이 시험만 실패가 아니라 끝나지 않음으로 드러난다 |
   | `tests/operate.rs::a_long_answer_the_server_does_not_read_ends_with_the_close` | MA1 | 실패("a whole line after the close": 손님이 읽자 기다리던 답이 온전히 감) |
   | `operate::tests::the_conversations_end_refuses_its_open_card_and_closes_the_channel`(강화) | MA3 | 실패 |

## 설계 결정과 이유
1. **닫는 이를 따로 둔 핸들로.**
   - 소유자의 `reply(&self)`가 채널을 빌린 동안에도 부를 수 있어야 하고, `close(self)`의 뜻은 바꾸지 않는다.
   - `Arc<Shared>`의 복사본이라 `Clone`, `Send`, `Sync`다.
   - join하지 않으므로 전경에서 불러도 막지 않는다. 쓰기가 기다리며 잡는 잠금(writer)을 잡지 않고, 상태 잠금만 잠깐 잡는다.
   - 읽는 스레드의 join은 소유자의 `close`나 `Drop`이 한다.
2. **닫은 뒤에는 쓰지 않음(판단 2).** `reply`의 앞에서도 보지만, 쓰기의 잠금 안에서 상태의 끝을 다시 본다. 닫기 바로 앞에 검사를 지난 쓰기가 닫은 뒤에 쓰는 틈이 없다.
3. **기다리지 않는 답(`reply_without_waiting`)이 필요한 까닭.** 대화의 닫기는 열린 카드에 `conversation_closed`로 답하고 파이프를 닫는다(5절, `channel-closed.operate`, AIC-P의 시험). 그 답을 지키면서 막히지 않게 하는 길이 다른 데 없다.
   - 닫는 이를 먼저 부르면 그 답도 쓰지 않는다(판단 2).
   - 그 답을 보통의 `reply`로 쓰면, 서버가 읽지 않고 파이프가 거의 찼을 때 그 답이 막힌다. 앞의 답이 모두 쓰였어도 남은 자리가 그 줄보다 작으면 그렇다. 그러면 다시 파이프의 끝을 기다린다.
   - 그래서 그 답만은 처음부터 켜진 사건으로 기다리며 쓴다. 이름 있는 파이프는 자리가 있으면 쓰기를 곧바로 마치고, 없으면 기다림(pending)이 된다. 기다림이 되면 곧 취소하고 채널을 닫는다(줄의 일부가 파이프에 있을 수 있다).
4. **읽는 스레드가 멈춤에서도 파이프를 닫는다.** 닫는 이는 핸들을 직접 닫지 않는다. 읽는 스레드가 그 핸들로 겹친 IO를 하는 중일 수 있다. 그래서 멈춘 스레드가 스스로 닫게 했다. 소유자의 `close`가 없어도 파이프가 닫힌다(AC 2의 시험이 소유자의 `close` 전에 끝을 읽는다).
5. **`hbs_assist`: 채널마다 스레드 하나가 채널을 지님.**
   - 까닭
     - 기다리는 `reply`가 실행기의 스레드를 잡지 않게 한다.
     - gpui 시험 실행기는 배경의 일을 시험의 스레드에서 돌린다. 일 안에서 막힌 `reply`는 시험의 스레드를 막으므로, 모델의 닫기로 그것을 끝내는 시험(AC 4)을 쓸 수 없다.
     - `next_event(&mut self)`와 `reply(&self)`를 두 곳에서 함께 부를 수 없다. 그래서 한 스레드가 채널을 지니고, 쓰기 사이에 사건의 future를 일에 준다. future는 `'static`이다.
   - 처음에는 답마다 스레드를 띄우고 채널을 돌려받게 했다. 그 판은 한 차례에 넘긴 둘째 답이 일의 다음 차례(앞 스레드의 깨움)를 기다린다. `run_until_parked` 뒤 파이프를 막아 읽는 시험(지금의 `busy` 시험, AIC-P)에서는 그 깨움이 늦으면 끝나지 않는다. 그래서 답의 줄을 스레드가 차례대로 받게 바꿨고, `answers_taken_are_written_without_the_tasks_next_turn`이 그것을 본다.
   - 답이 기다리는 동안 사건을 읽지 않는 성질(그래서 기다리는 답의 수에 한도가 있음)은 그대로다: 사건의 future를 달라는 주문이 쓰기 뒤에 줄을 선다.
6. **닫기의 판단: "넘긴 답 가운데 쓰이지 않은 것이 있는가".** 스레드가 쓴 답의 수(원자 값)를 넘긴 수와 견준다.
   - 있으면 서버가 읽는 중이어도 그 답을 끝낸다. 지시의 "서버가 파이프를 읽든 읽지 않든"이다.
   - 실제 앱에서는 닫기와 같은 때 막 끝나던 답이 있으면, 마지막 답이 가지 않을 수 있다. 그때 서버는 그 호출을 `channel_closed`로 답한다.
7. **마지막 답을 `Command::Close`로.** 일이 앞의 답과 가를 수 있어야 한다. `Reply` 뒤에 줄을 끊으면, 일은 그 답을 보통의 답으로 쓰기 시작한 뒤에 닫기를 보게 되고 그 답은 경합으로 잘린다.
8. **모델의 닫기 뒤에는 사건을 넘기지 않는다.** 닫은 뒤에 온 요청이 카드를 만들지 않는다(앞의 판도 닫기 뒤에는 넘기지 않았다).
9. **실패의 글.**
   - 스레드를 만들지 못한 실패는 `Ended(Io(format!("{error:?}")))`다. 이 파일의 `system_text`가 통로의 값을 `Debug` 철자로 말하는 관례를 따랐다. `error.to_string()`은 hbstudio의 한 언어 검사(셋째 규칙)가 화면 크레이트에서 막는다. 목록은 범위 밖이다.
   - 그 스레드가 패닉으로 멈추면 채널은 그 드롭으로 닫히므로 `Ended(Closed)`다. 지어낸 영어 글을 두지 않았다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_assist, hbs_control_mcp]; crate entries [hbstudio]; readers of changed files [hbs_view_conversation (docs/interfaces/hbs_assist.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1714 file(s) from 55 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 477 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
1. **AIC-A의 시험 하나를 바꿨다.**
   - `crates/hbs_assist/tests/operate.rs`의 `a_long_answer_is_written_whole_before_the_close`가 단언한 것: 닫기 앞에 넘긴 긴 답은, 서버가 닫기 뒤에 읽으면 온전히 가고 그 뒤에 파이프가 닫힌다.
   - 이 꾸러미의 목표(서버가 읽든 읽지 않든 막힌 답은 곧 끝남)와 반대다.
   - 같은 자리의 `a_long_answer_the_server_does_not_read_ends_with_the_close`로 바꿨다. 계약 59의 9절 AIC-A 줄과 `hbs_assist.md`에 바뀜을 적었다.
2. **판단 1이 말한 "닫는 길" 밖의 표면 하나.** `Channel::reply_without_waiting`이다(설계 결정 3). 리드의 확인이 필요하다.
3. **5절의 뜻이 바뀌었다.** 대화의 닫기는 서버를 기다리지 않는다.
   - 닫기의 답(`거부됨(대화 닫힘)`)은 앞의 답이 모두 쓰였고 파이프가 곧바로 받을 때만 간다.
   - 쓰고 있던 답은 서버가 읽는 중이어도 끝나고(서버는 끝나지 않은 줄과 파이프의 끝을 읽는다), 그 뒤의 답과 닫기의 답은 가지 않는다.
   - 그 호출들은 서버의 `channel_closed`다. 카드의 규칙(판정 「AIC-A」 요청 4)은 그대로다.
4. **막힌 답이 있던 카드가 끝나는 법(판단 3의 요청).**
   - 그 카드는 이미 끝났다. 조립이 `finish_operation`으로 준 결과의 낱말(`수행함` 같은 것)이 그대로 남는다. 그 답이 서버에 가지 않은 것은 카드에 없고, 통로의 상태 `Ended(Closed)`가 그것이다.
   - 대화의 닫기가 끝내는 열린 카드는 지금처럼 `거부됨(대화 닫힘)`이다(그 답이 갈지는 위 3).
   - 통로가 끝난 뒤의 카드: 수행을 시작하지 않은 카드는 `쓸 수 없음(통로가 닫힘)`이고, 사람의 창을 기다리거나 수행 중인 카드는 끝까지 간다. 바꾸지 않았다.
5. **모델 크레이트의 스레드.** `hbs_assist`가 채널마다 `std::thread` 하나를 띄운다. 정책은 막지 않지만 모델 크레이트에는 앞선 예가 없다. 그 쓰기를 `hbs_control_mcp`에 두려면 앱 쪽 끝의 표면(비동기 답)을 더 넓혀야 해서 그렇게 하지 않았다.
6. **사례 한도.**
   - `hbs_assist`의 시험에는 감독기가 없다. `hbs_testkit`을 dev 의존으로 더하면 `Cargo.lock`이 바뀐다.
   - 그래서 손님이 앱을 기다리는 읽기는 다른 스레드에서 하고 시험이 그것을 기다리게 했다. 오지 않으면 gpui 시험 실행기의 멈춤 한도(15초)에서 실패한다.
   - `answers_taken_are_written_without_the_tasks_next_turn`만은 그 꼴로 쓸 수 없다. 깨진 판에서는 끝나지 않는다.
7. **확인하지 못한 것.**
   - "파이프가 곧바로 받으면 쓰기가 곧바로 끝남"은 Windows 이름 있는 파이프(NPFS)의 동작에 기댄다. 이 PC에서는 시험이 그렇다고 보였다(`the_close_writes_its_last_answer_when_the_pipe_takes_it`, `an_answer_that_does_not_wait_is_written_only_when_the_pipe_takes_it`, AIC-P의 닫기 시험).
   - "0바이트 읽기는 바이트가 올 때까지 기다림"도 같다.
   - 실제 에이전트는 띄우지 않았다.

## 의존성과 lock 변경
없음. 매니페스트와 `Cargo.lock`을 바꾸지 않았다. 새 `windows` 기능은 없다.

## 리드에게 요청
1. `Channel::reply_without_waiting`(앱 쪽 끝의 둘째 새 표면)을 받을지 판정해 주세요(설계 결정 3).
2. 계약 59의 5절에 더한 글(대화의 닫기는 서버를 기다리지 않음, 닫기의 답이 가는 조건)을 받을지 판정해 주세요.
3. AIC-A의 시험 `a_long_answer_is_written_whole_before_the_close`를 바꾼 것을 받을지 판정해 주세요.
4. `hbs_assist`가 채널마다 스레드 하나를 띄우는 것을 받을지 판정해 주세요(설계 결정 5).

관련 파일(모두 D:\hbstudio-wt\g2 아래): crates\hbs_control_mcp\src\host.rs, crates\hbs_control_mcp\tests\host\mod.rs, crates\hbs_control_mcp\tests\support\mod.rs, crates\hbs_assist\src\operate\link.rs, crates\hbs_assist\src\operate\link\tests.rs, crates\hbs_assist\src\operate\cards.rs, crates\hbs_assist\src\operate.rs, crates\hbs_assist\src\operate\tests.rs, crates\hbs_assist\tests\operate.rs, docs\interfaces\hbs_control_mcp.md, docs\interfaces\hbs_assist.md. gate 로그 전체: D:\hbstudio-wt\g2\target\gate-run3.txt.

REPORT AIC-CLOSE 8e4d01e7f5c3b51f1614b1798f398428bff58cab gate=PASS
