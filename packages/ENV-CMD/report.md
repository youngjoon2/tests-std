# ENV-CMD 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 16(이 꾸러미가 17로 올림) | package: ENV-CMD | status: done
- branch: pkg/ENV-CMD | commit: 203ba218c7f7c72ff18e9e7d9cbd517637a59c1b | gate: PASS

## 변경 요약

- 새 파일
  - `ops\setup.cmd`: 필요조건 확인(인자 없음)과 `apply`. 줄마다 `ok`, `missing`, `unchecked`, `info`와 할 일을 찍는다.
  - `ops\env.cmd`: `env.ps1`과 같은 확인을 같은 차례로 하고 같은 OK 줄을 찍는다.
  - `tools\cargo.cmd`: `cargo.ps1`과 같은 규칙으로, 같은 두 빌드 자리에서 cargo를 돌린다.
  - `docs\adr\0044-build-from-cmd.md`
- `tools\lib\TokenNative.cs`: `#if HBS_CARGO_EXE` 안에 `cargo.cmd`의 도우미 `CargoCmd`를 넣었다(계획, 자리, 주인 기록, 낡은 자리, 디스크 문턱, cargo 실행). `Add-Type`은 이 기호를 정의하지 않으므로 PowerShell 쪽에서 컴파일되는 것은 전과 같다(잡 객체 `BuildJob`). 잡 객체 코드는 두 쪽이 같은 소스를 쓴다.
- `tools\gate.ps1`: 형식 단계가 `.cmd`(대소문자 무관, 모든 폴더)의 ASCII와 CRLF를 본다. 따로 있는 LF나 CR, 127 넘는 바이트가 실패다. `tools/policy/`와 `ops/hooks/`의 LF 규칙보다 `.cmd` 규칙이 먼저다.
- `tools\lib\tokens.ps1`(자리 공유에 필요한 PowerShell 쪽 변경 둘)
  - `Get-HbsTokenDir`: git의 답을 콘솔 코드 페이지가 아니라 UTF-8로 읽는다. 그래서 경로가 ASCII가 아닌 저장소에서도 두 쪽이 같은 자리 폴더를 쓴다.
  - `Get-HbsCargoPlan`: 하위 명령 앞의 `-V`, `--version`, `-h`, `--help`, `--list`를 `-cin`으로 비교한다. 전에는 `-in`이 `-v`(`--verbose`)를 `-V`로 읽어서 `cargo.ps1 -v build`가 자리 없이 빌드했다.
- `tools\test-gate.ps1`: 새 시험 58건(아래).
- 문서
  - `tools\README.md`: 입구 표, Commands의 cmd 꼴, 형식 단계 행, Build tokens의 공유, 새 절 "cmd.exe entries", Hook, Self-tests
  - `docs\process\setup.md`: 1, 4, 5, 6, 10절에 cmd 꼴. 새 11절(되는 것과 안 되는 것, 처음 준비 순서)
  - `AGENTS.md`: Rev 17, 4절의 예외, 6절, 7절의 CRLF 예외
  - `quality-rules.md`: WU-2 확인 칸, LN-5, LN-7, AR-1
  - `lead.md` 6절
  - `docs\adr\README.md`의 색인
- 범위에 있지만 바꾸지 않은 것: `ops\env.ps1`, `ops\worktree.ps1`, `ops\hooks\pre-commit`, `tools\cargo.ps1`.

## 수용 기준별 근거

1. **`env.cmd`.** 자체 시험이 cmd.exe로 돌린다(가짜 프로필의 대역 rustup·rustc).
   - `env-cmd-ok-below-the-override`: override 아래 폴더에서 OK 줄이 나온다. cargo bin이 PATH 맨 앞이고 `GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`가 남는다.
   - `env-cmd-cargo-bin-first-once`: 두 번 불러도 cargo bin은 맨 앞에 한 번만 있다.
   - 멈춤마다 시험이 있다. 이유 한 줄과 종료 코드 1을 보인다.
     - `env-cmd-no-cargo`
     - `env-cmd-target-dir-set`
     - `env-cmd-rustup-toolchain-set`
     - `env-cmd-no-covering-override`: rustc를 띄우지 않는다. 저장소 경로의 문자열 접두어일 뿐 부모 폴더가 아닌 항목과, 툴체인이 다른 부모는 덮지 않는다.
     - `env-cmd-wrong-toolchain`
     - `env-cmd-rustc-fails`
   - `env-cmd-refusal-leaves-the-session`: 멈춘 뒤 PATH와 git 변수가 그대로다.
   - `env-cmd-real-toolchain`: 실제 툴체인에서 OK 줄이 나온다.
