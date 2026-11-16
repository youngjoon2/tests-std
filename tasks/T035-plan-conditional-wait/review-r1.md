# T035 r1 리뷰
- task: T035-plan-conditional-wait | round: 1 | reviewed_commit: b002b4b198feb3b77f8673b8473892bf36eba0ea
- main_at_review: 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 | merge_tree: 02d32fbf400b98e575917ab79191eb99c807bd3c
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- 시험 병합은 매니저가 정한 main 7c92054에서 했다. `switch --detach 7c92054`, `merge --no-ff --no-edit b002b4b`. 충돌은 없다.
- 커밋은 하나다. 바뀐 경로는 10개이고 모두 `crates/hbs_plan/**`와 `docs/interfaces/hbs_plan.md` 안이다(+1298 −52). 매니페스트와 lock은 바뀌지 않았다.
- **gate**: main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 7c92054…`로 돌렸다. PASS, `GATE_EXIT=0`이다(07:54:36~07:57:36). 출력은 맨 아래에 있다. 시험은 387개가 통과했다.
- **실행 맥락**
  - gate는 PowerShell 도구에서 직접 돌렸고, SeBackupPrivilege와 SeRestorePrivilege는 Disabled다.
  - `hbs_plan`은 순수 계층이고 파일을 열거나 쓰거나 지우지 않는다. 그래서 둘째 맥락의 실행은 하지 않았다(`reviewer.md` 3절).
- 남은 것: 프로세스와 폴더 없음(순수 계층이고 시험이 파일을 만들지 않는다).

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 문서 03 §3 L42~L51, HC-057·HC-059·HC-189·HC-213·HC-214, 지시서 결정 2~5다.
- **추론 금지**
  - 대기 성격이 공급되지 않으면 계획 최대 대기는 미확정(미제공)이다.
  - 이름(`WaitForCanSleep`), alias, `timeout` 키, 허용 키 목록은 조건 대기의 근거가 아니다(L51, HC-059).
  - 공급이 없는 문서의 기존 계산은 근거까지 그대로다.
- **값 읽기(HC-214 = HC-189의 표기)**
  - 공급 키를 글자 그대로 Params에서 읽는다.
  - ASCII 0~9만 있으면 10진 ms로 읽는다(앞자리 0 허용).
  - 다음은 모두 미확정이고 이유가 서로 다르다: 빈 값, `-`, 0(`00` 포함), 부호, 소수, 단위, 둘레 공백, 전각 숫자, u64 초과. 키가 없음, 모호함, 판독 불가도 마찬가지다.
- **상한**: 계획 최대 대기는 "최대이며 실제는 더 짧을 수 있음"이고 출처는 Studio 계획이다(L49). 어떤 시간과도 더하지 않는다.
- **슬롯**: 조건 대기 행이 든 슬롯의 공유 관측 창은 미확정이고, 이유는 "조건 대기의 cycle 기여 미정"이다(L50, 결정 3).
- **분류와의 관계(결정 2)**
  - 분류 미제공 + 조건 대기 → 상한을 낸다.
  - 분류 Wait + 조건 대기 → 불일치.

### 소스 읽기(diff 전부, 병합 상태의 `waits.rs`·`row.rs`·`window.rs`)

- **`waits.rs`(새 파일)**
  - `supplied_wait_behavior`는 `Command::wait_behavior`만 읽는다. 공급 근거를 basis에 싣는다.
  - `classification_mismatch`가 참인 조합은 둘이다: (Wait, Conditional), (Action 또는 Expect, Direct).
  - `conditional_maximum`의 순서
    1. 대기 성격 조회가 실패하면 그 이유를 그대로 쓴다.
    2. 불일치면 불일치다.
    3. Direct는 `DirectWaitHasNoConditionalMaximum`, Other는 `OtherWaitBehavior(raw)`다.
    4. Conditional이면 `row.params.lookup(key)`에 키를 글자 그대로 넘긴다. Missing, Ambiguous, Unresolved를 각각 다른 이유로 낸다. Unique면 `wait_value`로 읽는다.
  - `wait_value`는 직접 대기와 같은 함수다(r0의 `parse_wait_time`을 옮김). 직접 대기와 조건 상한의 이유 이름은 따로 매긴다.
- **`row.rs`**
  - 분류가 Wait일 때만 `direct_wait`를 낸다(기존과 같음). 불일치나 Other면 직접 대기도 그 이유로 미확정이다.
  - 공급이 없으면 기존 `direct_wait`와 근거가 그대로다(`wait_behavior.value().is_some()`일 때만 근거를 합친다).
- **`window.rs`**
  - 행의 대기 성격이 Conditional이면 슬롯에 `ConditionalWaitCycleUnspecified`(Rule::ConditionalWaitCycle, HC-058)를 더한다.
  - 직접 대기가 없는 행의 불일치(Action·Expect + Direct)도 더한다.
- **검색**
  - `upper_bound`는 만드는 곳(`waits.rs`) 말고는 읽히지 않는다. 합산하거나 위치로 바꾸는 곳이 없다.
  - `src/checks.rs`, `calculate.rs`, `evidence.rs`는 바뀌지 않았다. timeout 검사가 새로 생기지 않았다.
  - `src`에 `timeout`이라는 글자는 공급 필드 `timeout_param`뿐이다.
- **시험**: 기존 시험 파일 가운데 바뀐 것은 `checks.rs`뿐이다. T031의 네 입력과 기대값은 그대로 두고, 다섯 입력을 더하고 Wait 행을 더했다.

### 탐침(review worktree의 임시 통합 시험 `crates/hbs_plan/tests/zz_review_probe.rs`. 돌린 뒤 지움)

| # | 입력 | 결과 |
|---|---|---|
| P1 | 행 ` 최대Timeout🧪 =25`, 키 `" 최대Timeout🧪 "` | `Unique`, 쌍의 값 `Unresolved(SurroundingWhitespace)` |
| P2 | 행 `최대Timeout🧪=25`, 키 `" 최대Timeout🧪 "` | `Missing` |
| P3 | 행 ` 최대Timeout🧪 =25`, 키 `"최대Timeout🧪"`(공백 없음) | `Unresolved(SurroundingWhitespace)`, 후보 0 |
| P4 | `FakeLimit=5 ` / `FakeLimit=１２` / `FakeLimit=-` | 값 `Unresolved(SurroundingWhitespace)` / `Text("１２")` / `Text("-")`(Params 안의 `-`는 `DashAsEmpty`가 아니다). `wait_value`에서는 각각 `DocumentInput`, 표기, 표기다 |
| P5 | 분류 Wait + Conditional 행(`FakeLimit=40;waitTime=0`) | 분류 `Determined(Wait)`, 대기 성격 `Determined(Conditional)`. 직접 대기와 상한은 모두 `ClassificationWaitMismatch`다. 실행 순서에 그 행이 든다. 슬롯 관측은 cycle 미정, 불일치, Wait 합성 미정이다. waitTime 검사는 `ClassificationWaitMismatch`로 "검사할 수 없음"이다 |
| P6 | 분류 Expect + Direct 행(증거 종류 수신) | 분류 `Determined(Expect)`. 상한과 슬롯 관측은 `ClassificationWaitMismatch`다. 증거 표현은 `SlotObservationIncomplete`로 미확정이다 |
| P7 | 분류 Action + Conditional 행 | 상한 40ms(Studio 계획, `UpperBoundMayCompleteEarlier`). 실행 순서에 그 행이 든다. 슬롯 관측은 cycle 미정뿐이다 |

### 변이(한 번에 하나. `cargo test -p hbs_plan --no-fail-fast`. PowerShell 도구에서 띄운 맥락)

| 변이 | 결과 |
|---|---|
| W1 슬롯에 cycle 미정 이유를 넣지 않음 | 걸림(5개) |
| W2 Wait + Conditional을 불일치로 보지 않음 | 걸림(2개) |
| W3 공급 키를 trim해 조회 | 걸림(`shared_catalog_fixture…`) |
| W4 0을 상한으로 받음 | 걸림(3개) |
| W5 대기 성격이 미제공이면 `timeout` 키의 조건 대기로 봄 | 걸림(42개. T013·T015·T017·T031의 시험 포함) |
| W6 키가 없으면 1ms | 걸림(2개) |
| W7 Action·Expect + Direct를 불일치로 보지 않음 | 걸림(1개) |
| W8 그 불일치를 슬롯에 넣지 않음 | 걸림(1개) |
| W9 ASCII 숫자 검사를 끔(`+5`가 5가 됨) | 걸림(3개) |
| W10 모호한 키의 첫 쌍을 씀 | 걸림(1개) |
| W11 공급 근거(Evidence)를 basis에 싣지 않음 | 걸림(3개) |
| W12 값의 판독 불가를 빈 값으로 | 걸림(3개) |
| W13 모든 행의 대기 성격 근거를 슬롯 관측의 basis에 합침(공급이 없어도) | **살아남음**(F1) |
| M9 `waitTime`의 `SurroundingWhitespace`를 "키 없음"으로 건너뜀(T031 r1 F1) | 걸림(`unknown_…`, `wait_wait_time_presence…`) |
| M10 `EmptyParamPair`를 "키 없음"으로 건너뜀 | 걸림(같은 둘) |

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 시험 공급자 | 충족 | T034 fixture를 `#[path]`로 그대로 포함한다(그 파일은 diff에 없다). 기본 경우의 가짜 공급자는 `fixtures/conditional_wait.rs`다 |
| 1 | 충족 | 125ms, alias 행 `007` → 7ms. 상한의 뜻·출처·행·HC-057/213/214·공급 근거를 시험이 단정한다(W11). 분류는 미제공 그대로다 |
| 2 | 충족 | 이유가 각각 다르다(W4·W6·W9·W10·W12, P4). 미제공, 원문, 충돌, 지식 없음, 명령 없음, 명령 모호함이 모두 시험에 있다 |
| 3 | 충족 | 글자 그대로 넘긴다(W3). 두 경우의 결과가 설명 문서 6.1에 있다(P1·P2). 지시서의 서술과의 차이는 물은 5 |
| 4 | 충족 | 이름·alias·`timeout` 키·허용 키가 있어도 미제공이다(W5) |
| 5 | 충족 | 같은 슬롯의 31·29ms 상한과 직접 Wait 17ms가 각각 그대로이고, 슬롯 창은 미확정이다. 상한을 읽는 곳이 없다(검색) |
| 6 | 충족 | 단독, Action과 함께, Expect와 함께, 분류 미제공과 함께(두 이유 모두). 상한은 따로 나온다(W1) |
| 7 | 충족(F1) | 기존 시험의 기대값은 그대로이고, 공급을 추론하면 42개가 실패한다(W5). 다만 공급 없는 문서의 **근거**가 그대로인지는 시험이 고정하지 않는다(F1) |
| 8 | 충족 | 분류 미확정 행과 Wait 행 각각 9개 입력으로 다섯 이유를 고정한다. M9·M10이 걸린다(내가 다시 돌림) |
| 9 | 충족 | 속성 시험 둘(384회, 256회). 입력은 작다(행 16조각, 명령 6개 이하) |
| 10 | 충족 | 6.1(표면, 조합표, 키·값 읽기, 슬롯·근거), 7절 이유, 8절의 가정과 금지 추론 다섯(모두 있음), 16절 fixture |
| 11 | 충족 | 의존은 `hbs_doc`, `hbs_catalog`뿐이다. gate PASS |

