# AIC-CLOSE 검토
- reviewed_commit: 8e4d01e7f5c3b51f1614b1798f398428bff58cab | base: f2c5b157482df14c7550eef9f81076fae5c2e7a7 | verdict: PASS

## 수행한 검증
- `AGENTS.md`(Rev 18), `brief.md`, `scope.txt`, `report.md`를 읽었다.
- worktree `D:\hbstudio-wt\g2`에서 `git diff f2c5b157...8e4d01e7`의 11개 파일을 끝까지 읽었다. HEAD는 보고된 커밋이고 작업 트리는 깨끗하다.
- `host.rs`는 바뀐 판 전체를 읽었고, `pipe.rs`의 `overlapped`와 `write_all`도 읽었다(이미 켜진 `at_once`를 기다리면 pending인 쓰기가 곧바로 취소된다).
- 잠금 차례를 따라갔다.
  - `write_line`: writer를 잡은 채 state를 잠깐 잡는다.
  - `close_now`: state만 잡는다.
  - `finish`: state를 놓은 뒤 writer를 잡는다.
  - 교착은 없다. `Closer::close`는 기다리는 쓰기가 쥔 잠금을 잡지 않는다.
  - `if let` 안의 state 가드는 `write_all` 전에 풀린다.
- `hbs_assist::operate::link`의 `drive`, `hold`, `close_with`, `Closing`을 경우별로 따라갔다.
  - 쓰이지 않은 답이 있을 때와 없을 때, 마지막 답이 있을 때와 없을 때
  - 모델이 사라짐, 스레드의 끝과 패닉, 실행기가 일을 버림
  - `select_biased!`에서 모든 갈래가 끝난 상태가 되지 않음
- 서버 쪽을 확인했다(`server/link.rs`의 읽는 스레드, `server.rs`의 `channel_ended`). 잘린 줄 뒤에 파이프의 끝이 오면 `Unterminated`에서 `AppLine::Unreadable`, `channel_ended`를 거쳐 남은 호출이 `channel_closed`로 답된다. 5절의 "답이 가지 않은 호출은 `channel_closed`"와 맞는다.
- gpui rev e8bc16a의 `TestScheduler::park`를 읽었다. parking이 허용되면 15초 hard deadline에서 panic한다. 보고의 "15초 한도"가 그 근거다.
- 범위
  - 바뀐 경로 11개는 모두 `scope.txt`의 `path` 줄 안에 있다.
  - 매니페스트, `Cargo.lock`, 보호 경로의 변경은 없다.
  - 새 코드에는 `allow`, 시험 밖의 `unwrap`·`expect`, sleep, private 값이 없다.
- 판정 파일 `packages/FR/judgment.md`의 「AIC-A」 요청 3·4를 판단 3과 대조했다.
- cargo와 gate는 돌리지 않았다(주도 세션의 지시 없음). 통과는 구현자의 gate 기록 `D:\hbstudio-wt\g2\target\gate-run3.txt`로만 확인했다.
  - 마지막 줄은 `[gate] PASS (core: ...)`다. 기록의 시각은 커밋과 같은 18:13이다.
  - 그 기록에 새 시험 아홉, 바꾼 시험, 강화한 시험이 모두 `ok`로 있다.

## 수용 기준 대조
1. **AC 1: 충족.** `host::a_closer_ends_a_reply_the_guest_does_not_read`.
   - 막힘은 사건으로 본다: 손님의 0바이트 읽기로 바이트가 온 것을 확인한다. sleep이 없다.
   - 닫는 이로 닫으면 `reply`가 `Err(Ended(Closed))`다. 사건은 `Ended(Closed)` 다음 `Err(Ended(Closed))`다.
2. **AC 2: 충족.** 같은 시험이다.
   - 손님의 끝은 위 단언이 끝날 때까지 열려 있다.
   - 그 뒤 `read_rest`가 소유자의 `close` 전에 끝을 읽는다. 닫는 이가 파이프를 닫지 않는 판(MH2)에서는 감독기의 사례 한도에서 실패한다.
3. **AC 3: 충족.**
   - `a_closed_channel_writes_no_reply_and_closes_once`가 보는 것: 두 번 닫기, 복사본으로 닫기, `close` 뒤의 닫기, 손님 없는 채널을 닫고 `Drop`. `Ended`는 하나이고 줄은 없다.
   - 소스 안 시험 `a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open`: 파이프가 아직 열린 동안에도 끝난 채널은 쓰지 않는다. 경합 없이 본다.
