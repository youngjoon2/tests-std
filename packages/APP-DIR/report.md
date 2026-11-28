# APP-DIR 보고
- rev: 19 | package: APP-DIR | status: done
- branch: pkg/APP-DIR | commit: f8dd53e240d4f8f9a84ba205ed9e92b580689dbf | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 `D:\hbstudio-wt\coord\packages\APP-DIR\report.md` 쓰기를 막았다. 보고 본문을 여기에 그대로 둔다.)

## 변경 요약

- **새 파일 `ops\build-app.ps1`(ASCII, LF)과 `ops\build-app.cmd`(ASCII, CRLF, PowerShell을 부르지 않음).** 두 스크립트는 같은 차례로 돈다. 자기가 놓인 worktree의 뿌리로 가서 `ops\env.ps1`·`ops\env.cmd`의 확인을 거치고, `tools\cargo.ps1`·`tools\cargo.cmd build --release --locked`에 실행 파일마다 `-p <꾸러미>`와 `--bin <bin>`을 주어 짓는다. 실행 파일 여섯이 `target\release\`에 다 있는지 확인한 뒤에야 `target\app\`을 지우고(그 폴더 안뿐이고 링크는 따라가지 않는다) 새로 꾸린다. 꾸리는 것은 `hbstudio.exe`, `hbs.exe`, `hbs-sim.exe`, `hbs-driver-std.exe`, `hbs_knowledge_mcp.exe`, `hbs_control_mcp.exe`, `packs\`(worktree `packs\`의 사본), `templates\`(worktree `templates\`의 사본)다. 끝 코드는 꾸렸으면 0, 셸 확인·빌드·꾸리기가 실패하면 1, 인자를 주면 2다. 마지막 줄은 `[build-app] OK|REFUSED|FAILED: …`다. 옵션, 설정, 스크립트 자신의 환경 변수, 다른 출력 폴더는 없다.
- **`tools\test-gate.ps1`.** 「app folder」 절을 더했다. 함수는 `Find-SourceName`, `Get-CodeLayout`, `Get-Listing`, `Get-OrdinalSet`, `Get-AppProblems`, `Get-BuildCallProblems`, `Invoke-BuildApp`, `Test-BuildApp`이고 사례는 `build-app-*` 열다섯이다. cmd.exe fixture에 두 스크립트, `ops\env.ps1`, `packs\`, `templates\`를 더 복사한다. `cmd-scripts-name-no-powershell`의 목록에 `build-app.cmd`를 넣었다. 프로세스 실행 부분은 `Invoke-StartInfo`로 떼어 냈다: `Invoke-CmdLine`의 동작은 같고, `New-CmdInfo`가 프로그램을 받으며 `Invoke-PsFile`이 새로 생겼다.
- **문서.**
  - 뿌리 `README.md` 「Running a build」와 `README.ko.md` 「빌드한 것 띄우기」: 같은 사실이다.
  - `docs/process/setup.md`: 6절에 앱 실행 폴더를 더했고, 11절에는 「되는 것」 표의 행과 처음 준비 순서 7을 더했다.
  - `docs/architecture/runtime.md`: 6.3절을 새로 썼고 6.4 표에 행을 더했다. 6.4의 `tools/README.md` 링크도 고쳤다.
  - `docs/process/handover.md`: 3.4의 L3 줄을 닫힘으로 바꾸었다. 그 줄에 함께 있던 「`Install::templates`의 제품 호출자 없음」은 열린 줄로 따로 두었다. 3.1에 실물 창 확인을 더했다.
  - `tools/README.md`: 머리글과 도구 표, Commands를 고쳤다. 「cmd.exe entries」 절에 입구와 행을 더했고(절 이름이 바뀌어 앵커가 바뀌었다), 새 절 「App folder」를 썼다. Self-tests 절에는 fixture와 Covered를 더했다.
  - `docs/manual/README.md`: 「처음 띄우면」의 첫 두 항목, 「적합성과 템플릿」의 설치 폴더 글, 「명령줄과 종료 코드」 머리의 설치 폴더 글을 고쳤다.

## 수용 기준별 근거

**1. `ops\build-app.ps1`을 실제로 돌림.** 이 worktree의 처음 빌드는 깨끗한 `target`에서 10분 58초 걸렸다. 스크립트를 고친 뒤 마지막 판으로 이미 있는 `target\app\` 위에서 다시 돌렸고 종료 코드는 0이었다. 명령과 출력의 끝:

```text
> powershell -NoProfile -ExecutionPolicy Bypass -File ops\build-app.ps1
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\n2
[tokens] slot-2 of 2 taken; free space 572.6 GB
> cargo build -j 2 --release --locked -p hbstudio -p hbs_cli -p hbs_simhost -p hbs_driver_std -p hbs_knowledge_mcp -p hbs_control_mcp --bin hbstudio --bin hbs --bin hbs-sim --bin hbs-driver-std --bin hbs_knowledge_mcp --bin hbs_control_mcp
    Finished `release` profile [optimized] target(s) in 1.67s
