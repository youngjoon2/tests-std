# S2-C2 보고
- rev: 14 | package: S2-C2 | status: done
- branch: pkg/S2-C2m | commit: 33dbc98099686d7d7a17fa9c2f6b6ca79d5c389c | gate: PASS

수정 회차의 보고다(AGENTS 8절). `fix.md`가 받아들인 결함을 고쳤다.
- 단위 에이전트 다섯(catalog, bench, wire, record, files)이 결함을 나눠 맡았다. 닫는 행은 단위 사이를 맞추고, 핵심 gate를 돌리고, 커밋했다.
- 가지 `pkg/S2-C2m`은 main `2aa0684`에 `55512b0`을 병합한 트리 `88f7a6f`다. 이 회차의 커밋은 그 위의 하나다.
- 앞 판의 보고(행 d1~g, `55512b0`)는 조율 저장소의 커밋 `448e4f0`에 있다.

## 변경 요약

### 결함마다 한 일

받아들인 결함은 모두 고쳤고 이의는 없다. F15와 F23은 `fix.md`가 이 회차에서 뺐다. F15는 S2-C3 행 h1이, F23은 S2-N8이 맡는다.

**`hbs_files` (files 단위)**

- **F1 [주요] 고침.** 텍스트 파일의 내용에 대한 오류가 발췌를 싣는다. 싣지 못하는 갈래는 `hbs_files.md`의 새 16.1절이 목록으로 적고 이유를 붙인다.
  - 사슬의 오류
    - `ChainError::Cycle`과 `TooDeep`에 `path`, `range`, `excerpt`를 더했다. `path`와 `range`는 그 `extends` 값이 있는 파일과 범위다.
    - UTF-8이 아닌 사슬 파일은 새 갈래 `ChainError::NotText { path, valid_up_to, excerpt }`다. 부르는 쪽은 조상 파일의 바이트를 갖지 않는다. 그래서 `Toml { error: InvalidUtf8 }`로는 자리를 보일 수 없고, `Toml`의 `error`는 언제나 `Syntax`다.
    - 되풀이를 깊이보다 먼저 본다. 이 차례는 이 회차가 새로 정했다.
    - `ExtendsForm`의 발췌도 `Option<Box<Excerpt>>`로 맞췄다. 이제 발췌 멤버는 모두 이 꼴이다.
  - import와 이미지
    - `ImportRead::NotText`가 `{ path, valid_up_to, excerpt }`를 가진다.
    - `ImageError::Malformed`에 `excerpt`를 더했다. Intel HEX는 글이라 발췌가 있고, ELF는 `None`이다.
  - 발견
    - `DiscoveryProblem::FolderName`을 없앴다. 같은 규칙을 `decode_manifest(트리, Some(폴더 이름))`가 이미 `id` 값의 범위에 `name-mismatch`로 지적한다(`hbs_bench.md` 24절). 그래서 한 잘못이 두 번 보였다.
    - 이제 발견의 문제는 어느 것도 파일 내용에 대한 것이 아니다.
  - 16.1절에는 표가 둘 있다.
    - 첫째 표는 발췌를 싣는 갈래와 그 파일과 자리다.
    - 둘째 표는 싣지 않는 갈래와 그 이유다.
      - `TomlError::InvalidUtf8`은 계약 16의 모양이다. `hbs_cli`가 이 값을 짓고, `hbs_cli`와 `hbs_simhost`가 그 멤버를 빠짐없이 짚는다. `parse_toml`을 부른 쪽은 바이트를 가지고 있다.
      - 나머지 갈래의 이유는 IO, 인자, `PatchError`, 경로의 꼴이다.
      - 마지막 행은 적재의 문제(`PartProblem`, `PlaceProblem`)다. 지금은 "싣지 않음"이고 이 회차의 요청이라고 밝혔다(리드에게 요청 3).
  - 그 밖에 고친 곳
    - 9절 표의 행, 17절, 19절, 22절, 23절
    - 25.1절의 7과 8
    - 27절의 사례 목록
    - 28절의 1·6·8(고침)과 15(새로)
- **F1에 붙은 것(검토의 계약 문제 5) 고침.**
  - `DiscoveryProblem`의 모든 갈래가 `place: hbs_catalog::PackPlace`를 싣는다. `TooMany`의 `place: PathBuf`도 바꿨다.
  - 29.1절의 2는 자리를 그대로 옮기고, 경로로 짐작하지 않는다. 28절 5를 고쳤다.
  - 닫는 행이 이어서 `hbs_catalog::PlaceProblem::FolderName`을 지웠다("닫는 행이 한 일" 1).
- **F33 [주요] 고침.**
  - `find_project`가 새 열거 `FindProjectError { NotAbsolute, ParentSegment, Read { path, detail } }`를 돌려준다. `InputError`에 갈래를 더하지 않은 것은 `hbs_cli`의 빠짐없는 `match`가 깨지기 때문이다.
  - `Path::is_absolute`가 거짓이면 아무것도 보지 않고 `NotAbsolute`를 낸다. 이 확인을 맨 먼저 한다.
  - 이 회차가 더 정한 것: `..` 조각이 든 절대 경로는 `ParentSegment`로 거절한다.
    - 까닭은 상대 경로와 같다. 글대로 걸으면 디스크의 조상이 아닌 폴더를 지나 다른 프로젝트를 돌려준다. 시험에서 실제로 그랬다.
    - 주도 세션의 결정(상대 경로를 거절한다)보다 넓다. 받지 않으면 이 갈래와 그 시험을 빼면 된다(리드에게 요청 2).
  - 폴더 fixture 셋(`product_place`, `example_project`, `demo_project`)은 `CARGO_MANIFEST_DIR/../..` 대신 부모를 두 번 올라가서 짓는다. 그래서 이제 `..`가 없는 절대 경로다.
  - 고친 문서
    - 14.2절, 18절, 25.1절의 4, 26.1절, 26.2절, 28절 16
    - 25.2절: 부르는 쪽은 `..`가 없는 절대 경로를 넘기고, 계약 50의 적재기가 그런 경로를 만든다.
- **F24 [경미] 고침.**
  - 29.1절의 3을 고쳤다.
    - 복호된 매니페스트의 `[[type]]`과 `[[command]]` 파일은 모두 나열된 파일이다.
    - 나열되지 않은 경로에는 `file-not-listed`가 난다. 그 팩은 `Manifest { diagnostics }`이고 매니페스트는 `None`이다.
    - `NotListed` 문장은 지웠다.
  - 29.5절의 S2-N8 사례를 맞췄다: 나열되지 않은 타입 파일, 폴더 이름과 다른 `id`, 자리마다의 발견 문제. 29.6절에 8과 9를 더했다.
  - 갈래 `PartProblem::NotListed`는 catalog 단위가 `parts.rs`와 `hbs_catalog.md` 23.1절에서 지웠다(23.12절 23행).
- **F28 [경미] 고침.** 새 29.7절이 계약 26 가운데 `hbs_files` 몫의 보장 여섯과, 호출자가 가정하면 안 되는 것을 적는다. 29.6절에 10을 더했다. 가정하면 안 되는 것은 아래와 같다.
  - 조각의 팩이 고른 팩이거나 허용된 팩이라는 것.
  - 내용 다이제스트가 고르지 않은 팩까지 덮는다는 것.
    - 덮는 것은 고른 팩의 `pack` 줄과 `pin` 줄뿐이다.
    - 고르지 않은 팩(나열된 파일을 다 읽지 못한 팩 포함), `unmatched_pins`, 상태와 자리는 덮지 않는다.
  - 나열되지 않은 파일에 대한 것.
  - 실행 입력 다이제스트가 이미지, 벤치 파일, 드라이버와 시뮬레이터의 판, 이 PC의 상태를 덮는다는 것.

