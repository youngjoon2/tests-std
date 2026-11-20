# S2-N1 보고
- rev: 14 | package: S2-N1 | status: done
- branch: pkg/S2-N1 | commit: 81a452f86254b927ba67c1cffd5784d9fd2f2096 | gate: PASS

## 변경 요약

### 수정

- 커밋: `81a452f86254b927ba67c1cffd5784d9fd2f2096` (앞 커밋 `7e8f058bdaf61f457c4176b473aa75555c55689e` 위에 더했다. 보고한 커밋은 다시 쓰지 않았다)
- `fix.md`의 항목마다 한 일
  - **D1 고침. 0보다 작은 중심에 건 비율 허용 오차.**
    - `src/tolerance.rs`의 `bounds`
      - 비율일 때 t는 중심의 수 × 허용 오차의 `to_base`다. 중심이 0보다 작으면 그 곱의 부호를 바꾼다(`0 - 곱`). 그래서 t는 중심의 크기 × 비율이다.
      - 이제 `-12 V +- 5 %`는 (`-12.60 V`, `-11.40 V`)다.
      - 허용 오차 자체가 0보다 작으면 거절하는 규칙(`ToleranceBelowZero`)과, t가 0보다 작으면 거절하는 규칙은 그대로다. 두 끝은 바꾸지 않는다. `-12 V +- -5 %`는 여전히 거절된다.
    - 문서
      - 4.7절 규칙 2를 이 답으로 바꿨다.
      - 열린 문장이던 4.7절의 글머리를 결정된 답과 이유(결정 14절)로 바꿨다.
      - 표의 `-12 V +- 5 %` 행을 (`-12.60 V`, `-11.40 V`)로 바꾸고, `-12 V +- -5 %`를 거절 행에 더했다.
      - 12절 표의 그 행은 지웠다.
    - 시험(`tests/tolerance/`)
      - 표 시험에 그 행을 더했다.
      - 음수 시험은 이제 `-12 V +- -5 %`와 `-1 kV +- -1 ppm`을 거절하고, `-250 mA +- 2 %`와 `-1 kV +- 1 ppm`의 두 끝을 본다.
      - `factor`가 0보다 작은 손으로 만든 단위(`nV`는 Voltage에 -1, `np`는 Ratio에 -0.01)로 t만 0보다 작은 경우를 본다. 중심이 양수일 때와 음수일 때 둘 다 거절된다. 이 경우는 곱의 부호를 바꾸지 않고 절댓값을 취하는 변이를 잡는다.
      - 속성 `a_ratio_is_the_centre_times_the_ratio_on_each_side`는 `a_ratio_is_the_size_of_the_centre_times_the_ratio_on_each_side`가 되었다. 중심의 부호가 아무것이어도 되고, 양쪽 거리는 |중심| × 비율이다.
      - 속성 `the_ends_are_ordered_around_the_centre_in_its_unit`에서 `ToleranceBelowZero`는 이제 쓴 허용 오차가 0보다 작을 때만 나온다.
  - **D2 고침. 온도에 건 비율 허용 오차.**
    - `QuantityError`에 데이터 없는 갈래 `RatioOfTemperature`를 더했다(`src/unit.rs`). `ToleranceBelowZero`처럼 호출자가 이미 그 `Tolerance`를 가지고 있어 데이터를 두지 않았다.
    - `bounds`
      - 규칙 2 안에서, 중심의 차원이 `Temperature`이고 허용 오차가 `Ratio`이면 수를 계산하기 전에 이 오류를 낸다.
      - 그래서 허용 오차의 크기와 부호와 상관없이(`0 %`, `-5 %`도) 이 오류다. 부호 검사(4번)보다 먼저다.
      - 팩이 `temperature`에 더한 단위도 같다.
      - 온도에 건 절대 허용 오차는 그대로 계산된다(`20 degC +- 0.5 degC`, `300 K +- 2 K`, `-40 degC +- 1 degC`).
      - 다른 눈금의 허용 오차는 여전히 `TemperatureScales`다(`293 K +- 1 degC`).
    - 문서
      - 2절 코드 블록과 2.1절에 이 갈래를 더했다.
      - 4.7절 규칙 2, 오류 차례의 예(`20 degC +- -5 %`), 온도의 글머리(이유와 결정 14절), 표의 두 행(`20 degC +- 0.5 degC`, 그리고 `20 degC +- 5 %`와 `293 K +- 5 %`)을 썼다.
    - 시험
      - 새 예 시험 `a_ratio_of_a_temperature_is_refused_and_an_absolute_tolerance_is_not`: `degC`, `K`, 손으로 만든 `mK`, `%`, `ppm`, 0, 음수, 음의 중심. 절대 허용 오차와 다른 눈금, 다른 차원도 본다.
      - 새 속성 `a_ratio_of_a_temperature_is_always_refused`: 제품 표의 온도 단위와 비율 단위, 아무 수.
      - 표 시험에 두 행을 더했다. 순서 속성에 `RatioOfTemperature` 갈래의 단정을 더했다.
  - **D3 고침. 낡은 글.**
    - `src/fixtures/mod.rs`의 `celsius` 주석: 손으로 쓴 단위가 제품 표의 `degC`와 같고 표의 시험이 그것을 본다고 썼다. 코드는 바꾸지 않았다(범위가 주석 한 곳이다).
    - 문서 13.1절의 같은 문장: 같은 뜻으로 바꿨다. 보는 시험은 `tests/unit/`의 `the_temperature_rows_of_the_conversion_table`이다.
    - 문서 14절
      - 14.1절에서 S2-N1이 없앤 스텁 시험 둘과 옮긴 `src/unit.rs` 시험에 그 사실을 적었다.
      - "S2-N1이 닫을 것" 항목은 새 14.2절("넓힘의 본문(구현 꾸러미 S2-N1)")로 바꿨다. 14.2절은 `tests/unit/`, `tests/pack_units/`, `tests/tolerance/`의 시험을 적는다.
    - 문서 2.1절: 결정 14절이 받아들인 셋째 넘김 시험(`every_dimension_has_one_unit_with_the_factor_one_except_the_ratio`)을 적었다. 14.2절이 "세 시험"이라 쓰므로 맞춘 것이다.
    - `hbs_plan`과 `hbs_simhost`의 주석은 고치지 않았다(S2-C3의 몫).
