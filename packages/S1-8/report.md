# S1-8 보고
- rev: 14 | package: S1-8 | status: done
- branch: pkg/S1-8 | commit: bce5121cf7d256eec99c34184632de8473d41653 | gate: PASS

## 변경 요약

커밋은 둘이다: `d7025c2`(본문과 시험), `bce5121`(넓은 프로필 시험 하나). worktree D:\hbstudio-wt\n1, 작업 트리는 깨끗하다.

- `crates/hbs_plan/src/build.rs`: `build`의 본문이다. 다음을 다룬다.
  - 파일 깊이의 줄: 테스트, 파일 범위 `setup`·`teardown`
  - 테스트의 세 구획: `setup`, 본문, `teardown`
  - 구획의 줄: 동작, `wait`, 창 밖 `expect`, 창 밖 `always`, 동작 아래가 아닌 `within`
  - 단계 참조: 줄 번호를 `LineId`로 찾는다.
  - 진단의 병합: 스크립트 진단과 결합 진단을 범위 시작으로 안정 정렬한다.
- `src/roles.rs`: `uses` 줄을 `PlanRole`로 묶는다. 프로필의 역할과 타입 이름, 레지스트리의 맨 이름 찾기, `needs` 그룹, 안전 상태 낮춤을 본다.
- `src/action.rs`: 동작 줄을 `Invoke`로 묶는다. 역할, 동작, 맨 앞 값, 이름으로 묶는 인자, 빠진 필수 인자, 한계 판단, `requires_fresh` 필드의 묶음을 본다.
- `src/observe.rs`: 동작 아래의 창과 판정 줄, 조건을 `Observation`으로 바꾸는 일을 한다. 읽기, 필드, 폴 주기, 필드 타입에 묶은 판정 꼴을 담는다.
- `src/value.rs`: 쓴 값을 선언 타입(양, 정수, 참거짓, 열거)에 묶고, 시간을 ns로 바꾼다.
- `src/kind.rs`: `PlanKind::NotInThisStage`와 `stage_stub`을 없앴다. 종류별 심각도(6절 표), 한국어 문장, 진단을 모으는 `Findings`를 두었다. `unresolved`와 `type-ambiguous`의 문장은 고정 문구 "풀리지 않음"으로 시작한다.
- `src/plan.rs`: `Plan::stub`을 없애고 `pub(crate) Plan::new`를 두었다. `Plan::assemble`(기능 `fixtures`)은 시그니처와 뜻을 지키고 `new`에 맡긴다. 단위 시험은 `new`로 짓는다.
- `src/lib.rs`: 모듈 목록과 크레이트 설명을 고쳤다.
- 시험:
  - `tests/skeleton/`을 지우고 `tests/scenarios/`, `tests/cases/`, `tests/properties/`를 더했다.
  - `tests/kind/`의 표에서 갈래를 빼서 26개로 두고 심각도 표를 더했다.
  - `tests/support/`에 글에서 계획을 짓는 도우미를 더했다.

## 수용 기준별 근거