## 매니저가 물은 것

1. **추론 금지.** 지켜진다.
   - 대기 성격은 `Command::wait_behavior`만 읽는다. 이름·alias·`timeout` 키·허용 키로 채우는 길이 없다(검색, W5, 수용 기준 4의 시험).
   - 공급이 없는 문서: `direct_wait`, 슬롯 관측, Studio 검사의 계산 경로가 바뀌지 않았다. T013·T015·T017·T031의 시험 파일은 `checks.rs`를 빼고 그대로다. `checks.rs`도 기존 입력과 기대값을 그대로 둔 채 더하기만 했다. 공급을 추론하게 바꾸면 그 시험들 42개가 실패한다(W5).
   - 근거(basis) 쪽의 시험 공백이 하나 있다(F1).
2. **조합표.**
   - 결정 2가 명시한 셋은 맞다.
     - 분류 미제공 + 조건 대기는 상한을 내고, 분류 미확정 이유는 그대로다.
     - Wait + 조건 대기는 `ClassificationWaitMismatch`다.
     - 분류 미제공은 불일치가 아니다.
   - 개발자가 정한 조합은 받아들일 만하다고 본다.
     - Action·Expect + 조건 대기는 상한을 읽는다. 둘이 배타라는 근거가 문서에 없다.
     - Action·Expect + Direct는 불일치다. 직접 대기는 "그 행에서 직접 기다린 뒤 다음 Action"이라는 Wait의 뜻이다(문서 03 §3 L42).
     - Other는 충돌로 단정하지 않는다. 뜻을 모르기 때문이다.
     - 모두 6.1에 이유와 함께 적혀 있고, 시험이 고정한다(W2·W7·W8).
   - 남는 것 하나: 불일치에서 "둘 다 미확정"의 대상. 개발자는 분류와 대기 성격의 **공급 사실**을 그대로 두고, 두 **시간 해석**(직접 대기, 상한)을 미확정으로 했다. 그래서 충돌 행은 분류 Wait로 실행 순서에 든다(P5). 지시서의 문구가 두 방향으로 읽혀서 "지시서의 문제"에 적었다. 개발자의 결함으로 세지 않는다.
