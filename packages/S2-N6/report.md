# S2-N6 보고
- rev: 14 | package: S2-N6 | status: done
- branch: pkg/S2-N6 | commit: 7ab140b3a33da7c74241a8483bf75bd44b9eb6f2 | gate: PASS

## 변경 요약

### S2-N6

**커밋.** `7ab140b3a33da7c74241a8483bf75bd44b9eb6f2`, 메시지 `S2-N6: 물결 2a, hbs_catalog (타입 파일 전체, 그룹, 레지스트리, 검색)`.
- 부모는 base `78149aa84272118829d86ef6c2a324c22ab2e085`이고 작업 트리는 깨끗하다.
- 바뀐 경로 28개는 모두 범위 파일의 `path` 줄 안이다: `crates/hbs_catalog/src/*.rs`, `crates/hbs_catalog/tests/**`, `docs/interfaces/hbs_catalog.md`.
- fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않았다.

**한 일**

1. **`decode_type` 본문**(계약 24, `hbs_catalog.md` 16절). 타입 파일 전체를 복호한다.
   - 뿌리
     - `title`, `help`, `unit`(단위 선언), `stream`, `twin = "none"`
     - `group`: 그룹 표와 그 멤버. 기본 멤버와 이름공간 하나다.
     - `safe`의 세 꼴: 고정, `position`/`default`, `"none"`
   - 동작과 인자
     - 동작: 안전 쪽에 따른 효과, `confirmed_by`, `pair`, `timing`/`timed_by`/`typical`, `output`, `title`/`help`
     - 인자: 16.4절의 타입 낱말 전체(팩 차원은 `dimension_named`), 선언된 타입으로 읽는 `default`와 `range`, `primary`, `filter`
   - 읽기: 사건, 기본 필드, 읽기의 인자, 파생 읽기(`from`, `extract`), `type`, `not_known`. 필드와 출력은 `unit`/`values`/`type` 가운데 하나다.
   - 쌍둥이
     - 표, 그룹, 스트림, 정격, `put`/`emit`/`later`, `[[twin.rule]]`
     - 식 `<표>[<식>]`, `<식> & <식>`, 조건의 `$<이름>`
     - 16.6절의 리터럴: TOML 참거짓·정수, `0x`/`0b`, `"…"`, `hex"…"`
   - 16.11절의 종류 열둘을 모두 낸다: `field-unknown`, `param-unknown`, `safe-word-unknown`, `word-unknown`, `extract-unknown`, `unit-foreign`, `primary-conflict`, `range-invalid`, `range-order`, `pair-incomplete`(16.3절), `effect-side-unknown`, `twin-incomplete`(16.9절).
   - `CatalogKind::NotSupportedYet`을 없앴다. 종류는 31개다.
   - 5.1절의 원칙과 5.4절의 차례를 넓힌 키에도 지킨다: 끝까지 읽기, 값 하나에 지적 하나, 꼬리 물지 않기, 표 키로 풀기.
   - 모듈
     - 새 `src/safe.rs`가 안전 꼴을 읽는다.
     - `declared.rs`(미리 읽기)를 다시 썼다. 그룹 멤버, 읽기의 등급과 꼴, 쌍둥이 표, 안전 꼴까지 읽는다.
     - `members.rs`, `forms.rs`, `twin.rs`, `decode.rs`를 넓혔다.
     - `findings.rs`에 `Fail`을 더했다. 값 하나의 지적 하나를 고른다.
2. **`Registry::build` 본문**(계약 26, 23.4절, 새 `src/build.rs`). 단계는 이렇다.
   - 조각을 같은 id로 묶는다. 다이제스트가 같으면 팩 하나이고, 다르거나 없으면 충돌이다.
   - 코드가 있는 조각과 다이제스트가 없는 조각을 뺀다. 팩 고정을 본다.
   - 고른 팩의 꼴이 맞는 단위 선언을 `with_units`에 한 번에 넘긴다.
   - 타입 파일을 복호한다. `TwinNoneOutsideProduct`와 같은 타입 id를 본다.
   - 멤버 명령과 팩의 그룹 명령을 만든다: `GroupNotDefinedOnce`, 명령 파일의 진단, 같은 명령 id, 되부름과 깊이.
   - 타입 고정과 안 읽은 자리를 본다.
   - `problems()`는 23.4절의 차례다. `RegistryProblem::NotInThisStage`를 없앴다.
