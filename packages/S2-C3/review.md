# S2-C3 검토
- reviewed_commit: 9af66085b9cf6aa1ae05a76128bd1d7a7d6809f6 | base: 78149aa84272118829d86ef6c2a324c22ab2e085 | verdict: 수정 필요

## 수행한 검증

이 검토는 행으로 나눈 검토 일곱을 하나로 묶은 것이다. 일곱의 범위:

| 행 | 범위 |
|---|---|
| h1 | `78149aa..5578b90` |
| h2, 29c | `5578b90..75c8efa` |
| i1, i2 | `75c8efa..4c43f09` |
| i3 | `4c43f09..cd78b77` |
| j1 첫 실행, j0 | `cd78b77..f55196b` |
| j1 마무리 | `f55196b..bdb3f2d` |
| j2, j3 | `bdb3f2d..9af6608` |

행 h1은 main에 3a로 병합되었지만 함께 읽었다(결정 23절의 19).

**묶는 쪽이 읽은 것**
- worktree의 `AGENTS.md`(Rev 14, `D:\hbstudio\AGENTS.md`와 같다), `brief.md`, `scope.txt`.
- `report.md`: 머리, 수용 기준(행 h1과 꾸러미 전체), 행 i3의 요청, gate 출력, 남은 것, 요청.
- `S2-C\decisions.md` 23~38절.

**결함마다 9af6608의 worktree에서 다시 읽은 자리**
- `hbs_engine`: `src/fit.rs` 전체, `src/engine.rs`의 `new`와 `every_test_selected`, `src/port.rs`의 `Input::Marked`, `tests/stage_two/mod.rs` 전체. 그리고 `tests/` 전체에서 `Never`, `hold`, `delay`, `full`, `vendor`, `watches`, `on_fail`, `skip`, `plan_every_form`을 찾았다.
- `hbs_plan`: `src/action.rs` 200~225행, `src/value.rs` 100~118행, `src/render.rs` 80행, `src/closure.rs` 118행, `src/preflight.rs` 118~132행, `src/input.rs`의 `listed`, `src/fixtures/completion.rs`의 `CandidateKind`, `src/complete.rs`.
- 그 밖의 크레이트:
  - `hbs_record`: `src/event.rs`의 `PreconditionCause`, `IdentityCause`, `RefusedDiagnostic`. `src/value.rs`의 `UnknownUnit`. `src/fixtures/stage2.rs` 머리.
  - `hbs_cli`: `src/run.rs` 158~172행, `src/limits.rs` 전체.
  - `hbs_rpc`: `src/queue.rs`의 `LOSSY_HEADROOM`, `send`, `stderr`.
  - `hbs_simhost`: `src/session.rs` 235~262행.
  - `hbs_sim`: `tests/rating_reply/mod.rs`, `src/reply.rs`.
  - `hbs_catalog`: `src/model.rs`의 `Verb::pair`와 `ReadingField::not_known`.
  - `hbs_files`: `src/input.rs`의 `InputError`. main `0acdb2d`의 같은 파일과 `chain.rs`의 `LengthMismatch`도 보았다.
  - 시험: `hbs_cli/tests/{load,run_digests}`, `hbs_simhost/tests/{stage_two_premises,reissues}`.
- 문서:
  - `hbs_engine.md` 16.1, 16.2, 16.11, 16.13, 16.14, 16.19, 16.22절.
  - `hbs_cli.md` 6.1, 6.4, 11.3, 18절의 11, 20.3, 20.4, 20.7, 20.13, 20.14, 21절 전체.
  - `hbs_record.md` 4.1(200행), 4.5, 14절의 29·38, 16.3, 16.5, 16.6, 18절(894행).
  - `hbs_plan.md` 3.6, 4.3(293행), 4.12(358행), 4.13.1, 6.3, 15절의 6.
  - `hbs_schema.md` 2.1(175~180행), 8.3(590~598행), 14.1절.
  - `hbs_wire.md` 8.1(250행), 16절의 35, 17.1·17.2절, 20.7절.
  - `hbs_sim.md` 957, 1181, 1271, 1298, 1338행.
  - `fixtures/README.md` 68행과 덧붙임 1.
  - 설계 7장의 신원 문단, `quality-rules.md` HB-21.
- 데이터: std `supply`, `relay`, `debugger` 타입 파일, 1단계 `supply.type.toml`과 `pass.hbt`, `ecu_a.dut.toml`의 `safe_order`와 `[identify]`, `s2_flash.run.jsonl` 10행, `stream_faults.run.jsonl` 20~36행, `fixtures/s2/transcripts/variants.lines`의 `as` 철자 수.

**읽기만 하는 git과 셸로 확인한 것**
- main `0acdb2d`는 base 뒤에 S2-C4로 `debugger.type.toml`과 다이제스트 파일 셋을 바꿨다: `std.txt`의 debugger, `registry.txt`의 `pack std`·`registry std`·`registry example`, `demo.txt`의 `registry demo`.
- 이 가지에서 옛 값(`ea365120…`, `028b2492…`, `51d3afd5…`, `9a024705…`, `df6e19d4…`)을 인용하는 파일은 29개다. 그 가운데 이 꾸러미가 쓴 것: 기록 열일곱(`fixtures/s2/runs/*.run.jsonl` 열다섯, `fixtures/s2/demo/runs/` 둘), `runs.txt`, `hbs_wire/tests/stage_two_transcripts/data.rs`, `hbs_record.md`(765, 786, 837행). main의 `demo-pack.md`에는 옛 값이 없다.
- `hbs_record.md` 851행의 줄임은 `96d14b98…5f`이고, `runs.txt` 47·87행의 값은 `…923f5e`로 끝난다.
- gate 로그 아홉(`target\gate-{h1,h2,i1i2,i3,j0,j1,j1b,j2,j3}.log`)의 마지막 `[gate]` 줄은 모두 `PASS`다.
- `78149aa..9af6608`의 306 경로는 모두 `crates/`, `fixtures/`, `docs/interfaces/` 아래다. 매니페스트, `tools/`, `ops/`와 그 밖의 보호 경로는 바뀌지 않았다.
- cargo와 gate는 돌리지 않았다. 이 파일 말고는 어떤 파일도 고치지 않았다.

**같은 결함이라 합친 것**
- 행 j1 마무리의 F4와 행 j2·j3의 F5: `hbs_cli.md` 21.7절의 "credit 없는 메시지(`stream_faults`)". 아래 F38이다.
- 행 i3의 F2, 행 i3의 계약의 문제 6, 행 j1 마무리의 계약의 문제 2: B8의 묶음. 결함 F5와 계약의 문제 11로 나눴다.
- 행 j1 마무리의 계약의 문제 1과 행 j2·j3의 계약의 문제 4: `Stream::at`과 `event`의 `at`. 아래 계약의 문제 12다.
- 행 j2·j3의 F1과 계약의 문제 1: 결함 F10과 계약의 문제 18로 나눴다. F10의 자리에는 같은 뿌리를 가진 행 j1의 기록도 넣었다.

**뺀 것과 이유**
- 행 i1·i2의 계약의 문제 2(엔진의 단계 표지가 장치를 다 연 뒤에 나와 미완 기록이 남는다): 결정 34절이 행 i3의 차례를 받아들였다. 미완을 미완으로 보이므로 정직성에도 어긋나지 않는다.
- 행 i3의 계약의 문제 4(행 i3이 `crates/hbs_cli/tests/**`를 썼다): `scope.txt`가 그 경로를 주고 수용 기준 1이 시험을 요구한다. 결함이 아니다.
- 행 i3의 계약의 문제 5(A3이 프로젝트 팩 자리를 조건 없이 준다): 결정 32절의 2가 계약 변경 없이 S2-N16a의 지시로 정했다.
- 행 j0의 계약의 문제 3(`OutsideRating`과 `pack_units`를 말하는 글이 3b 병합에 기댄다): 결정 38절이 그 맞춤을 S2-C3m에 주었다. 다만 그 맞춤을 잡는 시험이 없는 것은 F9로 남긴다.
- 행 i1·i2의 F1 가운데 `[identify]`와 `allow_unguarded`의 빈자리: 1단계 답 `effect_refused`가 더 엄격해서 장비 위험이 없다. 따로 올리지 않고 F2의 끝에 적었다.
- 판정이 이미 정해 결함으로 보지 않은 것(행 검토들이 뺀 것 포함):
  - 결정 29절의 1(`ContextMismatch`에서 `NotInThisStage`로), 2(`pack_groups`), 3(`left-held`와 `stimulus-unconfirmed`의 경고), 10(상한).
  - 31절의 1(모델 조건의 사건은 사전 점검), 3(`boot.messages`가 글의 주인), 4(4.13.7의 읽기), 9(`MAX_LOOP_DEPTH`는 호출을 지나 센다), 13.
  - 34절의 1~13(i1·i2·i3의 읽기, H20~H35, 16.22, 20.15, 21.8).
  - 35절의 3(`RoleSafe`의 "모름")과 4(완성 차례는 S2-CGb3).
  - 위 판정이 틀렸다고 보는 것은 "계약의 문제"에 적었다.

## 수용 기준 대조

