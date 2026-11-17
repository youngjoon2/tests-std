# T042 gate의 구조 검사: 지식 통로(`hbs_knowledge_mcp`) 행과 회귀 스크립트 복구
- task: T042-gate-knowledge-row | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/T042-gate-knowledge-row | base: main@__MAIN__ | Instruction-Rev: 10

> 초안 메모(reviewer-hbstudio-2, 2026-11-17. 지시서로 옮길 때 이 인용 블록을 지운다)
> - 이 지시서는 모듈 지도 패치(`notes\drafts\module-map-knowledge.patch`)가 main에 들어간 뒤를 기준으로 쓴다. 그래서 Instruction-Rev가 10이고, `AGENTS.md` 4절과 overview 4·5장은 이 작업이 고치지 않는다.
> - **매니저가 정할 것: 결정 1(허용 의존).** 아래 본문은 권고 (가)로 썼다. 선택지는 셋이다.
>   - (가) 권고. `hbs_knowledge_mcp` = 순수 넷 + `hbs_rpc`. 스냅샷 형식은 이 패키지의 라이브러리에 두고, 쓰는 쪽(`hbs_agent`, `hbs_project`)의 허용 목록에 `hbs_knowledge_mcp`를 더한다.
>     - 이유: 서버가 작게 남는다(ACP 클라이언트와 작업공간 코드가 링크되지 않는다).
>     - 이유: 형식과 실행 인자의 정의가 통로 쪽 한 곳에 있다.
>     - 이유: 줄 단위 JSON-RPC 읽기와 겹친 키 거절을 `hbs_rpc`의 것으로 쓴다(`AGENTS.md` 8절의 중복 구현 금지, FB-9).
>     - 바꾸는 행: 셋(새 행, `hbs_agent`, `hbs_project`).
>   - (나) `hbs_knowledge_mcp` = 순수 넷 + `hbs_rpc`, `hbs_agent`. 형식은 `hbs_agent`에 두고 서버가 그것을 쓴다.
>     - 바꾸는 행: 새 행 하나.
>     - 대가: 서버 실행 파일이 ACP 클라이언트와 작업공간 코드를 함께 링크한다. "서버가 프로세스를 띄우지 않는다"가 매니페스트로 드러나지 않고 검색으로만 확인된다(`hbs_agent`는 `hbs_rpc`로 자식을 띄운다).
>     - 대가: 쓰는 쪽이 `hbs_project`면 형식이 `hbs_agent`에 있는 까닭이 약하다.
>   - (다) `hbs_knowledge_mcp` = 순수 넷만(외부 `serde_json`).
>     - 대가: 서버가 줄 읽기, JSON-RPC 메시지 구분, 겹친 키 거절을 다시 만든다. 중복 구현이다.
>     - 바꾸는 행: 쓰는 쪽 행은 (가)와 같다.
> - (나)나 (다)를 고르면 아래 결정 1, 목표 2, 수용 기준 1·3의 해당 줄과, 모듈 지도 패치의 overview 5장 그림(`hbs_agent ─▶ hbs_knowledge_mcp`)이 함께 바뀐다.
> - 패키지 이름: 매니저의 가칭 `hbs_knowledge_mcp`를 권한다. 하는 일(명령 지식을 MCP로 주는 것)이 이름에 드러나고, 실행 파일 이름이 그대로 `mcpServers`의 `name`·`command`에 쓰인다. 다른 이름을 고르면 패치와 두 지시서의 이름을 함께 바꾼다.
> - `tools\test-gate.ps1`에 새 행의 사례를 더하는 일은 범위 밖으로 두었다(작게 두려고). 더하기를 원하면 수용 기준 5에 한 줄을 더하면 된다.

작은 작업이다. 지식 통로의 첫 작업(T043, 패키지 `hbs_knowledge_mcp`를 만든다)이 시작되기 전에 main에 있어야 한다. 이 작업은 `tools\gate.ps1`과 `tools\test-gate.ps1`만 고친다.

## 문제