1. 계약 11절의 항목이 모두 시험으로 닫혀 있다.
   - 시나리오마다 `build(문서, hbs_script::parse(문서), digest_<id>(), registry_std(), DUT) == plan_<id>()`이다. 아홉 시나리오를 돌리고, `foreign_setpoint`는 `dut_board_a_foreign()`으로 짓는다.
     - 시험: `scenarios::every_scenario_builds_its_plan_fixture_from_the_parsed_script`
     - 손으로 지은 `script_<id>()`로도 같다: `scenarios::the_hand_built_script_of_each_scenario_gives_the_same_plan`
   - 결정성: `scenarios::the_same_input_gives_the_same_plan`이 한 입력으로 두 번 짓고, 같은 바이트를 다시 읽고 선언을 다시 지어 한 번 더 짓는다. 속성 시험도 파일마다 두 번 지어 견준다.
   - `limit_static`: `scenarios::limit_static_has_its_note_on_20v_keeps_the_set_and_does_not_run`이 다음을 본다.
     - 범위 `95..98`과 `LimitNote { rail.vbat.max, voltage, 16 V, 20 V, arg:voltage }`
     - `set` 노드가 남는다.
     - `into_runnable`이 `Err`다.
   - `registry_two_majors()`로 지으면 `uses` 줄이 `type-ambiguous`(심각도 unresolved)다: `scenarios::two_majors_of_supply_make_the_uses_line_ambiguous`
   - `dut_no_feeds()`로 지으면 `on` 줄이 `setpoint`의 두 필드로 `limit-unbound`다: `scenarios::a_profile_without_feeds_leaves_the_limits_of_set_and_the_precondition_of_on_unbound`
   - 6절의 종류마다 사례가 하나 이상 있다.
     - `cases::every_case_gives_its_findings_its_parts_and_its_verdict_on_running`이 사례마다 결합 진단(종류, 심각도, 층, 범위, 데이터)을 순서대로 견준다. 부분이 남는 줄(4.7절)과 돌 수 있는지도 견준다.
     - `cases::every_kind_of_section_6_has_a_case`가 26개 종류가 모두 사례에 있는지 본다.
   - `tests/skeleton/`은 동작 시험으로 바뀌었고, `tests/kind/`의 표에서 갈래가 빠졌다.
   - 속성 시험은 `ProptestConfig { failure_persistence: None, cases: 512, .. }`로 돈다: `properties::every_generated_file_keeps_the_properties`
     - 생성기가 창의 관측, 돌 수 있는 계획, 한계 진단이 남긴 노드, 노드 없는 줄에 실제로 닿는지는 `properties::the_generated_files_reach_bound_windows_runnable_plans_and_refused_lines`가 고정 씨앗으로 본다.
     - 3만 건으로 한 번 손으로 돌려 통과했다. 커밋한 값은 512다.
   - `src/fixtures/`, `fixtures/`, `docs/interfaces/`는 고치지 않았다.
2. `crates/hbs_plan`에는 `NotInThisStage`가 하나도 없다(찾은 결과 0건).
3. 핵심 gate가 PASS다. 범위 파일의 `crate hbs_engine` 시험도 함께 돌았다(아래 출력).
4. 결정을 지킨다.
   - 9절 52: 계획은 DUT 프로필도 한계도 담지 않고 쓴 값만 담는다. 한계가 넓은 손 지은 프로필로 `limit_static.hbt`를 지으면, 진단 없이 돌 수 있는 계획이 나온다. 역할과 노드는 `board_a`로 지은 것과 같다: `scenarios::limit_static_with_a_profile_that_allows_20v_is_runnable`
   - 7절 29: `limit_static`의 `set`은 `setup`의 동작 하나이고 노드가 남는다. 위 `limit_static` 시험과 `plan_limit_static()`과의 같음이 보인다.

## 설계 결정과 이유

계약과 결정이 정하지 않은 곳에서 고른 읽기다. 13절의 15개 읽기는 그대로 따랐다.

1. 서로 기대지 않는 점검은 모두 보고한다.
   - `uses` 줄은 프로필 쪽(`role-undeclared`나 `role-type-mismatch`)과 레지스트리 쪽(`unresolved`나 `type-ambiguous`)을 함께 본다. 그래서 `role-type-mismatch`와 `unresolved`가 같은 타입 토큰에 둘 다 올 수 있다.
   - 타입을 찾았을 때만 `group-missing`과 안전 상태를 본다.
   - 동작 줄은 맨 앞 값, 인자마다의 진단, 빠진 인자, 한계를 모두 본다. 역할이나 동작이 풀리지 않으면 그 뒤는 보지 않는다. 볼 근거가 없기 때문이다.
