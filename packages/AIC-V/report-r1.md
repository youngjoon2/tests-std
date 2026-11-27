# AIC-V 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-V | status: blocked
- branch: pkg/AIC-V | commit: db88db9656abee9450d5b8f40608536bf86a8d0e | gate: FAIL

## 변경 요약

- **막힌 것(하나).** 계약(`hbs_view_conversation.md` 「AI 조작 카드」, plan의 V)이 정한 대로 `ConversationAction`에 갈래 둘(`AnswerOperation(u64, CardAnswer)`, `RevokeAllowed(&'static str)`)을 더했다. `crates/hbstudio/src/assembly_assist.rs:503`의 `chat()`이 `ConversationAction`을 와일드카드 없이 모두 가린다. 그래서 `hbstudio`가 E0004로 컴파일되지 않고 gate가 clippy 단계에서 FAIL이다. 그 파일은 범위(path) 밖이라 고치지 않았다(「리드에게 요청」 R1). 그 밖의 gate 단계(paths, format, layers, scans, dependencies)는 통과했다. gate가 고른 나머지 크레이트의 시험은 따로 돌렸고 모두 통과했다(「gate 출력」 아래).
- `hbs_schema::language::StatusWord`: `ux.md` 3의 AI 조작 행의 짝 스물셋을 두 표의 차례대로 더했다. 첫 표(축) 끝, `Hint` 뒤에 "AI 조작" 축 열하나와 "AI 조작 승인" 축 셋이 온다. 둘째 표(문구) 끝, `OperatorDidNotAnswerInTime` 뒤에는 인자 이유 다섯, `AiOperationsUnavailable`, `AiOperationsProceedingWithoutApproval`, `AiOperationsAlwaysAllowed`, `StartedByAnAiAgent`가 온다.
- `docs/spec/ux.md` 3절(3절만 고쳤다): 「AI 조작의 낱말」 표의 행을 위 두 표로 옮겼다.
  - 축 두 행은 첫 표의 끝에 글자 그대로 옮겼다(`hbs_view_settings`의 시험이 그 행을 글자 그대로 읽는다).
  - 문구 행은 둘째 표의 세 칸(문구 | English | 쓰는 곳)으로 옮겼다. 값이 붙는 문구는 낱말만 짝이고, 꼴(`{경로}` / `{path}`)은 "쓰는 곳"에 적었다.
  - 근거 칸에 있던 `AI 조작 · 승인 없이 진행(설정 11)`은 제 행으로 올렸다.
  - 옛 블록 자리에는 그 행들을 가리키는 문단을 남겼다. 다른 문서가 「AI 조작의 낱말」을 가리키기 때문이다.
- `hbs_view_conversation`
  - 새 모듈 `src/operations.rs`가 카드의 글을 짓는다: 카드의 줄(머리, 등급, 인자, 상태와 승인), 낱말과 아이콘, 동작의 제목 표 35, 머리 아래 줄.
  - `src/lib.rs`
    - 행: 기록 행 갈래 셋(`Operation`, `Answers`, `DroppedOperations`). 카드는 기록 끝에 오고, 끝난 카드도 남으며, 가상 목록으로 그린다.
    - 표면: `pub fn show_operations`. 모델이 바뀔 때 패널이 부르고, 시험은 손으로 지은 스냅샷을 준다.
    - 답 단추: `허용 기다림`인 카드에만 셋이 있다.
    - 키: Shift+Alt+A와 Shift+Alt+X는 포커스가 있는 카드로 간다. 두 종류의 카드가 함께 기다리고 포커스가 어느 카드에도 없으면 아무것도 고르지 않는다. 답 단추에서 Escape는 [거부]다. 처음 포커스는 [거부]다.
    - 그 밖에: 머리 아래 줄과 [거두기], 카드 행의 Ctrl+C.
  - `src/tests.rs`: 시험 도우미 여덟을 `pub(crate)`로 바꿨다.
  - `src/operations/tests.rs`: 새 시험 열하나.
