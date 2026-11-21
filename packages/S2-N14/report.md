# S2-N14 보고
- rev: 14 | package: S2-N14 | status: done
- branch: pkg/S2-N14m | commit: c9e0ad52204ad025031648346981a3c5dc4ee2a6 | gate: PASS (수정 회차, 결정 47). 병합 커밋 47c2663(53aaa6f를 main c2b6662과 합침). 앞 회차: pkg/S2-N14의 53aaa6f(행 r1~r3, 각 gate PASS)

에이전트가 보고 파일을 쓰지 못해 주도 세션이 세 행의 마지막 메시지를 그대로 옮겼다(행마다 한 소절, 그 안의 절 머리는 한 단계 낮췄다). 수용 기준, 설계 결정, gate 출력, 계약과 다른 점, 리드에게 요청은 각 행의 소절 안에 있다.

## 변경 요약

### 수정 회차(결정 47)

에이전트가 보고 파일을 쓰지 못해 주도 세션이 수정 회차 세 행의 마지막 메시지를 그대로 옮겼다. 병합 커밋 `47c2663`, 행 r1 `5f85a10`, r2 `6b2e13d`, r3 `c9e0ad5`.

#### 수정 회차 행 r1 가드와 안전 (커밋 5f85a10740d576da2c1f371a922b440e4c12e9e2, gate PASS)

이 행의 몫(병합, F1, C9(F4·F7 포함), C10, C4, C5, F10)을 모두 고쳤습니다. 핵심 gate는 PASS이고 작업 트리는 깨끗합니다.

- 가지: `pkg/S2-N14m` (`D:\hbstudio-wt\n2`)
- 병합 커밋: `47c26631ff03c244af9a75b00950fc63d00ce55e`
- 수정 커밋: `5f85a10740d576da2c1f371a922b440e4c12e9e2`

##### 결함마다 한 일

**병합.** `git merge --no-ff 53aaa6f`를 했고, 충돌은 `docs/interfaces/hbs_record.md` 19.2절의 두 글머리뿐이었습니다. 두 쪽의 뜻을 다 남겼습니다.
- "바이트" 글머리는 main(S2-N12) 쪽 판입니다.
- "넘기지 않은 워터마크" 글머리는 이 꾸러미(행 r2) 쪽 판입니다.
- 커밋 메시지는 `S2-N14: S2-N14(53aaa6f)를 main(c2b6662)과 합침`과 귀속 줄입니다. 병합한 트리는 고치지 않은 채 컴파일되었습니다.

**F1 (차단): 고침.** `guard.rs`의 `regions`에 있던 열린 갈래 `_ => {}`를 없앴습니다.
- 새 `declared_values`가 16.11절 4번의 앞쪽에서 모든 인자 값을 선언된 타입(`of_type`)과 범위(`within`)에 댑니다.
- 값이 타입과 맞는 것으로 확인된 주소 인자와 이미지 인자만 `Write`(주소 값 또는 경로)로 영역 점검에 넘어갑니다.
- 영역 점검은 이제 값의 모양을 보지 않습니다. 선언과 다른 타입의 값(정수 주소, 글 이미지)은 `arg_unfit`으로 거부되고, 영역 점검, 신원 읽기, 호출 어느 것도 일어나지 않습니다(fail-closed).

**C9: 고침.** 같은 점검이 동작 호출과 읽기 호출의 모든 인자에 섭니다. 글자, `$dut`, 기본값, 슬롯을 가리지 않습니다.
- **거부 낱말.** 맞는 기존 낱말이 없어 새 낱말 `arg_unfit` 하나만 더했습니다.
  - 기록 쪽(`hbs_record`): `RefusalError::ArgUnfit(Vec<UnfitArg>)`, `UnfitArg { from, got }`.
  - 전송 쪽(`hbs_wire`): `"error":"arg_unfit","refusal":[{"from","got"}]`의 쓰기와 읽기. 항목이 없으면 쓰지 않습니다.
  - 문서: `hbs_record.md`의 2절, 4.3절, 18.1절과 `hbs_wire.md`의 8절, 19.1절.
- **F4.** `repeat $n`의 회차가 0..=`MAX_REPEAT`의 정수가 아니면 그 노드의 오류입니다. 0회나 상한으로 깎지 않습니다.
- **F7.** `duration_now`는 음수, ns 정수배가 아닌 값, `u64` ns를 넘는 시간을 노드의 오류로 봅니다. `wait`, `wait until`의 `timeout`, 창의 길이·지연·`for`에 섭니다.
  - 창의 시간은 노드가 시작할 때, 동작을 보내기 전에 봅니다.
  - 노드의 오류 꼴은 16.25절 8의 "오류로 값을 내지 못한 이름"과 같습니다: 판정 줄은 오류이고, 본문과 `setup`은 `stopped_on_error`로 멈추고, `teardown`은 이어갑니다.
  - 값이 없는 슬롯을 창의 시간으로 쓰면 이제 X3대로입니다. 전에는 `lost_place`(`UnexpectedInput`)로 멈췄습니다.

**C10: 고침.** `EngineError::Unsupported { role, member, cause: UnsupportedCause::SafeVerbParams }`를 더했습니다.
- 맞춤의 모든 `ContextMismatch` 뒤에, 계획의 역할 차례로 첫 역할의 안전 동작이 필수 매개변수를 선언하면 이 답입니다. 기본값이 있는 매개변수는 해당하지 않습니다.
- `hbs_cli/src/text.rs`의 글은 `hbs: 쓸 수 없음(<role>.<member>: 이 판의 엔진은 필수 매개변수가 있는 안전 동작을 부르지 않는다)`이고, 그 단위 시험 사례와 `hbs_cli.md` 8.4절 행을 더했습니다.

**C4: 고침.** `roles_to_open(plan, registry, dut)`로 바꿨습니다.
- 이 함수는 `Engine::new`와 같은 맞춤을 하고, 엔진이 받지 않을 계획에는 같은 오류로 답합니다.
- 도는 부분에 `destructive` 동작이 있으면 `[identify]` 조건의 `Operand::Reading`이 읽는 역할을 엽니다.
- `hbs_cli` 코드에는 `roles_to_open`을 부르는 곳이 아직 없습니다(호스트는 `plan.roles()`를 엽니다, S2-N16b의 몫). 그래서 `hbs_cli.md` 20.7절의 11 글만 맞췄습니다.

**C5: 고침.** `guard::subscription`이 사건 읽기나 스트림의 그룹을 봅니다.
- 거부된 구독은 호스트에게 묻지 않습니다. 그 `subscribe` 줄은 `t`와 `clock`이 없고, 결과는 `not_sent`, 자세한 것은 `{kind: group_not_offered, text: <그룹>}`입니다.
- 스트림 번호는 씁니다. 그 구독을 보는 관찰자는 E2대로 판정 불가(관측 공백)가 되고, `start`는 그 자세한 것으로 실패합니다(H3).
- 문서: `hbs_engine.md` 16.11절의 "구독"과 `hbs_record.md` 5.4절에 한 행씩 더했습니다.

**F10: 고침(시험).** 영역 끝에 걸친 이미지 구간과 `Unreadable` 사실의 사례를 더했습니다.

##### 고친 파일
- 엔진: `crates/hbs_engine/src/{guard.rs, walk.rs, fit.rs, engine.rs, lib.rs}`
- 엔진 시험: `crates/hbs_engine/tests/stage_two/{guard.rs, declarations.rs, mod.rs, scenarios.rs}`, 새 파일 `slots.rs`. 하네스에 `Case::plan_registry`를 더했고, `started_for`와 `Served::started`가 레지스트리와 프로필을 받습니다.
- 기록: `crates/hbs_record/src/{event.rs, lib.rs}`, `crates/hbs_record/tests/record_answers/mod.rs`
- 전송: `crates/hbs_wire/src/{line_write.rs, line_read.rs}`, `crates/hbs_wire/tests/{record_answers/mod.rs, generated/stage_two.rs}`
- 명령줄: `crates/hbs_cli/src/text.rs`
- 문서: `docs/interfaces/{hbs_engine.md (2절, 3절, 16.9, 16.11, 16.19, 16.26/28/30 답 표시, 16.29 표, 새 16.31절), hbs_record.md, hbs_wire.md, hbs_cli.md}`

