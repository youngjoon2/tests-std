# S1-6 보고
- rev: 14 | package: S1-6 | status: done
- branch: pkg/S1-6 | commit: 875f4bd905c960759cf4ac6ae598c1231a33b31e | gate: PASS

(`D:\hbstudio-wt\coord\packages\S1-6\report.md`를 쓰는 것이 도구에서 거부되었다. brief의 지시대로 같은 내용을 여기에 넣는다. 주도 세션이 이 글을 그 파일로 옮겨 달라.)

## 변경 요약

- `crates/hbs_bench/src/decode.rs`(골격의 두 본문)를 지우고 세 파일로 나눴다.
  - `decode_profile.rs`: `decode_dut_profile`. 계약 16의 4절(뿌리, `[rail.*]`, `[role.*]`, 값 읽기의 공통 규칙)을 맡는다.
  - `decode_model.rs`: `decode_sim_model`. 5절(`schema`, `[initial.*]`, `[[rule]]`, `when`, `after`, `draw`, `emit`)을 맡는다. `when`의 원소는 `hbs_script::parse_condition`으로 읽는다.
  - `read.rs`: 두 복호기가 함께 쓰는 것이다. 파일 하나의 지적 모음(`Findings`)과, 값 하나를 읽는 함수들(글, 표, 배열, 이름, 키 이름, 양, `schema`, 필수 키)이 있다.
- `kind.rs`: `BenchKind::NotInThisStage`와 `stage_stub`을 없앴다. 6절의 표대로 종류마다 심각도, 층, 한국어 문장을 주는 크레이트 안쪽 함수를 더했다.
- `lib.rs`: 크레이트 문서를 본문에 맞게 고쳤다.
- 시험:
  - `tests/skeleton/`을 지우고 동작 시험 넷으로 바꿨다: `decoded/`, `profile_findings/`, `model_findings/`, `properties/`.
  - `tests/kind/`의 표에서 `NotInThisStage` 줄을 뺐다. 이제 16개다.
  - `tests/support/`에 두 도우미를 더했다. 하나는 글 안에서 위치를 찾고, 하나는 지적 목록을 견준다.
  - `tests/hbs_bench.rs`의 모듈 목록과 문서를 고쳤다.
- 공개 표면은 계약 그대로다. 없어진 것은 `NotInThisStage` 갈래뿐이다. `src/fixtures/`, `fixtures/`, `docs/`는 건드리지 않았다.

## 수용 기준별 근거

