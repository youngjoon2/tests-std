# T084 명령 카드 조회(M2-D의 모델): 명령의 KB 카드를 설치본에서 받기 (`hbs_project`, 접점 2에 더하기)
- task: T084-kb-card | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T084-kb-card | base: main@8fb66577a2be3044b82d2908387734cd1f6b069c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 T074(명령 지식 공급)와 T078(P11 계약)이 있다. M2-D(명령 설명 패널, 같은 폴더의 `M2D-brief.md`)의 앞 작업이다. 뷰는 IO 계층을 참조하지 않으므로(R4) KB 조회는 모델이 한다.

## 문제

1. **명령의 KB 본문을 받을 모델이 없다**(CAT-3).
   - 명령 지식 공급(T074)은 capabilities, catalog, KB status 셋만 조회한다(`KnowledgeQuery::{Capabilities, Catalog, KbStatus}`).
   - catalog의 `Command.kb_cards`는 지금 계약에서 늘 "제공 안 됨"이다.
2. **지금 표면**(main의 코드와 대조했다)
   - **공급**(접점 2 문서 13절)
     - `KnowledgeSupply::new(settings, workspace, cx)`, `with_backend(.., backend, ..)`(프로세스 없는 시험의 주입 자리)
     - `snapshot() -> KnowledgeSupplySnapshot { state, loaded: Option<Arc<LoadedKnowledge>>, failure, flight, .. }`
     - `LoadedKnowledge { source: KnowledgeSource { executable, root, .. }, catalog, snapshot, surrogate, contracts }`
   - `KnowledgeBackend::query(source, KnowledgeQuery) -> QueryFuture`는 백그라운드에서 한 번에 한 조회를 돈다.
   - **클라이언트**(접점 7)
     - `Query::KbGet { id }`, `KbId::supplied(value)`, `KbId::for_command(name)`. 뒤의 것은 `cmd:` 접두사를 붙이는 HC-162의 미검증 일반화이고, 그 근거가 조회의 모든 근거에 들어간다.
     - `Reply::KbGet`은 접점 5의 `KbCard { id, body, sources, coverage }`, `Continuation { next_part, next_offset }`(원문), `Evidence`다.
   - **이어 읽기는 하지 않는다**(가정 목록 14.4절, HC-203). 호출 인자가 정해지지 않았다(Q-05). `next_part`·`next_offset` 가운데 하나라도 있으면 카드는 "부분"이고 원문을 보존한다.
   - **catalog**: `Catalog::lookup(&str) -> Lookup::{Missing, Unique(CommandMatch), Ambiguous(Vec<CommandMatch>)}`(접점 5 문서 3절)
   - **대역**
     - 정상 시나리오의 `kb get`은 요청한 id와 상관없이 id `cmd:ExpectCanRx`의 가짜 카드 하나를 준다.
     - `next-offset`·`next-part` 시나리오는 부분 카드를 준다(대역 README).

정해진 것(다시 정하지 않는다)
- **이어 읽기 호출을 하지 않는다**(HC-203, 14.4절). "부분"을 "전부"로 보이지 않는다.
- **이름으로 카드 id를 정하는 것은 HC-162의 미검증 일반화다.** 쓴다면 그 근거를 붙인다. alias로 id를 만들지 않는다(HC-162 미정).
- **hilbench 프로세스를 강제로 끝내지 않는다. 같은 요청을 다시 보내지 않는다**(`AGENTS.md` 3절).
- **시작이 hilbench를 기다리지 않는다**(PF-5). 카드 조회는 명시적인 요청이 있을 때만 한다.

## 목표

1. 화면이 명령 하나의 KB 카드를 요청하고, 그 상태(조회 중, 받음, 실패, 사용 불가)와 결과를 관찰한다.
2. 결과는 그것을 받은 지식(출처·대역)에 묶인다. 지식이 바뀌면 앞 결과가 지금 것으로 보이지 않는다.
3. 프로세스 없는 시험으로 모든 갈래를 확인한다.

## 매니저 결정

1. **무엇을 요청하나**
   - 요청은 지금 불러온 지식(`LoadedKnowledge`)의 catalog에서 `lookup`이 `Unique`인 명령의 **이름**이다.
   - 모델이 `KbId::for_command(이름)`으로 id를 만든다(HC-162).
   - Missing·Ambiguous·지식 없음이면 조회하지 않고, 그 사실을 "사용 불가"의 이유로 돌려준다.
2. **조회의 자리**
   - 불러온 지식의 `KnowledgeSource`(실행 파일과 작업 폴더)로 한다.
   - 공급과 같은 backend 주입 자리를 쓴다. 시험은 프로세스 없이 응답을 준다.
   - 공급의 세 조회 순서와 그 동작은 바꾸지 않는다. 예를 들어 `KnowledgeQuery::ALL`로 도는 시작 조회에 카드 조회가 끼지 않는다.
   - 공급의 조회가 진행 중일 때 카드 조회를 어떻게 줄 세울지는 네가 정해 적는다. 프로세스를 동시에 여럿 띄우지 않는다.
