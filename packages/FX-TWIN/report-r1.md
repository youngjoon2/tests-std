# FX-TWIN 보고
- rev: 16 | package: FX-TWIN | status: done
- branch: pkg/FX-TWIN | commit: 04604f18a65d2286f8ae42ed1f1bc44e80db4ee4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

커밋 둘: `d2fdf578`(응답 규칙), `04604f18`(읽기의 갈래). 각 커밋 앞에서 핵심 gate가 통과했다.

## 변경 요약

**지적별로 한 일**(공통 규칙 5절).

- **GEN-R-10, GEN-V-11: 고침.** 같은 원인이라 한 번에 고쳤다: DUT 모델의 **응답 규칙**(`on`).
  - 시험
    - `hbs_cli/tests/fx_twin`: `a_board_that_answers_passes_each_request_with_its_answer_in_the_record`, `the_same_tests_fail_with_a_board_that_answers_nothing`(실제 `hbs.exe run --simulated`)
    - `hbs_sim/tests/answer_rules`: 11개
    - `hbs_bench/tests/model_answers`: 3개
  - 변이(실제로 돌려 보고 되돌렸다)
    - 응답을 하나도 두지 않는 세계(`answer_call`이 곧바로 끝남, 곧 고치기 전의 동작): `fx_twin`의 board 시험이 종료 1(기대 0)로 실패한다. `answer_rules` 11개 가운데 8개가 실패한다.
    - 기다리는 응답을 조건이 깨져도 남기는 세계(`keep_held` 없음): `an_answer_comes_only_while_its_conditions_hold_from_the_call`이 실패한다.
- **GEN-V-12: 일부 고침, 나머지는 요청.**
  - 고친 것: 쌍둥이 언어의 넓힘(읽기의 갈래 `case`)과 세계의 뜻. 그 꼴로 전류 제한을 적은 팩 타입 `rig.psu@1`로 실제 `hbs.exe`의 전류 제한 사례를 돌린다.
  - 요청한 것: **std `supply` 타입 파일에 적는 개정**. 범위 밖의 파일이 함께 바뀌어야 한다(리드에게 요청 1).
  - 시험
    - `hbs_cli/tests/fx_twin::a_supply_at_its_current_limit_reads_the_limit_and_the_test_fails`
    - `hbs_sim/tests/reading_cases`: 4개
    - `hbs_catalog/tests/twin_cases`: 3개
    - `hbs_catalog/tests/properties`: 불변식과 키 목록
  - 변이: 갈래를 보지 않는 세계(고치기 전의 동작). `fx_twin`의 limit 시험이 종료 1(기대 2)로 실패한다. 제한 위에서 전류와 전압을 `otherwise`의 0으로 읽기 때문이다. `reading_cases` 둘도 실패한다.
- 이의: 없음.

**한 일**

- `hbs_bench`
  - `RuleEffect::On { role, verb, args }`.
  - 모델 복호기의 키 `on`: `on = { role = "<역할>", <동작> = { <인자> = "<글>" } }`.
  - 응답 규칙에서는 `draw`와 `on` 가운데 뒤에 쓴 키가 `key-conflict`다. 효과 키는 `emit`과 `put`이고, 둘 다 없으면 `effect-missing`이다.
  - 지적: `key-missing`(역할, 동작 키), 둘째 동작 키의 `key-conflict`, `name-invalid`, `value-type`.
  - `BenchKind`의 문서를 고쳤다.
- `hbs_sim`
  - 새 모듈 `answer.rs`.
    - 쌍둥이가 수행한 동작 호출(`Done`)마다 답한다. 답하는 규칙의 조건: 역할과 동작이 같다, 규칙이 적은 인자가 같은 값이다(양은 수로 견준다), 조건이 성립한다.
    - 응답 하나가 `지금 + after`에 기다린다. 응답의 시각에 그 응답의 조건이 성립하면 `emit`과 `put`을 적용한다.
    - 세계가 고를 때마다 조건이 깨진 기다리는 응답은 사라진다. 지연이 0이면 호출 안에서, 동작의 사건 뒤에 적용한다.
    - 기다리는 응답은 바뀜 시각이다(`next_event_time`, `advance`, `MAX_ACTIVATIONS`).
    - 상한은 `MAX_PENDING_ANSWERS` = 4096이고, 넘으면 `SimError::AnswerOverflow { limit }`이다.
  - `setup.rs`
    - 응답 규칙의 확인: 역할 `UnknownRole`. 동작이 타입에 없거나 쌍둥이 항목이 없으면 `UnknownName`. 인자는 `UnknownName`이나 `Mismatch`. 둘째 `on`과 `draw`는 `Mismatch`.
    - 읽기 갈래의 확인.
  - `run.rs`의 `read`: 항목의 `when`, 그다음 첫 성립 갈래(값 또는 값 없음), 그다음 `otherwise`. 단락 평가는 없다.