3. **`group_command` 본문**(23.6절, 새 `src/group.rs`).
   - 도움말은 `about`의 글이다. `param` 줄마다 인자 하나: 역할, 차원, 열거, 범위와 기본값.
   - 효과는 줄에서 온다. 역할 인자의 타입의 동작을 모으고(`BySafeSide`는 둘 다), `call`은 레지스트리 명령의 효과를 쓴다. 풀리지 않는 줄은 `NotDerivable { lines }`다.
   - `build`의 팩 그룹은 그룹마다 한 번 유도한다. 호출 스택을 쓰지 않는 깊이 우선 순회다.
     - 다이아몬드도 한 번이다.
     - 되부름은 `GroupRecursion`, `MAX_CALL_DEPTH`를 넘으면 `CallTooDeep`이다.
   - `GroupCommandError::NotInThisStage`를 없앴다.
4. **시험**(`crates/hbs_catalog/tests`)
   - 새 `std_decode`. `tests/std_stage_one`(16.12절의 1단계 답)을 대신한다(20절).
     - std 파일 여섯과 데모 타입 파일이 진단 없이 fixture로 복호된다.
     - 데모를 제품 표만으로 읽으면 `rpm`이 `unit-unknown`이다.
     - 복호한 `relay`와 `debugger`가 16.2절의 두 표에서 fixture와 같은 답을 준다.
   - 새 `schema`
     - 모든 키를 쓰는 타입 하나의 값
     - 16.5절의 표마다, 16.10절과 16.11절의 행마다 사례 60여 개: 종류, 층, 덮는 글, 차례
     - 16.6절의 리터럴과 식, 상태 쌍, `unit-foreign`
   - 새 `build`
     - std 팩의 조각에서 `std_registry()`, 데모 프로젝트의 조각에서 `registry_demo()`(그룹 명령의 유도 포함)
     - 내용 다이제스트가 해시하는 줄이 `registry.txt`와 `demo.txt`의 손 계산 줄과 같다.
     - 23.4절의 단계마다 사례
     - 그룹: 효과, 중첩, 되부름, 깊이, 다이아몬드, 풀리지 않는 줄
   - 새 `search_rules`: 검색의 속성(proptest 256)과 id 질의
   - 넓힌 모듈
     - `commands`: `group_command`의 시험 넷
     - `packs`: `build(parts_two_dimensions()) == registry_two_dimensions()`, 단위 충돌
     - `properties`: 16.1절의 불변식. std 트리 여섯의 편집, 한 자리씩 빼기와 바꾸기
     - `support`: 파일 글을 줄마다 `TreeBuilder`에 선언하는 `tree_of`, 정수
5. **`docs/interfaces/hbs_catalog.md`**(결정 17절)
   - 이 꾸러미가 끝낸 골격과 표지의 문장을 고쳤다: 머리, 2절 표면, 5.2절, 11절, 16.1절, 16.11절, 16.12절, 19.3절, 20절, 23.1절의 표면과 골격 표, 23.11절.
   - 결정 23절 e1의 3에 따라 16.8절의 "모름" 문장을 DUT 모델의 조건으로 좁혔다.
   - 이 꾸러미가 정한 읽기 20개를 새 24절에 적었다.

**계획과 달라진 곳과 이유**

