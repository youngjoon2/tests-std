# FR-VER 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: VER | reviewer: claude

## 수행한 검증
모든 생성물은 worktree의 `target\fr-ver\` 아래에 두었다. 소스는 고치지 않았고 `git status --porcelain`은 비어 있다. `%LOCALAPPDATA%\hbstudio`의 내용은 시작할 때와 같다(파일 `ui-state.json` 하나). `%APPDATA%\hbstudio`는 없다.

- **짓기.** `.\ops\env.ps1`(1.98.1 MSVC). `tools\cargo.ps1 build --locked -p hbs_cli -p hbs_simhost -p hbs_driver_std -p hbs_driver_gdb -p hbs_driver_t32`. 만든 exe와 `packs\`, `templates\`를 설치 배치 `target\fr-ver\install\`에 복사했다. 한글과 공백이 든 설치 폴더 `target\fr-ver\설치 폴더 공백\`도 만들었다.
- **창 없는 시험.**
  - `cargo test --locked --all-features -p hbstudio`: 192개 통과, 실패 0. 통합 시험 185개(예제 만들기에서 실행까지, 세션 복원, 설정, 닫기, CSV 형식 전환)와 그 밖의 시험이다.
  - `cargo test --locked --all-features -p hbs_cli -p hbs_runs -p hbs_workspace -p hbs_run_store`: 25개 묶음, 878개 통과, 실패 0.
- **확인용 하네스.** `target\fr-ver\harness`에 작은 실행 파일을 지었다. 따로 선 작업공간이고 `--offline`이며 Cargo.lock은 트리의 것을 복사했다. 이 실행 파일은 트리의 크레이트(`hbs_run_store::list_runs`/`fold_run`, `hbs_files::load_registry`, `hbs_plan::scenario_csv::convert`)를 직접 부른다. 명령줄로 닿지 않는 이력 나열과 CSV 형식 변환을 손으로 만든 입력과 일부러 깨뜨린 입력으로 돌리는 데 썼다.
- **명령줄 흐름.** 설치 사본의 `hbs.exe`로 돌렸다.
  - 예제 셋(`templates/welcome`, `fixtures/s2/demo`, `fixtures/s3/demo`, `fixtures/s2/example`의 테스트 8개)에 `fmt --check`, `check`, `plan`, `run --simulated`, `export --format junit|csv`를 돌렸다.
  - 언어는 `--lang en|ko`, 선택은 `--test`와 `--tag`, 3단계 옵션은 `--require`, `--image`, `--arm`을 시험했다. `pack list`는 읽기만 했다.
  - `probe`와 `safe`는 없는 벤치 파일과 깨진 벤치 파일로만 돌렸다. 둘 다 벤치 파일 해석에서 멈추고 장비를 열지 않는다.
- **깨뜨린 입력.**
  - 테스트 파일: 빈 파일, BOM만, Latin-1, UTF-16, CRLF, 문법 오류.
  - 크기: 2,000,048 B(테스트 31,424개)와 2.2 MB, 70,000자 한 줄, 120,000줄.
  - 경로: 한글과 공백이 든 경로(설치, 프로젝트, `--out`, export), 긴 경로(실행 폴더 253/257/261자), 없는 파일, `.hbt`라는 이름의 폴더, 읽기 전용 파일, 잠근 파일.
  - TOML: 깨진 DUT, 모델, `hbstudio.toml`, `pack.toml`, 타입 파일. DUT와 모델은 빈 파일, `schema` 없음, 모르는 키, 이름 불일치, 모르는 역할도 넣었다.
  - 팩: 팩 없는 설치, 시뮬레이터 없는 설치, 없는 고정 판, 목록의 파일이 없는 팩.
  - 실행 폴더: 꼬리 없는 기록, 마지막 줄이 찢긴 기록, 중간이 잘린 기록, 빈 기록, UTF-8이 아닌 기록, `run.jsonl` 없음, `inputs` 없음, 바뀐 입력 사본.
  - 실행 중 끊기: 실행 중인 `hbs.exe`를 `Stop-Process`로 죽였다.
  - 동시 쓰기: 같은 `--out`에 6개와 18개의 실행을 동시에 돌렸다. 같은 파일에는 `fmt`를 두 번 돌렸다.
  - CSV 형식(하네스): 빈 파일, BOM만, 머리만, CP949, Excel식 BOM과 CRLF, 소문자 머리, `;` 구분, 100,001행과 30,000행, TC와 슬롯 차례 섞음, 같은 슬롯 두 행. `.hbt`에서 CSV로는 예제, 숫자가 아닌 제목, 대응 없는 기대를 바꿨다.
- **잘라 보기.** 데모 `fan.hbt`를 3바이트마다 잘라 `check` 206회, 9바이트마다 잘라 `run` 68회를 돌렸다. 프로필, 모델, 타입 파일, `pack.toml`, `hbstudio.toml`은 7바이트마다 잘라 `check`를 돌렸다. 패닉, 멈춤, 4 이상의 종료 코드는 없었다.

## 지적
FR-VER-1 [주요] [결함] 실행 기록 폴더에 이름이 다른 폴더가 하나라도 있으면 결과 패널의 이력 전체가 「쓸 수 없음」이 된다
   위치: `crates/hbs_run_store/src/stage_three.rs:43-50`(`list_runs`가 이름 하나에서 `InvalidName`으로 끝남), `crates/hbs_runs/src/load.rs:319-324`(`HistoryState::Failed`), `crates/hbs_view_results/src/view.rs:414-425`
   실패 방식:
   - 조건: 기록 폴더(`<프로젝트>\.hbstudio\runs`, 명령줄의 `--out`)에 실행 폴더 꼴이 아닌 하위 폴더가 하나 있다. 예: 탐색기로 복사한 `20261125T013622Z-00000001 - 복사본`, `old`, 16진이 아닌 id `…-0000000G`.
   - 관찰: `list_runs`가 목록 전체 대신 `InvalidName { name: … }` 하나를 돌려준다. 화면의 이력은 「쓸 수 없음(<폴더>: …)」 한 행이 되고, 지난 실행은 하나도 고르거나 걷거나 지울 수 없다. 방금 끝난 실행만 따로 보인다(`assembly_run.rs:127-137`).
   - 기대: 이름이 틀린 폴더만 그 이유와 함께 읽지 못한 항목 하나로 보이고, 나머지 실행은 목록에 남는다. 읽지 못한 기록이 이미 그렇게 보인다(`EntryState::Unreadable`).
   근거: 설명서 「결과 보기 > 실행 이력」(지난 실행이 한 줄씩 쌓인다), AGENTS 2절의 2(모르는 것은 원문과 함께 보이고 나머지를 가리지 않는다). 계약 `hbs_run_store.md` 15.3절이 목록 전체를 `InvalidName`으로 정했으므로 계약의 문제다.
   확인: 하네스로 돌림. 같은 폴더에서 정상이면 6개를 나열하고, 위 폴더 셋은 각각 `list error InvalidName {…}`, 일반 파일 하나는 무시한다. 화면 경로는 코드를 읽음.

FR-VER-2 [주요] [결함] 정적 검사에서 거부된 실행을 명령줄이 "사전 점검이 거부했다"로 말한다
   위치: `crates/hbs_cli/src/text.rs:903-904`. 계약 글은 `docs/interfaces/hbs_cli.md:482`(8.5절)
   실패 방식:
   - 입력: `hbs run proj\demo\tests\fan_limit.hbt --dut …rig_a.dut.toml --simulated --out …`(한계 초과의 `limit-exceeded`). 팩 없는 설치에서 `uses console`이 풀리지 않는 실행도 같다.
   - 관찰: stderr가 `hbs: preflight refused the plan (1 diagnostics). Tests did not run`, ko는 `hbs: 사전 점검이 계획을 거부했다(진단 1개)…`다. 그런데 기록 줄은 `"k":"refused","stage":"static_check"`이고, 결과 패널은 이 거부를 `정적 검사`로 적는다(`hbs_view_results/src/words.rs:307-309`).
   - 실제 사전 점검의 거부는 `hbs: [Preflight] verification-unavailable: …`처럼 다른 꼴이다. 그래서 같은 실행을 명령줄과 화면이 다른 단계로 부른다.
   - 기대: 거부한 단계의 고정 낱말 `정적 검사`.
   근거: AGENTS 2절의 3(단계를 섞지 않는다), `ux.md` 3절의 단계 낱말, 기록의 `stage`. 계약 글이 그 낱말을 정했으므로 계약의 문제다.
   확인: 명령을 돌림(종료 2, 위 글, 기록의 `static_check`).

FR-VER-3 [경미] [결함] 실행 폴더 경로가 260자를 넘으면 시뮬레이션 실행이 시작하지 못하고, 이유가 경로 길이라고 말하지 않는다
   위치: 시뮬레이터를 실행 폴더를 작업 폴더로 해서 띄운다(`hbs_cli.md` 6.4절의 `cwd: 실행 폴더`).
   실패 방식:
   - 프로젝트 경로 229자(실행 폴더 257자): 통과한다.
   - 프로젝트 경로 233자(실행 폴더 261자): `hbs: could not start simulator: …\hbs-sim.exe: spawn suspended: Spawn: 디렉터리 이름이 올바르지 않습니다. (os error 267)`, 종료 2, `launch_failed` 기록이 남는다.
   - 앱은 실행 폴더가 `<프로젝트>\.hbstudio\runs\<시각>-<id>`라 약 41자를 더한다. 그래서 프로젝트 경로가 약 218자를 넘으면 시뮬레이션을 돌릴 수 없다.
   - 기대: 실행된다. 그렇지 않으면 실행 폴더를 만들기 전에 경로 한도를 이유로 단 「쓸 수 없음(…)」.
   근거: AGENTS 2절의 7. 경로 길이의 요구는 문서에 없다(WU-4는 한글과 공백만 다룬다).
   확인: 명령을 돌림(253/257/261자).

FR-VER-4 [경미] [결함] 모델이 프로필에 없는 역할을 쓰면 `check`는 깨끗하고, `run`은 "handshake failed"로 끝나며, 기록에는 원인이 없다
   위치: `crates/hbs_simhost/src/start.rs:291`, `text.rs:131`, `lib.rs:165`. 계약 `hbs_bench.md` 5절(역할이 프로필에 있는지는 `World::new`가 본다)
   실패 방식:
   - 입력: `board.sim.toml`의 `emit = { role = "nope", … }`.
   - `hbs check`: 출력이 없고 종료 0이다.
   - `hbs run`: stderr가 `hbs-sim: 쓸 수 없음(서빙하지 않음): the world cannot be built: role nope is not in the world`와 `hbs: simulator handshake failed: Output closed`이고 종료 2다.
   - 기록과 내보내기: 기록은 `fault handshake_failed {"kind":"stdout_closed"}`뿐이고, 내보낸 CSV는 `error,handshake_failed`다. 원인(역할 `nope`)과 모델 파일의 위치가 기록에 없다. 시뮬레이터의 글은 `--lang`과 상관없이 한국어 상태 낱말과 영어가 섞인다.
   - 기대: 정적 검사가 모델의 그 줄을 파일과 위치와 함께 보인다. 적어도 실행의 기록과 화면이 시뮬레이터가 말한 원인을 싣는다.
   근거: AGENTS 2절의 2(원문과 함께 보인다), 2절의 3. 검사를 실행 때로 미룬 것은 계약의 문제다.
   확인: 명령을 돌림. 화면이 이 stderr를 보이는지는 「확인하지 못한 것」에 적었다.

FR-VER-5 [경미] [UX] 명령줄의 기본 영어 출력에 한국어 글이 섞이고, 사용자 글에 개발 단계 낱말이 남아 있다
   위치:
   - `crates/hbs_files/src/limits.rs`(`InputLimitExceeded`의 `Display`가 한국어)
   - `crates/hbs_cli/src/run.rs:443`, `566`
   - `crates/hbs_cli/src/packs/command.rs`(「명령 선언 없음」, 「선택한 팩의 실행 허용 없음」 등. 코드만 읽음)
   - `crates/hbs_simhost/src/lib.rs:165,168`
   실패 방식: `--lang` 없이 돌렸을 때 아래가 보인다.
   - 입력 한도: `hbs: big\over.hbt: could not read file: 쓸 수 없음(입력 한도): 크기 2200048바이트, 한도 2097152바이트`. `fmt`, `check`, `run` 모두 같다. 줄 한도도 「5행 길이 70032바이트…」다.
   - `--image app=nope.elf`: `hbs: --image: Unavailable (프로필에 없는 이미지: app)`.
   - `--require verified`: `hbs: [Preflight] verification-unavailable: --require verified: 3단계에는 실장비 검증 증거가 없음`. 이 글은 기록의 거절 `subject`에도 그대로 든다. 「3단계에는」은 7단계 제품에 남은 개발 단계 낱말이다.
   - 기대: 사람이 읽는 글은 고른 언어(기본 영어)로 보이고, 단계 낱말이 아닌 사실(시뮬레이션 실행에는 실장비 검증 증거가 없다)을 말한다.
   근거: `hbs_cli.md` 「사람용 출력 언어」, 설명서 「명령줄의 언어」(오류 글은 기본이 영어), `hbs_files.md` 35절(한국어 글만 정했다: 계약의 문제).
   확인: 명령을 돌림. 팩 명령 글은 코드를 읽음.

FR-VER-6 [경미] [UX] `probe`, `safe`, `pack list`의 오류가 Rust 디버그 구조 그대로 나온다
   위치: `crates/hbs_cli/src/stage_three.rs:259,277`(`{e:?}`), `crates/hbs_cli/src/packs/trust.rs:344`(`{problem:?}`)
   실패 방식:
   - `hbs probe --bench broken\desk.bench.toml`(닫히지 않은 글): `hbs: Probe: Unavailable (Toml { path: "broken\\desk.bench.toml", error: Syntax { range: Some(ByteRange { start: 23, end: 24 }), detail: "invalid basic string", excerpt: Some(Excerpt { … }) } })`.
   - 없는 파일: `(Input(Read { path: …, detail: … }))`. `hbs safe --bench <없는 파일>`도 같은 꼴이다.
   - 제품 팩 폴더가 없는 설치의 `hbs pack list`: stdout에 `hbs: registry problem: Place(Unreadable { place: Product, path: "…", detail: "…" })`가 나오고 종료 2다.
   - 같은 원인을 `check`와 `run`은 `hbs: <경로>:2:13: invalid TOML: …`, `hbs: pack location product: <경로>: could not read: …`처럼 사람의 글로 보인다.
   - 기대: 같은 사람의 글(8.2절 꼴). 안전 명령 `safe`가 실패할 때도 그렇다.
   근거: `hbs_cli.md` 1절("오류 열거에는 Display가 없고, CLI가 오류 값을 8절의 표에 대응시킨다").
   확인: 명령을 돌림.

FR-VER-7 [경미] [UX] `hbs export`의 오류 글에 `hbs:`가 두 번 들고 `\\?\` 경로 접두가 붙는다
   위치: `crates/hbs_cli/src/export.rs:35-36`(`canonicalize`와 `text::store`)
   실패 방식:
   - 찢긴 기록: `hbs export · <폴더> · hbs: \\?\D:\…\run1\run.jsonl: truncated final line. Incomplete record (line 12)`.
   - `inputs` 없음: `… · Input sha256:… : hbs: \\?\D:\…\inputs\…: could not read: …`.
   - 실행 폴더 대신 `--out` 폴더를 준 경우도 같은 꼴이다.
   - 기대: 설명서의 꼴 「hbs export · {폴더} · {원인}」. 경로는 사용자가 아는 철자다.
   근거: 설명서 「실행 기록 내보내기 > 실패할 때 보이는 글」.
   확인: 명령을 돌림(종료 코드 2는 설명서대로다).

FR-VER-8 [경미] [UX] `.hbt`를 CSV로 바꿀 때의 거부 이유가 실제 원인을 말하지 않고, 바꿀 수 있는 줄까지 「표현할 수 없는 구조」로 표시한다
   위치: `crates/hbs_plan/src/scenario_csv/reverse.rs`(`convert(Format::Hbt)`)
   실패 방식:
   - 예제 `welcome.hbt`(std 팩만): 네 줄이 모두 「변환할 수 없음(표현할 수 없는 구조: <그 줄 그대로>)」이다. `uses console uart` 줄도 그렇다. 세부 칸은 원문을 되풀이할 뿐이다.
   - 숫자 제목에 `within 1 s full` / `expect uart.line contains "READY"`를 둔 파일: `uses`와 `expect`가 「표현할 수 없는 구조」다. 대응이 없는 것인데 `풀리지 않음`이 아니다.
   - `test Boot check` / `step 1` / `wait 12 ms`: 세 줄이 모두 「표현할 수 없는 구조」다. 그런데 `test 1` 아래의 같은 `step 1`과 `wait 12 ms`는 바뀐다. 테스트 둘 가운데 하나만 제목이 숫자가 아니어도 그 아래 줄이 모두 그렇게 표시된다.
   - 기대: 원인을 이름 짓는 이유. 숫자가 아닌 제목, 대응 없음은 `풀리지 않음`. 원인이 아닌 줄은 거부로 보이지 않는다.
   근거: 설명서 「줄마다 보이는 거부」와 「변환을 거부하는 경우」(숫자가 아닌 테스트나 step 제목), `scenario-csv.md`("숫자가 아닌 제목 … 이유와 원문을 보인다", "대응 없는 명령은 … Unresolved"), ACC-7.7.
   확인: 하네스로 돌림(`install\packs`로 지은 레지스트리).

FR-VER-9 [경미] [UX] 영어 출력의 수 표현이 틀린다
   위치: `crates/hbs_cli/src/text.rs:237`, `903`, `1103`
   실패 방식: 오류가 하나일 때 `formatting refused (1 errors listed above)`, `cannot use contents (1 errors listed above)`, `preflight refused the plan (1 diagnostics)`가 나온다. 기대는 단수형이다. `Invalid TOML`과 `invalid TOML`처럼 대소문자도 메시지마다 다르다.
   근거: 문서 없음(영어 화면 품질).
   확인: 명령을 돌림.

FR-VER-10 [경미] [제안] 테스트 파일 여럿을 한 번에 돌리면 결과 줄로는 어느 파일의 테스트인지 알 수 없다
   위치: `hbs_cli.md` 7.1절의 줄 꼴 `[<단계>] <판정>: <제목>`
   실패 방식: `hbs run welcome.hbt second.hbt …`(같은 제목)의 결과 줄이 `[Simulation run] Passed: Welcome banner`와 `[Simulation run] Failed: Welcome banner`다. 어느 파일이 실패했는지 stdout으로는 알 수 없다. JUnit은 classname으로 가른다. 기대: 파일이 둘 이상인 실행에서는 줄이 파일을 가린다.
   근거: 문서 없음(제안). OD-66 (a)가 여러 파일 실행을 열었다.
   확인: 명령을 돌림.

FR-VER-11 [경미] [제안] 명령줄 도움말이 없고, 사용법 줄이 명령과 옵션을 다 보이지 않는다
   위치: `crates/hbs_cli/src/main.rs`(`usage_line`)
   실패 방식: `hbs --help`, `hbs help`, `hbs --version`은 모두 `unknown argument`와 `run`의 2단계 사용법 줄뿐이다. `run`의 사용법 줄에는 `--bench`, `--arm`, `--image`, `--require`가 없다. 명령 목록은 인자 없이 불렀을 때의 오류 글에만 나온다. 기대: 명령과 옵션을 찾을 길이 있다.
   근거: 문서 없음(제안).
   확인: 명령을 돌림.

FR-VER-12 [경미] [제안] 마지막 줄만 찢긴 기록은 앞의 온전한 줄까지 열거나 내보낼 수 없다
   위치: `crates/hbs_run_store/src/stage_three.rs:86-110`(`fold_run_with`), `crates/hbs_cli/src/export.rs`
   실패 방식:
   - 꼬리만 없는 기록: `hbs export`가 종료 0이고, 돈 테스트와 `[run] error incomplete`를 낸다.
   - 마지막 줄이 찢긴 기록: 앞 11줄이 온전해도 종료 2이고 아무것도 내지 않는다. 화면은 「쓸 수 없음(… 12행 · 끝 LF 없음 …)」만 보인다(코드를 읽음).
   - 실행 중 `hbs.exe`를 죽였을 때는 줄 경계에서 끝나 꼬리 없는 경우가 되었다. 찢긴 줄은 쓰는 도중의 정전 같은 때 생긴다.
   - 기대(제안): 온전한 줄까지 「기록 미완」으로 보이고 내보낸다.
   근거: `hbs_run_store.md` 16절("접은 결과는 발행하지 않는다")은 지금 동작대로다. 제안이다.
   확인: 명령과 하네스로 돌림.

FR-VER-13 [경미] [제안] 내보낸 문서에 실패의 근거와 "DUT 모델 없음"이 없다
   위치: `hbs_record` 내보내기 판 1
   실패 방식:
   - 실패한 테스트의 JUnit은 `<failure type="fail"/>`뿐이다. 메시지, 기대, 관측된 값이 없다.
   - 프로필에 모델이 없는 실행은 명령줄에서 `[Simulation run] No DUT model`을 보인다. 그런데 JUnit과 CSV에는 그 사실이 없고 `fail`만 있다. CI에서 읽는 사람은 모델이 없어 실패한 것을 알 수 없다.
   근거: AGENTS 2절의 6(없는 것은 없다고 보인다), EXE-6(이 내용을 요구하지 않는다). 제안이다.
   확인: 명령을 돌림.

FR-VER-14 [경미] [제안] 빈 입력이 조용히 성공한다
   위치: `hbs check`, CSV 가져오기
   실패 방식:
   - 테스트가 하나도 없는 `.hbt`(빈 파일, BOM만)에 `hbs check`를 하면 출력 없이 종료 0이다. 같은 파일의 `run`은 「no tests」와 종료 3이다.
   - 머리 행만 있는 CSV는 변환에 성공해 빈 `.hbt`가 된다. 가져오기는 테스트 없는 파일을 만든다(하네스로 확인).
   - 기대(제안): 검사한 테스트가 없다는 사실을 한 줄로 보인다.
   근거: `ux.md` 3절(앞 단계의 성공을 뒤 단계처럼 보이지 않는다). 계약 20.5절은 지금 동작대로다. 제안이다.
   확인: 명령과 하네스로 돌림.

## 잘 되어 있는 것
- **동시 실행.** 같은 `--out`에 동시에 돌린 6개와 18개의 실행이 id 1부터 차례로 겹치지 않는다. 입력 사본은 바이트가 같으면 하나로 공유된다. 17번째는 16번 시도 뒤 덮어쓰지 않고 거부된다.
- **실행 중 끊기.** 실행 중에 `hbs.exe`를 죽이면 `hbs-sim.exe`도 끝나고, 기록은 줄 경계에서 멈춘다. 내보내기는 그때까지 돈 테스트와 `incomplete`를 보인다.
- **입력 한도.** 2 MiB와 64 KiB 줄 한도가 읽기 전에 거절된다. 31,424개 테스트 파일도 한도 안에서 `check` 1 s, `plan` 5 s(debug)다. 2,000개 테스트 실행은 6 s다.
- **경로.** 한글과 공백이 든 설치, 프로젝트, 출력, 내보내기 경로가 모두 동작한다.
- **`fmt`.** CRLF를 보존한다. 읽기 전용 파일과 잠근 파일은 실패하고 원본을 남기며, 임시 파일을 남기지 않는다.
- **내보내기.** en과 ko에서 바이트가 같다. CSV는 BOM이 없고 CRLF이며, JUnit은 LF다. 판정 없음은 `skipped no_verdict_line`이고 통과로 보이지 않는다. 사용법 오류의 글은 설명서 표와 같다.
- **견고함.** 잘라 보기 약 600회에서 패닉과 멈춤이 없다.
- **CSV 형식.** UTF-8 BOM과 CRLF(Excel)는 받는다. CP949와 100,001행은 이유와 함께 거부한다.

## 확인하지 못한 것
- 화면: 모든 화면의 실제 모습, 초점, 긴 글의 잘림. 소유자 확인 필요.
- FR-VER-4: 앱에서 같은 실패 때 시뮬레이터의 stderr 원인이 화면이나 알림에 보이는지 확인하지 못했다.
- `hbs engine` 모드를 직접 몰지 않았다. 앱 쪽 길은 `hbstudio` 통합 시험(`run::real::*`)이 통과한 것으로만 봤다.
- `pack test`, `pack enable`은 `%LOCALAPPDATA%\hbstudio\station`에 쓰므로 돌리지 않았다. 유효한 벤치의 `probe`, `safe`, `run --bench`는 장비 안전 때문에 돌리지 않았다.
- 실행 중 Ctrl+C, 콘솔 닫기, 절전과 재개 알림.
- release 빌드의 성능(R1~R5)은 재지 않았다.

REVIEW FR-VER 39564011 findings=14
