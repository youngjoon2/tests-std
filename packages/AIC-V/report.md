# AIC-V 보고 (수정 회차 1)
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-V | status: done
- branch: pkg/AIC-V | commit: 57ae47c8b5536e052cc410f62ad1db271c75b59e | gate: PASS

## 변경 요약

**fix.md의 번호마다 한 일**
- **V1. 고침.** `crates/hbstudio/src/assembly_assist.rs`
  - `chat()`에 팔 둘을 더했다. `AnswerOperation(card, answer)`는 `Assist::answer_card`로, `RevokeAllowed(name)`는 `Assist::revoke_allowed`로 그대로 넘긴다.
  - 모델의 거부(`OperateError`)는 새 함수 `operate_refusal`이 두 언어의 `HostMessage`로 바꾼다. 다른 갈래처럼 `Err`로 돌려주므로 `host_chat_notice`가 대화 알림과 상태 표시줄로 보인다. 글은 다음과 같다.
    - `NotInThisStage`: `AI 조작: 이 단계에 없음` / `AI operation: not in this stage`
    - `UnknownCard`: `조작 카드 {n} 없음`
    - `NotAwaiting`: `조작 카드 {n}는 이 답을 기다리지 않음`
    - `NotAllowed`: `이 대화에서 늘 허용하지 않은 동작: {이름}`
  - 그 파일의 다른 것은 고치지 않았다.
  - 창 없는 앱 시험 `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`를 같은 파일의 `#[cfg(test)]` 모듈로 더했다. `tests/`는 범위 밖이라서다.
- **V2. 고침.**
  - `crates/hbs_assist/src/operate.rs`가 `hbs_wire::operate`에서 다시 내보낸다(`pub use`뿐): `BenchStart`, `DebugAction`, `LookSetting`, `OPERATIONS`, `OperationSpec`, `RecordFormat`, `RunTargetChoice`, `SettingInput`, `SimulationStart`, `spec_named`. `docs/interfaces/hbs_assist.md` 「AI 조작」의 골격과 새 항목 「다시 내보내는 것」에 그 목록과 까닭을 적었다.
  - 뷰는 닫힌 값을 표의 철자로 그린다: `format.as_str()`, `key.as_str()`, `target.as_str()`, `action.as_str()`. `SettingInput`은 갈래로 가려 받은 글이나 정수 그대로 그린다. `Debug` 글은 없다.
  - 제목은 `OPERATIONS`의 차례를 따르는 표 `TITLES: [Caption; OPERATIONS.len()]`에서 이름으로 찾는다(`title_named`). 그래서 늘 허용 줄은 카드가 다 빠진 뒤에도 제목이다.
  - 시험이 서른다섯 동작을 모두 짓는다.
- **V3. 받음.** `수행함`은 낱말 함수로만 본다. 그려진 `수행함` 카드는 AIC-P의 앱 시험이 본다(「남은 것」). `RawJson`은 다시 내보내지 않았다.
- **V4. 고침.** `docs/interfaces/hbs_view_conversation.md` 「AI 조작 카드」의 「자리」를 다시 썼다.
  - 꼴: 기록 끝, 카드의 차례다. 대화의 행과 권한 카드 뒤에 온다.
  - 까닭: ACP의 `toolCallId`가 MCP `tools/call`에도 `operate.request`에도 실리지 않는다.
  - 구현은 그대로다.
- **V5. 고침.** 카드에 사실의 줄을 두지 않고, 카드의 결과는 상태 줄(낱말, 이유, 승인)이다. 이 뜻으로 다음을 고쳤다.
  - `hbs_view_conversation.md`의 「줄」과 「꾸러미 AIC-V가 정한 것」.
  - `hbs_assist.md` 「카드의 글」의 인자·결과 문단: 사실의 줄은 없고, 사람은 앱의 그 화면에서 결과를 본다.
  - 범위 밖에 남은 같은 글은 「리드에게 요청」에 적었다.
- **V6. 고침.**
  - `ux.md` 3절의 문구 표에 `| 통로가 닫힘 | Channel closed | … |` 행을 더했다. 그 행의 "쓰는 곳"이 `통로가 닫힘: {시스템의 글}` / `Channel closed: {system text}`를 적는다(시스템의 글은 OS의 글 그대로).
  - `StatusWord::ChannelClosed`를 표의 차례(둘째 표 끝)에 더했다.
  - 뷰의 `ChannelEnd::Closed`와 `Io`가 이 낱말을 쓴다.
  - `AI 조작 · 쓸 수 없음(이유)` 행과 「AI 조작의 낱말」 문단, `hbs_schema.md`도 같이 고쳤다.