1. **행마다 골격, fixture, 진짜 함수의 시험, 기준 파일의 자기 시험, `NotInThisStage`의 자리, 핵심 gate: 부분 충족.**
   - 골격은 아홉 커밋 모두 컴파일되고 핵심 gate가 PASS다. 로그로만 확인했다.
   - fixture는 값을 돌려주고 시험 대상 코드를 부르지 않는다.
   - 기준 파일마다 자기 시험이 있다. 대상은 `.plan` 열, 검사 105와 프로필 둘, `.diag` 둘, `boot.messages`, 기록 열여덟과 첨부, 대화록 열여섯, `variants.lines` 둘, `runs.txt`, `scenarios.txt`다.
   - 진짜 함수의 일부가 동작을 잡는 시험이 없다:
     - 엔진의 낮춤 갈래(F1), 그룹 점검의 안전 동작과 확인 읽기(F3).
     - 정격 거부의 답(F9), `temperature-scales`의 결합(F11).
     - 선언 점검과 선택 점검이 맞춤보다 앞선다는 차례(F21, F29).
   - `NotInThisStage`는 계약 절이 적은 자리에만 있다. 다만 `hbs_engine.md` 16.2절이 "전부"라 한 목록이 이 엔진이 소리 없이 건너뛰는 선언 둘을 빠뜨렸다(F2).
   - 가지 위에서는 gate가 통과하지만, 결정 38절의 병합 트리(바탕 `0acdb2d`)에서는 다이제스트를 인용하는 시험이 실패한다(F10).
2. **1단계, 1부, 2부의 시험: 충족.**
   - 기대가 바뀐 시험은 셋이다:
     - `hbs_plan/tests/cases`의 사례 이름(결정 16절)
     - `hbs_wire/tests/bundle_b`의 `ValueKind` 표(결정 23절의 5, 31절)
     - `hbs_script/tests/s2_scenarios`의 `stream_faults` 제목 목록(계획 7.1절 행 j1)
   - 나머지는 W-3의 리터럴과 모양 적응, 그리고 결정 23절이 지시에 넘긴 `hbs_simhost/tests/premises`의 둘이다.
   - 행 검토들이 차이를 읽어 기대가 그대로인 것을 보았다.
3. **시나리오마다 계획 글, 기록, 대화록, 1단계 기준의 2단계 짝, `a_<id>`의 재발행: 가지 위에서는 충족, 병합 뒤 값이 낡는다.**
   - 계획 7.1절의 시나리오마다 손으로 쓴 `.plan`, `*.run.jsonl`, 대화록이 있다. `demo_fan_limit`, `ex_boot`, `sim_streams`, `a_limit_static`, `a_nothing`의 없는 칸은 계약이 정한 대로다.
   - 1단계 계획 fixture의 2단계 짝 다섯, `a_<id>` 기록 아홉과 대화록 여덟, `runs.txt`가 있다.
   - 기록, 대화록, `runs.txt`가 인용한 std 팩, 레지스트리, 타입 집합 다이제스트는 main의 std 팩 값이 아니다(F10).
   - 2단계 std 팩으로 지은 `a_<id>`의 계획 fixture가 없는 것은 보고의 "남은 것"에 적혀 있다.
4. **설명 문서: 부분 충족.**
   - 넓힌 표면, 보장, 가정하면 안 되는 것, 없는 것, 출처는 범위의 문서 열한 곳에 있다.
   - 지시의 "넘어온 것"의 문서 항목도 반영되었다.
   - 계약 문서 안의 빈자리와 서로 어긋난 문장이 남았다:
     - 받는 분류(F4), B8의 보장(F5), 중단 길(F6).
     - 신원 조건의 차례(F7), 가드가 거부한 읽기의 원인(F8).
     - 16.2절의 목록(F2).
     - 그 밖의 경미 F12, F13, F16, F18~F20, F22~F28, F30~F33, F35, F36, F38~F41.
5. **범위: 충족.**
   - 306 경로가 모두 `scope.txt` 안이고 보호 경로는 바뀌지 않았다.
   - 계획 7.1절의 행 소유 밖을 쓴 곳은 보고의 "계획과 달라진 곳"에 적혀 있다: `hbs_cli/src/text.rs`의 갈래, 시험 폴더, `units.rs`의 시험 모듈.
   - private 값은 찾지 못했다.

## 결함

F1 [주요] 행 h1. `crates/hbs_engine/src/fit.rs` 224~398행: `program`, `lower_role`, `lower_node`, `lower_window`, `lower_observation`, `literal`, `nanos`. 어긴 요구: 수용 기준 1("real인 함수마다 시험"), AGENTS 9절(새 시험이 잡을 변이), 12절.
   실패 방식:
   - 엔진은 계약 25의 꼴을 1단계 모양으로 낮추며, 아래 갈래 하나하나에서 거절한다:
     - 창 안의 `never`, `for`(hold), 지연, `full`, `Action`이 아닌 자리, 창 안의 `let`, 둘째 창.
     - 벤더 동작, `Literal`이 아닌 인자와 시간 값(`Default`, `Dut`, `Slot`).
     - 레벨이 아니거나 인자가 있는 읽기, `Near`, `Contains`, `Matches`, `Occurs`.
     - 테스트의 `watch`, 건너뜀, `on fail continue`, `RoleSafe::Reach`가 아닌 역할.
   - 그런데 어느 시험도 그 갈래 하나만으로 거절되는 계획을 주지 않는다. `tests/stage_two`의 2단계 시나리오 계획은 모두 앞선 갈래(파일 범위의 `setup`, 역할의 위치, `$dut` 값)에서 먼저 멈춘다. 1단계 계획에는 그 꼴이 없고, `plan_every_form()`은 엔진 시험이 쓰지 않는다.
   - 그래서 다음 변이가 꾸러미의 모든 시험을 통과한다: `PlanMode::Never`를 `ObserveMode::Always`로 낮추기, `hold`, `delay`, `full` 검사 빼기, 둘째 창 받기.
   - 그 변이 아래에서 main의 S2-N9a 결합이 짓는 그런 꼴의 계획을 1단계 모양의 역할로 돌리면, `never` 줄이 `always`로 판정되고 머무름, 지연, 둘째 창 없이 판정된다.
   - 기대: 갈래마다 그 꼴 하나만 다른 계획이 `NotInThisStage`를 받는 것을 보는 시험.

F2 [주요] 행 i1. `docs/interfaces/hbs_engine.md` 536행(16.2절 머리 "그 자리는 아래가 전부다"), 540행(16.2의 3, 선언), 16.22절의 1. 코드는 `crates/hbs_engine/src/fit.rs` 185~221행 `declarations_in_this_stage`이고, `observation_fits`, `invoke_fits`, `safe_fits`도 같다. 어긴 요구: 계획 W-2 (b)("nothing is decoded with a part ignored"), 결정 23절의 16("none is dropped silently"), AGENTS 2절의 2와 6.
   실패 방식: 이 엔진은 계약 24가 더한 상태 쌍 `Verb::pair`와 "모름" 낱말 `ReadingField::not_known`을 보지 않는다. 16.2절의 목록에도 두 이름이 없다. 둘 다 2단계 std `supply@1`이 실제로 선언한다(`fixtures/s2/packs/std/types/supply.type.toml`의 `pair = "output"`, `not_known = ["unknown"]`).
   - **(a) `not_known`**
     - 입력: `output` 필드에 `not_known = ["unknown"]`을 둔 `supply_v1()`, `runnable_pass()`, `dut_board_a()`.
     - 관찰: `Engine::new`가 `Ok`다. 포트가 `output = unknown`을 `done`과 선언한 출처로 주면 창 밖 `expect main.output == on`은 실패이고, 끝 안전화의 확인 읽기가 그 값을 받으면 그 채널의 `end_state`는 `failed`다.
     - 기대: 16.5절의 L5와 16.12절대로 판정 불가이고 끝 상태는 실패가 아니다. 아니면 16.2절의 원칙대로 `NotInThisStage`다.
   - **(b) `pair`**
     - 입력: `on`과 `off`에 `pair = "output"`을 둔 타입. 첫 테스트는 `main.on`을 하고 `off`하지 않으며, 둘째 테스트는 `expect main.output == off`다.
     - 관찰: 계획이 1단계 모양으로 낮아져 받아진다. 첫 테스트 끝에 16.10 H2의 해제 줄이 없고, 둘째 테스트는 켜진 출력 위에서 실패한다. 계약 25의 `left-held`가 약속한 "엔진이 해제"(`hbs_plan.md` 4.13.1)는 기록에 없다.
     - 기대: H2의 해제, 아니면 `NotInThisStage`.
   - 닿는 곳: 이 가지의 제품 길은 1단계 std 타입만 적재하므로 닿지 않는다. 엔진 시험, 손으로 지은 타입, main(S2-N6, S2-N7)과 병합한 뒤의 사용자 타입이 닿는다.
   - 같은 빈자리지만 따로 올리지 않은 것: 프로필의 `[identify]`와 `allow_unguarded`도 이 엔진에서는 1단계 답 `effect_refused`를 받고 16.2절에 이름이 없다. 더 엄격해서 장비 위험은 없다.

