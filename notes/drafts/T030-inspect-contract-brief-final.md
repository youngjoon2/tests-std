# T030 hilbench 검사의 계약 시험: 대역의 MCP 쪽을 띄워 T027의 검사를 끝에서 끝까지 (`hbs_hilbench_double`의 시험)
- task: T030-inspect-contract | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T030-inspect-contract | base: main@__MAIN__ | Instruction-Rev: 9

## 문제

T027(해석, `hbs_hilbench`의 검사)과 T029(대역의 MCP 쪽)는 같은 가정 행(HC-207~HC-212)을 두 사람이 따로 옮겼다. 그래서 두 시험의 범위가 나뉜다.
- 해석기의 시험은 크레이트 안의 가짜 서버로 한다. libtest를 다시 띄우는 방식이라 `mcp serve --workspace <dir>` 인자를 받을 수 없다(접점 7 문서 9.5절).
- 대역의 시험은 해석기를 쓰지 않는다(T029 지시서).

실제 인자로 대역을 띄워 해석기의 검사를 돌린 시험이 아직 없다. TS-7은 대역을 상대로 한 계약 시험을 요구한다. 이 작업은 "문서에 있는 것만" 구성의 검사 부분이고, 조회 부분(T024)과 짝이다. 두 사람의 읽기가 어긋나면 여기서 드러나야 한다.

T029 r1 리뷰의 경미한 결함 둘도 이 작업에서 해소한다(`tasks\T029-double-mcp\review-r1.md`).
- 겹친 키 시나리오의 시험은 키의 토큰 수만 센다. 두 키가 같은 객체 안에 있는지는 보지 않는다.
- ping을 기다리는 중에 온 둘째 검사 호출의 거절(`-32002`. 대역 README "대역 자신의 오류와 종료")을 고정하는 시험이 없다.

## 목표

1. 대역 패키지의 integration test가 대역을 시나리오 이름의 사본으로, `mcp serve --workspace <dir>` 인자로 띄운다. 해석기의 검사 세션을 열고 검사를 끝에서 끝까지 돌린다.
2. 대역의 MCP 시나리오마다 기대 결과를 가정 행과 두 문서(접점 7 문서 9절, 대역 README "MCP 검사 서버" 절)에서 계산해 고정한다.
   - 결과는 세션의 사용 불가(`InspectUnavailable`), 검사의 `InspectOutcome` 갈래, 또는 연결의 오류다.
   - 오류의 원문, 근거 HC 목록, 잘림의 세 상태, 검사의 성격을 함께 본다.
3. 겹친 키는 두 층을 나눠 본다.
   - 도구 결과 객체와 `content` 원소에서 겹치면 접점 10이 거절한다(`interfaces.md` 4.10). 해석기의 결과는 `Mcp(InvalidResult(DuplicateKey))`다.
   - `text`에 실린 envelope와 그 `data`, 그리고 도구의 `inputSchema.properties`에서 겹치면 해석기가 거절한다(HC-208, HC-196 ⑦, 접점 7 문서 9.2·9.3).
4. 두 구현이 어긋나는 곳을 찾으면 대역 쪽은 고치고 해석기 쪽은 보고한다(결정 1).
5. T029 r1 리뷰의 경미한 결함 둘을 시험으로 해소한다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 3절, 4절의 규칙 6, 5절, 9절)
- `docs\contracts\assumed-contract.md` 14.2절의 HC-005·HC-085·HC-095·HC-163·HC-164·HC-166·HC-167·HC-192·HC-193, HC-196(①~⑦)·HC-200, **HC-207~HC-212**. 17절
- `docs\contracts\questions-for-hilbench.md` Q-10, Q-13~Q-17, Q-53
- `docs\interfaces\hbs_hilbench.md` 9절(T027)
  - 9.1 세션의 소유와 사용 순서, 사건 구동은 호출자 책임
  - 9.2 도구 확인과 경로의 판정
  - 9.3 `InspectOutcome`의 갈래와 원문
  - 9.4 위치, 9.5 근거와 시험, 9.6 가정하면 안 되는 것
  - 같은 크레이트의 `src/inspect_tests.rs`의 `drive`(사건과 응답을 함께 구동하는 예)
