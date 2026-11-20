# S1-5 보고
- rev: 14 | package: S1-5 | status: done
- branch: pkg/S1-5 | commit: ec05b12a48c88d20d5501daf922112dcb2df5f52 | gate: PASS

(`D:\hbstudio-wt\coord\packages\S1-5\report.md` 쓰기는 하네스가 막았다. brief의 지시대로 같은 내용을 이 메시지에 넣는다. 꾸러미 worktree `D:\hbstudio-wt\n3`는 깨끗하고, 전부 커밋했다.)

## 변경 요약

- `decode_type` 본문. 트리를 뿌리부터 4.2절의 표대로 읽고, 찾은 것을 모두 모아 5.4절 순서로 낸다. 진단이 하나라도 있으면 `value`는 `None`이다.
  - `src/declared.rs`: 복호하기 전에 트리의 키만 읽어 "선언된 것"을 만든다. 동작, 읽기, 한계 종류, 상태 변수, 입력, 동작마다 인자, 읽기마다 꼴(`Single` / `Fields` / `Unknown`). 이름 참조는 모두 이것에 대어 본다(5.1절 원칙 4).
  - `src/findings.rs`: 진단 모음과 정렬(범위 시작, 범위 끝, 종류, 같은 표의 `key-missing`은 키 순서). TOML 종류 검사, 이름 꼴, 모르는 키, 빠진 키, 충돌.
  - `src/decode.rs`: 뿌리, `schema`, `per_channel`, `safe`, 이름 목록(`limit_kinds`, `requires_fresh`, `values`), 동작과 읽기의 이름 겹침.
  - `src/members.rs`: `[verb.*]`, 인자, `[reading.*]`, 필드, `unit`·`values`·`field` 무리, 등급, 출처, 주기.
  - `src/forms.rs`: 타입 id, 효과 등급, 인자 타입 낱말, 시간, 리터럴, 쌍둥이 식, 조건(`hbs_script::parse_condition`).
  - `src/twin.rs`: `[twin]`, 상태 변수와 입력(겹침 포함), 쌍둥이 동작과 읽기.
  - `src/kind.rs`: `NotInThisStage`와 `stage_stub`을 없앴다. `layer`(종류마다 층)와 `place`(한 범위 안의 순서, 곧 갈래 순서)를 더했다. 둘 다 `pub(crate)`다.
- `Registry::new` 본문. 앞에서부터 보아 앞의 타입과 id가 같은 첫 타입이 있으면 `Err(DuplicateType(id))`다. 아니면 준 순서대로 담는다. `RegistryError::NotInThisStage`를 없앴다. `assemble`의 시그니처와 뜻은 그대로이고 주석만 고쳤다.
- 시험. `tests/skeleton/`을 지우고 동작 시험으로 바꿨다. `tests/kind/`의 이름 표에서 끝 갈래를 빼고 5.2절의 층을 함께 적었다(20개). 새 모듈은 `cases`(시험 도구), `decode`, `diagnostics`, `principles`, `properties`다. `registry`에 `new`의 시험을 더했다. 통합 시험은 모두 99개다.

## 수용 기준별 근거

