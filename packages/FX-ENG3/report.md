# FX-ENG3 보고
- rev: 16 | package: FX-ENG3 | status: done
- branch: pkg/FX-ENG3 | commit: 6cc43fdbbc180eaa22c12e8d24f355842ca75566 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절):
- 다 고친 것: FR-ALL-06, FR-ALL-07, FX-MRG 요청 2.
- 부분만 고치고 나머지를 요청한 것: FR-FNA-16(GEN-X-09와 같다, D-8).
- FX-GEN 요청 6의 D-8 몫: 그 부분 고침에 맞춰 기대를 바꿨다.
- 이의는 없다.

**수용 기준 1은 충족하지 못했다.** `hbs run --simulated`로 `host_only` 코드 명령을 끝까지 돌리려면 `hbs_cli/src/run.rs`와 `session.rs`를 고쳐야 한다. 두 파일은 범위 밖이다(리드에게 요청 1).

**변이 확인.** "잡는 변이"는 고치기 전의 코드에서 시험이 실패한다는 뜻이다. 모두 실제로 돌려 확인했고, 확인한 뒤 되돌렸다.
- `crates/hbs_engine/src`를 기점 d8a98970으로 되돌렸다.
  - 엔진의 `fx_eng3` 시험 다섯이 모두 실패했다. `streams::a_derived_reading_fits_…`도 실패했다.
  - 같은 상태에서 `hbs_cli`의 `fx_eng3` 가운데 FR-ALL-06/07 시험 셋이 옛 답으로 실패했다. 옛 답은 `Unavailable (uart.number: This engine version cannot read derived readings)`, 종료 4다.
- 엔진의 표적 변이 둘:
  - 맞춤이 선택을 무시하게 함(`applied`): `a_test_the_selection_left_out_…`이 실패했다.
  - 못 읽은 줄의 원문을 싣지 않게 함(`unread_inside`): `a_line_whose_number_cannot_be_read_…`이 실패했다.
- 계획의 변이 셋: 패턴 검사를 끔, `model_name_refusals`가 빈 목록을 냄, 시뮬레이션의 코드 명령을 옛 규칙으로 둠(모두 `cannot-simulate`).
  - `hbs_plan`의 FX-ENG3 시험 셋과, 기대를 바꾼 옛 시험 하나가 실패했다.