- `hbs_catalog`
  - `TwinReading::cases`와 `TwinCase { when, value: Option<TwinExpr> }`.
  - 복호기의 키 `case`. `fields`와 함께면 `key-conflict`. `case`가 있으면 `when`과 `otherwise`가 함께 필요하다. 빈 배열, 원소의 꼴, 원소의 `when`, 모르는 키를 지적한다.
  - fixture의 `TwinReading` 글자에 `cases: Vec::new()`를 더했다.
- `hbs_simhost`: `text::sim_error`에 `AnswerOverflow`의 글.
- 계약
  - `hbs_bench.md`: 5절의 규칙 키 표, 새 5.5절, 6절과 25절 표의 행.
  - `hbs_sim.md`: 머리, 새 5.6절, 새 6.5절, 8절의 표와 줄, 9절의 1, 10절, 11절.
  - `hbs_catalog.md`: 16.1의 W-3 표, 16.5의 쌍둥이 읽기 표 줄, 새 16.6.1절.
  - 절은 파일 끝이 아니라 다루는 절의 하위 절로 두었다.
- fixture
  - 새 `fixtures/s9/twin`
    - 프로젝트
    - 프로필 `board`, `mute`, `load`와 각 모델
    - `tests/ask.hbt`, `tests/limit.hbt`
    - 코드 없는 프로젝트 팩 `rig`(`types/psu.type.toml`)
  - `fixtures/README.md`에 행을 더했다.
- 시험 모듈 등록
  - `hbs_cli/tests/hbs_cli.rs`: `mod fx_twin;`를 `mod fx_simcmd;` 바로 뒤에 두었다.
  - `hbs_sim/tests/hbs_sim.rs`, `hbs_bench/tests/hbs_bench.rs`, `hbs_catalog/tests/hbs_catalog.rs`에 모듈을 등록했다.

**새 사람용 글**(상태 낱말이 아니다)
- 모델 지적 `key-missing`의 글(동작 키 없음)
  - en: `<자리>: Missing the verb whose calls the rule answers.`
  - ko: `<자리>: 규칙이 답할 호출의 동작 키가 없다`
- 시뮬레이터의 세계 오류(`hbs_simhost`)
  - `more than <상한> answers of the model would wait for their instant; the call is not taken`
  - 옆의 `EventOverflow` 글처럼 영어만이다: 응답의 `detail`이고 기록에 실리는 글이다.
- 새 상태 낱말: 없음.

## 수용 기준별 근거

**공통 4절**
1. 위의 지적 ID별 시험과 변이.
2. 판단이 걸린 계약을 같은 커밋에서 고쳤다: `hbs_bench.md` 5.5, `hbs_sim.md` 5.6·6.5, `hbs_catalog.md` 16.6.1.
   - 기록 계약(`hbs_record.md`, `hbs_wire.md`)은 바꾸지 않았다. 응답은 보통의 사건(스트림 항목)이고, 제한은 보통의 읽기 줄이어서 새 기록 사건이 필요 없었다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다. 포트, COM, 벤더 DLL, 바깥 네트워크를 열지 않았다.
4. 핵심 gate PASS(아래).