F3 [주요] 행 i1. `crates/hbs_engine/tests/stage_two/mod.rs` 244행 `a_member_of_a_capability_group_the_run_calls_is_not_in_this_stage`, `docs/interfaces/hbs_engine.md` 778행(16.19절: "동작, 안전 동작, 읽기, 확인 읽기, 사전 조건 읽기마다"). 어긴 요구: AGENTS 9절(시험이 이름 붙인 변이를 잡는다), 12절.
   실패 방식:
   - `fit.rs` 203행 `let safe = base_verb(&role.safe.verb) && base_reading(&role.safe.confirm.reading);`를 `let safe = true;`로 바꿔도 이 시험과 다른 모든 시험이 통과한다.
   - 까닭: `pass`(`fixtures/s1/project/tests/pass.hbt`)는 안전 동작 `off`를 `teardown`에서 부르고, 확인 읽기 `output`을 창 밖 `expect main.output == on`으로 읽는다. 그래서 `"off"`와 `"output"` 사례는 줄에서의 쓰임만으로 `NotInThisStage`가 된다.
   - 그 변이 아래에서는 안전 동작이나 확인 읽기만 그룹에 든 계획(`teardown`도 그 읽기도 없는 계획)이 받아지고, 끝 안전화가 그룹 점검 없이 그 안전 동작을 보낸다. 16.19절은 그것을 잡는다고 적는다.
   - 기대: 두 자리 각각을 줄의 쓰임 없이 잡는 사례.

F4 [주요] 행 i3. `docs/interfaces/hbs_cli.md` 259행(6.4절 "`DevicePolicy::classify`는 받은 모든 메시지를 `Intake::Lossy`로 분류한다"), 677행(18절의 11), 21절과 11.3절. 어긴 요구: 계획 계약 29의 29f(받기와 credit, B8), 부록 C 3.2.2절("hosts build their `DevicePolicy::classify` from `Method::parse` and `class()`"), `hbs_wire.md` 17.1절(`device.event`는 `Normal`(credit 안에서, B8), `log`는 `Lossy`).
   실패 방식:
   - 6.4절과 18절의 11은 1단계 글("묶음 A에는 어댑터가 보내는 메시지가 없다") 그대로다. 29f의 어느 절(21.1~21.8, 11.3)도 묶음 B의 받는 분류를 적지 않는다.
   - 이 문서대로 구현하면 `device.event`가 `Lossy`다. 받는 큐에 8칸 넘게 차 있을 때 온 `device.event`는 버려지고 세어진다(`hbs_rpc/src/queue.rs` 26행 `LOSSY_HEADROOM`).
   - 그러면 호스트는 그 메시지를 엔진에 넘기지 못하고 그 구독에 `device.credit`을 보내지 않는다. credit 1인 시뮬레이터(V4)는 다음 메시지를 보내지 못해 걸린 `sim.advance`에 답하지 않는다. 결과는 `sim_reply` 한도 뒤의 `PortLost`, 또는 멈춘 스트림이다.
   - 한 꾸러미(S2-N16b)가 읽는 두 계약 문서가 반대로 말한다.
   - 기대: 29f의 호스트 문서가 받는 메시지마다의 분류를 적고, 그것이 `hbs_wire.md` 17.1절과 같다.

F5 [주요] 행 i3. `crates/hbs_cli/src/limits.rs` 18~30행(주석 "so telemetry cannot fill the queue a connection ends on"과 30행의 단언), `docs/interfaces/hbs_cli.md` 1269행(21.4절의 `STREAM_BUDGET`), 21.8절의 6. 어긴 요구: `hbs_wire.md` 17.2절 B8("나가 있는 credit의 합은 큐의 칸에서 답과 고장이 쓸 칸을 뺀 것보다 작아야 한다"), AGENTS 12절, 정직성(보장으로 적은 것이 서지 않는다).
   실패 방식:
   - 단언은 `8 × 1 < 16`만 본다. 그런데 `hbs_rpc`의 받는 큐는 손실 허용 항목을 빈 칸이 8 이상일 때 받으므로 9개까지 든다(`queue.rs` 137행). stderr 조각은 15개까지 든다(151행).
   - 예: 호스트가 기록 줄을 덧붙이느라 큐를 비우지 못하는 동안 `log`나 형식 위반 줄 9개가 큐에 있다. 구독 8개가 credit이 허락한 `device.event`를 하나씩 보낸다. 8번째 `Normal` 사건은 16칸이 찬 큐를 만나 연결이 끝난다(`QueueFull`). 그 연결이 `device.safe`를 싣는 연결이다.
   - 단언은 통과하고, 21.4절과 주석은 "원격 측정이 큐를 채우지 못한다"고 적는다.
   - 기대: 적은 보장이 `hbs_rpc`의 받는 규칙 아래에서 서거나, 서지 않는 보장이 적혀 있지 않다.

F6 [주요] 행 i3. `docs/interfaces/hbs_cli.md` 995행(20.7절의 "6.1절의 안전화" 행), 6.1절의 중단 길(7번 뒤의 `Store`·`Engine` 실패), 21.2절과 21.3절. 어긴 요구: 결정 5절의 safety-4와 설계 7장(중단 길의 안전화), `hbs_sim.md` 20.1절("기다리는 동안 온 요청은 진행 중인 요청에 답한 뒤 처리한다"), B8.
   실패 방식:
   - `sim.advance`가 걸린 동안 `Input::Stream`이 오고, 그 효과의 `append`가 실패하거나(`Store`) 엔진이 `Err`를 낸다. 호스트는 교환이 걸린 채로 6.1절의 중단 길에 든다.
   - 시뮬레이터는 다음 `device.event`를 보낼 credit을 기다리는 중이다. 6.1절, 20.7절, 21절 어디에도 중단 길에서 `device.event`를 읽고 credit을 주는 규칙이 없다. B8의 조건(엔진에 넘기고 덧붙임)은 그때 일어날 수 없다.
   - 1단계의 "한도 안에 응답이 없던 요청" 규칙은 아직 한도에 닿지 않은 걸린 교환을 말하지 않는다.
   - 그래서 호스트가 쓴 `device.safe`는 시뮬레이터가 걸린 `sim.advance` 뒤에 모아 둔다. `sim_reply` 안에 답이 없고, 8.5절의 끝내기 줄과 연 채널마다 "알 수 없음"이 남는다. 어느 쌍둥이에도 안전화가 닿지 않는다.
   - 기대: 걸린 교환과 살아 있는 구독이 있는 중단 길의 동작(안전화 요청이 답을 받는 길, 또는 그 한계의 이름)이 계약에 있다.

F7 [주요] 행 j0. `docs/interfaces/hbs_engine.md` 659행(16.11절 "신원 읽기의 줄": "조건은 파일 차례로 보고 처음 서지 않는 조건이 답이다 … 그 앞의 조건이 모두 맞아야 다음 조건을 본다"), 16.23절의 2. 어긴 요구: 설계 7장("다르면 그 호출을 거부하고 안전화하며 두 값을 기록한다"), 같은 절 7번(`조건 하나가 틀림` → 신원 불일치, 실행은 안전화된다).
   실패 방식:
   - 입력: 프로필 `[identify] check`가 조건 둘이다. 첫 조건의 읽기는 `unknown`이나 약한 출처로 끝나고, 둘째 조건의 읽기는 `done`과 선언한 출처이며 값이 기대와 다르다. 읽기는 모든 조건에 대해 먼저 한다(같은 줄).
   - 관찰: 첫 조건의 `identity_unverified`가 답이 된다. 고장 줄도 끝 안전화도 없이 실행이 문맥대로 이어진다. 읽은 값이 다른 보드임을 보인 뒤에도 그 보드에 `destructive`가 아닌 호출(전원 넣기 포함)이 계속 간다. `destructive` 호출 자신은 두 경우 모두 거부된다(HB-21은 지켜진다).
   - 기대: 틀린 조건이 하나라도 있으면 `identity_mismatch`(두 값), 고장 `identity_mismatch`, 끝 안전화.

F8 [주요] 행 j0. `docs/interfaces/hbs_engine.md` 658행("읽기의 거부"), `crates/hbs_record/src/event.rs` 463행(`PreconditionCause`)과 660행(`IdentityCause`), `hbs_engine.md` 6.2절의 원인 표. 어긴 요구: 16.11절 "이 절의 모든 규칙은 이 문서의 글이고 S2-N14가 고르는 것이 아니다", 정직성 규칙 1과 5, 지시의 "추측 금지".
   실패 방식:
   - 입력: `[identify]`의 읽기나 동작의 `requires_fresh` 읽기가 능력 그룹의 멤버이고, 열린 끝점이 그 그룹을 알리지 않았다.
   - 관찰: 658행대로 가드가 그 읽기를 거부한다(`read` 줄 `outcome` `refused`). 그런데 그 뒤의 `identity_unverified`나 `precondition_unverified`는 원인을 하나 실어야 하고, 두 표의 원인은 모두 장비, 어댑터, 링크, 값의 것이다: `read_failed`, `read_rejected`(장비나 어댑터의 거부), `read_not_sent`, `read_unknown`, `field_missing`, `not_known`, `origin_weak`, `value_unreadable`, `origin_lowered`. 가드의 거부를 말하는 원인이 없다.
   - 그래서 S2-N14가 낱말을 골라야 하고, 고른 낱말은 기록에서 누가 거부했는지를 틀리게 말한다.
   - 기대: 계약이 그 경우의 원인을 정해 둔다.