1. 계약 13절 "구현 꾸러미가 닫는 것"
   - **타입 파일 적재:** `decode::the_std_type_file_decodes_to_the_hand_written_type_without_a_finding`. `decode_type(&tree_supply_v1(), &UnitTable::product()) == Decoded { value: Some(supply_v1()), diagnostics: [] }`.
   - **`DuplicateType`:** `registry::new_refuses_two_types_with_one_id`, `registry::the_refused_id_is_that_of_the_first_type_an_earlier_one_shares`(`[b@1, a@1, b@1, a@1]` → `b@1`. 가장 작은 id를 고르는 변이를 잡는다).
   - **`new`로 지은 두 major가 `Ambiguous`:** `registry::two_majors_given_to_new_make_the_bare_name_ambiguous`(두 순서 모두).
   - **`new`의 그 밖의 시험:** `new_gives_the_registries_of_the_fixtures`, `new_keeps_the_types_in_the_order_given_and_the_unit_table`, `an_empty_list_is_a_registry_that_finds_nothing`, `new_does_not_check_the_types_again`.
   - **진단:** 5.2절의 20종마다 사례가 하나 이상 있다(`tests/diagnostics/`).
     - 사례의 글은 `supply`의 글을 줄 단위로 고친 것이다. 트리는 줄마다 손으로 선언한 `TreeBuilder` 호출로 짓는다(`tests/cases/`).
     - 기대값은 종류, 층, 범위, 순서다. 층은 5.2절 표를 손으로 옮긴 `kind::NAMES`에서, 범위는 글에서 찾은 토큰에서 온다. `Diagnostic ==`로 견주고 `value == None`을 확인한다.
     - 바탕 줄들이 `TEXT_SUPPLY_V1`, `tree_supply_v1()`과 같은지는 `decode::the_lines_of_the_cases_are_the_std_file_and_its_tree`가 본다.

     | 종류 | 시험 |
     |---|---|
     | key-unknown | `a_key_no_table_takes_is_key_unknown_on_the_key` |
     | key-missing | `a_required_key_that_is_absent_is_key_missing_on_its_table`, `the_required_keys_of_the_root_are_key_missing_on_the_whole_file`, `a_reading_without_unit_values_or_field_is_key_missing`, `when_without_otherwise_is_key_missing_of_otherwise` |
     | key-conflict | `keys_that_exclude_each_other_are_key_conflict_on_the_later_key` |
     | value-type | `a_value_of_another_kind_or_form_is_value_type_on_the_value`(12곳) |
     | schema-unknown | `a_format_version_other_than_one_is_schema_unknown` |
     | not-supported-yet | `a_form_outside_the_subset_is_not_supported_yet`(7곳) |
     | dimension-mismatch | `a_poll_period_that_is_no_duration_is_dimension_mismatch` |
     | operand-not-allowed | `a_condition_on_a_role_reading_is_operand_not_allowed` |
     | name-invalid | `a_string_or_key_that_must_be_a_name_and_is_not_is_name_invalid`(7곳) |
     | type-id-invalid | `a_type_that_is_not_name_at_major_is_type_id_invalid` |
     | condition-invalid | `a_string_outside_the_condition_grammar_is_condition_invalid` |
     | effect-unknown | `an_effect_class_the_product_does_not_spell_is_effect_unknown` |
     | origin-unknown | `an_origin_the_product_does_not_spell_is_origin_unknown` |
     | unit-missing | `a_duration_or_literal_without_a_unit_is_unit_missing` |
     | unit-unknown | `a_symbol_the_unit_table_does_not_have_is_unit_unknown` |
     | member-duplicate | `a_name_declared_twice_is_member_duplicate_on_the_later`(5곳) |
     | member-unknown | `a_safe_entry_that_names_no_such_member_is_member_unknown`, `a_safe_condition_on_a_verb_is_member_unknown` |
     | limit-kind-undeclared | `a_limit_outside_the_limit_kinds_is_limit_kind_undeclared` |
     | fresh-unknown | `a_fresh_entry_that_names_no_reading_is_fresh_unknown` |
     | twin-name-unknown | `a_twin_entry_that_names_nothing_declared_is_twin_name_unknown`(7곳), `value_on_a_reading_of_fields_and_another_field_of_a_single_reading_are_twin_name_unknown` |

   - **원칙과 순서**(`tests/principles/`). 시험마다 한 가지를 본다.
     - `group` 아래와 사건 읽기의 나머지는 읽지 않는다.
     - 쌍둥이 키의 진단이 꼬리를 물지 않는다.
     - 이름 참조는 쓴 키로 푼다.
     - 깨진 선언 자리에는 대어 보지 않는다.
     - 키·값 하나에 진단은 하나다.
     - 무리의 첫 키가 남는다(두 방향).
     - 충돌한 키의 값도 읽는다.
     - 순서는 셋이다: 한 범위에서 종류 순서, 한 표에서 키 순서, 파일 전체에서 범위 순서.
     - FB-2 문장.
   - **순서 시험이 실제로 잡는지 확인:** 정렬을 끈 변이를 손으로 한 번 넣어 보았다. `diagnostics`, `principles`, `properties`의 시험 여럿이 실패했다. 그 뒤 원래대로 돌렸고 작업 트리는 깨끗하다.
   - **골격 시험:** `tests/skeleton/`을 동작 시험으로 바꿨고 `tests/kind/`의 이름 표를 고쳤다.
   - **속성 시험**(`tests/properties/`): `every_edit_of_the_std_tree_keeps_the_properties`. proptest이고 `failure_persistence: None`, 512개다.
     - 편집: std 트리에 지우기, 값 바꾸기, 키 바꾸기, 더하기를 무작위로 1~4번 한다.
     - 확인하는 것:
       - panic이 없다.
       - 타입은 진단이 없을 때만 있다.
       - 모든 진단은 `error`이고 데이터가 없다.
       - 종류와 층이 5.2절 표와 같다.
       - 범위가 트리의 범위다.
       - 5.4절 순서를 지킨다.
       - 두 번 돌려도 결과가 같다.
       - 타입이 나오면 3절의 불변식을 지킨다.
     - 같은 확인을 하는 결정적 전수 시험이 넷 있다.
       - 자리 하나씩 지우기.
       - 모든 스칼라를 정수로 바꾸기. 53곳 모두 그 값에 진단이 정확히 하나다: `value-type`이고, `per_channel`만 `not-supported-yet`이다.
       - 모든 표를 문자열로 바꾸기.
       - 모든 문자열 자리에 낱말 44개를 하나씩 넣기. 타입이 100개 이상 나오므로 불변식 검사가 실제로 돈다.