- 계획과 달라진 곳과 이유
  1. **부호를 바꾸는 자리.** t는 문서의 글대로 "곱을 구한 뒤 중심이 음수이면 그 부호를 바꾼다"로 구했다. |중심|을 먼저 구하지 않았다.
     - 수로는 같다.
     - 다른 점은 `i128::MIN`의 중심 하나다. 이때 |중심|을 먼저 구하면 넘친다. 곱을 먼저 구하면 `i128::MIN V +- 0 %`가 넘치지 않고 (`중심`, `중심`)을 준다. 이 경우는 코드를 읽고 따진 것이고 시험하지 않았다. 계약 11절은 어느 입력이 넘침의 경계에 걸리는지 적지 않는다.
     - 부호 바꿈이 넘치면 `Number(Overflow)`다(규칙 5가 2번의 오류를 그대로 돌려준다).
  2. **0 %의 온도 비율도 거절한다.** 결정은 온도에 건 비율을 예외 없이 거절하라고 했다. `0 %`는 눈금에 따라 달라지지 않지만 특례를 짓지 않았다. 문서 4.7절에 "`0 %`도"라고 적었고 시험이 본다.
  3. **문서에서 고친 곳이 `fix.md`가 든 절보다 조금 넓다.** 새 갈래를 더하려면 2절의 코드 블록과 2.1절의 두 문장(더한 갈래 목록, 하류를 고칠 일이 없었다는 문장)이 코드와 맞아야 한다. 2.1절의 셋째 넘김 시험 문장은 위 D3의 이유로 고쳤다.
  4. 하류: `QuantityError`를 가리는 하류의 `match` 둘(`hbs_plan` `src/action.rs`, `hbs_simhost` `src/text.rs`)은 와일드카드 갈래가 있어 고칠 것이 없었다. 하류에서 `Tolerance::bounds`를 부르는 곳은 없다. gate의 하류 시험이 통과했다.