2. 같은 역할의 둘째 `uses` 줄은 `role-duplicate` 하나만 받고 아무것도 묶지 않는다. 그 역할의 줄은 첫 `uses` 줄에 묶인다.
3. 한 동작 줄의 결합 진단은 이 순서로 생긴다(같은 시작의 순서가 이것으로 정해진다).
   1. 맨 앞 값
   2. 인자마다 쓴 순서로 `arg-unknown`, `arg-duplicate`, 값 진단
   3. 선언 순서로 `arg-missing`
   4. 묶인 인자의 한계 판단
   5. `requires_fresh` 필드의 `limit-unbound`

   겹친 인자의 둘째 값은 보지 않는다. 선언에 없는 이름이 두 번이면 둘 다 `arg-unknown`이다.
4. 한계 판단의 순서는 가드의 규칙(`hbs_engine.md` 6.1절 3번)과 같다: 견줄 수 없음, 0보다 작음(`limit-negative`), 최대 초과(`limit-exceeded`), 최소 아래(`below_min`). 한 값에 하나만 낸다. 거부되는 값(음수, 초과)에는 `below_min`을 붙이지 않는다.
5. 값 묶기:
   - 정수는 소수부 없는 수다(`3`은 받고 `3.0`은 받지 않는다).
   - 참거짓은 낱말 `true`와 `false`다(설계 6.3절).
   - 열거는 그 낱말이다.
   - `text`는 1단계에 받는 꼴이 없다. 문자열은 뒤 계약의 꼴이다.
   - 그 밖에 맞지 않는 꼴은 `value-type`이다.
6. `ValueExpr::Unsupported` 값(문자열, `+-`, `$`)은 결합 진단을 새로 내지 않는다. 스크립트가 이미 `not-supported-yet`을 냈다. 그 줄은 노드가 없다.
7. 시간(`wait`, `within`의 길이):
   - 낱말은 `value-type`이다.
   - 0 아래이거나 `u64` ns를 넘는 시간은 `value-type`이다.
   - 0 ns는 받는다.
8. 창:
   - 동작 아래의 첫 `within`이 지연도 `full`도 없으면 그것이 창이다.
   - 그 밖의 `within`(둘째부터, 또는 첫 줄이라도 지연이나 `full`이 있는 것)은 `not-supported-yet`이고, 그 아래 줄은 묶지 않는다.
   - 길이가 묶이지 않은 `within`은 창이 없다. 동작 노드는 남고 `window`는 `None`이다. 그 아래 판정 줄은 여전히 묶어 진단을 낸다.