2. **`NotInThisStage`:** `crates/hbs_catalog`에는 이 낱말도 `not-in-this-stage`도 없다(grep으로 확인). gate가 센 12번은 다른 크레이트에 있다.
3. **핵심 gate:** PASS다. `crate` 항목인 `hbs_plan`, `hbs_sim`의 시험도 함께 돌았다(아래 출력).
4. **조건:** `hbs_script::parse_condition`으로 읽는다(`src/forms.rs`의 `condition`). `decode::the_conditions_are_those_the_condition_grammar_reads`는 복호한 `safe.confirm`과 두 `when`이 `parse_condition`의 결과와 같은지 본다. 적재 시험은 값 전체가 `supply_v1()`과 같은지 본다.

## 설계 결정과 이유

계약과 결정 문서가 글자로 정하지 않은 곳에서 내가 정한 것이다. 확인을 부탁한다.

1. **충돌한 키의 값도 읽는다.** 5.1절 원칙 1은 읽지 않는 곳을 둘만 든다: `group` 아래, 사건 읽기의 나머지.
   - 그래서 `key-conflict`인 키의 값도 복호하고, 그 값의 진단을 낸다. 키에 하나, 값에 하나다.
   - 모르는 키의 값은 받을 스키마가 없으니 보지 않는다.
   - 시험: `the_value_of_a_conflicting_key_is_still_read`.
2. **무리의 꼴은 남은 키가 정한다.** `unit`·`values`·`field` 가운데 먼저 쓰인 키가 남는다(4.2절).
   - "field 표가 있는 읽기인가"도 남은 키로 정한다. 이것을 보는 곳은 `safe.confirm`, 쌍둥이의 `value`, `fields`의 키다.
   - 그래서 `unit`이 먼저면 뒤의 `field` 표는 충돌이고, 그 읽기는 자기 이름의 필드 하나만 가진다.
   - 충돌한 키에 기대는 검사를 하지 않는다는 원칙 3을 따른 것이다.
   - 시험: `the_first_written_of_unit_values_and_field_is_kept`, `a_field_table_written_before_unit_is_kept`.