- 문서: `docs/interfaces/hbs_view_conversation.md`에 「꾸러미 AIC-V가 정한 것」(글, 키와 포커스, 차이, 시험)을 더했다. `docs/interfaces/hbs_schema.md`에는 새 낱말을 적었다.

## 수용 기준별 근거

1. **카드의 낱말과 아이콘, 두 언어(창 없는 frame 기록).**
   - `every_card_line_of_the_references_is_the_state_line_the_panel_draws`: 손 기준 열여덟 파일의 `! card` 줄 87개 모두. 상태 열하나 가운데 손 기준에 있는 열, 승인 셋, 거부의 다섯 이유, `수행하지 못함`과 `쓸 수 없음`의 이유를 본다.
   - `each_state_line_has_both_languages_and_its_icon`: 손 기준에 없는 `실행 전 확인 기다림`을 포함해 두 언어와 아이콘.
   - `a_card_is_drawn_with_its_head_grade_arguments_and_state_icon`: 기록 안에 그려진 `status:<아이콘>:<글>` 선택자를 두 언어로 본다.
   - 상태와 승인은 `<상태> · <승인>` 한 줄이다.
   - 남은 것: `수행함` 카드는 이 크레이트에서 지을 수 없다(R3). 그래서 `수행함`은 낱말 함수로만 본다.
2. **답 단추와 키.** `only_a_card_waiting_for_approval_has_the_three_answers_and_they_answer_it`(기다림 넷과 수행 중인 카드에는 단추가 없다. 단추마다 그 카드의 그 답을 낸다), `the_answer_keys_go_to_the_card_with_the_focus`(권한 카드와 조작 카드가 함께 기다릴 때 포커스의 카드로 간다, 포커스가 없으면 아무것도, Escape, 처음 포커스).
3. **끝난 카드가 남고 가상화하며 빠진 수가 보인다.** `ended_cards_stay_only_the_rows_in_view_are_built_and_dropped_cards_are_counted`(카드 400개, `dropped` 7). 앞 시험의 끝에서도 답한 카드는 행이 남고 단추만 없어진다.
4. **머리 아래 줄.** `the_lines_under_the_head_say_the_channel_and_setting_11`(`ticket-refused`, `hello-required`, `protocol-unsupported`의 `! conversation` 줄, 설정 11), `each_allowed_operation_has_its_line_and_revoke`(`kind-allowed`의 `! allowed` 줄과 그 차례, [거두기]).
5. **`hbs_schema`의 낱말 시험.** `each_word_in_both_ux_tables_has_its_declared_translation`이 옮긴 표로 그대로 통과한다. 새 시험 `no_table_of_words_stands_outside_the_two_compared_tables`를 더했다.
6. **핵심 gate PASS.** 충족하지 못했다: R1의 `hbstudio` 컴파일 오류.
7. **새 시험마다 잡을 변이.**
   - `no_table_of_words_stands_outside_the_two_compared_tables`: 낱말 표를 규칙 뒤(견주지 않는 자리)에 다시 두는 것. AI 조작 낱말이 `StatusWord`에 없는 것.
   - `every_card_line_of_the_references_is_the_state_line_the_panel_draws`: `수행 중`을 다른 상태의 낱말로 그리는 것. 수행 중인 카드에서 승인을 빠뜨리거나 쓸 수 없는 카드에 승인을 붙이는 것. 거부를 다른 이유로 그리는 것.
   - `each_state_line_has_both_languages_and_its_icon`: 한 언어뿐인 낱말. 영어 줄에 한국어 이유. 승인 없이 진행한 카드나 수행한 카드의 아이콘이 틀린 것.
   - `a_card_is_drawn_with_its_head_grade_arguments_and_state_icon`: 기록에 그려지지 않는 카드. 아이콘 없는 상태 줄. 언어가 바뀌어도 앞 언어로 남는 카드.
   - `only_a_card_waiting_for_approval_has_the_three_answers_and_they_answer_it`: 무장 확인을 기다리는 카드의 답 단추. 다른 카드나 다른 답을 내는 단추. 답한 뒤 남는 단추.
   - `the_answer_keys_go_to_the_card_with_the_focus`: 조작 카드가 기다리는데 하나뿐인 권한 카드로 가는 키(전의 지름길). 키가 닿지 않는 조작 카드. Escape가 거부가 아닌 것. 권한 카드의 선택지에서 포커스를 빼앗는 것.
   - `ended_cards_stay_only_the_rows_in_view_are_built_and_dropped_cards_are_counted`: 가상 목록 밖에 그린 카드(끝을 보는 동안 첫 카드의 머리가 그려짐). 끝난 카드를 기록에서 빼는 것. 빠진 수를 말하지 않거나 첫 카드 아래에 두는 것.
   - `the_lines_under_the_head_say_the_channel_and_setting_11`: 거부된 통로에 줄이 없는 것. 규약 오류에 받은 이름이 없는 것. 설정 11이 켜졌는데 줄이 없는 것. 열린 통로에 줄이 있는 것.
   - `each_allowed_operation_has_its_line_and_revoke`: 허용한 차례와 다른 차례. 다른 동작을 거두는 [거두기]. 목록이 빈 뒤에 남는 줄.
   - `the_title_of_each_operation_is_the_contract_tables`: `hbs_assist.md` 표와 다른 제목.
   - `the_argument_line_names_each_given_argument`: 주지 않은 선택 인자를 빈 값으로 그리는 것. 인자의 차례가 다른 것.
   - `ctrl_c_copies_the_lines_of_the_chosen_operation_card`: 카드 행에서 아무것도 복사하지 않거나 한 조각만 복사하는 것.
