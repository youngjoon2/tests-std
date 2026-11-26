# FX-ASK1 보고
- rev: 16 | package: FX-ASK1 | status: done
- branch: pkg/FX-ASK1 | commit: bcc5246ec2ef9acdd8ac63c266736ad31f2a6af8 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(막힘 해소 뒤의 회차다. 막힌 보고는 주도 세션이 report-r1.md로 옮겼다. 커밋 a62005a1(언어·계획 몫) 위에 bcc5246e를 더했고 a62005a1은 다시 쓰지 않았다.)

## 변경 요약

**판정(FR judgment 「FX-ASK1의 막힘과 요청에 대한 판정」)대로 한 일**
- 요청 1(`hbs_schema`):
  - `InconclusiveReason`과 `NotEvaluatedReason`에 `NoOperator`(`no_operator`), `OperatorTimeout`(`operator_timeout`)을 더했다.
  - `StatusWord`에 `OperatorAnswer`(사람의 답), `NoOperator`(운영자 없음), `OperatorDidNotAnswerInTime`(운영자 응답 시간 넘김)을 더했다.
  - `ux.md` 3절의 출처 행과 고정 문구 표를 함께 고쳤다.
- 요청 2, 안 (나): `Origin`은 건드리지 않았다.
  - `ask`는 기록에서 자기 줄 종류(`k:"ask"`)로 남는다.
  - 내보내기는 그 줄 종류에서 출처 칸에 `operator_answer`(`hbs_record::OPERATOR_ANSWER`)를 쓴다. 장비가 그 철자를 말할 길은 없다.
- 요청 3: `hbs_wire`의 줄 코덱(`line_write`, `line_read`와 하위)에 두 줄을 더했다.
- 요청 4·5(`Keyword` 합치기, 투영 길이 낱말, 디버그 색인)는 판정대로 FX-ASK2 몫이라 하지 않았다.

**언어와 계획(커밋 a62005a1, 그대로)**
- `hbs_script`
  - `NodeKind::Ask`, `NodeKind::Operator`와 `PersonKeyword`를 더했다. `Keyword` 29개와는 따로 두었다.
  - 해석, 표준 서식, 토큰을 고쳤다.
  - `within` 아래의 두 줄은 `ask-in-window`, `operator-in-window` 오류이고 이유가 글에 있다.
  - 말뭉치: `fixtures/s9/operator/diag/`
- `hbs_plan`
  - `PlanNodeKind::Ask { text }`, `Operator { text }`를 더했다. 글은 글 인자 규칙으로 묶는다.
  - watch가 무장된 동안의 사람의 줄은 `ask-while-watching`, `operator-while-watching`이다. 그룹 호출도 그 `call` 줄에서 본다.
  - 투영, 렌더, 기록 줄 어림에 두 줄을 더했다.
  - 옛 CSV 변환은 두 줄을 이유와 함께 거절한다.
- 문서: 설계 6.2·6.6·6.7·7·8장, ADR 0043

**엔진(`hbs_engine`)**
- 표면(더하기만): `Effect::Person(PersonRequest)`, `Input::Person { now, answer }`, `PersonRequest`, `PersonLine`
- 노드를 시작할 때 글을 푼다. 기다림의 한계는 `PAUSE_LIMIT_MS`이고 DUT 프로필의 `pause_limit`은 줄이기만 한다.
- 시간
  - 시뮬레이터에서는 `WaitUntil`을 내지 않는다. 답의 `now`는 엔진의 지금이어야 하고 아니면 거부한다.
  - 실제 시계에서는 `until`에 닿는 입력이 오면 엔진이 그 줄을 `timeout`으로 끝낸다. 그 전에 호스트가 준 timeout은 거부한다. `waiting_until`이 그 `until`을 준다.
- `ask`
  - `ask` 줄을 쓰고, 바로 뒤에 모드 `ask`의 판정 줄을 쓴다.
  - 판정의 멈춤 규칙은 창 밖의 판정 줄과 같다.
