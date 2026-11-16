# T001 워크스페이스 뼈대와 gate
- task: T001-workspace-gate | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T001-workspace-gate | base: main@e837931fd927a175d2c7202d7269a06e968946de | Instruction-Rev: 2

## 문제

저장소에는 문서만 있다. 두 개발자가 병렬로 일하려면 두 가지가 먼저 있어야 한다.

1. 모듈 경계가 Cargo 매니페스트로 서 있어야 한다. 지금은 `docs\architecture\overview.md` 5장의 의존 규칙(R1~R5)을 어겨도 막을 것이 없다.
2. 모든 작업을 같은 방법으로 검증하는 gate가 있어야 한다(`docs\process\workflow.md` 7절). 지금은 없다.

이 PC에는 검증을 어렵게 만드는 조건이 둘 있다.

- 기본 툴체인이 GNU다. gpui를 쓰지 않는 모듈은 틀린 툴체인에서도 빌드와 테스트가 통과하므로, 경로별 지정이 빠져도 드러나지 않는다.
- 개발자 세션은 승인 절차와 샌드박스 없이 실행된다. 범위 밖 파일이나 보호 경로를 고쳐도 사람이 보기 전에는 걸리지 않는다.

관련 요구: NFR-2, NFR-3, NFR-4 (`docs\spec\requirements.md`).

## 목표

1. gpui를 쓰지 않는 계층(순수, IO)의 모듈이 빈 뼈대로 존재하고, 허용된 의존 방향만 매니페스트에 선언되어 있다.
2. `tools\gate.ps1` 하나로 작업 브랜치 하나를 검증할 수 있다. 개발자, 리뷰어, 매니저가 같은 스크립트를 쓴다.
3. 라이선스와 의존 출처 정책이 기계로 검사된다.

## 필독

- `AGENTS.md`
- `docs\architecture\overview.md` 4~6장
- `docs\architecture\quality-rules.md` (테스트, lint, 줄바꿈, 라이선스 규칙)
- `docs\architecture\dependencies.md`
- `docs\process\workflow.md` 5.1절(지시서 형식), 7절(gate)

## 제약

### 수정 가능 경로
- Cargo.toml
- Cargo.lock
- crates/**
- tools/**
- deny.toml
- .cargo/**
- rustfmt.toml
- clippy.toml

### 이번에 허용하는 보호 경로
- Cargo.toml (루트 워크스페이스를 만든다)
- crates/**/Cargo.toml (모듈 뼈대를 만든다)
- Cargo.lock (처음 생성한다)
- deny.toml (라이선스·출처 정책을 처음 만든다)
- .cargo/** (필요한 경우에만)
- tools/** (gate를 처음 만든다)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음
- gate의 호출 형식은 접점은 아니지만 모든 세션이 쓴다. 보고서에 사용법을 적는다. 매니저가 병합 뒤 `docs\process\workflow.md` 7절에 옮긴다.

### 승인된 의존성 변경
- 없음. 빈 뼈대에 아직 쓰지 않는 외부 크레이트를 미리 넣지 않는다.

### 범위 밖
- gpui 계층(모델, UI, 실행 파일)의 모듈과 gpui 의존. T002(gpui 고정 빌드 스파이크)의 결과가 나온 뒤의 별도 작업이다.
- 제품 로직. 뼈대는 비어 있어도 된다.
- `docs\`, `ops\`, `AGENTS.md`, `CLAUDE.md`, `.gitattributes`, `rust-toolchain.toml`.

### 그 밖의 제약
- gate는 Windows PowerShell 5.1에서 동작하고 ASCII로만 쓴다. `ops\env.ps1`이 확인하는 조건(Rust 1.98.1, MSVC 호스트)을 gate도 스스로 확인한다.
- gate가 판정해야 하는 것: 호스트 툴체인, 형식, clippy 경고 0, 전체 테스트, 라이선스와 출처, 변경이 지시서의 수정 가능 경로 안에 있는지, 허용되지 않은 보호 경로를 건드렸는지, 소스 줄바꿈이 LF인지, 순수 계층이 외부 패키지에 의존하지 않는지(R1).
- 지시서의 "수정 가능 경로"와 "이번에 허용하는 보호 경로"를 gate에 어떻게 알려 줄지는 설계한다. 지시서는 `D:\hbstudio-wt\coord\tasks\<작업>\brief.md`에 있다. 지시서 형식이 gate에 불편하면 보고서에 바꿀 점을 제안한다.
- 리뷰어와 매니저는 다른 worktree에서, main에 있는 gate 사본으로, 작업 커밋이나 시험 병합 결과를 검사한다. 스크립트가 있는 곳과 검사 대상 트리가 달라도 동작해야 한다.
- 검사는 잠금 파일을 바꾸지 않는 방식(`--locked`)으로 한다.
- 모듈 이름이나 나눔을 초안과 다르게 해야 한다고 판단하면 그렇게 하고 보고서에 이유를 적는다.

## 수용 기준

1. 새 PowerShell에서 `.\ops\env.ps1`을 실행한 뒤 gate를 돌리면 이 브랜치에서 통과한다.
2. 틀린 툴체인(GNU 호스트)에서 gate를 돌리면 빌드를 시작하기 전에 실패하고 이유를 말한다.
3. 아래 시험 변경 각각에서 gate가 실패하고, 출력만 보고 무엇이 왜 걸렸는지 알 수 있다. 시험 변경은 커밋하지 않는다.
   - 수정 가능 경로 밖의 파일 변경
   - 지시서가 허용하지 않은 보호 경로 변경
   - 순수 계층 모듈에 외부 크레이트 의존 추가
   - 허용 목록에 없는 라이선스의 의존 추가
   - 테스트 밖의 `unwrap()` 한 줄
   - CRLF로 저장한 소스 파일 하나
4. gate의 종료 코드가 통과와 실패를 구분하고, 실패한 단계를 말한다.
5. `cargo metadata`로 본 모듈 간 의존이 `docs\architecture\overview.md` 5장의 방향 규칙과 맞다. 다른 점이 있으면 보고서에 이유가 있다.
6. 보고서에 gate 사용법, 각 단계가 실제로 실행하는 명령, 3번 시험들의 출력 발췌가 있다.

## 추측 금지

- gpui가 요구하는 의존, patch, rustflags를 이 작업에서 짐작해 넣지 않는다. T002가 확인한다.
- hilbench와 무관한 작업이다. hilbench 관련 내용을 뼈대에 넣지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T001-workspace-gate\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: 이 작업이 만드는 gate. 보고서의 "gate 출력"에 이 브랜치에서 돌린 출력을 그대로 싣는다.
- 창의 마지막 줄: `REPORT T001 r1 <커밋> gate=PASS|FAIL`