8. **창 없는 시험이 닫은 것.** 위 시험들(그려진 선택자, 경계 상자의 위아래, 포커스, 보이는 행만 칠해짐).

   **소유자 확인 필요.**
   - 카드의 들여쓰기와 모양.
   - 좁은 패널에서 답 단추 셋이 한 행에 들어가는지. 영어 `Always allow in this conversation`이 길다.
   - 긴 이유가 72자 조각으로 이어지는 모양.
   - 머리 아래 줄의 자리.
   - 카드가 기다리기 시작할 때 포커스가 [거부]로 옮겨 가는 느낌.
   - Escape.

## 설계 결정과 이유

- **문구 행의 꼴.** 낱말만 `StatusWord`의 짝이고 값의 꼴은 "쓰는 곳"에 적었다. `Phrase::new`는 두 언어의 치환 이름이 같아야 받는데, 표는 `{경로}` / `{path}`처럼 다르다. 같은 적기의 전례가 `이 버전이 모르는 값`이다.
- **`AI 조작 · 승인 없이 진행(설정 11)`.** 아이콘이 붙는 상태 줄이라 근거 칸에서 제 행(낱말)으로 올렸다. 새 글이 아니고 ux 3과 8.1에 이미 있던 글이다.
- **`show_operations(snapshot, window, cx)`는 공개다.** `RunPanel::show`와 같은 꼴이다. 패널이 모델(`Assist::operations`)이 바뀔 때마다 부르고, Arc가 같으면 아무것도 하지 않는다. 시험은 손으로 지은 스냅샷을 준다. 모델에는 스냅샷을 넣는 표면이 없다.
- **답은 갈래 하나에 `CardAnswer`를 싣는다.** `Assist::answer_card(card, answer)`에 그대로 대응하기 때문이다. 거두기는 `RevokeAllowed(&'static str)`이다(`revoke_allowed(&str)`).
- **상태의 낱말을 중간 타입 `CardWord`로 나눴다.** `CardState`에서 낱말과 승인을 고르는 일과, 그것을 그리는 일(글, 아이콘)을 나눴다. `수행함`의 글은 카드 상태 없이도 시험할 수 있다(R3).
- **끝난 카드의 결과의 줄.** 상태 줄(낱말, 이유, 승인)이 결과의 줄이다. 사실(`facts`)의 줄은 그리지 않는다(R5).
- **인자의 줄.**
  - `Option`인 인자는 있을 때만 쓴다.
  - 필수 인자와 참·거짓(`debug false`, `on true`)은 늘 쓴다. 타입이 지닌 실제 값이다.
  - 철자 값 다섯은 `Debug` 글로 쓴다(R2).
