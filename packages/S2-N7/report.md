# S2-N7 보고
- rev: 14 | package: S2-N7 | status: done
- branch: pkg/S2-N7 | commit: dd5c29f1a56e604c60ff067cdc2df9b601469895 | gate: PASS

## 변경 요약

### S2-N7

- **커밋**: `dd5c29f1a56e604c60ff067cdc2df9b601469895` (`S2-N7: 물결 2a, hbs_bench (프로필, 벤치, 프로젝트, 매니페스트, 시뮬레이션 모델의 복호)`).
  - 부모는 base `78149aa`이고 커밋은 이것 하나다. 작업 트리는 깨끗하다.
  - 바뀐 경로 32개는 모두 범위 안이다: `crates/hbs_bench/src/*.rs`, `crates/hbs_bench/tests/**`, `docs/interfaces/hbs_bench.md`.
  - fixture와 자료 파일(`src/fixtures/**`, `fixtures/`)은 건드리지 않았다.

- **한 일 (소스)**
  - 새 파일 `src/dut_file.rs`: 프로필 파일 하나의 모든 키(16.1~16.6절)를 각자 읽는다. 읽은 것과 지적을 받은 것을 함께 남긴다. 그래서 지적이 있는 파일에서도 다른 표에 대는 확인이 돈다(1단계 규칙 "한 파일의 지적은 모두 낸다").
  - `src/layer.rs`: `decode_dut_layer`(층의 지적만)와 `resolve_profile`을 채웠다. `resolve_profile`이 하는 일:
    - 빈 사슬은 `chain-empty`다. 사슬의 고리를 본다.
    - 층을 겹치고 `inherited`를 채운다. 모델이 없으면 경고한다.
    - 풀린 프로필에서 결합을 본다: `rail-unknown`, `role-unknown`, `limit-unknown`, `limit-binding-conflict`, `rail-order`, `limit-order`.
    - 잎이 쓴 항목의 지적은 그 범위에 둔다. 조상의 항목만으로 생긴 지적은 잎의 `extends` 값에 `extends-invalid` 하나로 둔다.
  - `src/decode_profile.rs`: `decode_dut_profile`이 16.7절대로 답한다. 파일을 층으로 읽고 그 층 하나로 푼다(같은 코드다). `extends`가 있으면 그 키에 `extends-needs-chain`이고 값이 없다.
  - `src/decode_model.rs`: 5.1절의 `emit`과 `put`을 더했다.
    - 효과의 차례는 키의 파일 순서다.
    - 조건은 읽기 인자와 정수, 글, 바이트 값을 받는다.
    - 그 밖의 꼴은 원천 쪽이면 `operand-not-allowed`, 시험과 값 쪽이면 `condition-invalid`다.
  - 복호기 셋:
    - `src/bench.rs`의 `decode_bench`
    - `src/project.rs`의 `decode_project`
    - `src/manifest.rs`의 `decode_manifest`: 경로 규칙, `files` 나열, id 규칙, `[[driver]]`, `[[type]]`, `[[command]]`의 두 꼴, `[[unit]]`
  - `src/wiring.rs`의 `resolve_wiring`(20절)과 `intersect`(21절), `src/fingerprint.rs`의 `safety_fingerprint_text`(22절).
  - `src/read.rs`: 공용 읽기를 더했다. 범위 있는 글, 이름 배열, 범위 있는 정수, 타입 이름 꼴, 점으로 한정한 이름, 파일 `name` 규칙(`own_name`)이다. `not_in_this_stage`는 없앴다.
  - 단계 표시를 모두 없앴다.
    - 없앤 갈래: `BenchKind::NotSupportedYet`, `BenchKind::NotInThisStage`, `WiringProblem::NotInThisStage`, `IntersectError::NotInThisStage`, `FingerprintError::NotInThisStage`.
    - 크레이트 `src/`에 두 철자가 없다. 저장소에서 이 갈래를 쓰는 하류는 없었다.
