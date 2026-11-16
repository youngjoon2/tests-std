# T025 gate의 구조 검사: "개발 전용" 패키지 분류(hilbench 대역 자리)
- task: T025-gate-devonly | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T025-gate-devonly | base: main@ceb4450e7af2a9d55a5610af0ea6b3b2cd5cdd0f | Instruction-Rev: 8

작은 작업이다. hilbench 대역(T023)이 시작되기 전에 main에 있어야 한다. gate는 UI 트랙의 모듈이 아니지만 이 작업은 dev-b가 맡는다(매니저 배치). 대역 패키지 자체를 만드는 일은 T023이다. 이 작업은 gate와 `docs\architecture\overview.md` 5장만 고친다.

## 문제

- hilbench 대역은 "가정 계약대로 응답하는 실행 파일"이다. 다음 두 가지가 지켜져야 한다(`overview.md` 4장의 "개발 전용" 행, 5장 보충, `quality-rules.md` FX-3).
  - 대역은 `hbs_hilbench`의 해석 코드로 응답을 만들지 않는다.
  - 제품 모듈은 대역에 의존하지 않는다.
- 대역은 실행 파일만 있는 새 워크스페이스 패키지로 둔다(T022 결정 b).
  - 그 패키지의 일반 의존에 워크스페이스 패키지가 없으면, bin target은 `hbs_hilbench`를 쓸 수 없다(Cargo는 bin에 dev 의존을 주지 않는다). 그래서 첫째 조건이 컴파일로 강제된다.
  - 계약 시험은 같은 패키지의 integration test로 두고 dev 의존으로 `hbs_hilbench`와 `hbs_catalog`를 쓴다(T024). 다른 패키지의 bin 경로는 Cargo가 시험에 주지 않기 때문이다.
- 지금 gate의 구조 검사(`tools\gate.ps1`의 `Check-Architecture`)로는 이 패키지를 받을 수 없다. 이유는 셋이다.
  - 분류 표에 없는 워크스페이스 패키지는 "Unclassified workspace module"로 거절한다(134행).
  - 내부 의존을 허용 표와 대조할 때 의존의 종류(일반, dev, build)를 가리지 않는다(147~148행). 그래서 "일반 의존은 0개, dev 의존은 둘만"이라는 규칙을 표현할 수 없다.
  - R1(외부 일반 의존 금지)은 순수 계층에만 적용된다. 이 패키지는 순수 계층이 아니다.
- 리뷰와 병합 점검은 main의 gate 사본으로 돈다. 그래서 이 규칙은 T023보다 먼저 main에 있어야 한다(T021과 같은 이유).

## 목표

1. gate가 `hbs_hilbench_double`라는 이름의 워크스페이스 패키지를 "개발 전용"으로 분류하고, 아래 네 규칙을 검사한다.
2. 그 밖의 분류, 허용 표, R1, R2는 지금과 같다.
3. `docs\architecture\overview.md` 5장이 gate와 같은 뜻이다. 5장의 R3에 대역의 fixture에 대한 예외를 적는다.

**"개발 전용"의 네 규칙:**
1. 일반 의존(과 build 의존)에 워크스페이스 패키지가 없다.
2. dev 의존의 워크스페이스 패키지는 `hbs_hilbench`, `hbs_catalog`뿐이다.
3. 어떤 워크스페이스 패키지도 이 패키지에 의존하지 못한다(일반, dev, build 모두).
4. 외부 패키지의 일반 의존(과 build 의존)이 없다. dev 의존의 외부 패키지는 다른 패키지와 같이 라이선스 검사만 받는다.

## 매니저 결정

1. 대역 패키지의 이름은 `hbs_hilbench_double`이다. gate는 이 이름으로 "개발 전용"을 분류한다. 패키지 자체는 T023이 만든다.
2. build 의존은 일반 의존과 같이 금지한다(규칙 1과 4).
3. 외부 패키지의 일반 의존은 지금 0개다. 뒤에 대역이 JSON-RPC를 읽어야 할 때 그 작업이 이 규칙을 바꾼다.

## 필독

- `AGENTS.md` (Instruction-Rev 8. 4절의 규칙, 5절, 6절의 보호 경로)
- `tools\gate.ps1`의 `Check-Architecture`와, 그것이 쓰는 `cargo metadata`의 `resolve.nodes[].deps[].dep_kinds`
- `docs\architecture\overview.md` 4장의 "개발 전용" 행, 5장(R1~R5와 보충)
- `D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md`와 `report-r1.md`(같은 곳을 고친 직전 작업. 확인 방법의 본보기)