9. `empty-window`는 `within` 아래에 타입 있는 `expect`나 `always`가 하나도 없을 때 낸다. 스크립트가 깨뜨린 줄만 있는 창도 여기에 든다. 창은 관측 없이 남는다.
10. `window-from-send`는 묶인 `always`에만 낸다(4.7절: 경고는 다 묶인 줄에 대한 판단이다).
11. 사건 읽기나 폴 주기가 없는 읽기를 조건에 쓰면 그 줄의 `not-supported-yet`이다(1단계는 폴하는 레벨만 다룬다).
12. `eq-needs-tolerance`가 난 줄은 노드가 없다.
13. 파일 범위 `setup`·`teardown`과 지원하지 않는 `within` 아래의 줄은 묶지 않고 진단도 내지 않는다.
14. 해석기가 만들지 않는 자리의 타입 있는 줄(손으로 지은 스크립트)은 그 줄의 `not-supported-yet`이다.
15. 줄 번호는 문서에서 그 노드의 `LineId`로 찾는다. 줄 순서로 찾으므로 전체가 선형이다. 문서에 없는 id(스크립트가 그 문서에서 오지 않은 경우)의 줄은 부분이 없다. 이 위반을 알릴 진단 종류는 계약에 없다.
16. `Plan::new`가 `build`의 생성자다. 맵을 쓰지 않는다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-8\scope.txt base=20f441927fa40aaaa88ba30
309cb19fff5aef36a; 15 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checke
d in 157 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 598 files outside legacy/ (598 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field
 names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 166 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 exter
nal packages before target filtering
[gate] Selection: owners of changed files [hbs_plan]; crate entries [hbs_engine]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 214 file(s) from 13 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 이 출력은 `[gate]` 줄과 시험 요약 줄만 골라 옮긴 것이다.
- 마지막 커밋 `bce5121`의 트리에서 돈 결과다.
- `NotInThisStage` 166회는 모두 다른 크레이트의 골격 자리다.

## 계약과 다른 점, 남은 것

- 4.3절의 "비교할 수 없는 값은 위의 값 진단을 이미 받았다"는 언제나 참은 아니다. 묶인 양이 한계와 견줄 수 없는 경우가 있다.
  - 기준 단위로 바꾸면 소수점 아래가 30자리를 넘는 값: `voltage=0.000000000000000000000000000001uV`는 `to_base`가 `Inexact`다.
  - 한계 종류와 다른 차원의 인자(손 지은 타입)
  - 양이 아닌 값에 붙은 한계

  이때 값에 `dimension-mismatch`나 `value-type`을 내고, 그 줄은 노드가 없다. 사례는 `limit_incomparable`, `limit_of_another_dimension`이다.
- 안전 상태를 낮추지 못하는 타입이 있다. 타입 파일의 범위는 이 문서에 없으므로 진단을 `uses` 줄의 타입 토큰에 두고, 종류는 4.4절의 것을 쓴다. 그 역할은 묶이지 않는다.
  - 복호기는 확인 조건의 값이 필드 타입에 맞는지 보지 않는다(`hbs_catalog.md` 4.4절). 그래서 실제 타입 파일로도 닿을 수 있다.
- `requires_fresh`가 타입에 없는 읽기를 가리키면(손 지은 타입) `ROLE.VERB`의 `unresolved`이고, 노드가 없다.
- DUT 프로필 역할의 `needs`는 보지 않는다.
  - `hbs_bench.md` 4절은 "그룹이 타입에 있는지는 계획이 본다(`group-missing`)"라고 적는다.
  - 그런데 계약 43의 `group-missing`은 `uses` 줄의 그룹 토큰에만 범위가 있다.
  - 1단계 프로필 fixture에는 `needs`가 없다.
- 낱말 필드에 순서 비교(`< on`)나 범위를 쓴 줄을 계획은 막지 않는다. 그런 종류가 계약에 없고, 엔진이 실행 때 견줄 수 없는 값으로 다룬다(`hbs_engine.md` 5.3절).
- 점이 든 타입 이름의 `uses` 줄은 스크립트가 `Unsupported(Form)`으로 두어 역할 이름을 알 수 없다. 그 역할을 부르는 줄은 `role-unknown`을 받는다. 스크립트 오류에 이어 나오는 둘째 진단이다.
- 남은 것: 없음.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 이 읽기들을 확인해 달라(계약 13절에 더할 것이다).
   - "설계 결정과 이유"의 3, 4, 7~11, 13, 15
   - "계약과 다른 점"의 첫 세 항목: 견줄 수 없는 한계 값, 안전 상태 진단의 자리, 타입에 없는 사전 조건 읽기
2. DUT 프로필 역할의 `needs`를 계획이 볼지, 본다면 진단의 범위를 어디로 할지 정해 달라. `hbs_bench.md` 4절과 `hbs_plan.md` 4.1절이 다르다.
3. 낱말 필드의 순서 비교와 범위를 정적 검사로 막을지 정해 달라. 막으려면 새 종류가 필요하다.
4. 점이 든 타입 이름의 `uses` 줄 뒤에 오는 `role-unknown`을 그대로 둘지 정해 달라.
5. 절차 위반 하나를 알린다. 처음에 `cargo fmt -p hbs_plan`을 토큰 스크립트를 거치지 않고 한 번 직접 돌렸다. 빌드는 없었고, 그 뒤로는 `tools\cargo.ps1 fmt`만 썼다.