3. **슬롯과 상한.**
   - 조건 대기 행이 든 슬롯의 관측은 미확정이고, `ConditionalWaitCycleUnspecified`가 다른 이유와 구분되어 들어간다(W1, P5·P7).
   - 상한은 만드는 곳 말고는 읽히지 않는다. 합산, 끝 위치, timeout 검사로 이어지는 표면이 없다.
   - 이름은 `upper_bound`, `ConditionalWaitMaximum`, `UpperBoundMayCompleteEarlier`이고 출처는 `StudioPlan`이다. 미확정 상한을 검사 사실이나 0ms로 바꾸지 않는다(검색).
4. **최대 대기 값 읽기.** HC-214대로다. 직접 대기와 같은 함수를 쓴다.
   - 빈 값(`""`)은 빈 값이고, Params 안의 `-`는 표기 미확정이다(P4).
   - `0`과 `00`은 양수 아님이다.
   - 부호, 소수, 단위, `false`, 전각 숫자는 표기 미확정이다.
   - 값의 둘레 공백은 문서 판독(`SurroundingWhitespace`)이다.
   - u64를 넘으면 범위 초과다.
   - 앞자리 0(`007` → 7)은 HC-189와 같이 읽는다.
   - 공급 키는 글자 그대로 넘긴다(W3).