**지시의 수용 기준**
1. 충족. 실제 `hbs.exe run --simulated`, 실제 `hbs-sim.exe`로 `tests/ask.hbt`를 돌린다.
   - `board`
     - 결과: 셋 모두 통과, 종료 0.
     - 판정 넷의 증거가 각 요청의 응답이다. 콘솔은 창 시작에서 20 ms 뒤, CAN은 10 ms 뒤다.
     - 두 번 물은 테스트는 둘째 요청에 새 응답이 온다(증거 시각이 다르다).
     - 기록의 스트림 항목에 `version 1.0` 셋과 프레임 `0x7E8`(`02 50 01`, dlc 3)이 그 시각에 있다.
   - `mute`(답하지 않는 모델)
     - 결과: 셋 모두 실패, 종료 1.
     - 답을 기다리는 창마다 창 끝까지 판정되었고 증거가 없다(이유 있는 실패). 둘째 요청은 `미평가(earlier_failure)`다.
     - 기록에 응답 줄과 응답 프레임이 없다.
2. 충족. 다만 std `supply`가 아니라 팩 타입 `rig.psu@1`로 돌렸다(아래 「계약과 다른 점」 1).
   - 프로필 `load`: 보드가 150 mA를 몬다.
   - 1 A 제한: `cv`, `0.15 A`, `12 V`. 통과.
   - 100 mA 제한
     - 부하를 기대하는 테스트는 손 기대대로 실패한다.
     - 기록의 읽기 줄에 제한에 걸린 것이 보인다: `main.mode` = `cc`, `main.current` = `0.1 A`.
     - 제한의 전압은 쌍둥이가 값을 주지 않는다(지어내지 않는다). 그 읽기 줄은 `outcome` `unknown`(받은 답의 원문, `not_understood`)이고 그 판정 줄은 오류다.
   - 파일의 종료는 2다.
3. 충족. std 팩과 기존 손 기준 기록의 바이트를 바꾸지 않았다.
   - gate가 `hbs_cli`(scenarios, streams, headers 등), `hbs_engine`, `hbs_sim`, `hbs_simhost`, `hbs_catalog`, `hbs_bench`의 시험을 모두 돌렸고 통과했다.
   - std `console`·`can` 타입 파일은 그대로다. 응답은 모델이 하고, 쌍둥이는 바뀌지 않는다.
4. 충족. 순수 크레이트의 새 규칙마다 주입한 가상 시계로 단위 시험을 두었다.
   - `hbs_sim/tests/answer_rules`, `reading_cases`: 시각은 손으로 썼다.
   - `hbs_bench/tests/model_answers`, `hbs_catalog/tests/twin_cases`: 복호의 지적과 범위.

## 설계 결정과 이유

- **응답은 모델이 한다.**
  - std `console`·`can`의 타입 파일을 바꾸지 않았다.
  - 바꾸면 std 팩 다이제스트가 바뀌고 그것을 고정한 범위 밖의 표와 시험이 깨진다: `hbs_files::PRODUCT_PACK_TABLE`, `fixtures/s7/csv/std.digests`, `hbs_cli/tests/bench_run`과 `hbs_workspace/tests/trust`의 레지스트리 다이제스트.
  - 모델의 규칙이 "쌍둥이가 수행한 그 동작의 호출"에 답하면 타입의 쌍둥이(`set = {}`)를 바꾸지 않고 요청과 응답을 적을 수 있다.
  - 지시의 「쌍둥이가 보낸 것을 사건으로 남기고」는 세계가 수행한 호출(역할, 동작, 인자)을 응답 규칙의 계기로 삼는 것으로 했다.
- **`on`은 `RuleEffect`의 갈래다.**
  - `Rule`과 `SimModel`은 `hbs_plan`과 `hbs_engine`의 시험이 구조체 글자로 짓는다. 멤버를 더하면 그 크레이트가 깨진다(공통 규칙 3절: 공개 표면은 넓히기만 한다).
  - 열린 자리는 `#[non_exhaustive]`인 `RuleEffect`뿐이다.
  - 계기를 `when`에 쓰는 꼴은 피했다. 사건 읽기나 동작 이름을 `when`에 쓰면 `hbs_plan`의 사전 점검(범위 밖)이 `cannot-simulate`나 `model-name-unknown`으로 거부한다.
