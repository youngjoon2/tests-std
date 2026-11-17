# T050 r2 리뷰
- task: T050-agent-isolation | round: 2 | reviewed_commit: 329193d4cf1a8495c3c3ef29e545ffebb41db33b
- main_at_review: 해당 없음(병합하지 않는 스파이크) | merge_tree: 해당 없음(병합하지 않는 스파이크)
- gate_on_merge: 해당 없음(지시서 "보고"의 검증 명령은 통과) | verdict: 판단 불가
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

판정을 "판단 불가"로 둔 이유: 보고는 막힘이다. 실제 에이전트를 띄운 한 번의 실행은 안전 조건대로 멈췄고, 그 실행에서 판정할 결과가 나오지 않았다. 다음 회차는 실제 에이전트를 다시 띄우는 일이라 사용자의 결정이 필요하다(매니저 요청). 주요 이상의 결함은 없다. 경미 하나(F1)는 다음 회차 전에 다뤄야 한다.

이 리뷰에서 실제 에이전트, 어댑터, 스파이크의 실행 명령(`agent-isolation.exe run …`)은 띄우지 않았다. 사용자의 설정, 설치, 로그인 정보도 열지 않았다.

## 수행한 검증

### 지시서의 검증 명령

- review worktree를 329193d에 detached로 두고, `D:\hbstudio\ops\env.ps1`(Rust 1.98.1 MSVC 확인) 뒤 `spikes\agent-isolation`에서 돌렸다. PowerShell 도구 직접, High, 백업·복원 권한 Disabled.
  - `cargo build --locked`: 통과.
  - `cargo test --locked`: 단위 5개, 통합(`tests\safety.rs`) 4개, 모두 ok.
  - 이 시험은 스파이크 자신의 탐침만 띄운다(실제 에이전트 없음). 끝난 뒤 `agent-isolation` 프로세스는 0개, `git status`는 비어 있다.
- 바뀐 경로 17개는 모두 `spikes/agent-isolation/` 안이다. 보호 경로 셋(`Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`)은 `fix-r2.md`가 허용했다.
  - `.cargo/config.toml`은 두 줄(산출물 자리)뿐이다.
  - 스파이크의 일반 의존은 `serde_json =1.0.154` 하나다.

### 질문 1: 안전 조건

코드(`src/policy.rs`, `src/main.rs`, `src/job.rs`, `src/probe.rs`)와 커밋된 증거를 읽었다.

