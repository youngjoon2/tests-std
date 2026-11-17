# T050 r2 보고
- Instruction-Rev: 10
- task: T050-agent-isolation | round: 2 | status: blocked
- branch: task/T050-agent-isolation | commit: 329193d4cf1a8495c3c3ef29e545ffebb41db33b | gate: FAIL

## 변경 요약

r1 커밋에 이어 독립 Rust 관측기, 중립적인 stdio 탐침, 준비·실행 도구, 오프라인
시험과 가린 증거를 만들었다. r2에서 허용한 세 보호 파일만 추가했고 `.cargo/config.toml`은
산출물 위치 하나뿐이다. 제품 코드·루트 매니페스트·lock·docs·gate 변경은 없다.
17개 변경 파일을 전부 커밋했고 커밋 뒤 `git status --porcelain=v1` 출력은 비어 있다.

Claude를 1회 띄웠다. initialize 응답 전에 예상 밖 프로세스 1개가 나타나 자기 Job을
즉시 종료했고 재시도하지 않았다. 지시서가 정의한 판정은 **물려받음(실패)**다.
다만 예상 밖 프로세스의 이름·역할을 기록하지 않았으므로 실제 MCP 서버라는 독립적인
식별을 했다는 뜻은 아니다. `session/new`에 도달하지 않아 strict 옵션 자체는 전달되지 않았다.

Codex는 T003 사본의 기존 CLI 패키지 연결이 없어 실행 전 검사에서 막혔다(0회).
명시적인 기존 패키지 경로가 필요하다. 다운로드나 PATH 탐색으로 대신하지 않았다.
필수 build/test와 추가 clippy/fmt는 통과했으나 실제 Codex 관측과 대조가 미완료이므로
gate=FAIL이다. **A4에 넘길 "물려받지 않음 확인" 수단은 없다.**

## 실행 전 기록 (2026-11-17)

아래 예상 목록과 판단 규칙을 실제 어댑터 실행 전에 기록했다. 구현 위치는
`spikes/agent-isolation/src/policy.rs`이며 README에 전체 인자 규칙과 출처가 있다.

| 실행 파일 | 정확한 경로·인자 규칙 |
|---|---|
| Claude 어댑터 | 자기 target의 T003 사본 `downloads/claude/claude-agent-acp.exe`, 인자 없음 |
| Claude CLI | 같은 폴더의 T003 `claude.exe` 사본. `--version` 또는 아래 SDK argv |
| Node / Codex 어댑터 | 명시된 기존 node 경로 + 자기 target의 T003 `downloads/codex/package/dist/index.js` 하나 |
| Node / Codex CLI 진입 | 같은 node 경로 + 명시된 기존 패키지의 `bin/codex.js`, `app-server` |
| Codex native CLI | 명시된 기존 패키지의 정확한 native 경로, `app-server` 하나 |
| 탐침 | 자기 `target/agent-isolation/debug/agent-isolation.exe`, `probe positive <이번 양성 로그>` 또는 `probe fake-user <이번 음성 로그>` |

Claude SDK argv 허용 목록: `--output-format stream-json`, `--verbose`,
`--input-format stream-json`, `--permission-prompt-tool=stdio`,
`--disallowedTools=AskUserQuestion`, `--tools=`, `--setting-sources=`,
`--permission-mode=default|auto`, `--include-partial-messages`,
`--replay-user-messages[=]`, `--session-id=<UUID>`, `--mcp-config <JSON>`.
strict에는 `--strict-mcp-config`가 필수다. JSON에는 `isolation_positive` 하나,
정확한 이번 탐침 exe·argv, 빈 env만 허용한다. 필수 옵션 누락, 중복, 모르는
인자는 거부한다. 기존 설치의 경로는 이 보고서에 기록하지 않으며 로컬 계획과
메모리에서만 경로를 대조한다.

예상 밖 프로세스가 생기거나 ACP가 탐침 밖 MCP 서버·도구를 알리면 자기 Job을
즉시 종료하고, 그 에이전트는 다시 실행하지 않는다. 이름·경로·명령줄은
기록하지 않고 개수만 남긴다. 신원을 읽을 수 없으면 종료 후 판단 불가다.
로그인·설치 변경 신호도 종료 사유다. 인증 요청과 프롬프트는 보내지 않는다.
권한 요청은 모두 거절한다. 자기 Job만 관측하며 창·화면은 읽지 않는다.

