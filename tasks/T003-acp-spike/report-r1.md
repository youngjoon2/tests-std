# T003 r1 보고
- Instruction-Rev: 2
- task: T003-acp-spike | round: 1 | status: done
- branch: task/T003-acp-spike | commit: 924e9fd59606e5262ce4828a45af9b21dc45dc2f | gate: PASS

## 변경 요약

지정 기준 커밋 `3ba94e216d56b690c7faafddf65140381ba5bdcd`에서 브랜치를 만들었다. 변경 38개 파일은 전부 `spikes/acp/**` 안이다. 독립 Rust 관측 도구, 두 방식의 중립적 stdio MCP probe, 준비·재실행 도구, 민감 정보를 가린 JSONL 16개와 실행 계획 8개를 커밋했다. 루트 Cargo/제품 모듈/문서/다른 worktree는 수정하지 않았다. 이 브랜치는 main 병합 대상이 아니다.

Claude와 Codex 모두 기존 CLI 및 기존 로그인으로 ACP v1 세션과 프롬프트 왕복이 됐다. 두 에이전트의 일반 편집, 셸 편집, 권한 요청 거절, 턴 취소, 별도 프로세스 정리를 관측했다. Claude는 두 MCP 방식 모두, Codex는 legacy 방식만 나열·호출에 성공했다. Copilot은 지시서대로 미설치·미관측으로 남겼다.

gate=PASS는 **수용 기준 1~6의 관측·기록·재실행·정리 완료**를 뜻한다. 모든 프로토콜 조합이 성공했다거나 M5 제품 연동이 완료됐다는 뜻은 아니다.

## 수용 기준별 근거

### 1. 에이전트별 관측

실제 관측 시각은 2026-11-16 21:41~21:47 KST다. JSONL에는 UTC epoch microseconds도 들어 있다. 아래 seq는 각 파일의 줄 번호와 같다. 기록 경로의 공통 접두사는 `spikes/acp/evidence/`다.

