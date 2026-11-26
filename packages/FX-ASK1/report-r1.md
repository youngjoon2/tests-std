# FX-ASK1 보고
- rev: 16 | package: FX-ASK1 | status: blocked
- branch: pkg/FX-ASK1 | commit: a62005a12c97edd4394e4bc2b6b161e2a3804fc4 | gate: PASS(이 커밋, 아래 「gate 출력」의 단서). 막혔으므로 마지막 줄은 AGENTS 8절대로 gate=FAIL이다

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다. 막힌 보고이고, 범위를 넓힌 뒤 같은 에이전트가 이어 간다.)

## 변경 요약

**막힌 이유(먼저).** 결정 4·6·7·8의 엔진, 기록, 전송, 명령줄 몫은 범위 밖 파일이 있어야 한다(「리드에게 요청」 1~3).
- 판정 불가의 이유 enum `InconclusiveReason`과 미평가의 이유 enum `NotEvaluatedReason`은 `crates/hbs_schema/src/label.rs`에 있다. 상태 낱말 표 `StatusWord`도 `hbs_schema`에 있다. `hbs_schema`는 범위에 없다.
- 기록 줄 코덱은 `crates/hbs_wire/src/line_write.rs`, `line_read.rs`, `line_write/stage_three.rs`, `line_read/stage_three.rs`다. 범위의 `crates/hbs_wire/src/record/**`는 없는 폴더이고, `record.rs`는 코덱을 감쌀 뿐이다.
- 출처 축은 `hbs_schema::Origin`이다. `#[non_exhaustive]`가 아니고 G 차선 뷰 크레이트 셋이 빠짐없이 가른다.

AGENTS 7절("범위 밖을 고쳐야 하면 멈추고 보고한다")대로 거기서 멈췄다. 범위 안에서 끝낼 수 있는 언어·계획 몫만 커밋했다.

**hbs_script(해석과 서식)**
- `NodeKind::Ask(Spanned<ValueExpr>)`, `NodeKind::Operator(..)`를 더했다. 형식은 키워드 다음 값 하나다(`form.rs::person`).
- 공개 `PersonKeyword { Ask, Operator }`를 따로 두었다. `Keyword`(29개)에 더하지 않았다(「설계 결정」 1).
- 두 줄은 항목 줄이다. 본문, step, 반복, 그룹, 테스트와 파일의 준비·정리가 받는다.
- `within` 아래의 두 줄은 `Broken`이고 새 종류 `ask-in-window`, `operator-in-window`(층 structure, 오류)다. 글이 이유를 말한다.
- 표준 서식(`standard.rs`), 토큰(`view.rs`), `ScriptKind` 표에 두 종류를 넣었다(29개에서 31개).
- 진단 말뭉치 두 사례를 손으로 썼다: `fixtures/s9/operator/diag/{ask_in_window,operator_in_window}.{hbt,diag}`. `S2_DIAG_CASES`에 넣어 33개에서 35개가 됐다.

**hbs_plan(계획과 정적 검사)**
- `PlanNodeKind::Ask { text }`, `Operator { text }`를 더했다. 글은 글 인자와 같은 규칙으로 묶는다(`ValueType::Text`).
- 새 종류 `ask-while-watching`, `operator-while-watching`(오류)을 더했다.
  - `Ctx.watched`를 더했다. `watch` 줄이 있는 테스트의 본문에서만 참이다. 준비와 정리에서는 거짓이다.
  - 그룹 펼침에 이어지고, `call` 줄에서 그 그룹의 첫 사람의 줄로 거절한다. `step-in-step`과 같은 꼴이다.
- 이 밖의 곳:
  - `record_lines`의 어림: 한 줄씩.
  - `render`: `ask <값>`, `operator <값>`.
  - `projection`: `ProjectedKind::Ask`, `ProjectedKind::Operator`. 길이가 없다.
  - `preflight`.
  - 건너뛴 테스트의 `$dut.` 값 검사(`head.rs`).
- 옛 CSV 변환(`scenario_csv/reverse.rs`): step 안의 두 줄을 `Structure`로 거절한다. 이유는 "사람이 답하는 줄(ask, operator)에는 CSV 꼴이 없음"이다.

**문서**
- 설계 6.2절: 첫 키워드 목록 뒤에 "사람의 줄의 머리 키워드 둘도 줄 머리 키워드다: `ask operator`"를 붙였다. 목록 안에 넣지 않은 이유는 「설계 결정」 2다.
- 설계 6.6절: 두 행과 「사람의 줄」 문단. 설계 6.7절: `ask`의 출처와 `operator`가 끊은 테스트의 판정.
- 설계 7장: 「사람의 줄을 기다림과 무인 실행」. 설계 8장: 같은 한계 상수.
- 새 결정 기록 `docs/adr/0043-operator-lines-and-ai-turns.md`: 소유자의 두 답, 결정 1~9, AI 턴의 결정.
- 계약 문서: `hbs_script.md` 18.1·18.2·19.1·20절, `hbs_plan.md` 2절의 표면, 4.12절의 표와 같은 철자 문단, CSV 변환 문단.
- `docs/adr/README.md`, `fixtures/README.md`, `docs/spec/ux.md`는 고치지 않았다. ux.md를 고치지 못한 이유는 요청 1이다.

## 수용 기준별 근거