[build-app] target\app\hbstudio.exe
[build-app] target\app\hbs.exe
[build-app] target\app\hbs-sim.exe
[build-app] target\app\hbs-driver-std.exe
[build-app] target\app\hbs_knowledge_mcp.exe
[build-app] target\app\hbs_control_mcp.exe
[build-app] target\app\packs\ (a copy of packs\)
[build-app] target\app\templates\ (a copy of templates\)
[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe
```

`target\app\`의 파일 목록(이름과 바이트 수, 50항목):

```text
hbs.exe	12048384
hbs_control_mcp.exe	753664
hbs_knowledge_mcp.exe	2428416
hbs-driver-std.exe	3574272
hbs-sim.exe	2688512
hbstudio.exe	38819328
packs\
packs\std\
packs\std\csv-map.toml	136
packs\std\pack.toml	550
packs\std\types\
packs\std\types\can.type.toml	1641
packs\std\types\console.type.toml	1326
packs\std\types\debugger.type.toml	4953
packs\std\types\raw.type.toml	250
packs\std\types\relay.type.toml	1125
packs\std\types\supply.type.toml	4385
templates\
templates\ascii_relay\
templates\ascii_relay\pack.toml	299
templates\ascii_relay\relay.driver.toml	853
templates\hex_relay\
templates\hex_relay\pack.toml	295
templates\hex_relay\relay.driver.toml	854
templates\hid_relay\
templates\hid_relay\pack.toml	295
templates\hid_relay\relay.driver.toml	1204
templates\modbus_relay\
templates\modbus_relay\pack.toml	304
templates\modbus_relay\relay.driver.toml	1432
templates\modbus_tcp_supply\
templates\modbus_tcp_supply\pack.toml	304
templates\modbus_tcp_supply\supply.driver.toml	2559
templates\python_relay\
templates\python_relay\adapter.py	16533
templates\python_relay\pack.toml	1087
templates\scpi_serial_supply\
templates\scpi_serial_supply\pack.toml	309
templates\scpi_serial_supply\supply.driver.toml	2000
templates\scpi_supply\
templates\scpi_supply\pack.toml	292
templates\scpi_supply\supply.driver.toml	1811
templates\slcan_can\
templates\slcan_can\can.driver.toml	2167
templates\slcan_can\pack.toml	292
templates\welcome\
templates\welcome\board.dut.toml	79
templates\welcome\board.sim.toml	89
templates\welcome\hbstudio.toml	31
templates\welcome\welcome.hbt	90
```

**2. 그 폴더의 `hbs.exe`가 창 없이 돈다.** 예 프로젝트는 `target\app-dir-check\` 아래에 복사해 쓰고, 기록 폴더(`--out`)도 그 아래다. 시험 fixture 폴더에는 아무것도 쓰지 않았다. 아래 명령은 모두 `target\app\hbs.exe`의 절대 경로로 쳤고, 여기서는 읽기 편하게 줄였다.

```text
> target\app\hbs.exe pack list
product std 0.7.0 Product location (verified) sha256:0fce93037d0403fa2f7841f364c8eced2e959ab29f053cff26233bd87af5f8e7
(exit 0)

(target\app-dir-check\welcome = templates\welcome의 사본에서, 설명서·README 「A first test」의 명령)
> hbs.exe check welcome.hbt --dut board.dut.toml
(exit 0)
> hbs.exe run welcome.hbt --dut board.dut.toml --simulated --out ..\runs
[Simulation run] DUT profile: board
[Simulation run] Passed: Welcome banner
Record: D:\hbstudio-wt\n2\target\app-dir-check\runs\20261128T155628Z-00000001
(exit 0)

(target\app-dir-check\example = fixtures\s2\example의 사본에서)
> hbs.exe run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out ..\runs-example
[Simulation run] DUT profile: ecu_a
[Simulation run] Passed: Boot banner and current
[Simulation run] Passed: Marker in RAM
Record: D:\hbstudio-wt\n2\target\app-dir-check\runs-example\20261128T155637Z-00000001
(exit 0)
```

**3. cmd.exe에서 `ops\build-app.cmd`.** `%SystemRoot%\System32\cmd.exe /d /v:on /s /c "where powershell.exe pwsh.exe & ops\build-app.cmd & echo [exit=!errorlevel!]"`로 돌렸다. 현재 폴더는 worktree 뿌리, PATH에서는 `powershell.exe`나 `pwsh.exe`가 든 폴더를 모두 뺐다. `where`가 `INFO: Could not find files for the given pattern(s).`로 답해 PATH에 PowerShell이 없었다. 출력:

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\n2
[tokens] slot-2 of 2 taken; free space 572.3 GB
> cargo build -j 2 --release --locked -p hbstudio -p hbs_cli -p hbs_simhost -p hbs_driver_std -p hbs_knowledge_mcp -p hbs_control_mcp --bin hbstudio --bin hbs --bin hbs-sim --bin hbs-driver-std --bin hbs_knowledge_mcp --bin hbs_control_mcp
    Finished `release` profile [optimized] target(s) in 1.58s
[build-app] target\app\hbstudio.exe
[build-app] target\app\hbs.exe
[build-app] target\app\hbs-sim.exe
[build-app] target\app\hbs-driver-std.exe
[build-app] target\app\hbs_knowledge_mcp.exe
[build-app] target\app\hbs_control_mcp.exe
[build-app] target\app\packs\ (a copy of packs\)
[build-app] target\app\templates\ (a copy of templates\)
[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe
[exit=0]
```

꾸린 뒤의 목록(이름과 바이트 수 50항목)은 PowerShell 판의 목록과 줄마다 같았다(`Compare-Object -CaseSensitive`로 차이 0). 모든 파일의 SHA-256도 원천과 같았다(실행 파일은 `target\release\`, 폴더는 worktree의 `packs\`·`templates\`. 다른 것 0).

**4. 배치가 코드와 어긋나면 드러나는 검사.** gate 자체 시험의 `build-app-*` 열다섯(+ 기존 `cmd-scripts-start-no-powershell`)이다.
- `build-app-layout-read-from-the-code`는 이름을 그것을 짓는 소스 줄에서 읽는다. 각 줄은 정확히 한 번 맞아야 한다:
  - `hbs_files` `src/places.rs`의 `engine_path`, `PRODUCT_PACKS`, `product_packs` 줄
  - `hbs_cli` `src/install.rs`의 `SIM_HOST`, `driver_std`, `templates`, `packs`, `sim_host` 줄
  - `hbstudio` `src/inputs.rs`의 `knowledge_executable`, `operate_executable`
  - `hbs_workspace` `src/folders.rs`의 `engine`
  - `hbs_driver_std` `src/load.rs`의 `install.join(hbs_files::PRODUCT_PACKS).join(expected.id)`
  - `hbs_files` `src/product.rs`의 `PRODUCT_PACK_TABLE` id
  - `hbs_files` `src/fixtures/mod.rs`의 `product_place`
  - 앱 실행 파일 자신은 `cargo metadata`가 말하는 `hbstudio` 꾸러미의 bin 하나다.

  또 `crates\*\src\` 전체에서 `with_file_name`으로 짓는 `.exe` 이름(글자 그대로이거나 같은 파일의 상수)은 모두 배치에 있어야 한다.
- 스크립트 둘을 stand-in cargo·rustup·rustc와 fixture profile로 돌린다. `target\release\`에는 모든 bin 대상마다 stand-in 파일을 둔다. 그 뒤 다음을 본다:
  - 최상위 이름이 코드의 배치와 정확히 같다.
  - 실행 파일이 `target\release\`의 바이트다.
  - `packs\`·`templates\`가 저장소의 것과 파일마다 같다.
  - 제품 팩마다 `pack.toml`이 있다.
  - cargo가 꼭 한 번 뜨고 그 인자가 `build -j 2 --release --locked`에 실행 파일마다 bin과 그 꾸러미를 더한 것뿐이다.
  - 남은 파일과 폴더, 밖을 가리키는 junction이 있는 앞의 `target\app\`에서 junction만 지우고 밖은 두며, OK 줄을 내고 종료 코드 0이다.
  - cmd.exe가 부른 쪽의 폴더를 지킨다.
  - 두 셸이 같은 파일을 꾸린다.
  - 빌드 실패, 실행 파일 없음, 셸 확인 거부는 폴더를 그대로 두고 마지막 줄을 내며 1로 끝난다. 거부에서는 cargo가 뜨지 않는다.
  - 인자를 주면 2다.

**잡는 변이.** 이 worktree에서 돌려 확인했다. `test-gate.ps1`의 같은 함수를 그대로 떼어 이 사례만 돌리는 도움 스크립트를 `target\app-dir-check\`에 두었다(저장소에는 없다).
- **M1(코드 이름 바꿈).** `crates/hbstudio/src/inputs.rs`의 `with_file_name("hbs_control_mcp.exe")`를 `"hbs_operate_mcp.exe"`로 바꿨다. `build-app-ps1-lays-out-what-the-code-finds`와 `build-app-cmd-lays-out-what-the-code-finds`가 실패했다: `it lacks hbs_operate_mcp.exe; it holds hbs_control_mcp.exe, which the code does not find; no bin target of the workspace builds hbs_operate_mcp.exe; cargo built the bins [...]`.
- **M2(스크립트 목록에서 하나 뺌).** `ops\build-app.cmd`의 bin 목록에서 `hbs-driver-std`를 뺐다. `build-app-cmd-lays-out-what-the-code-finds`(`it lacks hbs-driver-std.exe; …`)와 `build-app-both-shells-lay-out-the-same-files`(`ps1: 50 entries, cmd: 49 entries`)가 실패했다.
- **M3(코드가 이름을 짓는 꼴 바꿈).** `crates/hbs_cli/src/install.rs`의 `driver_std`를 상수 `DRIVER_STD`로 짓게 바꿨다. `build-app-layout-read-from-the-code`가 실패했다: 그 줄이 0번 맞았고, 훑기에서 `crates/hbs_cli/src/install.rs forms hbs-driver-std.exe beside an executable, and the layout does not hold it`이 나왔다.
- 변이는 모두 되돌렸고 worktree는 커밋 뒤 깨끗하다.

**5. 문서.**
- 목표 4의 문서를 모두 고쳤다(위 변경 요약).
- 두 README는 같은 사실을 적는다:
  - 명령 둘
  - 폴더의 일곱 항목과 각자 누가 찾는지
  - `build --release -p hbstudio`만으로는 `hbstudio.exe` 하나만 생긴다는 것
  - 셸 확인과 `--release --locked`
  - 매번 새로 꾸리고 밖은 지우지 않는다는 것
  - 빌드가 실패하면 폴더를 그대로 두고 0 아닌 코드로 끝난다는 것
  - 디버거 드라이버를 넣지 않는다는 것
  - 「빠른 시작」과 「A first test」로 가는 연결
- 고친 일곱 문서의 상대 링크 952개를 scratchpad의 스크립트(`<세션 scratchpad>\APP-DIR\check-links.ps1`)로 확인했다. 파일이 있는지 보고, 앵커는 GitHub 제목 슬러그와 대조했다. 잘못된 링크는 0개다. 검사기가 없는 앵커를 잡는지도 따로 확인했다.
- 바뀐 앵커 `tools/README.md#cmdexe-entries-cargocmd-opsenvcmd-opssetupcmd-opsbuild-appcmd`를 가리키는 곳은 `runtime.md` 6.4뿐이고 함께 고쳤다.

**6. gate.** 핵심 gate는 PASS다(아래). gate 자체 시험은 `[test-gate] PASS (362 passed, 0 failed)`다(8.2분).

## 설계 결정과 이유

1. **`templates\`는 넣는다.**
   - 코드: `Install::templates`가 `<hbs.exe 폴더>\templates`를 짓기만 하고, 제품 코드는 그것을 읽지 않는다. 부르는 것은 시험 `crates/hbs_cli/tests/surface/stage_three.rs`뿐이다.
   - 문서: 설명서 「적합성과 템플릿」이 드라이버 템플릿 팩 아홉이 설치 폴더의 `templates\`에 실려 있다고 적는다. 기능 사양서는 팩 작성자가 `templates/`를 복사해 쓴다고 적는다.
   - 코드가 짓는 자리와 문서가 말하는 자리가 같고, 넣어도 동작은 바뀌지 않는다. 그래서 저장소의 `templates\`를 그대로 옮긴다. 환영 예제 `welcome\`도 함께 옮겨지는데, 앱은 그것을 컴파일 때 넣었으므로 읽지 않는다.
2. **디버거 드라이버 `hbs-driver-gdb.exe`, `hbs-driver-t32.exe`는 넣지 않는다.**
   - 코드는 이 둘을 `hbs.exe` 곁에서 찾지 않는다. `Install`에도 다른 곳에도 그런 자리가 없다.
   - 드라이버 `main`은 작업 폴더(팩 폴더)의 매니페스트를 읽는다. `hbs_files::executable_pack::Files::native_driver`는 실행 중인 파일을 정규 경로로 바꿔 그 팩이 나열한 파일과 견준다. 그래서 설치 폴더의 사본은 아무도 띄우지 않고, 띄워도 거부된다.
   - 설치 폴더에 있다고 적는 문서도 없다. `runtime.md` 6.1은 「팩의 `run`으로 뜬다」, 6.2는 「`Install`이 모른다」고 적는다.
   - 디버거 팩 작성자는 `-p hbs_driver_gdb`로 지어 그 팩에 넣는다. 이것을 `runtime.md` 6.3에 적었다.
   - `conformance\`도 실행 중에 읽지 않으므로 넣지 않는다.
3. **`-p`와 `--bin`을 함께 준다.**
   - `-p`만 주면 `hbs_simhost`의 시험 실행 파일 `hbs-sim-faults.exe`까지 지어진다.
   - `--bin`만 주면 작업공간 전체의 기능이 합쳐질 수 있다(예: `hbs_testkit`의 일반 의존).
   - `--locked`는 `Cargo.lock`을 고치지 않는다.
   - 실제 빌드에서 cargo가 이 조합을 받았다.
4. **빌드가 먼저, 지우기는 나중이다.**
   - 빌드가 실패하면 앞의 `target\app\`이 그대로 남는다. 지우거나 복사하는 중에 실패하면 「target\app\ is incomplete」라고 말한다.
   - 임시 출력 폴더는 두지 않았다. 지시가 출력 폴더를 `target\app\` 하나로 정했기 때문이다.
5. **PowerShell 쪽은 자기 함수 `Remove-Tree`로 지운다.**
   - 이 PC의 .NET Framework에서 `[IO.Directory]::Delete(path, $true)`는 폴더 안에 junction이 있으면 「The parameter is incorrect」로 실패했다(scratchpad에서 확인). PS 5.1의 `Remove-Item -Recurse`는 링크를 따라갈 수 있다.
   - `Remove-Tree`는 재분석 지점을 링크로만 지우고, 링크가 아닌 파일의 읽기 전용 속성만 푼다.
   - cmd.exe의 `rd /s /q`는 junction을 따라가지 않는다. 안에 있을 때와 폴더 자신일 때 모두 scratchpad에서 확인했다. 자체 시험이 두 셸 모두에서 확인한다.
6. **cmd.exe 쪽의 꼴은 `ops\setup.cmd`와 `tools\cargo.cmd`를 따랐다.**
   - 하위 루틴과 따옴표로 묶은 경로를 쓰고, xcopy는 `%SystemRoot%\System32\xcopy.exe` 절대 경로에 `/e /i /h /k /q /y`로 부른다.
   - `setlocal`이 끝에서 부른 쪽의 폴더와 환경을 되돌린다(scratchpad에서 확인, 시험 `build-app-cmd-keeps-the-callers-folder`).
   - 뿌리가 드라이브 뿌리이면 `tools\cargo.cmd`처럼 `.`을 붙인다.
7. **PowerShell 쪽은 `tools\cargo.ps1`을 같은 프로세스에서 `&`로 부른다.** 사람이 `.\tools\cargo.ps1`을 직접 치는 것과 같다. 자식 `powershell.exe`를 경로로 찾아 띄우지 않는다.
8. **어긋남의 검사를 자체 시험에 둔 이유.**
   - 범위 안에서 검사를 넣을 수 있는 곳은 `tools/test-gate.ps1`뿐이다. `tools/gate.ps1`과 크레이트 코드는 범위 밖이다.
   - 이름은 코드의 그 줄에서 읽는다. 줄의 꼴이 바뀌면 「한 번 맞지 않음」으로 실패하므로 조용히 지나가지 않는다.
   - 일반 훑기로 코드에 새로 생긴 실행 파일 이름도 잡는다.
   - 스크립트를 실제로 돌려 동작을 본다.

## gate 출력

핵심 gate(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\APP-DIR\scope.txt`, 커밋 직전의 같은 트리)의 마지막 요약부:

```text
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 10 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate 자체 시험(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1`):

