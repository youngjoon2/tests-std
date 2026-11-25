# FX-STD7 보고
- rev: 16 | package: FX-STD7 | status: done
- branch: pkg/FX-STD7 | commit: 1fbc7df1539e0c48ca0f8c9a127f20ecceee5729 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절)

- **GEN-V-12의 남은 몫(FX-TWIN 요청 1): 고침.** std 팩이 0.7.0이 됐다. std `supply`의 쌍둥이가 전류 제한을 적는다.
  - 시험
    - `hbs_cli/tests/fx_std7::a_std_supply_at_its_current_limit_reads_the_limit_and_the_test_fails`(실제 `hbs.exe run --simulated`, 실제 `hbs-sim.exe`)
    - `hbs_sim/tests/shipped_supply` 3개
    - `hbs_catalog/tests/std_limit` 2개
    - `hbs_files/tests/product_check`(0.6.0의 판과 지문을 거부하는지 더했다)
  - 변이(실제로 돌리고 되돌렸다)
    - 0.6.0의 쌍둥이 줄로 되돌린 팩: `fx_std7`의 limit 시험이 종료 0(기대 2)으로 실패한다. 세 테스트가 모두 통과한 것이다(0.15 A, 12 V).
    - `shipped_supply`는 같은 경우를 동결 supply로도 돌린다. 옛 답(부하를 그대로 읽음, 40 mA 제한에서도 트립)을 시험 안에서 보인다.
- **응답 규칙 `on`의 정적 검사(FX-TWIN 요청 2): 고침.** `hbs check`와 사전 점검이 `on`의 역할, 동작과 그 쌍둥이 항목, 인자를 본다. 철자는 지금 모델 규칙의 것(`model-role-unknown`, `model-name-unknown`)이다.
  - 시험
    - `hbs_plan/tests/preflight/fx_std7.rs`의 `an_answer_rule_s_role_verb_and_arguments_are_held_against_the_profile_and_the_twin`
    - `hbs_cli/tests/fx_std7`
      - `hbs_check_says_each_name_an_answer_rule_gives_that_the_profile_or_the_twin_lacks`
      - `a_run_with_an_answer_rule_of_a_verb_the_type_lacks_is_refused_before_the_simulator_starts`
  - 변이: `on`을 건너뛰는 `model_name_refusals`(고치기 전의 동작)로 실제로 돌리고 되돌렸다.
    - check 시험: `uart.reboot`에서 종료 0(기대 1)으로 실패한다.
    - run 시험: 사전 점검 줄이 없고, 시뮬레이터가 `the world cannot be built: role uart has no reboot where it is used`로 거부한다.
- 이의: 없음.

**바꾼 것**

- `packs/std`
  - `pack.toml`: `version = "0.7.0"`.
  - `types/supply.type.toml`: FX-TWIN 보고의 제안 글 그대로다(아래 「설계 결정」 1에서 확인했다).
    - `[twin.reading.voltage]`, `[twin.reading.current]`의 `when`에 `"current <= $limit"`를 더했다.
    - 각 `value` 줄 뒤에 `case`를 더했다. 전압은 `case = [{ when = ["output == on"] }]`, 전류는 `case = [{ when = ["output == on"], value = "limit" }]`다.
    - `[[twin.rule]]`의 `when`에 `"limit > $ocp"`를 더했다.
  - 타입의 다른 선언과 다른 파일은 그대로다. `mode` 같은 새 읽기는 없다.
- `hbs_files`
  - `src/product.rs`: 기대 표를 `std 0.7.0`과 팩 지문 `0fce9303…`로 바꿨다.
  - `tests/product_check`: 판 글을 바꿨다. 0.6.0의 판과 지문(`25be8f88…`)이 이 판의 제품이 아님을 더했다.
- `hbs_catalog` fixture
  - `digest_product_supply()`를 새 값으로 바꿨다.
  - `product_supply_v1()`에 `twin: Some(product_supply_twin())`를 더했다. 이 쌍둥이는 동결 쌍둥이에서 두 읽기 항목과 트립 규칙만 손으로 다시 적은 것이다.
  - 문서 주석을 고쳤다: `TEXT_PRODUCT_SUPPLY`, `std_registry_declared`, 모듈 머리.