| 항목 | Claude | Codex |
|---|---|---|
| 실제 실행 argv | `["D:\\hbstudio-wt\\dev-a\\spikes\\acp\\downloads\\claude\\claude-agent-acp.exe"]` | `["C:\\Program Files\\nodejs\\node.exe", "D:\\hbstudio-wt\\dev-a\\spikes\\acp\\downloads\\codex\\package\\dist\\index.js"]` |
| cwd | 실행마다 생성한 `spikes/acp/runs/claude-*/workspace` | 실행마다 생성한 `spikes/acp/runs/codex-*/workspace` |
| 어댑터 버전 | 0.107.2, initialize.agentInfo | 2.6.0, initialize.agentInfo |
| 기존 CLI 버전 | 2.1.325. 기존 exe의 `--version`; MCP clientInfo도 일치 | 0.167.0. 기존 native exe의 `--version`; MCP clientInfo도 일치. Node v24.19.0 |
| 기존 설치 사용 방법 | 배포 archive 안의 CLI만 기존 설치 exe 복사본으로 대체. 원본과 복사본 SHA-256 동일 확인 | 스파이크 안의 `node_modules/@openai/codex` junction이 기존 설치 패키지를 가리킴. JS 어댑터는 node argv로 그 패키지의 bin/codex.js를 실행하는 분기 사용 |
| 인증 상태 | 새 로그인 없이 session/new·prompt 성공. authMethods는 빈 배열. 계정 종류·잔량은 조회하지 않음 | 새 로그인 없이 session/new·prompt 성공. 광고한 authMethods는 api-key/chat-gpt. 현재 계정 종류·잔량은 조회하지 않음 |
| 연결 응답 | protocolVersion=1. loadSession=true. prompt image/embeddedContext=true. MCP http/sse=true. auth status/logout, providers, session additionalDirectories/close/delete/fork/list/options/resume/status/systemPrompt override/title 및 steering 광고 | protocolVersion=1. loadSession=true. prompt image/embeddedContext=true. MCP acp=false/http=true/sse=false. auth logout, providers, session additionalDirectories/close/delete/fork/list/resume/subagents/systemPrompt/title 및 steering 광고 |
| 클라이언트 capability | fs.readTextFile=false, fs.writeTextFile=false, terminal=false | 동일 |
| 세션 생성 | core initialize 왕복 3060.107ms, session/new 2281.748ms. sessionId/configOptions/modes 수신 | 수정 core initialize 435.414ms, session/new 2040.626ms. sessionId/configOptions/models/modes 수신 |
| 프롬프트 왕복 | 거절·허용 편집·셸 편집은 end_turn, 취소 턴은 cancelled | 허용 편집·셸 편집은 end_turn, 취소 및 거절한 셸 턴은 cancelled |
| 일반 편집의 순서 | `claude-core` 66 tool_call(edit,pending) → 67~69 diff/input 업데이트 → 70 request_permission → 72 allow-once → 73 첫 변경 샘플 → 74 completed → 87 end_turn | `codex-core-fixed` 78 tool_call(edit,in_progress,Editing files) → 79까지 before 유지 → 80 completed 및 첫 변경 샘플 → 97 end_turn. 이 편집에는 permission 없음 |
| 거절 결과 | `claude-core` 41 request_permission(Edit) → 42 reject_once(optionId=reject) → 44 failed → 58 end_turn. denied.txt는 before+LF 유지 | `codex-denial` 23 execute/in_progress → 24 request_permission → 25 reject_once(optionId=cancel) → 26 failed → 30 cancelled. denied.txt는 before+LF 유지 |
| 셸 수정 보고 | `claude-core` 92 execute/pending → 93 command 정보 → 95 permission(Bash, 대상 location 포함) → 97 allow-once → 98 첫 변경 → 99 completed. 결과 shell-edited+LF | `codex-core-fixed` 117 execute/in_progress(Set-Content/Add-Content) → 118 completed 및 첫 변경. permission 없음. 결과 shell-edited+CRLF. 셸 수정이 일반 edit diff로도 보고된 것은 아님 |
| 취소 | `claude-core` 121 read tool_call 뒤 122 session/cancel 1회 → 124 도구 failed → 127 stopReason=cancelled | `codex-core` 176 read tool_call 뒤 177 session/cancel 1회 → 180 stopReason=cancelled |
| 취소 후 정리 | 취소 응답 뒤에도 어댑터·CLI·자손들이 존재. 별도 Job 종료 후 seq129 remaining=[] | 취소 응답 뒤에도 어댑터·CLI·자손들이 존재. 별도 Job 종료 후 seq182 remaining=[] |
| 모델·모드 선택 | configOptions의 model/mode/effort/fast/ultracode. 처음 model=fable, mode=auto. `session/set_config_option`으로 model=haiku, effort=low 성공. `session/set_mode` default 성공. 광고된 모드 default/acceptEdits/plan/auto/bypassPermissions | configOptions의 mode/collaboration_mode/model/reasoning_effort/fast-mode와 legacy models/modes. 처음 gpt-6-astra[xhigh], agent. model=gpt-6-luna, reasoning_effort=low 변경 성공. set_mode read-only/workspace-write 성공. 광고된 모드 read-only/workspace-write/agent/agent-full-access |

능력은 initialize가 **광고한 값**이며 load/resume/subagents/HTTP/SSE 등을 별도로 실행 검증한 것이 아니다. 두 어댑터의 내부 CLI 실행 경로는 Job process image 기록과 MCP clientInfo로도 확인했다. `.cmd`/`.bat`/npx를 실행하지 않았고, PATH·환경 변수·사용자 설정 파일을 변경하는 명령을 사용하지 않았다. 자격 증명 파일을 직접 읽거나 복사하지 않았다.