- **처음 포커스.**
  - 카드가 `허용 기다림`이 될 때 패널이 포커스를 지니고 다른 카드의 단추에 포커스가 없으면, 그 카드의 [거부]가 포커스를 받는다.
  - 패널 밖(편집기)의 포커스는 가져오지 않는다. 사람이 다른 곳에서 치는 키가 카드에 닿지 않게 하려는 것이다.
  - 권한 카드의 선택지에 있는 포커스도 빼앗지 않는다.
  - 포커스를 지닌 답 단추가 사라지면 기록이 포커스를 받는다.
- **머리 아래 줄은 모든 단계에서 패널 맨 위에 둔다.** ux 8.1이 "늘 보인다"고 한다.
- **늘 허용 줄의 제목.** 스냅샷에서 그 동작의 가장 새 카드로 찾는다. 카드가 다 빠졌으면 도구 이름 그대로다(R8). 도구 이름은 전송 필드 목록(`wire-fields.txt`)에 있어 뷰가 이름으로 표를 둘 수 없다.
- **두 카드가 함께 기다릴 때의 키.** 하나뿐인 권한 카드에 포커스 없이 키를 주던 지름길은, 조작 카드가 기다리지 않을 때만 남겼다(전과 같다).

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_schema, hbs_view_conversation]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
error[E0004]: non-exhaustive patterns: `&hbs_view_conversation::ConversationAction::AnswerOperation(_, _)` and `&hbs_view_conversation::ConversationAction::RevokeAllowed(_)` not covered
   --> crates\hbstudio\src\assembly_assist.rs:503:15
