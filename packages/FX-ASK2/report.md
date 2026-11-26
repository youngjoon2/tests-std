# FX-ASK2 보고
- rev: 16 | package: FX-ASK2 | status: done
- branch: pkg/FX-ASK2 | commit: e6acd0f0f67f54aab2c49bdf7bb2edb9faf67278 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(회차 1이다. 회차 0에서 조율 폴더에 쓰는 것이 거부되었으므로 이번에는 `report.md`를 쓰려 하지 않았다. 이 본문이 보고 전부다.)

## 변경 요약

**수정 회차 1 (`fix.md`의 1~4). 커밋은 e6acd0f0 하나이고, 보고한 커밋 86c69f06 위에 더했다.**

1. **완성: 고쳤다.**
   - `hbs_plan/src/complete.rs`의 `ITEMS`에 `Keyword::Ask`, `Keyword::Operator`를 더했다(10개에서 12개).
   - 두 줄은 `hbs_script.md` 19.1의 항목 줄이다. 그래서 본문, `step`, 반복, 그룹, 파일과 테스트의 `setup`·`teardown`에서 나온다. 설계 6.2의 차례대로 키워드 끝에 선다.
   - 창은 항목 줄을 받지 않으므로 창 안에서는 나오지 않는다(`ask-in-window`, `operator-in-window`).
   - 손 표 `src/fixtures/completion.rs`:
     - `TEST_KEYWORDS`는 20개에서 22개가 되었다.
     - 새 경우 `keywords_and_roles_in_a_setup`을 더했다. 키워드 10개(반복과 `step` 없음, 끝의 둘이 `ask`·`operator`) 다음에 역할 `main`이 온다.
     - 창 경우의 설명에 사람의 줄이 빠지는 까닭을 적었다.
   - `tests/completion_table`에 시험 `the_person_lines_are_offered_where_an_item_line_stands_and_not_in_a_window`를 더했다. 차례 시험에도 새 경우를 넣었다.
   - 병합된 `complete`와 손 표의 대조(`binding::completion`)와 작업공간 서비스 대조가 새 경우까지 통과한다.
2. **키워드 값 폼: 고쳤다.**
   - `hbs_plan/src/form/keyword.rs`가 이제 두 줄에 폼을 준다.
     - `ask` 줄은 칸 `question` 하나, `operator` 줄은 칸 `instruction` 하나다.
     - 칸은 `ValueType::Text`이고, 범위는 줄의 값 토큰 하나 그대로다(따옴표 글이면 따옴표까지, `$` 이름이면 그 이름).
     - `required`이고 범위·기본값·한계는 없다. 전에는 `NotACommand`였다.
   - `hbs_view_command/src/rows.rs`의 칸 이름: `question`은 질문(Question), `instruction`은 지시(Instruction)다. 작성 폼의 칸과 같은 말이다.
   - 칸의 종류는 `Typed { Text }`다. 그래서 따옴표 없는 낱말은 `선언된 타입의 값이 아님`으로 거부되고, `$` 이름은 분석에 맡긴다. 둘 다 기존 규칙 그대로다.
3. **투영의 길이 낱말: 고쳤다.**
   - `hbs_plan/src/projection.rs`:
     - `LengthUnknown::Person`을 더했다.
     - `ProjectedKind::Ask`/`Operator`는 `Ask { length: Length }`/`Operator { length: Length }`가 되었다. 길이는 늘 `Length::Unknown(LengthUnknown::Person)`이고 0이 아니다.
   - 이 갈래를 가르는 곳을 모두 맞췄다.
     - `hbs_workspace/src/display_words.rs`의 `plan_length_text_in`: `모름(사람의 답)` / `Unknown (person's answer)`.
     - `hbs_wire/src/knowledge/calculation.rs`: 길이 `{"unknown":"person"}`. item은 `{"kind":"ask","length":…}`, `{"kind":"operator","length":…}`이다. 전에는 두 줄이 `{"kind":"unknown"}`으로 떨어졌다.
     - `hbs_view_steps/src/rows.rs`: 앞 줄 끝을 기준으로 한 행이고 글은 `계획 · 상대 · 기준 앞 줄 끝 · 길이 모름(사람의 답)`이다. 전에는 `이 버전이 모르는 값 Ask`였다.
     - `hbs_view_diagram/src/layout.rs`: `WaitGap` 표지 하나다. 기준은 앞 줄 끝이고 축에는 서지 않는다. 새 표지 종류는 없다. 전에는 사슬 행이 `이 버전이 모르는 값 …`이었다.
   - 기존 철자의 바이트는 그대로다. ux 3절은 모르는 길이를 `모름(이유)`라는 일반 꼴로 적으므로 ux.md는 바꾸지 않았다.