**`hbs_catalog` (catalog 단위)**

- **F2 [주요] 고침(자료와 문서).**
  - 설계 3장의 검사를 타입 자료에 넣었다.
    - `debugger.type.toml`에 `limit_kinds = ["voltage"]`를 더했다.
    - `[group.target_power.verb.power_on.param.voltage]`(`type = "voltage"`, `limit = "voltage"`)를 더했다.
    - 이제 역할의 `feeds` 레일이 그 종류를 레일의 min과 max에 묶는다.
    - 검사는 기존 경로를 그대로 탄다: 계획의 `limit-unbound`와 `limit-exceeded`, 실행 때 가드의 판단, 정격과의 교집합.
  - 켠 대상 전원이 범위 해제와 실행 끝 안전화에서 내려가지 않는다. 이것을 16.3절의 새 글머리에 이름으로 적었다.
    - 이유: 디버거에는 위치 `leave`가 있어 쌍을 둘 수 없고, 어느 안전 위치도 `power_off`를 보내지 않는다.
    - 검사의 자리와 때: 계약 25의 정적 결합, 계약 29d에서 호출마다 거치는 가드. 시뮬레이션에서는 "시뮬레이션할 수 없음"이다.
    - 남은 자리: 3단계 안전 관문 전(리드에게 요청 4).
  - 같은 내용을 17.2절, 21절(가정하면 안 되는 것, 이 단계에 없는 것), 22절 11행과 23행에 적었다.
- **F10 [경미] 고침(보유를 만든다).**
  - `supply.clear_trip`에 `pair = "output"`, `relay.pulse`에 `pair = "contact"`를 더했다. 16.3절의 규칙대로, 안전 동작이 아닌 쌍 동작이 보유를 만들고 역할의 안전 동작이 그 보유를 놓는다.
  - `safe = "closed"`인 릴레이가 펄스 뒤에 `open`에 남는 경우를 16.3절에 적었다.
  - 쌍둥이에서 진행 중인 `pulse`의 뒤 블록은 다른 동작이 버리지 않는다(`hbs_sim.md` 5.5절). 이것을 21절의 "가정하면 안 되는 것"에 적었다.
  - 그 밖에 17.2절, 23.5절 표의 두 행, 22절 24행을 고쳤다.
- **F3 [주요] 고침.** 고친 곳은 23.2절, 23.4절의 3, 23.12절 19행, 그리고 `parts.rs`와 `pack.rs`의 문서 주석이다.
  - `digest`가 `None`인 조각은 고르지 않고 `packs()`에도 넣지 않는다.
  - 다이제스트를 지어내지 않는다. 그 조각의 `Missing`이나 `Unreadable`이 사정을 말한다.
  - 다른 자리에 같은 id가 있으면 충돌이다. 그래서 고른 팩에는 언제나 다이제스트가 있다(23.9절).
  - `PackEntry::digest`의 타입은 그대로 두었다. `Option`으로 바꾸면 `hbs_files` 시험이 깨진다.
- **F4 [주요] 고침.**
  - `RegistryProblem::TwinNoneOutsideProduct { id, pack, file }`를 더했다. 이 열거는 `#[non_exhaustive]`라 하류가 깨지지 않는다.
  - 23.4절의 6: 복호한 타입이 `twin = None`이고 그 팩의 `places`에 `Product`가 없으면, 그 타입은 레지스트리에 들지 않고 이 문제가 된다.
  - 2단계의 "제품 팩"은 제품 자리(`PackPlace::Product`)에서 찾은 팩이다.
  - 16.11절, 22절 16행, 23.12절 20행을 고쳤다.
- **F21 [경미] 고침.**
  - 23.4절의 차례를 바꿨다. 같은 id로 묶는 일(2)을 코드나 다이제스트 없음으로 조각을 빼는 일(3)보다 먼저 한다.
  - 그래서 한쪽에 코드가 있어도, 두 자리의 내용이 다르면 `PackConflict`이고 어느 쪽도 고르지 않는다. `PackHasCode`는 조각마다 하나다.
  - 23.9절의 보장과 23.12절 18행을 고쳤다.
- **F22 [경미] 고침.**
  - (a) `RegistryProblem::GroupNotDefinedOnce { id, pack, file, lines }`를 더했다.
    - 이름이 맞는 `group` 줄이 없거나 둘 이상이면 명령은 없다.
    - 명령 파일에 `error` 진단이 있으면 명령을 만들지 않는다는 것도 함께 정했다(23.12절 21행).
  - (b) `problems()`의 차례를 번호 목록으로 다시 썼다.
    - id가 없는 조각의 문제는 id 차례로 놓인 팩들의 앞에, 조각의 차례로 둔다.
    - 조각이 없는 `unmatched_pins`의 자리도 정했다.
  - (c) 서로 다르던 두 문장을 하나로 맞췄다.
    - 꼴이 틀린 선언(`key-missing`, `key-unknown`, `value-type`, 십진수가 아닌 `factor`)은 6의 복호가 내는 지적이고, `with_units`에 넘기지 않는다.
    - 꼴이 맞는 선언을 `with_units`가 받지 않으면 문제는 `Unit` 하나뿐이다(23.12절 22행).
- **F5 [주요] 고침.**
  - `tests/search`에 `inside_one_field_the_strength_ranks_before_the_id`를 더했다.
    - 질의는 둘이다: id 필드에 맞는 `pump`와 제목 필드에 맞는 `run`.
    - 두 질의 모두 답이 id 차례의 거꾸로다. 그래서 세기가 id보다 먼저 정렬된다는 것을 잡는다.
  - 잡는 변이: `Prefix` 갈래를 지움, `Segment` 갈래를 지움, 세기의 차례를 바꿈, `.`이나 `_` 가운데 하나를 구분자로 보지 않음.
  - 변이 하나를 실제로 돌렸다. `Segment` 갈래를 지우면 이 시험은 실패하고, 기존의 표 시험은 통과했다.
- **F26 [경미] 고침.**
  - `tests/commands`의 `an_effect_by_safe_side_with_one_class_on_both_sides_is_declared_once`.
    - 잡는 변이: 같은 등급을 하나로 줄이는 갈래를 지움. 실제로 돌려 확인했다.
  - 크레이트 안의 시험 `a_name_pinned_to_a_major_no_type_has_is_missing`. 고정한 major의 타입이 없을 때의 `lookup`과 `command`를 본다.
    - 잡는 변이: 고정을 무시함. 실제로 돌려 확인했다.
    - 그런 레지스트리를 짓는 공개 길은 S2-N6의 `build`뿐이라 크레이트 안에 두었다(23.10절).
    - 닫는 행이 이 시험을 `src/fixtures/registry.rs`로 옮겼다("닫는 행이 한 일" 2).
- **F11 [경미] 고침.** `tests/std_files`의 `check_twin`을 다시 썼다.
  - 파일에서 꺼내 fixture와 견주는 것
    - 상태와 입력의 처음 값
    - `set`, `put`, `emit`, `later`의 식
    - 읽기의 `value`, `fields`, `when`, `otherwise`
    - 정격의 `min`과 `max`
    - 규칙의 조건과 효과
  - 견주는 법
    - fixture 값을 16.6절의 글로 옮겨 글자 그대로 견준다.
    - 조건은 `parse_condition`으로 읽어서 fixture와 견준다.
  - `check_type_file`을 거쳐 데모 타입에도 돈다. 데모 파일은 바꾸지 않았다.
  - 잡는 변이
    - `ocp`를 50 A로 바꿈
    - `"memory[{addr}] & {mask}"`를 `"memory[{addr}]"`로 바꿈
    - 데모의 `0 rpm`, `stopped`, `5000 rpm`을 바꿈
