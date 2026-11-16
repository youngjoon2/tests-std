# T029 hilbench 대역의 MCP 쪽: `mcp serve`로 검사 도구에 가정 행대로 답하기 (`hbs_hilbench_double`)
- task: T029-double-mcp | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T029-double-mcp | base: main@0b18d61de6f3f49f7772103644c75cf0b7f5c20b | Instruction-Rev: 9

이 작업은 T023이 만든 대역 `hbs_hilbench_double`에 MCP 서버 쪽을 더한다. 같은 가정 행(HC-207~HC-212)을 해석 쪽(T027, dev-a)은 해석기로, 이 작업은 대역으로 따로 옮긴다. 이 대역을 띄워 T027의 검사를 끝에서 끝까지 확인하는 계약 시험은 T030이다.

## 문제

- 검사(inspect)는 hilbench의 MCP 서버로만 한다(문서 04 §3, T027).
- 그런데 지금의 대역은 `mcp serve`에 "지원하지 않는 요청"(exit 64)으로 답한다(`crates\hbs_hilbench_double\README.md`). 그래서 검사를 실제 인자로 띄워 확인할 상대가 없다.
- T027의 시험은 크레이트 안의 가짜 서버로 한다. 하지만 libtest를 다시 띄우는 방식으로는 `mcp serve --workspace <dir>` 인자를 받을 수 없다. 실제 인자로 띄우는 끝에서 끝까지의 확인은 이 대역과 T030의 몫이다.

문서와 가정 대장이 정한 것:
- **서버 띄우기**: `mcp serve --workspace 'C:\tc'`(문서 04 §1 L15, HC-005)
- **stdout 규칙**: "MCP는 stdio 프로토콜이며 stdout에 일반 로그를 섞지 않는다."(L20)
- **줄 단위 전송**: 메시지 하나가 한 줄이고 UTF-8이다(HC-192). 서버가 보내는 요청은 `ping`뿐이라고 가정한다(HC-193).
- **초기화**: hbstudio는 `initialize`에 개정 `2025-11-25`를 보내고, 받아들이는 개정은 셋이다(HC-163, `docs\interfaces\hbs_rpc.md`의 MCP 절).
- **검사 도구**: `hilbench_inspect_script`에 `{"path": …}`를 준다(HC-085).
  - 도구의 확인은 HC-209, 인자의 표기는 HC-210이다.
  - 결과의 자리는 HC-207이고, envelope 규칙은 HC-208(HC-200과 HC-196 ①~⑦)이다.
  - 결과의 `data`는 HC-211이다.
- **겹친 키**(두 층):
  - 도구 결과 객체와 `content` 원소에서 같은 키가 겹치면 접점 10(`hbs_rpc`)이 형태 오류로 끝낸다(interfaces.md 4.10, HC-207, FB-9).
  - `text`에 실린 envelope과 그 `data`에서 겹치면 해석기가 형태 오류로 본다(HC-208, HC-196 ⑦).
- **환경**: `mcp serve`의 자식 환경은 HC-212다. 대역은 환경 변수를 읽지 않는다.

## 목표

1. 대역이 `mcp serve --workspace <dir>`를 받으면 stdio MCP 서버로 동작한다.
   - `initialize`, `notifications/initialized`, `tools/list`, `tools/call`에 가정 행대로 답한다.
   - 검사 도구 하나를 알리고, 그 호출에 HC-207~HC-211 모양의 결과를 낸다.