4. **`PersonKeyword` 지우기: 고쳤다.**
   - `hbs_plan/src/bind.rs`: `while_watching(Keyword) -> Option<PlanKind>`, `person(…, Keyword, …, kind)`.
   - `hbs_plan/src/expand.rs`: `first_person -> Option<Keyword>`. 두 파일이 `Keyword::Ask`·`Operator`로 가른다.
   - `hbs_script`에서 `PersonKeyword` 열거, `Keyword::person()`, 그 다시 내보내기를 지웠다. 줄 읽기(`form.rs`)도 `NodeKind::Ask`/`Operator` 짓개를 받는다.
   - surface 시험에서 `PersonKeyword` 부분을 지웠다. `Keyword`의 철자 대조는 남겼다.
   - `hbs_script.md` 18.1과 `hbs_catalog.md` 25의 문장을 고쳤다.
- 계약 문서 갱신: `hbs_plan.md`(8절 완성, 18.2 표면, 18.3.1 표, 18.4의 4, 4.x의 사람의 줄 문단), `hbs_wire.md`(새 절 「지식 계산의 사람의 줄」), `hbs_knowledge_mcp.md`(계산 응답 한 문장), `hbs_view_steps.md`, `hbs_view_diagram.md`, `hbs_workspace.md`, `hbs_view_command.md` 4.1.

**회차 0의 내용 (커밋 bf60f068, 745d5c10, 86c69f06. 막힘 문단은 위 1~4로 풀렸다.)**

**목표 1·2: 앱에서 사람이 답한다(제어 통로, 묶음 C의 더하기).**
- `hbs_wire`:
  - 메서드 셋을 더했다.
    - `run.person_asked`(E→C 알림: `run, token, line, step, text, limit_ms, at_ns, clock, until_ns`)
    - `run.person_answer`(C→E 요청: `run, token, answer`. 답은 `StopRequested` 접수나 오류)
    - `run.person_ended`(E→C 알림: `run, token`)
  - 몸 타입은 `PersonAsked`, `PersonAnswer`, `PersonEnded`, `PersonLine`, `PersonReply`(= `hbs_record::OperatorAnswer`)다. 세 메서드의 `run`을 가린다.
  - 앞 메서드의 멤버, 토큰 규칙, 앞 대화록의 바이트는 그대로다. 시작에 멤버를 더하지 않았다.
  - 손 대화록 `fixtures/s9/operator/person.transcript`, `hbs_wire.md` 25.1.2절, 정책 `wire-fields.txt`(세 메서드와 `limit_ms`)를 더했다.
- `hbs_cli`(엔진 모드):
  - 실행 다리에 물음의 상태를 두었다(`run_bridge/person.rs`). 물음마다 토큰이 있고 열린 물음은 한 번에 하나다.
  - 물음의 끝 알림은 다음 물음 전과 `run.finished` 전에 간다. 보내기 전에 끝난 물음은 보내지 않는다.
  - 클라이언트의 답은 제어 소유자가 받는다.
    - 열린 토큰의 답이고 그 줄에 맞는 답만 받는다. `none`은 거부한다. 한 번에 하나다.
    - 받은 답은 `Signal::Person`으로 실행 일꾼에게 간다.
  - 엔진이 받지 않은 답(`UnexpectedInput`)은 `person_answer_refused`로 거부한다. 엔진은 그대로 두고 실행은 계속된다.
  - 시뮬레이션: `Effect::Person`에서 다리에 묻고, 가상 시간을 세운 채 기다린다.
  - 벤치: 엔진 시계로 묻는다. 한계에 닿으면 엔진의 기다림이 스스로 `timeout`으로 끝낸다.
  - 사람에게 묻는 것은 엔진 모드의 다리(`with_person_channel`)뿐이다. 명령줄 `hbs run`의 콘솔 다리로는 묻지 않는다.
- `hbs_engine_client`:
  - `ClientEvent::Person`, `ClientEvent::PersonEnded`, `EngineControl::answer_person`을 더했다.
  - 엔진이 차례를 어기면 원문을 가진 프로토콜 끝이다.
  - 열린 물음이 아닌 답은 보내지 않는다.