F9 [주요] 행 j0. `crates/hbs_sim/tests/rating_reply/mod.rs` 12~27행. 어긴 요구: AGENTS 9절, 12절(시험은 동작이 깨지면 실패한다), 결정 34절의 7.
   실패 방식:
   - 시험은 `TwinReply` 값 둘을 손으로 지어 서로 다르다는 것만 본다. 세계를 부르지 않는다.
   - 주석이 잡는다고 적은 변이는 "a world (or a merge of S2-N10's body) that answers a rating refusal with `Rejected`"다. 그런데 결정 38절의 병합(S2-C3m)에서 main의 `src/world.rs`가 정격 밖 호출에 그대로 `Rejected`를 답해도 이 시험은 통과한다.
   - 기대: 정격 밖의 호출에 `OutsideRating`이 아닌 답을 주는 세계에서 실패하는 시험.

F10 [주요] 행 j1(기록), j2(대화록), j3(재발행과 `runs.txt`). 어긴 요구: 수용 기준 1과 3(기준 파일과 그 시험이 병합될 트리에서 참이고 통과한다), 결정 38절(S2-C3m의 핵심 gate는 바탕 `0acdb2d`에서 돈다), 정직성 규칙 5.
   위치:
   - `fixtures/s2/runs/*.run.jsonl` 1행: `registry`, `input_digest`, `packs[].digest`(`ea365120…`). 기록 열다섯(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `a_*` 아홉)이다.
   - `fixtures/s2/demo/runs/{demo_fan,demo_fan_limit}.run.jsonl`
   - `fixtures/s2/transcripts/{s1_boot,s2_flash,s3_cycle,suite,stream_faults,pair,sim_streams}.transcript` 2~3행의 `manifest_sha256`
   - `fixtures/s2/digests/runs.txt`: `run` 블록마다의 `registry` 줄과 값, 92행의 `types ecu_a`
   - `crates/hbs_wire/tests/stage_two_transcripts/data.rs` 58, 64~85행
   - `docs/interfaces/hbs_record.md` 765, 786, 837행(16.5·16.6절이 인용한 `registry` 값)
   실패 방식:
   - main은 S2-C4로 `fixtures/s2/packs/std/types/debugger.type.toml`을 바꿨다(`reset` 쌍둥이). 그래서 main의 값이 바뀌었다:
     - `std.txt`의 debugger: `df6e19d4…` → `bc5426d7…`
     - `registry.txt`의 `pack std 0.2.0`: `ea365120…` → `cda20240…`
     - `registry std`: `028b2492…` → `66683968…`
     - `registry example`: `51d3afd5…` → `3717f3f8…`
     - `demo.txt`의 `registry demo`: `9a024705…` → `c934b114…`
   - 이 가지(바탕 `78149aa`)는 옛 값을 손으로 적었다. 가지가 그 세 다이제스트 파일을 건드리지 않으므로 병합에 git 충돌은 없다.
   - 병합한 트리에서는 (a) 위 값들이 병합된 std 팩이 주는 값이 아니고, (b) 파일에서 다시 세거나 `registry.txt`·`std.txt`를 읽는 시험이 실패한다:
     - `hbs_simhost/tests/stage_two_premises/mod.rs` 46행(`ecu_a`의 타입 집합)
     - `hbs_cli/tests/run_digests/mod.rs` 334행, 380행
     - `hbs_wire/tests/reissues/mod.rs` 289행
     - `hbs_catalog` fixture(`digest_std_pack()` 등, main의 값)로 지은 `hbs_record`의 타입 있는 꼴과 기록 바이트의 견줌
   - 기대: 병합될 std 팩으로 지은 다이제스트를 인용하고, 그 트리에서 시험이 통과한다.

F11 [경미] 행 h1. `crates/hbs_plan/src/action.rs` 211~221행, `src/value.rs` 110~118행(`not_a_duration`). 어긴 요구: 수용 기준 1, 결정 14·15절.
   실패 방식: `Quantity::compare`의 `TemperatureScales`를 1단계의 `value-type` 대신 `temperature-scales`로 내도록 바꿨다. 그런데 `build`로 그것을 보는 시험이 없다(`tests/skeleton`은 철자와 심각도만 본다. 검사 fixture에도 그 종류가 없다). `TemperatureScales => PlanKind::ValueType`으로 되돌리는 변이가 꾸러미 끝까지 통과한다. 기대: 한계가 `K`인 프로필에 `degC` 값을 쓴 줄이 그 값의 범위에 `temperature-scales`를 받는 것을 보는 시험.

F12 [경미] 행 h1. `docs/interfaces/hbs_schema.md` 851행(14.1절). 어긴 요구: 수용 기준 4, 지시의 넘어온 것(S2-C2 검토 F15), AGENTS 2절의 1.
   실패 방식:
   - 행 h1은 8.3절(595행)을 "기록 줄 쓰기와 읽기가 모두 `ScopeSeg::parse`의 일곱 조각을 안다"로 고쳤다.
   - 그런데 14.1절은 없는 시험 `a_record_path_takes_only_the_four_segments_of_the_frozen_record_core`를 들며 "새 조각 셋을 1단계처럼 거절한다"고 적는다. 그 자리의 시험은 base부터 `hbs_wire/tests/lines/mod.rs` 854행의 `a_record_path_takes_every_segment_of_a_step_path`다.
   - 한 문서가 반대되는 두 말을 하고, 꾸러미 끝에서도 그대로다.

F13 [경미] 행 h1. `docs/interfaces/hbs_schema.md` 178행(2.1절). 어긴 요구: 수용 기준 4, 결정 11·14절.
   실패 방식:
   - 이 줄은 "`QuantityError`를 빠짐없이 가리는 하류의 `match`는 넓힘이 더한 갈래를 와일드카드 한 갈래로 받는다"를 지금의 사실로 적는다.
   - 그러나 행 h1이 `hbs_plan`의 둘(`action.rs`, `value.rs`)을, 행 i2가 `hbs_simhost/src/text.rs`의 것을 없앴다. 9af6608의 하류에 그 와일드카드는 없다.
   - `hbs_plan.md` 4.3절은 "와일드카드로 받는 오류는 없다"고 적는다. 두 계약 문서가 반대로 말한다.

F14 [경미] 행 h1. `crates/hbs_plan/src/fixtures/completion.rs` 107~233행(`completion_cases`). 어긴 요구: 계획 계약 25 "Completion", 계획 8절(G 차선은 자기 표를 쓰지 않는다).
   실패 방식:
   - 아홉 경우 가운데 `CandidateKind::Group`(`call ` 뒤의 그룹: 파일, 들여온 파일, 팩, `dut.` 절차)과 `CandidateKind::Type`(`uses ` 뒤의 타입 이름)이 없다.
   - `omitted > 0`인 경우도 없다. `tests/completion_table`은 모든 경우가 0이라고 단언한다.
   - S2-N9a는 `complete`를 이 표에 대어 닫았다. 그래서 이 자리들의 후보 집합, 차례, `COMPLETION_ITEMS_MAX`에서의 자름이 무엇이든 실패하는 시험이 없다.
   - 줄 머리 키워드와 `$name`의 차례는 결정 29절의 7과 35절의 4가 넘겼으므로 여기에 넣지 않았다.

F15 [경미] 행 h1. `crates/hbs_plan/src/render.rs` 80행, `crates/hbs_plan/src/closure.rs` 118행. 어긴 요구: AGENTS 2절의 6, 9절(기본값 채우기).
   실패 방식:
   - `render`: `FileScope::tests`가 `Plan::tests` 밖을 가리키면 `unwrap_or_default` 때문에 테스트 없는 `scope N` 한 줄만 쓰고 아무 표시가 없다.
   - `Closure::imports_of`: `imports`에 그 파일의 목록이 없으면 빈 목록을 준다. `import` 줄이 있는 파일이 `import` 없는 파일로 보인다.
   - 둘 다 크레이트 안의 불변식이 깨졌을 때의 일이다. 기대: 깨진 것이 값이나 오류로 보인다.

F16 [경미] 행 h2. `docs/interfaces/hbs_plan.md` 474행(4.13.1절의 "한계" 행). 어긴 요구: 계약 문서의 일관성, W-1이 지키는 1단계 답.
   실패 방식:
   - 이 행은 `limit-exceeded`와 `limit-negative`를 묶어 데이터를 `Limit(note)`로 적는다.
   - 같은 문서의 세 자리는 `limit-negative`에 데이터가 없다고 한다: 293행(4.3절), 358행(4.12절), 842행(15절의 6). `check_cases()`의 `limit_negative`도 데이터가 없고 1단계 결합과 맞는다.
   - 그래서 S2-N9b가 4.13.1절대로 `main.set voltage=-1V limit=2A`에 `Limit(note)`를 붙이면 1단계 답과 사례가 깨진다. 문서만 보고는 어느 쪽인지 정할 수 없다.

F17 [경미] 행 h2. `docs/interfaces/hbs_plan.md` 489행(`safe-order-unknown`의 "이름마다 하나"), 490행(`safe-order-incomplete`의 "역할마다 하나"). 어긴 요구: 정직성 규칙 2(모르는 것은 원문과 함께 보인다).
   실패 방식:
   - 두 진단의 범위는 시험 파일의 `0..0`이고 데이터는 `Profile { profile }`뿐이다(4.12절, 결정 29절이 받아들임). 하나씩 내는 셈은 h2가 더했다.
   - 프로필의 `safe_order = ["main", "fan", "pump"]`이면 `safe-order-unknown` 둘이 나오고 둘은 `Diagnostic ==`로 같다.
   - 계약이 보이는 어디에도 `fan`, `pump`가 없다: `.diag` 줄, `hbs check` 줄의 계약 칸(`hbs_cli.md` 7.3절), 기록의 `refused`.
   - 빠진 역할이 둘인 `safe-order-incomplete`도 같다: 엔진이 1단계 차례로 뒤에 안전하게 하는 역할이 무엇인지 보이지 않는다.

