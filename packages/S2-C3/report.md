# S2-C3 보고
- rev: 14 | package: S2-C3 | status: done(행 h1, 행 h2와 29c, 행 i1과 i2, 행 i3, 행 j1, 행 j2. 행 j3은 자기 소절을 더한다)
- branch: pkg/S2-C3 | commit: 5578b9052bc5dd59454d7fafd34a9fb9c89a1366(행 h1), 75c8efabc1947cdaf9b7a1d7f6562f4a095f39a6(행 h2와 29c), 4c43f0987c8d1068bc4c03646e9b339553c33e13(행 i1과 i2), cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49(행 i3), c54888f5fc372f997719e3c7a08ed7a2881ac2db(행 j1 첫 실행, 막힘), bdb3f2d59df8c1eaacbcff70c71594af37a9da5c(행 j1 마무리), 0d1c223348107f294bdeaa7b2d9b1860e608f20a(행 j2) | gate: PASS(행 h1), PASS(행 h2와 29c), PASS(행 i1과 i2), PASS(행 i3), PASS(행 j1 마무리), PASS(행 j2)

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

### 행 h2, 29c

- 커밋: `75c8efabc1947cdaf9b7a1d7f6562f4a095f39a6` (`S2-C3: 행 h2와 29c (계약 25의 검사 fixture와 기대 진단, 1단계 계획 fixture의 2단계 짝. 기록 쪽의 넓힘: 글을 지닌 값, as의 철자 둘, 머리의 선택과 이미지 해시)`). 부모는 행 h1의 `5578b90`이다. 경로 150개(새 파일 115개)이고, 모두 두 단위의 소유 경로 안이다. gate Paths 단계는 base 이후 197개를 모두 허가했다. 작업 트리는 깨끗하다.
- 닫는 에이전트가 고친 것: 없다. `fmt --all`은 아무것도 바꾸지 않았고 핵심 gate는 첫 회에 통과했다. `git status`의 바뀐 경로 44개(수정 35, 새 9)는 모두 아래 소유 경로 안이었다. `hbs_plan.md`의 차이는 4.13절(443~612행) 안에만 있다.

**단위 h2가 한 일 (계약 25의 검사)**

1. **검사 사례.** `fixtures/s2/checks/`에 검사 종류 35개마다 `<줄기>_pass.hbt`, `<줄기>_fail.hbt`, `<줄기>_fail.diag`(모두 105개)를 손으로 썼다. 줄기는 종류 이름의 `-`를 `_`로 바꾼 것이다. 실패 파일은 실패하는 자리 하나만 담고, 통과 파일은 진단이 없다.
2. **검사 프로필 둘.** `fixtures/s2/checks/duts/check_roles.dut.toml`, `check_order.dut.toml`. 프로필이 잘못을 지닌 사례(`limit-unbound`, `unguarded-not-allowed`, `safe-word-*`, `safe-order-*`)가 쓴다.
3. **오류 말뭉치.** `fixtures/s2/errors/boot.diag`, `cycle.diag`(스크립트 줄 `ERRORS_*_SCRIPT_DIAG` 그대로와 결합 줄. 결정 9절 행 b의 6: `boot.diag`의 세 스크립트 줄, 21행의 `path-needs-raw`, 6행의 `unresolved`), `boot.messages`(첫 줄 `hbs-messages 1`, 설계 6.9절의 열 줄, 줄 꼴은 `hbs_cli.md` 7.3절의 것이고 경로 자리는 파일 이름).
4. **fixture 코드.** 새 `crates/hbs_plan/src/fixtures/checks.rs`: `check_cases()`, `error_corpus()`, `CheckCase`, `CorpusFile`, `Expected`, `At`, `CheckProfile`, `dut_check_roles()`, `dut_check_order()`, `TEXT_ERRORS_BOOT_DIAG`, `TEXT_ERRORS_CYCLE_DIAG`, `TEXT_ERRORS_BOOT_MESSAGES`, `TEXT_DUT_CHECK_*`, 그리고 1단계 계획의 2단계 짝(OD-20 (b)) `plan_/runnable_{pass,fail_current,fail_teardown,foreign_setpoint,sim_lost}_s2()`. `src/fixtures/mod.rs`에 `mod checks;`, `pub use`, 문서 주석 줄.
5. **시험.** 새 `crates/hbs_plan/tests/checks/mod.rs`(19개), `tests/hbs_plan.rs`에 `mod checks;`와 문서 주석. 보는 것: `.diag`가 손으로 쓴 표를 바이트로 센 것과 같다. 해석기가 검사 파일에 진단을 내지 않고 말뭉치에는 계약 22의 스크립트 줄만 낸다. 지금의 1단계 `build`가 이미 그 답을 내는 파일 36개에서 표와 같다. `boot.messages`가 설계 6.9절의 글이고 그 위치와 종류가 말뭉치의 진단이다. 두 프로필 파일의 키와 범위가 fixture 값과 같다. 짝의 실효 주기, `needs-hold`, `energize-unset`의 자리를 규칙에서 다시 세어 맞춘다. 단위가 변이 셋(`boot.messages`의 `(6행)`→`(12행)`, `k1`의 `safe` 범위 끝 1바이트, pass 짝 9행의 실효 주기 100 ms)을 넣어 잡히는 것을 보고 되돌렸다.
6. **문서.** `hbs_plan.md` 4.13절을 4.13.1~4.13.7로 다시 썼다(검사마다의 규칙, 사례 파일과 입력, 말뭉치와 `boot.messages`, 짝, 사례가 없는 검사, fixture와 시험, 정한 것). 행 h1의 판단 셋(`left-held`, `stimulus-unconfirmed`, `window-from-send`)은 결정 29절의 3대로 그대로 두었고, `left-held`에서 무엇이 잡고 놓는지는 `Verb::pair`로 적었다.

**단위 29c가 한 일 (결정 23절의 넓힘 2~6)**

1. **글을 지닌 값(넓힘 2, 결정 23절의 3).** 새 `crates/hbs_record/src/value.rs`: `UnknownUnit { value: Decimal, symbol: String }`, `LineValue { Known(Value), UnknownUnit(..) }`, `LineQuantity { Known(Quantity), UnknownUnit(..) }`, `LineLimitNote`(`LimitNote`의 기록 쪽 짝). 각각 `From`과 `known()`. 기록 줄의 모든 값 자리(`ActionEvent`·`ReadEvent`의 `args`, `ReadValue::value`, `VerdictEvent::value`, `IterInfo::vars`, `LetEvent::value`, `StreamItemLine`의 `data`)와 양 자리(`LimitRefusal`의 세 갈래, `below_min`, `RefusedDiagnostic::exceeded`)를 바꿨다. 읽기와 쓰기의 본문은 S2-N12다: 그때까지 읽기는 W-2 (a)대로 `WrongType { field: "unit" }`을 지키고, 쓰기는 `UnknownUnit`을 `Unencodable`로 거절한다(`hbs_record.md` 4.5절, `hbs_wire.md` 8.1절).
2. **`as`의 `path`, `role`(넓힘 3, 결정 23절의 5).** `hbs_wire::device::ValueKind`에 `Path`, `Role`. `ALL`은 일곱. 이미지 값도 `path`다. 이 판은 `as`를 쓰지 않으므로 바이트는 그대로다.
3. **머리 멤버(넓힘 4, 결정 23절의 6).** `Header::selection: RunSelection { tests, tags }`(`is_empty`, 비면 줄에서 멤버 없음), `Header::images: Vec<ImageRef { name, input }>`(해시를 낸 이미지만). 줄 꼴은 `selection`? {`tests`, `tags`}, `images`? [{`name`, `in`}]. 이 판은 담긴 것을 `Unencodable`로 거절하고 읽을 때 모르는 멤버로 알린다. 채우는 것은 행 i3(계약 50)의 몫으로 적었다.
4. **`MAX_SCOPE_DEPTH`(넓힘 5, 결정 24절의 10).** 계약 25의 가장 깊은 계획: 테스트 1, `step` 1(`step-in-step`이 막는다), 호출 8, 반복 8. `MAX_LOOP_DEPTH`를 펼친 계획에서 호출 너머까지 세면 18겹으로 64가 충분하다. 파일마다 따로 세면 1+1+8+9×8 = 82겹으로 모자란다. 이 셈을 `fold.rs` 주석과 `hbs_record.md` 14절 38행에 적었고 값은 64 그대로다(요청 9).
5. **`with_units` 문제의 자리(넓힘 6, 결정 24절의 9).** 기록의 오류가 아니다. 머리 읽기는 선언을 거르지 않고 쓴 그대로 `units`에 두고, 보여 주는 쪽이 `unit_table(&header)`의 문제를 머리 곁에 보인다. 그 기호를 쓰는 값은 `UnknownUnit`으로 남는다. 저장소는 새 표면을 두지 않는다(`read_run`의 머리에서 같은 목록이 다시 나온다).
6. **하류 리터럴(W-3).** `hbs_engine` `src/{run,judge,guard}.rs`(`run.rs`에 새 `line_args`), `tests/{guard,lines,steps}`, `hbs_cli/src/run.rs`(머리 리터럴, `exceeded`), `hbs_run_store` `src/units.rs`, `tests/append`.
7. **문서.** `hbs_record.md`: 머리, 1, 2, 4.1, 4.2, 4.5(다시 씀), 6.1, 6.4, 8~12절, 14절 35~40행, 새 17절. `hbs_wire.md`: 머리, 1, 2, 4.1, 8, 8.1, 10, 12절, 16절 27·28행 고침과 35~38행, 새 18절.
8. **새 시험.** `hbs_record/tests/line_values`(5개: `From`과 `known`, `LineLimitNote`가 멤버를 옮김, `RunSelection::is_empty`, `UnknownUnit` 값의 줄이 같은 결과로 접힘, 선택과 이미지 해시가 든 머리가 같은 결과로 접힘). `hbs_wire/tests/line_values`(4개: 머리 두 멤버의 쓰기 거절, 읽을 때 모르는 멤버, `UnknownUnit` 쓰기 거절 다섯 자리, `path`·`role` 값의 쓰기 거절). 잡는 변이는 각 시험의 주석에 있다. 변이를 실제로 돌려 보지는 않았다.
9. `tools/policy/wire-fields.txt`는 고치지 않았다: 새 멤버 이름(`selection`, `tests`, `tags`, `images`)이 일반 낱말이라 `wire-keys.txt`의 몫이다(요청 8).

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 하나다: `hbs_wire/tests/bundle_b`의 `log_levels_and_value_kinds_are_closed_tables`. `ValueKind`의 표가 일곱이 되었고, 철자가 아닌 글의 목록에서 `path`, `role`을 빼고 `Path`, `image`, `unit`을 넣었다. 근거는 결정 23절의 5(지시의 "결정 23절의 넓힘" 3).
- 기대 없이 리터럴만 바꾼 것(W-3, 지시의 "결정 23절의 넓힘" 2~4가 깨는 하류): `hbs_record` `tests/{builders,later_forms,spelling,support/record}`, `hbs_wire` `tests/{generated,lines,widened}`, `hbs_engine` `tests/{guard,lines,steps}`, `hbs_run_store` `tests/append`.
- `hbs_plan`의 1단계 시험은 바꾸지 않았다(`tests/hbs_plan.rs`에 새 모듈 줄만).
- gate의 tests 단계: 결과 줄 50개, 통과 1640(행 h1의 1612에서 +28), 실패 0, 무시 0. `hbs_cli`의 lib 시험도 돌았다(gate가 `hbs_simhost`, `hbs_testkit`의 bin을 먼저 지었다).

**계획과 달라진 곳과 이유**

단위 h2:

1. **사례 단위.** 설계 5장의 행마다가 아니라 검사 종류마다 사례 하나(35개)다. 부록 A 4.4절의 "행마다 셋"과 "실패 파일은 실패하는 줄 하나만"을 함께 지키려면 이렇게 해야 한다.
2. **사례가 없는 검사 둘**(4.13.5절). `vendor-action`: 벤더 동작의 선언이 열린 결정(OD-44 (c))이라 레지스트리에 벤더 동작이 없고 풀리는 줄도 없다. 모델 조건이 사건을 읽는 `operand-not-allowed`(결정 23절의 8): 계약 25의 표면에서 모델이 닿는 곳은 `preflight`뿐이고 그 답은 진단이 아니라 `Refusal`이며, `build`의 입력에는 모델이 없다. 지어내지 않았다(요청 1).
3. **2단계 짝은 다섯이다.** 계약 25의 검사가 계획을 바꾸는 pass, fail_current, fail_teardown, sim_lost, foreign_setpoint만 두었다. 나머지 넷(limit_static, nothing, no_verdict, peer_faults)은 2단계에서도 그대로 참이라 짝을 두면 중복이다. (계획 OD-20은 "여덟"이라 했고 행 h1이 다시 쓴 1단계 계획 fixture는 아홉이다.) 입력은 1단계 fixture와 같다(`registry_std()`, `board_a`). 바뀌는 것: `effective_period`(관측자 둘이면 200 ms, 하나면 100 ms), `needs-hold`(pass 9행, fail_current 9행, fail_teardown 18행), `energize-unset`(foreign_setpoint 4행).
4. **말뭉치에 설계 6.9절 밖의 줄 넷.** 정한 규칙대로라면 나온다: `boot.hbt` 6행 `box`의 `role-undeclared`(`ecu_a`에 역할 `box`가 없고 1단계 결합도 이 진단을 낸다), `boot.hbt` 11행 `main.on`과 15행 `ign.close`, `cycle.hbt` 8행 `main.on`의 `left-held`(놓는 줄이 없다). 말뭉치 `.hbt`는 계약 22의 것이고 범위 밖이라 고치지 않았다(요청 2).
5. **`boot.messages`의 글 하나가 6.9절과 다르다.** `dut-value-missing`의 `(12행)`이 말뭉치의 `duts` 줄인 `(6행)`이다(OD-25 (a): 위치는 말뭉치의 것). `(빠른 수정)`은 메시지 글에 넣었다.
6. **4.13.7절에 정한 읽기 11개**(확인 요청 4). 주요한 것: `energize-unset`은 노드가 없는 설정 줄(값이 묶이지 않은 줄)도 앞선 설정으로 센다(그래서 `boot.hbt` 11행에 이 경고가 없다). `safe-order-incomplete`는 역할이 쓸 수 있는 동작(기본 동작과 DUT 역할의 `needs`가 든 그룹의 동작)만 본다(행 h1의 `s2_flash`, `ex_boot` 계획에 진단이 없는 것과 맞다). `feature-missing`은 목록의 프로필이 다 적재되었을 때만 서고 실행의 프로필 때문에 건너뛴 테스트에도 선다. 그 밖에 노드가 남는지, `call`·`start`·읽기 줄의 범위, `within D .. T`의 길이를 T − D로 보는 것.

단위 29c:

1. **"값"을 넓게 잡았다.** 값 자리만이 아니라 한계 항목의 양 자리(`LineQuantity`, `LineLimitNote`)에도 글을 지닌 값을 둔다. 팩 한계 종류의 거부(`demo_fan_limit`의 `exceeded`, rpm)도 팩 단위의 양을 지니므로 한 자리라도 빠지면 그 자리에서 줄 오류가 난다.
2. **`UnknownUnit`의 수는 `Decimal`이다.** 글로 두는 것은 기호뿐이다. 수까지 글로 두면 표준 글이 아닌 수가 다른 바이트로 다시 쓰인다.
3. **빌더의 인자는 `Value`, `LimitNote` 그대로다.** 빌더가 `Known`으로 싼다(W-3).
4. **쓰기 거절 글 하나.** `Bytes`, `Address`, `Path`, `Role`의 거절 글이 "이 판이 모르는 값"에서 "`as`가 붙는 값, 아직 쓰지 않음"으로 바뀌었다(둘 다 `Unencodable`, 모두 1단계 입력이 아니다). `Int`, `Bool`, `Text`의 글은 W-1 때문에 그대로다.
5. **지시 밖이지만 범위 안의 수정 하나.** 증명 규칙 L-7(src가 데모 팩을 이름 짓지 않는다) 때문에 `hbs_run_store/src/units.rs`의 시험 모듈에서 `demo`/`demo.speed`를 `alpha`/`alpha.speed`로 바꿨다. 그 함수의 주석은 "표에 빠진 기호는 그 기호를 쓰는 값에서 보인다"는 새 규칙에 맞췄다(확인 요청 7).

**주도 세션에 넘길 요청**

단위 h2에서:

1. **`operand-not-allowed`(결정 23절의 8).** 모델 조건이 사건을 읽는 경우를 어느 함수가, 어느 파일 범위의 진단이나 거절로 내는지 정해 달라. 정해지면 사례를 쓴다.
2. **말뭉치의 6.9절 밖 줄 넷**을 받을지 정해 달라. 받지 않으면 계약 22의 `boot.hbt`, `cycle.hbt`를 고쳐야 한다. 단계 끝 문서 손질에서 설계 6.9절 목록을 말뭉치에 맞추고 `(12행)`을 `(6행)`으로 맞춰 달라.
3. **메시지 글의 주인.** `boot.messages`가 고정한 글과 지금 코드의 글이 다르다: 스크립트 층의 셋(`tab-in-line`, `window-not-attached`, `orphan-indent`)은 `hbs_script` `src/kind.rs`의 글과, 결합 층의 일곱은 줄의 이름이 들어가는 꼴이라 `hbs_plan` `src/kind.rs`의 고정된 글과 다르다. S2-N9b와 S2-N16a 전에 맞출 주인을 정해 달라.
4. **4.13.7절의 읽기 11개**를 확인하고 `hbs_plan.md` 15절 표(44번부터)에 옮겨 달라. 12.1절, 12.2절, 13.3절이 4.13.6절을 가리키게 하는 것도(이 행은 4.13절만 고쳤다).
5. **행 j3에 넘길 것.** `fixtures/README.md`에 `fixtures/s2/checks/duts/*.dut.toml`(주인 25, `dut_check_*`와 견준다), `boot.messages`의 꼴, 짝의 이름 `plan_<id>_s2()`/`runnable_<id>_s2()`.
6. **행 j3과 S2-N16b에 넘길 것.** 2단계 std 팩으로 지으면 `peer_faults` 6행 `main.on`에 `left-held`가 선다(`registry_std()`의 `supply@1`에는 `pair`가 없어 1단계에서는 안 선다). 그래서 `a_peer_faults`의 stderr 기대가 바뀐다.
7. **정리.** `tests/skeleton/mod.rs`(행 h1)가 골격 표식을 찾는 파일 목록에 `fixtures/checks.rs`가 없다(이 파일에 표식은 없다).

단위 29c에서:

8. **`wire-keys.txt`.** 병합 뒤 `selection`, `tests`, `tags`, `images`를 더해 달라(결정 23절의 17과 같은 방식). 일반 낱말이라 `wire-fields.txt`에는 두지 않았다.
9. **반복 깊이.** `hbs_plan.md`(계약 25)에 `repeat-limit`의 `MAX_LOOP_DEPTH`가 펼친 계획의 깊이(호출 너머)를 센다고 적어 달라. 아니면 64 < 82다. S2-N9a가 이 읽기를 시험하고, S2-N11이나 두 상수가 함께 보이는 크레이트에서 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`를 컴파일 때 단언하면 좋겠다(`hbs_record`는 `hbs_plan`을 보지 못한다).
10. **`Value::Unit`의 기록·전송 철자.** 정해지지 않았다(`hbs_wire.md` 16절 28행, `hbs_record.md` 14절 39행). 읽기 인자 `unit`이 `read` 줄이나 묶음 A의 `args`에 설 수 있다. 예: `as: unit`.
11. **S2-N12 지시에 넣을 것.** 1단계 시험 `hbs_wire/tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 둔 기호 `Volt`, `v`, `mV2`의 `WrongType`을 W-2 (a)의 넘김으로 `UnknownUnit` 기대로 바꾼다(빈 기호의 답은 그대로). 머리를 읽을 때 `units`를 거르지 않는다. `tests/line_values`의 거절 시험을 본문 시험으로 바꾼다.
12. **`hbs_run_store.md` 13절 14행**(범위 밖)을 `hbs_record.md` 4.5절의 자리(머리와 `UnknownUnit`)에 맞춰 달라.
13. **확인할 결정.** `path`, `role`이 한 표(`ValueKind`)여서 묶음 A·B의 `as`에도 선다. `images`는 해시를 낸 이미지만 든다. `selection`은 `Option`이 아니고 비면 "선택 없음"이다. 위 "달라진 곳" 29c의 5(`units.rs`의 `demo` → `alpha`).
14. **행 i1·i3과 겹친 파일.** `hbs_engine` `src/run.rs`(새 `line_args`), `judge.rs`, `guard.rs`와 `hbs_cli` `src/run.rs`(머리 리터럴, `exceeded`)를 이 행이 고쳤다. 그 행들은 이 커밋 위에서 일한다.

**확인하지 못한 것**

- 검사 파일 70개 가운데 34개, 말뭉치의 결합 줄, 짝은 계약 25의 `build`가 아직 없어 실제로 지어 보지 못했다(S2-N9b가 닫는다). 두 검사 프로필은 base에 2단계 프로필 복호(S2-N7)가 없어 `hbs_bench`로 복호해 보지 못했고 글 단위 시험으로만 맞췄다. `hbs check`의 출력은 S2-N16a의 몫이다.
- G 크레이트는 빌드하지 않았다. G 크레이트 가운데 `hbs_record`나 `hbs_wire`에 의존하는 것은 없다(단위 29c가 매니페스트에서 확인). `hbs_plan`에서 이 행이 바꾼 것은 더한 것(fixture와 시험 모듈)뿐이라 그것을 의존하는 G 크레이트(`hbs_view_source`, `hbstudio`)를 깨지 않을 것으로 보지만, 전체 gate는 주도 세션의 몫이다.

### 행 i1, i2

- 커밋: `4c43f0987c8d1068bc4c03646e9b339553c33e13` (`S2-C3: 행 i1과 i2 (29d 엔진 경계, 29e 시뮬레이터 호스트와 띄우는 인자)`). 부모는 행 h2와 29c의 `75c8efa`다. 경로 18개가 바뀌었다(수정 17개, 새 파일 1개: `crates/hbs_engine/tests/stage_two/mod.rs`). gate Paths 단계는 base 이후 213개를 모두 허가했다. 작업 트리는 깨끗하다.
- 두 단위(i1, i2)가 작업 트리에 남긴 변경을 닫는 에이전트가 읽고, 갈래 하나를 더하고, gate를 돌려 커밋했다. 두 단위의 보고 원문은 `D:\hbstudio-wt\coord\packages\S2-C3\units-i1-i2.md`에 있다.

**닫는 에이전트가 본 것과 고친 것**

1. **경로.** `git status`의 바뀐 경로 17개(수정 16, 새 1)는 모두 두 소유 안이었다.
   - 행 i1: `crates/hbs_engine/{src,tests}`, `docs/interfaces/hbs_engine.md`, `crates/hbs_cli/src/session.rs`(차이는 `OpenedRole` 리터럴의 두 필드와 그 주석뿐이다).
   - 행 i2: `crates/hbs_simhost/src`의 `args.rs`, `session.rs`, `text.rs`, `crates/hbs_simhost/tests/premises/mod.rs`, `docs/interfaces/hbs_sim.md`. 그 문서의 차이는 17~27절 안에만 있다(첫 덩이가 옛 922행이고 17절은 916행에서 시작한다. 옛 문서의 끝 절이 27절이다). `hbs_simhost/src/text.rs`의 `SimError::NotInThisStage` 갈래 줄(S2-N10의 것)은 건드리지 않았다.
2. **고친 것(W-3의 하류 적응).** `crates/hbs_cli/src/text.rs`의 `engine()`에 `EngineError::NotInThisStage` 갈래 하나를 더했다.
   - 글: `hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`. 꼴은 같은 파일의 다른 단계 표지 줄(`StoreError`, `WireError`, `FoldError`의 `NotInThisStage`)을 따랐다: 주석이 계약 절을 가리키고 `hbs_cli.md`의 행이 행 i3의 몫이라고 적는다. 기록 경로가 없는 엔진 오류라 `<기록>:` 자리가 없다(같은 함수의 다른 세 줄과 같다).
   - 그 글을 고정하는 시험은 더하지 않았다(이 행의 `text.rs` 경로는 그 갈래 줄이다). 요청 i1-1.
   - `docs/interfaces/hbs_engine.md` 16.21절의 둘째 줄("그 파일과 `hbs_cli.md` 8.4절의 행은 행 i3의 몫이다")을 이 사실에 맞췄다: 갈래는 이 행이 더했고, 글을 고정하는 시험과 8.4절의 행은 행 i3의 몫이다.
3. `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_cli --all-targets --all-features --locked -- -D warnings`가 통과했고, 핵심 gate가 첫 회에 통과했다.

**단위 i1이 한 일 (29d 엔진 경계)**