- `hbs_runs`:
  - `RunView::person: Option<Arc<PersonWait>>`와 `Runs::answer_person`을 더했다.
  - 한계는 모델의 시계로 `until - at`을 실제 시간으로 잰다. 한계에 닿았는데 물음이 열려 있고 걸린 답이 없으면 `timeout`을 보낸다.
- `hbs_view_run`:
  - 실행 패널 맨 위에 물음이 선다. 머리 `사람의 답을 기다림 · 질문|지시`, 글, `<파일> · 줄 <n>`, `남은 시간 약 N초 · 실제 시간`이 보인다.
  - 단추는 [예]·[아니오] 또는 [확인]이다. 엔진의 답을 기다리는 동안은 `쓸 수 없음(엔진 응답 대기)`이다.
- `hbs_station`: 코드는 그대로다. 두 사건은 `StationEvent::Control`로 간다(문서에 적음).

**목표 3: 화면의 낱말.**
- `verdict_text_in`이 이유 `NoOperator`·`OperatorTimeout`을 고정 문구로 쓴다. `person_answer_text_in`을 더했다.
- `RecordedVerdict::answer`를 더했다. 결과 보기의 `ask` 증거가 답을 값으로, 출처를 `사람의 답`으로 보인다.

**목표 4: 작성.**
- `Keyword::Ask`·`Operator`를 끝에 더했다(31개).
- 카탈로그 `KEYWORD_ENTRIES` 31, 설계 6.2의 목록, 삽입 메뉴(따옴표 글 칸 `Question`/`Instruction`, 화면 이름 질문/지시).
- 회차 1에서 완성과 키워드 값 폼을 더했다.

**목표 5.**
- 디버그 색인이 두 노드를 자기 줄의 자리로 안다. 계획 재생이 그 줄에 선다.
- 회차 1에서 투영 길이 낱말을 더했다.

## 수용 기준별 근거
| 기준 | 시험 | 잡는 변이 |
|---|---|---|
| 1. 앱의 시뮬레이션 실행 (실제 `hbs.exe`, `hbs-sim.exe`) | `hbstudio` `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` | 돌려서 확인: 물음을 창 밖에 그리면 클릭이 닿지 않는다. 모델이 한계 2 ms 전에 `timeout`을 주면 `hbs_runs` 시험이 실패한다 |
| 1. (엔진 쪽) | `hbs_cli` `fx_ask2`의 둘, 벤치 `bench_run::interactive::person::…` | 돌려서 확인: 시뮬레이션 호스트의 묻는 갈래를 끄면 두 시험이 실패한다 |
| 2. 새 메시지를 양쪽에서 손 대화록과 견줌 | `hbs_cli` `fx_ask2`, `hbs_engine_client` `person::*`, `hbs_runs` `runs::person::…`, `hbs_wire` `control::person`의 셋 | 멤버를 잃음, 차례가 바뀜, 방향·가림이 틀림, 빈 글, 차례를 어긴 알림, 열린 물음이 아닌 답 |
| 3. 완성 (회차 1) | `hbs_plan` `completion_table::the_person_lines_are_offered_where_an_item_line_stands_and_not_in_a_window`. `binding::completion::every_case_of_the_hand_table_is_what_complete_gives`(새 setup 경우 포함) | 돌려서 확인: `ITEMS`에서 `Ask`를 빼면 `binding::completion`이 `keywords_and_roles_at_a_line_head`에서 실패한다 |
| 3. 키워드 값 폼 (회차 1) | `hbs_plan` `keyword_form::a_person_line_has_the_form_of_its_text`(칸, 타입, `$` 이름, 한 토큰만 바뀌는 편집), 속성 시험에 `ask`·`operator` 경우를 더함. `hbstudio` `fx_ask2::value_form::the_text_of_a_person_line_is_edited_in_the_command_panel`(두 언어, 따옴표 없는 낱말의 거부, 주석이 남음, 되돌리기 한 걸음, `operator`) | 돌려서 확인: `operator`의 칸을 `title`로 지으면 `keyword_form`이 실패한다. 칸 이름 `question`의 줄을 지우면 `hbstudio` 시험이 `no row 질문`으로 실패한다 |
| 3. 삽입 메뉴, 계획 재생 | `hbs_workspace` `derived::fx_ask2::the_authoring_list_offers_…`, `hbs_debug` 색인 시험, `hbstudio` `fx_ask2`의 재생 | 목록에 줄이 없음, 따옴표 없는 글, 색인이 모르는 노드 |
| 5. 투영 길이 (회차 1) | `hbs_plan` `binding::fx_ask2::a_person_line_projects_with_the_length_of_the_person_s_answer`(setup, 본문, step, repeat, call, teardown). `hbs_workspace` `derived::fx_ask2::a_person_line_s_length_is_the_unknown_of_the_person_s_answer`(두 언어). `hbs_view_steps` `steps::fx_ask2::…`. `hbs_view_diagram` `diagram::fx_ask2::…`. `hbs_knowledge_mcp` `queries::calculation::the_timeline_gives_a_person_line_the_length_of_the_person_s_answer`. `hbs_view_steps` `rows::tests`의 낱말 | 돌려서 확인: 투영의 `Ask` 길이를 `Until`로 바꾸면 `hbs_plan` 시험이 실패한다. 한국어 낱말을 `모름(장비 동작)`으로 바꾸면 작업공간, 단계, 다이어그램 시험이 실패한다. JSON `person`을 `action`으로 바꾸면 지식 시험이 실패한다 |
| 4. 두 언어, 새 상태 낱말 없음 | `hbs_view_results`·`hbs_view_run`의 `fx_ask2`, `hbs_runs` 낱말 시험, 위 작업공간·`hbstudio` 시험 | 모르는 값 글, 출처 `알 수 없음`, 한 언어만 있음 |

