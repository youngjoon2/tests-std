# S2-N9a 보고
- rev: 14 | package: S2-N9a | status: done
- branch: pkg/S2-N9a | commit: 0b033dad00880b9eb97dcc990de5b857bda4933b | gate: PASS

## 변경 요약

### S2-N9a

- 커밋: `0b033dad00880b9eb97dcc990de5b857bda4933b` (`S2-N9a: 물결 3a, hbs_plan 1부 (결합: 노드, 펼침, 값, 역할과 슬롯, import의 닫힘, 완성)`).
  - 33개 경로가 바뀌었고 모두 범위 파일의 `path` 줄 안이다: `crates/hbs_plan/src/*.rs`, `crates/hbs_plan/tests/**`, `docs/interfaces/hbs_plan.md`.
  - fixture와 자료 파일(`src/fixtures/**`, `fixtures/`)은 고치지 않았다. 작업 트리는 깨끗하다.

**한 일**

1. **결합의 본문(계약 25, `hbs_plan.md` 4.10절).** 1단계 결합을 넓힌 IR 위에서 계약 25의 결합으로 다시 썼다.
   - 새 모듈:
     - `bind.rs`: 파일, 줄 번호, 이름의 범위, 슬롯, `step` 번호, 줄마다의 노드.
     - `head.rs`: 테스트 머리, `duts`·`needs`와 건너뜀, 파일 범위.
     - `expand.rs`: `import`와 이름 공간, `call`의 풀이와 펼침.
   - 다시 쓴 모듈:
     - `build.rs`: `build`는 `build_run(&[input])`이다.
     - `roles.rs`: `safe_for`, `effect_of`.
     - `action.rs`: 동작, `start`, 인자, 기본값, 범위, 한계.
     - `observe.rs`: 원천, 등급 규칙, 시험, 창.
     - `value.rs`: 모든 값 꼴, `$dut.`, `$name`.
   - 노드가 되는 줄:
     - 동작(인자 줄, 창 여럿), `call`(펼친 줄, 역할·값 매개변수, 창), `start`·`stop`·`attach`.
     - 블록 자리의 창, `wait`, `wait until`, 창 밖의 `expect`, `let`(창 안과 밖).
     - `repeat`, `for each`(`in` 줄 포함), `step`, 파일 `setup`·`teardown`, 머리의 `watch`.
   - 값: 수, 양, 낱말, `0x`·`0b` 수, `"…"`·`'…'` 글, 바이트, 단위, 허용 오차(`Near`, `hbs_schema::Tolerance`), `$dut.`(실행의 프로필과 목록의 프로필), `$name`(`param`, 반복 변수, `let`), 선언된 기본값(`PlanValue::Default`).
   - 결합의 진단:
     - 4.12절의 표 가운데 정적 검사(4.13절)를 뺀 것을 낸다.
     - 결합의 `always-needs-window`, `empty-window`, `not-in-this-stage`를 없앴다(결정 29절의 4).
     - `not-supported-yet`은 코드 명령(조건과 `let`의 원천 `call …`)에만 남는다.
     - `stimulus_unconfirmed` 깃발(3.6절)은 노드의 일부라서 세운다. 그 경고와 `left-held`는 S2-N9b의 몫이다(결정 29절의 5).
2. **`close_imports`(7절).** 각본 읽기로 지은 닫힘이다. 파일마다 한 번 읽고, 순환은 서로 가리키는 파일들이며, `MAX_CLOSURE_FILES`에서 자른 자리를 `limit()`이 말한다.
3. **`complete`(8절).** `completion_cases()`의 아홉 경우와 같다. 표 밖의 자리(`call`, `uses`, `start`, 창 안의 읽기, 그룹의 역할 매개변수)와 `COMPLETION_ITEMS_MAX`의 자름도 낸다.
4. **골격을 없앴다.**
   - `build`(프로필·파일 없는 입력), `build_run`, `close_imports`, `complete`의 골격.
   - `PlanKind::NotInThisStage`, `ImportTarget::NotInThisStage`, `CandidateKind::NotInThisStage`.
   - `NotInThisStage`는 `preflight.rs`(S2-N9b)에만 남는다.
