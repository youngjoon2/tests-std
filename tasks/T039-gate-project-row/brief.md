# T039 gate의 구조 검사: 모델 계층(`hbs_project`) 행
- task: T039-gate-project-row | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T039-gate-project-row | base: main@383aeb410d6bea633a0fe718c17e7aa5ac36fd98 | Instruction-Rev: 9

작은 작업이다. 모델 계층의 첫 작업(T038, `hbs_project`의 파일 쪽)이 시작되기 전에 main에 있어야 한다. 패키지 자체를 만드는 일은 T038이다. 이 작업은 gate와 `docs\architecture\overview.md` 5장만 고친다.

## 문제

- T038이 새 워크스페이스 패키지 `hbs_project`(모델 계층)를 만든다.
- 지금 gate의 구조 검사(`tools\gate.ps1`의 `Check-Architecture`)로는 이 패키지를 받을 수 없다.
  - 분류 표(`$allowed`)에 순수 계층 넷과 IO 계층 셋, 개발 전용 대역만 있다. 모델 계층 행이 없다.
  - 표에 없는 워크스페이스 패키지는 "Unclassified workspace module"로 거절한다.
- 리뷰와 병합 점검은 main의 gate 사본으로 돈다(`reviewer.md` 3절). 그래서 이 행은 T038보다 먼저 main에 있어야 한다. T025(대역의 분류) → T023(대역)과 같은 순서다.
- overview 5장의 의존 그림은 `모델 hbs_project`를 화살표 없이 적는다. 본문은 "제품 계층의 의존은 아래 줄(더 순수한 계층)로" 향한다고 적는다. gate의 행과 그림이 같은 뜻이 되어야 한다.

## 목표

1. gate가 `hbs_project`라는 이름의 워크스페이스 패키지를 모델 계층으로 분류한다. 허용 의존은 결정 1이다.
2. 그 밖의 분류, 허용 표, R1, R2, 개발 전용 규칙은 지금과 같다.
3. `docs\architecture\overview.md` 5장의 그림과 보충이 gate와 같은 뜻이다.

## 매니저 결정

1. **모델 계층의 허용 의존**은 overview 5장의 그림대로 아래 계층 전부다.
   - 순수 계층 넷: `hbs_doc`, `hbs_catalog`, `hbs_plan`, `hbs_debug`
   - IO 계층 셋: `hbs_rpc`, `hbs_hilbench`, `hbs_agent`
   - 지금의 필요가 아니라 방향 규칙이다. 쓰지 않는 의존은 매니페스트(R5)와 지시서가 막는다.
2. **gpui는 이 작업에서 풀지 않는다.** 지금의 R2 검사는 모든 모듈의 gpui 의존을 실패시킨다. 모델 계층 행에도 그대로 적용된다. gpui를 루트에 넣는 작업(결정 대기 4번 뒤)에서 모델·UI 계층에만 푼다. 행의 주석에 그렇게 적는다.
3. **UI 계층 행(`hbs_ui`, `hbs_shell`, `hbs_view_*`, `hbstudio`)은 더하지 않는다.** gpui를 넣는 작업의 일이다. 그래서 그 이름의 패키지는 지금처럼 "Unclassified"로 거절된다.
4. **담당과 리뷰.** 담당은 dev-a다. 리뷰는 reviewer-hbstudio-1이 gate를 고치는 작업의 절차(main의 사본과 후보 커밋의 사본 둘)로 한다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 4절의 규칙, 5절, 6절의 보호 경로)
- `tools\gate.ps1`의 `Check-Architecture`(`$pure`, `$allowed`, 개발 전용 규칙 1~4, R1, R2와 "Dependency direction" 검사)
- `docs\architecture\overview.md` 4장의 모델 행, 5장(그림, R1~R5와 보충)
- `D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md`와 `report-r1.md`(같은 곳을 고친 작업. 임시 변경으로 확인하는 방법의 본보기)

## 제약