- **조건은 호출부터 응답까지 성립해야 한다.**
  - 대기 중인 레벨 규칙이 조건을 잃으면 활성화가 사라지는 것(`hbs_sim.md` 6.1)과 같은 뜻이다.
  - 응답 전에 전원이 꺼진 보드는 답하지 않는다.
  - 응답의 시각에도 조건을 다시 본다(같은 시각의 블록이 값을 바꿀 수 있다).
- **인자는 같음만 본다.** 규칙이 적은 인자만 보고 적지 않은 인자는 보지 않는다(사건 필터의 꼴). 양은 수로 견준다(표 열쇠와 같은 `same_key`). 식은 없다(설계 13장).
- **응답의 글은 리터럴뿐이다.** 호출의 인자를 응답에 옮기는 꼴은 넣지 않았다(되울림은 식이 된다).
- **상한 4096.** 세계는 동작 호출마다 상태를 복사한다(실패한 호출을 되돌리려고). 기다리는 응답이 많으면 호출이 느려지므로 사건 상한(65 536)보다 작게 두었다. 이유는 상수의 주석에 있다.
- **읽기의 갈래 `case`**
  - `when`과 `otherwise` 사이의 else-if다. 적은 차례가 우선이다.
  - 값 없는 갈래는 필드 없는 답이다: 모르는 전압을 지어내지 않는다.
  - 엔트리의 `values`는 그대로 남긴다. `hbs_plan`의 모델 이름 점검이 `entry.values`로 필드를 보기 때문이다(범위 밖).
  - 갈래마다 독립된 조건을 두는 꼴(모두 배타)도 생각했다. 둘 이상 성립할 때 첫 일치를 고르지 않으려면 오류여야 하는데, 차례 있는 우선이 선언이 더 분명하다고 판단했다.
- **판.** 모델 파일의 `schema`와 타입 파일의 major를 올리지 않았다.
  - `on`과 `case`는 이전에 `key-unknown`이라 그런 파일은 값을 내지 않았다.
  - 지금 파일은 같은 값으로 읽힌다. 계약 24의 `emit`, `put`과 같은 처리다.
- **`fixtures/s8/multi_profile`에는 더하지 않았다.**
  - 새 `.hbt`를 더하면 G 차선의 범위 밖 시험 둘의 기대가 바뀐다.
    - `hbstudio/tests/fx_prj`: 「프로젝트 · 파일 15개」
    - `hbs_workspace/tests/project_check`: 시험 파일 목록 `NOVA_A_EXITS`와 훑은 파일 목록
  - 그래서 회귀 사례는 범위의 새 자리 `fixtures/s9/twin`에 두었다(리드에게 요청 3). `multi_profile`의 기존 파일도 바꾸지 않았다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_sim, hbs_simhost]; crate entries [hbs_cli, hbs_engine]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s9/twin/.hbstudio/packs/rig/types/psu.type.toml)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1678 file(s) from 38 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 563 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 첫 커밋 앞의 gate(`target\gate1.log`)도 PASS였다.
- 둘째 커밋 앞의 첫 시도(`gate2.log`)는 scans에서 실패했다: 시험 글에 전송 필드 이름 `"outcome"`을 JSON 키로 썼다. 그 단정을 바꾸고 다시 돌렸다(`gate3.log`, 위).
- 전체 로그는 `D:\hbstudio-wt\n1\target\gate3.log`다.

## 계약과 다른 점, 남은 것

1. **std `supply`의 전류 제한은 아직 없다(GEN-V-12의 남은 몫).**
   - 꼴, 뜻, 시험은 있다. 실행 예는 팩 타입 `rig.psu@1`이다.
   - std 타입 파일 개정에는 범위 밖의 변경이 함께 있어야 한다(요청 1).
   - 지시의 목표 2(「std 전원 쌍둥이가 … 제한으로 읽는다」)는 그 개정 뒤에 닫힌다.
2. **값 없는 읽기의 판정.**
   - 쌍둥이가 필드를 주지 않은 읽기를 지금 호스트(`hbs_link::reply::invoked`, 모든 필드를 요구)는 결과 모름(`not_understood`, 받은 원문)으로 적는다. 엔진은 그 줄을 오류로 판정한다.
   - 값은 지어내지 않는다. 다만 원인 낱말 `not_understood`는 「쌍둥이가 모른다」를 정확히 말하지 않는다.
   - `hbs_sim.md` 5.4의 「그런 답을 받은 엔진은 필드가 없다고 기록한다」도 지금 동작과 다르다(요청 4).
