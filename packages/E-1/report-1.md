# E-1 보고
- rev: 24 | package: E-1 | status: done
- branch: pkg/E-1 | commit: 359801d7d2b3b43a1ac0024c6057fcb5183f89a8 | gate: PASS

## 변경 요약
- **`hbs-gate.exe`가 `inputs`, `toolchain`, `paths`, `format`을 맡는다.** 이 네 단계의 구현은 이제 여기 하나뿐이다. `crates/hbs_gate/src`의 파일:
  - `host.rs`: 파일, 변수, argv 프로그램, 줄을 다루는 trait.
  - `inputs.rs`: 인자, git이 PATH에 있는지, `-Tree`가 작업 트리의 꼭대기인지, 범위 파일, base(커밋인지, HEAD의 조상인지), 네 출처에서 모은 바뀐 경로(UTF-16 서수 차례).
  - `toolchain.rs`: cargo가 PATH에 있는지, 변수 셋이 비었는지, 트리에서 돌린 `rustc -vV`.
  - `paths.rs`: 바뀐 경로마다 범위 파일이 허락하는지.
  - `format.rs`: 트리의 파일, `.cmd`·LF·ASCII·링크 확인, catch 절, `cargo fmt --all -- --check`.
  - `handoff.rs`: 넘김 파일을 쓴다.
  - `scripted.rs`: 시험용 host.
  - 단계마다 `[gate] START` 줄을 찍는다. 문구는 옛 `gate.ps1`과 같다.
  - 다 지나면 `[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, clippy, tests)`와 끝 코드 2로 끝난다(core와 full 모두).
  - `-Handoff <파일>`을 받으면 넘김 파일을 쓰고 끝 줄 없이 0으로 끝난다.
- **`gate.ps1`.** 옮긴 단계를 지웠다(`Read-ScopeFile`, git 도우미, `Get-TreeFiles`, `Test-SourceFormat`, catch 절 함수, 보호 집합). 이제 이렇게 돈다.
  1. 준비: 빌드 자리, RustScan, policy, names를 읽는다.
  2. 자기 저장소에서 `cargo build --manifest-path <repo>\crates\hbs_gate\Cargo.toml --locked --message-format=json`(tokens.ps1 경유)으로 짓는다. 실행 파일은 cargo가 보고한 것을 쓴다.
  3. `-Handoff`를 붙여 띄운다. 줄은 나오는 대로 찍고, 세부와 FAIL 줄은 `Hide-BannedTerms`를 거친다. FAIL이면 1로 끝난다.
  4. `Read-Handoff`로 tree, crate, changed, vendor 아래의 바뀐 경로, 파일, 단계를 받아 남은 단계를 돈다.
  - hbs-gate.exe가 돌기 전의 실패는 `[gate.ps1] REFUSED: …; the gate did not start.`와 끝 코드 3이다(gate.cmd와 같은 꼴).
  - `Test-ClippyConfig`는 `@spawn`과 `@tool`을 함께 본다. `crates/hbs_gate/clippy.toml`(spawn-ban 없는 뿌리 사본)을 더했다.
- **catch 절 확인(J200의 3).** hbs-gate.exe가 `powershell -NoProfile -ExecutionPolicy Bypass -File <gate 트리>\crates\hbs_gate\catch-clauses.ps1 <경로들>`을 argv로 트리에서 띄운다.
  - core는 바뀐 스크립트만, full은 전부 본다. 없으면 띄우지 않고 그렇게 한 줄로 알린다.
  - 돌지 못하면 까닭이 붙은 `FAIL [format]`이다(`…; the catch clause rule needs PowerShell's parser: run the gate on a PC where PowerShell runs scripts (ADR 0069, decision 7)`).
  - 스크립트는 파서 메시지를 en-US로 고정한다. 콘솔 코드 페이지에 따라 한국어와 영어가 갈렸다.
