# FX-ASK2 보고
- rev: 16 | package: FX-ASK2 | status: blocked
- branch: pkg/FX-ASK2 | commit: 86c69f062b84a0eca1a56aa460bb169dca55dc8d | gate: PASS(이 커밋). 목표 4의 완성·키워드 값 폼과 목표 5의 투영 길이 낱말이 범위 밖(`hbs_plan` 등)이라 막혔고, AGENTS 8절대로 마지막 줄은 gate=FAIL이다

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**막힌 것(먼저).** 아래 셋은 `crates/hbs_plan`(범위 밖)을 고쳐야 한다. 하지 않았고 「리드에게 요청」 1에 적었다. 나머지는 모두 했다.
- 완성의 키워드 후보: `hbs_plan/src/complete.rs`의 `ITEMS`(자리마다 받는 키워드)가 정한다. `Keyword`에 `Ask`·`Operator`를 합쳤으므로 그 배열에 둘을 더하면 된다.
- 명령을 치지 않는 작성(키워드 값 폼): `hbs_plan/src/form/keyword.rs`가 `ask`·`operator` 줄에 `NotACommand`를 준다.
- 계획 투영의 길이 낱말: `hbs_plan/src/projection.rs`의 `LengthUnknown`에 새 갈래가 필요하다. 그것을 빠짐없이 가르는 곳도 함께 고쳐야 한다.
  - 범위 밖: `hbs_view_steps`, `hbs_view_diagram`
  - 범위 안: `hbs_workspace/src/display_words.rs`, `hbs_wire/src/knowledge/calculation.rs`
  - 지금 투영의 `ProjectedKind::Ask`/`Operator`에는 길이가 없다(0을 쓰지 않는다, FX-ASK1 그대로).

**목표 1·2: 앱에서 사람이 답한다(제어 통로, 묶음 C의 더하기).**
- `hbs_wire`:
  - 메서드 셋을 더했다.
    - `run.person_asked`(E→C 알림: `run, token, line, step, text, limit_ms, at_ns, clock, until_ns`)
    - `run.person_answer`(C→E 요청: `run, token, answer`. 답은 `StopRequested` 접수나 오류)
    - `run.person_ended`(E→C 알림: `run, token`)
  - 몸 타입은 `PersonAsked`, `PersonAnswer`, `PersonEnded`, `PersonLine`, `PersonReply`(= `hbs_record::OperatorAnswer`)다. 가림은 세 메서드의 `run`이다.
  - 앞 메서드의 멤버, 토큰 규칙, 앞 대화록의 바이트는 그대로다. 시작에 멤버를 더하지 않았다.
  - 같은 커밋 bf60f068에서 손 대화록 `fixtures/s9/operator/person.transcript`, `hbs_wire.md` 25.1.2절, 정책 `wire-fields.txt`(세 메서드와 `limit_ms`)를 고쳤다.
- `hbs_cli`(엔진 모드):
  - 실행 다리에 물음의 상태를 두었다(`run_bridge/person.rs`). 물음마다 토큰이 있고 열린 물음은 하나다. 끝은 다음 물음 전과 `run.finished` 전에 간다. 보내기 전에 끝난 물음은 보내지 않는다.
  - 클라이언트의 답은 제어 소유자가 받는다. 열린 토큰이고 그 줄에 맞는 답만이며, `none`은 거부하고, 한 번에 하나다. 받은 답은 신호 `Signal::Person`으로 실행 일꾼에게 간다.
  - 엔진이 받지 않은 답(`UnexpectedInput`, 예: 벤치에서 한계 전의 `timeout`)은 엔진을 그대로 두고 `person_answer_refused`로 거부한다. 실행은 계속된다.
  - 시뮬레이션 세션은 `Effect::Person`에서 다리에 묻고 교환 없이 기다린다. 가상 시간은 서 있다. 엔진이 다른 교환을 주거나, 멈추거나, 끝나면 물음이 끝난다.
  - 벤치 구동은 엔진 시계로 묻는다. 한계에 닿으면 엔진의 기다림(`waiting_until`)이 스스로 `timeout`으로 끝낸다. 장비와 워치독, [안전 상태로]는 그대로다.
  - 사람에게 묻는 것은 엔진 모드가 지은 다리(`with_person_channel`)뿐이다. 명령줄 `hbs run`의 콘솔 다리로는 묻지 않는다. 첫 gate에서 `fx_ask1`이 멈춰 이것을 잡았고, 86c69f06이 고쳤다.
