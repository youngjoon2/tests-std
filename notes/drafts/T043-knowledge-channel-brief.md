# T043 지식 통로: 조회 전용 MCP 서버와 명령 지식 스냅샷 (`hbs_knowledge_mcp`, 새 접점)
- task: T043-knowledge-channel | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/T043-knowledge-channel | base: main@__MAIN__ | Instruction-Rev: 10

> 초안 메모(reviewer-hbstudio-2, 2026-11-17. 지시서로 옮길 때 이 인용 블록을 지운다)
> - 앞 작업 둘이 main에 있어야 한다: 모듈 지도 패치(`notes\drafts\module-map-knowledge.patch`)와 T042(gate의 행). 이 초안은 T042의 결정 1이 권고 (가)라고 보고 썼다. (나)나 (다)를 고르면 결정 2와 "승인된 의존성 변경"이 바뀐다.
>   - (가): 순수 넷 + `hbs_rpc`. 스냅샷 형식은 이 패키지의 라이브러리.
>   - (나): + `hbs_agent`. 형식은 `hbs_agent`.
>   - (다): 순수 넷만.
> - **매니저가 정할 것 하나: 접점 등록부의 자리.**
>   - 선택지: 접점 9(에이전트 백엔드)의 한 부분으로 둘지, 새 번호(11)로 둘지.
>   - 권고: 새 번호다.
>     - 모듈이 다르다.
>     - 쓰는 쪽이 둘이다(`hbs_agent`의 턴 조율, `hbs_project`).
>     - 에이전트가 보는 도구 계약은 우리 코드끼리의 접점이 아니라 에이전트와의 계약이라, 접점 9의 ACP 부분과 성격이 다르다.
>   - 아래 본문은 "새 접점"으로 썼다.
> - 이 작업은 `mcpServers`에 서버를 넣지 않는다. 그 일은 턴의 조율(A2)이다. 이 작업은 넣는 데 필요한 것(실행 인자를 만드는 함수와 형식 정의)을 공개 표면으로 낸다.
> - 시험의 대기 상한은 매니저의 부탁대로 제약에 넣었다. T040이 아직 수정 회차라서 "T040의 감독이 병합되어 있으면 그것을, 아니면 시험 쪽 상한"으로 적었다.
> - 담당: 코어·연동 트랙이다(`AGENTS.md` 4절). dev-a와 dev-b 가운데 그때 빈 쪽이다.

## 문제

에이전트가 TC를 만들고 고치려면 명령의 동작과 사용법을 알아야 한다. 그런데 hilbench MCP 서버를 그대로 넘길 수는 없다. 근거는 다음과 같다.
- AI-3: "에이전트가 명령의 동작과 사용법을 알 수 있어야 한다(catalog + KB 본문)"(`requirements.md` 163행).
- 수용 기준(같은 파일 171행): "에이전트는 catalog와 KB 본문을 조회 전용 통로로 읽는다. 그 통로에 실행·취소·Flash 도구가 없다. hilbench MCP 서버를 그대로 넘기지 않는다(AI-3, AI-5, 계획 5.4)."
- `interfaces.md` 4.9: "지식 통로에는 조회 도구만 있다. 실행 도구는 구성상 존재하지 않는다. hilbench MCP 서버를 그대로 넘기지 않는다."
- overview 8장 AI: "명령 지식은 조회 도구만 있는 통로로 준다. … 실행 도구가 함께 노출되기 때문이다(문서 04 §3의 `hilbench_start_run`)."

에이전트에게 도구를 주는 길은 ACP 규격에 있다(`D:\hbstudio-wt\coord\notes\acp-spec-excerpts.md` 3.2).
- "When creating a session, Clients MAY include connection details for MCP servers that the Agent should connect to."
- "All Agents MUST support the stdio transport"
- stdio 항목은 `name`, `command`("The absolute path to the MCP server executable"), `args`, `env`다.
- "Agents SHOULD launch `command` with `args` as separate arguments, without a shell."

