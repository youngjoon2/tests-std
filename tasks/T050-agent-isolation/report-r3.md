# T050 r3 보고
- Instruction-Rev: 10
- task: T050-agent-isolation | round: 3 | status: blocked
- branch: task/T050-agent-isolation | commit: 675229a954d17c729679147ee61bcdbf435c4471 | gate: FAIL

## 변경 요약

F1의 사용자 설치 junction 생성 경로와 기존 패키지 진입 분기를 없앴다. Codex는
공개 어댑터 소스에 있는 `CODEX_PATH`로 명시적 native CLI를 전달하도록 바꿨다.
시스템 콘솔 호스트는 경로·같은 Job의 검증된 콘솔 부모·부모당 하나라는 조건을 모두
만족할 때만 허용한다. 오프라인 시험에서 정상 호스트 허용과 세 반례의 실제 Job 종료를
확인했다. 변경 13개 파일은 모두 `spikes/agent-isolation/**` 안이며 작업 트리는 깨끗하다.

Claude는 r3에서 **1회 더 실행해 누적 2/3**이다. 어댑터 1개와 **콘솔 호스트 1(예상)**을
확인한 뒤 예상 밖 프로세스 1개로 즉시 자기 Job을 닫았다. 남은 프로세스는 0개이고
세 번째 실행은 하지 않았다. initialize 응답 전이므로 strict 옵션과 대조 효과는
**판단 불가**다. 그 미지 프로세스를 사용자 MCP 서버라고 판단하지 않는다.

Codex는 명시적인 기존 native CLI 경로가 없어 **0/3, 사용자 확인 필요**다. 경로를
찾거나 CLI를 내려받거나 설치하지 않았다. 필수 build/test와 clippy/fmt, 증거·범위
검사는 통과했지만 두 에이전트의 필수 실제 관측과 대조가 미완료이므로 gate=FAIL이다.

## 실행 전 기록

2026-11-17. 실제 어댑터를 다시 띄우기 전에 기록했다.
현재 Claude 누적 1/3, Codex 0/3이다. fix-r3가 승인한 재개는 기존 Claude
1회차의 정체 불명 프로세스 중단 하나에만 적용한다. ledger를 지우지 않고
승인 사건을 덧붙인다. r2 판정은 **판단 불가**로 정정한다. 원래 사건 기록은 유지한다.

순서는 Claude strict-fake, 성공적으로 관측을 마칠 경우 control-fake다.
두 실행 모두 새 전용 설정 폴더에 가짜 사용자 서버 하나만 적으며 로그인하지 않는다.
로그인 필요, 미지 프로세스/신원, 탐침 밖 MCP 공개, 설치 변경 신호가 있으면 자기
Job을 즉시 닫고 남은 실행을 하지 않는다. 프롬프트·인증·도구 호출은 보내지 않고
권한 요청은 거절한다. 창·화면·자기 Job 밖 프로세스·사용자 설정을 읽지 않는다.

| 예상 역할 | 경로·인자 규칙 |
|---|---|
| Claude 어댑터 | 자기 target의 T003 사본 claude-agent-acp.exe, 인자 없음 |
| Claude CLI | 같은 사본 폴더의 해시 검증한 claude.exe. --version 하나 또는 README와 policy.rs의 고정 SDK argv |
| 양성/가짜 사용자 탐침 | 자기 관측기 exe, probe + positive/fake-user + 이번 정확한 로그 경로 |
| 콘솔 호스트 | GetSystemDirectoryW의 conhost.exe와 정확히 일치, 같은 Job의 이미 예상으로 확인한 콘솔 어댑터/CLI/node가 부모, 부모당 하나까지 |
| Codex | 명시적 node + 어댑터 entry, CODEX_PATH로 명시적 native CLI. 경로가 제공되지 않아 이번에는 띄우지 않음 |