- 주도 세션에 넘길 요청
  1. 갈래 이름 `RatioOfTemperature`는 이 꾸러미가 정했다(결정은 "typed error"만 정했다). 화면이나 진단의 낱말로 보일 때의 이름은 그것을 보이는 층(계약 25, S2-C3)이 정한다.
  2. 앞 보고서의 요청 1과 4는 결정 14절과 이 회차로 닫혔다. 요청 2의 `hbs_plan`과 `hbs_simhost` 주석은 결정 14절대로 S2-C3에 남는다. 요청 3과 5는 결정 14절이 답했다.

### 행 1

- 커밋: `7e8f058bdaf61f457c4176b473aa75555c55689e` (base `f216108b91d2c7d0e2390ccb575d15e46602feb7`)
- 한 일
  - `crates/hbs_schema/src/unit.rs`
    - 제품 표를 서른다섯 단위로 넓혔다. 1단계의 스물여섯 단위는 자리와 값을 그대로 두고, 그 뒤에 `degC K bit byte kB MB bps kbps Mbps`를 4.1절의 차례와 factor로 붙였다. `kB`는 8000 bit, 곧 1000 byte다.
    - 온도 규칙(4.4절)을 넣었다. 비공개 `meets`가 차원을 먼저 보고(`DimensionMismatch`), 그다음 두 단위가 `Temperature`이고 철자가 다르면 `TemperatureScales { left: self의 철자, right: 상대의 철자 }`를 낸다. `compare`, `convert`, `checked_add`, `checked_sub`이 이것을 쓴다. `to_base`와 `to_nanos`는 바뀌지 않았다.
    - `with_units`(4.6절)를 구현했다.
      - 1단계는 선언을 하나씩 본다. 기호가 이름인지, factor가 0보다 큰지, 차원이 제품 낱말이거나 `<그 팩 id>.<이름>`인지 보고, 처음 걸린 하나만 문제로 낸다.
      - 2단계는 기호를 본다. 표에 이미 있는 기호와, 남은 선언 둘 이상이 가진 기호가 걸린다.
      - 3단계는 팩 차원을 본다. 표에 단위가 있는 팩 차원과, 입력의 두 원소 이상이 부르는 팩 차원이 걸린다.
      - 4단계는 새 팩 차원 가운데 factor가 수로 1(`cmp_value`)인 단위가 없는 것을 거절한다.
      - 남은 선언은 입력 순서대로 표 끝에 붙는다. 한 단계에서 빠진 선언은 다음 단계에 들지 않는다.
      - 문제는 단계 순서로 나오고, 한 단계 안에서는 그 문제의 첫 선언이 나온 순서다. `packs`는 입력 순서대로 한 번씩 든다. 묶기는 `BTreeMap`으로 한다.
    - `UnitProblem::NotInThisStage`와 `QuantityError::NotInThisStage`를 없애고 `QuantityError::ToleranceBelowZero`를 더했다(결정 9절 행 a의 3).
    - 모듈 시험을 없앴다. 그 시험은 `with_units`가 골격이어서 비공개 목록으로 팩 단위 표를 만들었다. 같은 시험을 공개 길(`with_units`)로 표를 만드는 `tests/pack_units/`로 옮겼다.
  - `crates/hbs_schema/src/tolerance.rs`: `bounds`(4.7절)를 채웠다.
    - 허용 오차가 중심과 같은 차원이면 t는 그것을 중심의 단위로 `convert`한 수다. `Ratio`이면 t는 중심의 수 × 허용 오차의 `to_base`다. 그 밖의 차원은 `DimensionMismatch`다.
    - 그다음, 허용 오차의 수가 0보다 작거나 t가 0보다 작으면 `ToleranceBelowZero`다.
    - 끝은 `checked_sub`와 `checked_add`로 구한다. 오류는 그대로 `Number(..)`로 돌려준다.
    - 절댓값을 취하지 않고, 두 끝을 바꾸지 않고, 반올림하지 않는다.
  - `crates/hbs_schema/src/name.rs`: `is_identifier`를 `pub(crate)`로 열었다. 4.6절의 기호 규칙에 쓴다.
  - 시험
    - `tests/unit/`
      - 1단계 표를 고정하던 시험 둘을 넓힌 표의 시험으로 바꿨다. 하나는 `the_product_table_is_the_widened_table_in_its_order`다. 다른 하나인 `lookup_knows_only_the_listed_spellings`의 온도와 자료 줄은 이제 표에 없는 철자의 목록이다.
      - 온도 시험을 더했다. 4.4절 표의 온도 행, 철자가 다른 두 눈금, 한 눈금 안의 계산을 보고, 속성 시험 `two_temperature_scales_never_compare_convert_add_or_subtract`가 있다.
      - 자료 단위의 변환 시험을 더했다.
    - 새 `tests/pack_units/`
      - 4.6절 표를 행 그대로 본다.
      - 여러 팩을 한 번에 넘기면 두 번 선언된 기호는 둘 다 거절된다. 한 팩 안에서 두 번 선언된 기호도 거절된다.
      - 모든 단계를 한 입력에 넣은 차례 시험이 있다. 앞 단계에서 빠진 선언, 팩 단위가 이미 든 표, 선언 하나의 모양(기호, 차원, factor)도 본다.
      - 팩 차원의 낱말(`dimension_named`, `dimension_name`)을 본다. 제품 차원에 더한 단위가 다른 단위처럼 계산되는지와 온도 규칙을 따르는지도 본다.
      - 속성 시험이 둘 있다. 모든 선언은 표에 붙거나 문제에 이름이 든다(말없이 사라지는 것이 없다). 팩의 순서는 어느 단위가 붙는지를 정하지 않는다(이기는 것이 없다).
    - 새 `tests/tolerance/`
      - 4.7절 표, 0인 허용 오차, 0보다 작은 허용 오차, 섞인 단위, 정확하지 않은 결과(`Inexact`, `TooPrecise`, `Overflow`, `DivisionByZero`)를 본다.
      - 속성 시험이 셋 있다.
        - 두 끝은 중심의 단위다. 아래 끝 ≤ 중심 ≤ 위 끝이고 중심이 가운데에 있다. 0보다 작은 허용 오차에는 결과가 없다.
        - 절대 허용 오차는 중심에서 두 끝까지의 거리이고, 그것을 음수로 바꾸면 거절된다.
        - 비율은 양쪽 모두 정확히 중심 × 비율이다.
    - `tests/hbs_schema.rs`에 새 모듈 둘을 등록했다.
  - `docs/interfaces/hbs_schema.md`
    - 4.7절: 음수 거절을 규칙 4로 넣고 옛 규칙 4를 5로 옮겼다. 오류의 차례와 음의 중심에 비율을 건 경우를 적었다. 표에 다섯 행을 더했다.
    - 12절 표: 음수 행은 남은 물음의 행으로 바꿨고, S2-N1 행은 지웠다.
    - 2.1절: 골격이던 것을 지난 일로 다시 썼다.
    - 그 밖에 아래 "계획과 달라진 곳" 4번의 골격 문장을 고쳤다.