- `operator`
  - 답이 `none`이나 `timeout`이면 멈춤 `Stop::Operator(<이유>)`가 준비나 본문을 끊는다.
  - 남은 판정 줄은 `not_evaluated(<이유>)`다.
  - 정리와 해제는 돈다. 다음 테스트도 돈다(실행의 끝은 아니다).
  - 파일 준비에서는 파일 준비 실패, 정리에서는 정리 실패이고 정리는 계속된다.
- 정지, 일시 정지, 재개, 시뮬레이터 안전화는 사람의 기다림을 대기처럼 거둔다.
- 글을 보일 수 없는 `operator`는 `node_error`(단계 `operator`)다.

**기록과 전송(`hbs_record`, `hbs_wire`)**
- `RECORD_VERSION` 4, `RECORD_VERSIONS_READ` [1, 2, 3, 4]
- 줄: `EventBody::Ask`/`Operator`(`PersonEvent`: step, text, answer, t, clock), `Mode::Ask`, `OperatorAnswer`(yes, no, confirmed, none, timeout), `NodePhase::Operator`
- 접기의 자리 규칙(`hbs_record.md` 「기록 판 4: 사람의 줄」)
  - `ask` 줄 바로 뒤에는 그 답의 판정 줄이 와야 한다.
  - 사람의 줄의 판정 불가 이유는 `ask`에만 선다.
  - `operator`의 끊음 뒤에만 그 미평가가 선다.
  - 판 1~3 기록에서는 모두 `Misplaced`다.
- 내보내기
  - `LineEvidence`에 `answer`를 더했다.
  - JUnit과 CSV는 테스트를 정한 `ask`의 답을 `observed`에, `operator_answer`를 `origin`에 싣는다.
  - 줄 단위 CSV는 답, 출처, `ask` 줄의 시간을 싣는다.

**명령줄(`hbs_cli`)**
- 시뮬레이터 호스트와 벤치 호스트는 `Effect::Person`마다 그 자리에서 `none`으로 답한다(통로 없음).
- 판정 낱말 `판정 불가(운영자 없음)`, `미평가(운영자 없음)`를 더했다. 시간 넘김도 같은 꼴이다.

**판 3 기준과 견주는 시험**
- `support::reissued_header`는 새 `fixtures/s9/operator/record-version.cases`로 판 1·3의 `record`를 4로 바꾼다.
- `support::reversioned`는 `path_kind`가 이미 있는 판 3 기준(`layers`)용이다.
- 판 1~3 기준의 바이트는 그대로다.

## 수용 기준별 근거