4. **AC 4: 충족.**
   - 링크를 버림: `a_dropped_link_does_not_wait_for_an_answer_the_server_does_not_read`. 일의 future가 끝나고, 온전한 줄은 없다.
   - 대화의 닫기: 실제 모델로 도는 `tests/operate.rs::a_long_answer_the_server_does_not_read_ends_with_the_close`.
     - `closing`이 전경에서 돌아온다.
     - 손님이 끝을 닫지도 더 읽지도 않았는데 파이프의 끝이 온다.
   - `Command::Close`에서 일이 끝나는 것은 `the_last_answer_is_not_written_after_an_answer_the_close_ended`가 본다.
   - 전경은 닫기에서 `unbounded_send`를 하고 sender를 버릴 뿐이다. join은 채널의 스레드(`hold`)에서 일어난다.
5. **AC 5: 충족.** gate 기록 기준이다.
   - 통과한 시험: `hbs_control_mcp` 6과 28, `hbs_assist` 48과 4, `hbstudio` 353과 1과 18(AIC-P의 닫기 시험 포함), `hbs_view_conversation` 26, `hbs_bench` 5와 251.
   - 예외 하나: AIC-A의 `a_long_answer_is_written_whole_before_the_close`를 바꿨다.
     - 그 시험은 서버가 닫기 뒤에 읽으면 긴 답이 온전히 간다고 단언했다.
     - 그 단언은 목표("서버가 파이프를 읽든 읽지 않든 막힌 `reply`가 곧 돌아온다")와 함께 설 수 없다. 그래서 바꾼 것이 옳다고 본다.
     - 이 시험은 AC 5의 괄호 안 목록(손 기준 열여덟, M·M2)에 없다. 판정은 리드가 한다(보고의 요청 3).
6. **AC 6: 충족.** gate PASS는 기록으로 확인했다.
   - 새 시험마다 보고의 표가 변이를 댄다.
   - 각 변이에서 시험이 단언 실패나 한도 실패에 닿는 길을 코드로 따라가 확인했다: MH1, MH2, MH3, MH4b, MA1, MA2, MA3, MA4.
   - `answers_taken_are_written_without_the_tasks_next_turn`만은 변이가 실패가 아니라 끝나지 않음으로 드러난다(F4).

## 결함
F1 [경미] `docs/interfaces/hbs_control_mcp.md`의 5절 「대화의 끝」. 계약 글이 구현과 `hbs_assist.md`보다 좁다.
   실패 방식: 대화를 닫을 때, 넘긴 답이 아직 쓰이지 않은 경우가 있다. 서버가 읽고 있는 중인 답이거나, 앞의 답 뒤에서 차례를 기다리는 답이다.
   - 5절은 "쓰고 있던 답이 서버를 기다리면" 그 답이 끝난다고만 적는다. 그래서 위의 답은 온전히 간다고 읽힌다.
   - 구현(`link::close_with`의 `holder.writing()`)과 `hbs_assist.md`는 다르게 한다. 넘긴 답 가운데 아직 쓰이지 않은 것이 하나라도 있으면, 서버가 읽든 말든 닫는 이로 끊는다. 쓰던 답은 잘리고, 차례를 기다리던 답은 한 바이트도 가지 않는다. 그 뒤의 답도 가지 않는다.
   - 기대: 5절이 그 조건을 `hbs_assist.md`와 같은 뜻으로 적는다.

F2 [경미] `crates/hbs_assist/src/operate/link.rs`, `drive`의 `reports.next()`가 `None`인 갈래. 실패는 원인이 보이는 오류로 드러낸다(AGENTS 2.7, 4절).
   실패 방식: 채널의 스레드(`hold`)가 패닉으로 멈추면 모델은 `Ended(Closed)`를 받는다.
   - `ChannelEnd::Closed`의 뜻은 "서버가 끝을 닫음, 또는 앱이 닫음"이다. 그래서 화면의 통로 상태가 정상적인 닫힘과 같아지고, 실패가 있었다는 것이 보이지 않는다. 패닉의 글은 패닉 처리기에만 간다.
   - 기대: 스레드가 비정상으로 끝난 것이 앱 자신의 닫기와 구별되어 보인다.
   - 설계 결정 9와 `hbs_assist.md`에 적은 선택이다. 받을지는 리드가 판정한다.

