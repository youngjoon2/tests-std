# S2-N9c 보고
- rev: 14 | package: S2-N9c | status: done
- branch: pkg/S2-N9c | commit: 9eae9e577e2bae014f633e4e4b03c281cf1e4648 | gate: PASS (본문 2). 첫 실행 0ee8005는 gate FAIL(범위 밖 엔진 시험)

## 변경 요약

### 본문

- **커밋.**
  - `0ee8005fd3c9eab7899feeb8e7162dabc134543f` 하나를 base `7def0f3` 위에 더했다.
  - 작업 트리는 깨끗하다.
  - 바뀐 경로 9개는 모두 scope의 path 줄 안이다.
- **한 일.**
  - `crates/hbs_plan/src/kind.rs`: 새 종류 `PlanKind::AlwaysOnEvent`를 더했다. 철자는 `always-on-event`, 심각도는 error, 층은 `binding`이다. 데이터는 없고, 종류의 글을 함께 둔다.
  - `crates/hbs_plan/src/observe.rs`:
    - `Site::Watch`를 `WatchNever`와 `WatchAlways`로 나눴다. `observation`은 원천을 묶은 뒤, 시험을 묶기 전에 사건을 읽는 `WatchAlways`를 `always-on-event`로 거부한다. 범위는 원천 토큰이다.
    - 창의 판정 줄(`observer`)도 같은 차례로 사건의 `always`를 `always-on-event`(원천 토큰)로 거부한다. 거부한 줄에는 관측자가 없다.
    - `watch`는 스크립트의 `WatchMode`를 받는다. 관측 꼴과 자리를 와일드카드 없는 `match` 하나로 정한다.
  - `src/head.rs`: `WatchMode`를 `ObserveMode`로 바꾸던 곳을 `watch`로 옮겼다.
  - `src/message.rs`: `always_on_event(source)`를 더했다. `needs-window`와 같은 꼴이다.
  - `src/bind.rs`: `report`가 원천의 쓴 글로 이 종류의 글을 짓는다.
  - 시험 `tests/scenarios/binding/classes`:
    - `always_on_an_event_in_a_window_is_always_on_event`: 창의 세 자리(블록 자리, 동작 아래, `start` 아래)를 본다. 사건을 읽는 `always`는 거부되고 관측자가 없다. 같은 자리의 레벨 `always`와 사건 `never`는 묶인다.
    - `watch_always_on_an_event_is_always_on_event`: 사건을 읽는 `watch always`는 거부된다. 레벨 `watch always`와 사건 `watch never`는 묶인다.
    - `always_on_an_event_names_the_source_and_stands_in_a_group_too`: 그룹 안의 줄도 거부되고 그 `call` 줄은 `call-has-errors`를 받는다. 이 시험이 글의 근거 시험이다.
    - 이미 있던 `a_hold_on_an_event_is_hold_on_event`에는 무엇을 잡는지 적은 글을 더했다.
  - 시험 `tests/scenarios/binding/properties`:
    - `KINDS`를 67에서 68로 늘렸다.
    - 생성 줄 셋을 더했다: `watch always uart.line …`, `always uart.line …`, `expect uart.line … for 200 ms`.
    - 블록 하나를 더했다: 동작 아래의 창에 사건 `always`, 사건 `never`, 레벨 `always`를 둔다.
  - 시험 `tests/skeleton`: `ADDED`를 44에서 45로 늘렸다.
  - `docs/interfaces/hbs_plan.md`:
    - 1절의 상태 줄, 3절의 `Observer` 불변식, 4.4절, 4.10절의 6, 4.12절의 표, 4.13절의 머리를 고쳤다.
    - 13.6절 "S2-N9c가 닫은 것"을 새로 썼다. 표면, 본문, `for D`, 사례 파일, 시험, 글의 표, 크레이트 밖의 일을 담았다.
    - 15절에 101번을 더했다.