- **F12 [경미] 고침(문서).**
  - 16.1절의 `Param::filter`와 `Reading::params`: 파생 사건의 인자는 추출기의 입력이고 필터가 아니다.
  - 16.4절: `number`의 입력은 `pattern`(text)과 `unit`(unit)이다. 입력을 견주는 규칙은 두지 않았다.
  - 21절과 22절 22행도 고쳤다.
- **F13 [경미] 고침.**
  - 16.12절을 파일마다 실제 이유를 적은 표로 고쳤다. 예를 들어 `raw`에는 그룹이 없고, 이유는 `safe`/`twin = "none"`, `bytes`, `output`이다.
  - 첫 글머리에 `key-missing`, `twin-name-unknown`, 식의 `value-type`을 더했다.
  - 새 시험 `tests/std_stage_one`
    - 여섯 파일을 줄마다 `TreeBuilder`로 지어 트리를 만들고, 1단계 `decode_type`에 넣는다.
    - `value == None`인 것과 지적의 목록(종류, 범위가 덮는 글)을 차례대로 고정한다.
    - 잡는 변이: 1단계 복호기가 한 파일에 일부만 담긴 값을 내거나, 지적을 바꿈.
  - 20절에 S2-N6의 시험이 이 시험을 대신한다고 적었다.
- **F25 [경미] 고침.**
  - `units_demo()`와 `registry_two_dimensions()`는 `with_units`가 문제를 내면 그 문제를 이름으로 든 `panic!`으로 멈춘다.
  - 모듈 글(`fixtures/mod.rs`)이 `with_units`를 부르는 fixture를 모두 든다.
  - 시험
    - 새 시험 `demo_pack::the_demo_unit_table_is_the_product_table_with_rpm_appended`: 단위 표, 레지스트리의 표, `units_of`, 타입의 단위를 본다.
    - `pack_fixtures::the_two_dimension_parts_and_their_registry_agree`에 표의 견줌을 더했다.
  - 23.10절의 낡은 글도 고쳤다.
- **F27 [경미] 고침(문서).** 23.12절 16행에 `group_command`의 `&Node`와 `Result`를, 17행에 `units_of(&Dimension)`을 적었다.

**`hbs_bench` (bench 단위)**

- **F7 [경미] 고침(문서).** "점으로 한정한 이름"의 두 뜻을 두 말로 나눴다. 정의는 `hbs_bench.md` 2절의 새 항목에 한 번만 둔다.
  - **타입 이름 꼴**: `TypeName::new`가 받는 글이고, 맨 이름도 받는다.
  - **점으로 한정한 이름**: 점이 든 이름만 뜻한다.
  - 자리마다 이렇게 적었다.
    - 타입 이름 꼴: 4절의 역할 `type`, 23절의 `[pack]`·`[type]` 키, 24절의 매니페스트 `id`. 그래서 `supply = 1`, `id = "std"`, `id = "demo"`, `demo = "=0.1.0"`이 받아들여진다.
    - 점으로 한정한 이름: 19절의 벤치 `driver`, 24절의 `[[driver]]` `id`. 근거는 부록 B의 "a dotted driver id"다.
  - id 규칙 글머리에 "드라이버 id는 std에서도 점으로 한정한 이름이다"를 더했다. 부록 B OD-D-13의 std 예외는 "bare type names"뿐이다. 29절 17행도 두었다.
  - `src/kind.rs`의 `NameInvalid` 주석도 맞췄다.
- **F8 [경미] 고침(시험).** 새 시험은 `dut_values::a_limits_entry_comes_before_feeds_also_when_its_limit_is_missing`이다.
  - 손으로 만든 역할 하나가 `feeds = vbat`이고, `limits`에 `voltage → lim`과 `current → no_such_limit`를 가진다.
  - 기대: `voltage`는 `Bound(origin "limit.lim.max")`, `current`는 `Unbound`다.
  - 대조: 같은 역할에서 `limits`를 비우면 `feeds`가 두 종류를 모두 묶는다. 그래서 위의 답이 `limits` 항목에서 왔다는 것이 드러난다.
  - 변이 둘을 실제로 돌렸고, 둘 다 이 시험 하나만 실패했다.
    - `feeds`를 먼저 봄
    - 없는 한계에 묶인 항목이 `feeds`로 넘어감
- **F9 [경미] 고침(계약 표면에 종류 하나를 더함).**
  - `BenchKind::ChainEmpty`(`chain-empty`)를 더했다. 심각도는 error, 층은 structure다.
  - 17절: 빈 사슬 `resolve_profile(&[])`은 값이 없고 `chain-empty` 하나(범위 `0..0`)를 낸다. 앞 판의 "값도 진단도 없다"는 지웠다.
  - 15.1절과 25절이 `resolve_profile`의 골격 진단 범위를 똑같이 `0..0`으로 적는다. 이 함수는 트리를 받지 않는다.
  - 26.1절 1에 "값이 없는 답에는 언제나 오류 지적이 있다"와, 범위 `0..0`의 예외를 더했다.
  - 수를 고쳤다: 15.2절의 갈래 22 → 23, 27.3절의 종류 38 → 39, 29절 13행 22 → 23.
  - 28절의 S2-N7 몫에 `chain-empty` 사례를 넣고, 29절에 18행을 두었다.
  - `tests/kind`의 표를 39개로 늘렸다. 이 시험은 철자와 빠짐을 잡는다.
  - 골격은 그대로다. `resolve_profile(&[])`는 지금도 `not-in-this-stage`(범위 `0..0`)이고, 동작은 S2-N7이 채운다.
  - `src/layer.rs`의 문서 주석을 맞췄다.
- **F17 [경미] 고침(시험).** 새 시험은 `ecu_a_model::the_model_puts_the_identity_value_at_the_address_identify_reads`이다.
  - 주소와 비교 값을 `dut_ecu_a().identify`에서 꺼낸다. 그 범위가 `ecu_a.dut.toml`의 `check` 글과 같은지도 본다.
  - `sim_ecu_a()`에서 그 역할의 `memory` 표와, 그 주소에 쓰는 `put`이 정확히 하나여야 한다. 그 규칙은 조건이 없고, 지연이 0이고, 쓰는 값이 비교 값과 같아야 한다.
  - 옛 시험 `the_rules_hold_what_the_scenarios_need`에서 `key = "0x1FFF0000"`을 글자로 찾던 부분은 뺐다. 5.3절의 "계약 행의 시험" 글도 맞췄다.
  - 변이 둘을 실제로 돌렸고, 둘 다 새 시험이 실패했다.
    - fixture의 `addr`만 `0x1FFF0004`로 바꿈(파일과 어긋남)
    - 모델의 `M3` 열쇠만 `0x1FFF0004`로 바꿈(주소와 어긋남)

**`hbs_wire`, `hbs_run_store`, `hbs_simhost` (wire 단위)**

