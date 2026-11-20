# S2-C3 보고
- rev: 14 | package: S2-C3 | status: done(행 h1, 행 h2와 29c. 행 i1~j3은 각자의 소절을 더한다)
- branch: pkg/S2-C3 | commit: 5578b9052bc5dd59454d7fafd34a9fb9c89a1366(행 h1), 75c8efabc1947cdaf9b7a1d7f6562f4a095f39a6(행 h2와 29c) | gate: PASS(행 h1), PASS(행 h2와 29c)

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