- 계획과 달라진 곳과 이유
  1. **1단계 표를 고정한 시험이 하나 더 있었다.**
     - `tests/unit/`의 `every_dimension_has_one_unit_with_the_factor_one_except_the_ratio`가 factor 1인 단위의 목록을 1단계 표로 고정하고 있었다. 이름을 `every_dimension_has_one_unit_with_the_factor_one_but_the_ratio_and_the_temperature`로 바꾸고, 목록에 `degC`, `K`, `bit`, `bps`를 더했다.
     - 같은 이유로 두 속성 시험의 전략을 바꿨다. `within_one_dimension_compare_is_the_order_after_converting`와 `a_sum_in_the_base_unit_is_the_sum_of_the_parts`의 `same_dimension_units`가 이제 `units_that_meet`이고, 철자가 다른 두 온도의 쌍은 뽑지 않는다. 그런 쌍은 이제 규칙대로 `TemperatureScales`가 되므로, 전략을 그대로 두면 두 시험이 `unwrap`과 `Inexact` 단정에서 실패한다.
     - 두 시험의 기대값은 바꾸지 않았다.
  2. **음의 중심에 비율을 건 허용 오차**(`-12 V +- 5 %`)는 문서도 결정도 정하지 않았다.
     - 규칙 2와 옛 규칙 4를 글자대로 따르면 t는 `-0.60 V`이고 결과는 (`-11.40 V`, `-12.60 V`)다. 아래 끝이 위 끝보다 크므로, 소비자가 이 범위로 값을 견주면 모든 값이 범위 밖이 된다.
     - 결정 9절 행 a의 3("절댓값을 취하지 않고 두 끝을 바꾸지 않는다")을 지키면서 이 답을 내지 않으려고, t가 0보다 작은 경우도 `ToleranceBelowZero`로 거절했다.
     - 문서 4.7절과 12절에 이것이 S2-N1이 고른 답이고 아직 정해지지 않았다고 적었다(요청 1).
  3. **음수를 보는 차례**: t를 구하는 1~3번의 오류(차원, `convert`, `checked_mul`)를 먼저 보고, 다음에 부호를 보고, 마지막에 끝을 구한다. 그래서 `12 V +- -1 A`는 `DimensionMismatch`이고 `1 min +- -1 s`는 `Number(Inexact)`다. 문서 4.7절에 적었고 시험이 본다.
  4. **문서에서 고친 곳이 결정 10절이 든 줄보다 넓다.** "골격 문장"을 골격을 말하는 모든 문장으로 읽었다. 고친 곳은 다음과 같다.
     - 머리의 "상태" 줄
     - 2절 첫 문단의 `// S` 설명 문장
     - 2절 코드 블록: `// S` 표시 둘, `NotInThisStage` 두 갈래, "끝 갈래는 골격에만 있다" 주석. 같은 블록에 결정이 더하라고 한 `ToleranceBelowZero`를 넣었다.
     - 4.1절의 "골격의 `product()`는 S2-N1까지 …" 문장
     - 11절의 "골격의 `product()`가 넓힌 표를 준다" 줄
     - 12절 표의 S2-N1 행

     이 줄들을 그대로 두면 문서가 코드와 어긋난다. 실체가 바뀐 것은 코드 블록의 갈래 이름뿐이다. 받아들일 수 없는 줄은 되돌리면 된다. 13.1절(`celsius`의 이유)과 14.1절(행 a1의 시험 기록)은 고치지 않았다(요청 2, 3).
  5. `src/unit.rs`의 모듈 시험을 `tests/pack_units/`로 옮겼다(위). 비공개 목록을 쓸 이유가 없어졌고, 같은 시험을 두 곳에 두지 않으려는 것이다.