| 기준 | 시험 | 잡는 변이 |
|---|---|---|
| 1. 해석·서식 무손실(속성) | `hbs_script` `properties::trees`의 두 속성 시험과 `the_generator_writes_every_line_form_and_every_value_form` | 두 줄을 읽지 못하는 파서, 값을 잃는 서식 |
| 1. 자리 규칙 오류 | `s2_diag::every_reference_is_the_hand_table_at_the_right_positions`(손 말뭉치), `hbs_plan` `fx_ask1::a_person_line_while_a_watch_is_armed_is_refused_on_its_line`, `…binds_its_text…`, `…takes_a_text_only` | 규칙 없음, 준비·정리에 걸림, 그룹으로 새어 나감 |
| 2. 실제 `hbs.exe run --simulated` | `hbs_cli` `fx_ask1::a_run_without_an_operator_is_indeterminate_and_cuts_at_the_operator_line`: 손 기준 `operator.run.jsonl`과 가린 칸 밖에서 바이트로 같다. `ask`는 판정 불가(운영자 없음), 10행은 `미평가(운영자 없음)`, 정리의 `main.off`가 돈다, 종료 1 | **돌려서 확인**: 호스트가 `timeout`으로 답하게 바꾸면 이 시험이 실패한다 |
| 3. 엔진 단위 시험(주입한 시계와 답) | `hbs_engine` `stage_three::fx_ask1` 일곱:<br>- `an_ask_is_judged_by_its_answer`(예·아니오·없음, 시뮬레이터와 연습)<br>- `an_operator_without_an_answer_cuts_its_test_and_the_teardown_runs`(확인과 끊음)<br>- `the_wait_ends_with_a_timeout_at_its_limit_on_a_real_clock`(시간 넘김, 이른 timeout 거부)<br>- `virtual_time_stands_while_a_person_answers`(대기 없음, 나중 시각 거부, 프로필이 줄인 한계)<br>- `an_operator_without_an_answer_in_a_teardown_or_a_file_setup`<br>- `a_stop_while_a_person_is_asked_does_not_wait_for_the_answer`<br>- `an_answer_of_the_other_line_is_refused` | **돌려서 확인**: `operator`의 끊음 조건을 뒤집으면 셋이 실패한다 |
| 4. 판 1~3 기준 그대로, 내보내기 셋 | gate의 전체 시험이 통과한다. 위 `hbs_cli` 시험이 JUnit(`operator.xml`), CSV, 줄 단위 CSV(시험 안의 CRLF 상수)를 손 기준과 견준다.<br>`hbs_wire` `person_lines::the_hand_record_of_a_run_without_an_operator_folds`, `…out_of_its_place_is_refused`(판 3, 판정 줄 없는 `ask`, 답과 다른 판정, 끊음 없는 미평가) | **돌려서 확인**: 접기가 끊음을 적지 않게 하면 `…folds`가 `Misplaced { n: 9 }`로 실패한다 |
| 5. 옛 CSV 변환 거절 | `hbs_plan` `scenario_csv::a_person_line_is_refused_with_its_cause` | 거절 없이 빠뜨림, 원인 없는 거절 |

공통 4절: 핵심 gate가 통과했다. 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.

## 설계 결정과 이유
1. **`ask`는 두 줄이다.** `ask` 줄(물음과 답과 시간)과 모드 `ask`의 판정 줄이다.
   - 끊음과 정지가 쓰는 미평가는 지금의 `(StepRef, Mode)` 판정 줄 기계를 그대로 쓴다.
   - 판정 줄은 답의 판정 밖에 아무것도 담지 않는다.
2. **준비의 `operator` 끊음은 준비 실패가 아니라 판정 불가다.** 결정 4의 "테스트는 판정 불가"를 따랐다.
   - 파일 준비에서는 지금 오류의 멈춤과 같이 파일 준비 실패로 했다. 결정 4에 파일 범위 규칙이 없어 정한 것이다(요청 1).
   - 정리에서는 6.6절의 "정리는 계속 진행"대로 정리 실패로 하고 끊지 않는다.
3. **시뮬레이션의 시간 넘김.** 가상 시간이 서 있으므로 엔진이 잴 수 없다. 한계를 실제 시간으로 잰 호스트가 `timeout`을 준다. 실제 시계에서는 엔진이 직접 끝낸다(주입한 시계로 시험).
4. **정지와 일시 정지는 사람의 기다림을 거둔다.** 정지는 사람을 기다리지 않고, 재개하면 다시 묻는다.
5. **판 번호.** 내보내기의 판 번호는 칸이 같아 그대로 두었다. 기록의 판은 4로 올렸다.
6. **새 판 4 기준.**
   - 머리는 2단계 `a_pass`의 꼴이다.
   - 입력 다이제스트는 `hbs_files.md` 29.3절의 줄로 손으로 셈했다. `a_pass`의 값을 같은 방법으로 다시 셈해 맞는 것을 확인했다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3805 file(s) from 101 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 845 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 시험 4593개가 통과했고 실패는 0이다.
- 커밋 bcc5246e와 같은 작업 트리다. 로그는 `D:\hbstudio-wt\n1\target\ask1-gate4.log`에 있다.

