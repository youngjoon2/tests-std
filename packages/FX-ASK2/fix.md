# FX-ASK2 회차 1(이어 하기)
- reported_commit: 86c69f062b84a0eca1a56aa460bb169dca55dc8d | base: 7414fa580a646c7bba7bacac1a7568ab533d7443(그대로)

주도 세션이 보고(`report-r1.md`)를 읽었다. 막힌 것은 범위가 좁아서다(주도 세션의 범위 잘못). 범위에 `crates/hbs_plan/**`, `crates/hbs_view_steps/**`, `crates/hbs_view_diagram/**`와 그 계약 문서 셋을 더했다.

따로 검토는 이 회차가 끝난 커밋에서 한 번에 한다.

## 할 일 (보고의 요청 1)

1. **완성.** `ask`·`operator`가 자리마다 받는 키워드 후보에 나온다(`hbs_plan/src/complete.rs`의 `ITEMS`). 시험과 손 표(`tests/completion_table`, `src/fixtures/completion.rs`)도 맞춘다.
2. **키워드 값 폼(명령을 치지 않는 작성).** `ask`·`operator` 줄이 그 글(질문·지시) 칸의 폼을 연다(`src/form/keyword.rs`, `hbs_view_command/src/rows.rs`).
3. **투영의 길이 낱말.** `LengthUnknown`에 사람의 줄 갈래를 더한다. 그 갈래를 가르는 곳을 모두 맞춘다: `hbs_workspace/src/display_words.rs`, `hbs_wire/src/knowledge/calculation.rs`, `hbs_view_steps`, `hbs_view_diagram`.
   - 이유 낱말(주도 세션의 판단): 한국어 `모름(사람의 답)`, 영어 `Unknown (person's answer)`. 기존 `모름(장비 동작)`, `모름(조건 대기)`과 같은 꼴이다. 0을 쓰지 않는다.
   - 지식 계산의 JSON 철자는 네가 정하고 `hbs_wire.md`(지식 절)에 적는다. 기존 철자의 바이트는 그대로다.
4. **`PersonKeyword` 지우기.** `src/bind.rs`, `src/expand.rs`가 `Keyword::Ask`·`Operator`로 가르게 하고, 다른 이름으로 남긴 `PersonKeyword`를 지운다(AGENTS 10절: 중복 구현을 남기지 않는다).

## 요청 2~4의 판단

- 요청 2(`hbs_engine.md` 17.8.1 잇기, `fixtures/README.md`): FX-DOC4가 한다. 이 회차에서 고치지 않는다.
- 요청 3(AI 지식 스냅샷의 키워드 항목): 하지 않는다. 스냅샷 형식의 변경이고, 지금 스냅샷에는 키워드 항목이 아예 없다.
- 요청 4(`사람의 답을 기다림`): 화면 라벨로 받는다. 실행 상태 낱말은 그대로 `실행 중`이다.

## 하는 법

- 같은 worktree와 가지(`pkg/FX-ASK2`)에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.
- 핵심 gate를 새 범위 파일로 통과시킨다.
- 작업공간 전체 짓기(`.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`)를 확인한다.
- `report.md`를 새로 쓴다. 「변경 요약」의 맨 앞에 위 1~4마다 한 일을 적고, 회차 0의 내용도 남긴다.
