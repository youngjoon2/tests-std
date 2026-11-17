# T069 다이어그램 뷰의 리뷰 경미 둘 (`hbs_view_diagram`)
- task: T069-diagram-minors | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T069-diagram-minors | base: main@863639d8bc3f8f79ee30cc2fe1c372b0d3bbb58b | Instruction-Rev: 10

T066 리뷰(reviewer-hbstudio-3, `D:\hbstudio-wt\coord\tasks\T066-diagram-view\review-r1.md`)의 경미 결함 둘을 고친다. 고치는 방법은 네가 정한다.

## 문제

1. 사용자가 읽는 이유 문구 일부가 Rust의 Debug 형식으로 보인다(리뷰의 첫째 경미). 문구는 `docs\spec\ux.md`의 상태 용어를 따른다.
2. 수용 기준 5의 단정 하나가 시험에 없다(리뷰의 둘째 경미).

## 필독

- 위 리뷰 파일의 두 경미 결함
- `D:\hbstudio-wt\coord\tasks\T066-diagram-view\brief.md`의 수용 기준 5

## 제약

### 수정 가능 경로
- crates/hbs_view_diagram/**

### 이번에 허용하는 보호 경로
- 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 그 밖의 제약
- 다른 모듈은 바꾸지 않는다. gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 4`로 돌린다.

## 수용 기준

1. 첫째 경미의 문구가 Debug 형식이 아니다. 그것을 단정하는 시험이 있다.
2. 둘째 경미의 단정이 시험에 있다. 그 단정을 지우거나 동작을 되돌리면 시험이 실패한다.
3. gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T069-diagram-minors\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T069-diagram-minors\brief.md`
- 창의 마지막 줄: `REPORT T069 r1 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.