- `hbs_engine_client`:
  - `ClientEvent::Person`, `ClientEvent::PersonEnded`, `EngineControl::answer_person`을 더했다.
  - 엔진이 차례를 어기면 원문을 가진 프로토콜 끝이다. 열린 물음 위의 물음, 열린 것이 아닌 물음의 끝, 열린 물음이 남은 `run.finished`, 지난 토큰을 다시 쓴 물음이 그렇다.
  - 열린 물음이 아닌 답은 보내지 않는다.
- `hbs_runs`:
  - `RunView::person: Option<Arc<PersonWait>>`(물음, 받은 때, 기다림의 끝, 걸린 답)와 `Runs::answer_person`을 더했다.
  - 한계는 모델의 시계(`BackgroundExecutor::now`/`timer`)로 `until - at`을 실제 시간으로 잰다. 그때 물음이 열려 있고 답이 걸려 있지 않으면 `timeout`을 보낸다.
  - 물음은 엔진의 끝 알림이나 실행의 끝에서 거둔다.
- `hbs_view_run`:
  - 실행 패널 맨 위에 물음(`PersonFrame`)이 선다.
  - 머리 `사람의 답을 기다림 · 질문|지시`, 글, `<파일> · 줄 <n>`, `남은 시간 약 N초 · 실제 시간`(1초마다 다시 짓는다)이 보인다. 단추는 [예]·[아니오] 또는 [확인]이다.
  - 답이 엔진의 답을 기다리는 동안 단추는 `쓸 수 없음(엔진 응답 대기)`이다.
- `hbs_station`: 코드는 그대로다. 두 사건은 `StationEvent::Control`로 실행 모델에 간다(문서에 적음).

**목표 3: 화면의 낱말.**
- `verdict_text_in`이 판정 불가와 미평가의 이유 `NoOperator`·`OperatorTimeout`을 ux 3절의 고정 문구로 쓴다. 전에는 `이 버전이 모르는 값 no_operator`였다.
- `person_answer_text_in`은 답의 낱말을 준다.
- `RecordedVerdict::answer`를 더했다. 결과 보기의 `ask` 증거 행이 그 답을 값으로, 출처를 `사람의 답`으로 보인다.
- 실행 패널의 개수 줄도 새 이유를 쓴다.

**목표 4: 작성(완성과 키워드 값 폼 말고).** `Keyword`에 합치는 쪽을 골랐다: `Keyword::Ask`·`Operator`를 끝에 더해 31개다.
- 카탈로그 `KEYWORD_ENTRIES` 31: 제목·도움말·영어 글, `hbs_catalog.md` 25 표.
- 설계 6.2의 목록(보호 경로, 범위에서 허용).
- 삽입 메뉴(작성 목록): 따옴표 글 칸 `Question`/`Instruction`, 화면의 칸 이름 `질문`/`지시`.
- `PersonKeyword`는 같은 두 낱말의 다른 이름(`keyword()`, `Keyword::person()`)으로 남겼다. 범위 밖 `hbs_plan`이 그것으로 가르기 때문이다.
- AI 지식 스냅샷: 키워드 항목이 아예 없다. 레지스트리가 `CommandKind::Keyword`인 명령을 짓지 않는다(`hbs_catalog.md` 25). 그래서 바꿀 것이 없었다.

**목표 5.** 디버그 색인이 두 노드를 자기 줄의 자리로 안다. 계획 재생이 그 줄에 서고 걷는다. 전에는 `UnknownNode`라 재생도 실행 중 거울도 열리지 않았다. 투영의 길이 낱말은 위의 막힘이다.

**그 밖.** 설계 6.6의 「앱이 통로를 열기 전의 엔진」 문장을 지금 동작으로 고쳤다. 계약 문서 13개를 고쳤다(`hbs_wire`, `hbs_cli`, `hbs_engine_client`, `hbs_runs`, `hbs_station`, `hbs_view_run`, `hbs_view_results`, `hbs_catalog`, `hbs_script`, `hbs_workspace`, `hbs_debug`, `hbs_view_command`, `hbstudio`). 새 절은 다루는 절 곁에 두었다.