- **V7. 하지 않음(지시대로).** `hbs_view_run`의 `File not in the project`는 AIC-P의 몫이다.

**그 밖의 변경(앞 회차 이후)**
- `operations.rs`: `title(&Operation)`(갈래 가림)을 `TITLES`와 `title_named`, `title_text`로 바꿨다.
- 시험
  - 새 시험 `every_argument_line_is_drawn_with_the_tables_spellings_in_both_languages`.
  - `the_title_of_each_operation_is_the_contract_tables`와 `the_argument_line_names_each_given_argument`는 서른다섯 동작으로 넓혔다(`every_operation()`).
  - `each_allowed_operation_has_its_line_and_revoke`는 카드가 다 빠진 뒤에도 제목이 보이는지 본다.
- rustfmt가 이 회차의 파일들을 정리했다.

## 수용 기준별 근거

1. **핵심 gate PASS.** `hbstudio`가 컴파일된다. gate가 고른 모든 크레이트의 clippy와 시험이 통과했다(아래 출력).
2. **V2.**
   - `every_argument_line_is_drawn_with_the_tables_spellings_in_both_languages`: 인자가 있는 동작 스물넷 모두, 카드의 인자 줄을 한국어와 영어 창에서 그려진 글로 본다(`format lines`, `key ui_font_size · value 14`, `target simulated`, `action step_over` 들).
   - `the_argument_line_names_each_given_argument`: 서른다섯과 덧붙인 경우(`value dark`, `format junit`, `target bench`, `action continue`).
   - `the_title_of_each_operation_is_the_contract_tables`: 서른다섯 동작을 짓고, 그 이름이 `OPERATIONS`의 차례와 같고, 제목이 `hbs_assist.md` 표의 두 언어와 같다.
   - `each_allowed_operation_has_its_line_and_revoke`: 카드가 다 빠진 뒤에도 `AI 조작 · 늘 허용(이 대화) · 탭: 저장`이다.
3. **V1.** `hbstudio` `src/assembly_assist.rs`의 `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`.
   - 실제 `Assembly::start`로 scratch 폴더 위의 앱을 연다.
   - 대화 패널이 `AnswerOperation(1, Allow)`와 `RevokeAllowed(save_document)`를 낸다.
   - 그 둘이 모델에 닿아 골격의 `NotInThisStage`가 돌아오고, 그것이 대화 알림 두 개(`AI 조작: 이 단계에 없음` / `AI operation: not in this stage`)로 보인다.
4. **V4·V5·V6이 계약 문서와 ux 3에 있다.**
   - V4·V5: `hbs_view_conversation.md` 「AI 조작 카드」의 「자리」, 「줄」, 「꾸러미 AIC-V가 정한 것」. 그리고 `hbs_assist.md` 「카드의 글」.
   - V6: `ux.md` 3절의 `통로가 닫힘` 행.
5. **새 시험마다 잡을 변이**(이 회차에 새로 넣거나 넓힌 것).
   - `every_argument_line_is_drawn_with_the_tables_spellings_in_both_languages`: 그려진 카드에서 빠진 인자 줄. 닫힌 값을 프로그램의 이름(`Lines`, `UiFontSize`, `Text("dark")`)으로 그리는 것.
   - `the_title_of_each_operation_is_the_contract_tables`(넓힘): 계약 표와 다른 제목. 표의 차례에서 한 칸 밀린 `TITLES`(이름으로 찾으므로 다른 동작의 제목이 나온다). 표에 없는 이름에 제목을 지어내는 것.
   - `the_argument_line_names_each_given_argument`(넓힘): 주지 않은 선택 인자를 빈 값으로 그리는 것. 인자 차례가 다른 것. 철자 대신 `Debug` 글.
   - `each_allowed_operation_has_its_line_and_revoke`(넓힘): 카드가 다 빠지면 도구 이름으로 떨어지는 늘 허용 줄.
   - `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`: 동작을 버리는 팔(모델에 닿지 않고 아무 말도 없음). 한 언어뿐인 거부의 글.
   - hbs_schema의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로): `통로가 닫힘` 행과 `StatusWord::ChannelClosed`가 어긋나는 것.

   앞 회차의 시험과 변이는 앞 보고(`report-r1.md`) 그대로이고 모두 통과한다. 다만 `the_lines_under_the_head_say_the_channel_and_setting_11`의 `통로가 닫힘`과 `통로가 닫힘: …`은 이제 `StatusWord`의 낱말로 그린다.