3. **`on`의 이름은 계획이 먼저 보지 않는다.**
   - `hbs check`와 사전 점검은 `on`의 역할, 동작, 인자를 보지 않는다(`hbs_plan`이 효과를 `_`로 건너뛴다).
   - 틀린 이름은 시뮬레이터가 세계를 지을 때 원인과 함께 거부된다. 손으로 확인한 출력: `hbs-sim: … the world cannot be built: role uart has no reboot where it is used`, 실행 종료 2(요청 2).
4. **소유자 확인 필요:** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 바꾸지 않았다.

## 리드에게 요청

1. **std 0.7.0: `supply`의 전류 제한**(GEN-V-12의 남은 몫). 범위에 다음이 필요하다.
   - `packs/std/types/supply.type.toml`, `pack.toml`
   - `crates/hbs_files/src/product.rs`와 `tests/product_check`
   - `fixtures/s7/csv/std.digests`
   - `hbs_catalog`의 `product_supply_v1()`와 `digest_product_supply()`
   - 레지스트리 다이제스트를 손으로 적은 `hbs_cli/tests/bench_run/interactive.rs`, `hbs_workspace/tests/trust`
   - `docs/interfaces/hbs_files.md`, `hbs_catalog.md` 17절

   제안하는 쌍둥이 글은 아래다. 트립은 실제 전류가 OCP를 넘을 때다: 실제 전류는 모는 전류와 제한 가운데 작은 쪽이므로, 둘 다 OCP보다 커야 한다.
   ```toml
   [twin.reading.voltage]
   when = ["output == on", "current <= $limit"]
   value = "voltage"
   case = [{ when = ["output == on"] }]
   otherwise = "0 V"
   [twin.reading.current]
   when = ["output == on", "current <= $limit"]
   value = "current"
   case = [{ when = ["output == on"], value = "limit" }]
   otherwise = "0 A"
   [[twin.rule]]
   when = ["output == on", "current > $ocp", "limit > $ocp"]
   ```
   「제한에 걸렸다」를 읽기로 보이려면 std `supply`에 레벨(예: `rig.psu`의 `mode`: `off cv cc`)이 필요하다. 이것은 타입의 변경이라 드라이버도 그 읽기를 내야 한다. 판단을 바란다.
2. **계획이 `on`을 먼저 보게.** `hbs_plan`의 `model_refusals`와 `model_name_refusals`가 `RuleEffect::On`의 역할(`model-role-unknown`)과 동작, 쌍둥이 항목, 인자(`model-name-unknown`)를 보게 해 주기 바란다. 그러면 `hbs check`가 시뮬레이터보다 먼저 말한다.
3. **`fixtures/s8/multi_profile`의 묻고 답하는 사례.** 새 테스트 파일을 더하려면 다음의 기대를 함께 바꾸는 G 차선 범위가 필요하다.
   - `hbstudio/tests/fx_prj`(파일 수)
   - `hbs_workspace/tests/project_check`(`NOVA_A_EXITS`와 목록)
   - `hbs_workspace/tests/derived/multi_profile.rs`

   그 꾸러미가 `nova.sim.toml`에 응답 규칙을 더해도 기존 테스트의 판정은 바뀌지 않는다. `negatives.hbt`의 `fail_line`은 `NEVER PRINTED`를 기다리므로 여전히 실패한다.
4. **값 없는 읽기의 원인과 판정.**
   - 쌍둥이가 주지 않은 필드를 `not_understood` 대신 「장비(쌍둥이)가 그 값을 모름」으로 적을지 정해 주기 바란다.
   - 판정을 오류 대신 판정 불가로 할지도 정해 주기 바란다(판단 D-3의 약한 표본과 견줄 것).
   - 관련 크레이트는 `hbs_link`의 `invoked`와 엔진의 판정이다. `hbs_sim.md` 5.4의 그 문장도 함께 맞춰야 한다.

REPORT FX-TWIN 04604f18a65d2286f8ae42ed1f1bc44e80db4ee4 gate=PASS