| 기준 | 상태 | 시험과 잡는 변이 |
|---|---|---|
| 1. 해석·서식의 무손실 왕복(속성) | 됨 | `hbs_script` `properties::trees`. 생성기(`item`)가 `ask`, `operator`를 쓴다. 왕복 시험은 `a_generated_valid_tree_reads_back_as_itself_without_a_finding`과 `a_generated_tree_spaced_out_formats_to_its_standard_form`이다. 생성기가 실제로 두 줄을 쓰는지는 `the_generator_writes_every_line_form_and_every_value_form`이 본다. 변이: 두 줄을 읽지 못하는 파서, 값을 잃는 서식 |
| 1. 자리 규칙의 정적 검사 오류 | 됨 | 창 안: `s2_diag::every_reference_is_the_hand_table_at_the_right_positions`, `every_kind_of_contract_22_has_the_case_named_after_it`(손 말뭉치). 변이: `child-not-allowed`로 남거나 범위가 틀림.<br>watch 무장 중: `hbs_plan` `fx_ask1::a_person_line_while_a_watch_is_armed_is_refused_on_its_line`. 변이: 규칙이 없음, 준비나 정리에 걸림, 그룹 호출로 새어 나감, watch 없는 테스트에 걸림.<br>묶기: `a_person_line_binds_its_text_in_a_setup_a_body_a_teardown_and_a_group`(변이: 노드 없이 줄을 버림, 글이 아닌 타입으로 묶음, `$dut.`을 읽지 않음), `a_person_line_takes_a_text_only`(변이: 아무 값이나 받음) |
| 2. 실제 `hbs.exe run --simulated`와 손 기준 판 4 | 막힘 | 요청 1~3 |
| 3. 엔진 단위 시험(주입한 시계와 답) | 막힘 | 요청 1. 판정 불가와 미평가의 이유 철자가 없다 |
| 4. 판 1~3 기준과 판 4 내보내기 | 판 1~3은 그대로 통과(gate). 판 4는 막힘 | 요청 1~3 |
| 5. 옛 CSV 변환의 거절 | 됨 | `scenario_csv::a_person_line_is_refused_with_its_cause`. 줄 4와 5가 `Structure`이고, 영어와 한국어 이유를 본다. 변이: 거절 없이 빠뜨림, "꼴이 없음"만 말하는 이유 |

공통 4절:
- 핵심 gate PASS. 시험 3099개가 통과했고 실패는 0이다.
- 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.

## 설계 결정과 이유

1. **`PersonKeyword`를 `Keyword`와 따로 두었다.**
   - `hbs_catalog/src/keyword.rs`(`words_in` :31, `index` :277)와 `hbs_workspace/src/form/author.rs` :842가 `hbs_script::Keyword`를 와일드카드 없이 가른다. 두 크레이트는 범위 밖이다.
   - `Keyword`에 변형을 더하면 둘 다 컴파일되지 않는다. `#[non_exhaustive]`를 붙여도 같다.
   - 그래서 완성, 삽입 메뉴, AI 지식 스냅샷의 키워드 항목은 아직 두 낱말을 모른다(요청 4).
2. **설계 6.2절의 목록 줄.** `hbs_catalog` `keywords::the_keywords_are_those_of_design_6_2_in_its_order`가 "줄 머리 키워드: `…`"의 첫 목록을 `KEYWORD_ENTRIES`(29)와 글자대로 견준다. 그래서 두 낱말은 같은 절의 다음 문장에 적었다.
3. **창 안의 거절.** 줄을 `Broken`으로 둔다. 그 결과:
   - 계획의 창 묶기(`observe::entries`)는 낯선 자식을 만나지 않는다.
   - 무엇이 왜 틀렸는지는 전용 종류와 글이 말한다.
   - `always-needs-window`처럼 타입을 지키는 안은 고르지 않았다. 계획이 창 안의 사람의 줄을 다룰 일이 없기 때문이다.
4. **watch 무장 중의 판단.** 테스트에 타입 있는 `watch` 줄이 하나라도 있으면 그 본문 전체다. 묶이지 않은 `watch`도 넣는다. 그 줄은 이미 오류라 실행되지 않는다.
5. **투영의 길이.** `LengthUnknown`에 새 낱말을 두지 않았다.
   - `LengthUnknown`은 `#[non_exhaustive]`가 아니다.
   - `hbs_workspace/src/display_words.rs`와 `hbs_wire/src/knowledge/calculation.rs`가 그것을 빠짐없이 가르고, 둘 다 범위 밖이다.
   - 그래서 `ProjectedKind::Ask`/`Operator`에는 길이가 없다. 0을 대신 쓰지 않았다.
6. **판정 줄의 노드.** 엔진(`walk::begin`)은 모르는 노드에 `lost_place()` 오류를 낸다. 그래서 지금 커밋에서 `ask`가 든 테스트를 돌리면 조용히 건너뛰지 않고 노드 오류가 난다.

## gate 출력

단서: 실행 중(테스트 단계 전)에 설계 6.2절의 한 문장을 고쳤다(「설계 결정」 2). 테스트 단계는 고친 글로 지었다. `hbs_catalog` `keywords::the_keywords_are_those_of_design_6_2_in_its_order ... ok`가 그것을 보인다. 앞 단계(paths, format, layers, scans)는 그 전 글을 보았다. 커밋은 테스트가 본 작업 트리 그대로다. 엄격히 맞추려면 한 번 더 돌려야 한다.