F18 [경미] 행 h2. `docs/interfaces/hbs_plan.md` 452행("프로필" 칸의 규칙), 484행과 494행(`left-held`), 487행(`stimulus-unconfirmed`). 어긴 요구: AGENTS 2절의 1, 지시의 "추측 금지".
   실패 방식:
   - `left-held`와 `stimulus-unconfirmed`는 "프로필" 칸이 비어 프로필 없는 결합(OD-70 (a))에서도 돈다.
   - 그런데 `left-held`가 잡는 것을 가르는 "역할의 안전 동작"은 위치가 있는 타입(relay)에서 프로필의 `safe` 낱말이 정한다. `stimulus-unconfirmed`의 3.6절 규칙은 DUT 역할의 `needs`를 읽는다.
   - 예: DUT 없는 편집기에서 `uses relay ign` / `ign.close`에 `left-held`가 서는지 정할 수 없다. 결정 35절의 3은 그 역할에 "모름" 위치를 주지만 그때의 두 경고의 답은 쓰이지 않았다. S2-N9b가 답을 지어내야 한다.

F19 [경미] 단위 29c. `docs/interfaces/hbs_record.md` 286행(4.5절 "쓰기"), `hbs_wire.md` 250행(8.1절)과 409행(16절의 35). 어긴 요구: `hbs_wire.md` 8절의 "쓰지 않는 것"(다시 읽으면 같은 값이 되지 않는 값), 같은 바이트의 보장.
   실패 방식:
   - 쓰기 규칙이 `Unencodable`로 드는 것은 "쓰는 표가 그 기호를 가질 때" 하나뿐이다.
   - 필드가 공개이므로 쓰는 쪽은 `UnknownUnit { value: 1200, symbol: "" }`을 지을 수 있다. 규칙대로면 `{"value":"1200","unit":""}`로 쓰인다.
   - 그런데 같은 절의 읽기 규칙은 빈 기호를 `WrongType { field: "unit" }`로 거절한다. 쓴 줄을 다시 읽지 못한다.

F20 [경미] 단위 29c. `docs/interfaces/hbs_record.md` 619행(14절의 29). 어긴 요구: 문서의 일관성, 상한의 이유를 적는 RS-5.
   실패 방식:
   - 29행은 `MAX_SCOPE_DEPTH` 64의 이유를 "`hbs_script::MAX_DEPTH` 16의 네 배: 한 파일의 겹침에 다른 파일의 그룹 호출이 더해진다"로 둔다.
   - 같은 단위가 쓴 38행은 파일마다 세면 82겹이라 64가 모자라고, 64는 반복을 호출을 지나 셀 때만 선다고 한다(결정 31절의 9).
   - `TooDeep`을 시험하는 S2-N11은 서로 다른 이유 둘을 읽는다.

F21 [경미] 행 i1. `crates/hbs_engine/src/fit.rs` 158~166행(선언 점검이 `role_fits` 고리 앞), `docs/interfaces/hbs_engine.md` 541행(16.2의 4 "1~3이 3절의 맞춤보다 먼저다"). 어긴 요구: 수용 기준 1, AGENTS 9절.
   실패 방식:
   - `declarations_in_this_stage`를 `role_fits` 고리 뒤로 옮겨도 모든 시험이 통과한다. `a_declared_safe_order_is_not_in_this_stage`와 그룹 사례는 맞는 계획과 프로필(`runnable_pass`, `dut_board_a`)만 쓰기 때문이다.
   - `safe_order`를 선언했고 역할이 맞지 않는 프로필에서 16.2절의 답은 `NotInThisStage`이고, 그 변이의 답은 `ContextMismatch { role }`이다.

F22 [경미] 행 i1·i2. `docs/interfaces/hbs_sim.md` 957행과 1298행("H20부터는 … 주도 세션의 확인을 기다린다"), `docs/interfaces/hbs_engine.md` 805행(16.22절 "주도 세션이 확인한다"), `crates/hbs_simhost/src/session.rs` 248행("(question Q3)"). 어긴 요구: 수용 기준 4, 결정 17절(문서가 사실이다).
   실패 방식:
   - 결정 34절은 H20~H35와 16.22를 받아들였고 Q3에 답했다(34절의 1: 채널 없는 장치의 채널은 끝점 id).
   - 지금 트리를 읽는 S2-N14와 S2-N15는 그것을 아직 열린 것으로 읽는다. `session.rs`의 주석은 받아들여지지 않은 답(채널 `1`)을 열린 물음으로 적는다.
   - 아직 확인을 기다리는 것은 행 j0의 H36부터뿐이다.

F23 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 566행(11.3절의 `device.mark` 행). 어긴 요구: 정직성 규칙 1, `hbs_record.md` 4.1절의 `mark`(`t`는 엔진 시계 구간).
   실패 방식: 이 행은 "알린 `t`와 `clock`은 기록에 남지만 엔진은 자기 구간을 쓴다"고 적는다. 그런데 `Input::Marked`(`crates/hbs_engine/src/port.rs` 225행)에는 그 멤버가 없고 기록의 `mark` 줄의 `t`는 엔진 구간이다. 기록을 읽는 사람은 어댑터가 알린 장벽 시각을 찾지만 어느 줄에도 없다.

F24 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 950행(20.4절 A9). 어긴 요구: AGENTS 2절의 1, 지시의 "추측 금지".
   실패 방식:
   - A9는 "`read_input`의 읽기 실패가 '없음'이면 `Missing`, 그 밖은 `Unreadable`"이라 한다.
   - 그런데 `InputError::Read { path, detail: String }`은 시스템의 글만 지닌다. 이 가지와 main `0acdb2d` 모두 그렇다.
   - 이미지 파일이 없을 때 S2-N16a는 OS 글(로캘에 따라 다르다)을 읽어 짐작하거나, 계약에 없는 둘째 조회를 해야 한다.

F25 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 931행(20.3절), 1176행(20.14절), `report.md` 행 i3의 요청 9(S2-N16b의 넘김 목록). 어긴 요구: 계획 W-1과 계약 48(= 50)의 "Skeleton"(바뀌는 1단계 시험은 넘김으로 이름 붙는다).
   실패 방식: S2-N16b가 `run`을 A0~A12로 바꾸면 `hbs_cli/tests/load`의 아래 넷의 기대가 달라지는데, 넷 다 목록에 없다.
   - `a_toml_file_that_is_not_utf8_names_the_place_and_up_to_four_bytes`(298행): `Toml{InvalidUtf8}`가 `Chain(NotText)`와 발췌로 바뀐다.
   - `a_file_that_is_not_toml_names_the_place_and_shows_the_line`(317행): `Toml`이 `Chain(Toml)`로 바뀐다.
   - `a_path_that_is_not_unicode_is_refused_not_written_as_another_text`(126행): A0은 `packs()`를 `sim_host()`보다 먼저 본다.
   - `a_type_file_of_the_install_that_does_not_decode_stops_the_run`(376행): `Install::type_files`가 없어지고, 복호하지 못한 타입은 멈추지 않는 레지스트리 문제가 된다.

F26 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 945행(20.4절 A4). 어긴 요구: 20.13절(가정하면 안 되는 것과 한계를 적는다), HB-20.
   실패 방식:
   - `RunRequest.dut = InputRef { path: ecu_b.dut.toml, expected: Some(d) }`이고 `ecu_b`가 `ecu_a`를 넓힌다고 하자.
   - A4는 `read_profile_chain(dut, &[d])`를 부른다. main의 `hbs_files`(`chain.rs`의 `LengthMismatch`)대로 그 답은 언제나 `LengthMismatch { expected: 1, read: 2 }`이고 종료 2다.
   - 다이제스트를 준 호출자는 사슬이 있는 프로필을 돌릴 수 없는데, 그 한계가 어디에도 적혀 있지 않다.

F27 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 949행과 951행(A8, A10). 어긴 요구: `PlanInput::listed`의 계약("Every other profile a `duts` line of `files[0]` names, in the order of the lines", `crates/hbs_plan/src/input.rs` 95행).
   실패 방식: A8은 모든 테스트 파일의 이름을 한 목록으로 모으는데, A10은 파일마다의 `PlanInput`에 그 가운데 무엇을 주는지 적지 않는다. 예: 파일 둘 가운데 `b.hbt`만 `duts ecu_c`를 쓰고 `ecu_c`가 `NotLoaded`다. 모은 목록을 받은 `a.hbt`의 계획에는 그 이름을 쓴 `duts` 줄이 없어 진단을 둘 자리가 정해지지 않는다.

F28 [경미] 행 i3. `docs/interfaces/hbs_cli.md` 191행(6.1절 0번). 어긴 요구: 문서의 정확성.
   실패 방식: 실패 칸에 넷째(`NotInThisStage`)를 더했는데 "셋 다 사용법 오류처럼 종료 2"가 남았다. `TestCount`, `NotInThisStage`, `NotUnicode`, `OutPath`의 넷이다.