- `hbs_plan` `src/preflight.rs`
  - `model_refusals`: `RuleEffect::On`의 역할을 효과의 자리에서 본다.
  - `model_name_refusals`: 새 도우미 `answered_names`가 동작과 인자를 본다.
    - 동작이 타입에 없거나 쌍둥이 항목이 없으면 `역할.동작`이다.
    - 타입이 선언한 동작에 없는 인자는 `역할.인자`다.
  - `PreflightKind` 두 갈래의 문서도 고쳤다.
- 손으로 적은 다이제스트를 쓰는 시험
  - `hbs_cli/tests/bench_run/interactive.rs`, `interactive/safety.rs`: 레지스트리 내용 다이제스트.
  - `interactive/callback_faults.rs`: `"0.7.0"`.
  - `hbs_workspace/tests/trust/mod.rs`: 다이제스트 한 줄과 그 위의 주석 두 줄.
- `hbs_catalog/tests/protects`
  - 「다섯 줄만 더했다」던 시험의 이름을 `the_shipped_supply_declares_its_two_protecting_groups`로 바꿨다. 두 선언의 자리와 복호를 본다.
  - 파일 전체를 줄마다 견주는 일은 새 `std_limit`가 맡는다.
  - 다이제스트 시험이 0.6.0의 지문과도 다름을 본다.
- 새 시험 모듈과 등록
  - 모듈: `hbs_catalog/tests/std_limit`, `hbs_sim/tests/shipped_supply`, `hbs_plan/tests/preflight/fx_std7.rs`, `hbs_cli/tests/fx_std7`.
  - 등록한 곳: `hbs_catalog.rs`, `hbs_sim.rs`(머리 주석 포함), `preflight/mod.rs`, `hbs_cli.rs`(fmt가 `mod fx_std7;`을 `mod fx_twin;` 앞에 두었다).
- fixture
  - 새 파일(손으로 썼다): `fixtures/s9/twin/duts/std_load.dut.toml`, `duts/std_load.sim.toml`, `tests/std_limit.hbt`. s9/twin의 기존 파일은 바꾸지 않았다.
  - 바꾼 루트 `fixtures/` 기존 파일: `fixtures/s7/csv/std.digests`(세 줄), `fixtures/README.md`(s9/twin 절의 머리와 행 둘).
- 계약. 모두 다루는 절 곁에 두었고 파일 끝에 붙이지 않았다.
  - `hbs_catalog.md`: 16.5.1의 fixture·시험 줄, 16.6.1의 「std 팩」, 17.5의 머리·시험 이름·「그때의」 표, 새 17.6.
  - `hbs_files.md` 33: 기대 표 0.7.0, 0.7.0 문단.
  - `hbs_plan.md`: 6.2의 모델 줄, 새 6.2.2.1.
  - `hbs_sim.md`: 5.6의 「제품 std의 전원」 문단, 6.5의 확인 뒤 한 문장.
- 새 사람용 글: 없음. 시험 밖 글을 짓지 않았다.
- 새 상태 낱말: 없음.

## 수용 기준별 근거

**공통 4절**
1. 위의 지적별 시험과 변이.
2. 계약 문서를 판정대로 같은 커밋에서 고쳤다(17.6, 33, 6.2.2.1, 5.6). 판정의 「새 읽기(`mode`)는 넣지 않는다」를 지켰다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다. 포트, COM, 벤더 DLL, 바깥 네트워크를 열지 않았다.
4. 핵심 gate PASS(아래).