쓸 수 있는 것
- **명령 지식**(접점 5, `docs\interfaces\hbs_catalog.md`)
  - `Catalog`, `Command`, `Knowledge<T>`(`NotProvided` / `Provided { value, evidence }`, `status()`의 `Known / NotProvided / Unverified`)
  - 근거 `Evidence`(`Confirmed` / `Unverified(UnverifiedBasis)`)와 `ContractId`
  - KB 카드(`id`, 원문 `body`, `sources`, `coverage`)
  - 이름·alias 부분 문자열 검색 `search`
- **명령 지식의 공급과 대역 표시**(접점 7, `docs\interfaces\hbs_hilbench.md` 6절)
  - capabilities의 대역 표시는 `Surrogate::Declared { scenario }` 또는 `Surrogate::NotDeclared`다.
  - "Absence of the marker is not evidence of a real installation."
- **줄 단위 JSON-RPC와 겹친 키**(접점 10, `docs\interfaces\hbs_rpc.md`): `Message`, `RawValue`, `object_fields`. MCP 개정의 판단과 규격 근거는 같은 문서의 "개정과 규격 근거" 절에 있다.
- **MCP 서버의 본보기**: 개발 전용 대역의 MCP 쪽(`crates\hbs_hilbench_double\src\mcp.rs`, README "MCP 검사 서버"). 읽기만 한다. 의존하지 않는다(개발 전용 규칙 3).

이 작업은 지식 통로의 서버와 그 입력(명령 지식 스냅샷)을 만든다. 서버를 대화에 잇는 일(`session/new`의 `mcpServers`)은 뒤 작업(턴의 조율)이다.

## 목표

1. 새 패키지 `hbs_knowledge_mcp`(라이브러리와 실행 파일). 실행 파일은 stdio MCP 서버이고, 도구는 명령 지식의 조회뿐이다.
2. 명령 지식 스냅샷의 형식을 하나 정한다. 쓰는 쪽(Studio)과 읽는 쪽(서버)이 같은 정의를 쓴다. 세 구분과 근거, 대역 표시를 잃지 않는다.
3. 서버를 띄우는 실행 인자를 만드는 길을 공개 표면으로 낸다. 호출자가 그것으로 `mcpServers` 항목을 만든다.
4. 새 접점의 설명 문서를 쓴다.

## 매니저 결정

`D:\hbstudio-wt\coord\notes\manager-decisions-M5-M7.md` 1.1·1.2에서 옮겼다.

1. **패키지와 실행 파일.** 제품에 들어가는 실행 파일이다. 개발 전용 대역과 다르다. 이름은 `hbs_knowledge_mcp`이고 gate의 행은 T042가 넣었다.
2. **의존**(T042 결정 1)
   - 일반 의존은 순수 계층(`hbs_catalog` 등)과 `hbs_rpc`, 외부 `serde_json`뿐이다.
   - `hbs_hilbench`, `hbs_agent`, `hbs_project`에 의존하지 않는다.
   - 스냅샷 형식의 정의는 이 패키지의 라이브러리에 둔다. 순수 계층은 외부 패키지를 쓰지 않으므로 거기에 둘 수 없다. 쓰는 쪽(`hbs_agent`, `hbs_project`)이 이 패키지에 의존한다.
3. **하는 일**: stdin의 줄을 읽고 stdout에 MCP 메시지만 쓴다. 받은 스냅샷 파일 하나를 읽는다.
4. **하지 않는 일**: 프로세스를 띄우지 않는다. 네트워크를 쓰지 않는다. hilbench를 부르지 않는다. 파일을 쓰지 않는다. 설정과 환경 변수를 읽지 않는다(`AGENTS.md` 4절의 규칙 7).
5. **도구는 조회뿐이다.** 실행, 검사, 파일 쓰기 도구를 두지 않는다. 검사(inspect) 도구도 넣지 않는다. 저장된 파일 경로와 hilbench 호출이 필요하기 때문이다(P7의 답 뒤에 다시 본다).
6. **도구의 이름, 인자, 결과는 Studio의 것이다.** hilbench의 계약이라고 주장하지 않는다.
7. **실행 파일의 자리**는 이 패키지도 `hbs_agent`도 찾지 않는다. 조립하는 쪽이 경로를 준다. 설정을 새로 만들지 않고 PATH를 뒤지지 않는다. 그 자리에 없으면 그 대화가 "사용 불가(이유)"인 것은 호출자의 일이다.
8. **스냅샷**
   - 형식은 Studio의 것이다.
   - 명령 지식의 구분(알려짐, 제공 안 됨, 미검증)과 그 근거를 잃지 않는다. 없는 것을 빈 값이나 기본값으로 바꿔 에이전트에 주지 않는다(`AGENTS.md` 2절 3·5).
   - 대역에서 온 지식이면 그 사실이 스냅샷과 도구의 모든 답에 남는다.
   - 자리는 작업공간 밖이고 호출자가 준다. 에이전트가 그 파일을 바꿀 수 있다는 것은 "보장하지 않는 것"으로 적는다(T003).