### 수정 가능 경로
- tools/gate.ps1
- docs/architecture/overview.md

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (`Check-Architecture`의 분류 표에 행 하나와 그 주석)
- docs/architecture/overview.md (5장만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 커밋에서 바뀌지 않는다.

### 범위 밖
- `crates/**` 전부와 루트 `Cargo.toml`. `hbs_project` 패키지를 만드는 것은 T038이다.
- gate의 다른 단계(형식, clippy, 시험, 라이선스, 경로)와 다른 모듈의 허용 목록
- R2(gpui)의 변경과 UI 계층 행(결정 2·3)
- `overview.md`의 다른 장

### 그 밖의 제약
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5절, 6절).
- 패키지를 이름으로 분류하는 지금의 방식을 따른다.
- 아래 수용 기준 1~3의 확인은 커밋하지 않는 임시 변경으로 한다. 임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`이 대상이다.
  - 끝나면 되돌리고, 턴을 끝낼 때 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
  - 임시 변경 때문에 외부 패키지를 새로 내려받지 않게 한다. 외부 의존 시험에는 이미 lock에 있는 크레이트를 쓴다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다(`reviewer.md` 3절과 같은 맥락).
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 이 브랜치의 gate는 다음 트리의 구조 검사를 통과시킨다. 실제 임시 변경으로 보인다.
   - `hbs_project`라는 이름의 임시 라이브러리 패키지가 있다.
   - 그 일반 의존이 결정 1의 일곱 가운데 여럿이다. 적어도 `hbs_doc`, `hbs_rpc`, `hbs_hilbench`, `hbs_agent`를 함께 둔다.
   - 같은 임시 패키지가 lock에 이미 있는 외부 크레이트(예: `serde_json`)를 일반 의존으로 가져도 통과한다. R1은 순수 계층에만 적용된다. 외부 의존은 `dependencies.md`와 지시서가 정하고 라이선스 단계가 검사한다.
2. 이 브랜치의 gate는 다음을 각각 거절한다. 실제 임시 변경으로 하나씩 보이고, 메시지가 어긴 규칙을 가리킨다.
   1. 순수 계층 모듈(예: `hbs_doc`)이 `hbs_project`에 의존함 — 의존 방향. 순환이 되어 cargo가 받지 않으면 그 확인에서는 `hbs_project`의 의존을 비운다.
   2. IO 계층 모듈(예: `hbs_rpc`)이 `hbs_project`에 의존함 — 의존 방향
   3. `hbs_project`가 개발 전용 대역(`hbs_hilbench_double`)에 의존함 — 개발 전용 규칙 3
   4. 개발 전용 대역이 dev 의존으로 `hbs_project`를 가짐 — 개발 전용 규칙 2
3. UI 계층의 이름(예: `hbs_ui`)을 가진 임시 패키지는 지금처럼 "Unclassified"로 거절된다(결정 3).
   - 그래서 `hbs_project`가 UI 계층에 의존하는 트리도 그 단계에서 거절된다. UI 행은 gpui를 넣는 작업에서 더해진다.
   - 실제로 하나를 보인다.
4. 다른 모듈의 허용 목록, 순수 계층의 R1, R2, 개발 전용 규칙 1~4는 바뀌지 않는다. diff로 보이고, 변경 뒤의 트리(임시 변경 없음)에서 gate가 통과한다.
5. 1~3에 쓴 임시 변경, 명령, gate 출력의 해당 줄을 보고서에 붙인다. 되돌린 뒤의 `git status`를 적는다.
6. `docs\architecture\overview.md` 5장에서 다음을 읽을 수 있다. 그림, 규칙 표, 보충이 서로 어긋나지 않는다.
   - 모델 계층(`hbs_project`)은 IO 계층과 순수 계층에 의존할 수 있다
   - gpui는 아직 어느 모듈도 쓰지 않으며, R2는 gpui를 넣는 작업에서 모델·UI 계층에 열린다
7. 커밋된 변경은 `tools/gate.ps1`과 `docs/architecture/overview.md` 두 파일뿐이다.

## 추측 금지

- hilbench에 관한 내용은 없다. 이 작업은 저장소의 검사 도구와 구조 문서만 다룬다.
- Cargo의 의존 종류 표기는 이 PC의 `cargo metadata` 출력으로 확인하고 보고서에 그 발췌를 붙인다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T039-gate-project-row\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md`
- 창의 마지막 줄: `REPORT T039 r1 <커밋> gate=PASS|FAIL`
