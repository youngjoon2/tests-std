# A4(에이전트 실행 줄)의 가정 행 초안과, 아직 정하지 않은 것

- 작성: reviewer-hbstudio-1, 2026-11-18. 기준 main 17a61056c3947eff096666138a33c7cb8b1fbe86(T096 병합). 가정 목록은 b5575f9 이후 바뀌지 않았다.
- 쓰는 곳: 같은 폴더 위의 `A4-agent-launch-line-brief.md`
- 파일은 최종 전문이다. 경로는 저장소 경로 그대로 이 폴더 아래에 있다. 기준 커밋의 파일 끝에 절 하나를 더한 것 말고는 바이트까지 같다. 줄바꿈은 LF다.

## 1. 바뀐 파일

| 파일 | 바뀐 것 |
|---|---|
| `docs/contracts/assumed-contract.md` | 끝에 18절 "에이전트 실행의 고정 값 (ST-7)"과 HC-241~HC-244(상태 "가정"). 절 머리에 "이 절은 hilbench가 아니라 에이전트 실행의 가정이다" |
| | HC-241: Claude는 설정 2가 어댑터 exe이고, CLI는 어댑터의 규칙에 맡긴다 |
| | HC-242: Claude의 `strictMcpConfig` `_meta` |
| | HC-243: Codex의 argv, `CODEX_PATH`=설정 9, 전용 `CODEX_HOME`. 어댑터 2.6.0 소스로 읽은 동작과 그 파일·줄(4절) |
| | HC-244: Copilot은 실행 줄 미정 |

## 2. 정한 것(결정 기록 47·48)

- 18절과 HC-241~244는 이대로 둔다. 절 머리에 한 줄을 넣었다.
- Claude의 CLI는 설정을 더하지 않고 어댑터의 규칙에 맡긴다.
- Copilot은 사용자가 설치한 뒤 A4-2로 한다.
- 설정 9의 확장자 규칙을 다른 경로 칸과 맞추는 일을 A4에 넣는다(지시서 결정 4-1, 수용 기준 3-1).

## 3. 아직 정하지 않은 것

| # | 무엇 | 왜 남는가 | 정하지 않으면 |
|---|---|---|---|
| 1 | **Copilot의 설치 형태.** 네이티브 실행 파일 하나로 `--acp`가 되는가, Node 패키지(`node.exe`+진입 파일)뿐인가(사용자께 여쭐 것) | 이 PC에 설치되지 않아 T003에서 관측하지 못했다. Registry는 npm 패키지로 적는다(참고서 4.4절) | Copilot은 계속 사용 불가다. Node 패키지뿐이면 설정 5 하나로 띄울 수 없어 새 ADR이 필요하다(ADR 0011 "위험") |
| 2 | **Codex 전용 폴더로 로그인하는 길을 무엇으로 안내하는가**(실행이 아니라 선택의 문제다. 매니저·사용자 결정) | 어댑터 2.6.0에는 길이 셋 있다(4절). (가) 클라이언트가 ACP `authenticate`(ChatGPT 방식이면 어댑터가 브라우저를 연다). README가 적은 길이다. (나) 사용자가 터미널에서 어댑터의 `login` 하위 명령을 그 폴더의 `CODEX_HOME`과 `CODEX_PATH`로 돌린다(`--help`에만 있고 README에는 없다). (다) Codex CLI 자체의 로그인. 어느 길이든 그 폴더에 로그인이 쓰이는지는 실행해야 확인된다 | A4는 로그인하지 않고, 인증 필요(`-32000`)와 폴더의 자리를 보이는 데까지만 한다. 화면의 안내 문구를 쓸 수 없다 |

- 권고는 (나)다. Studio가 로그인 과정에 끼지 않아 ADR 0006("로그인은 각 벤더 CLI가 한다")과 접점 9의 "`authenticate`는 보내지 않는다"(L137)가 그대로다. 대신 사용자가 환경 변수 둘을 넣고 명령을 돌려야 한다. (가)는 단추 하나로 되지만 T032의 결정을 바꾸는 새 작업이다.
- 지난 판의 "여쭐 것 2(`CODEX_PATH`가 네이티브 CLI를 받는가)"와 "3의 뒷부분(미로그인 때 어댑터가 무엇을 돌려주는가)"은 소스를 읽어 정했다. 4절과 지시서 결정 4·6으로 옮겼다.
- `strictMcpConfig`와 `CODEX_HOME`이 격리를 실제로 해 주는지는 여기 넣지 않았다. ADR 0012가 미검증으로 받아들였다.