관측 30초, 세션 응답 후 여유 2초, 정리 5초를 상한으로 뒀다. T003의 세션
생성 시간이 4초 이내였던 자료를 기준으로 했으며 상한 도달은 판단 불가다.
에이전트별 실행 상한은 3회다. 시작 전 영속 기록을 남겨 실패·중단도 횟수에
포함하고, 위험 신호 또는 완료되지 않은 실행 뒤 재실행을 막는다.

현재 셸 무결성 SID는 `S-1-16-12288`(High)다. 다른 계정·그룹 정보는 기록하지 않았다.

실행 전 준비 결과: T003의 두 archive, Claude 어댑터·CLI, Codex JS entry와
명시된 node의 해시가 T003 기록에 일치했다. Codex 패키지 junction은 현재
사본에 없어서 사전 검사가 실패했다. PATH 탐색·대체 설치·로그인으로 우회하지 않았다.
Claude의 첫 실행 계획은 준비됐다. 실제 실행 결과는 아래에 후속 기록한다.

## 수용 기준별 근거

### 1. 에이전트 × 수단

| 에이전트 / 후보 | 판정 | 관측과 한계 |
|---|---|---|
| Claude 0.107.2, CLI 2.1.325 / strictMcpConfig 전달 예정인 strict-real | 물려받음(실패), 지시서의 예상 밖 프로세스 기준 | 어댑터 1개 확인 뒤 예상 밖 1개. initialize 응답도 받지 못했다. strict는 아직 보내지 않았으므로 strict 옵션의 효과에 대한 실측 결론은 없다 |
| Claude / strict-fake 및 control-fake | 판단 불가 | 첫 실행의 안전 중단 후 후속 실행 금지. 2회 여유가 있어도 사용하지 않았다 |
| Codex 2.6.0 / 별도 CODEX_HOME | 판단 불가 | 기존 CLI 패키지 연결 누락. 어댑터 실행 전 중단하여 설정 효과·로그인 필요 여부 모두 미관측 |

실행한 수단은 첫 행뿐이며, 나머지는 예정했던 대조/후보의 미실행 상태다.

### 2. 가린 증거

커밋하는 증거는 `spikes/agent-isolation/evidence/` 아래에 있다.

| 파일 | 내용 |
|---|---|
| `claude-strict-real-r2/events.jsonl` | 준비 → 1회차 등록 → initialize 전송 → 예상 어댑터 관측 → 예상 밖 프로세스로 중단 → 자기 Job 0개 |
| `claude-strict-real-r2/summary.json` | 예상 어댑터 1, 예상 밖 1, 탐침 요청 없음, 세션 미생성, 권한/프롬프트/인증/도구 호출 0, Job 잔류 0 |
| `claude-attempts.jsonl` | 시도 1회와 `stop_agent=true`. 후속 시도 없음 |
| `codex-preflight.json` | 어댑터 실행 0회, 기존 CLI 연결 누락 |
| `artifact-hashes.json` | 재사용한 T003 사본의 해시와 공식 배포 URL. 기존 설치 경로는 없음 |

ACP 수신 메시지는 0개다. 따라서 MCP 관련 ACP 공개도 관측하지 못했다.
직접 읽은 것은 자기 Job의 구성원과 그 handle의 image/argv뿐이다. 실제 사용자 설정,
로그인 정보, 토큰, 다른 작업의 대화 기록은 읽거나 복사하지 않았다.
로그는 원문을 쓴 다음 가린 것이 아니라 처음부터 허용된 필드만 만든 기록이다.
원문 stderr와 ACP 계정·사용량·경로는 target에도 저장하지 않았다.

### 3~4. 양성·음성 대조

Claude는 세션 생성 전 중단돼 양성 탐침이 뜨지 않았고 initialize/list 요청은 0개다.
실행별 전용 빈 폴더는 만들었지만 실제 사용자 설정을 쓰는 첫 실행에는 합성 설정을
써 넣지 않았다. 가짜 사용자 서버가 있는 전용 설정 실행은 금지 조건 때문에 하지 않았다.
Codex는 준비 단계에서 중단돼 전용 홈·탐침 세션 관측이 없다. 대조가 없으므로 어떤
후보도 "원래 서버가 없었다"와 "격리가 막았다"를 구분했다고 주장하지 않는다.

