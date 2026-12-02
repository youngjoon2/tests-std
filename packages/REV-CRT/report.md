# REV-CRT 보고
- rev: 24 | package: REV-CRT | status: done
- branch: pkg/REV-CRT | commit: 9d37eb620d3ea078509b7febe5496d371d6ec59c | gate: PASS

## 변경 요약
- **정적 CRT(목표 1, 성공).** `.cargo\config.toml`에 다음 두 줄을 더했다.
  `[target.'cfg(target_env = "msvc")']`
  `rustflags = ["-C", "target-feature=+crt-static"]`
  그 글을 짓는 함수는 `tools\gate.ps1`의 `Format-VendorConfig`다. `tools\vendor.ps1`과 gate의 `vendor` 단계가 이 함수를 쓰므로, 설정 파일은 손으로 고치지 않고 그 함수로 다시 썼다. `vendor\`는 건드리지 않았다.
- **`ops\package-app.ps1`.** 4단계의 확인에서 파일 비교 뒤, `hbs.exe help` 앞에 새 검사를 넣었다. 풀린 사본의 모든 `.exe`와 `.dll`을 본다.
  - `Get-PeImports`가 PE 가져오기 표(데이터 디렉터리 1)와 지연 로드 표(13)를 읽는다. PE32와 PE32+를 다 읽는다.
  - `Test-RuntimeDll`이 런타임 DLL인지 가린다. 이름이 `vcruntime`, `msvcp1`, `msvcr1`, `concrt1`, `vccorlib1`, `ucrtbase`, `api-ms-win-crt-`로 시작하면 런타임 DLL로 본다. 대소문자는 가리지 않는다.
  - 가져오는 파일이 있으면 파일마다 가져오는 DLL을 한 줄씩 찍고, 이 줄로 끝난다: `[package-app] FAILED: <파일들> of target\dist\check\ import a DLL of the VC++ runtime or the UCRT (the C runtime is not linked statically); target\dist\check\ holds the unpacked copy.`
  - PE로 읽지 못하는 파일도 실패다: `the imports of ... cannot be read (<이유>)`
  - 통과하면 `(<n> executables, none imports a DLL of the VC++ runtime or the UCRT)` 줄을 찍는다.
- **`ops\package-app.cmd`.** 같은 자리에서 같은 검사를 하고 마지막 줄도 같다. 다만 cmd.exe에는 PE를 읽는 도구가 없어 `%SystemRoot%\System32\findstr.exe /i /l`로 파일 바이트 안에서 같은 이름을 찾는다. 가져오는 이름은 반드시 바이트 안에 있으므로 가져오기는 하나도 놓치지 않고, 더 엄격한 쪽이다. 필요한 Windows 프로그램 목록에 `findstr.exe`를 더했다. 줄 끝은 CRLF, 글자는 ASCII 그대로다.
- **`tools\test-gate.ps1`.**
  - 손 fixture의 설정 글을 새 글로 바꿨다.
  - `Get-PeImports`와 `Test-RuntimeDll`은 `ops\package-app.ps1`의 글에서 정의해 쓴다.
  - 손으로 PE를 만드는 `New-PeImage`를 더했다.
  - 새 사례 `runtime-imports-*`(일곱)와 `runtime-dll-names`를 더했다.
  - package-app 시험의 모든 빌드 산출 exe를 C# stand-in(가져오는 것은 `mscoree.dll`뿐)으로 바꿔 두고, 끝나면 원래대로 되돌린다.
  - 실패 사례를 셸마다 둘 더했다. `hbs-sim.exe`가 `VCRUNTIME140.dll`을 가져오는 경우와, 템플릿 폴더의 gdb 드라이버가 `api-ms-win-crt-runtime-l1-1-0.dll`을 지연 로드하는 경우다.
  - ps1에는 PE가 아닌 exe 사례를 하나 더했다.
- **문서.** `tools\README.md`(Vendored sources의 C 런타임 항목, Portable ZIP, 자체 시험, gate 판단), `docs\process\setup.md`(6절 C 런타임, 11절 표), `docs\manual\README.md`(다른 PC에 가져갈 ZIP), `docs\spec\functional-spec.md`, `docs\architecture\runtime.md`, `README.ko.md`.

## 수용 기준별 근거
- **앱 폴더의 모든 exe가 VC++ 런타임 DLL을 참조하지 않는다.** 이 PC에서 `ops\build-app.ps1`로 release를 정적 CRT로 지었다. 링커 경고는 없었다. 그 뒤 `Get-PeImports`로 9개 exe의 가져오기 표와 지연 로드 표를 모두 읽었다: `hbstudio`, `hbs`, `hbs-sim`, `hbs-driver-std`, `hbs_knowledge_mcp`, `hbs_control_mcp`, `templates\rsp_debugger\hbs-driver-gdb`, `templates\t32_debugger\hbs-driver-t32`, `packs\calc\bin\hbs-cmd-calc`.
  - 런타임 DLL은 0개다. 바이트 안의 이름 검색도 9개 모두 0건이다.
  - 비교로 본 정적 CRT 이전 빌드(다른 worktree의 `hbs.exe`)는 `VCRUNTIME140.dll`과 `api-ms-win-crt-*` 여섯을 가져왔다.
  - 남은 가져오기는 Windows 시스템 DLL뿐이다(kernel32, ntdll, `api-ms-win-core-*`, d3d11, dwrite, icuuc 같은 것).
- **vendor의 C 의존.** Windows 빌드에서 `cc`로 C/C++를 짓는 것은 `vswhom-sys`(빌드 시점에만 쓰는 `embed-resource`의 의존)뿐이다. 그 목적 파일의 지시가 `/DEFAULTLIB:LIBCMT`이므로 `/MT`, 곧 정적으로 지어졌다. `gpui.lib`는 리소스 lib다. 절차적 매크로도 그대로 지어졌다.
- **실물 확인.** `ops\package-app.ps1`을 실제 release에 돌렸다. 217 파일, `(9 executables, none imports a DLL of the VC++ runtime or the UCRT)`, `hbs.exe help (exit 0)`, OK로 끝났다. cmd 판은 `ops\*.cmd` 실행 제한 때문에 직접 돌리지 않았고, 자체 시험이 cmd.exe로 돌렸다.
- **시험과 gate.** 자체 시험 `[test-gate] PASS (630 passed, 0 failed)`. 핵심 gate PASS다(아래).
- **새 시험이 잡는 변이.**
  - `runtime-imports-read-pe32plus`: 지연 로드 표를 읽지 않는 변이.
  - `runtime-imports-read-pe32-virtual`: 가상 주소 이름에서 ImageBase를 빼지 않는 변이, PE32 오프셋 오류.
  - `runtime-imports-read-none`: 디렉터리가 0일 때 쓰레기를 읽는 변이.
  - `refuse-text`, `refuse-no-signature`, `refuse-cut`, `refuse-outside`: 읽지 못하는 파일을 빈 목록으로 통과시키는 변이.
  - `runtime-dll-names`: 접두가 빠지는 변이, `msvcrt.dll`이나 `api-ms-win-core-*`를 잘못 잡는 변이.
  - `package-app-<셸>-check-fails-on-a-runtime-dll-import`와 `-delay-import`: 스크립트가 검사를 빼거나, 하위 폴더를 빼거나, 지연 로드 표를 빼거나, `hbs.exe`를 먼저 띄우는 변이.
  - `package-app-ps1-check-fails-on-an-executable-it-cannot-read`: 읽기 실패를 삼키는 변이.
  - 설정 글 fixture: `Format-VendorConfig`에서 플래그가 빠지는 변이.

## 설계 결정과 이유
- **cfg 대상 `[target.'cfg(target_env = "msvc")']`로 썼다.** 지시가 "MSVC 대상에 한한다"고 했고, 이 꼴이면 x86_64와 aarch64 MSVC를 다 덮는다. `--target` 없이 지으면 빌드 스크립트와 절차적 매크로도 같은 플래그를 받는다. 그것까지 문제없이 지어지는 것을 확인했다.
- **두 셸의 검사 방법이 다르다.** ps1은 PE 표를 정확히 읽고, cmd는 바이트 안의 이름을 찾는다. cmd.exe에는 PE를 읽는 도구가 없고, MSVC의 dumpbin을 찾으려면 PATH를 뒤져야 하는데 그것은 금지다. 차이는 두 가지다.
  - cmd는 가져오지 않는 자리에 그 이름이 있어도 실패로 본다. 현재 실제 exe 9개에는 그런 이름이 없다.
  - PE가 아닌 파일을 ps1은 실패로 보고 cmd는 통과시킨다.
  이 차이는 두 스크립트 머리말과 문서에 적었다. 기존에 60초 한도가 셸마다 다른 것을 적어 둔 것과 같은 방식이다. 마지막 줄은 두 셸이 같다.
- **gate의 앱 폴더 단계에는 두지 않았다.** gate는 release 앱 폴더를 짓지 않으므로 실행 파일의 바이트를 볼 수 없다. 대신 `vendor` 단계가 설정 글이 `Format-VendorConfig`의 글과 같은지 보므로, 플래그가 빠지면 gate가 실패한다. 다른 PC로 가는 바이트는 `package-app`이 본다. 환경 변수 `RUSTFLAGS`나 `CARGO_ENCODED_RUSTFLAGS`가 있으면 cargo가 설정의 플래그를 덮는데, 그때는 `package-app`의 검사가 잡는다. 이 판단은 `tools\README.md`에 적었다.

## gate 출력
```
test result: ok. 267 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s

   Doc-tests hbs_bench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: `[test-gate] PASS (630 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- 영어 `README.md` 287행(Portable ZIP 안내)은 범위 밖이라 고치지 않았다. 한국어 `README.ko.md`와 같은 한 문장을 더해야 한다.
- 코드 지도 `docs\architecture\code-map\README.md` 38행도 범위 밖이다. 그 행은 `.cargo/config.toml`의 내용을 `[build] jobs = 2`로 적고 있는데, 이것은 ONB-1 이전의 내용이다. 이번 정적 CRT 줄도 거기에 없다.
- `ops\package-app.cmd`를 실제 release에 cmd.exe로 돌리는 것은 사람이 할 몫이다. 같은 이름 검색은 실제 exe 9개에 0건이었다.
- 정적 CRT로 바꾸면 모든 크레이트가 다시 지어진다(rustflags가 바뀌었으므로). 이 꾸러미가 병합된 뒤 각 worktree의 첫 빌드는 오래 걸린다.

## 의존성과 lock 변경
없음. `Cargo.lock`과 `vendor\`는 그대로다.

## 리드에게 요청
- 위 범위 밖 두 문서(`README.md`, `docs\architecture\code-map\README.md`)를 고쳐 주기 바란다.

REPORT REV-CRT 9d37eb620d3ea078509b7febe5496d371d6ec59c gate=PASS
