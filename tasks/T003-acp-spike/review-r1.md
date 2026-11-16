# T003 r1 리뷰
- task: T003-acp-spike | round: 1 | reviewed_commit: 924e9fd59606e5262ce4828a45af9b21dc45dc2f
- main_at_review: 3ba94e216d56b690c7faafddf65140381ba5bdcd(참고. 병합하지 않음) | merge_tree: 해당 없음: 병합하지 않는 스파이크
- gate_on_merge: 해당 없음(병합하지 않는 스파이크. 오프라인 검증 명령은 모두 PASS) | verdict: PASS

## 수행한 검증

매니저 메모(`review-notes-r1.md`, `review-notes-r1-add1.md`)에 따라 시험 병합과 gate는 하지 않았다. **실제 에이전트 관측(보고서 5절의 재실행 명령)은 돌리지 않았다.** 아래는 모두 커밋된 파일과 오프라인 명령으로 한 것이다.

### 커밋과 변경 범위

- review worktree가 깨끗한 것을 확인한 뒤 `git switch --detach 924e9fd`. 브랜치 `task/T003-acp-spike` = 924e9fd, 부모는 지시서 base 3ba94e2, 메시지 `T003: observe ACP agents and MCP forwarding on Windows`.
- `git diff --stat 3ba94e2 924e9fd`: 38개 파일, 모두 `spikes/acp/` 아래다(밖의 경로 0개). 보호 경로 변경은 `spikes/acp/Cargo.toml`, `spikes/acp/Cargo.lock`, `spikes/acp/.cargo/config.toml`(`target-dir = "../../target/acp-spike"`)이다. 모두 허용 범위다.
- 38개 파일 모두 CR 바이트 0. `new-plan.ps1`, `prepare.ps1`, `evidence.py`는 비ASCII 0바이트.
- 커밋된 바이너리·압축 파일·`node_modules`·`dist/` 0건. `.gitignore`가 `/downloads/`, `/runs/`, `/local-*.json`, `/target/`을 뺀다.

### 오프라인 검증 (지시서 "보고" 절 + 보고서 5절의 오프라인 명령)

`evidence.py`는 실행 전에 처음부터 끝까지 읽었다. `check` 모드는 `evidence/*/*.jsonl`을 읽기만 하고, 환경·자격 증명 파일을 읽거나 무엇을 쓰지 않는다.

```text
> D:\hbstudio\ops\env.ps1  (cwd D:\hbstudio-wt\review\spikes\acp)
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review\spikes\acp
> cargo build --locked
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.15s      (exit 0)
> cargo fmt --check                                                          (exit 0, 출력 없음)
> cargo clippy --locked --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.15s       (exit 0)
> cargo test --locked
test mcp::tests::legacy_requires_handshake_and_modern_refuses_it ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out   (exit 0)
> python -I evidence.py check
Evidence PASS: 16 JSONL traces; 8 owned jobs empty; sequence, wire JSON and privacy checks passed
Replay PASS: edit locality, denial, cancellation, eight MCP outcomes and Unicode paths match observations   (exit 0)
```

### 소스와 제약