| 지적 | 한 일 | 시험 | 잡는 변이 |
|---|---|---|---|
| FR-ALL-06 (판단 2) | **고침.** 엔진의 맞춤(`fit.rs`)은 실행이 적용하는 부분만 본다.<br>- 적용하는 부분: 선택이 고른 테스트 가운데 건너뛰지 않은 것, 그리고 그런 테스트가 있는 파일의 `setup`과 `teardown`이다.<br>- 그 부분에만 서는 점검: 모르는 꼴, E9 자리, D-4 원천, 코드 명령 선언, 계획이 묶지 않은 역할, `[identify]` 묶음, 파생 읽기와 `start` 인자의 `Unsupported`.<br>- 모든 역할에 그대로 서는 점검: 계획의 역할 맞춤, 안전 동작의 규칙. 이것은 기존 안전 시험이 박아 둔 계약이다(`stage_two::guard::a_type_with_a_destructive_safe_verb_is_refused_by_engine_new`). | `hbs_engine` `stage_two::fx_eng3::a_test_the_selection_left_out_does_not_stop_the_chosen_one`<br>`hbs_cli` `fx_eng3::a_test_left_out_does_not_stop_the_chosen_one`(지적의 재현: 환영 예제에 `uart.number` 테스트를 더하고 `--test "Welcome banner"`로 돌림) | 옛 엔진은 고르지 않은 테스트 때문에 `Unsupported`를 냈다. 판정이 없고, 기록에는 머리만 남고, 종료 4였다. |
| FR-ALL-07 (판단 3) | **고침.**<br>- 뽑는 규칙은 `hbs_catalog::extract` 하나다. 계획(패턴 검사)과 엔진(값 뽑기)이 같은 함수를 부른다.<br>- 엔진은 원천 읽기(`uart.line`)를 구독한다. 항목마다 패턴으로 수를 뽑는다.<br>- 뽑은 값은 단위가 붙은 양이다. 출처와 시각은 원천 항목의 것이다.<br>- 수를 뽑지 못한 줄은 항목이 아니다.<br>- 창이 끝날 때 실패하면, 실패 줄의 `value`에 판정 구간 안의 마지막 "못 읽은 줄"의 원문과 그 출처를 싣는다.<br>- `let`이 값을 얻지 못하면 그 이름을 읽는 뒤 줄은 미평가다.<br>- 계획은 새 진단 `pattern-invalid`를 낸다. 패턴에 `{}`가 정확히 한 번이 아니거나, 계획 때 알 수 없는 값(`$name`)이면 이 진단이다. | `hbs_catalog` `extract::*` 다섯(손으로 쓴 표와 속성 시험 포함)<br>`hbs_engine` `stage_two::fx_eng3::a_derived_reading_is_judged_on_the_number_its_pattern_finds`, `a_line_whose_number_cannot_be_read_fails_with_its_text`, `never_on_a_derived_reading_meets_only_its_numbers`<br>`hbs_plan` `scenarios::binding::fx_eng3::a_pattern_holds_one_placeholder_and_is_known_when_the_plan_is_made`<br>`hbs_cli` `fx_eng3::a_numeric_reading_of_the_console_is_judged_on_its_number`, `a_line_whose_number_cannot_be_read_fails_with_the_line` | 옛 엔진은 모든 파생 읽기를 `Unsupported`로 거부했다(종료 4). 원문을 싣지 않는 변이, 패턴을 검사하지 않는 변이도 잡는다. |
| FX-MRG 요청 2 | **고침.**<br>- 새 공개 함수 `hbs_plan::model_name_refusals(dut, registry, model)`와 새 거절 `PreflightKind::ModelNameUnknown`(`model-name-unknown`, 주제는 `역할.이름`)을 두었다.<br>- 대어 보는 이름은 넷이다: `initial`의 상태 변수, 조건의 읽기와 필드, `draw`의 입력, `put`의 표. 세계가 `UnknownName`을 내는 바로 그 이름들이다.<br>- 부르는 곳: 사전 점검(`Simulated`, `SimulatedCommands`)과 `hbs check`·`hbs plan`(`check.rs`).<br>- `fx_cli`의 시뮬레이터 거부 시험은 입력을 바꿨다. 옛 입력(`draw` 입력 이름 `nope`)은 이제 사전 점검이 거부한다. 새 입력은 차원이 틀린 `current = "250 mV"`이고, 이것은 시뮬레이터가 스스로 거부한다. | `hbs_plan` `preflight::fx_eng3::a_model_name_the_twin_does_not_have_is_refused_with_role_and_name`<br>`hbs_cli` `fx_eng3::a_model_name_the_twin_lacks_is_refused_before_the_simulator_starts`<br>`fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault`(입력만 바꿈) | 옛 코드에서는 검사가 깨끗했고, 실행은 핸드셰이크 실패로 끝났다. |
| FR-FNA-16 (D-8), GEN-X-09 | **부분 고침과 요청.**<br>- 엔진: 시뮬레이션 대상도 `host_only` 코드 명령을 시작한다. 콜백은 가드를 지나 `CheckedCall`이 된다. `host_only`가 아닌 명령은 시작하지 않는다.<br>- 사전 점검: 새 대상 `PreflightTarget::SimulatedCommands { model, admitted }`를 두었다. 답은 아래와 같다.<br>　· `host_only`이고 호스트가 허락함: 거절 없음<br>　· `host_only`이고 허락하지 않음: `code-host-unavailable`<br>　· `host_only`가 아님: `cannot-simulate`<br>　· 기존 `Simulated` 대상(코드 호스트 없음): `host_only`는 `code-host-unavailable`, 아닌 것은 `cannot-simulate`<br>- 계약 문서를 고쳤다.<br>- **남은 것:** `hbs_cli`가 명령 프로세스를 띄우고 `Effect::Command`를 잇는 일. 요청 1이다. | `hbs_engine` `stage_two::fx_eng3::a_host_only_code_command_runs_in_a_simulated_session`<br>`hbs_plan` `preflight::fx_eng3::a_host_only_code_command_runs_on_a_simulated_target_the_host_admitted_it_to`<br>`preflight::an_external_callback_command_keeps_a_target_refusal_at_the_bound_line`(D-8대로 기대를 바꿈) | 옛 엔진은 벤치가 아니면 코드 명령을 시작하지 않았다. 옛 사전 점검은 `host_only`도 `cannot-simulate`로 거부했다. |
| FX-GEN 요청 6의 D-8 몫 | **기대를 바꿨다.**<br>- `tests/fx_gen`의 `code` 칸은 종료 2 그대로다. 이유 글이 `code-host-unavailable: lab.sample@1`이 되었고, `cannot-simulate`는 없어야 한다.<br>- `fixtures/s8/multi_profile/tests/code.hbt`는 주석만 고쳤다. | `fx_gen::the_pack_types_at_run_time` | `cannot-simulate`가 남으면 실패한다. |

