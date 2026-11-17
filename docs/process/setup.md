# 환경 준비와 재시작 절차

이 문서는 개발 PC에 무엇이 있는지, 저장소 밖에 있어 다시 만들어야 하는 상태가 무엇인지, Codex 재시작과 각 역할의 콜드 스타트를 어떻게 하는지 적는다. 매니저가 관리한다. 근거는 승인된 계획(`docs\plan.md`) 2장·6.5·8장이다. "미검증"이라고 적힌 명령은 이 문서에 적힌 모양 그대로 이 PC에서 실행해 확인한 기록이 없는 것이다(2026-11-16). 결과 상태만 따로 확인한 곳은 그렇게 적었다. 처음 실행한 뒤 결과를 이 문서에 반영한다. 용어는 `docs\spec\glossary.md`에 있다.

## 1. 이 PC의 상태 (2026-11-16 확인)

| 항목 | 상태 |
|---|---|
| hilbench 설치본 | 없음. 실제 연동 검증을 할 수 없다. 관련 항목은 "연동 미검증"으로 남는다 |
| Rust | 1.98.1. 기계 기본값은 `stable-x86_64-pc-windows-gnu`이고 그대로 둔다. `1.98.1-x86_64-pc-windows-msvc`를 따로 설치해 경로별로 지정한다(3.2) |
| cargo, rustup | `%USERPROFILE%\.cargo\bin`에 있고 PATH에 없다 |
| MSVC, Windows SDK | VS 2022 Community 17.8, SDK 10.0.22621 |
| 에이전트 CLI | codex-cli 0.167.0(gpt-6-astra), Claude Code 2.1.325, gemini-cli. Copilot CLI와 gh는 없다 |
| git | 2.43.0.windows.1. 시스템 설정은 `core.autocrlf=true`다(저장소 설정으로 끈다) |
| 원격 | `origin` = `https://github.com/youngjoon2/hb-studio.git`. 자격 증명이 없어 아직 push할 수 없다(7절) |
| 셸 | pane의 셸은 Windows PowerShell 5.1이다. `&&`와 `||`가 없다 |
| herdr | 세션 `hbstudio`. w1:p1 매니저, w1:p3 리뷰어, w1:p2·w1:p4 Codex |
| 자원 | D: 여유 502GB, C: 여유 43GB, RAM 63GB, 16 스레드. cargo 캐시는 C:에 쌓인다 |

## 2. 배치

| 경로 | 브랜치 | 쓰는 세션 |
|---|---|---|
| `D:\hbstudio` | `main` | manager-hbstudio 전용. reviewer-hbstudio도 이 폴더에서 떠 있지만 읽기만 한다 |
| `D:\hbstudio-wt\dev-a` | `task/*` (쉴 때는 main 커밋에서 detached) | dev-a, 트랙 "코어·연동" |
| `D:\hbstudio-wt\dev-b` | `task/*` (쉴 때는 main 커밋에서 detached) | dev-b, 트랙 "UI" |
| `D:\hbstudio-wt\dev-c` | `task/*` (쉴 때는 main 커밋에서 detached) | dev-c, 트랙 "코어·연동". 2026-11-16에 추가 |
| `D:\hbstudio-wt\dev-d` | `task/*` (쉴 때는 main 커밋에서 detached) | dev-d, 트랙 "UI". 2026-11-16에 추가 |
| `D:\hbstudio-wt\review` | 항상 detached | reviewer-hbstudio-1의 시험 병합과 gate |
| `D:\hbstudio-wt\review-2` | 항상 detached | reviewer-hbstudio-2의 시험 병합과 gate. 2026-11-17에 추가. 리뷰어마다 하나씩 쓴다(한 폴더를 같이 쓰다 충돌했다) |
| `D:\hbstudio-wt\review-3` | 항상 detached | reviewer-hbstudio-3의 시험 병합과 gate. 2026-11-17 16:02에 추가(사용자가 셋째 리뷰어를 열게 했다. 실행 줄은 `cclaude`, 모델 Opus 5.5) |
| `D:\hbstudio-wt\coord` | `coord` (orphan) | 조율 파일. 커밋은 매니저만 |