5. **문서(`hbs_plan.md`, 결정 17절).**
   - 고친 곳: 상태 줄, 2절의 표면 표지, 3.4·3.5절, 4절 머리, 4.1~4.6절, 4.10절(정한 읽기 12~24를 더함), 4.12절의 표, 7·8·9·11·12.1·13.3절.
   - 새로 쓴 곳: 13.4절, 15절의 44~67행.
   - 4.13절(행 h2가 S2-C3 가지에서 다시 쓴 곳)과 그 바로 앞의 문단은 고치지 않았다.
6. **새 시험.** `tests/scenarios/binding/`의 모듈 아홉(`scenarios`, `expansion`, `values`, `classes`, `duts`, `runs`, `closure`, `completion`, `properties`)과 도움 모듈 `support`, 시험 51개다. 13.4절에 목록이 있다.
7. **고친 시험(넘김).** 시험마다의 근거는 "수용 기준별 근거"의 끝에 있다.

**계획과 달라진 곳과 이유**

1. **새 시험 대상 파일을 두지 못했다.**
   - 지시는 `tests/` 바로 아래의 새 `.rs`였지만 gate가 거절했다: `[gate]   hbs_plan has 2 integration test targets (binding, hbs_plan); the artifact policy allows 1 per crate`.
   - 그래서 새 시험은 기존 모듈 `tests/scenarios/`의 하위 모듈 `binding`이다. `tests/scenarios/mod.rs`에는 `mod binding;` 한 줄과 문서 주석만 더했다.
   - `tests/hbs_plan.rs`는 고치지 않았으므로 S2-C3 가지(`mod checks;`)와 같은 줄을 고치지 않는다.
2. **`effective_period`, `needs-hold`, `order-on-word`를 내지 않는다**(4.10절의 24, 15절의 44). 셋 다 1단계 시험이나 하류 시험이 박아 둔 답을 바꾼다(계획 W-1, 지시의 "그 밖의 1단계 시험은 고치지 않는다").
   - `effective_period`: 1단계 계획 fixture(`plan_pass()` 등, 실효 주기 없음)와 그것을 견주는 `tests/scenarios`. 그 짝(행 h2의 `plan_<id>_s2()`)은 이 base에 없다. 문서 12.2절과 행 h2의 4.13.4·4.13.6절이 옛 fixture를 물러나게 하는 일을 S2-N9b에 둔다.
   - `needs-hold`: 같은 1단계 fixture(`pass.hbt` 9행 등)와 `tests/cases`.
   - `order-on-word`: 이것을 내자 `hbs_engine` `tests/compare`의 `integers_and_truth_values_are_judged_by_their_value`만 실패했다. 그 시험은 `expect main.enabled < true`와 `in false .. true`가 든 계획을 돌린다(범위 밖 크레이트). 그래서 뺐다.
   - 그래서 2단계 시나리오 fixture와의 비교는 정적 검사의 것을 뺀 비교다: 관측자의 `effective_period`, `left-held`, `stimulus-unconfirmed`.
   - `render`의 비교도 `.plan` 글에서 ` effective <주기>`와 그 두 종류의 진단 줄을 뺀 글과 한다. 뺀 것이 그 셋뿐이라는 시험이 따로 있다.
3. **`tests/skeleton`의 파일 목록에 `fixtures/checks.rs`를 넣지 못했다**(결정 31절의 7). 그 파일이 이 base에 없어 `include_str!`가 컴파일되지 않는다. S2-C3을 병합할 때 한 줄을 더하면 된다(그 파일에 표식은 없다).
4. **프로필 없는 결합에서 위치를 모르는 역할**(4.10절의 18).
   - 위치를 프로필이 골라야 하고 기본값이 없는 타입(`relay`)은 프로필 없이는 안전 상태를 모른다. 그런데 `RoleSafe`에 "모름"이 없다.
   - 그래서 그 역할의 줄은 타입에 묶고 `PlanRole`은 내지 않았다. 거짓 값을 넣지 않으려는 것이다. 그 계획은 프로필이 없어 돌지 않는다.