1. **fixture와 계약 글이 어긋난다.** 멈추지 않고 가장 작은 읽기로 맞췄다(요청 1).
   - 어긋남: 16.6절의 식 차례는 변수가 리터럴보다 먼저다. 그대로 읽으면 std `supply`의 트립 규칙 `emit = { trip = { cause = "ocp" } }`에서 `ocp`가 상태 변수 `ocp`(5 A)가 된다. fixture `std_supply_v1()`은 낱말 `ocp`(`literal_word("ocp")`)다.
   - 행 d2의 `tests/std_files`는 식을 글로 되돌려 견준다. 그래서 이 차이를 잡지 못했다.
   - 변수로 읽으면 열거 필드에 양을 싣는 사건이 된다. 그러면 `hbs_sim`이 그 쌍둥이를 받지 않을 것이다.
   - 고른 읽기(24절의 4): 16.6절의 리터럴 5("선언된 타입이 있는 자리는 그 타입으로 읽는다")를 읽기 필드의 자리로 넓혔다. 그 자리는 `emit`의 필드와 쌍둥이 읽기의 `value`·`fields`다. 필드가 열거를 선언했으면 그 낱말인 글은 변수보다 먼저 낱말이다.
   - 다른 std·데모 파일에는 그런 글이 없어서 답이 바뀌지 않는다.
2. **1단계 시험 둘의 입력을 고쳤다**(16.9절). 두 시험이 안전 동작이나 확인 읽기의 쌍둥이 항목이 없는 타입을 복호했다. 16.9절의 `twin-incomplete`가 그 입력을 거부하므로, 시험의 뜻은 두고 입력만 바꿨다(아래 "고친 1단계 시험"의 4).
3. **`group_command`에 빈 곳이 둘 있다**(요청 2, 3, 24절의 15, 16).
   - 마디에 문서가 없어 파일의 줄 번호를 알 수 없다. 그래서 `NotDerivable`의 줄 번호는 그룹 마디를 1로 둔 번호다. `build`는 파일의 줄 번호를 준다.
   - 범위나 기본값이 값이 없는 꼴이면 답할 갈래가 `NotAGroup`뿐이다. `build`에서는 같은 경우가 명령 파일의 `Findings`로 보인다.
4. **수용 기준 3의 다이제스트.** 이 크레이트는 다이제스트를 계산하지 않는다(7절, 23.8절). 그래서 둘을 본다.
   - `build`가 고른 팩과 고정을 내용 다이제스트의 줄로 적으면 손으로 해시한 줄과 같다: `registry.txt`의 `registry std`, `demo.txt`의 `registry demo`.
   - 그 블록의 다이제스트가 fixture의 값(`digest_std_registry()`, `digest_demo_registry()`)이다.
   - 그 글의 SHA-256은 `hbs_files`의 시험(`tests/registry_digests`, `tests/demo_files`)이 본다.
5. **`NotInThisStage`가 하나 남았다.** `PlaceProblem::NotInThisStage`는 적재기 `hbs_files::load_registry`의 골격 답이다. 결정 24절에 따라 S2-N8이 없앤다. 크레이트의 함수와 종류에는 골격도 표지도 없다.

**고친 1단계 시험과 근거.** 계약이 넘긴 것만 고쳤다. 기대를 바꾼 곳마다 근거를 적는다.

1. `tests/kind`(근거 16.11절, 계획 C-7)
   - 종류 표를 32에서 31로 줄였다. `not-supported-yet`이 빠졌다.
   - 계획 철자 시험에서 `not-supported-yet`을 빼고, 그것이 종류가 아님을 본다.
2. `tests/diagnostics`(근거 20절): `a_form_outside_the_subset_is_not_supported_yet`를 `the_forms_outside_the_stage_one_subset_have_the_answers_of_the_whole_schema`로 바꿨다. 같은 입력의 새 답:
   - `per_channel = 2`: `value-type`(22절 21행)
   - `temperature`, `(fast|slow)`: 타입이다(16.4절).
   - 사건의 `poll_period`: `key-unknown`(16.5절)
   - `confirm = "output"`: `value-type`(24절의 1)
   - `output == 0x30`: 받는다(24절의 1).
   - 그룹의 `ovp`: `key-unknown`(16.5절)
3. `tests/principles`
   - `nothing_below_a_group_is_read`를 `a_group_is_read_like_the_root`로 바꿨다(16.5절).
   - `the_rest_of_an_event_reading_is_not_read`를 `an_event_reading_is_read_to_its_end`로 바꿨다(16.5절, 16.10절의 `fresh-unknown`).
   - `findings_come_in_the_order_of_their_ranges`: `per_channel = "each"`가 `value-type`이다(22절 21행).
   - `the_message_of_an_unknown_spelling_carries_the_text_as_written`: `type = "bytes"`는 이제 타입이라 `"byte"`로 바꿨다(16.4절).