## 계약과 다른 점, 남은 것
- **공개 표면에서 넓힘이 아닌 것**
  - `LineEvidence`에 필드 `answer`를 더했고 `LineEvidence::of`에 인자를 더했다. 이를 지어 쓰는 곳은 모두 범위 안이고 고쳤다.
  - `Mode`, `NodePhase`, `StatusWord`에 변형을 더했다(`#[non_exhaustive]`가 아님). 범위 밖에서 이들을 빠짐없이 가르는 곳은 없다(gate가 G 차선까지 지었다).
- **FX-ASK2 몫**
  - `hbs_runs::verdict_text_in`은 새 이유를 `이 버전이 모르는 값 no_operator`로 보인다.
  - 디버그 색인, 완성, 삽입 메뉴, `Keyword` 합치기, 투영 길이 낱말
  - 앱의 통로. 그 전까지 엔진 모드도 `none`이다.
- **시험이 따로 없는 길**: 일시 정지 뒤 다시 묻기, 포트 상실 때 묻던 줄(줄 없음), 벤치 호스트의 `none`(벤치 실행 시험 없음). 각각 코드와 `hbs_engine.md` 17.8.1절에 적었다.
- **문서 2차에 남긴 것**: 설계 6.1 읽는 법 7, 6.4 문법(판정 요청 6), `fixtures/README.md`
- **새 fixture(README에 옮길 것)**. 모두 손으로 썼다.
  - `fixtures/s9/operator/diag/{ask,operator}_in_window.{hbt,diag}`: `hbs_script`의 진단 말뭉치(`s2_diag`)
  - `operator.hbt`, `operator.run.jsonl`(판 4 손 기준, 가린 머리), `operator.xml`(JUnit): `hbs_cli` `tests/fx_ask1`, `hbs_wire` `tests/person_lines`
  - `record-version.cases`(판 1·3·4의 머리 앞부분): `hbs_cli` `tests/support`
- CSV와 줄 단위 CSV의 손 기준은 CRLF라 `hbs_cli` `tests/fx_ask1/mod.rs`의 상수로 적었다.
- `fixtures/s7/stop/record-version.cases`는 손대지 않았다. `hbs_cli`의 머리 맞춤은 이제 s9의 새 파일을 쓴다.
- `tools/policy/wire-fields.txt`, `wire-keys.txt`는 바꾸지 않았다. 새 철자 `ask`, `operator`는 다른 크레이트의 글자이기도 하다.
- **새 화면 글**(상태 낱말이 아닌 것)
  - 진단 넷 `ask-in-window`, `operator-in-window`, `ask-while-watching`, `operator-while-watching`의 영어·한국어 글은 코드의 `Phrase`에 있다(앞 보고에 나열).
  - CSV 거절: "a line a person answers (ask, operator) has no CSV form" / "사람이 답하는 줄(ask, operator)에는 CSV 꼴이 없음"
  - 새 상태 낱말은 판정이 정한 셋뿐이다.
- 소유자 확인 필요: 없음.

## 의존성과 lock 변경
- 의존성 변경은 없다.
- 보호 경로는 `protected` 줄의 설계 6·7·8장과 ADR 0043만 고쳤다(a62005a1).

## 리드에게 요청
1. **판단(선택).** 파일 준비의 `operator`(답 없음)를 파일 준비 실패로 했다. 결정 4는 테스트만 적었다. 다르게 원하면 알려 주기 바란다.
2. **FX-ASK2에 넘길 것**
   - `hbs_runs`의 새 이유 낱말
   - `PersonRequest.limit_ms`로 실제 시간 한계를 재고 `timeout`을 주는 앱의 통로
   - `waiting_until`의 사람의 기다림
3. **문서 2차**: 위 「문서 2차에 남긴 것」

REPORT FX-ASK1 bcc5246ec2ef9acdd8ac63c266736ad31f2a6af8 gate=PASS