- base는 소문자 40자리만 받는다(J200의 4). 이전에는 gate.ps1이 대문자도 받았다.
- **자체 시험**(`test-gate.ps1`)
  - 픽스처 템플릿에 hbs_gate 소스와 스크립트를 복사한다. `Cargo.toml`과 `Cargo.lock`은 손으로 쓰고, 자기 `[workspace]`를 가진 중첩 작업공간으로 둔다.
  - `Find-CrowdedTry`는 새 스크립트의 글에서 정의한다.
  - `Test-GateCmd`를 새 동작에 맞췄고, PowerShell이 거부하는 경우와 실제로 세는 경우의 catch 사례 둘을 더했다.
  - 결함 트리를 `gate.cmd`(`-Tree`)로도 돌리는 `Assert-GateFailBoth`와 `Test-SameThroughCmd`를 더했다.
  - 더한 사례: 대문자 base, 꼭대기가 아닌 `-Tree`, GNU의 hbs-gate.exe 직접 실행, 덫 재확인.
- **문서**
  - `tools/README.md`: 단계 표의 Runs in, Where each stage runs(넘김 파일의 꼴 포함), REFUSED, Layer policy, cmd.exe entries, Self-tests.
  - `docs/process/setup.md`: 1절에 J122(Idle, burner 8개 이하, 10분 이하), 11절 표 두 행.
  - 코드 지도 `io.md`, `README.md`.
  - `layers.json`의 spawn about.

## 수용 기준별 근거
1. **같은 FAIL 줄.** 아래 사례가 gate.ps1 경유와 gate.cmd 경유(`<사례>-through-gate-cmd`)에서 같은 끝 코드 1, FAIL 줄, 세부를 낸다.
   - inputs 넷, scope 여섯과 대문자 base, paths 셋(금지어가 든 것은 FAIL 줄만 비교), format crlf, rustfmt, cmd, catch.
   - GNU 호스트는 gate.ps1과 hbs-gate.exe 직접 실행에서 같다. `Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu; …`
   - Rust 단위 시험은 63개다.
2. **gate.ps1의 끝 줄.** 핵심 gate가 `[gate] PASS (core: inputs, toolchain, paths, format, links, …, tests)`로 끝난다. links-core-pass, full-pass, full-stage-end-pass 사례도 같은 PASS 줄로 통과한다.
3. **gate.cmd.** `gate-cmd-core-incomplete`와 `gate-cmd-full-incomplete`가 START 줄과 일곱 단계의 INCOMPLETE, 끝 코드 2를 확인한다. `cmd-scripts-start-no-powershell`과 `gate-cmd-same-trees-start-no-powershell`에서 덫 기록은 0이다. catch 사례는 덫 앞의 거부 stand-in이나 실제 PowerShell을 PATH 앞에 둔 따로 된 사례다.
4. **gate와 자체 시험.** 핵심 gate PASS, `[test-gate] PASS (662 passed, 0 failed)`(커밋한 트리, 27.6분).