error: could not compile `hbstudio` (lib) due to 1 previous error
[gate] FAIL [clippy]: cargo clippy (non-test targets, unwrap family forbidden) failed (exit 101)
```

gate가 멈춘 뒤 토큰 스크립트로 따로 돌린 것(커밋한 내용 그대로):
- `cargo clippy -p hbs_view_conversation --all-targets -- -D warnings`와 `cargo clippy -p hbs_schema --all-features --all-targets -- -D warnings`: 경고 없음.
- `cargo test --all-features -p hbs_schema -p hbs_shell -p hbs_ui -p hbs_view_diagram -p hbs_view_explorer -p hbs_view_problems -p hbs_view_settings -p hbs_view_source -p hbs_workspace -p hbs_view_conversation`: 모두 통과, 실패 0(종료 코드 0).
- `hbstudio`와 `hbs_bench`의 시험은 돌리지 못했다(`hbstudio`는 컴파일되지 않는다).

## 계약과 다른 점, 남은 것

- **자리.** 카드는 그 조작을 부른 도구 호출의 행 뒤가 아니라 기록 끝에 온다. 대화의 행과 자리를 찾지 못한 권한 카드 뒤에, 카드의 차례로 그린다(R4).
- **사실의 줄.** `수행함 · 실행 <engine_run>` 같은 사실의 줄이 없다(R5).
- **인자의 철자 값.** 인자 `format`, `key`, `value`, `target`, `action`의 값은 표의 철자(`junit`, `theme_mode` 같은 것)가 아니라 `Debug` 글(`Junit`, `ThemeMode`, `Text("dark")`)이다(R2). 정직성 규칙 1에 걸리므로 R2가 풀리면 고쳐야 한다.
- **제목 시험.** 서른다섯 가운데 스물아홉만 시험이 동작을 짓고 계약 표와 견준다. `export_record`, `set_setting`, `choose_target`, `start_simulation`, `debug_control`, `start_bench_run`은 인자 타입을 이 크레이트가 지을 수 없다(R2).
- **그려진 `수행함` 카드.** 시험하지 못했다(R3).
- **`ChannelEnd::Io`의 이유.** `통로가 닫힘: <시스템의 글>` / `Channel closed: <system text>`로 지었다. ux 3에 이 꼴이 없다(R6).
- **`hbstudio` 쪽.** 조립이 두 갈래를 모델에 잇는 일은 지시대로 P의 몫이다. 지금은 R1 때문에 컴파일되지 않는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- **R1 (막힘).** `crates/hbstudio/src/assembly_assist.rs`의 `chat()`이 `ConversationAction`을 모두 가린다. 계약이 정한 새 갈래 둘을 더하면 `hbstudio`가 컴파일되지 않는다.
  - 요청: 그 파일을 범위에 넣어 갈래 둘의 팔을 더하게 하거나, 다른 판단을 주기를 바란다.
  - 팔이 할 일은 P의 잇기다: `Assist::answer_card(card, answer)`와 `Assist::revoke_allowed(name)`, 그리고 `OperateError`를 `HostMessage`로 바꾸기. 지금 그 둘은 `NotInThisStage`를 돌려준다.
- **R2.** `hbs_assist::operate`가 `Operation`의 인자 타입(`RecordFormat`, `LookSetting`, `SettingInput`, `RunTargetChoice`, `DebugAction`, `SimulationStart`, `BenchStart`)을 내보내지 않는다. 뷰는 계층 정책상 `hbs_wire`에 닿을 수 없다(dev 의존도 안 된다).
  - 그래서 뷰는 이 값들의 표 철자를 쓸 수 없고, 시험은 이 동작들을 지을 수 없다.
  - 요청: 계약 변경으로 이 타입들을 `hbs_assist::operate`에서 다시 내보내기를 바란다(「앞 물결이 기대는 표면」에 들지 않은 표면).
  - 철자 함수 `as_str()`는 main(79b9e61a, AIC-W)에 넷에만 있다. 이 가지의 base에는 없다. `SettingInput`에는 그것도 없어 갈래로 가려야 한다.
- **R3.** `Outcome::Performed { facts: hbs_wire::RawJson }`을 이 크레이트에서 지을 수 없다. `RawJson`의 경로도 생성자도 닿지 않는다.
  - 요청: `RawJson`이나 그 생성자를 `hbs_assist`가 내보내거나, P의 앱 시험이 그려진 `수행함` 카드를 보게 하기를 바란다.
- **R4.** `OperationCard`에는 대화의 도구 호출 id가 없다. 통로의 요청에도 ACP의 `toolCallId`가 없다. 그래서 「자리」(그 도구 호출의 마지막 행 뒤)를 아무도 정할 수 없다.
  - 기록 끝에 둔 지금의 꼴을 계약에 적을지, 다른 이음을 둘지 판단을 바란다.
- **R5.** 결과의 줄의 `수행함 · 실행 <engine_run>`은 사실(`RawJson`의 글)을 멤버 이름으로 읽어야 한다. 뷰는 전송 필드 이름을 쓰지 않고(설계 11장 규칙 5) JSON 해석기도 없다.
  - 타입 있는 요약을 모델이나 wire가 줄지, 사실의 줄을 빼는 것으로 계약을 고칠지 판단을 바란다.
- **R6.** `ChannelEnd::Io(글)`의 이유 꼴로 `통로가 닫힘: <시스템의 글>`을 지었다. ux 3의 `AI 조작 · 쓸 수 없음(이유)` 행에는 없다. 확인하거나 다른 꼴을 정해 주기를 바란다.
- **R7.** 새 고정 낱말 `프로젝트에 없는 파일` / `No such file in the project`(계약 59와 손 기준의 영어)와 같은 한국어를 `crates/hbs_view_run/src/settings.rs:569`가 `File not in the project`로 쓴다. 같은 뜻에 영어가 둘이다. P의 크레이트다.
- **R8.** 늘 허용 줄의 제목은 그 동작의 카드가 스냅샷에 남아 있을 때만 찾는다. 카드가 한도로 다 빠지면 도구 이름 그대로 보인다. 늘 제목으로 보이려면 이름에서 표를 찾는 표면(`OPERATIONS` 또는 `spec_named`)을 `hbs_assist`가 내보내야 한다(R2와 같은 계약 변경).

REPORT AIC-V db88db9656abee9450d5b8f40608536bf86a8d0e gate=FAIL