4. `tests/decode`(근거 16.9절)
   - `an_absent_optional_key_is_an_empty_list`: `[twin.verb.off]` 대신 `[twin.verb.on]`을 뺀다. 안전 동작 `off`의 항목은 있어야 한다.
   - `a_type_may_declare_no_limit_kind_no_verb_and_no_reading`: `safe = "none"`으로 쓴다. 항목 없는 쌍둥이가 완전한 것은 안전 상태가 없을 때뿐이다.
5. `tests/properties`(근거 20절)
   - 정수 시험: 쌍둥이의 리터럴과 식 자리 15곳이 TOML 정수를 받는다(16.6절의 1). `per_channel`은 `value-type`이다(22절 21행).
   - 불변식을 16.1절로 넓혔다.
6. 2부 계약 행의 시험
   - `tests/commands`: `group_command`의 골격 시험을 `NotAGroup` 시험으로 바꿨다(23.1절, 23.6절).
   - `tests/packs`: `build`의 골격 시험을 23.11절의 같음으로 바꿨다.
   - `tests/std_stage_one`을 `tests/std_decode`로 바꿨다(20절).

**주도 세션에 넘길 요청**: 아래 "리드에게 요청" 1~7.

## 수용 기준별 근거

1. **std 여섯과 demo 타입 파일의 복호, 새 종류마다 사례, `not-supported-yet` 없음**
   - 복호: `std_decode::every_std_file_decodes_to_its_fixture_without_a_finding`, `the_demo_type_file_decodes_to_its_fixture_with_its_unit_in_the_table`
   - 새 종류 열둘마다 `schema`에 사례가 있다: 종류, 층, 덮는 글, 차례.
   - 종류 표에 `not-supported-yet`이 없고(`kind`), 그 철자를 내는 코드도 없다.
2. **효과 표와 멤버 명령, 그룹 효과, 쌍둥이 완전성**
   - 복호한 relay와 debugger의 `effect_of`·`safe_for`가 fixture와 같다: `std_decode::the_decoded_relay_and_debugger_answer_the_safe_and_effect_tables_as_their_fixtures`.
   - 멤버 명령: 23.5절 표의 기존 시험(`commands`), 그리고 복호한 레지스트리가 `std_registry()`와 같다는 `build`의 시험
   - 그룹 효과
     - 한 번 유도: `build::calls_nest_at_most_max_call_depth_and_a_group_is_derived_once`의 다이아몬드
     - 중첩 호출, 되부름, 풀리지 않는 줄: `build::the_effects_of_the_groups_of_a_pack_are_derived_from_their_lines`, `commands::group_command_*`
   - `twin-incomplete`: `schema::a_twin_without_an_entry_safing_needs_is_incomplete`
3. **레지스트리 짓기**
   - 고르기, 고정, 충돌은 `build`의 단계별 시험이 본다:
     - 매니페스트 없는 조각, 코드
     - 같은 id의 같은 다이제스트, 다른 다이제스트, 없는 다이제스트, 한쪽의 코드
     - 혼자인 다이제스트 없는 조각
     - 팩 고정, 단위 선언, `twin = "none"`
     - 같은 타입 id와 타입 고정
     - 명령 파일, 깊이, 문제의 차례
   - 두 팩과 충돌 fixture: `packs::build_of_the_two_hand_made_parts_is_the_registry_of_the_contract`
   - 내용 다이제스트: `build::the_built_registries_select_what_the_hand_computed_content_digests_hash`(위 "달라진 곳" 4)
4. **검색**
   - 속성: `search_rules::every_query_answers_by_the_rule`(proptest 256). 규칙에 맞음, 빠짐 없음, 전순서와 같은 답, 한도를 본다.
   - id 질의: `a_query_that_is_an_id_puts_that_command_first`
   - 표: 기존 `search`
