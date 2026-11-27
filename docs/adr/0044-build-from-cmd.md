# ADR 0044: 명령 프롬프트(cmd.exe)만 있는 PC에서의 준비와 빌드

PowerShell을 쓸 수 없는 PC에서 저장소를 받아 준비하고 빌드하는 길을 정한다. `ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`가 왜 있는지, 무엇이 PowerShell에 남는지, `.cmd` 파일의 실행과 바이트 규칙이 왜 그런지 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 구현은 꾸러미 ENV-CMD | 2026-11-27 | 소유자(지시), 주도 세션(판단 1~6) | 소유자 지시(2026-11-27). 지시 `D:\hbstudio-wt\coord\packages\ENV-CMD\brief.md`의 "판단" 1~6 |

## 맥락

- 소유자 지시(2026-11-27, 말 그대로): "powershell 뿐만아니라 powershell을 못쓰고 cmd만 쓸수있는 환경에서도 빌드및 환경세팅 가능하도록 해줘."
- 그때까지 준비와 빌드의 도구는 모두 Windows PowerShell 5.1이었다: `ops\env.ps1`(PATH와 툴체인 확인), `tools\cargo.ps1`과 `tools\lib\tokens.ps1`(빌드 자리, 작업 수 2, 디스크 문턱. `Add-Type`으로 `tools\lib\TokenNative.cs`의 잡 객체를 올린다), `ops\worktree.ps1 -Action Hook`(커밋 hook 설치). 처음 준비는 `docs\process\setup.md` 10절의 손 명령뿐이었다.
- 실행 정책이나 AppLocker가 스크립트를 막거나 제한 언어 모드가 `Add-Type`을 막는 PC에서는 저장소를 받아도 준비하고 빌드할 길이 없었다.
- 빌드 자체는 PowerShell을 부르지 않는다. 작업공간 크레이트에는 `build.rs`가 없다. `gpui_windows`의 `build.rs`는 release 빌드에서 `where.exe`와 레지스트리의 Windows SDK 위치로 `fxc.exe`를 찾는다(꾸러미 ENV-CMD가 의존 그래프의 빌드 스크립트와 빌드 의존을 다시 확인했다).

## 결정

1. **입구는 셋이다.** `ops\setup.cmd`(필요조건 확인과 저장소가 할 수 있는 준비), `ops\env.cmd`(셸 준비), `tools\cargo.cmd`(빌드 규칙대로 cargo를 돌린다). PowerShell이 있는 PC의 지금 길(`env.ps1`, `cargo.ps1`, gate)은 그대로다.
2. **PowerShell에 남는 것.** gate(`tools\gate.ps1`), 자체 시험(`tools\test-gate.ps1`), `ops\worktree.ps1`. 꾸러미 절차(에이전트, 주도 세션의 인수와 병합)는 이 PC에서 PowerShell로 한다. cmd만 있는 PC에서 되는 것은 준비, 빌드, 시험, 실행이고, `docs\process\setup.md` 11절이 그 경계를 적는다.
3. **`.cmd` 실행 규칙.** `AGENTS.md` 4절과 `quality-rules.md` WU-2의 금지는 그대로다. 제품이 자식 프로세스로 `.cmd`·`.bat`를 띄우는 것과 에이전트가 그 밖의 셸 스크립트를 실행하는 것을 막는다. 허용하는 것은 저장소의 `ops\*.cmd`, `tools\*.cmd`를 사람이 실행하는 것과, 그 자체 시험과 확인에서 `cmd.exe`로 실행하는 것이다. `AGENTS.md`(4절, 6절)와 WU-2의 확인 칸에 적고 `Instruction-Rev`를 17로 올린다.
4. **`.cmd` 파일의 바이트.** ASCII만 쓰고 줄 끝은 CRLF다. 다른 소스는 LF 그대로다. gate의 형식 단계가 확인한다. `AGENTS.md` 7절과 LN-5에 이 예외를 적는다.
5. **빌드 자리는 하나다.** 이 PC에서 PowerShell 쪽과 cmd 쪽을 섞어 써도 모든 worktree를 합쳐 둘이다. 두 쪽의 규칙이 같다: 작업 수 2, `CARGO_INCREMENTAL=0`, 디스크 문턱 30 GB, 기다림 60분과 주인 표시, 자리 없이 도는 하위 명령. 같은 값이 두 곳에 적히면 gate나 자체 시험이 두 값이 같은지 확인한다.
6. **`setup.cmd`가 하는 것과 하지 않는 것.** 인자 없이 부르면 바꾸지 않고 확인과 할 일만 찍는다. `apply`에서만: rustup이 이미 있을 때 고정 툴체인 `1.98.1-x86_64-pc-windows-msvc`와 rustfmt·clippy를 `--no-self-update`로 설치하고, 저장소 뿌리에 rustup override를 걸고, git 로컬 설정 넷을 하고, hook을 `worktree.ps1 -Action Hook`과 같은 바이트로 설치한다. rustup, git, Visual Studio(MSVC C++ 빌드 도구), Windows SDK를 설치하지 않고, 기계 기본 툴체인을 바꾸지 않고, rustup 스스로를 갱신하지 않고, 인터넷에서 내려받지 않는다(툴체인은 rustup이 받는다). 없는 것은 무엇을 설치하면 되는지 적고 0이 아닌 코드로 끝난다. cargo-deny는 gate에만 필요하므로 있는지만 알린다.