5. **벤더 동작은 `unresolved`**(범위 `VENDOR.VERB`). 레지스트리가 벤더 동작을 선언하지 않는다(OD-44 (c), 행 h2의 4.13.5).
6. **코드 명령.** 계약 26의 `CommandKind`에 코드 명령이 없다. 그래서 남는 `not-supported-yet`은 조건과 `let`의 원천 `call …`이다. `call` 줄이 멤버 명령을 이름 지으면 `unresolved`다.
7. **완성.** 줄 머리의 키워드와 `$name` 후보는 내지 않는다. 목록과 차례가 정해지지 않았다(결정 29절의 7). 그 밖의 자리의 차례는 15절의 62~67이다.
8. **그 밖의 읽기**(15절의 47~61):
   - `call-has-errors`와 `range-exceeded`의 줄은 노드가 남는다.
   - 한 그룹의 같은 진단은 펼침이 여럿이어도 한 번이다(여럿의 집합으로).
   - 입력이 답을 주지 않은 `import` 줄은 `import-missing`이다.
   - 닫힘이 자른 줄과 그 뒤의 줄은 상한을 적은 `ImportTarget::Unreadable`이다.
   - `files`가 빈 입력은 아무것도 없는 계획이다.
   - `source-mismatch`인 파일은 아무것도 묶지 않는다.
   - 안전 위치 낱말은 그 줄이 묶는 역할만 본다(행 h2의 4.13.1).
   - 파일 `teardown`의 이름은 그 안에서만 보인다.

**주도 세션에 넘길 요청**

1. **S2-N9b에 넘길 셋.** `effective_period`, `needs-hold`, `order-on-word`(4.10절의 24)다. `order-on-word`는 `hbs_engine` `tests/compare`의 사례를 바꿔야 하므로, S2-N9b의 범위에 그 시험을 넣거나 S2-N14가 먼저 바꿔야 한다.
2. **S2-C3 병합 때 한 줄.** `tests/skeleton/mod.rs`의 `without` 목록에 `("fixtures/checks.rs", include_str!("../../src/fixtures/checks.rs"))`를 더한다(결정 31절의 7).
3. **위치를 모르는 역할.** 프로필 없는 계획에서 위치를 모르는 역할(4.10절의 18)에 대해, `RoleSafe`에 "모름" 갈래를 둘지 지금의 읽기(`PlanRole` 없음)를 받을지 정해 달라.
4. **완성의 차례.** 줄 머리 키워드(결정 29절의 7)와 `$name` 후보(`CandidateKind::Reference`)의 차례를 정해 달라. 정해지면 `completion_cases()`에 경우를 더한다.
5. **4.12절의 한 문단.** "두 크레이트의 같은 철자" 문단은 4.13절에 붙어 있어 고치지 않았다(미래형이 남았다). 병합 뒤 S2-N9b나 단계 끝 문서 손질에서 과거형으로 바꿔 달라. 4.4절과 4.12절의 표는 이미 새 답이다.
6. **행 h2 파일과의 대조**(커밋하지 않은 임시 시험).
   - 대상: 행 h2의 검사 파일(S2-C3 가지 `75c8efa`의 `fixtures/s2/checks/`) 가운데 `ecu_a`로 짓는 58개와 오류 말뭉치 `boot.hbt`, `cycle.hbt`.
   - 결과: 이 `build`로 지어 `.diag`와 견주니 결합의 진단은 모두 같다. 다른 것은 S2-N9b의 검사뿐이다: `energize-unset`, `left-held`, `order-on-word`, `start-duplicate`, `stimulus-unconfirmed`, `window-too-short`, `needs-hold`.
   - 그 대조에서 하나를 고쳤다: `uses relay main`(타입이 틀린 줄)이 `safe-word-missing`을 더 내던 것.
   - 그래서 S2-C3 `tests/checks`의 `the_stage_one_binding_already_gives_the_findings_of_its_kinds`도 병합 뒤 통과할 것으로 본다. 다만 `check_roles`·`check_order` 프로필이 필요한 파일은 보지 못했다.
7. **S2-N14.** `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`를 컴파일 때 단언해야 한다(결정 31절의 9). 이 꾸러미는 그 읽기의 문서(4.10절의 12)와 시험(`binding::expansion`의 `loops_nest_to_max_loop_depth_counted_across_calls`)을 두었다.

## 수용 기준별 근거