## 설계 결정과 이유
- **catch 스크립트의 자리.** 스크립트는 `tools\lib\`가 아니라 `crates\hbs_gate\catch-clauses.ps1`에 두었다. `tools/**`는 보호 경로라 새 파일에 `protected tools/lib/<이름>` 줄이 필요한데 scope에 없다. `path tools/lib/**`로는 덮이지 않는다. 그래서 gate가 paths에서 실패했다. 크레이트 곁에 두니 gate 자체의 일부로 신뢰 사본이 지켜진다(`CARGO_MANIFEST_DIR`의 두 단계 위가 gate 트리다). 대신 이 스크립트 자신은 catch 규칙의 대상(tools/ops) 밖이다. 옮기려면 다음 꾸러미 scope에 그 줄을 넣어 주면 된다.
- **넘김 파일의 꼴.** JSON이 아니라 NUL로 끝나는 `kind\tvalue` 레코드로 했다. 의존을 들이면 `Cargo.lock`(범위 밖)이 바뀌고, 직접 쓴 JSON 키 리터럴은 wire-keys 훑기에 걸린다. 파일 자리는 `<gate 저장소>\target\hbs-gate\handoff-<PID>.txt`이고 gate.ps1이 쓰기 전과 읽은 뒤에 지운다.
- **픽스처의 hbs_gate는 중첩 작업공간이다.** 픽스처 작업공간, 정책, 크레이트 수와 출력을 그대로 두려는 것이다. gate.ps1은 실제 저장소에서도 `--manifest-path crates\hbs_gate\Cargo.toml`로 짓는다(멤버이므로 `-p`와 같다).
- **금지어 가리기는 gate.ps1이 한다.** hbs-gate.exe의 세부와 FAIL 줄에 gate.ps1이 `?` 가리기를 한다. gate.cmd에서는 E-2까지 가리지 않는다.
- **gate.ps1 준비의 실패는 REFUSED(3)다.** 전에는 `FAIL [inputs]`였다. 해당하는 시험 사례는 없었다.
- **GNU 호스트 경우.** gate.ps1은 PATH의 GNU cargo로 hbs_gate를 먼저 짓고 나서 hbs-gate.exe가 toolchain에서 실패한다. 이유 문구 "No build started"는 그대로 두었다. 작업공간 빌드를 뜻한다.
- **gate.cmd 경유의 GNU 사례는 성립하지 않는다.** `ops\env.cmd`가 cargo bin을 PATH 앞에 두므로 GNU는 고정 툴체인으로 바뀐다. 그래서 그 사례는 hbs-gate.exe를 cmd.exe에서 직접 돌려 확인했다. 수용 기준 1의 "gate.cmd 경유"와 다른 점이다.
- **옛 동작과 달라진 것**(README에 적음)
  - 상대 `-Scope`를 현재 폴더 기준으로 받는다. 옛 gate.ps1은 `-Tree` 기준이었다.
  - 폴더가 아닌 `-Tree`의 문구가 바뀌었다.
  - core의 catch 확인은 바뀐 스크립트만 본다.
  - `policy from` 줄이 둘이다(gate.ps1의 slots 줄과 exe 줄).
- **README의 E-2~E-4 나눔을 J200의 1에 맞췄다.** ADR 0069(보호 경로, 범위 밖)는 옛 나눔 그대로다.
- **`Test-ScopeGlob`은 gate.ps1에 남겼다.** 증명 팩 places의 glob을 검사하는 scans가 쓴다. 범위 파일 glob의 규칙과 같아서 E-2에서 scans와 함께 옮길 대상이다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_gate]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 9 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 480 file(s) from 8 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
test result: ok. 63 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: `[test-gate] PASS (662 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- 스크립트 경로가 J200의 3(`tools\lib\`)과 다르다(위). 수용 기준 1의 GNU 사례가 gate.cmd 경유로는 성립하지 않는다(위).
- 범위 밖이라 고치지 않은 문서:
  - ADR 0069: E-1~E-4 나눔, catch 스크립트 경로, 넘김 파일.
  - `AGENTS.md`의 계층 표(도구 계층).
  - `runtime.md`, `functional-spec.md`.
- full gate는 돌리지 않았다(J200: 병합 뒤 주도 세션).

## 의존성과 lock 변경
없음. 외부 의존을 더하지 않았고 `Cargo.lock`, `vendor\`는 그대로다.

## 리드에게 요청
1. **별도 검토(Fable, J200의 5)에서 볼 곳**
   - `tools/gate.ps1`의 `Build-NativeGate`, `Invoke-NativeGate`(인자 전달, 빈 인자, `-Tree` 끝 구분자, 가리기, 끝 코드 처리), `Read-Handoff`, main의 준비/REFUSED와 `$scopeCrates`, `ChangedVendor` 치환.
   - `crates/hbs_gate/src/inputs.rs`(꼭대기 비교, 정렬), `format.rs`(대상 규칙, PowerShell 출력 해석과 거부 사유, 파일별 오류 병합 차례), `main.rs`(프로그램 해석, `CARGO_MANIFEST_DIR`로 gate 트리를 정하는 것).
   - `test-gate.ps1`의 `Test-SameThroughCmd`(세부 비교, Masked), 중첩 픽스처 크레이트, `Test-GateCmd`의 PATH 조작.
2. catch 스크립트를 `tools\lib\`로 옮길지 판단해 주세요. 옮기려면 다음 꾸러미 scope에 `protected tools/lib/catch-clauses.ps1`이 필요하다.
3. ADR 0069의 갱신(J200의 나눔, 넘김 파일, 스크립트 자리)과 `AGENTS.md`의 계층 표를 주도 세션 몫으로 남긴다.

REPORT E-1 359801d7d2b3b43a1ac0024c6057fcb5183f89a8 gate=PASS