- 의존성: `Cargo.lock` 외부 패키지 11개(itoa, memchr, proc-macro2, quote, serde, serde_core, serde_derive, serde_json, syn, unicode-ident, zmij). 직접 의존은 serde(derive)와 serde_json뿐이다. ACP·MCP SDK 크레이트와 tokio는 0건이다.
- 실행 방식: `src/main.rs:191-195`는 절대 경로의 `.exe`가 아니면 실행을 거부한다. Codex는 `node.exe`와 `dist/index.js`를 별개 argv로 넘긴다(`evidence/codex-preflight/acp.jsonl`의 launch 기록). 소스와 스크립트에 `npx`, `.cmd`, `.bat`, `cmd.exe` 실행이 없다.
- 프로세스 소유: `src/job.rs`가 자식을 `CREATE_SUSPENDED`로 띄워 전용 `KILL_ON_JOB_CLOSE` Job에 넣은 뒤 첫 스레드를 재개한다. 정리는 그 Job의 `TerminateJobObject`와 `ACTIVE_PROCESS_ZERO` 확인이다. 이름으로 프로세스를 찾거나 끝내는 코드는 없다. 끝내는 대상은 이 스파이크가 띄운 에이전트와 그 자손뿐이다(quality-rules.md HB-1은 AI 에이전트 프로세스 트리 종료를 허용한다).
- 가짜 MCP 서버(`src/mcp.rs`): 도구는 `probe_echo` 하나, serverInfo 이름 `neutral-probe`다. hilbench 이름이나 형식을 흉내 내지 않는다. `hilbench` 문자열은 README의 "hilbench와 무관하며" 한 곳뿐이다.
- 테스트 밖 `unwrap`/`expect` 0건(테스트 안에만 있다).

### 기록 대조 (보고서의 seq를 커밋된 JSONL에서 직접 읽음)

각 사건의 메시지와, 같은 사건에 기록된 가짜 파일 3개의 바이트(`e`=edit.txt, `d`=denied.txt, `s`=shell.txt)를 함께 봤다.

| 장면 | 기록에서 본 것 | 보고서와 |
|---|---|---|
| Claude 일반 편집 (`claude-core`) | 66 tool_call(edit, pending) → 67~69 update(69에 diff) → 70 request_permission → 72 allow-once 응답(e=`before\n`) → 73 update(e=`edited\n`, 첫 변경) → 74 completed → 86 end_turn → 87 turn_end | 맞음 |
| Claude 거절 (`claude-core`) | 41 request_permission(Edit denied.txt) → 42 응답 optionId=`reject` → 44 failed → 57 end_turn → 58 turn_end. d=`before\n` 유지 | 맞음 |
| Claude 셸 (`claude-core`) | 92 tool_call(execute, pending) → 95 request_permission(`printf ... > shell.txt`) → 97 allow-once → 98 s=`shell-edited\n`(첫 변경) → 99 completed. 셸 쪽 content는 diff가 아니다 | 맞음 |
| Claude 취소 (`claude-core`) | 121 tool_call(read) → 122 session/cancel 1회 → 124 failed → 125 stopReason=cancelled → 127 turn_end. 127·128의 Job 프로세스 7개 → 129 cleanup_complete `remaining=[]` | 맞음 |
| Codex 일반 편집 (`codex-core-fixed`) | 78 tool_call(edit, in_progress, diff 포함, e=`before\n`) → 79 e=`before\n` → 80 completed, e=`edited\n` → 97 turn_end. 이 파일에는 request_permission이 한 건도 없다 | 맞음 |
| Codex 셸 (`codex-core-fixed`) | 117 tool_call(execute, in_progress, content는 terminal, s=`before\n`) → 118 completed, s=`shell-edited\r\n` | 맞음 |
| Codex 거절 (`codex-denial`) | 23 tool_call(execute, in_progress) → 24 request_permission → 25 응답 optionId=`cancel`(kind reject_once) → 26 failed → 29 stopReason=cancelled → 30 turn_end. d=`before\n` 유지 → 32 `remaining=[]` | 맞음 |
| Codex 취소 (`codex-core`) | 176 tool_call(read) → 177 session/cancel 1회 → 179 cancelled → 180 turn_end. 180·181의 Job 프로세스 31개 → 182 `remaining=[]` | 맞음 |
| 정리 8회 | 8개 `acp.jsonl` 모두 cleanup_complete가 하나이고 `remaining=[]`, `active_process_zero=true`. `observation_error`·`run_failed` 기록 0건 | 맞음 |
| 연결 응답 | Claude: protocolVersion 1, agentInfo 0.107.2, authMethods 빈 배열, mcp http/sse true, 처음 mode=auto·model=fable. Codex: protocolVersion 1, agentInfo 2.6.0, authMethods api-key/chat-gpt, mcp acp false·http true·sse false, 처음 agent·gpt-6-astra·xhigh. MCP clientInfo는 claude-code 2.1.325, codex-mcp-client 0.167.0 | 맞음 |