F3 [경미] `link::Closing`의 `Drop`. `hbs_assist.md` 「닫기는 서버를 기다리지 않는다」가 적은 보장 "일이 버려져도(실행기가 놓음) 그 닫는 이가 채널을 닫는다"를 보는 시험이 없다.
   실패 방식: `Closing::drop`에서 `close()`를 빼도 새 시험과 기존 시험이 모두 통과한다. 모든 시험이 일을 끝까지 돌리기 때문이다.
   - 그 판에서, 서버가 읽지 않는 답을 쓰는 중에 실행기가 일을 버리면 채널의 스레드와 파이프가 파이프의 끝까지 남는다.
   - 기대: 적은 보장이 시험으로 잡힌다.

F4 [경미] `crates/hbs_assist/src/operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`. TS-1(동작이 깨지면 실패).
   실패 방식: 잡으려는 변이(답마다 스레드를 띄우고 채널을 돌려받는 판)에서 이 시험은 실패하지 않는다. 시험 스레드의 막힌 파이프 읽기(`guest.line()`)에서 끝나지 않는다.
   - `hbs_assist`의 시험에는 감독기가 없다. 그래서 gate의 tests 단계가 원인 글 없이 멈춘다.
   - 기대: 동작이 깨지면 한도 안에서 실패로 끝난다.
   - 보고의 「계약과 다른 점」 6이 이미 밝혔다. `tests/operate.rs`의 기존 시험들도 시험 스레드에서 막히는 읽기를 쓴다.

## 계약의 문제
1. **판단 1의 "닫는 길" 밖의 둘째 표면 `Channel::reply_without_waiting`.** 필요하다고 본다.
   - 닫는 이를 먼저 부르면 5절의 닫기 답(`channel-closed.operate`, AIC-P의 시험)이 늘 사라진다.
   - 그 답을 보통의 `reply`로 쓰면, 파이프가 거의 찬 때 다시 서버를 기다린다.
   - 겹친 IO에서 "파이프가 곧바로 받으면 쓴다"를 가를 길이 따로 없다.
   - 받을지는 리드가 판정한다(보고의 요청 1).
2. **5절의 뜻이 바뀐다.**
   - 닫기의 답은 조건이 맞을 때만 간다.
   - 닫을 때 아직 쓰이지 않은 답은 서버가 읽고 있어도 끊긴다.
   - brief의 제목은 "10절 변경"이고 5절의 뜻을 바꾼다고는 적지 않는다. 바뀐 뜻은 목표에서 바로 따라 나오지만 판정이 필요하다(보고의 요청 2).
   - 그 결과, 수행한 카드(`수행함`)의 답이 서버에 가지 않고 `channel_closed`가 될 수 있다. 이것은 6.5절("수행 여부는 서버가 모른다", 판정 AIC-M 요청 3의 5)과 맞는다.
   - 덧붙여: 잘린 줄을 읽은 서버는 진단에 `unreadable line of the app`과 `the app wrote a line the server does not read`를 남긴다. 서버가 관찰한 그대로라 틀린 글은 아니지만, 앱의 닫기가 그 줄을 잘랐다는 것은 그 진단에 없다.
3. **모델 크레이트(`hbs_assist`)가 `std::thread`를 띄운다.**
   - 설계 11장과 AGENTS 11절은 모델 크레이트의 스레드를 막지 않는다. 다만 앞선 예가 없다.
   - 막힐 수 있는 `reply`를 실행기의 스레드에서 부르면 실행기의 작업자 하나를 한도 없이 잡는다. 그러니 이유는 선다.
   - 리드가 판정한다(보고의 요청 4).
4. **AIC-A 시험의 교체.** 위 AC 5와 같다. 목표와 반대인 것을 단언하던 시험이라 바꾼 것이 맞다고 본다(보고의 요청 3).

## 확인하지 못한 것
- cargo와 gate를 직접 돌리지 않았다. 통과는 구현자의 gate 기록으로만 확인했다.
- 보고의 변이(MH1~MA4)를 다시 넣어 돌려 보지 않았다. 코드를 읽어 각 시험이 그 변이에서 실패에 닿는 길만 확인했다.
- Windows 이름 있는 파이프(NPFS) 동작 두 가지를 문서로 확인하지 않았다. 이 PC의 시험에서 그렇게 보였다는 것뿐이다.
  - 동기 핸들의 0바이트 읽기는 바이트가 올 때까지 기다린다.
  - 겹친 쓰기는 버퍼에 자리가 있으면 곧바로 끝난다.
- 실제 에이전트와 서버 프로세스로 대화를 닫는 것은 보지 않았다.

REVIEW AIC-CLOSE 8e4d01e7f5c3b51f1614b1798f398428bff58cab verdict=PASS
