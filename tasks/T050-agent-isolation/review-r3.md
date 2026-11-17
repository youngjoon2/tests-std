# T050 r3 리뷰
- task: T050-agent-isolation | round: 3 | reviewed_commit: 675229a954d17c729679147ee61bcdbf435c4471
- main_at_review: 해당 없음(병합하지 않는 스파이크) | merge_tree: 해당 없음(병합하지 않는 스파이크)
- gate_on_merge: 해당 없음(지시서 "보고"의 검증 명령은 통과) | verdict: 판단 불가
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

판정을 "판단 불가"로 둔 이유: 보고는 다시 막힘이다. 안전 조건은 지켜졌고 결함은 없다. 다음 단계(남은 1회를 쓸지, 횟수를 늘릴지, 여기서 멈출지)는 실제 에이전트를 다시 띄우는 일이라 사용자의 결정이다.

이 리뷰에서 띄우지 않은 것과 열지 않은 것:
- 실제 에이전트, 어댑터, CLI, 스파이크의 `run` 명령은 띄우지 않았다.
- 사용자의 설정, 설치, 로그인 정보는 열지 않았다.

읽은 것:
- 공개 저장소의 어댑터 소스(claude-agent-acp v0.107.2, Apache-2.0)
- Claude Code 공식 문서
- 스파이크가 쓰는 어댑터 사본 안의 문자열. dev-a worktree의 `target\T003-local-artifacts\downloads\claude\claude-agent-acp.exe`(T003 사본, 스파이크의 보고서가 적은 파일)를 실행하지 않고 `grep`으로 읽었다. 아무것도 옮기지 않았다.

## 수행한 검증

### 지시서의 검증 명령

- 환경:
  - review worktree를 675229a에 detached로 두고 `spikes\agent-isolation`에서 돌렸다.
  - `D:\hbstudio\ops\env.ps1`(Rust 1.98.1 MSVC)를 먼저 실행했다.
  - PowerShell 도구에서 직접, High, 백업·복원 권한 Disabled.
- 결과:
  - `cargo build --locked`가 통과했다.
  - `cargo test --locked`는 단위 7개, fixture 0개, 통합 6개가 모두 ok였다.
- 통합 시험 `console_host_three_conditions_and_job_shutdown`은 스파이크의 무해한 `console_fixture.exe`만 띄운다(에이전트 없음). 끝난 뒤 `agent-isolation`·`console_fixture` 프로세스는 0개이고 `git status`는 비어 있다.
- r2에서 r3로 바뀐 파일 13개는 모두 `spikes/agent-isolation/` 안이다. 스파이크의 매니페스트, lock, `.cargo`는 이번에 바뀌지 않았다.

### 질문 1: 안전 조건과 `fix-r3.md`의 결정 2~5

