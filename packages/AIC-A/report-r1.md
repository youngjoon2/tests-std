# AIC-A 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-A | status: blocked
- branch: pkg/AIC-A | commit: da48e2b4e6f7fa38199618d68ca0806d4f8c13e8 | gate: FAIL

## 변경 요약
- **`hbs_agent`**
  - `Conversation::open_with_control` 본문을 썼다.
    - `open`과 같은 차례로 연다. 지식 서버 다음에 `hbstudio-operate`, 실행 파일, `["--ticket", <표 경로>]`, 빈 `env`를 준다.
    - 표는 스냅샷과 같은 핸들 기준(`OwnedSnapshot`)의 새 파일이다. 덮지 않는다.
    - 표는 사본 준비와 에이전트 띄우기 **앞에** 쓴다. 그래서 `ControlFailure`가 나도 대화의 다른 것은 아직 만들어지지 않았다.
    - 그 뒤 단계(사본, 스냅샷, 띄우기, 악수)가 실패하면 표도 지운다.
    - 닫을 때는 회수를 확인한 뒤에만 지운다. 회수하지 못하면 `ProcessNotReaped`이고 표가 남는다.
  - `ControlFailure::NotInThisStage`를 지웠다.
  - `SessionPlaces::ticket`을 더했다. `allocate`가 `control` 폴더를 함께 만든다.
  - `CloseReport::{ticket_path, ticket}`을 더했다.
  - 시험: `tests/session/control.rs`, 손 대본 `tests/data/operate-session.script`, 소스 안 시험 하나.
- **`hbs_assist`**
  - `operate`의 본문(`src/operate/cards.rs`): 카드, 번호, 턴 묶음, 한 번에 하나, `Check`·`card_available`·승인·`Perform`, 기다림 넷과 `card_resumes`, 설정 11, 늘 허용과 `revoke_allowed`, 턴 취소·대화의 끝과 `OperateEvent::Ended`, 철회, `finish_operation`의 답, 카드 한도와 `dropped`.
  - 통로(`src/operate/link.rs`)
    - `Peer::start_with_control`이 대화 폴더를 만든 뒤 `host::Channel::open`으로 채널을 만들고, 표를 쓰며 둘째 서버로 연다.
    - 채널은 `operate::Link`로 모델에 온다(`Assist::attach_operations`).
    - 배경 실행기의 일이 채널을 지니고 사건을 차례로 모델에 주며 답을 차례로 쓴다. 모델은 `Channel::reply`를 부르지 않는다.
    - 실행 파일이 없으면 `조작 서버 없음 {경로}`, 채널이나 표를 만들지 못하면 `통로를 만들지 못함: {글}`이다. 그때는 지식 서버만으로 연다.
  - 대화의 수명에 이었다(`session.rs`, `lib.rs`).
    - `request_cancel`: 그 턴의 열린 카드를 끝낸다.
    - `closing`, `unavailable`, `close`: 열린 카드를 끝내고 통로를 닫는다.
    - `close`, `accept_launch`: 카드를 지운다.
  - `peer.rs`: 골격의 `ControlFailure::NotInThisStage` 팔을 지웠다. 닫기 보고에 표의 단계를 더했다.
  - `propose_new_file`은 **쓰지 않았다**(`NotInThisStage`). 아래 「리드에게 요청」 2.
  - 시험: 소스 안 `src/operate/tests.rs`(아홉), 통합 `tests/operate.rs`(넷).
- **`hbs_view_review`**: 바꾸지 않았다(요청 2).
- **문서**
  - `hbs_agent.md`, `hbs_assist.md`의 「AI 조작」.
  - `hbs_control_mcp.md`
    - 상태 줄.
    - 6.4절: 이미 답한 요청의 철회.
    - 6.5절: 앱이 답하기 전에 통로가 끝난 호출의 `channel_closed`. id 없는 -32014.
    - 6.6절: -32014 행.
    - 9절: 「시험(구현 꾸러미 AIC-A)」.
    - 10절: 골격 블록(`serve`의 `Send + 'static`, `ChannelError::Unwritable`, `NotInThisStage` 없음)과 `reply`가 막히는 것.

## 수용 기준별 근거
1. **둘째 서버와 표.** `session::control::the_operation_server_follows_the_knowledge_server_and_its_ticket_goes_with_the_close`.
   - 재생 상대의 일지가 손 대본과 같다. `session/new`의 `mcpServers`가 지식 서버, 그다음 `hbstudio-operate`, 실행 파일, `["--ticket", <경로>]`, `"env":[]`다.
   - 대화가 열린 동안 `control\ticket.json`의 바이트가 `fixtures/s10/control/ticket.json`이다.
   - 회수한 닫기 뒤 `CloseReport::ticket`이 `Finished(Ok)`이고 표, 사본, 스냅샷이 없다.
   - 회수하지 못하면 남는다: `conversation::tests::a_ticket_is_removed_only_after_the_agent_was_reaped`(`ProcessNotReaped`, 실패한 close, `NotNeeded`).