- **한 일 (시험)**
  - 새 모듈 열하나:
    - `example_trees`: 2단계 파일 열의 트리를 `TreeBuilder`로 손으로 선언한다(OD-D-16 (a)).
    - `decode_files`
    - `profile_keys`(16절), `chains`(17절), `bench_files`(19절), `wiring_table`(20절), `ratings`(21절), `fingerprints`(22절), `project_files`(23절), `manifest_files`(24절), `model_effects`(5.1절)
  - `skeleton`은 동작의 시험으로 다시 썼다.
  - `properties`에 새 복호기와 사슬의 속성 시험 셋을 더했다.
  - `support`에 범위 도움 함수 `cut`, `prefix`를 더했다.
  - `hbs_bench` 시험은 203개(단위 3, 통합 200)이고 모두 통과한다.
- **한 일 (문서, 결정 17절)**: `docs/interfaces/hbs_bench.md`
  - 골격과 단계 상태를 말하던 문장을 고쳤다: 머리, 2, 4, 5, 5.2, 6, 9, 15, 15.1, 15.2, 16.7, 25, 26.1, 27.3, 28절, 29절의 5행.
  - 30절을 새로 썼다. 이 꾸러미가 고른 읽기 24개다.

- **넘김으로 고친 1단계와 2부 시험** (brief "넘김", S2-C 결정 23절)

  | 시험(전 → 후) | 새 답 | 근거 |
  |---|---|---|
  | `profile_findings::a_root_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value` → `a_root_key_of_contract_23_is_read_by_its_rule_and_the_file_gives_no_value` | `extends = "x"`는 키에 `extends-needs-chain`이다. 나머지 여덟 키는 값 `"x"`에 `value-type`이다. 둘 다 값이 없다 | 16.1, 16.7절 |
  | `profile_findings::a_role_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value` → `a_role_key_of_contract_23_is_read_by_its_rule` | `switches`는 `rail-unknown`이다. `safe`는 범위와 함께 복호된다. `flash_regions`와 `target`은 `value-type`이다 | 16.2절 |
  | `profile_findings::a_table_outside_the_subset_is_one_finding_on_its_key` → `the_tables_of_contract_23_are_read_as_tables` | `[role.main.target]`은 표로 남는다. `[identify] check = ["x"]`는 그 글에 `operand-not-allowed`다 | 16.2, 16.4절 |
  | `skeleton::the_stage_1_profile_decoder_keeps_its_answer_for_the_keys_of_contract_23` → `skeleton::the_profile_decoder_needs_the_chain_for_a_file_with_extends` | `extends` 키에 `extends-needs-chain`(binding)이다 | 16.7절 |
  | `model_findings::emit_is_not_supported_yet_on_the_key_and_the_file_gives_no_value` → `emit_decodes_alone_or_beside_draw_in_the_order_of_its_keys` | 두 규칙의 모델 전체를 견준다 | 5.1절 |
  | `model_findings::when_strings_…`의 `contains`, `+-` 사례 | `condition-invalid`(syntax) | 5.1절 |
  | `src/decode_model.rs` `every_later_form_of_a_condition_is_no_model_form` | 단위 시험 셋으로 나눴다: 받는 꼴, 원천 쪽 `operand-not-allowed`, 시험과 값 쪽 `condition-invalid` | 5.1절 |

- **계획과 달라진 곳과 이유**
  1. 넘김 목록 밖의 시험 파일 둘을 고쳤다. 둘 다 기대의 뜻은 바꾸지 않았다.
     - `tests/kind`: 표를 39행에서 37행으로 줄이고 `the_subset_boundary_is_spelled_as_in_the_script_crate`를 지웠다. 갈래 둘을 없애면(수용 기준 5) 빠짐없는 `match`가 컴파일되지 않기 때문이다.
     - `tests/properties`: 종류 표를 37개로 넓혔다. 16.7절과 5.1절에 따라 두 1단계 복호기가 이제 계약 23과 24의 종류를 내기 때문이다. 생성기는 낱말 묶음을 인자로 받게 했다. 1단계 시험 둘은 같은 낱말과 같은 분포(`STAGE_1`)로 돈다.
  2. 2단계 파일의 트리는 시험 모듈 `tests/example_trees`에 두었다. fixture가 아니다(27.2절).
  3. 계약과 부록이 고르지 않은 자리는 `hbs_bench.md` 30절의 읽기 24개로 정했다.
  4. `hbs_cli`의 시험은 고칠 것이 없었다.
     - 범위의 하류 넷(`hbs_plan`, `hbs_sim`, `hbs_files`, `hbs_cli`)의 시험이 그대로 통과한다.
     - `hbs_cli`의 1단계 적재는 S2-N16a까지 `ecu_b`를 읽지 못한다(`extends-needs-chain`). 지시가 적은 대로다. 그것을 적재하는 시험은 없다.