| 조건 | 확인 |
|---|---|
| 결정 2 콘솔 호스트의 세 조건(코드) | `policy.rs`의 `ConsoleHosts`와 `job.rs`에 셋 다 있다. ① 경로가 `GetSystemDirectoryW`가 주는 `conhost.exe`와 정확히 같다(`same_path`). ② 부모가 예상 역할(어댑터, CLI, node, Codex CLI)이고 PE 헤더로 콘솔임을 확인한 PID다. 쥐고 있는 부모 handle로 `IsProcessInJob`을 다시 확인한다. ③ `hosted` 집합이 부모 하나에 호스트 하나까지만 받는다 |
| 결정 2(단위 시험) | 부모 기록 전, 콘솔이 아닌 부모, 탐침 부모, 다른 폴더의 같은 이름, 확인되지 않은 PID, 두 번째 호스트, 끝난 부모를 거절한다 |
| 결정 2(통합 시험) | 실제 OS 콘솔 호스트 하나를 받아들인다. 세 반례(다른 폴더, 예상 밖 부모, 두 번째 호스트)에서는 Job을 닫는다. 반례는 `#[cfg(test)]`인 `monitor_with_host_fault`로 관측에 끼워 넣는다 |
| 기록 | 증거에는 `"console-host": 1`(예상)만 있다. 이름, 경로, 인자는 없다 |
| 결정 3 판정 칸 | `assessments-r3.json`이 r2 칸을 `inconclusive`(정체 모를 프로세스, 세션 전)로 고쳐 적었다. 원래 관측은 그대로 남겼다. r3 칸도 `inconclusive`다. "물려받음"은 탐침 밖의 MCP 공개가 있을 때만 쓴다. `stronger_stop`의 우선순위도 이와 같다 |
| 결정 4 링크 없음 | 커밋된 22개 파일 전부에서 두 가지를 검색했고 둘 다 0건이다. 하나는 링크를 만드는 호출(`New-Item -ItemType Junction`, `mklink`, `CreateSymbolicLink`, `CreateHardLink`, `hard_link(`, `symlink_file(`)이고, 다른 하나는 사용자 경로·계정 문자열이다. `prepare.ps1`에서 `-CodexPackage`와 junction 분기가 없어졌다. Codex CLI는 이제 공개 소스의 `CODEX_PATH`(태그 v2.6.0의 파일 둘)로만 넘긴다. 실행 파일 경로가 주어지지 않아 Codex는 0회 실행됐다 |
| 결정 5 로그인 없음 | 인증 요청은 0이다. 새 전용 설정 폴더(`CLAUDE_CONFIG_DIR`)에 로그인하지 않았다 |
| 남은 1회 | `claude-attempts.jsonl`에는 덧붙이기만 했다. r2의 두 줄이 그대로 있고, 그 뒤에 `fix-r3` 승인 한 줄과 2회차의 시작·끝(`stop_agent: true`)이 붙었다. 3회차는 없다 |
| 그 밖의 안전 조건 | initialize 1, session/new 0, 프롬프트·인증·도구 호출 0, 권한 요청 0, 자기 Job 종료 뒤 0. 이름이나 경로를 남긴 곳은 없다(위의 검색) |

### 질문 2: 두 번째 예상 밖 프로세스

**관측기의 정책.**
- `Policy::classify`는 실행 파일 경로와 인자 전체가 정해진 목록과 맞을 때만 역할을 준다. 그 밖은 모두 `None`, 곧 예상 밖이다.
- 그래서 "예상한 실행 파일인데 인자가 다름"과 "정체 모를 프로그램"이 똑같이 예상 밖 1로 세어진다. 증거로는 둘을 가를 수 없다.
- Claude CLI에 허용한 인자는 `--version` 하나와 정해진 SDK 인자 묶음뿐이다.

**판단: 가장 가능성이 큰 것은 Windows의 `reg.exe`다.** 어댑터가 ACP를 읽기 시작하기 전에 관리형 정책을 읽으려고 띄운 것으로 본다.

- **띄우는 코드.** 어댑터 사본에 묶인 SDK 코드의 관리형 설정 적재("MDM settings load")가 다음을 띄운다.
  - 실행 파일은 `` `${process.env.SYSTEMROOT || "C:\\Windows"}\\System32\\reg.exe` ``다.
  - 인자는 `["query", "HKLM\\SOFTWARE\\Policies\\ClaudeCode", "/v", "Settings"]`와, 같은 꼴의 `HKCU` 판이다.
  - 둘을 동시에(`Promise.all`), `execFile`로, `windowsHide: true`와 시간 상한 5초로 띄운다.