worktree를 `D:\hbstudio` 안에 두지 않는 이유: Cargo가 상위 폴더의 설정을 합치므로 main의 빌드 설정이 섞인다(결정 D8). worktree마다 자기 `target\`을 쓴다.

## 3. 저장소 밖에 있는 상태와 재현

아래는 git에 들어가지 않는다. 디스크나 PC가 바뀌면 다시 만든다.

| 상태 | 저장 위치 | 확인 |
|---|---|---|
| git 로컬 설정 | `D:\hbstudio\.git\config` | `git -C D:\hbstudio config --local --list` |
| MSVC 툴체인과 cargo-deny | rustup·cargo 홈(C:) | `rustup toolchain list` |
| 경로별 툴체인 지정 | rustup 홈 | `rustup override list` |
| worktree | `D:\hbstudio\.git\worktrees` | `git -C D:\hbstudio worktree list` |
| 커밋 훅(설치본) | `D:\hbstudio\.git\hooks\pre-commit` | 3.4의 시험 |
| herdr 에이전트 이름 | herdr 세션 | `herdr agent list` |
| GitHub 자격 증명 | Git Credential Manager | 7절 |

### 3.1 git 로컬 설정 (적용됨, 2026-11-16 확인)

```powershell
git -C D:\hbstudio config core.autocrlf false
git -C D:\hbstudio config core.longpaths true
git -C D:\hbstudio config core.quotepath false
git -C D:\hbstudio config merge.conflictstyle zdiff3
```

설정은 worktree가 함께 쓴다. `.gitattributes`의 `* -text`는 저장소에 들어 있다.

### 3.2 툴체인 (2026-11-16 실행함)

2026-11-16 상태: MSVC 툴체인 `1.98.1-x86_64-pc-windows-msvc`가 설치되어 있고, 아래 네 경로에 지정이 있고, cargo-deny 0.20.2가 cargo 홈에 있다. 아래 명령은 다시 만들 때 쓴다. rustup과 cargo 설치 명령은 매니저만 실행한다. 먼저 PATH를 보정한다. Claude의 PowerShell 도구는 호출 사이에 셸 상태가 남지 않으므로 같은 호출 안에서 한다.

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustup toolchain install 1.98.1-x86_64-pc-windows-msvc --component rustfmt --component clippy --no-self-update
cargo +1.98.1-x86_64-pc-windows-msvc install cargo-deny --locked
foreach ($d in 'D:\hbstudio','D:\hbstudio-wt\dev-a','D:\hbstudio-wt\dev-b','D:\hbstudio-wt\dev-c','D:\hbstudio-wt\dev-d','D:\hbstudio-wt\review','D:\hbstudio-wt\review-2','D:\hbstudio-wt\review-3') {
  rustup override set 1.98.1-x86_64-pc-windows-msvc --path $d
}
rustup override list
```

