# T044 실행 모델의 시험 보강: 대기 성격이 공급되지 않은 문서의 근거가 그대로인지 (`hbs_plan`의 시험)
- task: T044-plan-basis-test | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T044-plan-basis-test | base: main@af776ea664cc019e93911972f463fe207d20e284 | Instruction-Rev: 9

작은 작업이다. 시험 코드만 고친다. 제품 코드는 바꾸지 않는다.

## 문제

T035(조건 대기의 계획 최대 대기)의 리뷰가 경미한 결함 하나와 관찰 하나를 남겼다(`D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\review-r1.md`의 F1, 관찰 1).

- T035의 수용 기준 7은 "대기 성격이 공급되지 않은 문서의 결과는 지금과 같다"였다. 값 쪽은 시험이 고정한다. 대기 성격을 추론하게 바꾸면 시험 42개가 실패한다. 근거(basis) 쪽은 고정하지 않는다.
- 리뷰의 변이 W13: 슬롯 관측의 근거에 모든 행의 대기 성격 근거(HC-213, 명령 조회 근거)를 합치게 바꿔도 `hbs_plan`의 시험이 모두 통과한다.
  - 그 상태에서는 대기 성격이 공급되지 않은 문서의 모든 슬롯이, 쓰지 않은 가정 HC-213을 근거로 단다.
  - 기존 시험은 근거를 "들어 있는지"로만 확인한다. 그래서 더해진 항목을 잡지 못한다.
- 근거는 화면이 "이 값이 무엇에 기대는가"와 "연동 미검증"을 보이는 재료다(`AGENTS.md` 2절 1·2). 쓰지 않은 가정이 근거에 섞이면 화면이 틀린 출처를 보인다.
- 리뷰의 관찰 1: `tests\conditional_wait.rs`의 이유 확인도 이유가 "들어 있는지"만 본다. 상한의 미확정 이유가 그것 하나뿐인지는 단정하지 않는다.

## 목표

1. 대기 성격이 공급되지 않은 문서에서 슬롯 관측의 근거가 문서가 말한 것 그대로라는 것을 시험이 고정한다. 쓰지 않은 항목이 근거에 더해지면 시험이 실패한다.
2. 조건 대기의 미확정 이유를 확인하는 시험이, 다른 이유가 함께 나오는 변화를 놓치지 않는다.
3. 제품 코드는 바뀌지 않는다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 2절, 9절)
- `D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\review-r1.md`의 변이 표(W13), F1, 관찰 1
- `docs\interfaces\hbs_plan.md`의 조건 대기 절(6.1)과 근거를 설명한 절
- `docs\contracts\assumed-contract.md`의 HC-057·HC-058·HC-059, HC-189, HC-213·HC-214
- `docs\architecture\quality-rules.md` TS-1, TS-5

## 제약

### 수정 가능 경로
- crates/hbs_plan/tests/**
- crates/hbs_plan/fixtures/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 없음(시험만 고친다) | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 제품 코드 전부(`crates/hbs_plan/src`). 새 시험이 제품의 결함을 드러내면 고치지 말고 보고한다.
- 다른 모듈의 시험

### 그 밖의 제약
- **기대값의 원천은 문서다**(TS-5). 근거 목록의 기대는 `docs\interfaces\hbs_plan.md`와 가정 대장에서 정한다. 지금 구현이 내는 것을 그대로 옮겨 적지 않는다. 문서로 정할 수 없는 항목이 있으면 그 항목과 이유를 보고서에 적는다.
- **기존 단정을 약하게 고치지 않는다.** 더하거나 더 엄격하게만 고친다. 기존 시험의 기대값을 바꿔야 하면 무엇을 왜 바꿨는지 보고서에 적는다.
- 시험 입력은 작게 둔다. 값은 손으로 쓴 가짜 값이다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다. gate와 시험은 PowerShell에서 직접 돌린다.

## 수용 기준

1. 대기 성격이 공급되지 않은 문서의 슬롯 관측 근거를 정확히 단정하는 시험이 있다. 더해진 항목이 없다는 것까지 본다. 대상은 적어도 셋이다.
   - 직접 Wait가 든 슬롯
   - Action과 Expect가 든 슬롯
   - 분류가 공급되지 않은 행이 든 슬롯
2. 리뷰의 변이 W13(슬롯 관측의 근거에 모든 행의 대기 성격 근거를 합친다)을 임시로 걸면 그 시험이 실패한다.
   - 임시 변경은 자기 worktree 안에서만 하고, 커밋하지 않고, 원래 바이트로 되돌린다.
   - 실패한 시험의 이름과 메시지, 되돌린 뒤의 `git status`를 보고서에 적는다.
3. 조건 대기 행의 상한이 미확정인 경우마다, 그 이유가 기대한 것 하나뿐임을 단정한다(관찰 1). 이유가 둘 이상인 것이 문서상 맞는 경우가 있으면 그 경우와 근거를 보고서에 적고 그대로 단정한다.
4. 제품 소스의 diff가 없다. 매니페스트와 lock이 그대로다. gate가 통과한다.

## 추측 금지

- hilbench에 관한 새 내용은 없다. 이 작업은 시험의 단정만 다룬다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\brief.md`
- 창의 마지막 줄: `REPORT T044 r1 <커밋> gate=PASS|FAIL`
