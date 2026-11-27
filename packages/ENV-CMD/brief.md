# ENV-CMD 명령 프롬프트만 있는 환경의 준비와 빌드

## 문제

- 소유자 지시(2026-11-27, 말 그대로): "powershell 뿐만아니라 powershell을 못쓰고 cmd만 쓸수있는 환경에서도 빌드및 환경세팅 가능하도록 해줘."
- 지금 저장소의 준비와 빌드 도구는 모두 Windows PowerShell 5.1이다.
  - `ops\env.ps1`: PATH와 툴체인 확인
  - `tools\cargo.ps1`과 `tools\lib\tokens.ps1`: 빌드 자리, 작업 수 2, 디스크 문턱. `Add-Type`으로 C#(`tools\lib\TokenNative.cs`)을 올린다
  - `ops\worktree.ps1 -Action Hook`: 커밋 hook 설치
- 처음 준비는 스크립트가 없다. `docs\process\setup.md` 10절의 손 명령(PowerShell 꼴)뿐이다.
- PowerShell을 못 쓰는 PC에서는 저장소를 받아도 준비하고 빌드할 길이 없다. 예: 실행 정책이나 AppLocker가 스크립트를 막음, 제한 언어 모드가 `Add-Type`을 막음.
- 주도 세션이 본 바로는 빌드 자체는 PowerShell을 부르지 않는다. 대상은 cargo, rustc, MSVC 링커, gpui의 셰이더 컴파일이다.
  - 작업공간 크레이트에는 `build.rs`가 없다.
  - `gpui_windows`의 `build.rs`는 `where.exe`와 Windows SDK 위치로 `fxc.exe`를 찾는다.
  - 이 확인은 수용 기준 7에서 다시 본다.

## 목표

명령 프롬프트(`cmd.exe`)만 있는 Windows 10/11 x64 PC에서 저장소를 받은 뒤 셋을 할 수 있다.

1. `ops\setup.cmd`: 필요조건을 확인하고, 저장소가 할 수 있는 준비를 한다.
2. `ops\env.cmd`: 셸을 준비한다.
3. `tools\cargo.cmd`: 빌드 규칙대로 cargo를 돌린다. 앱을 빌드하고, 시험하고, 띄울 수 있다.

PowerShell이 있는 PC의 지금 길(`env.ps1`, `cargo.ps1`, gate)은 그대로 동작한다.

## 판단 (주도 세션)

1. **입구 이름.** 목표의 셋이다(`ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`).
2. **PowerShell에 남는 것.**
   - gate(`tools\gate.ps1`), 자체 시험(`tools\test-gate.ps1`), `ops\worktree.ps1`은 PowerShell에 남는다.
   - 꾸러미 절차(에이전트, 주도 세션의 인수와 병합)는 이 PC에서 PowerShell로 한다.
   - cmd만 있는 PC에서 되는 것은 준비, 빌드, 시험, 실행이다. 문서가 그 경계를 적는다.
3. **`.cmd` 실행 규칙.**
   - `AGENTS.md` 4절과 `quality-rules.md` WU-2의 금지는 그대로 둔다. 제품이 자식 프로세스로 `.cmd`·`.bat`를 띄우는 것과 에이전트가 그 밖의 셸 스크립트를 실행하는 것을 막는 규칙이다.
   - 허용하는 것: 저장소의 `ops\*.cmd`, `tools\*.cmd`를 사람이 실행하는 것. 그 시험과 확인에서 `cmd.exe`로 실행하는 것.
   - 이 허용을 `AGENTS.md`(4절의 그 줄, 6절 환경)와 WU-2의 확인 칸에 적는 것은 이 꾸러미의 일이다. `Instruction-Rev`를 17로 올린다.
   - 이 꾸러미의 에이전트는 이 판단에 따라 자기가 쓴 `.cmd`를 시험과 확인에서 실행해도 된다.
4. **`.cmd` 파일의 바이트.**
   - ASCII만 쓰고, 줄 끝은 CRLF다. cmd.exe의 일괄 파일 해석이 LF만 있는 줄에서 레이블을 잘못 찾는 일이 알려져 있다.
   - 저장소의 다른 소스는 LF 그대로다.
   - gate의 형식 단계가 이것을 확인한다.
   - `AGENTS.md` 7절의 "소스는 LF다"에 이 예외를 적는다.
5. **빌드 자리는 하나다.**
   - 이 PC에서 PowerShell 쪽과 cmd 쪽을 섞어 써도, 모든 worktree를 합쳐 둘이다.
   - 두 쪽의 규칙이 같다: 작업 수 2, `CARGO_INCREMENTAL=0`, 디스크 문턱 30 GB, 기다림 60분과 주인 표시, 자리 없이 도는 하위 명령.
   - 같은 값이 두 곳에 적히면 gate나 자체 시험이 두 값이 같은지 확인한다.