- 매니저 결정(`D:\hbstudio-wt\coord\notes\manager-decisions-M5-M7.md` 1.1): 조회 전용 지식 통로는 새 실행 파일 패키지다. 모듈 지도(`AGENTS.md` 4절, `overview.md` 4·5장)와 gate의 행이 먼저이고, T039와 같은 작은 앞 작업으로 한다.
- 모듈 지도에는 매니저의 문서 커밋으로 `hbs_knowledge_mcp` 행이 들어가 있다. overview 5장의 그림은 `hbs_agent ─▶ hbs_knowledge_mcp, hbs_rpc`, `hbs_knowledge_mcp ─▶ hbs_rpc`이고, 보충은 모델 계층이 이 패키지에 의존할 수 있다고 적는다.
- 지금 gate의 구조 검사(`tools\gate.ps1`의 `Check-Architecture`)는 분류 표(`$allowed`)에 없는 워크스페이스 패키지를 "Unclassified workspace module"로 거절한다. 리뷰와 병합 점검은 main의 gate 사본으로 돌므로(`reviewer.md` 3절) 이 행은 T043보다 먼저 main에 있어야 한다. T025 → T023, T039 → T038과 같은 순서다.
- gate의 회귀 스크립트 `tools\test-gate.ps1`이 끝까지 돌지 못한다(`D:\hbstudio-wt\coord\tasks\T039-gate-project-row\review-r1.md`의 "`tools\test-gate.ps1`" 절).
  - 일곱 사례가 통과한 뒤 여덟째(`forbidden-license`)의 준비에서 멈춘다: `error: duplicate key --> crates\hbs_rpc\Cargo.toml:25:2 [dependencies]`.
  - 원인: `Add-RpcFixture`가 `crates/hbs_rpc/Cargo.toml` 끝에 `[dependencies]` 표를 새로 붙인다. 그 매니페스트에는 T014부터 `[dependencies]` 표가 있다.
  - 그래서 돌지 못한 사례가 여덟이다: forbidden-license, private-* 넷, production-unwrap, crlf-source, test-unwrap, baseline.
  - gate를 고치는 작업은 이 스크립트를 끝까지 돌려 회귀를 확인할 수 있어야 한다.

## 목표

1. gate가 `hbs_knowledge_mcp`라는 이름의 워크스페이스 패키지를 지식 통로로 분류한다. 허용 의존은 결정 1이다.
2. 쓰는 쪽 두 모듈(`hbs_agent`, `hbs_project`)의 허용 목록에 `hbs_knowledge_mcp`가 더해진다(결정 1).
3. 그 밖의 분류, 허용 표, R1, R2, 개발 전용 규칙은 지금과 같다.
4. `tools\test-gate.ps1`이 지금의 매니페스트에서 끝까지 돌고, 모든 사례가 뜻한 결과를 낸다.
5. gate의 표와 overview 5장(매니저의 문서 커밋 뒤)이 같은 뜻이다.

## 매니저 결정

1. **허용 의존**(선택 (가)).
   - `hbs_knowledge_mcp`: 순수 계층 넷(`hbs_doc`, `hbs_catalog`, `hbs_plan`, `hbs_debug`)과 `hbs_rpc`.
   - `hbs_agent`: 지금의 것(순수 넷과 `hbs_rpc`)에 `hbs_knowledge_mcp`를 더한다.
   - `hbs_project`: 지금의 것(순수 넷과 IO 셋)에 `hbs_knowledge_mcp`를 더한다.
   - 지금의 필요가 아니라 방향 규칙이다. 쓰지 않는 의존은 매니페스트(R5)와 지시서가 막는다.
   - `hbs_knowledge_mcp`는 `hbs_hilbench`, `hbs_agent`, `hbs_project`에 의존하지 못한다. 에이전트가 띄우는 이 프로세스가 hilbench의 실행 기능에 닿지 않는다는 것을 매니페스트로 보이기 위해서다(`interfaces.md` 4.9, `AGENTS.md` 4절의 규칙 7).