**지시의 수용 기준**
1. 충족. 시험은 `fx_std7::a_std_supply_at_its_current_limit_reads_the_limit_and_the_test_fails`다.
   - 실행: 실제 `hbs.exe run tests/std_limit.hbt --dut duts/std_load.dut.toml --simulated`. 프로필은 std `supply` 역할 `main` 하나이고, 보드는 출력이 켜지면 150 mA를 몬다.
   - 1 A 제한: `0.15 A`, `12 V`로 읽고 통과한다.
   - 100 mA 제한
     - 부하를 기대한 테스트가 손 기대대로 실패한다.
     - 기록의 전류 읽기 줄이 `0.1 A`(제한)다.
     - 그 제한의 전압 읽기 줄은 `outcome` `unknown`이다. 값이 없고, `detail.kind`는 `not_understood`이며, 원문에 `V`가 없다. 그 판정은 오류다.
   - 판정은 Pass, Pass, Fail, Error이고 종료 2다.
   - 기록 머리의 std는 `0.7.0`, 팩 지문 `sha256:0fce9303…5f8e7`, 상태 `product`다.
2. 충족. `board.sim.toml`의 응답 규칙 한 곳을 바꾼 사본마다 `hbs check`를 따로 돌린다.
   - 경우별 줄
     - 없는 역할 `shell`: `hbs: [사전 점검] model-role-unknown: shell (…board.sim.toml…)`
     - 없는 동작 `reboot`: `model-name-unknown: uart.reboot`
     - 쌍둥이 항목이 없는 그룹 동작 `set_dtr`: `model-name-unknown: uart.set_dtr`
     - 없는 인자 `txt`: `model-name-unknown: uart.txt`
   - 각 경우가 모델 파일 이름이 든 줄 하나를 내고 종료 1이다. 바꾸지 않은 프로젝트는 종료 0이고 그런 줄이 없다.
   - 실행은 사전 점검의 `refused` 줄 하나(`model-name-unknown`, `uart.reboot`)로 종료 2다. fault, read, verdict 줄이 없다. 시뮬레이터를 띄우지 않았다.
   - 순수 시험(`hbs_plan`의 `fx_std7`)이 보는 것: 위의 갈래, 그 인자, 같은 거절 한 번, 맞는 `on`은 거절 없음, `preflight`가 같은 답을 냄.
3. 충족. 바뀐 다이제스트를 쓰는 시험이 gate에서 모두 통과했다.
   - `hbs_files`의 `product_check` 넷(`the_repository_s_std_pack_is_product` 포함).
   - `hbs_catalog`의 `protects`와 `std_limit`.
   - `hbs_cli`의 `bench_run::interactive::*`.
   - `hbs_workspace`의 `trust`.
   - `hbs_view_source`의 `part2::completion::the_items_carry_their_pack_notes`. 제품 std를 검증된 제품 팩으로 본다.
4. 충족.
   - 손 기준 기록 시험(`scenarios`, `streams`, `headers`, `control`, `fx_stop`, `fx_end` 등)은 동결 입력 0.3.0(`frozen_install`)을 읽는다. 그래서 바이트가 그대로이고 gate에서 그대로 통과했다(`hbs_cli` 411개).
   - 제품 std로 도는 기존 시험(`fx_twin`, `fx_prof`, `fx_eng3`, `fx_simcmd` 등)도 그대로 통과했다. 그 실행들은 제한에 걸리지 않는다.
   - 0.6.0의 판이나 지문을 적은 손 기준 파일은 없었다(`git grep`으로 확인).
   - 다시 쓴 기준 기록은 없다.

## 설계 결정과 이유

1. **제안 글을 그대로 썼다.** 확인한 것:
   - 실제로 흐르는 전류는 `min(모는 전류, 제한)`이다. `min(c, l) > ocp`는 `c > ocp ∧ l > ocp`와 같으므로 조건 둘이 정확하다.
   - 쌍둥이 조건의 왼쪽은 쌍둥이 변수이고(16.10), `limit`은 상태 변수다.
   - 제한 안(`current <= limit`)의 실행은 읽기와 트립이 0.6.0과 같다. 다른 경우는 `ocp < current`이고 `limit <= ocp`일 때뿐인데, 그때는 이미 `current > limit`이다. 그래서 「제한에 걸리지 않는 실행은 같은 바이트」가 참이다.
   - 경계 `current == limit`는 제한 안이다(부하를 읽는다).