## 제약

### 수정 가능 경로
- tools/gate.ps1
- docs/architecture/overview.md

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (`Check-Architecture`의 분류와 의존 검사만)
- docs/architecture/overview.md (5장만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 커밋에서 바뀌지 않는다.

### 범위 밖
- `crates/**` 전부와 루트 `Cargo.toml`. 대역 패키지를 만드는 것은 T023이다.
- gate의 다른 단계(형식, clippy, 시험, 라이선스, 경로)와 다른 모듈의 허용 목록.
- `overview.md`의 다른 장. 4장의 "개발 전용" 행은 이미 있다.
- 대역의 내용(응답, 시나리오, 대역 표시).

### 그 밖의 제약
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5절, 6절).
- 패키지를 이름으로 분류하는 지금의 방식을 따른다. 결정 1의 이름이 아닌 새 패키지는 지금처럼 "Unclassified"로 거절된다.
- 거절 메시지는 어느 패키지의 어느 의존이 어느 규칙을 어겼는지 보인다. 메시지에 규칙 번호나 이름을 넣는다.
- 아래 수용 기준 1~3의 확인은 커밋하지 않는 임시 변경으로 한다. 임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`이 대상이다.
  - 끝나면 되돌리고, 턴을 끝낼 때 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
  - 임시 변경 때문에 외부 패키지를 새로 내려받지 않게 한다. 외부 의존 시험에는 이미 lock에 있는 크레이트를 쓴다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 이 브랜치의 gate는 다음 트리의 구조 검사를 통과시킨다.
   - 대상: `hbs_hilbench_double`라는 이름의 bin 전용 임시 패키지가 있고, 그 dev 의존이 `hbs_hilbench`와 `hbs_catalog`이며, 일반 의존이 없는 트리.
   - 실제 임시 변경으로 보인다.
2. 이 브랜치의 gate는 다음을 각각 거절한다. 실제 임시 변경으로 하나씩 보이고, 메시지가 어긴 규칙을 가리킨다.
   1. 그 패키지의 일반 의존에 워크스페이스 패키지(예: `hbs_hilbench`)가 있음 — 규칙 1
   2. 그 패키지의 dev 의존에 허용 밖의 워크스페이스 패키지(예: `hbs_doc`)가 있음 — 규칙 2
   3. 다른 워크스페이스 패키지(예: `hbs_hilbench`)가 그 패키지에 dev 의존을 가짐 — 규칙 3. 순환이 되어 cargo가 받지 않으면, 순환이 아닌 다른 패키지로 보인다.
   4. 그 패키지에 외부 일반 의존(이미 lock에 있는 크레이트)이 있음 — 규칙 4
3. 결정 1의 이름이 아닌 새 패키지는 지금처럼 "Unclassified"로 거절된다. 실제로 하나를 보인다.
4. 다른 모듈의 허용 목록, 순수 계층의 R1, R2는 바뀌지 않는다. diff로 보이고, 변경 뒤의 트리(임시 변경 없음)에서 gate가 통과한다.
5. 1~3에 쓴 임시 변경, 명령, gate 출력의 해당 줄을 보고서에 붙인다. 되돌린 뒤의 `git status`를 적는다.
6. `docs\architecture\overview.md` 5장에서 다음을 읽을 수 있다. 그림, 규칙 표, 보충이 서로 어긋나지 않는다.
   - "개발 전용" 패키지의 네 규칙과 그 이유(대역이 해석 코드를 쓰지 못하게, 제품이 대역에 의존하지 못하게)
   - 이 패키지는 의존 그림의 제품 계층 밖에 있다는 것
   - R3의 예외: 대역의 fixture에는 hilbench 연동 문자열이 있다. R3은 제품 모듈에 대한 규칙이다.
7. 커밋된 변경은 `tools/gate.ps1`과 `docs/architecture/overview.md` 두 파일뿐이다.

## 추측 금지

- hilbench에 관한 내용은 없다. 이 작업은 저장소의 검사 도구와 구조 문서만 다룬다.
- Cargo의 의존 종류 표기는 이 PC의 `cargo metadata` 출력으로 확인하고 보고서에 그 발췌를 붙인다. `dep_kinds[].kind`가 일반 의존이면 `null`, 개발 의존이면 `"dev"`, 빌드 의존이면 `"build"`다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T025-gate-devonly\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md`
- 창의 마지막 줄: `REPORT T025 r1 <커밋> gate=PASS|FAIL`