- 주도 세션에 넘길 요청
  1. **정할 것**: 0보다 작은 중심에 비율을 건 허용 오차의 답. 둘 가운데 하나다.
     - 지금처럼 `ToleranceBelowZero`로 거절한다.
     - t를 |중심| × 비율로 정한다. 그러면 `-12 V +- 5 %`는 (`-12.60 V`, `-11.40 V`)다. 이쪽으로 바꾸면 `bounds` 한 곳, 4.7절 표 한 행, `tests/tolerance/`의 두 줄만 고치면 된다.
  2. **범위 밖이라 고치지 않은 낡은 글**
     - `crates/hbs_schema/src/fixtures/mod.rs`의 `celsius` 주석("the table returns the stage-1 units until the implementation package S2-N1")과 문서 13.1절의 같은 이유 문장. 이제 제품 표에 `degC`가 있다. 손으로 쓴 단위가 제품 표의 것과 같은지는 `the_temperature_rows_of_the_conversion_table`이 본다.
     - `crates/hbs_plan/src/action.rs`의 주석("the stage stub of contract 14 widened")과 `crates/hbs_simhost/src/text.rs`의 주석("its stage stub"). 두 곳의 코드는 와일드카드 갈래라 고칠 것이 없었고 gate를 통과했다.
     - 참고: 이제 제품 표에 온도 단위가 있으므로, 2단계 입력에서는 `hbs_plan`의 한계 비교가 `TemperatureScales`를 만날 수 있다(예: `degC` 한계와 `K` 값). 지금은 그 와일드카드가 `value-type`으로 대응시킨다. 그 주석대로, 이 경우의 이름은 계약 25가 정한다.
  3. 문서 14.1절에는 행 a1의 스텁 시험 기록, `src/unit.rs` 모듈 시험의 기록, "S2-N1이 닫을 것" 항목이 남아 있다. S2-N1이 닫은 것(`tests/unit/`, `tests/pack_units/`, `tests/tolerance/`)을 14절에 적을지는 주도 세션이 정한다. 허락된 줄 밖이라 고치지 않았다.
  4. 관찰: 규칙 2는 온도에도 비율을 건다. `20 degC +- 5 %`는 (`19.00 degC`, `21.00 degC`)다. 영점이 임의인 눈금의 백분율이지만 계약은 막지 않는다. 규칙을 짓지 않고 그대로 두었고, 표의 행으로 고정하지도 않았다.
  5. 관찰: 4.6절은 새 팩 차원 하나에 factor 1인 단위가 둘 있는 경우(`rpm`과 `RPM`)를 거절하지 않는다. 규칙을 짓지 않고 받아들인다.

