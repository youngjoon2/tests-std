# T028 gate의 개발 전용 규칙 4: 대역의 외부 일반 의존으로 `serde_json` 하나를 허용
- task: T028-gate-devonly-json | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T028-gate-devonly-json | base: main@27068b11b83f2e147654e1816712d76097314a93 | Instruction-Rev: 9

작은 작업이다. T025가 넣은 개발 전용 규칙 넷 가운데 규칙 4 하나를 바꾼다.

## 문제

- 대역(`hbs_hilbench_double`)은 다음 단계에서 hilbench의 MCP 서버(`mcp serve`. 문서 04 §1, §3)를 흉내 내야 한다. 그러려면 stdin으로 오는 JSON-RPC 요청을 읽고, 요청의 식별자와 메서드에 맞춰 답해야 한다.
- 지금의 개발 전용 규칙 4는 대역의 외부 일반 의존을 0개로 둔다(`docs\architecture\overview.md` 5장, `tools\gate.ps1`의 `Check-Architecture`). 그래서 대역은 JSON을 손으로 읽어야 한다.
- 손으로 쓴 JSON 읽기는 틀리기 쉽다. 대역이 요청을 잘못 읽으면 해석기(`hbs_hilbench`)의 결함이 계약 시험에서 가려질 수 있다.
- 한편 규칙 1은 그대로여야 한다. 대역이 워크스페이스 패키지(`hbs_rpc` 포함)를 일반 의존으로 쓰면, 같은 코드로 만들고 읽게 되어 오독이 시험을 통과한다(5장).

## 목표

1. 대역 패키지가 외부 일반 의존으로 `serde_json` 하나를 가질 수 있다. gate가 그것을 통과시킨다.
2. 그 밖의 외부 일반 의존과 모든 외부 build 의존은 지금처럼 gate가 거절한다.
3. 규칙 1~3, 분류되지 않은 패키지의 거절, 제품 모듈의 허용 목록, R1은 바뀌지 않는다.
4. `overview.md` 5장이 바뀐 규칙과 그 이유를 말한다.

## 매니저 결정

1. 허용하는 것은 패키지 이름 `serde_json`의 일반 의존 하나다(2026-11-17. 대역의 MCP 쪽을 나누면서 정했다).
2. `serde_json`의 build 의존은 허용하지 않는다. dev 의존은 지금처럼 규칙 4의 대상이 아니다(라이선스·출처 검사는 받는다).
3. `serde_json`이 끌어오는 전이 의존은 규칙 4의 대상이 아니다. 지금도 이 검사는 직접 의존만 본다. 라이선스·출처 검사는 지금처럼 전부 받는다.
4. 실제 대역 패키지는 이 작업에서 만들지도 바꾸지도 않는다. 그 패키지를 만드는 작업(T023)은 리뷰 중이고, 이 기준 main에는 그 패키지가 없다. 수용 기준은 T025 때처럼 임시 패키지로 보인다.

## 필독

- `AGENTS.md` (Instruction-Rev 9)
- `docs\architecture\overview.md` 5장
- `tools\gate.ps1`의 `Check-Architecture`
- `D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md`와 `report-r1.md` (임시 변경으로 규칙을 보이는 방법. 같은 방법을 쓴다)
- `docs\architecture\dependencies.md` 1장

## 제약

### 수정 가능 경로
- tools/gate.ps1
- docs/architecture/overview.md

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (`Check-Architecture`의 개발 전용 규칙 4만)
- docs/architecture/overview.md (5장의 개발 전용 규칙 표와 그 둘레의 설명만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 커밋에서 바뀌지 않는다. 수용 기준을 보이는 데 쓰는 임시 변경은 커밋하지 않고 되돌린다.

### 범위 밖
- 대역의 MCP 쪽 구현. 실제 대역 패키지와 그 매니페스트.
- 규칙 1~3과 제품 모듈의 허용 목록의 변경.
- gate의 다른 단계(형식, clippy, 시험, 라이선스, 경로)의 변경.

### 그 밖의 제약
- `.ps1`은 ASCII로만 쓴다(`AGENTS.md` 5절).
- 거절 메시지는 지금처럼 어긴 규칙의 번호와 두 패키지의 이름을 말한다.
- 임시 변경은 자기 worktree 안에서만 한다. 임시 패키지나 임시 의존 때문에 `Cargo.lock`이 바뀌면 그것도 되돌린다.
- 새 외부 패키지를 내려받지 않는다. 임시 변경에는 이미 lock에 있는 크레이트만 쓴다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 이 브랜치의 gate는 다음 트리의 구조 검사를 통과시킨다. 실제 임시 변경으로 보인다.
   - 대상: `hbs_hilbench_double`라는 이름의 bin 전용 임시 패키지가 있고, 일반 의존이 `serde_json` 하나이며, dev 의존이 `hbs_hilbench`, `hbs_catalog`, `serde_json`인 트리.
2. 이 브랜치의 gate는 다음을 각각 거절한다. 실제 임시 변경으로 하나씩 보이고, 메시지가 규칙 4를 가리킨다.
   1. 그 패키지에 `serde_json`이 아닌 외부 일반 의존(이미 lock에 있는 크레이트)이 있음
   2. 그 패키지에 `serde_json`의 build 의존이 있음
3. 규칙 1~3은 바뀌지 않는다. diff로 보이고, 다음 둘을 실제 임시 변경으로 다시 보인다.
   1. 규칙 1의 거절: 그 패키지의 일반 의존에 워크스페이스 패키지가 있음
   2. 규칙 3의 거절: 다른 워크스페이스 패키지가 그 패키지에 의존함
4. 제품 모듈의 허용 목록, R1, 분류되지 않은 패키지의 거절은 바뀌지 않는다. diff로 보이고, 변경 뒤의 트리(임시 변경 없음)에서 gate가 통과한다.
5. 1~3에 쓴 임시 변경, 명령, gate 출력의 해당 줄을 보고서에 붙인다. 되돌린 뒤의 `git status`를 적는다.
6. `docs\architecture\overview.md` 5장에서 다음을 읽을 수 있다. 규칙 표와 둘레의 설명이 서로 어긋나지 않는다.
   - 규칙 4: 외부 일반 의존은 `serde_json`만 허용하고, 외부 build 의존은 두지 않는다.
   - 이유: 대역의 MCP 쪽이 JSON-RPC 요청을 읽어야 하고, 손으로 쓴 읽기는 해석기의 결함을 가릴 수 있다.
   - 그대로인 것: 대역은 워크스페이스 패키지(`hbs_rpc` 포함)를 일반 의존으로 쓰지 않는다. 해석기의 코드로 응답을 만들지 않는다.
7. 커밋된 변경은 `tools/gate.ps1`과 `docs/architecture/overview.md` 두 파일뿐이다.

## 추측 금지

- hilbench의 MCP 서버가 쓰는 프로토콜 개정이나 메시지 형태에 대해 이 작업이 정하는 것은 없다. 5장에 그런 사실을 적지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md`
- 창의 마지막 줄: `REPORT T028 r1 <커밋> gate=PASS|FAIL`