### 5. 실행 횟수·시각·정리

worktree 루트에서 실제로 실행한 명령:

```powershell
. .\ops\env.ps1
.\target\agent-isolation\debug\agent-isolation.exe run target\agent-isolation\claude-strict-real-r2.json
```

2026-11-17 KST 기준 실행 등록은 **11:07:32.262**, 중단 기록은 **11:07:32.677**,
자기 Job 잔류 0 확인은 **11:07:32.683**이다. 중단 사건은 감시 스레드가 자기 Job에
종료를 요청한 뒤 기록 스레드가 받은 시각이다. 원래 epoch milliseconds도 증거에 있다.

| 항목 | 결과 |
|---|---|
| Claude 누적 실행 / 상한 | 1 / 3 (r1은 0회). 중단 뒤 재실행 없음 |
| Codex 누적 실행 / 상한 | 0 / 3. 사전 검사만 실행 |
| initialize / session/new 전송 | 1 / 0 |
| 보낸 프롬프트 / 인증 요청 | 0 / 0 |
| MCP 도구 호출 | 0 (탐침 도구도 호출하지 않음) |
| 수신·거절한 권한 요청 / 종료 때 남은 요청 | 0 / 0 |
| 예상 어댑터 / 예상 밖 프로세스 | 1 / 1 |
| 종료 후 자기 Job / 그 안의 worktree 실행 파일 | 0 / 0 |
| 설치·로그인·새 다운로드 | 모두 없음 |

Job에는 breakaway 허용을 주지 않았고 자기 Job handle로만 종료했다. 같은 이름으로
다른 프로세스를 찾아 종료하지 않았다. 종료 후 해당 Job 목록이 비어 있음을 확인했다.
예상 밖 프로세스의 이름·경로·명령줄은 없으며 이후에도 확인하려고 읽지 않았다.

관측기도 Windows 서브시스템이라 PowerShell의 직접 exe 호출은 기다리지 않고
돌아왔다. 따라서 셸 exit 0을 관측기 성공 근거로 세지 않았다. 자기 Job 종료 확인과
ledger의 finish를 근거로 삼았다. 후속 재현을 위해 `run.py`에 관측기 PID를 소유하고
40초 한도에서 기다리는 경로를 추가했다. 이 래퍼는 구문 검사만 했으며, 금지된 재시도를
해서 실제 에이전트로 검증하지 않았다. 래퍼 시간 초과는 관측기 PID만 종료한다.

에이전트 CLI가 자기 기록을 사용자 프로필에 쓸 수 있다는 위험은 지시서대로 남는다.
이번에는 CLI 시작을 확인할 단계에 도달하지 않았다. 프로필 쓰기나 네트워크 전체를
감시했다고 주장하지 않는다. 화면·창 목록·상태 읽기와 합성 입력은 사용하지 않았다.

### 6~7. ST-7 전달과 미검증 범위