**바꾼 기존 시험과 fixture.**
- `hbs_engine` `tests/stage_two/streams.rs`의 파생 읽기 시험 셋:
  - 이름을 바꿨다: `a_derived_reading_fits_and_always_on_an_event_is_refused_by_the_planner`. 패턴은 `V={}`다.
  - 필드를 단 손 지은 선언은 지금처럼 `Unsupported`다. 그 선언은 공유 픽스처 `console_with_a_number_field`다.
  - `…_answered_after_the_fit`는 그 손 지은 선언을 쓴다.
- `hbs_plan` `tests/preflight/mod.rs`: `an_external_callback_command_keeps_a_target_refusal_at_the_bound_line`.
- `hbs_cli` `tests/fx_cli`(입력), `tests/fx_gen`(`code` 칸과 주석).
- 루트 fixture: `fixtures/s8/multi_profile/tests/code.hbt`(주석만). 기준 파일과 기준 기록의 바이트는 바꾸지 않았다.

## 수용 기준별 근거

- **공통 4절 1.** 위 표다.
  - 시험은 모두 핵심 gate의 선택에서 돈다.
  - 그 선택은 바뀐 파일의 소유 크레이트(hbs_catalog, hbs_cli, hbs_engine, hbs_plan)와 범위의 크레이트 항목(hbs_cli, hbs_simhost, hbs_engine_client)이다.
- **공통 4절 2.** 계약 문서를 같은 커밋에서 고쳤다. 파일 끝에 붙인 절은 없다. 모두 다루는 절의 하위 절이나 그 곁에 두었다.
  - D-8:
    - `hbs_plan.md`: 2절 표면, 새 6.2.1(대상 표), 6.2의 옛 `NotSupportedYet` 문장.
    - `hbs_engine.md`: 코드 명령 절 아래 "시뮬레이션 세션의 `host_only` 코드 명령".
  - 판단 2·3:
    - `hbs_engine.md`: 3절, 새 3.1절, 16.33에 닫힘 표시.
    - `hbs_catalog.md`: 새 16.4.1(추출기 규칙).
    - `hbs_plan.md`: 새 4.4.2, 4.12 표의 `pattern-invalid`.
  - FX-MRG 요청 2:
    - `hbs_plan.md`: 새 6.2.2, 6.3 표의 `model-name-unknown`.
    - `hbs_sim.md`: 4.6에 문단 하나.
- **지시의 수용 기준.**
  1. 미충족(범위 밖).
     - 엔진과 사전 점검은 `host_only`를 시뮬레이션에서 받는다. 엔진 시험에서 판정과 기록이 나온다.
     - `host_only`를 빼면 시뮬레이션할 수 없다. 계획은 `cannot-simulate`로 거부하고, 엔진은 그 명령을 시작하지 않는다.
     - 명령줄 끝까지의 실행에는 요청 1이 필요하다.
  2. 충족.
     - 시험: `fx_eng3::a_test_left_out_does_not_stop_the_chosen_one`.
     - 결과: `Passed: Welcome banner`, 종료 0.
  3. 충족.
     - 숫자 조건: `a_numeric_reading_of_the_console_is_judged_on_its_number`가 통과한다. 값은 3300 mV, 출처는 measured다.
     - 못 뽑는 응답: `a_line_whose_number_cannot_be_read_fails_with_the_line`. 종료 1이고, 원문 `VBAT=?? mV`가 실리고, 뒤 줄은 미평가다.
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다.
- **공통 4절 4.** 핵심 gate PASS(아래).

## 설계 결정과 이유