- 변이 확인은 모두 편집 도구로 하고 되돌렸다. 되돌린 뒤 gate를 돌렸다.
- 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다. 클릭과 키는 창 없는 gpui 시험의 것이다.

## 설계 결정과 이유
1. **(회차 1) 투영 갈래가 길이를 가진다.**
   - 대상: `ProjectedKind::Ask { length }`/`Operator { length }`.
   - 이유: 길이를 지니는 다른 갈래(`Wait`, `WaitUntil`)와 같은 꼴이다. 그래서 단계 카드, 다이어그램, 지식 계산이 그 길이를 같은 길(`plan_length_text_in`, `length()`)로 쓴다.
   - 길이는 늘 `Person`이다. 엔진의 답 한계(`limit_ms`)는 실행의 것이라 투영에 싣지 않았다.
2. **(회차 1) 지식 철자는 `{"unknown":"person"}`이다.**
   - 기존 `{"unknown":"action"|"until"}`의 꼴을 따랐다.
   - item의 kind는 `ask`·`operator`로 줄의 낱말 그대로다. 질문 글은 싣지 않는다. 다른 item도 투영이 가진 것만 쓰고, 글은 같은 응답의 `plan` 문자열에 있다.
   - 새 JSON 키는 없다. 스냅샷 판도 그대로다.
3. **(회차 1) 다이어그램은 새 표지를 만들지 않았다.** 사람의 답을 기다리는 대기로 보아 `WaitGap`을 썼다. 표지 종류는 ux 6절의 표라서 더하지 않았다.
4. **(회차 1) 폼의 칸 이름은 `question`, `instruction`이다.** 작성 폼의 칸(`Question`/`Instruction`)과 같은 말이고, 화면의 이름도 같다(질문/지시).
5. **(회차 1) 완성의 `setup` 경우를 손 표에 더했다.** 사람의 줄이 구획에서도 나오는 것(반복과 `step`은 빠짐)을 표가 보이게 하려는 것이다. 그 경우는 작업공간의 완성 대조 시험에도 그대로 들어간다.
6. (회차 0) 시작에 멤버를 더하지 않았다. 엔진 모드의 다리만 통로다(`person_channel`).
7. (회차 0) 물음마다 토큰과 끝 알림이 있다.
8. (회차 0) `at_ns`·`clock`·`until_ns`를 싣는다. 클라이언트가 `until - at`을 실제 시간으로 잰다.
9. (회차 0) 물음의 끝 판단:
   - 시뮬레이션: 다른 교환, 멈춤, 끝.
   - 벤치: 엔진의 기다림이 그 `until`이 아니게 되거나, 멈추거나, 끝날 때.