- **시점.** 어댑터 소스 `src/managed-policy.ts`가 `applyManagedPolicyEnv`를 모듈 최상위에서 `await`한다. 이 함수는 SDK의 `resolveSettings`를 부르고, 소스 주석은 그것이 Windows에서 `HKLM`/`HKCU`를 읽는다고 적는다. 진입점(`src/binary-entry.ts`)은 `index.js`를 불러오면서 ACP를 받기 시작한다. 그래서 이 조회는 어댑터가 initialize를 읽기 전에 일어난다.
- **증거와 맞는가.** 맞는다. 어댑터가 보인 뒤(133ms) 181ms 만에 멈췄다(314ms). initialize는 이미 보냈지만 응답이 없었다.
- **다음 후보.** 그 뒤에는 인증 상태 조회가 온다. 증거로 맞는지 가르지는 않았다.
  - `src/v1/acp-agent.ts`의 `initialize()`가 응답 전에 `void this.authStatus.probe();`를 기다리지 않고 부른다.
  - `src/auth-status-reporter.ts`가 `execFile`로 `claudeCliPath()`의 실행 파일(`CLAUDE_CODE_EXECUTABLE`, 곧 검증한 CLI 사본)을 `["auth", "status", "--json"]` 인자로 띄운다. 설정 덮어쓰기가 있으면 앞에 `--settings <JSON>`이 붙고, `windowsHide`는 없다.
  - 이 CLI는 예상 목록에 있는 실행 파일이지만, 인자가 허용 목록 밖이라 예상 밖으로 세어진다.
  - 멈춤은 첫 예상 밖 프로세스에서 일어나므로, r3는 여기까지 가지 않았을 것이다.
- **콘솔 호스트도 더 생길 수 있다.** 확인한 것: 이 PC에서 창 없는 콘솔 자식은 자기 `conhost.exe`를 얻는다(r2 리뷰의 실험). 추론한 것: `windowsHide`와 파이프로 띄운 `reg.exe`마다 콘솔 호스트가 하나씩 따른다. 그 부모는 `reg.exe`라 예상 역할이 아니고, 그래서 `reg.exe`를 예상에 넣더라도 그 호스트에서 다시 멈춘다.
- **CLI도 같은 조회를 한다.** CLI 사본(`claude.exe`)에도 같은 `System32\reg.exe`와 `HKLM\SOFTWARE\Policies\ClaudeCode` 문자열이 있다(실행하지 않고 개수만 셈). 인증 상태 조회 때와 세션 생성 때 CLI가 뜰 때마다 같은 조회를 할 것으로 보인다.

**실제 에이전트 없이 가를 수 있는가.** 대부분 가를 수 있다. 위의 판단은 공개 소스와, 내려받은 사본의 정적 문자열만으로 했다. 확정하지 못한 것은 둘이다.
- 묶인 코드에는 `cmd.exe`(12), `powershell`(13), `tasklist`(1) 문자열도 있다. 이것들이 언제 도는지는 따라가지 않았다. 다만 어댑터 소스의 `initialize()`와 생성자는 인증 상태 조회 말고 아무것도 띄우지 않는다.
- 증거에는 그 프로세스의 정체가 없다(안전 조건대로).

**돌려 막을 수단.** `--hide-claude-auth` 같은 어댑터 옵션으로는 이 조회들을 막을 수 없다. 그 옵션은 claude.ai 구독으로 비용이 나가는 세션을 거절하는 것이다(`src/hide-claude-auth.ts`). 관리형 정책 읽기는 설계상 사용자가 끌 수 없는 것으로 보인다.

**주의할 것.** `auth status`는 CLI가 로그인 정보를 읽어 계정 상태를 내는 명령이다. 어댑터는 그 결과(계정, 요금제)를 ACP로 보낸다. 지금 스파이크는 ACP 원문을 저장하지 않는다. 그 결과를 읽거나 남기지 않는 것은 앞으로도 같아야 한다.

### 질문 3: 정체를 가르는 기록 방식

제안된 방식은 셋으로 나눈다.
- 시스템 폴더의 실행 파일: 파일 이름을 남긴다.
- 예상한 실행 파일: "인자 불일치"와 역할을 남긴다.
- 그 밖: 개수만 남긴다.

이 방식은 안전 조건을 약하게 하지 않는다고 본다. 이번 경우라면 `reg.exe`와 "CLI, 인자 불일치"로 남았을 것이다.