## 수용 기준별 근거
| 기준 | 시험 | 잡는 변이 |
|---|---|---|
| 1. 앱의 시뮬레이션 실행 (실제 `hbs.exe`, `hbs-sim.exe`) | `hbstudio` `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers`. 패널이 물음(머리, 글, `answered.hbt · 줄 8`, `남은 시간 약 60초 · 실제 시간`)을 보이고, 클릭으로 [예]·[확인]·[아니오]를 누른다. 넷째 물음은 손 시계로 한계 1 ms 전에는 그대로이고, 한계에서 `timeout`이다. 개수 줄은 `판정 · 통과 1 · 실패 1 · 판정 불가(운영자 응답 시간 넘김) 1`이다. 기록은 머리 뒤 줄이 손 기록과 바이트로 같고, 머리는 가린 칸 밖에서 같다 | 돌려서 확인: 물음이 창 밖에 그려지자 클릭이 닿지 않아 실패했다(그래서 맨 위로 옮겼다). 모델이 한계 2 ms 전에 `timeout`을 주면 `hbs_runs` 시험이 실패한다 |
| 1. (엔진 쪽) | `hbs_cli` `fx_ask2::the_engine_asks_the_clients_person_each_line_as_the_hand_transcript`: 대화록의 바이트, 접수 답, 거부 셋과 끝난 토큰의 거부, 기록의 머리 뒤 줄. `…a_stop_while_a_person_is_asked_ends_the_asking_and_the_run`. 벤치 `bench_run::interactive::person::a_bench_run_asks_the_person_and_its_limit_ends_on_the_engines_clock`: `pause_limit` 2 s, `answer_unfit`, 한계 전 `timeout`의 `person_answer_refused`, 엔진 스스로의 `timeout`, `t` ≥ 2 s | 돌려서 확인: 시뮬레이션 호스트의 묻는 갈래를 끄면 두 시험이 실패한다. 콘솔 다리로 물으면 `fx_ask1`이 멈춘다 |
| 2. 새 메시지를 엔진과 클라이언트 양쪽에서 손 대화록과 견줌 | 엔진: 위 `hbs_cli` 시험. 클라이언트: `hbs_engine_client` `person::each_asking_reaches_the_caller_and_its_answer_goes_for_it_alone`(보낸 줄이 대화록의 줄), `person::an_asking_out_of_its_order_is_a_protocol_fault`. 모델: `hbs_runs` `runs::person::the_model_answers_each_asking_and_times_out_at_the_limit`. 몸: `hbs_wire` `control::person`의 시험 셋 | 멤버를 잃거나 차례가 바뀜, 방향·종류·가림, 빈 글이나 `until < at`, 차례를 어긴 알림을 받음, 열린 물음이 아닌 답을 보냄 |
| 3. 삽입 메뉴, 계획 재생 | `hbs_workspace` `derived::fx_ask2::the_authoring_list_offers_the_person_lines_with_their_text`. `hbs_debug` `index::tests::a_person_line_is_a_place_the_walk_stands_on`. `hbstudio` `fx_ask2`의 F10 재생이 줄 6, 7, 8, 9, 10에 선다. 키워드 표: `hbs_catalog` `keywords`(설계 6.2 목록 31과 견줌), `hbs_script` surface 시험 | 목록에 두 줄이 없음, 따옴표 없는 글, 파일 깊이에서 제안함. 색인이 모르는 노드는 `UnknownNode` |
| 3. 완성 | 막힘(요청 1) | — |
| 4. 두 언어, 새 상태 낱말 없음 | `hbs_view_results` `results::fx_ask2::the_answers_of_a_person_read_with_their_origin_in_both_languages`, `hbs_view_run` `run::fx_ask2`의 두 시험, `hbs_runs` `words::tests::every_verdict_has_its_words_and_its_reason` | `이 버전이 모르는 값 operator_timeout`, `ask`의 출처가 `알 수 없음`, 답이 철자로 보임, `operator`에 예·아니오 단추 |