##### 새 시험과 잡는 변이
각 변이는 실제로 넣어 돌렸고 모두 잡혔습니다(m01~m18, m06 제외). 도구와 로그는 `D:\hbstudio-wt\n2\target\r1\mut\`에 있습니다.

| 시험 | 잡는 변이 |
|---|---|
| `guard::an_address_or_image_argument_of_another_type_is_refused` | 선언된 값 점검 무시(m01), 주소·이미지에 아무 값 받기(옛 열린 갈래, m18) |
| `guard::an_image_across_a_region_or_unreadable_is_refused` | 첫 구간만 봄(m15), `unreadable`을 `missing`으로(m16), 구간을 첫 주소로만 봄(m17) |
| `guard::a_subscription_of_a_group_not_offered_is_not_asked_for` | 읽기 구독의 그룹 점검 없음(m09), 스트림 구독의 그룹 점검 없음(m10) |
| `guard::a_destructive_call_opens_the_roles_its_identity_reads` | 신원 역할을 열지 않음(m11), destructive가 없어도 엶(m12) |
| `slots::an_argument_a_let_filled_is_held_against_its_declared_type_and_range` | 점검 무시(m02), 범위 무시(m03) |
| `slots::a_reading_argument_a_let_filled_is_held_against_its_declared_type` | 읽기 호출의 점검 없음(m04) |
| `slots::a_repeat_count_outside_zero_to_max_repeat_is_the_nodes_error` | 0으로 깎기(m05) |
| `slots::a_time_a_let_read_below_zero_is_the_nodes_error` | 0 ns로 깎기(m07), 창의 시간을 시작 때 보지 않음(m08) |
| `declarations::a_safe_verb_with_a_required_parameter_is_not_run` | 필수 매개변수 놓침(m13), 기본값 있는 매개변수까지 거부(m14) |
| `hbs_record` `the_refusal_of_an_unfit_argument_has_its_own_spelling` | 다른 거부와 같은 철자 |
| `hbs_record` `an_action_refused_by_a_check_of_stage_2_is_an_error_of_its_test` (`arg_unfit` 추가) | fold가 그 거부를 통과로 접음 |
| `hbs_wire` `every_refusal_of_the_stage_two_guard_...` (`arg_unfit` 사례와 거절 셋) | 손으로 쓴 바이트와의 왕복 어긋남 |
| `hbs_wire` 생성기(`any_refusal`) | 왕복 속성 |

m06(`MAX_REPEAT` 상한 필터 제거)는 넣으면 시험이 1,000,001회차를 돌게 되어 돌리지 않았습니다. 그 사례는 MAX_REPEAT+1로 시험에 들어 있습니다.

##### 계획이나 계약과 달라진 곳
- `roles_to_open`의 모양이 바뀌었습니다(C4대로). `EngineError`에 갈래 하나와 `UnsupportedCause`가 더해졌습니다(C10, C-5라 `hbs_cli`의 match를 맞췄습니다).
- **"원인과 함께"를 다 채우지 못했습니다.** 판정 줄이 없는 노드(`wait`, `repeat`)의 오류에는 원인을 적을 기록 줄의 꼴이 없습니다. 새 낱말은 C9의 거부 하나만 허락되었으므로 줄을 더하지 않았습니다. 기록에는 그 값을 채운 `let` 줄과 `stopped_on_error`만 남습니다(16.31절 요청 1).
- **C5의 기록 꼴은 제가 고른 것입니다.** `subscribe` 줄의 결과 표에는 `refused`가 없어, B8(`stream_budget`)처럼 `not_sent`와 자세한 것으로 적었습니다. 자세한 것의 kind는 기존 거부 철자 `group_not_offered`를 그대로 썼습니다(`hbs_record.md` 5.4절에 행 추가).

##### 주도 세션에 넘길 요청
1. `tools\policy`는 고칠 것이 없습니다. 새 전송 키는 없습니다(`refusal`, `from`, `got`은 기존 키). `arg_unfit`은 키가 아니라 오류 철자이고, 두 목록 어디에도 들지 않습니다. 스캔은 통과했습니다.
2. 판정 줄이 없는 노드의 오류에 원인을 적을 줄의 꼴을 정해 주십시오(16.31절 요청 1, 16.26절 요청 2와 같은 빈자리).
3. 거부된 구독의 꼴(`not_sent`와 자세한 것)을 확인해 주십시오. 그 관찰자는 E2대로 판정 불가이고, 같은 가드 거부라도 호출 쪽은 오류입니다(16.31절 요청 2).
4. 안전 동작의 기본값을 정해 주십시오. 엔진은 해제와 저장하는 안전 계획에서 안전 동작을 인자 없이 부르고 선언된 기본값도 채우지 않습니다. std 팩의 안전 동작에는 매개변수가 없어 지금은 닿지 않습니다(16.31절 요청 3).
5. 행 r3(C8)은 `UnsupportedCause`에 파생 읽기 갈래 하나와 `hbs_cli/src/text.rs`의 match 갈래 하나를 더하면 됩니다.
6. gate 첫 실행은 scans 단계에서 실패했습니다: 보조 함수 이름 `window_times`가 금지어 `window_time`에 걸렸습니다. `times_of_windows`로 바꾼 뒤 통과했습니다.

##### gate 요약부 원문 (`D:\hbstudio-wt\n2\target\r1\gate2.log`)
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=c2b666265d236c667d9cfb1a9830b23f9500f94c; 38 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 38 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 327 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 602 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1472 files outside legacy/ (1470 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 21 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_record, hbs_wire]; crate entries [hbs_cli, hbs_record, hbs_wire, hbs_run_store, hbs_simhost]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 944 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 449 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 182 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.56s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.30s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 172 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 수정 회차 행 r2 판정과 흐름 (커밋 6b2e13dc47c43485e89358fd057e68d59d3e05fc, gate PASS)

이 행의 몫(F2, F3, F8, F9, C2, C3, C6, C7, F11, F12)을 모두 고쳤습니다. 핵심 gate는 PASS이고, 그 트리 그대로 커밋했습니다. 작업 트리는 깨끗합니다.

- 가지: `pkg/S2-N14m` (`D:\hbstudio-wt\n2`), r1 커밋 `5f85a10` 위
- 커밋: `6b2e13dc47c43485e89358fd057e68d59d3e05fc`

##### 결함마다 한 일

**F2 (주요): 고침.** 멈춤을 대신하던 다섯 자리를 `walk.rs`의 `first_stop`과 `stop_now` 두 곳으로 모았습니다.
- **같은 순간의 오류나 위반.** `on fail continue`에서 기다리던 실패는 그 step만 멈춥니다. 그래서 같은 순간의 오류나 감시 위반이 본문을 멈추고, 흐름(`stopped_on_error`, `stopped_on_watch`)과 미평가의 이유를 정합니다.
- **`on fail stop`.** 먼저 온 것이 이유를 정합니다(5.5절 "이유는 먼저 온 실패를 따른다").
- **곧바로 멈춤이 먼저 왔을 때.** 스트림이 낸 곧바로 멈춤(`halt`)이 먼저 왔으면, 뒤에 기다리는 멈춤을 두지 않습니다. 기다리는 멈춤이 먼저 있었으면 `halt`가 그것을 접어 넣습니다.
- **(다).** 멈춤을 한 번 쓰면 `halt`와 `stopping`을 둘 다 비웁니다. 그래서 교환이 `done`이 아니어도 먼저 온 위반 하나가 흐름과 모든 `leave`를 정하고, 남은 멈춤이 빈 본문을 다시 멈추지 않습니다.
- **같이 고친 것.** 노드 사이(`Work::Start`)에서 멈출 때 시작하지 않은 노드의 판정 줄이 미평가에서 빠지던 것도 고쳤습니다(`frame_current`).

**F3 (주요): 고침.** 이름이 값을 갖지 못하는 이유를 그것을 멈춘 것에 맞췄습니다.
- `run_stop`이 돌지 않은 `let`(남은 노드, 반복의 몸, 열린 창에서 값을 얻지 못한 창 안 `let`, setup이 멈춘 본문)에 멈춤의 이유를 적습니다. 앞의 실패면 `Missing(Failed)`, 앞의 오류면 `Missing(Errored)`입니다.
- 값 없는 이름 때문에 돌지 않은 노드의 `let`(`unfilled`→`forget`)과, 인자나 거르개가 값 없는 이름인 창 안 `let`(`open_windows`)도 같은 이유를 받습니다.
- 그래서 (가)는 B가 `not_evaluated:earlier_failure`이고 흐름이 `ran_to_end`입니다. (나)는 teardown이 미평가(앞의 실패)입니다.

**F8 (경미): 고침.** `arm`이 무장할 때 정해진 감시의 판정을 돌려줍니다. 위반이나 오류는 본문 구역의 첫 노드 앞에서 본문을 멈추고(`stopped_on_watch`, 본문의 줄은 모두 미평가), teardown이 돕니다. E2의 판정 불가는 아무것도 멈추지 않습니다.

**F9 (경미): 고침.** `judge.rs`에서 표본 하나의 교환 구간이 `D` 이상이어도 통과가 아닙니다.
- 다음 표본이 이어 붙으면 그 표본에서 통과합니다.
- `je`까지 그런 줄이 없으면, 덮음이 온전할 때 판정 불가(표본 부족)입니다(`lone`).

**C2: 고침.** 사건 판정 줄의 `through`는 그 줄을 무장한 장벽 자신의 워터마크(장벽의 엔진 시계 끝) 위의 것일 때만 씁니다. 아니면 쓰지 않습니다. 장벽 앞 메시지가 지닌 더 높은 워터마크는 장벽의 것이 아니므로 씁니다. 표본 없음의 "오르지 않음"은 그대로입니다. 기준 기록 일곱은 바뀌지 않고 같습니다.

**C3: 문서.** 16.15절의 `port_lost_in_stream` 행을 5.8절의 3으로 고쳐 읽는다고 적었습니다. 판정 줄은 없고 흐름 `port_lost`입니다. 코드는 이미 그대로였습니다.

**C6: 고침.** `stream.rs`의 `found`가 자리를 먼저 봅니다. 구간과 겹치지 않는 항목은 거르개 필드가 없어도 판정하지 않습니다.

**C7: 문서.** 16.3절에 적었습니다. 구현은 그대로입니다.

**F11 (경미): 고침(시험).** `call_event_window`에 사례를 더했습니다. 감시로 먼저 구독한 스트림에서 호출의 마지막 답과 창의 장벽에 맞는 항목이 끼어들어도, 줄은 400 ms에서 통과합니다.

**F12 (경미): 고침(시험).** `a_capture_takes_the_lines_of_its_stream`에 감시의 스트림 `s1` 메시지를 섞었습니다. 잡기는 `s2`의 것만 가집니다.

##### 고친 파일
- `crates/hbs_engine/src/{walk.rs, stream.rs, judge.rs}`
- `crates/hbs_engine/tests/stage_two/{runs.rs, streams.rs}`
- `docs/interfaces/hbs_engine.md`: 16.3, E4, L2, T2, X3, 16.13, 16.15의 두 행, 16.25의 2/8/14, 16.27의 3/6/7/18, 16.28의 4/5에 주석을 달았고, 새 16.32절을 더했습니다.
- `docs/interfaces/hbs_record.md`: 237행 `through` 한 문장

##### 기존 시험의 기대를 바꾼 곳 (C2)
아래 셋은 `through=0`을 지웠습니다.
- `absence_nothing_observed`(두 사례)
- `unknown_earlier_bound`
- `an_event_watch_violated_while_an_action_is_answered`의 감시 줄

##### 새 시험과 잡는 변이
17개 변이를 모두 실제로 넣어 돌렸고 모두 잡혔습니다. 도구, 목록, 로그는 `D:\hbstudio-wt\n2\target\r2fix\mut\`에 있습니다.

| 시험 | 잡는 변이 |
|---|---|
| `runs::an_error_at_the_instant_of_a_fail_stops_the_body_under_continue` (F2 가) | m01: `continue`의 기다리던 실패가 먼저 온 멈춤이 됨 |
| `streams::a_watch_violated_with_a_window_fail_of_its_instant_stops_the_body` (F2 나) | m02: 같은 순간 창 줄의 실패가 먼저 온 위반을 대신함 |
| `streams::a_watch_violated_after_a_window_fail_of_its_instant_keeps_the_fail_first` | m01; m16: 곧바로 멈춤이 앞서 기다리던 실패를 버림 |
| `streams::a_watch_violated_before_an_action_fails_is_the_one_stop` (F2 다) | m03: 쓴 뒤 남은 `halt` |
| `runs::a_let_a_fail_left_unrun_is_not_evaluated_where_it_is_read` (F3 가, 나) | m04: `run_stop`이 돌지 않은 `let`을 비운 채 둠 |
| `runs::a_let_of_a_node_that_did_not_run_gives_no_value_for_its_reason` | m13: `unfilled`의 `let`; m14: 레벨 창 `let`; m15: 사건 창 `let` |
| `streams::an_event_watch_violated_while_the_watches_are_armed_stops_the_body` (F8) | m05: 무장 중의 위반이 아무것도 멈추지 않음; m12: 시작하지 않은 노드의 줄이 빠짐 |
| `runs::a_hold_of_one_long_sample_is_no_pass` (F9) | m06: 표본 하나로 통과; m07: `je`에서 실패로 판정 |
| `streams::an_item_outside_the_window_is_not_held_against_the_filter` (C6) | m08: 거르개를 자리보다 먼저 봄 |
| `absence_nothing_observed`, `unknown_earlier_bound` (C2) | m09: 장벽 자신의 워터마크를 `through`로 씀 |
| `call_event_window` (F11) | m10b: 창의 장벽이 걸린 동안 넘겨진 항목을 창의 것으로 셈 |
| `a_capture_takes_the_lines_of_its_stream` (F12) | m11: 모든 스트림의 메시지를 잡음 |

변이 m10(B13의 `seq <= mark_seq` 제거)은 `an_item_numbered_before_the_barrier_is_no_evidence`가 잡고, `call_event_window`는 잡지 못합니다. 호출 창의 줄은 장벽이 걸린 동안 아직 무장되지 않기 때문입니다. 그래서 `call_event_window`가 잡는 변이는 m10b로 적었습니다. "창을 호출 앞에 무장함"은 간단한 변이로 만들 수 없어 돌려 보지 못했습니다.

**도구 결함과 그 처리.** 첫 gate는 tests 단계에서 FAIL했습니다. 원인은 코드가 아니라 제 변이 도구였습니다.
- 도구가 원본을 `Copy-Item`으로 되돌릴 때 옛 수정 시각이 함께 복원되었습니다. 그래서 cargo가 m16 변이로 빌드한 산출물을 최신으로 보고 다시 빌드하지 않았습니다.
- 도구가 되돌린 뒤 시각을 새로 찍게 고쳤습니다.
- 그 뒤 깨끗한 빌드로 시험 191개가 통과했고, 변이 17개를 다시 모두 돌려 같은 결과를 얻었습니다. 소스 해시가 되돌리기 전과 같은 것도 확인했습니다. 마지막으로 gate를 다시 돌려 PASS를 얻었습니다.

##### 계획이나 계약과 달라진 곳
- 공개 표면은 그대로입니다. 새 기록 키와 전송 키는 없습니다. 바뀐 것은 판정 줄이 `through`를 쓰는 조건뿐입니다(C2).
- 16.32절의 1행 "`on fail continue`의 실패는 본문을 멈추게 한 것이 아니다"와 4행(무장 중의 위반)은 제 읽기입니다.
- F3에서 not_done이 창 안 `let`을 지우는 것은 넣었다가 뺐습니다. teardown에는 반복이 없어(`child-not-allowed`) 관찰할 수 없는 경우라 지운 것과 동작이 같았습니다. 같은 이유로 `started`에서도 뺐습니다.

##### 주도 세션에 넘길 요청
1. 16.32절 1~9행의 확인을 부탁드립니다.
2. **받아들인 결함 밖이라 고치지 않은 것이 하나 있습니다.** 창이 열릴 때 오류로 값을 내지 못한 이름을 읽는 창 줄(레벨, 사건, 이름 관찰)은 오류 판정을 쓰지만 본문이나 setup을 멈추지 않습니다(`open_windows`). 16.25절의 8은 "노드는 문맥의 오류"라 적었습니다. 16.32절의 요청 2에 적었습니다.
3. **두 자리의 꼴이 다릅니다.** 인자가 값 없는 이름인 창 안 `let`은 `verdict let … not_evaluated` 줄을 쓰고, 값 없는 이름 때문에 돌지 않은 동작의 창 안 `let`은 줄이 없습니다. 둘 다 그대로 두었습니다(16.32절의 요청 3).
4. `tools\policy`는 고칠 것이 없습니다.

##### gate 요약부 원문 (`D:\hbstudio-wt\n2\target\r2fix\gate2.log`)
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=c2b666265d236c667d9cfb1a9830b23f9500f94c; 38 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 38 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 327 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 602 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1472 files outside legacy/ (1470 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 21 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_record, hbs_wire]; crate entries [hbs_cli, hbs_record, hbs_wire, hbs_run_store, hbs_simhost]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 944 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 449 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 191 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.68s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.17s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 172 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 수정 회차 행 r3 마무리 (커밋 c9e0ad52204ad025031648346981a3c5dc4ee2a6, gate PASS)

S2-N14 수정 회차 행 r3(마무리)을 끝냈습니다. 이 행의 결함은 모두 고쳤고, F1~F17과 C1~C11은 worktree에 하나씩 대어 보아 빠진 것이 없습니다. 핵심 gate는 `[gate] PASS (core: ...)`이고, 통과한 그 트리를 커밋했습니다. 작업 트리는 깨끗합니다.

- 가지: `pkg/S2-N14m` (`D:\hbstudio-wt\n2`)
- 커밋: `c9e0ad52204ad025031648346981a3c5dc4ee2a6`
- gate 로그: `D:\hbstudio-wt\n2\target\r3\gate1.log`
- 변이 도구와 결과: `D:\hbstudio-wt\n2\target\r3\mut\` (`mutations-all.json`, `results-final.txt`, `results-f13.txt`)

**report.md는 쓰지 못했습니다.** Write 도구가 "Subagents should return findings as text, not write report files"로 거부했습니다. 지시대로 넣을 내용 전체를 아래 A~C에 둡니다. 다른 길로 우회하지 않았습니다.

---

##### A. report.md 머리의 두 줄(2, 3행)을 바꿀 글

```
- rev: 14 | package: S2-N14 | status: done
- branch: pkg/S2-N14m | commit: c9e0ad52204ad025031648346981a3c5dc4ee2a6 | gate: PASS
```

##### B. `## 변경 요약`의 맨 앞에 넣을 절

