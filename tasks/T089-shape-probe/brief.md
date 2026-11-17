# T089 형태 probe 1차(M8): 실제 hilbench 응답의 키와 타입만 적는 보고 (`hbs_hilbench` 안의 모듈과 실행 파일)
- task: T089-shape-probe | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T089-shape-probe | base: main@826a5f788f689d53fc915352876d7f3101b80340 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

로드맵 M8 "연동 준비"의 probe다. 고른 까닭은 조율 폴더 `notes\drafts\core-next-candidates.md`다. T088(`hbs_debug`)과 D6(`hbs_project`)과 경로가 겹치지 않는다.

## 문제

1. **가정 목록의 어느 행도 실제와 대조되지 않았다.**
   - 이 PC에는 hilbench가 없다(`AGENTS.md` 1절).
   - 가정 목록은 `확인됨`으로 바꾸는 근거를 둘로 정했다: 소유자 답변, 형태 probe 보고(hilbench 버전과 보고 파일). 형태 probe로는 형태에 관한 행만 확인할 수 있다(16절).
   - 계획 4장: "hilbench가 있는 PC에서 한 번 돌리면 조회 응답의 키와 타입만 보고하는 작은 실행 파일. private 값을 내보내지 않고 가정 목록을 실제와 대조할 수 있다."
   - 그 실행 파일이 없다.
2. **지금 표면**(main의 코드와 접점 7 문서와 대조했다)
   - **조회**(2·3절): `Query::{Capabilities, Catalog, KbStatus, KbSearch, KbGet}`, `Request::new(Some(exe), cwd, Query)`, `execute`
     - 해석 표면 `Query::decode(&Output)`, `Query::finish(Result<Output, RunError>)`. Output은 `hbs_rpc`의 stdout·stderr 바이트와 종료다.
     - catalog 해석은 정한 키만 읽는다. 모르는 키는 해석하지 않는다(HC-196 ⑤). 그래서 **실제 형태를 보려면 원래 stdout 바이트가 필요하다.**
   - **MCP**(9절): `SessionRequest` → connect → prepare. `SessionReady { server: ServerInfo, tool_list: Arc<ToolList>, .. }`. 응답을 기다리는 동안 McpEvents를 계속 구동해야 한다.
   - **연동 문자열**: CLI 인자, 도구 이름, JSON 필드는 `hbs_hilbench`의 한 모듈에만 있다(`AGENTS.md` 4절 규칙 3).
   - **의존**
     - `hbs_hilbench`의 일반 의존은 `hbs_rpc`, `hbs_catalog`, `serde_json`(`preserve_order`, `raw_value`)이다.
     - `futures`는 dev 의존(`executor` 기능)뿐이다. 제품 코드에 막는 실행기(block_on)가 없다.
   - **대역**
     - 대역 실행 파일은 CLI 조회와 `mcp serve`에 답한다.
     - 대역에는 어떤 패키지도 의존할 수 없다(gate 규칙 3). 대역의 dev 의존은 `hbs_hilbench`·`hbs_catalog`뿐이다. 그래서 대역을 띄우는 끝에서 끝까지 시험은 대역 패키지의 tests에서 `hbs_hilbench`를 부르는 꼴이다(지금의 계약 시험).
   - 새 워크스페이스 패키지는 gate의 모듈 분류에 없으면 실패한다(T072의 경험). 이 작업은 새 패키지를 만들지 않는다(결정 1).

정해진 것(다시 정하지 않는다)
- **이 PC에서 hilbench를 찾거나 돌리지 않는다**(`AGENTS.md` 3절). 시험과 개발의 상대는 대역뿐이다. 실제 실행은 사용자가 hilbench가 있는 PC에서 한다.
- **private 값을 내보내지 않는다**(계획 4장, NFR-7, `AGENTS.md` 3절). 보고에 장비 값·경로·DUT 값·KB 본문·명령 이름이 없다.
- **실행·검사·설정 명령을 부르지 않는다.** `config setup`/`probe`를 자동으로 부르지 않는다(HB-5). 실행 시작·취소·검사·디버그 도구를 부르지 않는다. CLI `--mock`을 쓰지 않는다.
- **형태만 확인한다.** 동작에 관한 행(실행 순서, 시간, 취소 등)은 probe로 확인하지 않는다(가정 목록 16절).

## 목표