| 조건 | 확인 |
|---|---|
| 프롬프트 0 | 보낼 수 있는 요청은 `initialize`와 `session/new` 둘뿐이다(`policy.rs:151-165`, 일반 요청 API 없음). 이번 실행은 `initialize` 하나만 보냈다(`events.jsonl` seq 3). `summary.json`의 `prompts_sent: 0` |
| 인증 0 | `authenticate`를 만드는 코드가 없다. `authentication_requests_sent: 0` |
| 도구 호출 0 | 클라이언트가 `tools/call`을 보내는 코드가 없다. 탐침은 자기 도구 하나만 받는다(`probe.rs`). `mcp_tool_calls_sent: 0` |
| 권한 요청 거절 | `session/request_permission`에는 `cancelled`로 답하고(`policy.rs:169`), 그 밖의 에이전트 요청은 `-32601`로 거절한다(`main.rs:446-454`). 이번에 받은 요청 0 |
| 자기 Job만 끝냄 | `KILL_ON_JOB_CLOSE`, breakaway 없음, `TerminateJobObject`(자기 handle). 이름으로 찾아 끝내는 코드가 없다. 끝난 뒤 Job 구성원 0(seq 6) |
| 다시 시도하지 않음 | `claude-attempts.jsonl`에 `stop_agent: true`. 실행은 1회 |
| 이름을 남기지 않음 | 증거에는 예상 밖 프로세스의 개수(1)와 사유만 있다. 경로, 이름, 인자가 없다 |
| 창 없음 | 자식은 `CREATE_NO_WINDOW | CREATE_SUSPENDED`로 만든다(`job.rs:192`). 관측기는 Windows 서브시스템이다 |
| 사용자 환경 정보 없음 | 커밋된 17개 파일 전부를 검색했다. 사용자 이름, `Users\`, `AppData`, 메일 꼴, 사용자 프로필의 설정 폴더 이름, 이 PC의 사용자 MCP 서버 이름이 모두 0건이다. 걸린 것은 `mcp__` 접두사를 다루는 코드 한 줄과 시험용 가짜 이름 한 줄뿐이다 |

- 스레드를 되살리려고 시스템 전체의 스레드 스냅샷(`CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD)`)을 쓴다. 읽는 것은 자기 자식의 스레드 ID뿐이고, 창이나 다른 프로세스의 상태를 읽는 것이 아니다. T003과 같은 방식이다.
- Job 구성원의 경로와 명령줄은 자기 Job의 PID에만 읽고, 메모리에서만 비교한다.

### 질문 2: 예상 밖 프로세스는 무엇이었나

**실험**(실제 에이전트 없음, 창 없음). 커밋하지 않는 Python 스크립트로 시스템 콘솔 프로그램 `findstr.exe`를 자기 Job에 넣고 띄웠다. 입력 파이프를 열어 둔 채 기다리게 했다. 1.5초 뒤 Job 구성원의 실행 파일 이름(시스템 폴더 여부)과 부모 PID를 읽었다. 그다음 Job을 끝냈다. 남은 `findstr` 0개.

| 생성 플래그 | Job 구성원 |
|---|---|
| `CREATE_NO_WINDOW | CREATE_SUSPENDED`(스파이크와 같다) | 2개: `findstr.exe`(System32)와 `conhost.exe`(System32, 부모 = `findstr.exe`) |
| `DETACHED_PROCESS | CREATE_SUSPENDED` | 1개: `findstr.exe`만 |

- 콘솔 프로그램을 창 없는 새 콘솔로 띄우면, 시스템의 콘솔 호스트가 그 프로그램의 자식으로 같은 Job에 생긴다. 콘솔이 없게 띄우면 생기지 않는다. 이 PC(Windows 11 Pro 26200)에서의 관측이다.
- T003이 받은 어댑터 사본 `claude-agent-acp.exe`와 CLI 사본 `claude.exe`의 PE 헤더를 읽었다(실행하지 않음). 둘 다 서브시스템 3(콘솔)이다.

**판단.** 그 예상 밖 프로세스는 어댑터의 콘솔 호스트(`conhost.exe`)였을 가능성이 크다.
- 같은 플래그로 콘솔 프로그램을 띄우면 같은 일이 생긴다(위 실험).
- 순서와 시각: 증거에서 어댑터를 예상 프로세스로 확인한 사건(seq 4, 410ms) 6ms 뒤에 중단했다(seq 5, 416ms). 어댑터가 아무 ACP 응답도 보내기 전이다. 콘솔 호스트는 프로세스가 시작될 때 만들어진다. 어댑터가 자기 런타임을 띄워 다른 프로그램을 실행하기에는 짧은 시간이다.
- 사용자의 MCP 서버를 띄우는 것은 Claude CLI다. 이번 실행에서 CLI는 Job에 나타나지 않았다(`expected_process_counts`에 어댑터만 있음). `session/new`도 보내지 않았다.
- 보고서의 설계 결정과도 맞는다. 스파이크의 오프라인 시험에서 탐침(스파이크 자신의 실행 파일)이 콘솔 서브시스템일 때 예상 밖 프로세스가 생겼고, Windows 서브시스템으로 바꾸자 사라졌다.

**가를 수 있는 범위.**
- 실제 에이전트 없이 할 수 있는 것은 위 실험까지다. 같은 조건에서 콘솔 호스트가 생긴다는 사실을 보였다.
- 이번 실행의 그 한 개가 정말 콘솔 호스트였는지는 기록이 없어(안전 조건대로 이름을 남기지 않음) 확정할 수 없다. 확정하려면 어댑터를 다시 띄워야 한다. 다만 그때도 이름을 기록하지 않고 아래 질문 4의 규칙으로 판정할 수 있다.

### 질문 3: 판정 칸

- 지시서의 "그 밖의 제약"에는 두 문장이 있다. 하나는 예상 밖 프로세스가 생기면 "보인다"로 보고 닫고 "물려받음(실패)"로 적으라는 것이다. 다른 하나는 판단이 애매하면 닫고 "판단 불가"로 적으라는 것이다.
- 개발자는 앞의 문장을 그대로 따랐고, 보고서에 "독립적인 식별을 했다는 뜻은 아니다"와 "strict 옵션의 효과에 대한 실측 결론은 없다"를 함께 적었다.
- 증거로 보면 이 칸은 **"판단 불가"가 맞다.**
  - 예상 밖 프로세스의 정체를 모른다(위 판단으로는 사용자 서버가 아닐 가능성이 크다).
  - 시험하려던 수단(strict 옵션)이 `session/new`로 전달되기 전이다.
  - "물려받음(실패)"는 A4·T046이 "strict 수단이 실패했다"로 읽을 수 있다.
- 안전 동작(닫기, 다시 시도하지 않기)은 맞았다. 지시서의 두 문장이 부딪치는 자리라 "지시서의 문제" 1에 적는다.

### 질문 4: 다음 회차의 예상 목록

안전 조건을 약하게 하지 않으면서 콘솔 호스트만 받아들이는 규칙으로 다음을 권한다(판단의 재료다. 정하는 것은 매니저와 사용자다).
- **경로**: 실행 파일이 시스템 폴더의 `conhost.exe`와 정확히 같다. 시스템 폴더는 환경 변수가 아니라 API(`GetSystemDirectoryW`)로 얻는다. 이름만 같은 다른 경로는 예상 밖이다.
- **부모**: 그 프로세스의 부모가 같은 Job 안에서 이미 예상으로 확인된 콘솔 프로그램(어댑터, CLI, node)이다. 부모는 자기 Job 구성원의 handle로만 읽는다(위 실험은 `NtQueryInformationProcess`의 기본 정보로 읽었다).
- **개수**: 예상 부모 하나에 하나까지다.
- **기록**: "콘솔 호스트 N개(예상)"처럼 시스템 실행 파일의 이름만 적는다. 사용자 환경 정보가 아니다.
- **그 밖**: 지금처럼 개수만 적고 닫는다. 예상 밖 프로세스의 콘솔 호스트는 부모가 예상이 아니므로 그것도 예상 밖이다.
- **판정 칸**: 예상 밖 프로세스로 닫은 칸은 정체를 모르는 한 "판단 불가"로 적는다(질문 3). "물려받음(실패)"는 에이전트가 ACP로 탐침 밖의 MCP 서버나 도구를 알린 경우처럼, 사용자 서버라는 근거가 있을 때로 좁힌다.
- **콘솔이 없게 띄우는 방법(`DETACHED_PROCESS`)**: 어댑터 자신의 콘솔 호스트는 없앨 수 있다. 그러나 어댑터가 CLI를, CLI가 다른 것을 창 없이 띄우면 그 아래에 다시 생길 수 있다. 그래서 위 규칙이 따로 필요하다고 본다. 확인하지 않은 해석이다.

### 그 밖에 읽은 것

- **Codex**: 준비 단계에서 "T003의 Codex 패키지 연결이 없음"으로 멈췄다(어댑터 실행 0회). 내려받기, PATH 탐색, 설치는 없었다.
- **보고서의 요청**: 사용자의 기존 Codex 패키지 경로를 주면 "target 아래 junction을 쓰는 기존 승인 방식"으로 다시 쓰겠다고 한다. 그 junction은 T003 리뷰 F1이 위험으로 지적해 T003 r2에서 없앤 것이다(F1).
- **ST-7의 후보 값**: 자식 환경 `CLAUDE_CODE_EXECUTABLE`, `DISABLE_AUTOUPDATER=1`, `DISABLE_UPDATES=1`. 보고서에 출처(어댑터 v0.107.2 소스, Claude 환경 변수 문서)가 있다. 실행 뒤 사본의 해시가 같았다는 기록이 있다.
- **증거 검사기**(`evidence.py`)와 보고서의 "Evidence PASS" 줄은 커밋된 증거의 횟수·사유·잔류 0과 맞는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 표 | 확인됨(형식) | 칸 셋. 첫 칸의 판정 글자는 질문 3 |
| 2 근거의 꼴 | 확인됨 | 프로세스 수(예상 1, 예상 밖 1), 탐침 요청 0, ACP 수신 0, 쓴 고정 값과 출처 |
| 3 양성 대조 | 확인 못 함 | 세션 전에 멈춰 탐침이 뜨지 않았다(보고서가 그렇게 적음) |
| 4 음성 대조 | 확인 못 함 | 같은 이유. 가짜 사용자 서버 실행은 하지 않았다 |
| 5 안전 조건의 기록 | 확인됨 | 위 질문 1의 표 |
| 6 A4에 넘길 것 | 해당 없음 | "물려받지 않음 확인"인 수단이 없다. 보고서도 그렇게 적었다 |
| 7 연동 미검증 | 확인됨 | 관리형 정책, 다른 판·설치, Copilot, strict와 CODEX_HOME의 효과 |
| 8 범위와 사용자 환경 정보 | 확인됨 | 위 검색 |

## 결함

F1 [경미] `spikes/agent-isolation/prepare.ps1:30-40`. 어긴 요구: T003 리뷰 F1의 취지와 지시서 "사용자의 설정 … 을 고치지 않는다", "에이전트의 설치를 바꾸지 않는다". 지금 어긴 것은 아니고 위험을 남긴다. 보드의 메모("준비 단계가 그런 junction을 만들지 않게 한다(T003 리뷰 F1)")와 같은 자리다.
   실패 방식:
   - Codex 준비에서 `-CodexPackage <경로>`를 주면, `New-Item -ItemType Junction`이 자기 worktree의 `target\T003-local-artifacts\downloads\codex\package\node_modules\@openai\codex`를 그 경로로 잇는다.
   - 그 경로는 보고서가 요청한 "T003이 쓴 기존 Codex CLI 패키지", 곧 사용자 프로필 아래 설치다.
   - 그 뒤 누군가 `target\`을 링크를 따라가는 도구로 재귀 삭제하면 사용자의 Codex 설치가 지워질 수 있다.
   - 이번 회차에는 경로가 주어지지 않아 junction이 만들어지지 않았다. 보고서의 요청대로 다음 회차에 경로를 주면 만들어진다.

## 이전 결함의 상태

없음. r1은 리뷰 없이 막힘으로 끝났다. `fix-r2.md`의 결정 1~4는 반영됐다. 보호 경로 셋, `.cargo` 설정은 산출물 자리뿐, 루트 매니페스트·lock은 그대로, 예상 목록과 판단 규칙을 실행 전에 기록.

## 지시서의 문제

1. **판정 칸의 두 규칙이 부딪친다**(질문 3).
   - "예상 밖 프로세스 = 보인다 → 물려받음(실패)"와 "애매하면 판단 불가"다.
   - 예상 밖 프로세스의 정체를 기록하지 않게 한 것은 맞다. 그러나 그러면 그 프로세스가 사용자 서버인지 가를 수 없으므로, 앞 규칙의 결과 글자가 근거보다 강하다.
   - 안전 동작(닫고 다시 시도하지 않음)과 판정 글자를 나누는 것이 맞다고 본다.
2. **예상 목록에 OS의 콘솔 호스트가 없었다.** 지시서는 예상 실행 파일을 "어댑터, 에이전트 CLI, `node.exe`, 탐침 서버"로 적었다. 콘솔 프로그램을 창 없이 띄우면 같은 Job에 시스템의 콘솔 호스트가 생긴다(질문 2의 실험). 그래서 이 규칙으로는 어떤 콘솔 어댑터도 첫 프로세스에서 멈춘다.
3. **"T003과 같은 방식"의 범위.** 지시서는 기존 CLI를 "T003과 같은 방식으로 쓴다"고 했다. T003의 방식에는 사용자 설치를 가리키는 junction이 있었고, 그것은 T003 리뷰 F1로 없앴다. 다음 회차의 지시는 그 junction을 쓰지 않는다는 것을 적어야 F1이 되풀이되지 않는다.

## 확인하지 못한 것과 이유

- 이번 실행의 예상 밖 프로세스의 정체: 안전 조건대로 기록이 없고, 확정하려면 실제 어댑터를 다시 띄워야 한다(리뷰에서는 하지 않음).
- strict 옵션과 CODEX_HOME의 격리 효과: 둘 다 실행되지 않았다.
- 다른 Windows 판에서 콘솔 호스트가 같은 Job에 같은 부모로 생기는지: 이 PC의 관측 하나다.
- 에이전트 CLI가 사용자 프로필에 쓰는 것: 이번 실행은 CLI가 뜨기 전에 멈췄다.

## gate 출력

해당 없음(병합하지 않는 스파이크). 지시서 "보고"의 검증 명령을 review worktree의 `spikes\agent-isolation`에서 PowerShell 도구로 직접 돌렸다:

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
   Compiling agent-isolation v0.1.0 (D:\hbstudio-wt\review\spikes\agent-isolation)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.27s
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test probe::tests::discovery_rejection_and_initialized_order ... ok
test tests::oversized_input_is_bounded ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test exact_identity_observation_and_unexpected_process_termination ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s
```