##### 수정 회차(결정 47)

검토(`review.md`, `53aaa6f`, 수정 필요, 차단 1)의 결함과 계약의 문제를 주도 세션이 결정 47절로 판정했습니다(`fix.md`). 세 행이 차례로 고쳤고, 행마다 핵심 gate를 통과시켜 커밋했습니다. 재검토는 없습니다.

- 자리: `D:\hbstudio-wt\n2`, 가지 `pkg/S2-N14m`, main `c2b6662`에서 시작했습니다. 범위 파일의 base는 `c2b666265d236c667d9cfb1a9830b23f9500f94c`입니다.
- 커밋(차례대로):
  - 병합: `47c26631ff03c244af9a75b00950fc63d00ce55e` (`S2-N14: S2-N14(53aaa6f)를 main(c2b6662)과 합침`)
  - 행 r1 가드와 안전: `5f85a10740d576da2c1f371a922b440e4c12e9e2`
  - 행 r2 판정과 흐름: `6b2e13dc47c43485e89358fd057e68d59d3e05fc`
  - 행 r3 마무리: `c9e0ad52204ad025031648346981a3c5dc4ee2a6` (머리의 커밋)

#### 병합

`git merge --no-ff 53aaa6f`로 합쳤습니다. 충돌은 `docs/interfaces/hbs_record.md` 19.2절의 두 글머리뿐이었고, 두 쪽의 뜻을 다 남겼습니다.
- "바이트" 글머리는 main(S2-N12) 쪽 판입니다.
- "넘기지 않은 워터마크" 글머리는 이 꾸러미 쪽 판입니다.
- 병합한 트리는 고치지 않은 채 컴파일되었습니다(행 r1).

#### 결함마다 한 일

| # | 등급 | 한 일 | 행 |
|---|---|---|---|
| F1 | 차단 | 고침. `guard.rs` 영역 점검의 열린 갈래 `_ => {}`를 없앴습니다. 16.11절 4번의 앞쪽에서 보내는 모든 인자 값을 선언된 타입과 범위에 댑니다. 타입이 맞는 주소 값과 경로 값만 영역 점검으로 갑니다. 다른 타입의 값(정수 주소, 글 이미지)은 `arg_unfit`으로 거부되고, 영역 점검도 신원 읽기도 호출도 없습니다(fail-closed) | r1 |
| F2 | 주요 | 고침. 멈춤을 대신하던 다섯 자리를 `walk.rs`의 `first_stop`과 `stop_now`로 모았습니다. `on fail continue`의 기다리던 실패는 그 step만 멈춥니다. 그래서 같은 순간의 오류나 위반이 본문을 멈추고 흐름과 미평가의 이유를 정합니다. `on fail stop`에서는 먼저 온 것이 이유입니다. 한 번 쓴 멈춤은 `halt`와 `stopping`을 둘 다 비웁니다(실패 방식 (다)) | r2 |
| F3 | 주요 | 고침. 멈춤 때문에 돌지 않은 `let`에 그 멈춤의 이유를 적습니다: 앞의 실패면 미평가(앞의 실패), 앞의 오류면 오류입니다. 남은 노드, 반복의 몸, 열린 창의 창 안 `let`, `setup`이 멈춘 본문이 그렇습니다. 값 없는 이름 때문에 돌지 않은 노드의 `let`도 같습니다 | r2 |
| F4 | 주요 | 고침(C9). `repeat $n`의 회차가 0..=`MAX_REPEAT`의 정수가 아니면 그 노드의 오류입니다. 0이나 상한으로 깎지 않습니다 | r1 |
| F5 | 주요 | 고침. 속성은 "워터마크가 `je`에 닿음"을 판정 줄의 `through`에서 읽지 않고 따로 셈합니다. 셈하는 값은 셋입니다: 판정 줄 앞 `event` 줄의 실행 시계 워터마크(B16 (a)), 장벽 자신의 것(b), 포트가 `je` 앞에 물은 대기에 답한 시각(c). 통과는 그 값을 `through`로 적어야 합니다. 고치다가 생성기의 약점도 찾았습니다: "빈틈 없이 워터마크가 `je` 아래"인 실행을 사실상 짓지 못했습니다(그런 실행은 언제나 빈틈이나 `je` 위의 워터마크를 지녔습니다). 그래서 첫 바이트로 깨끗한 실행(빈틈과 `Raw` 없음)과 워터마크가 앞서지 않는 실행을 고르게 했고, 세 쪽에 닿는 고정 사례를 두었습니다 | r3 |
| F6 | 주요 | 고침(C8). 파생 읽기를 관찰하는 계획은 `Engine::new`와 `roles_to_open`이 `Unsupported { role, member: <읽기>, cause: DerivedReading }`으로 받지 않습니다. `hbs_cli`의 글은 `hbs: 쓸 수 없음(<역할>.<읽기>: 이 판의 엔진은 파생 읽기를 읽지 않는다)`입니다. 맞춤은 파생 읽기를 선언에 대 봅니다: 그 타입의 읽기, 등급, 인자를 봅니다. 인자는 추출기의 입력이고 거르개가 아닙니다. 필드가 없으면 읽기 자신의 이름으로 봅니다. 실패 방식의 "같은 꼴"인 사건 읽기의 `always`는 결정 47절이 답을 정하지 않아 `ContextMismatch` 그대로 두었습니다(요청 1) | r3 |
| F7 | 경미 | 고침(C9). 음수, ns 정수배가 아닌 값, `u64` ns를 넘는 시간은 그 노드의 오류입니다(`wait`, `wait until`의 `timeout`, 창의 길이·지연·`for`). 창의 시간은 동작을 보내기 전에 봅니다 | r1 |
| F8 | 경미 | 고침. 무장 중에 정해진 감시의 위반과 오류는 본문의 첫 노드 앞에서 본문을 멈춥니다(`stopped_on_watch`). 그 뒤 `teardown`이 돕니다 | r2 |
| F9 | 경미 | 고침. 표본 하나의 교환 구간이 `D` 이상이어도 통과가 아닙니다. 다음 표본이 이어 붙으면 그 표본에서 통과합니다. `je`까지 없으면 판정 불가(표본 부족)입니다 | r2 |
| F10 | 경미 | 고침(시험). 영역 끝에 걸친 이미지 구간과 `Unreadable` 사실의 사례를 더했습니다 | r1 |
| F11 | 경미 | 고침(시험). `call_event_window`에 호출의 마지막 답과 창의 장벽 사이에 끼어든 항목을 넣었습니다 | r2 |
| F12 | 경미 | 고침(시험). 잡기 시험에 다른 스트림(`s1`)의 메시지를 섞었습니다 | r2 |
| F13 | 경미 | 고침. 결정성 시험을 `the_scenarios_run_the_same_each_time`으로 바꿔 두 번이 아니라 여덟 번 돌립니다. 문서 주석은 잡지 못하는 것(같은 순간 사이의 도착 차례)을 잡는다고 하지 않습니다. 해시 집합 차례에 기댄 안전화는 두 번짜리 시험에서 두 번 넣어 한 번 놓쳤습니다(변이 f13) | r3 |
| F14 | 경미 | 고침. `stream_faults`의 `Started`를 대화록의 `device.open` 답(`rpc:2`~`rpc:5`)에서 손으로 적은 열기로 짓습니다(차례, 채널, 그룹, 정격). 차례는 `roles_to_open`의 답과 견주고, 쌍둥이의 `World::opened`는 쓰지 않습니다 | r3 |
| F15 | 경미 | 고침(시험). `the_events_of_the_settling_at_time_0_reach_no_subscription`을 더했습니다. 모델에 조건 없는 `emit`(`uart`의 `EARLY`)을 넣고, 지은 세계가 그 사건을 지녔음을 먼저 보입니다. 그다음, 첫 요청이 `uart.line`을 구독하는 실행에 그 메시지가 없고 `never`가 통과함을 봅니다 | r3 |
| F16 | 경미 | 고침. 쓰지 않는 코드를 없앴습니다: `walk.rs`의 `let _ = handles;`와 `_cx`, `runs.rs`와 `scopes.rs`의 `let _ =`와 그 import입니다. 하네스의 `Port::subscribe`에서는 어느 포트도 쓰지 않던 두 매개변수를 뺐습니다. `Port::feed`의 기본 구현은 `let _ =` 대신 `_` 매개변수를 씁니다 | r3 |
| F17 | 경미 | 고침. 이 절의 gate 출력은 요약부 원문입니다. 행 r3(`53aaa6f`) 소절에 붙일 원문은 아래 C입니다 | r3 |