- **패턴 문법(판단 3).**
  - `{}`를 정확히 한 번 둔 글이다. 앞뒤 글은 쓴 그대로 맞춘다.
  - 수는 `[+|-] 숫자 [. 숫자]`다. 지수와 16진은 수가 아니다. 정수부 앞의 0은 읽어 버리고, 점 뒤 자릿수는 둔다.
  - 가장 왼쪽 자리의 가장 긴 수를 고른다. 겹친 자리도 본다.
  - 이유: 설계 6.4의 예(`"VBAT={} mV"`)가 이 꼴이다. 수는 제품의 `Decimal` 문법으로 읽는다. 단위는 바꾸지 않는다.
- **못 읽은 응답.**
  - "그 읽기에 대한 줄"인데 수를 읽지 못한 것을 `Unread`라 한다. 앞 글이 있고 그 뒤에 뒤 글이 있는데, 그 사이에 수가 없는 줄이다.
  - `Unread` 줄은 항목이 아니다.
  - 사건 판정 규칙은 고치지 않았다. 그것은 FX-ENG4의 범위다. 원천 항목을 파생 항목으로 바꾸는 일만 `EventLine::item`의 첫머리에서 한다.
  - 실패 줄의 `value`에 원문을 싣는 근거는 판단 3이다("그 사실이 원문과 함께 이유가 된다"). 기록 형식(멤버, 철자)은 바꾸지 않았다.
  - 판정 불가와 통과에는 원문을 싣지 않는다.
- **패턴은 계획 때 아는 값이어야 한다.**
  - 엔진에 "실행 중 패턴 오류"라는 새 길을 만들지 않기 위해서다.
  - 맞춤(`inputs_fit`)도 같은 조건을 본다. 계획기를 거치지 않은 계획이 이 조건을 어기면 `ContextMismatch`다.
- **안전 동작의 규칙.**
  - 처음에는 연 역할에만 세웠다. 그러자 기존 안전 계약 시험이 실패했다. 그래서 되돌려 계획의 모든 역할에 둔다.
  - 이 규칙은 줄이 아니라 역할 타입에 대한 것이다.
- **D-8의 대상.**
  - 기존 `Simulated`는 그대로 두고 새 `SimulatedCommands`를 더했다. `#[non_exhaustive]`라 더하기만 한 것이고, 같은 때 FX-GEN2가 고치는 `hbs_cli/run.rs`를 건드리지 않는다.
  - `Simulated` 대상에서 `host_only` 명령의 답은 `code-host-unavailable`이다. D-8로 이 명령은 시뮬레이션할 수 있으므로 `cannot-simulate`가 아니다. 이 호스트가 코드 호스트를 세우지 않았다는 사실을 말하는 답이다.
- **S5-OD-3을 닫는 결정(판단 D-8 그대로).**
  - 코드 명령은 호스트에서 팩이 선언한 인터프리터로 돈다.
  - 명령이 부른 장비 역할은 쌍둥이가 받고, 그 호출도 가드를 지난다.
  - `host_only`는 "명령 자신이 장비나 포트를 열지 않는다"는 선언이고, 엔진은 그 선언을 믿는다.
  - HB-23의 "팩 프로세스를 띄우지 않는다"는 드라이버 프로세스를 말한다고 읽는다.
  - ADR은 문서 꾸러미의 몫이다.
- **모델 이름 검사의 자리.**
  - `hbs_plan`은 `hbs_sim`에 의존할 수 없다(계층 규칙). 그래서 세계의 이름 규칙을 계획에 따로 적고, 두 문서가 서로를 가리킨다.
  - 이름만 본다. 종류, 차원, 단위는 세계가 본다.
- **새 글(두 언어). 상태 낱말이 아니다.**
  - `pattern-invalid`
    - en: "The pattern is a text with one {} where the number stands, and it is known when the plan is made."
    - ko: "패턴은 수가 설 자리에 `{}`를 하나 둔 글이고, 계획을 지을 때 알려진 값이다"
  - `hbs check`의 `model-name-unknown` 자세한 것
    - en: "named in the model {path}; the twin of the role's type has no such name there"
    - ko: "모델 {path}에 쓰였으나 그 역할 타입의 쌍둥이에 그 자리의 이름이 없다"
