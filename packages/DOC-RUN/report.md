# DOC-RUN 보고
- rev: 18 | package: DOC-RUN | status: done
- branch: pkg/DOC-RUN | commit: 5abe586d58b20ec4b1cdbf807dedded6e2b71e47 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- 새 파일 `docs/architecture/runtime.md`(451줄) 하나를 worktree `D:\hbstudio-wt\n7`에 커밋했다. 머리에 "main `20eff48` 기준."이 있다. 작업 트리는 깨끗하다.
- 절은 일곱이다.
  1. 프로세스와 실행 파일: Mermaid 그림 하나(사각 노드만), 실행 파일마다 진입점·띄우는 쪽·argv·cwd·환경·종료 정책·stdio를 적은 표, 시험 전용 실행 파일 셋, 짝마다 정상 끝·EOF·상대의 죽음·강제 종료의 길을 적은 표, 고아 어댑터, 엔진 모드의 끝 코드.
  2. 통로와 프로토콜: 통로 다섯(제어, 장비 묶음 A~D, 지식 MCP, 조작 MCP와 이름 있는 파이프, ACP)의 요약 표와 통로마다의 절. 양 끝의 크레이트, 바이트의 꼴, 흐름 제어와 한도, 계약 문서, 기준 대화록 폴더를 적었다.
  3. 스레드와 실행기: 비동기 런타임이 없다는 것과 그 대신 쓰는 것(gpui 실행기, `block_on`, `hbs_rpc::wait_until`), `hbs_rpc`의 연결마다의 스레드, 프로세스마다의 스레드 표. 스레드 이름은 코드의 철자다.
  4. 주요 흐름 열하나(4.1~4.11). 흐름마다 크레이트와 대표 파일의 번호 목록, 지키는 규칙 번호, 규범 링크, 검증 수준이 있다.
  5. 디스크 위의 상태: 프로젝트 폴더, 실행 기록 하나, PC 단위 저장(로밍의 설정, 로컬의 UI 상태·사용자 팩·`station\`·대화 폴더·Codex 홈), 쓰는 쪽과 읽는 쪽의 표.
  6. 빌드와 설치 배치: `[[bin]]`의 표, 설치 배치와 찾는 규칙, 소스 빌드에서 실행 폴더로 가는 길이 없다는 사실과 시험이 배치를 짓는 자리, 두 셸의 입구.
  7. 시간과 시계: `ClockName` 넷과 각각의 자리, 기록 머리의 시계, 벽시계가 쓰이는 곳, 실제 시간 한도의 상수 표.

## 수용 기준별 근거

1. **목표 1~7의 절과 흐름 열하나.** 1~7절이 목표 1~7이다. 4절에 목표 4의 흐름 열하나가 모두 있다:
   - 4.1 폴더 열기와 분석
   - 4.2 편집과 저장
   - 4.3 검사(문제 패널과 `hbs check`)
   - 4.4 시뮬레이션 실행
   - 4.5 벤치 실행(무장, 가드, 안전 계획, 정지와 두 번째 정지)
   - 4.6 디버그 세션
   - 4.7 모니터
   - 4.8 결과와 기록 읽기와 내보내기
   - 4.9 팩 설치와 허용과 적합성
   - 4.10 AI 대화 한 턴과 변경 검토
   - 4.11 AI 조작 한 건(승인 카드와 설정 11, 벤치 실행의 사람 확인)
2. **띄우는 쪽의 코드 자리와 통로의 양 끝.**
   - 1.2절의 표는 실행 파일마다 띄우는 쪽을 크레이트와 파일로 적는다. 예: 엔진은 `hbs_station` `src/session.rs`의 `Station::start_session` → `hbs_engine_client` `src/lib.rs`의 `launch`다. 시뮬레이터는 `hbs_cli` `src/session.rs` → `hbs_link` `src/session.rs`다. 드라이버는 `hbs_cli` `src/bench/connection.rs` → `hbs_link` `src/host.rs`다. 코드 명령은 `hbs_link` `src/command/process.rs`, 에이전트는 `hbs_agent` `src/acp/mod.rs`다.
   - 두 MCP 서버는 앱이 아니라 에이전트가 띄운다. 그래서 실행 줄을 짓는 자리(`hbs_agent` `src/conversation.rs`의 `open_servers`)를 적었다.
   - 2절의 표와 2.1~2.5절은 통로마다 양 끝의 크레이트와 계약 문서를 적는다.
3. **경로, 식별자, 링크.** 확인 스크립트를 이 꾸러미 밖(세션의 scratchpad)에 두고 `python -I check_doc.py D:/hbstudio-wt/n7 docs/architecture/runtime.md`로 돌렸다. 스크립트는 커밋하지 않았다.
   - **링크.** 상대 링크마다 파일이 있는지 보고, `#` 절 링크는 대상 파일의 머리를 GitHub 앵커 규칙으로 바꿔 대조했다. 그 규칙은 소문자로 바꾸고, 글자·숫자·결합 표시·공백·`-`·`_` 밖의 문자를 지우고, 공백을 `-`로 바꾸는 것이다. 이 규칙이 맞는지는 `hbs_link.md`에 이미 있는 링크 `hbs_wire.md#32-계약-39--코드-명령의-묶음-d`가 같은 철자로 나오는 것으로 확인했다.
     - 결과: 링크 116개가 저장소의 파일과 절을 가리킨다. 예외는 아직 없는 코드 지도 파일로 가는 여섯이다: `code-map/pure.md`, `code-map/io.md`, `code-map/app.md`, `code-map/io.md#hbs_link`, `code-map/app.md#hbstudio`, `code-map/pure.md#hbs_engine`. 문서 첫 문단에도 이 예외를 적었다.
     - 바깥 URL은 0개다.
   - **backtick 안의 토큰.**
     - 방법: 경로 꼴의 토큰은 `git ls-files`의 파일이나 폴더, 그 꼬리, `git grep -F`로 찾았다. 그 밖의 토큰은 `git grep -I -F -q`로 `crates`, `tools`, `ops`, `packs`, `templates`, `conformance`, `fixtures`, `Cargo.toml`, `docs`(이 문서는 빼고)에서 찾았다. `<…>`, `%…%`, `…`, `*`가 든 자리 표시 꼴은 눈으로 보았다.
     - 결과: 토큰 657개 가운데 그 철자로 바로 찾지 못한 것은 여덟이고 모두 이유가 있다.
       - `20eff48`: 기준 커밋이다.
       - `.hbs-removed\`: 코드의 `DELETED_FOLDER = ".hbs-removed"`다.
       - `[profile.release]`: 뿌리 `Cargo.toml`에 그것이 없다고 적은 자리다.
       - `cargo build -p hbstudio`: 명령이다.
       - `hbs-driver-gdb.exe`: `[[bin]] hbs-driver-gdb`의 빌드 산출물 이름이다.
       - `install\hbs-sim.exe`: `crates/hbstudio/tests/support/engine.rs`가 `install`과 `"hbs-sim.exe"`를 이어 짓는 경로다.
       - `station\conformance-work\`: 저장소 뿌리 아래의 `conformance-work`(`crates/hbs_cli/src/packs/testing.rs`)다.
       - `target\release\`: 빌드 결과 폴더다.
     - `타입::메서드` 꼴 열셋은 그 메서드가 그 타입의 `impl`에 있는지 grep과 `impl` 줄로 손으로 보았다: `Declarations::open`, `DriverPackage::launch`, `EndpointHost::{launch, invoke, restart, finish}`, `EngineControl::start_debug`, `MachineLocks::release`, `Runs::start_debug`, `Station::start_session`, `Worker::end`, `hbs_engine_client::launch`, `hbs_rpc::mcp`.
   - **사실.** 사실의 원천은 코드다. 넷으로 나눈 읽기 전용 조사(엔진 쪽, 시뮬레이터·어댑터·드라이버, 앱 쪽, 디스크·빌드)를 맡기고, 문서에 쓴 주요 사실은 다시 직접 열어 확인했다. 직접 확인한 것:
     - 띄우는 자리마다의 `LaunchSpec`(`grep "LaunchSpec {"`, `grep "Termination::"`)
     - 스레드 이름 전부(`grep '.name('`, `grep '"rpc-…"'`, `grep '"adapter-…"'`)
     - `HEARTBEAT_LIMIT`, `T1_MS`, `T2_MS`, `PAUSE_LIMIT_MS`, `IDLE_LIMIT_MS`, `KICK_PERIOD_MS`, `EOF_DEADLINE_MS`, `LATENCY_BOUND_MS`, `HostLimits::PRODUCT`, `PROCESS_LIMIT`의 값. 사람의 줄의 한계가 `PAUSE_LIMIT_MS`라는 것도 `hbs_engine` `src/walk.rs`에서 보았다.
     - `ClockName`과 `RunTarget`의 시계, 제어 메서드 표(`spelling_table!(Method, 32, …)`), 장비 메서드 표
     - `Install::beside`, `app_places`, `engine_path`, `run_folder_place`, `containment()`의 유일한 호출 자리, `Install::templates()`에 제품 호출자가 없다는 것, `include_str!`로 넣는 적합성 벡터와 `include_bytes!`로 넣는 환영 예제
     - `.write-lock`, `reviewed-run-inputs.txt`, `codex-home`, `.editorconfig`, `.gitignore`의 철자
4. **규범과 코드가 다른 곳.** "리드에게 요청"에 위치, 규범의 글, 코드의 사실을 적었다. 어느 쪽도 고치지 않았다.
5. **핵심 gate PASS.** 아래 출력은 커밋 `5abe586`의 트리에서 돌린 것이다.

## 설계 결정과 이유

- **지도이지 규범이 아니다.** 규칙은 번호(DR-n, In)로만 가리켰다. 메시지의 꼴과 뜻은 계약의 절로 링크하고 한두 문장으로 줄였다(공통 판단 3). 상수는 값과 자리만 적었다. 그래야 코드를 찾아갈 수 있고 규범을 되풀이하지 않는다.
- **파일 경로는 크레이트와 그 크레이트 안의 상대 경로다**(`hbs_cli` `src/run.rs`). 표가 넓어지지 않게 하려는 것이고, 읽는 법은 문서 머리에 적었다. 크레이트 안의 지도는 code-map의 몫이라(판단 2) 대표 파일까지만 적었다.
- **스레드는 이름으로 적었다.** 코드의 `.name(...)`과 같은 철자라서 grep 하나로 그 자리에 간다.
- **검증 수준은 requirements.md 4장의 항목 id와 그 상태 낱말 그대로다**(공통 판단 4). 실장비로 확인하지 않은 것과 실제 AI 에이전트로 확인하지 않은 것은 흐름마다 그렇다고 적었다(4.5, 4.7, 4.9, 4.10, 4.11).
- **PC 단위 경로는 `%LOCALAPPDATA%`, `%APPDATA%` 꼴로 적었다**(공통 판단 8). 코드는 환경 변수를 읽지 않고 known-folder 호출을 쓴다는 것을 5절 머리에 적어, 표기를 동작으로 오해하지 않게 했다.
- **"없다"도 사실로 적었다.** 소스 빌드에서 실행 폴더를 만드는 길(6.3), 엔진의 진단 파일, 앱의 MCP 클라이언트 사용처, `templates\`와 `conformance\`를 실행 중에 읽는 자리가 그것이다. 모두 코드를 찾아보고 없음을 확인한 것이다.
- **4.4의 차례**는 `hbs_cli.md` 6.1의 순서표와 맞췄다: 적재, 계획, 실행 폴더, `Started`, 사전 점검의 거부.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n7 scope=D:\hbstudio-wt\coord\packages\DOC-RUN\scope.txt base=20eff4853b89b09e859867a6f6a6d360df6ab875; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\n7\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 843 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3303 files (3291 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 863 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 코드 지도 링크 여섯은 DOC-MAP1~3이 병합되기 전까지 닿지 않는다. 앵커는 공통 판단의 꼴(`## hbs_xxx`)을 가정했다: `io.md#hbs_link`, `app.md#hbstudio`, `pure.md#hbs_engine`. 세 파일이 그 머리를 쓰지 않으면 링크를 맞춰야 한다.
- 개수는 기준 트리에서 센 것만 적었다. 제어 메서드 32개, 조작 도구 서른다섯, 링크 상한 같은 코드 상수다. 줄 수와 시험 수는 적지 않았다.
- 실제 앱이나 프로세스를 띄워 본 것은 없다(판단 4). 모든 동작 서술은 코드, 시험, 계약, 기준 대화록을 읽어서 쓴 것이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

규범과 코드가 다르거나 규범의 글이 코드와 어긋나는 곳이다. 어느 쪽도 고치지 않았다.

1. **시뮬레이터의 종료 정책.**
   - 위치: `docs/interfaces/hbs_cli.md` 6.4절의 첫 항목.
   - 규범의 글: "`hbs_rpc::connect_device`에 `LaunchSpec { executable: install.sim_host(), args, cwd: 실행 폴더, environment: Environment::ExplicitOnly(vec![]), termination: Termination::Cooperative }`와 `DevicePolicy`를 준다".
   - 코드의 사실: 시뮬레이터는 `crates/hbs_link/src/session.rs`의 `Link::launch` → `launch_endpoint`가 `termination: Termination::SafeOnEof`로 띄운다. 같은 파일 324행의 `Link::launch` 문서 주석도 "cooperative termination"이라고 쓴다.
   - `docs/interfaces/hbs_link.md` 2절("시뮬레이터를 포함하여 모든 접속점은 `Termination::SafeOnEof`다")과 설계 7장("시뮬레이터 호스트도 `SafeOnEof`로 띄운다")은 코드와 같다. 그래서 낡은 것은 `hbs_cli.md` 6.4절의 1단계 글과 그 주석으로 보인다.
   - `runtime.md`는 코드대로 `SafeOnEof`라고 적었다.
2. **엔진의 "시작할 때" 확인과 고아 처리의 때.**
   - 위치: `docs/design/07-engine.md`의 「프로세스 모델」과 「장비 소유와 통전 기록부」.
   - 규범의 글은 둘이다:
     - "엔진은 시작할 때 자기가 '닫히면 전부 죽이는 job' 안에 있는지, 벗어날 수 있는지 확인하고 무장 기록에 적는다."
     - "비정상 종료 뒤의 다음 시작은 아직 살아 있을 수 있는 채널을 이름으로 알리고, 자기가 남긴 고아 어댑터를 끝낸 뒤 '안전 상태로'를 제안한다."
   - 코드의 사실:
     - `hbs_rpc::containment()`를 부르는 곳은 제품 코드에서 `crates/hbs_cli/src/bench/execute.rs`의 `bind` 하나다. 벤치 세션이 장비를 묶을 때 장비마다 Job 확인을 짓는다. 엔진 프로세스의 시작(`engine_at`, `serve`)에서는 확인하지 않는다.
     - 고아 처리(`OrphanRecovery::at_start`, `crates/hbs_cli/src/machine.rs`)는 `crates/hbs_cli/src/bench/mod.rs`의 `before_lock`에서만 돈다. `before_lock`은 벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행 때 지난다. 엔진 프로세스의 시작에서는 돌지 않는다.
   - "시작"이 벤치 세션의 시작을 뜻한다면 코드와 같고, 엔진 프로세스의 시작을 뜻한다면 다르다. 글을 좁힐지 정해 주기 바란다. `runtime.md`는 코드대로 적었다(1.3절의 고아 어댑터, 4.5절의 2번).
3. **소스 빌드에서 실행 폴더로 가는 길.**
   - 위치: 뿌리 `README.md`의 "Build and test"와 "Running a build", `docs/manual/README.md`의 「적합성과 템플릿」.
   - 글: README는 `.\tools\cargo.ps1 build --release -p hbstudio`를 빌드 입구로 적는다. "Running a build"는 `hbstudio.exe` 곁에 `hbs.exe`, 그 곁에 `hbs-sim.exe`, `packs\`, `hbs_knowledge_mcp.exe`, `hbs_control_mcp.exe`가 있어야 한다고 적는다. 설명서는 "설치 폴더의 `templates\` 아래에 실린 드라이버 템플릿 팩은 아홉"이라고 쓴다.
   - 코드의 사실:
     - `-p hbstudio`는 `hbstudio.exe`만 짓는다(`hbstudio`는 `hbs_cli` 같은 꾸러미에 의존하지 않고, cargo는 의존 꾸러미의 실행 파일을 짓지 않는다).
     - 실행 파일과 `packs\`를 한 폴더에 모으는 스크립트나 코드가 저장소에 없다. README는 "There is no installer"라고 그 사실을 적는다.
     - `<설치>\templates\`는 `Install::templates()`가 경로를 짓기만 하고, 그 접근자를 부르는 곳은 시험 `crates/hbs_cli/tests/surface/stage_three.rs` 하나다. 제품 코드는 템플릿 폴더를 읽지 않는다(환영 예제만 `include_bytes!`로 넣는다).
   - 모순은 아니지만 이어받는 사람이 앱을 처음 띄울 길이 문서에 없다. 실행 폴더를 짓는 길을 둘지, README와 설명서의 글을 맞출지 정해 주기 바란다.
4. **`hbs_cli`의 `futures` 기능.**
   - 위치: `docs/architecture/dependencies.md` 1장 `futures` 행과 그 아래 "`futures`의 `block_on` 예외".
   - 글: 표는 `hbs_cli`를 `futures`의 일반 의존(`executor` 없음)으로 적고, `executor`를 더한 일반 의존은 `hbs_simhost`, `hbs_link`, `hbs_adapter`, `hbs_driver_std`라고 적는다. 예외의 글은 엔진 호스트 `hbs_link`와 `hbs_cli`가 `executor`를 "켤 수 있다"고 적는다.
   - 코드의 사실: `crates/hbs_cli/Cargo.toml`은 `futures.workspace = true`(기능 없음)다. 그런데 `crates/hbs_cli/src/engine_control.rs`와 `src/session.rs`가 `futures::executor::block_on`을 부른다. `hbs_link`가 켠 `executor` 기능이 기능 통합으로 들어와서 컴파일된다.
   - 경미하다. 매니페스트에 기능을 밝힐지, 대장의 글을 맞출지 정해 주기 바란다.
5. **이미 계약에 적힌 열린 물음.** 엔진 모드의 제어 EOF와 심장박동 만료의 끝 코드(지금 0)는 `hbs_cli.md` 22.5절이 "이 계약이 정하지 않았다"로 이미 주도 세션에 요청해 둔 것이다. `runtime.md` 1.3절에 그 사실만 적었다.

REPORT DOC-RUN 5abe586d58b20ec4b1cdbf807dedded6e2b71e47 gate=PASS
