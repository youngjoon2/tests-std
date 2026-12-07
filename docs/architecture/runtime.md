# 실행 구조

main `20eff48` 기준. 뒤의 병합이 바꾼 자리는 그 자리에 꾸러미와 main 커밋을 적었다(두 번째 블랙박스 검토의 고침 BB2-FIX와 남은 후속의 정리 FU3의 몫은 꾸러미 FU3-DOC이 main `7edf2ef9`의 코드로 맞췄다. 독립 리뷰 FU3-REVIEW 뒤의 고침 FU3-CONF, FU3-FIX-B, FU3-FIX-C, FU3-FIX-A의 몫은 꾸러미 FU3-FIX-D가 main `899fadf5`의 코드로 맞췄다. 외부 패키지의 소스를 저장소에 담은 꾸러미 VENDOR의 몫(6.3절, 6.4절)은 꾸러미 VENDOR-DOC가 main `6288a539`로 맞췄다. 벤치의 로컬 층을 앱이 보내고 쓰는 꾸러미 LB-G의 몫(4.5절, 5.1절)은 문서 정리 꾸러미 DOC-REV가 main `e69884a4`의 코드로 맞췄다. UI/UX 리뷰(UXR) 물결 2와 3의 몫은 꾸러미 UXR-DOC2가 main `9531520`의 코드로 맞췄다).

지금 트리가 실제로 도는 방식을 한데 적은 지도다: 떠 있는 프로세스와 그것을 띄우는 자리(1절), 프로세스 사이의 통로(2절), 프로세스마다의 스레드(3절), 사용자의 동작 하나가 지나는 크레이트(4절), 디스크에 남는 상태(5절), 빌드와 설치 배치(6절), 시계(7절). 규범이 아니다. 지켜야 할 규칙은 [overview.md](overview.md)의 DR-1~DR-8과 I1~I15이고, 뜻과 이유는 [설계](../design/README.md)와 계약 문서(`docs/interfaces/`)에 있다. 여기서는 그 절로 링크하고, 코드가 규칙을 어디서 지키는지만 번호로 가리킨다. 크레이트 안의 파일마다의 지도는 [code-map/pure.md](code-map/pure.md), [code-map/io.md](code-map/io.md), [code-map/app.md](code-map/app.md)이고, 그 색인은 [code-map/README.md](code-map/README.md)다.

파일 경로는 크레이트 폴더에서의 상대 경로다(`hbs_cli`의 `src/run.rs`는 `crates/hbs_cli/src/run.rs`). 처음 읽는 사람은 1절과 2절을 읽고, 고칠 동작의 흐름(4절)과 그 흐름이 링크한 계약으로 간다.

## 1. 프로세스와 실행 파일

### 1.1 한눈에

```mermaid
flowchart TD
    P[사람] --> APP[hbstudio.exe]
    CI[사람 또는 CI] --> CLI[hbs.exe run, check, pack ...]
    APP -->|"제어 통로, stdio, Cooperative"| ENG[hbs.exe engine]
    ENG -->|"장비 프로토콜, stdio, SafeOnEof"| SIM[hbs-sim.exe]
    ENG -->|"장비 프로토콜, stdio, SafeOnEof"| DRV[hbs-driver-std.exe 또는 팩의 코드 드라이버]
    ENG -->|"묶음 D, stdio, OwnedTree"| CMD[코드 명령 프로세스]
    CLI -->|"장비 프로토콜"| SIM
    CLI -->|"장비 프로토콜"| DRV
    DRV --> DEV[장비]
    APP -->|"ACP, stdio, OwnedTree"| AG[AI 에이전트]
    AG -->|"MCP, stdio"| KN[hbs_knowledge_mcp.exe]
    AG -->|"MCP, stdio"| OP[hbs_control_mcp.exe]
    OP -->|"이름 있는 파이프"| APP
```