5. **`NotInThisStage`·`NotSupportedYet` 없음, 하류, gate**
   - 크레이트의 함수와 종류에 둘 다 없다. 남은 `PlaceProblem::NotInThisStage`는 위 "달라진 곳" 5다.
   - 범위의 하류(`hbs_plan`, `hbs_sim`, `hbs_files`) 시험은 gate가 돌렸다.
   - 핵심 gate는 PASS다(아래).

**시험이 잡는 변이**

| 시험 | 잡는 변이 |
|---|---|
| `schema::a_twin_without_an_entry_safing_needs_is_incomplete` | 완전성 검사를 끔(실제로 돌림, 실패) |
| `build::calls_nest_at_most_max_call_depth_and_a_group_is_derived_once` | 깊이 비교를 `<=`로 바꿈(실제로 돌림, 실패), 그룹을 두 번 유도해 `CallTooDeep`이 둘 |
| `schema::an_emit_field_reads_a_word_of_its_enumeration_before_a_variable`, `std_decode`, `build`의 std·demo | 열거 낱말 우선 읽기를 끔(실제로 돌림, 넷 실패) |
| `schema`의 사례 | 지적의 종류, 층, 범위, 차례가 바뀜, 값 하나에 지적 둘, 참조를 표 키 대신 표 내용으로 품 |
| `build`의 단계별 시험 | 같은 다이제스트를 충돌로 봄, 코드 쪽이 이김, 고정이 맞지 않는 팩을 고름, 꼴이 틀린 단위를 `with_units`에 넘김, 제품 자리 밖의 `twin = "none"`, 같은 id를 하나 고름, 문제의 차례 |
| `search_rules` | 세기나 필드의 차례, 대소문자 접기, 한도, 빠진 명령 |
| `properties` | 16.1절의 불변식을 어기는 값, panic, 차례, 같은 입력의 다른 답 |

실제로 돌린 세 변이는 함께 넣어 한 번 돌렸고 시험 6개가 실패했다. 되돌린 트리에서 시험과 gate를 다시 돌렸다.

## 설계 결정과 이유

- **24절의 읽기 20개.** 이 꾸러미가 고른 읽기다. 행마다 계약이 말한 것을 함께 적었다. 다루는 것:
  - 조건의 꼴, 1단계 표지 자리의 새 답, TOML 리터럴, 열거 낱말 우선
  - 안전 표의 꼴, `timed_by`, 읽기의 키, 인자, 선언된 타입의 리터럴, 열거 타입 낱말
  - 식의 깊이, `emit`의 대상, 완전성과 쌍의 범위
  - `group_command`의 줄 번호와 값, 그룹의 줄과 깊이, `build`의 차례, `unit-foreign`