1. **표면(`src/port.rs`, `src/engine.rs`, `src/lib.rs`).**
   - `OpenedRole`에 `ratings: Vec<Rating>`, `groups: Vec<Name>`.
   - 새 타입 `StreamItem`, `ItemIn`(`Understood`, `Raw`), `StreamBatch`. `Input`에 `Subscribed`, `Marked`, `Stream`, `Effect`에 `Subscribe`, `Mark`, `Capture`. 스트림 이름은 `hbs_record::StreamRef`다(계획 2절의 13).
   - `EngineError::NotInThisStage`. `Effect`의 `#[expect(clippy::large_enum_variant)]`를 뺐다(`Capture`도 `EventBody`를 지녀 그 lint가 더 나지 않는다).
2. **골격(`src/fit.rs`, `src/run.rs`, `hbs_engine.md` 16.2절).**
   - 계약 25의 꼴: `fit.rs`의 `later`가 `NotInThisStage`이고 역할을 대지 않는다(결정 29절의 1).
   - 새 `declarations_in_this_stage`: 프로필이 `safe_order`를 선언했거나, 실행이 부르는 멤버(동작, 그 `requires_fresh` 읽기, 읽기, 안전 동작, 확인 읽기)가 능력 그룹에 들면 `NotInThisStage`다. 3절의 맞춤(`ContextMismatch`)보다 먼저 돈다.
   - `Started`: 4.4절 규칙을 먼저 보고, 그다음 `ratings`나 `groups`가 빈 목록이 아니면 `NotInThisStage`다. 거부한 `Started`는 엔진을 시작하지 않은 채로 둔다.
   - 묶음 B의 세 입력은 `Finished` 전의 어느 때든(`Started` 전에도) `NotInThisStage`다. `Finished` 뒤는 `AlreadyFinished`다.
3. **시험.**
   - 1단계 시험 셋(`tests/harness`, `tests/inputs`, `tests/surface`)의 `OpenedRole` 리터럴에 빈 `ratings`와 `groups`만 더했다. 기대는 그대로다(W-3, `step0.md` 6절의 i1).
   - 새 `tests/stage_two/mod.rs`(시험 일곱, `tests/hbs_engine.rs`에 등록): 2단계 시나리오 아홉의 runnable 계획이 `NotInThisStage`, 단계의 답이 맞춤보다 먼저, `safe_order`, 부르는 그룹 멤버(부르지 않는 멤버는 상관없음), 정격이나 그룹을 알린 `Started`, `pass`의 모든 걸음에 끼운 묶음 B의 입력이 줄을 바꾸지 않음, 새 타입의 필드와 파생. 잡는 변이는 `hbs_engine.md` 16.19절의 표에 있다.
4. **`hbs_cli`.** `src/session.rs`의 `OpenedRole` 리터럴에 빈 `ratings`와 `groups`와 주석(1단계 호스트는 열기 답의 두 멤버를 읽지 않고 1단계 시뮬레이터는 둘 다 비워 보낸다. S2-N16b가 `ratings_from_wire`와 `Endpoint::groups`로 짓는다).
5. **문서(`hbs_engine.md`).** 1~15절의 해당 줄(상태 줄, 2절의 표면과 표, 3절의 나중 꼴이 이제 `NotInThisStage`, 4.4절, 8절의 7, 10절의 두 표, 15절의 29행)과 새 16절(소절 22개): 넓힌 표면, 골격의 자리 전부(엔진이 계획을 1단계 모양으로 낮춘다는 것, 결정 29절의 1과 행 h1 요청 9), 구동 모델, E1~E10과 시뮬레이션 실행만의 이름 붙은 예외, L1~L5, W, T, X, S(OD-66과 선택), H1~H5, 안전 동작이 아닌 동작이 켠 것을 3단계 안전 관문의 항목으로 이름 붙임(결정 25절 F2, 지시의 "행 i1" 둘째 항목), 2단계 가드(차례와 일곱 걸음, 영역, 신원 OD-67 (a), 값), 끝 안전화(`safe_order` OD-65 (a), 보내는 것이 없는 역할 OD-64 (a), 모름 낱말의 행), 판정 줄 표의 더한 행, 쌍둥이 포트의 스트림, 프로세스 없는 사례(부록 C 3.4.4절과 계획 1.4절, 더해 `rating_refused`), 보장, 가정하면 안 되는 것, 없는 것, 시험과 변이, 정해지지 않은 것, 하류 적응, 더 정한 것 15행. `OpenedRole::ratings`의 출처(`ratings_from_wire`의 `Received<Vec<Rating>>`, `unknown_fields`는 29f)와 `groups`의 출처(`Endpoint::groups`)는 16.1절에 있다(지시의 "행 i1" 첫째 항목).

**단위 i2가 한 일 (29e 시뮬레이터 호스트와 띄우는 인자)**

1. **문서(`hbs_sim.md` 17~27절).** 17절의 상태와 근거 표에 29e 줄. 새 소절: 18.1(2단계의 인자, OD-47 (a): `dut` 사슬은 잎이 먼저이고 `PROFILE_CHAIN_MAX`개까지, `type`은 역할이 쓰는 타입마다, 팩 단위는 타입 파일 안, 타입 집합 다이제스트로 악수), 19.1(시작: `decode_dut_layer`, `resolve_profile`, 단위 표), 20.1(구독이 있는 세션의 서빙: `device.credit`만 받는 칸이 `Normal`, V4의 기다림과 모아 둔 요청, 결정성), 21.2(묶음 B의 메서드와 스트림: 구독 `u<k>`, 세계 사건을 꺼내고 B5로 버림, 항목과 메시지, `seq`, `through_ns`, 메서드 표, 넓힌 `device.open`/`invoke`/`safe`/`close`, `sim.advance`의 V3 걸음과 상한. 열기 답의 `ratings`는 `ratings_to_wire`, 정격이 없으면 `{}`), 21.3(이 계약 행의 답). 22~25절에 29e 줄, 26.1절(S2-N15가 닫을 것과 넘김 목록), 27절의 "없는 것" 표와 H20~H35, Q1~Q4.
2. **`src/session.rs`.** `of_bundle_b`를 없앴다. `handle`이 `Option<&RawValue>`를 받고 `read`가 params 없음을 거절한다. 묶음 B의 답은 이제 `handle` 한 곳에만 있다(전에는 `answer`의 거르개와, 거기에 가려 닿지 않는 `handle`의 갈래, 두 곳). 답은 그대로다(`unsupported`, params를 읽지 않음). `open`에 21.2절과 21.3절을 가리키는 주석.
3. **`src/text.rs`.** `quantity`의 `QuantityError` 와일드카드를 없애고 `TemperatureScales`, `ToleranceBelowZero`, `RatioOfTemperature`에 각자의 글을 주었다(행 h1과 같은 결정 11·14절). 낡은 주석 셋("its stage stub", `ValueFault::NotInThisStage`, `WireError::NotInThisStage`)을 고쳤다. 단위 시험 `each_quantity_error_contract_14_widened_adds_says_its_own_cause`를 더했다(단위가 와일드카드를 되돌려 넣어 실패하는 것을 보고 되돌렸다).
4. **`src/args.rs`.** 모듈 주석 석 줄(18.1절, W-2 (a): 둘째 `dut`은 S2-N15까지 사용 오류).
5. **`tests/premises/mod.rs`의 두 시험**(`only_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table`, `every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail`). 묶음 A를 `Method::ALL[..8]`와 따로 적은 묶음 B 다섯으로 가르던 것을, 손으로 쓴 목록 하나 `BUNDLE_A`와 `of_bundle_a`로 가른다. 기대하는 답은 그대로다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 없다.
- 리터럴만: `hbs_engine` `tests/{harness,inputs,surface}`의 `OpenedRole`(W-3, `step0.md` 6절의 i1).
- 가르는 법만: `hbs_simhost` `tests/premises/`의 두 시험(지시의 "행 i2", 결정 23절의 S2-C2 행 e2 요청 4, `hbs_sim.md` 21.3절).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1648(행 h2의 1640에서 +8: `hbs_engine` `tests/stage_two`의 7, `hbs_simhost` 단위 시험 1), 실패 0, 무시 0. `hbs_cli`의 lib 시험 49개와 통합 시험 88개도 돌았다. 행 h2 소절의 "결과 줄 50개"는 다른 셈이다: 같은 셈으로 행 h2의 로그(`target\gate-h2.log`)를 세면 43줄, 1640이다.

**계획과 달라진 곳과 이유**

단위 i1(`hbs_engine.md` 16.22절에 15행으로 적었다):

1. **`NotInThisStage`를 계획의 꼴 밖에도 둔다**: 선언(`safe_order`, 실행이 부르는 그룹 멤버)과 정격이나 그룹을 알린 열기. 1단계 엔진이 이것들을 받으면 정격, 그룹, 안전 차례 점검을 소리 없이 건너뛴다(장비 안전, 계획 W-2 (b)).
2. **계약 24의 꼴(`SafeDecl::ByRole`, `SafeDecl::None`, `EffectDecl::BySafeSide`)은 `ContextMismatch`로 남는다.** 행 d2의 2부 시험 `tests/fitting/`의 `a_safe_state_or_an_effect_chosen_by_the_role_does_not_fit_yet`이 그 답을 고정했고 수용 기준 2로 고칠 수 없다. 그래서 그런 타입을 위치 없이 부르는 계획은 이 단계에 "내부 결함" 줄을 받는다.
3. **가드의 차례**: 효과 등급과 대상(`allow_unguarded`, `destructive`는 `[identify]`가 있어야), 그룹, 묶음, 실제 한계(묶음과 정격을 한 걸음으로), 영역, 사전 조건 읽기, 신원. 계획은 6.1절의 넷(사전 조건 읽기 포함)을 먼저 두어 보내는 읽기가 그룹과 영역 점검 앞에 오고 한계를 두 번 본다. 1단계 결정 15절의 15("선언만으로 거부되는 호출에는 읽기도 없다")와 `effect_refused`의 1단계 자리를 지키려고 바꿨다.
4. **신원**: 확인되면 실행 내내 확인, 확인 불가면 다음 `destructive` 호출이 다시 읽음, 불일치면 실행을 멈추고 `teardown`과 남은 테스트 없이 끝 안전화. 조건은 `Engine::new`가 묶는다.
5. **끝 상태의 "모름" 행**은 "쓸 수 없음" 행과 같게 지령됨(확인 불가) 또는 알 수 없음이고 결코 실패가 아니다(계획은 알 수 없음만 적었다).
6. 나머지: 저장하는 안전 계획의 차례가 `safe_order`를 따르고 지연은 0. `NoneDeclared`는 보내는 것이 없는 위치처럼. `intersect`의 `Err(Compare)`는 `incomparable`. 영역은 주소 하나와 이미지 구간으로 보고 `write_reg`에는 영역 점검이 없다.

단위 i2:

7. **`ratings_to_wire`와 `World::opened`를 코드에서 부르지 않는다.** 둘 다 이 가지에서 골격이다(S2-N12, S2-N10). 부르면 1단계의 모든 `device.open`이 `rejected`가 되어 W-1이 깨진다. 규칙은 21.2절에 적고 코드는 1단계의 `[]`와 `{}`를 둔다. 이 단계의 `World::new`가 그룹이나 정격이 있는 쌍둥이를 거부하므로(4.6절) 서빙하는 모든 세계에서 두 멤버는 계약의 답과 같은 바이트다. `channels`만 다르다(이 단계는 채널 `1` 하나, 21.2절은 채널이 없는 타입에 `[]`, Q3).
8. **묶음 B의 서비스 본문이 없다.** 기대는 것(묶음 B의 `Body::decode`, `data_to_wire`, 계약 24의 세계)이 모두 골격이고, 1단계 기준(`sim_faults`, `tests/session/`의 `device.subscribe`)이 `unsupported`를 고정한다. W-2 (a)대로 1단계 답을 남겼고 `NotInThisStage` 표지는 두지 않았다(21.3절, H31). S2-N15의 수용이 그 자리를 덮는다.
9. **인자의 사슬은 문서에만 있다(18.1, 19.1절).** 1단계 시험 `start::every_usage_error_…`의 사례 "two duts"가 둘째 `dut`을 사용 오류로 고정하고, `decode_dut_layer`와 `resolve_profile`은 골격이다. `args.rs`는 그대로이고 S2-N15가 바꾼다(26.1절).
10. 계획 7.1절은 행 i2의 소유를 `hbs_simhost`(src)로 적었다. 지시와 띄운 글이 `tests/premises/`의 두 시험을 주어서 그것만 고쳤다.