2. **패키지 이름**은 `hbs_knowledge_mcp`다. 지금처럼 이름으로 분류한다.
3. **gpui**: 이 작업에서 풀지 않는다. R2는 지금처럼 모든 모듈의 gpui 의존을 거절한다. 지식 통로는 모델·UI 계층이 아니므로 gpui를 넣는 작업에서도 열리지 않는다. 행의 주석에 그렇게 적는다.
4. **개발 전용 규칙**은 그대로다. 대역의 dev 의존 허용(`hbs_hilbench`, `hbs_catalog`)에 이 패키지를 더하지 않는다.
5. **`tools\test-gate.ps1`의 고침.**
   - 스크립트가 지금의 매니페스트에서 끝까지 돌게 한다.
   - 사례를 더하거나 빼지 않는다. 각 사례가 보려는 것(어느 단계에서 어떤 이유로 실패하거나 통과하는지)은 그대로다.
   - 고치는 방법은 네가 정한다. 같은 종류의 고장(매니페스트의 표가 이미 있음)이 다른 준비 함수에도 있는지 확인하고, 있으면 함께 고친다.
6. **담당과 리뷰.** 담당은 __DEV__다. 리뷰는 reviewer-hbstudio-1이 gate를 고치는 작업의 절차(main의 사본과 후보 커밋의 사본 둘)로 한다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 4절의 표와 규칙 1~7, 5절, 6절의 보호 경로)
- `D:\hbstudio-wt\coord\notes\manager-decisions-M5-M7.md` 1.1·1.2
- `docs\architecture\overview.md` 4장의 `hbs_knowledge_mcp` 행, 5장(그림, R1~R5와 보충)
- `tools\gate.ps1`의 `Check-Architecture`(`$pure`, `$allowed`, 개발 전용 규칙 1~4, R1, R2와 "Dependency direction" 검사)
- `tools\test-gate.ps1` 전부
- `D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md`, `report-r1.md`, `review-r1.md`(같은 곳을 고친 작업. 임시 변경으로 확인하는 방법과 test-gate가 멈춘 기록)

## 제약

### 수정 가능 경로
- tools/gate.ps1
- tools/test-gate.ps1

### 이번에 허용하는 보호 경로
- tools/gate.ps1 (Check-Architecture의 분류 표에 새 행 하나와 그 주석, 결정 1의 두 행에 이름 하나씩)
- tools/test-gate.ps1 (결정 5의 고침)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 커밋에서 바뀌지 않는다.

### 범위 밖
- `crates/**` 전부와 루트 `Cargo.toml`. 패키지를 만드는 것은 T043이다.
- `AGENTS.md`, `docs/**`. 모듈 지도와 overview는 매니저의 문서 커밋으로 이미 들어가 있다. 어긋나는 곳을 찾으면 고치지 말고 보고서에 적는다.
- gate의 다른 단계(형식, clippy, 시험, 라이선스, 경로)와, 결정 1에 적지 않은 모듈의 허용 목록
- R1, R2, 개발 전용 규칙 1~4의 변경
- `tools\test-gate.ps1`에 사례를 더하거나 빼는 일