10. (회차 0) 엔진이 거부한 답은 실행을 끝내지 않는다. 패널의 물음은 맨 위다.
11. (회차 0) 가린 머리 멤버의 바꿈 표는 데이터 파일(`readable.cases`)에 두었다. 손 기록의 다이제스트는 손으로 셈했다(std 0.7.0, `hbs_files.md` 29.2·29.3).

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3510 file(s) from 98 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 848 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 새 범위 파일(`hbs_plan`, `hbs_view_steps`, `hbs_view_diagram`과 그 계약 문서를 더한 것)로 돌렸다.
- 시험 3287개가 통과하고 실패는 0이다. 로그는 `D:\hbstudio-wt\g1\target\ask2-r1-gate1.log`다.
- e6acd0f0과 같은 작업 트리다. gate가 통과한 그대로 커밋했다.
- `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 커밋 뒤에 통과했다(오류·경고 0, 로그 `target\ask2-r1-check.log`). 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **공개 표면에서 넓힘이 아닌 것(회차 1).**
  - `ProjectedKind::Ask`/`Operator`가 단위 변형에서 필드 변형이 되었다. 이 열거는 `#[non_exhaustive]`이고, 이 두 변형을 가르던 곳은 범위 밖에 없었다.
  - `LengthUnknown`에 `Person`을 더했다. 그것을 빠짐없이 가르는 곳은 모두 범위 안에서 고쳤고, 작업공간 짓기가 통과한다.
  - `hbs_script`의 공개 `PersonKeyword`와 `Keyword::person()`을 지웠다(fix.md 4).
- **AI 지식 스냅샷의 키워드 항목:** 하지 않았다(주도 세션의 판단, 요청 3).
- **`hbs_engine.md` 17.8.1과 `fixtures/README.md`:** FX-DOC4의 몫이라 고치지 않았다(요청 2).
- **새 fixture(회차 0).** 회차 1은 fixture를 더하지 않았다. 아래 넷은 모두 손으로 썼다.
  - `fixtures/s9/operator/person.transcript`
  - `fixtures/s9/operator/project/tests/answered.hbt`
  - `fixtures/s9/operator/answered.run.jsonl`
  - `fixtures/s9/operator/readable.cases`
- **FX-SAFE3와 겹치지 않는다.** `hbs_view_bench`, `hbs_shell`, `assembly_register.rs`, `assembly_bench.rs`, `hbstudio/src`는 건드리지 않았다.
- **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없다.
  - 회차 1:
    - 길이 이유 `Unknown (person's answer)` / `모름(사람의 답)`(ux 3절의 `모름(이유)` 꼴)
    - 키워드 폼 칸 `Question` / `질문`, `Instruction` / `지시`(작성 폼의 말을 다시 씀)
  - 회차 0:
    - `Awaiting operator answer · {}` / `사람의 답을 기다림 · {}`
    - `About {} s left · Real time` / `남은 시간 약 {}초 · 실제 시간`
    - `Yes`/`예`, `No`/`아니오`, `Confirm`/`확인`
    - `No question awaits an answer` / `답을 기다리는 물음 없음`
    - `The line does not take this answer` / `이 줄이 받지 않는 답`
    - `The question changed` / `물음이 바뀜`
    - `An answer is awaiting the engine` / `답이 엔진 응답을 기다림`
    - 카탈로그 `ask` `Ask a person` / `사람에게 묻기`, `operator` `Person's step` / `사람의 단계`
- **답 거부의 전송 철자(회차 0).** `no_person_asking`, `answer_unfit`, `person_answer_refused`, `person_answer_pending`, `person_run_ended`, `engine_error`.
- **소유자 확인 필요.**
  - 실제 창에서 실행 패널 맨 위의 물음과 남은 시간 줄이 어떻게 보이는지.
  - 실제 창에서 단계 카드와 다이어그램의 사람의 줄 행이 어떻게 보이는지.
  - 실장비 벤치에서 묻는 동안 장비가 그대로인지. 시험은 루프백 재생 상대뿐이다.

## 의존성과 lock 변경
- 없음.
- 보호 경로는 회차 0의 `docs/design/06-script-format.md`와 `tools/policy/wire-fields.txt`뿐이다. 회차 1은 보호 경로를 고치지 않았다.

## 리드에게 요청
- 없음. 회차 0의 요청 1은 이 회차가 했고, 요청 2~4는 `fix.md`의 판단대로 두었다.

REPORT FX-ASK2 e6acd0f0f67f54aab2c49bdf7bb2edb9faf67278 gate=PASS