- `docs\interfaces\hbs_rpc.md`의 MCP 절(T020·T026): `McpError`의 구분, `InvalidKind::DuplicateKey`, 종료 정책
- `docs\architecture\interfaces.md` 4.7, 4.10. `docs\architecture\quality-rules.md` FB-9, TS-1·TS-5·TS-6·TS-7·TS-10, FX-3
- `crates\hbs_hilbench_double\README.md`의 "MCP 검사 서버" 절: "메서드와 초기화", "MCP 시나리오"(받는 층의 기대 칸), "대역 자신의 오류와 종료", "지원 범위"
- `D:\hbstudio-wt\coord\tasks\T029-double-mcp\review-r1.md`(경미한 결함 둘)
- `D:\hbstudio-wt\coord\tasks\T024-hilbench-contract\brief.md`(같은 틀. 결정 1의 어긋남 처리)와 `crates\hbs_hilbench_double\tests\contract.rs`(T024. 대역 사본을 만들고 띄우는 방식)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/tests/**
- crates/hbs_hilbench_double/src/**와 README.md(결정 1·2)
- crates/hbs_hilbench_double/Cargo.toml의 `[dev-dependencies]`(결정 3)
- Cargo.lock(결정 3)

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench_double/Cargo.toml (`[dev-dependencies]`에 `futures`를 더하는 것만. 결정 3)
- Cargo.lock (`hbs_hilbench_double` 항목에 `futures` 연결 한 줄만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: hilbench 클라이언트의 검사(접점 7 9절, T027 확정분), MCP 클라이언트(접점 10, T020·T026)
- 제안할 접점: 없음

### 승인된 의존성 변경
- 대역 패키지의 dev 의존에 `futures`(=0.3.31, `default-features = false`, features `std`·`async-await`·`executor`)를 더한다. 이미 lock에 있고 `hbs_rpc`·`hbs_hilbench`가 쓰는 판이다(결정 3).
- 일반·build 의존은 바뀌지 않는다(개발 전용 규칙 1·4). dev 의존의 `hbs_hilbench`·`hbs_catalog`·`serde_json`은 그대로다.

### 범위 밖
- **`hbs_hilbench`과 `hbs_rpc`의 수정.** 어긋남이 그쪽이면 보고서에 결함으로 적어 요청한다(결정 1).
- **조회(T024의 범위)**: 조회 다섯과 그 시나리오. 기존 시험의 기대값은 바뀌지 않는다.
- **다른 기능**: "제안 포함" 구성, 실행·job·결과(M6), Batch inspect, build 검사(Q-17)
- **모델 계층과 화면의 일**: 저장 여부, revision 연결, 행 찾기(접점 7 9.4), 대역 표시를 화면에 잇는 일

### 그 밖의 제약
- **기대값은 가정 행과 문서에서 계산한다**(TS-5). 해석기나 대역을 실행한 출력을 복사해 기대값으로 삼지 않는다. 기대값 옆에 근거(HC ID, 두 문서의 절)를 적는다.
- **두 구현의 내부를 기대값에 쓰지 않는다**(FX-3, AGENTS.md 4절 규칙 6).
  - 시험은 해석기의 공개 표면과 대역의 실행 파일만 쓴다.
  - 해석기의 fixture나 내부 타입으로 대역의 출력을 만들거나 고치지 않는다. 새 시나리오의 응답도 가정 행에서 손으로 옮긴다.
- **어긋남의 판정**(결정 1). 기준은 가정 행이다.
  - 대역이 행과 다르면 이 작업에서 대역을 고친다.
  - 해석기가 행과 다르면 고치지 않고 결함으로 보고한다. 시험은 행의 기대값으로 남기고, gate가 실패하면 `status: blocked`로 보고한다. 기대값을 해석기에 맞추지 않는다.
  - 행이 정하지 않은 것이면 둘 다 고치지 않고 멈추고 보고한다.
- **사건 구동.** 접점 7 9.1에 따라 시험이 `McpEvents`를 준비·검사·닫기 동안 응답 future와 함께 구동한다. 실행기는 `futures`의 것을 쓴다(결정 3).
- **시험 시간**(T029 지시서와 같은 기준).
  - 시나리오 하나에 대역 프로세스 하나(세션 하나)를 기준으로 한다. 한 세션 안에서 그 시나리오의 순서를 본다. 더 띄우는 경우는 이유를 보고서에 적는다.
  - 보고서에 새 시험이 띄우는 프로세스 수와, 이 패키지의 시험 전체가 gate에서 쓴 시간을 적는다.
- **띄운 대역은 남지 않는다.**
  - 해석기는 대역을 강제 종료하지 않는 종류로 띄운다(9.1, I8). 끝은 stdin 닫기와 종료 대기뿐이다.
  - `mcp-silent`처럼 스스로 끝나지 않는 시나리오는 시험이 세션을 닫아 끝낸다(대역은 EOF에서 끝난다).
  - 시험 뒤에 남은 프로세스를 실행 파일 경로로 확인해 보고서에 적는다. sleep으로 기다리지 않는다(TS-6).
- **이 PC에서 hilbench를 찾거나 실행하지 않는다.** 대역만 쓴다. 검사할 파일은 시험이 `target\` 아래에 만든 가짜 CSV다. 대역은 그 파일을 읽지 않는다(README "MCP 검사 서버").
- 시험 입력은 작게 둔다. cargo는 한 번에 하나다(`AGENTS.md` 5절).

### 매니저 결정

1. **어긋남의 처리.** T024 결정 1과 같다. 대역 쪽이 행과 다르면 이 작업에서 고친다(`src/**`와 README를 수정 가능 경로에 둔다). 해석기 쪽은 보고만 한다.
2. **`inputSchema.properties`에 `path`가 두 번인 시나리오.** 이 작업에서 대역에 하나 더하고, 끝에서 끝까지 "사용 불가"를 확인한다.
   - 접점 7 9.2는 이 경우를 해석기의 형태 오류로 정했다. 접점 10은 `properties`의 안쪽을 읽지 않는다(T026).
   - 시나리오 이름은 개발자가 정해 README의 표에 적는다.
3. **실행기.** 대역 패키지의 dev 의존에 `futures`를 승인한다(위 "승인된 의존성 변경"). T027은 사건 구동을 호출자에게 두었고, `McpEvents`는 futures의 `Stream`으로만 구동할 수 있다(T027 r1 보고서 "설계 결정").
4. **대역 표시.** 정상 시나리오 하나에서만, 같은 사본으로 CLI `capabilities`를 한 번 조회한다. 대역 표시의 `scenario`가 `normal`인지 확인한다. MCP 쪽에는 대역 표시가 없고 `serverInfo`는 자리표시 값일 뿐이다(README "메서드와 초기화").
5. **담당과 시점.** 담당은 dev-b, 리뷰는 reviewer-hbstudio-2다. 기준은 T027이 병합된 main이다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 결과 종류의 이름은 접점 7 문서 9절의 이름을 쓴다.

띄우기와 정상

1. 시험은 빌드된 대역을 한글과 공백이 든 폴더에 시나리오 이름의 사본으로 복사한다(T024와 같은 방식. README "지정과 호출"). 그 경로를 `InspectRequest`에 실행 파일로 주고, 한글·공백이 든 작업 폴더를 준다.
   - 대역은 `mcp`, `serve`, `--workspace`, 작업 폴더의 네 argv로 띄워진다(HC-005, 9.1).
   - 검사할 파일은 작업 폴더 안의 한글·공백 경로다.
2. 정상 시나리오(`hbs_hilbench_double`)에서 `prepare`가 `InspectReady`를 내고, 검사 한 번이 `InspectOutcome::Inspection`을 낸다. 시험이 확인하는 것은 다음과 같다.
   - **연결**: 개정 `2025-11-25`(T029 결정 1). 선택한 도구는 `hilbench_inspect_script`다(HC-209, 9.2).
   - **오류 목록**: 받은 순서대로 둘이다(HC-211, README의 정상 `data` 표).
     - 첫째는 Text `placeholder-string-error`다.
     - 둘째는 Location이다. 원문 전체를 가지고 `message`·`line`·`tc`·`sequence`·`command`를 꺼낸다.
     - `row_reference()`는 TC#가 `"007"`(문자열의 인용만 푼 값), Sequence가 `"3"`(정수 토큰 그대로)다(9.4).
   - **잘림**: `NotTruncated`다.
   - **command_samples**: 원문 `{"placeholder-sample":"placeholder-only"}`이 보존된다.
   - **성격**: `LimitedStatic`, build는 `NotProvided`다(9.3, HC-086, Q-17).
   - **요청의 기록**(`InspectRecord`): 송신 경로 문자열이 HC-210의 표기다(역슬래시만 슬래시로 바꾼 절대 경로, 한글·공백 그대로). 원래 PathBuf, 작업 폴더, 개정, 도구의 원문이 붙는다(9.3). 대역은 `path`를 결과에 싣지 않으므로(T029 결정 5) 보낸 경로는 이 기록으로만 본다.
   - **근거**: 결과의 근거 목록이 9.5의 Documented·Assumed 두 목록과 같다.
   - **순서**: 대역의 stderr가 비어 있다. 해석기가 초기화 순서를 지켰다는 뜻이다. 대역은 `initialized` 전의 도구 요청과 두 번째 `initialize`를 오류로 답한다(README "메서드와 초기화"·"대역 자신의 오류와 종료").
   - **대역 표시**(결정 4): 같은 사본의 CLI `capabilities`가 대역 표시 `scenario: "normal"`을 드러낸다.
3. 세션을 `close()`로 닫으면 대역이 stdin EOF로 끝나고 종료 값이 0이다(README "대역 자신의 오류와 종료"의 정상 EOF 종료). 해석기는 대역을 강제 종료하지 않는다.

시나리오별 기대

4. 대역의 MCP 시나리오마다 해석기의 결과가 다음과 같다. "사용 불가"는 `prepare`의 `InspectUnavailable`이고, 그 밖은 검사 한 번의 `InspectOutcome`이다. 시나리오 이름은 README "MCP 시나리오"의 접미사다.

   | 시나리오 | 기대 | 근거 |
   |---|---|---|
   | `mcp-no-tools` | 사용 불가(도구 없음). 얻은 목록 전체가 붙는다. 검사 호출이 나가지 않는다 | HC-209, 9.2 |
   | `mcp-no-path` | 사용 불가(`properties`에 `path` 없음) | HC-209, 9.2 |
   | `mcp-extra-required` | 사용 불가(`required`에 모르는 키) | HC-209, Q-53, 9.2 |
   | (결정 2의 새 시나리오) | 사용 불가(`properties` 객체의 겹친 키 `path`. 해석기의 형태 오류) | 9.2, FB-9 |
   | `mcp-extra-tool` | 정상과 같은 `Inspection`. 가짜 도구를 쓰지 않는다 | HC-209 |
   | `mcp-non-text`, `mcp-two-content` | `Invalid`(envelope 자리의 형태 오류) | HC-207, 9.3 |
   | `mcp-tool-error` | `ToolFailure`. 안의 envelope은 `ok:false`의 `code`·`message` 원문 | HC-207, 9.3 |
   | `mcp-tool-error-text` | `ToolFailure`. 안의 envelope은 해석 오류(JSON 문서가 아님)이고, 형태 오류(`Invalid`)로 바꾸지 않는다 | HC-207, 9.3 |
   | `mcp-busy`, `mcp-unknown-error` | `Envelope { code, message }`. `code`가 원문 그대로(`busy`, 모르는 자리표시 값) | HC-208, HC-103·HC-107 |
   | `mcp-schema-2` | `Invalid`(모르는 schema 버전) | HC-208, HC-200 |
   | **`mcp-duplicate-envelope`, `mcp-duplicate-data`** | **`Invalid`(해석기의 형태 오류, 겹친 키 `ok` / `errors`와 그 객체 경로).** 접점 10은 통과시킨다(`text`는 문자열이다) | HC-208(HC-196 ⑦), FB-9, 9.3 |
   | **`mcp-duplicate-result`, `mcp-duplicate-content`** | **`Mcp(InvalidResult { kind: DuplicateKey { key }, .. })`(접점 10의 형태 오류. 키 `isError` / `text`).** `Inspection`으로도 `ToolFailure`로도 나오지 않는다 | `interfaces.md` 4.10, HC-207, 9.3 |
   | `mcp-null` | `Invalid`(`truncated`의 `null`) | HC-196 ④ |
   | `mcp-extra-keys` | `Inspection`(오류가 아님) | HC-196 ⑤ |
   | `mcp-no-message` | `Inspection`. 그 원소는 `message` 없는 Location이고 원문을 가진다 | HC-211, 9.3 |
   | `mcp-location-type` | `Invalid`. 원소 index가 든 필드 경로와 앞 512바이트 발췌 | HC-211, HC-196 ④, 9.3 |
   | `mcp-truncated` / `mcp-no-truncated` | `Truncated` / `Unknown`. 둘 다 결과를 "전부"로 주지 않는다 | HC-211, LINT-2, 9.3 |
   | `mcp-empty-errors` | `Inspection`, 빈 목록. "통과"를 나타내는 값이 없다 | HC-211, HC-086, 9.6 |
   | `mcp-ping` | `Inspection`. 서버의 `ping`에 접점 10이 답한 뒤 결과가 온다. 시험은 사건을 구동한다(9.1) | HC-193, T027 결정 6 |
   | `mcp-silent` | 시험이 세션을 닫으면 `Mcp(NoResponse)`. 다시 보내지 않는다. 대역은 EOF에서 0으로 끝난다 | 9.1, README |
   | `mcp-exit` | `Mcp(NoResponse)`. 서버를 다시 띄우지 않는다. 종료 대기가 17을 준다 | 9.1, README |
   | `mcp-rpc-error` | `Mcp(Rejected)`. `code` `-32000`과 `message` 원문 | 9.3, 접점 10 |
   | `mcp-init-error` | 사용 불가. 초기화 거절(`Rejected`, `code` `-32602`)의 원래 구분과 원문 | HC-163, 9.2 |

   - 오류에는 원문(받은 `Message`, `text`의 발췌)이 붙는다(9.3).
   - 세션 단위 시나리오에서는 검사 호출이 나가지 않는 것을 결과의 종류로 확인한다. 대역은 받은 것을 기록하지 않는다(T029 결정 3).
5. 겹친 키의 두 층은 결과에서 구분된다. 시험이 각 경우의 오류가 어느 층에서 왔는지 단정한다. `Mcp(InvalidResult(DuplicateKey))`인지, 해석기의 `Invalid`인지, `properties`의 겹침이면 사용 불가의 형태 오류인지다.

경로, 실행 파일, 대역 자신의 오류

6. 작업 폴더 밖의 파일과 상대 경로를 주면 `inspect`가 보내기 전에 `InspectUnavailable`이다(9.1·9.2).
   - 대상: `..`로 빠져나가는 경로, 접두사만 같은 형제 폴더(작업 폴더 `…\w`에 대해 `…\w2\a.csv`), 다른 드라이브.
   - 세션은 그 뒤에도 쓸 수 있고, 이어서 낸 정상 검사가 `Inspection`을 낸다.
7. `InspectRequest`에 없는 파일, 상대 경로, `.cmd`를 실행 파일로 주면 대역이 띄워지지 않는다.
   - 빈 실행 파일은 `InspectRequest::new`가 거절한다.
   - 상대 경로, 없는 파일, `.cmd`는 `connect`에서 접점 10의 실행 전 거절 종류가 그대로 온다(9.1).
   - 다른 실행 파일을 시도하지 않는다.
8. 모르는 시나리오 이름의 대역은 stdout을 비운 채 exit 64로 끝난다(README "지원하지 않는 요청과 오류"; `mcp serve`에도 같다).
   - 해석기의 결과는 `prepare`의 `InspectUnavailable`(초기화의 `Mcp(NoResponse)`)이다.
   - 시험은 사건 스트림에서 대역의 stderr(받은 이름의 debug 표기)를 보고, 종료 대기에서 64를 본다.
9. **ping을 기다리는 중의 둘째 호출**(T029 r1 리뷰).
   - `mcp-ping`의 같은 세션에서, 사건을 구동하기 전에 `inspect`를 두 번 부른다. 그러면 두 `tools/call`이 서버의 ping보다 먼저 나간다.
   - 둘째는 `Mcp(Rejected)`이고 `code`는 `-32002`다(README "대역 자신의 오류와 종료"의 대역 계약).
   - 첫째는 ping의 답 뒤에 `Inspection`이다.
   - 이 순서가 결정적으로 되는지(사건을 구동하기 전에 두 호출이 큐에 들어감)를 보고서에 적는다.
10. **겹친 키 시험의 같은 객체**(T029 r1 리뷰). 대역의 겹친 키 MCP 시나리오 넷과 결정 2의 새 시나리오에서, 시험이 겹친 두 키가 **같은 JSON 객체 안**에 있음을 보낸 줄의 원문에서 확인한다. 토큰 수만 세지 않는다.

보고와 형식

11. 두 구현의 어긋남을 찾으면 보고서의 "어긋남" 표에 적는다. 칸은 시나리오, 조작(세션 열기 / 검사), 행, 해석기의 결과, 대역의 출력, 판정, 처리(대역 수정 / 보고 / 멈춤)다. 없으면 "없음"이다.
12. 시험이 띄운 대역은 남지 않는다. 띄운 프로세스 수와 이 패키지의 시험 전체가 gate에서 쓴 시간을 보고서에 적는다.
13. 보고서와 시험 파일 머리에 적는다: "대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10)."
14. 대역 실행 파일의 일반·build 의존에 워크스페이스 패키지가 없다. 일반 의존은 `serde_json` 하나다. gate의 개발 전용 검사가 통과한다. 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`과 `-e dev`의 출력을 붙인다.

## 추측 금지

- 가정 행이 정하지 않은 것을 기대값으로 정하지 않는다. 그런 경우는 11번의 "행이 정하지 않음"으로 보고한다.
- 실제 hilbench의 MCP 서버에 대해 다음을 정하지 않는다(Q-08, Q-47, Q-15·Q-16, HC-196·HC-207의 미정).
  - 어느 개정으로 답하는지
  - `ping`을 보내는지
  - 같은 키를 두 번 내는지
  - 검사 결과의 키가 무엇인지
- 대역의 오류 코드(`-32002` 등)와 종료 코드(0, 17, 64)를 hilbench의 것이라고 적지 않는다. README가 정한 대역의 계약이다.
- 대역 통과를 hilbench 연동 완료로 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md`
- 보고서에 다음을 적는다.
  - 시나리오별 결과 표(세션 열기와 검사)
  - 어긋남 표
  - 프로세스 수와 시험 시간
  - 남은 프로세스 확인
  - `cargo tree` 출력
- 창의 마지막 줄: `REPORT T030 r1 <커밋> gate=PASS|FAIL`

---

## 병합 뒤 다시 볼 곳

(작성자 메모: 배분 전에 지운다.) 접점 7 문서 9절은 T027 r2 브랜치(7f31bc5)에서 읽었다. T027 병합본에서 다음을 대조한다.

1. 9.1의 `close()`가 종료 값을 돌려주는지와 그 타입. 수용 기준 3(EOF 0), `mcp-exit`(17), 8번(64)이 기댄다. 돌려주지 않으면 종료 값을 보는 길을 바꿔 적는다.
2. `InspectOutcome`의 갈래 이름(`Inspection`, `Envelope`, `ToolFailure`, `Invalid`, `Mcp`), `InspectUnavailable`, `InspectTruncation`(`Truncated`/`NotTruncated`/`Unknown`), `row_reference()`의 모양. r2 리뷰에서 바뀌면 수용 기준 2·4·5·9의 이름을 맞춘다.
3. 9.2의 "`properties` 객체의 겹친 키는 형태 오류"가 `InspectUnavailable`의 어떤 이유로 오는지. 결정 2의 새 시나리오의 기대가 기댄다.
4. 9.2의 "같은 이름의 도구가 여러 개면 모호하여 사용하지 않는다." 대역에 이 시나리오는 없다. 더할지는 매니저가 정한다(이 초안은 더하지 않았다).
5. 9.5의 근거 목록(Documented 12개, Assumed 14개). 수용 기준 2의 "근거"가 기댄다.
6. T027의 `src/inspect_tests.rs`의 `drive`와, 결정 3의 `futures` 구성(`std`·`async-await`·`executor`)이 같은지.