### 그 밖의 제약
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5절, 6절).
- 수용 기준 1~3의 확인은 커밋하지 않는 임시 변경으로 한다. 대상은 임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`이다.
  - 끝나면 되돌리고, 턴을 끝낼 때 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
  - 임시 변경 때문에 외부 패키지를 새로 내려받지 않게 한다. 외부 의존 시험에는 이미 lock에 있는 크레이트를 쓴다.
- `tools\test-gate.ps1`을 돌리는 것은 이 작업에서 허용한다. 그 스크립트는 돌면서 몇 파일을 임시로 바꾸고 끝에서 되돌린다: `ops/env.ps1`, `crates/hbs_doc/src/lib.rs`, `crates/hbs_doc/Cargo.toml`, `crates/hbs_rpc/Cargo.toml`, 루트 `Cargo.toml`, `Cargo.lock`. worktree 루트의 `gate-outside-probe.txt`와 `target\review-probe`도 만든다.
  - 끝난 뒤 `git status --porcelain`이 비어 있어야 한다.
  - 스크립트가 남긴 `target\review-probe`의 빈 폴더와 기록 `target\gate-tests`는 네가 지운다.
  - 그 스크립트는 그 worktree를 혼자 쓸 때만 돌린다(스크립트 머리의 주석). 같은 worktree에서 다른 cargo를 함께 돌리지 않는다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다(`reviewer.md` 3절과 같은 맥락).
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 이 브랜치의 gate는 다음 트리의 구조 검사를 통과시킨다. 실제 임시 변경으로 보인다.
   - `hbs_knowledge_mcp`라는 이름의 임시 패키지가 있다. 라이브러리와 실행 파일을 함께 가진다.
   - 그 일반 의존에 `hbs_catalog`와 `hbs_rpc`가 있다.
   - 같은 임시 패키지가 lock에 이미 있는 외부 크레이트(예: `serde_json`)를 일반 의존으로 가져도 통과한다.
2. 이 브랜치의 gate는 다음을 각각 거절한다. 실제 임시 변경으로 하나씩 보이고, 메시지가 어긴 규칙을 가리킨다. 순환이 되어 cargo가 받지 않는 경우는 그 확인에서 반대쪽 의존을 비운다(T039와 같다).
   1. `hbs_knowledge_mcp`가 `hbs_hilbench`에 의존함 — 의존 방향
   2. `hbs_knowledge_mcp`가 `hbs_agent`에 의존함 — 의존 방향
   3. `hbs_knowledge_mcp`가 `hbs_project`에 의존함 — 의존 방향
   4. 순수 계층 모듈(예: `hbs_catalog`)이 `hbs_knowledge_mcp`에 의존함 — 의존 방향
   5. `hbs_rpc`가 `hbs_knowledge_mcp`에 의존함, `hbs_hilbench`가 `hbs_knowledge_mcp`에 의존함 — 각각 의존 방향
   6. `hbs_knowledge_mcp`가 개발 전용 대역(`hbs_hilbench_double`)에 의존함 — 개발 전용 규칙 3
   7. 개발 전용 대역이 dev 의존으로 `hbs_knowledge_mcp`를 가짐 — 개발 전용 규칙 2
3. 이 브랜치의 gate는 다음을 통과시킨다(결정 1). 실제 임시 변경으로 보인다.
   - `hbs_agent`가 `hbs_knowledge_mcp`에 의존함
   - `hbs_project`가 `hbs_knowledge_mcp`에 의존함(T038이 병합되어 `hbs_project`가 있으면 그 패키지에, 없으면 임시 패키지로)
4. 다른 모듈의 허용 목록, 순수 계층의 R1, R2, 개발 전용 규칙 1~4는 바뀌지 않는다. diff로 보이고, 변경 뒤의 트리(임시 변경 없음)에서 gate가 통과한다.
5. `tools\test-gate.ps1`이 이 브랜치의 트리에서 끝까지 돈다.
   - 모든 사례가 스크립트가 뜻한 결과를 낸다. 사례 이름과 결과의 목록을 보고서에 붙인다.
   - 지금의 main 트리에서는 `forbidden-license`의 준비에서 멈춘다는 것(고치기 전)도 보고서에 한 줄로 적는다.
   - 끝난 뒤의 `git status --porcelain`이 비어 있다.
6. 1~3에 쓴 임시 변경, 명령, gate 출력의 해당 줄, `cargo metadata`의 `dep_kinds` 발췌를 보고서에 붙인다. 되돌린 뒤의 `git status`를 적는다.
7. 커밋된 변경은 `tools/gate.ps1`과 `tools/test-gate.ps1` 두 파일뿐이다.
8. gate의 표와 overview 5장의 그림·보충이 같은 뜻인지 보고서에 적는다. 어긋나면 고치지 말고 어긋나는 문장을 적는다.

## 추측 금지

- hilbench에 관한 내용은 없다. 이 작업은 저장소의 검사 도구만 다룬다.
- Cargo의 의존 종류 표기는 이 PC의 `cargo metadata` 출력으로 확인하고 보고서에 그 발췌를 붙인다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md`
- 창의 마지막 줄: `REPORT T042 r1 <커밋> gate=PASS|FAIL`