#### 계약의 문제마다 한 일

| # | 결정 47절 | 한 일 | 행 |
|---|---|---|---|
| C1 | 행 r1의 읽기를 받아들임 | 문서. 그 자리를 결정 47절의 C1로 적었습니다(결정 41절의 3 (a)를 고친 것): `hbs_engine.md` 16.10절의 H2, `hbs_record.md` 14절의 49, `fold.rs`와 `walk.rs`의 주석. 동작은 그대로입니다 | r3 |
| C2 | `through` 없음 | 고침. 장벽 자신의 워터마크 위일 때만 `through`를 씁니다 | r2 |
| C3 | 5.8절의 3 | 문서. 16.15절 | r2 |
| C4 | 표면을 넓힘 | 고침. `roles_to_open(plan, registry, dut)`. 부르는 자리는 S2-N16b의 몫입니다 | r1 |
| C5 | 구독도 그룹 점검 | 고침. 결과는 `not_sent`, 자세한 것은 `group_not_offered`입니다 | r1 |
| C6 | 자리가 먼저 | 고침. `stream.rs`의 `found` | r2 |
| C7 | 구현대로 | 문서. 16.3절 | r2 |
| C8 | 파생 읽기의 정직한 갈래 | 고침. 위 F6 | r3 |
| C9 | 슬롯 값의 실행 때 영역 | 고침. 새 거부 낱말은 `arg_unfit` 하나입니다. F4와 F7도 여기에 듭니다 | r1 |
| C10 | 같은 갈래 | 고침. 행 r1이 `UnsupportedCause::SafeVerbParams`를, 행 r3이 `DerivedReading`을 더했습니다 | r1, r3 |
| C11 | S2-N16b의 몫 | 하지 않았습니다(범위 밖). 16.30절 요청 3에 결정의 답을 적었습니다 | - |

#### 행 r3이 고친 파일

- 엔진: `crates/hbs_engine/src/{engine.rs, fit.rs, walk.rs}`
- 엔진 시험: `crates/hbs_engine/tests/harness/mod.rs`, `crates/hbs_engine/tests/stage_two/{properties.rs, scenarios.rs, streams.rs, runs.rs, scopes.rs}`
- 명령줄: `crates/hbs_cli/src/text.rs`(갈래 하나와 그 단언)
- 기록: `crates/hbs_record/src/fold.rs`(주석만)
- 문서:
  - `docs/interfaces/hbs_engine.md`: 상태 줄, 2절, 3절, 16.2절의 2, 16.10절 H2, 16.14절, 16.19절 표, 16.27절 16, 16.28절 1·2, 16.29절 2·4와 멤버 표, 16.30절 1·3, 16.31절 요청 4, 새 16.33절
  - `docs/interfaces/hbs_cli.md`: 8.4절의 행 하나
  - `docs/interfaces/hbs_record.md`: 14절의 49

#### 새 시험과 잡는 변이

변이는 모두 실제로 넣어 돌렸습니다. 도구와 로그는 행마다 아래에 있습니다.
- r1: `D:\hbstudio-wt\n2\target\r1\mut\`
- r2: `D:\hbstudio-wt\n2\target\r2fix\mut\`
- r3: `D:\hbstudio-wt\n2\target\r3\mut\`

행 r3:

| 시험 | 잡는 변이(결과) |
|---|---|
| `properties::a_never_passes_only_on_complete_coverage` (F5) | 여섯 모두 잡힘: p1 `adapter` 시계의 워터마크를 셈, p2 대기가 닿은 시각을 세지 않음(B16 (c)), p3 `je`에 닿지 않은 워터마크로 통과, p4 `seq` 빈틈을 넘어 통과, p5 `Raw` 항목을 넘어 통과, p6 판정한 워터마크 대신 `je`를 적음 |
| `properties::the_property_meets_a_pass_a_gap_and_a_short_watermark` (F5) | p2, p3, p4가 잡힘. 셋째 고정 사례는 깨끗한 실행에서 900 ms 읽기가 `je` 너머에 답하는 경우입니다: 워터마크 900 ms, 판정 불가(관측 공백) |
| `streams::a_derived_reading_is_not_run_and_always_on_an_event_does_not_fit` (C8) | 잡힘: c1 인자를 거르개로 보고 필드를 찾음(고치기 전의 맞춤), c2 파생 읽기를 돌림 |
| `streams::a_derived_reading_with_a_field_is_not_run_either` (C8) | c2가 잡힘 |
| `streams::a_derived_reading_is_answered_after_the_fit` (C8) | c1, c2, c3이 잡힘. c3은 파생 읽기를 맞춤 앞에 보는 변이입니다 |
| `scenarios::the_scenarios_run_the_same_each_time` (F13) | f13(`safe_order` 밖의 역할을 해시 집합 차례로 안전화)을 세 번 넣어 세 번 잡힘 |
| `scenarios::stream_faults_gives_the_reference_lines` (F14) | 잡힘: f14a 대화록 열기에서 `main`의 그룹 `protection`을 뺌, f14b `main`의 전압 정격을 30 V에서 10 V로 바꿈 |
| `scenarios::the_events_of_the_settling_at_time_0_reach_no_subscription` (F15) | f15(지은 세계의 사건을 버리지 않음)가 잡힘 |
| `hbs_cli` `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4` | `DerivedReading`의 글이 8.4절과 다르면 짐 |

행 r1과 행 r2의 시험과 변이는 두 행의 보고 그대로입니다.
- 행 r1: m01~m18. m06은 1,000,001회차를 돌게 되어 돌리지 않았고, 그 사례는 `MAX_REPEAT`+1로 시험에 있습니다.
- 행 r2: m01~m16과 m10b. m10은 `an_item_numbered_before_the_barrier_is_no_evidence`가 잡습니다.

#### 계약과 다른 점, 남은 것

- 표면:
  - `EngineError::Unsupported`와 `UnsupportedCause { DerivedReading, SafeVerbParams }`를 더했습니다(C8, C10). C-5라 `hbs_cli`의 match를 맞췄습니다.
  - `roles_to_open`이 레지스트리와 프로필을 받습니다(C4).
  - 거부 낱말 `arg_unfit` 하나를 더했습니다(C9). 새 기록 키와 전송 키는 없습니다.
- 판정 줄이 `through`를 쓰는 조건이 바뀌었습니다(C2).
- 판정 줄이 없는 노드(`wait`, `repeat`)의 오류에는 원인을 적을 줄의 꼴이 없습니다(요청 2).
- 행마다 고른 자리와 꼴은 `hbs_engine.md`에 있습니다: 16.31절(r1), 16.32절(r2), 16.33절(r3).
- 받아들인 결함 밖이라 고치지 않은 것이 둘 있습니다.
  - 창이 열릴 때 오류인 창 줄은 본문을 멈추지 않습니다(16.32절 요청 2).
  - 돌지 않은 창 안 `let`의 줄이 자리마다 꼴이 다릅니다(16.32절 요청 3).

#### 의존성과 lock 변경

없음.

#### 리드에게 요청

1. **사건 읽기의 `always`**(F6의 "같은 꼴", 16.28절 요청 2, 16.33절 요청 1)
   - 계획기는 창 안 `always uart.line …`와 `watch always uart.line …`을 받습니다. 엔진은 E9대로 `ContextMismatch`로 받지 않습니다.
   - 그래서 사용자는 `hbs: 내부 결함: 계획의 역할 uart이 선언과 맞지 않는다`를 봅니다. "내부 결함"은 틀리지 않지만 "선언과 맞지 않는다"는 까닭이 아닙니다.
   - 결정 47절이 이 자리를 정하지 않아 바꾸지 않았습니다. 정직한 답은 계약 25의 진단(계획기의 거부)이고, 이 꾸러미의 범위 밖입니다.
2. **판정 줄이 없는 노드의 오류의 원인**(16.31절 요청 1): 그 원인을 적을 줄의 꼴을 정해 주십시오.
3. **거부된 구독의 꼴**(16.31절 요청 2): `not_sent`와 자세한 것 `group_not_offered`를 확인해 주십시오.
4. **안전 동작의 기본값**(16.31절 요청 3): 엔진은 안전 동작에 선언된 기본값을 채우지 않습니다. std 팩에서는 닿지 않습니다.
5. **창이 열릴 때 오류인 줄**과 **돌지 않은 창 안 `let`의 두 꼴**(16.32절 요청 2, 3)을 정해 주십시오.
6. 16.31절 1~8행, 16.32절 1~9행, 16.33절 1~7행을 확인해 주십시오.
7. `tools\policy`는 고칠 것이 없습니다. 새 기록 키와 전송 키가 없습니다.
8. C11은 결정대로 S2-N16b의 몫이라 하지 않았습니다.

#### gate 출력

행 r3(`c9e0ad52204ad025031648346981a3c5dc4ee2a6`)의 요약부 원문입니다(`D:\hbstudio-wt\n2\target\r3\gate1.log`). 행 r1과 r2의 원문은 두 행의 보고에 있습니다(`target\r1\gate2.log`, `target\r2fix\gate2.log`).

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=c2b666265d236c667d9cfb1a9830b23f9500f94c; 38 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 38 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 327 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 602 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1472 files outside legacy/ (1470 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 21 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_record, hbs_wire]; crate entries [hbs_cli, hbs_record, hbs_wire, hbs_run_store, hbs_simhost]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 944 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 449 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.96s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 193 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.68s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.12s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 172 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

##### C. F17: 행 r3(`53aaa6f`) 소절의 "#### gate 출력" 밑에 더할 글

앞의 글은 지우지 않습니다. 아래는 `D:\hbstudio-wt\n2\target\gate-r3.log`의 요약부 원문입니다.

(수정 회차 F17: 위 블록은 원문이 아니었다. 아래가 `target\gate-r3.log`의 요약부 원문이다.)
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=41d55e6bcf1ffcfd3c2e9627f0dfbd72975d50ac; 29 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 29 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 314 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 597 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1422 files outside legacy/ (1420 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 67 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_record]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 792 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 389 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 173 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 126 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### 행 r1 노드와 범위 (커밋 ed70ccccb0186aaed981713f2cee4f3d07fa2a8b, gate PASS)

I could not write `D:\hbstudio-wt\coord\packages\S2-N14\report.md`: the tool refused to create a report file. The brief says to put the content in this message when the file write is blocked, so the whole report is below.

Row r1 is done. The core gate passed (`[gate] PASS (core: ...)`) and that exact tree is committed as `ed70ccccb0186aaed981713f2cee4f3d07fa2a8b` on `pkg/S2-N14`, with a clean working tree. Some engine paths still answer `NotInThisStage`: plans that observe an event reading, and the inputs `Marked` and `Stream`. The brief allows this at the end of r1, and rows r2 and r3 take them over.

- rev: 14 | package: S2-N14 | status: done (행 r1. 행 r2, r3이 뒤를 잇는다)
- branch: pkg/S2-N14 | commit: ed70ccccb0186aaed981713f2cee4f3d07fa2a8b | gate: PASS

#### 변경 요약

### r1 노드와 범위

- **커밋:** `ed70ccccb0186aaed981713f2cee4f3d07fa2a8b` (`S2-N14: 물결 4, hbs_engine 1: 계약 25의 노드와 범위(...)`), base `41d55e6`. 22 files.

**한 일**

- **1단계 낮춤을 없앴다.**
  - `src/fit.rs`는 계약 25의 계획 IR을 낮추지 않고 그대로 선언에 대 본다.
    - 역할의 위치에 따른 안전 상태(`safe_for`)와 쪽에 따른 효과(`effect_of`).
    - 읽기와 스트림의 인자, 폴 주기, `[identify]` 조건의 묶음(F35의 기본값 채움 포함).
  - 1단계 모양(`Program`, `Node`, `TestExpr`)과 16.2절의 골격 점검(선택, 선언 넷과 `safe_order`·그룹, 열기의 정격·그룹)이 없어졌다.
  - 실행은 새 모듈 둘이 계획 IR 위에서 한다.
    - `src/walk.rs`: 범위 틀, 노드, 창, 감시, 멈춤, 해제.
    - `src/value.rs`: 계획 값 풀이, 슬롯, `[identify]` 값 묶음.
  - `src/run.rs`에는 실행 단계(안전 계획, 걸음, 끝 안전화, 포트 잃음)와 입력의 짝만 남았다.
- **범위와 흐름(S1~S5).**
  - 파일 범위: `file_setup`·`file_teardown`의 `enter`·`leave`, 단계는 그 첫 줄.
  - 선택:
    - 고른 테스트만 돈다.
    - 고른 테스트가 없는 파일은 아무것도 돌지 않는다.
    - 모두 건너뛴 파일은 파일 범위가 돌지 않는다.
  - 건너뜀은 `skipped`와 그 이유로 쓴다.
  - 파일 `setup`이 실패하면 테스트마다 `file_setup_failed`이고 파일 `teardown`은 돈다.
  - `step`, `call`.
  - `repeat`·`for each`: 회차마다 `iteration` 범위를 열고, 줄의 경로 뒤에 `iter:<i>`를 넣고, 차례·수·변수를 적는다.
  - `on fail stop`과 `continue`.
  - 멈추면 돌지 않은 판정 줄에 미평가를 쓰고, 열린 범위를 안쪽부터 `leave`한다.
- **창과 폴링 줄(레벨).**
  - 창이 붙는 자리: 동작, `start`, `call`, 블록 자리.
  - 지연 창, `full`, 한 줄 아래 창 여럿(W1, W2).
  - `never`(L1), `for D`(L2, `hold`).
  - `let`: 창 안(X2), 창 밖(X1), 값 이름 읽기(X3).
  - `wait until`(X4).
  - 레벨 감시(T1~T3, `stopped_on_watch`).
  - 비교에 `+-`, `contains`, `matches`(양 끝 고정 와일드카드)를 더했다.
- **자원과 해제(H1~H3).**
  - 쌍의 보유를 잡고 푼다.
  - `start`는 (역할, 스트림)마다 구독 하나다(`Effect::Subscribe` / `Input::Subscribed`, `subscribe`·`resource` 줄).
  - `stop`·`attach`(`not_started` 포함).
  - 범위 끝의 해제: 새것부터, 가드를 지나는 안전 동작, `release`. 핸들은 단계 없는 `resource` 줄로 놓는다.
  - 해제 자리:
    - 테스트: `teardown` 뒤 `leave` 앞.
    - 파일: 파일 `teardown` 안, 그 `leave` 앞.
    - `teardown`이 없는 파일: 마지막 테스트 뒤(결정 41절의 3 (a)).
  - `hbs_record/src/fold.rs`는 그 마지막 자리만 받도록 고쳤다. 단계가 가리키는 파일 범위, 단계가 없으면 마지막으로 나간 파일 범위의 것으로 접는다. 시험 하나를 더했다.
- **가드(16.11절 전부).**
  - 효과 등급과 대상: `allow_unguarded`, `[identify]`가 있을 때만 `destructive`.
  - 그룹: 동작과 읽기 모두.
  - 묶음.
  - 정격으로 좁힌 실제 한계: 정격이 최대를 정하면 `limit` `rating`.
  - 영역, 이미지 사실.
  - 사전 조건: 가드가 거부한 읽기의 원인은 `read_refused`.
  - 신원(F7): 조건을 모두 읽은 뒤 가른다.
    - 불일치: 두 값, 고장 `identity_mismatch`, 안쪽부터 `stopped_on_error`, 끝 안전화.
    - 확인 불가: 다음 `destructive` 호출이 다시 읽는다.
  - 엔진이 내는 모든 읽기가 가드의 읽기 점검을 지난다.
  - 거부된 호출은 번호를 받지 않는다(`Cleared` → `CheckedCall`, 짓는 곳은 여전히 `guard.rs`).
- **끝 안전화(16.12절).**
  - `safe_order`가 저장 차례와 안전화 차례를 정한다.
  - 보내는 것이 없는 역할: 항목 없는 안전 계획과 `nothing`, `safe`·`end_state`는 없다.
  - 확인 읽기의 "모름" 낱말은 지령됨(확인 불가)이나 알 수 없음이다.
- **`roles_to_open`(16.9절):** 도는 부분이 쓰는 역할과 아무 줄도 쓰지 않는 역할을 연다. `Started`는 정격과 그룹을 받는다.
- **단언:** `src/lib.rs`에 컴파일 때 단언 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`(결정 31절의 9).
- **남은 `NotInThisStage`(16.2절의 새 글).**
  - 사건 읽기를 관찰하는 계획.
  - 이 판이 모르는 꼴. 맞춤보다 먼저 답하고 역할을 대지 않는다(S1-11 F5).
  - `Input::Marked`, `Input::Stream`.
  - 그래서 `hbs_cli`의 `text.rs`와 `hbs_cli.md`는 고치지 않았다.