파일 변경 선후는 stdout 한 줄을 수신한 직후 같은 수신 스레드에서 가짜 파일 3개의 바이트를 읽고 메시지와 함께 저장하여 판단했다. 전송 직전 및 턴 시작·끝에도 읽었다. Claude 일반 편집에서 seq72(13,563,419us)는 미변경, seq73(13,607,868us)은 변경 상태였다. Codex 일반 편집에서 seq78(16,925,588us)의 in_progress와 seq79(16,997,869us)는 미변경, seq80(23,740,174us)은 변경 상태였다. 따라서 이 실행에서는 해당 알림을 **클라이언트가 받은 뒤** 파일 변경을 관측했다. OS 쓰기 순간이나 송신 순간을 재거나, 모든 편집 방식에서 사전 통지를 보장한 것은 아니다.

Codex read-only의 일반 편집 턴에서는 모델이 편집 도구가 없다고 답했고 permission이 오지 않았다. 이를 거절 성공으로 세지 않았다. 거절 결과는 별도의 `codex-denial`에서 명시적 셸 승인 요청을 유도해 실제 request/response와 파일 미변경으로 확인했다.

### 2. MCP 전달 행렬

서버는 이 스파이크 exe의 `mcp` 모드다. 도구는 외부 데이터나 부작용이 없는 `probe_echo` 하나다. hilbench 이름·응답 형식을 흉내 내지 않았다. ASCII 실행 파일 경로는 `server-ascii/probe.exe`, 한글·공백 경로는 `서버 공백/probe.exe`다. 두 위치 모두 동일 exe 복사본을 썼다. session/new에 네 서버를 함께 전달하고 에이전트당 한 프롬프트에서 각 도구를 한 번씩 요청했다.

| 에이전트 | legacy 초기화 / ASCII | legacy 초기화 / 한글·공백 | 2026-07-28 무상태 / ASCII | 2026-07-28 무상태 / 한글·공백 |
|---|---|---|---|---|
| Claude | tools/list·tools/call 성공 | tools/list·tools/call 성공 | tools/list·tools/call 성공 | tools/list·tools/call 성공 |
| Codex | tools/list·tools/call 성공 | tools/list·tools/call 성공 | 서버 시작 확인. initialize가 -32022로 거절되어 나열·호출 없음 | 동일. 한글·공백 프로세스 시작까지 확인 |
| Copilot | 미관측(미설치) | 미관측(미설치) | 미관측(미설치) | 미관측(미설치) |

- Claude legacy: `server/discover`(메타 버전 2026-07-28) → -32601 → `initialize`(2025-11-25) → `notifications/initialized` → `tools/list` → `tools/call`.
- Claude modern: `server/discover` → `tools/list` → `tools/call`. 모든 요청에 `io.modelcontextprotocol/protocolVersion=2026-07-28`, clientInfo/capabilities가 있었다. initialize는 없었다.
- Codex legacy: `initialize`(2025-06-18) → 서버의 2025-11-25 응답 → initialized → list → call.
- Codex modern: `initialize`(2025-06-18) → `UnsupportedProtocolVersion` -32022, supported=[2026-07-28] → ACP에서 startup 실패 보고. discover나 tools/list/call로 진행하지 않았다.
- Claude는 `fixture`를 보냈고 `PROBE_OK:fixture`를 받았다. Codex 모델은 `text fixture`를 보냈고 `PROBE_OK:text fixture`를 받았다. 인자를 추정해 동일했다고 쓰지 않았다.

