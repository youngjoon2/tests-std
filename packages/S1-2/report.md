# S1-2 보고
- rev: 14 | package: S1-2 | status: done
- branch: pkg/S1-2 | commit: b4feceedcbb3fb06b9dd23fd64f7aec731c7d202 | gate: PASS

(report.md를 D:\hbstudio-wt\coord\packages\S1-2\report.md에 쓰려 했지만 도구가 막았다. brief의 "보고"절에 따라 같은 내용을 여기에 넣는다. worktree D:\hbstudio-wt\n4는 커밋 뒤 깨끗하다.)

## 변경 요약
- `crates/hbs_schema/src/decimal.rs`
  - `Decimal::parse`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`의 본문과 `Display`를 채웠다.
  - `DecimalError::NotInThisStage`를 없앴다.
  - 크레이트 안에서만 쓰는 정확한 유리수 계산 `Exact`(pub(crate))를 더했다. 몫, 양의 변환, 기준 단위로 옮기기, ns 세기가 이것 하나를 쓴다.
- `crates/hbs_schema/src/unit.rs`
  - `Quantity`의 `parse`, `to_base`, `compare`, `convert`, `checked_add`, `checked_sub`, `to_nanos`의 본문과 `Display`를 채웠다.
  - `QuantityError::NotInThisStage`와 `QuantityParseError::NotInThisStage`를 없앴다.
- `src/name.rs`: `TypeId`에 `Display`(`<이름>@<major>`)를 더했다.
- `src/lib.rs`: 크레이트 설명에서 "골격"이라는 말을 지웠다.
- 시험
  - `tests/decimal/`: 해석, 출력, 왕복.
  - 새 `tests/arithmetic/`: 3.4절의 계산과 부동소수가 틀리는 사례.
  - `tests/unit/`: 양의 해석, 출력, 왕복, 4.4절의 변환, 차원의 성질.
  - `tests/name/`: `TypeId`의 출력.
  - `tests/hbs_schema.rs`: 새 모듈을 등록했다.
- 공개 표면은 `NotInThisStage` 갈래 셋을 뺀 것 말고는 계약과 같다. 의존성 변경은 없다. `src/fixtures/`와 `docs/`는 건드리지 않았다.

## 수용 기준별 근거
1. 계약 14절 "구현 꾸러미가 닫는 것"
   - **왕복(3.2절과 4.3절, 두 방향, 속성 시험)**
     - `decimal::every_decimal_is_read_back_from_its_output`: 모든 (mantissa, scale)에서 `parse(출력) == 값`이다.
     - `decimal::a_canonical_spelling_is_written_back_as_read`: 표준 철자 t를 읽어 출력하면 t다.
     - `decimal::a_plus_sign_and_the_sign_of_zero_are_read_and_not_written`: `+`와 `-0`은 값으로 읽히고, 출력은 표준 철자다.
     - `unit::every_quantity_is_read_back_from_its_output`
     - `unit::a_canonical_quantity_is_written_back_as_read`: 띄운 꼴과 붙인 꼴이 같은 양이다.
     - `Syntax { at }` 규칙: `decimal::reading_agrees_with_the_grammar_read_by_its_parts`가 문법을 조각으로 읽는 독립된 참조와 견준다.
   - **차원의 성질**
     - `unit::two_dimensions_never_compare_convert_add_or_subtract`: 차원이 다르면 모든 쌍에서 `DimensionMismatch { left: self의 차원, right: 상대의 차원 }`이다.
     - `unit::only_a_duration_counts_nanoseconds`
     - `unit::within_one_dimension_compare_is_the_order_after_converting`: 같은 차원에서 `compare`의 답은 `convert`한 뒤 `cmp_value`의 답과 같다. 두 방향과 반대 순서도 본다.
   - **결과의 자릿수**
     - 3.4절 표는 `arithmetic::the_table_of_the_contract`, 4.4절 표는 `unit::the_conversion_table_of_the_contract`가 표의 행 그대로 시험한다.
     - 규칙 자체는 다음 시험들이 본다.
       - 합과 차, 곱, 0 떼기와 `TooPrecise`, 가장 작은 scale의 몫을 각각 보는 시험.
       - 속성 시험 `a_quotient_is_exact_when_and_only_when_some_scale_holds_it`. 정확한지는 나머지 셈으로 따로 판정한다. 가장 작은 scale인지는 "scale이 피제수의 scale보다 크면 끝자리가 0이 아니다"로 본다.
       - `unit::a_conversion_is_exact_at_the_smallest_scale_from_the_scale_of_the_value`
   - **부동소수 없음**
     - `arithmetic::a_tenth_and_two_tenths_are_three_tenths`
     - `arithmetic::twenty_eight_digits_after_the_point_are_kept`
     - `arithmetic::integers_above_two_to_the_fifty_three_stay_exact`
     - 4.4절 변환 사례와 `0.1 V`를 mV로 바꾸면 `100.0 mV`인 사례.
     - 차이에 `f32`나 `f64`는 없다.
   - **골격 시험 넷**: decimal의 둘과 unit의 둘을 지웠다. 그 동작은 위의 시험들이 확인한다. 십진수 계산은 양이 많아 `tests/arithmetic/`으로 나눴다.
   - fixture는 바뀌지 않았다. `DiagnosticData`의 `large_enum_variant` 표시는 그대로다. 속성 시험은 모두 `failure_persistence: None`으로 돈다.
2. `crates/hbs_schema` 안에 `NotInThisStage`는 0건이다.
3. 핵심 gate가 PASS다. 선택 줄은 `owners of changed files [hbs_schema]; crate entries [hbs_script, hbs_catalog, hbs_bench]`이다.
4. 결정 6절 17의 (b)와 (c), 7절의 25
   - **(b)**: `a_zero_divisor_is_a_division_by_zero_also_for_a_zero_dividend`(`1/0`, `0/0`, scale이 다른 0)
   - **(c)**: `a_value_on_the_way_outside_the_range_is_an_overflow_even_if_the_result_would_fit`
     - 덧셈과 뺄셈: scale을 맞춘 피연산자 2×10^38이 넘으면, 합 10^38(scale 1)이 들어가도 `Overflow`다.
     - 곱셈: mantissa의 곱 10^40이 넘으면, 0을 떼어 10^30(scale 30)이 되더라도 `Overflow`다.
   - **25**: `unit::a_unit_whose_factor_is_zero_is_a_division_by_zero_and_not_inexact`. factor가 0인 단위로 `convert`하면 값이 0이어도 `Number(DivisionByZero)`다. 그 단위의 양에서 부르는 `checked_add`와 `checked_sub`도 같다.
5. `Display`는 `Decimal`, `Quantity`, `TypeId`에만 더했고, 출력은 문서의 글 그대로다. 오류 열거에는 `Display`가 없다. `DiagnosticData`는 고치지 않았다.

## 설계 결정과 이유
- **몫, `to_base`, `convert`, `to_nanos`는 정확한 유리수 계산 `Exact` 하나로 한다.**
  - 넷 다 "어떤 scale 이상에서 정확한 가장 작은 scale로 적기"다.
  - 공약수를 지운 뒤 분모가 2와 5의 곱인지 본다. 그 지수로 scale을 먼저 정하고, mantissa는 마지막에 곱해서 만든다.
  - 그래서 `Inexact`와 `Overflow`가 섞이지 않는다. 예를 들어 `1 / (3×10^-30)`은 `Inexact`다.
  - 이 넷에는 결과보다 큰 중간값이 없다. 곱의 각 단계가 결과를 나누기 때문이다. 따라서 이 넷의 `Overflow`는 결과가 `i128`을 넘을 때뿐이다.
    - 시험 `a_quotient_meets_no_value_larger_than_its_mantissa`: 10^20 / (10^12, scale 30) = 10^38.
    - 시험 `a_conversion_meets_no_value_larger_than_its_result`: `i128::MAX h`를 h로 바꾸는 것과 그 덧셈.
  - 크기는 u128로 세고 부호는 따로 둔다. 그래서 결과가 정확히 `i128::MIN`이면 그대로 값이다.
- **덧셈, 뺄셈, 곱셈은 계약 3.4절이 적은 중간값을 그대로 만든다.** 중간값은 scale을 맞춘 피연산자와 곱이고, 그것이 넘으면 `Overflow`다. 곱셈은 곱이 넘는지를 먼저 보고, 그다음 0 떼기와 `TooPrecise`를 본다. 계약은 이 두 오류의 순서를 정하지 않는다.
- **`to_nanos`는 scale 0 하나로 `Exact`를 부른다.** 그래서 ns의 정수배인지를 먼저 본다(`Inexact`). 그다음 음수이거나 u64 밖이면 `Number(Overflow)`다.
- **양의 해석은 4.3절의 셋 나누기를 그대로 따른다.** 탭은 단위의 일부라서 `12\tV`는 `UnitUnknown { symbol: "\tV" }`다. 시험이 이 동작을 고정한다.
- **`Display`는 형식 지정자를 보지 않는다.** 정밀도 지정이 수의 글을 자르지 않게 하려는 것이다. `Decimal`은 할당 없이 고정 버퍼로 쓴다.

## gate 출력
```
   Doc-tests hbs_schema