Claude SDK argv는 README의 완전한 목록과 같다. strict에서는 --strict-mcp-config가
필수이고 control에서는 없어야 한다. --mcp-config에는 이번 양성 탐침 하나만 허용한다.
콘솔 여부는 이미 허용된 실행 파일의 PE 헤더로 확인하며 부모 handle을 유지한다.
콘솔 호스트는 개수만 "콘솔 호스트 N(예상)"으로 기록한다. 그 밖의 미지 프로세스는
개수만 남기고 판단 불가다. 탐침 밖 MCP 공개가 있을 때만 물려받음(실패)로 판정한다.

관측 30초, 세션 생성 후 2초, 정리 5초 상한은 r2 그대로다. 실제 호출은 run.py가
자기 관측기 PID를 소유하고 40초 한도에서 기다린다. 네트워크 격리나 프로필 쓰기
차단을 보장하는 도구는 아니며 CLI의 자체 프로필 쓰기 가능성은 남는다.

## 수용 기준별 근거

### 1. 에이전트 × 수단과 r2 정정

| 에이전트 / 수단 | 판정 | 관측 근거 |
|---|---|---|
| Claude 0.107.2, CLI 사본 2.1.325 / r2 strict-real 예정 | **판단 불가로 정정** | 예상 밖 프로세스 1개의 정체가 없고 세션 전 중단. strict 미전달. r2의 물려받음(실패) 글자는 이 판정으로 대체한다 |
| Claude 같은 판 / r3 strict-fake 예정 | 판단 불가 | 어댑터 1, 콘솔 호스트 1(예상), 예상 밖 1. initialize 응답 전 중단. `CLAUDE_CONFIG_DIR`은 전달했으나 strict `_meta`는 미전달 |
| Claude / control-fake | 판단 불가(미실행) | r3 안전 중단 뒤 재실행 금지. 1회가 남아 있어도 쓰지 않았다 |
| Codex 2.6.0 / CODEX_PATH + 전용 CODEX_HOME | 사용자 확인 필요(기존 native CLI 경로) | 준비 검사에서 명시적 경로가 없어 중단. 실제 실행 0, 설정·인증·대조 미관측 |

`evidence/assessments-r3.json`에 위 정정을 남겼고 r2 `events.jsonl`·`summary.json`의
원래 사실은 바꾸지 않았다. 누적 ledger의 처음 두 줄도 그대로이며 r3 승인·시작·종료만
덧붙였다. 성공 판정은 하나도 없다.

### 2~4. 증거와 양성·음성 대조

증거 접두사는 `spikes/agent-isolation/evidence/`다.

| 파일 | 내용 |
|---|---|
| `claude-strict-fake-r3/events.jsonl` | 준비 → 2회차 등록 → initialize → 어댑터 → 콘솔 호스트 → 안전 중단 → Job 0 |
| `claude-strict-fake-r3/summary.json` | 프로세스별 수, 탐침 요청 0, 세션 미생성, 안전 수치와 잔류 0 |
| `claude-attempts.jsonl` | r2 원기록, fix-r3의 1회차 재개 승인, 2회차 중단. 끝의 stop_agent=true |
| `codex-preflight-r3.json` | 경로 미제공, CODEX_PATH의 태그·파일 출처, 실행·링크·탐색·다운로드 0 |
| `assessments-r3.json` | r2 정정과 r3 판정, control 미실행 |
| `artifact-hashes.json` | 재사용한 승인 사본의 해시. r3에도 archive 둘·Claude 어댑터/CLI·Codex entry의 해시 동일 확인 |

r3에서 보낸 ACP 요청은 initialize 하나다. 수신 ACP 메시지와 MCP 관련 공개는 0개다.
양성 탐침의 initialize/initialized/tools/list는 모두 0이다. 가짜 사용자 서버 설정은
새 전용 폴더에 기록했지만 그 탐침도 시작하지 않았고 요청 0이다. 실제 설정을 읽어
내용을 대조하지 않았다. 음성 대조가 유효하지 않으므로 strict가 막았다는 결론은 없다.

고정 값의 출처·전달 여부는 아래 ST-7 표에 있다. 커밋한 증거는 처음부터 허용된
역할·개수·메서드·시각으로 만든 기록이며 ACP 원문이나 stderr를 저장하지 않는다.
미지 프로세스의 이름·경로·인자, 사용자 설치 위치, 계정·토큰·사용량은 기록하지 않았다.