5. **지시서와의 차이.** 개발자의 말이 맞다. 지시서의 서술이 접점 1의 실제와 달랐다.
   - `hbs_doc`의 `pair()`는 키를 원문 그대로(둘레 공백 포함) 두고, 그 쌍의 **값**을 `Unresolved(SurroundingWhitespace)`로 만든다(`crates/hbs_doc/src/params.rs`).
   - `lookup`은 같은 글자의 키가 하나면 `Unique`를 돌려준다.
   - 그래서 공급 키 `" 최대Timeout🧪 "`를 행에 그대로 쓰면 조회는 `Unique`이고, 그 값이 판독 불가다(P1).
   - 조회 자체가 `Unresolved(SurroundingWhitespace)`가 되는 것은, 키가 공백 없이 공급되고 행에는 공백을 둔 경우다(P3. T031 리뷰 F1의 ` waitTime=5`와 같은 꼴).
   - 최종 결과(`DocumentInput(SurroundingWhitespace)`)는 같다.
   - `hbs_doc.md` 2절은 이 "같은 글자의 공백 키" 경우를 따로 적지 않는다.
6. **T031 r1 F1.** 고정됐다. 분류 미확정 행과 Wait 행 각각에 다섯 이유가 있다(` waitTime=0`, `waitTime =0`, `;;`, `other=0;`, `a=1;;b=2` 포함). M9와 M10을 내가 다시 돌렸고 둘 다 두 시험에서 실패한다.

## 결함

F1 [경미] `crates/hbs_plan/src/window.rs`의 슬롯 관측 근거와 그 시험.
- 어긴 요구: 수용 기준 7("대기 성격이 공급되지 않은 문서의 결과는 지금과 같다"), 시험 규칙(동작이 깨지면 실패해야 한다).
- 실패 방식
  - 슬롯 관측의 basis에 **모든** 행의 `wait_behavior.basis`(Rule::CatalogWaitBehavior, HC-213, 명령 조회 근거)를 합치는 변이 W13에서 `hbs_plan`의 시험이 모두 통과한다.
  - 그 상태에서는 대기 성격이 공급되지 않은 문서의 모든 슬롯이 쓰지 않은 가정 HC-213을 근거로 단다. 결과가 지금과 달라진다.
  - 기존 시험은 근거를 `contains`로만 확인해서, 더해진 항목을 잡지 못한다.
  - 지금의 코드는 Conditional일 때만 합친다(코드 읽기). 그래서 이것은 시험의 공백이다.