## 설계 결정과 이유

- **제목은 표의 차례를 따르는 배열에서 이름으로 찾는다.** 갈래 가림으로는 이름(늘 허용 목록의 `&'static str`)에서 제목을 얻을 수 없다. 도구 이름은 `wire-fields.txt`에 있어 글자로 쓸 수도 없다.
  - `[Caption; OPERATIONS.len()]`이 행 수를 컴파일 때 묶는다.
  - 차례가 맞는지는 시험이 계약 표와 이름으로 견준다.
  - 표에 없는 이름이면 이름을 그대로 보인다. 카드와 늘 허용의 이름은 모두 `Operation::name()`에서 오므로 실제로는 생기지 않는다.
- **`SettingInput`은 갈래로 가린다.** 철자 함수가 없어서다. 글은 받은 그대로(`value dark`), 정수는 10진(`value 14`)이다.
- **V1의 시험은 `assembly_assist.rs` 안의 `#[cfg(test)]` 모듈이다.** 범위가 `crates/hbstudio/tests/**`를 열지 않았다.
  - 시험 지원(`tests/support`)을 쓸 수 없어, 공개 표면 `Assembly::start(AppInputs::new(Ok(AppFolders)))`와 `hbs_testkit::scratch_dir`로 같은 시작을 직접 했다.
  - scratch 폴더는 통과하면 지운다.
- **`operate_refusal`의 글은 `peer.rs`의 앞선 글(`조작 서버: 이 단계에 없음`)을 따랐다.** 상태 낱말이 아닌 메시지다.
- **`ux.md` 8.1은 이 꾸러미의 `ux.md` 몫(3절만) 밖이라 고치지 않았다(R1).**

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_assist, hbs_schema, hbs_view_conversation, hbstudio]; crate entries [hbs_assist, hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_conversation (docs/interfaces/hbs_assist.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2188 file(s) from 72 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 476 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 커밋은 그 내용 그대로다(그 뒤 고친 것 없음).

## 계약과 다른 점, 남은 것

- **그려진 `수행함` 카드(V3).** 이 크레이트의 시험은 보지 않는다. `Outcome::Performed`의 사실이 `hbs_wire::RawJson`이라서다. `수행함`의 낱말과 아이콘은 낱말 함수로 보고, 그려진 카드는 AIC-P의 앱 시험이 실제 모델로 본다.
- **V1의 시험이 가르지 못하는 것.** 두 팔이 서로 바뀐 메서드로 가는 것은 가르지 못한다. 모델의 두 메서드가 모두 같은 골격 오류를 돌려주기 때문이다(판정이 받은 범위). AIC-A가 본문을 쓰면 AIC-P의 시험이 결과로 가른다.
- **모델의 두 메서드는 아직 골격이다.** 사람이 카드의 답이나 [거두기]를 누르면 지금은 `AI 조작: 이 단계에 없음` 알림이 뜬다(판정 V1이 받은 것). AIC-A가 채운다.
- **소유자 확인 필요(앞 회차 그대로).**
  - 카드의 모양.
  - 좁은 패널의 답 단추 셋.
  - 긴 인자와 이유가 72자 조각으로 이어지는 모양.
  - 머리 아래 줄의 자리.
  - [거부]로 가는 처음 포커스.
  - Escape.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 고치지 않았다. `hbs_assist`의 `pub use`는 이미 있는 의존 `hbs_wire`의 표면이다.

## 리드에게 요청

- **R1. 범위 밖 문서에 같은 글이 남았다(V5·V4).** `docs/spec/ux.md` 8.1(1080행 「AI 조작 카드」)이 아직 이렇게 적는다.
  - 카드는 "그 조작을 부른 도구 호출의 자리 뒤에 남는다".
  - 카드는 "…결과의 줄을 보인다".

  이 꾸러미의 `ux.md` 몫은 3절뿐이라 고치지 않았다. 판정 R4·R5의 뜻(기록 끝, 카드의 차례. 결과는 상태 줄이고 사실의 줄은 없다)으로 고칠 꾸러미를 정해 주기를 바란다.

REPORT AIC-V 57ae47c8b5536e052cc410f62ad1db271c75b59e gate=PASS