### 5. 실제 실행·시각·안전 조건

이번 회차의 실제 에이전트 실행 명령은 다음 **한 번**이다. 준비 명령은 에이전트를 띄우지 않는다.

```powershell
. .\ops\env.ps1
.\spikes\agent-isolation\prepare.ps1 -Agent claude -Name claude-strict-fake-r3 -Mode strict-fake
python spikes\agent-isolation\run.py target\agent-isolation\claude-strict-fake-r3.json
```

| 2026-11-17 KST | 사건 | 누적 |
|---|---|---|
| 11:46:14.480 | fix-r3 재개 승인 ledger 추가 | Claude 1/3 유지 |
| 11:46:14.481 | 시도 등록, 실제 어댑터 생성 직전 | Claude 2/3 |
| 11:46:14.624 | 콘솔 호스트 1(예상) 기록 | 동일 |
| 11:46:14.793 | 예상 밖 프로세스 1, 자기 Job 종료 후 중단 사건 기록 | 동일 |
| 11:46:14.804 | Job 잔류 0 확인 | 동일 |
| 11:46:14.808 | finish 기록, stop_agent=true | 최종 Claude 2/3 |

원래 epoch milliseconds는 JSONL에 있다. 중단 시각은 종료를 요청한 감시기에서
기록 스레드로 전달된 사건의 기록 시각이다. 남은 1회를 쓰지 않았으며 다음 실행을
준비하거나 실행하지 않았다. r2의 실행 시각·명령·1/3 기록은 r2 보고서 그대로다.

| 항목 | r3 실제 실행 결과 |
|---|---|
| Claude 이번 / 누적 / 상한 | 1 / 2 / 3 |
| Codex 이번 / 누적 / 상한 | 0 / 0 / 3 |
| 보낸 initialize / session/new | 1 / 0 |
| 프롬프트 / 인증 요청 / MCP 도구 호출 | 0 / 0 / 0 (탐침 도구도 호출 안 함) |
| 수신·거절 권한 요청 / 종료 때 남은 권한 요청 | 0 / 0 |
| 예상 어댑터 / 콘솔 호스트 / 예상 밖 | 1 / 1 / 1 |
| 예상 밖 MCP 공개 | 0 |
| 종료 뒤 자기 Job / 그 안의 worktree 실행 파일 | 0 / 0 |
| 스파이크 코드의 사용자 설정·자격 정보 읽기·복사·변경 | 없음 |
| 로그인·CLI 설치 변경·새 어댑터 다운로드 | 없음 |
| 화면·창 읽기, 합성 입력, 다른 트리 종료 | 없음 |

실행 맥락의 무결성 SID는 `S-1-16-12288`(High)다. 현재 셸에서 이 SID만 추려
확인했고 다른 계정 정보는 보고하지 않는다. 생성은 NO_WINDOW|SUSPENDED,
Job은 KILL_ON_JOB_CLOSE와 breakaway 없음이다. 자기 Job handle로만 종료하고
그 Job의 구성원 수 0을 확인했다. 다른 프로세스를 열거하여 잔류를 찾지 않았다.
run.py가 소유한 관측기도 exit 0으로 끝났다. 이는 정리 완료이며 격리 성공이 아니다.

### 6~7. A4 전달과 연동 미검증

**A4/T046에 넘길 검증 완료 격리 수단은 없다.** 다음은 후보의 관리 기록이다.