- 앱은 장비에 닿지 않는다. 장비에 바이트를 보내는 것은 드라이버 프로세스뿐이고, 장비 통신 크레이트 `hbs_transport`는 드라이버만 링크한다(DR-3).
- 제품의 프로세스를 띄우는 코드는 `hbs_rpc` 하나다(DR-3). 시험에서는 `hbs_testkit`의 감독기도 띄운다. 아래의 "띄우는 쪽"은 `hbs_rpc::connect`나 `hbs_rpc::connect_device`에 `LaunchSpec`을 주는 자리다. `LaunchSpec`은 실행 파일의 절대 경로, argv, cwd, 환경(`Environment`), 종료 정책(`Termination`)을 모두 요구하고 기본값이 없다. PATH 탐색, 셸 문자열, `.cmd`는 없다([hbs_rpc.md](../interfaces/hbs_rpc.md)).
- 종료 정책은 셋이다(`hbs_rpc` `src/process.rs`의 `Termination`). `Cooperative`는 stdin을 닫고 기다리기만 한다. `OwnedTree`는 강제로 끝낼 수 있는 프로세스 트리다. `SafeOnEof`는 연결의 Job 안에 두되 닫혀도 죽이지 않는다: 연결을 잃은 자식은 stdin EOF를 보고 저장한 안전 계획을 한 뒤 스스로 끝난다(I8, [hbs_rpc.md 「SafeOnEof와 장비 연결의 넓힘」](../interfaces/hbs_rpc.md#safeoneof와-장비-연결의-넓힘-계약-31과-단위-33a)).
- 앱은 지식 서버와 조작 서버를 띄우지 않는다. 앱이 ACP `session/new`의 `mcpServers`에 그 실행 줄을 적고, 에이전트가 띄운다.

### 1.2 실행 파일과 띄우는 자리

| 실행 파일 | 진입점 | 띄우는 쪽 | argv | cwd, 환경, 종료 정책 | stdio |
|---|---|---|---|---|---|
| `hbstudio.exe` | `hbstudio` `src/main.rs` → `Assembly::start`(`src/assembly.rs`) | 사람 | 읽지 않는다. 명령줄과 환경 변수를 읽지 않는다 | — | 콘솔이 없다(`windows_subsystem = "windows"`). 창을 열기 전의 실패만 stderr와 0 아닌 끝 코드로 남는다([hbstudio.md 49.3](../interfaces/hbstudio.md#493-시작의-차례-계획-74의-1)) |
| `hbs.exe engine` | `hbs_cli` `src/main.rs` → `engine_at`(`src/engine_control.rs`) | 앱: `hbs_station` `src/session.rs`의 `Station::start_session` → `hbs_engine_client::launch`(`src/lib.rs`) | `engine` 하나 | 실행 파일의 폴더, `InheritAndOverride`(바꾸는 것 없음), `Cooperative` | stdin·stdout은 제어 통로(2.1). stderr는 진단이고 `EngineDiagnostics`(`src/engine_output.rs`)가 쓴다. 앱은 `ClientEvent::Stderr`로 따로 받는다 |
| `hbs.exe`의 그 밖의 명령 | 같은 `main` | 사람, CI | `run`, `fmt`, `check`, `plan`, `export`, `pack`, `probe`, `safe`, `permit`, `help`. 사용법 줄은 `src/main.rs`의 상수다. `run`·`check`·`plan`의 `--suite`(ADR 0058)는 묶음 파일을 먼저 한 번 읽어(`src/suite.rs`) 보통 명령으로 바꾼다 | — | stdout은 결과, stderr는 진단 |
| `hbs-sim.exe` | `hbs_simhost` `src/main.rs` → `host`(`src/lib.rs`) | 시뮬레이션 실행: `hbs_cli` `src/session.rs` → `hbs_link` `src/session.rs`의 `Link::launch`. 적합성 시험: `hbs_link` `src/conformance/runner/opening.rs`의 `start_twin` | `--input <종류> <다이제스트> <경로>`의 반복. 종류는 차례대로 `type`(하나 이상), `units`(많아야 하나), `dut`(잎 프로필부터), `sim`(많아야 하나)이다(`src/args.rs`). 경로는 엔진이 대조해 둔 입력 사본 `<out>\inputs\<64 hex>`다 | 실행 폴더(적합성 시험은 실행 파일의 폴더), `ExplicitOnly`(빈 목록), `SafeOnEof` | 장비 프로토콜(2.2)의 받는 쪽(`hbs_rpc::serve_stdio`) |
| `hbs-driver-std.exe` | `hbs_driver_std` `src/main.rs` → `hbs_adapter::serve` | 벤치 세션: `hbs_cli` `src/bench/connection.rs`의 `DriverPackage::launch` → `hbs_link` `src/host.rs`의 `EndpointHost::launch`. 적합성 시험: `hbs_link` `src/conformance/runner.rs` | `--descriptor <기술 파일> --manifest pack.toml`. 두 경로는 팩 폴더에서의 상대 경로다(`src/load.rs`) | 팩 폴더, `ExplicitOnly`(빈 목록), `SafeOnEof` | 장비 프로토콜 |
| 팩의 코드 드라이버(`hbs-driver-gdb.exe`, `hbs-driver-t32.exe` 포함) | 두 제품 드라이버는 `hbs_driver_gdb`·`hbs_driver_t32` `src/main.rs` → `hbs_adapter::serve`. 바깥 팩은 그 팩의 프로그램 | 위와 같은 자리. 실행 줄은 `hbs_cli` `src/packs/command.rs`가 매니페스트의 `run`으로 짓는다 | `run = { program = … }`이면 인자 없음(두 제품 드라이버는 인자를 받지 않는다). `interpreter = "python"`이면 이 PC의 신뢰 기록에 적힌 인터프리터에 `-X utf8 -u -B <스크립트> …` | 팩 폴더, `ExplicitOnly`(빈 목록), `SafeOnEof` | 장비 프로토콜 |
| 코드 명령 프로세스 | 팩의 `run` | 엔진: `hbs_cli` `src/packs/command/host.rs`(`Host::start`) → `hbs_link` `src/command/process.rs`의 `PackProcess::open` | 위와 같은 `run` 규칙 | 팩 폴더, `ExplicitOnly`(빈 목록), `OwnedTree` | 묶음 D(`command.run`과 호스트 콜백). 계산 명령(출력의 출처 `computed`, ADR 0059)의 콜백은 호스트가 묶지 않고 바로 `rejected`로 답한다(`host.rs`, `hbs_cli.md`의 「계산 코드 명령」) |
| AI 에이전트 | 제품 밖(Claude, Codex, Copilot) | 앱: `hbstudio` `src/assembly_assist.rs` → `hbs_assist` `src/peer.rs` → `hbs_agent` `src/acp/mod.rs`의 `Client::launch` | 설정의 경로로 짓는다(`hbs_agent` `src/launch_line.rs`): Claude는 `claude_path`, Copilot은 `copilot_path`와 `--acp`, Codex는 `codex_node_path`와 `codex_entry_path` | 대화 폴더의 `edits\`, `InheritAndOverride`(Codex는 `CODEX_PATH`, `CODEX_HOME`을 더한다), `OwnedTree` | ACP(2.5) |
| `hbs_knowledge_mcp.exe` | `hbs_knowledge_mcp` `src/main.rs` | 에이전트. 실행 줄은 `hbs_agent` `src/conversation.rs`의 `open_servers`가 `session/new`에 적는다(이름 `hbstudio-knowledge`) | `--snapshot <절대 경로>` | 에이전트가 정한다 | MCP(2.3) |
| `hbs_control_mcp.exe` | `hbs_control_mcp` `src/main.rs` | 에이전트. 같은 `mcpServers`의 둘째 줄(이름 `hbstudio-operate`) | `--ticket <절대 경로>` | 에이전트가 정한다 | MCP(2.4). 앱과는 이름 있는 파이프 |

시험에만 쓰는 실행 파일이 셋 있다. 제품 설치 배치에 들지 않는다.

| 실행 파일 | 크레이트 | 하는 일 |
|---|---|---|
| `hbs-sim-faults.exe` | `hbs_simhost` | 실행 파일 곁의 `.faults` 계획대로 결함을 내는 시뮬레이터. 시험이 `hbs-sim.exe`라는 이름으로 설치 배치에 놓는다([hbs_sim.md 28절](../interfaces/hbs_sim.md#28-결함-모드-3단계-관문-계약-2444-넓힘)) |
| `hbs-adapter-rig.exe` | `hbs_adapter` | 런타임을 어댑터 프로세스에 올려 그 크레이트 자기 시험을 돌린다 |
| `hbs-peer.exe` | `hbs_testkit` | 재생 상대. 곁의 대본(`.script`)대로 원문 바이트로 답하고 받은 줄을 일지(`.journal`)에 적는다. `hbs_rpc`를 쓰지 않는다 |

제품 팩의 계산 코드 명령 프로그램이 하나 있다(계약 변경 P2-C, [ADR 0059](../adr/0059-calc-code-commands.md). 꾸러미 CALC-N2가 지었다).

| 실행 파일 | 크레이트 | 띄우는 쪽과 통로 |
|---|---|---|
| `hbs-cmd-calc.exe` | `hbs_cmd_calc` `src/main.rs` → `serve::run`(`src/serve.rs`) | 제품 팩 `calc`의 계산 코드 명령 프로그램이다. 자리는 `packs\calc\bin\`이고, 매니페스트의 명령마다 `run = { program = "bin/hbs-cmd-calc.exe" }`다(`packs/calc/pack.toml`). 위의 「코드 명령 프로세스」와 같은 자리에서 같은 규칙으로 뜬다: 엔진의 `Host::start`와 `hbs pack test`(`hbs_cli` `src/packs/command_test.rs`)가 `PackProcess::open`으로, 팩 폴더, `ExplicitOnly`(빈 목록), `OwnedTree`, 묶음 D, 인자 없음. stdin·stdout은 `hbs_rpc::serve_stdio`의 받는 쪽이고 요청을 받은 차례로 하나씩 답한다. 인자만으로 값을 내고 호스트 콜백을 쓰지 않는다(호스트가 `computed_command`로 거부한다). 확인된 제품 팩이라 허용 기록 없이 뜬다. stdin EOF에서 그 앞의 요청에 다 답한 뒤 종료 코드 0으로 스스로 끝나고, 연결이 깨지면 1이다(stderr 한 줄 `hbs-cmd-calc: …`). 정규식 크레이트는 이 프로세스에만 있다([hbs_catalog.md 「계산 코드 명령 팩 `calc`」](../interfaces/hbs_catalog.md#계산-코드-명령-팩-calc-계약-변경-p2-c-adr-0059), [hbs_wire.md 「P2-C」](../interfaces/hbs_wire.md#p2-c-로컬-벤치-층-실행-묶음-계산-출력-계약-변경-p2-c-adr-005700580059)) |

### 1.3 수명과 끝

| 짝 | 정상 끝 | 상대가 죽거나 EOF가 오면 | 강제로 끝내는 길 |
|---|---|---|---|
| 앱 → 엔진 | 한가할 때 `engine.shutdown`과 그 답, 그 뒤 EOF(`hbs_station` `src/session.rs`의 `end_session`). 시뮬레이션 실행을 위해 실행 패널이 연 세션은 실행이 끝나면 닫는다(`hbs_view_run` `src/launch.rs`의 `owns_session`). 앱을 끝낼 때는 EOF만 준다(`hbstudio` `src/assembly_quit.rs` → `abandon_engine`) | 엔진: 제어 EOF, 심장박동 한도 넘김, 제어 출력 실패, 받을 수 없는 제어 줄은 모두 같은 `ControlLost` 길이다. 진행 중인 실행은 중단, 안전 순서, 기록 꼬리를 거쳐 끝나고 엔진이 끝난다. 앱: `control_end`가 통로의 끝(`SessionState::ControlEnded`)을, `process_exit`가 프로세스의 끝(`SessionState::Ended`)을 따로 알린다 | 없다. `hbs_engine_client`에는 죽이거나 다시 띄우는 메서드가 없다(I8) |
| 엔진 → 어댑터 | 내리기: `device.safe`, 확인 읽기, `device.close`, `shutdown`, stdin 닫기, `reap_within`(`hbs_link` `src/host.rs`의 `EndpointHost::finish`) | 어댑터: 스레드 `adapter-eof`가 EOF를 보고 저장한 안전 계획과 닫기를 한 뒤 `EOF_DEADLINE_MS`(5,000) 안에 끝난다. 끝 코드는 `AdapterExit`(`hbs_adapter` `src/runtime.rs`)다. 엔진: 어댑터가 죽으면 `LinkEvent::Lost` → `SafetyInput::ConnectionFailed`이고 그 접속점만 사다리를 탄다 | 사다리의 `EndAdapter` 한 자리(`hbs_link` `src/worker.rs`의 `Worker::end` → `Connection::terminate`). 그 뒤 안전 전용 재시작 한 번(`EndpointHost::restart`). 사다리가 그 기한으로 채널을 닫은 뒤에 온 종료·재시작의 결과는 늦은 결과이고, 실행은 그것을 기다려 기록한 뒤 끝난다. 늦게 열린 어댑터는 같은 `EndAdapter`로 곧 닫힌다(꾸러미 ENG-LATE, [hbs_engine.md](../interfaces/hbs_engine.md) 17.9.1절). 시뮬레이터는 다시 띄우지 않는다 |
| 엔진 → 시뮬레이터 | 연 역할마다 `device.close`, `shutdown`, stdin 닫기, `reap_within`(`HostLimits::PRODUCT`의 5 s). 넘으면 기록에 `sim_not_exited`이고 죽이지 않는다([hbs_cli.md 6.6](../interfaces/hbs_cli.md#66-끝내기-od-9-od-18-od-31)) | 시뮬레이터: `hbs_simhost` `src/session/eof.rs`의 `eof_safe`가 저장한 계획을 가상 시간으로 곧바로 하고 0으로 끝난다 | 사다리의 `EndAdapter`와 같은 자리 |
| 엔진 → 코드 명령 | 명령의 결과 | 연결이 끝나면 그 명령의 콜백 수명이 닫힌다. 시뮬레이션 실행에서는 호출 하나에 실제 시간 한도 `PROCESS_LIMIT`(5,000 ms, `hbs_cli` `src/packs/command/host.rs`)가 있고, 넘으면 그 프로세스를 끝내고 그 줄은 원인이 보이는 오류다 | `OwnedTree` |
| 앱 → 에이전트 | 대화를 닫으면 `hbs_agent`가 세션을 닫고, 프로세스 회수를 확인한 뒤에만 사본, 스냅샷, 표를 지운다(`CloseReport`) | 회수하지 못했거나 앱이 강제로 끝나면 `%LOCALAPPDATA%\hbstudio\conversations\session-*`가 남는다. 다음 시작은 자동으로 지우지 않는다([hbs_agent.md](../interfaces/hbs_agent.md#강제-종료-뒤-남는-대화-사본)) | `OwnedTree` |
| 에이전트 → 지식 서버 | stdin EOF에서 끝난다 | 같다 | 에이전트의 몫 |
| 에이전트 → 조작 서버 | stdin이 끝나면 통로를 닫고 끝난다 | 앱이 대화를 닫으면 파이프를 닫고 표를 지운다. 그 뒤의 `tools/call`은 서버가 짓는 `channel_closed` 결과다([hbs_control_mcp.md 5절](../interfaces/hbs_control_mcp.md#5-차례-턴-취소-끝)) | 에이전트의 몫 |

- **회수가 끝나지 않은 연결.** 자식은 끝났는데 나머지(그 Job의 다른 구성원, 파이프의 끝)를 확인하지 못하면 회수의 결과는 `Reaped::Unsettled`(끝 코드와 함께)다(`hbs_rpc` `src/device.rs`, 꾸러미 SIM-REAP). 남은 구성원이 아직 돌며 연 것을 쥐고 있을 수 있다.
- **고아 어댑터.** 엔진이 강제로 끝나 남은 `SafeOnEof` 어댑터는 다음에 장비를 잠그기 전에 처리한다: 벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행이 `hbs_cli` `src/bench/mod.rs`의 `before_lock`을 지나고, 거기서 `OrphanRecovery`(`src/machine.rs`)가 기록된 신원(PID와 생성 시각)으로 그 프로세스 하나만 `hbs_rpc::end_recorded`로 끝낸다. 이 함수를 `hbs_rpc`와 `hbs_cli` 밖에서 부르지 못하게 gate의 `api` 규칙 `end-recorded-cli-only`가 본다. 엔진(`Cooperative`)의 신원은 주지 않는다.
- **엔진 모드의 끝 코드.** 세션이 어떻게 끝났는지를 말하고, `hbs_cli` `src/engine_control.rs`의 `serve`가 한 판단(`Ending`)으로 정한다(꾸러미 FU3-ENG, main `5c763369`, 주도 세션 판정 J73·J75·J76, [hbs_cli.md 22.5](../interfaces/hbs_cli.md#225-엔진-제어와-콘솔)).
  - 0(`Closed`): 제어 쪽이 세션을 닫은 끝. 한가할 때 `engine.shutdown`에 답한 끝과, 쥔 것이 없을 때의 제어 EOF다. 쥔 것(`holds`)은 시작을 받아 `run.finished`나 시작 거부를 아직 보내지 않은 실행과, 열기 중을 포함한 열린 벤치 연결이다. 앱의 정상 닫기(`end_session`, 벤치는 `bench.close` 뒤)가 여기에 든다.
  - 2(`Errored`): 프로토콜 판 불일치, 받을 수 없는 제어 줄(`protocol_fault`), 제어 출력 실패(`output_failed`), 쥔 것이 있을 때의 제어 EOF, 심장박동 만료(실행이 없어도), 실행을 쥐지 않은 차례의 엔진 내부의 실패(열린 벤치만 쥔 때도). 유휴 벤치 연결의 끝 상태가 확인되지 않아도 2다(J75. 그 상태는 통전 기록부가 지닌다).
  - 4(`Unconfirmed`, `src/stage_three.rs`의 `EngineCode`): 제어 상실이 끊은 실행의 접힌 끝 코드가 4일 때, 내부 실패가 실행을 쥔 차례에 일어나 그 실행의 끝을 읽지 않았을 때(루프의 차례마다 `Ending::turn`이 실행을 쥐었는지 알린다. 꾸러미 FU3-FIX-C, main `c9fed135`, 리뷰 A-F6, 판정 J90), 내부 실패의 오류 코드가 4일 때. 다른 코드보다 먼저다(J76).
  - 앞에는 제어 EOF와 심장박동 만료가 실행을 끊어도 0이었다. 앱(`hbs_engine_client`, `hbs_station`)은 이 코드를 해석하지 않고 세션의 끝에 「종료 코드 N」으로 보인다.

## 2. 통로와 프로토콜

| 통로 | 양 끝의 크레이트 | 바이트의 꼴 | 계약 | 기준 대화록 |
|---|---|---|---|---|
| 제어 통로 | `hbs_engine_client`(앱) ↔ `hbs_cli` `src/engine_control.rs`(엔진) | stdio, 줄 단위 JSON-RPC 2.0. 몸은 `hbs_wire::control` | [hbs_wire.md 25절](../interfaces/hbs_wire.md#25-엔진-제어-프로토콜-계약-33c-s3-c2a-a2), [29절](../interfaces/hbs_wire.md#29-4단계-벤치-제어-계약-37-묶음-c-확장), [33절](../interfaces/hbs_wire.md#33-5단계-끝에서-동결한-묶음-d와-제어-통로-추가분), [hbs_engine_client.md](../interfaces/hbs_engine_client.md), [hbs_cli.md 22.5](../interfaces/hbs_cli.md#225-엔진-제어와-콘솔) | [`fixtures/s3/control/`](../../fixtures/s3/control/), [`fixtures/s4/control/`](../../fixtures/s4/control/), [`fixtures/s5/control/`](../../fixtures/s5/control/) |
| 장비 프로토콜 | `hbs_link`(엔진) ↔ `hbs_adapter`(제품 드라이버), `hbs_simhost` | stdio, 줄 단위 JSON-RPC 2.0. 몸은 `hbs_wire::device`, `hbs_wire::command` | [hbs_wire.md](../interfaces/hbs_wire.md), [hbs_rpc.md 「장비용 추가」](../interfaces/hbs_rpc.md#장비용-추가-계약-20), [hbs_link.md](../interfaces/hbs_link.md), [hbs_adapter.md](../interfaces/hbs_adapter.md), [hbs_sim.md 17절](../interfaces/hbs_sim.md#17-호스트-부분-hbs_simhost-hbs-simexe), [conformance.md](../interfaces/conformance.md) | [`fixtures/s1/transcripts/`](../../fixtures/s1/transcripts/), [`fixtures/s2/transcripts/`](../../fixtures/s2/transcripts/), [`fixtures/s3/transcripts/`](../../fixtures/s3/transcripts/), [`fixtures/s3/link/`](../../fixtures/s3/link/) |
| 지식 MCP | 에이전트 ↔ `hbs_knowledge_mcp` | stdio, 줄 단위 JSON-RPC(MCP). 몸은 `hbs_wire::knowledge` | [hbs_knowledge_mcp.md](../interfaces/hbs_knowledge_mcp.md) | [`fixtures/s6/knowledge/`](../../fixtures/s6/knowledge/) |
| 조작 MCP와 파이프 | 에이전트 ↔ `hbs_control_mcp`(서버) ↔ `hbs_control_mcp::host`(앱, `hbs_assist`가 쓴다) | 에이전트 쪽은 stdio MCP, 앱 쪽은 이름 있는 파이프의 줄 단위 JSON-RPC 2.0. 몸은 `hbs_wire::operate` | [hbs_control_mcp.md 6절](../interfaces/hbs_control_mcp.md#6-통로) | [`fixtures/s10/control/`](../../fixtures/s10/control/) |
| ACP | `hbs_agent`(앱) ↔ 에이전트 | stdio, 줄 단위 JSON-RPC 2.0(ACP v1). 몸은 `hbs_wire::acp` | [hbs_agent.md](../interfaces/hbs_agent.md), [hbs_assist.md](../interfaces/hbs_assist.md) | [`fixtures/s6/acp/`](../../fixtures/s6/acp/) |

전송 필드의 이름은 모두 `hbs_wire`에만 있다(DR-5). 기준 대화록은 명세에서 손으로 쓴 것이고, 시험 대상 코덱이 만든 것이 아니다.

### 2.1 제어 통로 (앱 ↔ 엔진)

- 엔진 쪽: `hbs_cli` `src/stage_three.rs`의 `engine_stdio`가 `hbs_rpc::serve_stdio`를 프로세스에 한 번 연다. 받는 분류(`src/engine_control.rs`의 `classify`)는 긴급 메서드만 `Intake::Urgent`로 올리고 예비 칸 하나를 둔다. 긴급 메서드는 `run.stop`, `bench.safe`, `bench.close`, `bench.recover`다.
- 앱 쪽: `hbs_engine_client`는 런타임, 스레드, 타이머를 갖지 않는다. 요청은 `'static` future(`Reply`)이고 앱의 실행기에서 기다린다. 사건은 소비자 하나(`ControlEvents::next_event`)다.
- 악수는 `engine.initialize`이고 제어 판 `CONTROL_PROTOCOL`(1)을 맞춘다. 벤치 제어를 밝힌 악수만 벤치 세션을 연다. 메서드 표는 `hbs_wire::control::Method`(32개)다: 실행(`run.start`, `run.stop`, `run.progress`, `run.credit`, `run.finished`), 벤치(`bench.discover`, `bench.preflight`, `bench.connect`, `bench.arm`, `bench.safe`, `bench.close` 등), 디버그(`run.debug_start`, `run.debug_control`, `run.debug_changed`), 모니터(`bench.monitor`, `run.monitor`), 사람의 줄(`run.person_asked`, `run.person_answer`, `run.person_ended`), 팩 관리(`pack.manage`).
- 흐름 제어: 진행은 실행마다 첫 프레임 하나와, 돌려받은 credit(`run.credit`) 하나마다 최신 프레임 하나다. credit이 없으면 최신 위치로 합친다. `run.finished`는 credit 밖에서 실행마다 하나다. 결과는 진행이 아니라 기록에서 읽는다.
- 한도: 한 줄 `hbs_rpc::MAX_LINE_BYTES`(256 KiB). 엔진의 송신 큐는 16칸이고 쓸 수 없으면 제어를 잃은 것으로 친다. 심장박동은 앱이 500 ms(`HEARTBEAT_INTERVAL_MS`)마다 보내고, 엔진의 한도는 3,000 ms(`hbs_cli` `src/engine_control.rs`의 `HEARTBEAT_LIMIT`)다. 엔진은 실행이나 벤치 연결이 있을 때만 그 한도를 본다.
- 테스트 바이트는 싣지 않는다. `run.start`는 저장된 파일의 경로와 파일마다의 `sha256`, 실행 입력 다이제스트 `input_sha256`, 실행 폴더의 부모 `output_parent`를 싣고, 엔진이 파일을 읽어 대조한다(I9). 실행 묶음(ADR 0058)의 시작은 묶음 파일 `suite`(경로와 `sha256`)를 더 싣는다: 엔진이 묶음 파일을 읽어 다이제스트, 항목, 선택, 프로필을 대어 보고 실행 폴더 전에 거부하거나, 범위 파일과 항목의 파일로 실행 하나, 기록 하나를 짓는다.

### 2.2 장비 프로토콜 (엔진 ↔ 어댑터와 시뮬레이터)

- 엔진 쪽: `hbs_link`가 `hbs_rpc::connect_device`로 잇고 접속점마다 작업 스레드 하나(`src/worker.rs`의 `Worker`)를 둔다. 벤치는 `src/host.rs`의 `EndpointHost`, 시뮬레이션은 `src/session.rs`의 `session::Link`가 그 위에 있다. 상대 쪽: 제품 드라이버는 `hbs_adapter`의 런타임(`serve`), 시뮬레이터는 `hbs_simhost` `src/serve.rs`다.
- 악수는 `initialize`이고 프로토콜 판 `PROTOCOL`(1)과 `manifest_sha256`을 맞춘다. 수는 십진 문자열로 다닌다.
- 묶음은 넷이고 모두 동결했다([interfaces.md 5절](interfaces.md#5-프로토콜-묶음과-동결-시점)). A: `initialize`, `device.open`, `device.safe_plan`, `device.invoke`, `device.safe`, `device.close`, `shutdown`과 가상 시간의 `sim.advance`. B: `device.subscribe`, `device.mark`, `device.credit`, `device.event`. C: `device.cancel`, `device.kick`, `device.health`, 적합성 터널의 `tunnel.write`·`tunnel.read`, 4단계의 `driver.discover`. D: `command.run`과 그 안의 `host.invoke`, `host.wait`, `host.record`. 어댑터의 `log` 알림은 손실 허용이다.
- 보내는 칸: safe는 `Urgent`, kick은 `Kick`, cancel과 credit은 `Flow`, 나머지는 `Normal`이다. 접속점의 작업 큐는 칸마다 1, 8, 8, 16이다(`hbs_link` `src/worker.rs`의 `CAPACITY`). 한 접속점의 막힌 IO가 다른 접속점의 안전 요청을 막지 않는다([hbs_link.md 3절](../interfaces/hbs_link.md#3-큐와-받기)).
- 받는 칸: 엔진은 `device.event`만 `Normal`로 받고 `log`, 모르는 알림, 어댑터의 요청은 `Lossy`(압력 아래에서 버리고 센다)로 받는다. 예비 칸은 `hbs_link`의 `RECEIVE_RESERVE`(8)다. 어댑터 쪽의 분류는 `hbs_adapter` `src/classification.rs`(예비 칸 4), 시뮬레이터 쪽은 `hbs_simhost` `src/serve.rs`의 `policy`(예비 칸 0)다.
- 한도: 접속점 `ENDPOINTS_MAX`(16), 연결의 스트림 `STREAM_BUDGET`(8), 구독마다 credit `STREAM_CREDIT`(1). 스트림은 credit 안에서만 오고 credit은 항목이 아니라 메시지를 센다. 일반 응답의 한도는 10 s이고, 요청은 다시 보내지 않는다(I7).
- 가드: `device.invoke`를 짓는 길은 가드가 만든 `CheckedCall`(`hbs_engine` `src/guard.rs`)을 소비하는 길과 적합성의 비공개 터널 길뿐이다(I12, [hbs_link.md 1절](../interfaces/hbs_link.md#1-책임과-표면)).

### 2.3 지식 MCP (에이전트 ↔ 지식 서버)

- 앱은 MCP를 말하지 않는다. 앱이 하는 일은 대화를 열 때 가린 스냅샷 파일을 쓰고(`hbs_agent`의 `OwnedSnapshot`, 몸은 `hbs_wire::knowledge::Snapshot`) 서버의 실행 줄을 `session/new`에 적는 것이다. `hbs_rpc`의 MCP 클라이언트(`hbs_rpc::mcp`)를 `hbs_rpc` 밖에서 부르는 곳은 지금 없다.
- 서버(`hbs_knowledge_mcp` `src/server.rs`)는 시작할 때 스냅샷을 한 번 읽고(상한 16 MiB, `SNAPSHOT_BYTES`), stdin을 줄마다 읽어 답한다. 악수는 `initialize`, `notifications/initialized`이고 도구는 `knowledge_page`, `check`, `plan` 셋이다. 쪽은 64항목이다. 프로세스, 네트워크, 쓰기가 없다(DR-7).

### 2.4 조작 MCP와 이름 있는 파이프 (에이전트 ↔ 조작 서버 ↔ 앱)

- 대화 하나에 통로 하나다. 대화를 열 때 앱 쪽 끝(`hbs_control_mcp` `src/host.rs`의 `Channel::open`)이 파이프 `\\.\pipe\hbstudio-operate-<32 hex>`를 만든다: 이 사용자의 SID만 허용하는 보안 서술자, 원격 거부, 인스턴스 하나. 이름과 비밀은 대화마다 새 임의 값이고 대화 폴더의 `control\ticket.json`에 적는다.
- 서버는 표를 읽고 파이프에 붙어 `operate.hello`로 인사한다. 앱은 첫 메시지를 보고 인사가 아니면 `hello_required`, 비밀이 다르면 `ticket_refused`, 모르는 판이면 `protocol_unsupported`로 답하고 파이프를 닫는다.
- 메서드는 `operate.hello`, `operate.request`, `operate.withdraw`(알림)이고 한 줄은 `CHANNEL_LINE_BYTES`(256 KiB)까지다. 에이전트 쪽에는 도구 서른다섯이 있다(`tools/list`).
- 서버는 이름과 인자의 꼴만 보고 옮긴다. 승인, 가용성, 가드의 판단은 모두 앱이 한다. 서버에는 프로세스 띄우기와 네트워크가 없고 `hbs_rpc`, `hbs_wire`에만 기댄다. 앱 쪽 끝을 쓰는 것은 `hbs_assist`뿐이다(DR-8).

### 2.5 ACP (앱 ↔ 에이전트)

- `hbs_agent` `src/acp/`의 `Client`가 `hbs_rpc::connect`(장비 분류표 없음)로 잇는다. 대화 하나가 ACP 세션 하나를 갖는다.
- 앱이 보내는 것: `initialize`, `session/new`(`cwd`는 사본 폴더, `mcpServers`는 서버 둘), `session/prompt`, `session/set_config_option`, `session/cancel`(알림). 받는 것: `session/update`, `session/request_permission`.
- 프롬프트는 한 번에 하나다. 권한은 지금 턴의 것만 받고, `execute`와 사본 폴더 밖의 위치는 거부한다. 한 턴에 추적하는 도구 호출은 128개까지이고 넘으면 남은 권한을 거절한다([hbs_agent.md](../interfaces/hbs_agent.md)).

## 3. 스레드와 실행기

- 비동기 런타임은 없다(AGENTS.md 4절, [dependencies.md 8장](dependencies.md#8-비동기-런타임-규칙)). `futures`는 채널과 future의 조합에 쓴다.
- future를 기다리는 길은 둘이다. gpui가 있는 프로세스(`hbstudio.exe`)는 gpui 실행기만 쓴다. gpui가 없는 프로세스는 호출 스레드에서 막아 기다린다: `futures::executor::block_on`, 기한이 있으면 `hbs_rpc::wait_until`(`park_timeout`으로 기다리고 스레드와 타이머를 만들지 않는다). 이것이 [dependencies.md 1장](dependencies.md#1-허용-크레이트)의 `block_on` 예외다.
- 파이프를 읽고 쓰는 스레드는 `hbs_rpc`가 만든다. 띄운 자식 연결 하나(`connect`, `connect_device`)에는 `rpc-stdin`(자식의 stdin 쓰기), `rpc-stdout`(읽기), `rpc-stderr`(stderr 비우기), `rpc-reap`(자식 회수)이 있다. 받는 쪽(`serve_stdio`)에는 `rpc-serve-stdin`과 `rpc-serve-stdout`이 있고, stdin의 EOF는 `rpc-serve-stdin`이 본다. 그래서 호출자의 스레드가 장비 IO에 막혀 있어도 종료 신호가 깨어난다. 짧게 사는 것으로 `rpc-connect`, `rpc-terminate-tree`, `rpc-recorded-life`, `rpc-end-recorded`가 있다(`src/task.rs`, `src/rpc.rs`, `src/server.rs`, [hbs_rpc.md 「스레드 모델」](../interfaces/hbs_rpc.md#스레드-모델)).

| 프로세스 | 스레드 | 하는 일 | 자리 |
|---|---|---|---|
| `hbstudio.exe` | gpui 포그라운드(주 스레드) | 모든 entity의 상태 변경과 render. `cx.spawn` 작업: 심장박동 고리(500 ms마다 백그라운드 타이머 뒤 `heartbeat`), 엔진 사건 고리, 대화 사건 고리 | `hbs_station` `src/session.rs`, `hbstudio` `src/assembly_assist.rs` |
| | gpui 백그라운드 실행기 | 파일 읽기와 쓰기(설정, UI 상태, 문서, 폴더 훑기), 분석, 선언과 쓰는 곳과 프로젝트에서 찾기, 탐색의 마지막 판정, 기록 걷기의 줄 견주기, 엔진 띄우기와 사건 하나씩 기다리기, 기록 읽기, ACP 대화 전체(`hbs_assist` `src/peer.rs`의 `serve` future), 조작 통로 구동(`hbs_assist` `src/operate/link.rs`의 `drive`) | `hbs_workspace`, `hbs_station`, `hbs_runs` `src/load.rs`, `hbs_assist` |
| | `hbs_assist operation channel` | 파이프에 답을 막아 쓴다 | `hbs_assist` `src/operate/link.rs` |
| | `hbs_control_mcp channel` | 서버의 연결을 받고 파이프를 읽어 사건 큐(16칸)에 넣는다. 파이프는 `Channel::open`이 부른 쪽의 스레드에서 만든다 | `hbs_control_mcp` `src/host.rs` |
| | `hbs_rpc` 연결 스레드 | 엔진 연결 하나, 에이전트 연결 하나에 넷씩 | `hbs_rpc` `src/rpc.rs` |
| `hbs.exe engine` | 주 스레드(제어 소유자) | 제어 사건을 받고, 심장박동을 보고, 실행 다리와 벤치 우편함에 신호를 준다. 장비 답을 기다리지 않고 기록을 쓰지 않는다 | `hbs_cli` `src/engine_control.rs`의 `serve` |
| | `rpc-serve-stdin`, `rpc-serve-stdout` | 제어 통로 | `hbs_rpc` `src/server.rs` |
| | `engine stderr` | 유한 큐(16덩이)에서 꺼내 stderr에 쓴다. 막히면 출력 손실로 엔진에 돌아간다 | `hbs_cli` `src/engine_output.rs` |
| | `hbs-run` | 시뮬레이션 실행 하나(디버그 포함): 엔진 상태 기계를 돌리고 시뮬레이터와 교환하고 기록을 쓴다. 제어 소유자와는 `RunBridge`로만 닿는다 | `hbs_cli` `src/engine_control.rs`의 `launch`, `src/run.rs`, `src/session.rs`, `src/run_bridge.rs` |
| | `hbs-bench-session` | 벤치 연결 하나의 작업자: 어댑터, 잠금, 무장, 실행을 쥔다 | `hbs_cli` `src/bench/service.rs`의 `Service::start` → `src/bench/interactive.rs` |
| | `hbs-pack-test` | 앱이 시킨 팩의 적합성 시험 하나(꾸러미 UXR-W3O). 벤치 작업자는 기다리지 않고, 안전 요청은 그것을 지나간다. 엔진은 끝낼 때 이 스레드를 기다리지 않는다 | `hbs_cli` `src/bench/interactive.rs`의 `test_pack` |
| | `hbs-bench-inputs`, `hbs-bench-result` | 벤치 실행 앞의 입력 다시 읽기와 안전 지문 대조, 끝난 뒤의 기록 접기 | `hbs_cli` `src/bench/interactive.rs` |
| | `hbs-link-endpoint` | 접속점마다 하나. 칸 우선순위 큐에서 꺼내 RPC에 넣기만 하고 장비 답을 기다리지 않는다. 그 밑에 `hbs_rpc` 연결 스레드 넷 | `hbs_link` `src/worker.rs` |
| | `hbs-link-safe-reopen` | 안전 전용 재시작 한 번. 기다림마다 10 s(`restart::bound`). `EndpointHost::finish`는 이 스레드의 결과를 기다려 그것이 연 어댑터를 끝낸다(꾸러미 ENG-LATE) | `hbs_link` `src/host.rs` |
| | (OS 콜백) | 콘솔 제어 처리기(Ctrl+C, Ctrl+Break, 닫기, 로그오프, 시스템 종료)와 절전 알림. 스레드가 아니다 | `hbs_cli` `src/console.rs`의 `ConsoleGuard` |
| `hbs-sim.exe` | 주 스레드 | 받기와 답하기 고리(`block_on`). 실제 시간을 기다리지 않는다 | `hbs_simhost` `src/serve.rs` |
| | `rpc-serve-stdin`, `rpc-serve-stdout` | 장비 프로토콜 | `hbs_rpc` |
| 제품 드라이버(`hbs_adapter` 런타임) | 주 스레드 | `Session::run`: 요청 배분과 기한 | `hbs_adapter` `src/service.rs` |
| | `adapter-eof` | 종료 신호를 기다려 안전화를 시작한다. 장비 IO와 독립이다(설계 4장) | `hbs_adapter` `src/service.rs` |
| | `adapter-receive`, `adapter-receipts`, `adapter-diagnostics` | 받기, 쓰기 영수증, stderr 쓰기(하나뿐) | `hbs_adapter` `src/service.rs` |
| | `adapter-io` | 장비 호출과 안전 계획 실행을 하는 하나 | `hbs_adapter` `src/workers.rs` |
| | `adapter-control` 넷 | cancel, kick, health, 터널 칸마다 하나 | `hbs_adapter` `src/workers.rs` |
| | `hbs-driver-device` | `hbs-driver-std`만: 연 채널마다 하나 | `hbs_driver_std` `src/io.rs` |
| `hbs_control_mcp.exe` | `hbs_control_mcp stdin`, `hbs_control_mcp pipe`, 주 스레드 | 에이전트의 입력 읽기, 파이프 읽기, MCP 답 | `hbs_control_mcp` `src/server/stdin.rs`, `src/server/link.rs`, `src/server.rs` |
| `hbs_knowledge_mcp.exe` | 주 스레드 하나 | stdin을 직접 읽고 stdout에 쓴다. 타이머, 재시도, 작업 스레드가 없다 | `hbs_knowledge_mcp` `src/server.rs` |

## 4. 주요 흐름

흐름마다 지나는 크레이트를 차례대로 적는다. 크레이트와 대표 파일까지만 적고, 크레이트 안의 지도는 code-map에 있다(예: [io.md의 hbs_link](code-map/io.md#hbs_link), [app.md의 hbstudio](code-map/app.md#hbstudio), [pure.md의 hbs_engine](code-map/pure.md#hbs_engine)). "검증"은 [requirements.md 4장](../spec/requirements.md#4-수용-체크리스트)의 항목과 그 상태다.

### 4.1 폴더 열기와 분석

1. 명령, 탐색, 환영 쪽, 최근 폴더, AI 조작의 `open_folder`가 모두 `hbstudio` `src/assembly.rs`의 `Assembly::open_folder`로 온다.
2. `hbs_workspace` `src/project.rs`의 `Project::open_folder`가 백그라운드에서 폴더를 훑는다(`src/scan.rs`: `.`으로 시작하는 폴더, `target`, `runs`는 건너뛴다). 파일 목록과 테스트 색인을 스냅샷으로 낸다 → `hbs_view_explorer`.
3. `Registries`(`src/registry.rs`)가 팩 자리 셋(제품, 사용자, 프로젝트)을 `hbs_files::load_registry_with_drivers`로 읽고, 이 PC의 신뢰 기록을 `hbs_machine_store::read`로 읽어, `hbs_catalog::Registry::build`로 레지스트리를 짓는다. 스냅샷에 세대 번호를 단다.
4. 문서를 열면 `Analysis`(`src/analysis.rs`)가 백그라운드에서 `hbs_text` → `hbs_script` → `hbs_plan`의 검사와 계획을 돌리고, 결과에 문서의 판, 레지스트리 세대, 입력 세대를 단다. 입력이 바뀐 뒤에 온 결과는 적용하지 않는다(I3) → `hbs_view_source`(진단, 완성), `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_problems`.
5. 폴더마다 기억한 마지막 선택(DUT 프로필, 벤치, 대상)을 되살린다.

- 규범: [hbs_workspace.md 27.4](../interfaces/hbs_workspace.md#274-프로젝트), [27.30](../interfaces/hbs_workspace.md#2730-레지스트리-공급-registries), [27.31](../interfaces/hbs_workspace.md#2731-분석-일정-키-발행-신선도-analysis), [hbstudio.md 49.10](../interfaces/hbstudio.md#4910-세션-복원-계획-74의-9-od-19).
- 검증: ACC-2.7, ACC-2.11 자동 시험으로 확인.

### 4.2 편집과 저장

1. `hbs_view_source`의 편집기(`hbs_ui`의 텍스트 핵)는 글을 갖지 않고 편집을 요청으로 보낸다. 단계 카드와 인자 폼(`hbs_view_steps`, `hbs_view_command`)의 바꿈도 같은 요청이다.
2. `hbs_workspace` `src/documents.rs`의 `Documents::edit`가 `hbs_text`의 문서에 바이트 범위로 적용한다. 건드린 바이트만 바뀌고 줄 id는 유지된다(I1, I2).
3. 저장: 셸의 `ctrl-s` → `hbstudio` `src/assembly_tabs.rs` → `Documents::save` → 백그라운드의 `src/disk.rs` → `hbs_files::save_file`(`src/save.rs`). 곁에 임시 파일을 만들어 `sync_all`한 뒤 바꿔 놓고, 디스크의 파일이 기준(`SaveBaseline`)과 다르면 거부한다.
4. 저장마다 작업공간의 입력 세대가 오르고 분석이 다시 돈다. 숨은 자동 저장은 없다(I9).

- 규범: [hbstudio.md 49.5](../interfaces/hbstudio.md#495-저장과-디스크에서-바뀐-파일-계획-74의-4-od-13), [hbs_files.md 36절](../interfaces/hbs_files.md#36-파일-저장-하나-s3-cx-b), [hbs_workspace.md](../interfaces/hbs_workspace.md).
- 검증: ACC-1.7, ACC-2.3, ACC-2.12, ACC-3.11 자동 시험으로 확인.

### 4.3 검사 (문제 패널과 `hbs check`)

1. 열린 문서의 정적 검사는 4.1의 4번이다. 문제 패널(`hbs_view_problems`)이 그 결과를 보인다.
2. 프로젝트 검사: 팔레트나 문제 패널의 단추 → `hbstudio` `src/assembly_problems.rs` → `hbs_workspace` `src/project_check.rs`. 요청할 때만 돈다: 프로젝트의 모든 `.hbt`를 지금 DUT 프로필로 열린 문서와 같은 함수(`check_script`)에 넣는다.
3. 명령줄: `hbs check <test.hbt>... --dut <파일>...` → `hbs_cli` `src/check.rs` → 적재기 `src/loader.rs`(파일 읽기, 팩 자리 셋, 레지스트리, 프로필 사슬) → `hbs_plan`의 정적 검사와 사전 점검의 신원 거부 → stderr에 진단 줄, 끝 코드. 시뮬레이터를 띄우지 않고 파일을 쓰지 않는다. `hbs check --bench <파일>`은 벤치 파일 하나를 장비를 열지 않고 본다. `hbs plan`은 같은 적재로 계획 글을 낸다.

- 앱과 명령줄은 같은 적재 함수(`hbs_files`)와 같은 순수 함수를 쓴다. 그래서 같은 바이트에 같은 진단과 같은 다이제스트가 나온다(설계 7장).
- 규범: [hbs_cli.md 20.4](../interfaces/hbs_cli.md#204-적재-세-명령이-같이-쓴다), [20.5](../interfaces/hbs_cli.md#205-hbs-check), [hbs_workspace.md 27.32](../interfaces/hbs_workspace.md#2732-분석-종류마다-하는-일), [hbs_view_problems.md](../interfaces/hbs_view_problems.md).
- 검증: ACC-2.4 자동 시험으로 확인.

### 4.4 시뮬레이션 실행

1. 실행 패널(`hbs_view_run` `src/launch.rs`)의 시작. 들어오는 길은 둘이다. 실행 설정 창(`f4`)과, 창 없이 시작하는 직행(`f5`, `ctrl-f5`, 패널 머리의 단추, 탐색의 테스트 행, 원문 `test` 줄의 표지. `hbstudio` `src/assembly_direct.rs`)이다. 직행은 시뮬레이션에서만 곧바로 시작하고, 대상이 벤치이면 실행 설정 창을 연다. 실행은 저장된 파일로만 한다(I9). 입력은 `hbs_workspace` `src/run_inputs.rs`가 지금 분석 세대의 저장된 파일로 짓는다: 경로, 파일마다의 `sha256`, 실행 입력 다이제스트, 실행 폴더의 부모(`hbs_files::run_folder_place`, `<프로젝트>\.hbstudio\runs`).
2. 엔진 세션이 준비되지 않았으면 `hbs_station`의 `Station::start_session`이 엔진을 띄우고 악수한다(1.2). 심장박동이 시작된다.
3. `hbs_view_run` `src/launch.rs`의 `Launch` → `hbs_runs` `src/control.rs`의 `Runs::start_with` → `EngineControl::start` → `run.start`.
4. 엔진: 제어 소유자가 `hbs-run` 스레드를 띄운다. `hbs_cli` `src/run.rs`의 `run_observed`가 적재기로 같은 파일을 다시 읽고 다이제스트를 견준다(다르면 `NotStarted`의 `digest_mismatch`이고 실행 폴더가 없다). 계획을 짓고(`hbs_plan`), 실행 폴더(`hbs_run_store::create_run`), 입력 사본(`RunStore::store_input`), 기록 머리를 쓴다. 폴더가 생겼으면 `Started`로 답한다. 계획이 사전 점검에서 거부되면(쌍둥이가 없는 역할, `host_only`가 아닌 코드 명령 같은 것) 그 거부를 기록에 적고 시뮬레이터를 띄우지 않으며, 종료 2의 `run.finished`가 온다.
5. `hbs_cli` `src/session.rs`가 `hbs-sim.exe`를 띄우고(`hbs_link`의 `session::Link`) `initialize`, 역할마다 `device.open`을 보낸다. 엔진 상태 기계(`hbs_engine` `src/engine.rs`의 `handle`)가 낸 효과마다 교환 하나다. 호출은 가드를 지난다(I12). 기다림은 `sim.advance`로 가상 시간을 옮긴다. 기록 줄은 `RunStore::append`가 쓴다.
6. 진행은 `run.progress`로 온다(credit 하나에 하나) → `hbs_runs` → 실행 패널. 판정은 싣지 않는다.
7. 끝: `device.close`, `shutdown`, 시뮬레이터 회수. 엔진이 기록을 접어 `run.finished`(`exit_code`, `complete`, `directory`)를 보낸다. `hbs_runs`가 백그라운드에서 그 기록을 읽어 접고(`src/load.rs` → `hbs_run_store` → `hbs_record`) 결과 보기(`hbs_view_results`)에 낸다. 실행 패널이 연 세션이면 닫는다.

- 명령줄 `hbs run <test.hbt>... --dut <파일> --simulated --out <폴더>`는 3·4·5·7번을 한 프로세스에서 한다(`hbs_cli` `src/run.rs`). 명령줄에는 사람에게 물을 통로가 없다.
- 지키는 규칙: DR-4(모델은 `hbs_engine_client`로만 엔진에 닿는다), I8(시뮬레이터는 `SafeOnEof`), I9, I13(기록의 모든 줄, `run.finished`, 결과 화면에 대상이 붙는다).
- 규범: [설계 7장](../design/07-engine.md)의 「시뮬레이션과 사전 점검」, [hbs_cli.md 6.4](../interfaces/hbs_cli.md#64-시뮬레이터-띄우기-od-6-od-18), [22.5](../interfaces/hbs_cli.md#225-엔진-제어와-콘솔), [hbs_runs.md](../interfaces/hbs_runs.md), [hbs_station.md](../interfaces/hbs_station.md), [hbs_sim.md 17절](../interfaces/hbs_sim.md#17-호스트-부분-hbs_simhost-hbs-simexe).
- 검증: ACC-1.6, ACC-3.10, ACC-4.2 자동 시험으로 확인. 시뮬레이션 통과는 드라이버를 증명하지 않는다(I13).

### 4.5 벤치 실행 (무장, 가드, 안전 계획, 정지와 두 번째 정지)

1. 벤치 화면(`hbs_view_bench` `src/setup.rs`)과 `hbstudio` `src/assembly_bench.rs`가 사전 점검(`bench.preflight`), 탐색(`bench.discover`, 장비를 열지 않는다), 연결(`bench.connect`)을 시킨다. 요청은 `hbs_station` `src/bench.rs` → `hbs_engine_client`의 `BenchControl`로 간다. 앱이 보내는 벤치는 저장된 두 층이다(ADR 0057, 꾸러미 LB-G): `hbs_workspace` `src/bench_pins.rs`의 `saved_bench_files`가 백그라운드에서 벤치 파일, 곁의 로컬 층(그 이름의 항목이 있을 때), DUT 프로필 사슬을 읽어 경로와 다이제스트로 고정한다. 그 자리에 로컬 층이 있는데 읽지 못하면 그 누름은 오류로 끝나고 엔진에 아무것도 가지 않는다(공용 층만 보내지 않는다). 엔진은 로컬 층을 자기 자리에서 다시 읽고, 앱이 본 것과 다르면 `bench_local_mismatch`로 거부한다.
2. 엔진: 벤치 제어를 밝힌 악수의 연결이면 `Service::start`가 `hbs-bench-session`을 띄운다. 연결은 `hbs_cli` `src/bench/interactive.rs`의 `connect` → `before_lock`(고아 처리, 남은 통전 의도 읽기) → `src/bench/execute.rs`의 `Declarations::open`: 접속점마다 어댑터를 띄워 `initialize`하고 장비를 잠근다(`src/bench/connection.rs`의 `DriverHost::start`, `MachineLocks::acquire` → `locks.json`). 띄우는 허락은 제품 팩의 확인이나 지금 다이제스트의 허용뿐이고, 아니면 띄우기 전에 거부한다(`AdapterAdmission`). 그다음 `device.open`(신원 질의만)을 보내고, 장비를 역할에 묶을 때(`bind`) Job 확인(`hbs_rpc::containment`)을 한다.
3. 무장: 사람이 무장 대화상자(`hbs_view_bench` `src/approval.rs`)에서 → `bench.arm`. 엔진(`hbs_engine` `src/arming.rs`)이 보호(OVP, OCP, 워치독)를 넣고 받아들인 값을 되읽고, 안전 계획을 `device.safe_plan`으로 어댑터에 저장한다. 무장 중에는 절전을 막는다(`hbs_cli` `src/console.rs`, `SetThreadExecutionState`). 무장 토큰은 엔진 메모리에만 있다.
4. 실행: `run.start`(대상 `bench`) → `hbs-bench-inputs`가 선택과 안전 지문을 다시 읽어 견준다 → `src/bench/drive.rs`의 `Drive`가 엔진 상태 기계를 돌린다. 장비 호출마다 가드(`hbs_engine` `src/guard.rs`)가 `CheckedCall`을 짓고, `hbs_link`의 `EndpointHost::invoke` → 어댑터 → `hbs_transport` → 장비로 간다. 전원을 넣는 호출 앞에 통전 의도를 적고 확인되면 지운다(`SafetyEffect::Journal` → `hbs_cli` `src/machine.rs`의 `persist_journal` → `energize.json`).
5. 정지: `run.stop`은 긴급 칸이다. 첫 번째는 지금 동작이 끝나거나 기한에 닿은 뒤 정리한다. 두 번째는 지금 호출을 취소하고 정리를 건너뛰고 안전 순서로 간다(`hbs_engine` `src/control.rs`, 기록의 `StopKind::SecondStop`). "안전 상태로"는 `bench.safe`이고 셸 키는 `ctrl-shift-f12`다(어느 모달도 그 키를 삼키지 않는다).
6. 안전 순서와 사다리(`hbs_engine` `src/ladder.rs`): 접속점마다 취소, T1(`T1_MS` 1,000), 어댑터 끝(`EndAdapter`), 안전 전용 재시작, `device.safe`, T2(`T2_MS` 5,000), 상태 알 수 없음. 도달은 엔진이 상태를 읽어 확인한다(I15). 채널마다의 끝 상태표가 기록에 남는다.
7. 끝: `run.finished`, 기록 접기(`hbs-bench-result`). 연결 닫기(`bench.close`)는 내리기 절차와 잠금 풀기(`MachineLocks::release`)다.

- 명령줄: `hbs run … --bench <파일> --arm <허가 id>`(사람이 무장 대화상자에서 발급한 무인 허가), `hbs probe --bench <파일>`, `hbs safe --bench <파일>`(연결 없이 통전 기록부의 채널을 안전하게, `src/bench/recovery.rs`). 앱의 "연결 없이 안전 상태로"는 같은 일을 `bench.recover`로 엔진에 시킨다.
- 지키는 규칙: DR-3, I6, I7, I8, I11, I12, I15.
- 규범: [설계 7장](../design/07-engine.md)의 「무장」, 「안전 계획과 사다리」, 「종료 경로」, 「장비 소유와 통전 기록부」, [safety-gate.md](../interfaces/safety-gate.md), [hbs_station.md 「계약 37 벤치 세션」](../interfaces/hbs_station.md#계약-37-벤치-세션), [hbs_wire.md 29절](../interfaces/hbs_wire.md#29-4단계-벤치-제어-계약-37-묶음-c-확장), [hbs_link.md 4절](../interfaces/hbs_link.md#4-엔진-효과와-프로토콜), [hbs_machine_store.md 7절](../interfaces/hbs_machine_store.md#7-장비-잠금과-생존-관찰), [8절](../interfaces/hbs_machine_store.md#8-통전-의도와-지움).
- 검증: 관문 항목(ACC-3.1~3.7, ACC-3.18~3.30)과 ACC-4.1은 자동 시험으로 확인했다. 그 증명은 시뮬레이터와 연습 세션(결함 상대) 위의 것이다. ACC-4.3은 실장비 미검증, ACC-4.4는 소유자 확인 필요(장비 없음)다. 실장비로 확인한 벤치 실행은 아직 없다.

### 4.6 디버그 세션

1. 중단점: `hbs_workspace` `src/documents.rs`의 `Documents`가 문서마다 쥔다(`hbs_debug`의 `Breakpoints`). 문서를 닫으면 줄 번호, 줄의 글, 켜고 끔을 프로젝트가 지니고(`src/breakpoints/kept.rs`) UI 상태에 남긴다. 다시 열 때 그 줄의 글이 같을 때만 붙이고, 아니면 `중단점 위치 잃음`이다. 엔진 위치로 푸는 것은 `src/breakpoints.rs`다. 실행 패널의 목록은 `hbs_view_run` `src/breakpoints.rs`다.
2. 시작: `hbs_view_run`의 `Launch` → `hbs_runs` `Runs::start_with`(디버그 인자와 함께) → `EngineControl::start_debug`(`run.debug_start`. 안의 `start`는 `run.start`와 같은 몸) → 엔진의 실행 작업자, 디버그 다리(`hbs_cli` `src/run_bridge/debug.rs`).
3. 엔진 상태 기계의 디버그 결정(`hbs_engine` `src/debug.rs`): 중단점의 동작을 보내기 전에 멈춘다. 멈출 때마다 `run.debug_changed`(위치, 토큰, 들여다보기. 시작이 값을 청했으면 그 자리의 이름과 멈춘 까닭의 판정 줄도, 꾸러미 UXR-W3J)를 보내고, 멈춘 동안 쥔 것이 바뀌면 `run.debug_inspection`을 보낸다.
4. 조작: Continue, Pause, Step Over, Step In, Step Out, Stop → `run.debug_control`. 토큰을 실어 보내므로 낡은 요청은 동작하지 못한다. 멈춘 동안의 수동 호출도 가드를 지나고 실행에 "수동 개입"이 붙는다(`hbs_engine` `src/manual.rs`).
5. 위치 보이기: `hbs_runs` `src/debug.rs` → `hbstudio` `src/assembly_live_line.rs`. 실행한 바이트와 같은 저장된 문서에서만 그 줄을 보인다.
6. 일시 정지 한계는 엔진 상수 `PAUSE_LIMIT_MS`(60,000)이고 DUT 프로필은 줄이기만 한다. 벤치에서 만료되면 안전 순서다. 시뮬레이션의 멈춤 동안에는 가상 시계가 선다.

- 장비 없는 원천이 둘 더 있다. 계획 재생은 엔진을 띄우지 않고 `hbs_debug`의 재생 표로 계획 시간을 걷는다(`hbs_view_run` `src/replay.rs`). 기록 걷기는 결과 보기가 끝난 기록에서 한다. 걸음마다 조립(`hbstudio` `src/assembly_walk.rs`)이 기록의 줄을 지금 문서와 견줘, 같거나 옮겨진 줄만 원문에서 따라 보인다.
- 규범: [설계 8장](../design/08-debugging.md), [hbs_debug.md](../interfaces/hbs_debug.md), [hbs_wire.md 「5단계 · 실행 디버그 제어」](../interfaces/hbs_wire.md#5단계--실행-디버그-제어), [hbs_runs.md 「5단계 · 실행 중 위치와 기록 걷기」](../interfaces/hbs_runs.md#5단계--실행-중-위치와-기록-걷기), [hbstudio.md 「5단계 · 디버그와 패널」](../interfaces/hbstudio.md#5단계--디버그와-패널).
- 검증: ACC-3.12, ACC-5.1 자동 시험으로 확인. 실제 키보드와 화면(ACC-5.6)은 소유자 확인 필요.

### 4.7 모니터

1. 벤치: 모니터 패널(`hbs_view_monitor`)이 `hbs_station` `src/monitor.rs`의 스냅샷을 그린다. 엔진은 세션이 이미 받은 증거를 모니터 묶음으로 투영해 `bench.monitor`로 보내고(`hbs_cli` `src/monitor.rs`. 스스로 읽기를 예약하지 않는다), 앱은 `bench.monitor_credit`으로 흐름을 조절한다.
2. 수동 동사(켜기, 설정값 같은 것): `bench.manual` → 엔진의 `src/bench/manual.rs` → 실행과 같은 가드와 무장 규칙(`hbs_engine` `src/manual.rs`). 사람만 하고 AI 조작의 도구가 없다. 끝난 요청의 답(읽기면 그 필드의 값)은 station이 연결마다 지니고 모니터가 새것부터 보인다(`hbs_view_monitor` `src/results.rs`, 꾸러미 UXR-W3L).
3. 시뮬레이션: 시작이 모니터를 요청했으면 같은 투영이 `run.monitor`로 오고 `run.monitor_credit`으로 돌려준다.

- 장비를 여는 것은 모니터가 아니다. 받기는 장비를 열지 않는다(`hbs_station` `src/monitor.rs`).
- 규범: [hbs_station.md 「5단계 · 모니터와 수동 조작」](../interfaces/hbs_station.md#5단계--모니터와-수동-조작), [hbs_wire.md 「수동 호출과 모니터」](../interfaces/hbs_wire.md#수동-호출과-모니터), [hbs_view_monitor.md](../interfaces/hbs_view_monitor.md).
- 검증: requirements.md 4장에 이 흐름만의 항목은 없다. 실장비로 확인하지 않았다.

### 4.8 결과와 기록 읽기와 내보내기

1. 이력: `hbs_runs` `src/load.rs`가 백그라운드에서 `<프로젝트>\.hbstudio\runs`를 나열한다(`hbs_run_store::list_run_folders`). 나열하지 못하면 `HistoryState::Failed`이고 그 까닭(`history_reason`)은 기록 폴더를 다시 싣지 않는다. 결과 패널은 `쓸 수 없음({기록 폴더}: {원인})`으로, AI 조작은 기록 폴더를 그 자리(프로젝트 안이면 상대 경로, 밖이면 `실행 기록`)로 말한다(꾸러미 FU3-FIX-A, main `899fadf5`, [hbs_control_mcp.md 7절](../interfaces/hbs_control_mcp.md#7-돌려주는-사실의-꼴과-언어)).
2. 기록 하나: `hbs_run_store::fold_run_to_torn`(흐르는 읽기, 줄 상한) → `hbs_record`의 접기 → 결과 보기(`hbs_view_results`). 결과는 기록의 투영이다. 꼬리가 없으면 미완이다. 결과에서 원문 줄로 가는 것은 `hbstudio` `src/assembly_nav_line.rs`다.
3. 내보내기(화면): `hbs_view_results` `src/view/export.rs` → `hbs_runs` `src/export.rs` → `hbs_run_store::write_export`. 원자 저장이고, 사람이 바꿔 쓰기에 동의하지 않으면 있는 파일을 덮지 않는다. 바이트는 `hbs export`와 같다.
4. 내보내기(명령줄): `hbs export <실행 폴더>... --format junit|csv|csv-lines` → `hbs_cli` `src/export.rs`. 실행 폴더의 `run.jsonl`과 그 위 폴더의 `inputs\`만 읽어 stdout에 쓴다. 테스트 id는 저장한 입력 사본에서 다이제스트를 확인하고 읽는다. 폴더가 여럿이면(실행 묶음의 프로필 축, SUITE-N2) 모두 메모리에 내보낸 뒤 하나로 이어 쓰고, 하나라도 실패하면 아무것도 쓰지 않는다.
5. 삭제: `hbs_runs` `src/removal.rs` → `hbs_run_store::select_run`, `delete_selected`. 고른 실행 폴더를 `.hbs-removed\`로 옮긴 뒤 지운다. 같이 쓰는 `inputs\`는 지우지 않는다. 사람만 한다.

- 규범: [hbs_run_store.md 3절](../interfaces/hbs_run_store.md#3-폴더-od-11), [「5단계 · 기록 정리」](../interfaces/hbs_run_store.md#5단계--기록-정리), [hbs_record.md](../interfaces/hbs_record.md), [hbs_runs.md](../interfaces/hbs_runs.md), [scenario-and-export.md](../spec/scenario-and-export.md).
- 검증: ACC-1.10, ACC-7.2 자동 시험으로 확인.

### 4.9 팩 설치와 허용과 적합성

1. 앱: 팩 관리자(`hbs_view_packs` `src/manager.rs`)가 검사(`inspect`. 엔진 세션이 없으면 연다), 설치(`install`), 허용(`enable`), 허용 해제(`disable`), 개발 중(`develop`), 실린 템플릿을 프로젝트에 두기(`template`), 적합성 시험(`test`)을 `pack.manage`로 엔진에 시킨다. 사람만 한다. [팩 설치…] 대화상자의 경로는 폴더나 zip이고, [찾아보기…]·[zip 찾아보기…]·인터프리터의 [찾아보기…]는 시스템 경로 창(`prompt_for_paths`)으로 고른다. 「기대 다이제스트」 칸의 값은 요청의 `expected_digest`로 간다(폴더는 선택, zip은 필수. [ADR 0060](../adr/0060-pack-install-ux-and-zip.md)).
2. 엔진: `hbs_cli` `src/packs/management.rs`. 설치는 고른 폴더의 매니페스트와 나열한 파일을 고정해 읽고 사용자 팩 자리 `%LOCALAPPDATA%\hbstudio\packs\<id>\<version>\`에 복사한다. 허용은 나열한 파일의 다이제스트에 묶인 신뢰 기록을 `trust.json`에 쓴다(`hbs_machine_store::write`). 그 항목은 파일마다의 다이제스트(`file_digests`)도 지니고, 검사는 그것으로 허용 뒤 바뀐 파일의 목록을 답한다.
   - 실린 템플릿: 앱 폴더 `templates\` 바로 아래의 폴더만 받아 프로젝트 팩 자리에 옮긴다(`hbs_files`의 `place_in_project`). 허용하지 않는다. 허용은 사람이 팩 id를 친 뒤의 일이다.
   - 기대 다이제스트: 폴더면 팩 다이제스트와 견준다(`stated`, `mismatch`). 다르면 두 값으로 거부하고 아무것도 쓰지 않는다. 같으면 답의 `digest_match`(`pack`)다.
   - zip(`from_archive`): 기대 다이제스트(파일의 SHA-256)가 필수다. `hbs_files` `src/executable_pack/archive.rs`의 `stage`가 쓰기를 막은 핸들로 바이트를 읽어 다이제스트를 먼저 견주고, zip을 엄격히 읽고(`miniz_oxide`의 `inflate::core`로 선언 크기의 버퍼에 푼다), 모든 항목을 검사한 뒤에야 사용자 팩 자리의 부모 폴더 아래 준비 폴더 `.hbs-archive-<프로세스>-<n>`에 쓴다(그 전에 끝난 프로세스가 남긴 준비 폴더를 지운다). 만든 폴더와 파일은 `discard`까지 잡아 다른 프로세스의 쓰기·지우기·이름 바꾸기를 막는다(`archive/held.rs`). 그 폴더를 폴더 설치의 검사(`Files::for_install`)와 같은 길로 검사·설치하고, 끝나면 성공이든 실패든 준비 폴더를 지운다(`Staged::discard`. 만든 것만 그 정체로). zip은 검사와 설치만 받는다. 답의 `digest_match`는 `archive`다.
3. 답을 받으면 관리자가 `Registries::reload`를 부른다. 레지스트리 세대가 오르고 분석이 다시 돈다(4.1).
4. 명령줄: `hbs pack enable <폴더> [--interpreter <절대 경로>]`(`hbs_cli` `src/packs/trust.rs`. 같은 내용을 보이고 팩 id를 입력받는다), `hbs pack dev <프로젝트 팩 폴더> [--interpreter <절대 경로>]`(같은 확인으로 그 폴더의 개발 중 항목을 쓴다. 프로젝트 자리 밖은 거부), `hbs pack disable <팩 id>`(이 PC의 그 팩의 허용과 개발 중을 모두 거둔다, `disable_pack_everywhere`), `hbs pack list [<프로젝트 폴더>]`, `hbs pack digest <폴더 또는 zip>`(보낼 다이제스트 한 줄), `hbs pack install <폴더 또는 zip> --expect <다이제스트>`(`src/packs/install.rs`. 다이제스트를 견준 뒤 위 2의 검사와 설치를 이 프로세스에서 부른다. 불일치는 종료 1이고 쓰지 않는다).
5. 적합성: `hbs pack test <폴더>`(`hbs_cli` `src/packs/testing.rs`) → `hbs_link`의 `conformance`(`src/conformance/runner.rs`). 드라이버를 `SafeOnEof`로 띄우고, 쌍둥이 쪽으로 `hbs-sim.exe`(`start_twin`)나 기술 파일의 `[sim]` 표로 지은 바이트 상대를 쓴다. 벡터는 저장소의 `conformance/*.vectors`를 컴파일 때 넣은 것이다(`src/conformance/vectors.rs`). 결과는 `conformance.json`에 적고(`record_conformance`), 작업 폴더는 `station\conformance-work\`다. 앱의 [적합성 시험]은 같은 일을 엔진의 제 스레드(3절의 `hbs-pack-test`)에서 하고, 결과는 엔진의 답으로 온다. 팩 관리자의 검사는 기록된 결과를 읽는다. 어느 쪽이든 실장비 검증이 아니다. 코드 명령 팩은 `src/packs/command_test.rs`가 명령마다 그 팩의 프로그램을 `PackProcess::open`으로 띄워 메모리 형식 벡터를 돌리고, 팩이 `command_vectors`를 나열했으면 그 손 계산 벡터를 사례마다 한 연결에서 돌린다(꾸러미 CALC-N2, [conformance.md 「손 계산 벡터」](../interfaces/conformance.md#손-계산-벡터-계약-변경-p2-c-adr-0059)). 확인된 제품 팩(calc)은 허용 기록 없이 시험한다.
6. 실행 때: 어댑터의 허락(`AdapterAdmission`)은 제품 팩의 확인(`hbs_files` `src/product.rs`의 기대 다이제스트)이나 지금 다이제스트의 허용만 받는다.

- 규범: [설계 4장](../design/04-packs.md)의 「수명주기」와 「신뢰와 안전」, [hbs_machine_store.md 5절](../interfaces/hbs_machine_store.md#5-신뢰-기록과-적합성), [conformance.md](../interfaces/conformance.md), [hbs_view_packs.md](../interfaces/hbs_view_packs.md), [hbs_cli.md 22.6](../interfaces/hbs_cli.md#226-팩-명령과-탐침), [hbs_link.md 2절](../interfaces/hbs_link.md#2-띄우기와-허가).
- 검증: ACC-3.9 자동 시험으로 확인. ACC-5.2는 자동 몫(루프백 RSP 상대, 시험 DLL)만 확인했고 실제 GDB 서버와 벤더 DLL은 실장비 미검증이다. ACC-5.4의 실제 Python 실행은 소유자 확인 필요다.

### 4.10 AI 대화 한 턴과 변경 검토

1. 대화 열기: 대화 패널(`hbs_view_conversation`) → `hbstudio` `src/assembly_assist.rs`. 설정의 에이전트 경로를 읽고, 띄우기 전에 실행 줄과 MCP 상속을 사람에게 확인받고, 가린 지식 스냅샷을 백그라운드에서 짓는다(주소, 시리얼, 신원은 스냅샷의 꼴에 자리가 없다).
2. `hbs_assist` `src/peer.rs`: 조작 통로를 먼저 연다(`hbs_control_mcp::host`의 `Channel::open`). `hbs_agent` `Conversation::open_with_control` → `SessionPlaces::allocate`(대화 폴더) → 표, 사본 폴더, 스냅샷 → `Client::launch` → `initialize`, `session/new`(서버 둘). 조작 서버가 없거나 통로를 열지 못하면 지식 서버만으로 연다(`Conversation::open`).
3. 턴: 사람이 고른 첨부의 바이트와 판을 고정해 `edits\` 사본에 쓰고(`Workspace::resync`) `session/prompt`를 보낸다. 에이전트는 사본을 고치고 지식 도구를 부른다. 권한 요청은 대화의 카드다.
4. 턴 끝: `hbs_agent`가 회수한 사본을 보낸 바이트와 견줘 `Proposal`을 짓는다 → `hbs_assist` `src/proposal.rs`(작업자에서 계획의 앞뒤를 견줘 전원 넣는 줄, 설정값 상승, 관측자 약화 같은 것을 표시) → 검토(`hbs_view_review`).
5. 수락: 조각마다 `hbstudio` `src/assembly_assist_review.rs` → `Documents::edit` 한 번. 대화가 문서를 바꾸는 길은 이것 하나다. 저장과 실행은 사람의 동작이다. 수락한 전원 넣는 줄과 설정값 상승은 다음 실행 전에 한 번 확인받는다(`hbs_runs` `src/reviewed_input.rs`).
6. 같은 대화의 다음 턴은 앞 턴이 남긴 사본 위에서 일한다.

- 지키는 규칙: DR-7. 에이전트에게 엔진이나 장비로 가는 도구가 없다(ACC-6.3, gate의 도달 규칙).
- 규범: [설계 9장](../design/09-ai.md), [hbs_agent.md](../interfaces/hbs_agent.md), [hbs_assist.md 「대화에서 실행까지 확인하는 순서」](../interfaces/hbs_assist.md#대화에서-실행까지-확인하는-순서), [hbs_knowledge_mcp.md](../interfaces/hbs_knowledge_mcp.md).
- 검증: ACC-6.1~6.5 자동 시험으로 확인(각본대로 답하는 ACP 상대). 실제 Claude, Codex, Copilot의 로그인과 MCP 상속은 소유자 확인 필요다. 실제 AI 에이전트로 이 흐름을 확인하지 않았다.

### 4.11 AI 조작 한 건 (승인 카드와 설정 11, 벤치 실행의 사람 확인)

1. 에이전트의 `tools/call` → `hbs_control_mcp.exe`(`src/server.rs`)가 이름과 인자의 꼴만 보고(`hbs_wire::operate::Operation`) `operate.request`를 파이프로 보낸다.
2. 앱 쪽 끝의 스레드 `hbs_control_mcp channel` → `hbs_assist` `src/operate/link.rs`의 `drive` → `src/operate/cards.rs`: 조작마다 카드 하나. 한 번에 하나이고 진행 중인 턴의 것만 받는다.
3. `OperateEvent::Check` → `hbstudio` `src/assembly_operate.rs`(`operate_event`, `begin_check`): 사람의 명령과 같은 가용성 함수를 지나고, 그다음 경로 검사(`src/assembly_operate_paths.rs`: 프로젝트 밖과 대화 폴더 안의 경로를 거부)를 한다. 파일은 연 핸들(`hbs_files::HeldPath`)의 최종 위치로 판정하고, 조상 폴더의 재분석 지점 속성만으로는 거부하지 않으며, 거부의 까닭은 두 언어다(`held_refused`, 판정 J85). 검사 뒤에는 검사가 돈 프로젝트가 아직 열린 프로젝트인지(`paths::same_project`)와 인자가 요구하는 상태와 인자 자체의 이유(`argument_state`: 없는 원본, 이름이 맞지 않는 파일, 이미 있는 대상, 폴더가 없는 새 파일 경로)를 본다(꾸러미 BB3-FIX-OP). 쓸 수 없으면 사람에게 보이는 그 이유를 그대로 `unavailable`로 돌려준다. 승인을 묻기 전이다.
4. 승인: 조회와 안전 쪽(첫 정지, 일시 정지, 안전 상태로)은 승인이 없다. 바꿈, 실행, 벤치는 카드의 [허용]이나 [거부]를 기다린다. "이 대화에서 늘 허용"은 그 동작 하나를 그 대화 동안 허용한다. 설정 11(`agent_operations_without_approval`, 기본 꺼짐)이 켜지면 카드가 기다리지 않고 기록으로만 남는다.
5. 수행: `OperateEvent::Perform`은 먼저 3의 가용성과 경로 검사를 다시 지난다(같은 `begin_check`. 검사가 핸들을 다시 열고 최종 이름을 다시 묻는다. 확인 뒤 바뀐 이름은 `확인하는 동안 이름이 바뀜`이다. 쥔 조상 폴더의 핸들은 그 폴더의 이름 바꾸기를 막지 않으므로, 확인한 자리에 쓰거나 거부하는 성질은 이 다시 물음에서 온다: 판정 J101) → `src/assembly_operate_act.rs`(바꿈), `src/assembly_operate_run.rs`(실행, 벤치, 안전 쪽), `src/assembly_operate_look.rs`와 `src/assembly_operate_check.rs`(조회) → 사람의 명령이 부르는 것과 같은 모델 메서드. 실행의 시작은 `run.start`에 `requested_by`를 싣고, 엔진은 그것을 기록 머리의 `started_by`에 적는다.
6. AI가 시작하는 벤치 실행: 설정 11과 늘 허용과 상관없이 실행마다 사람의 확인이 뜬다. 무장되지 않은 벤치는 무장 대화상자, 사람이 무장한 세션은 벤치 실행 확인(`hbs_view_bench` `src/run_confirm.rs`)이다. 사람이 확인하기 전에는 엔진에 시작이 가지 않는다.
7. 답: `performed`, `unavailable`, `refused`, `could_not_perform`, `withdrawn` 가운데 하나 → 파이프 → 서버 → MCP 결과. 수행의 결과는 그 동작이 화면에서 이룬 첫 사실까지다(실행은 엔진이 시작을 받아들인 때까지).

- 지키는 규칙: DR-8. 사람만의 동작(무장 확인의 응답, 벤치 실행 확인, 변경 검토의 수락, 팩 설치와 허용, 허가 발급, 정지 유지, 두 번째 정지 같은 것)에는 도구가 없다.
- 글의 자리(판정 J84, J91): 조작이 짓는 글은 열린 프로젝트(앱이 연 폴더) 아래의 자리를 상대 경로로(`hbs_files::relative_in`), 그 밖을 역할 이름으로(`src/assembly_operate_paths.rs`의 `role` 여덟, `hbs_view_run`의 `engine_place`의 `엔진 프로그램`·`엔진 폴더`. `엔진 폴더`는 엔진을 띄우는 폴더 자신뿐이고 그 밖은 부른 쪽의 역할이다: 판정 J96의 7), 인자로 고른 파일을 받은 인자로 말한다(내보내기의 성공 사실도). 화면은 같은 실패를 경로로 보인다. 운영체제의 글만 그대로다([hbs_control_mcp.md 7절](../interfaces/hbs_control_mcp.md#7-돌려주는-사실의-꼴과-언어)의 「글의 자리」).
- 규범: [설계 9장](../design/09-ai.md)의 「조작」, [ADR 0045](../adr/0045-ai-agent-operates-the-app.md), [hbs_control_mcp.md 3절](../interfaces/hbs_control_mcp.md#3-동작-표), [4절](../interfaces/hbs_control_mcp.md#4-승인과-설정-11), [5절](../interfaces/hbs_control_mcp.md#5-차례-턴-취소-끝), [8절](../interfaces/hbs_control_mcp.md#8-기록에서-시작한-쪽), [hbstudio.md 「AI 조작의 조립」](../interfaces/hbstudio.md#ai-조작의-조립-계약-59-adr-0045).
- 검증: ACC-7.8~7.16 자동 시험으로 확인(창 없는 앱 시험, 재생 상대, 실장비 없음). 실제 에이전트와의 왕복과 실물 창은 소유자 확인 필요다.

## 5. 디스크 위의 상태

경로의 `%LOCALAPPDATA%`와 `%APPDATA%`는 표기일 뿐이다. 코드는 환경 변수를 읽지 않고 Windows의 known-folder 호출(`FOLDERID_LocalAppData`, `FOLDERID_RoamingAppData`)로 폴더를 얻는다(`hbs_files` `src/places.rs`의 `app_places`). 호출이 실패하면 다른 폴더로 대신하지 않고 그 실패가 답이다.

### 5.1 프로젝트 폴더

```text
<프로젝트>\
  hbstudio.toml                 프로젝트 파일. 테스트의 프로젝트는 위로 올라가며 이 파일이 있는 첫 폴더다
  *.hbt, *.csv                  테스트
  *.dut.toml                    DUT 프로필
  *.sim.toml                    시뮬레이션 모델
  *.bench.toml                  벤치 파일(공용 층). 커밋한다
  *.bench.local.toml            벤치의 로컬 층: 같은 폴더의 같은 이름, 이 PC의 주소·unit·기대 신원·설정. 커밋하지 않는다
  .gitignore                    새 프로젝트가 ".hbstudio/runs/"와 "*.bench.local.toml" 두 줄을 넣는다
  .hbstudio\packs\<id>\         프로젝트 팩. 커밋한다. 허용은 PC마다다
  .hbstudio\runs\               실행 기록의 부모(5.2)
```

- 파일의 종류는 이름으로만 정한다(`hbs_files` `src/kind.rs`의 `FileKind`: `.type.toml`, `.driver.toml`, `pack.toml`, `csv-map.toml`도 있다. `.bench.local.toml`을 `.bench.toml`보다 먼저 본다). 내용을 읽지 않는다.
- 벤치의 로컬 층(ADR 0057)의 자리는 공용 층 곁 하나뿐이다(`hbs_files` `src/bench_layers.rs`). 엔진(`hbs_cli` `src/bench/layers.rs`)이 벤치를 쓸 때마다 두 층을 읽어 합친다. 로컬 층이 「없음」은 그 폴더에 그 이름의 항목이 없을 때뿐이다(판정 J131). 이름이 있는데 읽지 못하면(대상이 없는 링크 포함) 또는 폴더에 닿지 못하면 그 벤치를 쓰는 일이 원인과 함께 거부되고, 공용 층만으로 진행하지 않는다.
- 앱의 벤치 쪽 「이 PC」 구역(`hbs_workspace` `src/bench_local.rs`의 `LocalSection`, 화면은 `hbs_view_bench` `src/editor.rs`, 꾸러미 LB-G)이 로컬 층을 쓰는 유일한 앱의 자리다. 행은 벤치가 선언한 장비마다 네 키(`address`, `unit`, `expect`, `settings`)이고 두 층이 만든 값과 그 값을 쓴 층을 보인다. 확정하면 저장 단계 없이 곧바로 쓴다(판정 J151의 결정 3): 백그라운드에서 그 키 하나를 범위 패치로 고친 바이트를 엔진처럼 복호하고 공용 층과 합쳐 본 뒤, 없던 파일은 새로 만들고 있던 파일은 디스크의 바이트가 읽은 그대로일 때만 바꾼다(아니면 저장 거부의 까닭을 보인다). 빈 값은 그 키를 지운다. 안전 항목이 읽기 전용일 때(무장 중 같은 벤치 파일의 규칙)와 로컬 층의 문서 탭에 저장 안 된 편집이 있을 때는 쓰지 않고 이유를 보인다. 읽거나 복호하거나 합치지 못한 로컬 층은 원인과 함께 보이고 쓰지 않는다. 쓴 뒤 그 층의 깨끗한 문서는 다시 읽힌다. 탐색에서 로컬 층 파일은 그 벤치 파일 행 아래의 자식 행 `이 PC`다(`hbs_view_explorer` `src/rows.rs`).
- 새 프로젝트는 `hbs_workspace` `src/new_project.rs`가 짓는다(`hbstudio.toml`, DUT 프로필, 시뮬레이션 모델, `start.hbt`, `.gitignore`, `.editorconfig`). 환영 쪽 예제는 `src/example.rs`가 `templates/welcome/`의 바이트를 컴파일 때 넣어 폴더 `hbstudio-example`에 쓴다.
- 쓰는 것: 문서는 앱(`hbs_workspace` `Documents` → `hbs_files::save_file`)과 `hbs fmt`. 읽는 것: 앱, 엔진의 적재기, 지식 스냅샷을 짓는 앱.

### 5.2 실행 기록 하나

```text
<프로젝트>\.hbstudio\runs\               hbs_files::run_folder_place, 명령줄은 --out
  inputs\<64 hex>                        입력 사본. 이름은 다이제스트. 실행 사이에 같이 쓴다. 벤치 실행은 벤치의 두 층도 담는다(기록 판 5)
  <started_utc>-<run>\run.jsonl          기록. 엔진이 덧붙이기만 한다
  <started_utc>-<run>\attachments\<handle>.jsonl   잡기 하나의 첨부
  .hbs-removed\                          기록 삭제가 지우기 전에 옮겨 두는 자리
```

- `started_utc`는 `YYYYMMDDThhmmssZ`, `run`은 소문자 16진 여덟 자리다. 엔진은 `00000001`부터 차례로 시도하고 이미 있는 이름은 건너뛴다(`hbs_cli` `src/run.rs`의 `create_folder`, `RUN_ID_TRIES` 16). 폴더와 `run.jsonl`은 배타적으로 만들고, 줄마다 `sync_data`한다(`hbs_run_store` `src/store.rs`).
- 벤치 실행의 입력 사본에는 공용 층과 로컬 층의 바이트가 든다(기록 판 5, ADR 0057). 로컬 층의 실제 주소가 기록 폴더에 남고, 기록 폴더를 남에게 주면 그것이 함께 간다. 그 폴더는 `.gitignore`로 git에서 빠진다.
- 쓰는 것은 엔진뿐이다(`hbs_cli` → `hbs_run_store`). 앱은 기록을 쓰지 않는다. 읽는 것: `hbs_runs`(이력, 결과, 내보내기, 삭제), `hbs export`. 상세는 [hbs_run_store.md 3절](../interfaces/hbs_run_store.md#3-폴더-od-11).

### 5.3 PC 단위 저장

```text
%APPDATA%\hbstudio\
  settings.toml                 설정. 키 하나씩 범위 패치로 쓴다
  keymap.toml                   사용자 키 파일(계약 KEY-C). 행 하나씩 범위 패치로 쓴다
%LOCALAPPDATA%\hbstudio\
  ui-state.json                 판 3. 창 배치 글(판 2), 최근 폴더, 세션(폴더, 열린 탭, 활성 탭, 선택,
                                캐럿과 스크롤), 트리의 펼침, 열 폭, 폴더마다의 중단점, 대화의 선택
  ui-state.rejected-<n>.json    읽지 못했거나 거절한 UI 상태를 옮겨 둔 것
  reviewed-run-inputs.txt       수락한 줄의 실행 전 확인
  packs\<id>\<version>\         사용자 팩 자리
  station\                      hbs_machine_store의 뿌리
    trust.json                  신뢰 기록(허용과 파일마다의 다이제스트, 인터프리터 경로, 개발 중 폴더)
    conformance.json            적합성 결과
    permits.json                무인 실행 허가(장비 신원의 사본 포함)
    locks.json                  장비 잠금
    energize.json               통전 기록부(통전 의도, 버스 열기)
    <파일>.write-lock           파일마다의 쓰기 잠금
    conformance-work\           적합성 시험의 작업 폴더
  conversations\session-<stamp>-<seq>\
    edits\                      편집 사본. 에이전트의 cwd
    knowledge\snapshot.json     가린 지식 스냅샷
    control\ticket.json         조작 통로의 표
  codex-home\                   Codex 전용 홈. 대화와 수명이 다르다
```

| 상태 | 쓰는 쪽 | 읽는 쪽 |
|---|---|---|
| `settings.toml` | `hbs_workspace` `src/settings.rs`의 `Settings`. 키 목록은 `SETTING_KEYS`(설정 11 `agent_operations_without_approval` 포함). 그 밖의 설정은 없다(`quality-rules.md` 2장) | 같은 곳. 시작할 때와 `reload` 때 백그라운드에서 |
| `keymap.toml` | (KEY-C, [ADR 0064](../adr/0064-user-keymap-and-key-editor.md)): `hbs_workspace`의 `Keymap`이 키 편집기의 바꿈을 행 하나의 패치로 쓴다(KEY-G2). 사람이 문서로 열어 고칠 수도 있다. 설정이 아니다(`quality-rules.md` ST-9) | `Keymap`. 시작할 때와 `reload` 때 백그라운드에서. 창은 기다리지 않는다(처음 묶음은 기본 표와 잠긴 묶음). 지금 판은 읽지 않는다 |
| `ui-state.json` | 끝낼 때 한 번(`hbstudio` `src/assembly_quit.rs` → `UiStateStore::save`) | 시작할 때 한 번(`UiStateStore::load`). 창은 이 읽기 하나만 기다린다 |
| `reviewed-run-inputs.txt` | `hbs_runs` `src/reviewed_input.rs` | 같은 곳 |
| 사용자 팩 자리 | 엔진의 팩 설치(`hbs_cli` `src/packs/management.rs`, `hbs pack install`). 설치하는 동안 그 부모 폴더에 게시 스크래치 `.hbs-install-*`와 zip의 준비 폴더 `.hbs-archive-*`가 잠깐 있다(끝나면 지운다. 끝난 프로세스가 남긴 `.hbs-archive-*`는 다음 zip 설치가 지운다) | 앱과 엔진의 레지스트리 적재. 프로젝트가 `hbstudio.toml`의 `[pack]`으로 고정한 것만 |
| `station\*.json` | `hbs.exe`만: `hbs_machine_store::write`를 부르는 곳은 `hbs_cli`뿐이다(허용, 적합성, 허가 발급과 거두기, 잠금, 통전 기록부) | 엔진(`before_lock`, 허가, 적합성). 앱은 `hbs_machine_store::read`로 신뢰 기록과 통전 기록부만 읽고, 허가 목록은 엔진에 묻는다(`permit.manage`. 제어 소유자가 벤치 작업자를 거치지 않고 답한다)(`hbs_workspace` `src/registry.rs`, `energize_channels`) |
| 대화 폴더 | `hbs_agent`(사본, 스냅샷, 표), 에이전트(`edits\`) | 에이전트, 지식 서버(스냅샷), 조작 서버(표), 턴 끝의 `hbs_agent` |

- 파일 쓰기는 원자적이다. 문서, 설정, UI 상태, PC 단위 저장은 모두 `hbs_files::save_file`(곁의 임시 파일, `sync_all`, 바꿔 놓기)을 지난다. PC 단위 저장은 그 앞에 `<파일>.write-lock`을 잡고, 잡혀 있으면 기다리지 않고 거부한다(`hbs_machine_store` `src/storage.rs`).
- 형식은 모두 판 멤버를 단다: `settings.toml`(TOML), `keymap.toml`의 `version`(KEY-C), `ui-state.json`의 `version`, PC 단위 저장의 `store_revision`([hbs_machine_store.md 2절](../interfaces/hbs_machine_store.md#2-뿌리와-파일-자리)).
- 엔진의 진단은 파일로 남지 않는다. `hbs.exe engine`의 stderr로만 나가고, 앱은 그것을 사건으로 받는다.

## 6. 빌드와 설치 배치

### 6.1 실행 파일

| 꾸러미 | 실행 파일 | 쓰임 |
|---|---|---|
| `hbstudio` | `hbstudio.exe` | 제품 |
| `hbs_cli` | `hbs.exe` | 제품 |
| `hbs_simhost` | `hbs-sim.exe`, `hbs-sim-faults.exe` | 앞의 것은 제품, 뒤의 것은 시험 |
| `hbs_driver_std` | `hbs-driver-std.exe` | 제품 |
| `hbs_driver_gdb` | `hbs-driver-gdb.exe` | 제품 드라이버. 팩의 `run`으로 뜬다 |
| `hbs_driver_t32` | `hbs-driver-t32.exe` | 같다 |
| `hbs_knowledge_mcp` | `hbs_knowledge_mcp.exe` | 제품 |
| `hbs_control_mcp` | `hbs_control_mcp.exe` | 제품 |
| `hbs_adapter` | `hbs-adapter-rig.exe` | 시험 |
| `hbs_testkit` | `hbs-peer.exe` | 시험 |
| `hbs_cmd_calc` | `hbs-cmd-calc.exe` | 제품 팩 `calc`의 프로그램(1.2절, 꾸러미 CALC-N2). 설치 배치에서는 `packs\calc\bin\`에 놓이고 `hbs.exe` 곁에 놓이지 않는다(6.2절) |

- 빌드 결과는 worktree의 `target\debug\`나 `target\release\`다. `CARGO_TARGET_DIR`은 쓰지 않고, `ops\env.ps1`과 `ops\env.cmd`가 그것이 설정돼 있으면 거부한다. 뿌리 `Cargo.toml`에는 `[profile.dev]`만 있고 `[profile.release]`는 없다.
- `cargo build -p hbstudio`는 그 꾸러미의 실행 파일 `hbstudio.exe`만 짓는다. 엔진, 시뮬레이터, 드라이버, 서버는 그 꾸러미들을 따로 지어야 생긴다. 전체 gate는 `cargo build --workspace --bins`로 모든 실행 파일을 짓고(dev 프로필), 시험은 `--all-features`로 지어 fixture 코드가 링크된 실행 파일을 쓴다. 기본 기능으로 fixture 없이 지어지는지는 전체 gate가 따로 본다([tools/README.md 「Gate stages」](../../tools/README.md#gate-stages)).

### 6.2 설치 배치와 찾는 규칙

```text
<설치 폴더>\
  hbstudio.exe
  hbs.exe                       앱이 hbstudio.exe 곁에서 찾는다(hbs_files::engine_path)
  hbs-sim.exe                   hbs.exe 곁(Install::sim_host)
  hbs-driver-std.exe            hbs.exe 곁(Install::driver_std)
  hbs_knowledge_mcp.exe         hbs.exe 곁(AppInputs::conversation_places)
  hbs_control_mcp.exe           hbs.exe 곁(같은 곳)
  packs\std\                    제품 팩 자리(hbs_files::PRODUCT_PACKS). 저장소의 packs\를 옮긴 것
  packs\calc\                   제품 팩 calc(꾸러미 CALC-N2). 저장소의 packs\calc\와
    bin\hbs-cmd-calc.exe        그 팩이 나열하고 띄우는 프로그램(빌드가 짓는다. 6.3절)
  templates\                    실린 드라이버 템플릿. 앱의 마법사와 엔진의 팩 관리자가 읽는다(Install::templates)
  manual\README.md              앱의 도움말 → 설명서가 연다(MANUAL_IN_APP_FOLDER). 없으면 쓸 수 없음(이유)
```

- 경로는 실행 중인 실행 파일의 경로(`std::env::current_exe`)에서 파일 이름만 바꿔 짓는다(`with_file_name`). PATH 탐색, 설정, 옵션, 환경 변수, 다른 폴더는 없다. 짓기만 하고 있는지 보지 않는다. 없는 파일은 그것을 읽거나 띄우는 자리가 원인과 함께 알린다([hbs_cli.md 4절](../interfaces/hbs_cli.md#4-설치-배치-od-7), [hbs_files.md 30절](../interfaces/hbs_files.md#30-앱-자리-app_places-계약-변경-s2-c4), [38절](../interfaces/hbs_files.md#38-엔진과-기록-폴더의-자리-s3-cx-d)).
  - 엔진이 없으면 엔진 세션은 `쓸 수 없음(이유)`이다(`hbs_station`의 `EngineUnavailable::Missing`).
  - 지식 서버가 없으면 대화를 열 수 없다. 조작 서버가 없으면 그 대화의 조작은 쓸 수 없고 대화는 지식 서버만으로 연다.
  - 제품 팩 자리의 팩은 `hbs_files` `src/product.rs`의 기대 id, 판, 다이제스트로 확인한다. 두 실행 파일이 같은 적재기를 쓰므로 같은 상태를 낸다. calc처럼 빌드가 짓는 프로그램을 나열하는 팩은 그 프로그램을 뺀 선언의 다이제스트로 확인하고, 프로그램은 나열한 파일로 있는지만 본다(`PRODUCT_PROGRAM_PACKS`, 꾸러미 CALC-N2, [hbs_files.md 33.1절](../interfaces/hbs_files.md#331-프로그램을-싣는-제품-팩-꾸러미-calc-n2-adr-0059-3)). 프로그램이 없으면 그 팩은 `제품(미검증)`이고 나열한 파일이 없다는 문제가 보인다.
- `hbs-driver-gdb.exe`와 `hbs-driver-t32.exe`는 `Install`이 모른다. 디버거 팩의 매니페스트가 `run = { program = … }`으로 나열하고, 드라이버는 시작할 때 자기 실행 파일이 그 팩의 나열한 드라이버인지 확인한다(`hbs_files` `src/executable_pack.rs`의 `native_driver`). 앱 실행 폴더에서 두 드라이버는 `templates\`의 디버거 팩 템플릿 폴더 안에 있다(6.3절, 꾸러미 ONB-2).
- `conformance\`는 실행 중에 읽지 않는다. 적합성 벡터는 `hbs_link`가, 환영 쪽 예제(`templates/welcome/`)는 `hbs_workspace`가 컴파일 때 넣는다. `templates\`의 드라이버 템플릿은 벤치 설정 마법사가 타입마다 나열하고(`hbs_workspace` `src/templates.rs`), 사람이 [프로젝트에 두기]를 누르면 엔진이 그 폴더를 프로젝트 팩 자리로 옮긴다(`hbs_cli` `src/packs/management.rs`).

### 6.3 소스 빌드에서 실행 폴더로

설치 프로그램은 없다. 소스 빌드에서 6.2절의 배치를 짓는 길은 두 셸의 스크립트 하나다(꾸러미 APP-DIR): PowerShell의 `ops\build-app.ps1`과 cmd.exe의 `ops\build-app.cmd`가 같은 일을 하고, 사람은 그 뒤 `target\app\hbstudio.exe`를 띄운다. 인자는 없거나(release 빌드) `dev` 하나(dev 빌드)다(꾸러미 ONB-2, IMP-013). 그 폴더를 다른 PC에 가져갈 ZIP으로 묶는 것은 `ops\package-app.ps1`과 `ops\package-app.cmd`다(아래 「배포 ZIP」). 뿌리 [README.md 「Running a build」](../../README.md#running-a-build)가 쓰는 법을 적는다.

```text
<worktree>\target\app\           스크립트가 짓는 유일한 출력 폴더
  hbstudio.exe                   hbstudio의 bin
  hbs.exe                        hbs_cli의 bin hbs
  hbs-sim.exe                    hbs_simhost의 bin hbs-sim
  hbs-driver-std.exe             hbs_driver_std의 bin
  hbs_knowledge_mcp.exe          hbs_knowledge_mcp의 bin
  hbs_control_mcp.exe            hbs_control_mcp의 bin
  packs\                         worktree의 packs\ 사본(시험의 제품 자리 hbs_files::fixtures::product_place와 같은 폴더), 그리고
    calc\bin\hbs-cmd-calc.exe     hbs_cmd_calc의 bin. 제품 팩 calc의 pack.toml이 나열하고 띄우는 프로그램
  templates\                     worktree의 templates\ 사본, 그리고
    rsp_debugger\hbs-driver-gdb.exe   hbs_driver_gdb의 bin. 그 템플릿의 pack.toml이 나열하고 띄우는 파일
    t32_debugger\hbs-driver-t32.exe   hbs_driver_t32의 bin. 같다
  manual\                        worktree의 docs\manual\ 사본(설명서와 그림)
  notices\                       라이선스와 고지문. 어느 프로그램도 읽지 않는다(아래)
    LICENSE-MIT, LICENSE-APACHE  저장소의 라이선스
    crates\hbs_ui\…, crates\hbs_shell\…
                                 실행 파일이 싣는 제3자 코드·값·파일의 고지문. 트리의 경로 그대로
    third-party\                 worktree의 third-party\ 사본: 링크되는 외부 패키지의 목록과 라이선스 본문
  DEV-BUILD.txt                  dev 빌드에만. 그 폴더가 dev 빌드이고 배포용이 아니라는 세 줄(ASCII, CRLF)
```

- **차례.** 스크립트는 자기가 놓인 worktree를 짓는다(현재 폴더와 상관없다). 그 뿌리에서 `ops\env.ps1`·`ops\env.cmd`의 확인을 거치고(어긋나면 짓지 않고 멈춘다), `tools\cargo.ps1`·`tools\cargo.cmd`로 `build --release --locked`(인자 `dev`면 `build --locked`)에 실행 파일, 디버거 드라이버, 팩의 프로그램마다의 `-p`와 `--bin`을 주어 짓는다. 빌드 자리, 작업 수, 디스크 문턱은 그 입구의 규칙 그대로다(6.4절). 외부 패키지의 소스는 저장소의 `vendor\`에서 읽으므로 빌드에 네트워크가 필요 없다(6.4절). 빌드가 `target\release\`(dev면 `target\debug\`)에 실행 파일, 디버거 드라이버, 팩의 프로그램을 다 남겼는지, 트리에 복사할 폴더와 고지문 파일마다와 `third-party\` 폴더와 디버거 팩 템플릿마다와 프로그램을 싣는 제품 팩마다의 `pack.toml`이 있는지 본 뒤에만 `target\app\`을 지우고(그 폴더 안뿐이다. 링크는 따라가지 않고 링크만 지운다) 새로 꾸린다. 그래서 빌드가 실패하거나 고지문이 없으면(`[build-app] FAILED: this tree has no file <경로>; target\app\ was not changed.`) 앞의 `target\app\`이 그대로 남는다.
- **`notices\`.** 저장소의 라이선스 둘과, 실행 파일이 싣는 제3자 코드·값·파일의 고지문을 트리의 경로 그대로 둔다: `crates\hbs_ui\NOTICE.md`, `crates\hbs_ui\assets\`의 `LICENSE-ONE-MIT`(One 색 값), `LICENSE-GPUI-APACHE`(GPUI API를 옮긴 코드), `fonts\OFL-IBM.txt`와 `fonts\OFL-D2Coding.txt`(실은 글꼴 셋), `lucide\LICENSE`(Lucide 아이콘), `crates\hbs_shell\NOTICE.md`와 `crates\hbs_shell\LICENSE-GPUI-APACHE`. 그 목록은 정책 `tools/policy/layers.json`의 `appFolder.notices`가 적고, 두 스크립트는 `.ps1`의 `$notices`, `.cmd`의 `_hbs_notices`에 같은 목록을 둔다(꾸러미 FU3-TOOL, main `e9141a23`). 그 밑의 `third-party\`는 트리의 `third-party\`(링크되는 외부 패키지마다 이름, 판, 출처, 라이선스 식, 라이선스 파일의 `README.md`와 본문 `texts\<SHA-256 앞 16자리>.txt`)를 통째로 옮긴 것이다(꾸러미 FU3-LIC, main `7edf2ef9`). 그 폴더는 사람이 `tools\third-party.ps1`로 다시 짓는다([tools/README.md 「Third-party licenses」](../../tools/README.md#third-party-licenses-toolsthird-partyps1-third-party)). 본문은 모두 저장소나 패키지 소스(`vendor\`의 그 패키지 폴더, 꾸러미 VENDOR)의 파일을 바이트 그대로 옮긴 것이고 새로 지은 글은 없다. 경로를 그대로 두므로 `NOTICE.md`와 `third-party\README.md`의 상대 링크가 그 폴더 안에서도 맞는다.
- **끝.** 종료 코드는 꾸렸으면 0, 셸 확인, 빌드, 꾸리기 가운데 하나가 실패하면 1(마지막 줄 `[build-app] REFUSED: …`나 `[build-app] FAILED: …`가 이유를 말한다), `dev` 아닌 인자를 주면 2다. 빈 인자(`""`)도 인자다: 두 입구 모두 그것을 2로 거부하고 짓지 않는다(검토 BB3-FN의 F19, 꾸러미 BB3-FIX-TOOL, 판정 J99. 자체 시험 `build-app-cmd-takes-no-empty-argument`, `build-app-ps1-takes-no-empty-argument`). `dev`는 소문자 그대로만 받고, 그 뒤의 인자(빈 인자도)는 2로 거부한다. 설정, 스크립트 자신의 환경 변수, 다른 출력 폴더는 없다.
- **dev 빌드(꾸러미 ONB-2, IMP-013).** 인자 `dev`는 cargo의 dev 프로필(뿌리 `Cargo.toml`의 `[profile.dev]`)로 짓고 `target\debug\`의 실행 파일로 같은 배치를 꾸린 뒤 `DEV-BUILD.txt`를 쓴다. 마지막 줄은 `[build-app] OK: target\app\ is laid out from a dev build (not for distribution); start target\app\hbstudio.exe`다. release 빌드의 배치는 그 파일이 없다는 것 말고 바뀌지 않는다. 어느 빌드로 꾸렸는지는 그 파일로 안다: 인자 없는 실행은 `target\app\`을 새로 꾸리므로 dev 빌드의 그 파일이 남지 않는다.
- **넣지 않는 것.** 시험 전용 실행 파일 셋(1.2절). `conformance\`도 넣지 않는다(실행 중에 읽지 않는다).
- **제품 팩의 프로그램(꾸러미 CALC-N2, 판정 J138).** 제품 팩이 나열하는 프로그램 가운데 빌드가 짓는 것(`hbs_files`의 `PRODUCT_PROGRAM_PACKS`, 팩마다 `bin/<bin>.exe`)은 두 스크립트가 지어 그 팩 폴더의 `bin\`에 넣는다: 지금은 calc의 `packs\calc\bin\hbs-cmd-calc.exe` 하나다. 팩은 자기가 나열한 프로그램만 자기 폴더에서 띄우므로 `hbs.exe` 곁에 두지 않는다. 그 바이트는 빌드마다 다르므로 제품 확인은 프로그램을 뺀 선언으로 하고(6.2절), 실행된 바이트는 등록부와 기록이 적는 팩 다이제스트에 든다. 목록은 `.ps1`의 `$packPrograms`, `.cmd`의 `_hbs_pack_programs`(`<꾸러미>:<bin>:<팩>`)다. gate의 `layers` 단계가 그 목록을 코드의 표와 견주고(팩의 `pack.toml`이 트리에 있고 프로그램을 적는지, 프로그램 자체는 트리에 없는지도 본다), 그 꾸러미는 `third-party\`의 루트에 든다. 꾸린 `packs\`와 빌드 명령은 자체 시험(`tools\test-gate.ps1`의 `build-app-*`)이 본다. 시험의 설치는 `hbs_cli`의 시험 지원 `calc_pack`이 빌드한 프로그램을 같은 자리에 넣는다.
- **디버거 팩 템플릿(꾸러미 ONB-2, IMP-003).** 디버거 드라이버 `hbs-driver-gdb.exe`와 `hbs-driver-t32.exe`는 `hbs.exe` 곁에 두지 않는다. 코드가 그 곁에서 찾지 않고(6.2절의 `native_driver`), 드라이버는 자기를 나열한 디버거 팩의 폴더에서 그 팩의 파일일 때만 돈다. 그래서 두 스크립트는 드라이버를 지어 그것을 나열하고 띄우는 템플릿의 폴더에 넣는다: `templates\rsp_debugger\hbs-driver-gdb.exe`, `templates\t32_debugger\hbs-driver-t32.exe`. 템플릿 폴더 하나(`pack.toml`, `target.toml`, 드라이버)가 그대로 디버거 팩이고, 사람이 프로젝트 팩 자리에 복사해 타깃을 적고 허용한다([설명서 「디버거 팩」](../manual/README.md#디버거-팩)). 목록은 `.ps1`의 `$debuggerDrivers`, `.cmd`의 `_hbs_debuggers`(`<꾸러미>:<bin>:<템플릿>`)다. 제품 팩(`packs\`)으로 싣지 않는 까닭: 팩 다이제스트가 드라이버 실행 파일의 바이트를 덮고 그 바이트는 빌드마다 달라 제품 팩 표(6.2절)에 적을 수 없으며, 표에 없는 제품 자리의 팩(`제품 자리(미검증)`)의 드라이버는 `hbs_link`가 띄우지 않는다(`AdapterAdmission::ProductUnverified`). 또 타깃 배치(`target.toml`)는 타깃마다 다르고 팩이 나열한 파일이어야 한다. 두 드라이버가 링크하는 외부 패키지는 루트(실행 파일과 팩의 프로그램의 꾸러미)가 링크하는 것 안에 있어 `notices\third-party\`가 덮는다(자체 시험 `build-app-debugger-drivers-link-only-what-the-notices-cover`).
- **배포 ZIP(꾸러미 ONB-2, IMP-013, 소유자 결정 C의 J112).** `ops\package-app.ps1`과 `ops\package-app.cmd`(인자 없음)는 같은 셸의 `build-app`을 인자 없이 돌려 release 빌드로 `target\app\`을 새로 꾸린 뒤, 판을 읽고 `target\dist\hbstudio-<판>.zip`과 `.zip.sha256`을 쓰고 확인한다. 판은 뿌리 `Cargo.toml`의 `[workspace.package]` `version`이다(모든 꾸러미가 `version.workspace = true`이므로 실행 파일의 `CARGO_PKG_VERSION`, 기록에 남는 판과 같다). git에 묻지 않으므로 git 없는 트리에서도 정해지고, 글자는 영문자·숫자·`.`·`+`·`-`만 받는다. ZIP은 `target\app\`의 파일을 `/` 경로로 맨 위 폴더 없이 담는다(`.ps1`은 .NET의 `System.IO.Compression`, `.cmd`는 Windows의 `tar.exe`). `.sha256`은 소문자 16진 64자리, 빈칸 둘, ZIP 이름이고 줄 끝이 없다(`.cmd`는 `certutil.exe`로 잰다). 확인은 `target\dist\check\`를 지우고 그 빈 폴더에 ZIP을 풀어 파일의 경로와 바이트가 `target\app\`과 같은지 견주고(`.cmd`는 `fc.exe /b`), 어느 `.exe`·`.dll`도 VC++ 런타임이나 UCRT의 DLL을 가져오지 않는지 보고(꾸러미 REV-CRT. `.ps1`은 PE 가져오기 표와 지연 로드 표를 읽고, `.cmd`는 `findstr.exe`로 바이트 안의 이름을 찾는다. 실행 파일은 `.cargo\config.toml`의 `+crt-static`으로 C 런타임을 정적으로 링크한다), 그 폴더의 `hbs.exe help`를 경로로 띄워 종료 코드 0을 본다(`.ps1`은 60초 한도, `.cmd`는 한도 없음). 그 폴더는 확인한 사본으로 남는다. 종료 코드는 0, 실패 1(`[package-app] FAILED: …`, `.cmd`가 Windows 프로그램을 못 찾으면 `[package-app] REFUSED: …`), 인자 2다. 설치 프로그램과 서명은 없다.
- **`templates\`를 넣는 이유.** 벤치 설정 마법사의 드라이버 단계와 [프로젝트에 두기]가 이 폴더의 템플릿을 쓰고(6.2절, 꾸러미 UXR-W3H), [설명서](../manual/README.md)의 「적합성과 템플릿」대로 팩 작성자가 그 폴더를 복사해 쓴다([기능 사양서](../spec/functional-spec.md)). 그래서 저장소의 `templates\`를 그대로 옮긴다. 환영 쪽 예제 `templates\welcome\`도 함께 옮겨진다(앱은 그것을 컴파일 때 넣었으므로 읽지 않는다).
- **어긋남의 확인.** gate 자체 시험(`tools\test-gate.ps1`의 `build-app-*`)이 두 스크립트를 stand-in cargo로 돌려, 꾸린 폴더의 이름과 자리가 코드가 짓는 것과 같은지 본다. 이름은 그것을 짓는 소스 줄에서 읽는다(`hbs_files` `src/places.rs`의 `engine_path`와 `PRODUCT_PACKS`, `hbs_cli` `src/install.rs`의 `Install::beside`, `hbstudio` `src/inputs.rs`의 `conversation_places`, `hbs_files` `src/product.rs`의 제품 팩 표). 제품 소스가 `with_file_name`으로 짓는 실행 파일 이름은 모두 배치에 있어야 하고, 실행 파일마다 그것을 짓는 bin 대상(`cargo metadata`)이 빌드 명령에 있어야 한다. 두 셸이 같은 파일을 꾸리는지, 실패에서 폴더가 그대로인지도 본다([tools/README.md 「App folder」](../../tools/README.md#app-folder-opsbuild-appps1-opsbuild-appcmd)). 이 확인은 자체 시험에 있으므로 핵심 gate는 돌리지 않는다. 뒤에 바뀜(꾸러미 FU-TOOL, main `e7fef78`): gate의 `layers` 단계도 모든 모드에서(정책 `appFolder`) 코드가 짓는 배치와 두 스크립트의 목록(이름, bin 대상의 패키지, 같은 이름 폴더의 복사, 제품 팩의 `pack.toml`, `with_file_name`의 실행 파일 이름)을 견준다. 그래서 크레이트만 고치는 꾸러미의 핵심 gate도 어긋남에서 실패한다(`[gate] App folder: …` 줄). 자체 시험의 `build-app-*`는 스크립트를 실제로 돌리는 확인으로 남는다. 뒤에 바뀜(꾸러미 FU3-TOOL, main `e9141a23`): 같은 `layers` 단계가 고지문도 본다(`tools/gate.ps1`의 `Get-AppNotices`). 두 스크립트의 고지문 목록이 정책 `appFolder.notices`와 같고 그 파일이 모두 트리에 있어야 하며, 모든 `crates/*/NOTICE.md`가 그 목록에 든다. `crates/*/src/`(`src/fixtures/`는 빼고)의 `include_str!`·`include_bytes!`가 읽는 파일은 모두 `assets` 항목의 고지문에 덮이거나 저장소 자신의 자리(`own`)에 있어야 하고, `assets` 항목마다 그것을 읽는 곳이 있어야 한다. 이름을 짓지 못하는 읽기도 실패다. 자체 시험의 `build-app-*`는 꾸린 `notices\`의 이름과 바이트를 본다. 뒤에 바뀜(꾸러미 FU3-LIC, main `7edf2ef9`): 같은 단계가 `cargo tree --locked --offline`으로 루트 패키지 여섯(배치의 실행 파일을 짓는 꾸러미)이 링크하는 외부 패키지를 다시 구해 트리의 `third-party\`와 견준다(`Get-ThirdParty`, `Test-ThirdParty`): 빠지거나 남는 패키지, 판, 라이선스 식, 본문의 바이트, 남는 파일. 라이선스 파일이 없는 패키지는 정책 `appFolder.notices.thirdParty.borrowed`가 선언한 다른 패키지의 본문을 싣는다. 줄 `[gate] Third-party licenses: …`가 그 수를 말한다. 뒤에 바뀜(꾸러미 ONB-2): gate의 `layers` 단계는 디버거 드라이버의 목록과 `DEV-BUILD.txt`를 읽지 않는다(`tools\gate.ps1`은 그대로). 그것은 자체 시험이 본다: 두 스크립트의 디버거 드라이버 목록이 같고 bin 대상이 그 꾸러미의 것이며 템플릿의 `pack.toml`이 그 실행 파일을 나열하고 띄우는지, 워크스페이스의 bin을 띄우는 템플릿이 모두 목록에 있는지(`build-app-debugger-*`), dev 빌드의 배치와 `DEV-BUILD.txt`의 바이트(`build-app-*-dev-*`), 배포 ZIP의 파일과 바이트, `.sha256`, 확인 단계(`package-app-*`).
- 창 없는 끝에서 끝 시험은 시험마다 스크래치 폴더에 배치를 짓는다: `hbs_cli` `tests/support/mod.rs`(`hbs.exe`, `hbs-sim.exe` 자리에 실제 시뮬레이터나 `hbs-peer.exe`, 저장소의 `packs/`), `hbstudio` `tests/support/engine.rs`(`install_with_packs`: `install\hbs.exe`, `install\hbs-sim.exe`, `install\packs`, 스크래치의 `station`). AI 시험은 `hbs_knowledge_mcp.exe`도 옮긴다.

### 6.4 두 셸의 준비와 빌드 입구

| 일 | PowerShell | cmd.exe |
|---|---|---|
| 처음 준비 | 사람이 한다([setup.md 4절](../process/setup.md#4-툴체인)) | `ops\setup.cmd`(확인만), `ops\setup.cmd apply`(git 설정, hook, 고정 툴체인, override) |
| 셸 준비 | `.\ops\env.ps1` | `ops\env.cmd` |
| 빌드와 시험 | `.\tools\cargo.ps1 build …`, `.\tools\cargo.ps1 test -p <크레이트> --all-features` | `tools\cargo.cmd build …`, `tools\cargo.cmd test -p <크레이트> --all-features` |
| 앱 실행 폴더(6.3절) | `.\ops\build-app.ps1`, dev 빌드는 `.\ops\build-app.ps1 dev` | `ops\build-app.cmd`, `ops\build-app.cmd dev` |
| 배포 ZIP(6.3절) | `.\ops\package-app.ps1` | `ops\package-app.cmd` |
| gate | `tools\gate.ps1`, `tools\test-gate.ps1` | 없다 |
| 외부 패키지의 소스 `vendor\` 다시 짓기(`Cargo.lock`을 바꿀 때만) | `.\tools\vendor.ps1` | 없다 |

- 두 입구는 모든 worktree를 합쳐 빌드 자리 둘과 작업 수 4를 같이 쓰고, 드라이브 여유가 30 GB 아래면 거부한다. `tools\cargo.cmd`는 도우미 `target\hbs-tools\hbs-cargo.exe`를 `tools\lib\TokenNative.cs`에서 지어 쓴다([setup.md 6절](../process/setup.md#6-빌드-토큰과-디스크-문턱), [11절](../process/setup.md#11-명령-프롬프트cmdexe만-있는-pc), [tools/README.md 「Build tokens」](../../tools/README.md#build-tokens-cargops1-libtokensps1), [「cmd.exe entries」](../../tools/README.md#cmdexe-entries-cargocmd-opsenvcmd-opssetupcmd-opsbuild-appcmd)).
- **외부 패키지의 소스.** 빌드가 쓰는 외부 패키지의 소스는 저장소의 `vendor\`에 있다(판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md)). `.cargo\config.toml`이 crates.io와 `Cargo.lock`의 git 출처를 모두 그 폴더로 바꿔 쥐고 `[net] offline = true`로 돈다. 그래서 두 입구, gate, 앱 실행 폴더의 두 스크립트, `tools\third-party.ps1`의 cargo가 모두 네트워크 없이 그 폴더만 읽고, 없는 패키지는 cargo의 오류로 실패하며 내려받지 않는다. 툴체인, MSVC와 Windows SDK, git은 담지 않는다. 네트워크 없는 PC의 준비는 [setup.md 12절](../process/setup.md#12-네트워크-없는-pc)이다. `vendor\`는 `tools\vendor.ps1`이 `Cargo.lock`과 cargo의 캐시에서 짓고 gate의 `vendor` 단계가 확인한다. 새 패키지를 받는 동안만 네트워크를 쓰는 절차는 [tools/README.md 「Vendored sources」](../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)다.

## 7. 시간과 시계

시각에는 시계 이름이 붙는다(I5). 이름은 넷이고 `hbs_schema`의 `ClockName`이다.

| 시계 | 철자 | 어디서 | 판정에 쓰는가 |
|---|---|---|---|
| 가상 시계 | `virtual` | 시뮬레이션 실행. 엔진이 시간을 소유하고 `sim.advance {to_ns}`로 옮긴다. 시뮬레이터는 그 순간까지의 사건을 보내고 `delivered_through_ns`로 답한다. 시뮬레이터는 실제 시간을 기다리지 않는다 | 쓴다 |
| 엔진 시계 | `engine` | 벤치 실행과 연습 세션. 호스트가 생긴 때를 원점으로 한 단조 시각(`hbs_link` `src/host.rs`의 `Instant`) | 쓴다. 판정은 엔진 시계의 구간으로 한다 |
| 어댑터 시계 | `adapter` | 제품 어댑터 런타임이 읽은 순간을 시스템 공통 단조 카운터로 찍는다(`hbs_adapter` `src/clock.rs`, `QueryPerformanceCounter`). 지연 한도 `LATENCY_BOUND_MS`(100)를 `initialize`의 답에서 선언한다 | 구간의 끝으로 기록한다 |
| 장비 시계 | `device` | 장비가 준 시각 | 기록만 하고 쓰지 않는다 |

- 기록 하나의 머리(`hbs_record`의 `Header`)에 그 기록의 시계 `clock`이 하나 있다. `hbs_engine` `src/target.rs`의 `RunConfig::clock`이 정한다: 무장이 필요한 세션(벤치 실행, 연습 세션)은 `engine`, 그 밖의 시뮬레이션은 `virtual`이다.
- 벽시계는 시험 시간이 아니다. 쓰이는 곳은 기록 머리의 `started_utc`와 실행 폴더 이름(`hbs_cli` `src/utc.rs`), 허가의 만료(`hbs permit list`)다. 시뮬레이션 기록의 본문에는 벽시계나 실측값이 없고, 실행마다 다른 머리 필드는 이름으로 가린다([hbs_record.md](../interfaces/hbs_record.md)).
- 실제 속도로 맞춰 보는 것은 UI 상태다. 고르면 엔진이 가상 시간의 기다림을 실제 시간에 맞춰 보낸다(`hbs_cli` `src/pace.rs`). 가상 시간의 규칙은 그대로다.
- 시험 시간과 별개로 실제 시간으로 재는 한도는 모두 코드 상수다. 설정이나 환경 변수로 바뀌지 않는다.

| 한도 | 값 | 자리 |
|---|---|---|
| 심장박동의 주기와 한도 | 500 ms, 3,000 ms | `hbs_engine_client`의 `HEARTBEAT_INTERVAL_MS`, `hbs_cli` `src/engine_control.rs`의 `HEARTBEAT_LIMIT` |
| 시뮬레이터의 답과 회수 | 10 s, 5 s | `hbs_cli` `src/limits.rs`의 `HostLimits::PRODUCT`(`sim_reply`, `reap`) |
| 요청에 붙이는 기한(`deadline_ms`) | 5,000 ms | `hbs_link`의 `CALL_DEADLINE_MS` |
| 시뮬레이션의 코드 명령 호출 | 5,000 ms | `hbs_cli` `src/packs/command/host.rs`의 `PROCESS_LIMIT` |
| 사다리의 T1, T2 | 1,000 ms, 5,000 ms | `hbs_engine` `src/safety.rs`의 `T1_MS`, `T2_MS` |
| 일시 정지와 사람의 줄을 기다리는 한계 | 60,000 ms | 같은 파일의 `PAUSE_LIMIT_MS` |
| 무장한 채 유휴 | 300,000 ms | 같은 파일의 `IDLE_LIMIT_MS` |
| 워치독 kick 주기 | 250 ms | 같은 파일의 `KICK_PERIOD_MS` |
| 어댑터의 EOF 뒤 끝내는 기한 | 5,000 ms | `hbs_adapter`의 `EOF_DEADLINE_MS` |

- 사람의 줄(`ask`, `operator`)의 한계는 시뮬레이션에서는 앱이 실제 시간으로 재고(`hbs_runs` `src/control.rs`의 타이머), 벤치에서는 엔진이 자기 시계로 재고 그 줄을 스스로 끝낸다(설계 7장의 「사람의 줄을 기다림과 무인 실행」).