2. **`cargo.cmd`.**
   - `cargo-cmd-arguments-unchanged`: 공백, 한글, 따옴표가 든 인자와 `--` 뒤의 인자가 그대로 간다. `-j 2`는 하위 명령 뒤에 들어간다. `CARGO_BUILD_JOBS=2`, `CARGO_INCREMENTAL=0`이다.
   - `cargo-cmd-exit-code-is-cargos`: 종료 코드는 cargo의 것이다(7).
   - `cargo-cmd-verbose-build-takes-a-slot`
   - `cargo-cmd-no-slot-{fmt,metadata,clean}`: 자리 없이 인자 그대로 돈다.
   - `cargo-cmd-refusals`: `-j 4`, `-j4`, `--jobs=3`, `+nightly`, 인자 없음, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`. 모두 `[cargo.cmd] REFUSED: …` 한 줄, 종료 코드 2이고 cargo가 뜨지 않는다.
   - `cargo-cmd-rebuilds-a-changed-helper`, `cargo-cmd-helper-that-does-not-compile`
   - 실제 cargo로 fixture 작업공간에서 본다.
     - `cargo-cmd-real-run-arguments`: 프로그램이 `a b`, 한글, `--`, `--x`를 그대로 받는다.
     - `cargo-cmd-real-test`
     - `cargo-cmd-real-clean-removes-target`
   - `cargo-plan-same-on-both-sides`: 57개 인자 목록에서 두 쪽이 같은 계획과 같은 거부를 낸다.
   - `cargo-rules-same-on-both-sides`: 두 쪽의 값이 같다.
3. **자리의 공유.**
   - (a) `cmd-and-ps1-holders-share-the-slots`: `.ps1` 주인 하나와 cmd 주인 하나가 두 자리를 잡는다. `ps1-side-waits-for-a-cmd-holder`: 셋째인 `.ps1`은 1초 만에 끝나며 두 주인을 이름으로 든다. `cmd-side-waits-and-names-the-holders`: 셋째인 cmd는 기다리고, 대역 빌드가 뜨지 않는다.
   - (b) `cmd-side-takes-a-slot-when-one-ends`: 정상 종료 뒤 자리를 잡는다. 오류 종료는 `cargo-cmd-exit-code-is-cargos`와 `cargo-ps1-error-releases-its-slot`, 강제 종료는 `cmd-killed-helper-ends-its-build`가 본다. 끝에 `cmd-and-ps1-slots-all-released`가 자리가 하나도 남지 않았음을 본다. `.ps1` 쪽 강제 종료는 기존 `tokens-killed-holder-ends-its-build`가 본다.
   - (c) `cmd-killed-helper-ends-its-build`: 도우미를 프로세스 트리 없이 죽이면 대역 빌드가 함께 끝나고, 그 뒤에야 자리가 비어 `.ps1` 쪽이 잡는다.
   - (d) 위 두 대기 시험이 주인(pid, worktree, 명령)을 찍는 것을 본다.
   - 도우미의 자리 규칙은 프로세스 안에서도 본다: `helper-tokens-*` 9건(`.ps1` 쪽 시험과 같은 경우)과 `tokens-owner-records-read-on-both-sides`.
4. **`setup.cmd`.**
   - `setup-cmd-check-lines`: 인자 없이 부르면 항목마다 한 줄이 차례대로 나오고 할 일이 붙는다. 종료 코드 1이다.
   - 아무것도 바꾸지 않는다.
     - `setup-cmd-check-changes-nothing`: fixture의 git 설정, hook, rustup의 override와 툴체인 목록이 시험 전후에 같다.
     - `setup-cmd-check-real-toolchain`: 실제 툴체인에서도 같다. 링커 확인이 `ok`이고 override의 할 일이 찍힌다.
     - `setup-cmd-check-this-repository-changes-nothing`: 이 저장소에서도 같다. 종료 코드가 줄의 결과와 맞는다.
   - `setup-cmd-apply-git-settings-hook-and-toolchain`: fixture 저장소에서 빠진 git 설정 셋과 hook을 설치한다. 툴체인 설치 명령은 대역 rustup에만 닿는다(인자를 정확히 본다). 툴체인이 없으므로 override는 걸지 않는다.
   - `setup-cmd-apply-sets-only-what-is-missing`: 툴체인이 있으면 `override set 1.98.1-x86_64-pc-windows-msvc --path <뿌리>`만 한다. 맞는 것은 건드리지 않는다. 링커 확인이 고정 툴체인을 `+`로 쓰는지 본다.
   - `setup-cmd-hook-bytes-as-worktree-ps1`: 설치한 hook이 `worktree.ps1 -Action Hook`이 설치한 것과 같은 바이트다.
   - `setup-cmd-refuses-other-arguments`
   - rustup을 바꾸는 갈래는 실제 rustup에 실행하지 않았다. 찍는 할 일과 대역이 받은 인자로 시험했다.
5. **PowerShell 없이.**
   - cmd 쪽 시험은 모두 PowerShell 폴더를 뺀 PATH로 돈다. 그 PATH 맨 앞에는 기록용 대역 `powershell.exe`, `pwsh.exe`를 둔 폴더가 있다.
   - `cmd-path-finds-only-the-trap`: `where`가 그 대역만 찾는다.
   - `cmd-scripts-start-no-powershell`: 모든 시험이 끝난 뒤 대역이 한 번도 뜨지 않았다.
   - `cmd-scripts-name-no-powershell`: `.cmd` 셋과 도우미 소스의 `HBS_CARGO_EXE` 구역에 powershell이나 pwsh라는 이름이 없다.
6. **gate.**
   - `format-cmd-crlf-and-ascii`: 따로 있는 LF, 따로 있는 CR, 한 줄만 LF인 파일, 한글 바이트, `.CMD`, CRLF인 `.ps1`이 실패한다.
   - `format-cmd-well-formed-pass`: 같은 실행에서 바른 `.cmd`(`tools/policy/notes.cmd` 포함)는 보고되지 않는다.
   - `format-cmd-passes`: 바른 `.cmd`(끝 줄바꿈 없는 것 포함)로 핵심 gate가 PASS다.
   - 다른 소스의 LF는 기존 `format-crlf`가 본다.
7. **실제 저장소에서.**
   - 자기 worktree에서 PowerShell 폴더를 뺀 PATH로 `cmd.exe /d /s /c "(where powershell.exe pwsh.exe …) & ops\env.cmd && tools\cargo.cmd test -p hbs_text --all-features"`를 돌렸다. 종료 코드 0, 7초였다.

     ```
     [no powershell.exe or pwsh.exe on PATH]
     hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\n1
     [tokens] slot-1 of 2 taken; free space 432.5 GB
     > cargo test -j 2 -p hbs_text --all-features
     test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
     test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
     ```

     (`--all-features` 없이 돌린 처음 실행은 크레이트의 `compile_error!`(fixtures 필요)로 101이었다. 크레이트의 요구대로다.)
   - 빌드 경로를 다시 확인했다. `cargo metadata --filter-platform x86_64-pc-windows-msvc --all-features`의 해석 그래프에 패키지가 450개 있다. 빌드 스크립트 45개, proc-macro 37개, 빌드 의존 9종(autocfg, built, cc, cfg_aliases, embed_resource, rustc_version, rustversion_compat, version_check, windows_registry)이다.
     - 작업공간 크레이트의 빌드 스크립트는 0개다.
     - 그래프의 모든 패키지 `.rs`에서 `powershell|pwsh`를 찾았다. 빌드 스크립트·proc-macro·빌드 의존에는 PowerShell을 띄우는 코드가 없다.
       - 띄우는 곳은 `gpui_util::get_powershell` 하나다. `gpui_windows/src/platform.rs`가 앱 실행 중(재시작)에 쓰며, 빌드가 아니다.
       - 나머지는 winapi와 windows의 상수 이름, `which`의 주석이다.
     - 빌드 스크립트와 빌드 의존에서 `.bat`, `.cmd`, `cmd.exe`도 찾았다. cc와 libc의 것은 emscripten 대상 전용(`emcc.bat`)이고 cc의 `.cmd`는 Android 대상이다. 이 대상(msvc)에서는 지나지 않는다.
     - `gpui_windows/build.rs`(Apache-2.0)는 release에서만(`not(debug_assertions)`) 셰이더를 컴파일한다. `fxc.exe`는 `GPUI_FXC_PATH` → `where.exe fxc.exe` → 레지스트리 `HKLM\SOFTWARE\WOW6432Node\Microsoft\Microsoft SDKs\Windows\v10.0` `InstallationFolder`의 `bin\<최고 판>\x64\fxc.exe` 차례로 찾는다. `setup.cmd`가 같은 차례로 본다.
   - 앱 전체 release 빌드는 하지 않았다(주도 세션의 인수 몫).
8. **문서.** 변경 요약에 적은 그대로다. 새로 넣은 상대 링크는 모두 풀린다(확인함).
9. **gate와 자체 시험.** 핵심 gate PASS(아래). `tools\test-gate.ps1`의 마지막 줄은 원문 그대로 `[test-gate] PASS (347 passed, 0 failed)`다. 커밋한 트리 그대로이며 새 시험 58건을 포함한다.

시험의 질(변이 확인). 편집 도구로 바꿔 보고 되돌렸다. 각 변이를 해당 시험이 잡았다.

| 바꾼 것 | 잡은 시험 |
|---|---|
| `env.cmd`의 접두어 비교에서 `\` 뺌 | `env-cmd-no-covering-override` |
| 도우미에서 `BuildJob.Hold`/`Release` 뺌 | `cmd-killed-helper-ends-its-build`(대역 빌드가 계속 돔) |
| `Get-HbsTokenDir`를 콘솔 코드 페이지 해독으로 | 비ASCII 경로 시험(예외로 실패. 이름 붙은 기록으로 잡도록 시험을 고침) |
| `setup.cmd`가 맞는 git 설정도 다시 씀 | `apply` 시험 둘 |
| `cargo.cmd`의 `CARGO_INCREMENTAL=1` | 인자 시험과 자리 없는 시험 셋 |
| 도우미의 멈춤 플래그 대소문자 무시 | `cargo-plan-same-on-both-sides`, `cargo-cmd-verbose-build-takes-a-slot` |

## 설계 결정과 이유

- **도우미를 C#으로, Windows의 csc로 짓는다.**
  - cmd.exe에는 잡 객체도, 닫으면 지워지는 파일도 없다.
  - 범위 안의 소스 파일은 `TokenNative.cs`뿐이고, 새로 설치하는 것에 기대지 않아야 한다. .NET Framework 4.8은 Windows 10/11의 구성 요소이고, `Add-Type`도 같은 csc를 쓴다.
  - 그래서 `TokenNative.cs`에 `#if HBS_CARGO_EXE` 구역을 두고, `cargo.cmd`가 `/noconfig /r:System.dll /r:System.Web.Extensions.dll /warnaserror+`로 `target\hbs-tools\hbs-cargo.exe`를 짓는다.
  - 주인 기록 JSON은 `JavaScriptSerializer`로 읽고 쓴다. PowerShell 5.1의 `ConvertTo/From-Json`과 같은 계열이다.
  - 다시 짓는 판단은 지을 때 둔 소스 사본과의 `fc /b`다. 출력 이름은 프로세스마다 따로라 같은 worktree에서 동시에 지어도 된다. 바꿔 넣기가 실패하면 다른 실행이 같은 빌드를 넣었는지 다시 보고, 아니면 거부한다.