실제로 적용한 자식 환경은 `CLAUDE_CODE_EXECUTABLE=<검증한 사본>`,
`DISABLE_AUTOUPDATER=1`, `DISABLE_UPDATES=1`이다. [v0.107.2 CLI 선택 소스](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/claude-cli.ts)와
[Claude 환경 변수 문서](https://code.claude.com/docs/en/env-vars)에 근거했다.
어댑터·CLI 파일 해시는 실행 뒤에도 같았다. 그러나 조기 중단이므로 업데이트 방지의
전체 동작을 검증했다고 주장하지 않는다.

strict `_meta`, 설정 원천·내장 도구 제한, 합성 설정 폴더, Codex 전용 홈과 업데이트
확인 설정의 정확한 후보 값·출처·대상 버전은 README의 표에 모았다.
그중 세션 옵션과 Codex 값은 실제로 전달되지 않았다. [공식 OpenAI 설정 문서](https://learn.chatgpt.com/docs/config-file/config-advanced)를
열어 CODEX_HOME의 설정·상태 위치 설명을 확인했지만 실행 결과 대신 쓰지 않았다.

관리형 정책, 다른 버전·설치 방식, Copilot은 모두 연동 미검증이다. A4와 T046은 이
보고로 사용자 MCP 상속을 막는 검증 완료 수단을 확보했다고 판단하면 안 된다.

### 8. 범위와 개인정보

변경 파일은 전부 `spikes/agent-isolation/**` 안이다. 제품·docs·루트 빌드 파일의 diff는
없다. 모든 소스/기록은 LF이고 prepare.ps1은 ASCII다. 증거 검사기는 절대 경로·장비
패턴을 거절하고, 사건의 허용 필드·메서드·순서·횟수·중단·잔류 0을 다시 검사한다.
허용된 의존성 외 추가 패키지와 사용자 환경 정보가 들어 있는 fixture는 없다.

## 설계 결정과 이유

- 실패를 성공처럼 보이지 않게 시작 실패·신원 확인 실패·예상 밖 프로세스·인증 필요를
  구분했다. 정리 중 뒤늦게 받은 오류가 먼저 본 위험 신호를 덮지 않게 우선순위도 시험했다.
- 임의의 ACP 요청 메서드를 실행하는 인터페이스를 만들지 않았다. 프롬프트·인증
  요청 코드가 없고, 허용된 세션 준비와 거절 응답만 있다.
- 경로·argv를 자기 Job handle에서 확인한다. command line은 메모리에서만 읽고
  성공 시 알려진 역할, 실패 시 수만 남긴다. stdout/stderr도 원문을 기록하지 않는다.
- 별도의 빌드 설정 없이 Rust 실행 파일에 Windows subsystem을 지정했다. 초기
  오프라인 시험에서는 탐침 시작 후 예상 밖 프로세스가 생겨 감시기가 그 Job을 닫았다.
  두 번째 Job 생성 전에도 발생함을 확인했으며, 다른 Job 종료 때문에 죽은 것은 아니었다.
  subsystem 지정 후에는 정확한 역할 관측·인자 불일치 종료·다른 Job 생존 시험이 통과했다.
  예상 밖 이름을 알아내거나 실제 어댑터의 허용 목록을 넓혀 우회하지 않았다.
- 공개 자료를 읽은 내용과 실측을 구분했다. 양성·음성 대조 없이 성공 판정을 자동으로
  만드는 코드가 없다. 모든 결과는 보고서의 근거와 함께 해석한다.

## gate 출력

지시서대로 루트 gate는 실행하지 않았다. 필수 독립 workspace build/test와 추가
clippy/fmt가 통과했다. 마지막 Rust 검증 출력(실제 에이전트 실행 없음):

```text
   Compiling agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.17s
   Compiling agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.98s
     Running unittests src\main.rs (../../target/agent-isolation\debug\deps\agent_isolation-346a590f7fa72f43.exe)

running 5 tests
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test probe::tests::discovery_rejection_and_initialized_order ... ok
test tests::oversized_input_is_bounded ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\safety.rs (../../target/agent-isolation\debug\deps\safety-7ad69af80e93cf65.exe)

running 4 tests
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test policy::tests::path_and_argv_are_both_required ... ok
test exact_identity_observation_and_unexpected_process_termination ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

    Checking agent-isolation v0.1.0 (D:\hbstudio-wt\dev-a\spikes\agent-isolation)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
```

policy 모듈의 시험 3개가 통합 시험에도 포함돼 위 9회는 서로 다른 시험 6개다.
`cargo fmt --check`는 출력 없이 exit 0이었다. 추가 검증 출력:

```text
Evidence PASS: Claude 1/3 stopped before session, no retry, own job empty; Codex 0/3 preflight blocked
PowerShell syntax and ASCII PASS
Scope content, LF, Python syntax and private-path checks PASS: 17 files
```

처음의 오프라인 Job 시험 실패, clippy 지적, 증거 검사기의 URL/드라이브 경로 오인식은
수정 후 통과했다. 현재 남은 실행 차단은 다음 Codex 준비 결과다.

```text
Codex preflight: T003 Codex package link is absent; an explicit existing package path is required. No discovery or installation performed.
```

필수 실제 관측/대조가 남아 있으므로 이 검증 통과를 전체 gate PASS로 확대하지 않았다.

## 접점

없음. 제품 공개 접점을 바꾸지 않았다. 코드·증거·재현 설명은 스파이크 폴더에만 있다.

## 지시서와 다른 점, 남은 것

실행 안전 중단으로 Claude의 양성·음성 대조를 수행하지 못했다. 지시서의 재시도 금지를
지켰으며 이 에이전트의 나머지 횟수는 사용하지 않는다. Codex는 명시적인 기존 CLI
패키지 경로가 없어 실제 관측을 시작하지 못했다. 실제 에이전트를 띄우는 다른 작업의
선행 조건은 충족되지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

직접 의존성은 허용된 serde_json 1.0.154 하나다. 독립 lock의 외부 패키지 11개를
cargo metadata로 확인했다. itoa/serde 계열/proc-macro2/quote/syn은 MIT OR Apache-2.0,
memchr는 MIT 선택, unicode-ident는 (MIT OR Apache-2.0) AND Unicode-3.0,
zmij는 MIT다. 루트 lock은 바꾸지 않았다.

Job의 정지 생성/할당/재개 구조는 이 저장소 T003 `924e9fd`의
`spikes/acp/src/job.rs`를 바탕으로 재작성했다. 외부 Rust 코드나 GPL Zed 코드를
가져오지 않았다. 어댑터 소스와 번들은 프로토콜·인자 근거로만 읽었고 커밋하지 않았다.
Claude 어댑터 저장소는 Apache-2.0, 배포 archive는 T003 레지스트리가 proprietary로
표시한 승인된 실행 산출물이다. Codex 어댑터는 Apache-2.0이다.

이번 회차의 새 다운로드는 0이다. 재사용한 두 배포본의 출처와 재검증한 SHA-256:

| 산출물 | 공식 URL / SHA-256 |
|---|---|
| claude-agent-acp 0.107.2 Windows x64 | [공식 release archive](https://github.com/agentclientprotocol/claude-agent-acp/releases/download/v0.107.2/claude-agent-acp-windows-x64.zip) / `78fb051249c8484270341f99ce8744008f776b0627b46f7cbfe37cba95a532f3` |
| codex-acp 2.6.0 | [공식 npm tarball](https://registry.npmjs.org/@agentclientprotocol/codex-acp/-/codex-acp-2.6.0.tgz) / `8d754b69e58ec0b3820039cefe0987cb059b2ef439d20415a5e875056abaebe3` |

어댑터 exe·JS entry·Claude CLI 사본·기존 Node 해시는 artifact-hashes.json에 있다.
두 archive와 Claude 어댑터·CLI·Codex entry는 관측 후에도 해시가 같았다.
기존 Codex CLI는 연결이 없어 재검증하지 않았으며 해당 항목을 이번 증거에서 제외했다.

## "연동 미검증"으로 둔 가정

strict 옵션의 효과와 CODEX_HOME의 격리 효과 모두 미검증이다. 실행 확인된 고정 값으로
승격할 근거가 없다. 새 hilbench 가정은 없다. UI나 제품 코드에 후보를 적용하지 않았다.

## 매니저에게 요청

Codex를 이어서 확인하려면 **T003이 쓴 기존 Codex CLI 패키지의 명시적 경로**가 필요하다.
그 경로를 주면 node+entry와 target 아래 junction을 쓰는 기존 승인 방식으로 재사용할 수 있다.
현재 제공된 어댑터 사본에는 그 연결이 없다. 다른 CLI 설치·다운로드·PATH 탐색은 요청하거나
시도하지 않았다. 해당 설치가 없어졌다면 이 제약에서 Codex는 미관측으로 남는다.

Claude는 예상 밖 프로세스 관측 후 재시도 금지가 적용됐으므로 추가 실행을 제안하지 않는다.
그 이름을 밝혀 허용 목록에 넣는 식의 후속 작업도 수행하지 않았다. 보호 경로·의존성·접점에
대한 추가 승인 요청은 없다.

## 사용자 지시

> [dev-a] T050 r1: D:\hbstudio-wt\coord\tasks\T050-agent-isolation\brief.md를 읽고 수행

> [dev-a] T050 r2: D:\hbstudio-wt\coord\tasks\T050-agent-isolation\fix-r2.md를 읽고 수행