```text
[test-gate] PASS (362 passed, 0 failed)
```

## 계약과 다른 점, 남은 것

- **검사는 자체 시험에만 있다.** 핵심 gate는 `test-gate.ps1`을 돌리지 않는다. 그래서 크레이트만 고치는 꾸러미가 그 이름을 바꾸면(M1이나 M3 같은 변경) 자체 시험을 돌릴 때에야 드러난다. 목표 3의 「자동으로」는 그 범위까지다. 리드에게 요청 1이다.
- **실물 창은 확인하지 않았다.** `target\app\hbstudio.exe`는 띄우지 않았다(GUI 금지). 소유자 확인 필요다. 창 없이 확인한 것은 그 폴더의 `hbs.exe`로 돌린 시뮬레이션 실행 둘과 `pack list`다. `handover.md` 3.1에 적었다.
- **`Install::templates`의 제품 호출자는 여전히 없다.** `handover.md` 3.4에 열린 줄로 따로 두었다.
- **`runtime.md` 머리의 기준 커밋은 고치지 않았다.** 머리는 「main `20eff48` 기준」 그대로이고, 6.3에 「(꾸러미 APP-DIR)」를 적었다. `handover.md`의 닫힘은 아직 main 커밋이 없어 「닫힘(꾸러미 APP-DIR)」으로 적었다.
- **사고 한 건(고쳤다).**
  - M1을 처음 시도할 때 `[IO.File]::ReadAllText`와 `WriteAllText`에 상대 경로를 주었다. .NET의 현재 폴더가 PowerShell의 위치가 아니라 `D:\hbstudio`여서, 통합 트리 `D:\hbstudio\crates\hbstudio\src\inputs.rs`의 한 줄(`hbs_control_mcp.exe` → `hbs_operate_mcp.exe`)이 1분쯤 바뀌어 있었다.
  - `git -C D:\hbstudio diff`로 바뀐 것이 그 한 줄뿐임을 확인하고, `git -C D:\hbstudio checkout -- crates/hbstudio/src/inputs.rs`로 커밋된 상태로 되돌렸다. 그 뒤 `git -C D:\hbstudio status --porcelain`은 비어 있었고, 끝에서 다시 확인했을 때도 그랬다.
  - 그동안 통합 트리에서는 빌드, 커밋, 다른 명령이 돌지 않았다. 그 뒤로는 파일 경로를 모두 절대 경로로 주었다.