- **수용 기준.**
  - (1) 세 꼴마다 거부 사례와, 레벨의 같은 꼴이 묶이는 사례가 있다.
    - 창 안 `always`: `always_on_an_event_in_a_window_is_always_on_event`
    - `watch always`: `watch_always_on_an_event_is_always_on_event`
    - `for D`: 이미 있던 `a_hold_on_an_event_is_hold_on_event`. 사건은 `hold-on-event`를 받고, 레벨의 `expect … for 100 ms`는 관측자로 남는다.
  - (2) 핵심 gate는 FAIL이다. 범위 밖 시험 하나가 옛 답을 박아 두었다(요청 1).
- **변이 시험.** 실행했고 모두 잡혔다.

  | 변이 | 잡은 시험 |
  |---|---|
  | 창의 `always` 검사를 끈다 | 창 시험, 그룹 시험 |
  | `watch always` 검사를 끈다 | watch 시험, 그룹 시험 |
  | 규칙을 `never`에도 건다 | 창 시험 |
  | 규칙을 레벨에도 건다 | 창 시험 |
  | 규칙을 `watch never`에도 건다 | watch 시험, 이미 있던 `an_event_in_a_window_or_a_watch_and_a_level_anywhere_bind` |
  | 거부한 줄에 관측자를 남긴다 | 창 시험 |
  | 글에서 원천을 뺀다 | 그룹 시험 |

- **계획과 달라진 곳과 이유.**
  1. **`for D`는 바꾸지 않았다.** 사건의 `expect … for D`는 S2-N9a부터 `hold-on-event`이고, 레벨의 짝 사례도 이미 있다. `always … for`와 `never … for`는 스크립트의 `hold-not-allowed`가 잡는다. 그래서 새 종류는 `always`의 것 하나다.
  2. **검사 사례 파일(`fixtures/s2/checks/`)은 더하지 않았다.**
     - 4.13절의 머리에 따르면 등급 규칙은 사례 파일 없이 시험으로 쓴다.
     - 사례 표 `check_cases()`가 있는 `src/fixtures/checks.rs`는 범위 밖이다. path 줄 `src/*.rs`는 한 마디만 덮는다.
     - 기준 파일(검사 파일, `.plan`, `.diag`, `boot.messages`)은 바뀌지 않았다. 어느 기준 파일의 `always`도 레벨을 읽는다.
  3. **범위는 원천 토큰이고, 등급은 시험을 묶기 전에 본다.** `needs-window`, `wait-until-event`와 같은 꼴이다. 그래서 그 줄의 진단은 하나다(15절의 101).
  4. **완성은 고치지 않았다**(요청 3).
- **`#[non_exhaustive]`.** `PlanKind`는 `#[non_exhaustive]`가 아니다.
  - `crates/` 전체에서 `PlanKind`를 쓰는 곳은 `hbs_plan`뿐이다(`hbs_workspace`도 쓰지 않는다). 하류는 진단의 `kind` 글을 읽는다.
  - 그래서 변형을 하나 더해도 하류의 컴파일은 깨지지 않는다.
  - `hbs_cli` 시험은 gate 안에서 모두 통과했다.

## 수용 기준별 근거

위 "본문"의 "수용 기준"과 같다.

## 설계 결정과 이유

- **이름.** `hold-on-event`(사건에 건 `for D`)의 꼴을 따랐다.
- **심각도 error.** 결정 49절의 1이 "거부"라 했고, `hbs_engine.md` E9가 이 꼴을 계획의 오류로 적었다.
- **글.** 결정 37절의 꼴을 따랐다(`hbs_plan.md` 13.6절의 표, 근거 시험 `always_on_an_event_names_the_source_and_stands_in_a_group_too`). 주도 세션이 받아들일 때 본다.