9. **접점.** 새 접점으로 제안한다. 등록부의 번호와 행은 매니저가 넣는다.
10. **담당과 리뷰.** 담당은 __DEV__, 리뷰는 reviewer-hbstudio-1이다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 2절, 3절, 4절의 표와 규칙 3·7, 5절, 8절, 9절)
- `D:\hbstudio-wt\coord\notes\manager-decisions-M5-M7.md` 1절 전부
- `docs\architecture\overview.md` 4장의 `hbs_knowledge_mcp` 행, 5장 보충, 6장(I1, I6), 8장 AI
- `docs\architecture\interfaces.md` 4.5, 4.9, 4.10
- `docs\architecture\quality-rules.md` ST-3·ST-4, FB-1·FB-2·FB-9, ER-1·ER-5, TS-1·TS-5·TS-6, WU-1·WU-4
- `docs\spec\requirements.md` AI-3·AI-5와 171행
- `docs\interfaces\hbs_catalog.md` 2절·3절·5절
- `docs\interfaces\hbs_hilbench.md` 6절(대역 표시)
- `docs\interfaces\hbs_rpc.md`의 MCP 절과 "개정과 규격 근거"
- `D:\hbstudio-wt\coord\notes\acp-spec-excerpts.md` 3.2
- MCP 규격 2025-11-25의 [lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle), [transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)(stdio), [tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools), [ping](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/ping)
- `crates\hbs_hilbench_double\README.md`의 "MCP 검사 서버"(본보기. 읽기만)

## 제약