- **이 worktree의 생성물.** 무시되는 `target\` 아래에 셋이 남아 있다: `target\app\`(꾸린 폴더), `target\release\`, `target\app-dir-check\`(로그, 예 프로젝트 사본과 기록, 도움 스크립트, 커밋 메시지 파일).

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 크레이트 코드는 바꾸지 않았다.

## 리드에게 요청

1. **배치 검사가 크레이트 변경에서도 돌게 할지 정해 주십시오.** 지금은 `test-gate.ps1`을 돌릴 때만 돈다. 예를 들어 전체 gate나 병합 때 `test-gate.ps1`도 돌리거나, `tools/gate.ps1`이 범위에 든 꾸러미로 그 검사를 gate에 옮길 수 있다.
2. **이어받기 안내와 보드를 고쳐 주십시오.** `handover.md` 3.4의 「닫힘(꾸러미 APP-DIR)」을 병합의 main 커밋으로 바꾸고, 보드의 L3를 닫아 주십시오.
3. **실물 창을 소유자 확인 목록에 넣어 주십시오.** `ops\build-app.ps1`이나 `ops\build-app.cmd` 뒤 `target\app\hbstudio.exe`의 창이다.
4. **보고서 자리.** 실행 환경이 `report.md` 쓰기를 막아 이 본문을 마지막 메시지로 낸다. 필요하면 이것을 `D:\hbstudio-wt\coord\packages\APP-DIR\report.md`에 옮겨 주십시오.

REPORT APP-DIR f8dd53e240d4f8f9a84ba205ed9e92b580689dbf gate=PASS