- **F6 [주요] 고침.**
  - `arg_from_wire`의 `NotOfType.raw`가 이제 넓힘 전과 같은 글이다. 인자의 JSON 문자열을 풀어서 이 크레이트의 이스케이프(`json::escaped`)로 다시 쓴다. 그래서 `"\u0031x"`와 `"1x"`는 둘 다 `"1x"`를 준다.
  - JSON 문자열이 아닌 값은 프로세스 안에서 지은 것뿐이고, 지닌 글 그대로 낸다. 읽기는 그런 값을 거절한다.
  - 다시 쓴 글은 오류가 날 때만 짓는다(`standard_spelling`). 오류가 없는 인자에는 드는 비용이 없다.
  - 고친 문서: `hbs_wire.md` 4절의 "받은 인자" 항목, 17.5절, 16절 34행.
  - 17.5절에는 남는 W-1 예외 하나를 이름으로 적었다(리드에게 요청 2).
    - 읽은 `Invoke`를 다시 쓰면(`encode(decode(x))`) 이제 받은 바이트가 그대로 나온다. F20이 기대하는 성질이다.
    - 그래서 표준이 아닌 이스케이프가 든 입력에서만 넓힘 전과 다른 바이트가 된다.
    - 제품의 길에는 받은 `Invoke`를 다시 쓰는 곳이 없다. `hbs_cli`의 `Invoke::decode`는 `#[cfg(test)]` 안에만 있다.
- **F20 [경미] 고침.**
  - `bundle_b::an_argument_value_is_a_json_string_in_this_version`의 입력을 `"\u0032\/\u00e9\u001F"`로 바꿨다. 이 크레이트의 쓰기가 결코 내지 않는 이스케이프가 든 글이다.
  - 시험은 받은 글이 그대로 남는지, 다시 쓰면 요청 바이트 그대로인지 본다.
- **F19 [경미] 고침.** 규칙: 머리 줄과 그 앞의 줄은 제품 표로, 그 뒤의 줄은 첫 머리의 표로 쓰고 읽는다.
  - 새 크레이트 내부 타입 `LineUnits`(`hbs_run_store/src/units.rs`)가 이 규칙을 한 곳에 둔다. `RunStore::append`와 `read_run`이 둘 다 이것을 쓴다.
  - `append`는 줄이 디스크에 쓰인 뒤에만 `passed(body)`를 부른다. 그래서 거절된 머리는 표를 정하지 않는다.
  - 고친 문서: `hbs_run_store.md` 13절 13행, `hbs_wire.md` 16절 30행.
  - 이 판에서는 머리 줄을 어느 표로 쓰든 바이트가 같다. 그래서 차이가 공개 표면에 드러나지 않고, 크레이트 안의 단위 시험이 규칙을 잡는다.
- **F32 [주요] 고침(계약 글과 골격).**
  - 꼴: `ratings` = `{"items":[{"kind":..,"min"?:{value,unit},"max":{value,unit}}]}`. 정격이 없으면 `{}`다.
  - 원소를 배열 `ratings` 자체가 아니라 객체의 멤버 `items`에 둔 이유
    - `ratings`가 객체라는 것은 1단계에 동결되었다(`hbs_wire.md` 14절, `tests/shapes`의 `is_object`).
    - 동결 대화록과 1단계 시뮬레이터가 `"ratings":{}`를 쓴다.
  - 주도 세션의 결정(요소 꼴, 고정 필드 이름)은 지켰다. 이름 `items`는 이 회차가 골랐다(리드에게 요청 2).
  - 함께 정한 규칙(17.3절, 16절 26행)
    - 빈 `items`는 `WrongType { field: "items" }`다.
    - 같은 `kind`의 원소가 둘이면 읽을 때 `DuplicateKey { key: kind }`, 쓸 때 `Unencodable`이다.
    - 그 밖의 오류마다 `field`를 적었다.
    - 양은 장비 쪽 문법(`Decimal::parse`)으로 읽는다.
    - `ratings_to_wire(&[])`는 `{}`다. 그래서 1단계 세션의 바이트가 그대로다.
  - 시그니처를 바꿨다: `ratings_from_wire`가 `Result<Received<Vec<Rating>>, WireError>`를 돌려준다.
    - 모르는 멤버를 버리지 않고(5절) `ratings` 객체 안의 경로(`items.0.extra`)로 적는다.
    - 그래서 `variants.lines`의 1단계 예 `{"voltage":{..}}`는 "정격 없음, 모르는 멤버 `voltage`"로 읽힌다.
  - 두 함수는 여전히 골격(`NotInThisStage`)이고 본문은 S2-N12가 채운다.
  - 고친 곳: `device.rs`의 문서 주석과 시그니처, `hbs_wire.md` 2절의 시그니처 줄, 17.3절 전체, 16절 26행. 골격 시험은 새 꼴, `{}`, 1단계 예를 입력으로 쓴다.

**`hbs_record`, `hbs_sim`, 시나리오와 데모 (record 단위)**

- **F14 [경미] 고침.**
  - `later_forms`의 사례에 `leave` 줄을 더했다. 범위는 `test`, flow는 `ran_to_end`, 이유는 없고, 경로에 뒤 마디가 있다(`[file, test:1, step:1|call:14|iter:2]`).
  - 검토가 든 변이를 실제로 돌렸다. `fold.rs` `Leave` 갈래의 `|| later_path(&leave.step)`를 지우는 변이다.
  - 결과: `leave at Step(1)`이 `Misplaced { n: 2 }`를 받아 실패했다. 기대는 `NotInThisStage { n: 2 }`다.
- **F16 [경미] 고침.** `hbs_record.md`의 4.2절과 14절을 고쳤다.
  - `enter` 행
    - `iter.index`는 1부터 센다.
    - `count`는 회차가 시작할 때 수를 알 때만 있다.
    - `vars`의 차례를 적었다.
  - `let` 행
    - `name`에는 `$`가 없다.
    - `reading`은 `<role>.<reading>`이다. `LetEvent`의 `role`과 `reading`을 점 하나로 잇는다. `read`, `subscribe`, `resource`와 같은 철자다.
    - `evidence`는 [ns | null, ns]이고, `clock`은 `evidence`가 있을 때만 있다.
  - 14절에 34행을 두었다. 근거는 부록 C 3.3.1, `IterInfo::index`의 주석, 설계 6.8절의 `37/1000`이다.
- **F18 [경미] 고침.**
  - `twin_forms`의 값 타입 목록에 `ValueType::Role(type_name("supply"))`를 더했다.
  - 잡는 변이: `is_stage_one_type`에 `Role`을 더함. 그러면 `later_params`가 거짓이 되어 세계가 지어지고, `refused`가 `NotInThisStage`가 아니게 되어 이 사례가 실패한다.
  - 변이는 실제로 돌리지 않았다. `hbs_sim/src`가 이 단위의 경로가 아니었다.
- **F29 [경미] 고침.** `hbs_record.md` 16.2절을 고쳤다.
  - 파일 준비 행: `M7`의 `0x700`은 시각 0에 나지만, 구독이 없어 전해지지 않는다(B5). `M8`은 100 ms 대기에 든다.
  - `ign.close` 행
    - 파일 준비, `let idle`, 이 줄 사이에 `sim.advance`가 없다. 그래서 구독은 시각 0에 선다.
    - 구독에 거르개가 없어 `M8`의 `0x123`이 100 ms에 전해진다. `sim.advance`가 100 ms에서 멈추고(V3), 기록에 `event` 줄이 남는다.
    - 그 항목은 판정 구간 앞이고 `id=0x7FF`에도 맞지 않아 판정을 바꾸지 않는다.
  - `never` 행: "프레임이 없으므로"를 "판정 구간에 `id=0x7FF`인 프레임이 없으므로"로 고쳤다.
