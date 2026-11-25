# FX-D26 보고
- rev: 16 | package: FX-D26 | status: done
- branch: pkg/FX-D26 | commit: 368223bbb8e9fe51bd5437a482d746e5d679dd43 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절)

| 지적 | 한 일 | 시험 | 고치기 전 코드에서(변이) |
|---|---|---|---|
| D-26 (GEN-R-12, FX-ENG2 요청 2, FX-BENCH 요청 1·검토 F2) | **고침.** 타입 파일 `[group.<g>]`에 `protects = "hardware" \| "watchdog"`, 워치독에 `armed = { reading, field, word }`를 둔다. 모델에 `DeviceType::protections`와 `DeviceType::protects(g)`를 더했다. 엔진의 무장(무장할 동작, 하드웨어와 워치독 구별, 무장 상태 되읽기), 가드의 무장 입구, 세션의 kick 용량, 벤치 호스트의 보호 되읽기와 "소프트웨어 한계뿐" 근거가 이제 선언만 읽는다. 그룹 이름 글자로 고르는 곳은 남지 않았다 | `hbs_engine` `stage_three::fx_d26` 7개, `hbs_catalog` `protects` 6개와 `properties`, `hbs_cli` `bench::observation::protection_tests` 2개, `hbs_wire` `knowledge::the_static_input_carries_what_a_group_protects` | "수용 기준별 근거"와 "돌려 본 변이"에 적었다 |
| FX-BENCH 남은 것 5 (워치독 되읽기가 필드 이름 `state`와 낱말 `armed`에 기댐) | **고침.** 필드와 낱말을 `armed` 선언에서 가져온다. 선언이 없으면 무장을 거부한다 | `fx_d26::the_armed_state_read_back_is_the_declared_field_and_word`, `fx_d26::a_watchdog_without_a_declared_armed_state_refuses_arming_for_that_reason` | `state == armed`를 그대로 보는 엔진으로 돌려 보니 둘 다 실패했다 |

**바꾼 것**

- `hbs_catalog`
  - `model.rs`: `GroupProtection { group, protects }`, `Protects { Hardware, Watchdog { armed: Option<WatchdogArmed> } }`, `WatchdogArmed { reading, field, word }`, `DeviceType::protections`, `DeviceType::protects`를 더했다. `lib.rs`가 내보낸다.
  - `decode.rs`: 그룹 표의 키 `protects`, `armed`와 그 규칙. 새 진단 종류는 없다.
  - fixture:
    - 모든 `DeviceType` 글자에 `protections: Vec::new()`를 넣었다.
    - 새로 둔 것: `TEXT_PRODUCT_SUPPLY`(`packs/std/types/supply.type.toml`), `digest_product_supply()`(손 계산), `product_supply_v1()`(동결 supply에 선언 둘), `std_registry_declared()`, `std_registry_with_supply(타입)`.
    - `std_supply_v1()`과 `std_registry()`는 동결 0.3.0 그대로다(선언 없음).
- `packs/std`
  - `pack.toml`: `version = "0.6.0"`.
  - `types/supply.type.toml`: 다섯 줄을 더했다.
    - `[group.protection.verb.set_ovp]` 앞에 `[group.protection]`, `protects = "hardware"`.
    - `[group.watchdog.verb.arm]` 앞에 `[group.watchdog]`, `protects = "watchdog"`, `armed = { reading = "watchdog_state", field = "state", word = "armed" }`.
- `hbs_files`: `product.rs`의 기대 표(0.6.0과 팩 다이제스트), `tests/product_check`(판 글과 주석).
- `hbs_engine`
  - `arming.rs`
    - 무장할 동작을 선언으로 고른다.
    - `armed`가 없는 워치독, 그리고 확인 읽기가 싣지 않는 `armed`는 어떤 호출보다 먼저 `protection_unconfirmed`로 거부한다.
    - 되읽기의 필드와 낱말은 선언에서 온다.
  - `guard.rs`: 무장 입구는 선언한 그룹의 동작만 받는다.
  - `session.rs`: `has_group`을 `offers_watchdog(cx, 장비)`로 바꿨고 `check_arm`이 `cx`를 받는다. `engine.rs`는 그 호출을 맞췄다.
- `hbs_cli`
  - `bench/observation.rs`: 두 판단을 함수 `protects_hardware`, `arming_verbs`로 뺐다. `opened`가 레지스트리를 받아 역할의 타입을 찾는다.
  - `bench/execute.rs`는 `arming_verbs`를 쓰고, `bench/interactive.rs`는 레지스트리를 넘긴다.
  - 시험 모듈은 `src/fixtures/protection_tests.rs`에 두었다(gate의 층 규칙).