1. **계약 문서 12절의 항목이 모두 시험으로 닫혀 있다.**
   - 같음 시험(`tests/decoded/`):
     - `decode_dut_profile(&tree_dut_board_a(), &UnitTable::product(), Some("board_a"))`의 결과는 `Decoded { value: Some(dut_board_a()), diagnostics: [] }`다. `None`을 주어도 같다.
     - 외부 프로필도 같다(`Some("board_a_foreign")`와 `None`).
     - `decode_sim_model`은 두 모델 fixture와 같고 지적이 없다.
   - 이름 규칙(`board_a_under_another_name_is_one_name_mismatch_on_the_name_value`):
     - `Some("board_b")`를 주면 `name-mismatch` 하나(error, binding, `18..27`)가 나오고 값은 `None`이다.
     - 대소문자가 다른 이름과 앞부분만 같은 이름도 따로 시험한다.
   - 6절의 종류마다 사례가 하나 이상 있다. 시험 코드에 TOML 글을 쓰고 `TreeBuilder`로 트리를 지었다. 종류, 심각도, 층, 범위를 `Diagnostic`의 `==`로 견준다. 문구는 비어 있지 않은지만 본다.

     | 종류 | 시험 |
     |---|---|
     | `key-unknown` | 프로필: 뿌리, 레일, 역할의 키. 모델: 뿌리, 규칙의 키. 다른 종류 파일의 트리 |
     | `key-missing` | 프로필: 뿌리(문서 전체에 둘), 레일 머리, 역할 머리. 모델: 규칙 머리(`when`, `after`), `draw` 표(`role`), 빈 `draw` |
     | `value-type` | 프로필: 뿌리 다섯, 레일(수가 아닌 글, 단위 뒤에 남은 글, 정수), 역할(`type`, `feeds`, `needs`, `needs`의 원소). 모델: 뿌리 셋, 규칙 원소, `when`, `after`, `draw`, 시작 값, `when` 원소, `to_nanos` 실패 셋(0.5 ns, 음수, `u64` 초과), `draw`의 `role`과 입력 |
     | `schema-unknown` | 프로필(2, 0, -1, 10), 모델(2) |
     | `name-invalid` | 프로필: `name`, 레일 키, `type`(`supply@1`, `acme..psu`), `feeds`, `needs` 원소, 역할 키. 모델: `initial`의 역할 키와 상태 키, `draw`의 `role`, 입력 키 |
     | `name-mismatch` | 위의 이름 규칙 |
     | `unit-missing`, `unit-unknown`, `dimension-mismatch` | 프로필: 레일 넷. 모델: 시작 값, `after`, `draw` 값 |
     | `rail-unknown` | `rail` 표에 없는 레일, `rail` 표가 없는 파일 |
     | `rail-order` | 순서가 틀린 레일 둘(단위가 섞였지만 순서가 맞는 레일 하나와 함께), 비교를 계산할 수 없는 레일 |
     | `condition-invalid`, `operand-not-allowed`, `when`의 `not-supported-yet` | `when_strings_are_read_by_the_condition_grammar_with_findings_on_the_string` |
     | `effect-missing` | 효과가 없는 규칙, 입력 키가 없는 `draw`, 빈 `draw` |
     | `sim-model-missing` | `sim`이 없는 프로필 둘. 값이 `Some`이다 |
     | 키의 `not-supported-yet` | 뿌리 키 아홉과 역할 키 넷 각각(값 `None`, 지적 하나), 머리로 쓴 `[role.main.target]`과 `[identify]`, `emit` 둘 |

   - 7절 1번은 `tests/properties/`가 닫는다. `failure_persistence: None`으로 512 사례를 돌린다.
     - 트리의 출처는 둘이다. 두 스키마의 낱말로 지은 임의 모양의 트리, 그리고 DUT 파일 네 트리에 키 이름 바꾸기, 값 바꾸기, 항목 지우기를 1~3번 한 트리다.
     - 프로필 복호기는 이름 없음, `board_a`, 임의 이름의 셋으로 돌린다. 두 복호기 모두 panic하지 않는다.
     - 다음을 확인한다:
       - 값이 있는 것과 error 지적이 없는 것이 같다(6절).
       - 지적은 범위 시작 순서다(6절).
       - 지적마다 범위가 그 트리의 키, 값, 표 가운데 하나의 범위다(7절 3번).
       - 종류마다 심각도와 층이 6절과 같고 `data`가 `None`이다.
       - 같은 트리는 같은 결과를 준다(7절 5번).
       - 값이 있으면 프로필 이름이 준 이름과 같다.
   - `tests/skeleton/`은 없앴고 `tests/kind/`의 표는 16개다.
2. `crates/hbs_bench` 안에 `NotInThisStage`와 `not-in-this-stage`가 없다(검색 0건). 골격의 시험은 위의 동작 시험으로 바뀌었다.
3. 핵심 gate가 통과했다. 선택은 `[hbs_bench]`와, 범위 파일의 `hbs_plan`, `hbs_sim`이다(아래 gate 출력).
4. `when`은 `decode_model.rs`의 `condition`에서 `parse_condition`으로 읽는다. 네 파일을 복호한 값이 fixture와 같다는 것은 두 단계로 닫힌다.
   - 트리 fixture를 복호한 값이 모델 fixture와 같다(`tests/decoded/`).
   - 파일 바이트를 `parse_toml`로 읽은 트리가 트리 fixture와 같다(`hbs_files`의 `tests/trees/`, S1-7로 병합됨).
   - 이렇게 나눈 이유: `hbs_bench`는 순수 크레이트라 파일을 읽을 수 없다. `hbs_files`가 `hbs_bench`에 의존하므로 반대 방향의 의존도 둘 수 없다.

새 시험이 잡는 변이(검토용, 대표만):