## 수용 기준별 근거

수정 회차에서 더한 근거(D1, D2). 아래 행 1의 근거 가운데 `-12 V +- 5 %`의 거절은 이 회차에서 (`-12.60 V`, `-11.40 V`)로 바뀌었다.

- D1
  - `the_table_of_the_contract`의 `-12 V +- 5 %` 행
  - `a_tolerance_below_zero_is_refused_and_zero_gives_two_equal_ends`: 음의 중심에 건 비율의 두 끝, 음의 비율, 음의 `factor`
  - 속성 `a_ratio_is_the_size_of_the_centre_times_the_ratio_on_each_side`
  - 잡는 변이
    - 부호를 바꾸지 않는 구현: 표 행과 속성이 잡는다.
    - 곱의 절댓값을 취하는 구현: 음의 `factor` 비율(`-12 V +- 5 np`)이 잡는다.
    - 0보다 작은 t를 받아 두 끝을 바꾸는 구현: 손으로 만든 `nV`와 `np`가 잡는다.
- D2
  - `the_table_of_the_contract`의 두 온도 행
  - `a_ratio_of_a_temperature_is_refused_and_an_absolute_tolerance_is_not`
  - 속성 `a_ratio_of_a_temperature_is_always_refused`. 순서 속성의 `RatioOfTemperature` 갈래도 본다.
  - 잡는 변이
    - 온도 검사를 없앤 구현: 모든 온도 비율 행이 잡는다.
    - 부호 뒤에 검사하는 구현: `20 degC +- -5 %`가 잡는다.
    - 절대 허용 오차까지 막는 구현: 절대 허용 오차 행이 잡는다.
    - 제품 철자만 보는 구현: `mK`가 잡는다.
