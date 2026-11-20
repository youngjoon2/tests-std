# S2-C3 보고
- rev: 14 | package: S2-C3 | status: done(행 h1. 행 h2~j3은 각자의 소절을 더한다)
- branch: pkg/S2-C3 | commit: 5578b9052bc5dd59454d7fafd34a9fb9c89a1366(행 h1) | gate: PASS(행 h1)

## 변경 요약

### 행 h1

- 커밋: `5578b9052bc5dd59454d7fafd34a9fb9c89a1366` (`S2-C3: 행 h1 (계약 25의 IR: 문서, 골격, render, 계획 fixture와 .plan 글, 닫힘과 완성의 표면. hbs_schema의 Value::Unit)`). 경로 54개가 바뀌었고 그 가운데 20개가 새 파일이다. 모두 범위 파일의 경로다: `crates/hbs_plan/src/**`(`src/fixtures/checks.rs`는 만들지 않았다), `crates/hbs_plan/tests/**`, `fixtures/s2/plans/**`, `docs/interfaces/hbs_plan.md`, `crates/hbs_schema/{src,tests}`, `docs/interfaces/hbs_schema.md`. W-3 적응으로 `crates/hbs_engine/{src,tests}`와 `crates/hbs_cli/src/load.rs`도 바꿨다. 작업 트리는 깨끗하다.

**한 일**

1. **계약 25의 IR(`hbs_plan`).** 부록 A 4.1절과 계획 계약 25의 표면을 코드로 옮겼다.
   - 입력(`input.rs`):
     - `SourceFile`과 `ImportTarget`. `ImportTarget`의 갈래는 `File`, `Missing`, `CaseMismatch`, `NotText`, 결정 23절 10의 `PathForm`, `Unreadable`, 골격의 `NotInThisStage`다.
     - `DutInput`, 그리고 `Listed`(`Profile`과 `NotLoaded{name, reason}`, OD-69 (a)).
     - `PlanInput{files, pack_groups, registry, dut: Option, listed}`(OD-70 (a)).
   - 계획(`plan.rs`):
     - `Plan`이 가진 것: 파일들, 프로필, 역할, `FileScope`, 테스트, 슬롯, 다른 파일의 진단.
     - `RunnablePlan`에 `images`와 `with_images`를 더했다.
     - `PlanRole`에 `position`과 `RoleSafe`(`Reach`/`Nothing`/`NoneDeclared`), `reach()`를 더했다.
     - `PlanTest`에 머리 일곱 필드를, `SourceMap`에 `file`을 더했다.
   - 노드(`node.rs`):
     - `PlanNodeKind`는 갈래 열셋이다.
     - 새 타입: `PlanCall`/`CallOrigin`, `PlanStart`, `PlanLet`, `WindowAnchor`, `WindowEntry`, `ObservedSource`/`ObservedReading`, `PlanValue`(`Literal`/`Dut`/`Slot`/`Default`), 슬롯 타입들.
     - 넓힌 것: `Invoke`(`vendor`, `windows`), `PlanWindow`, `ObserveMode::Never`, `Observer`(`hold`, `stimulus_unconfirmed`), `PlanTestExpr` 넷.
   - `limits.rs`, `closure.rs`, `complete.rs`, `preflight.rs`를 새로 두었다.
     - 골격(S): `close_imports`, `complete`, `preflight`, `build_run`.
     - 실제 본문: `listed_profiles`.
   - `PlanKind`에 계약 25의 종류 마흔셋과 `not-in-this-stage`를 더했다. `severity()`를 공개했다.
2. **`build`.** 1단계 결합을 넓힌 IR 위에서 그대로 한다(W-1).
   - 값은 `Literal`이다. 시간은 쓴 그대로의 양이고, ns 정수배 검사는 그대로다.
   - 프로필이나 파일이 없는 입력에는 단계 골격 계획(`not-in-this-stage` 하나)을 준다.
   - 맨 앞 매개변수를 선언한 동작(계약 24)의 맨 앞 값은 `not-supported-yet`이다. 1단계 입력의 답은 그대로다.
3. **`render`(실제).** `hbs-plan 1`을 쓴다. 문법은 `hbs_plan.md` 5절에 있다.
4. **fixture.**
   - 2단계 시나리오 열 개의 `plan_<id>()`, `runnable_<id>()`(`demo_fan_limit`은 빼고), `TEXT_PLAN_<ID>`를 두었다. 시나리오는 s1_boot, s2_flash, s3_cycle, suite, stream_faults, pair, ex_boot_ecu_a/b, demo_fan, demo_fan_limit이다.
   - `fixtures/s2/plans/<id>.plan` 열 개를 손으로 썼다.
   - 1단계 fixture 아홉은 넓힌 IR로, 내용은 그대로 다시 썼다.
   - `completion_cases()`(경우 아홉)와 `plan_every_form()`을 더했다.