닫는 에이전트:

11. **`hbs_cli/src/text.rs`의 갈래를 이 행이 더했다.** `hbs_engine.md` 16.21절과 단위 i1의 보고는 그 파일을 행 i3의 것으로 적었지만, 갈래가 없으면 `hbs_cli`가 컴파일되지 않아 이 행의 gate가 서지 않는다. 주도 세션의 띄운 글대로 갈래 줄 하나와 그 글만 더하고 16.21절을 맞췄다. 글을 고정하는 시험과 8.4절의 행은 행 i3에 남겼다.

**확인하지 못한 것**

- 단위 i1의 변이 주장(16.19절의 표)은 코드를 읽어서 한 추론이다. 실제로 변이를 넣어 돌리지 않았다.
- 21.2절의 동작과 2단계 std `supply@1`의 열기 답 바이트(`"ratings":{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},…]}`)는 본문이 없어(S2-N15, S2-N12) 시험하거나 대 보지 못했다.
- 닫는 에이전트가 `hbs_engine.md` 16.14절(쌍둥이 포트의 스트림)과 `hbs_sim.md` 21.2절을 대 보았다. 열기, 둘째 구독(B4), 사건을 꺼내고 버림(B5), 차례, 장벽, 대기의 걸음은 같다. 다른 곳 둘은 아래 요청 i1-8에 적었다.

**주도 세션에 넘길 요청**

단위 i1에서:

1. **`EngineError::NotInThisStage`의 글.** 이 행이 갈래를 더했다(위 11). 행 i3이 `hbs_cli.md` 8.4절에 그 행(`hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`)을 쓰고, `text.rs`의 `the_stage_stubs_of_contract_29_say_not_in_this_stage`나 `the_engine_and_fold_errors_have_the_words_of_8_4`에 그 글을 고정하는 단언을 더하도록 행 i3의 지시에 넣어 달라. 글 자체도 확인해 달라.
2. **`hbs_plan.md` 185행이 낡았다.** 나중 꼴이 `ContextMismatch`라고 적혀 있지만 이제 `NotInThisStage`다. 그 문서의 주인 행에 넘겨 달라.
3. **기록 계약(`hbs_record.md`, 29c)에 없는 것.** 2단계 가드 거부의 `error` 철자와 멤버(그룹 없음, 영역 밖, 이미지 사실 없음, 신원 불일치와 두 값, 신원 확인 불가와 원인), 거부된 읽기의 줄(`read` 줄에는 `refused`가 없다), 신원 읽기의 `cause`, 신원 불일치가 실행을 멈춘 것을 말하는 줄(선택이 뺀 테스트도 기록에 줄이 없으므로 이것이 없으면 둘을 가를 수 없다), 아무것도 보내지 않는 역할의 `safe_plan` 줄이 지닐 위치(OD-64 (a)). 신원 읽기 줄은 행 j1의 `s2_flash` 기록에 필요하다.
4. **채널이 없는 역할(`per_channel = false`).** 묶음 A가 동결한 `SafePlanEntry::channel`, `SafeChannel::channel`, `end_state.channel`은 모두 채널 하나를 요구하는데, `uart`(console), `bus`(can), `cooler`(demo fan)는 안전 동작이 있고 채널이 없다. 선택지: (a) 시뮬레이션 열기가 채널 `1`을 알린다(계약 24/29e 변경), (b) 끝점 id를 채널로 쓴다. 행 j1·j2의 `s1_boot`, `s3_cycle`, `demo_fan`과 S2-N14가 이것에 막힌다(단위 i2의 Q3과 같은 물음).
5. **선택이 엔진에 오는 길(계약 25).** `Preflight::selected`를 `RunnablePlan`에 싣는 길이 없다(예: `with_images`와 같은 꼴).
6. **3단계 안전 관문의 항목.** "안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원)을 내리는 규칙"을 설계 12장의 관문 목록에 더해 달라(`hbs_engine.md` 16.10절이 이름 붙였다).
7. **확인해 달라.** `hbs_engine.md` 16.22절의 15행, 특히 4(가드의 차례), 7(신원 불일치 때 `teardown` 없이 안전화), 9(모름 행의 지령됨(확인 불가) 칸). 그리고 계약 24의 꼴을 `ContextMismatch`로 남긴 것(바꾸려면 행 d2의 시험 하나를 넘김으로 허가해야 한다).
8. **(닫는 에이전트) 16.14절과 `hbs_sim.md` 21.2절이 다른 곳 둘.** 16.14절은 "둘이 다르면 `hbs_sim.md`가 맞다"고 적는다.
   - 구독: 16.14절은 쌍둥이가 그 스트림을 내지 않으면(`twin.streams`) `unsupported`로 거른다. 21.2절은 사건 읽기만 보고 이 물음을 Q4(아래 i2-4)로 열어 두었다.
   - `through`: 16.14절은 메시지마다 (그 순간, `virtual`)이다. 21.2절은 한 순간을 나눈 메시지에서는 마지막 것만 싣는다(H27).
   - Q4와 H27의 답과 함께 16.14절을 맞춰 달라(S2-N14의 쌍둥이 포트가 이것을 따른다).

단위 i2에서:

1. **Q1, 시뮬레이터의 단위 표.** `with_units`는 선언한 팩의 id를 받는데 인자(OD-47 (a))에도 타입 파일에도 팩 id가 없고, 타입 id의 이름공간은 팩 id가 아니다(`acme.relay8`). 길은 셋: (a) 인자가 타입마다 팩을 싣는다, (b) 실행의 팩 단위 선언을 입력 하나로 준다, (c) 계약 14를 넓힌다. `demo_fan`(`rig_a`가 `rpm`을 쓴다)의 실제 시뮬레이터 실행이 이 답을 기다린다.
2. **Q2, 정격의 거부를 가르기.** 정격의 거부는 장비의 거부(`outcome` `rejected`, 기록의 낱말 `device_rejected`, 5.5절의 2, 12절)로 옮겨야 하는데 세계는 인자의 거부와 같은 `TwinReply::Rejected`로 답한다. `hbs_sim`이 갈래를 따로 줘야 한다(계약 24, S2-N10 안이나 그 전).
3. **Q3, 채널이 없는 타입(console, can, debugger, raw, demo.fan).** 열기 답은 `channels: []`인데 묶음 A의 안전 계획 항목과 `device.safe` 답의 `channel`은 필수 글이고, 1단계 엔진과 호스트는 역할마다 채널이 정확히 하나라고 본다(`open_failed`). `s1_boot`의 `uart`가 여기에 닿는다. 행 i1(29d), i3(50)과 같은 답이 필요하다(위 i1-4).
4. **Q4.** 구독을 `twin.streams`나 열기 답이 알린 그룹으로도 거르는가? H35는 부록 C대로 사건 읽기만 본다(위 i1-8).
5. **확인 요청: H20~H35.** 특히 H29(구독이 있는 `sim.advance`의 걸음 수에 상한, 넘으면 `rejected`이고 세계는 그대로), H32(`data_to_wire` 실패는 전송 실패, 코드 1), H28(기다리는 동안 모아 두는 요청은 16개까지).
6. **지시에 넣을 것.**
   - S2-N15: 26.1절의 넘김 목록. `tests/session/`의 `device.subscribe` 고리, `tests/start/`의 "two duts", `tests/premises/`와 `tests/transcripts/`를 `a_<id>`로.
   - 행 j3(`a_sim_faults`): 21.2절 아래에서 `device.subscribe {}`의 답은 `rejected`이고 그 `detail` 글은 계약이 아니다. 그러니 `unsupported`의 사례에는 묶음 A와 B 밖의 메서드(예: 묶음 C의 `device.kick`)를 쓰기를 권한다.
   - 행 j2: 실제 시뮬레이터 대화록은 21.2절을 따른다. 2단계 `supply@1`의 열기 답에는 `groups`와 `ratings`가 들고, 나눈 메시지는 마지막 것만 `through_ns`를 싣는다(H27).
   - 행 i1: `hbs_engine.md`의 스트림 포트 글은 `hbs_sim.md` 20.1절과 21.2절("세계의 사건", "항목과 메시지", `sim.advance`의 2~5)을 가리키면 된다(위 i1-8: 16.14절은 지금 그 뜻을 다시 적고 두 곳이 다르다).
   - 행 i3: 18.1절의 인자 꼴. `type` 수의 상한과 그 오류는 `hbs.exe`의 몫이다(H20).

### 행 i3

- 커밋: `cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49` (`S2-C3: 행 i3 (계약 50의 fmt 밖 전부와 29f: check, plan, run의 넓힘, 적재, 메시지 표)`). 부모는 행 i1과 i2의 `4c43f09`다. 경로 20개가 바뀌었다(수정 18, 새 파일 2: `crates/hbs_cli/src/check.rs`, `crates/hbs_cli/tests/stage_two/mod.rs`). 모두 행 i3의 소유 경로(`crates/hbs_cli/{src,tests}`, `docs/interfaces/hbs_cli.md`, `docs/interfaces/hbs_testkit.md`의 한 문장) 안이다. gate Paths 단계는 base 이후 230개를 모두 허가했다. 작업 트리는 깨끗하다.

**한 일**

1. **문서 `hbs_cli.md`.**
   - 새 20절(계약 50의 `fmt` 밖 전부): 20.1 근거, 20.2 넓힌 표면, 20.3 명령줄(`check`, `plan`, `run`의 테스트 파일 여럿과 `--test`, `--tag`, 사용법 줄, 명령 없음의 글), 20.4 적재(A0~A12: 절대 경로와 `find_project`, 실행에 프로젝트 하나, 두 팩 자리와 `load_registry`, `Registry::build`, 세대 1, 사슬, 모델·절차 파일·이미지의 경로는 그 값을 쓴 층의 폴더에서, import의 닫힘, 목록의 프로필, 이미지의 사실, 계획, 시뮬레이터의 타입, 실행 입력 다이제스트), 20.5 `hbs check`, 20.6 `hbs plan`, 20.7 `hbs run`의 넓힘(사전 점검, 종료 3, 중단 길의 차례), 20.8 기록 머리와 시뮬레이터의 인자, 20.9 메시지(사용법, 적재 오류, 사슬 오류의 발췌 줄, 레지스트리 문제마다의 줄, 이미지 사실의 글), 20.10 상한, 20.11 골격과 시험, 20.12 보장, 20.13 가정하면 안 되는 것, 20.14 S2-N16a와 S2-N16b가 닫을 것, 20.15 정한 것 18, 20.16 정하지 않은 것 7.
   - 새 21절(단위 29f): 효과와 입력의 행, 받기(연결과 레지스트리에 대해, OD-71 (a)), credit과 구독의 상한, `log`의 줄과 상한, 자세한 것의 낱말 셋, 이 판과 S2-N16b, 정한 것 7. 새 11.3절: `device.subscribe`, `device.mark`, 구독이 있는 `sim.advance`(V5, `hbs_wire.md` 6.1절이 가리키는 절), 2단계 `device.open`의 `groups`와 `ratings`(그 `unknown_fields`는 알아듣지 못함이고 `open_failed`).
   - 고친 곳: 머리 줄과 상태, 1절 표, 2절의 코드 묶음과 표, 3.2절, 4절 표(`packs()`), 6.1절 0번(선택의 단계 골격), 6.5절(`OpenedRole`의 넷, 21.2절로 가는 줄), 8.1~8.5절(아래 2), 11절 머리, 11.2절의 `sim.advance` 행, 15절 표.