2. **띄우지 않는 실패.** `session::control::a_missing_server_or_an_unwritable_ticket_starts_no_agent`.
   - 없는 파일, `.exe`가 아닌 파일, 상대 경로는 `ControlFailure::Executable`이다.
   - 없는 폴더, 사본 폴더, 스냅샷 폴더, 대화 폴더 밖, 이미 있는 파일은 `ControlFailure::Ticket`이다. 이미 있던 파일의 바이트는 그대로다.
   - 모두 일지가 없고(에이전트가 돌지 않음) 사본 표지와 스냅샷도 없다.
3. **모델 시험.**
   - `operate::tests::the_references_give_their_card_states_and_answers`가 A 몫의 손 기준 열넷을 돈다: `look`, `allowed-simulation`, `refused`, `unavailable`, `bench-arming`, `bench-armed`, `without-approval`, `kind-allowed`, `turn-cancel`, `withdrawn`, `busy`, `channel-closed`, `new-project`, `import-proposal`.
     - `p>` 줄은 통로의 사건이다.
     - `! person`·`! turn`·`! setting` 줄은 사람의 몫이다.
     - 모델이 옮기지 않는 `! card` 옮김은 시험이 조립의 몫으로 한다: `card_available`, `card_waits`, `card_resumes`, `finish_operation`(결과는 다음 `p<`).
     - 카드마다 상태·승인 차례가 같다. 모델이 채널의 일에 넘긴 답을 코덱으로 쓰면 `p<` 줄과 바이트로 같다. 답은 그 자리에 하나씩이다.
   - 인사와 그 거부 셋은 채널의 몫이라 `tests/operate.rs`가 실제 파이프로 본다.
     - `a_refused_first_message_ends_the_models_channel`: `ticket-refused`, `protocol-unsupported`, `hello-required`. 손 기준의 바이트, 닫힌 파이프, 모델의 `Ended(TicketRefused)`·`Ended(Protocol(<이름>))`.
     - `a_look_operation_goes_from_the_pipe_to_its_card_and_back`: 인사(채널의 비밀)와 조회 하나.
     - `a_second_request_while_one_waits_is_busy_on_the_pipe`: `busy`.
   - 「계약과 다른 점」 1을 보라.
4. **턴, 끝, 설정 11, 늘 허용.**
   - `a_cancelled_turn_refuses_its_cards_that_have_not_performed`
     - 무장 확인 기다림과 가용성 확인 중의 카드는 `turn_cancelled`이고 `Ended`가 나온다.
     - 허용 기다림의 카드에는 `Ended`가 없다(손 기준 `turn-cancel`).
     - 그 턴의 다음 요청은 가용성을 보지 않고 곧바로 `turn_cancelled`다. 턴이 끝난 뒤에는 `no_turn`이다.
     - 수행 중인 카드는 그대로다.
   - `the_conversations_end_refuses_its_open_card_and_closes_the_channel`
     - 수행 중인 카드가 `conversation_closed`이고 `Ended`가 나온다.
     - 답이 먼저 가고 링크가 끊긴다. 통로는 `Ended(Closed)`다.
     - 늘 허용을 잊고, 새 대화는 카드 1부터다.
   - `setting_11_and_the_allowed_list_decide_only_what_they_cover`
     - 설정 11이 켜지면 바꿈·벤치는 `WithoutApproval`, 조회·안전 쪽은 `None`이다.
     - 이미 허용 기다림인 카드는 그대로다.
     - 늘 허용은 그 동작 하나, 그 대화 하나다. 거둔 뒤 다음 카드는 허용 기다림이다.
     - 없는 것을 거두면 `NotAllowed`다.
   - `busy`는 3의 두 시험이 본다.
5. **거부와 철회.** `a_withdrawal_ends_only_a_card_that_has_not_performed`.
   - 가용성 확인 중의 철회는 `Ended`와 답이다.
   - 이미 답한 요청과 모르는 요청의 철회는 아무것도 하지 않는다.
   - 벤치 실행 확인 기다림은 철회되지 않는다.
   - [거부]한 카드에는 `Perform`이 없다.
   - 3의 시험도 모든 손 기준에서 `Perform`이 수행 중이 된 카드마다 하나임을 본다.