running 1 test
test crates\hbs_schema\src\decimal.rs - decimal::Decimal (line 13) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

   Doc-tests hbs_script

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
hbs_schema의 통합 시험 158개와 doc 시험 1개가 통과했다.

## 계약과 다른 점, 남은 것
- 계약과 다른 점은 없다.
- 계약이 정하지 않아 구현이 정한 것은 둘이다.
  - 곱이 넘으면서 scale도 30을 넘으면 `Overflow`가 먼저다.
  - 몫과 양의 계산에는 결과보다 큰 중간값이 없다.
- `hbs_schema.md`에서 병합 뒤의 상태와 맞지 않는 곳은 리드가 정리할 몫이다(결정 6절의 7, 8, 22).
  - 2절 표면 블록의 `NotInThisStage`
  - 2절의 "골격" 표
  - 머리의 "상태" 줄
  - 12절의 첫 행

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 위에 적은 `hbs_schema.md`를 갱신해 달라.
- 결정 17 (c)의 경계를 이 구현대로 받아들일지 확인해 달라.
  - 덧셈, 뺄셈, 곱셈은 결과가 들어가도 `Overflow`가 될 수 있다.
  - 몫, `convert`, `to_base`, `to_nanos`는 결과가 넘을 때만 `Overflow`다.