6. **`setup.cmd`가 하는 것과 하지 않는 것.**
   - 인자 없이 부르면 아무것도 바꾸지 않는다. 확인하고 할 일을 찍기만 한다.
   - 바꾸는 모드에서만 하는 것:
     - rustup이 이미 있을 때, 고정 툴체인 `1.98.1-x86_64-pc-windows-msvc`와 rustfmt·clippy를 `--no-self-update`로 설치한다. 이유는 `setup.md` 10절의 주의다.
     - 저장소 뿌리에 rustup override를 건다.
     - git 로컬 설정을 한다(`setup.md` 3절의 넷).
     - hook을 설치한다. 결과가 `worktree.ps1 -Action Hook`과 같은 바이트여야 한다.
   - 하지 않는 것:
     - rustup, git, Visual Studio(MSVC C++ 빌드 도구), Windows SDK의 설치. 없으면 무엇이 없고 무엇을 설치하면 되는지 적고 0이 아닌 코드로 끝난다.
     - 기계 기본 툴체인의 변경
     - rustup 스스로의 갱신
     - 인터넷 내려받기
   - cargo-deny는 gate에만 필요하다. 있는지만 알린다.

## 필독

- `AGENTS.md` 전체
- `docs\process\setup.md` 전체. `docs\process\lead.md`는 6절과 16절
- `tools\README.md`의 절: Commands, Build tokens, Worktrees and hook, Self-tests
- 스크립트: `ops\env.ps1`, `tools\cargo.ps1`, `tools\lib\tokens.ps1`, `tools\lib\TokenNative.cs`, `ops\worktree.ps1`의 Hook 동작
- `tools\gate.ps1`의 형식 단계(`Test-SourceFormat`), `tools\test-gate.ps1`의 빌드 자리·hook 시험
- `docs\architecture\quality-rules.md` 2장(설정)과 6장(WU)
- `docs\adr\README.md`(결정 기록의 꼴)

## 수용 기준

1. **`env.cmd`.**
   - 덮는 override가 있는 worktree에서 cmd로 부르면 `env.ps1`과 같은 꼴의 OK 줄을 찍는다.
   - 부른 cmd 세션에 남는 것: cargo bin 폴더가 PATH 맨 앞, `GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`.
   - `env.ps1`이 멈추는 경우마다 이유 한 줄과 0이 아닌 종료 코드로 멈춘다:
     - cargo.exe가 없음
     - `CARGO_TARGET_DIR`이 설정됨
     - `RUSTUP_TOOLCHAIN`이 설정됨
     - 현재 폴더를 덮는 override가 없음. 이때 rustc를 띄우지 않는다
     - 틀린 툴체인
   - 경우마다 자체 시험이 있다.
2. **`cargo.cmd`.**
   - `cargo.ps1`과 규칙이 같다:
     - 짓는 하위 명령에 `-j 2`를 넣는다.
     - 다른 `-j`/`--jobs` 값과 `+toolchain`은 거부한다. 거부하면 `[cargo.cmd] REFUSED: <이유>`를 찍고 종료 코드 2로 끝난다.
     - `CARGO_INCREMENTAL=0`
     - 짓지 않는 하위 명령은 자리 없이 돈다.
     - 디스크 문턱
     - 종료 코드는 cargo의 것이다.
   - 공백이나 한글이 든 인자와 `--` 뒤의 인자가 바뀌지 않고 cargo에 간다.
   - 자체 시험이 fixture 작업공간에서 `cmd.exe`로 확인한다.
3. **자리의 공유.** 자체 시험이 넷을 보인다.
   - (a) cmd 쪽과 PowerShell 쪽 주인이 섞여도, 자리를 가진 빌드가 동시에 둘을 넘지 않는다.
   - (b) 어느 쪽 주인이든 끝난 뒤에 자리가 영영 잡힌 채로 남지 않는다. 정상 종료, 오류, 프로세스 트리 없이 강제 종료한 경우를 다 본다.
   - (c) 자리가 비어 보이는 동안 그 자리 주인의 빌드는 돌지 않는다. `tools\README.md` "Build tokens"의 job 규칙과 같은 성질이다.
   - (d) 기다리는 동안 주인을 찍는다.
