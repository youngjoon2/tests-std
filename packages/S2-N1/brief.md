# S2-N1 2단계 물결 1a: `hbs_schema` (허용 오차, 단위 표, 팩 단위)
- package: S2-N1 | 단계: 2 | 물결: 1a | 차선: N

## 문제

계약 14의 넓힘(`docs\interfaces\hbs_schema.md`)이 허용 오차, 단위와 차원, 팩이 더하는 단위의 표면을 병합했다. 본문 둘(`Tolerance::bounds`, `UnitTable::with_units`)은 단계 골격이고 제품 단위 표는 1단계의 스물여섯 단위 그대로다. 이 꾸러미가 본문을 채운다.

## 목표

- 문서 4.1절의 넓힌 제품 표, 4.4절의 온도 규칙, 4.6절의 `with_units`, 4.7절의 `bounds`가 동작하고 `QuantityError::NotInThisStage`, `UnitProblem::NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_schema.md` 전체(특히 2.1절, 4절, 열린 물음의 표).
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 8절의 S2-L0 행, `S2-C\part-data.md`의 D-3.4와 D-3.9 첫 항목, `S2-C\plan.md` 0절과 7.2절의 S2-N1 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 a의 2, 3, 5와 10절.

## 계약과 접점

- **음수 허용 오차**(결정 9절 행 a의 3): 0보다 작은 허용 오차(절대값이든 비율이든)는 `bounds`가 `QuantityError`의 타입 있는 오류로 거절한다. 절대값을 취하거나 두 끝을 바꾸지 않는다. 0인 허용 오차는 같은 두 끝을 준다. 갈래의 이름은 네가 정한다.
- 이 꾸러미는 그 규칙과 골격이 사라진 것을 적으려고 `docs\interfaces\hbs_schema.md`의 4.7절, 열린 물음 표의 그 행, 2.1절과 단계 표의 골격 문장만 고친다(결정 10절). 그 밖의 문서와 fixture는 고치지 않는다.
- 1단계 표를 고정한 시험 둘(`tests/unit/`의 `the_product_table_is_the_stage_1_table_in_its_order`, `lookup_knows_only_the_listed_spellings`의 온도와 자료 줄)은 넓힌 표의 시험으로 바꾼다(문서 2.1절이 정한 넘김).
- 정수와 유리수만 쓴다. 부동소수점이 없다(ACC-1.2의 규칙). 정확하지 않은 결과는 거절하고 반올림하지 않는다.
- 하류(`hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_wire`, `hbs_record`)가 골격 갈래 없이 컴파일되고 시험을 통과해야 한다.

## 범위 밖

- 문서의 위 자리 밖, fixture, 다른 크레이트.

## 수용 기준

1. 허용 오차 표(절대와 비율, 섞인 단위, 정확하지 않은 결과의 거절)와 속성(`center - tol <= center + tol`, 두 끝이 중심의 단위)이 시험으로 닫힌다. 음수와 0의 허용 오차를 시험이 본다.
2. 넓힌 제품 표, 여러 팩에 걸친 `with_units`(두 번 선언된 기호는 둘 다 거절), 온도 규칙의 거절, `dimension_named`가 시험으로 닫힌다.
3. `NotInThisStage`가 크레이트에서 사라졌고 하류가 그것 없이 통과한다.
4. 핵심 gate가 통과한다(범위의 `crate` 줄로 하류 시험도 돈다).

## 추측 금지

- 문서와 부록이 정하지 않은 단위, 낱말, 비율의 규칙을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N1\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