- **시험.**
  - `tests/stage_two/`를 동작의 시험으로 바꿨다. 모듈: `mod.rs`, `forms`, `runs`, `scopes`, `guard`, `declarations`.
  - std 팩과 `ecu_a` 쌍둥이 위에서 글로 지은 계획을 돌리고, 줄마다 짧게 적은 글로 견준다.
  - 하네스에 `Effect::Subscribe`와 `Twin::opened`(그룹·정격), `on_subscribe`를 더했다. 1단계 기대는 그대로다.
  - `tests/fitting/`의 행 d2 시험 하나를 새 답(`..._fits_by_its_position`)으로 옮겼다.
  - `tests/inputs/`의 탐침에 구독 갈래 하나를 더했다.
- **확인(커밋한 시험은 아니다):** `runnable_s2_flash()`(이미지 사실 실음)와 `runnable_pair()`(`with_selected(vec![0,1])`)를 쌍둥이 포트로 돌렸다. `events_s2_flash()`, `events_pair()`의 몸과 줄마다 같았다.
- **변이 셋:** 해제를 잡은 차례로, `continue`의 멈춤을 회차로, `for`의 줄이 빈틈을 넘어 이어짐. 저마다 시험이 잡는 것을 보고 되돌렸다.

**계획과 달라진 곳과 이유**

- **결정 23절의 16: 계약 24의 멤버마다 엔진이 따르기 시작한 것.**
  - 읽기 인자: 맞춤이 이름과 필수를 보고, 모든 읽기가 `args`를 싣고 적는다.
  - 기본값 인자: 결합이 채운 `PlanValue::Default`를 보낸다. `[identify]` 조건은 맞춤이 기본값을 채운다.
  - 그룹 멤버: 가드 2번과 읽기 점검.
  - 정격: 가드 4번.
  - 상태 쌍: 보유와 해제.
  - "모름" 낱말: 판정, 감시, `wait until`, `let`, 신원, 끝 상태.
  - 그 밖에 따르기 시작한 것:
    - `SafeDecl::ByRole`·`None`, `EffectDecl::BySafeSide`.
    - 스트림(`start`).
    - `flash_regions`와 `[image]`.
    - `[identify]`, `allow_unguarded`, `safe_order`.
  - 사건(`ReadingClass::Event`)만 아직 따르지 않는다. 그런 계획은 `NotInThisStage`이고 소리 없이 버리지 않는다(행 r2).
- **행 r1의 몫을 넘은 것.**
  - 영역 점검과 신원: `destructive` 호출의 차례 안이라 함께 썼다.
  - `start`의 구독: H3 사례에 필요해 이 행에서 썼다.
  - 잡기(`Capture`)와 잡은 줄의 수는 행 r2다. 이 행에서 수는 0이다.
- **읽기 17가지:** 계약이 정하지 않아 고른 것을 `hbs_engine.md` 16.25절에 적었다. 계약의 빈자리는 16.26절이다.
- **문서.** `hbs_engine.md` 상태, 3절, 4.4절, 16.2절(새 글), 16.10절 H2(해제 줄의 단계와 자리), 16.19절, 16.21절, 16.25·16.26절(새로). `hbs_record.md` 14절의 49.

**주도 세션에 넘길 요청:** 아래 "리드에게 요청"의 1~6.

#### 수용 기준별 근거

행 r1의 몫만 적는다. 기준 2와 3, 기준 5의 `NotInThisStage` 없앰은 행 r2, r3이다.

**기준 1: 3.4.4절의 행마다 사례**

- 창(`stage_two/runs.rs`): `delayed_window_samples_from_d_plus_the_delay`, `full_window_ends_at_its_end`, `two_windows_run_together`, `block_window_counts_from_where_the_run_is`, `call_window_counts_from_the_end_of_the_call`.
- `hold_*`: `a_hold_passes_at_the_end_of_its_run`, `a_hold_cut_by_a_sample_that_does_not_hold_fails`, `a_hold_cut_by_a_gap_is_inconclusive`, `a_hold_shorter_than_the_period_with_one_sample_is_too_few`.
- `let_*`: `let_outside_a_window_names_the_value_it_read`, `a_let_whose_read_fails_errs`, `a_let_in_a_window_takes_the_first_sample`, `a_let_in_a_window_without_a_value_errs`, `a_condition_over_a_weak_let_is_inconclusive`.
- `wait_until_*`: `wait_until_proceeds_at_the_first_holding_sample`, `wait_until_that_times_out_fails`.
- `scope_*`(`scopes.rs`): `on_fail_continue_runs_the_next_step`, `a_failed_file_setup_fails_every_test_and_runs_the_file_teardown`, `a_skipped_test_runs_nothing`, `nested_loops_write_their_rounds`.
- `watch_*`: `a_watch_that_holds_passes_when_it_is_disarmed`, `a_watch_violated_in_a_wait_stops_the_body`(`continue`에서도), `a_watch_with_a_gap_is_inconclusive_when_disarmed`.
- `release_*`: `a_holding_left_at_the_end_of_a_test_is_released`, `holdings_are_released_newest_first`, `a_holding_of_the_file_setup_is_released_at_the_end_of_the_file`, `a_release_that_fails_is_a_cleanup_failure`, `a_handle_not_started_and_a_handle_left_running`.
- 끝 안전화(`declarations.rs`): `safe_order_declared`, `safe_order_partial`, `confirm_not_known`, `position_sends_nothing`.
- 가드(`guard.rs`): `identity_mismatch`, `identity_unreadable`, `identity_mismatch_after_unverifiable`, `region_unreadable`, `group_not_offered`, `rating_refused`.