- `hbs_wire`: 지식 정적 입력 `devices[]`에 선택 멤버 `protections`를 더했다(캡처와 복원).
- 정책 `tools/policy/wire-keys.txt`(범위 파일의 protected 줄): `protections`, `protects`.
- 계약 문서. 모두 다루는 절 곁에 두었고 파일 끝에 붙이지 않았다.
  - `hbs_catalog.md`: 16.5의 그룹 문단, 새 16.5.1, 16.1 W-3 표, 16.10 표의 한 행, 새 17.5(제품 개정 0.6.0), 29절 끝 문단.
  - `hbs_engine.md`: 17.5의 3, 거부 이유 표의 두 행, 17.15의 한 문장, 새 17.15.1.
  - `hbs_files.md` 33절.
  - `hbs_wire.md` 「지식 정적 입력의 보호 선언」.
  - `hbs_cli.md` 「벤치 호스트의 보호 선언」.
  - `safety-gate.md`의 「무장 결정」 행.

**바꾼 기존 시험과 fixture**

- `hbs_engine` `tests/stage_three`의 14개 파일: `std_registry()`를 `std_registry_declared()`로 바꿨다. 기대는 한 줄도 바꾸지 않았다.
  - 동결 supply에는 선언이 없어 무장 시험이 보호를 쓰지 않게 되므로, 선언을 단 supply로 같은 시험을 그대로 돌린다.
  - `arming.rs`의 도우미 몇을 `pub(super)`로 열고 `engine_in`, `watchdog_fixture_in`으로 나눴다.
- `hbs_cli` `src/fixtures/console_tests.rs`: `std_registry_declared()`(무장 흐름이 보호 호출을 거친다).
- `hbs_cli` `src/run.rs`의 `stop` 시험과 `src/console/tests/flow.rs`: 설치하는 제품 자리를 동결 `fixtures/s4/frozen-product/packs`로 바꿨다.
  - 재생 대본 `fixtures/s3/control/{stop,cancel}_safe_sim.script`는 동결 supply의 타입 집합 다이제스트 `b7a3def2…`를 인용한다.
  - 같은 대본을 읽는 통합 시험(`tests/control`, `tests/fx_stop`)은 이미 `frozen_install`을 쓴다.
  - 0.5.0까지는 supply 바이트가 동결 것과 같아서 맞았을 뿐이다. 대본은 바꾸지 않았다.
- `hbs_cli` `tests/bench_run/interactive.rs`, `interactive/safety.rs`: 레지스트리 내용 다이제스트를 `68cab0fd…`에서 `f70005a3…`로 바꿨다(손 계산). `interactive/callback_faults.rs`: `"0.6.0"`.
- `hbs_catalog` `tests/properties`: 제품 supply 트리를 트리 목록에 더했고, 값의 불변식에 선언 규칙을 더했다.
- 루트 `fixtures/`: `fixtures/s7/csv/std.digests`만 바꿨다.

## 수용 기준별 근거

**1. 같은 이름의 보통 그룹은 무장을 막지 않고 보호로 다뤄지지 않는다.**
- `fx_d26::ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written`
  - 동결 supply가 제품 팩 안에서도 팩 없이도 호출 없이 무장된다. 팩 없는 경우 이름 기반 코드는 `pack_not_allowed`였다.
  - 검사 글에 보호 동작과 읽기가 없고, kick도 없다.
- `fx_d26::ordinary_groups_named_watchdog_fill_no_kick_lane`: 그런 장비 아홉이 `kick_capacity`가 아니다.
- `protection_tests`의 둘: 동결 supply의 그룹은 쓰일 동작도 하드웨어 보호도 아니다. 그래서 "소프트웨어 한계뿐" 근거가 선다.
- `protects::a_group_protects_what_it_declares_and_nothing_by_its_name`

**2. 다른 이름의 그룹에 `protects`를 단 타입은 보호로 다뤄진다.**
- `fx_d26::a_group_of_another_name_that_declares_what_it_protects_is_armed_as_protection`: 그룹 이름을 `guard`/`dog`로 바꿔도 std와 같은 호출 9개로 무장하고 kick한다. 이름 기반 엔진은 아무것도 쓰지 않았다.
- `protection_tests`와 `protects`의 대응 사례.