2. **`product_supply_v1()`이 새 쌍둥이를 싣는다.**
   - 이유: 그 값은 실린 파일의 복호 값이어야 한다. `std_limit`와 `protects`가 둘을 견준다.
   - 결과: `std_registry_declared()`를 쓰는 엔진 시험도 새 쌍둥이를 본다. gate의 `hbs_engine` 시험은 모두 그대로 통과했다. 제한을 넘는 부하가 없기 때문이다.
   - 손 값은 동결 쌍둥이에서 두 항목과 규칙만 다시 적었다. 나머지가 동결과 같음은 `std_limit`가 본다.
3. **인자의 `subject`는 `역할.인자`다**(`역할.동작.인자`가 아니다).
   - 6.2.2절의 「`subject`는 `역할.이름`」을 그대로 지킨다.
   - 필드도 이미 `역할.필드`로 적는다.
   - 세계의 `UnknownName { role, name }`과도 같다.
4. **인자를 보는 때.**
   - 타입이 선언하지 않은 동작의 인자는 보지 않는다. 견줄 인자 목록이 없다.
   - 타입은 선언했지만 쌍둥이 항목이 없는 동작(`set_dtr`)의 인자는 본다. 인자가 있는지는 타입의 선언이 정한다.
   - 세계는 첫 오류에서 멈추지만, 계획은 목록이라 둘 다 말한다.
5. **글의 타입(`Mismatch`)과 둘째 `on`은 계획이 보지 않는다.** 6.2.2절의 「이 거절은 이름만이다」 그대로다.
6. **시험 fixture의 모델은 출력만을 조건으로 몬다**(`std_load.sim.toml`).
   - 전압을 조건으로 제한보다 많이 모는 보드는 이렇게 답한다.
     - 지연이 있으면, 고른 뒤의 어느 시각에도 몰지 않는다(`0 A`, 설정 전압).
     - 지연이 0이면 `Unsettled`다.
   - 둘 다 기존 세계의 뜻(6.1, 6.2절의 3)이다. 17.6에 적었고 `shipped_supply`가 지킨다.

**손 다이제스트**(판단 1)

- 방법: 두 가지로 따로 셌고 같았다.
  - Git Bash `sha256sum`, 정렬은 `LC_ALL=C sort`.
  - PowerShell이 따로 지은 바이트의 `Get-FileHash -Algorithm SHA256`. 정렬은 `StringComparer.Ordinal`, 바이트는 ASCII.
- 같은 두 방법으로 옛 값을 먼저 재현했다.
  - 0.6.0 팩: `25be8f8819a9fdb28a6353e2c2caf60123dfba9d762d951f2ce087594145e8b9`
  - 레지스트리 내용: `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c`