**기준 4: 넘어온 것마다 시험, 16.2절의 선언마다 본문 사례**

- 쌍: `release_*`.
- `not_known`: `a_not_known_word_makes_a_condition_neither_true_nor_false`, `a_confirm_read_that_is_not_known_is_never_a_failure`, 신원의 `not_known` 경우.
- `[identify]`: `guard.rs`의 신원 사례 전부, `without_identify_a_destructive_call_is_refused`.
- `allow_unguarded`: `allow_unguarded_lets_the_named_call_through`.
- 그룹: `a_member_of_a_group_not_offered_is_refused`.
- 정격·그룹을 알린 열기: `an_open_that_reports_ratings_or_groups_is_taken`.
- 선택: `a_selection_runs_the_selected_tests_and_opens_their_roles`.
- F7: `a_mismatch_after_an_unverifiable_condition_is_a_mismatch`.
- F35: `a_verified_identity_lets_the_destructive_call_through`(`mask` 기본값).
- 결정 31절의 9: `lib.rs`의 컴파일 때 단언.
- 결정 41절의 3 (a)·(b): 위 파일 해제 시험, `hbs_record/tests/part_b/`의 `a_release_after_the_last_test_of_a_file_without_teardown_is_the_files`, H2와 14절의 49의 글.
- C7: 시험의 포트는 쌍둥이가 알린 그룹·정격을 준다.
- 결정 33절의 5, C10, C12, C13, E7은 스트림의 것이라 행 r2다.

**기준 5: 하류와 gate**

- `hbs_cli`의 시험이 고치지 않은 채 통과한다.
- 1단계의 프로세스 없는 사례가 기대를 고치지 않고 통과한다.
- 핸들 상태(H3)는 실행(`Walk`) 전체에 하나다. 그래서 파일 `setup`이 시작한 핸들도 그 파일의 테스트에서 `stop`·`attach`로 찾는다.
- 핵심 gate PASS.

#### 설계 결정과 이유

- **계획 IR을 그대로 걷는다.** `Run`은 입력마다 복제된다. 그래서 틀은 노드를 복사하지 않고 경로(뿌리와 자식 번호)로 가리킨다.
- **폴링 줄은 한 일정이다.** 감시, 창의 줄, `wait until`을 시간 차례로, 한 순간에서는 줄 차례로 읽는다. 1단계 창의 답과 같다.
- **멈춤 함수는 하나다.**
  - 본문의 실패: `stop`이면 본문 전체, `continue`면 가장 안쪽 `step`. 오류, 감시 위반, `setup`의 통과 아닌 판정도 같은 함수다.
  - 틀을 안쪽부터 풀며 미평가와 `leave`를 쓴다.
  - 창 줄의 실패·판정 불가는 그 순간의 읽기를 마친 뒤 멈추고, 그 밖은 곧바로 멈춘다.
- **가드 차례:** 효과 → 그룹 → 묶음 → 실제 한계 → 영역 → 사전 조건 읽기 → 신원 → 호출. 번호는 지난 호출에만 준다.
- 나머지는 `hbs_engine.md` 16.25절의 표(1~17)다.

#### gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=41d55e6bcf1ffcfd3c2e9627f0dfbd72975d50ac; 23 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 23 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 313 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 597 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1418 files outside legacy/ (1416 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 89 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_engine, hbs_record]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 787 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 389 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 계약과 다른 점, 남은 것

- **행 r2의 몫:**
  - 사건 읽기의 관찰자, 감시, `let`.
  - 장벽(`Mark`/`Marked`), `Stream`, 워터마크, E1~E10.
  - `Capture`와 잡은 줄의 수, V5.
  - 3.4.4절의 스트림 행.
  - 구독 표(`walk::Subscription`)와 폴링 일정은 그 자리로 두었다.
- **행 r3의 몫:**
  - 시나리오 다섯과 데모, 바깥 팩, 속성.
  - `NotInThisStage`와 `hbs_cli/src/text.rs`의 그 갈래, `hbs_cli.md` 8.3·8.4절의 행을 없앰.
- `hbs_cli`의 파일은 고치지 않았다.

#### 의존성과 lock 변경

없음.

#### 리드에게 요청

1. **`roles_to_open`과 `[identify]`(16.26절의 1).**
   - `roles_to_open(plan)`은 계획만 받는다. 그래서 `[identify]`의 조건도 동작의 효과 등급도 모른다.
   - 그 결과 `[identify]`만 읽고, 돌지 않는 부분만 쓰는 역할은 열리지 않는다. 그 신원 읽기에 엔진은 `UnexpectedInput`으로 답한다.
   - 표면을 넓힐지, 사전 점검이 그 실행을 거절할지 정해 주기 바란다.
2. **값 없는 이름을 읽는, 판정 줄 없는 노드(16.26절의 2).**
   - 동작, 대기, `start`, 반복은 줄 없이 돌지 않는다.
   - 그 사실을 보일 기록 줄의 꼴이 없다(정직성 규칙 2).
3. **`start`의 인자(16.26절의 3):** `Effect::Subscribe`에 인자 자리가 없다.
4. **알 수 없는 꼴의 최종 답(16.26절의 4):** `NotInThisStage`가 없어진 뒤 계획 7.4절의 "역할 없는 오류 갈래"를 무엇으로 할지 정해 주기 바란다.
5. **확인할 것:**
   - `hbs_engine.md` 16.25절의 읽기 1~17.
   - 16.2절의 새 글.
   - 16.10절 H2의 해제 줄의 단계와 자리.
   - `hbs_record.md` 14절의 49와 fold의 새 자리.
6. **행 r3에 넘길 것:**
   - 시나리오 시험은 `runnable_pair()`에 `--tag pair`의 선택(`with_selected(vec![0, 1])`)을 실어야 기준과 같다.
   - `runnable_s2_flash()`에는 이미지 사실(`app`, 영역 안의 구간)을 실어야 한다.
   - 쌍둥이 열기는 하네스의 `Twin::opened`(`World::opened`의 그룹·정격)를 쓴다.

Files are in `D:\hbstudio-wt\n2`:
- crates\hbs_engine\src\walk.rs
- crates\hbs_engine\src\value.rs
- crates\hbs_engine\src\fit.rs
- crates\hbs_engine\src\guard.rs
- crates\hbs_engine\src\judge.rs
- crates\hbs_engine\src\run.rs
- crates\hbs_engine\tests\stage_two\
- crates\hbs_record\src\fold.rs
- docs\interfaces\hbs_engine.md

### 행 r2 스트림 (커밋 802568ccd366c857a45560e761de0b14899a6189, gate PASS)

The harness would not let me write `D:\hbstudio-wt\coord\packages\S2-N14\report.md` ("Subagents should return findings as text"). brief.md says to put the content in the last message when the file cannot be written, so the report body follows. It is meant for the "변경 요약" → "### r2 스트림" subsection and the sections after it. Row r1 (`ed70ccc`) had not written that file either. I read what r1 left from `hbs_engine.md` 16.2, 16.25 and 16.26.