공통 4절:
- 핵심 gate가 통과했다.
- 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다. 클릭은 창 없는 gpui 시험의 `simulate_click`이다.

## 설계 결정과 이유
1. **시작에 멤버를 더하지 않았다.** 판단 1(「기존 메서드의 멤버는 바꾸지 않는다」)을 따랐다. 엔진 모드의 다리만 통로다(`person_channel`).
2. **물음마다 토큰과 끝 알림이 있다.** 다시 묻기, 벤치에서 엔진 스스로의 한계, 정지, 포트 상실을 클라이언트가 짐작하지 않게 하려는 것이다.
3. **`at_ns`·`clock`·`until_ns`를 싣는다.** 클라이언트는 `until - at`을 실제 시간으로 잰다. 벤치에서 다시 물으면 그만큼 짧고, 시뮬레이션에서는 한계 전부다.
4. **물음의 끝을 판단하는 길.**
   - 시뮬레이션: 엔진은 한 번에 교환 하나다. 그래서 다른 교환, 멈춤, 끝이 물음의 끝이다.
   - 벤치: 엔진의 기다림이 그 `until`이 아니게 되거나, 멈추거나, 끝나면 물음의 끝이다.
   - `hbs_engine`(범위 밖)에 「묻는 중」 표면이 없어서 이렇게 판단한다.
5. **엔진이 거부한 답은 실행을 끝내지 않는다.** 엔진은 입력을 사본에서 받으므로 그대로다.
6. **패널의 물음은 맨 위다.** 실행이 그것만 기다린다. 그 아래에 두면 시험 창에서 눌리지 않았다.
7. **`PersonKeyword`는 다른 이름으로 남긴다.** `hbs_plan`이 바뀌면 지운다.
8. **가린 머리 멤버를 읽을 수 있는 값으로 바꾸는 표를 데이터 파일에 두었다(`readable.cases`).** 전송 키 정책이 Rust 글자 안의 `"run":`, `"started_utc"`를 거부하기 때문이다.
9. **손 기록 머리의 다이제스트는 손으로 셈했다.**
   - 셈한 방법: 현재 제품 std 0.7.0의 팩·타입 다이제스트(`fixtures/s7/csv/std.digests`)에 `hbs_files.md` 29.2(레지스트리 줄)와 29.3(실행 입력 줄)의 규칙을 적용하고 `sha256sum`으로 셈했다.
   - 레지스트리 `353b7fff…`, 실행 입력 `176f7bf3…`, 테스트 파일 `77ca94c0…`.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3429 file(s) from 89 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 834 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 시험 3225개 통과, 실패 0이다(로그 `D:\hbstudio-wt\g1\target\ask2-gate2.log`). 86c69f06과 같은 작업 트리에서 돌렸다.