1. **4.6의 1 — `binding::scenarios`.** 시나리오 열 개(`pair`는 `build_run`)가 해석한 스크립트와 손으로 지은 스크립트 둘 다로 `plan_<id>()`와 같고, `render`가 `.plan` 글과 같다. 정적 검사의 것을 뺀 비교다(달라진 곳 2).
2. **4.6의 2 — `binding::expansion`, `binding::closure`.**
   - `boot`와 `s3_cycle`의 펼친 줄마다 단계 참조의 `input`·`line`이 그룹 파일의 것이고 `path`가 호출 자리의 것이다.
   - 한 테스트에서 같은 그룹을 두 번 부르면 단계 참조가 다르다.
   - 각자의 종류: `group-recursion`, `import-cycle`(두 파일 모두), `group-duplicate`, `import-missing`·`import-case`·`import-path`·`import-unreadable`.
   - `binding::closure`는 각본 읽기로 대소문자 어긋남을 본다.
3. **4.6의 4, 5 — `binding::classes`, `binding::values`, `binding::duts`.**
   - 등급 규칙마다 사례: `needs-window`, `occurs-needs-event`, `wait-until-event`, `hold-on-event`. `needs-hold`와 `order-on-word`는 달라진 곳 2다.
   - `binding::values`: `cycle.hbt`의 `dut-value-missing`이 `ecu_b`를 이름 짓는다.
   - `binding::duts`: `NotApplicable`로 건너뛴 테스트는 노드도, 실행의 프로필에 대한 진단도 없다. `boot`가 `ecu_a`와 `ecu_b` 모두에서 진단 없이 돈다.
4. **4.6의 6, 8 — `binding::properties`.**
   - 전체 문법의 줄 79개와 블록 6개로 지은 파일 384개를 본다.
   - panic이 없고, 두 번 지어도 다시 읽은 바이트로 지어도 같은 계획이다.
   - 스크립트 진단을 그대로 옮기고, 범위 차례이고, 종류마다 그 심각도다.
   - 오류가 없을 때만 돌 수 있고, 모든 부분이 그 줄에 있으며, 묶이지 않은 부분이 있는 줄에 부분이 없다.
   - 줄마다 혼자일 때와 테스트 안에 있을 때를 함께 본다. 생성기가 호출, 반복, 창, 슬롯, 돌 수 있는 계획, 거절된 줄에 닿는다는 시험도 있다.
5. **`listed_profiles`, `close_imports`, `complete`.**
   - `tests/skeleton`: `listed_profiles`, `close_imports`, `complete`.
   - `binding::closure`: 순환, 상한, 답마다의 대상.
   - `binding::completion`: `completion_cases()`의 모든 경우가 같고, 표 밖의 자리와 자름도 본다.
6. **하류와 gate.** `hbs_engine`과 `hbs_cli`의 시험이 gate의 tests 단계에서 통과했다(아래 gate 출력).

**고친 시험과 근거**

- `tests/kind`: `KINDS`에서 `always-needs-window`와 `empty-window`를 뺐다(결정 29절의 4, 지시의 "넘김").
- `tests/cases`:
  - `always_needs_window`와 `empty_window`는 결합의 진단이 없다(지시의 "넘김").
  - 계획 W-2 (a)("the answer stays until the wave package implements the form")에 따라 뒤 계약의 꼴을 박아 둔 사례를 새 답으로 옮겼다.
    - `not_supported_yet`은 코드 명령의 사례가 되었다. 옛 글은 새 사례 `file_scope_and_windows_of_contract_25`가 되었다: 이제 묶이고 `aux`의 `role-unknown`만 남는다.
    - `later_forms_are_not_supported_yet_by_the_binding`은 `later_forms_are_bound_by_contract_25`가 되었다: 벤더 동작의 `unresolved`, 허용 오차 인자의 `value-type`, `repeat` 노드.
    - `value_types`의 문자열은 이제 묶인다.
  - 스크립트 진단을 보는 사례의 이름 목록(`only_the_cases_that_break_a_rule_of_the_script_have_script_findings`)을 새 이름에 맞췄다.