## 관찰(결함 아님)

1. **시험의 이유 단정 방식.** `conditional_wait.rs`의 `assert_reason`은 이유가 "들어 있는지"만 본다(`iter().any`). 상한의 미확정 이유가 하나뿐인지는 단정하지 않는다. 이번 변이 가운데 이것 때문에 살아남은 것은 없다.
2. **Params 안의 `-`.** CSV 셀 전체가 `-`이면 `DashAsEmpty`(HC-148)이지만, `FakeLimit=-`의 `-`는 `Text("-")`라서 상한은 "표기 미확정"이다(P4). 직접 대기 `waitTime=-`도 같다. 접점 1의 동작 그대로이고, 설명 문서의 "유일한 빈 값" 줄과 어긋나지 않는다.
3. **충돌 행의 아래쪽 결과(P5·P6).**
   - Wait + 조건 대기 행은 Wait로 실행 순서에 들고, waitTime 검사는 "검사할 수 없음"이다. 남의 결과를 단정하지 않는다.
   - Expect + Direct 행의 증거는 슬롯 관측이 미확정이라 정해지지 않는다.
   - 분류가 남아 있어도 정해지는 시간이나 판정이 생기지는 않는다.

## 지시서의 문제

1. **결정 2의 "둘 다 미확정"과 결정 2·3의 다른 문장이 다른 방향을 가리킨다.**
   - 결정 2의 둘째 단락: "'맞지 않음'은 … 그때는 둘 다 미확정으로 둔다. … 어느 쪽을 믿을지 고르지 않는다." 분류와 대기 성격 두 사실을 미확정으로 두라는 뜻으로 읽힌다.
   - 같은 결정의 첫 단락은 "대기 성격으로 분류를 채우거나 고치지 않고"라고 한다.
   - 결정 3은 조건 대기 행(충돌 행도 여기에 든다)에 대해 "행의 Action 순서와 분류의 처리는 지금의 규칙대로다"라고 한다.
   - 개발자는 뒤의 두 문장을 따랐다. 공급 사실은 두고 시간 해석 둘을 미확정으로 했고(6.1에 명시), 보고서 설계 결정 2에 적었다.
   - 결과: 충돌 행이 분류 Wait로 실행 순서에 든다(P5). 앞의 문장대로였다면 분류 미확정이고, 그 슬롯의 실행 순서도 미확정이었을 것이다.
   - 어느 쪽이 의도인지 매니저가 정해야 한다. 지금의 구현은 어느 쪽으로도 시간이나 판정을 단정하지 않는다(관찰 3).
2. **Params 조회의 서술**(물은 5). 지시서의 "그 키를 CSV 행의 Params에 쓰면 접점 1의 Params 조회가 `Unresolved(SurroundingWhitespace)`를 낸다"는 실제와 다르다. 실제는 조회가 `Unique`이고 쌍의 값이 판독 불가다. 수용 기준의 최종 결과는 같아서 작업에는 영향이 없었다(개발자의 첫 gate가 이 차이로 실패한 뒤 시험을 실제에 맞췄다).

## 확인하지 못한 것과 이유

- **실제 hilbench의 대기 성격 공급**: 지금의 조회 응답에는 그 통로가 없어 늘 미제공이다(HC-213, Q-54). 상한의 단위·표기·범위(HC-214)도 연동 미검증이다. 이 PC에 hilbench가 없다.
- **조건 대기의 cycle 기여, timeout에 닿았을 때의 동작, timeout 필수 범위**: 문서가 정의하지 않아 기대값을 만들지 않았다(문서 03 §3 L50, 결정 2·3).
- **다이어그램에서 상한을 점선으로 그리는 것**: 화면 작업이 아직 없다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. PowerShell 도구에서 직접 돌렸다(SeBackupPrivilege Disabled). 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\brief.md -ChangeBase 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8`이고, 시간은 07:54:36~07:57:36다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\brief.md; change-base=7c92054636ad3c4aeb49b2d2d1d34e8a148558d8
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.32s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.34s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.40s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.33s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.35s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.63s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.29s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.45s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.63s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0 END 07:57:36
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