- **F30 [경미] 고침(첫째 길: 시나리오가 경고 없이 지난다).**
  - `fixtures/s2/demo/tests/fan.hbt` 15행을 `expect cooler.speed in 1100 rpm .. 1300 rpm for 200 ms`로 바꿨다.
  - 파일은 617바이트, 26줄이고 sha256은 `d7ca76f95b9019311c44f92d360df475aa637dd4958530627b3f0a85329b060a`다. `sha256sum`과 `Get-FileHash`가 같은 값을 냈다.
  - 이 값에 맞춘 곳: `demo.txt`, `digest_demo_fan()`, `script_demo_fan()`(hold `200 ms`), `s2_scenarios`의 `FILES`.
  - `demo-pack.md`
    - 1절: 근거 행을 더했다.
    - 2절: 파일 표의 바이트와 다이제스트를 고쳤다.
    - 3.7절: 경과를 고쳤다(`for 200 ms`가 통과, L2). 기대 진단이 없다고 적었다. 견준 경고는 둘이다.
      - `needs-hold`: 이 줄이 피한다.
      - `window-from-send`: 해당하지 않는다. `call` 줄의 창은 call이 끝난 순간부터 열린다(설계 6.5절).
    - 8절과 9절(S2-N9a/b 행)을 맞췄다.
    - 11절에 10행을 두었다.
  - 이 트리의 `parse`(S2-N4a)를 잠시 둔 시험으로 확인했다. `parse(&document_demo_fan()) == script_demo_fan()`이 성립하고, `format`은 패치를 내지 않았다. 그 시험은 지웠다.
  - 새 시험 `s2_scenarios::every_window_expect_of_the_demo_that_compares_a_level_by_range_or_order_holds`
    - 잡는 변이: `fan.hbt`와 fixture에서 `for 200 ms`를 뺌.
    - 그런 줄이 정확히 하나인 것도 확인한다. 그래서 맞는 줄이 하나도 없어 그냥 통과하는 일은 없다.

**보고**

- **F31 [경미] 고침(이 보고).** 앞 판의 행 g 보고를 바로잡는다.
  - 행 g는 1단계 시험 파일 둘을 고쳤다. 두 파일의 기존 기대값은 그대로다.
    - `crates/hbs_files/tests/fixture_files/mod.rs`(S1-C에서 생김): 가져오기를 다시 쓰고, 시험 `the_scenario_texts_have_the_digests_of_scenarios_txt`를 더했다.
    - `crates/hbs_files/tests/support/mod.rs`(S1-7에서 생김): `DigestBlock`과 `digest_blocks`를 더했다.
  - 앞 판의 "g: 2부의 시험 파일과 시험 뿌리만 고쳤다"는 틀렸다. 행 g가 고친 시험 파일은 2부의 시험 파일, 시험 뿌리, 그리고 위의 둘이다.
  - 같은 줄의 "(16.9절)"은 "(16.3절)"이다. `std_types`의 쌍 목록에 `demo.fan.running`이 더해진 규칙은 `hbs_catalog.md` 16.3절이다.
  - 이 회차가 고친 1단계·1부 시험 파일은 "수용 기준별 근거" 2에 있다.

### 닫는 행이 한 일

1. **`PlaceProblem::FolderName`을 지웠다.** files 단위가 요청한 것이고, F1에서 바로 따라 나온다.
   - F1이 발견의 `DiscoveryProblem::FolderName`을 없앴다. 그래서 그것을 옮기던 `hbs_catalog::PlaceProblem::FolderName`에 닿는 입력이 없다. 쓰지 않는 코드는 남기지 않는다(AGENTS 10).
   - 고친 곳: `crates/hbs_catalog/src/parts.rs`, `hbs_catalog.md` 23.1절의 표면. 23.12절에는 24행을 더했다.
   - 이 갈래를 짚는 시험은 없었다.
2. **gate의 layers 실패를 고쳤다.**
   - 첫 gate가 `[gate] FAIL [layers]: 3 layer violation(s)`로 멈췄다.
     - 원인: catalog 단위의 크레이트 안 시험(F26)이 `src/registry.rs`의 `#[cfg(all(test, feature = "fixtures"))]` 모듈에서 fixture를 불렀다(`hbs_schema::fixtures::{type_name, type_id}`, `crate::fixtures::supply_v1`).
     - fixture 경로 규칙(`tools/README.md`, S1-C 계획 C-2)은 `tests/`와 `src/fixtures/` 밖에서 fixture를 부르지 못하게 한다. `#[cfg(test)]` 모듈도 마찬가지다.
   - 그 시험을 `crates/hbs_catalog/src/fixtures/registry.rs`의 `#[cfg(test)] mod tests`로 옮겼다.
     - 본문과 단언은 같다.
     - `Registry::made` 대신 `Registry::assemble_with`(`pub(crate)`, 기능 `fixtures`)를 부른다. 이 함수는 `made`를 부르는 것이 전부다.
     - 같은 꼴의 선례가 `hbs_text/src/fixtures/mod.rs`의 `#[cfg(test)]` 모듈이다.
   - `hbs_catalog.md` 23.10절에 적힌 시험의 자리를 고쳤다.
   - 그 뒤 `test -p hbs_catalog --lib`로 단위 시험 3개가 통과하는 것을 보았다. 옮긴 시험도 그 가운데 하나다.
3. **단위 사이의 값을 확인했다.**
   - 옛 다이제스트 값은 crates, docs, fixtures, tools 어디에도 남지 않았다. 찾아본 값은 이렇다.
     - `b79a299c…`
     - 옛 supply·relay·debugger의 값
     - 옛 `registry std`·`registry example`·`registry demo`의 값
     - 옛 `fan.hbt`의 값
   - record 단위가 남은 일로 적은 `hbs_files.md`의 옛 `pack std 0.2.0` 값은 files 단위가 이미 고쳐 두었다.
   - `PartProblem::NotListed`(F24)는 catalog 단위가 이미 지웠다.
   - 바뀐 경로 56개가 모두 이 회차의 단위 경로 안이다.
4. `.\tools\cargo.ps1 fmt --all`을 돌리고 핵심 gate를 다시 돌렸다. 통과한 트리를 그대로 커밋했다.

### 단위마다 고친 파일

- catalog
  - `crates/hbs_catalog/src/`: `registry.rs`(변형 둘, 문서 주석), `parts.rs`, `pack.rs`, `fixtures/std_pack.rs`, `fixtures/registry.rs`(옮긴 시험 포함), `fixtures/demo.rs`, `fixtures/mod.rs`
  - `crates/hbs_catalog/tests/`: `commands`, `search`, `std_files`, `std_types`, `pack_fixtures`, `demo_pack`, `hbs_catalog.rs`, 새 `std_stage_one/mod.rs`
  - `docs/interfaces/hbs_catalog.md`
  - `fixtures/s2/packs/std/types/{debugger,supply,relay}.type.toml`
  - `fixtures/s2/digests/std.txt`, `fixtures/s2/digests/registry.txt`
- bench
  - `crates/hbs_bench/src/{kind,layer}.rs`
  - `crates/hbs_bench/tests/{dut_values,ecu_a_model,kind}/mod.rs`
  - `docs/interfaces/hbs_bench.md`
  - fixture 파일, `example.txt`, `model.txt`는 바꾸지 않았다.