```markdown
- rev: 14 | package: S2-N14 | status: done (행 r2. 행 r3이 남았다)
- branch: pkg/S2-N14 | commit: 802568ccd366c857a45560e761de0b14899a6189 | gate: PASS

#### 변경 요약

### r2 스트림

- **커밋:** `802568ccd366c857a45560e761de0b14899a6189` (`S2-N14: 물결 4, hbs_engine 2: 스트림(구독, 장벽, 워터마크, 사건 관측자, 끼어들기 속성)`), 행 r1의 `ed70ccc` 위.
- **한 일.**
  1. `src/stream.rs`(새): 구독의 상태(seq의 이어짐 B12, 실행 시계의 워터마크 B16 (a)(b)(c)), 사건 읽기를 관찰하는 줄 `EventLine`. 무장 E1/E2, B13(`mark_seq` 이하는 창 이전), 증거 구간 E3, 거르개와 고른 필드 E4, 덮음 E5, `expect`·`never`·창 안 `let`의 판정 E6/E7/X2, 약한 근거 E8, "모름" L5, 약한 오른쪽 X3, `watch never`의 풀기 T3, 판정 줄의 `through`. 줄마다 메모리는 상수다(센 수, 첫 정하는 항목, 본 것, 깨진 덮음).
  2. `src/run.rs`:
     - `Input::Marked`: `mark_seq`는 `done`일 때만 있다.
     - `Input::Stream`: `done`인 구독만, 지금 이상의 `at`. `event` 줄에 받은 `through`/`through_raw`를 그대로 쓴다(C10). `at`은 메시지의 순간이다(C12).
     - `Pending::Mark`.
     - V5: 대기 뒤에 `Stream`이 있었을 때만 이른 `TimeReached`를 받는다. 엔진 시계보다 이른 것은 받지 않는다.
     - B16 (c): 시뮬레이션 실행의 `TimeReached`가 모든 구독의 워터마크다.
     - 포트를 잃을 때 걸린 장벽의 줄.
  3. `src/walk.rs`:
     - 무장: 동작의 창(가드의 선언 점검 뒤, 사전 조건 읽기 앞), 블록 창, 호출 창, `start`의 창, 감시.
     - 감시의 닫는 장벽(T3).
     - 레벨 줄과 사건 줄을 한 차례로 담는 `Watcher`.
     - 메시지를 줄 차례로 나눔(W2), 잡기 `Effect::Capture`(H4).
     - 스트림이 낸 멈춤의 미룸: `halt`, `stopping`.
     - `je`에 닿은 사건 줄의 끝 판정, 그 `je`를 대기 목표에 넣음.
  4. `src/fit.rs`:
     - 사건 읽기의 관찰을 받는다. 파생 읽기는 `NotInThisStage`다.
     - 설계가 사건 읽기를 두지 않는 자리는 그 역할의 `ContextMismatch`다: 창 밖 `expect`, `wait until`, 창 밖 `let`, 창 안 `always`/`for`, `watch always`.
     - 사건 읽기의 인자는 거르개여야 한다.
  5. `src/judge.rs`: `Judgement::through`. `engine.rs`, `port.rs`: 문서 주석.
  6. 시험:
     - `tests/stage_two/streams.rs`(30개).
     - `tests/stage_two/properties.rs`: 3.4.4절의 속성과 두 쪽에 닿는 고정 사례.
     - 하네스: `Effect::Mark`(마지막 seq로 답함), `Effect::Capture`(`Ran::captures`), `Port::feed`/`Feed`(답 앞의 스트림 메시지), `Case::{mark,feed,run_probed}`.
     - `tests/inputs/`의 묶음 B 탐침 셋.
     - `stage_two/mod.rs`: 시나리오 계획 여섯을 받음, 아무도 묻지 않은 묶음 B 입력은 `UnexpectedInput`.
     - `forms.rs`: 사건 관찰자를 받고 맞춤을 거침.
  7. 문서: `hbs_engine.md`(상태, 3절, 4.4절, 16.2절, 16.19절, 16.24절 6과 16.26절의 덧글, 새 16.27절 읽기 18개, 새 16.28절 요청 5개). `hbs_record.md`의 낡은 한 문장.
- **확인(커밋하지 않음).** 16.14절의 쌍둥이 스트림 포트를 시험 안에 짜서 여섯 시나리오를 돌렸다: `s1_boot`, `s2_flash`(이미지 사실과 함께), `s3_cycle`, `suite`, `pair --tag pair`, `demo_fan`. 이 엔진이 `events_<id>()`의 몸과 줄마다 `==`인 줄을 낸다. 시나리오는 행 r3의 몫이라 커밋하지 않았다. 행 r3이 그대로 쓸 수 있게 `D:\hbstudio-wt\n2\target\r2_handover\streaming.rs`(하네스 하위 모듈)와 `check_scenarios.rs`(`tests/stage_two/` 모듈)에 두었다. `stream_faults`(각본 포트)와 `trace_s3_cycle()`의 견줌은 하지 않았다.
- **변이.** 각각 잡혔다:
  - B16 (c) 없앰: 11개 시험.
  - `seq <= mark_seq`를 `<`로: `an_item_numbered_before_the_barrier_is_no_evidence`.
  - 다른 시계의 `through`를 셈: `foreign_clock_watermark`.
  - "본 것" 없이 표본 없음: `absence_nothing_observed`.
  - 약한 출처 점검 없앰: `weak_item`.
  - 도구와 백업은 `target\` 아래에 두었다.
- **계획과 달라진 곳과 이유.**
  1. `NotInThisStage`가 둘 남는다(16.2절): 이 판이 모르는 꼴(행 r1 요청 4), 파생 읽기(`console.number`). 추출기의 문법이 문서에 없어 지어내지 않았다.
  2. `absence_without_watermark`, `fail_without_watermark`, `foreign_clock_watermark`, `absence_nothing_observed`는 같은 창의 레벨 줄 읽기를 `je` 너머에 답해 지었다. 시뮬레이션 실행에서는 대기의 답이 언제나 `je` 이상의 워터마크다(B16 (c)).
  3. 창이 열리기 전에 온 항목이 정한 판정 줄은 창이 열릴 때 쓴다(16.27절의 3). 판정 줄의 `window`가 `d`를 알아야 해서다.
- **결정 23절의 16(이 행 몫).** 계약 24의 "사건"을 엔진이 따르기 시작했다:
  - 사건 읽기의 관찰(`Reading::class` `Event`).
  - 거르개 인자(`Param::filter`).
  - 기본 필드(계획이 실은 `ObservedReading::field`).
  - 스트림이 `records`하는 읽기(잡기의 구독).
  - 사건 필드의 "모름"(L5).
  - 파생 읽기(`Reading::derived`)는 따르지 않는다. 버리지 않고 `NotInThisStage`로 보인다.

#### 수용 기준별 근거

1. **3.4.4절 스트림 행.** `tests/stage_two/streams.rs`:
   - 장벽과 워터마크: `event_pass_early`, `event_before_barrier`, `absence_without_watermark`, `absence_nothing_observed`, `fail_without_watermark`, `seq_gap`, `foreign_clock_watermark`.
   - 항목: `edge_item`, `unknown_earlier_bound`, `raw_item`, `weak_item`.
   - 무장 실패: `mark_failed`, `subscribe_failed`.
   - 사건 줄의 창: `delayed`, `full`, `two`, `block`, `call`.
   - 사건 감시: 대기 중 위반, 동작 답 중 위반, 풀 때 통과, 풀 때 빈틈.
   - 사건 `let`: 값, 실패, 공백.
   - 그 밖: `stream_outside_window`, `port_lost_in_stream`, 잡기, B13, 거르개.
   - 레벨 행(`hold_*`, `wait_until_*`, `scope_*`, `release_*`)은 행 r1의 시험이다.
2. **시나리오.** 행 r3의 몫. 위 "확인"대로 맞음. `the_scenario_plans_are_taken`이 계획 여섯을 받는다.
3. **속성.** `stage_two::properties::a_never_passes_only_on_complete_coverage`(256 사례) + `the_property_meets_a_pass_and_a_gap`.
4. **넘어온 것.**
   - C10: `foreign_clock_watermark`의 `through_raw`.
   - C12: `event_pass_early`의 `@300`.
   - C13: `seq_gap`의 `through=1000`.
   - E7의 주석: `weak_item`, `two_event_windows`.
5. **`NotInThisStage`.** 사건 관찰과 `Marked`/`Stream`의 골격을 없앴다. 남은 둘은 16.2절. 하류 `hbs_cli`의 시험은 gate에서 통과했다.

#### 설계 결정과 이유

`hbs_engine.md` 16.27절(1~18). 코드의 갈래:

- 스트림이 정한 판정은 그 자리에서 쓴다. 멈춤은 섹션에 미룬다:
  - `stopping`: 창 줄의 실패와 판정 불가. 그 순간의 읽기를 마친 뒤 멈춘다.
  - `halt`: 오류와 감시 위반. 걸린 교환의 답 뒤 곧바로 멈춘다.
  - 그래서 걸린 호출의 답은 언제나 제 줄을 받는다.
- 창이 열리기 전의 항목은 가장 늦은 넘긴 순간 하나의 요약(`Early`)만 쥔다. 엔진 시계가 뒤로 가지 않고 답의 시작은 지금 이상이므로, 그보다 이른 항목은 모두 창 이전이다. 메모리가 상수로 남는다.
- 무장의 줄은 `Frame::armed`에 둔다. 사전 조건·신원 읽기와 동작의 답을 지나, 창이 열릴 때 (창, 항목) 자리로 옮긴다.
- 사건 줄과 레벨 줄은 창 안에서 한 목록(`Watcher`)이다. 그래서 판정과 미평가 줄의 차례가 줄 차례다.

#### gate 출력

[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N14\scope.txt base=41d55e6bcf1ffcfd3c2e9627f0dfbd72975d50ac; 26 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 26 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 314 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 597 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1421 files outside legacy/ (1419 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 76 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_engine, hbs_record]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 791 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 389 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)

#### 계약과 다른 점, 남은 것

- 행 r3에 남은 것:
  - 시나리오와 데모의 견줌. `stream_faults`는 각본 포트로, 잡기 첨부는 `trace_s3_cycle()`과 견준다.
  - 바깥 팩(계약 30의 레지스트리 fixture).
  - `NotInThisStage`의 끝. 16.26절 요청 4와 16.28절 요청 1에 달렸다. 끝날 때 그 갈래의 `hbs_cli/src/text.rs` 줄과 `hbs_cli.md` 8.3/8.4절 행도 지운다.
- 쌍둥이 스트림 포트는 `target\r2_handover\`에 있다(커밋하지 않음).

#### 의존성과 lock 변경

없음.

#### 리드에게 요청

### r2 (`hbs_engine.md` 16.28절)

1. **파생 읽기의 추출기.** `hbs_catalog.md` 16.4절은 `number`의 패턴 문법이 엔진의 것이라 하는데 `hbs_engine.md`에 없다. 지금은 `NotInThisStage`로 둔다. 그 글(문법, 뽑는 수, 단위, 맞지 않는 줄의 답)이나 다른 답(예: 사전 점검의 거부)이 필요하다.
2. **사건 읽기의 `always`.** 계획기는 창 안 `always`와 `watch always`를 사건 읽기에 받는다(`for`만 `hold-on-event`로 거부한다). E9는 그런 꼴이 엔진에 오지 않는다고 한다. 엔진은 그 역할의 `ContextMismatch`로 받지 않는다. 계약 25의 진단을 둘지 정해야 한다.
3. **그룹 멤버인 사건의 구독.** 16.11절의 2는 호출의 점검이고, 구독은 호출이 아니다. 엔진은 구독에 그룹을 보지 않는다(`stream_faults` 넷째 step의 `main.trip`은 상대가 거절한다). 구독에도 그룹 점검을 둘지 정해야 한다.
4. **네 행을 지은 법(16.27절의 6).**
   - 시뮬레이션 실행에서는 대기의 답이 언제나 `je` 이상의 워터마크다. 그래서 네 행은 레벨 줄의 늦은 답으로 지었다.
   - `absence_nothing_observed`의 "쓸 수 있는 장벽 답 없음"은, 장벽 자신의 워터마크를 "본 것"으로 세지 않는다는 뜻으로 읽었다.
   - 이 읽기를 확인해 주기 바란다.
5. **16.27절 읽기 1~18의 확인.** 특히 2와 3이다:
   - 2: 무장은 가드의 선언 점검 뒤, 사전 조건 읽기 앞이다.
   - 3: 창이 열리기 전에 온 항목이 정한 판정은 창이 열릴 때 쓴다.
```

### 행 r3 시나리오와 마무리 (커밋 53aaa6fe34fe506a39a3686149095b3a189d0013, gate PASS)

I couldn't write the report file D:\hbstudio-wt\coord\packages\S2-N14\report.md: the Write call was refused ("Subagents should return findings as text"). Per the task, the full content follows here. Row r3 is done and committed at 53aaa6fe34fe506a39a3686149095b3a189d0013, and the core gate passed on the committed tree.

- rev: 14 | package: S2-N14 | status: done
- branch: pkg/S2-N14 | commit: 53aaa6fe34fe506a39a3686149095b3a189d0013 | gate: PASS

#### 변경 요약

report.md가 없었으므로 이 행이 AGENTS 8절의 형식으로 새로 만든 내용이다.
- 행 r1(`ed70ccccb0186aaed981713f2cee4f3d07fa2a8b`)과 행 r2(`802568ccd366c857a45560e761de0b14899a6189`)의 소절은 이 파일에 없었고, 이 행은 그것을 지어 쓰지 않았다.
- 두 행이 고른 읽기와 요청은 `docs/interfaces/hbs_engine.md` 16.25~16.28절에 있다. 이 행은 그것을 이어받았다.

### r3 시나리오와 마무리

- 커밋: `53aaa6fe34fe506a39a3686149095b3a189d0013`. `802568c` 위의 커밋 하나다.

**1. 시나리오** (새 파일 `D:\hbstudio-wt\n2\crates\hbs_engine\tests\stage_two\scenarios.rs`)
- 16.14절의 쌍둥이 포트를 시험 안에 짰다(`Served`, `hbs_sim::World` 위). 하는 일:
  - 구독을 받고, `take_events`로 사건을 꺼내 (순간, 구독, 낸 차례)의 메시지로 묶는다.
  - 한 메시지는 32항목까지다. `through`는 한 순간의 마지막 메시지에만 싣는다.
  - 대기는 `next_event_time` 걸음으로 가고, 구독이 받는 항목이 걸린 첫 순간에 멈춘다.
  - 안전 요청은 저장된 항목마다 `invoke` 뒤에 사건을 꺼내 답 앞에 넘긴다.
  - 장벽은 그 구독의 마지막 `seq`로 답한다.
  - 시각 0의 정착 사건은 구독이 없으므로 버린다.
- 이 포트로 돈 결과가 `events_<id>()`의 엔진 줄과 줄마다 같다:
  - `s1_boot`
  - `s2_flash`: 이미지 사실 `app`, `hbs_files.md` 15절의 구간 `0x08000000 ..= 0x0800000F`, `digest_image_ecu_a()`
  - `s3_cycle`: 첨부 `trace_s3_cycle()`까지 같다
  - `suite`
  - `pair`: `--tag pair`, 선택 `[0, 1]`
  - `demo_fan`: 계약 30의 `registry_demo()`, `rig_a`, `sim_rig_a`. 바깥 팩의 타입과 그룹이 돈다(ACC-2.6의 프로세스 없는 부분).