2. **지시의 "행 i3"과 "결정 23절의 넓힘" 4.**
   - `FLOW_SEND_SLOTS`(결정 9절 행 a의 6): `src/limits.rs`가 `STREAM_BUDGET <= hbs_rpc::FLOW_SEND_SLOTS`를 컴파일 때 단언한다. B8이 이유로 든 받는 큐도 함께 묶는다: `STREAM_BUDGET × STREAM_CREDIT < hbs_rpc::EVENT_CAPACITY`(21.4절).
   - `find_project`에 `..`가 없는 절대 경로를 준다(`std::path::absolute`의 답, 그 밖에는 고치지 않음, 20.4절). 거절의 글: `NotAbsolute` "절대 경로가 아님", `ParentSegment` "..가 든 경로", `Read`(20.9절). 사슬 오류(`Toml`, `NotText`, `Cycle`, `TooDeep`, `ExtendsForm`)는 오류가 실은 발췌로 발췌 줄 `  <줄> | <글>`을 쓴다(20.9절).
   - 8절의 행: `FoldError::TooDeep`, `FoldError::NotInThisStage`, `EngineError::NotInThisStage`(8.4절), `StoreError::NotInThisStage`와 `WireError::NotInThisStage`(8.3절). 행 i1의 요청 1: `EngineError::NotInThisStage`의 글을 `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`가 단언한다. `src/text.rs`의 낡은 주석 넷("contract 50's to write")을 고쳤다.
   - 명령 없음의 글: 이 행은 `parse_args`에 명령을 더하지 않았다(박아 둔 답이 남는다, 계획 W-2 (a)). 그래서 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`는 그대로 사실이고 시험도 그대로다. S2-N16a가 바꿀 글(`run, fmt, check, plan`)과 시험을 20.3절, 20.9절에 적었다.
   - 머리를 채우는 계약(20.8절): `selection`은 쓴 그대로(둘 다 비면 없음), `images`는 `Present`인 이미지만 프로필의 차례로, `packs`는 고른 팩과 읽지 않은 자리, 두 `PackPlace`는 갈래마다 옮김, `inputs`의 차례, `registry`는 레지스트리 내용 다이제스트. 실행 입력 다이제스트는 계획 3.5절의 줄 그대로다(이미지 줄 없음). **같은 파일이 `dut`와 `listed_dut`에 함께 들 때**: 목록마다 온전하다. 든 자리마다 항목 하나와 다이제스트 줄 하나이고, 목록의 프로필에서 실행 프로필의 이름은 뺀다(20.8절, 20.15절의 14).
   - 결정 5절의 safety-4(중단 길의 안전화 차례): 저장한 안전 계획의 차례(`safe_order`의 연 역할, 그다음 연 차례). 1단계 입력에서는 연 차례 그대로다(20.7절).
   - 부록 C 3.6절: 21절과 11.3절.
3. **코드.** 계약 50의 표면과 골격이다. `parse_args`의 답과 1단계의 동작은 그대로다.
   - `src/limits.rs`: `STREAM_CREDIT` 1, `STREAM_BUDGET` 8(컴파일 때 단언 둘), `LOG_LINES_MAX` 100, `TYPE_INPUTS_MAX` 32. 상수마다 이유를 주석에 적었다.
   - `src/command.rs`: `CheckRequest`, `PlanRequest`, `Command::{Check, Plan}`, `RunRequest::selection`(`hbs_plan::Selection`), `UsageError::NotAName`.
   - 새 `src/check.rs`: `CheckCode { Clean = 0, Findings = 1 }`, `check`, `plan`. 골격: `hbs: check: 쓸 수 없음(이 단계에 없음)`(`plan`도 같은 꼴) 한 줄과 `Err(CliError::NotInThisStage { what })`. 아무것도 읽지 않는다.
   - `src/error.rs`: `CliError`의 새 갈래 여섯(`AbsolutePath`, `Project`, `ProjectsDiffer`, `Chain`, `TooManyTypes`, `NotInThisStage`). 모두 종료 2.
   - `src/load.rs`: 비지 않은 선택은 `TestCount` 다음에 단계 골격(`--test`나 `--tag`)으로 멈춘다. 1단계 적재 길은 파일의 모든 테스트를 돌므로 그대로 받으면 선택을 말없이 버린다(W-2 (b)).
   - `src/install.rs`: `Install::packs()`(제품 팩 자리, 진짜).
   - `src/text.rs`: `not_in_this_stage(what)`. `src/main.rs`: 8.1절의 새 두 글(`plan`의 둘째 테스트 파일 `Repeated { option: "<test.hbt>" }`, `NotAName`)과 그 단위 시험.
   - `src/session.rs`의 효과 `match`는 그대로다: 이 판의 엔진은 스트림이 있는 계획에 `NotInThisStage`로 답하므로 `Subscribe`, `Mark`, `Capture`가 호스트에 오지 않는다(21.7절).
4. **시험.** 새 `tests/stage_two/`(2개: `check`와 `plan`의 골격, 선택이 있는 `run`의 골격과 폴더 없음). 넓힘: `tests/surface`(새 시그니처와 상수), `tests/limits`(상수 넷의 값), `tests/install`(제품 팩 자리), `tests/exit`(새 갈래 여섯이 2), `text::tests`(골격의 글, 엔진 골격의 글), `main::tests`(사용법 글 둘). 잡는 변이는 각 시험의 주석과 20.11절에 있다. `src/limits.rs`의 두 단언이 값을 넘기면 컴파일되지 않는 것은 값을 바꿔 돌려 보지 않았다.
5. **`hbs_testkit.md` 6.2절의 한 문장.** 묶음 B의 대화록에서 `> ` 줄은 알림(`device.credit`)일 수 있고 그 뒤에 `< ` 줄이 없을 수 있으며 `< ` 줄도 알림(`device.event`, `log`)일 수 있다. 코드는 그대로다(부록 C 3.2.4절).
6. `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_cli --all-targets --all-features --locked -- -D warnings`가 통과했고 핵심 gate가 통과했다(첫 실행은 셸에 `ops\env.ps1` 없이 띄워 toolchain 단계에서 멈췄고, 둘째 실행은 문서 한 줄을 고치려고 도중에 멈췄다. 셋째 실행이 커밋한 트리 그대로에서 통과했다).

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 없다.
- 리터럴만(W-3, `RunRequest::selection`, 20.2절): `tests/args/mod.rs`의 `run_of`, `tests/support/mod.rs`의 `request`, `src/session.rs`의 단위 시험의 `RunRequest`. 빈 선택이다.
- 기대를 바꾸지 않고 단언을 더한 시험: `tests/exit`의 `errors_before_a_record_exists_exit_with_2`(새 갈래 여섯), `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`(`EngineError::NotInThisStage`, 행 i1의 요청 1).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1655(행 i1과 i2의 1648에서 +7: `tests/stage_two` 2, `tests/surface` 1, `tests/limits` 1, `tests/install` 1, `text::tests` 1, `main::tests` 1), 실패 0, 무시 0.

**계획과 달라진 곳과 이유**

1. **표면을 이 행이 정했다.** 계획은 "stubs for functions that are new"만 적었다. `check`와 `plan`은 `run`처럼 적재 오류가 있어 `Result<CheckCode, CliError>`를 돌려준다(`fmt`의 `FmtCode`와 다르다). 선택은 `RunRequest`의 멤버로 이 행이 더했다: 물결 꾸러미가 공개 모양을 바꾸지 않게 하려는 것이다(W-3).
2. **선택이 있는 `run`은 단계 골격이다.** `parse_args`는 `--test`, `--tag`를 계속 `NotSupportedYet`으로 막지만 라이브러리 호출자는 `selection`을 줄 수 있다. 1단계 적재 길은 그것을 모르므로 `NotInThisStage`로 멈춘다.
3. **`hbs_record.md` 5.4절의 낱말 셋**(`credit_exceeded`, `subscription_unknown`, `stream_budget`)을 이 행이 더하지 못했다. 그 문서는 행 i3의 소유 경로 밖이다(요청 6).
4. **`TestCount`의 글**은 S2-N16b가 바꾼다(테스트 파일 0개만, `hbs: 테스트 파일이 없다`). 지금 그것을 고정한 시험은 그 꾸러미의 넘김이다(20.3절, 요청 9).
5. 20.15절의 18개와 21.8절의 7개는 계획, 부록, 결정이 정하지 않아 이 행이 정한 것이다(요청 10).

**주도 세션에 넘길 요청**

1. **사전 점검의 거절을 기록에 싣는 꼴**(20.16절의 1). `refused` 줄의 진단은 입력, 위치, 범위, 층, 종류를 요구하는데 `hbs_plan::Refusal`은 원천이 없을 수 있고(`source: None`) 층(`Layer`)과 종류의 철자(`PreflightKind`의 `as_str`)가 없다. 계약 29c와 계약 25 가운데 어디가 정하는지. S2-N16b 전에 필요하다.
2. **선택이 엔진에 가는 길**(20.16절의 2): `Preflight::selected`를 돌 수 있는 계획에 싣는 표면(계약 25). 행 i1의 요청 5와 같다.
3. **머리의 `units`**(20.16절의 3): 고른 팩의 단위 선언을 그 팩과 함께 내주는 레지스트리의 표면(계약 26)이 없다.
4. **채널이 없는 역할**(20.16절의 4): 행 i1의 요청 4, 행 i2의 Q3과 같은 물음. 이 행은 11.2절의 "채널 정확히 하나"를 바꾸지 않았다. `s1_boot`의 `uart`가 막힌다.
5. **arch-3**(20.16절의 5): 계약 50만으로는 닫을 수 없다(`fold(&[Event])`, `read_run`, 계약 25에 표본 수의 상한이 없다). 어느 계약이 닫을지 정해 달라.
6. **`hbs_record.md` 5.4절**: "포트를 잃은 이유"에 `credit_exceeded`, `subscription_unknown`(`text`는 그 `subscription`)을, 첫 표(호출과 교환의 줄)에 `stream_budget`(보내지 않은 구독)을 더해 달라(21.6절). 그때까지 `hbs_cli.md` 6.5절의 "그 목록 밖의 낱말을 쓰지 않는다"와 21.6절이 어긋난다.
7. **`hbs_engine.md` 16.21절**의 "그 글을 고정하는 시험과 `hbs_cli.md` 8.4절의 행은 행 i3의 몫이다"는 이 행으로 닫혔다. 그 문서의 주인이나 단계 끝 손질에서 맞춰 달라.
8. **골격을 없애는 꾸러미의 범위.** S2-N11(`FoldError::NotInThisStage`), S2-N12(`WireError::NotInThisStage`), S2-N13(`StoreError::NotInThisStage`), S2-N14(`EngineError::NotInThisStage`)가 그 갈래를 없애면 `hbs_cli/src/text.rs`의 갈래와 그 시험(`the_stage_stubs_of_contract_29_say_not_in_this_stage`, `the_fold_errors_of_contract_29c_name_their_line`, `the_engine_and_fold_errors_have_the_words_of_8_4`의 한 줄)과 `hbs_cli.md` 8.3, 8.4절의 행이 함께 가야 한다. 그 꾸러미들의 범위에 그 경로를 넣어 달라.
9. **S2-N16a와 S2-N16b의 넘김.** S2-N16a: `tests/args`의 첫 인자 표(`check`, `plan`, 명령 없음), `tests/binary`의 `check` 행(사용법 줄)과 명령 없음 행, `tests/stage_two`의 `check`·`plan` 골격 시험을 동작 시험으로. S2-N16b: `tests/args`의 `--test`, `--tag`, 둘째 테스트 파일 행, `tests/binary`의 둘째 테스트 파일 행, `tests/load`의 `a_request_without_exactly_one_test_file_stops_at_once`, `text::tests::the_load_errors_have_the_words_of_8_2`의 `test_count` 단언, `tests/stage_two`의 선택 골격 시험, `tests/install`의 `type_files` 시험(`STD_TYPE_FILES`를 없앨 때).
10. **확인해 달라: 20.15절과 21.8절.** 특히 12(머리의 `registry`는 레지스트리 내용 다이제스트: 행 j3의 `a_<id>`와 `runs.txt`가 따른다), 14(같은 파일은 든 자리마다), 15(중단 길의 차례), 7(레지스트리의 문제는 멈추지 않고 `check`의 종료 코드에 세지 않는다), 5(프로젝트가 다른 테스트 파일은 멈춘다), 8(목록의 프로필의 절차 파일은 읽지 않는다), 16(`TYPE_INPUTS_MAX` = 32), 그리고 20.9절의 글 전부.
11. **S2-C4와 이 문서.** 20.4절과 20.9절은 main에 병합된 S2-C4의 표면(`TypeFilePart::text`, 바이트를 실은 `PartProblem`, `hbs_files::PRODUCT_PACKS`와 `app_places`)과 S2-N6의 `RegistryProblem`(골격 갈래 없음)을 가리킨다. 이 가지(바탕 `78149aa`)에는 그 표면이 없고 이 행의 코드는 그것을 쓰지 않는다. 3b 병합 때 문서와 main이 맞는지 봐 달라. `Install::packs()`와 `PRODUCT_PACKS`가 같은 경로를 두 곳에서 짓는다: S2-N16a가 하나로 모을지 정해 달라(20.15절의 17).
12. **`sim.advance`의 알아들은 거부**(11.2절, 20.16절의 6): 이 행은 1단계의 읽기(`not_understood`와 원문)를 그대로 두었다. 낱말을 나누려면 `hbs_record.md` 5.4절이 바뀐다.

**확인하지 못한 것**

- 20.4~20.8절과 21절의 동작은 본문이 없어(S2-N8, S2-N9a/b, S2-N12, S2-N16a/b) 대 보지 못했다. 특히 A10의 `files`와 `pack_groups`를 짓는 법, 닫힘의 파일 번호와 계획의 `SourceMap::file`이 맞는지는 `hbs_plan`의 본문(S2-N9a)이 정한다.
- G 크레이트는 빌드하지 않았다. `hbs_cli`에 의존하는 G 크레이트는 없다.

### 행 j1

행 j1은 두 번 돌았다. 첫 실행은 기준 기록 하나와 변형 줄을 쓰고 물음 셋에 막혀 멈췄고(그 보고는 쓰기가 막혀 `row-j1-first.md`에 있다), 행 j0이 답을 계약에 적은 뒤(결정 34절의 1~3) 둘째 실행이 나머지를 썼다. 두 실행을 여기에 함께 적는다.

- 커밋
  - 첫 실행: `c54888f5fc372f997719e3c7a08ed7a2881ac2db` (`S2-C3: 행 j1 (기록: 시나리오의 run.jsonl, 첨부, events·result·exit fixture, 기록 variants, demo 실행)`). 부모는 행 i3의 `cd78b77`. 경로 15개(수정 11, 새 파일 4). 그 트리에서 핵심 gate는 PASS였고, 막힌 행이라 마지막 줄은 `gate=FAIL`이었다.
  - 둘째 실행: `bdb3f2d59df8c1eaacbcff70c71594af37a9da5c` (`S2-C3: 행 j1 마무리 (나머지 기준 기록 일곱, s3_cycle 첨부, events·result·exit fixture)`). 부모는 행 j0의 `f55196b`. 경로 26개(수정 12, 새 파일 14).
  - 모든 경로가 행 j1의 소유 경로(`fixtures/s2/runs/`, `fixtures/s2/demo/runs/`, `hbs_record`의 fixture 파일과 시험, `crates/hbs_engine/tests/steps/`, 시나리오 글을 고칠 때 다시 내는 스크립트·계획 fixture·`.plan` 글·다이제스트 줄)와 띄운 글이 준 문서 절(`hbs_record.md` 16절, `demo-pack.md` 3.7절) 안이다. gate의 Paths 단계가 base 이후 267개를 모두 허가했다. 작업 트리는 깨끗하다.
- 상태: 끝남. 계획 7.1절 행 j1의 기준(기록 여덟, 첨부, `events/result/exit_<id>()`, 기록의 `variants.lines`, 데모 실행 둘, 단계 참조의 이른 견줌)이 모두 있다.

**첫 실행이 한 일**(`row-j1-first.md`의 요약)

1. `stream_faults` 여섯째 step(`Window end without a watermark`)은 시뮬레이션 실행에서 낼 수 없는 잘못이라(B16 (c)) 같은 길이의 `Matching item of a weak origin`으로 바꾸고, 같은 커밋에서 다이제스트, 스크립트·계획 fixture, `.plan` 글을 다시 냈다(결정 34절의 4가 받아들였다).
2. `hbs_script/tests/s2_scenarios`에 `the_parser_gives_every_file_its_hand_built_script`(시나리오 글 넷과 데모 `.hbt` 셋의 `parse(&document_<id>()) == script_<id>()`, 행 g의 요청 2).
3. `demo_fan_limit` 기록(머리, `refused`, 꼬리, 종료 2)과 그 fixture, 기록 부분 B의 `variants.lines`(54줄)와 `line_variants_b()`, 시험 `tests/stage_two_records/`(5개).
4. `hbs_record.md` 16.4절에 선택이 뺀 테스트가 기록에 보이는 것(행 g의 요청 7), 16.5절에 결정 29절의 3과 행 e1의 요청 8. `demo-pack.md` 3.7절의 "기대하는 진단은 없다"를 `stimulus-unconfirmed` 하나로 고쳤다.

**둘째 실행이 한 일**

1. **기준 기록 일곱**(`hbs_record.md` 16.5절의 표): `s1_boot`(37줄, 종료 0), `s2_flash`(31줄, 0), `s3_cycle`(68줄, 0), `suite`(93줄, 1), `stream_faults`(54줄, 2), `pair`(32줄, 1)는 `fixtures/s2/runs/`에, `demo_fan`(42줄, 0)은 `fixtures/s2/demo/runs/`에.
   - 결정 34절의 1: 채널이 없는 타입(`uart`, `bus`, `probe`, `cooler`)의 채널은 `twin`이다(`safe_plan`, `safe`, `end_state`).
   - 결정 34절의 2: `s2_flash`가 `probe.load` 앞의 신원 읽기(원인 `identity`, `read32 addr=0x1FFF0000 mask=0xFFFFFFFF`, `0xEC0A0001`)와 보내는 것이 없는 `probe`의 안전 계획(`nothing` `leave`, 끝 안전화의 줄 없음)을 쓴다.
   - 결정 34절의 3: `pair`는 `uart`를 열지 않고(머리의 `roles`에는 든다) `Console open`의 줄이 없으며, 머리에 `selection` `{"tests":[],"tags":["pair"]}`이 있다.
   - 결정 29절의 3(경고 셋): `suite` 17행 `left-held`는 테스트 끝에 엔진이 놓는 `ign.open`(`release` `engine`)과 결과의 `engine_released`, `stream_faults` 38행과 `demo_fan` 16행 `stimulus-unconfirmed`는 그 `never` 판정 줄의 `notes` `stimulus_unconfirmed`이다.
   - 행 e1의 요청 8: `s3_cycle`의 `M7` 프레임은 둘째 회차부터 프레임 스트림의 장벽 앞에 놓이고, `M3`과 `M4`는 시각 0에 쓰이며, `s1_boot`의 배너와 250 mA는 `ign.close` 뒤 300 ms부터다.
2. **첨부** `fixtures/s2/runs/s3_cycle.trace.jsonl`(6줄): `start bus.log as trace`의 스트림 `s1`의 `event` 줄을 파일 안에서 0부터 센 것. 기록의 `stop`과 `attach`가 6을 센다.
3. **알아듣지 못한 항목의 원문** `fixtures/s2/runs/stream_faults_raw.lines`(첫 줄 `hbs-lines 1 raw item`, 그다음 셋): `stream_faults` 셋째 step의 항목(모르는 멤버, 모르는 출처, 맞지 않는 값). 전송 멤버 이름을 담으므로 Rust 글자가 아니라 데이터 파일이다(1단계 `peer_faults_results.lines`와 같은 까닭, 설계 11장 규칙 5).
4. **fixture**(`hbs_record::fixtures`). 새 파일 `src/fixtures/build_b.rs`(도움 함수), `records_b.rs`(`TEXT_RUN_<ID>`, `events_<id>()`, `run_input_digest_<id>()`, `TEXT_TRACE_S3_CYCLE`, `trace_s3_cycle()`, `TEXT_RAW_ITEMS_STREAM_FAULTS`, 그리고 이 크레이트가 의존하지 않는 `hbs_files`의 값 둘 `digest_pack_acme_relay8()`, `digest_image_ecu_a()`), `results_b.rs`(`result_<id>()`, `exit_<id>()`). `src/fixtures/mod.rs`가 내보낸다.
5. **`stream_faults` 일곱째 step을 고쳤다**(41행, `Event without credit` → 같은 길이의 `Unknown subscription`).
   - 까닭: 계약 29f의 호스트에서는 `credit_exceeded`가 나지 않는다. 구독의 처음 credit이 1이고, 호스트는 메시지를 하나씩 받아 credit을 쓰고 줄을 덧붙인 뒤 곧바로 하나를 돌려준다(`hbs_cli.md` 21.3절의 3, 4, 7). 그래서 다음 메시지를 볼 때 남은 credit은 언제나 1이다.
   - 같은 B9의 다른 위반(`subscription_unknown`, 호스트가 받은 적 없는 `u3`)을 같은 줄들(41~44행)로 낸다.
   - 같은 커밋에서 다시 낸 것: `scenarios.txt`(`sha256:a00c9461097631662f8321a0e510c6c5285a1166d42b1bd0b36e2aa752ca4883`, `sha256sum`과 `Get-FileHash`로 따로 셌다), `hbs_script::fixtures`의 다이제스트와 `script_stream_faults()`의 제목, `hbs_plan::fixtures::plan_stream_faults()`의 제목, `stream_faults.plan`의 `file` 줄과 제목, `hbs_script/tests/s2_scenarios`의 제목 목록, `hbs_record.md` 16.1절과 16.3절. 바이트 수(1086), 줄(44), 모든 범위는 그대로다(38행의 경고 912..917도).
6. **실행 입력 다이제스트 일곱**: 해시한 글을 `target\j1\run_<id>.txt`에 써서 `sha256sum`과 `Get-FileHash`로 따로 셌고 같았다. 글과 값은 `hbs_record.md` 16.5절에 있다.
7. **시험.**
   - `hbs_record/tests/stage_two_runs/`(새, 6개): 줄의 바이트 성질과 줄마다 종류와 자리, 머리의 `inputs` 차례와 기록이 인용하는 다이제스트가 정확히 그 입력·단계 파일·레지스트리·팩·이미지·실행 입력 다이제스트의 것, 두 값이 `registry.txt`와 `example.txt`의 값, 첨부가 잡기의 스트림 줄 그대로(타입 있는 꼴, 그리고 `n` 밖의 바이트)이고 `stop`과 `attach`가 그 수를 셈, 알아듣지 못한 항목이 데이터 파일의 글이고 기록 바이트가 그것을 JSON 글로 지님, 결과 fixture가 기록의 테스트·판정 줄·범위(단계, 종류, 제목)·범위마다의 판정 줄·`checks`·끝 상태·파일 범위·첨부·고장을 지니고 `exit_code(&result_<id>()) == exit_<id>()`.
   - `hbs_engine/tests/steps/stage_two.rs`(새): `the_stage_two_records_name_places_of_their_plans`가 여덟 기록을 계약 25의 계획 fixture에 견준다(계획 5절의 이른 견줌). 단계가 있는 모든 줄(엔진이 넣는 `iter:<i>`를 뺀 경로)이 계획의 맞는 자리를 가리키고, 제목, 역할, 동작, 인자, 읽기와 그 인자와 필드, 모드, 주석, 슬롯 이름, 장벽의 스트림, 핸들, 안전 동작이 같고, 파일 범위가 그 첫 줄에서 열린다. 첫 실행의 `the_stage_two_records_bind_the_roles_and_refusals_of_their_plans`(`demo_fan_limit`만)는 이 시험의 사례 하나가 되었다(검사는 그대로 옮겼다).
   - 변이 넷을 넣어 잡히는 것을 보고 되돌렸다: `s3_cycle`의 `call` 제목(결과 시험), `s1_boot` 장벽의 단계 17행 → 18행(엔진 쪽 시험: 그 스트림이 그 줄의 읽기가 아님), `suite` 첫 테스트의 `checks` 8 → 7(결과 시험), 첨부 첫 줄의 `1792` → `1793`(첨부의 바이트 견줌). 되돌린 뒤 백업과 `cmp`로 같음을 보았고 mtime을 새로 했다. 백업과 도구는 `target\j1\` 아래다.
8. **문서.** `hbs_record.md` 16.1절(두 실행의 제목 고침), 16.3절(일곱째 step의 행과 고친 이유), 16.5절(다시 썼다: 기준 기록의 표, 머리, 실행 입력 다이제스트의 글과 값, 시나리오마다의 경과, 만든 방법, 기록이 정한 읽기 11, fixture와 시험. 첫 실행의 `demo_fan_limit`, 변형 줄, 경고, 입력 문단은 그대로 남겼고 "아직 쓰지 않은 것"을 지웠다). `demo-pack.md` 3.7절(`demo_fan` 기록의 경과와 실행 입력 다이제스트로 "아직 쓰지 않았다"를 대신했다).
9. 진행: `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_record -p hbs_engine --all-features --all-targets -- -D warnings`가 처음에 `clone_on_copy`(복사 타입 `Verdict`의 `clone`)로 멈춰 고쳤다. 핵심 gate가 첫 회에 통과했고 커밋은 그 트리 그대로다.

**만든 방법**

- 시나리오마다 시간표를 한 번 손으로 썼다(계획 fixture와 `.plan` 글, 모델 두 파일, 타입 파일, `hbs_sim.md` 13.8~13.10절의 쌍둥이 표, `hbs_record.md` 4~5절과 18절, `hbs_engine.md` 5절과 16절에서 줄마다). `target\j1\gen.py`(커밋하지 않았다)가 그 시간표에서 바이트와 타입 있는 꼴(도움 함수 호출)을 함께 적었다. 두 꼴은 같은 손의 값이고, 시험 대상 코드(`hbs_wire`, `hbs_engine`, `fold`)가 낸 것이 아니다. 둘 사이의 어긋남은 스크립트의 철자 매핑에서만 날 수 있다: 멤버 차례는 4.2절의 표와 변형 줄의 꼴을 보고 줄마다 확인했고, 멤버마다의 견줌은 S2-N12의 코덱이 한다.
- 결과 fixture는 따로 손으로 썼고 시험이 기록과 견준다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 하나다: `hbs_script/tests/s2_scenarios`의 `the_stream_faults_test_has_one_step_per_fault`(행 g)의 제목 목록. 첫 실행이 여섯째, 둘째 실행이 일곱째 제목을 바꿨다. 근거: 계획 7.1절 행 j1("may amend the four scenario texts … and then re-issues … their script fixtures, plan fixtures, `.plan` texts and digest lines").
- `hbs_engine/tests/steps/mod.rs`에서 첫 실행이 더한 시험 하나를 `stage_two.rs`로 옮겨 넓혔다(행 j1 자신의 시험이고 앞 행의 것이 아니다). 1단계 시험 둘은 그대로다.
- 그 밖에는 시험을 더하기만 했다(둘째 실행: `hbs_record` 6. `hbs_engine`은 옮긴 하나).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1686, 실패 0, 무시 0(행 i3의 1655에서 첫 실행, 행 j0, 둘째 실행의 시험이 더해졌다).

**계획과 달라진 곳과 이유**

1. **`stream_faults`의 일곱째 step**을 고쳤다(위 5). 계획 1.3절의 "event without credit"은 계약 29f의 호스트에서 낼 수 없다. `credit_exceeded`의 기준 기록은 없다.
2. **두 꼴을 한 시간표에서 적었다**(위 "만든 방법"). 1단계는 두 꼴을 따로 손으로 썼다. 줄이 363개(기록 일곱 357줄과 첨부 6줄)라 따로 옮겨 적는 실수를 줄이려고 한 손의 시간표에서 적었고, 기계적인 어긋남은 S2-N12의 코덱 견줌이 잡는다.
3. **결과 fixture가 fold의 읽기를 정했다**(`hbs_record.md` 16.5절의 읽기 10): 판정 줄이 없는 범위, 무게 없는 줄만 있는 범위, `call` 아래 창의 줄이 드는 범위.
4. **알아듣지 못한 항목의 원문을 데이터 파일로 두었다**(`stream_faults_raw.lines`): 계획 1.2절의 목록에 없는 파일이다. 설계 11장 규칙 5 때문이다.
5. **`runs.txt`와 `fixtures/README.md`는 고치지 않았다**: 행 j3의 것이다.
6. **`hbs_record.md` 11절의 fixture 목록**은 범위 밖이라 고치지 않았다(결정 34절의 12: 단계 끝 손질).

**주도 세션에 넘길 요청**

1. **기록이 정한 읽기 11개를 확인해 달라**(`hbs_record.md` 16.5절의 표). 계약의 글을 바꿔야 하는 것:
   - 1 `Stream::at`: `hbs_cli.md` 21.2절과 6.5절(`at: 지금`, `now`는 `TimeReached`로만 움직인다)과 `hbs_engine.md` 16.14절(`at` = 지금)이 시뮬레이션 실행의 대기 중 메시지에 앞 순간을 준다. 기록은 메시지의 순간(항목과 `through`의 가상 시각)을 썼다(E10 "그 사건의 순간에 창을 끝낸다"). 그 글을 맞춰 달라(S2-N14, S2-N16b 전에).
   - 2 파일 범위의 `enter`·`leave` 단계: 계획 IR의 `FileScope`에 `setup`·`teardown` 줄의 단계가 없어 범위의 첫 줄을 썼다. 키워드 줄을 원하면 계약 25가 단계를 실어야 하고 이 기록 셋(`suite`, `pair`, `demo_fan`)을 다시 낸다.
   - 4(실패한 구독·장벽의 판정 줄의 자리와 꼴), 5(감시 위반이 끊은 `wait D`의 줄 없음), 6(포트를 잃을 때 안쪽 범위부터 `leave`, 판정 줄 없음)은 `hbs_engine.md` 16.4~16.9절이 정하지 않은 엔진 동작이다. S2-N14가 이 기록에 견주므로 그 지시에 넣어 달라.
   - 10 결과의 범위 판정은 `hbs_record.md` 6.5절에 S2-N11이 옮길 규칙이다.
2. **`credit_exceeded`는 계약 29f의 호스트에서 닿지 않는다**(위 "한 일" 5). 그 낱말(`hbs_record.md` 5.4절)과 B9의 그 갈래를 둘지, "이 호스트에서는 닿지 않는다"를 `hbs_cli.md` 21.3절에 적을지 정해 달라. S2-N16b의 재생 상대도 그 갈래를 낼 수 없다.
3. **행 j2(대화록)에 넘길 것.** `stream_faults`의 재생 각본이 이 기록을 내야 한다: 열기는 실제 시뮬레이터와 같은 그룹·정격·채널(읽기 11); 첫 장벽의 비우기로 `seq` 1의 `"BOOT OK"`(시각 0); 둘째 step의 `send_line` 답 앞에 `seq` 3(`"status"`, 빈틈); 셋째 step의 `bus.send` 답 앞에 `stream_faults_raw.lines`의 세 항목 그대로와 `through_ns` 3 000 000 000, `clock` `adapter`; 넷째 step의 `device.subscribe`(`main.trip`)에 오류 `rejected` `subscription refused`; 다섯째 step의 `device.mark`에 오류 `rejected` `mark refused`; 여섯째 step의 대기(3.5 s까지) 동안 3.2 s에 `commanded_unconfirmed`의 `"QUIET"`(`seq` 4)와 이른 멈춤의 답 3.2 s; 일곱째 step의 대기(4.5 s까지) 동안 구독 `u3`의 `device.event`. 구독 id는 `u1`(`uart.line`), `u2`(`bus.frame`). `log` 알림 하나 이상.
4. **행 j3에 넘길 것.** `runs.txt`에 블록 여덟(`demo_fan_limit`과 이 일곱, 해시한 글은 `hbs_record.md` 16.5절과 `target\j1\run_<id>.txt`). README 2단계 표에 `fixtures/s2/runs/<id>.run.jsonl` 여섯, `s3_cycle.trace.jsonl`, `stream_faults_raw.lines`, `fixtures/s2/demo/runs/`의 둘, 새 fixture 이름(`records_b.rs`, `results_b.rs`의 것).
5. **S2-N11, S2-N12, S2-N13, S2-N14 지시에 넣을 것.** S2-N11: `fold(&events_<id>()) == Ok(result_<id>())` 일곱(읽기 10). `suite`는 건너뛴 테스트가 있어도 실패가 있어 종료 1이다(6.5절 규칙 6과 무관). S2-N12: 일곱 기록, 첨부, 원문 파일의 모든 줄이 `events_<id>()`·`trace_s3_cycle()`로 읽히고 같은 바이트로 다시 쓰임(예제 머리는 `units`가 없고, `demo_fan`은 머리의 `units`로 `rpm`을 읽는다). S2-N13: 첨부가 있는 실행 폴더를 `mask_header` 뒤에 이 기준과 견줌. S2-N14: 읽기 1~9가 엔진이 낼 줄이다.
6. 결정 34절의 12대로 `demo-pack.md` 9절 192행과 11절 218행("`demo_fan`은 진단 없이 지난다")은 S2-N9b가 맞춘다(이 행의 범위는 3.7절뿐이다).

**확인하지 못한 것**

- 바이트와 타입 있는 꼴의 멤버마다의 견줌(S2-N12). 이 행의 시험은 종류, 자리, 다이제스트, 첨부의 바이트를 보고 멤버 이름을 쓰지 않는다.
- 엔진과 시뮬레이터가 실제로 이 줄을 내는지(S2-N14, S2-N15, S2-N16b).
- G 크레이트는 빌드하지 않았다. `hbs_plan`과 `hbs_script` fixture에서 바뀐 것은 step 제목 하나와 다이제스트 값뿐이다.

### 행 j2

- 커밋: `0d1c223348107f294bdeaa7b2d9b1860e608f20a` (`S2-C3: 행 j2 (대화록: 시나리오의 transcript, 메시지 variants, demo 대화록)`). 부모는 행 j1 마무리의 `bdb3f2d`. 경로 22개(새 파일 16, 수정 6).
- 경로는 셋이다.
  - 계획 7.1절 행 j2의 소유 경로: `fixtures/s2/transcripts/`의 `a_` 밖 아홉, `fixtures/s2/demo/transcripts/`의 하나.
  - 그 자기 시험: `hbs_wire/tests/stage_two_transcripts/`(새 폴더), `hbs_simhost/tests/stage_two_premises/`(새 폴더), 두 시험 대상의 뿌리 파일에 모듈 한 줄과 문서 주석.
  - 대화록을 적는 설명 문서: `hbs_wire.md` 20절(새)과 서두·17.1절의 한 문장, `hbs_sim.md` 22절과 26.1절의 한 문장씩, `demo-pack.md`의 두 자리, `hbs_cli.md` 21.7절의 한 문장.
- gate의 Paths 단계가 base 이후 284개를 모두 허가했다. 작업 트리는 깨끗하다.
- 상태: 끝남. 계획 7.1절 행 j2의 기준(대화록, 메시지 `variants.lines`, 데모 대화록)이 모두 있다.

**한 일**

1. **대화록 여덟**(`hbs_wire.md` 20.1절의 표). 첫 줄은 모두 `hbs-transcript 1 bundle B`다.
   - 실제 시뮬레이터가 답하는 여섯: `s1_boot`(75줄), `s2_flash`(63), `s3_cycle`(95), `suite`(161), `pair`(41)는 `fixtures/s2/transcripts/`에, `demo_fan`(67)은 `fixtures/s2/demo/transcripts/`에 있다.
   - 재생 상대의 각본 `stream_faults`(72줄)는 행 j1의 요청 3을 그대로 따랐다(20.5절의 표).
   - 시뮬레이터만의 시험 `sim_streams`(49줄, 계획 1.3절)는 예제 프로젝트의 `ecu_a`로 띄운다(20.6절).
   - `demo_fan_limit`은 자식을 띄우지 않으므로 대화록이 없다.
2. **메시지 변형 줄** `fixtures/s2/transcripts/variants.lines`(첫 줄 `hbs-lines 1 bundle B`, 그다음 40줄, 20.7절).
   - 부록 C 3.2.4절이 든 모양을 모두 담는다. 29b가 묶음 A에 더한 멤버도 담는다: `as`의 일곱 철자와 모르는 철자, `ratings`의 내용, 채널 `twin`.
   - 모르는 멤버가 든 줄 넷(5줄은 `ratings` 안)과 모르는 철자가 든 줄 다섯을 문서에 목록으로 적었다.
3. **따른 규칙**(`hbs_wire.md` 20.2절에 적었다).
   - `hbs_sim.md` 21.2절의 열기 답: 2단계 `supply@1`은 `groups`와 `ratings`를 싣고, 쌍둥이마다 13.7절의 그룹과 정격을 싣는다. 데모 `cooler`의 정격은 `speed` 최대 5000 rpm이다.
   - 채널이 없는 타입은 열기 답, 안전 계획, 호출, 구독, 안전 답에서 채널 `twin`이다(결정 34절의 1).
   - 구독 id는 `u<k>`다. 메시지의 `through_ns`는 그 순간이다. 한 순간을 나눈 메시지는 이 세션들에 없어서, 마지막 메시지만 `through_ns`를 싣는 규칙이 닿는 자리가 없다.
   - 끼어듦: 한 `> ` 줄 아래의 `< ` 줄은 어댑터가 그 줄을 읽은 뒤 다음 `> ` 줄을 읽기 전에 쓰는 것이다(부록 C 3.2.4절). 그래서 메시지는 그 요청의 답 앞에 선다. 호스트의 `device.credit`(B8)은 메시지마다 하나씩, 그 차례로, 그 교환의 답 뒤이자 다음 요청 앞에 선다.
   - `initialize`의 `manifest_sha256`은 그 실행이 시뮬레이터에 주는 타입 파일의 타입 집합 다이제스트다(`hbs_cli.md` 20.8절의 A11, `hbs_sim.md` 18.1절). `ecu_a`는 std 다섯으로 `b12c447320832abdca7d5a0ae3772441313f554c0149ef5d847c3654de3ddd60`, `rig_a`는 `demo.fan@1`과 `supply@1`로 `16e4ce58ba6e3048d77c794dde35707902d2d750ea1dfe8cd34d6764576541cf`다.
   - 해시한 글은 `target\j2\typeset_*.txt`에 있고 `sha256sum`과 `Get-FileHash`로 따로 셌다. `hbs_simhost`의 새 시험이 `hbs_files::registry_digest`로 다시 셈한다.
4. **시험**(`hbs_wire.md` 20.9절).
   - `hbs_wire/tests/stage_two_transcripts/`(새, 시험 17개): `sessions` 13, `records` 1, `variants` 3. 도구로 `data`(파일과 줄 읽기)와 `shapes`(3절, 4.1절, 17.1절, 17.3절의 멤버 표를 손으로 적은 것)를 둔다. 일반 JSON으로 읽는다(묶음 B 본문은 S2-N12 전까지 골격이다).
   - 기록과의 대응(20.4절): 기준 기록을 `hbs_record::fixtures::TEXT_RUN_<ID>`로 읽어 교환마다 그 기록 줄과 견준다.
   - `hbs_simhost/tests/stage_two_premises/`(새, 시험 1개): 여덟 세션의 `initialize`가, 그 실행의 타입 파일로 `hbs_files::registry_digest`가 셈하는 값을 적는다. 멤버 이름을 글자로 쓰지 않는다.
   - 변이 스물을 넣어, 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다(20.9절의 목록). 다이제스트 변이는 `hbs_simhost`의 시험도 잡았다.
   - 처음에는 이른 멈춤의 묻는 시각을 바꾼 변이(`suite`의 3 s → 2.3 s)를 잡는 시험이 없었다. 그래서 둘을 더했다: `every_early_stop_is_the_one_the_plan_and_the_model_give`(이른 멈춤의 목록과 그 까닭), 그리고 기록 쪽의 두 규칙(끝까지 간 `wait`는 그 끝으로의 `sim.advance`이고, 이른 멈춤 뒤에는 같은 시각을 다시 묻는다).
   - 변이 도구, 백업, 로그는 `target\j2\mut\` 아래다. 되돌린 뒤 `sha256sum -c`로 같음을 보았다.
5. **문서.**
   - `hbs_wire.md` 20절(새): 파일과 입력, 세션의 꼴, 악수의 다이제스트, 기록과의 대응, `stream_faults`, `sim_streams`, `variants.lines`, 만든 방법, 시험, 구현 꾸러미가 닫는 것, 정한 것 일곱. 서두와 17.1절의 "손으로 쓴다"가 20절을 가리키게 했다.
   - `hbs_sim.md`: 22절의 `sim_streams` 줄(20.11절의 6), 26.1절의 대화록 줄(입력은 `hbs_wire.md` 20.1절).
   - `demo-pack.md`: 상태 줄, 3.7절(대화록의 줄 수, 입력, 다이제스트, `cooler`의 열기 답, 이른 멈춤).
   - `hbs_cli.md` 21.7절: `stream_faults`의 각본과 그 끝.
6. **진행.** `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_wire -p hbs_simhost --all-features --all-targets -- -D warnings`는 처음에 `type_complexity` 하나로 멈춰 고쳤다. 핵심 gate는 첫 회에 통과했고 커밋은 그 트리 그대로다.

**만든 방법**

- 세션마다 시간표를 한 번 손으로 썼다. 교환마다 시나리오 글, 모델 둘, 타입 파일, `hbs_sim.md` 13.7~13.10절과 21.2절, `hbs_wire.md` 3절·4절·6.1절·17절, `hbs_engine.md` 5절·16절, `hbs_cli.md` 6.5절·21절에서 정했다.
- `target\j2\gen_tr.py`(커밋하지 않았다)가 그 시간표에서 바이트를 적었다. 기준 기록을 읽어 옮기지 않았고 제품 코드를 부르지 않았다. 셋째 step의 알아듣지 못한 항목만 `stream_faults_raw.lines`의 줄을 그대로 옮겼다.
- 그 뒤에 `target\j2\check.py`(개발용)와 Rust 시험이 대화록을 기록과 견주었다. 일곱 기록 모두 처음부터 맞았다. 행 j1의 시간표와 이 행의 시간표는 따로 쓰였고 같은 이야기를 한다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 없다. 시험을 더하기만 했다(`hbs_wire` 17, `hbs_simhost` 1). 두 시험 대상의 뿌리 파일에는 모듈 한 줄과 문서 주석을 더했다.
- gate의 tests 단계: `test result:` 줄 43개, 통과 1704, 실패 0, 무시 0(행 j1 마무리의 1686에 이 행의 18).

**계획과 달라진 곳과 이유**

1. **시험의 자리.** 계획 7.1절 행 j2의 소유는 fixture 폴더 둘뿐이다. 그러나 행마다 "a self-test per data file"이 있어야 한다. 그래서 1단계 대화록의 자기 시험이 있는 `hbs_wire`에 시험 폴더(`tests/stage_two_transcripts/`)를 두었다. 다이제스트를 셀 수 있는 `hbs_simhost`에도 시험 폴더(`tests/stage_two_premises/`)를 두었다. 둘 다 꾸러미 범위 안이고 다른 행의 파일을 고치지 않는다.
2. **`sim_streams`에 경우 둘을 더했다**(20.11절의 5): 쌍둥이가 내지 않는 스트림의 구독(`unsupported`, H35)과 `device.close` 뒤의 장벽(`rejected`, B3). 계획 1.3절의 다섯만으로는 그 둘의 바이트가 어디에도 없다.
3. **`hbs_sim.md` 22절의 "바이트로 고정한다"를 맞췄다**(20.11절의 6). 같은 절이 `rejected`의 `detail` 글은 계약이 아니라고 한다. 그래서 그 오류 줄은 종류와 비지 않은 `detail`로 견준다.
4. **이름.** 부록 C 3.2.4절의 파일 이름(`boot`, `cycle`, `demo`, `flash`)이 아니라 계획 1.3절의 시나리오 id(`s1_boot`, `s3_cycle`, `demo_fan`, `s2_flash`)를 썼다. 계획이 부록보다 앞선다.

**주도 세션에 넘길 요청**

1. **`hbs_wire.md` 20.11절의 정한 것 일곱을 확인해 달라.** 특히 셋이다.
   - 2: `stream_faults`의 마지막 `sim.advance`에 답이 없고, `u3`의 메시지는 4 s의 `"BYE"` 하나다.
   - 5: `sim_streams`의 입력과 더한 경우 둘.
   - 6: `detail`을 견주지 않는 오류 줄 둘.
2. **행 j3에 넘길 것.**
   - `fixtures/README.md`의 2단계 표에 넣을 것: `fixtures/s2/transcripts/`의 대화록 일곱과 `variants.lines`, `fixtures/s2/demo/transcripts/demo_fan.transcript`.
   - `a_<id>` 대화록의 꼴을 정해야 한다: 이 꼴(`hbs-transcript 1 bundle B`)을 따를지, 1단계 대화록의 재발행이면 그 형식 줄을 둘지.
   - `a_<id>`의 열기 답은 2단계 std `supply@1`의 그룹과 정격을 실어야 한다. `hbs_sim.md` 21.2절에서 1단계 바이트 그대로인 것은 그룹과 정격을 선언하지 않은 쌍둥이뿐이다.
   - `a_<id>`의 `manifest_sha256`은 그 실행의 타입 집합 다이제스트다(1단계 프로젝트의 프로필이 쓰는 타입).
   - `hbs_wire`의 `tests/stage_two_transcripts/`는 이 행의 여덟만 읽는다. `a_` 파일의 자기 시험은 행 j3이 더한다.
3. **S2-N12 지시에 넣을 것.**
   - 같은 바이트 시험에서 빼는 줄: `stream_faults` 44줄(`items.0.note`), `variants.lines` 34, 35, 41줄.
   - `variants.lines` 5줄에서는 `ratings_from_wire`가 `items.0.quality`와 `source`를 모르는 멤버로 낸다.
   - 모르는 철자가 든 줄(20.7절)은 `Known::Unrecognized`로 읽혀 같은 바이트로 쓰인다.
4. **S2-N15 지시에 넣을 것.**
   - 대화록마다의 입력(20.1절). 데모는 단위 입력을 포함한다.
   - `sim_streams`의 credit 기다림: 그 요청 아래에는 줄이 없고, `u1`의 credit 뒤에 메시지와 답이 온다.
   - `detail` 비교(20.11절의 6).
   - 1단계 `sim_faults`가 물러나는 것(26.1절).
5. **S2-N16b 지시에 넣을 것.**
   - `stream_faults`의 일지는 대화록의 `> ` 줄과 같다(credit 줄 넷 포함). 마지막 줄은 답 없는 `sim.advance`다.
   - 상대는 stdin의 끝에서 0으로 끝난다.
   - `log` 한 줄이 `err`에 `hbs: 시뮬레이터 log warn: u1: 1 message dropped`로 보인다.
6. **S2-N14에 알릴 것.** 이 대화록의 `sim.advance` 줄은 두 가지를 담는다(20.4절): 이른 멈춤 뒤에 엔진이 같은 시각을 다시 묻는다(`suite`의 200 ms, `stream_faults`의 3.5 s). 대기의 목표는 표본 순간, 창 끝, `wait`의 끝 가운데 가장 이른 것이다. 엔진이 다른 목표를 고르면 대화록과 기록의 시각이 갈린다.
7. **행 j1의 요청 2**(`credit_exceeded`가 이 호스트에서 닿지 않는다)는 이 행이 바꾸지 않았다. `hbs_cli.md` 21.7절의 "credit 없는 메시지(`stream_faults`)"는 낡은 글이다. 그 판정에 따라 맞춰 달라. 이 행은 그 줄에 각본의 자리만 더했다.

**확인하지 못한 것**

- 실제 시뮬레이터와 재생 상대가 이 줄을 내는지(S2-N15, S2-N16b). 이 행의 가지에서는 계약 24 세계와 묶음 B 본문이 골격이다.
- 묶음 B 본문의 멤버마다의 왕복(S2-N12). 이 행의 시험은 멤버 표와 순서, 모르는 멤버와 철자를 일반 JSON으로 본다.
- G 크레이트는 빌드하지 않았다. 이 행은 G 크레이트가 읽는 파일을 바꾸지 않았다.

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

### 행 h2, 29c
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 197 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 197 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 290 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1230 files outside legacy/ (1228 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 183 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1455 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 돌았고, 커밋은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-h2.log`

