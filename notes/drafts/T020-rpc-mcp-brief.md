# T020 MCP 클라이언트: stdio 위의 초기화, 도구 나열, 도구 호출 (`hbs_rpc`, 접점 10에 더하기)
- task: T020-rpc-mcp | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T020-rpc-mcp | base: main@<T014 병합 뒤. 매니저가 적음> | Instruction-Rev: 8

(초안 v2. 2026-11-17 매니저 결정 반영. 작성 reviewer-hbstudio-2)

## 문제

hbstudio는 hilbench의 MCP 서버(`mcp serve`)와 stdio로 이야기한다(문서 04 §1 L15, L20, §3). 지금 있는 것과 없는 것은 다음과 같다.
- 있는 것: T014가 만든 바닥(접점 10). 자식 프로세스 실행, 줄 단위 JSON-RPC, 한 번만 보내기, 두 종료 정책이다.
- 없는 것: 그 위의 MCP 절차. 접점 10 설명 문서에도 "MCP 초기화·프로토콜 협상·메서드 호출과 결과 불명 판정은 그 클라이언트가 한다"고 적혀 있다(`docs\interfaces\hbs_rpc.md`).

`overview.md` 4장은 `hbs_rpc`의 책임에 "MCP 연결"을 넣었다. `hbs_hilbench`는 그 위에서 hilbench의 도구 이름, 인자, 응답 envelope를 다룬다(R3).

**개정을 하나만 고른 이유(배경).**
- MCP 규격은 2026-07-28 개정에서 `initialize` 절차를 없앴다. 그 개정에서는 요청마다 개정을 싣는다.
- hilbench가 어느 계열을 쓰는지는 문서에 없다(계획 2장, HC-163, Q-08). 두 계열을 다 다루려면 계열을 판별해야 한다. 그런데 규격이 권하는 판별은 타임아웃에 기댄다. 이 저장소에는 타임아웃이 없다(ST-3, `interfaces.md` 4.10).
- 그래서 이번에는 `initialize` 절차를 쓰는 계열만 다룬다(매니저 결정 1). 이 선택에서는 실패가 결정적이다.
  - 그 계열의 서버와, 두 계열을 다 하는 서버는 `initialize`에 답한다.
  - 2026-07-28 전용 서버는 `initialize`를 JSON-RPC 오류로 거절한다. 출처: 2026-07-28 versioning의 호환표 "Legacy | Modern | Fails. stdio: the server rejects `initialize` with a JSON-RPC error"
- 2026-07-28을 더하는 일은, 개정의 차이를 가둔 한 곳만 고치는 별도 작업이다.

**규격 문장은 발췌 파일로 함께 본다.** `D:\hbstudio-wt\coord\notes\mcp-spec-excerpts.md`가 그 파일이다.
- 이 작업이 기대는 규범 문장과 메시지 모양을 원문(영문), 개정, URL, 확인 날짜와 함께 옮겼다.
- 공식 페이지를 직접 읽을 수 있으면 그것으로 확인한다. 읽을 수 없으면 발췌로 일하고, 그 사실을 보고서에 적는다.

**규격의 권고 가운데 이 저장소의 규칙과 부딪히는 것이 있다.** 이 작업은 권고를 따르지 않고, 그 이유를 설명 문서에 적는다.

| 규격의 권고(발췌 파일의 절) | 이 저장소의 규칙 |
|---|---|
| "Implementations SHOULD establish timeouts for all sent requests"(1.2), "Implement timeouts for tool calls"(1.5), ping의 timeout과 reconnection(1.4) | 타임아웃, 재시도, 재연결이 없다(ST-3, 4.10) |
| stdio 종료 때 기다려도 끝나지 않으면 `SIGTERM`, `SIGKILL`(1.2) | hilbench 프로세스를 강제 종료하지 않는다(I8, HB-1) |
| 서버가 다른 개정으로 답하면 클라이언트는 "SHOULD disconnect"(1.2) | 끊는 것은 된다(stdin 닫기). 다른 개정으로 다시 시도하지 않는다(I7) |

## 목표

1. `hbs_rpc`에 MCP 클라이언트 쪽을 더한다. 범위는 셋이다.
   - stdio 연결 위에서 2025-11-25 개정으로 초기화하기
   - 도구 목록 얻기
   - 도구 하나 호출하기