## 근거

- 판단 1~6은 주도 세션이 지시에 적은 그대로다. 지시가 든 이유: `.cmd`를 LF로 두면 cmd.exe의 일괄 파일 해석이 레이블을 잘못 찾는 일이 알려져 있다(판단 4). 자리가 둘인 것은 이 PC의 메모리와 디스크 때문이고, 쪽마다 둘이면 넷이 돈다(판단 5). `--no-self-update`는 `setup.md` 10절의 주의(rustup이 스스로 갱신하는 도중에 cargo를 불러 프록시가 0바이트로 남은 일)에서 온다(판단 6).
- 고르지 않은 안은 지시에 적혀 있지 않다. 꾸러미가 구현에서 고른 것:
  - cmd.exe에는 잡 객체도, 닫으면 지워지는 파일도 없다. 그래서 `tools\cargo.cmd`의 자리 규칙은 `tools\lib\TokenNative.cs`에 둔 도우미(클래스 `CargoCmd`, `HBS_CARGO_EXE`를 정의할 때만 컴파일된다)가 지키고, `cargo.cmd`가 Windows의 .NET Framework 4 C# 컴파일러(`Add-Type`이 쓰는 그것)로 `target\hbs-tools\hbs-cargo.exe`를 짓는다. 새로 설치하는 것이 없고, 잡 객체 코드는 PowerShell 쪽과 같은 소스다.
  - PowerShell 쪽(`tokens.ps1`)을 이 도우미로 옮기지 않았다. 지시가 PowerShell 길의 동작을 바꾸지 않게 했기 때문이다. 그래서 자리 규칙은 두 곳에 있고, 자체 시험이 값과 계획이 같은지, 한쪽 주인의 기록을 다른 쪽이 읽는지 본다.
  - 자리 없이 도는 하위 명령은 `cargo.cmd`가 직접 cargo를 띄운다. 도는 도우미의 exe가 `target\` 안에 있으면 `cargo clean`이 그것을 지우지 못하기 때문이다.
  - `setup.cmd`의 확인은 빌드가 찾는 길을 따른다: MSVC 링커는 고정 툴체인의 rustc에게 시험 프로그램을 링크하게 해서 보고(rustc가 `link.exe`와 Windows SDK 라이브러리를 스스로 찾는다), `fxc.exe`는 `gpui_windows`의 빌드 스크립트가 찾는 차례대로 본다.

## 결과

- 새 파일: `ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`. 바뀐 것: `tools\lib\TokenNative.cs`(도우미), `tools\gate.ps1`(형식 단계의 `.cmd` 규칙), `tools\test-gate.ps1`(cmd.exe 입구의 자체 시험), 문서(`tools\README.md`, `docs\process\setup.md` 11절, `AGENTS.md`, `quality-rules.md`, `docs\process\lead.md`).
- 자리 공유 때문에 PowerShell 쪽도 둘이 바뀌었다. `tools\lib\tokens.ps1`의 `Get-HbsTokenDir`가 git의 답을 콘솔 코드 페이지가 아니라 UTF-8로 읽는다(경로가 ASCII가 아닌 저장소에서 두 쪽이 같은 자리 폴더를 쓰도록). 하위 명령 앞의 `-V`, `--version`, `-h`, `--help`, `--list`를 대소문자를 가려 비교한다(그 전에는 `cargo.ps1 -v build`가 `-v`를 `-V`로 읽어 자리 없이 빌드했다).
- 자리 규칙의 값이 두 곳에 있다. 하나를 바꾸는 꾸러미는 `tools\lib\tokens.ps1`과 `tools\lib\TokenNative.cs`를 함께 범위에 넣는다. 자체 시험이 어긋남을 잡는다.
- 남는 한계: `ops\env.cmd`와 `ops\setup.cmd`는 rustup과 git의 답을 콘솔 코드 페이지로 읽는다(`ops\env.ps1`, `ops\worktree.ps1`과 같다). 경로에 ASCII가 아닌 글자가 있는 저장소에서는 override 확인과 hook 위치가 맞지 않을 수 있고, 그때는 거부하거나 `missing`으로 찍는다.
- cmd만 있는 PC에서 gate를 돌릴 수 없다. 그 PC의 변경은 이 PC에서 꾸러미 절차로 확인한다.

## 대체하는 기록

없다. `AGENTS.md` 4절과 WU-2의 금지에 예외 하나를 더할 뿐, 그 금지를 대체하지 않는다.