**3. std supply의 무장 결과가 같고, std는 제품 팩으로 확인된다.**
- 엔진: `stage_three`의 무장 시험 전부(약 150개)가 기대를 바꾸지 않고 `std_registry_declared()`로 통과한다. 명시 시험은 `fx_d26::the_shipped_std_supply_arms_with_the_calls_it_had`(호출 차례, 첫 kick, 검사 글)다.
- 실제 바이트(제품 자리의 std 0.6.0, `hbs-driver-std.exe`, 루프백 재생 상대): 아래 셋이 바뀌지 않고 통과한다. `pack_not_allowed` 퇴행이 없다는 증거다.
  - `bench_run::interactive::protection::arming_queries_health_and_writes_then_reads_each_protection_and_watchdog`(장비 바이트 대조, Armed)
  - `a_limit_without_device_protection_names_the_software_only_bound`
  - `protection_faults`
- 제품 확인: `hbs_files` `product_check::the_repository_s_std_pack_is_product`, `the_table_holds_the_std_pack_with_the_hand_computed_digest`.
- `protects::the_shipped_supply_declares_its_two_protecting_groups_and_changes_nothing_else`: 제품 파일은 동결 파일에 정확히 다섯 줄을 더한 것이고, 진단 없이 `product_supply_v1()`로 복호된다.

**4. 워치독 상태의 선언이 없으면 무장이 그 이유로 거부된다.**
- `fx_d26::a_watchdog_without_a_declared_armed_state_refuses_arming_for_that_reason`
  - 결과는 `protection_unconfirmed`이고, 글에 `main.arm`과 `declares no armed state`가 있다.
  - 호출 0, kick 없음. 되읽기 불가 승인과 함께도 같다.
- 보탬:
  - `an_armed_state_the_confirming_reading_does_not_carry_refuses_before_any_write`
  - `the_armed_state_read_back_is_the_declared_field_and_word`: `disarmed`를 선언하면 `armed` 답은 확인이 아니다. 필드를 `mode`로 선언하면 `mode` 답이 확인한다.

**5. 바뀐 다이제스트는 모두 손으로 계산했고, 목록이 아래에 있다.**