- wire
  - `crates/hbs_wire/src/device.rs`, `crates/hbs_wire/tests/{values,bundle_b}/mod.rs`
  - `crates/hbs_run_store/src/{lib,store,read}.rs`, 새 `crates/hbs_run_store/src/units.rs`, `crates/hbs_run_store/tests/append/mod.rs`
  - `crates/hbs_simhost/tests/session/mod.rs`
  - `docs/interfaces/hbs_wire.md`, `docs/interfaces/hbs_run_store.md`
  - `tools/policy/wire-fields.txt`는 바꿀 것이 없어 그대로 두었다.
- record
  - `crates/hbs_record/tests/later_forms/mod.rs`, `crates/hbs_sim/tests/twin_forms/mod.rs`
  - `crates/hbs_script/src/fixtures/scenarios.rs`, `crates/hbs_script/tests/s2_scenarios/mod.rs`
  - `docs/interfaces/hbs_record.md`, `docs/interfaces/demo-pack.md`
  - `fixtures/s2/demo/tests/fan.hbt`, `fixtures/s2/digests/demo.txt`
  - `hbs_record/src`는 변이를 확인한 뒤 원래대로 되돌렸다.
- files
  - `crates/hbs_files/src/{project,lib,discover,chain,import,image}.rs`, `crates/hbs_files/src/fixtures/mod.rs`
  - `crates/hbs_files/tests/{project_root,surface}/mod.rs`
  - `docs/interfaces/hbs_files.md`

### 새 다이제스트

catalog 단위와 record 단위가 `sha256sum`과 `Get-FileHash`로 따로 계산했고 두 값이 같았다.

| 대상 | 바이트 / 줄 | sha256 |
|---|---|---|
| `supply.type.toml` | 3217 / 143 | `a77b8fb48b1ce8d19192f882ed3c31e173c2c966b6bc367b5921f9559f1cf2cb` |
| `relay.type.toml` | 1125 / 55 | `eed369b81a8d1b210115a3fb7a1178d867195c8fa9fb177c58d3a37314c8d8be` |
| `debugger.type.toml` | 4546 / 235 | `df6e19d455d31c7d97eca71a1fab67a3c6047122aa6101749823fc157257be39` |
| `demo/tests/fan.hbt` | 617 / 26 | `d7ca76f95b9019311c44f92d360df475aa637dd4958530627b3f0a85329b060a` |
| pack std 0.2.0 | | `ea365120c656856725df311142fe88e140181551079584df8320e89812ead294` |
| registry std | | `028b2492600fe1cac24321b8c95c79460d9647b94443ef8e5760467aa815d2b8` |
| registry example | | `51d3afd5c75f0627eab0a5a77e2b3cf2a48b6e77db2db7be55fad166e677bac0` |
| registry demo | | `9a02470552add0c348cccb95414720a352337b9ffa19d93b7e5c2a87d25e7e05` |

이 값들을 쓰는 다른 곳도 맞췄다: `hbs_files.md` 29.4절의 표, `demo-pack.md` 4절, `demo.txt`의 `registry demo` 블록.

## 수용 기준별 근거

1. **골격, fixture, 진짜 함수의 시험, 자료 파일의 시험, `NotInThisStage`의 자리, 핵심 gate**
   - 핵심 gate가 이 커밋의 트리에서 통과했다(아래 "gate 출력"). 범위 파일의 `crate` 줄 열셋이 빌드, clippy, 시험을 거쳤고, 모든 시험이 통과했다(실패 0, 무시 0).
   - 검토가 든 진짜 본문 시험의 빈 곳을 모두 채웠다. 새 시험과 각 시험이 잡는 변이는 아래 표에 있다.
   - 자료 파일의 시험
     - std 파일이 바뀌어 `std.txt`, `registry.txt`, `demo.txt`가 바뀌었다.
     - 원래의 시험이 새 값을 본다: `hbs_catalog/tests/std_files`, `pack_fixtures`, `demo_pack`, `hbs_files/tests/std_pack_files`, `registry_digests`, `demo_files`.
     - 쌍둥이 값의 견줌이 더해졌다(F11).
   - `NotInThisStage`: 이 회차는 골격을 더하지 않았다.
     - `ratings_*`는 여전히 골격이다(S2-N12).
     - `resolve_profile`도 여전히 골격이다(S2-N7). 새 `chain-empty`는 S2-N7 뒤의 답이다.
     - `PlaceProblem::NotInThisStage`는 남는다(F23, S2-N8).
2. **1단계와 1부의 시험.** 이 회차가 고친 1단계·1부 시험 파일(`f216108`에 있던 파일)은 여섯이다. 모두 시험을 더했거나, 표면에 더한 것을 표에 넣었다. 기존 시험의 기대값은 바꾸지 않았다.
   - `hbs_bench/tests/kind/mod.rs`: 종류 표를 38에서 39로 늘렸다(F9의 `chain-empty`). 기존 행은 그대로다.
   - `hbs_catalog/tests/hbs_catalog.rs`: 모듈 목록과 머리 글(F13의 `std_stage_one`).
   - `hbs_files/tests/surface/mod.rs`: 새 시험 `the_content_errors_carry_their_place_and_excerpt`(F1).
   - `hbs_run_store/tests/append/mod.rs`: 새 시험 하나와 가져오기(F19).
   - `hbs_simhost/tests/session/mod.rs`: 새 시험 하나(F6).
   - `hbs_wire/tests/values/mod.rs`: 새 시험 하나와 가져오기(F6).
   - W-1: F6으로 1단계 입력에 대한 `rejected`의 `detail` 바이트가 넓힘 전과 같아졌다. 남는 예외 하나(`encode(decode(x))`)는 17.5절에 적었다(리드에게 요청 2).
   - 앞 판에서 행 g가 고친 1단계 시험 파일 둘은 위의 F31에 있다.
3. **std 팩과 데모 팩.** 다섯 타입과 `raw`, 그리고 쌍둥이는 그대로다.
   - 자료가 바뀐 곳은 둘이다.
     - F2: debugger의 `limit_kinds`와 `power_on`의 인자 `voltage`
     - F10: `clear_trip`과 `pulse`의 쌍
   - `std_types`의 쌍 규칙 시험은 쌍 밖의 energize 동작이 `debugger.power_on` 하나뿐인 것을 본다.
   - 데모 팩에서는 `fan.hbt`의 한 줄만 바뀌었다(F30).
4. **설명 문서.** 이 회차가 고친 문서는 일곱이다: `hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_record.md`, `hbs_wire.md`, `hbs_run_store.md`, `demo-pack.md`. `hbs_sim.md`는 바꾸지 않았다.
   - 결함마다 고친 절은 위에 적었다.
   - 새로 정한 것은 각 문서의 "계획의 글자보다 더 정한 것" 표에 행으로 올렸다.
     - `hbs_catalog.md` 22절 22~24행, 23.12절 16~24행
     - `hbs_bench.md` 29절 17, 18행
     - `hbs_wire.md` 16절 26, 30, 34행
     - `hbs_run_store.md` 13절 13행
     - `hbs_record.md` 14절 34행
     - `demo-pack.md` 11절 10행
     - `hbs_files.md` 28절 15·16, 29.6절 8~10
5. **범위.** gate의 paths 단계가 base 이후 바뀐 경로 231개를 모두 범위 안으로 확인했다. 이 커밋의 56개 경로도 그 안에 있다. 이 회차는 보호 경로를 고치지 않았다.

**새 시험과 잡는 변이**