F29 [경미] 행 j0. `crates/hbs_engine/tests/stage_two/mod.rs` 193~221행, `docs/interfaces/hbs_engine.md` 782행(16.19절). 어긴 요구: AGENTS 9절(시험이 이름 붙인 변이를 잡는다).
   실패 방식:
   - 시험과 16.19절은 "a selection check after the fit"를 잡는다고 적는다. 그 단언은 `answer(none, registry_std(), dut_ecu_a()) == Err(NotInThisStage)`다.
   - 그런데 `ecu_a`는 `safe_order`를 선언하므로(`fixtures/s2/example/duts/ecu_a.dut.toml` 5행), `fit`이 선택과 상관없이 `NotInThisStage`를 낸다(`declarations_in_this_stage`). 선택 점검을 `fit::fit` 뒤로 옮겨도 두 단언 모두 같은 답이다.
   - 205행의 이유("no role `main` of `supply@1`")도 실제 이유가 아니다.

F30 [경미] 행 j0. `crates/hbs_plan/src/preflight.rs` 124~126행(`as_str`의 문서 주석), `docs/interfaces/hbs_plan.md` 6.3절, `hbs_record.md` 18.1절. 어긴 요구: 표면의 글과 계약 문서가 같다.
   실패 방식: 주석은 "the layer (`preflight`) tells it from a diagnostic of the same spelling"이라 적는다. 6.3절은 사전 점검의 거절에 층이 없고 목록 `refusals`가 단계를 말한다고 적는다. 주석을 읽는 쪽은 층 `preflight`가 있다고 본다.

F31 [경미] 행 j0. `docs/interfaces/hbs_cli.md` 952행(20.4절 A11). 어긴 요구: AGENTS 4절(실패는 원인이 보이는 오류로), 9절(삼킨 오류).
   실패 방식: A11은 "`encode_units`의 거절은 적재 오류가 아니다"라고만 적고, `Err`일 때 호스트가 무엇을 하는지 적지 않는다. 그 글로는 S2-N16b가 `--input units`를 빼고 실행을 이어 갈 수 있다. 그러면 시뮬레이터는 제품 표로 복호하고, 머리의 `units`와 다른 표를 쓴다.

F32 [경미] 행 j0. `docs/interfaces/hbs_record.md` 894행(18절 `outside_region`의 `first`, `last`: "JSON 정수")과 281행(4.5절의 주소 `{"value":"536870912","as":"address"}`, 십진 글). 어긴 요구: 한 기록 안에서 같은 종류의 값은 한 철자다(4.5절).
   실패 방식: 같은 주소가 한 `action` 줄의 `args`에서는 십진 글로, `region`에서는 JSON 정수로 선다.

F33 [경미] 행 j0. `docs/interfaces/hbs_engine.md` 519행(16.1절 `StreamItem`: "사건 읽기의 선언에 대 읽은"), 525행(`Effect::Subscribe`: "역할의 사건 읽기 하나"), `hbs_record.md` 231행(`subscribe`의 `reading`), `hbs_engine.md` 698행(16.14절), `hbs_sim.md` H35·H41. 어긴 요구: 결정 34절의 8(16.14절을 21.2절에 맞춘다), 두 문서가 한 뜻이다.
   실패 방식:
   - 16.14절과 `hbs_sim.md`는 이제 쌍둥이가 내는 타입 스트림의 구독도 받는다. 예: `s3_cycle`의 `start bus.log as trace`, `can`의 `[stream.log] records = "frame"`.
   - 그런데 16.1절의 표는 `Subscribe`와 `StreamItem`을 사건 읽기로만 적는다.
   - 그래서 S2-N14와 S2-N12에게 다음이 두 글로 남는다: `log` 구독의 `reading` 이름, 그 항목을 어느 선언(`frame`)에 대어 읽는지, 기록의 철자.

F34 [경미] 행 j1(첫 실행). `crates/hbs_record/src/fixtures/stage2.rs` 13~15행. 어긴 요구: 문서가 사실이다.
   실패 방식: 모듈 주석은 "`s1_boot`, …, `demo_fan`의 기록은 쓰지 않았고 결정을 기다린다"고 적는다. 그런데 그 기록과 fixture는 행 j1 마무리가 `records_b.rs`와 `results_b.rs`에 썼고, 9af6608에서도 주석은 그대로다.

F35 [경미] 행 j1(마무리). 위치: `fixtures/s2/runs/s2_flash.run.jsonl` 10행(n 9), `crates/hbs_record/src/fixtures/records_b.rs` 623~631행, `docs/interfaces/hbs_record.md` 799~813행(16.5절 "기록이 정한 읽기"). 어긴 요구: 지시의 "추측 금지", AGENTS 2절의 1.
   실패 방식:
   - 신원 읽기 `probe.read32`는 프로필 `[identify]`(`probe.read32 addr=0x1FFF0000 == 0xEC0A0001`)에 없는 `mask=4294967295`(타입 기본값)를 싣는다.
   - 기본값을 채우는 것은 계획의 결합이다(결정 23절의 7). `[identify]`의 조건은 계획이 아니라 `Engine::new`가 묶는다(`hbs_engine.md` 16.11절 "조건의 묶음"). 그 묶음이 기본값을 채운다는 글은 없다.
   - 이 선택은 16.5절의 읽기 표(1~11)에도 없다.
   - 적힌 계약대로 기본값 없이 읽는 엔진(S2-N14)은 기준과 다른 기록을 낸다. 아니면 기록에서 규칙을 거꾸로 읽어야 한다.

F36 [경미] 행 j1(마무리). 위치: `fixtures/s2/runs/stream_faults.run.jsonl` 35행(n 34), `hbs_record.md` 16.5절 읽기 4. 어긴 요구: `hbs_engine.md` 686행 16.13절의 표("사건 줄, 판정 불가 … 알면 `through`"), B16 (c).
   실패 방식:
   - 다섯째 step(`Mark refused`)에서 구독 `s1`은 살아 있고, 그 워터마크는 셋째 step의 `sim.advance` 답으로 3 s로 알려져 있다(B16 (c)). 그런데 판정 줄에는 `through`가 없다.
   - 읽기 4가 그렇게 골랐지만, 그 칸은 16.13절의 "알면 `through`"와 어긋난다는 것을 적지 않았다.
   - 16.13절대로 쓴 엔진은 `"through":3000000000`을 내고 기준과 다르다.
   - 넷째 step(구독 거절)은 스트림이 없으므로 `through`가 없는 것이 맞다.

F37 [경미] 행 j1(마무리). 위치: `fixtures/s2/runs/stream_faults.run.jsonl` 21~25행(셋째 step), `hbs_record.md` 16.3절 표의 셋째 줄. 어긴 요구: 계획 1.3절(`stream_faults`가 "watermark on a foreign clock"을 증명한다), 지시의 보고 의무.
   실패 방식:
   - 이 step에서는 `sim.advance`의 답(3 s = je)이 이미 워터마크를 주고, 판정은 `Raw` 항목 셋으로 이미 판정 불가(관측 공백)다.
   - 그래서 `adapter` 시계의 `through_ns` 3 s를 워터마크로 잘못 세는 엔진이나 호스트도 바이트가 같은 기록을 낸다. 이 기준은 그 변이를 잡지 못한다.
   - 그런데 16.3절은 그것을 이 step이 "마련된 잘못"으로 든다. 보고도 행 j1이 여섯째 step을 고친 이유(B16 (c))가 여기에도 선다는 한계를 적지 않았다. 그 변이를 잡는 것은 프로세스 없는 사례 `foreign_clock_watermark`(엔진 16.15절)뿐이다.

F38 [경미] 행 j1(마무리)과 j2. 위치: `docs/interfaces/hbs_cli.md` 1300행(21.7절, 행 j2가 문장을 덧붙인 줄), `hbs_record.md` 704행("(16.5절의 요청)"). 어긴 요구: 수용 기준 4, 정직성(없는 사례를 가리키지 않는다).
   실패 방식:
   - 일곱째 step이 `subscription_unknown`으로 바뀐 뒤에도 21.7절은 S2-N16b가 "모르는 구독과 credit 없는 메시지(`stream_faults`)"를 닫는다고 쓴다. 기록과 대화록 어디에도 credit 없는 메시지가 없다(`hbs_wire.md` 20.5절의 7은 모르는 구독이다).
   - 그래서 S2-N16b는 `stream_faults`에서 `credit_exceeded`를 찾는다. 행 j2는 요청 7로 보고만 했고, 행 j1의 요청 2는 21.3절만 든다.
   - `hbs_record.md` 704행의 "(16.5절의 요청)"은 가리키는 곳이 없다: 16.5절에 credit에 관한 요청이 없다.

F39 [경미] 행 j3. `docs/interfaces/hbs_record.md` 851행(16.6절). 어긴 요구: 문서가 기준 파일과 같다.
   실패 방식: `run a_pass`와 `run a_sim_lost`의 값을 `96d14b98…5f`로 적었다. `runs.txt` 47·87행의 값은 `…923f5e`로 끝난다. 다른 일곱의 줄임은 맞다.