| 종류 | 글 | 낱말이 온 곳 |
|---|---|---|
| `always-on-event` | `` `<원천>`은 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다. `` | "사건이다": `needs-window`의 꼴(설계 6.9절). "레벨에만 쓴다": 설계 6.5절("레벨 조건에만 쓴다")과 `wait-until-event`의 글. "구간 내내 참": 설계 6.6절의 `always C`. "사건은 순간이라 …": 결정 49절의 1 |

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N9c\scope.txt base=7def0f3358102290da4c1527bd7830823d884829; 9 changed path(s)
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 9 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] START scans
[gate] START dependencies
[gate] Selection: owners of changed files [hbs_plan]; crate entries [hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
test stage_two::streams::a_derived_reading_is_not_run_and_always_on_an_event_does_not_fit ... FAILED
thread 'stage_two::streams::a_derived_reading_is_not_run_and_always_on_an_event_does_not_fit' (42888) panicked at crates\hbs_engine\tests\stage_two\mod.rs:98:22:
the planner refuses the case: [Diagnostic { severity: Error, layer: Binding, kind: DiagnosticKind("always-on-event"), range: ByteRange { start: 86, end: 95 }, message: "...", data: None }] []
test result: FAILED. 192 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s
error: test failed, to rerun pass `-p hbs_engine --test hbs_engine`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

- 위 블록은 gate 출력을 줄인 것이다. 고친 것은 둘이다.
  - 진단의 `message`를 "..."로 바꿨다. 로그의 콘솔 인코딩 때문에 한글이 깨져 있었다. 원래 글은 위 표의 글이다.
  - 통과한 크레이트의 `test result` 줄을 뺐다. `hbs_plan` 172, `hbs_cli` 96과 52 등은 모두 ok였다.
- 전체 로그: `D:\hbstudio-wt\n3\target\s2n9c-gate.log`

## 계약과 다른 점, 남은 것

- 남은 것은 범위 밖 시험 하나와 `hbs_engine.md`의 글이다(요청 1, 2).
- 완성은 창 안 `always`와 `watch always`의 조건에서도 사건 읽기를 후보로 낸다(요청 3).

## 의존성과 lock 변경

없음

## 리드에게 요청

1. **gate FAIL의 원인.**
   - 위치: `crates/hbs_engine/tests/stage_two/streams.rs`의 `a_derived_reading_is_not_run_and_always_on_an_event_does_not_fit`(1407행부터), 그중 1439~1447행.
   - 지금: `expect_within("1 s", "always uart.line contains \"OK\"")`를 `runnable()`로 지어 `ContextMismatch { role: uart }`를 기대한다. 이제 계획기가 이 꼴을 거부하므로 `tests/stage_two/mod.rs` 98행에서 panic한다.
   - 바꿀 기대: `build_run(..).into_runnable()`이 `Err`이고, 그 진단은 `uart.line`의 범위(86..95)에 선 `always-on-event` 하나다.
   - 같은 시험의 나머지(파생 읽기 넷)는 그대로 둔다. 시험 이름과 글을 바꾼다.
   - 엔진의 E9 방어(`fit.rs`의 `misplaced_event`)를 계속 시험하려면 `build`를 거치지 않은 계획이 필요하다. 그런 계획은 `hbs_plan` 밖에서 지을 수 없다(계약 2절). 그래서 그 단언은 빼거나 계획기의 거부로 바꿔야 한다.
   - 그 밖의 `hbs_engine` 시험 192개는 통과했다.
2. **`hbs_engine.md`의 글.** 아래 줄은 "계획기가 사건의 `always`를 받는다"고 적고 있는데, 이제 사실이 아니다.
   - 16.27절의 16(921행)
   - 16.28절의 요청 2(930행)
   - 16.33절의 3(1030행), 그 시험 줄(1036행), 요청 1(1040행)

   3절 4번(138행)과 E9(578행)는 엔진의 방어로서 여전히 맞다. `src/fit.rs` 421행의 주석("The planner refuses each")은 이제 사실이 되었다.
3. **완성.** `complete`의 `condition`은 창 안 `always`와 `watch always`에서 `levels_only: false`라서 사건 읽기를 후보로 낸다. 그 후보를 고르면 언제나 `always-on-event`가 된다. 고치려면 완성 표(`src/fixtures/completion.rs`, 범위 밖)와 8절을 건드려야 해서 이 꾸러미에서는 고치지 않았다.
4. **받아들일 대상.** `hbs_plan.md` 13.6절의 글 표와 15절의 101번.

### 본문 2 (커밋 9eae9e5, gate PASS)

주도 세션이 에이전트의 마지막 메시지를 옮겼다.

S2-N9c 본문 2가 끝났습니다. 커밋은 `9eae9e577e2bae014f633e4e4b03c281cf1e4648`이고 핵심 gate는 PASS입니다. 다만 `report.md` 쓰기가 하네스에 막혀서(subagent는 보고 파일을 쓰지 않는다는 규칙) `D:\hbstudio-wt\coord\packages\S2-N9c\report.md`는 첫 실행의 글 그대로입니다. brief.md에 따라 넣을 내용을 아래에 둡니다. 주도 세션이 다음처럼 옮기면 됩니다.
- 머리 두 줄을 바꿉니다.
- "### 본문" 소절 뒤에 "### 본문 2"를 넣습니다.
- "gate 출력", "계약과 다른 점, 남은 것", "리드에게 요청"을 아래 글로 바꿉니다.
- "### 본문" 소절은 그대로 두되, 두 곳만 사실에 맞게 고칩니다.
  - 수용 기준 (2): "이 커밋의 gate는 FAIL이었다. 본문 2가 닫았다."
  - 달라진 곳 4: "본문 2가 고쳤다."

---
머리:
```
- rev: 14 | package: S2-N9c | status: done
- branch: pkg/S2-N9c | commit: 9eae9e577e2bae014f633e4e4b03c281cf1e4648 | gate: PASS
```

### 본문 2

- **커밋.**
  - `9eae9e577e2bae014f633e4e4b03c281cf1e4648` 하나를 `0ee8005` 위에 더했습니다. 보고한 커밋은 다시 쓰지 않았습니다.
  - 작업 트리는 깨끗합니다.
  - 이 행이 바꾼 경로는 8개이고, 모두 넓어진 scope의 path 줄 안입니다. base부터 세면 16개이고 gate가 모두 허가했습니다.

- **(1) 엔진 시험의 기대.**
  - `crates/hbs_engine/tests/stage_two/streams.rs`의 시험 이름을 바꿨습니다.
    - 옛 이름: `a_derived_reading_is_not_run_and_always_on_an_event_does_not_fit`
    - 새 이름: `a_derived_reading_is_not_run_and_always_on_an_event_is_refused_by_the_planner`
  - 사건의 `always` 부분(창 안 `always uart.line contains "OK"`)은 이제 계획기의 거부를 기대합니다.
    - 진단은 `(Error, Binding, "always-on-event", 86..95)` 하나뿐입니다. 범위는 사례 글에서 `always uart.line`의 자리로 셉니다.
    - `foreign_diagnostics()`가 비어 있습니다.
    - `into_runnable()`은 `Err`입니다.
  - 파생 읽기 넷은 그대로 두었습니다. 문서 주석도 맞췄습니다.
  - `tests/stage_two/mod.rs`에 `planned(texts, registry, dut) -> Plan`을 더했습니다. `build_run`의 답을 실행할 수 있는지와 상관없이 그대로 냅니다. `runnable`은 그 위에서 `into_runnable`을 부르고, panic 글은 전과 같습니다.
  - 근거:
    - 결정 49절 뒤의 S2-N9c 문단: "that test now expects the planner's refusal; the engine's E9 guard stays as written".
    - 엔진의 `ContextMismatch`를 계속 시험하려면 `build`를 거치지 않은 계획이 필요합니다. 그런 계획은 `hbs_plan` 밖에서 지을 수 없습니다(계약 2절). 그래서 그 단언은 계획기의 거부로 바꿨습니다.
    - `src/fit.rs`의 E9 방어는 건드리지 않았습니다.

- **(2) `hbs_engine.md`의 낡은 줄.** 3절 4번과 E9는 엔진의 방어라 그대로 두었습니다.
  - 16.27절의 16: 계획기가 그 줄을 `always-on-event`로 거부하므로, `build`를 거친 계획은 그 꼴을 들지 않는다고 적었습니다. 엔진의 답은 E9의 방어로 남습니다.
  - 16.28절의 요청 2:
    - 제목을 "계획기가 받던 사건 읽기의 `always`"로 바꿨습니다.
    - 본문을 그 행 때의 사실로 적었습니다.
    - 끝의 괄호에 결정 49절의 1이 준 답을 적었습니다.
  - 16.33절의 3: 그 꼴을 든 계획은 E9의 방어로 `ContextMismatch`이고, 그 행 때에는 계획기가 받았으며, 결정 49절의 1 뒤로는 `build`를 거친 계획이 그 꼴을 들지 않는다고 적었습니다. 근거 열에 결정 49절의 1을 더했습니다.
  - 16.33절의 시험 줄: 새 이름과 새 기대를 적었습니다.
  - 16.33절의 요청 1: 그 행 때의 사실로 적고, 답한 괄호를 더했습니다.

- **(3) 완성.**
  - `src/complete.rs`: `condition`의 둘째 인자를 "레벨만"(`levels_only`)으로 바꿨습니다. 줄 머리의 낱말마다 이렇게 냅니다.

    | 줄 머리 | 내는 읽기 |
    |---|---|
    | `expect`, `let` | 창 밖이면 레벨만 |
    | `always` | 언제나 레벨만 |
    | `never` | 사건도 |
    | `wait until` | 레벨만 |
    | `watch` | 다음 낱말이 `always`면 레벨만, 아니면 사건도 |

    - 쓰는 곳이 없어진 `CONDITION_HEADS`를 지웠습니다.
    - `complete`의 문서 주석을 맞췄습니다.
  - 완성 표 `src/fixtures/completion.rs`에 경우 `levels_in_an_always_of_a_window`를 더했습니다.
    - 프로필은 `ecu_a`입니다.
    - 사례 글은 `uses supply main / test Always / main.on / within 1 s / always main.`입니다.
    - 답은 레벨 넷 `voltage`, `current`, `setpoint`, `output`입니다.
  - 시험:
    - `completion_table::an_always_in_a_window_offers_the_levels_only`는 새 경우를 선언과 대 봅니다.
      - 답이 `supply@1`의 레벨 차례 그대로입니다.
      - 타입의 사건은 그룹 `protection`의 `trip` 하나입니다.
      - `ecu_a`의 `main`은 `needs`에 `protection`을 듭니다. 그래서 사건을 냈다면 `trip`이 끼었을 자리입니다.
    - `binding::completion::a_condition_offers_the_readings_its_line_may_read`는 조건 줄 여덟을 봅니다.
      - 사건도 내는 줄: 창 안의 `expect`, `never`, `let`과 `watch never`.
      - 레벨만 내는 줄: 창 안의 `always`, `watch always`, 창 밖의 `expect`, `wait until`.
    - 이미 있던 `every_case_of_the_hand_table_is_what_complete_gives`가 새 경우도 돕니다.
  - `hbs_plan.md`:
    - 1절의 상태 줄.
    - 8절: 첫 항목을 고치고, 새 항목 "조건의 읽기"를 더하고, 기준 표 항목에 새 경우를 적었습니다.
    - 13.6절: "글"에 받아들여졌음을 적고, "이 크레이트 밖"을 사실로 고치고, "완성"을 새로 썼습니다.
    - 15절: 머리를 "101과 102"로 고치고 102를 더했습니다.

- **수용 기준.**
  - (1)은 본문 그대로입니다.
  - (2) 핵심 gate는 PASS입니다.

- **변이 시험.**
  - 모두 잡혔습니다. 도구, 백업, 로그는 `D:\hbstudio-wt\n3\target\s2n9c-mut\`에 있습니다.
  - 원본은 `cmp`로 바이트가 같음을 확인했습니다.

  | 변이 | 잡은 시험 |
  |---|---|
  | M1 `always`가 사건도 낸다 | `a_condition_offers_the_readings_its_line_may_read`, `every_case_of_the_hand_table_is_what_complete_gives` |
  | M2 `watch always`가 사건도 낸다 | `a_condition_offers_…` |
  | M3 `never`가 레벨만 낸다 | `a_condition_offers_…` |
  | M4 `watch never`가 레벨만 낸다 | `a_condition_offers_…` |
  | M5 `always`를 창으로 정한다(`!in_window`) | 위 두 시험 |
  | M6 계획기가 창 안 사건 `always`를 거부하지 않는다(`observe.rs`) | 엔진 `…_is_refused_by_the_planner` |
  | M7 진단을 원천 토큰이 아니라 줄 전체에 둔다 | 엔진 `…_is_refused_by_the_planner`(79..109 대 86..95) |

- **gate를 두 번 돌린 까닭.**
  - 첫 gate는 FAIL이었고, 엔진 시험이 M7의 답(79..109)을 보였습니다.
  - 원인: 변이를 되돌릴 때 `Copy-Item`이 백업의 옛 수정 시각까지 옮겼습니다. 그래서 cargo가 변이로 지은 `hbs_plan`을 다시 짓지 않았습니다.
  - 소스는 바이트로 원본과 같았습니다.
  - 두 파일의 시각만 새로 하고 다시 돌리니 PASS였고, 그 트리 그대로 커밋했습니다.
  - 로그: `target\s2n9c-b2-gate.log`(FAIL), `target\s2n9c-b2-gate2.log`(PASS).

- **계획과 달라진 곳과 이유.**
  1. **창 밖의 `always`도 레벨만 냅니다**(15절의 102).
     - 결정은 창 안의 `always`만 적었습니다.
     - 이전에는 창 밖의 `always`와 `never`도 창의 줄로 보아 사건을 냈습니다.
     - 창 밖의 `always`는 자리만으로 `always-needs-window`입니다. 창 안에 옮기면 그 사건은 언제나 `always-on-event`입니다. 그래서 자리가 아니라 줄의 키워드로 정했습니다.
     - 창 밖의 `never`와, `watch` 뒤의 낱말이 `always`가 아닌 줄은 바뀌지 않았습니다.
  2. **새 경우는 프로필 `ecu_a`로 썼습니다.**
     - `levels_in_a_condition`과 같은 꼴입니다. `trip`이 후보가 될 수 있는 자리라 경우가 구별됩니다.
     - `hbs_workspace`의 표 시험은 프로필 없는 경우만 돌아서 이 경우는 들지 않습니다. `hbs_view_source`는 경우를 이름으로 찾습니다.
  3. **하네스에 `planned`를 더했습니다.** `runnable`의 동작은 같습니다.

- **`#[non_exhaustive]`.** 이 행은 공개 표면을 바꾸지 않았습니다.

---
#### gate 출력
아래는 `[gate]` 줄과 `test result` 줄만 뽑은 것이고, 줄마다 원문 그대로입니다. 전체 로그는 `D:\hbstudio-wt\n3\target\s2n9c-b2-gate2.log`에 있습니다.
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N9c\scope.txt base=7def0f3358102290da4c1527bd7830823d884829; 16 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 16 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 328 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 609 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1482 files outside legacy/ (1480 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 21 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_engine, hbs_plan]; crate entries [hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 934 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 378 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 193 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 174 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 계약과 다른 점, 남은 것
- 본문이 남긴 셋(범위 밖 엔진 시험, `hbs_engine.md`의 낡은 줄, 완성)은 본문 2가 닫았습니다.
- `hbs_engine/src/fit.rs` 421행의 주석("The planner refuses each")은 이제 사실이라 고칠 것이 없습니다.
- G 차선의 완성 시험(`hbs_workspace`, `hbs_view_source`, `hbstudio`)은 이 N worktree에서 짓지 않았습니다. 표에 경우 하나가 더해졌을 뿐이라 영향이 없다고 봅니다. 확인은 전체 gate에서만 됩니다.

#### 의존성과 lock 변경
없음

#### 리드에게 요청
1. 다음을 받아들일지 정해 주십시오.
   - `hbs_plan.md` 15절의 102. 특히 창 밖의 `always`도 레벨만 낸다는 것.
   - 8절의 "조건의 읽기".
   - 13.6절의 "이 크레이트 밖"과 "완성".
   - `hbs_engine.md` 16.27절의 16, 16.28절의 요청 2, 16.33절의 3과 그 시험 줄과 요청 1의 새 글.
2. 전체 gate에서 G 차선의 완성 표 시험을 확인해 주십시오.
   - `hbs_workspace` `analysis::complete`
   - `hbs_view_source`의 fixture 시험
   - `hbstudio` `the_completion_case_runs_through_the_assembly`
3. 본문의 요청 4(13.6절의 글 표, 15절의 101): 글은 결정 49절 뒤의 S2-N9c 문단이 받아들였습니다. 101의 나머지 읽기는 확인만 남았습니다.
4. `report.md`에 위 내용을 반영해 주십시오. 이 에이전트는 파일 쓰기가 막혔습니다.