5. **새 시험.**
   - `tests/plan_texts/`: `render`가 `.plan`과 바이트로 같은지, 파일의 꼴, 계획 글의 모든 꼴.
   - `tests/stage2_fixtures/`: runnable, 단계 참조와 원천이 같은 줄인지, 슬롯, 파일 범위, 역할, 경로.
   - `tests/skeleton/`: 골격 다섯 자리, 소스에서 골격 표식의 위치, `listed_profiles`, `with_images`, 종류 표.
   - `tests/completion_table/`: 표를 std 타입 파일과 `ecu_a`에 견준다.
   - 단위 시험: `src/plan.rs`, `src/render.rs`.
6. **`hbs_schema`(넓힘 1).** `Value::Unit(Unit)`을 더했다.
   - `unit.rs`의 주석과 `hbs_schema.md` 4.1절, 4.6절, 13.1절의 `demo.speed`를 `acme.speed`로 바꿨다(L-7).
   - 6절의 `Unit` 행, 12절, 2.1절, 14.1절을 고쳤다.
   - 시험 `tests/surface/a_unit_value_is_equal_only_to_the_same_unit`을 더했다.
7. **넘어온 것.**
   - 결정 9절 행 b의 9와 16절: `hbs_plan.md` 4.12절에 같은 철자를 가르는 법과 S2-N9a의 정리를 적었다. 사례 `later_forms_have_the_script_findings_only`의 이름을 `later_forms_are_not_supported_yet_by_the_binding`으로 바꿨다. 기대는 그대로다.
   - 결정 11절의 `+-` 줄: `hbs_plan.md` 11절을 고쳤다.
   - 결정 11·14·15절: `action.rs`와 `value.rs`의 `QuantityError` 와일드카드를 없앴다. 대신 종류 `temperature-scales`, `tolerance-below-zero`, `ratio-of-temperature`를 둔다. 낡은 주석도 고쳤다.
   - 결정 23절 7: `PlanValue::Default`를 두고 3.4절에 적었다. 2단계 fixture의 `mask`와 `verify`가 이것을 가진다.
   - 결정 23절 8: `operand-not-allowed` 행에 적었다.
   - 결정 23절 10: `ImportTarget`의 두 갈래와 종류 `import-path`, `import-unreadable`.
   - 결정 24절 7: `safe-word-unknown`의 두 뜻을 가르는 법을 적었다.
   - S2-C2 검토 F15: `hbs_schema.md` 8.3절을 고쳤다.
8. **W-3 적응.**
   - `hbs_engine/src/fit.rs`가 계획을 엔진 자신의 1단계 모양으로 낮춘다. 1단계 밖의 꼴은 `ContextMismatch`로, 1단계와 같다. `run.rs`와 `judge.rs`는 `use`와 이름만 바뀌었다.
   - 시험 적응: 엔진의 `tests/steps`, `tests/lines`. `hbs_cli/src/load.rs`. `hbs_plan`의 `tests/{support,scenarios,properties,handover,nodes,cases}`.

**계획과 달라진 곳과 이유**

1. **`PlanInput::pack_groups`.** 레지스트리에는 팩 그룹의 줄이 없고 `CommandDef`만 있다. 그래서 입력이 명령 파일을 함께 받는다.
2. **여러 파일의 실행.** `build_run(&[PlanInput])`(골격)로 한다. `Plan::scopes()`와 `FileScope::tests`가 있고, `tests()`는 모든 범위의 테스트를 차례로 준다.
3. **`let`.** 관측 대신 원천(`ObservedSource`)을 가진다.
4. **`PlanSlot`.** `step`과 `source`를 가진다.
5. **`PreflightKind`.** `PlanHasErrors`를 뺐고 `ImageUnreadable`, `DriverNotEnabled`를 더했다.
6. **`CandidateKind`.** `Reference`와 골격의 `NotInThisStage`를 더했다. 골격은 값으로 보인다.
7. **두 판단(3.6절, 4.13절).** `stimulus_unconfirmed`와 `left-held`를 정했다. 그 결과 `suite` 17행에 `left-held`, `stream_faults` 38행과 `demo_fan` 16행에 `stimulus-unconfirmed` 경고가 하나씩 생긴다. F30은 `demo_fan`에 경고가 없다고 보았다.
8. **1단계 fixture의 `effective_period`.** `None`이다. 1단계의 결합은 이 값을 내지 않는다.
9. **엔진의 `NotInThisStage`.** 엔진 계약(29d)의 일이라 이 행에서는 하지 않았다.
10. **완성 표.** 줄 머리의 키워드 경우는 없다. 키워드의 목록과 차례가 정해지지 않았다.

`hbs_plan.md` 15절의 26~43에 근거와 함께 적었다.

## 수용 기준별 근거

### 행 h1

1. **골격과 시험.**
   - 골격이 컴파일되고 fixture가 값을 준다.
   - 실제 본문마다 시험이 있다: `render`, `listed_profiles`, `with_images`, 종류, `into_runnable`, 1단계 `build`.
   - `.plan` 열 개는 `render(plan_<id>())`와 바이트로 같다.
   - `NotInThisStage`는 11절의 다섯 자리에만 있다. `the_stage_stub_stands_only_where_the_document_says`가 이것을 소스에서 본다.