- 1회차(`ask2-gate1.log`)에서는 `hbs_cli` `fx_ask1` 둘이 실패했고, 86c69f06이 고쳤다.
- `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 통과했다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **AI 지식 스냅샷의 키워드 항목은 이 판에 없다.** 그래서 고치지 않았다(요청 3).
- **`hbs_engine.md` 17.8.1 「명령줄 호스트」**에 「앱의 통로는 꾸러미 FX-ASK2가 연다」가 그대로 남아 있다. 범위 밖이다(요청 2).
- **새 fixture.** 문서 2차가 `fixtures/README.md`에 옮길 것이다. 모두 손으로 썼다.
  - `fixtures/s9/operator/person.transcript`(`hbs-transcript 1 control`): 물음 넷, 답, 접수, 끝. 읽는 시험은 `hbs_wire` `tests/control/person.rs`, `hbs_cli` `tests/fx_ask2`, `hbs_engine_client` `tests/person`, `hbs_runs` `tests/runs/person.rs`다.
  - `fixtures/s9/operator/project/tests/answered.hbt`: 손 테스트다(s1의 `board_a` 프로필과 함께 쓴다). `hbs_cli`와 `hbstudio`의 `tests/fx_ask2`가 읽는다.
  - `fixtures/s9/operator/answered.run.jsonl`: 판 4 손 기록이다. 머리는 가렸고 std는 현재 제품의 것이다. `hbs_cli`·`hbstudio` `fx_ask2`, `hbs_view_results`·`hbs_view_run`의 `fx_ask2`가 읽는다.
  - `fixtures/s9/operator/readable.cases`(`hbs-readable-header 1`, 탭으로 나눈 줄): 가린 머리 멤버를 실행이 쓰는 꼴로 바꾸는 표다.
  - 기존 fixture는 바꾸지 않았다.
- **공개 표면에서 넓힘이 아닌 것.** `Keyword`, `ClientEvent`, `RunView`, `RecordedVerdict`, `control::Method`에 변형과 필드를 더했다. 그것을 빠짐없이 가르거나 리터럴로 짓는 곳은 모두 범위 안이고, 작업공간 짓기가 통과한다.
- **FX-SAFE3와 겹치지 않는다.** `hbs_view_bench`, `hbs_shell`, `assembly_register.rs`, `assembly_bench.rs`는 건드리지 않았다. `hbstudio`의 `src`도 그대로다.
- **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없다.
  - `Awaiting operator answer · {}` / `사람의 답을 기다림 · {}`
  - `Question` / `질문`, `Instruction` / `지시`
  - `About {} s left · Real time` / `남은 시간 약 {}초 · 실제 시간`
  - `Yes` / `예`, `No` / `아니오`, `Confirm` / `확인`
  - `No question awaits an answer` / `답을 기다리는 물음 없음`
  - `The line does not take this answer` / `이 줄이 받지 않는 답`
  - `The question changed` / `물음이 바뀜`
  - `An answer is awaiting the engine` / `답이 엔진 응답을 기다림`
  - 카탈로그 `ask`: `Ask a person` / `사람에게 묻기`
  - 카탈로그 `operator`: `Person's step` / `사람의 단계`
  - 도움말 두 줄은 `hbs_catalog.md` 25 표에 있다.
  - ux 3절의 고정 어휘에서 쓴 것: `운영자 없음`, `운영자 응답 시간 넘김`, `사람의 답`, `엔진 응답 대기`, `이 버전이 모르는 값`
- **답 거부의 전송 철자.** `no_person_asking`, `answer_unfit`, `person_answer_refused`, `person_answer_pending`, `person_run_ended`, `engine_error`.
- **소유자 확인 필요.**
  - 실제 창에서 실행 패널 맨 위의 물음과 남은 시간 줄이 어떻게 보이는지.
  - 실장비 벤치에서 묻는 동안 장비가 그대로인지(시험은 루프백 재생 상대뿐이다).

## 의존성과 lock 변경
- 없음.
- 보호 경로는 `docs/design/06-script-format.md`(6.2 목록, 6.6의 한 문장)와 `tools/policy/wire-fields.txt`만 고쳤다.

## 리드에게 요청
1. **범위(막힘).** `crates/hbs_plan/**`을 범위에 넣어 달라.
   - 완성: `src/complete.rs`의 `ITEMS`(시험 `tests/completion_table`, `src/fixtures/completion.rs`)
   - 키워드 값 폼: `src/form/keyword.rs`, 그리고 범위 안의 `hbs_view_command/src/rows.rs`
   - 투영의 길이: `src/projection.rs`의 `LengthUnknown` 새 갈래. `crates/hbs_view_steps/**`, `crates/hbs_view_diagram/**`도 범위에 필요하다. 이 갈래의 `모름(<이유>)`에 쓸 이유 낱말을 정해 달라.
   - `PersonKeyword` 지우기: `src/bind.rs`, `src/expand.rs`
2. 문서 2차에 둘을 넘긴다.
   - `hbs_engine.md` 17.8.1의 한 줄을 `hbs_wire.md` 25.1.2절로 잇는다.
   - `fixtures/README.md`에 위의 새 fixture를 넣는다.
3. AI 지식 스냅샷에 키워드 항목을 두는 것은 스냅샷 형식의 변경이다. 원하는지 정해 달라.
4. `사람의 답을 기다림`은 화면 라벨로 썼다. 실행 상태 낱말은 그대로 `실행 중`이다. 상태 낱말이어야 하면 ux 3절에 더해 달라.

REPORT FX-ASK2 86c69f062b84a0eca1a56aa460bb169dca55dc8d gate=FAIL