### 행 i1, i2
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 213 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 213 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 290 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1231 files outside legacy/ (1229 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 215 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1456 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했고, 커밋 `4c43f0987c8d1068bc4c03646e9b339553c33e13`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-i1i2.log`

### 행 i3
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 230 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 230 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1233 files outside legacy/ (1231 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 229 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1459 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 통과했고, 커밋 `cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-i3.log`

### 행 j1

첫 실행(`c54888f`)의 gate 요약부는 `row-j1-first.md`에 있다(PASS, 240 경로, `test result:` 줄 50개, 통과 1662). 아래는 둘째 실행(마무리)이다.

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 267 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 267 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 509 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1255 files outside legacy/ (1253 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 246 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1498 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 381 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 바뀐 파일을 읽는 크레이트: `hbs_plan`(`checks` 107개, `errors` 셋, `.plan` 열 개), `hbs_record`(`fixtures/s2/runs/`의 기록 여섯·첨부·원문 파일·`variants.lines`, `fixtures/s2/demo/runs/`의 둘), `hbs_script`(`scenarios.txt`, `stream_faults.hbt`). 풀리지 않은 읽는 쪽 없음.
- tests 단계: `test result:` 줄 43개, 통과 1686, 실패 0, 무시 0.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했고, 커밋 `bdb3f2d59df8c1eaacbcff70c71594af37a9da5c`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-j1b.log`

### 행 j2

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 284 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 284 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 532 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1271 files outside legacy/ (1269 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 246 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1528 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 404 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄.
- `Selection` 줄 내용: 주인은 `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`다. crate 항목은 열넷이다.
- 바뀐 파일을 읽는 크레이트: 앞 행들의 `hbs_plan`, `hbs_record`, `hbs_script`, 그리고 이 행의 `hbs_wire`(대화록 여덟과 `variants.lines`), `hbs_simhost`(대화록 여덟). 풀리지 않은 읽는 쪽은 없다.
- tests 단계: `test result:` 줄 43개, 통과 1704, 실패 0, 무시 0.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했다. 커밋 `0d1c223348107f294bdeaa7b2d9b1860e608f20a`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-j2.log`(UTF-16)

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