2. 시나리오(정상과 주입 상황)는 T023과 같이 실행 파일의 이름으로 고른다.
3. 대역 자신의 시험이 실제 인자로 대역을 띄워, 메시지 순서, 모양, 종료를 확인한다.
4. 조회(CLI) 쪽의 동작과 시험은 바뀌지 않는다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 3절, 4절의 규칙 3과 6, 5절)
- `crates\hbs_hilbench_double\README.md`와 `src\`(T023의 구조, 시나리오 이름 규칙, 대역 표시, 오류의 계약)
- `docs\04_CLI_MCP_연동_핵심.md` §1(L15·L20), §2(L28), §3(L37~L45), §6(L84~L85)
- `docs\contracts\assumed-contract.md`
  - 0절(대역 표시의 메모)
  - 9절의 HC-085·HC-095
  - 14.2절의 HC-163·HC-164·HC-166·HC-167·HC-192·HC-193, HC-196(①~⑦), HC-200, **HC-207~HC-212**
- `docs\contracts\questions-for-hilbench.md` Q-08~Q-10, Q-13~Q-16, Q-46, Q-47, Q-53
- `docs\architecture\interfaces.md` 4.10(겹친 키 규칙), `docs\architecture\quality-rules.md` FB-9
- `docs\interfaces\hbs_rpc.md`의 MCP 절: 클라이언트가 보내는 것과 받아들이는 개정, 엄격함, 서버 요청의 처리. 대역이 맞춰야 할 상대의 모양이다. 대역은 이 모듈의 코드를 쓰지 않는다.
- `D:\hbstudio-wt\coord\notes\mcp-spec-excerpts.md`(규격 발췌: 초기화, 도구, ping)
- `docs\architecture\overview.md` 5장(T025·T028이 고친 개발 전용 규칙)
- `D:\hbstudio-wt\coord\notes\drafts\T027-hilbench-inspect-brief-v3.md`의 수용 기준(해석기가 어떤 상황을 어떻게 받는지. T027은 아직 배분 전이라 초안이다)
- 해석기(`hbs_hilbench`)의 소스, 타입, fixture는 읽지 않는다(아래 "그 밖의 제약")

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/**
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench_double/Cargo.toml (일반 의존 `serde_json` 하나를 더하는 것만. T028 규칙 4)
- Cargo.lock (그 연결만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: 없음. 해석기(접점 7)나 `hbs_rpc`(접점 10)의 코드·타입을 쓰지 않는다.
- 제안할 접점: 없음. 대역의 계약은 README에 적는다.

### 승인된 의존성 변경
- 대역의 일반 의존에 `serde_json`(=1.0.154. 이미 lock에 있다)을 더한다. T028이 개발 전용 규칙 4를 이렇게 바꿨다.
- 일반 의존과 build 의존에 워크스페이스 패키지를 두지 않는다(T025 규칙 1). dev 의존의 `hbs_hilbench`·`hbs_catalog`는 T024가 계약 시험용으로 이미 더했다. 이 작업은 dev 의존을 더하지도 빼지도 않는다. 이 작업의 MCP 시험은 해석기를 쓰지 않는다(해석기를 쓰는 확인은 T030이다).
- 다른 외부 의존은 없다.

### 범위 밖
- **계약 시험(T030)**: 해석기(T027)와 `hbs_rpc`를 써서 대역을 확인하는 것
- **다른 MCP 도구**: 목록에 넣지 않는다(결정 2).
  - 조회 도구(`hilbench_capabilities` 등. 조회는 CLI다, T022 결정 1)
  - 실행 도구(`hilbench_start_run`, `hilbench_get_job` 등, M6)
- **다른 MCP 기능**: resources, prompts, logging, 목록 바뀜 알림, 2026-07-28 계열, 받아들이는 다른 두 개정(결정 1)
- **파일과 경로**: 검사할 파일을 읽는 것, `path`와 `--workspace`를 해석하는 것(결정 5)
- **기록**: 대역이 받은 메시지를 파일로 남기는 것(결정 3)
- **조회(CLI) 쪽의 변경**: T023의 시나리오와 응답
- **다른 패키지**: `tools/`, `docs/`, 다른 패키지의 수정
- **`hbs_rpc`의 겹친 키 검사**: T026이 구현한다. 이 작업은 그 입력을 낼 뿐이다.

### 그 밖의 제약
- **응답은 가정 행에서 손으로 옮긴다**(FX-3, AGENTS.md 4절 규칙 6).
  - `hbs_hilbench`나 `hbs_rpc`의 소스, 타입, fixture를 읽거나 복사해 응답을 만들지 않는다. T027이 병합되었더라도 같다.
  - 응답의 각 필드가 어느 HC 행(또는 규격 문장)에서 왔는지 응답 옆에서 알 수 있다.
- **MCP 규격의 사실은 규격에서 읽는다.**
  - 공식 페이지나 발췌 파일이 근거다.
  - 대상은 초기화 결과의 필수 필드, 도구 객체, 도구 결과의 모양, `ping`, JSON-RPC 오류 코드다.
  - 보고서에 무엇으로 확인했는지 적는다.
- **값은 가짜다**(FX-1·FX-2).
  - 명령 이름, 경로, 메시지는 문서의 예시나 누가 봐도 지어낸 자리표시 값이다.
  - 서버 정보(`serverInfo`)의 이름과 버전도 자리표시 값이다. 실제 hilbench라고 주장하지 않는다.
- **시나리오는 실행 파일의 이름으로만 고른다**(T023과 같다).
  - 환경 변수, 설정, 작업 폴더나 실행 파일 옆의 파일, 시계를 읽지 않는다.
  - `--workspace`의 값도 시나리오를 바꾸지 않는다.
- **하는 일만 한다.**
  - stdin에서 줄을 읽고 stdout에 답을 쓴다. stdout에는 MCP 메시지만 쓴다(문서 04 §1 L20).
  - 파일을 쓰지 않는다. 네트워크를 쓰지 않는다. 다른 프로세스를 띄우지 않는다. sleep하지 않는다. 창을 만들지 않는다.
  - stdin이 닫히면(EOF) 곧 끝난다. 해석기는 이 서버를 강제 종료하지 않으므로(I8) 이것이 유일한 정상 종료다.
- **조용히 정상인 척하지 않는다.**
  - 모르는 시나리오 이름, 모르는 인자, 모르는 메서드, 깨진 줄에는 정해진 오류로 답한다(수용 기준 6).
  - 그 오류의 모양은 대역 자신의 계약이며 hilbench의 것이라고 주장하지 않는다.
- **외부 입력**(어떤 줄, 어떤 인자)으로 panic하지 않는다(ER-5).
  - 시험 밖에서 `unwrap`, `expect`를 쓰지 않는다.
  - 받은 줄을 쌓아 두지 않는다(메모리).
- 이 PC에서 hilbench를 찾거나 실행하지 않는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나다.
- 대역 패키지의 시험은 지금 gate에서 약 106초를 쓴다(cli 약 63초, contract 약 43초. T024 보고서). 새 시험은 프로세스를 띄우는 횟수를 필요한 만큼으로 둔다. 기존 시험을 느리게 만들지 않는다. 이 패키지의 시험 전체가 gate에서 쓰는 시간을 보고서에 적는다.
- 패키지 안의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

### 매니저 결정

1. **개정.** 대역이 답하는 개정은 `2025-11-25` 하나다. 시나리오 "초기화 거절"을 두어 끝에서 끝까지 "사용 불가(이유)"를 T030이 확인하게 한다. 받아들이는 다른 두 개정과 목록 밖 개정의 경우는 T020의 시험 서버가 이미 확인하므로 대역에서 되풀이하지 않는다.
2. **도구 목록.** 정상은 검사 도구 하나다.
   - 문서에 다른 도구의 이름은 있지만 그 인자와 결과는 가정 대장에 없다(HC-089~HC-091, Q-09). 알리면 inputSchema를 지어내게 된다.
   - 해석기가 이름으로만 고르는지는 시나리오 "다른 도구 함께"(누가 봐도 가짜인 도구)로 본다.
3. **기록.** T023처럼 파일을 쓰지 않는다. "검사 호출이 한 번만 나간다"는 T027의 시험(크레이트 안의 가짜 서버의 기록)이 확인한다.
4. **초기화 전에 온 도구 요청.** JSON-RPC 오류로 답한다.
   - 규격은 클라이언트가 `initialized` 전에 ping 밖의 요청을 보내지 않아야 한다고 한다(발췌 파일 1.2절).
   - 대역이 이것을 드러내면 해석기의 순서 결함이 계약 시험에서 보인다.
5. **`path`와 `--workspace`.** 대역은 둘 다 해석하지 않는다. 파일을 읽지 않고, 결과는 시나리오로만 정해진다.
   - 작업 폴더 밖의 경로를 보내지 않는 것은 해석기의 책임이다(T027 결정 3).
   - 실제 hilbench가 밖의 경로에 무엇을 하는지는 미정이다(Q-13).
6. **담당과 시점.** 담당은 dev-b다. 기준은 T024와 T028이 병합되고 HC-207~HC-212와 겹친 키 규칙이 들어간 main이다. T027과는 경로가 겹치지 않아 동시에 진행할 수 있다. 리뷰는 reviewer-hbstudio-2다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(HC ID, 규격 문장, 문서 절과 줄)를 적는다.

서버의 시작과 끝

1. 대역은 인자가 정확히 `mcp serve --workspace <dir>`일 때 MCP 서버로 동작한다(HC-005).
   - `<dir>`은 어떤 문자열이든 받는다(한글, 공백). 대역은 그 폴더를 열거나 만들지 않는다.
   - 인자 순서가 다르거나 빠지거나 더해지면 T023의 "지원하지 않는 요청" 계약대로 답한다.
2. stdin이 닫히면 대역은 곧 끝난다(종료 코드는 README에 적는다).
   - 시나리오 "답하지 않음"에서도 같다.
   - 시험이 열린 요청이 있는 상태에서 stdin을 닫아 확인한다.
3. stdout에는 MCP 메시지만, 한 줄에 하나씩, LF로 끝나게 쓴다(HC-192, 문서 04 §1 L20). stderr는 정상 시나리오에서 비어 있다.

초기화와 도구 목록

4. `initialize`에 결과로 답한다. 그 뒤의 `notifications/initialized`를 받는다.
   - **결과의 모양**: `protocolVersion`은 `2025-11-25`다(결정 1). `capabilities`에 `tools`가 있다. `serverInfo`(자리표시 값)가 있다. 규격의 필수 필드를 지킨다.
   - **초기화 전의 요청**: `notifications/initialized`가 오기 전에 온 `tools/list`·`tools/call`에는 JSON-RPC 오류로 답한다(결정 4). 이것은 대역의 계약이다.
   - **두 번째 `initialize`**: JSON-RPC 오류로 답한다.
5. `tools/list`에는 정상 시나리오에서 도구 하나를 알린다(HC-209, 결정 2).
   - 이름은 `hilbench_inspect_script`다.
   - `inputSchema`는 `type: "object"`이고 `properties`에 `path`(문자열)가 있으며, `required`는 `["path"]`다.
   - 다음 페이지는 없다.
6. 대역 자신의 오류. 다음에 각각 정해진 JSON-RPC 오류로 답한다. 연결은 계속된다. 시험이 각 경우를 확인한다.
   - 모르는 메서드: 규격의 "Method not found"
   - JSON이 아닌 줄, id가 없는 요청
   - 대역이 모르는 도구 이름의 `tools/call`
   - `path`가 없거나 문자열이 아닌 인자
   - 응답할 수 없는 줄에 대해 무엇을 하는지(답 없음, stderr)를 README에 적는다.

검사 결과

7. 정상 시나리오의 `tools/call`(`hilbench_inspect_script`, `{"path": <문자열>}`) 결과는 HC-207~HC-211의 모양이다.
   - **자리**: `content`에 `type: "text"` 원소 하나가 있다. 그 `text`가 envelope JSON 문서 하나다. `isError`는 없거나 거짓이다(HC-207).
   - **envelope**: `schema_version` 정수 1, `ok: true`, `data`(HC-208).
   - **`data.errors`**: 문자열 오류 하나와 위치 오류 하나를 담는다(HC-211). 위치 오류는 아는 키 `message`, `line`, `tc`, `sequence`, `command`를 모두 가진다.
   - **`command_samples`**: 자리표시 값으로 있다.
   - **`truncated`**: `false`다.
   - `path`의 값은 결과를 바꾸지 않는다(결정 5).
   - 시험이 결과의 `text`를 JSON으로 읽어 행이 정한 키와 타입을 확인한다. fixture에서 필수 키를 빼면 시험이 실패한다(TS-1).
8. 시나리오는 적어도 다음을 둔다. 다른 메시지는 정상과 같다. 각 시나리오의 대상, 내는 것, 근거 행, 그리고 그것을 거절해야 하는 층(접점 10 또는 해석기)을 README의 표에 적는다.

   | 시나리오 | 내는 것 | 근거 |
   |---|---|---|
   | 도구 없음 | 빈 `tools` 목록 | HC-209 |
   | path 없는 schema | 검사 도구의 `properties`에 `path`가 없음 | HC-209 |
   | 다른 필수 인자 | `required`에 `path`와 자리표시 키 하나 | HC-209 |
   | 다른 도구 함께 | 검사 도구 + 누가 봐도 가짜인 도구 하나 | HC-209(이름으로만 고른다) |
   | text 아님 | `content` 원소가 text가 아님 | HC-207 |
   | 원소 둘 | `content`에 text 원소 둘 | HC-207 |
   | 도구 실패 | `isError: true`와 `ok:false` envelope. 따로 envelope 없는 `isError: true` | HC-207 |
   | `ok:false` | `error.code`가 `busy`인 것과 모르는 code인 것 | HC-208, HC-103·HC-107 |
   | 모르는 schema 버전 | `schema_version` 2 | HC-208, HC-200 |
   | envelope 겹친 키 | `text`에 실린 envelope의 최상위에서 같은 키가 두 번(예: `ok`). 따로 `data` 안에서 두 번(예: `errors`) | HC-208(HC-196 ⑦). 해석기가 형태 오류로 본다 |
   | 도구 결과 겹친 키 | `tools/call` 결과 객체에 `isError`가 두 번(`true`, 그다음 `false`). 따로 `content` 원소 안에 `text`가 두 번 | HC-207, interfaces.md 4.10. 접점 10이 형태 오류로 끝낸다 |
   | `null` | 아는 선택 키의 값 `null`(예: `truncated`) | HC-196 ④ |
   | 다른 키 | 행이 정하지 않은 키가 더해진 결과(오류가 아니어야 하는 경우) | HC-196 ⑤ |
   | message 없는 위치 오류 | `message` 없이 다른 키만 있는 객체 | HC-211 |
   | 위치 키 타입 다름 | `tc`가 참/거짓 | HC-211, HC-196 ④ |
   | 잘림 | `truncated: true`, 그리고 따로 `truncated` 없음 | HC-211 |
   | 빈 오류 | `errors: []` | HC-211(통과가 아님) |
   | 검사 중 ping | 결과를 주기 전에 서버가 `ping`을 보내고 그 답(빈 결과)을 받은 뒤에야 결과를 준다 | HC-193, T027 결정 6 |
   | 답하지 않음 | `tools/call`에 답하지 않고 EOF까지 기다린다 | T027 수용 기준 3 |
   | 호출 중 종료 | `tools/call`을 받으면 답 없이 0이 아닌 코드로 끝난다 | T027 수용 기준 3 |
   | JSON-RPC 오류 | `tools/call`에 JSON-RPC 오류 응답 | T027 수용 기준 6 |
   | 초기화 거절 | `initialize`에 JSON-RPC 오류 | HC-163, 결정 1 |

   - 한 시나리오는 실행마다 같은 바이트를 낸다(받은 요청의 id만 응답에 따라 들어간다).
   - 두 겹친 키 시나리오에서는 시험이 겹친 키가 보낸 줄의 원문에 실제로 두 번 있음을 확인한다. 줄을 JSON 값으로 읽으면 겹침이 보이지 않을 수 있다.
9. 검사 중 ping 시나리오에서, 대역은 `ping`의 답이 올 때까지 결과를 보내지 않는다. 답이 오지 않은 채 stdin이 닫히면 결과 없이 끝난다. 시험이 두 경우를 확인한다.

조회 쪽과 패키지

10. 조회(CLI) 쪽의 인자, 응답, 시나리오, 대역 표시가 바뀌지 않는다. T023과 T024의 시험이 기대값을 바꾸지 않고 통과한다. 예외는 하나다. `mcp serve --workspace <dir>`를 "지원하지 않는 요청"으로 확인하던 기존 단정은 이 작업이 바꾼다. 전과 후를 보고서에 적는다.
    - MCP 시나리오 이름으로 CLI 조회를 부르면 정상과 같은 응답이다. 대역 표시의 `scenario`만 그 이름이다.
    - CLI 시나리오 이름으로 `mcp serve`를 띄우면 정상 MCP 동작이다. 이 규칙을 README에 적는다.
11. 대역의 일반 의존은 `serde_json` 하나다. 일반 의존과 build 의존에 워크스페이스 패키지가 없다. dev 의존은 T024가 더한 것 그대로다. gate의 개발 전용 검사(T025·T028)가 통과한다. 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`의 출력을 붙인다.
12. 응답의 각 필드가 어느 HC 행이나 규격 문장에서 왔는지 알 수 있다(FX-3).
    - 보고서에 그 방식을 적는다.
    - 가정 행 하나가 바뀔 때 고칠 곳의 예도 적는다(예: HC-211의 `truncated` 이름).