| 시험 | 결함 | 잡는 변이 | 실제로 돌림 |
|---|---|---|---|
| `hbs_catalog` `search::inside_one_field_the_strength_ranks_before_the_id` | F5 | `Prefix`나 `Segment` 갈래를 지움, 세기의 차례를 바꿈, 구분자 하나를 놓침 | `Segment` 삭제 하나 |
| `hbs_catalog` `commands::an_effect_by_safe_side_with_one_class_on_both_sides_is_declared_once` | F26 | 같은 등급을 하나로 줄이는 갈래를 지움 | 예 |
| `hbs_catalog` `fixtures::registry::tests::a_name_pinned_to_a_major_no_type_has_is_missing` | F26 | `lookup`과 `command`가 고정을 무시함 | 예 |
| `hbs_catalog` `std_files`의 `check_twin` | F11 | 쌍둥이의 처음 값, 식, 읽기 값, 정격, 규칙 조건이 파일과 fixture 사이에서 어긋남 | 아니오(공유 fixture라서). 단언을 읽어 확인 |
| `hbs_catalog` `std_stage_one` | F13 | 1단계 복호기가 std 파일 하나에 일부만 담긴 값을 내거나 지적이 바뀜 | 아니오 |
| `hbs_catalog` `demo_pack::the_demo_unit_table_is_the_product_table_with_rpm_appended`, `pack_fixtures::the_two_dimension_parts_and_their_registry_agree` | F25 | 데모 표나 두 차원 표에서 팩 단위가 빠짐 | 아니오 |
| `hbs_bench` `dut_values::a_limits_entry_comes_before_feeds_also_when_its_limit_is_missing` | F8 | `feeds`를 먼저 봄. 없는 한계의 항목이 `feeds`로 넘어감 | 예, 둘 다 |
| `hbs_bench` `kind`(39개) | F9 | `chain-empty`의 철자가 틀리거나 빠짐 | 아니오 |
| `hbs_bench` `ecu_a_model::the_model_puts_the_identity_value_at_the_address_identify_reads` | F17 | 프로필의 주소나 모델의 `put` 열쇠 가운데 한쪽만 바뀜 | 예, 둘 다 |
| `hbs_wire` `values::the_raw_text_of_a_received_argument_has_the_standard_escapes_not_the_received_ones` | F6 | `raw`가 받은 글 그대로가 됨 | 예 |
| `hbs_simhost` `session::a_refused_argument_gets_the_same_answer_whatever_escapes_it_came_with` | F6 | 같은 변이. 프로세스 수준에서 `detail`이 `"\u0074welve"`와 `"twelve"`로 갈림 | 예 |
| `hbs_wire` `bundle_b::an_argument_value_is_a_json_string_in_this_version`(입력을 바꿈) | F20 | `ArgValue::read`가 받은 글을 풀어 다시 이스케이프함 | 예 |
| `hbs_wire` `bundle_b::the_data_and_ratings_conversions_are_not_in_this_stage`(입력을 바꿈) | F32 | 골격이 새 꼴이나 `{}`에 답을 냄 | 아니오 |
| `hbs_run_store` `append::a_refused_header_gives_no_unit_table_to_the_lines_after_it` | F19 | 머리의 표를 그 줄이 디스크에 쓰이기 전에 잡음 | 예 |
| `hbs_run_store` `units::tests::the_first_header_gives_the_table_of_the_lines_after_it_not_its_own_line` | F19 | 머리 줄이 자기 표를 가짐, 둘째 머리가 표를 바꿈, 머리 앞의 줄이 표를 바꿈 | 아니오 |
| `hbs_record` `later_forms`의 `leave` 사례 셋 | F14 | `Leave` 갈래에서 `later_path`를 뺌 | 예 |
| `hbs_sim` `twin_forms`의 `Role` | F18 | `is_stage_one_type`에 `Role`을 더함 | 아니오(그 단위의 경로 밖). 코드로 확인 |
| `hbs_script` `s2_scenarios::every_window_expect_of_the_demo_that_compares_a_level_by_range_or_order_holds` | F30 | 데모의 창 안에서 레벨을 범위로 보는 `expect`에 `for`가 빠짐 | 아니오 |
| `hbs_files` `project_root::a_path_that_is_not_absolute_is_refused` | F33 | 절대 경로 확인을 지움, 두 확인의 차례를 바꿈 | 아니오 |
| `hbs_files` `project_root::a_path_with_a_parent_segment_is_refused` | F33 | `..` 확인을 지움 | 예 |
| `hbs_files` `project_root::no_project_is_a_value` | F33 | 절대 경로에서도 거절하거나 프로젝트를 지어냄 | 아니오 |
| `hbs_files` `surface::the_content_errors_carry_their_place_and_excerpt` | F1 | 발췌나 자리 멤버를 빼거나 이름을 바꿈(컴파일 실패), 발견 문제의 자리 목록이 틀림 | 아니오 |

변이는 모두 되돌렸다. 각 단위는 되돌린 트리에서 시험을 다시 돌렸다. 마지막 확인은 이 커밋의 핵심 gate다.

## 설계 결정과 이유

이 회차가 새로 정했고 주도 세션의 확인을 기다리는 것이다. 이유는 각 문서의 표 행에 있다.

1. **F32의 이름 `items`.** `ratings`가 객체라는 것은 1단계에 동결되었다. 그래서 요소 꼴의 배열을 그 객체의 멤버로 두었다(`hbs_wire.md` 17.3절, 16절 26행).
2. **F6에서 남는 W-1 예외.** 읽은 `Invoke`를 다시 쓰면 받은 바이트가 나온다(F20의 성질). 넓힘 전과 다른 것은 표준이 아닌 이스케이프가 든 입력의 `encode(decode(x))`뿐이고, 제품의 길에는 이런 호출이 없다(`hbs_wire.md` 17.5절, 16절 34행).
3. **F7.** `[[driver]]`의 `id`와 벤치의 `driver`는 점으로 한정한 이름이고, std의 드라이버도 마찬가지다(`hbs_bench.md` 29절 17행).
4. **F33의 `ParentSegment`.** 주도 세션의 결정(상대 경로의 거절)보다 넓다. 받지 않으면 갈래 하나와 시험 하나를 빼면 된다.
5. **F1.**
   - 사슬에 `NotText` 갈래를 두었다.
   - 되풀이를 깊이보다 먼저 본다.
   - 발견에서 `FolderName`을 없앴다. 그 규칙은 `name-mismatch` 하나만 지적한다.
   - 발견의 모든 문제가 `PackPlace`를 싣는다.
   - 닫는 행은 이를 따라 `PlaceProblem::FolderName`도 지웠다.
6. **F2.** `power_on`의 인자 `voltage`와 한계 종류 `voltage`를 더했다. 쌍 밖의 energize 동작은 `debugger.power_on` 하나뿐이고, 그 예외를 16.3절에 이름으로 적었다.
7. **F3, F4, F21, F22.** 반영한 곳은 `hbs_catalog.md` 23.12절 18~22행이다.
   - 다이제스트가 없는 조각은 고르지 않는다.
   - 2단계의 제품 팩은 제품 자리의 팩이다.
   - 같은 id끼리 묶는 일을 코드를 보기 전에 한다.
   - `GroupNotDefinedOnce`를 두었다.
   - 명령 파일에 `error` 진단이 있으면 그 파일에서는 명령을 만들지 않는다.
   - 문제의 차례를 정했다.
