# T120 결과 문구 후속: 행 잇기 낱말을 ux에 맞추고 T116 리뷰의 경미 셋을 닫는다 (`hbs_project`)
- task: T120-result-text-followup | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T120-result-text-followup | base: main@4cc279b5ec6ae5dbef27ada922b7fcbc55d05a60 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 가벼운
- 매니저(11:5x): 작은 후속이다. 매니저가 직접 썼다. AI-2a(변경 제안 검토 모델)는 T118이 병합된 뒤에 보낸다. 그 사이에 이 작업을 한다.

## 문제

T116(main 4cc279b에 병합)의 리뷰 `D:\hbstudio-wt\coord\tasks\T116-result-text\review-r1.md`가 남긴 것 넷이다. 결함의 실패 방식과 재현은 그 파일의 "결함"과 "지시서의 문제" 절에 있다. 여기서는 요약만 적는다.

1. **행 잇기 낱말(리뷰의 지시서 문제 1).** 모델이 준비한 RESULT 줄의 행 잇기 문구는 "이은 행 / 모호: 후보 N개 / 슬롯만: 행 N개 / 찾지 못함"이다. `docs\spec\ux.md` 2절 [요구]는 "정확 / 모호(후보 목록) / 슬롯까지 / 없음"이고, 검사 패널과 접점 18절도 그 낱말을 쓴다. 같은 사실이 화면마다 다른 낱말로 보일 수 있다. T116 지시서 결정 2 ③의 낱말이 틀렸던 것이고 개발자의 결함이 아니다.
2. **F1.** 다시 잇기가 대기하는 동안 게시된 결과가 파일 상태(읽는 중)와 다른 문구를 보여도 시험이 잡지 못한다(변이 T4).
3. **F2.** 끝난 RESULT 요청 항목이 다음 명시적 동작에서 치워지지 않아도 시험이 잡지 못한다(변이 T7, 접점 22.7절).
4. **F3.** job 상태를 넷으로 가르는 같은 규칙이 두 곳에 따로 있다. 한쪽만 바뀌면 결과 단계의 갈래와 실행 기록의 갈래가 어긋난다(`AGENTS.md` 8절).

## 목표

- 모델이 준비하는 행 잇기 문구가 ux.md 2절의 네 낱말(정확 / 모호와 후보 수 / 슬롯까지와 행 수 / 없음)을 쓴다. 후보 수와 행 수처럼 지금 문구가 싣는 사실은 그대로 싣는다.
- F1·F2는 리뷰의 변이(T4, T7)를 넣으면 실패하는 시험이 있다.
- F3의 규칙은 한 곳에만 있고, 결과 단계와 실행 기록이 그 한 곳을 쓴다.

## 필독

- 위 리뷰 파일의 "결함", "지시서의 문제", "관찰" 절
- `docs\spec\ux.md` 2절(위치 찾기 결과의 표시)과 3절(고정 어휘)
- `docs\interfaces\hbs_project.md` 18절(행 잇기), 20.6절, 22.7절
- T116 보고 `D:\hbstudio-wt\coord\tasks\T116-result-text\report-r1.md`의 "갈래별 문구와 근거" 표

## 제약

### 수정 가능 경로
- crates/hbs_project/src/results.rs
- crates/hbs_project/src/results/**
- crates/hbs_project/src/run/results.rs
- crates/hbs_project/src/run_control.rs
- crates/hbs_project/src/run_control/**
- crates/hbs_project/tests/results_text.rs
- crates/hbs_project/tests/run_control_results.rs
- crates/hbs_project/fixtures/results.rs
- crates/hbs_project/fixtures/run_control.rs
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (20.6절과 22.7절에서 행 잇기 문구를 적은 줄만)

### 접점
- 공개 표면(타입, 필드, 메서드의 이름과 꼴)을 바꾸지 않는다. 같은 때 T119(dev-b, `hbs_view_run`)가 T116의 표면을 쓰고 있다. 바뀌는 것은 행 잇기 문구의 글자와 내부 구현뿐이다.
- 같은 때 T118(리뷰 중)이 `hbs_project`의 대화 모듈을 바꿨다. 대화 모듈은 건드리지 않는다.

### 승인된 의존성 변경
없음. 매니페스트와 `Cargo.lock`은 그대로다.

### 범위 밖
- 검사 패널(`hbs_view_problems`)과 실행 패널(`hbs_view_run`)의 문구. 두 뷰는 순수 계층의 행 찾기 결과에 ux 낱말을 직접 붙인다.
- 리뷰의 "관찰"(결함 아님) 항목. 고치지 않는다. 시험을 더하다 관찰이 결함으로 드러나면 보고서에 적는다.
- 결과 단계의 다른 문구.

### 그 밖의 제약
- gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 기존 시험의 단정을 약하게 하지 않는다. 행 잇기 문구를 단정하는 기존 시험은 새 낱말로 바꾼다. 그 밖의 단정은 그대로다.
- 시험에서 hilbench, 네트워크, 장비, sleep을 쓰지 않는다. 실제 창, 데스크톱 입력, 화면 읽기를 쓰지 않는다.

## 수용 기준

1. RESULT 줄의 행 잇기 결과 넷(정확, 모호, 슬롯까지, 찾지 못함)마다 준비된 문구가 ux.md 2절의 낱말로 시작한다. 모호는 후보 수를, 슬롯까지는 행 수를 지금처럼 싣는다. 이를 단정하는 시험이 gate에서 돈다.
2. 접점 문서 20.6절과 22.7절의 행 잇기 문구가 1과 같다.
3. 리뷰의 변이 T4(다시 잇기의 읽는 중 게시에서 문구 준비를 빼기)를 넣으면 실패하는 시험이 있다. 대기 중 게시의 파일 상태, 결과 문구의 종류, 이유 목록이 서로 맞는지 본다.
4. 리뷰의 변이 T7(새 요청 때 끝난 항목을 거르는 처리를 빼기)을 넣으면 실패하는 시험이 있다. 끝난 항목이 다음 명시적 동작 뒤에 남지 않는지 본다.
5. job 상태 네 갈래의 규칙이 한 곳에 있다. 결과 단계의 갈래와 실행 기록의 갈래가 그 한 곳에서 나온다. 네 갈래(제공 안 됨, active, terminal, 이 버전이 모르는 값) 모두에서 둘이 같은지 보는 시험이 있다.
6. 보고서에 변이 T4·T7을 넣었을 때 실패한 시험 이름과, 되돌린 뒤 통과한 것을 적는다.

## 추측 금지

이 작업은 hilbench의 새 사실을 다루지 않는다. 문구를 고치다 문서 01~05에 없는 hilbench 사실이 필요해지면 멈추고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T120-result-text-followup\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md`
- 창의 마지막 줄: `REPORT T120 r1 <커밋> gate=PASS|FAIL`
