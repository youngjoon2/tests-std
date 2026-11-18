# T097 에이전트 실행 줄 1차: Claude와 Codex의 실행 요청 (`hbs_agent`, `hbs_project`)
- task: T097-agent-launch-line | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T097-agent-launch-line | base: main@ec7886d5cb1c40eca90c74453dee98d40c0129f0 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 판: v2(2026-11-18). v1과 다른 것은 수정 가능 경로의 `crates/hbs_view_settings/**` 한 줄뿐이다(r1 막힘, fix-r2).

기준은 T096을 병합한 main(17a6105) 위에 가정 행 HC-241~HC-244(같은 폴더의 `docs-a4\`)를 매니저가 병합한 커밋이다. T093(AI 대화 서비스)과 ADR 0015도 그 main에 있다.

이 초안은 main 17a6105의 코드와 접점 문서(접점 9 문서, 접점 2 문서 17절, 설정 접점 문서), T003 보고, 참고서 3.4·4.4·4.5절과 대조했다. Codex는 T003이 내려받은 codex-acp 2.6.0 배포본(Apache-2.0)의 `README.md`와 `dist/index.js`를 읽어 정했다. 어댑터와 CLI는 실행하지 않았다. 파일과 줄은 HC-243의 출처 칸에 있다.

나눔: Copilot은 이 작업에서 뺀다. 설치 형태를 관측하지 않아 실행 줄을 정할 근거가 없다(HC-244). 정해지면 뒤의 작업(A4-2)으로 한다.

## 문제

1. **대화 서비스에 줄 실행 요청을 만드는 곳이 없다.**
   - T093의 `LaunchRequest`(agent_name, executable, args, environment, meta, isolation_options, knowledge_executable)는 조립부가 만든다고 적혀 있다(접점 2 문서 17.1절). 모델은 이름별로 분기하지 않고 설정 2~5를 읽지 않는다.
   - 그래서 설정에 경로를 넣어도 대화를 열 수 없다.
2. **에이전트마다의 고정 값이 코드에 없다.**
   - ADR 0012 결정 3은 격리 옵션을 넘기기로 했다: Claude의 `strictMcpConfig`, Codex의 전용 `CODEX_HOME`과 `CODEX_PATH`. ADR 0015가 `CODEX_PATH`의 값(설정 9)과 `CODEX_HOME`의 자리를 정했다.
   - ST-7은 그 값들을 출처와 확인한 판과 함께 에이전트 연동 모듈의 한 곳에 두게 한다. 그 자리가 아직 없다.
3. **설정 2와 5가 무엇을 가리키는지 미정이다**(`quality-rules.md` 2장 M1). 결정 기록 45가 이 작업이 근거로 정하게 했다. Claude는 근거가 있다(HC-241). Copilot은 없다(HC-244).
4. **지금 표면**(main 17a6105와 대조했다)
   - `hbs_agent::Launch { executable, args, workspace, environment, confirmation }`: 부모 환경을 물려받고 주어진 쌍만 덮어쓴다. PATH 탐색과 환경 변수 읽기가 없다.
   - `SessionOptions.meta`는 raw `_meta`로 그대로 나간다.
   - 접점 9 등록부 대조의 L139: ACP 클라이언트는 이름·`agentInfo`·실행 파일 이름에 따라 분기하지 않는다.
   - T093: 확인 화면은 `LaunchRequest::notice()`·`inheritance()`·격리 옵션 목록·`isolation_verification()`을 보인다. 인증 필요는 `OpenFailure::Agent`의 `authentication_required()`로 구별한다. 자리는 `SettingsLocations.local_app_data` 아래 `hbstudio/conversations/`다.
   - T096: 설정 9번(파일 키 `codex_cli_path`)이 있고, `SettingsSnapshot::codex_availability()`가 세 칸을 판정한다. 모두 그 자리에 있는 파일일 때만 `FilesPresent`이고, 아니면 안 되는 칸을 모두 준다.
5. **설정 9만 확장자 규칙이 다르다**(결정 기록 48, T096 리뷰 관찰)
   - 다른 경로 칸은 `.exe`가 아닌 절대 경로도 값으로 두고, 경로 상태를 "사용 불가"(이유 ".exe 파일만 허용 · .cmd/.bat 실행 안 함")으로 보인다(`settings\storage.rs`의 경로 상태).
   - 9번만 값을 읽을 때 `.exe`가 아니면 설정 오류로 보고 확정을 거절한다(`settings\document.rs`). T096 지시서의 수용 기준 2가 그렇게 써서 생긴 것이고, 지시서의 잘못이다.
   - 그래서 `claude.cmd`는 사용 불가인데 `codex.cmd`는 설정 오류다.

정해진 것(다시 정하지 않는다)
- **실제 에이전트를 띄우지 않는다**(`AGENTS.md` 3절, ADR 0012 결정 4). 시험은 가짜 실행 파일로만 한다.
- **띄우기 전 확인은 T093의 것을 그대로 쓴다.** 이 작업은 요청을 만들 뿐 확인을 대신하지 않는다.
- **격리 옵션은 넘기되 "격리됨"으로 보이지 않는다**(ADR 0012 결정 1·3).
- **경로는 설정에서만 받는다.** 찾아서 대신하지 않는다(ADR 0015 결정 4, I6).

## 목표

1. 설정에서 Claude와 Codex의 실행 요청이 만들어지고, 쓸 수 없으면 이유가 나온다.
2. 에이전트마다의 고정 값이 출처·판·근거 행과 함께 한 곳에 있다.
3. 그 요청으로 T093의 대화가 열리고, 고정 값이 실제 자식 프로세스에 닿는 것을 가짜 실행 파일로 확인한다.

## 매니저 결정

1. **자리**
   - 에이전트마다의 실행 줄 규칙과 ST-7의 고정 값은 `hbs_agent` 안의 한 모듈에 둔다. 에이전트 이름으로 나누는 곳은 이 모듈뿐이다.
   - ACP 클라이언트와 대화 조율은 지금처럼 이름에 따라 분기하지 않는다(L139).
   - 설정 snapshot에서 그 모듈을 불러 `LaunchRequest`를 만드는 연결은 `hbs_project`에 둔다. 모양은 네가 정한다.
2. **고정 값의 기록**(ST-7)
   - 값마다 출처(T003 관측, 참고서가 인용한 벤더 문서·어댑터 소스와 그 판)와 근거 행(HC-241~HC-244)을 붙인다.
   - 근거 행을 어떻게 들지는 네가 정한다. `hbs_catalog`의 `ContractId`를 쓰려면 `hbs_agent`에 그 의존을 더해도 된다(아래 보호 경로).
3. **Claude**(HC-241·HC-242)
   - 설정 2는 claude-agent-acp 어댑터의 네이티브 실행 파일이다. 실행 줄은 그 파일 하나이고 인자가 없다.
   - CLI는 어댑터의 규칙에 맡긴다(`CLAUDE_CODE_EXECUTABLE`, 없으면 같은 폴더의 `claude.exe`). Studio는 그 변수를 넣지 않고, 같은 폴더의 파일을 찾거나 확인하지 않는다. 그 규칙과 "연동 미검증"을 요청의 표시 자료에 둔다.
   - `meta`는 `{"claudeCode":{"options":{"strictMcpConfig":true}}}`다. 격리 옵션 목록에 이것을 "연동 미검증"으로 둔다.
   - 쓸 수 없는 경우: 설정 2가 비었음, 설정 오류, 그 자리에 없음. 기존 경로 상태 그대로다.
4. **Codex**(HC-243)
   - 실행 줄은 `[설정 3, 설정 4]`이고 인자가 더 없다. 쓸 수 있는지는 T096의 `codex_availability()`를 그대로 쓴다. 다시 판정하지 않는다.
   - 환경은 `CODEX_PATH`=설정 9의 경로, `CODEX_HOME`=Codex 전용 폴더의 경로다. 두 쌍 말고는 덮어쓰지 않는다.
   - **어댑터가 두 값을 쓰는 방식**(codex-acp 2.6.0 소스, HC-243)
     - `CODEX_PATH`가 있으면 그 파일을 직접 띄운다(Windows에서는 cross-spawn). 인자는 `app-server`와 어댑터의 시작 인자다. 그래서 설정 9는 네이티브 Codex CLI 실행 파일이다.
     - 어댑터는 `CODEX_HOME`을 바꾸지 않고, CLI는 어댑터의 환경을 물려받는다. 그래서 넘긴 폴더가 CLI에 닿는다.
     - 실행으로 확인하지 않았다. 설정 9의 CLI 판이 어댑터가 기대하는 판(`@openai/codex` `^0.166.0`)과 다를 때의 동작은 미정이다. 그때는 어댑터의 오류가 원문으로 보인다.
   - **전용 폴더**
     - 자리는 `local_app_data` 아래 `hbstudio\`의 하위 폴더 하나다. 이름은 네가 정해 문서에 적는다. 대화 폴더(`hbstudio/conversations/`)의 안이 아니다.
     - 없으면 만든다. 있으면 그대로 쓴다. 사용자가 그 폴더로 로그인하므로, 지우거나 비우거나 다른 이름으로 바꾸지 않는다. 안의 내용을 읽지 않는다.
     - 폴더가 아닌 것이 그 자리에 있거나, reparse point이거나, 만들 수 없으면 Codex는 사용 불가와 그 원인이다. 다른 자리로 대신하지 않는다. 경로 규칙은 기존 `hbs_agent`·`hbs_rpc`의 검사를 쓴다.
     - 만드는 때는 요청을 만들 때다(백그라운드). 쓸 수 있는지를 보이기만 할 때는 만들지 않는다.
   - 격리 옵션 목록: 전용 `CODEX_HOME`(그 자리)과 `CODEX_PATH`(설정 9), 둘 다 "연동 미검증"
   - 요청의 표시 자료에 그 폴더의 자리와 "그 폴더로 따로 로그인해야 한다"를 둔다.
   - **Studio는 로그인하지 않는다.** ACP `authenticate`를 보내지 않고(접점 9 등록부 대조 L137), 어댑터의 `login` 하위 명령이나 CLI를 띄우지 않는다. 사용자를 어느 길로 안내할지는 미정이다(`docs-a4\README.md` 3절). 안내 문구는 화면 작업이다.
4-1. **설정 9의 확장자 규칙을 다른 경로 칸과 맞춘다**(문제 5, 결정 기록 48)
   - `.exe`가 아닌 절대 경로도 다른 경로 칸처럼 값으로 받고 파일에 남긴다. 경로 상태는 다른 칸과 같은 "사용 불가"(이유 ".exe 파일만 허용 · .cmd/.bat 실행 안 함")이고, `codex_availability()`가 그 칸을 이유로 든다.
   - 9번만 다른 갈래를 두지 않는다(`AGENTS.md` 8절). 그 밖의 값 규칙(절대 경로, 금지 성분, 빈 문자열)은 그대로다.
   - 설정 접점 문서의 "9번 키는 … `.exe`가 아닌 값도 원문과 함께 Invalid다" 문장을 바뀐 사실에 맞게 고친다.
5. **Copilot**: "사용 불가(실행 줄 미정: 설치 형태를 관측하지 않았다)"다(HC-244). 설정 5가 있어도 요청을 만들지 않는다.
6. **쓸 수 있는지와 그 이유**
   - 화면이 에이전트를 고르기 전에 셋의 상태를 읽을 수 있다. 설정이 바뀌면 다시 계산된다. 폴링하지 않는다.
   - 이유는 어느 설정이 왜 안 되는지를 모두 준다(예: Codex에서 9만 비었음, 3과 9가 함께 안 됨).
   - **열기 뒤의 인증 필요**(`authentication_required()`)는 그 에이전트의 "벤더 CLI에서 로그인 필요"로 보일 수 있게 이어 준다. Codex는 전용 폴더의 자리를 함께 준다. 로그인이 필요한지를 열기 전에 짐작하지 않는다. 폴더 안의 파일을 보고 판단하지 않는다.
   - Codex 어댑터 2.6.0은 로그인이 필요하면 `session/new`를 ACP 오류 `-32000`("Authentication required")으로 끝낸다(환경 변수 `DEFAULT_AUTH_REQUEST`가 없을 때, HC-243). 이것은 지금의 `authentication_required()`에 든다.
   - 계정 읽기가 답 없이 실패하면 어댑터는 세션을 열고 첫 턴이 CLI의 원래 오류로 실패한다(HC-243). 그 오류를 "로그인 필요"로 바꾸지 않는다. T093의 턴 오류 원문 그대로다.
7. **요청**
   - 만든 요청은 T093의 `LaunchRequest`다(지금 필드: agent_name, executable, args, environment, meta, isolation_options, knowledge_executable). `knowledge_executable`은 호출자(조립부)가 준다. 이 작업은 그 경로를 정하지 않는다.
   - 결정 3·4의 표시 자료(Claude CLI의 규칙, Codex 전용 폴더의 자리와 로그인 안내)는 요청과 함께 준다. `LaunchRequest`에 더할지 따로 줄지는 네가 정한다. 기존 필드의 뜻은 바꾸지 않는다.
   - `agent_name`은 확인 화면에 보일 이름이다.
   - 요청을 만들 때 설정 snapshot을 다시 읽는다. 앞서 보인 상태와 달라졌으면 지금 상태로 만든다.
8. **접점 문서**
   - 접점 9 문서(`hbs_agent.md`)에 실행 줄 모듈의 절을 더한다.
   - 접점 2 문서 17.1절의 "모델은 … 설정 2~5를 읽거나 실행 파일을 찾지 않는다"를 바뀐 사실에 맞게 고치고, 연결의 절을 더한다.
9. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 AI 에이전트, `.cmd` 금지, 사용자 환경 정보), 4절, 8절, 9절
- ADR 0006, ADR 0011, ADR 0012, ADR 0015
- `docs\architecture\quality-rules.md` 2장(설정 표 2~5·9, M1, ST-4·ST-6·ST-7), WU-1·WU-2, TS-11
- `docs\contracts\assumed-contract.md` 18절(HC-241~HC-244)
- `docs\spec\zed-reference.md` 3.4절의 에이전트 경로 행, 4.4절, 4.5절
- `docs\interfaces\hbs_agent.md` "범위와 등록부 대조", "공개 표면", "호출자가 가정하면 안 되는 것", "시험 대역과 다른 작업의 재사용", 11절
- `docs\interfaces\hbs_project.md` 17절, `docs\interfaces\hbs_project_settings.md`
- 조율 폴더 `tasks\T003-acp-spike\report-r1.md` 1절·3절

## 제약

### 수정 가능 경로
- crates/hbs_agent/**
- crates/hbs_project/**
- docs/interfaces/hbs_agent.md
- docs/interfaces/hbs_project.md
- docs/interfaces/hbs_project_settings.md
- crates/hbs_view_settings/** (결정 기록 48에 따라 바뀌는 기대와 동작만)
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_agent/Cargo.toml (`[dependencies]`에 `hbs_catalog.workspace = true` 한 줄. 결정 2에서 `ContractId`를 쓸 때만)
- Cargo.lock (`hbs_agent`의 의존 목록에 `hbs_catalog`가 더해지는 것만)
- docs/interfaces/hbs_agent.md (실행 줄 모듈의 새 절. 앞 작업이 쓴 절은 그대로)
- docs/interfaces/hbs_project.md (17.1절의 그 문장과 새 절. 나머지는 그대로)
- docs/interfaces/hbs_project_settings.md (결정 4-1의 9번 문장만)

### 접점
- 쓰는 접점: 에이전트 백엔드(접점 9: `Launch`, `SessionOptions`), 대화 서비스(접점 2 17절: `LaunchRequest`), 설정(설정 접점: 경로 상태, Codex 판정)
- 제안할 접점: 접점 9에 실행 줄 모듈(더하기), 접점 2에 설정에서 실행 요청으로 가는 연결(더하기)

### 승인된 의존성 변경
- 결정 2에서 고를 때만 `hbs_agent` → `hbs_catalog`(워크스페이스 경로 의존. gate의 방향표가 허용). 외부 크레이트는 없다.

### 범위 밖
- Copilot의 실행 줄(A4-2)
- 실제 에이전트를 띄우는 실행과 점검
- 설정의 새 칸, 설정 화면, 대화 화면, 확인 화면과 로그인 안내 문구, 조립부. 설정 9의 확장자 규칙(결정 4-1)은 범위 안이다
- 로그인을 하는 일(ACP `authenticate`, 어댑터의 `login` 하위 명령, CLI의 로그인)
- `knowledge_executable`의 자리
- Claude의 `settingSources`, 도구 제한(`tools`, `disallowedTools`), Codex 모드 등 ADR 0012가 넘기기로 하지 않은 값

### 그 밖의 제약
- **실행은 `.exe`나 `node.exe <진입 파일>`뿐이다**(WU-2). 인자는 argv로 넘긴다. 셸 문자열을 만들지 않는다.
- **Studio는 환경 변수를 읽지 않는다**(ST-4). 자식에게 주는 쌍은 결정 4의 둘뿐이다.
- **사용자 환경 정보를 남기지 않는다.** 시험·fixture·보고서에 실제 사용자 경로나 설치 위치를 쓰지 않는다. 시험의 경로는 자기 worktree의 `target\` 아래 가짜 파일이다.
- **시험의 기다림**: 자식을 기다리는 시험에는 시험 쪽 상한을 둔다(TS-11, T040·T056의 감독). sleep을 쓰지 않는다. 가짜 실행 파일은 한 번에 하나씩 띄운다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트 변경은 허용한 경우의 한 줄과 lock의 그 의존뿐이다. 기존 시험(T046·T062·T093, 설정)이 뜻을 바꾸지 않고 통과한다.
2. **Claude**(결정 3)
   - 설정 2에 있는 `.exe` 파일이 있으면 요청의 executable이 그 경로이고 args가 비어 있다.
   - meta가 `{"claudeCode":{"options":{"strictMcpConfig":true}}}`이고, 덮어쓰는 환경 쌍이 없다.
   - 격리 옵션 목록에 strictMcpConfig가 "연동 미검증"으로 있다.
   - 설정 2가 비었거나, 잘못됐거나, 없으면 사용 불가와 그 이유다.
3. **Codex**(결정 4)
   - 세 칸이 있으면 executable이 설정 3, args가 `[설정 4]`, 환경이 `CODEX_PATH`=설정 9와 `CODEX_HOME`=전용 폴더 둘뿐이다.
   - 하나라도 안 되면 사용 불가이고, T096의 판정이 준 칸이 모두 이유에 있다.
   - 전용 폴더
     - 없으면 요청을 만들 때 생긴다. 있으면 안의 시험 파일이 그대로 남는다.
     - 그 자리에 파일이 있거나 만들 수 없으면 사용 불가와 원인이다.
     - 상태를 보이기만 할 때는 생기지 않는다.
3-1. **설정 9의 확장자**(결정 4-1)
   - 9번에 `.exe`가 아닌 절대 경로(예: `codex.cmd`)를 넣으면 설정 2의 `claude.cmd`와 같다: 확정되고 파일에 남으며, 경로 상태가 "사용 불가"(이유 ".exe 파일만 허용 · .cmd/.bat 실행 안 함")이고, 설정 오류가 아니다.
   - 그때 Codex는 사용 불가이고 9번이 이유에 있다.
   - T096의 시험 가운데 9번의 `.cmd`를 설정 오류로 단정한 것은 이 규칙으로 바뀐다. 그 까닭을 보고서에 적는다.
4. **Copilot**(결정 5): 설정 5가 있어도 사용 불가(실행 줄 미정)이고 요청이 없다.
5. **상태와 이유**(결정 6·7)
   - 설정을 바꾸면 셋의 상태가 다시 계산된다.
   - 요청을 만들 때 다시 읽은 설정이 쓰인다.
   - 인증 필요(`-32000`)로 열기가 실패하면 그 에이전트의 "로그인 필요"와, Codex이면 전용 폴더의 자리가 나온다. 가짜 실행 파일이 `session/new`에 `-32000`을 답하는 대본으로 확인한다.
6. **실제 자식에게 닿는지**(목표 3)
   - Claude와 Codex의 요청으로 T093의 대화를 가짜 실행 파일에 한 번씩 연다.
   - 가짜 실행 파일의 기록에서 확인한다: Claude는 `session/new`의 `_meta`, Codex는 두 환경 값, 둘 다 argv
   - 가짜 실행 파일의 꼴은 네가 정한다(`hbs_agent`의 peer 재사용 등).
7. **고정 값의 한 곳**(결정 1·2): 에이전트 이름으로 나누는 코드가 그 모듈에만 있다. 값마다 출처·판·근거 행이 있다. 리뷰어가 코드로 확인한다.
8. 접점 문서(결정 8)가 바뀐 사실에 맞다.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- `strictMcpConfig`나 `CODEX_HOME`이 사용자 설정의 MCP 서버를 막는다고 쓰지 않는다(ADR 0012 결정 1).
- `CODEX_PATH`·`CODEX_HOME`·`-32000`의 동작을 실행으로 확인했다고 쓰지 않는다. 근거는 어댑터 2.6.0의 소스다(HC-243). 다른 판의 어댑터에도 같다고 쓰지 않는다.
- 어댑터가 같은 폴더의 `claude.exe`를 실제로 쓴다고 확인됐다고 쓰지 않는다. 어댑터 소스의 규칙이다(HC-241).
- Copilot의 설치 형태나 실행 줄을 정하지 않는다(HC-244).
- 로그인 명령이나 로그인 상태를 지어내지 않는다. 어떤 로그인 길을 안내할지 정하지 않는다(결정 4).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief.md`
- 창의 마지막 줄: `REPORT T097 r1 <커밋> gate=PASS|FAIL`
