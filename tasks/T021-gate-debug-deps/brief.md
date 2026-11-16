# T021 gate의 의존 방향 표: `hbs_debug`가 `hbs_doc`과 `hbs_catalog`에 의존할 수 있게
- task: T021-gate-debug-deps | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T021-gate-debug-deps | base: main@e22c30300a2275032da09b28b9f61931de6aa76c | Instruction-Rev: 8

작은 작업이다. 다음 작업(T019 계획 재생, `hbs_debug`)이 시작되기 전에 main에 있어야 한다.

## 문제

- gate의 구조 검사(`tools\gate.ps1`의 의존 방향 표)는 작업공간 안에서 `hbs_debug`가 `hbs_plan`에만 의존하게 한다. 일반 의존과 dev 의존을 가리지 않고 거절한다.
- 다음 작업에서 `hbs_debug`는 두 가지가 필요하다.
  - breakpoint가 문서의 행을 가리킨다(`docs\architecture\interfaces.md` 4.8). 행의 식별자는 `hbs_doc`의 것이고 `hbs_plan`은 그것을 다시 내보내지 않는다.
  - 시험이 실행 계획을 만들려면 문서와 명령 지식을 써야 한다.
- 리뷰와 병합 점검은 main의 gate 사본으로 돈다(`docs\process\workflow.md`). 그래서 이 표는 그 작업보다 먼저 main에서 바뀌어야 한다. 작업 브랜치에서 함께 고치면 리뷰의 gate가 실패한다.

## 목표

1. gate가 `hbs_debug` → `hbs_doc`, `hbs_debug` → `hbs_catalog` 의존을 받아들인다. `hbs_debug` → `hbs_plan`은 그대로다.
2. 그 밖의 방향과 규칙은 지금과 같다.
3. `docs\architecture\overview.md` 5장이 gate와 같은 뜻이다.

## 매니저 결정

- `hbs_debug`는 `hbs_plan`, `hbs_doc`, `hbs_catalog`에 의존할 수 있다. 역방향은 없다.
- 근거: 셋 다 순수 계층이고, `hbs_debug`의 허용된 의존인 `hbs_plan`이 이미 기대는 모듈이다. 계층을 거스르지 않고 순환이 생기지 않는다.

## 필독

- `AGENTS.md` (Instruction-Rev 8. 4절의 규칙, 5절, 6절의 보호 경로)
- `tools\gate.ps1`의 구조 검사 부분
- `docs\architecture\overview.md` 5장

## 제약

### 수정 가능 경로
- tools/gate.ps1
- docs/architecture/overview.md

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (구조 검사의 의존 방향 표에서 `hbs_debug`의 허용 목록만)
- docs/architecture/overview.md (5장의 의존 방향 설명만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 커밋에서 바뀌지 않는다

### 범위 밖
- `crates/**` 전부. `hbs_debug`에 실제 의존을 더하는 것은 다음 작업이다.
- gate의 다른 단계, 다른 모듈의 허용 목록, 일반 의존과 dev 의존을 가르는 방식.
- `overview.md`의 다른 장.

### 그 밖의 제약
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5절, 6절).
- 아래 수용 기준 1~2의 확인은 커밋하지 않는 임시 변경으로 한다. 끝나면 되돌리고, 턴을 끝낼 때 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 이 브랜치의 gate는 `hbs_debug`가 `hbs_doc`이나 `hbs_catalog`에 일반 의존 또는 dev 의존을 가진 트리를 의존 방향으로 거절하지 않는다. 실제로 그런 트리(임시 변경)에서 구조 검사가 통과하는 것을 보인다.
2. 이 브랜치의 gate는 표가 허용하지 않는 방향을 지금처럼 거절한다. 적어도 하나를 실제로 보인다(순환이 아니어서 cargo가 받아들이는 방향으로).
3. 순수 계층의 외부 일반 의존 거절(R1)과 다른 모듈의 허용 목록은 바뀌지 않는다. diff로 보인다.
4. 1과 2에 쓴 명령과 gate 출력의 해당 줄을 보고서에 붙인다. 임시 변경이 무엇이었는지와 되돌린 뒤의 `git status`를 적는다.
5. `docs\architecture\overview.md` 5장에서, `hbs_debug`가 `hbs_plan`, `hbs_doc`, `hbs_catalog`에 의존할 수 있고 역방향은 없다는 것을 읽을 수 있다. 그림과 본문이 서로 어긋나지 않는다.
6. 커밋된 변경은 `tools/gate.ps1`과 `docs/architecture/overview.md` 두 파일뿐이다. 변경 뒤의 트리에서 gate가 통과한다.

## 추측 금지

- hilbench에 관한 내용은 없다. 이 작업은 저장소의 검사 도구와 구조 문서만 다룬다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md`
- 창의 마지막 줄: `REPORT T021 r1 <커밋> gate=PASS|FAIL`