| 시험 | 잡는 변이 |
|---|---|
| `decoded::*_decodes_into_*` | 레일이나 역할을 빠뜨린다, 양을 다른 철자로 읽는다, `sim`의 범위를 키나 따옴표 안쪽으로 잡는다 |
| `decoded::the_name_rule_compares_the_whole_name_with_letter_case` | 대소문자를 무시하거나 앞부분만 견주는 이름 비교 |
| `decoded::a_tree_of_the_other_kind_of_file_*` | 모르는 키를 무시하는 복호기 |
| `profile_findings::a_profile_without_a_model_*` | `sim-model-missing`을 error로 낸다, `rail`이나 `role`을 필수로 본다 |
| `profile_findings::roles_decode_*` | `needs`의 겹침을 지운다, `feeds`가 없는 역할을 거부한다, 역할 뒤에 쓴 레일을 못 찾는다 |
| `profile_findings::rails_decode_*`, `a_rail_whose_voltages_are_out_of_order_*` | 양을 철자로 견준다, `<=`를 `<`로 쓴다(이 변이를 직접 넣어 실패를 확인했다) |
| `profile_findings::a_missing_required_key_*` | key-missing을 다른 범위에 낸다, 값이 빠진 레일의 순서를 본다 |
| `profile_findings::a_root_value_of_another_kind_*` | 종류가 틀린 `sim`을 "모델 없음"으로 본다 |
| `profile_findings::a_text_that_must_be_a_name_*` | 이름이 아닌 `name`에 `name-mismatch`를 더 낸다, 이름이 아닌 `feeds`에 `rail-unknown`을 더 낸다, 판이 붙은 타입을 받는다 |
| `profile_findings::a_feeds_that_names_no_rail_*` | 지적이 있는 레일 항목을 없는 것으로 본다, 파일 순서에 기댄다 |
| `profile_findings::a_*_key_outside_the_subset_*` | 부분집합 밖의 키를 무시하고 값을 낸다 |
| `model_findings::rules_and_start_states_decode_as_written` | 시작 값의 낱말과 양을 가르지 못한다, 입력 둘을 효과 하나로 접는다, 필드 조건이나 범위 조건을 거부한다 |
| `model_findings::when_strings_*` | 맨 이름 피연산자를 받는다, `not-supported-yet`과 `condition-invalid`를 섞는다, 조건 안의 범위를 파일 위치로 옮긴다 |
| `model_findings::emit_is_not_supported_yet_*` | `emit`이 있는 규칙에 `effect-missing`을 더 낸다 |
| `properties::*` | panic한다, error가 있는데 값을 낸다, 정렬을 빠뜨린다(이 변이를 직접 넣어 실패를 확인했다), 트리에 없는 범위를 낸다, 종류의 심각도나 층이 6절과 다르다 |

## 설계 결정과 이유

- **읽기 함수와 지적.**
  - `read.rs`의 읽기 함수는 `None`을 돌려줄 때 그 값에 지적을 정확히 하나 더한다.
  - 지적을 받은 값에 기대는 확인은 `?`로 건너뛴다. 그래서 "값 하나에 지적 하나, 기대는 확인 없음"이 구조로 지켜진다.
  - 여러 부분은 `every`로 모두 읽은 뒤에 모은다. 앞 부분이 실패해도 뒤 부분을 읽으므로 한 파일의 지적이 모두 나온다.
- **끝맺음.** `Findings::finish`가 지적을 범위 시작으로 안정 정렬하고, error가 하나라도 있으면 값을 `None`으로 한다. 시작이 같은 지적은 만든 순서로 남는다(계약이 아니다).
- **레일을 먼저 읽는다.** `feeds`는 `rail` 표의 키와 견준다. 그래서 파일에서 `[role.*]`이 `[rail.*]`보다 앞에 있어도 레일을 먼저 읽는다.
- **문구.**
  - `message`는 `"<키 경로>: <종류의 문장>"`이다. 예: `rail.vbat.max_current: 필수 키가 없다`, `rule[1].when[2]: ...`. 범위만으로는 빠진 키의 이름이 보이지 않기 때문이다.
  - `sim-model-missing`의 문장은 고정 낱말 "DUT 모델 없음"을 쓴다(`spec/ux.md` 3절).
  - 문구는 계약이 아니다.
- **시험의 기대 범위.**
  - 계약이 적은 범위(`18..27`, 트리 fixture의 범위)는 수로 적었다.
  - 시험 코드에 쓴 TOML의 범위는 그 글에서 바늘 글을 찾아 정한다. `support::only`는 바늘이 정확히 한 번 나올 때만 받는다. 복호기와 독립인 계산이다.

계약 문서와 결정이 글자로 정하지 않아 내가 읽은 것이다. 확인이 필요하다.