3. **깨진 선언 자리에는 대어 보지 않는다.** 선언하는 자리 자체에 진단이 있으면, 그 이름 집합은 모르는 것으로 두고 그것을 가리키는 참조는 검사하지 않는다(원칙 3).
   - 해당하는 경우:
     - `limit_kinds`가 배열이 아니거나, 문자열이 아닌 원소가 있다.
     - `verb`나 `reading`이 표가 아니다.
     - `twin.state`나 `twin.input`이 표가 아니다.
     - 동작 표나 그 `param`이 표가 아니다.
   - 시험: `nothing_is_held_against_a_broken_place_of_declarations`.
4. **사건 읽기.** `class = "event"`이면 그 값의 `not-supported-yet` 하나만 낸다. 그 표의 빠진 키도 모르는 키도 내지 않는다.
   - 다른 곳에서 그 읽기를 가리키는 이름은 키로 풀린다(원칙 4).
   - 그 읽기의 꼴은 모르는 것으로 두어 필드 이름을 대어 보지 않는다.
   - 시험: `the_rest_of_an_event_reading_is_not_read`.
5. **쌍둥이 키가 아무것도 가리키지 않을 때.**
   - `[twin.verb.x]`가 동작이 아니면(또는 이름이 아니면) `{p}`의 인자를 검사하지 않는다.
   - `[twin.reading.x]`가 읽기가 아니면 `fields`의 키와 `value`를 대어 보지 않는다.
   - 그 동작이나 읽기에 기대지 않는 검사는 한다: `set`의 키를 상태 변수에 대어 보기, `when`의 이름, 식과 리터럴의 꼴.
   - 시험: `a_finding_on_a_twin_key_does_not_trail_into_its_table`.
6. **키 `value`의 `twin-name-unknown`** 은 `value`가 남은 키일 때만 낸다. `value`가 충돌이면 그 키에는 이미 `key-conflict`가 있고, 키 하나에 진단은 하나다.
7. **비어도 되는 것.** 15절 18번이 든 `values`, `field`, `when`만 비면 `value-type`이다. 다음은 비어도 받는다: 쌍둥이의 `fields`, `set`, `state`, `input`, 그리고 `limit_kinds`, `requires_fresh`.
8. **겹침은 올바른 이름끼리만 본다.** 이름 꼴 진단이 있는 키나 원소는 겹침 검사에 들지 않는다. 참조 진단이 겹침보다 먼저다. 그래서 `requires_fresh = ["volts", "volts"]`는 `fresh-unknown` 둘이고 겹침은 없다(`a_key_or_value_has_one_finding_at_most`).
9. **`safe.verb`가 이름이 아니면** `name-invalid` 하나만 내고 `member-unknown`은 내지 않는다. 이름 꼴 규칙이 먼저다.
10. **`per_channel`** 의 TOML 종류가 참거짓이 아니면, 배열과 표를 포함해 무엇이든 `not-supported-yet`이다. 4.2절이 예외로 적은 그대로다.
11. **순서.** 안정 정렬이고, 정렬 키는 (범위 시작, 범위 끝, 종류, `key-missing`의 키 자리)다.
    - 종류의 순서는 `CatalogKind`의 갈래 순서다. 골격 주석이 "갈래 순서가 한 범위 안의 순서"라고 적었고, 5.2절 표의 순서와 같다.
    - 무리의 자리:
      - 읽기의 `unit`·`values`·`field`는 `unit`의 자리다.
      - 쌍둥이 읽기의 `value`·`fields`는 `value`의 자리다.
      - `when`·`otherwise` 짝은 빠진 쪽의 자리다.