MCP 기록 8개(가짜 서버 쪽 기록):

| 파일 | 순서 |
|---|---|
| `claude-mcp/mcp-legacy_{ascii,unicode}.jsonl` | server/discover(meta 2026-07-28) → -32601 → initialize(2025-11-25) → 2025-11-25 응답 → notifications/initialized → tools/list → tools/call(`fixture`) → `PROBE_OK:fixture` |
| `claude-mcp/mcp-modern_{ascii,unicode}.jsonl` | server/discover → tools/list → tools/call. 세 요청 모두 `_meta` protocolVersion 2026-07-28 → `PROBE_OK:fixture` |
| `codex-mcp/mcp-legacy_{ascii,unicode}.jsonl` | initialize(2025-06-18) → 2025-11-25 응답 → initialized → tools/list → tools/call(`text fixture`) → `PROBE_OK:text fixture` |
| `codex-mcp/mcp-modern_{ascii,unicode}.jsonl` | initialize(2025-06-18) → -32022. 그 뒤 요청 없음 |

unicode 쪽 네 서버 모두 시작 기록의 실행 파일 경로에 `서버 공백`이 들어 있다.

-32022는 이 스파이크의 가짜 서버가 만든 응답이다(`src/mcp.rs:30-35`). 그래서 이 응답이 MCP 2026-07-28 명세와 맞는지 공개 명세(https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning)를 확인했다. 명세의 호환 표는 "Legacy 클라이언트 × Modern 서버 = 실패, stdio에서 `initialize`를 거절하는 오류 코드는 구현이 정한다, legacy 클라이언트에는 fall-forward 수단이 없다"이다. 또 modern 전용 서버는 `initialize`에 대한 오류에 지원 버전을 담아야 한다(SHOULD). 가짜 서버의 응답(`-32022`, `data.supported=["2026-07-28"]`)은 이 조건에 맞는다. 따라서 "Codex 0.167은 legacy 방식으로만 말하고 modern 전용 서버에는 붙지 못한다"는 보고서 7절 5번은 관측과 명세 양쪽에 맞는다. Claude의 순서(discover를 먼저 보내고, modern 오류가 아닌 -32601이면 initialize로 넘어감)는 명세의 dual-era 클라이언트 동작과 같다.

### 도구 호출 대조 (매니저 메모 add1 2번, 독립 재계산)

8개 `acp.jsonl`에서 `session/update`의 `sessionUpdate == "tool_call"` 17건과 `session/request_permission` 요청 8건, 합계 25건을 뽑았다.