- **`--no-self-update`를 빼지 않는다.** 2026-11-16에 이 옵션 없이 설치했더니 rustup이 스스로 1.29.1에서 1.29.3으로 갱신했고, 갱신이 끝나기 전에 같은 스크립트가 cargo를 호출해서 `%USERPROFILE%\.cargo\bin`의 프록시 실행 파일 13개(`cargo.exe`, `rustc.exe` 등)가 0바이트로 남았다. 각 파일을 `rustup.exe`의 하드 링크로 다시 만들어 복구했다(rustup이 원래 만드는 방식이다). 같은 증상을 만나면 그 폴더에서 크기가 0인 exe를 찾는다. rustup 갱신과 cargo 호출을 한 스크립트에 이어 쓰지 않는다.
- 기계 기본값(GNU)은 바꾸지 않는다.
- **상위 폴더 지정만으로는 부족하다.** 저장소 루트에 `rust-toolchain.toml`(channel 1.98.1)이 있다. 이 파일은 버전만 정하고 호스트(msvc/gnu)는 정하지 못한다. `rustup override`는 하위 폴더에도 적용되지만, 더 가까운 폴더의 툴체인 파일에 밀린다. 그래서 상위 폴더에만 지정하면 worktree 안의 파일이 이겨 기본 호스트인 GNU로 빌드된다. `D:\hbstudio`와 worktree 루트마다 직접 지정한다. 지정은 절대 경로 기준으로 rustup 홈에 저장되므로 worktree를 새로 만들거나 옮기면 다시 한다.
- 확인: 각 폴더에서 `.\ops\env.ps1`을 실행한다. cargo를 PATH에 넣고, `rustc -vV`가 `release: 1.98.1`, `host: x86_64-pc-windows-msvc`인지 본다. 맞으면 `hbstudio env OK: ...`를 출력하고, 틀리면 오류로 멈춘다. 조용히 GNU로 빌드되는 일을 막는 장치다. `CARGO_TARGET_DIR`이나 `RUSTUP_TOOLCHAIN`이 설정되어 있어도 멈춘다. 스크립트는 아무것도 고치지 않는다. 고치는 방법은 이 절이다. 2026-11-18부터는 그 셸과 셸이 띄우는 모든 프로세스(cargo, rustc, 링커, 시험 실행 파일)를 논리 CPU 14·15번(물리 코어 하나)에 묶는다. 사용자 요청이다(이 PC의 다른 프로그램이 CPU를 쓴다). 빌드와 시험이 느려지는 것은 정상이다. 개발자 worktree는 그 브랜치의 `ops\env.ps1`을 쓰므로, 이 변경 뒤의 main에서 만든 브랜치부터 적용된다. 묶음은 사용자가 풀라고 할 때 매니저가 푼다.
- `coord`에는 지정하지 않는다. 빌드하지 않는다.

### 3.3 worktree (2026-11-16 실행함)

2026-11-16 상태: 네 worktree가 있다. `dev-a`·`dev-b`·`review`는 main 커밋에서 detached이고 `coord`는 orphan 브랜치다. 아래 명령은 이 PC의 git 2.43에서 그대로 동작했다. 다시 만들 때 쓴다.

```powershell
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\dev-a main
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\dev-b main
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\review main
git -C D:\hbstudio worktree add --orphan -b coord D:\hbstudio-wt\coord
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\dev-c main      # 2026-11-16에 추가
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\dev-d main      # 2026-11-16에 추가
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\review-2 main   # 2026-11-17에 추가. 리뷰어마다 하나
git -C D:\hbstudio worktree add --detach D:\hbstudio-wt\review-3 main   # 2026-11-17 16:02에 추가
git -C D:\hbstudio worktree list
```