8. **F9.** 새 종류 `chain-empty`를 두었다(`hbs_bench.md` 29절 18행).
9. **F19.** 머리 줄과 그 앞의 줄은 제품 표로 쓴다. 그 뒤의 표는 디스크에 쓰인 첫 머리가 정한다.
10. **F30.** 첫째 길(`for 200 ms`)을 골랐다. 시나리오가 경고 없이 정적 검사를 지난다.
11. **F24와 닫는 행.** `PartProblem::NotListed`와 `PlaceProblem::FolderName`을 지웠다(`hbs_catalog.md` 23.12절 23, 24행). 원하지 않으면 각각 갈래 하나와 문서 두 줄을 되돌리면 된다.
12. **닫는 행.** fixture를 쓰는 크레이트 안의 시험은 `src/fixtures/` 안에 둔다. fixture 경로 규칙을 따른 것이다.

## gate 출력

첫 실행(고치기 전):
```
[gate]   hbs_catalog: crates/hbs_catalog/src/registry.rs:339: [fixtures] imports hbs_schema::fixtures::type_name outside tests/ and src/fixtures/; fixture code serves tests only, product code must not reach it
[gate]   hbs_catalog: crates/hbs_catalog/src/registry.rs:339: [fixtures] imports hbs_schema::fixtures::type_id outside tests/ and src/fixtures/; fixture code serves tests only, product code must not reach it
[gate]   hbs_catalog: crates/hbs_catalog/src/registry.rs:343: [fixtures] imports crate::fixtures::supply_v1 outside tests/ and src/fixtures/; fixture code serves tests only, product code must not reach it
[gate] FAIL [layers]: 3 layer violation(s) (listed above)
```

커밋한 트리의 실행(요약부 원문. `[gate] Selection:` 줄은 길어서 뺐다):
```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-C2\scope.txt base=2aa0684c9a7fe11704e9ef7763d598947da49e63; 231 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 231 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 282 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 353 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1090 files outside legacy/ (1088 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 162 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1126 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 247 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 그 뒤로 바뀐 것은 없다. 로그는 `D:\hbstudio-wt\n2\target\gate-fix.log`다. 그 로그에 든 시험 결과 줄 47개는 모두 실패 0, 무시 0이다. `hbs_cli`의 lib 시험 49개도 돌았다.

## 계약과 다른 점, 남은 것

- **F2의 남은 위험.** `debugger.power_on`이 켠 대상 전원을 실행 끝에 내리는 규칙이 없다. 이것은 안전 동작이 아닌 동작으로 놓아야 하는 보유이고, OD-40의 `releases`와 같은 종류다. 16.3절에 예외로 이름 붙여 두었다(리드에게 요청 4).
- **F1의 적재 문제.** `PartProblem`의 `NotToml`, `Manifest`, `Findings`에는 발췌를 지을 길이 없다.
  - `hbs_catalog`은 `hbs_files::Excerpt`를 이름 짓지 못한다.
  - 조각에는 매니페스트와 타입 파일의 바이트가 없다. 그룹 명령 파일의 `text`만 있다.
  - `hbs_files.md` 16.1절의 마지막 행이 이것을 "싣지 않음"으로 적었다(리드에게 요청 3).
- **29.1절이 정하지 않은 입력.** files 단위가 찾았지만 받아들인 결함 밖이라 고치지 않았다.
  - 매니페스트나 타입 파일이 UTF-8이 아닐 때(`TomlError::InvalidUtf8`) `NotToml`의 `range`와 `detail`에 무엇을 넣는지.
  - `PartProblem::NotText`는 문서 주석상 명령 파일만 뜻한다.
- **본문이 없는 것.** 모양만 고정했고, 동작 시험은 본문 꾸러미의 몫이다.
  - `ratings`의 새 꼴을 읽고 쓰는 본문: S2-N12
  - 사슬, import, 이미지, 발견의 새 발췌 멤버를 채우는 본문: S2-N8
  - `chain-empty`를 내는 본문: S2-N7
  - `TwinNoneOutsideProduct`, `GroupNotDefinedOnce`, 23.4절의 새 차례: S2-N6
- **실제로 돌려 보지 않은 것**
  - F11의 변이(ocp, mask)와 F18의 변이.
  - F29의 경과(100 ms의 `event` 줄)를 실제 시뮬레이터에서. 계약 문서들의 규칙에서 판단했다.
  - 계약 25의 정적 검사. 이 트리에는 그 검사가 없다.
    - 그래서 `demo_fan`에 진단이 없다는 것은 부록 A 1.2절, 설계 6.5절과 6.9절을 읽어 판단했다.
    - 3.7절은 최종 답을 행 h1의 계획 fixture에 맡긴다.
- **F23.** `PlaceProblem::NotInThisStage`는 남는다. `fix.md`대로 S2-N8이 없앤다.
- **변이 시험의 빌드 시각.** bench 단위가 변이를 되돌릴 때 파일의 수정 시각이 옛 값으로 남았다. 그래서 잠시 cargo가 변이가 든 빌드를 최신으로 여겼다. 그 단위가 `touch`로 다시 빌드하게 했고, 이 커밋의 핵심 gate는 그 뒤의 트리에서 모든 시험을 다시 돌렸다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`tools/policy/wire-keys.txt`.** F32 꼴의 키 `items`, `min`, `max`를 더해 주기 바란다. `kind`, `unit`, `value`는 이미 있다. 이 파일은 보호 경로이고 범위 밖이다(결정 23절 17).
2. **확인할 결정.** 위 "설계 결정과 이유"의 1~12다. 특히 아래 셋을 봐 주기 바란다.
   - F32의 `items`
   - F6의 W-1 예외(`encode(decode(x))`)
   - F33의 `ParentSegment`
3. **F1의 적재 문제.** 길은 둘이다.
   - (a) 부록 B D-2.3대로("findings stay attached to their file with its bytes") 조각이 파일의 바이트를 싣는다. 그러려면 `hbs_catalog`의 `PackPart`와 `TypeFilePart`를 바꾸고, `hbs_files.md` 16.1절의 마지막 행과 29.1절을 고친다.
   - (b) 이 예외를 받아들인다.
4. **F2의 남은 위험.** `debugger.power_on`이 켠 대상 전원을 실행 끝에 내리는 규칙은 3단계 안전 관문 전에, 계약 29d와 함께 정해야 한다.
5. **S2-C3에 넘길 것**
   - 행 i1: `ratings_from_wire`가 이제 `Received`를 돌려준다. `unknown_fields`를 본문의 모르는 멤버처럼 다뤄야 한다(계약 29f).
   - 행 i2: 정격이 없는 쌍둥이에는 `ratings_to_wire(&[])`가 `{}`를 준다.
   - 행 i3(계약 50, `hbs_cli.md`)
     - 적재기는 `find_project`에 `..`가 없는 절대 경로를 넘긴다. Windows의 `std::path::absolute`는 `..`를 풀어 준다.
     - `FindProjectError::NotAbsolute`의 글은 "절대 경로가 아님"이다.
     - 사슬 오류(`Cycle`, `TooDeep`, `NotText`)의 발췌를 보인다.
6. **`hbs_sim.md` 26절.** 새 시뮬레이터 시험 `session::a_refused_argument_gets_the_same_answer_whatever_escapes_it_came_with`를 시험 목록에 넣을지 정해 주기 바란다. 넣지 않아도 틀린 글은 아니다.
7. **S2-C4.** S2-C4가 디버거 `reset`의 쌍둥이 항목 때문에 `debugger.type.toml`을 다시 바꾸면, 아래도 함께 바꿔야 한다.
   - `hbs_catalog/tests/std_stage_one`의 디버거 목록. 쌍둥이 항목이 하나 늘면 `twin-name-unknown`도 하나 는다.
   - 다이제스트 다섯 곳: `std.txt`, `registry.txt`, `demo.txt`, `hbs_files.md` 29.4절, `demo-pack.md` 4절.