1. 사용자가 hilbench가 있는 PC에서 한 번 돌리면, 조회 응답과 MCP 도구 목록의 형태(키, 타입, 개수)만 담은 보고 파일 하나가 생긴다.
2. 보고에는 값이 없다. 사용자가 보내기 전에 열어 확인할 수 있다.
3. 대역 상대의 시험이 보고의 내용과 값이 새지 않음을 지킨다.

## 매니저 결정

1. **자리**
   - `hbs_hilbench` 안의 모듈(형태 보고)과 실행 파일 대상(예: `src/bin/hbs_hilbench_probe.rs`)으로 둔다. 새 워크스페이스 패키지를 만들지 않는다.
   - 실행 파일은 인자를 읽고 모듈을 부르는 얇은 껍데기다.
   - 연동 문자열(CLI 인자, 도구 이름)은 지금의 그 한 모듈의 것을 쓴다. probe에 따로 적지 않는다(규칙 3).
   - 끝에서 끝까지 시험은 대역 패키지의 tests에서 이 모듈을 부른다(dev 의존 규칙 안).
   - `hbs_hilbench`에 실행 파일 대상을 두는 것을 gate가 거절하면(구조 검사 등) 우회하지 말고 멈추고 보고한다.
2. **입력**
   - 실행 파일의 인자는 정확히 셋이다: hilbench 실행 파일의 경로, MCP를 열 작업 폴더, 보고 파일의 경로
   - 기본값, 설정 파일, 환경 변수, PATH 탐색, 대체 경로가 없다(`AGENTS.md` 3절, ST-4).
   - 인자가 틀리면 사용법과 원인을 보이고 아무것도 부르지 않는다.
   - 보고 파일 자리에 이미 무엇이 있으면 덮지 않고 오류다(새 파일로만 만든다). 작업 폴더에는 아무것도 쓰지 않는다.
3. **부르는 것**: 차례로, 각각 한 번이다.
   1. CLI `capabilities --json`, `catalog --json`, `kb status --json`
   2. catalog에서 명령 이름을 하나라도 읽었으면
      - `kb get`: 그 첫 이름의 카드. id는 `KbId::for_command`(HC-162)다.
      - `kb search`: 그 첫 이름을 질의로, kind `command`, top-k `1`(HC-004의 예와 같은 꼴)
      - 그 이름은 보고에 넣지 않는다.
   3. MCP: `mcp serve --workspace <작업 폴더>` → initialize → 도구 목록 → 닫기
      - 어떤 도구도 부르지 않는다(`tools/call` 없음).
      - 닫기는 지금의 close(stdin 닫기, 종료 대기)다. 강제로 끝내지 않는다.
   - 한 단계가 실패해도 다음 단계는 그대로 한다. 각 단계의 실패는 보고에 그 종류로 남는다.
4. **보고에 드는 것**
   - **단계마다**
     - 종료 코드
     - stdout의 바이트 수와 UTF-8 여부, JSON 문서 하나인지
     - stderr가 비었는지(내용은 넣지 않는다)
     - 실패의 종류(지금의 오류 종류 이름)
   - **JSON 형태 나무**
     - 객체: 키(글자 그대로, 순서대로)와 각 값의 형태. 같은 키가 두 번 나오면 그 표시
     - 값의 타입: null, 참/거짓, 정수, 수, 문자열, 배열, 객체. 정수와 수는 JSON 토큰의 꼴로 가른다. **문자열은 타입만이다(글자 없음).**
     - 배열: 원소 수와 원소 형태들의 모음(같은 형태는 한 번, 그 수)
   - **값을 넣어도 되는 글자**: 연동의 이름만이다.
     - MCP 협상 개정(protocolVersion)
     - 도구 이름, 도구 inputSchema의 property 이름·타입·required
     - JSON 키 이름
     - 그 밖의 문자열 값(명령 이름, alias, KB 본문·snippet·id·출처, 경로, 메시지, 버전 글자 등)은 넣지 않는다.
   - **보고의 꼴**
     - UTF-8 JSON 하나다. 맨 위에 보고 판(예: `probe_report: 1`)을 둔다.
     - 키 이름과 구조는 네가 정해 접점 문서에 적는다.
     - hilbench 버전은 넣지 않는다. 버전의 자리가 정해지지 않았다(HC-158). 사용자가 보낼 때 따로 적는다.