F40 [경미] 행 j2. `docs/interfaces/hbs_wire.md` 680행(20.7절), `crates/hbs_wire/tests/stage_two_transcripts/variants.rs` 186~299행의 주석. 어긴 요구: 문서가 파일이 담은 것을 적는다.
   실패 방식:
   - 문서는 "`as`의 일곱 철자와 모르는 철자 하나가 `args`, `values`, `data`마다" 있다고 한다.
   - 그런데 `fixtures/s2/transcripts/variants.lines`의 `args`(6행과 8행)에는 알려진 일곱만 있다. 모르는 `float`는 둘뿐이고 `values`와 `data`에 있다. 시험(295행)도 `args`에서 모르는 철자를 요구하지 않는다.
   - S2-N15와 S2-N12는 그 줄을 찾고 얻지 못한다.

F41 [경미] 행 j2·j3. `fixtures/README.md` 68행(2단계 대화록 행), `docs/interfaces/hbs_sim.md` 1271행(26.1절). 어긴 요구: 문서끼리 같은 규칙을 말한다.
   실패 방식:
   - 두 곳은 `sim_streams`를 포함한 모든 `< ` 줄을 `mask_transcript_line` 뒤에 바이트로 견준다고 적는다.
   - 그런데 `hbs_wire.md` 20.6절, 20.11절의 6, `hbs_sim.md` 1181행(22절)은 `sim_streams`의 `rejected` 두 줄을 종류와 비지 않은 `detail`로만 견준다.
   - README나 26.1절을 따르는 S2-N15는 계약이 아닌 `detail` 글에 묶인다.

F42 [경미] 행 j2·j3. 위치:
   - `crates/hbs_cli/tests/run_digests/mod.rs` 61~68행
   - `crates/hbs_simhost/tests/stage_two_premises/mod.rs` 76~83행
   - `crates/hbs_simhost/tests/reissues/mod.rs` 12~13행과 45행
   - `crates/hbs_wire/tests/reissues/mod.rs` 192~200행(`std.txt`의 경로 이름표로 찾는다)
   어긴 요구: `fixtures/README.md` 덧붙임 1("옮겨 둔 경로를 글로 적지 않는다. 그래서 전환은 어떤 시험의 기대값도 바꾸지 않는다"), 결정 24절의 문제 3(S2-CX가 바꿀 시험은 셋).
   실패 방식: 새 시험 넷이 옮겨 둔 경로 `fixtures/s2/packs/std/...`를 글로 적는다. S2-CX가 std 팩을 `packs/std/`로 옮기면 다음이 일어나는데, 모두 S2-CX 범위의 "세 시험" 밖이다.
   - 그 `include_bytes!`가 컴파일되지 않는다.
   - `std.txt` 이름표 찾기가 실패한다.
   - `hbs_simhost/tests/reissues`의 `assert_ne!(stage_two, stage_one)`이 실패한다(`packs/std/types/supply.type.toml`이 2단계 바이트가 된다).

## 계약의 문제

1. **확인되지 않은 자극과 멤버 없는 되읽기 그룹** (행 h1, `hbs_plan.md` 3.6절 252~254행, 결정 29절의 3이 받아들임).
   - 규칙은 "그 동작이 `confirmed_by`를 선언하지 않았거나, 그 확인 읽기가 그룹에 들고 DUT 역할의 `needs`가 그 그룹을 들지 않으면 선다"이다.
   - std `relay@1`의 `state`는 뿌리의 읽기이고(출처의 상한 `setpoint_readback`), 되읽기 능력은 멤버 없는 그룹 `readback`이다(`hbs_catalog.md` 898행).
   - 그래서 `ecu_a`의 `ign`(`needs` 없음)에서 `ign.close`는 확인되는 자극으로 읽히고, `suite` 23행의 `never bus.frame id=0x7FF`에는 깃발이 없다.
   - 같은 줄이 근거로 드는 설계 3장("되읽기 없는 릴레이는 지령(미확인)")과 계획 계약 25("the type's ceiling is not enough")는 바로 이 경우를 미확인으로 본다.
   - 행 h2의 통과 사례와 행 j1의 `suite` 기록도 이 읽기에 기댄다.
2. **`role-conflict`가 앞 파일을 값으로 갖지 않는다** (행 h1, 4.11절). 계획 계약 25는 "a plan error that names both files"라고 한다. 문서는 앞 파일을 메시지에만 두는데, 메시지는 계약이 아니고 같음에서도 빠진다. `DiagnosticData`(None, Limit, Profile)에는 파일을 실을 갈래가 없다.
3. **기록의 `refused` 줄에 진단의 `Profile` 데이터가 설 자리가 없다** (행 h2·29c).
   - 자리: `hbs_record.md` 207행, `RefusedDiagnostic::exceeded`, `crates/hbs_cli/src/run.rs` 165~168행.
   - `exceeded`에는 `DiagnosticData::Limit`만 든다. 그래서 거부된 실행의 기록에서 프로필이 빠진다. 예: `ecu_b`에 대한 `dut-value-missing`, `safe-order-unknown`.
   - 목록의 프로필에서 찾은 `limit-exceeded`(`Profile { profile, limit: Some(note) }`)는 한계 노트 없는 한계 진단으로 기록된다(HB-12, 정직성 규칙 5).
   - 어느 계약(29c, 50)도 이 자리를 정하지 않았다.
4. **메시지 글의 주인** (행 h2). 두 곳이 다르게 말한다.
   - `hbs_cli.md` 351행(7.3절)은 `<메시지>`의 글이 "계약이 아니다"라고 한다.
   - 결정 31절의 3은 `boot.messages`를 기준으로 삼았고, `hbs_plan.md` 4.13.3절도 그 파일이 글을 고정한다고 한다.
   - S2-N16a가 `hbs_cli.md`만 읽으면 메시지 글을 견주지 않는다.
5. **4.12절의 머리 문장과 표** (행 h1, 결정 29절이 받아들임).
   - 358행은 `Profile` 데이터를 "목록의 프로필에서 찾은 것"에만 준다. 그런데 같은 절 표의 `safe-order-unknown`과 `safe-order-incomplete`는 실행의 프로필에 대해 `Profile`을 싣는다.
   - 두 진단은 프로필에 대한 것인데, 프로필 파일의 범위가 계획 입력에 없어 시험 파일의 `0..0`에 선다.
   - 그 결과 모르는 이름과 빠진 역할이 어디에도 값으로 보이지 않는다(F17, 정직성 규칙 2). 결정 29절이 데이터 `Profile { profile }`을 받아들인 것이 이 점을 보지 않았다고 본다.
6. **H31과 `hbs_sim.md` 21.3절의 전제가 main에서는 참이 아니다** (행 i1·i2, 결정 34절이 H31을 받아들임).
   - 21.3절은 "이 단계의 `World::new`는 계약 24의 꼴을 가진 쌍둥이를 `NotInThisStage`로 거부한다. 그래서 `groups`와 `ratings`는 21.2절의 답과 같은 바이트다", "이 단계의 세계는 사건을 내지 않는다"라고 한다. `hbs_simhost/src/session.rs` 243~248행의 주석도 같다.
   - main의 S2-N10(결정 33절)은 그 꼴을 받아 돈다. 그래서 3b 병합 뒤 `hbs-sim.exe`가 계약 24의 타입 파일을 받으면 다음이 된다:
     - 열기 답이 선언된 정격과 그룹 대신 `"groups":[]`, `"ratings":{}`를 싣는다.
     - 채널 없는 타입에 `"channels":["1"]`을 싣는다(결정 34절의 1과 다르다).
     - 사건을 꺼내지 않아 사건을 내는 쌍둥이에서 `EventOverflow` 뒤의 호출이 모두 `rejected`가 된다.
   - 제품 길은 1단계 std 타입만 넘기므로 손으로 띄울 때와 시험에서만 닿는다.
   - 결정 38절의 S2-C3m 맞춤 목록(`OutsideRating`, `pack_units`, 만나는 문서 줄)에 이 두 문장과 주석이 드는지, S2-N15의 지시로 가는지 정해야 한다.
7. **호스트가 정격과 그룹을 비우는 것과 물결의 차례** (행 i1·i2).
   - `hbs_cli/src/session.rs`의 `OpenedRole`은 열기 답과 상관없이 `ratings`와 `groups`를 비운다(S2-N16b까지).
   - 물결 4(S2-N14의 정격·그룹 가드, S2-N15의 열기 답)와 물결 5(S2-N16b) 사이에는 끝점이 알린 정격과 그룹이 엔진에 오지 않는다.
   - S2-N14와 S2-N15의 지시가 그 사실을 적지 않으면, 엔진의 점검이 빈 목록을 "알리지 않음"으로 읽게 된다.