6. **새 파일의 제안: 충족하지 못함(막힘).** 요청 2.
7. **gate: FAIL.**
   - 실패는 `hbstudio`의 AIC-V 시험 하나다: `assembly::assist::operation_answer_tests::an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`. 골격의 답(`AI operation: not in this stage` 두 번)을 기대한다. 요청 1.
   - `NotInThisStage`는 `hbs_agent`에 없다. `hbs_assist`에는 `propose_new_file`과 그 갈래가 남았다. gate가 센 4회는 그 자리의 코드와 주석이다.
8. **시험마다 잡을 변이.**

| 시험 | 잡을 변이 |
|---|---|
| `hbs_agent` `session::control::the_operation_server_follows_…_goes_with_the_close` | 둘째 서버를 빼거나 앞에 둠, `--ticket` 아닌 인자나 비지 않은 `env`, 표를 다른 자리·바이트로 씀, 회수한 닫기 뒤 표를 남김 |
| `hbs_agent` `session::control::a_missing_server_or_an_unwritable_ticket_starts_no_agent` | 실행 파일 검사를 빼고 에이전트를 띄움, 표의 자리 검사를 빼서 사본 폴더에 씀, 있는 표를 덮어씀 |
| `hbs_agent` `conversation::tests::a_ticket_is_removed_only_after_the_agent_was_reaped` | 회수와 상관없이 표를 지움 |
| `operate::tests::the_references_give_their_card_states_and_answers` | 수행 중인 카드를 철회로 끝냄(실제로 넣어 보았다: `withdrawn.operate line 28: NotAwaiting(2)`로 실패하고, 되돌렸다) |
| `operate::tests::a_cancelled_turn_refuses_its_cards_that_have_not_performed` | 턴 취소가 수행 중인 카드도 끝냄, 기다림 카드에 `Ended`를 내지 않음 |
| `operate::tests::the_conversations_end_refuses_its_open_card_and_closes_the_channel` | 닫기가 수행 중인 카드를 남김, 링크를 끊기 전에 답하지 않음, 늘 허용이 대화를 넘음 |
| `operate::tests::a_withdrawal_ends_only_a_card_that_has_not_performed` | 이미 답한 요청의 철회에 둘째 답, 거부한 카드에 `Perform` |
| `operate::tests::setting_11_and_the_allowed_list_decide_only_what_they_cover` | 늘 허용이 다른 동작을 덮음, 설정 11이 기다리는 카드를 바꿈, 조회에 승인 낱말 |
| `operate::tests::a_call_out_of_the_cards_state_is_refused` | `finish_operation`이 다른 승인·다른 카드·모델의 결과를 받음, 상태 밖의 답 |
| `operate::tests::the_card_bound_keeps_the_open_card` | 한도가 열린(가장 오래된) 카드를 뺌, `dropped`가 빠진 수가 아님 |
| `operate::tests::a_delivery_of_an_earlier_channel_is_dropped` | 앞 채널의 사건을 받음 |
| `operate::tests::an_answer_not_written_is_told_and_an_end_keeps_its_reason` | 쓰지 못한 답을 버림, 닫기가 `TicketRefused`를 `Closed`로 덮음 |
| `tests/operate.rs` `a_look_operation_goes_from_the_pipe_to_its_card_and_back` | 채널의 일을 띄우지 않음, 답이 파이프에 가지 않음 |
| `tests/operate.rs` `a_refused_first_message_ends_the_models_channel` | 모델이 채널의 끝을 버림 |
| `tests/operate.rs` `a_second_request_while_one_waits_is_busy_on_the_pipe` | `busy` 검사를 뺌, 답의 차례가 바뀜 |
| `tests/operate.rs` `a_long_answer_is_written_whole_before_the_close` | 닫기가 앞서 넘긴 답보다 먼저 감, 긴 답을 자름 |

