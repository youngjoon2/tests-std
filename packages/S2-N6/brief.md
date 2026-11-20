# S2-N6 2단계 물결 2a: `hbs_catalog` (타입 파일 전체, 그룹, 레지스트리, 검색)
- package: S2-N6 | 단계: 2 | 물결: 2a | 차선: N

## 문제

계약 24(타입 모델과 std 팩)와 계약 26(레지스트리), 계약 30(demo 팩)이 `hbs_catalog`의 표면, fixture, 자료 파일과 함께 병합되었다(S2-C2). 크레이트의 본문은 아직 1단계의 부분 복호와 골격(`NotInThisStage`), 과도기 표지(`NotSupportedYet`)다. 이 꾸러미가 본문을 채운다. 물결 2b(`hbs_files`)와 물결 3a(`hbs_plan`, `hbs_sim`)가 이것을 기다린다.

## 목표

- 계약 24와 26이 `hbs_catalog`에 준 동작이 진짜 본문이다: 타입 파일 전체의 복호와 발견, 단위 선언, 쌍둥이 자료, 그룹 명령과 그 효과, 레지스트리 짓기(선택, 고정, 충돌), 검색.
- 크레이트의 `NotInThisStage`와 `NotSupportedYet`가 사라진다.

## 필독

- `docs\interfaces\hbs_catalog.md` 전체, `hbs_schema.md`(단위와 차원, `with_units`), `hbs_script.md`(그룹 파일과 조건), `demo-pack.md`.
- `D:\hbstudio-wt\coord\packages\S2-C\part-data.md`(부록 B): D-3.1~D-3.3, D-3.5, D-3.7, D-3.9의 둘째 항목, D-4 전체, D-5.2. 부록의 `S2-D1`이 이 꾸러미다.
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절(W-1~W-4), 7.2절의 S2-N6 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 23절과 그 앞의 결정 가운데 `hbs_catalog`에 닿는 것.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`: 행 d2, f, g의 "계획과 달라진 곳"과 문서의 "계획의 글자보다 더 정한 것"(`hbs_catalog.md` 22절, 23.12절). 계획과 다르면 병합된 계약이 지금의 main이다.

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 fixture와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 표지, 이 꾸러미가 정한 읽기를 `hbs_catalog.md`에 적는다(그 밖의 문장은 고치지 않는다).
- 결정 23절에서 이 꾸러미로 넘어온 것:
  - 이 꾸러미의 시험이 `build(parts_two_dimensions(), ..) == registry_two_dimensions()`를 견준다(`hbs_catalog.md` 23.11절).
  - "모름" 낱말의 규칙은 DUT 모델의 조건에만 걸린다(OD-33). `hbs_catalog.md` 16.8절의 "쌍둥이와 DUT 모델의 `when`" 문장을 그 읽기로 좁힌다.
- 하류(`hbs_plan`, `hbs_sim`, `hbs_files`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). 하류가 새 답 때문에 바뀌어야 하면 그 자리를 고치지 않고 보고한다. 계약이 이 꾸러미에 넘긴 1단계 시험의 기대만 고치고, 고친 시험마다 근거(계약 절)를 보고서에 적는다.
- 같은 main에서 S2-N7(`hbs_bench`)과 `hbs_workspace`의 계약 꾸러미가 다른 worktree에서 돈다. 범위가 겹치지 않는다.

## 범위 밖

- `hbs_bench`(S2-N7), `hbs_files`의 적재기(S2-N8), `hbs_sim`의 쌍둥이 해석기(S2-N10), 계약 25의 검사(S2-C3, S2-N9a/b).

## 수용 기준

1. std 팩의 여섯 타입 파일과 demo 팩의 타입 파일이 복호되어 fixture와 같다. 새 진단 종류마다 사례가 하나 있다(종류, 자리). 어느 입력도 `not-supported-yet`을 내지 않는다.
2. relay와 debugger의 `effect_of`와 `safe_for` 표, std 여섯 타입이 짓는 멤버 명령이 계약 문서의 표와 같다. 그룹 명령의 효과는 그룹마다 한 번 계산되고, 중첩 호출, 재귀, 풀리지 않는 줄의 사례가 있다. 쌍둥이가 빠진 타입은 `twin-incomplete`다.
3. 레지스트리 짓기: 선택, 고정, 충돌의 표가 시험이다. 두 팩과 충돌 fixture가 계약 26의 기대와 같다. 레지스트리 내용 다이제스트가 손으로 계산한 기대와 같다.
4. 검색의 속성 시험과 검색 표가 통과한다.
5. 크레이트에 `NotInThisStage`와 `NotSupportedYet`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 복호 규칙, 효과 계산, 검색 순서를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N6\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