5. **한도**: 나무의 깊이, 배열마다 모으는 형태의 수, 보고 크기에 상한을 둔다. 상한에 닿으면 그 사실을 적는다. 상한은 코드 상수이고 근거를 주석에 둔다(ST-3). stdout 읽기의 한도는 지금 `hbs_rpc` 그대로다.
6. **시험**
   - **형태 분석**: 손으로 쓴 JSON 바이트로 단정한다. 겹친 키, 깊은 중첩, 큰 배열, 정수와 수, 비 UTF-8, JSON이 아닌 stdout을 덮는다.
   - **값이 새지 않음**: 임의의 문자열 값(한글, 경로 꼴, 숫자 꼴)을 넣은 JSON의 보고에 그 문자열이 나오지 않는다. 속성 시험, 고정 seed다.
   - **끝에서 끝까지**: 대역 패키지의 tests에서 대역 실행 파일을 상대로 모듈을 부른다.
     - 정상 시나리오: 각 단계의 형태가 대역 README의 응답과 같다.
     - 주입 시나리오 몇: `duplicate-command`(겹친 키 표시), `non-utf8`(UTF-8 아님), `exit-mismatch`(종료 코드)
     - 대역 쪽 기록이나 응답 차례로 부르지 않아야 할 도구·명령이 가지 않았음을 단정한다.
   - **실행 파일**: 인자 검사(셋이 아님, 보고 자리에 이미 파일)를 시험한다.
   - 실제 hilbench, 네트워크, sleep을 쓰지 않는다(TS-6).
7. **막는 실행기**
   - 실행 파일이 비동기 호출을 기다리려면 막는 실행기가 필요하다. 다음 둘 가운데 네가 고른다.
     - `futures`의 `executor` 기능을 일반 의존으로 올리기. 허용된 크레이트이고 lock에 이미 있다.
     - std만 쓰는 작은 대기
   - 앞의 것을 고르면 매니페스트 한 줄만 바꾼다.
   - McpEvents를 응답 대기와 함께 구동하는 것은 지금 규칙 그대로다.