- **구조.** 미리 읽기(`declared.rs`)가 표 키와 꼴을 적고, 복호는 그것으로 참조를 푼다(5.1절 원칙 3, 4). 값 하나의 지적은 `Fail`로 모아 원칙 2의 차례로 하나를 고른다. 식은 깊이가 정해진 꼴만 읽어서, 글 길이가 스택 깊이를 정하지 않는다.
- **그룹 유도.** 명시적 스택의 깊이 우선 순회다. 팩이 그룹을 길게 이어도 호출 스택이 자라지 않는다(9절 7: panic 없음).
- **멤버 명령과 그룹 명령의 id가 겹칠 때.** 멤버 명령도 빠진다(23.4절의 7). 그래서 크레이트 안쪽의 `Content`에 빠진 id 목록을 더했다. fixture의 `Content` 리터럴은 `..Content::plain`을 써서 바뀌지 않는다.
- **기본값을 지어내지 않는다.**
  - 명령 파일이 문서가 되지 못하면 `NotText`로 보인다. `String`이라 일어나지 않는 일이다.
  - 그룹 인자의 타입 낱말이 타입 이름이 아니면 정의가 없다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N6\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 28 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 28 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 285 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 353 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1096 files outside legacy/ (1094 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 153 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files [hbs_catalog]; crate entries [hbs_plan, hbs_sim, hbs_files]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 526 file(s) from 18 dep-info file(s); none under legacy/, every .rs file scanned; 208 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌렸고, 그 뒤로 바뀐 것은 없다.
- 로그는 `D:\hbstudio-wt\n1\target\gate.log`다. 시험 결과 줄 12개가 모두 실패 0이다. `hbs_catalog`의 통합 시험은 205개다.
- 첫 실행은 `[gate] FAIL [layers]`였다. `tests/build`의 지역 변수 이름 `std`가 순수 크레이트의 스캔에 걸렸고, `product`로 바꿨다.

## 계약과 다른 점, 남은 것

- 위 "계획과 달라진 곳" 1~5.
- **하류의 넘김 빈틈**(결정 23절 16). 이 꾸러미 뒤에 `decode_type`이 새 멤버를 낸다: 읽기의 인자, 기본값이 있는 인자, 그룹 멤버, 사건, 새 쌍둥이 꼴.
  - `hbs_sim`은 새 쌍둥이 꼴을 `NotInThisStage`로 거부한다(18절).
  - `hbs_plan`은 위치 꼴의 안전과 `BySafeSide`를 `not-supported-yet`으로 거부한다.
  - 그 밖의 새 멤버는 S2-N9a, S2-N10, S2-N14 전까지 소비자가 모른다.
- **gate가 돌리지 않은 하류.** `hbs_cli`는 범위의 `crate` 줄에 없다. 이 worktree에서 따로 돌린 결과는 이렇다.
  - `hbs-peer.exe`가 빌드되지 않아 그것을 띄우는 시험만 실패했다(결정 9절 13).
  - `hbs_cli`의 나머지 시험, `hbs_engine`과 `hbs_simhost`의 시험은 통과했다.

## 의존성과 lock 변경

없음. `hbs_catalog`의 의존(`hbs_text`, `hbs_schema`, `hbs_script`)은 그대로다.

## 리드에게 요청

1. **fixture와 16.6절이 어긋난다(확인 필요).** `supply` 트립 규칙의 `cause = "ocp"`다. 고른 읽기는 24절의 4(열거 낱말 우선)다. 받지 않으면 길은 둘이다.
   - (a) 16.6절의 식에 이 읽기를 계약 변경으로 적는다.
   - (b) std `supply.type.toml`을 고친다: 상태 변수 이름을 바꾸거나 낱말을 다른 꼴로 쓴다. 다이제스트 다섯 자리와 fixture가 함께 바뀌고 S2-C4와 겹친다.
2. **`group_command`의 줄 번호.** 시그니처에 문서가 없어 23.6절의 "1부터 센 줄 번호"를 줄 수 없다. 지금은 그룹 마디를 1로 둔 번호다(24절의 15).
   - 권하는 계약 변경: 문서(`&TextDocument`)를 받거나, 줄 id(`LineId`)를 돌려준다.
   - 작업공간(계약 27)과 계획(계약 25)이 부르기 전에 정해야 한다.
3. **`group_command`의 값 없는 범위·기본값.** 참조(`$dut.…`), 표에 없는 단위, 단위 없는 양에 답할 갈래가 `NotAGroup`뿐이다(24절의 16). 줄과 지적을 실은 갈래를 더하는 계약 변경을 권한다.
4. **24절의 읽기 20개를 확인해 주기 바란다.** 특히 1(조건의 꼴의 새 답), 3(TOML 참거짓·정수 리터럴), 5(안전 표의 꼴), 7(읽기의 키), 9(선언된 타입의 리터럴).
5. **S2-C4 지시.** `tests/std_stage_one`이 없어졌으므로 지시가 고칠 디버거 목록도 없다. 디버거 쌍둥이에 `reset`이 더해지면 `std_debugger_v1()`과 파일을 함께 바꿔야 `std_decode`와 `build`가 통과한다. 이 시험들은 그 꾸러미의 범위(`crates/hbs_catalog/tests/**`) 안이다.
6. **수용 기준 3.** 손 계산 다이제스트의 값 자체는 `hbs_files`가 본다(위 "달라진 곳" 4). 이 크레이트에서 값을 보려면 SHA-256이 필요하다.
7. **`PlaceProblem::NotInThisStage`.** S2-N8이 없앤다(결정 24절). 그때 `hbs_catalog.md` 머리의 한 문장과 23.1절 표면의 주석을 함께 고친다.