- gate가 하류 열 크레이트까지 돌린 시험 결과 줄의 합은 통과 1114, 실패 0이다(앞 회차는 1112였고, 새 시험 둘이 더해졌다).

1. **허용 오차 표와 속성**
   - 표 시험(`tests/tolerance/`)
     - `the_table_of_the_contract`: 4.7절의 일곱 행
     - `mixed_units_give_the_ends_in_the_unit_of_the_centre`: 섞인 단위 여섯
     - `a_result_that_is_not_exact_is_an_error_and_never_rounded`: `Inexact` 둘, `TooPrecise`, 위와 아래의 `Overflow`, `DivisionByZero`
   - 음수와 0: `a_tolerance_below_zero_is_refused_and_zero_gives_two_equal_ends`. 절대와 비율의 음수, 0인 중심, 음의 중심, 오류의 차례, 0 넷을 본다.
   - 속성
     - `the_ends_are_ordered_around_the_centre_in_its_unit`: 두 끝이 중심의 단위이고, `center - t <= center <= center + t`, 대칭이며, 음수에는 결과가 없다.
     - `an_absolute_tolerance_is_the_distance_to_each_end`: 거리 = 허용 오차, 0이면 같은 두 끝, 음수로 바꾸면 거절된다.
     - `a_ratio_is_the_centre_times_the_ratio_on_each_side`
   - 잡는 변이
     - 절댓값을 취하거나 끝을 바꾸면 음수 시험과 첫 속성이 잡는다.
     - 반올림하면 `Inexact`와 `TooPrecise` 행이 잡는다.
     - 단위를 바꾸지 않는 변환은 `500 mV` 행과 `0.5 V` 행이 잡는다.
2. **넓힌 제품 표, `with_units`, 온도 규칙, `dimension_named`**
   - 표(`tests/unit/`)
     - `the_product_table_is_the_widened_table_in_its_order`
     - `lookup_finds_every_unit_by_its_symbol`: 서른다섯 단위
     - `lookup_knows_only_the_listed_spellings`
     - `every_dimension_has_one_unit_with_the_factor_one_but_the_ratio_and_the_temperature`
     - `the_data_units_convert_by_their_factors`: `kB`는 1000배
   - `with_units`(`tests/pack_units/`)
     - `the_table_of_the_contract`: 4.6절의 일곱 행
     - `several_packs_come_in_one_call_and_a_symbol_declared_twice_is_refused_for_both`: 팩 셋, 둘 다 거절, 순서를 뒤집어도 붙는 단위가 같다.
     - `the_stages_come_in_order_and_what_one_leaves_out_takes_no_part_in_the_next`: 같은 팩 id가 두 번 오면 `DimensionTaken`, 2단계 뒤의 `BaseMissing`
     - 그 밖의 예 다섯과 속성 둘
   - 온도
     - `the_temperature_rows_of_the_conversion_table`: 4.4절 표의 넷
     - `two_temperature_scales_never_meet_and_one_scale_is_calculated`
     - 속성 `two_temperature_scales_never_compare_convert_add_or_subtract`
     - `a_unit_added_to_a_product_dimension_is_calculated_like_the_others`: 팩이 `temperature`에 더한 `mK`도 온도 규칙을 따른다.
   - `dimension_named`
     - `every_product_dimension_word_names_its_dimension_and_back`
     - `only_the_listed_words_name_a_dimension`
     - `tests/pack_units/`의 `a_pack_dimension_is_named_by_its_qualified_name_in_a_table_with_a_unit_of_it`: 거절된 팩 차원에는 낱말이 없다.
3. **`NotInThisStage`**: `crates/hbs_schema/`의 소스와 시험을 검색해 이 글이 없음을 확인했다. gate가 하류 열 크레이트(`hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_wire`, `hbs_record`, `hbs_sim`, `hbs_simhost`, `hbs_engine`, `hbs_cli`)를 컴파일하고 시험을 돌렸다. 시험 결과 줄의 합은 통과 1112, 실패 0이다.
4. **핵심 gate**: PASS(아래)