- `tests/handover`: 계획 W-4의 넘김 시험이다. 이제 코드 명령만 `not-supported-yet`이고 나머지는 결합의 진단을 받는다는 시험이 되었다. 9행 `needs can`은 `tags more`가 되었다: `board_a`에 기능 `can`이 없어 테스트 전체가 건너뛰어진다.
- `tests/safe_forms`: 계약 24의 안전 꼴(위치, `none`, 쪽에 따른 효과)을 `not-supported-yet`으로 박아 둔 넘김 시험이었다. 이제 묶인다는 시험이다(결정 28절, 지시의 "새 멤버").
- `tests/properties`: `KEEPS_THE_PART`에서 `empty-window`를 뺐다. 생성기의 `repeat 3`과 블록 자리의 `within`이 이제 노드가 되므로 그 둘을 받는다. 다른 속성은 그대로다.
- `tests/skeleton`: 골격 시험(행 h1)을 본문 시험으로 바꿨다(프로필 없는 결합, 파일 없는 입력, `build_run`, `close_imports`, `complete`). `ADDED`에서 `not-in-this-stage`를 뺐고, 표식을 찾는 파일 목록을 새 파일에 맞췄다(달라진 곳 3).
- `tests/completion_table`: 없앤 갈래 `CandidateKind::NotInThisStage`에 대한 단언 한 줄을 뺐다.
- 그 밖의 1단계 시험은 고치지 않았고 그대로 통과한다: `tests/scenarios`(기존 사례), `tests/nodes`, `tests/runnable`, `tests/plan_texts`, `tests/stage2_fixtures`.

## 설계 결정과 이유

- **입력마다 하나의 결합기.** `build`는 `build_run(&[input])`이다. 결합기(`Binder`)를 입력마다 돌리고 실행 수준에서 모은다. 그래서 파일 번호, 슬롯 번호, 역할의 합집합, 공유 파일의 진단(한 번)이 한 곳에서 정해진다.
- **진단의 자리.** 결합기의 진단은 입력 파일 번호와 함께 쌓이고, 모을 때 계획의 파일 번호로 바뀐다. 펼침마다 진단을 따로 떼어(`Findings::split_off`) 그 펼침이 계획을 멈추는지(`call-has-errors`) 본다. 같은 그룹의 앞선 펼침이 낸 것은 여럿의 집합으로 뺀다.
- **이름.** 이름은 한 벡터의 꼬리로 쌓고, 테스트·그룹·반복이 끝나면 자른다. 그룹은 바닥을 올려 바깥 이름을 가린다. 값 매개변수는 부르는 쪽의 `PlanValue`와 `Known`(하나, 반복의 값들, 모름)을 지닌다. 그래서 반복의 값마다 그 값의 자리에서 한계, 범위, 시간을 본다.
- **크기.** `MAX_PLAN_NODES`는 묶은 줄 수로 센다. 노드가 생기지 않는 줄도 일이므로 펼침의 일이 입력의 크기에 묶인다.
- **lint.** `#[expect]`는 하나(`call_arguments`의 `type_complexity`)이고 이유를 달았다. `Box<RoleSafe>`는 clippy의 `large_enum_variant` 때문이다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N9a\scope.txt base=c6f5515777771fb76f6a396486662eb8555c09e3; 33 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 33 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 297 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 391 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1168 files outside legacy/ (1166 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 115 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_plan]; crate entries [hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 628 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 226 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 결과 줄(통과 수만): hbs_plan 112 + 4, hbs_engine 76 + 7(doc), hbs_cli 88 + 49 + 1. 실패 0, 무시 0.

## 계약과 다른 점, 남은 것

- 위 "계획과 달라진 곳" 1~8이다. 문서 15절의 44~67에 근거와 함께 적었다.
- 남은 것: 정적 검사와 사전 점검(S2-N9b), 4.10절의 24가 넘긴 셋, 완성의 줄 머리 키워드와 `$name`(요청 4).
- 확인하지 못한 것: G 크레이트(`hbs_view_source`, `hbstudio`)는 빌드하지 않았다. 둘은 `hbs_plan`을 의존한다. 없앤 세 갈래를 쓰는 곳은 저장소의 크레이트에서 찾지 못했다. 전체 gate는 주도 세션의 몫이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

위 "주도 세션에 넘길 요청" 1~7.
