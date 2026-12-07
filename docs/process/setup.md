# 이 PC의 배치와 준비

트리마다 어디서 시작하는지(0절), 개발 PC에 무엇이 어디에 있는지, 저장소 밖에 있어 다시 만들어야 하는 상태가 무엇인지, 꾸러미 worktree를 어떻게 만들고 지우는지 적는다. 주도 세션이 고친다.

- 절차는 [lead.md](lead.md), 꾸러미의 흐름은 [workflow.md](workflow.md), 도구의 동작은 [tools/README.md](../../tools/README.md)에 있다.
- 날짜가 붙은 값은 그날 이 PC에서 확인한 것이다. 날짜가 없는 명령은 `tools`와 `ops`의 스크립트가 받는 꼴 그대로다.
- 이 문서에는 사용자 프로필 아래의 실제 경로를 적지 않는다. `%USERPROFILE%`처럼 변수로 적는다.

## 0. 어디서 시작하는가

트리는 세 가지다. 스크립트가 트리를 보고 어느 것인지 안다. 고르는 설정은 없다(꾸러미 ONB-1, 판정 J112).

| 트리 | 알아보는 법 | 걸리는 규칙 |
|---|---|---|
| 일반 클론 | `.git`이 있고 아래의 운영 배치가 아니다. 폴더 이름과 가지는 무엇이든 된다 | 툴체인 확인(4절의 `env`)과 git 로컬 설정 넷(3절). 커밋 hook, 빌드 자리, 디스크 문턱, `-j 4`는 걸리지 않는다 |
| 압축 묶음 | 트리에 `.git`이 없다(압축 파일로 받은 소스) | 툴체인 확인만. git이 없어도 된다 |
| 이 PC의 운영 배치 | `.git`이 있고, git의 공통 폴더(`git rev-parse --git-common-dir`)가 `.git`이라는 폴더이고, 그것을 가진 폴더(통합 트리)의 이름이 `hbstudio`이고, 그 곁에 `hbstudio-wt` 폴더가 있다. 이름은 대소문자를 가리지 않는다 | 위에 더해 커밋 hook(5절), 빌드 자리 둘과 `-j 4`와 30 GB 문턱(6절), 차선마다의 rustup override(4절, 7절) |

이 문서의 1절부터는 운영 배치(이 PC)를 적는다. 운영 배치의 규칙은 그대로다.

**일반 클론과 압축 묶음.**

1. 필요한 것: Windows 10이나 11 x64, `%USERPROFILE%\.cargo\bin`의 rustup, Visual Studio 2022 Build Tools의 "C++를 사용한 데스크톱 개발"(MSVC와 Windows SDK). 클론이면 git도.
2. 트리의 뿌리에서 `ops\setup.cmd`로 확인한다. 툴체인이 없으면 `ops\setup.cmd apply`가 rustup으로 설치한다(11절). 툴체인이 설치되기 전에는 트리 안의 cargo와 rustc가 `error: target tuple in channel name …`으로 멈추고 아무것도 받지 않는다(4절). rustup override는 걸지 않는다: 뿌리의 `rust-toolchain.toml`이 호스트까지 적은 이름을 고른다(4절).
3. 셸마다 트리 안에서 `.\ops\env.ps1`(PowerShell)이나 `ops\env.cmd`(cmd.exe)를 부른다.
4. 빌드와 시험은 `cargo`를 그대로 써도 되고 `tools\cargo.ps1`·`tools\cargo.cmd`를 써도 된다. 운영 배치가 아니면 두 스크립트는 `[cargo.ps1] not the multi-worktree arrangement (<이유>): …` 한 줄을 찍고 cargo를 인자 그대로 돌린다. 빌드 자리와 디스크 문턱이 없고, 작업 수는 cargo가 PC에 맞게 고른다. `.cargo\config.toml`은 작업 수를 정하지 않는다(6절).
5. 앱 실행 폴더는 `ops\build-app.ps1`이나 `ops\build-app.cmd`다(6절). 압축 묶음에서도 된다.

- 압축 묶음에서는 `ops\setup.cmd`가 git, git 설정, hook의 점검을 한 줄(`info      git: this tree is not a git repository …`)로 건너뛴다. 그 밖의 확인(툴체인, MSVC 링커, `fxc.exe`)은 그대로 거부할 것을 거부한다. gate와 자체 시험은 git이 필요해서 돌지 않는다.
- 클론에서는 커밋 hook이 아무것도 막지 않는다. 설치되어 있어도 운영 배치가 아니면 모든 커밋을 통과시킨다. `ops\setup.cmd`는 hook 줄에 필요 없다고 적고 `apply`는 hook을 설치하지 않는다.

**PowerShell 실행 정책(IMP-010).** `ops\setup.cmd`가 레지스트리에서 실행 정책을 읽어(그룹 정책 포함, `reg.exe query`로 읽기만 한다) 네 줄을 찍는다. 정책은 바꾸지 않는다.

| 줄 | 무엇을 보는가 |
|---|---|
| `execution policy` | 범위마다의 값: MachinePolicy, UserPolicy(그룹 정책: `EnableScripts`가 0이면 Restricted, 1이면 `ExecutionPolicy`의 값), CurrentUser, LocalMachine. 없는 범위는 Undefined. 실행 중인 PowerShell의 `-ExecutionPolicy`는 읽지 않는다 |
| `.ps1 entry points` | 프롬프트에서 부르는 `.ps1`(`.\ops\env.ps1` 같은 것): 앞의 차례로 처음 값이 있는 범위, 없으면 Windows의 기본값 Restricted. 그룹 정책이 없으면 `powershell -ExecutionPolicy Bypass`로 띄운 PowerShell에서는 돈다 |
| `gate` | `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1`: 그 앞에 오는 것은 그룹 정책뿐이다 |
| `cmd path` | `ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`, `ops\build-app.cmd`: 실행 정책과 관계없이 돈다 |

- 저장소의 스크립트는 서명이 없다. 그룹 정책이 AllSigned(또는 Restricted)이면 `.ps1` 진입점과 gate가 돌지 않고, `gate` 줄이 "On this PC build, test and run go by the cmd path; run the gate on another PC"라고 알린다: 이 PC에서는 빌드·시험·실행을 cmd 길로 하고 gate는 다른 PC에서 돌린다. 서명 인증서가 있는지는 소유자가 확인한다(판정 J112의 E).
- RemoteSigned이면 내려받은 압축 파일에서 풀어 웹 표시(Zone.Identifier)가 붙은 스크립트는 차단을 풀기 전까지 돌지 않는다. 줄이 그렇게 적는다.

## 1. 이 PC (2026-11-19 확인)

