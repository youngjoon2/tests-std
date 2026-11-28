# APP-DIR 소스 빌드에서 앱 실행 폴더를 만드는 명령 (두 셸, N)

## 문제

소스에서 빌드한 뒤 앱을 띄울 길이 없다(`docs/architecture/runtime.md` 6.3절). `.\tools\cargo.ps1 build --release -p hbstudio`는 `hbstudio.exe` 하나만 짓는다. 앱은 실행 파일의 곁에서 다른 프로그램을 찾는다: `hbstudio.exe` 곁의 `hbs.exe`, 그 곁의 `hbs-sim.exe`, `hbs-driver-std.exe`, `hbs_knowledge_mcp.exe`, `hbs_control_mcp.exe`, 제품 팩 자리 `packs\` 같은 것이다(runtime.md 6.2절, `hbs_cli.md` 4절, `hbs_files.md` 30·38절). 그런데 그것들을 한 폴더에 모으는 스크립트나 코드가 저장소에 없다. 이어받는 사람과 사용자가 처음 걸리는 곳이다.

소유자 답(2026-11-29, 주도 세션의 제안 "두 셸의 스크립트 하나를 넣는다"에): "제안해준대로 만들어줘".

## 목표

1. **명령 하나로 실행 폴더.** PowerShell의 `ops\build-app.ps1`과 cmd.exe의 `ops\build-app.cmd`가 같은 일을 한다. 제품 실행 파일을 release로 짓고, 코드가 찾는 배치대로 worktree의 `target\app\`에 모은다. 사람은 그 뒤 `target\app\hbstudio.exe`를 띄울 수 있다.
2. **배치는 코드가 찾는 그대로다.** 들어가는 것과 자리는 코드에서 확인한다(`hbs_files::engine_path`, `Install`의 자리 함수, `hbs_files::PRODUCT_PACKS`, `AppInputs::conversation_places` 등). 코드가 찾지 않는 것(시험 전용 실행 파일, `hbs-sim-faults.exe` 같은 것)은 넣지 않는다. 디버거 드라이버(`hbs-driver-gdb.exe`, `hbs-driver-t32.exe`)와 `templates\`처럼 코드가 곁에서 찾지 않지만 문서가 설치 폴더에 있다고 적는 것은, 문서의 근거와 코드의 사실을 견줘 넣을지 정하고 이유를 보고에 적는다.
3. **배치가 코드와 어긋나면 자동으로 드러난다.** 스크립트가 모으는 이름과 자리가 코드의 자리와 다르게 되면 gate(핵심 gate나 gate 자체 시험)가 실패한다. 방법은 네가 정한다.
4. **문서.** 뿌리 `README.md`·`README.ko.md`의 「Running a build」(두 파일 같은 사실), `docs/process/setup.md`(PowerShell과 11절의 cmd.exe), `docs/architecture/runtime.md` 6.3절, `docs/process/handover.md`(L3 닫힘), `tools/README.md`(도구 표와 cmd.exe 입구 절), `docs/manual/README.md`의 소스에서 띄우는 사람이 읽는 곳(처음 띄우기 같은 장, 「적합성과 템플릿」의 설치 폴더 글).

## 판단 (주도 세션)

1. **cargo는 토큰 입구로만.** 스크립트는 `tools\cargo.ps1`(PowerShell)과 `tools\cargo.cmd`(cmd.exe)로 짓는다. 빌드 자리, 작업 수, 디스크 문턱은 그 입구의 규칙 그대로다. `-j`, `+toolchain`, `CARGO_TARGET_DIR`을 쓰지 않는다. 시작할 때 `ops\env.ps1`·`ops\env.cmd`와 같은 환경 확인을 거친다(툴체인이 다르면 고치지 않고 실패).
2. **새 설정, 환경 변수 읽기, fallback이 없다(AGENTS.md 4절).** 출력 폴더는 `target\app\` 하나다(생성물은 `target\` 아래). 빌드나 복사가 실패하면 원인을 보이고 0 아닌 코드로 끝난다. 이미 있는 `target\app\`을 다시 지을 때 남은 파일이 섞이지 않게 한다(지우는 것은 `target\app\` 안뿐이다).
3. **두 셸의 꼴.** `.ps1`은 ASCII, Windows PowerShell 5.1. `.cmd`는 ASCII와 CRLF이고 PowerShell을 부르지 않는다(ADR 0044: PowerShell을 쓸 수 없는 PC를 위한 입구다). `ops\setup.cmd`, `ops\env.cmd`, `tools\cargo.cmd`의 꼴을 따른다.
4. **사람이 실행하는 스크립트다.** AGENTS.md 4절의 `ops\*.cmd` 예외 그대로다. 에이전트의 시험과 gate 자체 시험은 실제 장비, 포트, GUI에 닿지 않는다. `hbstudio.exe`를 띄우지 않는다.
5. **매니페스트, `Cargo.lock`, 크레이트 코드는 바꾸지 않는다.** 바꿔야 하면 멈추고 보고한다.

## 필독

- `AGENTS.md`(Rev 19)
- `docs/architecture/runtime.md` 6절, `docs/interfaces/hbs_cli.md` 4절, `docs/interfaces/hbs_files.md` 30·38절, `docs/interfaces/hbstudio.md`의 시작 절
- `docs/process/setup.md`(특히 11절), `docs/adr/0044-build-from-cmd.md`, `tools/README.md`의 Commands, Build tokens, cmd.exe entries, Self-tests 절
- `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`, `tools\cargo.ps1`, `tools\cargo.cmd`, `tools\test-gate.ps1`
- 시험이 배치를 짓는 자리: `crates/hbs_cli/tests/support/mod.rs`, `crates/hbstudio/tests/support/engine.rs`
- 코드의 자리 함수: `crates/hbs_cli/src/install.rs`, `crates/hbs_files/src/` 의 `engine_path`, `app_places`, `PRODUCT_PACKS`, `crates/hbstudio/src/inputs.rs`

## 범위

`scope.txt`의 경로다. 새 파일 `ops\build-app.ps1`, `ops\build-app.cmd`와 보호 경로 `tools\test-gate.ps1`, `tools\README.md`, `docs\process\setup.md`, `docs\process\handover.md`는 `protected` 줄로 허락한다.

## 수용 기준

1. 이 worktree에서 `ops\build-app.ps1`을 실제로 돌려 `target\app\`이 생겼다. 그 폴더의 파일 목록(이름과 크기)을 보고에 붙인다.
2. 그 폴더의 `hbs.exe`가 곁의 시뮬레이터와 제품 팩으로 창 없이 돈다: 저장소의 예(`fixtures/s2/example/tests/boot.hbt`를 그 예 프로젝트의 프로필과 함께, 또는 설명서 「빠른 시작」의 명령)로 `hbs.exe run … --simulated`가 종료 0이고, `hbs.exe pack list`가 제품 팩 `std`를 보인다. 명령 줄과 출력의 끝을 보고에 붙인다. 시험 fixture 폴더의 기록 폴더 같은 생성물은 `target\` 아래로 보낸다.
3. 같은 일을 cmd.exe(PowerShell 폴더를 뺀 PATH)에서 `ops\build-app.cmd`로 해서 같은 파일 목록이 나왔다. 명령 줄과 출력의 끝을 보고에 붙인다.
4. 목표 3의 검사가 있고, 그것이 잡는 변이 하나(예: 코드가 찾는 이름 하나를 바꾸면 실패)를 보고에 적는다.
5. 목표 4의 문서가 고쳐졌다. 두 README가 같은 사실이다. 고친 문서의 상대 링크가 모두 저장소의 파일과 절을 가리킨다.
6. 핵심 gate PASS. gate 자체 시험(`tools\test-gate.ps1`)이 PASS(도구를 고쳤으므로).

## 보고

`D:\hbstudio-wt\coord\packages\APP-DIR\report.md`