| # | 정한 것 | 근거 |
|---|---|---|
| a | `rail`이 있는데 표가 아니면 그 값의 `value-type`만 내고, 역할의 `feeds`에 `rail-unknown`을 보지 않는다. `rail`이 아예 없으면 `feeds`는 `rail-unknown`이다 | 6절 "지적을 받은 값에 기대는 확인은 하지 않는다" |
| b | 레일 네 값을 다 읽었는데 `Quantity::compare`가 오류이면 `rail-order`다. 오류는 기준 단위로 바꿀 때의 `Overflow`나 `Inexact`다. 예: `170141183460469231731687303715884105727 kV` | 4절 "`Quantity::compare`로 `min <= nominal <= max`를 본다. 아니면 `rail-order`다". 순서가 보이지 않았으므로 |
| c | 한 표에 지적이 여럿일 수 있다. 빠진 필수 키마다 `key-missing`이 하나다(뿌리의 `schema`와 `name`은 둘 다 문서 전체). 빈 `draw`는 `key-missing`(role)과 `effect-missing` 둘을 받는다. 규칙 표는 `key-missing`과 `effect-missing`을 함께 받을 수 있다. "값 하나에 지적 하나"는 값 자신의 종류와 꼴에 대한 지적으로 읽었다 | 4절과 5절이 키마다, 효과마다 따로 적었다 |
| d | `rule = [{ ... }]`(인라인 표의 배열)도 규칙의 배열로 받는다. 그 규칙의 표 범위는 `{`부터 `}`까지다 | 5절 "표의 배열". TOML에서 둘은 같은 값이다 |
| e | 이름이 아닌 `draw` 입력 키도 입력 키다. `name-invalid`를 받고 `effect-missing`은 받지 않는다 | 5절 "`role`과 입력 키 하나 이상" |
| f | `Operand`의 다른 갈래(`#[non_exhaustive]`, 뒤 계약의 것)도 `operand-not-allowed`다 | 5절 "모델의 조건은 `역할.읽기[.필드]`만 받는다" |
| g | 프로필과 모델의 `schema`가 1이 아닌 정수면 `schema-unknown`이다. 정수가 아니면(글 `"1"`, 부동소수) `value-type`이다 | 4절 공통 규칙 "정수 자리의 글" |
| h | 부분집합 밖의 키가 표로 쓰여도(`[role.main.target]`, `[identify]`) 지적은 그 키에 하나이고 표 안은 보지 않는다 | 4절 "값은 보지 않는다" |

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n4 scope=D:\hbstudio-wt\coord\packages\S1-6\scope.txt base=f2dc4ac9aed4a6861918a97b2b9e7f1be47fc34d; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\n4\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 106 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 407 files outside legacy/ (407 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 16 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files [hbs_bench]; crate entries [hbs_plan, hbs_sim]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 165 file(s) from 11 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 81 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 위는 gate의 `[gate]` 줄과 시험 요약 줄이다. 전체 출력은 `D:\hbstudio-wt\n4\target\gate-s1-6.txt`에 있다.
- `NotInThisStage` 16건은 다른 크레이트의 것이고 `hbs_bench`에는 없다.
- gate는 커밋 바로 전의 작업 트리에서 돌았다. 커밋한 트리는 그것과 같다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 없음. 공개 표면, 파생 trait, 오류 갈래는 계약 그대로이고 `NotInThisStage`만 없앴다.
- 남은 것: 없음.
- 계약 문서에 낡은 글이 남아 있다. 범위 밖이라 고치지 않았다. `docs/interfaces/hbs_bench.md`의 다음 셋은 본문이 채워진 지금과 맞지 않는다.
  - 머리의 "상태"(골격)
  - 2절 블록의 `NotInThisStage }  // + Copy. 끝 갈래는 골격에만 있다`와 골격 표
  - 9절의 첫 행

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. "설계 결정과 이유"의 표 a~h를 확인해 달라. 특히 a(표가 아닌 `rail` 아래의 `feeds`), b(비교할 수 없는 레일의 `rail-order`), c(한 표에 여러 지적)다.
2. `hbs_bench.md`의 골격 문구(위 "계약과 다른 점, 남은 것")를 병합 때 정리해 달라.
3. 이 보고를 `D:\hbstudio-wt\coord\packages\S1-6\report.md`에 옮겨 달라. 내 쓰기는 도구에서 거부되었다.