- **주도 세션에 넘길 요청**: 아래 "리드에게 요청"의 1~7이다.

## 수용 기준별 근거

1. **`tests/decode_files`(8개 시험)**: 모든 복호에 지적이 없다.
   - `decode_project`의 값은 `project_example()`, `project_demo()`와 같다.
   - `decode_dut_profile(ecu_a, Some("ecu_a"))`와 `resolve_profile([ecu_a의 층])`은 `dut_ecu_a()`다.
   - 손으로 쓴 트리에서 `decode_dut_layer`로 얻은 층으로 `resolve_profile([ecu_b의 층, ecu_a의 층])`을 풀면 `dut_ecu_b()`다.
   - `decode_bench(.., Some("desk3"))`는 `bench_desk3()`다.
   - `decode_manifest`는 `manifest_relay8()`, `manifest_demo()`다.
   - `decode_sim_model(ecu_a.sim.toml)`은 `sim_ecu_a()`다.
   - `dut_rig_a()`, `sim_rig_a()`는 `rpm`이 든 단위 표로 읽는다. 제품 단위 표로 읽으면 `"3000 rpm"`이 `unit-unknown`이다.
   - `ecu_b`를 파일 하나로 복호하면 `extends-needs-chain`이다.
2. **표마다 행 시험**
   - `chains`(17절):
     - 스칼라와 배열은 통째로 바뀐다. 이름 붙은 항목은 그 자리에서 바뀐다. `var`, `image`, `identify`는 통째로 바뀐다.
     - `name`과 `extends`는 잎의 것이다. `inherited`의 차례를 층 둘과 셋으로 본다. 빈 배열도 쓴 것이다.
     - 값의 범위는 쓴 층의 것이다. `source_of`도 본다.
     - 결합 확인: 잎이 쓴 값의 범위, 조상의 것은 `extends-invalid`, 잎이 다시 쓴 조상의 잘못은 사라진다.
     - 끊긴 고리, 모델 없음 경고, 층은 결합을 보지 않는다, 파일 하나 = 층 하나를 푼 것.
   - `wiring_table`(20절): `desk3`에서 `ecu_a`, `ecu_b`의 역할 다섯이 풀린다. 문제마다 행이 있다.
     - 장비와 배선: `Unwired`, `Duplicate`, `DeviceUnknown`, `NotOpened`, `TypeNotOffered`.
     - 끝점과 채널: `Ambiguous`(조각 0과 1), `ChannelMissing`(조각 0과 끝점 id), `EndpointUnknown`(조각 1과 2), `ChannelUnknown`.
     - 타입, 그룹, 겹침: `TypeMismatch`(major와 이름), `GroupMissing`(그룹마다), `ChannelShared`(채널, 그리고 채널 없는 끝점).
     - `TargetInvalid`: 2단계에는 스키마가 없어 나지 않는다는 행이다.
   - `ratings`(21절): 작은 최대와 그 출처, 같은 최대는 `Limit`. 큰 최소, 한쪽만 있는 최소. 출처는 묶음의 것. `Short`, 경계, nominal 없음. `KindMismatch`, `Compare`.
   - `fingerprints`(22절):
     - `ecu_a`와 `desk3`의 글 전체를 손으로 썼다. 한계 줄은 `rig_a`로 본다.
     - 목록 밖의 것은 글을 바꾸지 않는다. 목록의 항목 17가지는 저마다 글을 바꾼다.
     - 입력의 차례는 글에 들지 않는다. 따옴표의 탈출과 제어 문자의 거부를 본다.
   - `safe_order`는 없음, 선언, 빈 배열을 본다(`profile_keys::safe_order_absent_declared_and_declared_empty`).
3. **25절의 종류 22개**: 저마다 그 종류를 내는 시험이 있고, 종류, 심각도, 층, 범위를 견준다.

   | 종류 | 시험 |
   |---|---|
   | `member-duplicate`, `safe-order-empty`, `limit-unknown`, `limit-order`, `digest-invalid`, `address-range-invalid`, `address-range-order` | `profile_keys` |
   | `role-unknown`, `limit-binding-conflict` | `profile_keys`, `chains` |
   | `extends-invalid` | `chains` |
   | `extends-needs-chain` | `chains`, `skeleton`, `decode_files`, `profile_findings` |
   | `chain-empty` | `skeleton` |
   | `value-out-of-range` | `profile_keys`, `bench_files`, `project_files` |
   | `address-invalid`, `wire-invalid` | `bench_files` |
   | `path-form`, `file-not-listed`, `id-namespace`, `unit-in-manifest`, `word-unknown` | `manifest_files` |
   | `version-invalid` | `manifest_files`, `project_files` |
   | `key-conflict` | `manifest_files`, `model_effects` |

