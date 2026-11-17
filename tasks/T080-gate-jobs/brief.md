# T080 gate의 cargo 병렬 수를 2로 (`tools\gate.ps1`)
- task: T080-gate-jobs | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T080-gate-jobs | base: main@dc082770e7e89074570cd29e8fac019c967c9309 | Instruction-Rev: 12
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 가벼운

## 문제

이 PC는 지금 사용자의 다른 큰 프로그램과 함께 쓰여 메모리 여유가 적다(사용자 2026-11-17 20:5x: "메모리 적당히 써야할듯"). gate는 clippy와 시험에 `-j 4`를 고정해 넘긴다. 개발자 둘과 리뷰어의 gate가 겹치면 메모리가 바닥나, Claude Code가 리뷰어의 실행을 멈춘 일이 두 번 있었다(21:4x, 21:5x). 지금은 리뷰어가 gate 밖에서 같은 프로세스의 `-j`를 낮추는 방식으로 버티고 있다.

## 목표

gate가 cargo에 넘기는 병렬 수를 2로 한다. gate가 검사하는 것과 그 판정은 바뀌지 않는다.

## 제약

### 수정 가능 경로
- tools/gate.ps1

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (cargo의 병렬 수만. 그 밖의 gate 동작은 바꾸지 않는다)

### 승인된 의존성 변경
- 없음

### 그 밖의 제약
- 병렬 수를 설정, 환경 변수, 인자로 바꾸게 하지 않는다. 값 하나로 둔다(새 설정 금지, `AGENTS.md` 3절).
- 다른 단계(형식 검사, 의존성, 경로 검사 등)는 바꾸지 않는다.
- `.ps1`은 ASCII로만 쓴다(`AGENTS.md` 5절).
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나다.

## 수용 기준

1. gate가 cargo에 넘기는 병렬 수가 2다. `git diff`가 그 값의 줄만 바꾼다.
2. 바뀐 gate로 이 작업을 검증해 PASS다. 보고서에 gate의 시간과, 할 수 있으면 바꾸기 전 gate의 시간을 함께 적는다.
3. 커밋된 변경은 `tools/gate.ps1`뿐이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T080-gate-jobs\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T080-gate-jobs\brief.md`
- 창의 마지막 줄: `REPORT T080 r1 <커밋> gate=PASS|FAIL`