2. 받아들이는 개정 목록과 개정의 차이는 이 모듈 안의 한 곳에 있다. 호출자(`hbs_hilbench`)는 개정을 몰라도 도구를 나열하고 호출할 수 있고, 어느 개정으로 연결됐는지는 알 수 있다.
3. 받은 것은 바꾸지 않고 넘긴다. 규격이 정한 필수 필드가 없거나 목록 밖의 개정이면, 원문이 붙은 구분되는 오류다.
4. 시험은 이 작업이 크레이트의 integration test 안에 만드는 가짜 MCP 서버만 상대로 한다.
5. 접점 10의 설명 문서에 MCP 절을 더한다.

## 매니저 결정

1. **지원 계열과 개정.**
   - `initialize` 절차를 쓰는 계열만 지원한다. 보내는 개정은 `2025-11-25`다.
   - 서버가 다른 개정으로 답할 때 받아들이는 목록은 한 곳에 있다. 목록의 각 개정은 공식 페이지로 확인한 것이어야 한다.
   - 이전 개정 셋은 "세 조작이 같은가, 그 개정이 클라이언트에 요구하는 MUST를 이 계층이 지키는가"로 판단한다(발췌 파일 2절).
     - `2025-06-18`과 `2024-11-05`는 받아들인다.
     - `2025-03-26`은 뺀다. 이유: "MUST support receiving JSON-RPC batches". 접점 10은 배열 메시지를 받지 않는다.
   - 목록 밖의 개정은 원문이 붙은 구분되는 오류다.
2. **계열 판별은 없다.** `initialize`만 보내고 `server/discover`는 보내지 않는다. `initialize`가 JSON-RPC 오류로 거절되면 연결은 구분되는 오류로 끝나고, 그 뒤 아무것도 새로 보내지 않는다. 오류에는 원문이 붙는다(있으면 `data.supported`도).
3. **다시 보내지 않는다.** 연결을 여는 메시지(`initialize`, `notifications/initialized`)와 도구 호출은 각각 한 번만 나간다. 다른 개정으로 `initialize`를 다시 보내는 길이 없다.
4. 의존 변경은 없다. serde의 derive는 승인하지 않는다.
5. **2025-11-25 basic/index의 JSON Schema 문장의 읽기.** "Clients and servers MUST validate schemas according to their declared or default dialect"(발췌 파일 1.1)는 "검사를 할 때는 그 방언으로 한다"로 읽는다. 이 계층은 스키마 검사를 하지 않고 `inputSchema`와 `outputSchema`를 원문으로 넘긴다.

## 필독

- `AGENTS.md` (Instruction-Rev 8. 3절 금지 사항, 4절 규칙 3, 5절 메모리 주의)
- `docs\interfaces\hbs_rpc.md` 전체(접점 10, T014 확정 <커밋: 매니저가 적음>)
- `docs\architecture\interfaces.md` 4.10
- `docs\architecture\overview.md` 4장의 `hbs_rpc` 행, 5장 R3, 6장 I6~I8
- `docs\architecture\quality-rules.md` ST-3·ST-4, FB-1·FB-2·FB-4, ER-1~ER-5, TS-1·TS-6·TS-7, HB-1·HB-2
- `docs\04_CLI_MCP_연동_핵심.md` §1(L15, L20), §2(L28, L33), §3, §5(L76~L79)
- `docs\contracts\assumed-contract.md`: HC-005, HC-077, HC-095, HC-163, HC-164, HC-192, HC-193
- `docs\contracts\questions-for-hilbench.md`: Q-08, Q-09, Q-10, Q-12
- `D:\hbstudio-wt\coord\notes\mcp-spec-excerpts.md` 전체. 1절(2025-11-25), 2절(이전 개정의 판단)

## 제약