3. **결과와 묶임**
   - 받음:
     - `KbCard`(id, body, sources, coverage)와 이어 읽기 원문
     - 요청한 id와 응답의 id. 둘이 다르면 다른 채로 둔다(대역의 정상 시나리오가 그렇다)
     - 근거: 조회의 `Evidence`, HC-162, HC-203
   - 실패: 접점 7의 오류 종류와 원문을 그대로 담는다. "카드 없음"인지는 오류가 말하는 만큼만이다.
   - 결과는 요청 때의 `LoadedKnowledge`의 정체(Arc)와 이름에 묶인다.
     - 지식을 다시 불러오면 앞 결과는 낡음이다. 지금 결과로 보이지 않는다.
     - 같은 지식과 같은 이름의 결과는 다시 조회하지 않고 다시 쓴다. 그 묶음의 수명과 상한은 네가 정해 적는다(ST-3).
4. **여러 요청**
   - 화면은 선택을 빠르게 바꿀 수 있다. 진행 중 조회는 끝까지 기다리고 그 결과를 묶음에 남긴다. 기다리는 요청은 가장 마지막 하나만 둔다.
   - 같은 요청을 다시 보내지 않는다.
5. **표면과 문서**
   - 공급(`KnowledgeSupply`)에 더하거나 형제 서비스를 둘지는 네가 정한다. 기존 공개 서명은 더하기만 한다.
   - 접점 2 문서 13절에 "명령 카드 조회"를 더한다. 적을 것: 요청, 상태, 묶임과 낡음, 이어 읽기를 하지 않는 것, 대역의 같은 카드, 비용, 호출자가 가정하면 안 되는 것
6. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench 프로세스·재전송), 4절 규칙 3·4, 8절, 9절
- `docs\01_개발_범위와_사용자_경험.md` §5, `docs\04_CLI_MCP_연동_핵심.md` §1·§2
- `docs\contracts\assumed-contract.md` HC-011·HC-012·HC-161·HC-162·HC-203, 14.4절
- `docs\interfaces\hbs_hilbench.md` 2절, 3절, 5절
- `docs\interfaces\hbs_catalog.md` 2절(KbCard·Coverage), 3절(lookup)
- `docs\interfaces\hbs_project.md` 13절 전부
- `crates\hbs_hilbench_double\README.md`(kb get과 부분 시나리오)
- `docs\architecture\quality-rules.md`: PF-3·PF-4·PF-5, ST-3, FB-1, TS-1·TS-6

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (13절에 "명령 카드 조회"를 더한다. 앞 작업이 쓴 절은 그대로)

### 접점
- 쓰는 접점: hilbench 클라이언트(접점 7: `KbGet`, `KbId`), 명령 지식(접점 5: lookup, KbCard)
- 제안할 접점: 접점 2에 명령 카드 조회(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- 화면(M2-D)
- 이어 읽기 호출, KB search, 카드의 본문 해석(절 제목·필수 Params 뽑기. 14.4절)
- 프로필(P9)

### 그 밖의 제약
- **포그라운드**(PF-3): 조회와 결과 해석은 백그라운드다. 포그라운드는 게시와 상태 교체만 한다.
- **폴링하지 않는다**(PF-4). 시간이 지나도 다시 조회하지 않는다.
- **숨은 fallback이 없다**(FB-1)
  - 실패를 빈 카드로 바꾸지 않는다.
  - "부분"을 "전부"로 보이지 않는다.
  - 응답 id를 요청 id로 고쳐 쓰지 않는다.
- **시험**: 실제 hilbench, 네트워크, sleep을 쓰지 않는다(TS-6). backend 주입으로 응답을 준다. 순서는 시험 실행기로 제어한다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 공급의 기존 동작과 시험이 그대로다.
2. Unique인 명령의 카드 요청이 조회 중 → 받음이 되고 body·sources·coverage가 그대로다. 근거에 HC-162·HC-203이 있다.
3. 부분 카드(`next_offset`, `next_part` 각각)는 "부분"이고 이어 읽기 원문이 보존된다. 두 번째 조회가 없다.
4. 응답 id가 요청 id와 다르면 둘 다 그대로 남는다.
5. Missing·Ambiguous·지식 없음은 조회 없이 사용 불가와 이유다.
6. 실패: 오류 응답과 실행 실패가 각각 접점 7의 종류와 원문으로 남는다.
7. 묶임
   - 같은 지식·같은 이름은 다시 조회하지 않는다.
   - 지식을 다시 불러오면 앞 결과는 낡음이다.
8. 여러 요청: 조회 중에 셋을 요청하면 진행 중 하나와 마지막 하나만 조회된다. 가운데 것은 조회되지 않는다.
9. 프로세스를 동시에 둘 이상 띄우지 않는다. 공급의 세 조회와 겹치는 경우를 시험한다.
10. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 카드 id 규칙(`cmd:`+이름)이 확인됐다고 쓰지 않는다(HC-162).
- 받은 카드가 그 명령의 전부라고 쓰지 않는다. "전부"는 이어 읽기 키가 없다는 뜻일 뿐이다(HC-203).
- 대역의 카드가 실제 명령의 설명이라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T084-kb-card\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T084-kb-card\brief.md`
- 창의 마지막 줄: `REPORT T084 r1 <커밋> gate=PASS|FAIL`