계산은 Git Bash `sha256sum`으로 했고 `Get-FileHash`(또는 `certutil`)로 따로 확인했다. 해시한 글은 `D:\hbstudio-wt\n2\target\fxd26\`에 있다. 각 방법은 옛 값을 먼저 재현해서 맞는지 확인했다.

| 값 | 해시한 것 | 결과 | 쓴 곳 |
|---|---|---|---|
| `packs/std/types/supply.type.toml`(4236바이트, 177줄) | 파일 | `f22c9f8f1f5844062b4eabda6d46a987aece7c3cb489bb907b07903190152b08` | `fixtures/s7/csv/std.digests`, `digest_product_supply()`, `hbs_catalog.md` 17.5, `hbs_files.md` 33 |
| `packs/std/pack.toml`(550바이트, 32줄) | 파일 | `75fd5e2ae13128f24de4b185a5aa04e7a4458e7c6200db55ca0d36969b819315` | `std.digests`, 문서 |
| std 0.6.0 팩 다이제스트 | `hbs_files.md` 20절의 `file` 줄 8개를 정렬한 글. 옛 값 `1fd7237f…ddfbc`를 먼저 재현했다 | `25be8f8819a9fdb28a6353e2c2caf60123dfba9d762d951f2ce087594145e8b9` | `hbs_files/src/product.rs`, `std.digests`의 pack 줄, 문서 |
| 레지스트리 내용(demo 0.2.0, std 0.6.0, `pin demo.fan 1`) | 29.2절. 옛 값 `68cab0fd…`를 먼저 재현했다 | `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c` | `hbs_cli` `interactive.rs`, `interactive/safety.rs`, `hbs_files.md` 33. 범위 밖 `hbs_workspace` 시험은 요청 1 |
| (계산만 했고 쓰지 않음) board_a 타입 집합, 제품 supply | 6절. 옛 값 `b7a3def2…`를 먼저 재현했다 | `b87b28c35efa7fd0f4b443983196aab1de7ce6b59de6a578c446c3b13e5eafb1` | 없음. 대본을 읽는 단위 시험을 동결 자리로 돌렸다 |

- 손으로 쓴 기준 글: `hbs_wire` `tests/knowledge`의 `protections` JSON 글, `hbs_catalog` `tests/protects`의 타입 파일과 기대 진단.
- **바꾸지 않은 것(FX-BENCH 목록).** 아래 값은 모두 동결 입력 std 0.3.0(`fixtures/s4/frozen-product/packs`)의 값이다.
  - 다이제스트: `7bab472f…`, `bf010071…`, `1f711e6b…`, `3ae433b5…`, `6f939e5a…`.
  - 그것을 지닌 곳: `fixtures/s2/**`, `fixtures/s3/**`, `fixtures/s7/ports/*`, `fixtures/s8/procedure_layers/layers.run.jsonl`, `hbs_wire` `stage_two_transcripts/data.rs`, `hbs_cli/src/session.rs`의 `PAIR_MANIFEST`·`MANIFEST`, `hbs_record/src/fixtures/stage3.rs`, `crates/hbstudio/tests/run/stop.run.jsonl`, `hbs_wire.md`, `demo-pack.md`.
  - `hbs_catalog::fixtures`의 `TEXT_STD_*`도 동결 파일을 읽는다. 동결 supply는 바뀌지 않으므로 이 값들은 그대로 참이다.
  - FX-BENCH 목록은 fixture의 std가 `packs/std`라고 가정했는데, S4 동결 뒤로는 그렇지 않다.
  - `stop.run.jsonl`의 머리는 std 0.3.0, `6f939e5a…`, can `b018203f…`(동결)이다.
- **공통 4절.**
  - 1은 위 표.
  - 2: 계약 문서를 판단대로 고쳤다.
  - 3: 사람, 장비, 스크린샷, sleep, 합성 입력 없음. 벤치 시험은 루프백만 썼다.
  - 4: gate PASS.

## 설계 결정과 이유

1. **`armed`의 꼴은 `{ reading, field, word }` 표다.** 무장 여부를 읽는 읽기와 그 뜻을 명시하고, 기존 참조 규칙으로 검사할 수 있다. 조건 글은 여러 필드 읽기의 경로 문법이 따로 필요해 쓰지 않았다.
2. **새 진단 종류는 없다.**
   - 모르는 `protects` 낱말은 `value-type`(`class`와 같은 꼴).
   - 워치독이 아닌 그룹의 `armed`는 `key-unknown`(`span`과 같은 꼴).
   - `armed.reading`은 레벨 읽기(`member-unknown`), `field`는 그 필드(`field-unknown`), `word`는 `values`의 낱말이고 `not_known`이 아니어야 한다(`word-unknown`). 열거가 아닌 필드도 `word-unknown`이다.
   - `protects`에 진단이 있으면 `armed`는 보지 않는다(원칙 3).
3. **`armed` 없는 워치독은 복호 진단이 아니라 값 `None`이다.**
   - 무장이 `prepare` 안, 어떤 호출보다 먼저, 그 역할이 그 그룹을 알릴 때만 거부한다.
   - 되읽기 불가 승인으로는 풀지 않는다. 승인은 장비 몫이고, 타입이 뜻을 말하지 않는 것은 그 대상이 아니다.
4. **확인 읽기와 `armed`의 읽기가 다르면 쓰기 전에 거부한다.** 옛 코드는 쓴 뒤에 실패해 되돌렸다. std는 두 읽기가 같아 결과가 같다.
5. **`groups: Vec<Name>`은 그대로 두고 `protections` 멤버를 더했다.** 범위 밖 독자가 많기 때문이다(공개 표면은 넓히기만).
   - `DeviceType` 글자는 범위 안에만 있다.
   - 범위 밖 `hbs_sim`, `hbs_link`, `hbs_driver_std`, `hbs_adapter`, `hbs_debug`의 시험도 따로 돌려 모두 통과했다.
6. **fixture는 동결과 제품을 나눴다.** `std_registry_declared()`의 팩 항목과 다른 다섯 타입은 동결의 것이다(주석에 적었다).
7. **kick 용량에서 타입을 모르는 역할은 센다.** 용량을 넘겨 채우는 것보다 거부하는 쪽이 안전하다.
8. **지식 스냅샷 판은 2 그대로 두었다.**
   - `protections`는 비면 쓰지 않는 선택 멤버다. 그래서 `fixtures/s6/knowledge/*-v2.json`의 바이트가 그대로이고 옛 스냅샷도 읽힌다.
   - 판을 올리면 범위 밖의 `hbs_knowledge_mcp`, `hbs_agent`, `hbstudio`가 바뀐다. 새 손 기준 글은 시험 안에 두었다.
9. **벤치 호스트의 두 판단을 함수로 뺐다.** 시험 모듈은 `src/fixtures/protection_tests.rs`에 `#[path]`로 둔다. 첫 gate가 `layers`에서 이것을 잡았다.
10. **정책.** `protections`, `protects`만 `wire-keys.txt`에 더했다. 흔한 낱말(`armed`, `reading`, `field`, `word`, `group`)은 넣지 않았다.

**돌려 본 변이(되돌렸다)**
- 무장할 동작과 kick 용량을 이름으로 고르는 엔진: `fx_d26` 7개 가운데 6개가 실패했다. std 시험은 같은 결과라 통과하는 것이 맞다.
- `armed`를 무시하고 `state == armed`를 보는 엔진: 2개가 실패했다.
- 복호기, 벤치 함수, 지식 입력의 시험은 돌려 보지 않았다. 옛 코드에서는 `protects`가 `key-unknown`이고, 두 함수와 멤버가 없으므로 실패한다. 잡는 변이는 각 시험의 주석에 적었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_wire]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client, hbs_engine, hbs_record, hbs_wire, hbs_files, hbs_catalog, hbs_bench, hbs_plan, hbs_knowledge_mcp, hbs_run_store]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s7/csv/std.digests, packs/std/types/supply.type.toml), hbs_files (fixtures/s7/csv/std.digests), hbs_view_source (fixtures/s7/csv/std.digests)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 10 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2640 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 780 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 통과한 트리를 그대로 커밋했고 작업 트리는 깨끗하다.
- 로그는 `D:\hbstudio-wt\n2\target\fxd26\gate3.log`(2802개 통과, 실패 0).
- 앞의 두 gate는 실패했고 고쳤다.
  - 첫째는 `layers`: 시험 모듈이 fixture를 가져왔다.
  - 둘째는 `tests`: `hbs_cli --lib`의 시험 셋이 동결 대본과 맞지 않았다.
  - 그 사이 `--no-fail-fast` 전체 실행으로 실패가 그 셋뿐임을 확인했다(`full1.log`).

## 계약과 다른 점, 남은 것

1. **gate가 G 차선 크레이트를 지었다.** gate가 `std.digests`를 읽는 `hbs_view_source`를 시험 대상으로 골라, gpui와 `hbs_workspace`, `hbs_view_source`를 짓고 시험했다(통과). 지시의 "gpui 크레이트를 짓지 않는다"와 어긋난다. 그러나 판단 4가 요구한 변경에서 gate가 스스로 고른 것이고, 내가 직접 부른 cargo에는 gpui가 없었다.
2. **지식 스냅샷 판은 올리지 않았다**(결정 8).
3. **`hbs_knowledge_mcp.md`는 범위 밖이라 고치지 않았다.** `protections` 멤버는 `hbs_wire.md`에만 적었다.
4. **동결 0.3.0 supply의 두 그룹은 이제 보통 그룹이다.** 동결 입력은 `ProductUnverified`라 실장비 무장에 쓰이지 않는다. 동결 레지스트리로 무장을 시험하던 시험은 `std_registry_declared()`로 옮겼다.
5. **`fixtures/README.md`는 그대로 두었다**(동결 행은 여전히 참이다).
6. **소유자 확인 필요: 없음.**

## 의존성과 lock 변경

- 없음.
- 보호 경로는 범위 파일이 적은 `tools/policy/wire-keys.txt`만 바꿨다. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. **`crates/hbs_workspace/tests/trust/mod.rs` 70행**(G 차선, 범위 밖): 값을 `68cab0fdbe2de5283597bcbf3fbdcbc5b3ce4d1b212efcb6ae84402fa93a16a7`에서 `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c`로 바꿔야 한다(손 계산). 바꾸지 않으면 main의 전체 gate에서 깨진다.
2. **`docs/interfaces/hbs_knowledge_mcp.md`** 「지식 판 2의 멤버」 표의 `devices` 행에 선택 멤버 `protections`를 더해야 한다.
3. **G 차선의 무장 화면 시험**(예: `hbs_view_bench` `tests/approval/live.rs`)은 이 차선에서 돌리지 않았다. 병합 뒤 main 전체 gate로 확인을 바란다.
4. **스냅샷 판 2의 선택 멤버 넓힘**을 받을지, 판 올림을 원할지 정해 주기 바란다.

REPORT FX-D26 368223bbb8e9fe51bd5437a482d746e5d679dd43 gate=PASS