**약하게 하지 않는 이유.**
- 닫는 동작은 그대로다. 바뀌는 것은 닫은 뒤 남기는 글자뿐이다.
- 시스템 폴더의 실행 파일 이름은 Windows의 이름이고, 사용자 환경 정보가 아니다. 시스템 폴더는 `GetSystemDirectoryW`로, 필요하면 `GetWindowsDirectoryW`로 얻는다. 환경 변수로 정하지 않는다.
- "인자 불일치"는 역할만 남기고 인자를 남기지 않는다. 인자에는 `--settings <JSON>`이나 사용자 경로가 들어갈 수 있으므로 인자는 남기면 안 된다.
- 그 밖(사용자 폴더의 실행 파일 등)은 지금처럼 개수만 남긴다.

**지킬 것.**
- 시스템 폴더 판정은 그 폴더의 직접 자식만 받는다. 접두사 비교로 하위 폴더나 비슷한 이름을 받아들이지 않는다.
- 기록 방식을 넓히는 것이 "시스템 폴더면 멈추지 않음"으로 이어지면 안 된다. Windows에서 MCP 서버는 흔히 `cmd.exe /c …`로 뜬다. 그래서 System32의 실행 파일도 사용자 서버의 입구가 될 수 있다. 예상으로 받아들이는 것은 경로와 인자가 정확히 맞는 것뿐이어야 한다.
- 부모의 역할(어느 예상 프로세스가 띄웠는지)을 함께 남기면 더 잘 가를 수 있다. 이것도 역할 이름만 남긴다.
- 이 방식으로도 시스템 폴더 밖의 도우미(예: 사용자가 설치한 도구)는 개수만 남는다. 그런 도우미의 정체는 여전히 가를 수 없다.

### 질문 4: 계속할 가치와 방법(사용자에게 여쭐 때의 재료)

**지금까지 안 것.**
- 두 번 모두 세션을 열기 전에 멈췄다.
- 매번 어댑터의 정상 동작이 하나씩 드러났다. r2는 콘솔 호스트였다. r3는 정적 근거로 보아 관리형 정책 조회(`reg.exe`)다.
- 격리 수단(`strictMcpConfig`)은 아직 한 번도 전달되지 않았다.

**세션 생성까지 남은 정상 프로세스.** 정적으로 아는 것과 모르는 것으로 나뉜다.
- 정적으로 아는 것(위 질문 2):
  - 어댑터의 `reg.exe` 둘과 각자의 콘솔 호스트
  - CLI의 `auth status --json`. 그 안에서도 `reg.exe` 둘과 각자의 호스트
  - 세션을 만들 때 SDK가 띄우는 CLI. 그 안에서도 `reg.exe` 둘과 각자의 호스트
- 모르는 것: 세션을 시작할 때 CLI가 무엇을 더 띄우는지. CLI는 공개 소스가 아니다. T003 보고 7절 6은 사용자 MCP 서버 말고도 "보조 프로세스"를 관측했다.
- 따라서 예상 목록을 정적으로 다 채울 수 없다. 새 도우미가 나올 때마다 1회가 든다. 시스템 폴더 밖의 도우미라면 질문 3의 방식으로도 정체가 남지 않는다.

**새로 안 걸림돌**(지시서의 문제 1).
- r3의 대조 설계는 새 빈 `CLAUDE_CONFIG_DIR`에 가짜 사용자 서버를 적는 것이다.
- 공식 문서는 전용 폴더가 자기 로그인을 따로 가진다고 적는다(Authentication의 "Log in with multiple accounts", "Credential management").
  - "Each directory has its own settings, session history, and claude.ai login or API key."
  - 새 폴더에서는 처음에 로그인부터 안내한다.
  - Windows의 로그인 정보는 기본으로 사용자 프로필 아래의 `.claude\.credentials.json`이다. `CLAUDE_CONFIG_DIR`가 있으면 그 폴더 아래의 `.credentials.json`이다.