## 4. 읽어서 정한 것(codex-acp 2.6.0)

- 읽은 것: T003이 내려받은 배포본(dev-a worktree의 `target\T003-local-artifacts\downloads\codex\package\`). `package.json`은 이름 `@agentclientprotocol/codex-acp`, 판 2.6.0, 라이선스 Apache-2.0, 의존 `@openai/codex` `^0.166.0`(L72)이다.
- 실행하지 않았다. 어댑터와 CLI를 띄우지 않았고, 사용자 설정이나 로그인 파일을 읽지 않았다.

| 물음 | 답 | 파일과 줄 |
|---|---|---|
| `CODEX_PATH`를 어떻게 띄우는가 | 값이 있으면 그 파일을 **직접** 띄운다. Windows에서는 `cross-spawn(codexPath, args, {env})`이고, 다른 OS는 `spawn`이다. 인자는 `["app-server", …]`(어댑터의 시작 인자)다. 값이 없으면 `spawn(process.execPath, [require.resolve("@openai/codex/bin/codex.js"), …])`, 곧 node로 패키지 안의 `codex.js`를 띄운다. T003이 본 것이 이 갈래다 | `dist/index.js` L28132~28141(`startCodexConnection`), L55715~55741(`startAcpServer`가 `process.env["CODEX_PATH"]`를 읽어 넘김). `README.md` L44~47, L72("run a specific Codex executable instead of the bundled package dependency") |
| 그래서 설정 9에 무엇을 넣는가 | 네이티브 Codex CLI 실행 파일. ADR 0015와 T096의 `.exe` 규칙과 맞는다 | 위와 같다 |
| `CODEX_HOME`이 CLI에 닿는가 | 어댑터는 `CODEX_HOME`을 넣거나 바꾸지 않는다. CLI의 환경은 `{...process.env, ...startup.env}`(공급자 설정의 값만 더함)이므로 Studio가 어댑터에 준 값이 그대로 간다 | `dist/index.js` L55740(`startCodexConnection(codexPath, { ...process.env, ...startup.env }, …)`), L46130~46132(`appServerStartup`). `CODEX_HOME`은 읽기·감시에만 나온다(L44319, L49160 부근) |
| 로그인이 안 됐으면 무엇이 오는가 | `session/new`(그리고 load·resume)가 세션을 만들기 전에 계정을 읽는다. 로그인이 필요하고 `DEFAULT_AUTH_REQUEST`가 없으면 `RequestError.authRequired()`, 곧 JSON-RPC 오류 code `-32000`, message "Authentication required"로 끝난다. 계정 읽기가 답 없이 실패하면 세션은 열리고 "the resume or the first turn"이 원래 오류로 실패한다 | `dist/index.js` L51479~51484(`tryCreateSession`이 `checkAuthorization` 호출), L51311~51335(`checkAuthorization`과 주석), L26448~26450(`authRequired`의 code `-32e3`) |
| 초기화가 알리는 인증 방법 | `api-key`는 늘, `chat-gpt`는 `NO_BROWSER`가 없을 때, 기기 코드는 클라이언트가 URL elicitation을 알릴 때, gateway는 클라이언트가 그 능력을 알릴 때. T003의 관측(api-key/chat-gpt)과 맞다 | `dist/index.js` L40722~40735(`getCodexAuthMethods`) |
| 로그인하는 길 | ACP `authenticate`(README "Authentication"), 어댑터의 `login` 하위 명령(`CODEX_PATH`가 없으면 PATH의 `codex`를 띄운다. ChatGPT 로그인을 요청하고 브라우저를 연다), `cli` 하위 명령으로 CLI에 인자를 넘기기 | `README.md` L60~66, `dist/index.js` L55384~55398(`login`의 도움말), L55401~55450(`login`), L55700~55711(하위 명령 갈래) |
| 어댑터가 읽는 다른 환경 변수 | `CODEX_API_KEY`, `OPENAI_API_KEY`, `CODEX_CONFIG`, `MODEL_PROVIDER`, `DEFAULT_AUTH_REQUEST`, `INITIAL_AGENT_MODE`, `NO_BROWSER`, `APP_SERVER_LOGS`. Studio는 넣지 않는다. 부모 환경에 있으면 물려받는다 | `README.md` L68~78, `dist/index.js` L55716~55719 |