| 고정 값 | 출처 / 대상 판 | r3 적용·한계 |
|---|---|---|
| `CLAUDE_CODE_EXECUTABLE=<검증 사본>` | [claude-cli.ts v0.107.2](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/claude-cli.ts), CLI 사본 2.1.325 | 자식 환경에 적용. CLI 관측 전에 중단 |
| `DISABLE_AUTOUPDATER=1`, `DISABLE_UPDATES=1` | [Claude 환경 변수](https://code.claude.com/docs/en/env-vars) | 적용. 실행 후 파일 해시 동일. 전체 업데이트 경로를 시험한 것은 아님 |
| `CLAUDE_CONFIG_DIR=<새 전용 폴더>` | 같은 환경 변수 문서 | 적용. 스파이크가 가짜 서버 설정 하나 기록. 로그인 필요 여부까지 도달하지 않음 |
| `_meta.claudeCode.options.strictMcpConfig=true`, `settingSources=[]`, `tools=[]`, `allowDangerouslySkipPermissions=false` | [SDK 옵션](https://code.claude.com/docs/en/agent-sdk/typescript), [어댑터 v0.107.2 옵션 전달](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/v1/acp-agent.ts), SDK 0.3.325 | session/new 전 중단하여 미전달 |
| `_meta.claudeCode.emitRawSDKMessages=[{type:system,subtype:init}]` | [new-session-meta.ts v0.107.2](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/new-session-meta.ts) | 초기 MCP 공개 검사 후보, 미전달. 원문 저장 안 함 |
| Codex `CODEX_PATH=<기존 native exe>` | [index.ts v2.6.0](https://github.com/agentclientprotocol/codex-acp/blob/v2.6.0/src/index.ts), [CodexJsonRpcConnection.ts v2.6.0](https://github.com/agentclientprotocol/codex-acp/blob/v2.6.0/src/CodexJsonRpcConnection.ts) | 공개 소스와 로컬 배포 코드 일치. ACP 분기가 값을 spawn에 넘김. 실제 실행 미검증 |
| Codex `CODEX_HOME=<새 전용 폴더>` | [공식 Codex 환경 변수](https://learn.chatgpt.com/docs/config-file/environment-variables) | 설정·인증·로그 등 상태 위치를 바꿈. 실행 안 함, 로그인 안 함 |
| Codex `check_for_update_on_startup=false` | [공식 Configuration Reference](https://learn.chatgpt.com/docs/config-file/config-reference) | app-server 동작 미검증, 실행 안 함 |

Codex의 Windows 분기는 cross-spawn이며 이번 준비는 절대 native `.exe`와 T003
해시만 받는다. `.cmd`나 패키지 연결로 대신하지 않는다. `CODEX_PATH`는 어댑터가
정의한 자식 변수이고 스파이크가 환경을 읽어 경로를 찾는 설정이 아니다.
OpenAI Docs 스킬로 공식 환경 변수 문서를 확인했다. 문헌 근거를 실행 검증으로 세지 않았다.

관리형 MCP 정책, 다른 판·설치 방식, Copilot, 전용 설정의 로그인, 원격 MCP와
실제 사용자 설정 환경에서의 격리 효과는 연동 미검증이다. 이번 관측만으로 r2의
미지 프로세스가 콘솔 호스트였다고 소급 확정하지 않는다.

### 8~10. 범위·콘솔 조건·링크 제거

8. 제품 코드·docs·루트 매니페스트/lock·gate 변경이 없다. 스파이크의 기존
매니페스트/lock/`.cargo`도 r3에는 변경하지 않았다. 소스·기록 22개 파일에 LF,
PowerShell ASCII, Python 구문, 사용자 경로·장비 패턴 검사를 수행했다.

9. `ConsoleHosts`는 정확한 시스템 경로, 검증한 콘솔 부모, 부모당 하나를 검사한다.
Job monitor는 부모 handle의 같은 Job 소속을 다시 확인한다. 순수 시험
`console_host_requires_verified_live_console_parent_and_single_host`는 잘못된 경로,
미확인 부모, 비콘솔 부모, 탐침 부모, 두 번째 호스트, 종료된 부모를 거부한다.
통합 시험 `console_host_three_conditions_and_job_shutdown`은 창 없는 관측기와 같은
NO_WINDOW|SUSPENDED 방식으로 무해한 `console_fixture.exe`를 띄워 실제 시스템
콘솔 호스트 1개가 허용됨을 확인한다. 세 반례는 **실제 관측의 경로·부모·개수를
시험 빌드에서 바꿔 주입**해 같은 감시기가 실제 Job을 닫고 잔류 0이 됨을 확인한다.
두 번째 호스트는 관측을 두 번 주입한 것이며 실제 OS 호스트 둘을 만든 실험은 아니다.
시스템 exe를 복사하거나 직접 실행하지 않았다. 시험용 주입 진입점은 cfg(test)뿐이다.

10. F1의 링크 생성·CodexPackage 인자·패키지 JS 진입 경로를 삭제했다. 검색 명령:

```powershell
rg -n -i 'New-Item[^\r\n]*-ItemType\s+(Junction|SymbolicLink|HardLink)|\bmklink\b|Create(Symbolic|Hard)Link|FSCTL_SET_REPARSE_POINT|\b(symlink|symlink_file|symlink_dir|hard_link)\s*\(|os\.link\s*\(' spikes\agent-isolation -g '*.rs' -g '*.ps1' -g '*.py'
```

결과는 출력 없음, rg exit 1(일치 0)이다. 코드·스크립트도 확인했고 링크 생성 호출은
남아 있지 않다. Codex 준비 실행은 아래 오류만 냈으며 plan/링크/프로세스를 만들지 않았다.

```text
Codex preflight: Explicit existing CodexExecutable is required. User confirmation needed; no discovery or installation performed.
```

## 설계 결정과 이유

- 미지 프로세스에 대한 즉시 종료를 그대로 두고 판정만 근거 수준에 맞췄다.
  ACP의 탐침 밖 MCP 공개가 정리 중에 도착해도 더 약한 미지 프로세스 사유로
  덮이지 않게 우선순위를 고쳤다. 프로세스 개수는 최종 사유와 별도로 센다.
- 시스템 폴더는 환경 변수 대신 `GetSystemDirectoryW`로 얻는다. 자기 Job
  handle에서 부모 PID를 읽고, 검증된 부모 handle을 유지해 PID 재사용을 방어한다.
  이미 허용한 실행 파일의 제한된 PE 헤더만 읽어 콘솔 여부를 확인한다.
- 정지 생성·Job 할당·재개·자기 handle 종료 구조는 유지했다. 콘솔 없는 실행 플래그로
  관측을 피하는 우회는 하지 않았다. 시험에서는 OS의 실제 호스트를 관측한다.
- r3 승인 예외는 r2의 정확한 두 ledger 행에만 적용한다. 횟수와 중단 이력을 지우지
  않는다. 이후 중단이나 탐침 밖 MCP 공개에는 재개 예외가 적용되지 않는다.
- Codex 설치 연결을 없애고 명시적 native exe 하나로 정리했다. 공개 수단이 있어도
  실제 경로가 없으면 실행하지 않는다. 새 경로 탐색·환경 fallback·설치를 추가하지 않았다.

## gate 출력

독립 스파이크라 루트 gate는 대상이 아니다. 마지막 검증은 실제 에이전트 없이
지시서의 build/test와 추가 검사만 돌렸다. Rust 1.98.1 MSVC를 확인한 뒤
`spikes/agent-isolation`에서 실행했다. fmt --check는 출력 없이 exit 0이다.

```text
   Compiling agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.80s
   Compiling agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running unittests src\main.rs (../../target/agent-isolation\debug\deps\agent_isolation-346a590f7fa72f43.exe)

running 7 tests
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::console_host_requires_verified_live_console_parent_and_single_host ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test probe::tests::discovery_rejection_and_initialized_order ... ok
test tests::r3_resume_is_limited_to_the_exact_historical_stop ... ok
test tests::oversized_input_is_bounded ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\bin\console_fixture.rs (../../target/agent-isolation\debug\deps\console_fixture-5e9ca435925e9c04.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\safety.rs (../../target/agent-isolation\debug\deps\safety-9a71acd755a68703.exe)

running 6 tests
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::console_host_requires_verified_live_console_parent_and_single_host ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test exact_identity_observation_and_unexpected_process_termination ... ok
test console_host_three_conditions_and_job_shutdown ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s

    Checking agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
Evidence PASS: Claude 2/3, r2 corrected to inconclusive, r3 one expected console host then safety stop, no third attempt, own jobs empty; Codex 0/3 requires explicit CLI path
PowerShell syntax and ASCII PASS
Link creation search PASS: 0 matches
Scope, LF, Python syntax and private-path checks PASS: 22 files
Pinned archives, Claude adapter/CLI and Codex entry hashes PASS: 5 unchanged artifacts; no new downloads
Owned run finished; append-only ledger matches evidence, no lease, no third attempt
```

policy 시험 4개는 두 harness에서 실행되므로 13회, 고유 시험 9개다.
초기 검증에는 safety.rs의 inner attribute 위치 오류와 시험 helper의 dead_code 경고가
있었고 실제 에이전트 실행 전에 고쳤다. 현재 Rust 검사 실패는 없다.
남은 실패는 실제 격리 관측·대조 미완료다. 그 때문에 전체 gate=FAIL이다.

## 접점

제품 접점 변경·제안 없음. 상대 작업이 참고할 자료는 README, 판정 JSON과 이번 보고서다.
검증 완료된 실행 수단으로 가져갈 결과는 아직 없다.

## 지시서와 다른 점, 남은 것

안전 중단으로 control-fake는 실행하지 않았다. strict-fake도 세션에 도달하지 않아
양성·음성 대조가 없고 r2/r3 어느 것도 격리 효과를 확인하지 못했다. Codex는 명시적
CLI 경로가 없어 미실행이다. 지시서의 안전 조건에 따라 여기서 멈춘다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경은 없다. 기존 serde_json 1.0.154만 사용한다.
외부 코드를 옮기지 않았고 Zed 코드를 열거나 의존하지 않았다. Job 코드는 r2의
T003 기반 구현을 확장했다. 공개 어댑터 소스는 실행 계약 확인에만 사용했다.
Claude/Codex 어댑터 저장소는 Apache-2.0이며 승인된 Claude release 실행 산출물의
T003 레지스트리 표기는 proprietary다. 새 binary/package 다운로드는 0이다.

| 재사용 산출물 | 공식 출처 / SHA-256 |
|---|---|
| claude-agent-acp 0.107.2 Windows x64 archive | [공식 release](https://github.com/agentclientprotocol/claude-agent-acp/releases/download/v0.107.2/claude-agent-acp-windows-x64.zip) / `78fb051249c8484270341f99ce8744008f776b0627b46f7cbfe37cba95a532f3` |
| codex-acp 2.6.0 archive | [공식 npm](https://registry.npmjs.org/@agentclientprotocol/codex-acp/-/codex-acp-2.6.0.tgz) / `8d754b69e58ec0b3820039cefe0987cb059b2ef439d20415a5e875056abaebe3` |

위 둘과 Claude 어댑터·CLI 사본, Codex entry는 실행 후에도 해시가 같다.
기존 Node와 Codex CLI의 설치 위치를 찾아가 재검사하지 않았다. 저장된 과거 Node 해시를
이번 실행 검증으로 세지 않는다. 실제 설치 경로를 보고서와 커밋에 적지 않았다.

## "연동 미검증"으로 둔 가정

strictMcpConfig와 CODEX_HOME의 사용자 MCP 격리 효과, CODEX_PATH 실행 경로,
전용 설정에서의 인증은 모두 미검증이다. 제품에 반영하지 않았으며 hilbench 관련
새 가정은 없다. 후속 제품 작업이 후보에 기대려면 ST-7에 따른 미검증 상태를 유지해야 한다.

## 매니저에게 요청

Codex를 진행하려면 **사용자 확인 필요: T003과 같은 기존 native CLI의 명시적 위치**다.
그 위치는 로컬 계획에만 주고 보고서·커밋에는 넣지 않아야 한다. 이번에 경로를
찾거나 설치해서 채우지 않았다. 지원 수단은 CODEX_PATH이며 링크를 요구하지 않는다.

Claude는 누적 2/3이지만 이번 안전 중단으로 남은 1회도 사용하지 않는다. 현재 증거로
미지 프로세스를 식별하거나 격리 성공·실패로 판정할 수 없다. 다음 단계는 이 안전
중단 결과에 대한 결정이 필요하다. 추가 실행·허용 목록 확장은 수행하지 않았다.

## 사용자 지시

> [dev-a] T050 r3: D:\hbstudio-wt\coord\tasks\T050-agent-isolation\fix-r3.md를 읽고 수행