### 수정 가능 경로
- crates/hbs_knowledge_mcp/**
- docs/interfaces/hbs_knowledge_mcp.md
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- Cargo.toml (워크스페이스 members에 crates/hbs_knowledge_mcp 한 줄)
- crates/hbs_knowledge_mcp/Cargo.toml (새 매니페스트. 아래 "승인된 의존성 변경"만)
- Cargo.lock (새 패키지 항목과 그 연결만. 새 외부 패키지는 없다)
- docs/interfaces/hbs_knowledge_mcp.md (새 접점의 설명 문서)

### 접점
- 쓰는 접점: 명령 지식(접점 5), 프로세스·JSON-RPC 바닥(접점 10. 메시지 읽기와 겹친 키, 시험에서 서버를 띄우는 실행 규칙)
- 제안할 접점: 지식 통로(새 접점). 쓰는 쪽에 주는 것(스냅샷 형식, 실행 인자)과, 에이전트에게 주는 것(도구 계약) 둘 다다.

### 승인된 의존성 변경
- 새 패키지의 일반 의존: `hbs_catalog`, `hbs_rpc`(워크스페이스), `serde_json`(=1.0.154. 다른 패키지와 같은 판과 feature 범위).
- dev 의존: `futures`(=0.3.31, `default-features = false`, features `std`·`async-await`·`executor`)는 시험이 접점 10의 비동기 표면을 구동할 때만 쓴다.
- 그 밖의 외부 패키지와 워크스페이스 의존은 더하지 않는다. 다른 패키지의 매니페스트는 바꾸지 않는다.

### 범위 밖
- `session/new`의 `mcpServers`에 이 서버를 넣는 일과 턴의 조율(뒤 작업 A2)
- 스냅샷을 언제 쓰고 어디에 두는지(호출자의 일)
- 실행 파일의 자리를 정하는 일(결정 7)
- 검사·실행·결과 도구, hilbench의 MCP 서버를 넘기는 일(결정 5, P7의 답 뒤)
- 사용자의 MCP 서버가 함께 뜨는 문제(보드 결정 대기 3번)
- 실제 에이전트를 띄우는 시험(결정 대기 3번 뒤)
- 접점 등록부(`interfaces.md`)의 행(결정 9. 매니저가 넣는다)

### 그 밖의 제약
- **명령 지식을 바꾸지 않는다.** 스냅샷과 도구의 답은 `Catalog`의 값을 그대로 옮긴다.
  - 원래 순서, 철자, 중복, 빈 문자열을 지킨다.
  - `NotProvided`를 빈 값으로 바꾸지 않는다. `Unverified`를 알려짐으로 올리지 않는다. 근거의 HC ID를 버리지 않는다.
  - KB 본문은 바이트 그대로다.
  - 서버가 이름으로 명령의 종류나 시간 의미를 추론하지 않는다(`AGENTS.md` 2절 3).
- **대역 표시**: 스냅샷은 `Declared { scenario }`와 `NotDeclared`를 구분해 담는다. `NotDeclared`를 "실제 hilbench"로 적지 않는다(접점 7 문서 6절). 도구의 모든 답이 그 구분을 보인다.
- **도구 이름**은 hilbench의 도구 이름과 겹치지 않는다(`hilbench_` 접두사를 쓰지 않는다). 연동 문자열은 `hbs_hilbench`의 한 모듈에만 있다는 규칙(R3)과, "hilbench의 계약이라고 주장하지 않는다"(결정 6) 때문이다.
- **MCP**
  - 받는 개정은 접점 10이 받는 셋(2025-11-25, 2025-06-18, 2024-11-05)과 같게 한다. 고르는 규칙은 MCP lifecycle의 버전 협상을 따르고 설명 문서에 적는다.
  - stdout에는 MCP 메시지만 쓴다. 진단은 stderr에만 쓴다(transports의 stdio 절).
  - 초기화 전의 도구 요청, 모르는 메서드, 잘못된 JSON, 겹친 키(FB-9)는 각각 구분되는 JSON-RPC 오류다. 겹친 키 판독은 `hbs_rpc`의 것을 쓴다. 따로 만들지 않는다.
  - stdin의 EOF에서 정상으로 끝난다. 강제 종료, 타임아웃, 재시도가 없다.
- **스냅샷 문제**: 파일이 없음, 읽지 못함, 너무 큼, 형식 판이 모름, 형태 오류는 각각 원인이 보이는 결과다.
  - 빈 카탈로그나 기본값으로 대신하지 않는다(I6, FB-1).
  - 그때 서버가 어떻게 답하는지(초기화 실패인지, 도구마다 사용 불가인지)는 네가 정해 설명 문서에 적는다. 에이전트가 원인을 볼 수 있어야 한다.
- **실행 인자**: 서버가 받는 argv는 설명 문서에 적은 꼴 하나뿐이다. 다른 꼴이면 원인을 stderr에 적고 0이 아닌 코드로 끝난다. 환경 변수로 무엇도 받지 않는다(ST-4).
- **한도**: 스냅샷 파일의 크기, stdin 한 줄의 길이, 검색 결과의 수에 한도를 둔다.
  - 한도는 코드 상수이고 근거를 주석과 설명 문서에 적는다(ST-3).
  - 넘으면 넘었다는 사실을 보인다. 조용히 자르지 않는다.
- **외부 입력으로 panic하지 않는다**(ER-5). 외부 입력은 stdin의 어떤 줄과 스냅샷 파일의 어떤 바이트다.
- **시험이 끝없이 기다리지 않는다**(T040의 문제).
  - 시험이 서버 프로세스의 답이나 사건을 기다리는 모든 자리에서, 답이 오지 않으면 시험이 정해진 시간 안에 실패로 끝난다.
  - 그렇게 실패한 시험도 자기가 띄운 프로세스를 남기지 않는다.
  - 방법: T040의 시험 감독(`crates\hbs_rpc\tests\support\bounded.rs`)이 main에 병합되어 있으면 그것을 쓸 수 있다. 아니면 대역 시험(`crates\hbs_hilbench_double\tests\mcp.rs`의 10초 `recv_timeout`)처럼 시험 쪽에 상한을 둔다.
  - 상한은 시험 코드의 상수이고 근거를 주석에 적는다. sleep으로 되풀이해 확인하지 않는다(TS-6).
  - 시험이 만든 폴더는 성공하면 지운다. 다른 시험이나 이전 실행의 폴더와 이름이 겹치지 않게 한다(T040 r1 리뷰 F1).
- **시험의 기대값은 손으로 정한다**(TS-5). 근거는 MCP 규격의 문장과 이 작업이 설명 문서에 정한 도구 계약이다. 서버가 메시지를 읽는 코드로 시험의 요청을 만들거나 응답을 해석해 기대값으로 삼지 않는다. 요청 줄은 시험이 글자로 쓰고, 응답은 원문으로 대조한다.
- **시험의 명령 지식은 손으로 쓴 가짜 값이다.** 실제 hilbench의 명령 이름이나 KB 본문을 쓰지 않는다.
- 실제 AI 에이전트와 hilbench를 띄우지 않는다. 시험은 가짜 클라이언트(시험 코드)로 서버를 띄운다. 서버를 띄우는 것은 시험 코드가 접점 10의 실행 규칙으로 한다(argv만, 셸 없음).
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.
- 접점의 모양(타입, 함수, 도구의 이름과 인자와 결과, 스냅샷의 형식)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(규격의 절, 요구 ID, 결정 번호, 설명 문서의 절)를 적는다.

스냅샷

1. 손으로 만든 `Catalog`와 대역 표시를 스냅샷 바이트로 쓰고 다시 읽으면 같은 값이다.
   - 기준 테스트는 다음을 모두 담는다.
     - 세 구분(알려짐, 제공 안 됨, 미검증)
     - 근거 HC ID 여러 개와 그 순서
     - alias의 중복과 빈 문자열
     - 한글이 든 KB 본문
     - 버전 셋의 각 상태
     - `Declared { scenario }`와 `NotDeclared` 둘
   - 작은 임의 입력의 속성 시험으로도 확인한다.
2. 스냅샷 문제(없음, 읽지 못함, 너무 큼, 모르는 형식 판, 형태 오류, UTF-8 아님)마다 구분되는 결과가 나온다. 빈 카탈로그로 대신하지 않는다. 어떤 바이트에도 panic하지 않는다.

서버

3. 시험이 손으로 쓴 줄로 서버와 초기화를 마친다.
   - 받는 세 개정 각각과 모르는 개정에서, 서버가 고른 개정이 설명 문서의 규칙과 같다.
   - `capabilities`에는 도구만 있다.
   - 초기화 전의 도구 요청은 오류다.
4. `tools/list`의 도구는 모두 조회 도구다.
   - 실행, 취소, 검사, 파일 쓰기를 하는 도구가 없다.
   - 이름이 `hilbench_`로 시작하는 도구가 없다.
   - 목록은 설명 문서의 표와 같다.
5. 조회 도구로 다음을 얻을 수 있다(결과의 모양은 설명 문서).
   - 이름·alias 검색의 결과: 접점 5의 `search`와 같은 명령들, 같은 순서. 한도를 넘으면 넘었다는 표시가 있다.
   - 명령 하나의 지식: 허용 키, lifecycle, effect, 분류, 역할, 증거 종류, 대기 성격, KB 카드. 값마다 구분과 근거가 있다. `NotProvided`는 "제공 안 됨"으로 보이고 빈 값으로 보이지 않는다.
   - 없는 이름을 물으면 "찾지 못함"이 구분되어 나온다. 빈 성공이 아니다.
   - 버전 셋과 각 상태
6. 도구의 모든 답에 대역 표시(대역이라고 선언됨과 그 시나리오, 또는 선언 없음)가 있다. 선언 없음을 실제 hilbench라고 적지 않는다.
7. 프로토콜의 오류가 구분된다: 잘못된 JSON, 겹친 키, 모르는 메서드, 모르는 도구, 잘못된 인자, 한도를 넘은 줄. 각각 그 뒤에도 연결이 이어진다(설명 문서가 끊는다고 정한 경우는 그대로).
8. 서버의 ping 요청이 없어도, 클라이언트의 `ping`에 빈 결과로 답한다. stdin EOF에서 종료 코드 0으로 끝난다.
9. 스냅샷 문제(기준 2)로 띄운 서버에서, 에이전트가 원인을 볼 수 있다. 설명 문서가 정한 자리(초기화의 오류 또는 도구의 결과)에서 확인한다.
10. 같은 스냅샷과 같은 요청이면 같은 응답 바이트다. 어떤 줄에도 panic하지 않는다(작은 임의 입력의 속성 시험).

실행 인자와 경계

11. 공개 표면으로 서버의 실행 인자(스냅샷 경로를 담은 argv)를 만들 수 있다.
    - 한글·공백이 든 스냅샷 경로로 띄운 서버가 그 파일을 읽는다(WU-4).
    - 다른 꼴의 argv로 띄우면 0이 아닌 코드와 stderr의 원인으로 끝난다.
12. 접점 10의 MCP 클라이언트로 이 서버를 띄워, 초기화와 도구 목록과 도구 호출 한 번이 된다. 우리 클라이언트와 서버가 함께 맞는다는 확인이다. 기대값은 기준 3~6의 손으로 정한 것과 같다.
13. 서버는 프로세스를 띄우지 않고, 네트워크를 쓰지 않고, 파일을 쓰지 않고, 환경 변수를 읽지 않는다. 리뷰어가 검색으로 확인한다. 보고서에 네가 검색한 명령과 결과를 적는다.
14. 시험이 끝없이 기다리지 않는다.
    - 서버가 답하지 않게 만든 임시 변경(커밋하지 않는다)에서, 시험이 정해진 시간 안에 실패로 끝난다.
    - 끝난 뒤 자기 worktree의 `target\` 아래 실행 파일로 도는 프로세스가 0개다.
    - 걸린 시간과 실패 메시지를 보고서에 적는다.

접점

15. `docs\interfaces\hbs_knowledge_mcp.md`에 다음이 있다.
    - 쓰는 쪽에 주는 표면: 스냅샷을 쓰고 읽는 함수, 형식 판, 실행 인자를 만드는 함수
    - 에이전트에게 주는 도구 계약: 도구마다 이름, 인자, 결과, 오류
    - MCP 개정의 규칙, 한도와 근거, 스냅샷 문제의 결과
    - `interfaces.md` 4.9의 지식 통로 줄과의 대조
    - 보장하지 않는 것. 적어도 다음을 적는다.
      - 에이전트가 이 도구를 쓴다는 것
      - 에이전트가 스냅샷 파일을 바꾸지 않는다는 것(T003)
      - 실제 에이전트의 MCP 클라이언트와 맞는다는 것(연동 미검증)
      - 대역 표시가 없으면 실제 hilbench라는 것
      - 이 서버만 에이전트에게 도구를 준다는 것(사용자의 MCP 서버도 함께 뜬다. T003, 결정 대기 3번)
16. 일반 의존이 `hbs_catalog`, `hbs_rpc`, `serde_json`뿐이다. 보고서에 `cargo tree --locked -p hbs_knowledge_mcp -e normal`과 `-e dev`의 출력을 붙인다. gate가 통과한다.

## 추측 금지

- 실제 AI 에이전트(Claude, Codex, Copilot)의 MCP 클라이언트가 어느 개정을 보내는지, 도구 결과의 어느 꼴을 읽는지 정하지 않는다. 규격의 문장만 근거로 쓰고 "연동 미검증"으로 둔다.
- hilbench의 명령 지식 wire 형식을 이 패키지에 두지 않는다. 입력은 이미 해석된 `Catalog`다.
- 도구의 이름이나 결과를 hilbench MCP 도구와 같게 만들지 않는다(결정 6).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T043-knowledge-channel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T043-knowledge-channel\brief.md`
- 보고서에 적을 것
  - 도구 목록과 각 도구의 결과 예(손으로 쓴 가짜 지식)
  - 스냅샷 형식 판과 한도
  - 스냅샷 문제의 결과를 어느 자리에 두었는지와 이유
  - 기준 14의 임시 변경과 결과
  - 남은 프로세스와 시험 폴더의 확인
- 창의 마지막 줄: `REPORT T043 r1 <커밋> gate=PASS|FAIL`