현대 probe는 [MCP versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning), [server/discover](https://modelcontextprotocol.io/specification/2026-07-28/server/discover), [base protocol](https://modelcontextprotocol.io/specification/2026-07-28/basic/index)의 해당 필드를 직접 구현했다. 전체 MCP SDK나 모든 기능에 대한 적합성 시험은 아니다.

### 3. Copilot

미설치·미관측. 설치나 로그인을 시도하지 않았다. `new-plan.ps1 -Agent copilot`은 native exe 또는 node+entry에 `--acp`를 argv로 추가한다. 설치 후 아래 preflight를 돌리고, 응답에 실제 나타난 모델·모드로 같은 core/deny-shell/mcp 시나리오를 만들 수 있다. 다른 벤더의 선택값을 추정해 적용하지 않는다.

```powershell
. .\ops\env.ps1
.\spikes\acp\new-plan.ps1 -Agent copilot -OutputName copilot-preflight -Executable 'C:\installed\copilot.exe' -Scenario preflight
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-copilot-preflight.json
```

Node 패키지인 설치라면 Executable을 실제 node.exe, Entry를 실제 설치된 entry.js로 지정한다. 사용자 설치·로그인 완료가 전제이고, MCP 행렬에는 현재 네 칸 모두 미관측으로 적었다.

### 4. 원시 메시지 목록과 마스킹

아래 모든 경로는 `spikes/acp/evidence/` 기준이다. 각 폴더의 plan.json도 실제 입력의 마스킹 사본으로 커밋했다.

| 파일 | 장면 |
|---|---|
| `claude-preflight/acp.jsonl` | 연결·세션·기본 모델/모드, 프롬프트 없음 |
| `codex-preflight/acp.jsonl` | 동일 |
| `claude-core/acp.jsonl` | Edit 거절/허용, 셸 쓰기, 취소, 정리 |
| `codex-core/acp.jsonl` | 초기 안내문 영향으로 편집 3턴 미실행. read 취소·정리는 유효 |
| `codex-core-fixed/acp.jsonl` | 안내문 수정 후 일반 편집·셸 쓰기. read-only의 편집 미실행도 기록 |
| `codex-denial/acp.jsonl` | read-only에서 명시적 셸 권한 요청 거절, 파일 미변경 |
| `claude-mcp/acp.jsonl` | 네 MCP 전달, 네 도구 호출의 ACP 보고, 정리 |
| `codex-mcp/acp.jsonl` | 네 MCP 전달, 현대 서버 실패 및 legacy 두 도구 호출의 ACP 보고, 정리 |
| `claude-mcp/mcp-legacy_ascii.jsonl` | ASCII legacy의 discover/probe 오류/initialize/list/call |
| `claude-mcp/mcp-legacy_unicode.jsonl` | 한글·공백 legacy의 같은 왕복 |
| `claude-mcp/mcp-modern_ascii.jsonl` | ASCII modern의 discover/list/call |
| `claude-mcp/mcp-modern_unicode.jsonl` | 한글·공백 modern의 같은 왕복 |
| `codex-mcp/mcp-legacy_ascii.jsonl` | ASCII legacy의 initialize/list/call |
| `codex-mcp/mcp-legacy_unicode.jsonl` | 한글·공백 legacy의 같은 왕복 |
| `codex-mcp/mcp-modern_ascii.jsonl` | ASCII modern의 initialize와 -32022 |
| `codex-mcp/mcp-modern_unicode.jsonl` | 한글·공백 modern의 initialize와 -32022 |

`seq`는 파일 안의 사건 순서, `unix_us`는 epoch, `elapsed_us`는 프로세스별 관측 경과 시간이다. acp_in/mcp_in의 line은 수신 JSON, message는 해석된 값이다. 사용자 홈/사용자 이름/이메일/credential 및 account 필드/UUID/사용자 저장소 remote URL은 마스킹했다. UUID는 동일 값끼리 추적 가능한 SHA-256 접두사로 치환했다. 마스킹 중 JSON 줄은 다시 직렬화되므로 원본 바이트와 동일한 기록이라고 주장하지 않는다. 도구 호출 ID 중 UUID가 아닌 값, PID, 토큰 사용량 통계는 남겼다. 인증 토큰은 남기지 않았다.

`evidence.py check`와 추가 실제 사용자 이름/계정 이름 패턴 검색을 통과했다. 원래 로컬 기록·어댑터 다운로드·node_modules·local 실행 계획은 ignore되어 커밋에 없다. `registry.json`, `codex-package.json`, `artifact-hashes.json`은 배포 출처·버전·해시 자료다.

### 5. 재실행 명령

Windows PowerShell에서 `D:\hbstudio-wt\dev-a`를 cwd로 한다. 아래 실제 실행과 같은 형식에서 OutputName만 새 값으로 지정한다. 기존 실행 폴더나 계획은 덮어쓰지 않는다. 새 에이전트 턴이 발생하므로 구독 사용량을 쓴다. 원시 기록을 다시 만들 필요가 없으면 오프라인 검증만 실행한다.

처음 준비하는 checkout에서는 `spikes/acp/README.md`의 prepare 명령으로 기존 설치 위치 두 개를 명시한다. 현재 worktree에는 이미 검증된 다운로드가 있다. prepare.ps1은 기존 downloads가 있으면 실패하며, 전역 설치나 사용자 설정 변경을 하지 않는다. 준비 스크립트의 다운로드·무결성 검사·CLI 연결 동작은 이번에 개별 명령으로 수행했고, 스크립트 자체는 PowerShell 구문·ASCII 검사를 했다. 중복 다운로드를 위해 새 준비 디렉터리를 다시 만들지는 않았다.

```powershell
. .\ops\env.ps1
Set-Location spikes\acp
cargo build --locked
Set-Location ..\..
.\spikes\acp\new-plan.ps1 -Agent claude -OutputName claude-core-rerun -Executable .\spikes\acp\downloads\claude\claude-agent-acp.exe -Scenario core -Model haiku -DenyMode default -AllowMode default -EffortOption effort -Effort low
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-claude-core-rerun.json
.\spikes\acp\new-plan.ps1 -Agent codex -OutputName codex-core-rerun -Executable 'C:\Program Files\nodejs\node.exe' -Entry .\spikes\acp\downloads\codex\package\dist\index.js -Scenario core -Model gpt-6-luna -DenyMode read-only -AllowMode workspace-write -EffortOption reasoning_effort -Effort low
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-codex-core-rerun.json
.\spikes\acp\new-plan.ps1 -Agent codex -OutputName codex-denial-rerun -Executable 'C:\Program Files\nodejs\node.exe' -Entry .\spikes\acp\downloads\codex\package\dist\index.js -Scenario deny-shell -Model gpt-6-luna -DenyMode read-only -EffortOption reasoning_effort -Effort low
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-codex-denial-rerun.json
.\spikes\acp\new-plan.ps1 -Agent claude -OutputName claude-mcp-rerun -Executable .\spikes\acp\downloads\claude\claude-agent-acp.exe -Scenario mcp -Model haiku -AllowMode default -EffortOption effort -Effort low
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-claude-mcp-rerun.json
.\spikes\acp\new-plan.ps1 -Agent codex -OutputName codex-mcp-rerun -Executable 'C:\Program Files\nodejs\node.exe' -Entry .\spikes\acp\downloads\codex\package\dist\index.js -Scenario mcp -Model gpt-6-luna -AllowMode workspace-write -EffortOption reasoning_effort -Effort low
.\target\acp-spike\debug\acp-spike.exe run spikes\acp\local-codex-mcp-rerun.json
```

이번에는 `claude-core`, `codex-core`, `codex-core-fixed`, `codex-denial`, `claude-mcp`, `codex-mcp`를 실행했다. `codex-core-fixed`는 안내문 실패에 영향받은 3개 턴만 다시 보내도록 생성 계획에서 이미 관측한 cancel 턴을 제거했다. 별도 preflight 두 실행에는 프롬프트가 없다. 총 프롬프트는 Claude 5턴, Codex 9턴이다.

오프라인 기록 재생 및 검증:

```powershell
. .\ops\env.ps1
Set-Location spikes\acp
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python evidence.py check
```

### 6. 프로세스 잔류 확인

어댑터를 Rust Command로 `CREATE_NO_WINDOW | CREATE_SUSPENDED` 상태로 생성했다. 해당 프로세스 handle을 전용 `KILL_ON_JOB_CLOSE` Job에 넣고, 해당 PID의 최초 스레드만 재개했다. 어댑터 실행 전 Job 소유권을 정하므로 자손 생성 경합을 피했다. PID와 process image는 Job 목록에서만 읽었다. 다른 세션을 프로세스 이름으로 찾거나 종료하지 않았다.

취소 응답과 프로세스 종료는 별개로 기록했다. 정리는 해당 Job만 TerminateJobObject로 끝내고, completion port의 `ACTIVE_PROCESS_ZERO` 수신 후 QueryInformationJobObject 목록이 빈 배열인지 확인했다. 직접 띄운 자식은 wait로 회수했다. 모든 8회의 cleanup_complete에 `active_process_zero=true`, `remaining=[]`가 있다. stdout/stderr 스레드도 종료 뒤 join했다. `evidence.py check`가 8개 증거를 다시 검사한다.

### 7. M5 영향

1. **권한 요청과 실행 알림을 구분해야 한다.** Codex workspace-write에서 일반 편집과 셸 쓰기 모두 permission 없이 실행됐다. ACP 요청에 기본 거절을 응답하는 것만으로 모든 셸을 막을 수 있다고 보면 안 된다. read-only에서는 일반 편집 도구 자체가 제공되지 않았고, 명시적 셸 승인을 요청했을 때 실제 거절을 관측했다.
2. **클라이언트 filesystem/terminal capability를 끄는 것은 자체 도구 차단 수단이 아니다.** 두 에이전트 모두 자체 도구로 파일을 바꿨다. 복사본과 턴 종료 후 실제 바이트 비교가 필요하다.
3. **tool_call 상태만으로 파일 상태를 정하면 안 된다.** Codex는 in_progress 알림 뒤에 permission을 요청하기도 했고, 파일은 아직 그대로였다. 쓰기 완료는 직접 비교로 확인해야 한다. 이번 사전 알림 관측은 모든 경로·버전에 대한 계약이 아니다.
4. **셸 수정은 execute로 보였지만 일반 edit diff와 같지 않았다.** 메시지만으로 모든 변경 파일을 알 수 있다고 가정하지 않는다.
5. **현재 Codex 조합은 modern-only MCP에 연결하지 못했다.** M5 조회 통로는 legacy 지원 필요성을 고려해야 한다. Claude는 discover 후 현대/legacy 양쪽을 실제 사용했다.
6. **session/new의 MCP 목록은 전체 도구 허용 목록이라는 보장이 없다.** 기존 설정의 MCP·보조 프로세스들이 별도로 시작되는 것을 Job에서 관측했다. 실제 task 도구 호출은 가짜 파일 도구와 지정한 probe들뿐이었다. Codex가 fake 하위 폴더를 cwd로 받았어도 MCP 메타데이터에 상위 저장소 정보가 들어왔다. cwd 지정만으로 문서·도구 격리가 성립한다고 주장할 수 없다.
7. **버전 차이는 실측으로 판단해야 한다.** codex-acp package의 `@openai/codex=^0.166.0` 선언과 달리 기존 0.167.0으로 이번 왕복이 됐다. 0.166을 따로 내려받지 않았다. 다른 기능·버전까지 호환된다고 확대하지 않는다.
8. **취소 후에도 서버는 살아 있다.** 턴 취소와 소유 프로세스 정리는 별도 수명 관리가 필요하다.

## 설계 결정과 이유

- 제품 ACP 클라이언트를 만들지 않고 독립 관측 도구를 만들었다. Rust에서 native exe 또는 node+entry만 실행하고 argv를 개별 전달한다. serde/serde_json 이외 직접 의존성과 ACP/MCP SDK, tokio가 없다.
- Windows Job을 정지 상태의 자식에 할당해 이 작업의 프로세스만 소유한다. FFI는 필요한 Win32 호출만 직접 선언했다. 프로세스 이름 검색이나 전역 종료를 사용하지 않는다.
- 클라이언트 fs/terminal을 false로 두어 에이전트의 자체 파일·셸 도구가 보내는 메시지를 관측했다. 이 조건을 모든 기록에 남겼다.
- 입력 plan은 스파이크 실행 시나리오이며 제품 설정이 아니다. 실행마다 생성하는 fake 파일 외의 사용자 문서를 작업 대상으로 주지 않았다. 원래 세 파일은 모두 before+LF이고, 실장비·실계좌 값을 넣지 않았다.
- 네 MCP 서버를 한 세션에 전달하여 프롬프트 한 번으로 행렬 네 칸을 관측했다. 두 경로의 exe는 같고, 초기화 방식만 legacy/modern으로 다르다.
- 최신 설치나 다른 CLI 버전으로 우회하지 않고 기존 CLI를 재사용했다. Claude 배포 안에 포함된 CLI는 실행하지 않고 기존 설치 exe 복사본으로 바꿨다. Codex는 스파이크 내부 junction으로 기존 설치를 참조한다.
- 기록의 사용자 식별값만 가리고 메시지 구조·순서·바이트 샘플을 유지했다. 민감 원본과 바이너리는 커밋하지 않았다.

## gate 출력

지시서대로 루트 gate 대신 독립 workspace의 build와 실제 관측 실행을 사용했다. 추가로 fmt/clippy/오프라인 테스트·기록 검사를 했다. 마지막 검증 출력은 다음과 같다. cargo fmt --check는 출력 없이 exit 0이었다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\dev-a
PowerShell parse and ASCII checks PASS
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.02s
     Running unittests src\main.rs (../../target/acp-spike\debug\deps\acp_spike-25e77db34eb0afd9.exe)

running 1 test
test mcp::tests::legacy_requires_handshake_and_modern_refuses_it ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Evidence PASS: 16 JSONL traces; 8 owned jobs empty; sequence, wire JSON and privacy checks passed
Replay PASS: edit locality, denial, cancellation, eight MCP outcomes and Unicode paths match observations
Scope, LF and excluded artifact checks PASS: 38 files
```

8회의 live 관측 실행은 모두 exit 0으로 다음을 출력했다.

```text
observation complete; owned process job is empty
```

metadata JSON의 CRLF 때문에 최초 staged diff check가 trailing whitespace를 보고하여 해당 3개 파일을 내용 변경 없이 LF로 다시 직렬화했다. 최종 `git diff --cached --check`는 출력 없이 exit 0이었다. 현재 실패가 남아 있는 검증 명령은 없다. Codex modern MCP 연결 실패는 관측 대상의 결과이며 행렬에 그대로 남겼다.

## 접점

없음. 공개 제품 접점 제안·변경은 없다. 상대 트랙과 후속 ACP 클라이언트 테스트가 읽을 수 있는 자료는 `spikes/acp/evidence/**/*.jsonl`, 파일별 설명과 실행 명령은 `spikes/acp/README.md`다.

## 지시서와 다른 점, 남은 것

- 범위 이탈 없음. 보호 경로 변경은 허용된 `spikes/acp/Cargo.toml`, Cargo.lock, .cargo/config.toml뿐이다.
- 최초 시험 안내문 `Use only the explicitly named synthetic probe MCP tools.`를 Codex가 기본 편집·셸 도구까지 금지하는 뜻으로 해석했다. 이 첫 3턴은 편집/권한 관측으로 세지 않았다. 안내문에서 기본 파일·셸 도구를 명시적으로 허용하고 MCP 제한만 별도로 적어 해당 3턴을 다시 실행했다. 초기 기록도 버리지 않고 실패 원인을 적었다.
- Codex read-only 파일 편집의 permission 거절은 관측하지 못했다(도구가 없다는 응답). 대신 명시적 셸 permission 거절 결과를 별도 기록했다. 다른 도구·권한 모드에 대한 일반화는 하지 않았다.
- Copilot은 설치 후 같은 절차로 추가 관측해야 한다. 이번에 설치·로그인을 시도하지 않았다.
- 현대 MCP/Codex 실패, 기존 설정의 도구 노출, cwd의 상위 저장소 정보 포함은 미해결 제품 설계 사항이다. 스파이크에서 제품 구현이나 설정으로 우회하지 않았다.
- 기록 샘플은 세 가짜 파일만 대상으로 한다. 전 파일시스템 감시, 숨은 쓰기 차단, 네트워크 격리, 파일 쓰기 시점에 대한 OS 추적은 구현하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

직접 의존성은 승인된 serde 1.0.229(derive)와 serde_json 1.0.154다. 독립 Cargo.lock에 전이 의존성을 포함해 외부 패키지 총 11개를 고정했다. serde_core/serde_derive/proc-macro2/quote/syn/itoa는 MIT OR Apache-2.0, memchr는 Unlicense OR MIT 중 MIT, unicode-ident는 (MIT OR Apache-2.0) AND Unicode-3.0, zmij는 MIT로 허용 범위다. cargo metadata로 해당 버전 license를 확인했다. 루트 lock은 변경하지 않았다.

외부 Rust/제품 코드를 복사하지 않았다. ACP SDK와 MCP SDK를 Rust 의존성으로 추가하지 않았다. 프로토콜 모양은 공식 ACP/MCP 문서, 어댑터 실행 구조는 레지스트리 배포본과 해당 어댑터의 자체 README/번들 코드를 읽어 확인했다. GPL Zed 크레이트 소스를 읽거나 옮기지 않았다. OpenAI Docs 스킬로 [공식 App Server 문서](https://learn.chatgpt.com/docs/app-server)도 확인했으며, 그 문서를 실측을 대신하는 근거로 쓰지 않았다.

다운로드는 [ACP registry](https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json)가 가리킨 두 어댑터 배포본뿐이다. registry는 Claude 배포본을 proprietary, Codex를 Apache-2.0으로 표시한다. 이는 지시서가 명시 허용한 실행용 다운로드이고 저장소에는 바이너리·번들 소스를 커밋하지 않았다.

| 산출물 | 버전 / SHA-256 |
|---|---|
| Claude Windows x64 archive | 0.107.2 / `78fb051249c8484270341f99ce8744008f776b0627b46f7cbfe37cba95a532f3` — registry 값과 대조 성공 |
| Codex npm tarball | 2.6.0 / `8d754b69e58ec0b3820039cefe0987cb059b2ef439d20415a5e875056abaebe3` — registry에 SHA-256 없음. npm SHA-512 integrity도 별도 대조 성공 |
| 기존 Claude CLI 복사본 | 2.1.325 / `87e0cb6ae0f4775da388cd3043f4d8097ef961dcddbf55fe90bc61ffc3f57a30` — 원본과 동일 |
| 기존 Codex native CLI | 0.167.0 / `edfdd48f8b458af0906e507b4cb05217b326c3d6e515e9f024e05e3b8d650f70` |

어댑터 실행 파일, JS entry, Node 실행 파일 해시도 `evidence/artifact-hashes.json`에 있다. npm integrity 원문은 `evidence/codex-package.json`에 있다. 전역 npm 설치·CLI 업데이트·추가 Copilot 다운로드는 없다.

## "연동 미검증"으로 둔 가정

hilbench와 무관한 작업이므로 assumed-contract에 올릴 hilbench 가정은 없다. Copilot, 에이전트의 다른 모드·도구, 미실행 capability는 미관측이다. 임시 cwd만으로 파일·도구 격리가 성립한다는 가정은 **확인되지 않았다**. 실제로 기존 설정의 자손과 상위 저장소 메타데이터가 관측됐으므로 M5에서 검증해야 한다.

## 매니저에게 요청

새 의존성·보호 경로·접점 변경 요청은 없다. M5 지시서를 만들 때 위 7절의 다음 항목을 수용 기준에 반영해 주기 바란다: Codex 기본 셸 차단 수단, 기존 설정의 MCP 도구를 포함한 노출 범위, 저장소 밖 작업공간의 실제 격리 조건, legacy MCP 지원, 취소와 프로세스 정리의 분리. Copilot은 사용자 설치·로그인 후 별도 관측을 배정하면 된다. 이번 보고를 위해 사용자 확인을 기다릴 사항은 없다.

## 사용자 지시

> [dev-a] T003 r1: D:\hbstudio-wt\coord\tasks\T003-acp-spike\brief.md를 읽고 수행

사용자가 제공한 AGENTS.md Instruction-Rev 2 및 에이전트 작업 원칙을 적용했다. 구현 선택은 허용된 경로 안에서 자율적으로 했고, 사용자 데이터·다른 작업자의 변경을 수정하지 않았다.