4. **속성 시험**(`tests/properties`, 각 512회)
   - 보는 것: panic이 없다. 오류가 있으면 값이 없다. 지적은 범위의 시작 순서다. 모든 범위가 그 트리의 키, 값, 표다. 종류는 알려진 것이고 심각도와 층이 맞다. 같은 입력은 같은 답이다.
   - 입력 셋:
     - 2단계 스키마의 낱말로 지은 임의의 트리. 모든 복호기를 돌리고, 층 하나로 된 사슬도 푼다.
     - 2단계 파일 열을 바꾼 트리.
     - 바꾼 `ecu_b`와 `ecu_a`의 사슬. 범위는 잎의 트리에서 찾는다.
5. **표시, 하류, gate**
   - `src/`에 `NotInThisStage`와 `NotSupportedYet`가 없다.
   - gate 시험 단계에서 `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_files`, `hbs_cli`의 test result 21줄이 나왔다. 통과 631, 실패 0, 무시 0이다.
   - 핵심 gate PASS.

**새 시험이 잡는 변이(표본)**

| 시험 | 잡는 변이 |
|---|---|
| `decode_files::ecu_b_resolves_over_ecu_a_into_its_fixture` | 배열을 이어 붙임. 조상의 범위를 잎 것으로 바꿈. `inherited`의 차례가 틀리거나 빠짐 |
| `chains::a_layer_replaces_what_it_writes_and_inherits_the_rest` | `[var]`를 합침. 빈 `allow_unguarded`를 "안 씀"으로 봄. 바뀐 역할에 조상의 `target`이 남음 |
| `chains::the_resolved_profile_is_checked_with_the_ranges_of_the_leaf` | 조상의 지적을 조상 범위로 냄. 다시 쓴 조상 항목을 검사함 |
| `chains::a_chain_whose_links_do_not_hold_needs_its_chain` | 끊긴 사슬을 말없이 풂 |
| `profile_keys::safe_order_absent_declared_and_declared_empty` | 빈 배열을 `None`이나 `Some([])`로 받음 |
| `profile_keys::a_role_limit_entry_has_the_findings_of_its_binding` | `feeds`와 `limits`가 한 종류를 함께 묶을 때 하나를 고름(FB-8) |
| `wiring_table::one_segment_is_an_endpoint_or_a_channel` | 두 읽기 가운데 하나를 고름. "첫 채널"을 고름 |
| `ratings::*` | 큰 최대를 고름. 최소의 출처를 바꿈. 비교 오류를 삼킴 |
| `fingerprints::the_text_of_ecu_a_on_desk3_is_the_table_of_lines_sorted` | 줄의 꼴, 양의 철자, 주소 자릿수, 정렬, 탈출 |
| `manifest_files::paths_keep_the_path_rule_and_are_listed` | `\`, `:`, 앞의 `/`, 빈 조각, `..`을 받음. 나열 안 된 파일을 받음 |
| `manifest_files::ids_keep_the_pack_namespace` | 다른 이름공간의 id를 받음. `std` 예외를 빠뜨림 |
| `model_effects::the_effects_follow_the_order_of_their_keys` | 효과를 종류별로 모음 |

## 설계 결정과 이유

- **파일 하나를 읽는 코드는 하나다.** `dut_file::read_dut_file`이 키마다 `Slot`(없음, 지적, 읽음)을 남긴다.
  - `decode_dut_layer`는 그 결과를 지적 없는 층으로 감싼다. `decode_dut_profile`은 같은 결과를 층 하나의 사슬로 푼다.
  - 그래서 1단계 규칙이 그대로다: 망가진 레일 값이 있어도 `feeds`의 `rail-unknown`을 본다. 16.7절의 등식도 코드 하나로 지킨다.
- **결합 확인과 순서 확인은 `resolve`에서만 한다**(17절). 그래서 조상의 순서 잘못은 잎에서 `extends-invalid`로 보인다.
- `DutLayer`의 비공개 속은 `DutFile`과 이름, `extends`다.
- `Part`의 이름 붙은 항목은 `Box`에 담았다. clippy의 `large_enum_variant` 때문이다.
- 매니페스트의 경로와 id는 모아 두었다가, 모든 키를 읽은 뒤 `files`와 팩 id에 견준다. 키의 차례에 기대지 않는다.
- 지문의 줄은 바이트 순서로 정렬한다.
- 그 밖의 선택은 이유와 함께 `hbs_bench.md` 30절에 적었다.

## gate 출력

커밋 직전의 작업 트리에서 돌렸다. 그 뒤로 바뀐 것은 없다. 커밋은 통과한 그대로다.

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N7\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 32 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 32 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 283 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 353 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1102 files outside legacy/ (1100 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 142 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench]; crate entries [hbs_plan, hbs_sim, hbs_files, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 656 file(s) from 27 dep-info file(s); none under legacy/, every .rs file scanned; 219 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate가 센 `NotInThisStage` 142개는 다른 크레이트의 것이다. `hbs_bench/src`에는 없다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 계약이 고르지 않은 자리는 30절의 읽기로 정했다.
- 남은 것:
  - `TargetInvalid`는 3단계에 `DeviceDecl`에 스키마가 붙어야 난다.
  - `hbs_cli`가 `ecu_b`를 적재하는 것은 S2-N16a의 몫이다.
  - `World::new`가 `Emit`과 `Put`을 받는 것은 S2-N10의 몫이다.
- 확인하지 못한 것:
  - `hbs_engine`과 `hbs_simhost`의 시험은 범위 밖이라 돌리지 않았다. 빌드는 됐다. 두 크레이트의 시험은 1단계 파일만 복호하므로 답이 같다고 본다.
  - G 차선 크레이트는 빌드하지 않았다. 없앤 갈래 다섯을 쓰는 곳은 저장소에서 찾지 못했다. 주도 세션의 full gate가 둘 다 확인한다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `hbs_bench.md` 30절의 읽기 24개를 확인해 달라(결정 17절).
2. **끊긴 사슬**(30절의 5).
   - 이 꾸러미의 답: 고리가 맞지 않는 사슬(마지막 층에 `extends`가 있음, 이름이 맞지 않음, 잎에 `extends`가 없는데 층이 더 있음)은 값이 없고 `extends-needs-chain` 하나다.
   - 계약은 "사슬은 호출자가 준다"고만 말한다. 그대로 풀면 물려받을 역할이 말없이 빠진다.
   - 제품 경로에서는 나지 않는다: `read_profile_chain`의 사슬은 언제나 고리가 맞다.
   - 이 답을 확인하거나, 새 종류를 둘지 정해 달라.
3. **`types`에 없는 역할**(30절의 13). `resolve_wiring`은 `TypeNotOffered`로 답한다. 새 `WiringProblem` 갈래가 필요하면 그것은 계약 변경이다.
4. **지문의 채널 글**(30절의 17). 채널에 제어 문자가 있으면 `ControlCharacter { item: <역할> }`로 거부한다.
   - 22절은 신원 메모만 적는다. 그러나 채널 이름도 장비가 알린 글이고, 줄을 위조할 수 있다(29절의 6과 같은 까닭).
   - 받아들이면 22절에 한 줄을 더해 달라.
5. **모델 조건을 나눈 읽기**(30절의 9).
   - 원천만 쓴 조건은 `operand-not-allowed`, `contains`와 `matches`는 `condition-invalid`로 읽었다.
   - `'…'`(`Raw`)도 글로 받는다.
6. 넘김 목록 밖에서 고친 시험 파일 둘(`tests/kind`, `tests/properties`)을 확인해 달라.
7. **S2-N8에 넘길 입력**
   - 사슬은 층마다 `decode_dut_layer`로 읽고 `resolve_profile(&layers)`로 푼다.
   - 범위의 주인이 다르다: 층의 지적은 그 층 파일의 범위이고, `resolve_profile`의 지적은 잎 파일의 범위다. 발췌는 그에 맞는 파일의 바이트로 지어야 한다.
   - 데모 파일은 `rpm`이 든 단위 표로 읽어야 값이 나온다.