2. **1단계, 1부, 2부의 시험.** 기대는 바꾸지 않았다.
   - 바꾼 것은 W-3의 모양 적응(부록 A 4.1절의 "Shape changes")과 사례 이름 하나(결정 16절)다.
   - gate의 tests 단계 결과: 결과 줄 50개, 통과 1612, 실패 0, 무시 0. `hbs_cli`의 lib 시험도 돌았다.
3. **계획 글.** 행 h1의 몫인 계획 글 열 개가 다 있다. 기록, 대화록, 재발행은 j1~j3의 몫이다.
4. **문서.** `hbs_plan.md`를 계약 43과 25의 문서로 다시 썼다(표면, 모양 바뀜, IR, 결합, 계획 글, 사전 점검, 닫힘, 완성, 보장, 가정하면 안 되는 것, 없는 것, 출처, 정한 것). `hbs_schema.md`도 고쳤다.
5. **범위.** 범위 밖을 고치지 않았다. gate Paths 단계에서 54개가 모두 허가되었다.

## 설계 결정과 이유

### 행 h1

- 엔진은 1단계 모양으로 낮춘다. 그래서 run과 judge의 동작이 바뀌지 않는다.
- 큰 갈래와 큰 `Err`에는 이유를 단 `#[expect]`를 썼다.
- 계획 글은 원천 위치와 메시지를 쓰지 않는다. 슬롯은 `$이름#번호`로 쓴다.

## gate 출력

### 행 h1
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 54 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 54 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 289 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 385 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1115 files outside legacy/ (1113 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 183 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1227 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 257 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들과 `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_schema`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`.plan` 열 개).
- 커밋은 gate를 통과한 트리 그대로다. 로그: `D:\hbstudio-wt\n3\target\gate-h1.log`

## 계약과 다른 점, 남은 것

### 행 h1

- 계약 25의 본문은 S2-N9a와 S2-N9b의 몫이다. 2단계 fixture는 그 결합이 낼 답이다.
- `hbs_schema`의 `tests/pack_units/`는 팩 id `demo`를 그대로 쓴다. 문서의 표만 `acme`로 바꿨고, 문서가 그 차이를 적는다.
- G 크레이트(`hbs_view_source`, `hbstudio`)는 `hbs_plan` fixture를 의존하지만 아직 쓰지 않는다. 전체 gate는 주도 세션의 몫이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

### 행 h1

1. **행 i1 (엔진의 `NotInThisStage`).** 계획 2절 1번과 9절대로라면 엔진은 계약 25의 꼴에 `NotInThisStage`로 답해야 한다. 지금은 `ContextMismatch`다. 바꿀 자리는 `hbs_engine/src/fit.rs`의 `program`에 있는 `later` 한 곳이다.
2. **팩 그룹의 줄.** 둘 중 하나를 정해 달라.
   - 레지스트리(계약 26)가 그룹 명령 파일을 지닌다.
   - 적재기(S2-N16a, G 작업 공간)가 그 파일을 `pack_groups`로 넘긴다.
3. **확인할 판단: `stimulus_unconfirmed`와 `left-held`.**
   - 규칙은 `hbs_plan.md` 3.6절과 4.13절에 있다.
   - 그 결과 생기는 경고: suite 17행, stream_faults 38행, demo_fan 16행.
   - j1의 기록도 이 판단을 따른다.
4. **S2-N9a 지시에 넘김 적기.** 결합의 `always-needs-window`와 `empty-window`를 없애는 넘김이다. 1단계 시험 셋이 바뀐다: `tests/cases`의 두 사례와 `tests/kind`의 `KINDS`.
5. **수용 나누기.**
   - S2-N9a: 노드, 역할, 슬롯, 결합 진단.
   - S2-N9b: 정적 검사 진단(`left-held`, `stimulus-unconfirmed`).
6. **행 h2.**
   - 1단계 fixture의 2단계 짝은 `effective_period`, `needs-hold`, `energize-unset`을 가진다.
   - 4.13절의 정적 검사 절을 쓰고, 위 판단과 맞춘다.
7. **완성 표의 키워드.** 줄 머리 키워드의 목록과 차례를 정해 달라.
8. **행 j3.** `fixtures/README.md`에 `.plan` 파일, `completion_cases()`, `plan_every_form()`을 넣어 달라.
9. **행 i1의 `hbs_engine.md`.** 엔진이 계획을 1단계 모양으로 낮추는 것(`fit.rs`)을 적어 달라.
10. **확인할 값(OD-33).**
    - `MAX_REPEAT`: 1000000
    - `MAX_LOOP_DEPTH`: 8
    - `MAX_EACH_VALUES`: 1024
    - `MAX_PLAN_NODES`: 65536
    - `MAX_CLOSURE_FILES`: 64
    - `$dut.image.<이름>`의 값: 프로필이 쓴 경로(`Value::Path`)
