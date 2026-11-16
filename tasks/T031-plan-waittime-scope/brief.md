# T031 `hbs_plan` 후속: waitTime 검사의 대상에서 키가 없는 분류 미확정 행을 뺀다 (T017 리뷰 F1)
- task: T031-plan-waittime-scope | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T031-plan-waittime-scope | base: main@52910a1c889b02a5fb1bb5ac34527df0fbf68daf | Instruction-Rev: 9

작은 작업이다. T017 r1 리뷰의 경미한 결함 하나를 고친다. 접점 6의 동작 한 곳이 바뀐다.

## 문제

- T017이 넣은 Studio 검사 사실 가운데 "명시한 waitTime" 검사는, 분류가 미확정인 행이면 waitTime 키가 있든 없든 "검사할 수 없음"을 낸다(`D:\hbstudio-wt\coord\tasks\T017-plan-evidence\review-r1.md`의 F1. 접점 문서 `docs\interfaces\hbs_plan.md` 14절의 한 문장도 그렇게 말한다).
- 문서 03 §3 L48은 "명시한 waitTime"만 말한다. 접점 문서도 "waitTime 키가 없는 Wait는 대상 목록에 넣지 않는다"고 한다. 그러면 waitTime 키가 없는 행은 Wait이든 아니든 이 조건에 해당할 수 없다. 분류를 몰라도 판단할 수 있다.
- 지금은 그런 행마다 "검사할 수 없음(분류 이유)"이 하나씩 생긴다. waitTime이 하나도 없는 문서에서도 모르는 명령 행의 수만큼 "waitTime을 검사할 수 없음"이 보이게 된다. "없음"과 "판단할 수 없음"을 섞지 않는다는 T017 지시서의 제약에 어긋난다.
- 리뷰어의 재현
  - 문서: `1,1,FakeUnknown,,0,x` + `1,1,FakeAction,,0,y`. 명령 지식은 `fixtures/relations.rs`의 `snapshot()`.
  - 결과: waitTime 검사의 집계가 해당함 0, 해당하지 않음 0, 검사할 수 없음 1이다. 그 항목의 이유는 명령을 찾지 못함이다. 그 문서에는 waitTime이 하나도 없다.

## 목표

1. waitTime 검사의 "검사할 수 없음"은 명시한 waitTime 키가 있거나, 있는지 정할 수 없는 행에만 생긴다.
2. waitTime 키가 없다고 확정되는 행은 분류와 관계없이 이 검사의 대상이 아니다.
3. 접점 문서가 같은 범위를 말한다.

## 필독

- `AGENTS.md` (Instruction-Rev 9)
- `D:\hbstudio-wt\coord\tasks\T017-plan-evidence\review-r1.md`의 결함 F1과 탐침의 표
- `D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md`의 매니저 결정 2, 수용 기준 6·7, "그 밖의 제약"
- `docs\interfaces\hbs_plan.md` 13~15절
- 문서 03 §3

## 제약

### 수정 가능 경로
- crates/hbs_plan/**
- docs/interfaces/hbs_plan.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_plan.md (waitTime 검사의 대상을 말하는 문장)

### 접점
- 쓰는 접점: 문서(접점 1), 명령 지식(접점 5)
- 제안할 접점: 접점 6의 동작 변경 하나(waitTime 검사의 대상). 공개 표면의 모양은 바꾸지 않는다. 바꿔야 한다고 판단하면 멈추고 보고한다.

### 승인된 의존성 변경
- 없음. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않는다

### 범위 밖
- 자원과 context의 검사, 증거 표현, 실행 계획과 연결의 계산.
- 조건 대기.
- 검사의 집계가 증거의 "검사할 수 없음"을 세지 않는다는 점(리뷰의 관찰). 화면 쪽 요구로 넘겼다.

### 그 밖의 제약
- "waitTime 키가 있는가"의 판정은 T017이 Wait 행에 쓰는 읽기와 같아야 한다. 읽기를 둘로 만들지 않는다.
- 대상에서 빼는 것은 키가 없다고 확정되는 행뿐이다. 키가 있는지 정할 수 없는 행은 "검사할 수 없음"으로 남는다. 예: Params를 읽지 못한 행, 대소문자만 다른 후보 키(Q-43의 미정).
- 이름이나 값의 글자로 분류를 추측하지 않는다(`AGENTS.md` 2절 3번).
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 리뷰어의 재현 입력에서 waitTime 검사의 항목이 하나도 없다. 집계는 셋 모두 0이다.
2. 분류 미확정 행에 명시한 waitTime 키가 있으면(예: `FakeUnknown`의 Params가 `waitTime=0`) 지금처럼 "검사할 수 없음(분류 이유)"이다.
3. 분류 미확정 행에서 키가 있는지 정할 수 없으면 "검사할 수 없음"이고, 이유가 2와 구분된다.
   - 그런 경우가 `hbs_doc`의 읽기에서 실제로 나오는지 확인한다. 나오는 경우를 시험으로 고정한다.
   - 나오지 않는 경우가 있으면 그 이유를 보고서에 적는다.
4. 분류가 Wait인 행의 결과는 T017과 같다(해당함, 해당하지 않음, 검사할 수 없음, 대상 아님). 알려진 Action과 Expect 행의 결과도 T017과 같다.
5. 기존 시험의 기대값은 바뀌지 않는다. 바꿔야 하는 기대값이 있으면 전과 후와 이유를 보고서에 적는다.
6. 1~3을 기대값이 손으로 정해진 시험으로 고정한다. 고치기 전의 코드에서 1의 시험이 실패하는 것을 확인해 보고서에 적는다.
7. 접점 문서 14절이 고친 범위를 말한다. 키가 없다고 확정되는 행은 분류와 관계없이 대상이 아니라는 것과, 키가 있는지 정할 수 없는 행의 처리를 읽을 수 있다.
8. 의존이 바뀌지 않는다. gate가 통과한다.

## 추측 금지

- waitTime 키의 표기 규칙(대소문자, 중복)은 Q-43의 미정 그대로다. 새 규칙을 만들지 않는다.
- hilbench의 build 검사가 분류를 모르는 행을 어떻게 다루는지는 문서에 없다. 그것을 흉내 내지 않는다. 이 검사의 출처는 Studio다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\brief.md`
- 창의 마지막 줄: `REPORT T031 r1 <커밋> gate=PASS|FAIL`