9. **계약 59의 시험·상태 줄.** 9절에 「시험(구현 꾸러미 AIC-A)」를 더했다. 상태 줄을 맞췄다.
10. **시험의 경계.**
    - 실제 AI 에이전트를 띄우지 않는다(`hbs_agent`는 재생 상대 `hbs-peer.exe`).
    - `%LOCALAPPDATA%`에 쓰지 않는다. scratch는 `target\testkit\`이고, `hbs_assist`의 시험은 파일을 쓰지 않는다.
    - TCP가 없다. 파이프는 시험마다 새 이름이다.

## 설계 결정과 이유
- **통로를 누가 지니나.** 피어가 채널을 만들고, 모델이 띄운 배경 실행기의 일(`link::drive`)이 그 채널을 지닌다.
  - `PeerEvent`에 갈래를 더하면 `hbstudio`의 빈틈없는 `match`가 깨진다(범위 밖). 그래서 채널은 따로 `Link`로 온다.
  - 모델은 채널을 지니지 않고 답을 줄(`mpsc`)에 넣는다. 그래서 `reply`가 전경에서 불리지 않는 것이 타입으로 정해진다.
- **`Peer::start`를 그대로 두었다.** 서명을 바꾸면 조립이 깨진다. `start_with_control`을 더했고, 둘은 같은 `begin`을 부른다. P가 옮기면 `start`는 쓰이지 않게 된다.
- **표를 먼저 쓴다.** 그래서 `ControlFailure`(실행 파일, 표)가 나도 사본·스냅샷·에이전트가 아직 없다. 피어는 같은 대화를 `open`으로 다시 열 수 있다(계약 6.1절의 "지식 서버만으로 연다").
- **끝나지 않은 카드는 하나까지다.** 그래서 열린 카드의 요청 id 하나만 지닌다.
  - 한도는 끝난 카드 가운데 가장 오래된 것부터 뺀다. 열린 카드는 빼지 않는다.
  - 한도는 기록 행의 수 한도(256)다. 바이트 한도는 걸지 않았다.
- **설정 11과 늘 허용은 `card_available` 때 읽는다.** 승인을 정하는 때다. 그래서 "이미 허용 기다림인 카드는 바뀌지 않는다"를 지킨다.
- **`finish_operation`이 받는 결과.**
  - `Checking`에는 `Unavailable`만 받는다.
  - `Performing`에는 같은 승인의 `Performed`·`CouldNotPerform`과, 수행 직전에 다시 본 가용성의 `Unavailable`을 받는다.
  - 네 기다림에는 같은 승인의 `Performed`·`CouldNotPerform`을 받는다. 손 기준 `new-project`는 마법사 기다림에서 곧바로 `수행함`이 된다.
  - 그 밖은 `NotAwaiting`이다.
- **답을 쓰지 못한 때.**
  - 채널이 끝나서 못 쓴 답은 따로 말하지 않는다. 통로의 상태가 그것을 보인다.
  - 그 밖의 실패(시스템의 글, 코덱의 거부)는 대화의 기록 행이다: `AI 조작의 답을 보내지 못함` / `AI operation answer not sent`, 본문 `카드 {n} · {글}`.
- **오류의 글.** 다른 크레이트의 `Display`를 화면 글에 넣지 않는다(hbstudio의 한 언어 시험). `Io`는 시스템의 글, 그 밖은 철자(`Debug`)다.
- **시험의 몫.** 카드의 차례는 소스 안 시험이 사건을 직접 넣어 본다. 실제 파이프로는 사건이 처리된 때가 보이는 자리만 본다.

## gate 출력
```
[gate] Scans: 3238 files (3226 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 4 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 851 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_agent, hbs_assist]; crate entries [hbstudio]; readers of changed files [hbs_view_conversation (docs/interfaces/hbs_assist.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1665 file(s) from 53 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 467 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] FAIL [tests]: cargo test failed (exit 101)
```
실패한 시험은 하나다.
```
test assembly::assist::operation_answer_tests::an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told ... FAILED
assertion `left == right` failed
  left: [("No operation card 1", "조작 카드 1 없음"), ("Not always allowed in this conversation: save_document", "이 대화에서 늘 허용하지 않은 동작: save_document")]
 right: [("AI operation: not in this stage", "AI 조작: 이 단계에 없음"), ("AI operation: not in this stage", "AI 조작: 이 단계에 없음")]
```
- 그 앞의 시험은 모두 통과했다: `hbs_agent` 19+10, `hbs_assist` 38+4, `hbs_bench` 5+251, `hbs_view_conversation` 26.
- 시험의 기대값만 위의 `left`로 바꿔(커밋하지 않고 되돌림) `cargo test -p hbstudio --all-features --locked --no-fail-fast`를 돌렸다. lib 11, 통합 303(한 언어 시험 포함), example 1이 모두 통과했다.

## 계약과 다른 점, 남은 것
1. **수용 기준 3의 "통로는 시험이 맡은 파이프 손님".**
   - 열넷의 카드 차례는 사건을 직접 넣는 소스 안 시험이 본다.
   - 실제 파이프로는 인사와 거부 셋, 조회, `busy`, 긴 답과 닫기만 본다.
   - 까닭: 아무것도 바꾸지 않는 사건(수행 중인 카드의 철회)이 모델에 닿은 때를 파이프 쪽에서는 볼 수 없다. sleep 없이는 그 차례를 잡지 못한다.
2. **"막힌 `reply`는 `close`가 끝낸다"(지시 판단 7)를 이루지 못했다.**
   - `host::Channel`의 `close(self)`는 채널을 가져간다. 같은 채널을 빌린 `reply`가 도는 동안에는 안전한 Rust로 부를 수 없다. `Drop`도 마지막 소유자만 부른다.
   - 이 판에서 막힌 답은 파이프의 끝이 끝낸다. 대화가 닫혀 에이전트의 트리(서버)가 끝나면 쓰기가 실패하고, 그 뒤 일이 채널을 닫는다.
   - 계약 10절과 `hbs_assist.md`에 그대로 적었다.
   - `a_long_answer_is_written_whole_before_the_close`가 보는 것: 긴 답과 닫기를 전경이 곧바로 받고, 답이 닫기보다 먼저 온전히 간다. 막힌 쓰기를 닫기가 끊는 것은 시험하지 못했다.
3. **새 파일의 제안(수용 기준 6)은 쓰지 않았다.** 요청 2.
4. **계약에 규칙이 없어 짓지 않은 것.** 둘 다 열린 카드를 그대로 둔다. 요청 4.
   - 취소 없이 끝난 턴(`finish_turn`, `failed_host_turn`).
   - 통로가 끝난 뒤. 이때 사람이 [허용]하면 수행은 되지만 답은 서버에 닿지 않는다.
5. **남긴 표면.**
   - `Peer::start`는 그대로 남겼다(위 설계 결정).
   - `Link::ready`는 피어 밖에서 만든 채널을 잇는 표면이다. 지금 쓰는 곳은 시험뿐이다.

## 의존성과 lock 변경
없음. `Cargo.toml`과 `Cargo.lock`을 바꾸지 않았다. `hbs_testkit`을 `hbs_assist`의 dev 의존으로 더하면 `Cargo.lock`이 바뀌므로 더하지 않았다.

## 리드에게 요청
1. **범위: `crates/hbstudio/src/assembly_assist.rs`.** gate를 막는 것은 이것뿐이다.
   - AIC-V의 시험이 골격의 `NotInThisStage` 답을 기대한다. 기대값을 위의 `left`로 바꾸면 hbstudio가 모두 통과한다(확인함).
   - 그 시험의 문서 주석 "its skeleton's NotInThisStage until package AIC-A"도 고쳐야 한다.
   - `propose_new_file`까지 쓰고 나면 `operate_refusal`의 `OperateError::NotInThisStage` 팔도 지워야 한다.
2. **새 파일의 제안에 판정이 필요하다.**
   - (a) 행의 글이 `hbs_view_review.md`와 `ux.md`에 없다. 지시가 말한 「AI 조작」 절도 없다. 계획에는 한국어 `새 파일 <경로>`와 "제안한 카드"뿐이다. 영어 짝, 카드를 적는 글, 행에 보이는 수락 거부의 꼴을 정해 주세요.
   - (b) 계획 비교(전원 넣는 줄 → 개별 확인, 모두 수락에서 빠짐)는 조립의 분석이 판단한다. 고정된 `propose_new_file(NewFileProposal)`으로는 그 분석이 모델에 오지 않고, 모델은 `hbs_workspace`에 닿지 않는다. 분석 없이 위험 없음으로 보이면 정직성 위반이다. 길을 정해 주세요: 둘째 메서드, 또는 `NewFileProposal`을 바꾸는 계약 변경.
   - (c) 대상이 틀렸거나 겹친 대상의 거부를 말할 `OperateError` 갈래가 없다. 판단 1에 따라 더하지 않았다. 갈래를 더할지, 검토에 거부된 행으로 보일지 정해 주세요.
   - (d) 수락을 조립에 알릴 길이 없다. `ReviewAction`에 갈래를 더하면 조립의 빈틈없는 `match`가 깨진다. 후보는 `AssistEvent`의 새 갈래와, 쓰기 결과를 모델에 돌려주는 메서드다.
3. **AIC-M2에 채널을 가져가지 않는 닫기를 요청할지.** 예: 복제할 수 있는 `Closer`, 또는 `close(&self)`. 그래야 판단 7을 이룰 수 있다.
4. **취소 없이 끝난 턴과 통로의 끝 때 열린 카드를 어떻게 할지.** 지금은 그대로 둔다.
5. **카드 한도.** 행 수(256)로 읽었다. 바이트 한도도 걸지 정해 주세요.
6. **새 기록 행 캡션** `AI 조작의 답을 보내지 못함` / `AI operation answer not sent`를 받을지 정해 주세요.

REPORT AIC-A da48e2b4e6f7fa38199618d68ca0806d4f8c13e8 gate=FAIL