8. **사용자에게 주는 안내**
   - 접점 7 문서에 probe 절을 더하고, 사용자가 읽을 짧은 안내(돌리는 명령 한 줄, 쓰는 파일, 보고에 드는 것과 들지 않는 것, 보내기 전에 열어 볼 것, hilbench 버전을 따로 적을 것)를 `crates\hbs_hilbench\` 안의 README로 둔다.
   - 안내에 이 PC의 경로를 쓰지 않는다. 자리표시 경로만 쓴다.
9. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.
10. **매니저가 배분 때 더한 것**
    1. **키 이름도 값일 수 있다.** 명령 이름, 프로필(보드) 이름, 경로를 키로 쓰는 객체가 있을 수 있다. 그런 키를 글자로 내보내면 값이 샌다.
       - 그 단계까지의 응답에서 문자열 값으로 나온 글자는 키로도 글자 그대로 내보내지 않는다. 그 자리는 그런 키라는 표시로만 남긴다.
       - 보고에 글자로 든 이름(키, 도구 이름, property 이름, protocolVersion) 전부를 사용자가 한눈에 훑어볼 수 있게 모은다. 단계마다 모아도 된다.
       - 사용자 안내에 적는다: 그 목록에 장비, 보드, 사람, 회사, 경로의 이름이 있으면 보내지 말고 알려 달라.
    2. **끝나지 않는 단계.** 한 단계가 응답하지 않거나 끝나지 않아도, 끝난 단계들의 보고를 사용자가 얻는다. 그때 사용자가 할 일을 안내에 적는다. hilbench 프로세스를 강제로 끝내지 않는다(`AGENTS.md` 3절). 대역으로 시험할 수 없으면 그 이유를 보고서에 적는다.
    3. **작업 폴더.** 사용자 안내는 MCP 작업 폴더로 새로 만든 빈 폴더를 쓰라고 한다. 실제 작업 폴더와 섞지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 1절, 2절, 3절(fixture, hilbench, 입력·화면 금지), 4절 규칙 3·6, 9절
- `docs\plan.md` 4장의 "값 없이 형태만 보는 probe"
- `docs\contracts\assumed-contract.md` 0절, 8·9절, 14.2절, 16절(상태를 바꾸는 규칙), HC-004·HC-156·HC-158·HC-162·HC-196·HC-197
- `docs\interfaces\hbs_hilbench.md` 1~9절
- `crates\hbs_hilbench_double\README.md`(CLI 조회와 MCP 시나리오)
- `docs\architecture\overview.md` 5장(R3, 대역의 의존 규칙)
- `docs\architecture\quality-rules.md`: ST-3·ST-4, HB-5, FB-1, TS-1·TS-6
- `docs\architecture\dependencies.md`(futures, serde_json)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_hilbench_double/tests/**
- Cargo.lock
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench/Cargo.toml (결정 7에서 futures의 executor 기능을 고를 때 일반 의존 한 줄만)
- Cargo.lock (위의 경우의 기능 연결만. 새 외부 패키지는 없다)
- docs/interfaces/hbs_hilbench.md (probe 절을 더한다. 앞 작업이 쓴 절은 그대로)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10, 그대로)
- 제안할 접점: 접점 7에 형태 probe(더하기)

### 승인된 의존성 변경
- `hbs_hilbench`의 일반 의존에 `futures`(=0.3.34, `executor` 기능 포함). 결정 7에서 고를 때만이다. 새 외부 패키지는 없다.

### 범위 밖
- 가정 행의 상태 바꾸기(보고를 받은 뒤 매니저의 문서 커밋)
- 동작의 확인(실행 순서, 시간, 취소, 디버그)
- 실행·검사·디버그 도구의 호출, 결과 파일 읽기
- 화면, 모델 계층

### 그 밖의 제약
- **값을 넣지 않는다.** 결정 4의 허용 목록 밖의 문자열이 보고에 없다. 오류 메시지, stderr, 경로도 넣지 않는다.
- **숨은 fallback이 없다**(FB-1)
  - 실패한 단계를 성공처럼 적지 않는다.
  - JSON이 아닌 stdout을 빈 객체로 적지 않는다.
  - 없는 키를 빈 값으로 적지 않는다.
- **fixture**: 대역 응답과 손으로 쓴 가짜 값만 쓴다(`AGENTS.md` 3절).
- **실행 파일을 이 PC에서 hilbench에 대고 돌리지 않는다.** 대역에만 돌린다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면과 보고의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 새 워크스페이스 패키지가 없다. 대역이 클라이언트의 해석 코드에 기대지 않는다는 gate의 구조 검사가 통과한다. 기존 조회·MCP의 시험이 그대로다.
2. 인자: 셋이 아니거나 보고 자리에 이미 파일이 있으면 사용법과 원인이 보이고 아무것도 부르지 않는다(대역 쪽으로 단정).
3. 대역 정상 시나리오의 보고
   - CLI 다섯 단계와 MCP 단계가 각각 있다.
   - 각 단계의 키와 타입이 대역 README의 응답과 같다.
   - 도구 목록에 도구 이름과 property 이름·required가 있다.
4. 주입: 겹친 키, 비 UTF-8, 종료 코드 어긋남이 각각 보고에 그 표시로 남는다. 한 단계의 실패 뒤에도 다음 단계가 있다.
5. 값이 새지 않음(속성 시험): 넣은 문자열 값과 catalog의 명령 이름이 보고에 나오지 않는다. 허용 목록의 이름만 나온다.
6. 부르지 않는 것: `tools/call`, 실행·검사·디버그 도구, `config` 명령, `--mock`이 가지 않았다.
7. 한도: 상한에 닿은 입력에서 보고에 그 사실이 있고, 보고 크기가 상한 안이다.
8. 접점 7 문서와 사용자 안내 README가 있다. 안내에 실제 경로가 없다.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
10. 그 단계까지의 응답에서 문자열 값으로 나온 글자가 보고에 키로도 나오지 않는다(5의 속성 시험에 더한다). 보고에 글자로 든 이름이 한눈에 훑어볼 수 있게 모여 있다.
11. 사용자 안내에 이름 목록을 확인하는 법, 끝나지 않는 단계에서 할 일, 빈 작업 폴더가 있다.

## 추측 금지

- 대역 상대의 보고가 실제 hilbench의 형태라고 쓰지 않는다.
- 보고가 동작을 확인한다고 쓰지 않는다(16절).
- 보고에 값이 하나도 없다고 쓰지 않는다. 연동 이름(키, 도구 이름 등)은 있다고 적는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T089-shape-probe\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T089-shape-probe\brief.md`
- 창의 마지막 줄: `REPORT T089 r1 <커밋> gate=PASS|FAIL`