12. **문장.** 한국어다. FB-2의 다섯 종류는 쓴 글을 담고, `key-missing`의 문장은 빠진 키 이름을 담는다.
    - 한 표에서 빠진 키가 여럿이면 진단들은 문장만 다르다. `==`는 문장을 견주지 않는다. 그래서 5.4절의 "같은 표 안의 키 순서"는 문장으로만 보인다.
    - `principles::missing_keys_of_one_table_come_in_the_order_of_the_table_of_keys`와 `the_required_keys_of_the_root_are_key_missing_on_the_whole_file`는 문장에 키 이름이 있는지 본다.
    - 문장은 계약이 아니다. 원하지 않으면 그 두 단언만 지우면 된다.
13. **식의 분류.** 상태 변수나 입력의 키 집합을 모르면(깨진 자리) 이름인 식은 낱말로 분류된다. 이때는 진단이 이미 있어서 값은 `None`이다. 인자 집합을 모르면 `{p}`는 검사 없이 `TwinExpr::Param`이다.
14. **해석기 오류의 갈래.** `parse_condition`의 `Err`는 종류 이름이 `ScriptKind::NotSupportedYet.as_str()`와 같으면 `not-supported-yet`, 그 밖은 `condition-invalid`다(4.4절 표). 해석기의 문장은 `condition-invalid` 문장 끝에 덧붙인다.
15. **`Registry::new`** 는 `BTreeSet<&TypeId>`로 겹침을 찾는다. 해시를 쓰지 않으므로 결과가 맵의 순서에 기대지 않는다(9절 보장 6).

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-5\scope.txt base=f2dc4ac9aed4a6861918a97b2b9e7f1be47fc34d; 18 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 109 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 411 files outside legacy/ (411 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 12 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog]; crate entries [hbs_plan, hbs_sim]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 169 file(s) from 11 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 요약: `hbs_catalog` 통합 시험은 99 passed, 0 failed다. `hbs_plan`과 `hbs_sim`은 단위 시험 대상만 돌았고, 각각 시험이 0개였다. 위 출력은 커밋한 상태에서 gate를 다시 돌린 것이다.

## 계약과 다른 점, 남은 것

- 공개 표면은 계약 그대로다. 바뀐 것은 `NotInThisStage` 갈래 둘을 없앤 것뿐이다. `Registry::assemble`의 시그니처와 뜻도 그대로다.
- 범위 밖이라 고치지 않은 것:
  - `crates/hbs_catalog/src/fixtures/registry.rs` 3행의 모듈 주석이 아직 "`Registry::new` has no body in the skeleton"이라고 쓴다. 이제 사실이 아니다. 주석일 뿐이고 표식 낱말은 없다.
  - `docs/interfaces/hbs_catalog.md`에 골격 때의 글이 남아 있다:
    - 2절의 골격 표
    - 2절 표면의 `NotInThisStage` 두 갈래와 "끝 갈래는 골격에만 있다"
    - 5.2절 표의 `not-in-this-stage` 행
    - 앞머리의 "상태" 문장
- 이 꾸러미에서 남은 일은 없다.
- 작업 중에 `packages/S1-C/decisions.md`에 9절이 더해졌다. 읽어 보았고, 이 크레이트에 닿는 것은 없다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 고치지 않았다. 새로 쓴 것은 `std::collections::BTreeSet`뿐이다.

## 리드에게 요청

1. 위 "설계 결정과 이유"의 1~15를 확인해 달라. 계약 글이 직접 정하지 않은 것은 특히 다음 넷이다:
   - 1: 충돌한 키의 값도 읽는다.
   - 2: 무리의 꼴은 남은 키가 정한다.
   - 3: 깨진 선언 자리에는 대어 보지 않는다.
   - 12: 같은 표의 빠진 키 순서를 문장으로 시험한다.
2. `src/fixtures/registry.rs` 3행 주석과 `hbs_catalog.md`의 골격 문장(위 "범위 밖")을 손봐 달라.