- 해시한 글은 `D:\hbstudio-wt\n1\target\fxstd7\`에 있다: `pack-0.6.0.txt`, `pack-0.7.0.txt`, `registry-0.6.0.txt`, `registry-0.7.0.txt`, `ps-*.txt`.

| 값 | 해시한 것 | sha256 | 쓴 곳 |
|---|---|---|---|
| `packs/std/types/supply.type.toml`(4385바이트, 179줄, ASCII, LF, BOM·탭·줄 끝 공백 없음) | 파일 | `6cd9b849d8b34877902b516c74f2687b621d0622a2d48587c25efb5ebd2ebc14` | `std.digests`, `digest_product_supply()`, `hbs_catalog.md` 17.6, `hbs_files.md` 33 |
| `packs/std/pack.toml`(550바이트, 32줄) | 파일 | `22f5390b197bbca943c7f4fca6a257e65237f56e32505ace620c8e24d08d9b5e` | `std.digests`, 문서 |
| std 0.7.0 팩 | `hbs_files.md` 20절: 나열된 여덟 파일의 `file <경로> sha256:<값>` 줄을 바이트로 정렬해 LF로 이은 글 | `0fce93037d0403fa2f7841f364c8eced2e959ab29f053cff26233bd87af5f8e7` | `hbs_files/src/product.rs`, `std.digests`의 pack 줄, `fx_std7`(기록 머리), 문서 |
| 레지스트리 내용(demo 0.2.0 `af8f0d56…14f9d`, std 0.7.0, `pin demo.fan 1`) | 29.2절 | `d3c1344d83854a29f81da93d5bbe64982b2e1154bdea9a23f0e6e23248c98c31` | `hbs_cli`의 `interactive.rs`, `interactive/safety.rs`, `hbs_workspace`의 `tests/trust`, `hbs_files.md` 33 |

- 다른 여섯 파일(`csv-map.toml`, relay, debugger, console, can, raw)의 다이제스트는 0.6.0 그대로다.
- 동결 입력 `fixtures/s4/frozen-product/packs`(std 0.3.0)와 그 다이제스트를 지닌 기준 파일은 바꾸지 않았다(판단 2).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_files, hbs_plan, hbs_sim, hbs_workspace]; crate en
tries [hbs_cli, hbs_engine, hbs_workspace]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixt
ures/s7/csv/std.digests, packs/std/types/supply.type.toml), hbs_files (fixtures/s7/csv/std.digests), hbs_view_source (f
ixtures/s7/csv/std.digests)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 11 changed file(s) are not .rs files, and one of them may be a fi
le that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2366 file(s) from 44 dep-info file(s); all among the files the scans cover, every .rs file sca
nned with its crate; 606 compile-time read(s) of files outside their crate, each named in its source (not checked for t
he unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 첫 gate에서 통과했다. 전체 로그는 `D:\hbstudio-wt\n1\target\fxstd7\gate1.log`다(2811개 통과, 실패 0).
- 통과한 트리를 그대로 커밋했고 작업 트리는 깨끗하다.
- `git merge-tree --write-tree main HEAD`가 충돌 없이 트리를 낸다. main은 base `d8515c2e` 그대로다.

## 계약과 다른 점, 남은 것

1. **gate가 G 차선 크레이트 `hbs_view_source`를 지었다.**
   - 그 크레이트가 `fixtures/s7/csv/std.digests`를 읽어서 gate가 스스로 골랐다(FX-D26과 같다).
   - gate는 gpui와 `hbs_workspace`, `hbs_view_source`를 짓고 시험했고 통과했다.
   - 내가 직접 부른 cargo에는 gpui 크레이트가 없다.
2. **범위 밖 문서에 낡은 문장이 남았다**(요청 1).
   - `hbs_bench.md` 5.5의 「계획의 모델 점검은 이 갈래를 보지 않는다 … 주도 세션에 요청했다」는 이제 틀리다.
   - 설명서 `docs/manual/README.md` 「지금의 한계」의 「std `supply`의 쌍둥이는 전류 제한(`limit`)으로 전류를 묶지 않습니다」도 틀리다. 같은 목록의 첫 줄(보호 그룹 이름)은 FX-D26 때부터 낡았다.
   - `hbs_cli.md` 2116행과 `hbs_engine.md` 1493행의 「제품 std 0.6.0」은 선언에 대해서는 참이지만 판이 지난 판이다.
3. **값 없는 전압의 원인 낱말**은 판정대로 보류다. 지금은 `not_understood`와 오류 판정이다.
4. **소유자 확인 필요:** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 바꾸지 않았다.

## 리드에게 요청

1. 문서 2차에서 위 「남은 것」 2의 문장을 맞춰 주기 바란다.
   - `hbs_bench.md` 5.5: 계획이 `on`을 본다(`hbs_plan.md` 6.2.2.1).
   - 설명서 「지금의 한계」의 두 줄.
   - `hbs_cli.md`, `hbs_engine.md`의 판.
2. 다음 뜻을 설명서에 적을지 판단을 바란다. 지금은 계약(`hbs_catalog.md` 17.6)에만 있다.
   - 내용: `main.voltage >= …`을 조건으로 제한보다 많이 모는 모델은 몰지 못하고, 지연이 0이면 그 시각을 고를 수 없다(`Unsettled`).
   - 이유: 모델을 쓰는 사람이 제한 시험에서 처음 만날 수 있는 답이다.

REPORT FX-STD7 1fbc7df1539e0c48ca0f8c9a127f20ecceee5729 gate=PASS