- `coord` 브랜치가 이미 있으면(다른 디스크에서 복구할 때) 넷째 줄 대신 `git -C D:\hbstudio worktree add D:\hbstudio-wt\coord coord`를 쓴다.
- 개발자 worktree는 `AGENTS.md`, `ops\`, 지시서가 필독으로 가리키는 `docs\`가 들어 있는 main 커밋에 있어야 한다. 그보다 앞선 커밋에 있으면 Codex를 띄우거나 작업을 보내기 전에 매니저가 `git -C <worktree> switch --detach main`으로 옮긴다. worktree가 깨끗할 때만 한다.
- worktree를 만들고, 옮기고, 지우는 것은 매니저만 한다. 지우는 것은 사용자에게 먼저 여쭙는다.

### 3.4 커밋 훅 (동작은 미검증)

2026-11-16 상태: 설치본이 있고 원본과 내용이 같다. 훅 스크립트를 각 worktree에서 직접 실행해 보았다: `hbstudio`의 `main`과 `coord`의 `coord`는 통과, `dev-a`의 detached HEAD와 `review`는 거부. main의 실제 커밋도 통과했다. 아래 (2)의 병합은 아직 관측하지 않았다. 원본은 저장소의 `ops\hooks\pre-commit`이다. git은 이 위치를 읽지 않으므로 매니저가 공용 훅 폴더에 복사한다. 모든 worktree가 그 폴더를 함께 쓴다. clone하거나 원본이 바뀌면 다시 복사한다.

```powershell
Copy-Item D:\hbstudio\ops\hooks\pre-commit D:\hbstudio\.git\hooks\pre-commit
```

| 커밋하는 곳(폴더 이름) | 허용 브랜치 |
|---|---|
| `hbstudio` | `main` |
| `dev-a`, `dev-b` | `task/*` |
| `coord` | `coord` |
| `review`, detached HEAD, 모르는 폴더 | 거부 |

설치한 뒤 확인할 것: (1) 틀린 짝의 커밋이 거부된다(예: 개발자 worktree의 detached HEAD에서 `git commit --allow-empty -m test`). (2) review worktree의 시험 병합(`git merge --no-ff`)과 main의 병합이 이 훅에 막히지 않는다. 훅은 `git commit`에 걸리고 자동 병합에는 걸리지 않을 것으로 보지만 이 PC에서 확인하지 않았다. 막히면 훅을 우회하지 말고 원본을 고친다.

### 3.5 herdr 이름

```powershell
herdr agent rename w1:p2 dev-a
herdr agent rename w1:p4 dev-b
herdr agent list
```

문법은 `herdr agent rename <대상> <이름>`이다. 이름은 영문 소문자로 시작하고 소문자·숫자·`_`·`-`만 쓴다. `herdr --skill`은 에이전트가 끝나면 이름이 지워진다고 적는다(이 PC에서는 미관측). Codex를 다시 띄울 때마다 이름을 다시 붙인다. `ops\dispatch.ps1`은 이름이 아니라 pane id로 보내므로 이름이 없어도 전송은 된다.

## 4. Codex 재시작 런북

계획 8장 6단계다. 개발자 worktree에서 Codex를 띄워 `AGENTS.md`와 툴체인을 읽게 한다. **계획이 승인한 것은 부트스트랩의 재시작 한 번이다. 그 뒤의 재시작은 사용자에게 먼저 여쭙는다**(사용자 확인, 2026-11-16: 작업이 바뀔 때의 새 대화 `/new`는 묻지 않고 보내도 되고, Codex를 끄고 다시 띄우는 것은 매번 여쭙는다). 한 창씩 한다. 새 pane이나 탭은 만들지 않는다. 아래는 dev-a(w1:p2)다. dev-b는 w1:p4와 `D:\hbstudio-wt\dev-b`로 바꾼다. 2026-11-16에 두 창 모두 이 순서로 실행했고 아래 명령은 그대로 동작했다. 그래도 단계마다 pane을 읽어 확인한 뒤 다음으로 간다.

| # | 하는 일 | 명령 | 확인 |
|---|---|---|---|
| 1 | 상태 확인 | `herdr agent get w1:p2` | 종류 codex, 상태 `idle` 또는 `done`, `focused` false. 아니면 중단 |
| 2 | Codex 종료 | `herdr agent prompt w1:p2 '/quit'` | `herdr pane process-info --pane w1:p2`에 셸만 남는다 |
| 3 | 폴더 이동 | `herdr pane run w1:p2 'Set-Location D:\hbstudio-wt\dev-a'` | `herdr pane read w1:p2 --source visible --lines 5`의 프롬프트 경로 |
| 4 | 환경 보정 | `herdr pane run w1:p2 '.\ops\env.ps1'` | `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\dev-a`. 오류면 중단하고 3.2를 본다 |
| 5 | 실행 줄 입력 | `herdr pane send-text w1:p2 'ccodex'`. Enter는 아직 누르지 않는다 | `herdr pane read w1:p2 --source visible --lines 3`의 입력 줄이 실행 줄과 글자 단위로 같다 |
| 6 | 실행 | `herdr pane send-keys w1:p2 enter` | |
| 7 | 시작 대기 | 10초쯤 기다린 뒤 `herdr agent wait w1:p2 --until idle --until blocked --timeout 60000` | Enter 직후에는 herdr가 아직 에이전트를 찾지 못해 `agent_not_found`가 날 수 있다. `blocked`면 대화상자다. 아래 "대화상자"를 본다 |
| 8 | 시작 확인 | `herdr agent get w1:p2`, `herdr agent read w1:p2 --source visible` | 종류 codex, `cwd`가 `D:\hbstudio-wt\dev-a`, 화면 하단의 모델 표시와 작업 폴더 |
| 9 | 이름 지정 | `herdr agent rename w1:p2 dev-a` | `herdr agent list` |
| 10 | READY 확인 | `ops\dispatch.ps1`로 아래 확인 지시를 보낸다(`-ExpectSeq` 생략) | 아래 네 항목 |

실행 줄(`ccodex`는 사용자의 PowerShell 함수로 `codex --dangerously-bypass-approvals-and-sandbox`를 부른다):

```powershell
ccodex
```

- **실행 줄은 인자 없는 `ccodex`다(사용자 지시, 2026-11-16).** 모델과 추론 강도는 사용자의 Codex 설정이 정한다. 매니저가 `-m`이나 `-c`로 덮어쓰지 않는다. 하단 표시가 기대와 달라 보여도 인자를 붙여 맞추지 않고, 본 그대로 사용자에게 알린다.
- 경위: 부트스트랩 때 worktree 폴더에서 `ccodex`로 띄우자 하단 표시가 dev-a는 "default", dev-b는 "xhigh"였다(재시작 전 `D:\hbstudio`에서는 둘 다 "ultra"였다). 매니저가 계획서의 "같은 설정(ultra)" 문구에 맞춘다고 `-m gpt-6-astra -c 'model_reasoning_effort="ultra"'`를 붙여 다시 띄웠고, 사용자가 `ccodex`로 실행하면 된다고 바로잡았다. 계획서 8장 6단계에 적힌 실행 줄은 이 지시로 대체됐다.
- 4단계: pane에서 `.\ops\env.ps1`이 그대로 실행됐다(실행 정책 RemoteSigned).
- 5단계: 넣은 뒤 읽어서 대조하고, 다르면 Enter를 누르지 않고 `herdr pane send-keys w1:p2 esc`로 지운 뒤 멈춘다. 따옴표가 든 줄을 넣어야 할 일이 생기면: PowerShell 5.1은 외부 프로그램에 인자를 넘길 때 안쪽 큰따옴표를 떨어뜨리므로 `\"`로 써야 한다.
- 대화상자: 새 폴더에서 처음 띄우면 "Trust this folder?"가 뜨고 herdr는 `blocked`로 잡는다. 사용자가 `D:\hbstudio-wt\dev-a`와 `D:\hbstudio-wt\dev-b` 두 경로에 한해 매니저가 "1. Trust and continue"를 고르는 것을 허락했다(2026-11-16). 누르기 전에 화면이 그 대화상자이고 커서가 1번에 있는지 읽어서 확인한다. 그 밖의 대화상자는 `herdr.md` 6절의 기준으로 판단한다. 모델 전환과 업데이트 설치는 답하지 않고 사용자에게 여쭙는다. 시작 화면의 "Update available!" 상자는 대화상자가 아니라 안내문이다.
- Codex가 끝난 pane의 셸에는 이전 출력이 남아 화면이 겹쳐 보인다. `herdr pane run w1:p2 'Clear-Host'`로 지우고 읽으면 대조가 쉽다.

READY 확인 지시(한 줄):

```
[dev-a] 세션 시작 확인: 작업 폴더, 현재 브랜치 또는 커밋, rustc 호스트, AGENTS.md의 Instruction-Rev를 READY로 시작하는 한 줄로 답하라. 다른 작업은 하지 않는다.
```

2026-11-16에 받은 답의 모양: `READY 작업 폴더=D:\hbstudio-wt\dev-a | 커밋=e837931 (detached HEAD) | rustc 호스트=x86_64-pc-windows-msvc | Instruction-Rev=2`. 답은 `herdr agent read dev-a --source visible`로 읽는다.

| 답의 항목 | 맞는 값 | 틀리면 |
|---|---|---|
| worktree | `D:\hbstudio-wt\dev-a` | 3단계부터 다시. 작업을 배분하지 않는다 |
| 브랜치 | detached(main 커밋) 또는 진행 중인 `task/*` | 보드와 대조 |
| rustc 호스트 | `x86_64-pc-windows-msvc` | 3.2의 지정을 확인 |
| Instruction-Rev | 현재 `AGENTS.md`의 값 | `AGENTS.md`가 읽히지 않았다. worktree의 HEAD를 확인 |

네 항목이 맞으면 보드의 세션 표에 이름, pane, 작업 폴더, `state_change_seq`를 적는다. 이 확인은 herdr의 실제 동작을 처음 관측하는 기회이기도 하다(`herdr.md` 10절).

## 5. 역할별 콜드 스타트

세션은 언제든 초기화될 수 있다. 각 역할은 디스크에 있는 것만으로 다시 시작한다.

| 역할 | 읽는 순서 | 그다음 |
|---|---|---|
| 매니저 | `CLAUDE.md` → `docs\process\manager.md` → `D:\hbstudio-wt\coord\BOARD.md` | herdr·git 상태와 대조하고, 대기를 다시 걸고, 사용자에게 발견한 것을 알린다(`manager.md` 3절) |
| 리뷰어 | `CLAUDE.md` → `docs\process\reviewer.md` → 보드의 리뷰 대기열 | 대기열에 있는데 리뷰 파일이 없는 작업을 매니저에게 확인하고 다시 한다. 잃은 리뷰는 처음부터 다시 한다 |
| 개발자 | `AGENTS.md`(worktree 루트에서 자동으로 읽힌다) → 첫 지시가 가리키는 지시서 → 지시서의 "필독" | 지시서대로 수행. 보고서 형식은 `workflow.md` 5.2 |

- 역할은 세션 이름으로 정해진다(`CLAUDE.md`): `manager-hbstudio`는 매니저, `reviewer-hbstudio`는 리뷰어. 이름이 없거나 다르면 사용자에게 역할을 여쭙는다.
- Claude 세션은 `CLAUDE.md`가 `AGENTS.md`를 불러온다. 역할 문서는 첫 행동 전과 맥락 압축 뒤에 처음부터 끝까지 읽는다.
- 실행 중인 세션은 지침 변경을 보지 못한다. 그래서 보고서마다 `Instruction-Rev`를 적고, 작업이 바뀔 때 개발자를 새 대화로 시작시킨다.
- Claude 메모리에는 사용자 선호와 문서 위치 안내만 있다. 행동을 바꾸는 내용은 저장소에 있다.

## 6. 디스크를 잃었을 때

push가 된 뒤에만 가능하다. 그 전에는 저장소가 이 디스크에만 있다.

1. `git clone https://github.com/youngjoon2/hb-studio.git D:\hbstudio`.
2. 3.1의 로컬 설정. 파일을 건드리기 전에 한다.
3. 3.3의 worktree(`coord`는 이미 있는 브랜치로), 3.2의 툴체인 지정, 3.4의 훅, 3.5의 이름.
4. 4절의 런북(사용자 승인 뒤), 5절의 콜드 스타트.

## 7. 사용자가 해 주실 일

| 항목 | 시점 | 이유 |
|---|---|---|
| GitHub 인증 1회: 매니저 프롬프트에 `! git ls-remote https://github.com/youngjoon2/hb-studio.git` | 부트스트랩 중 | Git Credential Manager 로그인 창은 대화형으로만 뜬다. 이후 push는 매니저가 한다 |
| GitHub Copilot CLI 설치와 로그인 | 스파이크 S6의 Copilot 부분 전 | Copilot 에이전트 검증에 필요하다. 나머지 스파이크는 기다리지 않는다 |
| 한글 IME 점검(15분) | 스파이크 S2 끝 | 조합 중 포커스 이동, 한자 변환, 후보 창 위치는 사람이 쳐 봐야 확인된다 |
| 문서 03 예시 따라가기(15분) | 단계 M3 끝 | 실행기가 없으므로 시간 모델을 제대로 읽었는지는 화면을 보고 확인해 주시는 것이 가장 확실하다 |
| hilbench 측 확인 질문과 제안서 전달, 가능하면 probe 실행 | 가능할 때 | 가정 목록을 실제와 맞추기 위해서다 |
| (권장) 사용자 PATH에 `%USERPROFILE%\.cargo\bin` 추가 | 편할 때 | 지금은 `ops\env.ps1`이 셸마다 보정한다 |
| 화면 캡처 자동화를 돌려도 되는 시점 알려 주기 | 단계 M1 전 | 창 캡처는 잠기지 않은 데스크톱이 필요하고 포커스를 가져갈 수 있다 |
