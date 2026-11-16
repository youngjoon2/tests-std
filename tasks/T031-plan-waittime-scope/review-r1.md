# T031 r1 리뷰
- task: T031-plan-waittime-scope | round: 1 | reviewed_commit: 73939c06e4bf768db5c52659c7c546511af2c833
- main_at_review: 95341b492f2c0b609a7b7ca36734007c58b70608 | merge_tree: a21003718e98353cc82e56bc04a0eb9c01b361a9
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- 시험 병합은 매니저가 정한 main 95341b4에서 했다. `switch --detach 95341b4`, `merge --no-ff --no-edit 73939c0`. 충돌은 없다.
- 기준 52910a1에서 95341b4 사이에 바뀐 경로는 T022(`crates/hbs_hilbench/**`), 문서, `tools/gate.ps1`(T028)이다. `crates/hbs_plan`과 `docs/interfaces/hbs_plan.md`는 바뀌지 않았다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 95341b4…`로 돌렸다. PASS, `GATE_EXIT=0`이다(05:16:40~05:19:15). 출력은 맨 아래에 있다.
  - 바뀐 경로는 3개이고 모두 지시서의 수정 가능 경로 안이다(`crates/hbs_plan/src/checks.rs`, `crates/hbs_plan/tests/checks.rs`, `docs/interfaces/hbs_plan.md`).
  - 시험 292개가 통과했다.
- 같은 병합을 그 전의 main e3939e7(T028 병합 직후)에서도 한 번 돌렸다. merge_tree a31ac9b1, gate PASS다. 판정은 95341b4의 것이다.
- gate, 탐침, 변이 실행 뒤마다 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.

### 구현을 읽기 전에 문서에서 정한 기대(TS-5)

근거는 문서 03 §3 L48("명시한 waitTime"), 문서 02 §2 L43("키 누락/= 없는 쌍은 오류다"), 지시서의 목표와 제약이다.

| 입력(분류 미확정 행) | 기대 |
|---|---|
| waitTime 키가 없다(빈 Params, `-`, 다른 키만) | 이 검사의 항목이 없다. 집계 0/0/0. 명령 지식이 없어도 같다 |
| `waitTime=0`, 양수, 빈 값, 같은 철자 둘 | 검사할 수 없음. 이유는 분류의 이유 |
| 키가 있는지 정할 수 없음(Params 판독 불가, 대소문자 후보) | 검사할 수 없음. 이유가 위와 구분된다 |
| 분류가 Wait인 행, 알려진 Action·Expect 행 | T017과 같다 |

- 문서와 지시서가 정하지 않은 것: 키가 있는지 정할 수 없는 행에 분류 이유도 함께 실을지. 기대값을 만들지 않았다.
- 키가 있는지의 판정은 `hbs_doc`의 읽기(`Params::lookup`)를 따라야 한다(지시서 제약).

### 소스 읽기

- `checks.rs` `checks_for_plan`
  - `row.params.lookup("waitTime")`를 분류 분기 앞에서 한 번 읽는다. `Missing`이면 그 행을 건너뛴다.
  - 분류 미확정이면 분류 사실로 항목을 만들고 Params의 가정 ID를 근거에 더한다. `Unresolved`이면 결과를 `DocumentInput(reason)` 하나로 바꾼다.
  - Wait 갈래는 T017의 코드에서 같은 `Missing` 검사만 앞으로 옮긴 것이다. `Some(_)`(Action·Expect)는 그대로 항목이 없다.
- `hbs_doc` `Params::lookup`(params.rs:45-82)
  - 대소문자를 접은 키가 맞는 쌍이 있으면 `Unique`/`Ambiguous`이고, 철자가 다르면 `Unresolved(ParamKeyCase)`다.
  - 맞는 쌍이 없을 때 셀 전체의 입력이 `Unresolved`면 그 이유로 `Unresolved`, 아니면 `Missing`이다.
  - 그래서 키와 무관한 깨진 쌍(`other=1;broken`, `a=1;;b=2`)도 "키가 있는지 정할 수 없음"이 된다. 지시서가 정한 "같은 읽기"의 결과다.
- 시험 4개가 새로 생겼다. 기존 시험의 기대값 변경은 한 곳이다(수용 기준 5).
- 접점 문서 14절은 한 문단을 바꿨다.

### 탐침(review worktree의 임시 integration test. 돌린 뒤 지움)

- 대상: 명령 4종(`FakeUnknown`, `Wait`, ` Wait`(둘레 공백), `FakeAction`) × Params 20종 × 명령 지식(fixture `snapshot()` / 없음). 모두 160행이다.
- 같은 탐침을 T031의 코드와, `checks.rs`만 52910a1로 되돌린 코드에서 돌려 줄 단위로 비교했다.

결과:
- **바뀐 것은 모두 분류 미확정 행이다.** 바뀐 행 가운데 분류가 정해진 행(Wait, Action)은 0개다. 그래서 수용 기준 4를 Params 20종으로 확인했다.
- **키가 없는 경우**: `Missing`인 분류 미확정 행 24개가 0/0/1에서 0/0/0이 됐다. 빈 값, `-`, `"other=1"`, `a=b=c`(문서 02 §2 L42의 둘째 `=`)가 그렇다.
- **키가 있는 경우**: `Unique`·`Ambiguous`인 분류 미확정 행은 바뀌지 않았다. 분류 이유(`CommandMissing`/`CatalogUnavailable`)가 그대로다. `waitTime= 5`, `waitTime=5;waitTime=6`이 그렇다.
- **키가 있는지 정할 수 없는 경우**: 0/0/1 그대로이고, 이유가 분류 이유에서 `DocumentInput(…)`로 바뀌었다. `hbs_doc`에서 나온 이유는 다섯 가지다.
  - `ParamKeyCase`: `waittime=5`, `WAITTIME=5`
  - `SurroundingWhitespace`: ` waitTime=5`, `waitTime =5`
  - `InvalidParamPair`: `waitTime`, `=5`, `other=1;broken`
  - `EmptyParamPair`: `a=1;;b=2`, `a=1;`, `;`
  - `MalformedRow`: CSV 인용이 깨진 행
- **여러 행**: 모르는 명령 행 넷이 든 문서(waitTime 키는 알려진 Action 행에만 있음)에서 집계가 0/0/3에서 0/0/0이 됐다. `has_unchecked()`는 자원·참조 때문에 참이다.

### 변이(한 번에 하나, `cargo test -p hbs_plan --no-fail-fast`. 매번 `checks.rs`를 되돌림)

| 변이 | 결과 |
|---|---|
| M1 앞의 `Missing` 건너뛰기를 지움(T017로 돌아감) | 걸림(3개, 새 시험 `unknown_command_without_wait_time_is_not_a_check_target` 포함) |
| M2 `Unresolved`도 건너뜀 | 걸림(2개) |
| M3 `Unresolved`의 이유 바꾸기를 끔 | 걸림(`unknown_wait_time_presence_preserves_document_reading_reason`) |
| M4 Params 가정 ID를 더하지 않음 | 걸림(같은 시험) |
| M5 `Ambiguous`도 건너뜀 | 걸림(2개) |
| M7 알려진 Action·Expect에도 항목을 냄 | 걸림(`known_action_and_expect_are_not_wait_time_check_targets`) |
| M8 분류 미확정 항목을 "해당하지 않음"으로 바꿈 | 걸림(2개) |
| M9 `Unresolved(SurroundingWhitespace)`만 건너뜀 | **살아남음**(F1) |
| M10 `Unresolved(EmptyParamPair)`만 건너뜀 | **살아남음**(F1) |

### 고치기 전 코드에서의 시험(수용 기준 6)

`checks.rs`만 52910a1로 되돌리고 `--test checks`를 돌렸다. 실패한 것은 셋이다.
- `unknown_command_without_wait_time_is_not_a_check_target`
- `unknown_wait_time_presence_preserves_document_reading_reason`
- 기대값을 바꾼 `unknown_roles_block_graph_claims_and_remain_visible_without_any_links`

나머지 6개는 통과했다. 수용 기준 2의 시험과 알려진 Action·Expect의 시험은 T017의 동작을 고정하는 것이므로 통과가 맞다. 보고서의 수정 전 출력은 기대값을 바꾸기 전에 돌린 것이라 실패가 둘이다. 두 결과는 서로 맞는다.

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | 새 시험이 리뷰의 재현 입력의 집계 0/0/0과 항목 없음을 단정한다. 빈 Params, `-`, 다른 키, 값에만 waitTime 글자가 있는 경우를 명령 지식 있음/없음으로 본다. M1에서 실패한다 |
| 2 | 충족 | 키가 있는 6가지 Params에서 `Undetermined(CommandMissing)` 하나. M8에서 실패한다 |
| 3 | 충족(F1) | 분류 이유와 구분되는 `DocumentInput(reason)`을 4입력(이유 셋)으로 고정했다. 이유는 `InvalidParamPair`, `ParamKeyCase` 두 입력, `MalformedRow`다. hbs_doc이 실제로 내는 나머지 두 이유는 시험에도 보고서에도 없다 |
| 4 | 충족 | 기존 Wait 시험이 바뀌지 않고 통과한다. 새 시험이 Action·Expect × Params 5종을 본다. 탐침에서 분류가 정해진 행의 결과가 Params 20종 모두 T017과 같다 |
| 5 | 충족 | 아래 "매니저가 물은 것" |
| 6 | 충족 | 보고서에 수정 전 실패 출력이 있다. 리뷰에서 다시 확인했다(위) |
| 7 | 충족 | 14절이 다음을 말한다. "키가 없다고 확정되는 행은 분류와 관계없이 대상 목록에 넣지 않는다", 명시 키의 분류 사유, 키가 있는지 정할 수 없는 행의 `DocumentInput` 사유, 같은 `Params::lookup`, 알려진 Action·Expect는 대상 아님 |
| 8 | 충족 | `Cargo.toml`·`Cargo.lock` 변경 없음. gate PASS |

## 매니저가 물은 것: 기존 기대값의 변경(수용 기준 5)

- 대상: `unknown_roles_block_graph_claims_and_remain_visible_without_any_links`
  - 입력은 `1,1,FakeUnknown,,0,fake`(Params 빈 값)다.
  - 전에는 ExplicitWaitTime·ActiveResource·ReferenceBeforeDefinition 각각 검사 불가 1이었다.
  - 이제 ExplicitWaitTime은 0/0/0이고 나머지 둘은 그대로다.
- **수용 기준 5가 허용한 변경이다.**
  - 수용 기준 5는 바꿔야 하는 기대값이 있으면 전과 후와 이유를 보고서에 적으라고 한다. 보고서 "접점" 절에 셋이 다 있다.
  - 그 행에는 waitTime 키가 없다. 옛 기대값은 이번에 고친 T017 F1의 동작 자체였다.
  - 그 시험의 나머지 단정(관계 없음, `has_unchecked()`가 참, 자원·참조 검사 불가)은 바뀌지 않았다(diff).
- 다른 시험 파일의 기대값은 바뀌지 않았다.

## 결함

F1 [경미] `crates/hbs_plan/tests/checks.rs`의 `unknown_wait_time_presence_preserves_document_reading_reason`, 그리고 보고서의 수용 기준 3 근거.
- 어긴 요구: 수용 기준 3("그런 경우가 `hbs_doc`의 읽기에서 실제로 나오는지 확인한다. 나오는 경우를 시험으로 고정한다").
- 실패 방식
  - `Params::lookup("waitTime")`은 시험의 세 이유 밖에도 두 이유로 `Unresolved`를 낸다.
    - `SurroundingWhitespace`: ` waitTime=5`, `waitTime =5`처럼 키의 둘레에 공백이 있다
    - `EmptyParamPair`: `a=1;;b=2`, `a=1;`, `;`
  - 둘 다 지금 코드에서는 검사 불가 `DocumentInput(…)`로 바르게 나온다(탐침).
  - 하지만 이 둘만 "키 없음"으로 건너뛰게 바꾼 변이 M9, M10에서 `hbs_plan`의 시험이 모두 통과한다.
  - 그러면 분류 미확정 행의 ` waitTime=0`은 build 오류(문서 03 §3)일 수 있는 명시 0이다. 이것이 "검사할 수 없음"이 아니라 "대상 아님"으로 바뀌어도 시험이 알리지 않는다. `hbs_doc`이 키 둘레 공백의 판독을 바꿔도 같다.
  - 보고서는 "위 경우 모두 실제 판독에서 `Unresolved`가 나왔다"고만 적고, 나머지 두 이유가 나온다는 것은 적지 않았다.
- 경미로 본 이유
  - 코드는 `Unresolved`의 이유를 가리지 않고 그대로 넘긴다. 그래서 지금의 동작에는 영향이 없다.
  - 지시서의 예(Params 판독 불가, 대소문자 후보)는 시험에 있다.
- 1회차(T017)에 놓친 것: 같은 변이는 Wait 행에도 걸린다(M9는 분류 분기 앞에서 건너뛴다). T017에서도 Wait 행의 키 둘레 공백을 고정하는 시험은 없었다. 나는 T017 r1에서 이것을 보지 못했다.

## 관찰(결함 아님)

- 키가 있는지 정할 수 없는 분류 미확정 행의 항목은 `DocumentInput` 이유 하나만 가진다. 분류 이유는 그 항목에 없고 `plan.rows[].classification`에 있다. 보고서에 이 선택이 적혀 있고, 지시서는 두 이유가 구분되기만을 요구한다.
- 지금 명령 지식은 분류를 공급하지 않는다(T022 결정 4). 그래서 실제 문서에서는 거의 모든 행이 분류 미확정이다.
  - 이번 변경으로 waitTime 키가 없는 행의 항목은 사라진다.
  - 하지만 Params에 키와 무관한 깨진 쌍이나 빈 쌍(예: 끝의 `;`)이 있는 행마다 "waitTime 검사할 수 없음(판독 이유)"이 하나씩 남는다. `hbs_doc`의 셀 단위 판독과 지시서의 "같은 읽기" 제약의 결과다. 문서 02 §2 L43에 따르면 깨진 쌍은 그 자체로 오류다. 문제 목록 화면의 지시서에서 이 항목들을 어떻게 보일지 정할 때 참고할 사실이다.
- 접점 문서 14절 표의 `ExplicitWaitTime` 줄은 여전히 "Wait로 분류된 행의 명시 waitTime"이라고만 쓴다(T017부터 그랬다). 분류 미확정 행이 만드는 항목은 바로 아래 문단이 말한다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 hilbench의 판단**: 분류를 모르는 행에서 build 검사가 waitTime을 어떻게 다루는지, 키 둘레 공백·빈 쌍·대소문자 후보를 어떻게 읽는지(Q-43). 이 PC에 설치본이 없고 문서에 없다. 이 검사의 출처는 Studio다.
- **실제 창의 표시**: 화면이 아직 없다.
- **성능**: 행마다 `lookup`을 한 번 더 하지는 않는다. 같은 읽기를 앞으로 옮겼을 뿐이다. 따로 측정하지 않았다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\brief.md -ChangeBase 95341b492f2c0b609a7b7ca36734007c58b70608`이고, 시간은 05:16:40~05:19:15다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\brief.md; change-base=95341b492f2c0b609a7b7ca36734007c58b70608
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.38s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.46s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.57s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.51s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.67s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.15s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