8. **`hbs check`의 `건너뜀(<이유>)`** (행 i3, `hbs_cli.md` 967행, 970행). `ux.md` 3절은 `건너뜀`을 판정 축에 두고 "판정 낱말은 엔진의 기록에서 접은 판정에만 쓴다"고 한다. 계획 계약 48(= 50)이 그 줄을 정했고, 같은 절은 "판정 낱말을 쓰지 않는다"고 적는다. 계획과 `ux.md`가 어긋난다.
9. **`PlaceNotRead`의 글 "읽지 않음(이 단계에 없음)"** (행 i3, `hbs_cli.md` 1079행). 20.15절의 18로 받아들여졌다. 그러나 고정 어휘 밖의 상태꼴 문구이고, 같은 뜻의 `쓸 수 없음(이유)`가 있다. AGENTS 2절 끝의 규칙("상태 문구는 `ux.md` 3절의 고정 어휘만")과 맞는지 다시 볼 일이다.
10. **버리는 워터마크** (행 i3, 21.3절의 5, 21.8절의 2, 결정 34절이 받아들임). 모르는 시계나 메시지 수준의 모르는 멤버가 있으면 `through`를 넘기지 않으므로, 그 워터마크는 기록에 흔적이 없다. B16은 "recorded and not used"다(정직성 규칙 2).
11. **B8은 어댑터가 credit을 지키는 것에만 기댄다** (행 i3, 행 j1 마무리, F5와 함께).
    - 21.3절의 3, 4, 7(처음 credit 1, 한 메시지마다 쓰고 곧 돌려준다)대로면 호스트가 메시지를 볼 때 남은 credit은 언제나 1이다. 그래서 `credit_exceeded`에 닿을 수 없고, B9의 credit 점검은 어떤 어댑터 위반도 잡지 못한다.
    - 계획 1.3절의 "event without credit"도 기준이 될 수 없다.
    - `hbs_rpc`는 `LOSSY_HEADROOM`과 stderr 규칙을 공개하지 않으므로, `hbs_cli`는 B8이 말하는 묶음을 단언할 수 없다.
    - 설계 4장의 보장("원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다")이 3단계 안전 관문의 항목인지, 상수와 `hbs_rpc`의 값을 누가 정하는지는 주도 세션의 일이다.
12. **`Stream::at`과 `event` 줄의 `at`** (행 j1 마무리의 읽기 1, 행 j2의 `hbs_wire.md` 20.4절). 결정 29~37절에 이 답이 없고, 기록과 대화록이 이 미결 읽기에 함께 기댄다. S2-N14와 S2-N16b 전에 세 문장이 정해져야 한다.
    - `hbs_cli.md` 21.2절과 6.5절, `hbs_engine.md` 16.14절은 `Input::Stream`의 `at`이 "지금"이라 한다.
    - 그대로 읽으면 `sim.advance` 동안 300 ms에 온 배너는 `at` = 200 ms(앞 순간)를 받는다. 항목의 이른 쪽 경계는 300 ms이므로 E3의 증거 구간 [e, a]가 뒤집힌다.
    - 기록(메시지의 순간)과 `hbs_wire.md` 20.4절(그 메시지가 선 `sim.advance`의 답)만이 16.3절, E10과 맞는다.
13. **16.13절 표의 "(관측 공백이면 `je` 아래)"가 너무 좁다** (행 j1 마무리, `hbs_engine.md` 686행). `seq`의 빈틈(둘째 step)과 `Raw` 항목(셋째 step)이 만든 관측 공백은 워터마크가 je인데도 판정 불가(관측 공백)다(E5). 기록(`through` = je)이 맞고 괄호가 틀렸다고 본다.
14. **읽기 10과 6.3절의 규칙 5가 다르다** (행 j1 마무리). 무게 있는 후보가 없는 범위는 첫 미평가 줄의 판정을 받는다(`suite`의 step `Glitch`가 `NotEvaluated`). 같은 처지의 테스트는 규칙 5로 `NoVerdict`다. S2-N11이 둘을 한 규칙으로 접으려면 한쪽이 정해져야 한다.
15. **두 꼴을 커밋하지 않은 스크립트 하나로 썼다** (행 j1 마무리, 보고의 "달라진 곳" 2).
    - 타입 있는 꼴과 바이트를 `target\j1\gen.py` 하나가 한 시간표에서 적었다. README 규칙 8과 계획 7.1절은 손으로 쓴 두 모양을 일찍 견주기를 기대한다.
    - 이렇게 쓰면 S2-N12의 견줌은 스크립트의 철자 매핑만 확인한다. 시간표의 실수는 두 꼴에 똑같이 들어가 S2-N14에서야 드러난다.
    - 그 스크립트는 저장소에 없어 검토할 수 없다. 받아들일지는 주도 세션이 정한다.
16. **결정 34절의 9와 행 j0의 꼴** (행 j0).
    - 결정은 "give the refused line's diagnostic a layer and kind spelling for preflight"였다. 행 j0은 층 없는 둘째 목록 `refusals`를 두고 `diagnostics`를 `[]`로 두었다.
    - 이유로 `Layer`가 닫힌 셋이고 "이 행의 범위 밖"이라 했지만, `crates/hbs_schema/src/**`는 꾸러미 범위에 있다.
    - 자리를 지어내지 않는 꼴이라 j0 쪽이 타당하다고 본다. 그래도 결정과 다르므로 S2-N12와 S2-N16b 전에 정해야 한다(j0 요청 2).
17. **선택이 뺀 것은 기록만으로 보이지 않는다** (행 j0). 고르지 않은 테스트와 고른 테스트가 없는 파일은 줄이 없다. 읽는 쪽은 머리의 `selection`과 `inputs`에 계획을 다시 대어야 안다(`hbs_record.md` 16.4절의 2, `hbs_engine.md` 16.9절). 결정 34절의 3 "the record shows it as such"를 이 읽기로 받을지 확인이 필요하다.
18. **결정 23절의 9와 30절의 전제가 서지 않았다** (행 j1~j3, F10). 두 결정은 S2-C4를 따로 둔 근거로 "S2-C3의 기록에는 `boot.hbt`가 없다"를 들었다.
    - 그런데 `debugger.type.toml`의 바이트가 바뀌면 다이제스트가 이어서 바뀐다: std 팩 다이제스트, 레지스트리 내용 다이제스트, 모든 2단계 기록 머리, 실행 입력 다이제스트, `ecu_a`의 타입 집합.
    - 그래서 행 j1~j3의 기준 전부가 닿는다.
    - 결정 38절의 S2-C3m 맞춤 목록에 다이제스트의 재발행이 없다.
19. **`a_sim_faults`의 `device.kick`** (행 j3, `hbs_wire.md` 21.3절의 2). "묶음 A와 B 밖의 메서드"로 고른 `device.kick`은 계획된 묶음 C의 이름이다(부록 C 3.2.1절). 1단계가 뒤 묶음의 이름 `device.subscribe`를 골랐다가 묶음 B가 서자 거짓이 된 것과 같다. 묶음 C가 서면 대화록과 `hbs_wire/tests/reissues/mod.rs` 509행의 단언이 다시 거짓이 된다.
20. **`a_sim_faults`의 `trip`** (행 j3의 요청 3). `trip`은 이제 사건 읽기의 `unsupported`를 고정한다(21.3절의 3). S2-N15가 1단계 대화록 시험을 `a_<id>`로 옮기면, "타입에 없는 멤버 → `unsupported`"를 고정하는 기준 세션이 없어진다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 행마다의 PASS와 시험 수(마지막 1716)는 `target\gate-*.log`와 보고로만 안다. 로그가 보고된 커밋의 트리에서 난 것인지는 보고를 따랐다.
- 변이 주장(F1, F3, F9, F11, F21, F29와 행 검토들이 댄 변이)은 모두 코드를 읽고 한 추론이다. 넣어 돌리지 않았다.
- 결정 38절의 병합 트리(`n1`, `pkg/S2-C3m`)는 짓지도 읽지도 않았다. F10의 시험 실패와 계약의 문제 6은 main과 가지의 파일 차이, 시험 코드를 읽어 낸 결론이다.
- 계약 25의 `build`, 29d~f의 엔진·시뮬레이터 호스트·호스트 본문이 이 가지에 없어 아래를 실제로 지어 보지 못했다. 규칙과 타입 파일에 손으로만 대어 보았다.
  - 검사 파일 34개, 말뭉치의 결합 줄, 짝 다섯
  - 기록과 대화록을 내는 엔진, 쌍둥이 포트, 실제 시뮬레이터
- 아래 바이트 견줌을 멤버마다 하지 않았다:
  - `fixtures/s2/` 기록과 타입 있는 fixture(`records_b.rs`, `results_b.rs`). 행 검토가 손으로 본 것은 `s2_flash`, `stream_faults` 전부, `s3_cycle` 1회차, `suite`와 `demo_fan`의 판정 줄이다.
  - `stage2.rs`, `shapes.rs`, `forms.rs`의 계획 값과 `.plan`. 앞부분만 읽었다.
  - 두 검사 프로필과 `dut_check_roles()`, `dut_check_order()`.
- `completion_cases`의 `InsertUses` 패치가 `hbs_script`의 `InsertUses`와 같은지 보지 않았다.
- 행 j1의 생성 스크립트(`target\j1\gen.py`)와 해시한 글(`target\j1\run_<id>.txt`)은 저장소에 없어 읽지 않았다. 다이제스트는 문서의 글로 다시 셌다.
- 재발행의 바뀜 목록이 빠짐없는지는 볼 수 없었다. 생성과 시험이 같은 목록을 쓰므로 둘 다 빠뜨린 2단계 규칙은 잡히지 않는다.
- G 크레이트(`hbs_view_source`, `hbstudio`와 `hbs_plan` fixture를 읽는 것)가 이 표면 위에서 빌드되는지는 전체 gate의 몫이라 보지 않았다.
- 행 j0의 소절이 `report.md` 부록에만 있어, 그 행의 `NotInThisStage` 자리는 차이와 문서로만 대조했다.

REVIEW S2-C3 9af66085b9cf6aa1ae05a76128bd1d7a7d6809f6 verdict=수정 필요