| 항목 | 상태 |
|---|---|
| OS와 셸 | Windows 11. 셸은 Windows PowerShell 5.1이다. `&&`, `||`, 삼항 연산자가 없다. PowerShell을 못 쓰는 PC의 길은 `cmd.exe`의 `ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`다(11절, 2026-11-27 추가) |
| Rust | 1.98.1. 기계 기본값은 `stable-x86_64-pc-windows-gnu`이고 그대로 둔다. `1.98.1-x86_64-pc-windows-msvc`가 따로 설치되어 있고 뿌리의 `rust-toolchain.toml`이 그 이름을 적어 고른다(4절) |
| cargo, rustup | `%USERPROFILE%\.cargo\bin`에 있고 PATH에 없다. `ops\env.ps1`이 셸마다 넣는다. rustup은 1.29.3이다 |
| cargo-deny | 0.20.2. cargo 홈에 있다. gate의 `dependencies` 단계가 이 판의 동작에 맞춰져 있다 |
| MSVC, Windows SDK | Visual Studio 2022 Community 17.8, SDK 10.0.22621(2026-11-16 확인. 다시 확인하지 않았다) |
| git | 2.43.0.windows.1. 시스템 설정은 `core.autocrlf=true`다. 저장소 설정으로 끈다(3절) |
| 자원 | D: 954 GB 가운데 여유 632 GB(피벗 전 worktree 다섯 곳의 `target\`을 지운 뒤에 쟀다. 2절). C: 여유 약 69 GB(cargo와 rustup의 홈이 여기에 있다). 메모리 63 GB, 논리 프로세서 16개 |
| 원격 | `origin`. GitHub의 `hb-studio` 저장소(8절) |
| 실험실 장비 | 없다(9절) |

이 PC는 소유자의 다른 프로그램과 함께 쓴다. 메모리 여유가 적고 빌드가 병목이다.

**CPU 부하 시험(판정 J122, 2026-12-02).** 이 PC에서는 다른 일이 돌고 있다. 일반 우선순위로 burner 16개를 40분 돌린 부하 시험이 그 일에 장애를 냈다.

- 부하 시험은 처음부터 트리 전체(부하 스크립트, burner, 시험 프로세스)를 Idle 우선순위로 띄운다.
- burner는 8개 이하, 한 번 실행은 10분 이하다.
- 일반 우선순위로 CPU를 다 쓰는 부하는 만들지 않는다.

## 2. 배치

| 경로 | 가지 | 무엇 | 누가 커밋하는가 |
|---|---|---|---|
| `D:\hbstudio` | `main` | 통합 트리. 주도 세션이 여기서 뜬다 | 주도 세션만 |
| `D:\hbstudio-wt\coord` | `coord` | 조율 worktree: 보드, 꾸러미 폴더, 메모. 빌드하지 않고 툴체인 override도 없다 | 주도 세션만 |
| `D:\hbstudio-wt\n<숫자>` | `pkg/<id>` | N 차선의 꾸러미 worktree. gpui 없는 크레이트. 쓰고 버린다 | 그 꾸러미의 구현 에이전트 |
| `D:\hbstudio-wt\g<숫자>` | `pkg/<id>` | G 차선의 꾸러미 worktree. gpui 크레이트. 따뜻하게 두고 둘까지다 | 그 꾸러미의 구현 에이전트 |

- worktree를 `D:\hbstudio` 안에 두지 않는다. cargo가 상위 폴더의 `.cargo` 설정을 합친다.
- worktree마다 자기 `target\`을 쓴다. `CARGO_TARGET_DIR`을 설정하지 않는다.
- O8: 답을 받았다(2026-11-19). 피벗 전 worktree 다섯 곳의 target을 지웠다(ADR 0024).
- 2026-11-19에 지운 것은 `dev-a`, `dev-b`, `review`, `review-2`, `review-3`의 `target\`뿐이다. `dev-c`와 `dev-d`에는 `target\`이 없었다. 소스, 가지, 태그, worktree 폴더는 그때 그대로 두었다. D: 여유는 118 GB에서 632 GB가 됐다([ADR 0024](../adr/0024-stage-0-closing-decisions.md)).
- 피벗 전 worktree 일곱(`dev-a`~`dev-d`, `review`, `review-2`, `review-3`)은 3단계 끝(2026-11-23)에 지웠다. 가지는 남았다(S3-C 판정 63절). worktree는 조율 worktree `coord` 하나, G 차선 둘(`g<숫자>`. 따뜻하게 두고 다음 꾸러미로 돌려쓴다), N 차선(`n<숫자>`. 꾸러미마다 만들고 병합하면 지운다)이다. 어느 때 있는 worktree는 `git -C D:\hbstudio worktree list`로 본다(3절).
- 피벗 전 상태는 태그 `pre-pivot`이다. 병합하지 않은 가지 끝은 `pre-pivot-T123`, `pre-pivot-T124`에 있다. 피벗 전의 `task/*` 가지는 로컬에만 있고 손대지 않는다.

## 3. 저장소 밖에 있는 상태

아래는 git에 들어가지 않는다. 디스크나 PC가 바뀌면 다시 만든다(10절).

| 상태 | 있는 곳 | 확인 |
|---|---|---|
| git 로컬 설정 | `D:\hbstudio\.git\config` | `git -C D:\hbstudio config --local --list` |
| MSVC 툴체인과 cargo-deny | rustup과 cargo의 홈 | `rustup toolchain list` |
| 외부 패키지의 원본(레지스트리 캐시, git 체크아웃) | cargo의 홈. 빌드와 gate는 읽지 않는다(`vendor\`, 6절). `Cargo.lock`이 바뀔 때 `tools\vendor.ps1`이 읽는다 | `tools\vendor.ps1`이 없는 패키지를 cargo의 오류로 알린다 |
| 폴더별 툴체인 override(운영 배치의 덧붙임. 툴체인을 고르는 것은 `rust-toolchain.toml`이다, 4절) | rustup의 홈 | `rustup override list` |
| worktree | `D:\hbstudio\.git\worktrees` | `git -C D:\hbstudio worktree list` |
| 커밋 hook의 설치본 | `D:\hbstudio\.git\hooks\pre-commit` | 5절 |
| 빌드 자리 폴더 | `D:\hbstudio\.git\hbs-build-tokens` | 6절 |
| GitHub 자격 증명 | Git Credential Manager | 8절 |

git 로컬 설정(적용되어 있다. worktree가 함께 쓴다):

```powershell
git -C D:\hbstudio config core.autocrlf false
git -C D:\hbstudio config core.longpaths true
git -C D:\hbstudio config core.quotepath false
git -C D:\hbstudio config merge.conflictstyle zdiff3
```

저장소의 `.gitattributes`는 `* -text`다. git은 어떤 파일의 줄바꿈도 바꾸지 않는다. 소스의 LF는 rustfmt와 gate가 강제한다.

## 4. 툴체인

- 툴체인은 Rust 1.98.1 MSVC다. 뿌리의 `rust-toolchain.toml`은 호스트까지 적은 이름 `channel = "1.98.1-x86_64-pc-windows-msvc"`를 적는다(꾸러미 ONB-1). 그래서 rustup은 기계 기본값(이 PC는 GNU)과 상관없이 트리의 모든 폴더에서 그 툴체인을 고르고, 폴더마다 override를 걸 필요가 없다. 전에는 버전 `1.98.1`만 적었고, override가 없는 폴더에서 rustup이 기계 기본값의 호스트(GNU)를 골라 gpui 없는 크레이트가 틀린 툴체인으로 조용히 빌드될 수 있었다.
- 근거(2026-12-02, rustup 1.29.3, 이 PC에서 확인. 툴체인을 설치하거나 지우지 않았다. 두 툴체인 모두 이미 있었다): `target\` 아래의 폴더에 파일 하나만 두고 `rustup show active-toolchain`을 물었다.
  - `channel = "1.98.1-x86_64-pc-windows-msvc"`이면 답이 `1.98.1-x86_64-pc-windows-msvc (overridden by '<폴더>\rust-toolchain.toml')`이고 `rustc -vV`는 `host: x86_64-pc-windows-msvc`다. 경고는 없다.
  - `channel = "1.98.1"`이면 답이 `1.98.1-x86_64-pc-windows-gnu`다.
  - rustup은 현재 폴더에서 위로 올라가며 폴더마다 override를 먼저, 그다음 툴체인 파일을 본다. 그래서 가까운 폴더의 툴체인 파일이 위 폴더의 override보다 먼저다(그 폴더는 이 worktree의 override 아래에 있었다).
  - 설치되지 않은 툴체인을 호스트까지 적으면(`channel = "1.98.0-x86_64-pc-windows-msvc"`) `rustup show active-toolchain`과 `rustc -vV`가 모두 `error: target tuple in channel name '1.98.0-x86_64-pc-windows-msvc'`로 끝나고 아무것도 설치하지 않는다. `RUSTUP_AUTO_INSTALL`을 두지 않아도 같았다(그때 `RUSTUP_DIST_SERVER`를 없는 로컬 폴더로 두어 바깥 네트워크에 닿지 않게 했다. 툴체인 목록은 그대로였다). 그래서 새 PC에서는 툴체인을 먼저 명시적으로 설치한다(`ops\setup.cmd apply`). `env`와 `ops\setup.cmd`는 툴체인 목록을 트리의 파일이 닿지 않는 cargo bin 폴더에서 묻고, 없으면 할 일을 적고 멈춘다. `apply`의 설치도 그 폴더에서 돈다.
  - 자체 시험 `toolchain-file-picks-msvc-by-itself`가 저장소의 파일을 복사한 폴더에서 같은 것을 다시 본다(`RUSTUP_AUTO_INSTALL=0`으로 묻는다).
- override가 걸리는 곳: 운영 배치의 꾸러미 worktree마다(`n<숫자>`, `g<숫자>`). `ops\worktree.ps1`이 `Add`에서 스크립트 곁의 `rust-toolchain.toml`의 channel 그대로 걸고 `Remove`에서 푼다(7절). 기준 커밋이 ONB-1 앞이면 그 트리의 파일은 버전만 적으므로, 차선은 override로 툴체인을 고정한다. `D:\hbstudio`에 걸린 override(10절의 옛 준비)는 같은 툴체인을 가리키며 그대로 둔다. 새로 걸 필요는 없다. `coord`에는 없다. 어느 때 걸린 곳은 `rustup override list`로 본다(3절).
- override는 절대 경로로 rustup의 홈에 저장되므로 worktree를 새로 만들거나 옮기면 다시 건다. 클론과 압축 묶음에는 걸지 않는다.
- **새 셸에서는 먼저 `.\ops\env.ps1`을 실행한다.** 현재 폴더는 그 트리(`ops\`의 위 폴더) 안이어야 한다.

```powershell
.\ops\env.ps1
```

| 하는 일 | 어긋나면 |
|---|---|
| cargo의 bin 폴더를 PATH의 맨 앞에 넣는다 | `cargo.exe`나 `rustup.exe`가 없으면 멈춘다 |
| `CARGO_TARGET_DIR`과 `RUSTUP_TOOLCHAIN`이 비어 있는지 본다 | 설정되어 있으면 멈춘다 |
| 현재 폴더가 트리의 뿌리이거나 그 아래인지 본다 | 밖이면 rustc를 띄우지 않고 멈춘다 |
| `rustup toolchain list`(cargo bin 폴더에서)에 `1.98.1-x86_64-pc-windows-msvc`가 있는지 본다 | 없으면 `ops\setup.cmd apply`를 하라고 적고, rustc를 띄우지 않고 멈춘다 |
| `rustup show active-toolchain`(`RUSTUP_AUTO_INSTALL=0`으로 물어 rustup이 아무것도 설치하지 않는다)이 현재 폴더에 `1.98.1-x86_64-pc-windows-msvc`를 고르는지 본다 | 다르면 rustup의 답을 그대로 보이고, rustc를 띄우지 않고 멈춘다 |
| `rustc -vV`가 `release: 1.98.1`, `host: x86_64-pc-windows-msvc`인지 본다 | 다르면 멈춘다 |
| git이 인증 창을 띄우지 않게 한다 | |

- 맞으면 `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=<폴더>`를 찍는다. 스크립트는 아무것도 고치지 않는다.
- 환경 변수는 프로세스마다 있다. 도구 호출 사이에 셸 상태가 남지 않으면 `env.ps1`과 그다음 명령을 같은 호출 안에서 실행한다.
- `cmd.exe`에서는 `ops\env.cmd`다. 같은 확인을 같은 차례로 하고 같은 OK 줄을 찍는다. 확인 하나가 어긋나면 `[env.cmd] REFUSED: <이유>` 한 줄을 찍고 종료 코드 1로 끝나며 세션을 바꾸지 않는다. 맞으면 cargo bin 폴더(맨 앞에 없을 때만 넣는다), `GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`가 부른 세션에 남는다. 다른 일괄 파일 안에서는 `call ops\env.cmd`로 부른다.

```bat
ops\env.cmd
```
- cargo, rustc, `env.ps1`은 트리 안을 현재 폴더로 두고만 실행한다. cargo 캐시나 체크아웃 폴더처럼 트리 밖에서 rustc가 뜨면 rustup이 그 폴더의 툴체인 파일을 따라 다른 툴체인을 내려받기 시작한다(한 번 있었다). 트리 안이어도 `vendor\`의 패키지 폴더에는 저마다의 `rust-toolchain.toml`이 있는 것이 있다. 거기서는 `env`가 rustup의 답(예: `stable-x86_64-pc-windows-gnu (overridden by '…\vendor\anyhow-1.0.104\rust-toolchain.toml')`)을 보이고 멈춘다.
- **툴체인을 설치하거나 지우지 않는다.** 에이전트도 주도 세션도 같다. 필요해지면 소유자에게 묻는다. 기계 기본값(GNU)은 바꾸지 않는다.

## 5. 커밋 hook

원본은 저장소의 `ops\hooks\pre-commit`이다. git은 그 위치를 읽지 않는다. 모든 worktree가 함께 쓰는 hook 폴더(`D:\hbstudio\.git\hooks`)에 복사해야 동작한다.

hook은 운영 배치(0절의 알아보는 법)에서만 규칙을 건다. 그 밖의 저장소(어느 폴더 이름의 클론이든, 곁에 `hbstudio-wt`가 없는 `hbstudio`든)에서는 아무것도 찍지 않고 모든 커밋을 통과시킨다. 운영 배치는 git의 공통 폴더로 알아본다. 그래서 차선의 worktree도 통합 트리와 같은 규칙을 받는다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Hook
```

- 설치본이 원본과 같으면 `[worktree] hook already installed: …`를 찍고 아무것도 하지 않는다. 다르면 `> copy …` 줄을 찍고, 복사하고, `[worktree] hook installed`를 찍는다. `-DryRun`을 붙이면 같은 줄을 찍지만 복사하지 않는다. 그래서 `-DryRun`의 출력에 `> copy …` 줄이 있으면 설치본이 원본과 다른 것이다.
- `cmd.exe`에서는 `ops\setup.cmd`가 설치본을 원본과 바이트로 견주어 `hook` 줄에 찍고, `ops\setup.cmd apply`가 다를 때만 같은 바이트로 복사한다(11절).
- **원본이 바뀔 때마다, 그리고 clone한 뒤에 다시 실행한다.** 피벗 전의 hook은 `n<숫자>`와 `g<숫자>`를 모르는 폴더로 보고 커밋을 거부한다. 첫 꾸러미 worktree를 만들기 전에 새 hook이 설치되어 있어야 한다.
- 2026-11-19에 확인했을 때 설치본은 아직 피벗 전의 것이었다(원본과 다르다). 그 뒤 새 hook이 설치되었고, 2026-11-28에 설치본은 원본과 같았다(파일 해시로 견줌). 설치는 주도 세션이 한다([lead.md](lead.md) 6절). 주도 세션은 세션을 시작할 때마다 `-DryRun`으로 설치본을 원본과 견준다(같은 문서 2절).
- 원본은 ONB-1에서 바뀌었다(운영 배치 밖에서는 통과). 병합한 뒤 다시 설치한다.

운영 배치에서 hook이 강제하는 짝:

| 커밋하는 곳 | 허용하는 가지 |
|---|---|
| 통합 트리 `hbstudio`(git의 공통 폴더 `.git`을 가진 주 작업 트리) | `main`만 |
| `hbstudio-wt\coord` | `coord`만 |
| `hbstudio-wt\n<숫자>`, `hbstudio-wt\g<숫자>`(숫자는 세 자리까지) | `pkg/<id>`만 |
| `dev-a`~`dev-d`, `review`, `review-<숫자>` | 거부(피벗 전 worktree의 이름. 그 worktree는 3단계 끝에 지웠다) |
| 그 밖의 폴더, `hbstudio-wt` 밖의 worktree, detached HEAD | 거부 |

hook이 막으면 건너뛰지 않는다. 틀린 곳에서 커밋하려던 것이다.

## 6. 빌드 토큰과 디스크 문턱

운영 배치(0절)에서 cargo를 도는 일은 모든 worktree를 합쳐 둘까지다. gate의 cargo 단계와 `tools\cargo.ps1`·`tools\cargo.cmd`가 빌드 자리를 잡고, 끝나면 놓는다. 이 PC의 이 규칙은 그대로다. 전체 gate가 도는 동안에는 자리가 비어 있어도 다른 worktree에서 새 cargo를 시작하지 않는다([ADR 0074](../adr/0074-quiet-full-gate.md), [lead.md](lead.md) 10절). 도구는 이것을 막지 않는다.

- 운영 배치 밖(클론, 압축 묶음)에서 `tools\cargo.ps1`·`tools\cargo.cmd`는 `not the multi-worktree arrangement (<이유>)` 한 줄을 찍고 cargo를 인자 그대로 돌린다. 빌드 자리, 디스크 문턱, `-j 4`, `CARGO_BUILD_JOBS`, `CARGO_INCREMENTAL`이 없다. 거부하는 것은 인자 없음, 첫 인자의 `+툴체인`, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`뿐이다. `cargo.cmd`는 그때 도우미를 짓지 않는다.
- `.cargo\config.toml`은 작업 수를 정하지 않는다(ONB-1 앞에는 `[build] jobs = 2`였다). 그래서 `cargo build`를 그대로 쓰면 cargo가 PC에 맞는 기본값으로 돈다. 이 PC에서는 cargo를 토큰 스크립트로만 돌리므로 작업 수는 4다([ADR 0073](../adr/0073-faster-package-checks.md). 그 앞에는 2였다).
- gate는 어느 트리에서나 빌드 자리를 잡고 `-j 4`로 돈다(git이 필요하다).

| 값 | 지금 | 정해진 곳 |
|---|---|---|
| 빌드 자리 | 2 | `tools\lib\tokens.ps1`의 `$HbsTokenSlots` |
| cargo 작업 수 | 4 | 같은 파일의 `$HbsCargoJobs` |
| 디스크 여유의 문턱 | 30 GB | 같은 파일의 `$HbsTokenMinFreeGB`. worktree가 있는 드라이브를 본다 |
| 자리를 기다리는 한도 | 60분 | 같은 파일의 `$HbsTokenTimeoutMinutes` |
| G 차선 worktree의 수 | 2 | `ops\worktree.ps1`의 `$MaxWarmLanes` |

- 자리는 `D:\hbstudio\.git\hbs-build-tokens\slot-1.lock`, `slot-2.lock` 파일이다. cargo가 도는 동안만 있고, 주인 프로세스가 어떤 이유로든 끝나면 Windows가 지운다. 주인이 사라진 자리는 다음 cargo가 치운다. 손으로 지우지 않는다.
- 문턱 아래면 `tools\cargo.ps1`은 `[cargo.ps1] REFUSED: <이유>`를 찍고 종료 코드 2로 끝난다. gate는 `[gate] FAIL [<단계>]: …`로 끝난다. `ops\worktree.ps1`의 `Add`와 `Switch`도 같은 문턱을 본다.
- `cmd.exe`에서는 `tools\cargo.cmd`가 같은 두 자리를 같은 규칙으로 잡는다. PowerShell 쪽과 섞어 써도 모든 worktree를 합쳐 둘이다. 거부하면 `[cargo.cmd] REFUSED: <이유>`를 찍고 종료 코드 2로 끝난다. 규칙은 cmd.exe에 없는 잡 객체와 닫으면 지워지는 파일이 필요해서 도우미가 지킨다. 도우미는 `tools\lib\TokenNative.cs`를 Windows의 .NET Framework 4 C# 컴파일러로 지은 `target\hbs-tools\hbs-cargo.exe`이고, 원본이 바뀌면 `cargo.cmd`가 다시 짓는다([tools/README.md](../../tools/README.md) "cmd.exe entries").
- 위 표의 값(자리 2, 작업 수 4, 문턱 30 GB, 기다림 60분)과 짓는 하위 명령·짓지 않는 하위 명령의 목록은 `tools\lib\tokens.ps1`과 `tools\lib\TokenNative.cs`의 `CargoCmd` 두 곳에 있다. 하나를 바꾸면 둘 다 바꾼다. 작업 수는 `tools\cargo.cmd`와 네이티브 gate의 `crates\hbs_gate\src\format.rs`가 주는 `CARGO_BUILD_JOBS`에도 있다. `tools\test-gate.ps1`이 값이 같은지, 같은 인자에 같은 계획을 내는지 본다.
- 여유를 만드는 방법은 [lead.md](lead.md) 16절에 있다.

임시로 cargo를 돌릴 때:

```powershell
.\tools\cargo.ps1 test -p hbs_text --all-features
.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings
powershell -NoProfile -ExecutionPolicy Bypass -File tools\cargo.ps1 test -p hbs_text --all-features -- --nocapture
.\tools\cargo.ps1 clean
```

PowerShell 프롬프트에서 스크립트를 부르면 PowerShell이 따옴표 없는 `--`를 지운다. 그래서 `'--'`로 쓴다. `powershell -File`로 부르면 그대로 간다.

시험과 `clippy --all-targets`에는 gate처럼 `--all-features`를 붙인다. 없으면 열일곱 크레이트의 시험 대상이 `compile_error!`로 멈춘다(목록은 [tools/README.md](../../tools/README.md)의 Commands).

`cmd.exe`에서는 `--`를 그대로 쓴다. cmd.exe가 특별히 읽는 글자(`& | < > ^`)가 든 인자는 따옴표로 묶는다.

```bat
tools\cargo.cmd test -p hbs_text --all-features
tools\cargo.cmd clippy -p hbs_text --all-targets --all-features -- -D warnings
tools\cargo.cmd clean
```

**앱 실행 폴더.** 소스에서 지은 앱을 띄우려면 실행 파일들과 제품 팩을 한 폴더에 모아야 한다. 명령 하나가 한다(꾸러미 APP-DIR).

```powershell
.\ops\build-app.ps1
.\ops\build-app.ps1 dev
.\ops\package-app.ps1
```

- 스크립트가 놓인 worktree를 짓는다. 그 뿌리에서 `env.ps1`의 확인을 거친 뒤 `tools\cargo.ps1 build --release --locked`로 제품 실행 파일 여섯, 디버거 드라이버 둘, 제품 팩 calc의 프로그램을 짓고(운영 배치에서는 빌드 자리 하나를 위의 규칙대로 잡는다. git이 없는 압축 묶음에서도 된다), worktree의 `target\app\`에 `hbstudio.exe`, `hbs.exe`, `hbs-sim.exe`, `hbs-driver-std.exe`, `hbs_knowledge_mcp.exe`, `hbs_control_mcp.exe`, `packs\`, `templates\`, `manual\`, `notices\`를 꾸린다. 디버거 드라이버는 `templates\`의 디버거 팩 템플릿 폴더에 든다(`templates\rsp_debugger\hbs-driver-gdb.exe`, `templates\t32_debugger\hbs-driver-t32.exe`, 꾸러미 ONB-2). calc의 프로그램은 그 팩 폴더에 든다(`packs\calc\bin\hbs-cmd-calc.exe`, 꾸러미 CALC-N2). `manual\`은 저장소 `docs\manual\`의 사본(설명서 `README.md`와 그 그림 `images\`)이고, 앱의 도움말 메뉴 「설명서」가 엔진 곁의 `manual\README.md`를 탭으로 연다(꾸러미 UXR-FLOW, UXR-MAN, 정책 `appFolder.manual`). 그다음 `target\app\hbstudio.exe`를 띄운다.
- **개발 빌드(꾸러미 ONB-2).** 인자 `dev`는 cargo의 dev 프로필로 짓고(`target\debug\`) 같은 배치를 꾸린다. release보다 빨리 끝나 고친 것을 띄워 볼 때 쓴다. 그 폴더에는 `DEV-BUILD.txt`가 있어 개발 빌드이고 배포용이 아님을 밝힌다. 다른 인자는 종료 코드 2로 거부한다.
- **배포 ZIP(꾸러미 ONB-2, 소유자 결정 C).** `.\ops\package-app.ps1`(cmd.exe에서는 `ops\package-app.cmd`)은 release로 `target\app\`을 새로 꾸린 뒤 `target\dist\hbstudio-<판>.zip`과 `.zip.sha256`을 쓰고, 빈 폴더 `target\dist\check\`에 풀어 파일과 바이트가 같은지, 어느 `.exe`·`.dll`도 VC++ 런타임이나 UCRT의 DLL(`VCRUNTIME140.dll`, `api-ms-win-crt-*.dll` 같은 것)을 가져오지 않는지, `hbs.exe help`가 돌고 0으로 끝나는지 확인한다. 판은 뿌리 `Cargo.toml`의 `[workspace.package]` `version`이고 git이 없어도 정해진다. 설치 프로그램과 서명은 없다([tools/README.md](../../tools/README.md) "Portable ZIP").
- **C 런타임(꾸러미 REV-CRT).** `.cargo\config.toml`이 MSVC 대상의 C 런타임을 정적으로 링크한다(`target-feature=+crt-static`). 그래서 실행 파일마다 쓰는 VC++ 런타임과 UCRT의 몫을 품고 그 DLL을 가져오지 않는다. 받는 PC에 VC++ 재배포 패키지가 없어도 앱 실행 폴더와 배포 ZIP이 돈다. `cc` 크레이트가 짓는 C 코드도 그 플래그를 따른다(`/MT`). 환경 변수 `RUSTFLAGS`나 `CARGO_ENCODED_RUSTFLAGS`가 있으면 cargo는 설정의 플래그 대신 그것을 쓴다. 그때는 `package-app`의 확인이 실패한다. gate는 실행 파일을 보지 않고 `vendor` 단계가 설정 글로 그 플래그를 지킨다([tools/README.md](../../tools/README.md) "Vendored sources").
- `notices\`에는 저장소의 라이선스 둘, 실행 파일이 싣는 제3자 코드·값·파일의 고지문(트리의 경로 그대로, 목록은 정책 `tools\policy\layers.json`의 `appFolder.notices`), 그리고 트리의 `third-party\`를 옮긴 `notices\third-party\`(링크되는 외부 패키지의 목록과 라이선스 본문)가 든다(꾸러미 FU3-TOOL, FU3-LIC).
- 돌릴 때마다 `target\app\`을 지우고 새로 꾸린다. 지우는 것은 그 폴더 안뿐이다. 빌드가 실패하거나 트리에 고지문, `third-party\`, 설명서 `docs\manual\README.md`가 없으면 폴더를 건드리지 않는다. 마지막 줄이 `[build-app] OK: …`, `[build-app] REFUSED: …`, `[build-app] FAILED: …` 가운데 하나이고, 종료 코드는 0, 1(인자를 주면 2)이다.
- 배치와 넣지 않는 것(시험 전용 실행 파일), 디버거 팩 템플릿은 [실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절에 있다. 그 배치와 설명서(보이는 그림이 `docs\manual\` 안에 있는지 포함), 고지문이 코드와 정책과 같은지는 gate의 `layers` 단계(정책 `appFolder`)가 보고, 두 스크립트를 실제로 돌려 꾸린 폴더(디버거 드라이버, 팩의 프로그램, 개발 빌드 포함)는 `tools\test-gate.ps1`의 `build-app-*`가, 배포 ZIP은 `package-app-*`가 본다.
- `Cargo.lock`이 링크되는 외부 패키지나 그 판을 바꾸면 `.\tools\vendor.ps1`로 `vendor\`를 다시 지은 뒤 `.\tools\third-party.ps1`(인자 없음, 네트워크 없이 `vendor\`의 소스를 읽는다)을 돌려 `third-party\`를 다시 쓴다. 그러지 않으면 gate의 `vendor` 단계나 `layers` 단계가 실패한다([tools/README.md](../../tools/README.md) "Vendored sources", "Third-party licenses").

**외부 패키지의 소스.** 빌드가 쓰는 외부 패키지의 소스는 저장소의 `vendor\`에 있다(소유자 지시 2026-12-01, 판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md)). GitHub이나 crates.io에 닿지 못하는 PC도 받은 트리만으로 빌드한다.

- `.cargo\config.toml`이 crates.io와 `Cargo.lock`의 git 출처를 모두 `vendor\`로 바꿔 쥐고 `[net] offline = true`로 돈다(MSVC 대상의 정적 C 런타임도 그 글에 있다. 위의 「C 런타임」). 그래서 `tools\cargo.ps1`, `tools\cargo.cmd`, gate, `ops\build-app.*`의 cargo가 모두 `vendor\`만 읽는다. 없는 패키지는 cargo의 오류로 실패하고 내려받지 않는다.
- `vendor\`에는 `Cargo.lock`의 외부 패키지마다 폴더(`<이름>-<판>`) 하나가 있다. Windows 빌드(작업공간 전체, `x86_64-pc-windows-msvc`, normal·build·dev 의존, 모든 기능)가 컴파일하는 패키지는 `cargo vendor`가 복사한 소스 그대로다. 나머지는 cargo의 해석에 필요한 `Cargo.toml`과, 타깃마다 소스 자리의 빈 파일만 있다. 그래서 MPL·GPL 코드는 저장소에 들지 않는다.
- `vendor\`는 `tools\vendor.ps1`이 `Cargo.lock`과 이 PC의 cargo 캐시에서 오프라인으로 짓고, 손으로 고치지 않는다. gate의 `vendor` 단계가 그 꼴과 각 파일의 SHA-256을 오프라인으로 확인한다.
- `vendor\`는 보호 경로다. 범위 파일이 `path vendor/**`를 그대로 적어야 바꿀 수 있다(`path **`로는 안 된다). `Cargo.lock`을 바꾸는 꾸러미는 같은 꾸러미에서 `vendor\`를 다시 짓는다. 그 꾸러미가 새 패키지를 받는 동안만 `.cargo\config.toml`의 `[net]`과 `[source...]`를 빼고 네트워크를 쓴다. 다시 짓는 스크립트가 설정을 되돌려 쓴다(절차는 tools/README.md "Vendored sources").
- cmd.exe에서는 `ops\build-app.cmd`(개발 빌드는 `ops\build-app.cmd dev`)와 `ops\package-app.cmd`다(11절).

## 7. 꾸러미 worktree 만들기와 지우기

주도 세션만 한다. `D:\hbstudio`에서, `.\ops\env.ps1`과 같은 호출 안에서 실행한다.

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Add    -Lane n1 -Package S1-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Switch -Lane g1 -Package S2-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Remove -Lane n1
```

| 인자 | 값 |
|---|---|
| `-Action` | `Add`, `Switch`, `Remove`, `Hook` |
| `-Lane` | `n<숫자>`나 `g<숫자>`(숫자는 세 자리까지). 폴더는 `D:\hbstudio-wt\<차선>`이 된다 |
| `-Package` | 꾸러미 id. 가지는 `pkg/<id>`가 된다 |
| `-Base` | 가지가 시작할 커밋의 전체 id(소문자 40자리). 범위 파일의 `base`와 같다 |
| `-DryRun` | 바꾸지 않고 할 일만 찍는다 |

- **만들기(`Add`).** 폴더와 가지가 이미 있으면 거부한다. G 차선은 둘을 넘으면 거부한다. `git worktree add -b pkg/<id> <경로> <base>`를 한 뒤 `rustup override set <스크립트 곁 rust-toolchain.toml의 channel> --path <경로>`(지금 `1.98.1-x86_64-pc-windows-msvc`)를 하고, 새 worktree에서 `rustc -vV`를 확인한다. channel이 `<판>-x86_64-pc-windows-msvc` 꼴이 아니면 아무것도 하지 않고 거부한다.
- **돌려쓰기(`Switch`).** 따뜻한 worktree가 깨끗할 때만 한다. `git switch -c pkg/<id> <base>`를 한다. `target\`이 남으므로 gpui를 다시 빌드하지 않는다.
- **지우기(`Remove`).** worktree가 깨끗해야 한다. override를 푼 뒤 `git worktree remove`를 한다. 가지는 남는다.
- 거부하면 `[worktree] REFUSED: <이유>`를 찍고 종료 코드 1로 끝난다. 아무것도 바꾸지 않은 것이다.
- 주도 세션은 1단계부터 꾸러미마다 `Add`, `Switch`, `Remove`를 실제로 써 왔다. gate 자체 시험은 `-DryRun`만 본다. 처음 쓰는 동작은 `-DryRun`으로 먼저 본다.
- 꾸러미 worktree를 손으로(`git worktree` 명령으로) 만들거나 지우지 않는다. override가 어긋난다.

## 8. 원격과 올리는 가지

- 원격은 `origin` 하나다. GitHub의 `hb-studio` 저장소다. 주소는 git 설정에 있다(`git -C D:\hbstudio remote get-url origin`). 원격이 이 디스크 밖의 사본이다.
- 올리는 가지는 `main`과 `coord` 둘이다. push는 주도 세션만 한다([lead.md](lead.md) 15절).

```powershell
git -C D:\hbstudio push origin main
git -C D:\hbstudio-wt\coord push origin coord
```

- 꾸러미 가지(`pkg/*`)와 피벗 전의 가지(`task/*`)는 올리지 않는다.
- 태그 `pre-pivot`, `pre-pivot-T122`, `pre-pivot-T123`, `pre-pivot-T124`가 옛 자료의 원천이다. `legacy\`는 7단계에 지웠다(S7-L). 넷 모두 원격에 있다(2026-11-23, `git ls-remote --tags origin`으로 확인).
- 저장소가 밖으로 나간다. 그래서 커밋하는 글과 fixture, 조율 worktree의 파일에 실제 장비 값, 사용자 경로, 사용자 이름, credential을 넣지 않는다.
- 병합은 로컬 절차다. GitHub의 PR 기능은 쓰지 않는다.
- 자격 증명은 Git Credential Manager에 있다. `ops\env.ps1`을 거친 셸에서는 git이 인증 창을 띄우지 않으므로, 자격 증명이 없으면 push는 실패한다. 그때는 소유자가 한 번 인증한다.

## 9. 이 PC에 없는 것

| 없는 것 | 그래서 |
|---|---|
| 실험실 장비: 전원 장치, 릴레이 보드, 디버그 프로브, CAN 인터페이스, DUT | 여기서는 아무것도 실장비로 검증되지 않는다. 시험은 장비와 포트를 열지 않는다. 실장비가 필요한 확인은 소유자 확인 지점이다([lead.md](lead.md) 12절). 결과에는 "실장비 미검증"이라고 적는다 |
| 소유자가 가진 장비의 목록과 연결 방식 | O1: 타입 집합은 기본 다섯(supply, relay, debugger, console, can)으로 간다. 소유자의 장비 목록(모델과 연결 방식)은 아직 받지 않았다. 그 기한이던 "4단계의 꾸러미를 자르기 전"([ADR 0030](../adr/0030-stage-3-without-devices.md)의 결정 7)은 지났다: 3단계는 장비 없이 가상 환경으로 검증했고(ADR 0030), 4~7단계도 장비와 장비 목록 없이 끝났다. 목록이 필요한 4단계 꾸러미 둘(S4-N4, S4-N5)은 하지 않았다([ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 결정 7). 실장비 확인(ACC-4.3, ACC-4.4, ACC-5.2, ACC-7.3)은 목록과 장비가 생긴 뒤의 소유자 몫이다([수용 체크리스트](../spec/requirements.md#4-수용-체크리스트)). 처음 기한은 [ADR 0024](../adr/0024-stage-0-closing-decisions.md)가 정했다 |
| 벤더 DLL(TRACE32 원격 API 등)과 디버그 서버가 있는지에 대한 확인 | 찾아보지 않는다. 장비가 생긴 뒤 소유자가 확인한다: 읽기 전용 탐침(ACC-3.15)과 디버거 드라이버의 실장비 몫(ACC-5.2). 3단계 끝에 하려던 탐침은 장비가 생길 때까지 미뤘다([ADR 0030](../adr/0030-stage-3-without-devices.md)의 결정 6) |
| GitHub Copilot CLI | 설치되지 않아 관측하지 못했다([ADR 0022](../adr/0022-carried-over-decisions.md)의 7) |
| 키보드 앞의 사람 | 수용은 전부 자동이다. 데스크톱 입력을 합성하지 않고 화면을 읽지 않는다 |

## 10. 디스크를 잃었을 때

원격에 올라간 것만 돌아온다: `main`, `coord`, 그리고 올라가 있는 태그. 꾸러미 가지와 빌드 산출물은 돌아오지 않는다.

1. 저장소를 `D:\hbstudio`에 clone한다. 주소는 소유자에게 받는다.
2. 3절의 git 로컬 설정을 한다. 파일을 건드리기 전에 한다.
3. 조율 worktree를 만든다: `git -C D:\hbstudio worktree add D:\hbstudio-wt\coord coord`.
4. 툴체인을 준비한다. 설치는 소유자의 승인을 받아서 한다. 아래는 2026-11-16에 이 PC에서 실행한 명령이다. 그 뒤로 다시 실행하지 않았다.

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustup toolchain install 1.98.1-x86_64-pc-windows-msvc --component rustfmt --component clippy --no-self-update
cargo +1.98.1-x86_64-pc-windows-msvc install cargo-deny --locked
rustup override set 1.98.1-x86_64-pc-windows-msvc --path D:\hbstudio
rustup override list
```

5. 5절의 hook을 설치한다.
6. 꾸러미 worktree는 필요할 때 7절로 만든다.
7. 주도 세션을 `D:\hbstudio`에서 연다. `CLAUDE.md`가 읽을 것을 알려 준다.

- 4의 `rustup override set … --path D:\hbstudio`는 그날의 기록이다. ONB-1(2026-12-02)부터 `rust-toolchain.toml`이 툴체인을 고르므로 필요 없다(4절).

- `--no-self-update`를 빼지 않는다. 이 옵션 없이 설치했을 때 rustup이 스스로 갱신하는 도중에 같은 스크립트가 cargo를 불러서, cargo bin 폴더의 프록시 실행 파일들이 0바이트로 남은 적이 있다. 같은 증상을 만나면 그 폴더에서 크기가 0인 exe를 찾는다. rustup 갱신과 cargo 호출을 한 스크립트에 이어 쓰지 않는다.
- 위의 `cargo install`은 작업공간을 빌드하지 않는 준비 명령이라 토큰 스크립트를 거치지 않는다. 다른 cargo가 돌지 않을 때 한다. 설치된 cargo-deny가 0.20.2가 아니면 `tools\README.md`의 dependencies 단계 설명을 다시 확인한다.
- 외부 패키지의 소스는 저장소의 `vendor\`에 있으므로 다시 받지 않는다(6절). 네트워크가 필요한 것은 위의 툴체인과 cargo-deny 설치뿐이고, 그것도 없이 하는 길은 12절에 있다.
- `cmd.exe`에서는 2, 4의 툴체인 설치, 5를 `ops\setup.cmd apply`가 한다(11절). override는 걸지 않는다. 먼저 `ops\setup.cmd`로 무엇이 없는지 보고, 툴체인 설치는 소유자의 승인을 받은 뒤 `apply`를 부른다. cargo-deny의 설치는 하지 않는다(gate에만 필요하고, gate는 PowerShell이다).

```bat
cd /d D:\hbstudio
ops\setup.cmd
ops\setup.cmd apply
```

## 11. 명령 프롬프트(cmd.exe)만 있는 PC

소유자 지시(2026-11-27)로 PowerShell을 못 쓰는 PC에서도 준비하고 빌드할 수 있게 했다. 예: 실행 정책이나 AppLocker가 스크립트를 막는 PC, 제한 언어 모드가 `Add-Type`을 막는 PC. 결정은 [ADR 0044](../adr/0044-build-from-cmd.md)다. 실행 정책이 `AllSigned`인 PC(그룹 정책이 서명 없는 스크립트를 막고, 그 PC에서 cargo가 지은 서명 없는 실행 파일은 도는 PC)의 gate는 [ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md)다: gate의 단계가 Rust 네이티브 gate `hbs-gate.exe`로 꾸러미마다 옮겨 가고, `tools\gate.cmd`가 그것을 지어 돌린다. AppLocker나 WDAC가 서명 없는 실행 파일을 막는 PC는 그 대상이 아니다(그런 PC에서는 빌드와 시험도 안 된다).

| 되는 것 | 길 |
|---|---|
| 필요조건 확인과 저장소가 할 수 있는 준비 | `ops\setup.cmd`, `ops\setup.cmd apply` |
| 셸 준비 | `ops\env.cmd` |
| 빌드, 시험, 실행, 정리 | `tools\cargo.cmd build`, `test`, `run`, `clean` 등. 빌드 자리는 PowerShell 쪽과 같은 둘이다 |
| 앱 실행 폴더 `target\app\` | `ops\build-app.cmd`(개발 빌드는 `ops\build-app.cmd dev`). `ops\build-app.ps1`과 같은 확인, 같은 빌드, 같은 배치다(6절). PowerShell을 부르지 않는다 |
| 배포 ZIP `target\dist\hbstudio-<판>.zip` | `ops\package-app.cmd`. `ops\package-app.ps1`과 같은 차례, 같은 파일이다(6절). Windows의 `tar.exe`, `certutil.exe`, `fc.exe`, `findstr.exe`를 쓰고 PowerShell을 부르지 않는다. C 런타임의 확인은 PE 가져오기 표 대신 바이트 안의 DLL 이름을 찾는다(6절, 꾸러미 REV-CRT) |
| gate의 진입점(옮긴 단계만) | `tools\gate.cmd -Mode core -Scope <범위 파일>`(`-Mode full`도). `ops\env.cmd`와 `tools\cargo.cmd build -p hbs_gate --locked` 뒤에 `hbs-gate.exe`를 `gate.ps1`의 인자로 돌린다. 옮긴 단계만 돌고, 옮기지 않은 단계가 남아 있으면 `[gate] INCOMPLETE (not run here: <단계들>)`와 끝 코드 2로 끝난다. PASS를 내지 않는다. 꾸러미 E-1 뒤에는 `inputs`, `toolchain`, `paths`, `format`이 돌고, 실패하면 `[gate] FAIL [<단계>]`와 끝 코드 1이다. 모두 지나면 `links` 이후 일곱 단계를 적은 INCOMPLETE다. `ops\env.cmd`가 거부하거나 gate가 지어지지 않으면 `[gate.cmd] REFUSED`와 끝 코드 3이다. PowerShell은 `format` 단계의 catch 절 확인에만 부른다: 범위 안에서 `tools\`·`ops\`의 `.ps1`이 바뀌었을 때다(전체 모드는 모든 `.ps1`). PowerShell은 `-NoProfile -File`로만 띄우고 실행 정책을 넘기지 않는다(J123). 정책이 서명 없는 스크립트를 막는 PC에서는 그때 `format`이 까닭과 함께 실패한다 |

| 안 되는 것 | 이유 |
|---|---|
| gate의 단계 가운데 아직 옮기지 않은 것(꾸러미 E-1 뒤에는 `links` 이후 일곱 단계)과 자체 시험(`tools\test-gate.ps1`) | 단계는 꾸러미 E-1~E-4가 `hbs-gate.exe`로 옮긴다(ADR 0069, [tools/README.md](../../tools/README.md)의 "Gate stages"). 그때까지 그 단계와 꾸러미의 인수, 병합 전의 확인은 이 PC의 `tools\gate.ps1`로 한다(`gate.ps1`도 옮긴 단계는 `hbs-gate.exe`를 지어 돌린다). 자체 시험은 옮긴 단계의 사례가 `cargo test -p hbs_gate`로 가고, 진입점의 사례는 PowerShell에 남는다. `format` 단계의 catch 절 확인은 PowerShell의 파서가 필요해, 범위 안에서 `tools\`·`ops\`의 `.ps1`이 바뀌면 PowerShell이 도는 PC에서 돌린다 |
| 꾸러미 worktree 만들기와 지우기(`ops\worktree.ps1`) | 같다. 꾸러미 절차는 이 PC에서 PowerShell로 한다 |
| cargo-deny 설치와 `dependencies` 단계 | gate에만 필요하다. `ops\setup.cmd`는 있는지만 알린다 |
| git, rustup, Visual Studio(MSVC C++ 빌드 도구), Windows SDK의 설치 | 사람이 한다. `ops\setup.cmd`가 없는 것과 설치할 것을 적는다 |

필요한 것: Windows 10/11 x64, git(PATH에. `.git`이 없는 압축 묶음에는 필요 없다, 0절), rustup(`%USERPROFILE%\.cargo\bin`), Visual Studio 2022 Build Tools의 "C++를 사용한 데스크톱 개발"(MSVC와 Windows SDK). 앱의 release 빌드는 Windows SDK의 `fxc.exe`도 쓴다(gpui의 셰이더). `tools\cargo.cmd`의 도우미를 짓는 C# 컴파일러는 Windows의 .NET Framework 4.8에 들어 있다.

**처음 준비 순서.**

1. git을 설치한다. 저장소를 받는다. git이 파일을 건드리기 전에 줄바꿈 변환을 끈다: `git clone -c core.autocrlf=false <주소> D:\hbstudio`. 저장소의 `.gitattributes`(`* -text`)도 변환을 막지만, 3절의 설정은 받은 뒤 `apply`가 한다.
2. rustup을 설치한다(https://rustup.rs 의 `rustup-init.exe`. `--default-toolchain none`이면 다른 툴체인을 받지 않는다). 새 `cmd.exe`를 연다.
3. Visual Studio 2022 Build Tools를 설치한다(위의 워크로드).
4. 저장소 뿌리에서 `ops\setup.cmd`를 부른다. 줄마다 `ok`, `missing`, `unchecked`, `info`와 할 일이 나온다. 아무것도 바꾸지 않는다(검사 파일은 `target\hbs-setup\` 아래에만 쓴다). rustup과 rustc는 `RUSTUP_AUTO_INSTALL=0`으로 돌아 스스로 툴체인을 설치하지 않는다. `active toolchain` 줄은 트리의 뿌리에서 `rustup show active-toolchain`이 고정 툴체인을 고르는지 본다. 끝의 네 줄은 PowerShell 실행 정책의 진단이다(0절. `info`라 종료 코드에 세지 않는다).
5. `ops\setup.cmd apply`를 부른다. 저장소이면 git 로컬 설정 넷, 운영 배치이면 hook, 그리고 고정 툴체인과 rustfmt·clippy(`--no-self-update`. rustup이 툴체인을 내려받는다)를 한다. rustup override는 걸지 않는다. 이미 맞는 것은 건드리지 않는다. 끝에 다시 확인해 `[setup] READY`면 종료 코드 0이다.
6. 저장소 안에서 `ops\env.cmd`를 부르고 `tools\cargo.cmd`로 빌드한다. 예: `tools\cargo.cmd test -p hbs_text --all-features`, `tools\cargo.cmd build --release -p hbstudio`.
7. 앱을 띄우려면 `ops\build-app.cmd`로 앱 실행 폴더를 꾸리고 `target\app\hbstudio.exe`를 띄운다. 스크립트가 `ops\env.cmd`의 확인과 `tools\cargo.cmd build --release --locked`를 스스로 한다. `build --release -p hbstudio`만으로는 `hbstudio.exe` 하나만 생기고, 곁에 `hbs.exe`가 없으면 앱의 엔진 세션은 쓸 수 없다([실행 구조](../architecture/runtime.md#62-설치-배치와-찾는-규칙) 6.2절). 빨리 띄워 보려면 `ops\build-app.cmd dev`(개발 빌드), 다른 PC에 가져가려면 `ops\package-app.cmd`(배포 ZIP)다.

- `ops\env.cmd`, `ops\setup.cmd`와 `tools\cargo.cmd`의 운영 배치 판별은 rustup과 git의 답을 콘솔의 코드 페이지로 읽는다. `ops\worktree.ps1`과 같다(`ops\env.ps1`의 rustup 답과 `tools\cargo.ps1`의 git 답은 UTF-8로 읽는다). 그래서 저장소의 경로에 ASCII가 아닌 글자가 있으면 rustup의 답과 hook 위치가 맞지 않을 수 있다(그때는 거부하거나 `missing`으로 찍는다). `tools\cargo.cmd`는 그때 운영 배치를 알아보지 못하면 그 사실과 이유를 한 줄로 찍는다. `tools\cargo.cmd`의 도우미와 `tools\lib\tokens.ps1`은 빌드 자리의 폴더를 UTF-8로 읽으므로 두 쪽이 같은 자리를 쓴다.
- `.cmd` 파일은 ASCII이고 줄 끝이 CRLF다. 고칠 때 줄 끝을 바꾸지 않는다(gate의 형식 단계가 본다).

## 12. 네트워크 없는 PC

판정 J98([ADR 0055](../adr/0055-vendored-dependencies.md))로 외부 패키지의 소스는 저장소의 `vendor\`에 있다(6절). 받은 트리에 더해 필요한 것은 Rust 1.98.1 MSVC 툴체인, MSVC와 Windows SDK, git뿐이다. 이 셋은 저장소에 담지 않는다: Rust 툴체인의 오프라인 설치본은 GitHub의 파일 크기 한도를 넘고 Git LFS는 GitHub를 거치며, MSVC와 Windows SDK는 Microsoft 라이선스다. 아래는 이 꾸러미(VENDOR, 2026-12-01)가 조사한 길이다. 이 PC에는 네트워크 없는 PC가 없어서 표시한 곳은 실제로 해 보지 않았다.

| 무엇 | 길 | 확인 |
|---|---|---|
| 저장소 | `git clone`이나 `git bundle` 파일, 또는 폴더째 복사. 받은 뒤 3절의 git 로컬 설정을 한다 | 이 PC에서 확인: 빈 cargo 홈으로 네트워크 없이 gate(전체), 빌드, 시험, `ops\build-app.ps1`이 된다(꾸러미 VENDOR 보고) |
| git | Git for Windows 설치 파일(오프라인으로 돈다) | 해 보지 않음 |
| MSVC와 Windows SDK | 네트워크가 되는 PC에서 Visual Studio Build Tools의 오프라인 배치(`vs_buildtools.exe --layout <폴더> --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`)를 만들어 옮기고, 그 폴더의 설치 파일로 설치한다(Microsoft가 문서로 내는 길) | 해 보지 않음 |
| rustup | `rustup-init.exe`를 옮겨 `--default-toolchain none`으로 설치한다. 툴체인을 받지 않으므로 네트워크가 필요 없다 | 해 보지 않음 |
| Rust 1.98.1 MSVC | 아래 "툴체인 폴더 옮기기" | `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`가 받아들이는 길(아래) |
| cargo-deny 0.20.2(gate에만 필요) | `cargo install`은 crates.io에서 받는다. 설치된 PC의 `%USERPROFILE%\.cargo\bin\cargo-deny.exe`(이 PC에서 약 8.4 MB)를 같은 자리에 옮긴다 | 해 보지 않음 |

**툴체인 폴더 옮기기.** rustup은 `%USERPROFILE%\.rustup\toolchains\` 아래 폴더 하나를 툴체인 하나로 읽는다. 폴더 이름이 툴체인 이름이다.

1. 툴체인이 설치된 PC에서 `%USERPROFILE%\.rustup\toolchains\1.98.1-x86_64-pc-windows-msvc\`를 통째로 옮긴다. rustfmt와 clippy가 든 폴더다(이 PC에서 768 MB. 그 가운데 `lib\rustlib\x86_64-unknown-linux-gnu\` 154 MB는 이 저장소의 빌드가 쓰지 않는다).
2. 네트워크 없는 PC에서 rustup을 설치한 뒤(위 표), 그 폴더를 같은 이름으로 `%USERPROFILE%\.rustup\toolchains\`에 둔다.
3. `rustup toolchain list`에 `1.98.1-x86_64-pc-windows-msvc`가 나오면 끝이다. override는 필요 없다: 트리의 `rust-toolchain.toml`이 그 이름을 고른다(4절). `ops\setup.cmd apply`도 툴체인이 있으면 아무것도 설치하지 않는다(11절).
4. 그다음은 4절과 같다. `ops\env.ps1`(또는 `ops\env.cmd`)의 확인은 이 PC와 같은 것을 본다: `%USERPROFILE%\.cargo\bin`의 `cargo.exe`와 `rustup.exe`(rustup의 프록시), 현재 폴더에 rustup이 고르는 툴체인(`rustup show active-toolchain`), `rustc -vV`의 판과 호스트.

**받아들이지 않는 길.** Rust의 단독 설치본(`rust-1.98.1-x86_64-pc-windows-msvc.msi` 같은 것)은 rustup 없이 `Program Files` 아래에 설치하고 PATH에 넣는다. `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`는 이것을 받아들이지 않는다: 셋 다 `%USERPROFILE%\.cargo\bin`의 `cargo.exe`·`rustup.exe`와, rustup이 이름이 정확히 `1.98.1-x86_64-pc-windows-msvc`인 툴체인을 고르기를 요구한다. 단독 설치본을 `rustup toolchain link`로 rustup에 붙여도 그 이름은 쓸 수 없다(rustup이 표준 채널 이름과 같은 사용자 툴체인 이름을 거부한다. rustup 1.29.3의 `rustup toolchain link --help`). 이 길을 열려면 세 스크립트를 바꿔야 하고, 그것은 주도 세션이 정한다.

- 네트워크 없는 PC에서 툴체인이 없는 채로 cargo를 띄우면 rustup은 `rust-toolchain.toml`을 따라 툴체인을 받으려 하고 실패한다. `ops\env.ps1`과 `ops\env.cmd`는 `RUSTUP_AUTO_INSTALL=0`으로 rustup에 물어 그 전에 rustup의 답을 보이고 멈춘다(4절).
- `Cargo.lock`을 바꾸는 일(의존성 추가, 판 올리기)은 새 패키지를 받아야 하므로 네트워크가 되는 PC에서 한다(6절).