### 수정 가능 경로
- crates/hbs_rpc/**
- docs/interfaces/hbs_rpc.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_rpc.md (접점 10 설명 문서에 MCP 절을 더한다)

### 접점
- 쓰는 접점: 접점 10(프로세스·줄 단위 JSON-RPC, T014 확정) | 제안할 접점: 접점 10에 MCP 클라이언트를 더하기. 확정된 접점에 더하는 별도 작업이고, 기존 표면의 뜻과 동작은 바꾸지 않는다

### 승인된 의존성 변경
- 없음. 지금의 직접 의존(futures, serde_json, windows)만 쓴다. `Cargo.toml`과 `Cargo.lock`은 바꾸지 않는다

### 범위 밖
- 2026-07-28 계열(요청마다의 `_meta`, `server/discover`, `resultType`, 입력 요구 결과), 그리고 계열 판별
- 받아들이는 목록 밖의 개정. 2025-03-26의 batch 수신도 해당한다(접점 10의 동작 변경이 필요하다).
- hilbench 지식: 도구 이름(`hilbench_…`), 인자, envelope(`schema_version/ok/data`), 도구 결과가 텍스트인지 구조화인지(HC-164, Q-10), 도구 실패가 MCP 오류인지 `ok:false`인지. 모두 `hbs_hilbench`의 한 모듈에 둔다(R3).
- 에이전트에게 주는 조회 전용 지식 통로(MCP 서버 쪽, HC-184, P7)
- MCP의 다른 기능
  - resources, prompts, completion, logging 설정, tasks
  - roots·sampling·elicitation 제공. 클라이언트는 이 기능들을 선언하지 않는다.
  - 목록 바뀜 알림에 따라 다시 나열하기
- MCP 취소 알림(`notifications/cancelled`). 호출자가 응답을 기다리다 그만둬도 이 계층은 아무것도 보내지 않는다(T014와 같다).
- 클라이언트가 보내는 `ping`
- 도구 인자를 `inputSchema`로, 구조화 결과를 `outputSchema`로 검사하는 일(규격은 SHOULD). JSON Schema 검사기가 필요하고, 결과의 뜻은 `hbs_hilbench`의 일이다(매니저 결정 5).
- Streamable HTTP와 그 밖의 전송
- 실제 MCP 서버, hilbench, 에이전트, node를 띄우는 일

### 그 밖의 제약
- **hilbench 낱말이 없다.** 이 모듈의 제품 코드에 "hilbench"와 hilbench의 도구 이름·필드 이름이 없다. MCP 규격의 메서드 이름과 필드 이름(`initialize`, `tools/list`, `protocolVersion` 등)은 이 모듈에 있어도 된다. 그것은 MCP의 지식이다.
- **개정의 차이는 한 곳에.** 보내는 개정, 받아들이는 목록, 개정별 메시지 모양은 한 곳에 둔다. 개정을 더하거나 빼는 일이 그곳만 고치는 일이어야 한다. 호출자 표면에 개정별 분기가 새지 않는다.
- **보내는 메시지는 받아들인 개정의 스키마에도 맞는다.** 이 계층이 보내는 필드는 받아들이는 세 개정에 공통으로 있는 것만 쓴다(발췌 파일 2절의 판단 근거).
- **다시 보내지 않는다(I7).** `initialize`, `notifications/initialized`, 도구 호출, 도구 목록 요청은 같은 것을 다시 보내는 길이 없다. 거절, 응답 없음, 연결 끊김, 서버 종료 어느 경우에도 그렇다. 다음 페이지를 얻는 요청은 다른 cursor를 실은 새 요청이다. 재전송이 아니다.
- **타이머가 없다.** 시간으로 판단하는 분기가 없다. 서버가 답하지 않으면 그 요청은 응답을 기다리는 상태로 남는다. 응답이 오거나, 연결이 끝나거나, 호출자가 그만둘 때 끝난다.
- **재연결이 없다.** 서버가 끝나면 기다리던 요청은 모두 "응답 없이 끝남"이다. 다시 띄우지 않는다.
- **강제 종료를 고르지 않는다.** 이 계층은 종료 정책을 스스로 고르지 않는다. hilbench를 강제 종료하지 않는 정책으로 띄운다는 것을 쓰는 법에 적는다(I8, HB-1).
- **받은 것을 바꾸지 않는다.**
  - 초기화 결과의 `capabilities`, `serverInfo`, `instructions`를 원문으로 넘긴다.
  - 도구 객체 전체를 원문으로 넘긴다.
  - 도구 결과의 `content`, `structuredContent`, `isError`, `_meta`를 원문으로 넘긴다.
  - 모르는 필드와 숫자 정밀도도 지킨다.
  - 없는 필드를 기본값으로 채우지 않는다. 예: 규격 스키마의 "`isError`가 없으면 false로 본다"도 이 계층은 원문대로 둔다. 그 해석은 `hbs_hilbench`가 출처와 함께 한다.
- **환경 변수를 읽지 않고 설정을 만들지 않는다**(ST-3, ST-4). `clientInfo`처럼 보내는 값은 코드 상수로 두고 설명 문서에 적는다.
- **외부 입력으로 panic하지 않는다**(ER-5). 오류는 호출자가 종류를 구분할 수 있는 값이고, 원문 발췌가 붙는다(ER-1, ER-2).
- **시험**
  - 가짜 MCP 서버는 T014의 대역처럼 크레이트의 integration test 안에서 해결한다. 제품 라이브러리, bin, example, feature에 넣지 않는다.
  - hilbench, 실제 MCP 서버, 에이전트, node, 셸, 네트워크, sleep을 쓰지 않는다. 기다림은 사건으로 한다(TS-6).
  - "서버가 답하지 않음"은 시간이 아니라 상태로 시험한다. 예: 답하지 않는 대역을 상대로, 응답 전 상태임을 확인하고 연결을 닫는다.
- **메모리**(`AGENTS.md` 5절)
  - 도구 목록의 페이지를 따라가는 일이 한없이 돌지 않는다. 같은 cursor가 되풀이되거나 페이지가 끝나지 않는 경우의 동작을 정해 적는다.
  - 모은 목록의 크기에 한도가 필요하면 코드 상수로 두고 근거를 적는다(ST-3).
  - 시험 입력은 작게 둔다. cargo는 한 번에 하나다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다.
- 접점의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

gate가 도는 테스트와 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거를 적는다. 근거는 발췌 파일의 절, 또는 규격의 개정·URL·문장, 문서 절과 줄, HC ID, 규칙 ID다.

초기화

1. 호출자는 T014의 연결 위에서 MCP 연결을 연다. 대역의 수신 기록으로 다음 순서를 확인한다.
   - `initialize` 요청 하나가 나간다. `protocolVersion`은 `2025-11-25`다.
   - 그 응답이 성공이고 받아들이는 개정이면, `notifications/initialized` 알림이 응답 뒤에 한 번 나간다.
   - 그 전에는 도구 요청이 나가지 않는다.
2. 연결이 열리면 호출자는 다음을 알 수 있다.
   - 어느 개정으로 말하게 됐는지
   - 서버가 알린 `capabilities`, `serverInfo`, `instructions`. 원문 그대로다.
3. 받아들이는 개정 목록이 한 곳에 있다. 목록과 각 개정을 넣거나 뺀 이유(발췌 파일 2절)를 설명 문서에 적는다.
   - 서버가 목록 안의 다른 개정(`2025-06-18`, `2024-11-05`)으로 답하면 그 개정으로 연결된다.
   - 각 경우를 대역으로 시험한다.
4. 다음은 각각 구분되는 오류로 끝난다. 그 뒤 대역에게 아무 메시지도 더 도착하지 않는다. 대역의 수신 기록으로 확인한다.
   - 서버가 목록 밖의 개정으로 답함. 예: `2025-03-26`, 모르는 문자열. `initialized`를 보내지 않는다.
   - 서버가 `initialize`를 JSON-RPC 오류로 거절함. 2026-07-28 전용 서버를 흉내 낸 대역이 이 경우다(발췌 파일 3절의 호환표). 오류의 `code`, `message`, `data`(있으면 `data.supported`)가 원문 그대로 호출자에게 간다.
   - 초기화 결과에 필수 필드가 없거나 타입이 다름. 예: `protocolVersion`, `capabilities`, `serverInfo`(발췌 파일 1.6).
   - 결과 없이 stdout이 닫히거나 서버가 끝남
5. 서버가 `initialize`에 답하지 않으면 연결은 열리지 않은 채 응답을 기다리는 상태로 남는다. 시간으로 끝내지 않는다. 시험은 그 상태를 확인한 뒤 연결을 닫는다. 그때 결과는 "응답 없이 끝남"이고, 그 뒤 새 메시지는 없다.
6. 개정의 차이가 한 곳에 있다. 보고서에 그 위치와, 개정을 하나 더하거나 빼려면 무엇을 고치는지 적는다.

도구

7. 연결이 열린 뒤 도구 목록을 얻는다.
   - 결과는 서버가 준 도구 객체의 원문 목록이다(`name`, `inputSchema`, 모르는 필드 포함).
   - 빈 목록은 빈 목록(값)이고 오류가 아니다.
   - `nextCursor`가 있으면 나머지 페이지도 얻을 수 있다. 같은 cursor가 되풀이되거나 끝나지 않는 나열은 구분되는 오류다.
   - 서버가 `tools` capability를 선언하지 않았을 때의 동작을 정해 적고 시험한다. 근거: "Servers that support tools MUST declare the `tools` capability"(발췌 파일 1.5)
8. 도구 하나를 이름과 인자(호출자가 준 JSON 객체 원문)로 호출한다. 결과는 다음 넷 가운데 하나이고 서로 구분된다.
   - 결과: `content`, `structuredContent`, `isError`, `_meta`, 모르는 필드가 원문 그대로다. `isError: true`도 결과다(규격의 "Tool Execution Errors").
   - JSON-RPC 오류 응답: `code`, `message`, `data`가 원문 그대로다(규격의 "Protocol Errors").
   - 응답 없이 끝남(T014의 구분)
   - 이 계층이 받아들일 수 없는 결과: 필수 필드(`content`) 누락, 타입 불일치(`content`가 배열이 아님, `isError`가 boolean이 아님). 원문이 붙는다.
9. 도구 호출은 한 번만 나간다. 대역의 수신 기록으로 확인한다. 응답 없음, 오류 응답, 연결 끊김 뒤에도 같은 호출이 다시 도착하지 않는다.
10. 이 계층은 도구 결과의 뜻을 해석하지 않는다.
    - `content`가 텍스트 하나인지 여럿인지, `structuredContent`가 있는지와 무관하게 같은 방식으로 넘긴다(HC-164는 `hbs_hilbench`의 일).
    - 연결된 개정이 달라도 결과를 같은 방식으로 넘긴다. 예: 2024-11-05의 결과에는 `structuredContent`가 없다.

엄격함과 서버 메시지

11. 다음은 각각 구분되는 오류나 사건이고 원문 발췌가 붙는다(FB-1, ER-2). 각 경우를 시험한다.
    - 규격의 필수 필드가 없는 응답. 받아들이는 개정의 스키마에서 고른 목록을 보고서에 적는다. 예: `tools/list` 결과의 `tools`, Tool의 `name`과 `inputSchema`
    - 필드의 타입이 규격과 다름
    - 서버가 응답 없이 stdout을 닫거나 끝남. 성공이나 빈 목록으로 바뀌지 않는다(문서 04 §2 L33의 "빈 stdout을 정상 기본값으로 채우지 않는다"와 같은 원칙).
12. stdout에 섞인 JSON 아닌 줄, 모르는 알림(예: 목록 바뀜 알림, 로그 알림)은 버려지지 않고 호출자에게 사건으로 간다(T014의 사건과 같은 원칙, HC-005). 각 경우에 연결이 계속되는지 정해 적고 시험한다.
13. 서버가 클라이언트에게 보낸 요청
    - `ping`에는 빈 결과로 한 번 답한다. 근거: "The receiver MUST respond promptly with an empty response"(발췌 파일 1.4. 받아들이는 세 개정에 같은 문장이 있다)
    - 그 밖의 요청(선언하지 않은 roots, sampling, elicitation 등과 모르는 메서드)에는 JSON-RPC 오류로 한 번 답하고 사건으로 알린다. 답하지 않고 버리지 않는다.
    - 클라이언트가 선언하는 기능(비어 있음)과 이 처리를 설명 문서에 적는다.

종료

14. MCP 연결을 닫으면 stdin을 닫고 서버가 끝나기를 기다린다. 이 계층은 서버를 강제로 끝내지 않는다.
    - hilbench를 강제 종료하지 않는 정책으로 띄우는 쓰는 법을 설명 문서에 적는다(I8, HB-1).
    - 규격의 `SIGTERM`/`SIGKILL` 권고를 따르지 않는 이유도 적는다.
15. 서버가 비정상 종료하면 기다리던 요청은 모두 "응답 없이 끝남"이다. 다시 띄우거나 다시 보내지 않는다.

대역, 의존, 접점

16. 가짜 MCP 서버는 integration test 안에만 있고 제품에 들어가지 않는다.
    - release로 빌드한 `hbs_rpc` 라이브러리에 대역 코드와 대역 전용 문자열이 없다. 확인 방법을 보고서에 적는다.
    - 대역은 받아들이는 개정마다의 서버, 목록 밖 개정의 서버, `initialize`를 거절하는 서버, 잘못된 응답, 답하지 않음, 서버가 보낸 요청을 흉내 낼 수 있다.
17. 제품 코드와 release 라이브러리에 "hilbench" 낱말과 hilbench 도구 이름이 없다. 확인 방법을 보고서에 적는다.
18. 의존과 기존 시험
    - `hbs_rpc`의 일반 의존이 바뀌지 않는다. `cargo tree --locked -p hbs_rpc -e normal`의 출력을 보고서에 붙인다.
    - 접점 10의 기존 시험이 기대값을 바꾸지 않고 통과한다.
    - gate가 통과한다.
19. `docs\interfaces\hbs_rpc.md`에 MCP 절이 있다.
    - 보장과 수용 기준별 상태
    - 공개 표면과 쓰는 법(`hbs_hilbench`가 연결을 열고 나열·호출하는 순서)
    - 보내는 개정, 받아들이는 목록, 그 근거(발췌 파일과 공식 URL), 개정의 차이가 갇힌 곳
    - 엄격함 목록
    - 규격을 따르지 않거나 읽기가 갈릴 수 있는 곳
      - 따르지 않는 권고: 타임아웃, ping 주기와 재연결, `SIGTERM`/`SIGKILL`. 각각 그 이유를 적는다.
      - 읽기가 갈릴 수 있는 문장: 2025-11-25의 JSON Schema 문장. 매니저 결정 5의 읽기와 그 근거 문장을 적는다.
    - 서버 요청의 처리
    - 2026-07-28 계열을 다루지 않는다는 것과, 그 서버를 만나면 어떻게 끝나는지
    - 호출자가 가정하면 안 되는 것. 예:
      - 응답이 반드시 온다.
      - 도구 목록이 바뀌지 않는다.
      - `isError`가 없거나 false면 hilbench의 성공(`ok`)이다.
      - 이 계층이 다시 보내 준다.
      - 연결이 열리면 hilbench의 도구가 문서 04 §3과 같다.

## 추측 금지

- hilbench `mcp serve`에 대해 다음은 문서에 없다(HC-005, HC-163, Q-08). 이 모듈은 규격을 구현할 뿐 hilbench에 대해 주장하지 않는다. 대역 통과는 실제 연동 완료가 아니다.
  - 어느 개정을 쓰는지
  - 줄 단위 framing을 따르는지(HC-192)
  - `ping` 말고 클라이언트에게 요청을 보내는지(HC-193)
- 규격의 사실은 공식 페이지나 발췌 파일에서 읽는다. SDK의 동작이나 블로그 글로 규격을 대신하지 않는다. 발췌 파일의 스키마 내용은 요약이다. 필수 필드는 schema.ts를 직접 읽을 수 있으면 그것으로 확인한다.
- 도구 결과의 어디에 envelope가 실리는지(HC-164), 도구 실패의 표현(Q-10)을 이 계층에서 정하지 않는다.
- 가정 대장에 없는데 필요한 가정이 생기면 보고서의 "'연동 미검증'으로 둔 가정"에 행으로 제안한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\brief.md`
- 보고서에 규격을 무엇으로 확인했는지 적는다. 공식 페이지를 직접 읽었는지, 발췌 파일로 일했는지다.
- 보고서의 "접점" 절에 더한 표면, 대역의 위치, 개정의 차이가 갇힌 곳을 적는다.
- 창의 마지막 줄: `REPORT T020 r1 <커밋> gate=PASS|FAIL`

## 매니저가 정해야 하는 것 (초안 작성자 reviewer-hbstudio-2. 배분 전에 이 절을 지운다)

1. **배분 시점과 기준.** T014 병합 뒤 main과 "필독"의 확정 커밋을 적는다. HC-192·HC-193은 아래 패치를 넣은 뒤의 번호다.

## 문서 패치 제안 (매니저가 T014 병합 때 main에 넣는다)

### `docs\contracts\assumed-contract.md` HC-163(내용 칸을 바꾼다)

> 가정: `mcp serve`는 `initialize` 절차를 쓰는 MCP 계열로 답한다. hbstudio의 MCP 연결은 개정 `2025-11-25`를 내고, 서버가 돌려준 개정이 받아들이는 목록(지금 2025-11-25, 2025-06-18, 2024-11-05)에 있을 때만 연결한다. 목록과 넣거나 뺀 이유는 `docs\interfaces\hbs_rpc.md`의 MCP 절에 있고, 바꾸는 곳은 `hbs_rpc`의 한 곳이다. 2025-03-26은 batch 수신이 MUST라서 뺐다. 2026-07-28 전용 서버는 `initialize`를 오류로 거절하므로 연결되지 않고 "사용 불가"와 그 오류의 원문을 보인다. 이유: 첫 요청부터 형식이 다르다. 타임아웃 없이 결정적으로 실패하는 쪽을 골랐다(T020 지시서의 매니저 결정). 미정: hilbench가 실제로 쓰는 개정과 계열

출처·상태·소비처·영향 칸은 그대로 둔다. 영향 칸은 "실제 서버와 연결이 되지 않아 MCP 기능 전체가 '사용 불가'가 된다"이다.

### HC-192(새 행, 14.2절)

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-192 | 가정: `mcp serve`는 MCP 규격의 stdio 전송을 따른다. 메시지 하나가 한 줄이고("Messages are delimited by newlines, and MUST NOT contain embedded newlines"), stdout에는 MCP 메시지만 쓰며, 인코딩은 UTF-8이다. 이유: 접점 10이 LF로 메시지를 나눈다. 미정: 줄 끝이 LF인지 CRLF인지, 한 메시지의 최대 길이 | 문서에 없음(관련: 문서 04 §1 L20 "MCP는 stdio 프로토콜이며 stdout에 일반 로그를 섞지 않는다". 규격 2025-11-25 basic/transports). Q-08 | 가정 | hbs_rpc(MCP 연결), 대역 | 메시지를 나누지 못해 모든 응답이 JSON 오류 사건이 되거나 응답 없이 끝난다. 한 줄이 접점 10의 한 줄 한도를 넘으면 연결이 끝난다 |

### HC-193(새 행, 14.2절)

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-193 | 가정: `mcp serve`는 클라이언트에게 `ping` 말고는 요청을 보내지 않는다. hbstudio는 클라이언트 기능(roots, sampling, elicitation)을 선언하지 않는다. 이유: hbstudio는 `ping`에만 답하고, 다른 요청에는 JSON-RPC 오류로 답한다. 미정: 서버가 `ping`을 보내는지, 그 주기, 선언하지 않은 기능의 요청을 보내는지 | 문서에 없음(관련: 규격 2025-11-25 lifecycle "Only use capabilities that were successfully negotiated", ping "MUST respond promptly"). Q-08 | 가정 | hbs_rpc(MCP 연결), 대역 | 서버가 다른 요청을 보내고 그 답을 기다리면, 오류 응답 때문에 그 도구 호출이 실패하거나 끝나지 않는다. 그 요청은 사건으로 보인다 |

### `docs\contracts\questions-for-hilbench.md` Q-08(답을 받기 전의 동작 칸을 바꾼다)

> `initialize` 절차를 쓰는 계열을 가정해 개정 `2025-11-25`를 보내고, 서버가 돌려준 개정이 받아들이는 목록(2025-11-25, 2025-06-18, 2024-11-05)에 있을 때만 연결한다. 목록 밖이거나 `initialize`가 오류로 거절되면 "사용 불가"와 그 응답의 원문을 표시하고 다른 개정으로 다시 시도하지 않는다. 계열 판별(`server/discover`)은 하지 않는다

### `docs\architecture\interfaces.md` 4.10(끝에 더한다)

> - MCP 클라이언트(stdio): `initialize` 절차를 쓰는 계열만 다룬다. 보내는 개정은 2025-11-25이고, 받아들이는 개정 목록과 개정별 차이는 한 곳에 있다. 목록 밖의 개정과 거절된 `initialize`는 원문이 붙은 구분되는 오류이고, 그 뒤 아무것도 새로 보내지 않는다.
> - 연결을 여는 메시지와 도구 호출은 각각 한 번만 나간다. 도구 목록과 도구 결과는 원문 그대로 넘긴다. 결과의 뜻(텍스트인지 구조화인지, `isError`와 hilbench의 `ok`)은 해석하지 않는다.
> - 서버의 `ping`에는 답하고, 그 밖의 서버 요청에는 오류로 답하며 사건으로 알린다.
> - 규격의 타임아웃, 주기적 ping, 재연결, 강제 종료 권고는 따르지 않는다.
> - 호출자가 가정하면 안 되는 것: 연결이 열리면 hilbench의 도구가 문서 04 §3과 같다. `isError`가 없거나 false면 hilbench의 성공이다.
