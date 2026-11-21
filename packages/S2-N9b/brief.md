# S2-N9b 2단계 물결 3b: `hbs_plan` 2부 (정적 검사, 사전 점검, 말뭉치의 결합 줄)
- package: S2-N9b | 단계: 2 | 물결: 3b | 차선: N

## 문제

계약 25의 검사 fixture(행 h2: 검사마다 통과·실패·진단, 말뭉치의 `.diag`와 `boot.messages`, 1단계 계획 fixture의 2단계 짝)가 계약 3부로 병합되었다(S2-C3). 결합의 본문은 S2-N9a가 채웠다. 정적 검사와 사전 점검은 아직 골격이다. 이 꾸러미가 그것을 채우고 `hbs_plan`의 마지막 골격을 없앤다. 명령줄의 `check`와 `plan`(S2-N16a), 엔진(S2-N14), G 차선의 분석(물결 3)이 이것을 기다린다.

## 목표

- 계약 25의 "Wave" 둘째 꾸러미(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 4절 계약 25): 정적 검사(부록 A 4.6의 3, `fixtures/s2/checks/`), 말뭉치의 결합 줄과 `boot.messages`, 넘겨받은 검사, 사전 점검. 골격이 사라진다.

## 필독

- `docs\interfaces\hbs_plan.md` 전체(특히 4.10, 4.12, 4.13과 4.13.1~4.13.7, 6~7절의 사전 점검, 12~13절, 15절), `hbs_script.md`(진단의 글), `hbs_catalog.md`, `hbs_bench.md`, `hbs_sim.md`(모델), `demo-pack.md`. 설계 5장, 6.9절.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 4절(특히 4.6의 3, 7, 9, 4.7, 4.8, 4.9).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 4절 계약 25, 7.2절의 S2-N9b 행. `S2-C\decisions.md` 29, 31, 34, 35절.
- `D:\hbstudio-wt\coord\packages\S2-C3\report.md`(행 h1, h2·29c 소절), `S2-N9a\report.md`.

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 기준 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 기준과 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 표지, 정한 읽기를 `hbs_plan.md`에 적는다.
- 넘어온 것:
  - 결정 29절의 5, 35절의 1: 정적 검사의 진단(`left-held`, `stimulus-unconfirmed`, `effective_period`, `needs-hold`, `order-on-word` 등). `order-on-word`는 `hbs_engine/tests/compare`의 사례를 바꾼다(그 파일이 범위에 있다. 바뀐 사례마다 근거를 적는다).
  - 결정 31절의 1: 모델 조건이 사건을 읽으면 사전 점검의 거절이고 모델 파일의 범위를 지닌다. 그 사례를 쓴다.
  - 결정 31절의 3: 진단의 글은 `boot.messages`(설계 6.9절의 글)가 기준이다. `hbs_plan`의 결합 진단 글과, `hbs_script`의 세 글(`tab-in-line`, `window-not-attached`, `orphan-indent`, `crates/hbs_script/src/kind.rs`)을 그 기준에 맞춘다. `hbs_script`에서는 그 세 글과 그것을 고정한 시험의 기대만 고친다.
  - 결정 31절의 4: `hbs_plan.md` 4.13.7절의 읽기 열하나를 15절 표로 옮기고, 12.1, 12.2, 13.3절이 4.13.6절을 가리키게 한다. 결정 35절의 5: 4.12절의 "두 크레이트의 같은 철자" 문단을 지금에 맞춘다. 결정 34절: `hbs_plan.md` 185행 근처의 "나중 꼴은 `ContextMismatch`"를 지금(엔진은 `NotInThisStage`)에 맞추고, `demo-pack.md` 9절과 11절의 "`demo_fan`은 진단 없이 지난다"를 결정 29절의 3(`stimulus-unconfirmed` 경고)에 맞춘다.
  - 결정 35절의 2: `tests/skeleton`이 골격 표식을 찾는 파일 목록에 `fixtures/checks.rs`를 넣는다.
  - **계약 변경**(결정 35절의 3): 프로필 없는 계획에서 위치를 모르는 역할은 빠지지 않고 "모름"으로 남는다. `RoleSafe`에 그 갈래를 더하고 문서와 시험을 쓴다. 하류가 깨지면 그 자리만 가장 작게 맞추고 보고한다.
- 하류(`hbs_engine`, `hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). G 차선의 `hbs_view_source`와 `hbstudio`가 `hbs_plan`을 읽는다: 표면의 다른 변경은 하지 않는다.

- **S2-C3 수정 회차에서 넘어온 것**(결정 39·40절, `S2-C3\report.md`의 "리드에게 요청" 중 수정 회차의 5):
  - `hbs_plan.md` 17절의 넘김: `safe-order-unknown`·`safe-order-incomplete`의 `SafeOrder { profile, role }` 데이터(15절의 71), `suite` 23행의 `stimulus-unconfirmed` 경고(C1, 15절의 68), 프로필 없는 결합의 `left-held`(15절의 69). `role-conflict`의 `File` 데이터(15절의 70).

## 범위 밖

- 엔진, 명령줄(S2-N16a), G 차선의 분석. 결합의 규칙(S2-N9a가 정했다).

## 수용 기준

1. 부록 A 4.6의 3: 1.3절의 정적 검사마다 통과 파일과 실패 파일이 기준 진단과 같다. 종류, 심각도, 층이 손으로 쓴 표와 같다.
2. 말뭉치의 결합 줄이 `boot.diag`, `cycle.diag`와 같고, 진단의 글이 `boot.messages`와 같다.
3. 4.6의 7: `PreflightKind`마다 사례 하나(손으로 지은 입력); 풀리지 않은 줄이 있는 계획은 사전 점검에 닿지 않는다; 말없이 건너뛰는 것이 없다(CHK-3). 모델 조건이 사건을 읽는 사례가 있다.
4. 4.6의 9: 크레이트에 `NotInThisStage`가 없고, `PlanKind::NotSupportedYet`은 코드 명령에만 남으며 그 밖에서 나오지 않는다는 것을 시험이 본다.
5. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 검사 규칙, 진단의 자리, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N9b\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
