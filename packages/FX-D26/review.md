# FX-D26 검토
- reviewed_commit: 368223bbb8e9fe51bd5437a482d746e5d679dd43 | base: 37b8dfd9cc49a659db74bffc2e745ecfb76db6c2 | verdict: PASS

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`를 읽었다. 꾸러미 worktree(`D:\hbstudio-wt\n2`, HEAD = 검토 커밋, 작업 트리 깨끗함)에서 `git diff <base>...<커밋>`의 55개 파일을 끝까지 읽었다. 엔진 `arming.rs`의 `prepare`, `check_unattended`, `answer`와 `session.rs`의 `check_arm`, `guard.rs`의 `arming`, `engine.rs`의 허가 발급은 커밋의 파일 전체 문맥에서 읽었다.
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄 안이다. 보호 경로는 `protected` 줄이 적은 `tools/policy/wire-keys.txt`만 바뀌었다. `Cargo.toml`과 `Cargo.lock`은 그대로다.
- 다이제스트를 손으로 다시 셌다. Git Bash `sha256sum`과 `wc -lc`로 `git show <커밋>:<경로>`의 바이트를 셌고, 시험 대상 코드는 쓰지 않았다.
  - `packs/std/types/supply.type.toml`: 177줄, 4236바이트, `f22c9f8f1f5844062b4eabda6d46a987aece7c3cb489bb907b07903190152b08`
  - `packs/std/pack.toml`: 32줄, 550바이트, `75fd5e2ae13128f24de4b185a5aa04e7a4458e7c6200db55ca0d36969b819315`
  - 팩 다이제스트(`hbs_files.md` 20절, 정렬한 `file` 줄 8개): base에서 `1fd7237f…ddfbc`를 재현했고, 커밋에서 `25be8f8819a9fdb28a6353e2c2caf60123dfba9d762d951f2ce087594145e8b9`가 나왔다.
  - 레지스트리 내용(29.2절, `pack demo 0.2.0 sha256:af8f0d56…`, `pack std`, `pin demo.fan 1`): 0.5.0에서 `68cab0fd…a16a7`을 재현했고, 0.6.0에서 `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c`가 나왔다.
  - 위 값은 `std.digests`, `product.rs`, `digest_product_supply()`, `bench_run` 시험 둘, 계약 문서의 값과 모두 같다.
- 남은 옛 값을 찾았다. `1fd7237f|ee47b2cf|68cab0fd`가 남은 곳은 `crates/hbs_workspace/tests/trust/mod.rs:70`(범위 밖, 요청 1)과 문서의 이력 문장뿐이다. `0.5.0`은 `crates/`, `packs/`, `fixtures/`, `tools/`에 남지 않았다.
- 이름 글자로 고르는 곳을 찾았다. `crates/*/src`에서 fixture와 시험을 빼고 `"protection"`, `"watchdog"`, `"protection_state"`, `"watchdog_state"`, `"armed"` 글자를 찾았다. 남은 것은 복호기의 `protects` 낱말 `"watchdog"`, 기록과 전송의 `ArmState` 철자, 주석뿐이다. 그룹이나 필드를 이름으로 고르는 코드는 없다.
- 구현자가 남긴 로그를 읽었다(`target\fxd26\`).
  - `gate3.log`: 마지막 줄이 `[gate] PASS (core: …)`이고 `... ok`가 2802개다.
  - `others.log`: adapter, debug, driver_std, link, sim 시험이 통과했다.
  - `mut1.log`, `mut2.log`: 보고의 변이 결과와 같다. 이름 기반 엔진에서는 `fx_d26` 7개 가운데 6개가, `state == armed` 엔진에서는 2개가 실패했다.
  - cargo와 gate는 돌리지 않았다(지시).
- private 값: fixture와 시험에는 `EXAMPLE0001`과 127.0.0.1 루프백만 있다. 3절에 걸리는 것(실장비, 포트, 무장 우회 스위치)은 없다.

## 수용 기준 대조

1. **같은 이름의 보통 그룹은 무장을 막지 않고 보호로 다뤄지지 않는다.** 충족.
   - `fx_d26::ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written`: 동결 supply로 std 팩 안과 팩 없음을 둘 다 본다. 무장되고, 호출 0, kick 없음, 검사 글에 보호 멤버가 없다. 이름 기반 엔진이면 앞의 경우는 OVP/OCP를 쓰고 뒤의 경우는 `pack_not_allowed`다.
   - `fx_d26::ordinary_groups_named_watchdog_fill_no_kick_lane`: 9대가 `kick_capacity`가 아니다.
   - 벤치 쪽은 `protection_tests`의 둘, 카탈로그 쪽은 `protects::a_group_protects_what_it_declares_and_nothing_by_its_name`이다.
2. **다른 이름의 그룹에 `protects`를 단 타입은 보호로 다뤄진다.** 충족.
   - `fx_d26::a_group_of_another_name_that_declares_what_it_protects_is_armed_as_protection`: `guard`/`dog`로 바꾼 supply가 같은 9개 호출로 무장하고 kick한다. 가드의 무장 입구를 이름 기반으로 되돌려도 이 시험이 잡는다.
   - 벤치 함수 쪽은 `protection_tests`가 본다.
3. **std supply의 무장 결과가 바뀌기 전과 같고, std는 제품 팩으로 확인된다.** 충족.
   - `stage_three`의 무장 시험은 레지스트리 함수만 `std_registry_declared()`로 바뀌었다. 단언 줄은 바뀌지 않았다(diff로 확인).
   - `fx_d26::the_shipped_std_supply_arms_with_the_calls_it_had`
   - 실제 바이트 쪽: `bench_run::interactive::protection::arming_queries_health_and_writes_then_reads_each_protection_and_watchdog`가 제품 자리의 std 0.6.0, 실제 드라이버, 루프백 상대로 장비 바이트를 대조하고 Armed를 본다. software_only 근거가 없다는 것도 단언한다. 선언이 실리지 않으면 이 시험이 실패한다.
   - `pack_not_allowed` 퇴행이 없다는 것: `product_check::the_repository_s_std_pack_is_product`, `the_table_holds_the_std_pack_with_the_hand_computed_digest`
   - 제품 파일이 동결 파일에 다섯 줄만 더했다는 것: `protects::the_shipped_supply_declares_its_two_protecting_groups_and_changes_nothing_else`
4. **워치독 상태의 선언이 없으면 무장이 그 이유로 거부된다.** 충족.
   - `fx_d26::a_watchdog_without_a_declared_armed_state_refuses_arming_for_that_reason`: `protection_unconfirmed`, 글 `declares no armed state`, 호출 0. 되읽기 불가 승인과 함께도 같다.
   - 덧붙여 `the_armed_state_read_back_is_the_declared_field_and_word`와 `an_armed_state_the_confirming_reading_does_not_carry_refuses_before_any_write`가 있다.
   - 코드에서는 `prepare`가 `Protects::Watchdog { armed: None }`을 어떤 호출보다 먼저 거부한다. 미리보기와 허가 발급도 같은 `prepare`를 지나 같은 이유로 거부된다.
5. **바뀐 다이제스트와 기준은 손으로 계산했고 목록이 보고에 있다.** 충족. 위 "수행한 검증"에서 따로 다시 셌고 모두 같았다.
   - 손 기준 글: `hbs_wire` `tests/knowledge`의 JSON 글, `hbs_catalog` `tests/protects`의 타입 파일과 기대 진단.
   - FX-BENCH 목록의 값을 그대로 둔 근거(그 값들은 동결 0.3.0 입력의 것이다)는 맞다. `hbs_cli` 시험 가운데 대본이 동결 타입 집합 다이제스트 `b7a3def2…`를 인용하는 둘은 설치를 동결 자리로 돌렸다. `tests/control`, `tests/fx_stop`과 같은 방식이다.
- **지시의 판단 1~7.**
  - 1: `protects` 낱말, 모르는 값은 `value-type`.
  - 2: 엔진의 무장, 가드, 세션과 벤치 호스트의 `execute`, `observation`이 선언만 읽는다.
  - 3: `armed = { reading, field, word }`. 참조 규칙은 `member-unknown`, `field-unknown`, `word-unknown`이고 `not_known` 낱말을 막는다.
  - 4: std 0.6.0, 제품 팩 표, `product_check`, `std.digests`.
  - 5: `Device::restore`가 `protections`를 싣는다. 판 문제는 아래 "계약의 문제" 1이다.
  - 6: 위 3.
  - 7: 손 계산.
- **공통 4절.**
  - 1: 지적별 시험과 변이가 보고에 있다.
  - 2: 계약 문서를 고쳤다. 다만 `hbs_knowledge_mcp.md`는 범위 밖이라 요청 2로 올렸다.
  - 3: 사람, 장비, sleep, 합성 입력이 필요한 확인은 없다.
  - 4: gate PASS(로그).

## 결함

F1 [경미] `docs/interfaces/hbs_catalog.md` 753행(16.5.1). 공통 규칙 3절(다루는 절의 하위 절로 둔다)을 따르면서 16.5를 둘로 갈랐다.
   실패 방식: 16.5.1 제목이 16.5의 "그룹" 문단 바로 뒤에 있다. 그래서 16.5의 나머지 키 표(782행 `**동작**`, 796행 `**인자**`, 809행 `**읽기**`부터 839행 16.6 앞까지)가 문서 구조상 "16.5.1 그룹이 지키는 것: `protects`, `armed`" 아래에 있다. 제목 차례로 동작·인자·읽기의 키 표를 찾으면 16.5.1에서 나온다. 기대: 그 키 표들은 16.5 아래에 있고, 16.5.1에는 `protects`와 `armed`만 있다.

F2 [경미] `crates/hbs_engine/src/session.rs` 547~561행 `offers_watchdog`. `cx.kind`의 오류를 버리고 `true`로 채운다. 보고 결정 7과 `hbs_engine.md` 17.15.1의 3에 적었고 닫힌 쪽으로 실패한다.
   실패 방식: 한 연결의 장비가 8대를 넘고, 그 열린 역할의 타입을 엔진이 풀지 못하는 상태가 있다(`Context::kind`가 mismatch). 이때 무장을 요청하면 거부는 `kick_capacity <연결>`이다. 진짜 원인(그 역할의 타입을 찾지 못함, `prepare`라면 `protection_unconfirmed`과 mismatch 글로 보였을 것)은 보이지 않는다. 기대: 거부가 풀지 못한 역할과 그 원인을 말한다. 안전이 덜 지켜지는 길은 아니다.

F3 [경미] 벤치 호스트의 부르는 자리: `crates/hbs_cli/src/bench/observation.rs` 562~575행(`opened`), `crates/hbs_cli/src/bench/execute.rs` 780행(`bind`의 `readback`). 시험의 질.
   실패 방식 1: `opened`의 `protects_hardware(kind, &ep.groups, &device.declared_groups)`를 옛 이름 비교(`ep.groups`와 `declared_groups`에 `protection`이 있는가)로 되돌려도 지금 시험은 모두 통과한다.
   실패 방식 2: `bind`의 `readback`을 그룹 이름 `protection`/`watchdog`으로 거르는 필터로 되돌려도 모두 통과한다.
   까닭: 단위 시험 `protection_tests`는 두 함수만 직접 부른다. 벤치 통합 시험(`bench_run::interactive::protection::*`)은 그룹 이름이 `protection`·`watchdog`인 제품 supply만 쓴다. 새 오류 길(`No device type of the opened role <역할>` / `열린 역할 <역할>의 장비 타입 없음`)을 지나는 시험도 없다.
   기대: 벤치 호스트가 그룹 이름이 아니라 선언으로 고른다는 것(판단 2, 수용 기준 1·2의 벤치 쪽)을 부르는 자리에서 잡는 시험이 있다.

## 계약의 문제

1. **지식 스냅샷 판(판단 5 "형식 변경이면 그 판과 기준을 함께 바꾼다", 보고 결정 8, 요청 2·4).**
   - `hbs_knowledge_mcp.md`의 「지식 판 2의 멤버」 표는 `static_input.devices`의 멤버를 `id`부터 `streams`까지 여덟으로 적는다. 같은 문서는 "형식에 없는 필드는 오류로 보인다"고 한다.
   - 이 커밋 뒤에는 판 2 스냅샷의 원소가 선택 멤버 `protections`를 가질 수 있다(제품 std 0.6.0의 supply면 언제나 가진다). 그 계약대로 짠 판 2 독자, 곧 이 꾸러미 전 빌드의 지식 서버는 그런 스냅샷을 "모르는 판"이 아니라 "형식에 없는 필드"로 거부한다.
   - 그러니 계약 문서의 정의로는 판 2의 모양이 바뀐 것이고, 계약 문서와 코드는 지금 서로 다르다. 같은 빌드가 쓰고 읽는 지금의 길에서는 실패가 나지 않는다.
   - 주도 세션이 고를 일이다: 판 2를 넓힌 것으로 받고 `hbs_knowledge_mcp.md` 표를 고칠지(요청 2), 판을 올릴지.
2. **표와 맞지 않는 std의 무장(보고 "계약과 다른 점" 4).**
   - 보고는 "동결 입력은 `ProductUnverified`라 실장비 무장에 쓰이지 않는다"고 적었다. 그러나 엔진은 타입 팩의 상태로 역할을 거부하지 않는다. 보는 것은 드라이버 팩의 상태(`session.rs` 604~612행)와 보호를 쓰는 타입의 팩(`arming.rs` 177~190행)뿐이다.
   - 그래서 제품 자리의 std가 표와 맞지 않아 `ProductUnverified`이고 그 supply에 선언이 없는 경우(동결 0.3.0이나 0.5.0의 바이트)가 달라졌다. 활성화된 다른 팩의 드라이버로 사람이 무장을 요청하면 이전에는 이름 기반 선택 때문에 `pack_not_allowed`였다. 이제는 보호·워치독을 쓰지 않고 소프트웨어 한계로 무장된다.
   - 이때 벤치 호스트는 software_only 근거를 단다. 신뢰하지 않는 타입의 동작은 여전히 energize로 다뤄지고, 무인 허가는 `permit_watchdog_missing`이다.
   - 이것은 수용 기준 1이 요구한 결과이고 `ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written`의 "no pack" 사례가 그대로 보인다. 다만 보고의 문장은 코드보다 강하다. 주도 세션이 이 결과를 받는지 확인을 바란다.
3. **지시 "gpui 크레이트를 짓지 않는다"와 gate의 선택.**
   - gate가 `fixtures/s7/csv/std.digests`를 읽는 `hbs_view_source`를 스스로 골라 gpui 크레이트를 지었다(보고 "계약과 다른 점" 1).
   - 판단 4가 요구한 변경을 하면 피할 수 없다. 지시와 gate 규칙이 부딪히는 자리로 적어 둔다.
4. **병합 조건.** `crates/hbs_workspace/tests/trust/mod.rs:70`(요청 1)을 함께 고치지 않으면 main의 전체 gate가 깨진다. 값 `f70005a3…`는 위에서 손으로 재현했다.

## 확인하지 못한 것

- cargo와 gate를 직접 돌리지 않았다. 통과 여부는 구현자의 로그(`gate3.log`, `others.log`)로만 봤다.
- G 차선의 시험을 확인하지 못했다. 저장소의 `packs/`를 복사하거나 std 0.6.0 레지스트리를 읽는 것들이다: `hbs_workspace`(요청 1 밖의 레지스트리·신뢰 시험), `hbs_view_bench` `tests/approval/live.rs`, `hbs_station` `tests/probes`, `hbstudio` 시험.
- `fixtures/s3/control/{stop,cancel}_safe_sim.script`를 쓰는 단위 시험 둘의 설치를 동결 자리로 돌린 것이 그 시험의 의도(제품 설치)를 잃지 않았는지는 시험 본문으로만 판단했다. 시뮬레이션 정지·취소 시험이라 제품 확인에 기대지 않는다고 봤다.
- 실장비 확인은 이 꾸러미의 수용 기준이 아니고 하지 않았다.

REVIEW FX-D26 368223bbb8e9fe51bd5437a482d746e5d679dd43 verdict=PASS