- **PowerShell 쪽을 도우미로 옮기지 않았다.** 지시가 PowerShell 길의 동작을 바꾸지 않게 했다. 그래서 자리 규칙이 두 곳에 있다. 일치는 시험이 본다: 값, 57개 인자의 계획, 서로의 주인 기록 읽기, 섞인 주인. 두 곳에 같은 값을 적는 것은 판단 5가 예상한 꼴이다.
- **check와 run을 나눴다.**
  - 도는 exe가 `target\` 안에 있으면 `cargo clean`이 실패한다. 실측: "failed to remove file … 액세스가 거부되었습니다 (os error 5)", 종료 코드 101.
  - 그래서 자리가 필요 없는 하위 명령은 `cargo.cmd`가 직접 cargo를 띄운다. 이때 인자는 계획이 바꾸지 않은 그대로다. 실제 `cargo clean`이 `target\`을 지우는 시험이 있다.
  - 환경 변수 둘(`CARGO_BUILD_JOBS`, `CARGO_INCREMENTAL`)은 `cargo.cmd`가 두 길 모두에 앞서 한 번 정한다.
- **cargo는 고정 위치 `%USERPROFILE%\.cargo\bin\cargo.exe`다**(지시의 판단). 도우미는 git을 PATH 폴더의 `git.exe`로 찾는다(PowerShell 쪽의 `& git`에 해당). 인자는 C 런타임 규칙으로 하나씩 따옴표를 붙여 넘기고, 그 결과를 시험이 본다(`helper-command-line-quoting`, 실제 run).
- **`env.cmd`는 순수 cmd다.**
  - 경로에 공백이나 괄호가 있어도 되게, 도구 출력은 `for /f`의 자식 cmd가 `%%변수%%`를 펼치는 꼴로 읽는다. 접두어 비교는 길이를 재서 한다.
  - 거부하면 세션을 바꾸지 않는다(`endlocal & set …`은 성공에서만).
  - 종료 코드 확인을 위해 rustup과 rustc를 한 번씩 더 돌린다.
- **`setup.cmd`.**
  - MSVC 링커는 빌드가 실제로 찾는 길대로 본다. 고정 툴체인의 rustc(`+1.98.1-x86_64-pc-windows-msvc`)로 시험 프로그램을 링크해 보는 것이다. rustc가 `link.exe`와 SDK 라이브러리를 스스로 찾고, `+`라서 override가 없어도 툴체인 파일을 따르지 않는다.
  - 도구 출력은 `target\hbs-setup\`의 파일로 받아 읽는다. 따옴표 문제를 피하려는 것이다.
  - `unchecked`(필요한 것이 없어 확인하지 못함)도 갖춰지지 않은 것으로 센다. 모르는 것을 `ok`로 보이지 않는다.
  - `apply`는 같은 확인을 "고침 패스"로 다시 돌려 빠진 것만 고친다. override는 툴체인이 실제로 있을 때만 건다.
  - 필요조건 목록에 C# 컴파일러 줄을 더했다. `cargo.cmd`가 필요로 한다.
- **시험 설계.**
  - cargo, rustup, rustc 대역은 작은 C# 프로그램이다. 인자, 환경, 폴더를 기록하고 응답 파일대로 답한다. `USERPROFILE`을 가짜 프로필로 바꿔 넣는다.
  - fixture 저장소는 공백과 괄호가 든 폴더에 둔다.
  - 섞인 주인 시험은 사건(표식 파일, 출력 줄, 프로세스 종료)과 60초 기한으로 기다린다.
  - 도우미의 규칙은 fixture에서 지은 바로 그 exe를 바이트로 올려 프로세스 안에서도 시험한다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_view_settings (docs/architecture/quality-rules.md), hbs_workspace (docs/architecture/quality-rules.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 14 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1137 file(s) from 21 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 331 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

자체 시험: `[test-gate] PASS (347 passed, 0 failed)`

## 계약과 다른 점, 남은 것

- **새 `.cmd` 파일의 첫 바이트.** Write 도구는 LF로만 쓰고, Edit는 기존 파일의 CRLF를 지킨다. 그래서 세 파일만 PowerShell `[IO.File]::WriteAllBytes`로 11바이트 씨앗(`@echo off\r\n`)을 만들고, 내용은 모두 Edit로 썼다. 그 밖의 파일 변경과 변이 확인은 모두 편집 도구로 했다.
- **PowerShell 길의 변경 둘**(`Get-HbsTokenDir`의 UTF-8, 멈춤 플래그의 대소문자). 자리 공유에 필요한 변경으로 판단했다. 둘째는 `cargo.ps1 -v build`가 자리 없이 돌던 결함을 고친다.
- **"인터넷 내려받기를 하지 않는다"의 읽기.** 스크립트 스스로는 아무것도 내려받지 않는다. 판단 6이 시킨 `rustup toolchain install`은 rustup이 툴체인을 받는다. 문서에 그렇게 적었다.
- **`setup.cmd`의 확인 모드가 쓰는 곳.** `target\hbs-setup\`에 시험 프로그램과 도구 답 파일을 쓴다. PC의 준비 상태(rustup, git 설정, hook)는 바꾸지 않는다.
- **`GPUI_FXC_PATH`.** `setup.cmd`가 읽는다. gpui 빌드 스크립트가 찾는 길을 따르기 위해서다(새 설정이 아니다).
- **PATH의 cargo bin.** `env.cmd`는 cargo bin이 "맨 앞에 없을 때" 넣는다(기준 1). `env.ps1`은 "어디에도 없을 때" 넣는다. `env.ps1`은 바꾸지 않았다.
- **한계: ASCII가 아닌 저장소 경로.** `env.cmd`와 `setup.cmd`는 rustup과 git의 답을 콘솔 코드 페이지로 읽는다(`env.ps1`, `worktree.ps1`과 같다). 그래서 이런 경로에서는 override 확인과 hook 위치가 맞지 않을 수 있다. 그때는 거부하거나 `missing`으로 찍는다. 빌드 자리의 폴더는 두 쪽 모두 UTF-8로 읽는다(시험 있음).
- **한계: cmd.exe 특수 글자.** cmd.exe가 특별히 읽는 글자(`& | < > ^`)가 든 인자는 따옴표로 묶어야 한다. cmd의 `%*` 한계이고 문서에 적었다.
- **`.bat`.** CRLF 규칙은 지시대로 `.cmd`만 본다.
- **Ctrl+C.** 따로 다루지 않는다. 도우미가 끝나면 잡이 cargo를 끝낸다.
- **이번 핵심 gate의 선택.** `quality-rules.md`를 읽는 `hbs_view_settings`, `hbs_workspace`와, 해석하지 못한 읽기가 있는 `hbs_bench`가 선택돼 N 차선 `n1`에서 gpui가 빌드됐다. `target\`은 1.8 GB다.
- **자체 시험 시간.** cmd 쪽 시험이 약 50초 늘린다.
- **LC-2.** `gpui_windows`의 `build.rs`는 license 칸(Apache-2.0)을 확인한 뒤 열었다. `gpui_util`의 줄은 그래프 전체 검색 결과로 먼저 보였다. 그 뒤 확인한 license는 Apache-2.0이다. cc와 find-msvc-tools는 MIT OR Apache-2.0, which와 embed-resource는 MIT다. 가져온 코드는 없다.
- **정리.** 반복 실행용 하네스는 scratchpad에만 있다(커밋 안 함). `target\` 아래 내 임시 폴더는 지웠다.

## 의존성과 lock 변경

없음. 새 크레이트도, `Cargo.toml`·`Cargo.lock`·`layers.json` 변경도 없다. 도우미가 참조하는 `System.dll`, `System.Web.Extensions.dll`은 Windows의 .NET Framework 4에 들어 있다.

## 리드에게 요청

1. PowerShell 쪽 변경 둘(`Get-HbsTokenDir`, 멈춤 플래그)을 "자리 공유에 필요한 변경"으로 받을지 판정해 주십시오.
2. "인터넷 내려받기" 읽기와, 확인 모드가 `target\hbs-setup\`에 쓰는 것을 받을지 판정해 주십시오.
3. CRLF 규칙을 `.bat`에도 넓힐지 정해 주십시오. 지금 저장소에 `.bat`는 없습니다.
4. 인수 때 앱 전체 release 빌드를 cmd.exe에서 `ops\env.cmd`와 `tools\cargo.cmd build --release -p hbstudio`로 해 주십시오(기준 7). `setup.cmd`의 fxc 확인이 이 PC에서 `ok`인 것은 확인했습니다.
5. hook 원본은 바꾸지 않았으므로 병합 뒤 다시 설치할 필요는 없습니다.

REPORT ENV-CMD 203ba218c7f7c72ff18e9e7d9cbd517637a59c1b gate=PASS