- **`mod fx_eng3;`의 자리.**
  - `mod fx_gen;` 바로 뒤에 두되, 빈 줄로 나눈 별도 묶음으로 두었다.
  - 같은 묶음에 두면 rustfmt가 알파벳 차례로 `fx_eng3`를 `fx_gen` 앞으로 옮긴다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine, hbs_plan]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1866 file(s) from 41 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 579 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate를 통과한 작업 트리를 그대로 커밋 6cc43fdb로 만들었다. 전체 로그는 `D:\hbstudio-wt\n2\target\gate2.log`다.
- 첫 gate(`target\gate1.log`)는 실패했다.
  - 원인: 옛 시험 `an_external_callback_command_keeps_a_target_refusal_at_the_bound_line`이 판단 D-8 이전의 동작(`host_only` 명령도 `cannot-simulate`)을 박아 두었다.
  - 그 기대를 D-8대로 바꾼 뒤 gate를 다시 돌렸다.

## 계약과 다른 점, 남은 것

1. **수용 기준 1은 미충족이다.**
   - `hbs run --simulated`와 앱의 시뮬레이션은 아직 코드 명령을 허락하지 않는다.
   - 그래서 `host_only` 명령은 지금 `code-host-unavailable`로 거부된다(요청 1).
2. **사전 점검은 아직 계획 전체의 줄을 본다.**
   - 판단 2는 엔진에 대한 것이라 사전 점검(`Lines::of`)은 바꾸지 않았다.
   - 그래서 고르지 않은 테스트의 코드 명령이나, 쌍둥이 항목이 없는 멤버가 고른 테스트를 막을 수 있다.
   - FR-ALL-06의 재현은 여기에 해당하지 않는다. 파생 읽기는 사전 점검이 보지 않는다.
   - 요청 5.
3. **열 역할(16.9절)은 바꾸지 않았다.**
4. **`hbs_record.md` 5.2 표는 고치지 않았다.** 파생 읽기의 실패가 원문을 싣는다는 것은 `hbs_engine.md` 3.1에만 적었다. `hbs_record`는 FX-ENG4의 범위다(요청 4).
5. **소유자 확인 필요:** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 바꾸지 않았다.

## 리드에게 요청

1. **D-8의 `hbs_cli` 몫(범위 밖).**
   - `run.rs`:
     - 시뮬레이션에서도 `required_commands`의 명령마다 `packs::command::selected`로 허락을 세운다. 지금 `Destination::Simulation`에는 기계 저장소 뿌리가 없다.
     - 사전 점검은 `PreflightTarget::SimulatedCommands`로 부르고, 세운 `Program`을 세션에 넘긴다.
   - `session.rs`:
     - 시뮬레이션 세션이 `Effect::Command`를 잇는다. 지금은 `unreachable!`이다.
     - `bench/drive/commands.rs`처럼 한다: argv로 띄우고, 콜백을 엔진에 넘긴다. `Invoke`는 엔진의 `Effect::Call`로 쌍둥이에 가고, `Wait`는 `sim.advance`로 간다.
     - 명령 프로세스에는 실제 시간 한도를 둔다.
   - 앱 쪽 `engine_control.rs`도 같다.
   - 끝까지의 시험: `hbs-peer.exe`를 코드 명령으로 쓴다.
   - 그 뒤 `tests/fx_gen`의 `code` 칸과 `code.hbt`의 주석을 바꾼다.
2. **`hbs_cli/src/text.rs`의 `UnsupportedCause::DerivedReading` 글.**
   - 지금 글: "This engine version cannot read derived readings / 이 판의 엔진은 파생 읽기를 읽지 않는다".
   - 이제 이 갈래는 추출기가 읽지 못하는 선언에만 선다. 그 사실을 말하는 두 언어 글로 바꾸어야 한다.
3. **문서 꾸러미.**
   - S5-OD-3을 닫는 ADR.
   - `hbs_cli.md` 20.5의 2에 `model-name-unknown`을 더한다.
   - 설명서의 파생 읽기(패턴 문법, 못 읽은 응답).
4. **FX-ENG4와의 맞춤.**
   - `hbs_record.md` 5.2 표에 "파생 읽기 실패의 `value`는 원문"을 적을지 판단을 바란다.
   - 병합 때 `stream.rs`의 `EventLine::item`과 `at_end` 근처가 겹칠 수 있다.
5. **사전 점검의 적용 범위.** 판단 2를 사전 점검의 줄 검사에도 넓힐지 판단을 바란다.

REPORT FX-ENG3 6cc43fdbbc180eaa22c12e8d24f355842ca75566 gate=PASS