- `stream_faults`는 대화록의 요청을 차례로 대 보는 각본 포트(`Replay`)로 돌렸다. 대화록과 다른 요청이 오면 시험이 진다. 줄은 기준과 같고 끝은 `PortLost`다.
- `demo_fan_limit`:
  - 계획이 돌 수 없다(`into_runnable`이 `Err`). 기준 기록에는 엔진의 줄이 없다(`refused`뿐).
  - 한계가 넓은 프로필로 지은 같은 파일을 `rig_a`로 돌리면, 가드가 정적 거부와 같은 한계 주석으로 거부하고 호출이 없다. 주석은 `limit.fan_speed.max`, 3000 rpm, 3500 rpm, `arg:speed`다.
- 결정성: 같은 입력 두 번에 같은 효과가 나는 시험을 더했다.
- 엔진 본문은 기준 기록과 다르게 답하는 곳이 없어 바꾸지 않았다. 행 r2가 16.27절의 "확인"에 적은 대로다.

**2. 골격 없앰**
- `EngineError::NotInThisStage`를 없앴다(`src/engine.rs`).
- 남았던 두 자리의 답(`src/fit.rs`):
  - 이 판이 모르는 꼴(계약 25의 `#[non_exhaustive]` 갈래): 맞춤 앞에 역할을 대지 않는 `UnexpectedInput { detail }`. 근거는 꾸러미 S2-C 계획 9절의 S1-11 F5 행이다.
  - 파생 읽기(`console.number`)의 관찰: 3절 4번에서 그 줄의 역할로 `ContextMismatch`. 손 지은 선언이 그 읽기에 필드를 달아도 그렇다(`reading_fits`의 `reading.derived.is_none()`).
- `crates/hbs_cli/src/text.rs`에서는 그 갈래의 줄과 `the_engine_and_fold_errors_have_the_words_of_8_4`의 그 단언만 지웠다.
- `docs/interfaces/hbs_cli.md`에서는 8.4절의 `Engine(NotInThisStage)` 행만 지웠다. 8.3절에는 엔진의 행이 없다.
- 시험:
  - `streams.rs`의 파생 읽기 사례를 `ContextMismatch`로 옮겼다(`a_derived_reading_and_always_on_an_event_do_not_fit`).
  - `a_derived_reading_with_a_field_does_not_fit_either`를 더했다.

**3. 컴파일 때 단언**
- `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`는 앞 행이 `crates/hbs_engine/src/lib.rs`에 이미 두었다. 확인만 했다.

**4. 문서** (`docs/interfaces/hbs_engine.md`, 결정 17절의 줄)
- 고친 곳:
  - 상태 줄
  - 2절의 `EngineError`
  - 3절의 맞춤 글
  - 15절 29행
  - 16.1절 W-3
  - 16.2절: 이제 "골격 없음"과 두 답을 적는다
  - 16.15절의 시나리오 글
  - 16.19절 표의 `scenarios` 행
  - 16.21절의 낡은 두 문장
- 답한 곳에 표시: 16.26절의 요청 4, 16.27절의 16행, 16.28절의 요청 1.
- 새 절: 16.29절(행 r3의 읽기 1~7과 계약 24 멤버 표), 16.30절(요청).

**결정 23절의 16: 계약 24의 멤버마다 엔진이 따르는 곳** (같은 표가 16.29절에 있다)

| 멤버 | 엔진이 하는 일 | 시험 |
|---|---|---|
| 읽기 인자 `Reading::params` | 3절 4번(이름, 필수). L4(`device.invoke`의 `args`, `read` 줄의 `args`). 한계가 붙은 읽기 인자는 가드 3·4번(std 팩에는 없다) | `forms`, `s2_flash`(`probe.read32 addr`) |
| 기본값 `Param::default` | 계획의 결합이 채운 값을 보내고 가드에 대고 줄에 적는다. `[identify]`의 조건은 엔진이 맞춤에서 채운다(F35) | `forms`, `guard`(F35), `s2_flash`(`mask`) |
| 거르개 `Param::filter` | E4. 맞춤이 사건 읽기의 인자마다 거르개를 요구한다 | `streams`, `s3_cycle` |
| 그룹 멤버 `Verb::group`, `Reading::group` | 가드 2번 `group_not_offered`(동작과 읽기). 구독은 보지 않는다(16.28절의 요청 3). C7 동안 제품 길에서는 그룹이 비어 거부된다 | `guard` |
| 스트림 `streams`, `Stream::records`, `Stream::params` | `start`의 맞춤, 구독, 잡기(H4). `start`의 인자는 보낼 자리가 없다(16.26절의 요청 3) | `s3_cycle`, `streams` |
| 사건 `Event`, `default_field` | E1~E10, 창 안 `let`, `watch never`, 기본 필드. 파생 사건은 맞지 않는다 | `streams`, `s1_boot`, `suite`, `demo_fan` |
| 정격 `Twin::rating` → `OpenedRole::ratings` | 가드 4번(`intersect`, `above_max`의 `limit`이 `rating`). C7 동안 제품 길은 정격을 비우므로 묶음만 선다 | `guard`(`rating_refused`) |
| 상태 쌍 `Verb::pair` | H1, H2(보유와 범위 끝의 놓기) | `scopes`, `suite` |
| "모름" 낱말 `not_known` | L5(판정, 감시, `wait until`, `let`, 신원, 끝 상태표) | `declarations`, `guard` |
| `EffectDecl::BySafeSide`, `SafeDecl::ByRole`, `SafeDecl::None` | 3절, 16.11절의 1, 16.12절 | `fitting`, `declarations` |
| `Param::range` | 엔진은 보지 않는다. 글자, `$dut`, `for each`의 값은 계획기의 `range-exceeded`가 본다. 슬롯 값은 규칙이 없다(요청 2) | 없다 |
| 그 밖: `confirmed_by`, `outputs`, `timing`, `typical`, `primary`, `title`, `help`, `units`, 쌍둥이 멤버 | 엔진의 일이 아니다. `confirmed_by`는 계획기가 단 표시를 E7의 주석으로 옮길 뿐이다 | |

**넘어온 것** (brief의 "넘어온 것")
- 결정 23절의 16: 위 표.
- 결정 31절의 9, 35절의 7: `lib.rs`의 단언.
- 결정 33절의 5: 포트의 규칙이다. `Served`가 따르고(정착 사건을 버림, `next_event_time` 걸음) 시나리오가 그 위에서 기준과 같다.
- C7, C12, C10, C13, E7: 행 r1·r2의 시험. 여기에 더해 이 행의 시나리오에서 메시지의 `at`이 그 사건의 순간이다.
- 결정 41절의 3: 행 r1이 했다.

**계획과 달라진 곳과 이유**
1. `pair`도 돌렸다. 이 행의 지시는 다섯과 데모 둘이지만 16.15절이 `pair`를 든다.
2. 파생 읽기의 답을 정한 글이 없다. 추측 금지에 따라 3절 4번의 글이 주는 `ContextMismatch`로 두었다(요청 1).
3. 기준 기록과 다르게 답해야 하는 곳은 없었다.

**변이와 절차**
- 변이: `fit.rs`의 `reading.derived.is_none()`를 빼면 새 시험이 진다.
- 절차의 미끄러짐:
  - 변이를 되돌릴 때 `Copy-Item`이 백업 파일의 옛 시각을 그대로 가져왔다. cargo가 다시 빌드하지 않아, 두 번째 gate가 변이된 빌드로 FAIL했다.
  - 파일의 시각을 고친 뒤 셋째 gate가 PASS다.
  - 커밋한 소스는 되돌린 판이다.

#### 수용 기준별 근거
1. 3.4.4절 표의 행마다 사례: 행 r1·r2의 `tests/stage_two/`(16.19절). 이 행은 시나리오를 더했다.
2. 시나리오 일곱: `stage_two::scenarios`의
   - `s1_boot_gives_the_reference_lines`
   - `s2_flash_gives_the_reference_lines`
   - `s3_cycle_gives_the_reference_lines_and_its_attachment`
   - `suite_gives_the_reference_lines`
   - `stream_faults_gives_the_reference_lines`
   - `demo_fan_runs_the_pack_type_and_group`
   - `demo_fan_limit_is_refused_before_the_engine_and_by_the_guard`
   - 그리고 `pair_with_its_tag_gives_the_reference_lines`
3. 끼어들기 속성: 행 r2의 `stage_two::properties`.
4. 넘어온 것과 16.2절의 선언: 행 r1·r2의 시험과 위 목록.
5. `crates/hbs_engine`에 `NotInThisStage` 갈래가 없다. 시험 주석의 언급도 바꿨다. `hbs_cli` 시험이 통과했고 핵심 gate가 PASS다.

#### 설계 결정과 이유
- 시나리오 포트는 둘이다: 쌍둥이를 서빙하는 `Served`와 대화록을 대 보는 `Replay`.
  - 둘 다 하네스의 `Port::feed`에서 메시지와 답을 함께 준다. 메시지가 답보다 먼저 와야 하기 때문이다(V2).
  - `stream_faults`의 열기(차례, 그룹, 정격)는 대화록이 알린 값이고, 쌍둥이의 선언과 같다.
  - 모르는 구독(`u3`)은 걸린 대기의 답 자리에 `PortLost { subscription_unknown, "u3", now 3.5 s, outstanding None }`으로 준다.
- 나머지는 `hbs_engine.md` 16.29절의 읽기 1~7이다.

#### gate 출력
```
test result: ok. 53 passed; 0 failed (hbs_cli lib) | 2 passed (hbs main) | 96 passed (hbs_cli tests)
test result: ok. 173 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s   (hbs_engine tests)
test result: ok. 126 passed; 0 failed (hbs_record tests) | doc-tests hbs_engine 7 passed

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
gate 로그 전체: `D:\hbstudio-wt\n2\target\gate-r3.log`

#### 계약과 다른 점, 남은 것
- 계약과 다른 점: 없다.
- 정하지 않았던 두 자리(모르는 꼴, 파생 읽기)는 16.29절의 1, 2로 읽었다. 남은 것은 아래 요청이다.

#### 의존성과 lock 변경
없음.

#### 리드에게 요청
1. **파생 읽기가 사용자에게 보이는 글.**
   - 검사와 사전 점검은 `console.number`를 받는다. 그런데 `hbs run`에서는 엔진이 `ContextMismatch { role: uart }`로 받지 않는다.
   - 그때 보이는 8.4절의 글 "내부 결함: 계획의 역할 uart이 선언과 맞지 않는다"는 사실과 맞지 않는다.
   - 둘 가운데 하나가 필요하다: 추출기의 글(계약 29d), 또는 계약 25의 정적·사전 점검 거부.
2. **슬롯 값의 범위.**
   - `hbs_plan.md`의 `range-exceeded`는 "슬롯의 값은 실행 때의 일이다"라고 적었지만, 엔진 가드에는 `Param::range`의 규칙이 없다.
   - 그래서 범위 밖의 `let` 값을 쓰는 인자를 엔진이 막지 않는다.
3. **범위 밖의 낡은 글** (이 행이 고칠 수 있는 것은 그 행 하나였다):
   - `hbs_cli.md` 8.4절 끝의 글머리: 결정 46절의 6에 따라 S2-N16b의 몫.
   - 20.11절의 "`EngineError::NotInThisStage`의 8.4절 글".
   - 21.7절의 "이 판의 엔진은 스트림이 있는 계획에 `NotInThisStage`로 답한다".
4. 앞 행의 요청은 남아 있다: 16.26절의 1~3·5, 16.28절의 2~5. 16.29절 읽기와 계약 24 표를 확인해 달라.
5. 이 파일에 행 r1·r2의 소절이 없었다. 따로 받은 두 행의 보고가 있으면 이 파일에 더해야 한다. 이 행은 report.md를 쓰지 못했으므로, 위 내용을 그 파일에 옮겨야 한다.