## 설계 결정과 이유

- 온도 검사는 `same_dimension` 옆의 `meets` 하나에 두었다. 네 연산이 같은 차례(차원 → 철자)로 검사하고, `checked_add`와 `checked_sub`에서도 `self`가 왼쪽에 오게 하려는 것이다. `in_my_unit`이 `self` 쪽에서 먼저 보므로, 그 뒤의 `other.convert(&self.unit)`에는 철자가 같을 때만 닿는다.
- `with_units`의 묶기는 일반 함수 `grouped` 하나로 2~4단계가 함께 쓴다. 키는 `BTreeMap`에 두고 순서는 첫 등장 순서다. `HashMap`은 해시 씨앗이 OS에서 오므로, 순수 크레이트에서 차례를 정하려고 피했다.
- 1단계의 팩 차원 판정: 글이 `<팩 id>.`로 시작하고 나머지가 이름 하나이면 `Pack(TypeName)`이다. 팩 id에 점이 있어도 된다(`acme.tools.speed`). `demo.voltage`도 제품 차원이 아니라 팩 차원이다(4.1절).
- `ToleranceBelowZero`에는 데이터가 없다. 호출자가 그 `Tolerance`를 이미 가지고 있기 때문이다.

## gate 출력

수정 회차(`.\tools\cargo.ps1 fmt --all` 뒤, 커밋 전의 작업 트리):

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N1\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 9 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 9 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 218 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 283 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 873 files outside legacy/ (873 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 96 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_schema]; crate entries [hbs_script, hbs_catalog, hbs_bench, hbs_plan, hbs_wire, hbs_record, hbs_sim, hbs_simhost, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 910 file(s) from 40 dep-info file(s); none under legacy/, every .rs file scanned; 211 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 작업 트리에서 돌렸다. 통과한 그대로 커밋했고, 그 뒤에 고친 것은 없다.
- 넷째 줄의 "9 changed path(s)"는 base부터 센 것이다. 행 1의 여덟에 `src/fixtures/mod.rs`가 더해졌다.
- `hbs-peer.exe`는 gate 전에 `.\tools\cargo.ps1 build -p hbs_testkit --bin hbs-peer`로 빌드했다.
- "stage-stub marker found 96"은 다른 크레이트의 것이고 `hbs_schema`에는 없다.
- 전체 로그는 `D:\hbstudio-wt\n3\target\s2n1\gate-fix.log`에 있다. 행 1의 로그는 `gate.log`다.

## 계약과 다른 점, 남은 것

- 수정 회차
  - 행 1 "계획과 달라진 곳" 2번(음의 중심에 건 비율의 거절)은 결정 14절대로 바뀌었다(D1).
  - 온도에 건 비율은 `RatioOfTemperature`로 거절된다(D2).
  - 갈래 이름과 `0 %`도 거절하는 것은 이 꾸러미가 정했다("수정"의 계획과 달라진 곳 2번, 요청 1).
  - 문서에서 고친 곳은 "수정"의 계획과 달라진 곳 3번과 같다.
  - 남은 낡은 글은 `hbs_plan`과 `hbs_simhost`의 주석뿐이고, S2-C3의 몫이다.
- 행 1의 "계획과 달라진 곳" 4번: 문서에서 고친 줄이 허락된 줄보다 넓다(결정 14절이 받아들였다).

## 의존성과 lock 변경

없음

## 리드에게 요청

- 수정 회차: "변경 요약 / 수정 / 주도 세션에 넘길 요청"의 1, 2.
- 행 1: "변경 요약 / 행 1 / 주도 세션에 넘길 요청"의 1~5(결정 14절이 답했다).

ROW 수정 81a452f86254b927ba67c1cffd5784d9fd2f2096 gate=PASS