4. **`setup.cmd`.**
   - 인자 없이 부르면 아무것도 바꾸지 않는다. 필요조건마다 있음/없음과 할 일을 한 줄씩 찍는다.
     - git, rustup, 고정 툴체인과 구성 요소, MSVC 링커, Windows SDK의 `fxc.exe`
     - 저장소 뿌리의 override, git 로컬 설정 넷, hook
     - cargo-deny(알림만)
   - 바꾸는 모드는 판단 6의 "바꾸는 모드에서만 하는 것"만 한다. 이미 맞는 것은 건드리지 않는다.
   - 모두 갖춰지면 종료 코드 0, 남은 것이 있으면 0이 아니다.
   - 자체 시험:
     - 바꾸지 않는 모드의 출력과, 시험 전후에 아무것도 바뀌지 않았음
     - fixture 저장소에서 git 로컬 설정과 hook 설치
     - rustup을 바꾸는 갈래는 아래 제약대로 실행하지 않는다. 그 갈래는 찍는 할 일로 시험한다.
5. **PowerShell 없이.**
   - `.cmd`와 그것이 부르는 것 어디에서도 powershell.exe나 pwsh를 띄우지 않는다.
   - 자체 시험은 PowerShell 폴더를 뺀 PATH로 cmd 스크립트를 돌린다.
   - PowerShell을 부르지 않는다는 것을 gate나 자체 시험이 확인한다.
6. **gate.**
   - 형식 단계가 `.cmd` 파일의 ASCII와 CRLF를 확인한다.
   - 자체 시험이 어긋난 fixture로 실패를 본다.
   - 다른 소스의 LF 규칙은 그대로다.
7. **실제 저장소에서.**
   - 자기 worktree에서 `cmd.exe`만으로 `env.cmd` → `cargo.cmd` 차례로 작은 크레이트 하나의 시험이 돈다. 예: `test -p hbs_text`. 출력 요약을 보고에 붙인다.
   - 앱 전체의 release 빌드는 주도 세션이 인수 때 한다.
   - 빌드 경로가 PowerShell을 부르지 않는다는 문제 절의 확인을 다시 본다. 본 곳과 결과를 보고에 적는다.
8. **문서.**
   - `tools\README.md`: 입구 표와 명령, 자리 공유, `.cmd` 바이트 규칙
   - `docs\process\setup.md`:
     - 4·6·10절에 cmd 꼴
     - cmd만 있는 PC에서 되는 것과 안 되는 것
     - 처음 준비 순서
   - `AGENTS.md`: 판단 3·4, `Instruction-Rev` 17
   - `docs\adr\0044-build-from-cmd.md`와 `docs\adr\README.md` 색인. 소유자 지시와 판단 1~6
   - 필요하면 `docs\process\lead.md`
9. **gate와 자체 시험.** 핵심 gate PASS. `tools\test-gate.ps1` PASS. 마지막 줄을 원문 그대로 붙인다.

## 추측 금지와 제약

- **이 PC의 실제 상태를 바꾸지 않는다.**
  - 대상: rustup의 툴체인과 override, 기계 기본 툴체인, `D:\hbstudio\.git`의 설정과 hook 설치본.
  - `setup.cmd`의 바꾸는 모드를 이 저장소나 어느 worktree에도 실행하지 않는다.
  - 바꿔도 되는 것: 자기 `target\` 아래 fixture 저장소의 git 설정과 hook.
  - fixture 폴더에도 rustup override를 걸지 않는다. rustup 홈에 쓰이기 때문이다.
- **새로 설치해야 하는 것에 기대지 않는다.**
  - 쓸 수 있는 것: Windows에 기본으로 있는 것, 필요조건(git, rustup·cargo, MSVC 빌드 도구, Windows SDK), 이 저장소가 그것들로 만드는 것.
  - 새 크레이트가 필요하거나 뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`을 바꿔야 하면 멈추고 보고한다.
- **필요조건 확인은 빌드가 실제로 찾는 길과 같아야 한다.** 다른 길로 찾아 "있음"이라 하지 않는다.
- **설정을 새로 만들지 않는다.** 위치는 `env.ps1`처럼 고정 위치(`%USERPROFILE%\.cargo\bin`)다. 새 환경 변수 설정과 fallback 경로를 만들지 않는다(`quality-rules.md` 2장).
- **PowerShell 길의 동작을 바꾸지 않는다.** 예외는 자리 공유에 필요한 변경이다. 바꾼 것은 보고에 적는다.
- **범위 파일에 없는 새 파일이 필요하면** 그 경로를 적고 `status: blocked`로 멈춘다. 주도 세션이 범위를 넓힌다.
- **띄우지 않는 것:** GUI, 화면 도구, 실장비. 쓰지 않는 곳: `%LOCALAPPDATA%\hbstudio` 아래.

## 보고

`D:\hbstudio-wt\coord\packages\ENV-CMD\report.md`