| 분류 | 건수 | 내용 |
|---|---:|---|
| 가짜 파일 3개에 대한 편집·읽기·셸 | 12 | claude-core 7(편집 2, 권한 2, 셸 1, 셸 권한 1, 읽기 1), codex-core 1(읽기), codex-core-fixed 2(편집, 셸), codex-denial 2(셸, 셸 권한). `rawInput`과 `locations`의 경로는 모두 `runs\<실행>\workspace\` 아래이거나 cwd 기준 상대 경로다 |
| `probe_echo` | 12 | claude-mcp 8(네 서버 각각 tool_call 1과 권한 1), codex-mcp 4(modern 두 서버의 `mcp__modern_*__startup` failed 2, legacy 두 서버의 호출 2) |
| Claude ToolSearch | 1 | claude-mcp seq37. 질의는 `select:` 뒤에 probe_echo 네 개만 있고 결과(seq38~41)에 나오는 MCP 도구 이름도 그 넷뿐이다 |

- 매니저의 25건과 분류가 같다.
- 기록 전체(원문 줄 포함)에 나오는 `mcp__<서버>__` 서버 이름은 legacy_ascii, legacy_unicode, modern_ascii, modern_unicode 넷뿐이다. 메시지 안의 MCP 서버 목록(`mcpServers`, `mcpServer`)도 이 스파이크가 넘긴 네 서버뿐이다.
- 사용자 설정에서 온 다른 MCP 서버의 도구 이름(이 PC의 해당 서버 도구 이름으로 검색)은 기록에 0건이다.

### 민감 정보 검사 (지시서 제약 3번 목록)

`git ls-files spikes/acp` 38개 파일과 `report-r1.md`를 각각 검색했다. 모든 항목이 두 쪽 모두 0건이다.

- Windows 사용자 이름, 원격 저장소 계정 문자열, 사용자 메일 주소
- `@gmail`, 모든 메일 주소 형식, `Users\` 경로
- `sk-`, `sk-ant-`, JWT(`eyJ`), `Bearer `, GitHub 토큰 형식, AWS 키 형식

계정 관련 키는 따로 훑었다. `authStatus.account.email`, `accounts[].email`, `organization`은 `<EMAIL>`, `<REDACTED>`로 가려져 있다. 세션·도구 호출 UUID는 `<ID:…>`, Codex 메타데이터의 원격 URL은 `<REDACTED_REMOTE_URL>`이다. 실제 기록 안의 `<TOKEN>`·`<USER_NAME>` 치환은 0건이다(`evidence.py` 소스의 정규식 문자열에만 있다).

### 커밋된 기록에 든 사용자 환경 정보 (매니저 메모 add1 3번. 종류·파일·건수만 적고 이름과 설명 원문은 옮기지 않는다)

지시서의 민감 정보 목록 밖이라 결함으로 세지 않았다. 건수는 해석된 값 기준이다. `acp_in`은 같은 내용이 `data.line`(원문)에 한 번 더 들어 있다.

| 종류 | 들어 있는 곳 | 파일과 건수 |
|---|---|---|
| 사용자 홈 아래 다른 프로젝트의 가상환경 python 경로(그 프로젝트의 폴더 이름이 보인다). 사용자 설정의 MCP 서버 프로세스로 보인다 | `job_processes[].image`(`<USER_HOME>\` 뒤 나머지 경로) | claude-core 6, claude-mcp 3, claude-preflight 2, codex-core 19, codex-core-fixed 15, codex-denial 6, codex-mcp 4, codex-preflight 4. 합계 59. Claude·Codex 세션 양쪽에 있다 |
| 사용자 홈 아래 설치 위치: `AppData\Roaming\npm\node_modules\…`(Codex CLI) | `job_processes[].image` | codex-core 11, codex-core-fixed 9, codex-denial 5, codex-mcp 5, codex-preflight 2. 합계 32 |
| 사용자 홈 아래 `.codex\.sandbox-bin\…` | `job_processes[].image` | codex-core 2 |
| 사용자 설정·플러그인에서 온 보조 프로세스의 실행 파일(경로는 `C:\Program Files`·`C:\Windows` 아래): Codex 쪽 computer-use 도우미, node_repl, python, git, powershell. Claude 쪽 python | `job_processes[].image` | Claude 기록 3개(python. 다른 프로젝트 경로와 `C:\Program Files` 경로 두 가지), Codex 기록 5개 모두(종류는 기록마다 다르다. computer-use 도우미는 codex-core·codex-core-fixed·codex-mcp, git·powershell은 codex-core에만) |
| 명령·스킬 목록(이름과 설명). 사용자가 설치한 스킬과 플러그인 명령이 섞여 있다. 다른 프로젝트 관련 항목도 Claude 목록에 1개, Codex 목록에 2개 있다 | `available_commands_update` | claude-core 2회(58개·53개), claude-mcp 2회(58·53), claude-preflight 1회(58), codex-core·codex-core-fixed·codex-denial·codex-mcp 각 1회(55개, 그중 37개가 플러그인 이름공간) |
| 계정 플랜 종류(가려지지 않은 짧은 문자열) | `authStatus.account.plan`, `accounts[]._meta.claudeCode.plan` | claude-core·claude-mcp·claude-preflight의 auth status 기록 16건(메일·조직은 가려짐) |
| 사용량·한도 메타데이터(모델별 토큰 수 등) | 프롬프트 응답 `result._meta.quota` | claude-core 4, claude-mcp 1 |
| 상위 저장소 정보: 작업공간 경로(dev-a worktree), 최신 커밋 해시, 변경 여부, 원격 URL(가려짐), 샌드박스 모드, 모델, Codex 버전 | Codex가 MCP 서버에 보낸 `tools/call`의 `_meta.x-codex-turn-metadata` | codex-mcp/mcp-legacy_ascii 1, codex-mcp/mcp-legacy_unicode 1 |
| 저장소 worktree 절대 경로(`D:\hbstudio-wt\dev-a\…`) | launch·plan·rawInput·Job 이미지 | 거의 모든 기록. 사용자 이름은 없다 |

다른 MCP 서버의 이름·설명이 MCP 서버 목록으로 기록에 들어간 것은 없다. 다만 그 프로젝트의 존재는 프로세스 경로와 명령·스킬 목록으로 드러난다.

## 수용 기준 대조

1. 확인됨. 보고서 1절 표의 칸(argv, 버전, 인증, 연결 응답, 세션, 왕복, 편집 순서와 선후 확인 방법, 거절, 셸, 취소·정리, 모델·모드)이 있고, 표본으로 본 seq와 값이 위 "기록 대조"처럼 기록과 같다. 선후는 "클라이언트가 줄을 받은 직후의 파일 바이트"라는 한계를 보고서가 밝혔다(`src/main.rs:242-250`에서 확인).
2. 확인됨. 에이전트 × 방식 2 × 경로 2 표가 있고, Claude·Codex 8칸이 기록과 같다. Copilot 4칸은 "미관측(미설치)"이다.
3. 확인됨. Copilot은 미관측으로 적혀 있다. `new-plan.ps1 -Agent copilot`이 `--acp`를 별개 인자로 붙이는 것을 소스로 확인했다. 실행하지는 않았다.
4. 확인됨. JSONL 16개가 커밋되어 있고 보고서 4절과 README가 파일마다 장면을 적었다. 지시서 3번 제약의 민감 정보는 0건이다(위 검사). 사용자 환경 정보는 위 표와 같이 남아 있다(결함으로 세지 않음).
5. 확인됨(명령이 있음). 매니저 지시로 실제 관측 재실행은 하지 않았다. 오프라인 명령은 모두 통과했다.
6. 확인됨. 기록 8개 모두 `remaining=[]`. 확인 방법(Job 목록과 `ACTIVE_PROCESS_ZERO`)이 보고서와 소스(`src/job.rs:230-260`)에 있다. 리뷰 시점(22:1x)에 실행 파일 경로가 `spikes\acp` 아래인 프로세스는 0개였다.
7. 확인됨. 보고서 7절 8개 항목 가운데 기록으로 확인한 것:
   - Codex workspace-write의 편집·셸에 권한 요청 없음(`codex-core-fixed`에 request_permission 0건).
   - fs·terminal capability를 false로 해도 파일이 바뀜.
   - in_progress 뒤 변경.
   - 셸은 diff 없이 보고됨(Claude content, Codex terminal).
   - Codex modern 실패(명세와도 맞음).
   - 사용자 설정의 프로세스가 Job에 나타남.
   - 상위 저장소 메타데이터.
   - 취소 뒤에도 프로세스 7개·31개가 남아 있음.

## 결함

F1 [경미] spikes/acp/prepare.ps1:33-36. 어긴 요구: 지시서 "사용자 설정 파일(Claude, Codex, npm) 수정을 하지 않는다", "전역 npm 설치 … 를 하지 않는다"의 취지. 지금 어긴 것은 아니고, 위험을 남긴다.
   실패 방식: 준비 스크립트가 무시 폴더 `spikes\acp\downloads\codex\package\node_modules\@openai\codex`를 사용자가 설치한 Codex 패키지(`%APPDATA%\npm\node_modules\@openai\codex`. 개발자 세션이 쓰는 그 CLI다)를 가리키는 junction으로 만든다. `downloads`는 이 브랜치의 `.gitignore`로만 무시되므로, worktree가 다른 브랜치로 가면 untracked로 보인다. 그래서 치우게 되기 쉽다(BOARD의 메모와 같다). 이때 junction을 따라 들어가는 재귀 삭제를 쓰면 사용자의 Codex 설치 내용이 지워진다. Windows PowerShell 5.1의 `Remove-Item -Recurse`가 junction을 따라간다고 알려져 있다. 이 PC에서는 시험하지 않았다. README 67행 부근에 "junction 안에서 재귀 삭제나 npm install을 하지 않는다"는 경고가 있다. 그러나 경고만으로는 정리하는 쪽이 junction의 존재를 알기 어렵다.
   지금 상태(읽기만 함): dev-a worktree에는 `spikes\acp` 폴더가 더 이상 없다(HEAD는 `task/T001-workspace-gate`). 설치된 패키지는 있다(version 0.167.0, `bin\codex.js`와 `codex.exe` 있음, 마지막 쓰기 시각 18:27로 스파이크 이전). 삭제 흔적은 이 확인으로 배제하지 못한다(지워진 파일은 시각에 남지 않는다). 그러나 핵심 파일은 남아 있다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음. 참고로, 지시서의 민감 정보 목록(토큰, 계정 식별자, 이메일, 사용자 이름이 든 절대 경로)은 위 "사용자 환경 정보"(다른 프로젝트 경로, 설치한 스킬·플러그인 목록, 계정 플랜, 사용량, 저장소 메타데이터)를 다루지 않는다. 매니저가 이미 BOARD에 적은 내용이다.

## 확인하지 못한 것과 이유

- 실제 에이전트 왕복: 매니저 지시로 다시 돌리지 않았다. 관측값은 커밋된 기록과 보고서의 일치까지만 확인했다. 기록이 실제 실행에서 나온 것인지는 기록 자체(어댑터·CLI 버전, 타임스탬프, Job 이미지)로만 판단했다.
- 마스킹 전 원본: 로컬 원본(`runs\`)은 커밋에 없고 dev-a worktree에도 이제 없다. 마스킹이 빠뜨린 것이 있는지는 커밋된 기록 안에서만 검색했다(위 검사).
- 사용자 설정의 다른 MCP 서버가 세션 중에 실제로 아무 일도 하지 않았는지: 기록에 그 서버의 도구 호출은 없다. 에이전트가 ACP로 보고하지 않은 내부 동작은 기록에 남지 않으므로 확인할 수 없다.
- Copilot: 미설치. 준비 명령의 동작은 소스로만 확인했다.
- `prepare.ps1`의 다운로드·무결성 검사: 실행하지 않았다(네트워크와 junction 생성을 하게 된다). 대조한 것은 커밋된 자료와 보고서 표뿐이다.
  - 보고서 표의 SHA-256 네 개는 모두 `evidence/artifact-hashes.json`에 있다.
  - Claude archive 값(`78fb0512…`)은 `evidence/registry.json`의 claude-acp 0.107.2 값과 같다.
  - registry의 codex-acp 2.6.0 항목은 npx 배포만 적고 SHA-256이 없다. 보고서와 같다.
  - 내려받은 파일 자체의 해시는 다시 계산하지 않았다(파일이 없다).
- PowerShell 5.1이 junction을 따라 지우는지: 사용자 설치본을 지울 위험이 있어 시험하지 않았다(F1).
- 모든 MCP·ACP 기능의 적합성: 보고서도 주장하지 않는다.

## gate 출력

해당 없음: 병합하지 않는 스파이크. 오프라인 검증 출력은 위 "오프라인 검증"에 있다.