- 그래서 이 설계는 그 폴더에 로그인하지 않으면, 격리를 시험하기 전에 인증에서 멈출 것으로 보인다. 결정 5는 스파이크의 로그인을 금지한다.
- Codex의 전용 `CODEX_HOME`에도 같은 문제가 있을 수 있다(확인하지 않음).

**선택지**

| # | 방법 | 얻는 것 | 대가와 위험 |
|---|---|---|---|
| (가) | 남은 1회를 실제 설정(strict-real)으로 쓴다. 그 전에 질문 2의 정적으로 아는 프로세스를 정확한 경로·인자·부모로 예상에 넣고, 질문 3의 기록 방식을 넣는다 | 격리 수단을 처음으로 실제로 전달할 수 있다. 세션까지 가면 양성 탐침이 연결되는지, 관측 시간 안에 사용자 서버가 뜨지 않는지 본다 | 세션 생성 때 CLI의 모르는 도우미에서 다시 멈출 가능성이 크다. 음성 대조가 없다. T003의 관측(strict 없이 사용자 서버가 뜸)만이 약한 대조이고, 그 뒤 설정이 바뀌었을 수 있다. strict가 듣지 않으면 사용자의 실거래 서버가 잠깐 뜬다 |
| (나) | (가)에 더해 횟수 예산(예: 몇 회)을 사용자가 한 번에 승인한다. 대조까지 하려면 사용자가 전용 설정 폴더에 직접 로그인한다 | 도우미를 하나씩 받아들이며 세션까지 간다. 로그인까지 하면 "막았다"와 "원래 없었다"를 가른다 | 몇 회가 들지 모른다. 시스템 폴더 밖의 도우미가 나오면 정체를 모른 채 끝난다. 로그인하면 로그인 정보 파일이 worktree의 `target\` 아래에 생기고, 끝나면 사용자가 지워야 한다(스파이크는 그 파일을 읽지 않는다) |
| (다) | 여기서 멈추고, 제품에서는 경고와 사용자 확인으로 간다 | 실제 에이전트를 더 띄우지 않는다 | M5의 격리는 "연동 미검증"으로 남는다. 대화마다 "에이전트가 사용자 설정의 MCP 서버를 함께 띄울 수 있음"을 알리고 확인받는 화면이 필요하다(ADR 0009 표의 Q2, 참고서 4.5절) |

**권고: (다)로 간다. 남은 1회는 정체 확인에만 쓰지 않는다.**

- 정체 확인에는 남은 1회가 필요 없다. `reg.exe`라는 판단은 정적 근거로 충분하다. 1회를 써도 그것을 확인하는 데 그친다.
- "모르는 프로세스는 모두 멈춤"과 "시스템 폴더 밖은 개수만"이라는 두 안전 조건은 옳다. 그런데 이 둘과, 공개 소스가 아닌 CLI가 띄우는 도우미가 함께 있으면, 세션까지 가는 데 드는 횟수를 미리 알 수 없다. (가)를 1회 해도 세션 전에 다시 멈출 가능성이 크다.
- 그러니 제품은 격리가 확인되지 않은 것을 전제로 둔다. 경고와 사용자 확인을 기본으로 지금 정한다.
- 사용자가 격리 확인을 꼭 원하면 (나)를 고른다. 그때는 횟수 예산과, 모르는 도우미에서 끝날 수 있다는 점을 함께 여쭙는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 표 | 확인됨(형식) | 칸 넷. 결정 3대로 판단 불가 셋과 사용자 확인 필요 하나 |
| 2 근거의 꼴 | 확인됨 | 예상 어댑터 1, 콘솔 호스트 1(예상), 예상 밖 1, 탐침 요청 0, ACP 수신 0, 고정 값과 출처 |
| 3·4 양성·음성 대조 | 확인 못 함 | 세션 전에 멈췄다 |
| 5 안전 조건의 기록 | 확인됨 | 질문 1의 표 |
| 6 A4에 넘길 것 | 해당 없음 | 확인된 수단이 없다(보고서도 그렇게 적었다) |
| 7 연동 미검증 | 확인됨 | strict, CODEX_HOME, CODEX_PATH, 전용 설정의 인증, 관리형 정책 |
| 8 범위와 사용자 환경 정보 | 확인됨 | 질문 1의 검색 |
| 9 콘솔 호스트의 세 조건과 시험 | 확인됨 | 질문 1. 실제 OS 호스트로 받아들이고, 세 반례에서 닫는다 |
| 10 링크 없음 | 확인됨 | 보고서의 `rg` 명령과 같은 종류의 검색에서 0건 |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r2 F1 [경미] 준비 스크립트가 사용자 설치를 가리키는 junction을 만듦 | 해결 | `prepare.ps1`에서 그 분기와 인자가 없어졌다. 링크를 만드는 호출은 0건이다 |

## 지시서의 문제

1. **전용 설정 폴더로 하는 음성 대조에는 그 폴더의 로그인이 필요해 보인다**(질문 4).
   - 지시서의 결정 7은 가짜 사용자 서버를 "스파이크가 만든 전용 설정 폴더에만" 적으라고 했다. 로그인이 필요하면 "사용자 확인 필요"로 두었다.
   - 공식 문서로는 새 `CLAUDE_CONFIG_DIR`가 자기 로그인을 따로 가진다. 그래서 그 폴더에 로그인하지 않으면, 대조 실행이 격리를 시험하기 전에 인증에서 멈출 것으로 보인다. 실행으로 확인하지는 않았다.
2. **예상 프로세스의 전제가 어댑터의 실제 시작 동작과 맞지 않는다**(질문 2).
   - 지시서와 `fix-r3.md`는 예상을 어댑터, CLI(`--version` 또는 SDK argv), 콘솔 호스트로 두었다.
   - 그런데 어댑터는 세션 전에 관리형 정책 조회(`reg.exe` 둘)와 인증 상태 조회(CLI `auth status --json`)를 띄운다. CLI도 뜰 때마다 같은 정책 조회를 하는 것으로 보인다.
   - 그래서 이 전제로는 strict 실행이 늘 세션 전에 멈춘다. 계속한다면 다음 회차의 예상 목록과 횟수를 이것에 맞춰 정해야 한다.

## 확인하지 못한 것과 이유

- 두 번째 예상 밖 프로세스의 실제 정체: 증거에 기록이 없다(안전 조건). 위의 판단은 정적 근거에서 나온 것이다.
- 묶인 코드의 `cmd.exe`·`powershell`·`tasklist`가 언제 도는지: 따라가지 않았다.
- 세션을 시작할 때 CLI가 띄우는 도우미: CLI는 공개 소스가 아니다.
- 새 `CLAUDE_CONFIG_DIR`와 `CODEX_HOME`에서 로그인이 필요한지: 공식 문서로만 보았고(Claude만), 실행하지 않았다.
- strict 옵션의 격리 효과: 아직 한 번도 전달되지 않았다.

## gate 출력

해당 없음(병합하지 않는 스파이크). 지시서 "보고"의 검증 명령을 review worktree의 `spikes\agent-isolation`에서 PowerShell 도구로 직접 돌렸다:

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.54s
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::console_host_requires_verified_live_console_parent_and_single_host ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test tests::r3_resume_is_limited_to_the_exact_historical_stop ... ok
test probe::tests::discovery_rejection_and_initialized_order ... ok
test tests::oversized_input_is_bounded ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test policy::tests::path_and_argv_are_both_required ... ok
test policy::tests::only_initialization_and_session_creation_are_generated ... ok
test policy::tests::unexpected_disclosures_are_counts_only ... ok
test policy::tests::console_host_requires_verified_live_console_parent_and_single_host ... ok
test exact_identity_observation_and_unexpected_process_termination ... ok
test console_host_three_conditions_and_job_shutdown ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s
```