13. README에 MCP 절이 있다.
    - 지원하는 메서드와 도구
    - 초기화 결과
    - 시나리오 표(거절해야 하는 층 포함)
    - 대역 자신의 오류
    - EOF와 종료
    - 답하지 않는 것(범위 밖 목록)
    - "실제 hilbench가 아니며 대역 통과는 연동 완료가 아니다"(TS-10)
14. 시험이 띄우는 대역 프로세스의 수를 아낀다(T024 리뷰의 권고).
    - 새 MCP 시험은 시나리오 하나에 프로세스 하나를 기준으로 한다. 한 프로세스 안에서 그 시나리오의 메시지 순서를 본다. 더 띄우는 경우는 이유를 보고서에 적는다.
    - 보고서에 새 시험이 띄우는 프로세스의 수와, 이 패키지의 시험 전체가 gate에서 쓴 시간을 적는다(T024 때 개발자의 실행에서 약 106초, 리뷰어의 실행에서 약 49초였다).

## 추측 금지

- 가정 대장과 규격에 없는 도구, 인자, 결과 키를 hilbench의 것처럼 만들지 않는다. 필요하면 구현하지 말고 보고서에 행을 제안한다.
- 다음을 정하지 않는다. 대역은 가정 행 하나의 모양을 따를 뿐이다.
  - 실제 hilbench가 어느 개정으로 답하는지(Q-08)
  - 서버 요청을 보내는지(Q-47)
  - 검사 결과의 키(Q-15·Q-16)
  - 경로 표기(Q-13)
  - 같은 키를 두 번 내는 일이 있는지(HC-196·HC-207의 미정)
- 대역의 오류 응답(6번)과 종료 코드를 hilbench의 동작이라고 적지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T029-double-mcp\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T029-double-mcp\brief.md`
- 보고서에 다음을 적는다.
  - 시나리오 목록
  - 응답 표의 위치
  - 규격을 무엇으로 확인했는지
  - 가정 행을 바꿀 때 고칠 줄의 예
  - `cargo tree` 출력
- 창의 마지막 줄: `REPORT T029 r1 <커밋> gate=PASS|FAIL`
