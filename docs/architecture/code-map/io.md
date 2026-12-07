# 코드 지도: IO 크레이트, 창 없는 실행 파일, 시험 도구, 데이터 폴더

main `20eff48` 기준. 이 파일의 개수(파일 수, 줄 수)는 모두 그 커밋의 트리에서 센 것이다. 줄 수는 `.rs` 파일의 줄 수 합이다. 예외는 [packs/std](#packsstd) 절의 `pack.toml` 행과 개정의 선례다: main `1b556ee`(꾸러미 LIC가 std를 0.7.1로 올렸다)의 트리로 맞췄다. 후속 정리 꾸러미(FU-GA `2dbda47`부터 FU-LIM `2461e1b`까지)가 바꾼 자리도 꾸러미 FU-DOC이 main `2461e1b`의 코드로 맞췄고 그 자리마다 꾸러미와 main 커밋을 적었다. 남은 후속의 정리(FU3-UI `0a89496`부터 FU3-LIC `7edf2ef`까지)가 바꾼 자리는 꾸러미 FU3-DOC이 main `7edf2ef`의 코드로 맞췄다. 개수는 다시 세지 않았다. 그 뒤의 병합(FU3-CONF `baf777ae`와 독립 리뷰 뒤의 고침 FU3-FIX-B `3495a78a`, FU3-FIX-C `c9fed135`, FU3-FIX-A `899fadf5`)이 바꾼 자리는 꾸러미 FU3-FIX-D가 main `899fadf5`의 코드로 맞췄고, 이때도 개수는 다시 세지 않았다. 세 번째 블랙박스 검토 뒤의 고침(BB3-FIX-OP `9b07295a`부터 BB3-FIX-REST `6756685e`까지)이 바꾼 자리(`hbs_rpc`의 `said.rs`, `hbs_files`의 `held_path.rs`, `hbs_link`, `hbs_control_mcp`, `hbs_cli`, `hbs_testkit`)는 꾸러미 BB3-FIX-DOC가 main `6756685e`의 코드로 맞췄다. 개수는 다시 세지 않았다. 뒤에 바뀜(꾸러미 CLEAN-1): 크레이트마다의 `src` 행(`src` 아래 `.rs` 파일 수와 줄 수의 합)은 main `b5cd2fa`의 트리로 다시 셌다. 파일 표의 목록과 그 밖의 개수는 앞의 기준 그대로다.

이 파일은 IO 계층 열둘, 창 없는 실행 파일 여섯, 개발 전용 `hbs_testkit`, 그리고 시험과 실행이 읽는 데이터 폴더 넷(`packs/`, `templates/`, `conformance/`, `fixtures/`)이 코드의 어느 파일에 있는지를 적는다. 실행 파일의 여섯째 `hbs_cmd_calc`와 `packs/calc`는 꾸러미 CALC-N2가 더했다(개수는 다시 세지 않았다. 그 크레이트의 행은 그 꾸러미의 트리에서 센 것이다). 도구 계층의 네이티브 gate `hbs_gate`는 계약 꾸러미 E-C가 더했다([ADR 0069](../../adr/0069-native-gate-for-allsigned-pcs.md)). 지켜야 할 것(경로, 계층, DR-1~DR-8, I1~I15)은 [overview.md](../overview.md), 크레이트의 책임은 [설계 11장](../../design/11-modules.md), 계약 목록은 [interfaces.md](../interfaces.md)에 있다. 여기서는 되풀이하지 않고 가리킨다.

| 지도 | 다루는 것 |
|---|---|
| [README.md](README.md) | 지도의 색인 |
| [pure.md](pure.md) | 순수 계층 열 크레이트 |
| io.md | 이 파일 |
| [app.md](app.md) | 모델, UI, 조립 |

프로세스 사이의 흐름(누가 누구를 띄우고 어떤 통로로 말하는지)은 [runtime.md](../runtime.md)에 있다. 이 파일은 그 흐름의 코드가 어느 파일에 있는지를 쓴다. 다른 계층의 크레이트는 이름과 링크로만 부른다.

## 차례

| 계층 | 크레이트 |
|---|---|
| IO | [hbs_rpc](#hbs_rpc), [hbs_wire](#hbs_wire), [hbs_files](#hbs_files), [hbs_run_store](#hbs_run_store), [hbs_machine_store](#hbs_machine_store), [hbs_link](#hbs_link), [hbs_engine_client](#hbs_engine_client), [hbs_adapter](#hbs_adapter), [hbs_transport](#hbs_transport), [hbs_agent](#hbs_agent), [hbs_knowledge_mcp](#hbs_knowledge_mcp), [hbs_control_mcp](#hbs_control_mcp) |
| 실행 파일(창 없음) | [hbs_cli](#hbs_cli), [hbs_simhost](#hbs_simhost), [hbs_driver_std](#hbs_driver_std), [hbs_driver_gdb](#hbs_driver_gdb), [hbs_driver_t32](#hbs_driver_t32), [hbs_cmd_calc](#hbs_cmd_calc) |
| 개발 전용 | [hbs_testkit](#hbs_testkit) |
| 도구 | [hbs_gate](#hbs_gate) |
| 데이터 | [packs/std](#packsstd), [packs/calc](#packscalc), [templates](#templates), [conformance](#conformance), [fixtures](#fixtures) |

## 공통 사항

### 이 계층이 지키는 것

- **gpui가 없다.** `tools/policy/layers.json`의 `layers`에서 `io`, `exe`, `dev`는 모두 `"gpui": "none"`이다. 화면은 모델 계층이 이 계층을 불러서 얻는다.
- **비동기 런타임이 없다.** 기다림은 스레드와 `futures`의 future다. 실행기를 도는 것은 호출자다(`hbs_rpc`, `hbs_engine_client`, `hbs_agent`의 머리 주석). tokio는 금지다(`AGENTS.md` 4절).
- **한 번만 보낸다(I7).** 요청을 다시 보내는 길을 두지 않는다. 답을 못 받은 호출은 "알 수 없음"으로 끝나고 엔진이 읽어서 확인한다.
- **EOF는 강제 종료가 아니다(I8).** 엔진은 `Cooperative`, 어댑터와 시뮬레이터는 `SafeOnEof`로 띄운다(`hbs_rpc`의 `Termination`). stdin이 닫힌 어댑터는 저장된 안전 계획을 실행한다(`hbs_adapter`, `hbs_simhost`).
- **설정, 환경 변수, 대신 세우는 길이 없다.** 자리는 실행 파일 곁(`hbs_cli`의 `Install`)이거나 Windows known-folder 호출(`hbs_files`의 `app_places`)이다. 실패는 원인이 보이는 오류다(`AGENTS.md` 4절, [quality-rules.md](../quality-rules.md) 2장). 기준 트리의 이 열여덟 크레이트에서 `env::var`를 쓰는 곳은 시험(`hbs_rpc`의 `src/mcp/tests.rs`, `hbs_testkit`의 `hbs-peer.exe` 시험 탐침)뿐이다. 자식에게 주는 환경은 `hbs_rpc`의 `Environment`가 명시한다.
- **상한은 코드 상수다.** 크레이트마다 "주의" 칸에 이름을 적었다. 바꾸는 것은 계약 변경이다.

### 프로세스와 장비 통신이 허락된 곳 (DR-3)

규칙은 [overview.md](../overview.md)의 DR-3, 검사 방법은 [tools/README.md](../../../tools/README.md)의 "Forbidden APIs, process spawning and device communication"이다.

| 하는 일 | 허락된 크레이트 | gate가 보는 규칙 |
|---|---|---|
| 프로세스 띄우기 | `hbs_rpc`(`LaunchSpec`, `run`, `connect`, `connect_device`), `hbs_testkit`(감독기) | `layers.json`의 `api` 규칙 `spawn`(`sets.spawn`이 예외), 뿌리 `clippy.toml`의 `# BEGIN spawn-ban` 블록. 예외 크레이트는 그 블록이 없는 자기 사본 `clippy.toml`을 갖는다 |
| 외부 함수 선언(extern 블록, `#[link]`) | `hbs_rpc`, `hbs_testkit`, `hbs_transport` | `api` 규칙 `ffi` |
| 장비 통신(`std::net`, 시리얼, HID, DLL 적재) | `hbs_transport`. `hbs_testkit`은 127.0.0.1 루프백 상대만 | `api` 규칙 `device` |
| `hbs_transport`를 링크하기 | `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32` | `reach` 규칙(`onlyFrom: @drivers`) |
| 남이 띄운 프로세스 끝내기(`hbs_rpc::end_recorded`) | `hbs_cli`의 다음 시작만. 그 "시작"은 엔진 프로세스가 뜰 때가 아니라 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 지나는 `src/bench/mod.rs`의 `before_lock`이다(`src/machine.rs`의 `OrphanRecovery::at_start`, [ADR 0047](../../adr/0047-containment-and-orphan-check-at-bench-binding.md)) | `api` 규칙 `end-recorded-cli-only` |
| 창을 앞으로 가져오기, 입력 합성 | 없음 | `api` 규칙 `no-window-control`. `hbs_cli`의 `Win32_UI_WindowsAndMessaging`은 전원 알림용이다 |

`hbs_knowledge_mcp`과 `hbs_control_mcp`은 띄우는 API를 쓰지 않는다(`api` 규칙 `knowledge`, `control-mcp`). 두 서버는 `hbs_rpc`의 서버 루프(`serve_stdio`)를 쓰지 않는다. 자기 줄 고리에서 `hbs_rpc`의 메시지 읽기(`Message`, 조작 서버는 `object_fields`도)와 줄 한도 `MAX_LINE_BYTES`만 쓴다.

### 전송 필드 이름의 자리 (DR-5)

- 장비 프로토콜, 제어 프로토콜, 기록 줄, 지식 스냅샷, ACP, AI 조작 통로의 멤버 이름은 [hbs_wire](#hbs_wire)에만 있다.
- gate의 `scans` 단계가 `hbs_wire` 밖의 모든 `.rs` 파일에서 문자열 글자를 훑는다. 목록은 `tools/policy/wire-fields.txt`(흔한 낱말이 아닌 이름)와 `tools/policy/wire-keys.txt`(JSON 키로 쓴 이름만)이다. 목록의 내용은 그 파일에 있고 여기에 옮기지 않는다. 규칙은 [tools/README.md](../../../tools/README.md)의 "Scans"다.
- `wire-keys.txt`는 `except hbs_rpc` 한 줄로 `hbs_rpc`를 뺀다. JSON-RPC 봉투와 MCP 필드(`id`, `code`, `message` 같은 것)는 `hbs_rpc`의 어휘다.
- 기준 대화록과 기록은 명세에서 손으로 쓴 데이터 파일이다(`fixtures/`). 데이터 파일은 훑지 않는다. `hbs_testkit`의 재생 상대는 코덱 없이 원문 줄로 답하고, `reach` 규칙이 `hbs_testkit` → `hbs_wire`를 막는다.
- 새 멤버 이름을 더하는 일은 계약 꾸러미의 일이다. 두 목록(`tools/` 아래, 보호 경로)은 그 꾸러미가 범위 파일의 `protected` 줄로 채우고([lead.md](../../process/lead.md) 4절), 주도 세션이 병합 몫의 직접 커밋으로 조정하기도 한다.

### 의존 그림

열여덟 크레이트 사이의 일반 의존(`Cargo.toml`의 `[dependencies]`)이다. 순수 크레이트로 가는 간선은 그리지 않았다(크레이트마다 "의존" 칸에 있다). `hbs_testkit`은 아무 크레이트에도 의존하지 않고, dev 의존으로만 쓰인다.

```mermaid
flowchart LR
  subgraph EXE[실행 파일]
    cli["hbs_cli (hbs.exe)"]
    simhost["hbs_simhost (hbs-sim.exe)"]
    dstd["hbs_driver_std"]
    dgdb["hbs_driver_gdb"]
    dt32["hbs_driver_t32"]
    calc["hbs_cmd_calc (hbs-cmd-calc.exe)"]
  end
  subgraph IO[IO]
    rpc[hbs_rpc]
    wire[hbs_wire]
    files[hbs_files]
    runstore[hbs_run_store]
    mstore[hbs_machine_store]
    link[hbs_link]
    eclient[hbs_engine_client]
    adapter[hbs_adapter]
    transport[hbs_transport]
    agent[hbs_agent]
    kmcp[hbs_knowledge_mcp]
    cmcp[hbs_control_mcp]
  end
  testkit["hbs_testkit (dev 의존으로만)"]
  cli --> rpc
  cli --> wire
  cli --> files
  cli --> runstore
  cli --> mstore
  cli --> link
  simhost --> rpc
  simhost --> wire
  simhost --> files
  dstd --> adapter
  dstd --> transport
  dstd --> wire
  dstd --> files
  dgdb --> adapter
  dgdb --> transport
  dgdb --> wire
  dgdb --> files
  dt32 --> adapter
  dt32 --> transport
  dt32 --> wire
  dt32 --> files
  calc --> rpc
  calc --> wire
  runstore --> wire
  runstore --> files
  mstore --> files
  link --> rpc
  link --> wire
  eclient --> rpc
  eclient --> wire
  adapter --> rpc
  adapter --> wire
  agent --> rpc
  agent --> wire
  kmcp --> rpc
  kmcp --> wire
  kmcp --> files
  cmcp --> rpc
  cmcp --> wire
```

이 계층 밖에서 이 계층을 쓰는 것: 모델 크레이트 `hbs_workspace`(`hbs_wire`, `hbs_files`, `hbs_machine_store`), `hbs_station`(`hbs_engine_client`), `hbs_runs`(`hbs_engine_client`, `hbs_run_store`), `hbs_assist`(`hbs_wire`, `hbs_files`, `hbs_agent`, `hbs_control_mcp`). 절은 [app.md](app.md#hbs_workspace)에 있다.

### 한눈 표

| 크레이트 | 계층 | 실행 파일 | `src` 파일 / 줄 | `tests` 파일 / 줄 | 계약 문서 |
|---|---|---|---|---|---|
| `hbs_rpc` | IO | 없음 | 21 / 6116 | 13 / 5076 | [hbs_rpc.md](../../interfaces/hbs_rpc.md) |
| `hbs_wire` | IO | 없음 | 54 / 17738 | 65 / 24865 | [hbs_wire.md](../../interfaces/hbs_wire.md) |
| `hbs_files` | IO | 없음 | 28 / 7377 | 45 / 11268 | [hbs_files.md](../../interfaces/hbs_files.md) |
| `hbs_run_store` | IO | 없음 | 9 / 1710 | 14 / 3351 | [hbs_run_store.md](../../interfaces/hbs_run_store.md) |
| `hbs_machine_store` | IO | 없음 | 8 / 1958 | 6 / 1642 | [hbs_machine_store.md](../../interfaces/hbs_machine_store.md) |
| `hbs_link` | IO | 없음 | 33 / 10769 | 10 / 2176 | [hbs_link.md](../../interfaces/hbs_link.md), [conformance.md](../../interfaces/conformance.md) |
| `hbs_engine_client` | IO | 없음 | 7 / 1573 | 11 / 2647 | [hbs_engine_client.md](../../interfaces/hbs_engine_client.md) |
| `hbs_adapter` | IO | `hbs-adapter-rig.exe`(시험 전용) | 19 / 4157 | 6 / 1465 | [hbs_adapter.md](../../interfaces/hbs_adapter.md) |
| `hbs_transport` | IO | 없음 | 14 / 3239 | 5 / 867 | [hbs_transport.md](../../interfaces/hbs_transport.md) |
| `hbs_agent` | IO | 없음 | 19 / 5916 | 4 / 812 | [hbs_agent.md](../../interfaces/hbs_agent.md) |
| `hbs_knowledge_mcp` | IO | `hbs_knowledge_mcp.exe` | 5 / 453 | 6 / 593 | [hbs_knowledge_mcp.md](../../interfaces/hbs_knowledge_mcp.md) |
| `hbs_control_mcp` | IO | `hbs_control_mcp.exe` | 10 / 2453 | 4 / 2300 | [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md) |
| `hbs_cli` | 실행 파일 | `hbs.exe` | 71 / 38340 | 107 / 34907 | [hbs_cli.md](../../interfaces/hbs_cli.md) |
| `hbs_simhost` | 실행 파일 | `hbs-sim.exe`, `hbs-sim-faults.exe`(시험 전용) | 13 / 3440 | 16 / 6809 | [hbs_sim.md](../../interfaces/hbs_sim.md) 17~31절 |
| `hbs_driver_std` | 실행 파일 | `hbs-driver-std.exe` | 12 / 4058 | 9 / 2493 | [hbs_driver_std.md](../../interfaces/hbs_driver_std.md) |
| `hbs_driver_gdb` | 실행 파일 | `hbs-driver-gdb.exe` | 5 / 1848 | 2 / 608 | [hbs_driver_gdb.md](../../interfaces/hbs_driver_gdb.md) |
| `hbs_driver_t32` | 실행 파일 | `hbs-driver-t32.exe` | 5 / 1050 | 2 / 614 | [hbs_driver_t32.md](../../interfaces/hbs_driver_t32.md) |
| `hbs_cmd_calc` | 실행 파일 | `hbs-cmd-calc.exe`(제품 팩 `calc`의 프로그램) | 5 / 1635 | 2 / 132 | [hbs_catalog.md](../../interfaces/hbs_catalog.md#계산-코드-명령-팩-calc-계약-변경-p2-c-adr-0059) 「계산 코드 명령 팩 `calc`」 |
| `hbs_testkit` | 개발 전용 | `hbs-peer.exe`(시험 전용), cdylib `hbs_testkit.dll` | 15 / 4110 | 11 / 2006 | [hbs_testkit.md](../../interfaces/hbs_testkit.md) |

`tests` 칸은 `tests/` 아래 `.rs` 파일만 센다(데이터 파일 제외). 실행 파일의 이름은 `Cargo.toml`의 `[[bin]]`이고, 없으면 `src/main.rs`의 기본 이름(패키지 이름)이다.

### 시험을 돌리는 법 (모든 절에 공통)

- 한 크레이트: `.\tools\cargo.ps1 test -p <크레이트> --all-features`. fixture 모듈이 `fixtures` 기능 뒤에 있어서 `--all-features`가 필요하다([fixtures/README.md](../../../fixtures/README.md)의 "Rust fixture").
- 다른 패키지의 실행 파일을 띄우는 시험은 그 실행 파일이 먼저 지어져 있어야 한다. 목록은 `layers.json`의 `testBins.map`이다. 핵심 gate가 그것을 먼저 짓는다: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope <scope.txt>`. 손으로 돌릴 때는 `.\tools\cargo.ps1 build -p <패키지> --bins --all-features`를 먼저 한다.
- 프로세스를 띄우는 시험은 모두 `hbs_testkit::supervise` 아래에서 돈다(TS-11). 판정을 제품의 기한이 정하는 사례는 `hbs_testkit::supervise_alone`으로 같은 시험 프로세스의 다른 감독된 사례가 돌지 않는 동안 돈다(꾸러미 FU3-CONF, main `baf777ae`). 시험이 쓰는 폴더는 `target\testkit\` 아래의 `scratch_dir`다.
- 크레이트마다 통합 시험 대상은 `tests/` 바로 아래의 `.rs` 파일 하나다(`layers.json`의 `integrationTests`. 예외는 없다: 마지막 예외였던 `hbs_rpc`의 셋을 꾸러미 FU-TOOL이 `tests/hbs_rpc.rs` 하나로 모았다, main `e7fef78`). 시험 모듈은 그 파일이 선언하는 하위 폴더에 있다.

## hbs_rpc

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_rpc` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 10, 20, 29a, 31과 단위 33a: [hbs_rpc.md](../../interfaces/hbs_rpc.md) |
| 책임(설계 11장) | 자식 프로세스 규칙, 줄 단위 JSON-RPC, MCP 연결, 서버 루프, 기한 있는 대기, 한도 있는 회수, 우선순위 칸, `SafeOnEof` |
| `src` | 22 파일, 6416줄 |

**의존.** `hbs_*` 없음. 외부: `serde`, `serde_json`, `futures`, `windows`(Job 객체, 스레드, 보안). dev: `hbs_testkit`, `futures`(실행기). 쓰는 쪽: `hbs_adapter`, `hbs_agent`, `hbs_cli`, `hbs_control_mcp`, `hbs_engine_client`, `hbs_knowledge_mcp`, `hbs_link`, `hbs_simhost`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 표면의 재수출과 고정 한도 | `MAX_LINE_BYTES`, `EVENT_CAPACITY`, `MAX_PENDING_REQUESTS`, `FLOW_SEND_SLOTS`, `KICK_SEND_SLOTS`, `MAX_CAPTURE_BYTES` |
| `process.rs` | 띄우기 명세와 끝까지 한 번 돌리기 | `LaunchSpec`, `Termination`(`Cooperative`, `OwnedTree`, `SafeOnEof`), `Environment`, `run`, `Output` |
| `rpc.rs` | 띄운 자식과의 줄 단위 JSON-RPC 연결: 요청, 알림, 답, 받은 사건, 끝 | `connect`, `Connection`, `Events`, `Event`, `EndReason`, `PendingResponse`, `Receipt` |
| `device.rs` | 계약 20의 장비용 추가: 보내는 칸, 받는 분류, 어댑터·시뮬레이터 띄우기 | `Lane`, `Intake`, `DevicePolicy`, `connect_device`, `connect_device_capturing_stderr`, `Reaped` |
| `server.rs` | 받는 쪽: 자기 stdin과 stdout으로 부모에 답하고 알린다 | `serve_stdio`, `Server` |
| `protocol.rs` | JSON-RPC 2.0 메시지 한 줄의 해석과 짓기 | `Message`, `MessageKind`, `Id`, `Outcome` |
| `framing.rs` | 한도 있는 줄 읽기(LF와 CRLF가 같은 줄) | 내부 함수 `line` |
| `queue.rs` | 받은 사건의 큐: 분류별 여유 칸, 버린 수, stderr 손실 | 내부 `channel`, `Sender`, `Receiver` |
| `deadline.rs` | 호출한 스레드에서 기한까지 future 기다리기 | `wait_until`, `Elapsed` |
| `termination.rs` | 연결의 끝을 기다리는 future | `TerminationSignal` |
| `stamp.rs` | 프로세스 신원과 기록된 프로세스 끝내기 | `ProcessStamp`, `own_stamp`, `end_recorded`, `recorded_life` |
| `containment.rs` | 이 프로세스가 든 Job의 관찰 | `Containment`, `containment` |
| `json.rs` | 얕은 객체 읽기(겹친 키 거부) | `object_fields`, `ObjectError` |
| `error.rs` | 오류 값 | `Error`, `ErrorKind` |
| `said.rs` | 이 크레이트의 값을 사람이 읽는 글로 짓는 한 곳(꾸러미 FU3-ENG, main `5c76336`): 오류(`<동작> · <세부>`, 경로와 받은 줄의 발췌. UTF-8이 아닌 발췌는 ` · ` 뒤의 16진이다: 검토 BB3-FN의 F9, 꾸러미 BB3-FIX-FN. 앞에는 16진 앞에 구분자가 없었다. 시험 `said::tests::the_values_of_the_transport_are_said_in_words`), 끝 사유(`Standard input closed` / `표준 입력이 닫힘` 들), 응답 없음, 회수, 버린 표준 오류 바이트와 메시지. 두 언어의 짝을 부르는 쪽의 고르개(`Labels`)로 고르고, 이 크레이트는 언어를 고르지 않는다. `Debug` 꼴이 없다. 엔진(`hbs_cli` 콘솔), 앱(`hbs_engine_client`, `hbs_assist`), 적합성(`hbs_link`)이 같은 낱말을 쓴다. `Error::said_with_paths`는 `said`와 같은 글에 오류의 경로(띄우기 검사의 프로그램이나 작업 폴더)를 부르는 쪽의 `show`가 고른 이름으로 싣는다: AI 조작의 글이 그 경로를 자리로 말한다(계약 59의 7절, 꾸러미 FU3-FIX-A 2회차, main `899fadf5`. 시험 `process.rs`의 `a_missing_working_folder_is_the_path_of_its_refusal`). 단위 시험이 있다 | `Labels`, `Error::said`, `Error::said_with_paths`, `EndReason::said`, `RequestError::said`, `Reaped::said`, `StderrLoss::said`, `DropCount::said`, `Event::said` |
| `task.rs` | 이름 붙은 스레드에서 일 하나를 돌리고 결과를 future로 받기 | 내부 `background` |
| `platform.rs`, `windows.rs`, `windows/identity.rs` | 플랫폼 몫: Windows의 Job, 띄우기, 핸들로만 하는 신원 관찰(프로세스 이름 검색 없음). Windows 밖은 지원 안 함 오류 | 내부 |
| `mcp/mod.rs`, `mcp/wire.rs`, `mcp/tests.rs` | stdio MCP 클라이언트(초기화, `tools/list`, `tools/call`)와 개정별 MCP 전송 규칙, 단위 시험 | `McpClient`, `McpEvents`, `MAX_TOOLS`, `MAX_TOOL_PAGES` |

**입구.** 띄우는 쪽은 `LaunchSpec`을 지어 `connect`(엔진, 에이전트) 또는 `connect_device`(어댑터, 시뮬레이터)를 부르고, `Connection`으로 쓰고 `Events`로 받는다. 받는 쪽 실행 파일은 `serve_stdio`로 `Server`를 얻는다. 기다림은 `wait_until`이다. MCP 서버를 쓰는 쪽은 `McpClient`다.

**주의.**

- `sets.spawn`에 들어 `api` 규칙 `spawn`과 `ffi`의 예외다. 그래서 `crates/hbs_rpc/clippy.toml`은 spawn-ban 블록이 없는 사본이고 gate가 그 차이를 본다.
- `end_recorded`를 부를 수 있는 곳은 `hbs_cli`뿐이다(`end-recorded-cli-only`). `Cooperative`로 띄운 엔진은 어느 길로도 강제 종료하지 않는다(I8).
- 한 번만 보낸다(I7). 재시도, 시간 초과 뒤의 다시 보내기가 없다. 받는 큐가 차면 분류(`Intake`)대로 버리고 그 수를 센다(`DropCount`).
- 스레드는 `rpc.rs`(연결의 읽기와 쓰기)와 `task.rs`가 만든다. 실행기와 타이머는 없다.
- 시험 대상은 `tests/hbs_rpc.rs` 하나이고 모듈 `contract`, `mcp`, `support`, `transport`를 묶는다(꾸러미 FU-TOOL, main `e7fef78`. 그 전에는 `tests/contract.rs`, `tests/mcp.rs`, `tests/transport.rs` 셋이고 `integrationTests.exempt`의 피벗 전 예외였다). 시험의 몸은 그대로이고 바뀐 것은 모듈 경로와 시험의 전체 이름이다: 상대를 띄우는 이름은 `support::peer::entry`와 `mcp::peer::entry`다.
- 계약 10의 보장은 [interfaces.md](../interfaces.md)의 4.10절이다. 고정 한도는 [hbs_rpc.md](../../interfaces/hbs_rpc.md)의 "고정 한도 (ST-3)" 절들이다.

**시험.** 대상 `tests/hbs_rpc.rs`와 `contract`(`tests/contract/mod.rs`, 공개 표면), `transport`(`tests/transport/mod.rs`와 `device`, `reserve`, `safe_eof`, `served`, `termination`: 실제 상대 프로세스로 계약 20, 29a, 31), `mcp`(`tests/mcp/mod.rs`와 MCP 상대 `tests/mcp/peer.rs`: MCP 클라이언트), `support`(`mcp`와 `transport`가 함께 쓰는 시험 전용 상대 `peer.rs`, 감독기 이음 `kit.rs`). `tests/eof_observation/`은 `src/rpc.rs`가 `#[path]`로 넣는 단위 시험이다. 시험 수는 70(= 9 + 14 + 47)으로 모으기 전과 같다(꾸러미 FU-TOOL, main `e7fef78`). fixture 폴더는 쓰지 않는다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_rpc --all-features`, 그리고 쓰는 쪽(`hbs_link`, `hbs_adapter`, `hbs_engine_client`, `hbs_cli`, `hbs_simhost`, `hbs_agent`, `hbs_knowledge_mcp`, `hbs_control_mcp`).

## hbs_wire

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_wire` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 18(묶음 A), 29b·29c(묶음 B, 기록 저장 몫), 33b·33c(묶음 C, 엔진 제어), 39(묶음 D), 41(지식 스냅샷), 53(기록 몫), 59(조작 통로): [hbs_wire.md](../../interfaces/hbs_wire.md). 지식은 [hbs_knowledge_mcp.md](../../interfaces/hbs_knowledge_mcp.md), 조작은 [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md) |
| 책임(설계 11장) | 장비 프로토콜, 제어 프로토콜, 기록 줄, 지식 스냅샷의 타입 있는 모양. 전송 필드 이름은 여기에만 있다 |
| `src` | 56 파일, 18409줄 |

**의존.** 순수: [hbs_text](pure.md#hbs_text), [hbs_schema](pure.md#hbs_schema), [hbs_script](pure.md#hbs_script), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench), [hbs_plan](pure.md#hbs_plan), [hbs_record](pure.md#hbs_record). 외부: `serde`, `serde_json`. `hbs_rpc`와 `hbs_engine`에 의존하지 않는다: 호스트가 원시 JSON을 `hbs_rpc`에, 타입 있는 값을 엔진에 건넨다(`lib.rs` 머리). 쓰는 쪽: `hbs_adapter`, `hbs_agent`, `hbs_cli`, `hbs_control_mcp`, `hbs_driver_gdb`, `hbs_driver_std`, `hbs_driver_t32`, `hbs_engine_client`, `hbs_knowledge_mcp`, `hbs_link`, `hbs_run_store`, `hbs_simhost`, 모델의 `hbs_assist`, `hbs_workspace`(dev로 `hbs_runs`).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 모듈 일곱(`acp`, `command`, `control`, `device`, `knowledge`, `operate`, `record`)과 재수출 | `Known`, `PROTOCOL`, `RawJson`, `Received`, `WireError` |
| `common.rs` | 모든 묶음과 기록 줄이 함께 쓰는 것: 프로토콜 판, 모르는 철자, 받은 모르는 멤버, 불투명 JSON, 코덱 오류. 코덱 오류의 두 언어 글 `WireError::message_in`(`Display`는 영어 바이트 그대로, 꾸러미 FU-LANG, main `80c44b1`) | 위와 같다 |
| `json.rs` | 이 크레이트만의 JSON 읽기와 쓰기: 받은 순서와 원문 보존, 어느 깊이든 겹친 키 거부, 부동소수로 바꾸지 않음 | 내부 |
| `value.rs` | 값 하나의 철자(멤버 `as`). 기록 줄, 묶음 A의 `values`와 `args`, 묶음 B의 `data`가 함께 쓴다 | 내부 |
| `time.rs` | 시각 멤버(양 끝이 아는 구간, 앞 끝이 `null`일 수 있는 간격) | 내부 |
| `ratings.rs` | 끝점의 불투명 멤버 `ratings`의 내용 | 내부 |
| `mask.rs` | 기준 파일과 견줄 때의 가림 둘 | 내부 |
| `device.rs`, `device/bundle_c.rs`, `device/settings.rs` | 장비 프로토콜 묶음 A, B, C의 메서드와 몸, 선언한 타입에 대는 값 변환(호스트 쪽과 시뮬레이터 쪽), 장비 대화록의 가림, 기술 파일 설정 사전 | `Method`, `Body`, `Initialize`, `DeviceOpen`, `Invoke`, `value_to_wire`, `value_from_wire`, `arg_from_wire`, `event_from_wire`, `mask_transcript_line`, `Cancel`, `Kick`, `Health`, `settings_from_wire` |
| `discovery.rs` | 장비를 열지 않는 후보 조회의 몸 | `DiscoveryQuery`, `DiscoveryResult`, `CANDIDATES_MAX` |
| `session.rs` | 묶음 E의 몸(계약 변경 P3-C2, ADR 0061): 세션의 시작·바꿈·읽기·멈춤과 사건의 모양과 철자. 부호화와 복호는 아직 없다(꾸러미 P3-N3) | `SessionStart`, `METHODS` |
| `secret.rs` | 비밀 값과 민감한 값의 가림(계약 변경 P3-C2, ADR 0062): 표지의 글과 가림의 골격. `redact`는 `NotInThisStage`다(꾸러미 P3-N4가 채운다) | `secret_marker_text`, `redact`, `REDACT_MIN_BYTES` |
| `control.rs`, `control/shapes.rs`, `control/bench.rs`, `control/debug.rs`, `control/monitor.rs`, `control/packs.rs`, `control/permits.rs`, `control/person.rs` | 엔진 제어 프로토콜(계약 33c와 넓힘)의 몸: 시작, 멈춤, 심장박동, 진행, 벤치 세션, 디버그, 수동 조작과 모니터, 팩 관리(템플릿 두기와 적합성 시험까지), 무인 실행 허가의 목록과 거두기(`permit.manage`, 꾸러미 UXR-W3I), 사람의 줄. 제어 대화록의 가림 | `CONTROL_PROTOCOL`, `Start`, `StartReply`, `Heartbeat`, `Progress`, `BenchConnection`, `BenchRecovery`, `DebugStart`, `ManualRequest`, `MonitorUpdate`, `PackReport`, `PersonAsked`, `MASKED_TRANSCRIPT_FIELDS`, `mask_transcript_line` |
| `command.rs` | 묶음 D(코드 명령, 계약 39)의 메서드와 몸. 계약 변경 P2-C가 계산 출력의 타입(시각 없음)과 계산 명령의 콜백 거부 철자를 더했고, 꾸러미 CALC-N1이 `Finished`의 계산 출력과 `detail`, 그 코덱(`bodies/command.rs`), 계산 출력을 타입에 대는 `device::computed_from_wire`를 더했다 | `Method`, `Run`, `Invoke`, `Finished`, `ComputedValue`, `CommandOutput`, `CALLBACK_REFUSED_COMPUTED` |
| `bodies.rs`와 `bodies/` 아래 열하나(`bench_control.rs`, `bench_control/evidence.rs`, `bundle_c.rs`, `command.rs`, `control.rs`, `debug_control.rs`, `discovery.rs`, `monitor_control.rs`, `packs.rs`, `permits.rs`, `person_control.rs`) | 위 몸들의 코덱: 계약 표의 차례로 쓰고, 이 판이 모르는 멤버를 경로로 보고하며 읽는다 | 내부 trait `Shape` |
| `record.rs` | 기록 줄(`run.jsonl`) 한 줄의 부호화와 복호, 기록의 단위 표, 머리 가림 | `encode_line`, `decode_line`, `unit_table`, `mask_header`, `MASKED_HEADER_FIELDS` |
| `line_read.rs`, `line_read/stage_three.rs`, `line_read/started_by.rs` | 기록 줄 읽기(멤버 차례 자유, 모르는 멤버는 경로로 보고). 판 5의 계산 값의 근원(`from`, `computed_from`)은 `computed_inputs`(꾸러미 CALC-N1). 판 6의 `slot` 줄과 `ordinal`·`read_late`(꾸러미 SLOT-N2) | 내부 |
| `line_write.rs`, `line_write/stage_three.rs`, `line_write/started_by.rs` | 기록 줄 쓰기(`k`, `n`, 그 종류의 멤버, 마지막 `source`). 판 5의 계산 값의 근원은 `origin` 바로 뒤(꾸러미 CALC-N1). 판 6의 `slot` 줄, `ordinal`은 `mode` 뒤, `read_late`는 `gap` 뒤(꾸러미 SLOT-N2) | 내부 |
| `knowledge.rs`, `knowledge/calculation.rs`, `knowledge/mcp.rs`, `knowledge/project.rs`, `knowledge/static_input.rs`, `knowledge/static_input/callable.rs`, `knowledge/static_input/device.rs`, `knowledge/static_input/profile.rs` | 대화 하나의 읽기 전용 지식 스냅샷 v2(계약 41), 공개 선언만 옮기는 투영, 정적 결합 입력, 지식 서버의 MCP 몸 | `Snapshot`, `SNAPSHOT_ARG`, `VERSION`, `SNAPSHOT_BYTES`, `project`, `StaticInput`, `bindings` |
| `acp.rs`, `acp/config.rs`, `acp/names.rs` | Studio가 쓰는 ACP v1 메시지 몸(계약 42), 세션 설정, 이름 상수 | `initialize`, `prompt`, `StopReason`, `ConfigOption` |
| `operate.rs`, `operate/arguments.rs`, `operate/channel.rs`, `operate/facts.rs`, `operate/fact_page.rs`(큰 단독 항목), `operate/test_list.rs`(목록의 줄 한도), `operate/mcp.rs`, `operate/ticket.rs` | AI 조작 통로(계약 59): 대화의 티켓 파일, 파이프의 줄 JSON-RPC 메시지 양쪽, 동작 표 서른다섯, 동작마다의 인자, 수행한 동작의 사실, 조작 서버의 MCP 몸 | `OPERATIONS`, `TOOL_COUNT`, `Grade`, `Operation`, `TICKET_ARG`, `PIPE_PREFIX`, `CHANNEL_LINE_BYTES`, `MCP_LINE_BYTES`, `decode_channel_line`, `encode_request`, `encode_outcome` |

**입구.** 장비 쪽은 `device::Body`를 구현한 몸 타입과 `device::value_to_wire`, `device::value_from_wire`. 제어 쪽은 `control`의 몸 타입. 기록은 `record::encode_line`, `record::decode_line`, `record::unit_table`. 기준 파일과 견주는 시험은 `record::mask_header`, `device::mask_transcript_line`, `control::mask_transcript_line`. 지식은 `knowledge::Snapshot`, 조작은 `operate`의 동작 표와 `decode_channel_line`, `encode_request`.

**주의.**

- gate의 전송 필드 훑기가 이 크레이트만 보지 않는다. 다른 크레이트에 멤버 이름을 문자열로 쓰면 `scans` 단계가 거절한다. 새 이름은 계약 꾸러미가 더하고 목록은 주도 세션이 고친다.
- 묶음 A, B, C, D는 동결이다([hbs_wire.md](../../interfaces/hbs_wire.md) 14절, 33절). 기존 메시지의 바이트를 바꾸는 것은 계약 변경 꾸러미뿐이다. 넓힘은 "자라는 규칙"(새 선택 멤버, 판 필드 그대로)으로만 한다([interfaces.md](../interfaces.md) 5장). `tests/pin/`이 판, 메서드 이름, 닫힌 철자 표, 오류 코드, 가림 목록을 손 글자와 견준다.
- 가림 목록은 셋이다: `record::MASKED_HEADER_FIELDS`, `device::MASKED_TRANSCRIPT_FIELDS`, `control::MASKED_TRANSCRIPT_FIELDS`. 다른 필드를 가려야 하는 시험은 계약 요청이다([fixtures/README.md](../../../fixtures/README.md) 규칙 7).
- 값을 부동소수로 바꾸지 않는다(`json.rs`). 받은 모르는 멤버와 모르는 철자는 버리지 않고 `Received`, `Known`으로 지닌다([hbs_wire.md](../../interfaces/hbs_wire.md) 5절, 정직성 규칙 2).
- 조작 통로의 상한: `CHANNEL_LINE_BYTES`, `MCP_LINE_BYTES`, `MCP_ID_BYTES`, `RECORD_PAGE`, `TEST_PAGE`. 지식: `PAGE_ITEMS`, `SNAPSHOT_BYTES`. 디버그: `BREAKPOINTS_MAX`, `INSPECTION_ENTRIES_MAX`. 모니터: `MONITOR_BATCH_MAX`.
- 스레드와 IO가 없다. 이 크레이트는 바이트와 타입 사이만 옮긴다.

**시험.** 대상 `tests/hbs_wire.rs` 하나와 그 모듈 폴더 서른여덟. 무리:

| 무리 | 폴더 | 보는 것 |
|---|---|---|
| 묶음 A와 1단계 기준 | `transcripts`, `bodies`, `shapes`, `variants`, `reading`, `values`, `records`, `masks`, `lines`, `pin`, `support` | 손 대화록과 기록의 바이트, 몸의 왕복, 읽기 규칙, 값 규칙, 동결 표면 |
| 묶음 B와 2단계 기준 | `bundle_b`, `stage_two_transcripts`, `stage_two_lines`, `received_events`, `widened`, `line_values`, `record_answers`, `reissues`, `generated` | 묶음 B의 몸, 2단계 기준, 다시 낸 `a_<id>`, 고정 씨앗 생성기로 하는 왕복 속성 |
| 묶음 C, 제어, 기록 판 1 넓힘 | `bundle_c`, `codec_c`, `control`, `command`, `stage_three_lines`, `stage_three_record`, `stage_three_transcripts`, `arming_checks` | 묶음 C와 D, 제어 메시지의 손 기준, 계약 53의 줄 |
| 기록 판 2~4 | `end_lines`, `stop_lines`, `cut_lines`, `run_end_lines`, `port_lines`, `path_kinds`, `person_lines`, `started_by` | 판마다 더한 줄과 멤버를 손 바이트와 왕복 |
| 기록 판 6 | `slot_lines` | `fixtures/s13/slot/record6/v6.lines`의 줄마다 왕복, `slot` 줄의 값, 계약이 빼는 꼴의 거부(꾸러미 SLOT-N2) |
| 지식과 조작 | `knowledge`, `operate` | 스냅샷, 조작 통로의 티켓·줄·도구·사실·상한 |

fixture 폴더: `fixtures/s1`, `s2`, `s3`, `s4`, `s5`, `s6`, `s7`, `s9`, `s10`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_wire --all-features`, 그리고 바꾼 묶음의 쓰는 쪽(장비 몸이면 `hbs_link`, `hbs_adapter`, `hbs_simhost`, 드라이버, `hbs_cli`. 제어면 `hbs_engine_client`, `hbs_cli`. 기록이면 `hbs_run_store`, `hbs_cli`. 조작이면 `hbs_control_mcp`, `hbs_agent`).

## hbs_files

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_files` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 16(TOML 트리, 입력 파일, 다이제스트), 23(TOML 스키마 전체의 파일 일), 26(레지스트리 적재), 계약 변경 S3-CS·S3-CX, 35와 40의 파일 몫: [hbs_files.md](../../interfaces/hbs_files.md) |
| 책임(설계 11장) | TOML 코덱(범위 포함), 팩 발견, 다이제스트, 이미지 구간 판독기 |
| `src` | 33 파일, 10590줄 |

**의존.** 순수: [hbs_text](pure.md#hbs_text), [hbs_schema](pure.md#hbs_schema), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench), [hbs_plan](pure.md#hbs_plan). 외부: `toml_edit`(해석만), `sha2`, `windows`(known-folder, 파일 시스템). dev: 순수 크레이트의 fixture, `hbs_testkit`, `proptest`. 쓰는 쪽: `hbs_cli`, `hbs_simhost`, `hbs_run_store`, `hbs_machine_store`, `hbs_knowledge_mcp`, 드라이버 셋, 모델의 `hbs_workspace`, `hbs_assist`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 표면의 재수출(뿌리에 모은다) | |
| `codec.rs` | TOML 문서를 범위 있는 트리로. 무엇이 TOML인지는 `toml_edit`가 정하고, 범위는 계약 14의 규칙을 따른다 | `parse_toml`, `TomlError` |
| `patch.rs` | 범위 패치: 편집 하나는 바꾼 바이트 범위 하나이고 그 밖은 그대로다. 뿌리 표 배열의 행(키 파일의 `[[bind]]`·`[[unbind]]`, [hbs_files.md](../../interfaces/hbs_files.md) 42절)을 더하고, 그 줄을 지우고, 그 값을 바꾸는 셋(꾸러미 KEY-N2) | `patch_set_value`, `patch_insert_key`, `patch_remove_key`, `patch_append_table`, `patch_append_row`, `patch_remove_row`, `patch_set_row_value`, `TomlScalar` |
| `input.rs` | 실행 입력 파일의 정확한 바이트와 다이제스트, 경로 규칙, 읽기 오류와 그 두 언어 글. 넘은 한도는 값 `InputError::Limit { path, exceeded }`이고 `운영체제 원문`은 운영체제의 I/O 오류(`Read`)에만 붙는다(꾸러미 FU-LIM, main `2461e1b`) | `read_input`, `InputFile`, `InputError`, `resolve_sibling`, `profile_beside`, `profile_name_of` |
| `limits.rs` | 입력 한도 표 하나(크기는 본문을 읽기 전에, 줄 길이는 UTF-8 확인 뒤에)와 넘은 한도의 값(`InputLimitExceeded`, 글은 `message_in`의 두 언어). `read_limited_file`은 열린 핸들을 `read_limited_exact`와 같은 한도로 읽는다(AI 조작이 고른 파일, 꾸러미 BB2-FIX-FN, main `9965fd4`) | `INPUT_LIMITS`, `InputClass`, `read_input_limited`, `read_limited_exact`, `read_limited_file`, `check_input_limits`, `InputLimitExceeded`, `TEXT_INPUT_BYTES_MAX`, `TEXT_INPUT_LINE_MAX` |
| `digests.rs` | 다이제스트: 파일, 타입 집합, 팩, 레지스트리 내용, 실행 입력(실행 묶음은 줄 `suite`, `suite_scope`가 앞에 선다). 모두 `sha256:`과 소문자 16진수 64자 | `digest`, `registry_digest`, `pack_digest`, `registry_content_digest`, `run_inputs_digest`, `suite_run_inputs_digest` |
| `run_inputs.rs` | 저장된 파일에서 실행 다이제스트의 입력을 계약 50의 차례로 짓기 | `collect_run_inputs`, `RunInputFiles`, `RunInputDigests` |
| `excerpt.rs` | 한 바이트의 발췌: 줄, 열, 그 줄의 글 | `excerpt`, `excerpt_at`, `EXCERPT_WIDTH` |
| `bench_layers.rs` | 벤치의 두 층(계약 변경 P2-C, ADR 0057; 본문 꾸러미 LB-N): 공용 층과 그 곁의 로컬 층의 자리(받은 경로의 글에서 끝만 바꾼다)와 한도 있는 읽기. 없음은 폴더에 그 이름의 항목이 없을 때뿐이고(판정 J131: 항목을 링크를 따라가지 않고 묻고, 없으면 폴더를 나열한다), 대상이 없는 링크를 포함한 그 밖의 실패는 오류다. 부르는 쪽이 본 다이제스트와 있음·없음을 대어 본다 | `bench_layers::read_bench_layers`, `bench_layers::bench_local_beside`, `bench_layers::BenchLayerFiles`, `bench_layers::LocalExpect`, `bench_layers::BenchLayerError` |
| `chain.rs` | `extends`로 잇는 DUT 프로필 사슬을 정확한 바이트로 읽기 | `read_profile_chain`, `ProfileChain`, `PROFILE_CHAIN_MAX` |
| `decode_chain.rs` | 읽은 사슬(잎이 먼저)의 공통 복호 | `decode_profile_chain` |
| `project.rs` | 프로젝트 뿌리(`hbstudio.toml`이 든 가장 가까운 폴더), 프로젝트 팩 자리, 기록 폴더 자리. `relative_in(root, path)`는 `path`가 폴더 `root` 아래이면 그 뒤의 이름들(`path`가 쓴 그대로)이고 아니면 `None`이다: 이름은 대소문자 없이 견주고, `\\?\` 접두어는 그 보통 꼴과 같은 드라이브·공유이며, `..`가 든 경로와 `root` 자신은 `None`이다. 디스크를 보지 않는다. AI 조작의 글이 열린 프로젝트의 자리를 이것으로 말한다(계약 59의 7절 「글의 자리」, 판정 J84, 꾸러미 FU3-FIX-A, main `899fadf5`). 단위 시험이 있다 | `find_project`, `project_pack_place`, `run_folder_place`, `relative_in`, `PROJECT_FILE` |
| `discover.rs` | 제품, 사용자, 프로젝트 자리의 팩을 매니페스트로 찾기. 링크를 따라가지 않는다 | `discover_packs`, `PLACE_PACKS_MAX`, `MANIFEST_BYTES_MAX` |
| `load.rs` | 레지스트리 부분 적재: 발견, 나열된 파일 읽기, 다이제스트, 타입 파일 해석. 선택과 복호는 `hbs_catalog::Registry::build` | `load_registry`, `load_registry_with_drivers`, `load_pack_test`, `read_pack_files` |
| `driver_descriptors.rs` | 기술 파일 하나를 읽고 해석해 순수 복호기와 호스트 타입 검사에 건네기 | `LoadedRegistry`, `LoadedDescriptor`, `ProgramDriver` |
| `product.rs` | 제품 팩 확인: 이 빌드가 싣는 팩의 id, 판, 팩 다이제스트 표 | `PRODUCT_PACK_TABLE`, `product_state` |
| `places.rs` | 앱 자리: `hbstudio\` 폴더 둘(known-folder 호출), 그 안의 사용자 팩 자리, 실행 파일 곁의 제품 팩 자리와 엔진 경로 | `app_places`, `AppPlaces`, `engine_path`, `APP_FOLDER`, `PRODUCT_PACKS`, `USER_PACKS` |
| `image.rs`, `image/symbols.rs` | 이미지가 싣는 구간 읽기(ELF, Intel HEX, 선언한 바이너리)와 ELF 기호 | `image_segments`, `ImageFormat`, `IMAGE_BYTES_MAX`, `elf_object` |
| `import.rs` | test 파일의 import 하나: 경로 규칙과 읽기 | `read_import`, `import_source` |
| `kind.rs` | 파일 이름으로 문서 종류를 고르는 표(내용을 읽지 않는다). 실행 묶음 `.suite.toml`은 SUITE-N2가 더했다 | `kind_of`, `FileKind` |
| `save.rs` | 원자적 저장 하나(`hbs fmt`, 문서, PC 저장소가 함께 쓴다). AI 조작이 고른 파일의 저장 `save_selected`는 고른 핸들을 비교와 교체에 쓰고(꾸러미 BB2-FIX-FN, main `9965fd4`), 기준은 비교하는 것 `SelectedBaseline`(`Unchanged`, `Absent`, `Seen`. `Replace`가 없다)만 받는다. `From`으로 `SaveBaseline`이 된다(꾸러미 FU3-FIX-A, main `899fadf5`). `delete_on_close`(Windows)는 DELETE 권한이 있는 핸들에 닫힐 때 지움을 건다. 단위 시험이 있다 | `prepare_save`, `save_file`, `save_selected`, `SelectedBaseline`, `SaveBaseline`, `delete_on_close`, `SaveTarget`, `SaveFailure` |
| `save_version.rs` | 편집기가 쓰는 불투명 디스크 판 | `SaveVersion` |
| `rename.rs` | 열린 핸들로 하는, 덮어쓰지 않는 이름 바꾸기 | `rename_handle_no_replace` |
| `debugger_layout.rs` | 팩이 적은 디버거 대상의 사실(레지스터, 데이터 구역). 제품 이름에서 아무것도 추론하지 않는다 | `Layout`, `Register`, `DataRegion` |
| `held_path.rs` | AI 조작에서 연 파일의 최종 위치와 부모 핸들을 유지. 열지 못한 까닭은 값 `HeldPathError`(`System`, `NameChanged`, `NoParent`, `NoFileName`, `NotAFolder`)이고 `cause_in`이 두 언어의 까닭을 짓는다: `System`은 운영체제의 글, 나머지는 확인이 찾은 사실의 고정 글이다(판정 J85, 꾸러미 FU3-FIX-A, main `899fadf5`). 비공개 `open_with`는 최종 이름을 묻는 함수를 받아 시험이 그것을 바꿔 끼운다. `holds_a_folder`는 조상의 속성을 본다: 폴더 속성이 있으면 재분석 지점 속성이 함께 있어도 그 핸들을 쥔다. 쥔 조상 핸들은 속성만 읽는 열기라 그 폴더의 이름 바꾸기를 막지 않는다. 확인한 자리에 쓰거나 거부하는 성질은 최종 이름을 다시 묻는 데(`NameChanged`)서 온다(판정 J101, [hbs_files.md](../../interfaces/hbs_files.md)의 「고른 파일」). `lock`은 독 든 잠금을 `PoisonError::into_inner`로 받는다: 핸들을 쥔 채 패닉한 읽는 쪽이 있어도 `reader`는 같은 핸들을 0 바이트에 되감아 주고, 이 크레이트가 지은 영어 글(앞 판의 `file reader interrupted`)이 없다(검토 BB3-FN의 F11, 꾸러미 BB3-FIX-OP). 단위 시험이 있다(`a_folder_that_is_a_reparse_point_is_held_as_a_folder`, `a_name_that_changes_while_it_is_checked_is_said_so`, `a_reader_that_panicked_leaves_the_selection_readable` 들. 첫째의 앞 이름은 「아래 이름을 붙든다」고 말해 판정 J105가 바꿨다) | `HeldPath`, `HeldPath::open`, `HeldPath::reader`, `HeldPathError`, `HeldPathError::cause_in` |
| `executable_pack.rs`, `executable_pack/install.rs`, `executable_pack/install/windows.rs` | 실행 드라이버 팩의 정확한 매니페스트·스크립트·탑재 파일 고정과, 사용자 폴더로의 설치. 같은 판이 이미 있는 거부는 그 폴더를 값으로 낸다(`InstallRefusal::Installed`, 꾸러미 REV-HINT) | `Files`, `Interpreter`, `VendorLibrary`, `install_to`, `InstallRefusal`, `INSTALL_BYTES_MAX` |
| `executable_pack/archive.rs` | 팩 zip(ADR 0060): 고정 핸들로 읽고 기대 SHA-256을 먼저 견주기, 엄격한 zip 읽기(끝 레코드, 이어진 레코드, 로컬과 중앙의 일치, 방식·플래그·이름·종류·크기), 매니페스트로 목록 견주기, `miniz_oxide`의 `inflate::core`로 선언 크기의 버퍼에 풀기와 CRC-32, 남은 준비 폴더 지우기(`sweep`), 준비 폴더에 쓰고 지우기, 거부 글의 이름 꼴(`shown_name`). 압축 해제는 이 파일에만 있다 | `stage`, `archive_digest`, `is_archive`, `shown_name`, `Staged`, `ArchiveError`, `Refusal`, `ARCHIVE_BYTES_MAX`, `ENTRY_BYTES_MAX`, `NAME_SHOWN_MAX` |
| `executable_pack/archive/held.rs` | 준비 폴더의 손잡이(Windows): 만든 폴더를 링크를 따라가지 않고 잡기, 파일을 `create_new`로 쓰고 다시 열어 같은 파일·바이트인지 견주고 잡기, 잡은 폴더가 링크가 되었는지 보기, 만든 것을 정체로 지우기(보안 검토 F1) | `folder`, `file`, `is_link`, `remove` |
| `fixtures/mod.rs`, `fixtures/zip.rs` | 손 fixture(`fixtures` 기능 뒤). `zip.rs`는 시험의 zip 바이트를 레코드와 DEFLATE 비트로 손으로 짓는다(읽는 쪽을 부르지 않는다) | `product_place`, `frozen_product_place`, `example_project`, `demo_project`, `ELF_ECU_A`, `zip::{ZipEntry, zip, central, bomb, manifest}` |

**입구.** TOML은 `parse_toml`과 `patch_*`. 실행 입력은 `read_input`, `collect_run_inputs`, `run_inputs_digest`. 레지스트리는 `load_registry`(제품 팩 상태는 그 안에서 `product_state`). 자리는 `app_places`, `find_project`. 이미지는 `image_segments`. 저장은 `save_file`.

**주의.**

- `api` 규칙 `knowledge-files-digest`가 이 크레이트의 뿌리 항목을 하나하나 적는다. `hbs_knowledge_mcp`는 그중 다이제스트 하나만 쓴다. 뿌리 표면에 항목을 더하면 그 목록(`tools/policy/layers.json`, 보호 경로)도 넓혀야 한다. 고칠 꾸러미는 주도 세션에 요청한다.
- `api` 규칙 `twins-no-descriptor-parsing`이 쌍둥이 쪽(`hbs_sim`, `hbs_simhost`)에서 `hbs_files::LoadedDescriptor`와 `hbs_files::load_registry`를 막는다. 시뮬레이터가 쓰는 적재 길을 바꿀 때 본다.
- 자리는 known-folder 호출 하나에서 온다. 환경 변수를 읽지 않고, 호출이 실패하면 다른 폴더로 대신하지 않는다(`places.rs`). PC 단위 저장의 뿌리는 `%LOCALAPPDATA%\hbstudio\station`이다(`hbs_machine_store::read::product_root`).
- `product.rs`의 `PRODUCT_PACK_TABLE`은 `packs/std`의 팩 다이제스트를 상수로 지닌다. `packs/std`의 한 바이트를 바꾸면 이 상수와 기준 파일이 함께 바뀐다([packs/std](#packsstd)).
- 상한: `PLACE_PACKS_MAX`, `MANIFEST_BYTES_MAX`, `PROFILE_CHAIN_MAX`, `IMAGE_BYTES_MAX`, `EXCERPT_WIDTH`, `INSTALL_MEMBERS_MAX`, `INSTALL_BYTES_MAX`, 그리고 `INPUT_LIMITS` 표.
- 스레드가 없다.

**시험.** 대상 `tests/hbs_files.rs`와 모듈 폴더. 무리: TOML 트리와 범위(`trees`, `rules`, `values`, `refusals`, `robustness`, `locality`, `patches`, `rows`, `excerpts`), 입력과 다이제스트(`input_files`, `input_limits`, `digests`, `pack_digests`, `registry_digests`, `run_inputs`, `fixture_files`, `example_files`, `demo_files`, `model_file`, `std_pack_files`), 발견과 적재(`discovery`, `load_cases`, `registry_load`, `user_place`, `product_check`, `product_place`, `places`, `project_root`, `install`, `descriptors`), 그 밖(`chains`, `shared_decode`, `images`, `imports`, `file_kinds`, `path_rules`, `saves`, `review_profile`, `data_files`, `skeleton`, `surface`, `support`). `locality`가 편집 국소성의 속성 시험이다(행 패치 포함). `rows`는 키 파일 행 패치의 손 바이트 사례다. fixture 폴더: `fixtures/s1`~`s7`, `fixtures/s12/keymap`과 `packs/std`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_files --all-features`, 그리고 `hbs_cli`, `hbs_simhost`, `hbs_run_store`, `hbs_machine_store`, `hbs_knowledge_mcp`, 드라이버, 모델의 `hbs_workspace`.

## hbs_run_store

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_run_store` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 19의 저장 몫, 29c의 첨부, 53의 저장 몫: [hbs_run_store.md](../../interfaces/hbs_run_store.md) |
| 책임(설계 11장) | 프로젝트의 기록 폴더 |
| `src` | 9 파일, 1710줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_record](pure.md#hbs_record). IO: `hbs_wire`, `hbs_files`. 외부: `windows`(파일 시스템). 쓰는 쪽: `hbs_cli`, 모델의 `hbs_runs`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 폴더 꼴(`<out>\inputs\<64 hex>`, `<started_utc>-<run>\run.jsonl`, `attachments\`)과 재수출 | `StoreError`, `RunRecord` |
| `store.rs` | 실행 폴더 만들기(배타), 입력 저장, 기록 줄과 첨부 줄 덧붙이기 | `create_run`, `RunStore`, `store_input`, `append`, `append_attachment` |
| `input.rs` | 입력의 불변 게시: 끝난 임시 파일 → 배타 하드 링크 → 임시 파일 지우기 | 내부 |
| `units.rs` | 기록과 첨부의 줄마다 쓰는 단위 표의 규칙 하나 | 내부 |
| `read.rs` | 모은 기록, 자라는 기록, 첨부를 읽는 줄 판독기 | `read_run`, `read_attachment`, `read_attachment_lines` |
| `stage_three.rs` | 계약 53: 실행 폴더 나열, 검증한 입력 읽기, 자라는 기록의 접기 | `list_run_folders`, `RunEntry`, `fold_run`, `fold_run_to_torn`, `TornLine` |
| `cleanup.rs`, `cleanup/windows.rs` | 사람이 고른 실행 기록의 삭제: 검증한 폴더만, 디렉터리를 고정하고 원자적으로 이름을 바꾼 뒤 지움 | `select_run`, `delete_selected`, `RunSelection` |
| `export_file.rs` | 사람이 고른 내보내기 파일을 원자적 저장 하나로 쓰기(묻지 않은 파일을 덮어쓰지 않음) | `write_export`, `ExportVersion` |

**입구.** 엔진 호스트는 `create_run`, `RunStore::store_input`, `RunStore::append`. 결과 쪽은 `read_run`, `list_run_folders`, `fold_run`. 결과 패널의 삭제와 내보내기는 `select_run`, `delete_selected`, `write_export`.

**주의.**

- 실행 폴더와 입력 파일은 덮어쓰지 않는다. 입력은 다이제스트 이름 아래 한 번만 쓴다(I9: 기록은 실행한 바이트를 품는다).
- 실패한 쓰기 뒤에는 줄을 더 받지 않는다(`tests/append/`).
- 기록 줄의 꼴은 `hbs_wire::record`의 것이다. 이 크레이트는 줄을 짓지 않고 번호, 시각, 쓰기만 한다.
- 스레드가 없다.

**시험.** 대상 `tests/hbs_run_store.rs`와 `folder`, `inputs`, `append`, `read`, `references`(1단계 기준 기록 아홉), `stage_two`, `stage_three`, `attachments`, `cleanup`, `export_file`, `surface`, `support`. fixture 폴더: `fixtures/s1`, `s2`, `s3`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_run_store --all-features`, 그리고 `hbs_cli`, 모델의 `hbs_runs`.

## hbs_machine_store

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_machine_store` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 51: [hbs_machine_store.md](../../interfaces/hbs_machine_store.md) |
| 책임(설계 11장) | PC 단위 저장: 신뢰 기록, 허가, 장비 잠금, 통전 기록부 |
| `src` | 8 파일, 1990줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench). IO: `hbs_files`(저장 하나). 외부: `serde`, `serde_json`. dev: `hbs_testkit`, `proptest`. 쓰는 쪽: `hbs_cli`(쓰기), 모델의 `hbs_workspace`(읽기만).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈 셋(`format`, `read`, `write`)과 `fixtures` | |
| `read.rs` | 앱이 쓸 수 있는 유일한 표면: 저장 뿌리, 신뢰 기록 읽기, 팩 상태 | `StoreRoot`, `product_root`, `TrustReader`, `read_trust`, `pack_states`, `pack_states_in_project` |
| `write.rs` | 호스트 전용 표면: 팩 허용과 철회(한 팩의 모든 허용을 거두는 `disable_pack_everywhere`, 꾸러미 PKX), 적합성 결과, 허가 발급과 읽기와 거두기(`revoke_permit`, 꾸러미 UXR-W3I), 장비 잠금, 버스 열기 의도, 통전 기록 | `MachineStore`, `open_writer`, `enable_pack`, `disable_pack_everywhere`, `record_conformance`, `issue_permit`, `read_permits`, `acquire_device`, `release_device`, `intend_bus_open`, `settle_bus_open`, `survivors` |
| `records.rs` | 저장하는 값(전송 메시지도 프로세스 핸들도 아니다) | `TrustRecord`, `ConformanceResult`, `Permit`, `DeviceKey`, `DeviceLock`, `RecoveryPlan`, `Survivor` |
| `format.rs` | 파일 종류와 판 철자(이 저장소의 JSON 스키마, `hbs_wire` 것이 아니다) | `FileKind`, `FORMAT_REVISION`, `VERSION_MEMBER` |
| `codec.rs` | 엄격한 판 있는 저장 JSON. 모르는 판은 원문 그대로 보존 | 내부 |
| `storage.rs` | 한도 있는 읽기와, 파일마다 직렬화한 읽기-고치기-원자적 저장 거래 하나 | 내부 |
| `fixtures/mod.rs` | 손 값과, 시험 뿌리(`target\` 아래)에 쓰는 도우미 | `trust_record`, `permit`, `write_trust`, `write_permit` |

**입구.** 앱은 `read`만(`product_root`, `TrustReader`). `hbs.exe`는 `write::MachineStore`.

**주의.**

- `api` 규칙 `machine-store-app`이 `hbs_workspace`(시험 포함)에서 `hbs_machine_store::write`와 `hbs_machine_store::format`을 막는다. `read`의 값에는 쓰는 쪽으로 가는 길(`Deref`, 쓰기 trait)이 없어야 한다(`read.rs` 머리). 규칙은 적은 것만 막으므로, `read`에 쓰기 메서드를 더하면 규칙이 못 본다.
- 프로세스, 장비, 네트워크에 닿지 않는다. 파일 거래는 짧은 OS 파일 잠금을 쓰고, 장비 소유(잠금)와는 따로다.
- 시험은 이 PC의 실제 저장소(`%LOCALAPPDATA%\hbstudio\station`)에 쓰지 않는다. 시험 뿌리는 `target\` 아래다(`fixtures/mod.rs` 머리, [hbs_machine_store.md](../../interfaces/hbs_machine_store.md) 2절).

**시험.** 대상 `tests/hbs_machine_store.rs`와 `contract`(계약 51의 값 규칙), `storage`(`concurrency`, `malformed`, `properties`: 손 바이트, 주입한 생존 관찰, `target\` 아래의 실제 파일 거래). fixture 폴더: `fixtures/s3`, `s5`. `layers.json`의 `testBins.map`에 `hbs_testkit`이 있다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_machine_store --all-features`, 그리고 `hbs_cli`, 모델의 `hbs_workspace`.

## hbs_link

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_link` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 32b(어댑터 호스팅), 34c(적합성), 39(코드 명령 연결): [hbs_link.md](../../interfaces/hbs_link.md), [conformance.md](../../interfaces/conformance.md). 응답 대응표는 [hbs_cli.md](../../interfaces/hbs_cli.md) 11절 |
| 책임(설계 11장) | 어댑터 호스팅. `CheckedCall`만 받는다. 적합성 세션(터널로만 연다)과 그 판정 |
| `src` | 34 파일, 12482줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_bench](pure.md#hbs_bench), [hbs_engine](pure.md#hbs_engine), [hbs_record](pure.md#hbs_record). IO: `hbs_rpc`, `hbs_wire`. 외부: `futures`(실행기). 쓰는 쪽: `hbs_cli`뿐이다.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 32b와 34c의 표면, 호출 기한과 로그 상한. 원시 호출이 없음을 `compile_fail` 문서 시험으로 고정 | `CALL_DEADLINE_MS`, `LOG_LINES_MAX` |
| `hosting.rs` | 끝점 호스팅의 값: 허가, 역할, 띄우기 명세, 표(`Ticket`), 제어 요청, 사건, 상한 | `EndpointLaunch`, `EndpointRole`, `AdapterAdmission`, `Ticket`, `ControlRequest`, `LinkEvent`, `ENDPOINTS_MAX`, `STREAM_BUDGET`, `STREAM_CREDIT`, `RECEIVE_RESERVE` |
| `host.rs` | 끝점마다 RPC 일꾼을 두는 호스트: 띄우기, 역할과 장비 묶기, 가드가 만든 호출, 안전, 회복 확인, 사건 받기. `finish`는 진행 중인 재시작을 기다려 그것이 연 어댑터도 끝낸다 | `EndpointHost`, `DeviceBinding` |
| `worker.rs` | 끝점마다 한도 있는 우선순위 보내기 큐. 장비 답을 기다리는 일은 이 일꾼 밖에서 한다 | 내부 |
| `session.rs` | 시뮬레이터와 어댑터 끝점이 함께 쓰는 타입 있는 교환과 받기. `CheckedCall`을 전송 호출로 바꾸는 유일한 모듈 | `Link`, `Exchange`, `Answer`, `Next`, `Ended`, `STDERR_TAIL_BYTES` |
| `reply.rs` | 답을 엔진 전에 읽기(응답 대응표): 이해 못 한 것은 결과 "알 수 없음"과 받은 원문 | `received`, `not_understood`, `opened`, `invoked`, `Opened` |
| `intake.rs` | 묶음 B 받기: 받는 분류, 받은 메시지의 뜻, 구독 표와 credit | `classify`, `received`, `Subscriptions`, `Taken`, `Unserved` |
| `why.rs` | 시뮬레이터를 잃은 까닭과 호스트 고장의 까닭. 기록 줄과 메시지가 같은 값 하나에서 나온다 | `Why` |
| `text.rs` | 연결 진단의 글과 언어 고르기 | `language`, `select`, `say` |
| `words.rs` | 값과 양의 고장을 콘솔 언어의 글로 짓는다: 값의 고장, 십진수의 고장, 차원이 다른 양(`different dimensions: voltage and current`). 적합성과 코드 명령의 까닭이 쓴다. 전송의 글은 여기가 아니라 `hbs_rpc`의 `said`다(꾸러미 FU3-ENG, main `5c76336`). 제품 낱말이 없는 차원은 그 차원을 재는 단위표의 단위로 이름 짓는다(`by_units`: `the dimension of V, mV` / `V, mV의 차원`, 단위도 없으면 `a dimension without a word or a unit` / `낱말도 단위도 없는 차원`. 검토 BB3-FN의 F15, 꾸러미 BB3-FIX-FN. 앞에는 모두 `dimension without a word` 한 구절이었다. 시험 `words::tests::a_dimension_without_a_word_is_named_by_its_units`) | `value_fault_in`, `decimal_fault_in`, `quantity_fault_in` |
| `restart.rs` | 안전 전용 다시 열기 한 번. 이 코드는 장비 호출을 낼 수 없다. 한 시도의 한도는 `bound`다 | `RestartPlan`, `RestartDevice` |
| `declarations.rs` | 호스트가 준 선언의 보기. 링크는 카탈로그를 적재하지 않는다 | `TypeDeclaration`, `FieldDeclaration`, `ReadingDeclaration` |
| `error.rs` | 오류 값 | `LinkError`, `LinkErrorKind` |
| `command.rs`, `command/bind.rs`, `command/process.rs` | 코드 명령 팩의 연결(계약 39): 받기, 콜백 묶기, 팩마다 감독되는 stdio 연결. 연결의 고장은 `Fault`로 두 몫을 지닌다: 기록과 엔진에 가는 바이트 `detail`(앞과 같다)과 사람이 읽는 두 언어 `words`(꾸러미 FU3-ENG). `command/process.rs`는 고장마다 이름 있는 도움 함수로 짓는다. 코덱이 인코딩을 거부한 값의 고장은 `Fault::unencodable` 하나가 짓는다: 코드 명령 연결과 `hbs_cli`의 실행 호스트(`packs/command/values.rs`)가 함께 부른다(꾸러미 BB3-FIX-FN. 앞에는 두 곳에 같은 몸의 사본이 있었다, 검토 BB3-FN의 「그 밖」) | `PackProcess`, `PackProgram`, `bind_callback`, `MemoryCallbacks`, `Fault`, `Fault::said`, `Fault::kept`, `Fault::unencodable` |
| `fixtures.rs` | 주소 없는 개발 호스팅(`fixtures` 기능. 제품 의존은 켜지 않는다) | `PracticeEndpoint`, `practice` |
| `conformance.rs`, `conformance/preparation.rs`, `conformance/connection.rs` | 적합성 세션의 표면, 요청 검증, 기한 있는 무손실 프로세스 교환. 가드를 지나지 않는 호출 권한은 비공개이고 터널로만 지어진다 | `ConformanceSession`, `ConformanceRequest`(상대는 `peer: TestPeer`), `TestPeer`, `RspTarget`, `GivenArgument`, `ConformanceReport`, `Verdict`. `connection.rs`의 `BytePeer`가 기술 파일 상대와 RSP 가상 타깃 가운데 하나를 터널 뒤에 둔다 |
| `conformance/vectors.rs`, `conformance/declarations.rs`, `conformance/judgment.rs`, `conformance/observations.rs` | 벡터 해석과 내장 벡터(`conformance/*.vectors`를 `include_str!`), 선언의 투영, 필수 집합과 판정, 관찰 비교(출력과 스트림 항목의 출처 상한·시계·구간은 `observations::as_declared` 하나) | `builtin_vectors`, `decode_vectors`, `required_vectors`, `judge`, `MAX_VECTORS`, `MAX_VECTOR_STEPS`, `MAX_VECTOR_BYTES` |
| `conformance/runner.rs`, `conformance/runner/opening.rs`, `conformance/runner/calls.rs`, `conformance/runner/safety.rs`, `conformance/runner/streams.rs`, `conformance/runner/rsp.rs` | 실행기: 악수와 열기, 호출, 안전 계획과 EOF 흔적, 스트림. `rsp.rs`는 RSP 가상 타깃의 몫(`[given]`을 먼저 쓰는 열기 값과 인자, 선언한 차례와 준비, 오류 사례 `bad_checksum`·`no_stop_reply`, RSP 규칙의 안전 바이트, 실행 상태의 모델 관찰, 막힌 호출의 콘솔 출력 장벽, 꾸러미 REV-DBG-N) | 내부 |
| `conformance/peer_rsp.rs` | RSP 가상 타깃(`VirtualTarget`): 닫힌 패킷 목록, 합계·탈출·확인 응답, 실행 상태, 거부 낱말, 목록 밖 노트. 드라이버 코덱과 `hbs_files::debugger_layout`을 부르지 않고 공개 규격에서 따로 썼다(ADR 0068) | 내부 |
| `conformance/peer.rs`, `conformance/peer_text.rs`, `conformance/peer_frame.rs`, `conformance/peer_register.rs`, `conformance/reports.rs` | 메모리 안의 `[sim]` 바이트 상대: 요청 템플릿 맞추기, 프레임과 CRC·MBAP, 레지스터 철자, HID 보고서. 드라이버 코덱을 링크하지 않고 계약의 글에서 따로 썼다 | 내부 |

**입구.** `hbs_cli`가 `EndpointHost`를 짓고 `EndpointLaunch`로 끝점을 띄운 뒤, 엔진이 준 효과를 호출로 보낸다. 시뮬레이션 실행은 `session::Link`. 적합성은 `ConformanceSession`(`hbs pack test`). 코드 명령은 `PackProcess`.

**주의.**

- `reach` 규칙이 이 크레이트를 `hbs_cli`만 링크하게 한다(DR-4).
- `device.invoke`를 짓는 타입은 가드의 `CheckedCall`과 터널 전용 적합성 호출 둘뿐이다([설계 11장](../../design/11-modules.md), [quality-rules.md](../quality-rules.md)의 HB-11). `lib.rs`, `conformance.rs`, `fixtures.rs`의 `compile_fail` 문서 시험이 우회로를 막는다. 원시 호출 API를 더하지 않는다.
- 적합성의 실패 글, 바이트 상대의 거부 글, 실행 준비·판정·벡터 자료의 거부 글은 프로세스의 콘솔 언어(`text::language()`, `hbs.exe`의 `--lang`) 하나로 짓는다. `conformance.rs`의 모듈 안 매크로 `human!`(영어 틀, 한국어 틀)이 `hbs_schema::human_format!`을 감싼다. 원인의 종류, 전송 낱말, 줄의 꼴, 드라이버와 시뮬레이터의 원문은 언어와 상관없이 그대로다(꾸러미 FU-ENG, main `6ca81d7`, [conformance.md](../../interfaces/conformance.md) 2절). 다른 크레이트의 값은 `Debug` 꼴이 아니라 그 글로 싣는다: 전송의 사건과 오류는 `hbs_rpc`의 `said`, 복호 오류는 `WireError::message_in`, 값과 양은 `words.rs`(꾸러미 FU3-ENG, main `5c76336`). 적합성 연결의 기한 `conformance/connection.rs`의 `LIMIT`(5 s)과 호출 4 s(`runner/calls.rs`)는 제품 상수다. 그 기한에 판정이 기대는 프로세스 시험(`tests/conformance_process`, 그리고 `hbs_cli`의 `hbs pack test` 시험)은 같은 시험 프로세스의 다른 감독된 사례 없이 혼자 돈다(`hbs_testkit::supervise_alone`, 꾸러미 FU3-CONF, main `baf777ae`, 판정 J83. 앞에는 부하로 그 기한에 실패할 수 있는 알려진 한계였다, 판정 J78·J82). 다른 프로세스의 부하는 막지 않는다.
- 적합성 상대는 드라이버의 코덱을 링크하지 않는다. 독립성과 이름 붙은 한계는 [conformance.md](../../interfaces/conformance.md) 3절이다. 적합성 통과는 자기 시뮬레이션과의 일치이고 실장비 검증이 아니다.
- 스레드: `host.rs`, `worker.rs`. 한 끝점의 기다림이 다른 끝점을 막지 않는다.
- `testBins.map`: `hbs_simhost`, `hbs_testkit`, `hbs_driver_std`.

**시험.** 대상 `tests/hbs_link.rs`와 `hosting`, `gate`, `eof_trace`, `vectors`, `conformance_judgment`, `conformance_peer`(Modbus TCP 포함), `conformance_rsp`(RSP 가상 타깃), `conformance_process`(RSP 러너의 `rsp.rs` 포함), `surface`. fixture 폴더: `fixtures/s3`, `s9`, `s14`(`s14/debugger/`)(시험), `s2`, `s5`(단위 시험)와 `conformance/`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_link --all-features`, 그리고 `hbs_cli`.

## hbs_engine_client

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_engine_client` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 33d와 37(벤치 제어): [hbs_engine_client.md](../../interfaces/hbs_engine_client.md). 메시지는 [hbs_wire.md](../../interfaces/hbs_wire.md) 25절 |
| 책임(설계 11장) | 모델 계층이 엔진에 닿는 유일한 길 |
| `src` | 8 파일, 1808줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema). IO: `hbs_rpc`, `hbs_wire`. 외부: `futures`. 쓰는 쪽: 모델의 [hbs_station](app.md#hbs_station), [hbs_runs](app.md#hbs_runs).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 엔진(`hbs.exe engine`)을 띄우고 제어 통로의 두 끝을 준다 | `launch`, `EngineControl`, `ControlEvents`, `HEARTBEAT_INTERVAL_MS` |
| `requests.rs` | 요청: 악수(시뮬레이션, 벤치), 시작, 디버그 시작과 조작, 사람의 답, 멈춤, 심장박동, 내리기 | `handshake`, `handshake_bench`, `start`, `start_debug`, `debug_control`, `answer_person`, `stop`, `heartbeat`, `shutdown` |
| `events.rs` | 엔진이 보낸 줄을 차례대로 사건으로. 통로 끝은 받은 줄을 다 준 뒤에 하나 | `next_event` |
| `state.rs` | 클라이언트 상태: 진행 중 실행, 모니터, 디버그 토큰, 사람의 물음 | 내부 |
| `types.rs` | 모델과 주고받는 값. 엔진이 쓴 메시지는 손대지 않는다. 사람의 글: `EngineEnd::detail_in`의 통로 끝과 `ClientError`의 통신 고장은 `hbs_rpc`의 `said`, `ProtocolFault`의 몸 고장은 `WireError::message_in` 뒤에 받은 줄이다(꾸러미 FU3-ENG, main `5c76336`. 이 크레이트가 따로 짓던 글과 `rpc_detail`은 없앴다). AI 조작의 글: `detail_with(lang, places)`가 같은 글을 짓되 엔진의 글(오류 답의 `message`·`detail`·`reason`, 받은 줄, 전송 오류의 발췌)과 전송 오류의 경로를 `Places`로 짓는다(꾸러미 FU3-FIX-E, 판정 J91). `detail_in`은 `Places::Written`이다 | `ClientEvent`, `ClientError`, `StartOutcome`, `EngineEnd`, `EngineEnd::detail_in`, `detail_with`, `ProtocolFault` |
| `places.rs` | 엔진이 쓴 글 속 호스트 자리(판정 J91): 글이 적은 절대 경로를 찾아(그대로 쓴 꼴, `Debug`·JSON의 따옴표 글 꼴, 최종 이름, 공유) 부르는 쪽이 고른 이름으로 바꾼다. `Written`은 아무것도 바꾸지 않는다(사람의 화면) | `Places`, `Places::path`, `Places::engine`, `engine_words_with_paths` |
| `bench.rs` | 벤치 제어 trait(관찰의 권위는 엔진이다. 잃은 답을 다시 보내지 않는다) | `BenchControl`, `manage_pack` |
| `codec.rs` | 몸 코덱은 `hbs_wire`의 것이고, 여기서는 보고된 모르는 멤버만 본다 | 내부 |

**입구.** `launch(executable)`가 `(EngineControl, ControlEvents)`를 준다. 모델은 `EngineControl`의 요청 메서드와 `ControlEvents::next_event`를 자기 executor에서 몬다.

**주의.**

- 런타임, 스레드, 타이머가 없다. 심장박동(`HEARTBEAT_INTERVAL_MS`)을 보내는 것은 호출자다. 엔진을 죽이는 길과 시작을 다시 보내는 길이 없다(I7, I8).
- `reach` 규칙: 모델 크레이트는 이 크레이트를 지나서만 `hbs_engine`에 닿는다. 대화와 검토 뷰(`hbs_view_conversation`, `hbs_view_review`)는 이 크레이트에 닿지 않는다.
- `testBins.map`: `hbs_cli`, `hbs_simhost`, `hbs_testkit`. `tests/real/`은 실제 `hbs.exe`와 `hbs-sim.exe`를 띄운다.

**시험.** 대상 `tests/hbs_engine_client.rs`와 `protocol`, `replay`(재생 상대의 손 대화록), `real`, `bench`, `credit`, `live`, `person`, `run_monitor`, `support`. `tests/real/`의 `begin_cycle_debug`는 디버그 시작(`start_debug`)의 답을 심장박동을 제때 보내며 기다리고(`Lease::answered`) 그 `Lease`를 사례에 넘긴다(꾸러미 FU3-FIX-C, main `c9fed135`, 리뷰 C-F6). fixture 폴더: `fixtures/s2`, `s3`, `s4`, `s5`, `s9`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_engine_client --all-features`, 그리고 모델의 `hbs_station`, `hbs_runs`.

## hbs_adapter

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_adapter` |
| 계층 | IO |
| 실행 파일 | `hbs-adapter-rig.exe`(시험 전용), 진입점 `src/bin/hbs-adapter-rig/main.rs` |
| 계약 | 34r: [hbs_adapter.md](../../interfaces/hbs_adapter.md) |
| 책임(설계 11장) | 제품 어댑터 런타임(EOF 감시, 시각 찍기, credit) |
| `src` | 19 파일, 4157줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema). IO: `hbs_rpc`, `hbs_wire`. 외부: `futures`(실행기), `windows`(성능 계수기). 쓰는 쪽: `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`.

**바이너리.**

| 이름 | 진입점 | 인자 |
|---|---|---|
| `hbs-adapter-rig` | `src/bin/hbs-adapter-rig/main.rs`(본문 `rig.rs`) | `--case <이름> --journal <경로> [--after-owner-exit]`. 제품 런타임의 시험 장치이고 제품 설치에 들지 않는다 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 34r 표면과 상한 | `EOF_DEADLINE_MS`, `LATENCY_BOUND_MS`, `PRODUCT_LIMITS`, `MAX_DEVICES`, `MAX_SAFE_ITEMS_PER_DEVICE`, `MAX_STREAMS`, `DRIVER_OUTPUT_SLOTS`, `RECEIVE_RESERVE`, `MAX_REPLY_BYTES` |
| `runtime.rs` | 런타임의 입구와 값 | `serve`, `watch_eof`, `AdapterLimits`, `AdapterIdentity`, `AdapterExit`, `AdapterError` |
| `device.rs` | 드라이버가 구현하는 trait와 드라이버 출력 | `Device`, `DeviceControl`, `DeviceError`, `CallOutput`, `DriverOutput`, `OutputSender` |
| `classification.rs` | 받는 분류와 처리 우선순위 | `intake`, `priority`, `policy`, `DispatchPriority` |
| `dispatch.rs` | 독립 읽기들과 분배기 사이의 한도 있는 들어옴 | 내부 |
| `service.rs`, `service/requests.rs`, `service/ending.rs` | 세션 상태, 요청과 알림 처리, 끝(EOF, 손실, 기한) | 내부 |
| `plans.rs` | 마지막으로 받은 안전 계획, 선언한 장비의 검증, 공통 안전 차례 | `SavedPlans` |
| `safety.rs` | 콜백이 진행 중일 때 안전 실행이 앞선 EOF 기한을 얻는 규칙 | 내부 |
| `streams.rs` | 구독, credit, 장벽, 표본의 차례 | 내부 |
| `workers.rs`, `workers/control_queue.rs` | 막히는 콜백을 맡는 한도 있는 일꾼(EOF 분배기와 따로)과 제어 큐 | 내부 |
| `clock.rs` | Windows 프로세스가 함께 쓰는 시스템 계수기의 시각. 프로세스 상대 시각으로 대신하지 않는다 | `Stamp`, `stamp` |
| `codec.rs` | 몸 부호화와 복호, 오류의 렌더링 | 내부 |
| `debugger.rs` | 계약 40의 공통 인자 검사와 디버거 답 | `failure`, `unsupported`, `arg`, `names` |
| `startup.rs` | 시작에 실패해도 프로토콜 답 하나를 낸다(장비를 짓거나 열지 않음) | `reject_initialize` |
| `bin/hbs-adapter-rig/main.rs`, `bin/hbs-adapter-rig/rig.rs` | 시험 장치: 런타임 위의 가짜 장치, 받은 것을 일지에 쓴다 | |

**입구.** 드라이버의 `main`이 `Device`를 구현한 값과 `AdapterIdentity`를 `serve`에 건네고 `PRODUCT_LIMITS`를 쓴다. 시작 전 실패는 `reject_initialize`.

**주의.**

- EOF를 보면 저장한 안전 계획을 실행한다(I8). 그 기한이 `EOF_DEADLINE_MS`다. 안전 실행은 다른 콜백에 막히지 않도록 일꾼이 따로다.
- 스레드: `workers.rs`가 이름 있는 일꾼(`adapter-eof`, `adapter-receive`, `adapter-receipts`, `adapter-diagnostics`, `adapter-io`, `adapter-control`)을 띄운다.
- 시각 원천은 `clock.rs` 한 곳이다(출처와 원천을 섞지 않는다, I5).
- `testBins.map`: 자기 자신(`hbs-adapter-rig`).

**시험.** 대상 `tests/hbs_adapter.rs`와 `contract`(받기 분류 `data/intake.lines` 포함), `plans`, `serving`. 단위 시험이 `fixtures/s3/adapter/`의 사례 파일과 `fixtures/s2` 대화록을 읽는다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_adapter --all-features`, 그리고 드라이버 셋.

## hbs_transport

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_transport` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 32c: [hbs_transport.md](../../interfaces/hbs_transport.md) |
| 책임(설계 11장) | TCP, 시리얼, HID, DLL 적재. 얇은 통신 trait |
| `src` | 14 파일, 3239줄 |

**의존.** 순수: [hbs_bench](pure.md#hbs_bench)(주소 모양), [hbs_schema](pure.md#hbs_schema)(원문 표지, 꾸러미 UXR-FIN). 외부: `windows`(통신, 장치, HID, 라이브러리 적재). 쓰는 쪽: 드라이버 셋뿐이다.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 32c 표면: 한도 있는 바이트 채널 trait, 설정, 오류, 열기 전 주소 검증 | `Channel`, `ChannelSettings`, `TransportError`, `AddressRefusal`, `validate_open`, `open`, `MAX_TRANSFER_BYTES` |
| `words.rs` | 이 크레이트의 고장의 영어와 한국어 글(꾸러미 UXR-L1). 운영체제가 준 글은 표지 뒤에 그대로 둔다 | `operation`, `detail`, `Words` |
| `platform.rs` | 채널 하나의 소유와 공통 상한 | `open` |
| `platform/tcp.rs` | IPv4 TCP(유한한 기다림) | 내부 |
| `platform/windows_serial.rs`, `platform/windows_serial/tests.rs` | 동기 Windows 시리얼 IO와 단위 시험(설정만 짓고 COM을 열지 않는다) | 내부 |
| `platform/windows_hid.rs` | HID 보고서마다 overlapped 호출 하나 | 내부 |
| `platform/tests.rs` | 플랫폼 몫의 단위 시험 | |
| `serial.rs` | 순수 DCB 값(Microsoft DCB 참조) | `SerialSettings`, `DcbSettings`, `to_dcb`, `Parity`, `FlowControl` |
| `memory.rs` | 한도 있는 전이중 메모리 채널(적합성 터널) | `MemoryChannel`, `pair` |
| `hid.rs`, `hid/memory.rs` | HID 보고서의 배치와 경계, 메모리 쌍 | `ReportLayout`, `ReportPeer` |
| `inventory.rs`, `inventory/windows.rs` | 장치 인터페이스 나열(SetupAPI). 장치를 열지 않는다 | `discover`, `Candidate`, `Discovery` |
| `t32.rs` | TRACE32 Remote API의 고정 진입점(고른 라이브러리 핸들로) | `RemoteApi`, `load_trusted`, `ApiError` |

**입구.** 드라이버가 `open`으로 `Channel`을 얻는다. 적합성 터널은 `memory::pair`. 후보 조회는 `inventory::discover`. TRACE32는 `t32::RemoteApi`.

**주의.**

- 장비 통신이 허락된 유일한 크레이트다(`api` 규칙 `device`, `ffi`의 예외). `reach` 규칙이 드라이버만 링크하게 한다.
- 시험은 실제 장비와 포트를 열지 않는다. TCP 시험은 127.0.0.1의 임시 포트뿐이다(`tests/tcp/`). 시리얼과 HID의 실장비 동작은 이 시험이 보지 않는다. 근거와 미검증 범위는 [hbs_transport.md](../../interfaces/hbs_transport.md) 5절이다.
- 부분 진행 뒤에 다시 보내지 않는다(I7). 한 번의 전송 상한은 `MAX_TRANSFER_BYTES`다.

**시험.** 대상 `tests/hbs_transport.rs`와 `contract`, `hid_reports`(메모리 쌍 포함), `tcp`. fixture 폴더: `fixtures/s4`(`s4/transport/`). 고친 뒤: `.\tools\cargo.ps1 test -p hbs_transport --all-features`, 그리고 드라이버 셋.

## hbs_agent

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_agent` |
| 계층 | IO |
| 실행 파일 | 없음 |
| 계약 | 42, 59의 둘째 서버: [hbs_agent.md](../../interfaces/hbs_agent.md) |
| 책임(설계 11장) | ACP 클라이언트와 변경 제안 |
| `src` | 19 파일, 5916줄 |

**의존.** 순수: [hbs_text](pure.md#hbs_text). IO: `hbs_rpc`, `hbs_wire`. 외부: `serde_json`, `futures`, `windows`(핸들 상대 파일 열기). 쓰는 쪽: 모델의 [hbs_assist](app.md#hbs_assist).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈 선언과 두 MCP 서버의 이름 | `KNOWLEDGE_SERVER_NAME`, `OPERATE_SERVER_NAME` |
| `conversation.rs` | ACP 세션 하나와 작업공간 하나를 호출자가 몬다: 열기(지식 서버만, 또는 조작 서버까지), 턴, 결정, 취소, 닫기 | `Conversation`, `Open`, `OpenControl`, `Turn`, `TurnReport`, `CloseReport` |
| `launch_line.rs` | 에이전트 셋(`Claude`, `Codex`, `Copilot`)의 띄우기 줄과 쓸 수 없는 이유 | `Agent`, `Line`, `resolve`, `LaunchDetails`, `Unavailable` |
| `workspace.rs` | 대화가 소유한 편집 사본: 준비, 다시 맞추기, 모으기(제안), 치우기 | `Workspace`, `Proposal`, `Collection`, `MAX_RESULT_BYTES`, `MAX_EXTRA_ENTRIES`, `WORKSPACE_MARKER` |
| `filesystem.rs`, `filesystem/places.rs`, `filesystem/resync.rs`, `filesystem/snapshot.rs`, `filesystem/windows.rs`, `filesystem/ownership_tests.rs` | 핸들에 고정한 파일 일: 세션 자리 할당과 치우기, 사본 다시 맞추기(있는 파일을 쓰려고 열지 않음), 스냅샷 이름, Windows 핸들 상대 열기, 소유 규칙의 단위 시험 | `SessionPlaces` |
| `acp/mod.rs` | ACP v1 클라이언트. 실행기, 재시도, 시간 초과, credential 접근이 없다 | `Client`, `MAX_PENDING_PERMISSIONS`, `MAX_PEER_REQUESTS` |
| `acp/events.rs` | 실행기와 무관한 사건 스트림 | `Events` |
| `acp/types.rs` | 띄우기, 세션, 턴, 권한의 값 | `Launch`, `SessionOptions`, `StdioMcpServer`, `Permission`, `Decision`, `Event` |
| `acp/policy.rs` | 턴 동안의 도구 호출 범위와 권한 거부 | 내부 |
| `acp/display.rs` | 읽기 전용 표시 값 | `DisplayEvent`, `decode` |
| `acp/wire.rs`, `acp/wire/display.rs`, `acp/wire/replay.rs` | ACP 메시지 읽기, 표시 값 복호, 프로세스 없는 fixture 복호 | `ReplayDecoder` |
| `acp/tests.rs` | 단위 시험(`fixtures/s6/acp/`의 손 메시지) | |

**입구.** 모델이 `Conversation::open` 또는 `Conversation::open_with_control`로 대화를 열고, `Turn`으로 턴을 몰고, `Workspace`의 모으기로 제안을 받는다.

**주의.**

- 에이전트 프로세스는 `hbs_rpc`로 띄운다. Codex의 홈은 Studio 소유 자리(`%LOCALAPPDATA%\hbstudio\codex-home`)이고 자식 환경에 `CODEX_HOME`, `CODEX_PATH`를 준다(`launch_line.rs`). 로그인 데이터는 읽지 않는다.
- 조작 서버를 함께 여는 길은 지식 서버 다음에 둘째 MCP 서버를 준다. 표 파일(`control\ticket.json`)은 이 크레이트가 쓰고 에이전트 회수를 확인한 뒤에만 지운다. 파이프는 만들지 않는다([hbs_agent.md](../../interfaces/hbs_agent.md)의 "AI 조작" 절).
- 실제 AI 에이전트로 확인하지 않았다. 시험의 에이전트는 재생 상대(`hbs-peer.exe`)다. 확인하지 않은 것의 목록은 [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md) 12절이다.
- `testBins.map`: `hbs_testkit`.

**시험.** 대상 `tests/copies.rs`와 `session`(`lifecycle`, `control`), 손 대본 `tests/data/operate-session.script`. fixture 폴더: `fixtures/s6`, `s10`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_agent --all-features`, 그리고 모델의 `hbs_assist`.

## hbs_knowledge_mcp

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_knowledge_mcp` |
| 계층 | IO |
| 실행 파일 | `hbs_knowledge_mcp.exe`, 진입점 `src/main.rs` |
| 계약 | 41: [hbs_knowledge_mcp.md](../../interfaces/hbs_knowledge_mcp.md). 스냅샷의 모양은 `hbs_wire::knowledge` |
| 책임(설계 11장) | 조회 전용 지식 통로 |
| `src` | 5 파일, 453줄 |

**의존.** 순수: [hbs_text](pure.md#hbs_text), [hbs_schema](pure.md#hbs_schema), [hbs_plan](pure.md#hbs_plan), [hbs_script](pure.md#hbs_script). IO: `hbs_files`(다이제스트만), `hbs_wire`, `hbs_rpc`(메시지 읽기와 줄 한도 `MAX_LINE_BYTES`만). 외부: `serde_json`. 쓰는 크레이트는 없다. 앱의 시험(`hbstudio`)이 실행 파일을 쓴다(`testBins.map`).

**바이너리.**

| 이름 | 진입점 | 인자 |
|---|---|---|
| `hbs_knowledge_mcp` | `src/main.rs` | `--snapshot <절대 경로>` 한 쌍(`hbs_wire::knowledge::SNAPSHOT_ARG`). stdio로 MCP를 받는다. 띄우는 것은 에이전트이고, 앱이 ACP 세션의 MCP 서버로 적는다 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 표면 재수출 | `serve`, `load_snapshot`, `parse_server_args`, `project`, `Snapshot` |
| `main.rs` | 인자를 읽고 stdin, stdout, stderr로 `serve` | |
| `snapshot.rs` | 인자의 꼴과 스냅샷 파일을 한 번 읽어 불변 값으로 | `load_snapshot`, `parse_server_args`, `LaunchArgsError` |
| `server.rs` | MCP 줄 루프: `initialize`, `ping`, `tools/list`, `tools/call`, 쪽 나누기, 줄 한도 | `serve` |
| `calculate.rs` | 도구 `check`와 `plan`의 계산: 스냅샷의 정적 입력으로 계획을 짓는다 | 내부 |

**입구.** `main`이 `parse_server_args`로 경로를 얻고, `load_snapshot`이 읽은 스냅샷과 stdin, stdout, stderr로 `serve`를 부른다.

**주의.**

- 프로세스, 네트워크, 쓰기가 없다(DR-7). `api` 규칙 `knowledge`(띄우는 API, `std::net`, 나열한 쓰기 API)와 `knowledge-files-digest`(`hbs_files`의 뿌리 항목 중 다이제스트만 허용), `reach` 규칙(`hbs_agent`, 모델, UI에 닿지 않음)이 본다.
- 스냅샷의 상한은 `hbs_wire::knowledge::SNAPSHOT_BYTES`, 쪽은 `PAGE_ITEMS`다.
- 실제 AI 에이전트로 확인하지 않았다. 시험은 MCP 클라이언트 쪽을 시험 코드가 맡는다.

**시험.** 대상 `tests/protocol.rs`와 `queries`(`calculation`, `project`, `stdio`), `unit/calculate.rs`. fixture 폴더: `fixtures/s6`(`s6/knowledge/`). 고친 뒤: `.\tools\cargo.ps1 test -p hbs_knowledge_mcp --all-features`, 그리고 `hbstudio`의 시험.

## hbs_control_mcp

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_control_mcp` |
| 계층 | IO |
| 실행 파일 | `hbs_control_mcp.exe`, 진입점 `src/main.rs` |
| 계약 | 59: [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md), 결정은 [ADR 0045](../../adr/0045-ai-agent-operates-the-app.md) |
| 책임(설계 11장) | AI 조작 통로: 에이전트가 띄우는 stdio MCP 서버와, 대화마다 앱이 여는 이름 있는 파이프의 앱 쪽 끝. 판단은 앱이 한다 |
| `src` | 10 파일, 2476줄 |

**의존.** IO: `hbs_rpc`(메시지 읽기만), `hbs_wire`(`operate`). 외부: `serde_json`, `futures`, `windows`(파이프, 보안, 난수). dev: `hbs_record`, `hbs_testkit`. 쓰는 쪽: 모델의 [hbs_assist](app.md#hbs_assist)(앱 쪽 끝 `host`).

**바이너리.**

| 이름 | 진입점 | 인자 |
|---|---|---|
| `hbs_control_mcp` | `src/main.rs` | `--ticket <절대 경로>` 한 쌍(`hbs_wire::operate::TICKET_ARG`). 대화의 표 파일을 읽고 앱의 파이프에 붙는다. 띄우는 것은 에이전트다 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 서버 입구와 앱 쪽 끝 모듈 | `serve`, `load_ticket`, `parse_server_args`, `host` |
| `main.rs` | 인자를 읽고 `serve`(입력은 서버의 스레드가 읽는다). 입력의 끝은 0이다. 인자 오류와 서버의 멈춤은 `main`이 돌려주는 `Stopped`(사람이 읽는 글. 그 `Debug`가 그 글이다)라 표준 라이브러리가 stderr에 `Error: <글>`을 쓰고 1로 끝난다. 인자 오류에는 사용법 줄 `Usage: hbs_control_mcp --ticket <absolute path>`(`USAGE`)가 붙는다. 이 크레이트는 `std::process`를 쓰지 않으므로(`control-mcp` 규칙) 종료 코드는 라이브러리의 것이다(검토 BB3-FN의 F10, 꾸러미 BB3-FIX-FN. 앞에는 `Error: Missing` 같은 `Debug` 꼴이었다. 시험 `tests/server`의 `the_server_refuses_other_arguments_in_words`) | `Stopped`, `USAGE` |
| `ticket.rs` | 서버의 인자와 표 파일 읽기 | `parse_server_args`, `load_ticket`, `ArgsError`, `TicketError` |
| `server.rs` | stdio MCP 서버: 파이프에 붙어 인사하고, 악수와 `tools/list`를 동작 표로 답하고, `tools/call`을 하나씩 `operate.request`로 옮긴다. 판단하지 않는다 | `serve`, `ServeError` |
| `server/link.rs` | 서버 쪽 파이프 끝(이름으로 열기만, 만들지 않음)과 읽기 스레드 | 내부 |
| `server/stdin.rs` | 에이전트의 MCP 입력을 자기 스레드에서 읽기(호출이 답을 기다리는 동안 취소를 받으려고) | 내부 |
| `pipe.rs` | 파이프 한 끝의 overlapped 호출과 줄 읽기. 양 끝이 함께 쓴다 | 내부 |
| `host.rs` | 앱 쪽 끝: 파이프 만들기(이 사용자만, 원격 거부, 인스턴스 하나), 첫 메시지(인사와 비밀) 확인, 메시지 옮기기, 닫기 | `Channel`, `Closer`, `ChannelEvent`, `ChannelEnd`, `ChannelError` |
| `host/descriptor.rs` | 파이프의 보안 서술자: 이 프로세스 사용자 하나만 허용하는 보호된 DACL | 내부 |
| `host/random.rs` | 파이프 이름(128비트)과 비밀(256비트)의 난수 | 내부 |

**입구.** 앱 쪽: `host::Channel::open`, `Channel::next_event`, `Channel::reply`, `Channel::reply_without_waiting`, `Closer`. 서버 쪽: `main`이 `parse_server_args`, `load_ticket`, `serve`를 차례로 부른다.

**주의.**

- 프로세스 띄우기와 네트워크가 없다(DR-8). `api` 규칙 `control-mcp`, 공통 `spawn`·`ffi`·`device`, `reach` 규칙(엔진, 장비, 저장소, 에이전트, 지식 서버, 모델, UI에 닿지 않음)이 본다.
- 판단하지 않는다. 승인, 가용성, 가드는 앱의 것이고, 조작은 조립이 사람의 명령과 같은 길로 한다([ADR 0045](../../adr/0045-ai-agent-operates-the-app.md)). 이 크레이트에 판단을 더하지 않는다.
- Windows 전용이다(통로가 Win32 이름 있는 파이프). 파이프 이름의 머리는 `hbs_wire::operate::PIPE_PREFIX`다.
- 스레드: `host.rs`(읽기), `server/link.rs`, `server/stdin.rs`.
- 실제 AI 에이전트로 확인하지 않았다. 시험이 에이전트와 앱을 맡는다. 목록은 [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md) 12절이다.

**시험.** 대상 `tests/control_mcp.rs`(손 기준 `fixtures/s10/control/`의 꼴)와 `host`(앱 쪽 끝에 시험이 손님 역을 함), `server`(실제 `hbs_control_mcp.exe`를 감독기 아래서 띄우고 시험이 에이전트와 앱이 됨), `support`, 손 기준 `tests/data/*.operate` 여섯. fixture 폴더: `fixtures/s10`, `s9`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_control_mcp --all-features`, 그리고 모델의 `hbs_assist`, `hbstudio`의 시험.

## hbs_cli

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_cli` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs.exe`, 진입점 `src/main.rs`(라이브러리는 `src/lib.rs`) |
| 계약 | 21(입력 전달), 50(2단계 명령줄과 적재), 29f(스트림을 받는 호스트), 52(3단계 명령줄), 39의 호스트 몫: [hbs_cli.md](../../interfaces/hbs_cli.md) |
| 책임(설계 11장) | 엔진과 CLI. GUI가 부리는 엔진(`hbs.exe engine`)과 CI 실행기가 같은 실행 파일이다 |
| `src` | 78 파일, 44126줄 |

**의존.** 순수 열 가운데 아홉: [hbs_text](pure.md#hbs_text), [hbs_schema](pure.md#hbs_schema), [hbs_script](pure.md#hbs_script), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench), [hbs_plan](pure.md#hbs_plan), [hbs_record](pure.md#hbs_record), [hbs_engine](pure.md#hbs_engine)과 dev의 [hbs_debug](pure.md#hbs_debug). IO: `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, `hbs_link`, `hbs_machine_store`. 외부: `futures`, `windows`(콘솔 제어 처리기, 일시 중단·재개 알림, 스레드). 쓰는 크레이트는 없다. `hbs_engine_client`와 `hbstudio`의 시험이 실행 파일을 쓴다(`testBins.map`).

**바이너리.** `[[bin]]`은 하나(`hbs`, `src/main.rs`)다. `main.rs`가 `command_language`로 전역 `--lang`을 떼고 `parse_args`로 `Command`를 읽어 아래 함수를 부른다. 사용법 오류는 메시지와 사용법 줄, 종료 코드 2다([hbs_cli.md](../../interfaces/hbs_cli.md) 8.1절).

| 하위 명령 | 꼴(요약) | `Command` | 부르는 함수 | 구현 파일 | 계약 절 |
|---|---|---|---|---|---|
| `run`(시뮬레이션) | `hbs run <test.hbt>... --dut <file.dut.toml> --simulated --out <folder>`, 선택 `--test`, `--tag`, `--image <이름>=<경로>`, `--require verified` | `Run` | `run_console` | `stage_three.rs`(콘솔 알림), `run.rs`, `loader.rs`, `run_inputs.rs`, `session.rs`, `pace.rs`, `output.rs` | 3, 6, 20.3, 20.7, 22 |
| `run`(프로필 여럿) | `--dut`를 둘 이상 | `RunProfiles` | `run_profiles` | `profiles.rs`(프로필마다 `run.rs`) | 20.3.1, 20.7.1 |
| `run`·`check`·`plan --suite` | `hbs run --suite <묶음 파일> [--dut <file>]... (--simulated \| --bench <file> --arm <허가 id>) --out <folder>`, `hbs check --suite <묶음 파일> [--dut <file>]...`, `hbs plan --suite <묶음 파일> [--dut <file>]` | `Suite` → (`suite_command`) `Run`, `RunProfiles`, `BenchRun`, `Check`, `CheckProfiles`, `PlanSuite` | `suite_command`, 그다음 그 명령의 함수(`plan_suite`) | `suite.rs`, `loader.rs`(`read_suite`), `check.rs` | 「P2-C · 실행 묶음」 |
| `run --bench` | `hbs run <test.hbt>... --dut <file> --bench <file.bench.toml> --arm <허가 id> --out <folder>` | `BenchRun` | `run_bench_console` | `run.rs`, `bench/`(`selection.rs`, `execute.rs`, `drive.rs`), `machine.rs` | 22, "벤치 실행과 단독 명령" |
| `fmt` | `hbs fmt <file.hbt>... [--check]` | `Fmt` | `fmt` | `fmt.rs` | 19 |
| `check` | `hbs check <test.hbt>... --dut <file>`, 선택 `--test`, `--tag`. `--dut` 여럿이면 `CheckProfiles` | `Check`, `CheckProfiles` | `check`, `check_profiles` | `check.rs`, `profiles.rs`, `loader.rs` | 20.5, 20.5.3 |
| `check --bench` | `hbs check --bench <file.bench.toml>` | `CheckBench` | `check_bench` | `bench_check.rs` | 20.5.2 |
| `plan` | `hbs plan <test.hbt> --dut <file>` | `Plan` | `plan` | `check.rs`, `loader.rs` | 20.6 |
| `engine` | `hbs engine`(인자 없음. stdio가 제어 통로) | `Engine` | `engine_stdio`, `engine_at` | `stage_three.rs`, `engine_control.rs`, `engine_output.rs`, `run_bridge.rs`, `bench/interactive.rs`, `bench/service.rs`, `packs/management.rs`, `monitor.rs` | 22.5, "엔진 제어의 …" 절들 |
| `export` | `hbs export <실행 폴더>... --format junit\|csv\|csv-lines` | `Export` | `export_record`, 폴더 여럿은 `export_records` | `export.rs` | "기록 내보내기 (계약 50)", 「여러 기록의 내보내기」 |
| `pack test` | `hbs pack test <folder>` | `PackTest` | `pack_test` | `packs/testing.rs`, `packs/projection.rs`, `packs/command_test.rs` | 22.6 |
| `pack enable` | `hbs pack enable <folder> [--interpreter <절대 경로>]` | `PackEnable` | `pack_enable` | `packs/trust.rs` | 22.6 |
| `pack list` | `hbs pack list [<프로젝트 폴더>]` | `PackList` | `pack_list` | `packs/trust.rs` | 22.6 |
| `pack dev` | `hbs pack dev <프로젝트 팩 폴더> [--interpreter <절대 경로>]` | `PackDevelop` | `pack_develop` | `packs/trust.rs` | 「꾸러미 PKX」 |
| `pack disable` | `hbs pack disable <팩 id>` | `PackDisable` | `pack_disable` | `packs/trust.rs` | 「꾸러미 PKX」 |
| `pack digest` | `hbs pack digest <폴더 또는 zip>` | `PackDigest` | `pack_digest` | `packs/install.rs` | 「꾸러미 PKX」 |
| `pack install` | `hbs pack install <폴더 또는 zip> --expect <다이제스트>` | `PackInstall` | `pack_install` | `packs/install.rs`, `packs/management.rs` | 「꾸러미 PKX」 |
| `probe` | `hbs probe --bench <file> [--redacted]` | `Probe` | `probe` | `bench/mod.rs`, `probe_report.rs` | 22.6, "5단계 · 가린 탐침 보고" |
| `safe` | `hbs safe --bench <file>` | `Safe` | `safe` | `bench/recovery.rs` | "벤치 실행과 단독 명령" |
| `permit list` | `hbs permit list [--format csv]` | `PermitList` | `permit_list` | `permits.rs` | "FR 수정 FX-CLI2" |
| 전역 `--lang` | `hbs --lang en\|ko <명령> ...`(맨 앞에만) | | `command_language` | `command.rs`, `presentation.rs` | "사람용 출력 언어" |

명령줄의 해석은 모두 `command.rs`와 `command/stage_args.rs`(`pack`, `permit`, `probe`, `safe`, `--image`)에 있고, 파일을 읽지 않는다.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `main.rs` | 진입점: 설치 배치와 사용자 팩 자리를 정하고 명령을 고른다. 엔진과 실행의 일꾼이 콘솔과 전원 알림을 단다 | |
| `lib.rs` | 공개 표면의 재수출 | `parse_args`, `run`, `check`, `plan`, `fmt`, `Install`, `CliError` |
| `command.rs`, `command/stage_args.rs` | 명령줄 문법. `--suite`(ADR 0058)는 테스트 파일·`--test`·`--tag`와의 충돌을 둘째의 자리에서 보고 `Command::Suite`를 낸다(꾸러미 SUITE-N2). `hbs help`와 `hbs --help`는 인자를 받지 않는다: 뒤의 인자를 모르는 인자로 말한다(`hbs help extra`는 `hbs: unknown argument: extra`, run 사용법 줄, 2. 검토 BB3-FN의 F6, 꾸러미 BB3-FIX-FN. 앞에는 `help` 자신을 말했다) | `parse_args`, `command_language`, `Command`, `UsageError`, `RunRequest`, `BenchRunRequest`, `ConvertRequest`(꾸러미 CSVD의 `convert_args`) |
| `install.rs` | `hbs.exe` 곁의 배치: `hbs-sim.exe`, `hbs-driver-std.exe`, `packs`, `templates`, 사용자 팩 자리, PC 저장 뿌리 | `Install`, `beside`, `sim_host`, `packs`, `user_packs` |
| `limits.rs` | 호스트의 실시간 한도와 호출 기한(엔진 상수) | `HostLimits`, `TYPE_INPUTS_MAX` |
| `loader.rs` | 계약 50의 적재기(단계 A0~A10): test 파일과 import, 프로젝트, 레지스트리, 프로필 사슬, 모델, 절차 파일, 이미지, 계획. `conversion_registry`는 `hbs convert`의 새 파일 자리에서 A2·A3만 한다(꾸러미 CSVD). 실행 묶음(SUITE-N1)은 묶음 파일을 읽어 요청과 대고(`Loader::suite`: 선택, 항목, 프로필, 복호), 범위 파일을 테스트 파일처럼 읽어 묶음의 계획을 짓는다. 명령줄의 `--suite`가 먼저 하는 읽기는 `read_suite`다(SUITE-N2: 이름, 한도, TOML, 복호, 항목과 `duts`를 묶음 파일의 폴더에서 풂. 같은 `Loader::suite_file`을 쓴다) | 내부 |
| `load_text.rs` | 적재기의 낱말(바이트 계약)과 그 표의 시험 | 내부 |
| `loader_cases.rs` | 적재기의 사례 시험(`#[cfg(test)]`) | |
| `run_inputs.rs` | `run`만 하는 일(A11, A12): 시뮬레이터에 줄 타입 파일과 단위, 실행 입력 다이제스트, 머리의 입력(실행 묶음은 묶음 파일과 범위 파일이 맨 앞, 범위 파일의 닫힘이 `import`의 맨 앞) | 내부 |
| `run.rs` | `hbs run`: 적재, 검사, 시뮬레이터 아래 실행, 기록, 접기, 보이기. 벤치 실행의 입구. 시험 빌드의 `run_paced`(`#[cfg(test)]`)는 `hbs run`의 전부(적재, 실행, 결과 줄)를 받은 `pace`로 돌린다(꾸러미 LOAD-6) | `run`, `run_bench`, `run_bench_console`, `run_paced`(시험) |
| `session.rs`, `fixtures/stall_tests.rs` | 시뮬레이션 실행의 10~13단계: 시뮬레이터 띄우기, 인사, 역할 열기, 엔진을 시뮬레이터에 대어 몰기, 끝내기. 호스트 `Host`의 `pace`는 호스트가 시뮬레이터에 쓴 요청의 답을 기다리기 시작할 때마다 링크를 받는다(인사, 열기, 엔진의 요청, 세션을 끝내거나 안전화하는 요청). 제품의 것은 아무것도 하지 않는 `unpaced`이고, 시험은 멈춤 하나에만 지난 기한을 준다(꾸러미 LOAD-6이 LOAD-5의 `session::run_paced`를 이것으로 바꿨다). `fixtures/stall_tests.rs`는 `#[path]`로 넣은 단위 시험 `session::stall_tests`다: 답하지 않는 시뮬레이터 넷(인사가 오지 않음, 그 고장을 저장하지 못함, 세션을 끝내는 요청에 답 없음, 기한에서 잃음)을 `run::run_paced`와 재생 상대로 본다(앞에는 `tests/scenarios`의 `peer` 프로세스 시험, LOAD-6이 옮김) | 내부 `Host`, `unpaced` |
| `pace.rs` | 시뮬레이션의 실제 속도(벽시계로 `sim.advance`를 늦춤. 기록은 같다) | 내부 |
| `profiles.rs` | 프로필 여럿의 실행과 검사 | `run_profiles`, `check_profiles` |
| `check.rs` | `hbs check`와 `hbs plan` | `check`, `plan`, `CheckCode` |
| `bench_check.rs` | `hbs check --bench`: 장비를 열지 않는 벤치 파일 검사 | `check_bench` |
| `fmt.rs` | `hbs fmt`: `hbs_script`의 표준 꼴로 저장, 또는 `--check` | `fmt`, `FmtCode` |
| `convert.rs` | `hbs convert <test.csv> <new.hbt> [--draft]`(꾸러미 CSVD, ADR 0056): 엄격한 변환이나 초안으로 새 파일을 없을 때만 만든다(`SaveBaseline::Absent`). 거절 줄, 초안의 요약 줄, 머리 `Timeout`을 읽었다는 줄(꾸러미 REV-CSV1, ADR 0066), 끝 코드 0·1·2 | `convert`, `ConvertCode`, `ConvertRequest`(`command.rs`) |
| `suite.rs` | 명령줄의 실행 묶음(꾸러미 SUITE-N2, ADR 0058): 묶음 파일을 한 번 읽어 프로필(묶음의 `duts`나 `--dut`)과 항목의 파일로 보통 명령을 짓는다. 묶음 파일은 그 읽기의 다이제스트를 싣는다. `SuiteDeclaresDuts`, `SuiteProfiles`, 빠진 `--dut` | `suite_command`, `SuiteStop` |
| `export.rs` | `hbs export`: 저장한 기록과 내용 주소의 입력을 읽어 JUnit, CSV, 줄 단위 CSV. 폴더 여럿은 `export_records`가 모두 메모리에 내보낸 뒤 이어 쓴다(JUnit `<testsuites>`, CSV 머리 행 하나. SUITE-N2). 기록과 입력 사본은 준 철자에서 지은 경로로 읽어, 읽기 실패의 글이 그 철자를 쓴다(입력 사본은 `{폴더의 부모}\inputs\{hex}`). 부모는 `parent_as_given`이 그 철자에서 짓는다(마지막 부분이 `.`나 `..`이면 `{폴더}\..`. 검토 BB3-FN의 F7, 꾸러미 BB3-FIX-FN. 앞에는 절대 경로를 썼다) | `export_record`, `Exported`, `parent_as_given` |
| `stage_three.rs` | 계약 52의 입구: 엔진 모드, 콘솔 실행, `pack`, `probe`, `safe`, 콘솔 신호. 엔진 모드의 끝 코드 `EngineCode`(`Closed` 0, `Errored` 2, `Unconfirmed` 4. 4는 꾸러미 FU3-ENG가 더했다) | `engine`, `engine_at`, `engine_stdio`, `run_console`, `pack_test`, `pack_enable`, `pack_list`, `probe`, `safe`, `ConsoleSignal`, `EngineCode` |
| `engine_control.rs`, `engine_control/serve_tests.rs` | 엔진 모드의 제어 소유자: 제어 통로를 읽고 답한다. 장비 답을 기다리지 않고 기록을 쓰지 않는다. 끝 코드는 `serve`(판단)와 `serving`(세션)이 나눠, 제어 상실과 내부 실패를 모두 한 판단 `Ending`에 모은다: 통로 고장, 심장박동 만료, 쥔 것(`holds`: 끝을 알리지 않은 실행, 열린 벤치 연결)이 끊겼는지, 끊긴 실행의 접힌 코드가 4인지. 단위 시험 `ending_tests`(꾸러미 FU3-ENG, main `5c76336`, 판정 J73·J75·J76). 세션의 차례마다 `Ending::turn`이 엔진이 실행을 쥐었는지를 적고, 실행을 쥔 차례의 내부 실패는 그 실행의 끝을 읽지 않은 것이라 4로 끝난다(앞에는 2. 꾸러미 FU3-FIX-C, main `c9fed135`, 리뷰 A-F6, 판정 J90). `serve_tests.rs`는 이 시험 실행 파일의 프로세스를 엔진으로 띄워 `serve`를 지나는 프로세스 시험 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`다(실행 갱신의 차례를 어기는 실행 일꾼). 콘솔의 `Engine control: Unavailable (Transport message: …)` 줄은 `hbs_rpc`의 `said`다. 꾸러미 BB3-FIX-FN(검토 BB3-FN의 F2·F13, 판정 J96의 2): 입력을 끝내는 제어 사건은 한 갈래에서 `lose`(그 상실을 `Ending`에 알림)를 지나고, 그 줄은 `loss_line`이 짓는다(`transport_words`가 전송의 글을 `Transport message: ` / `통신 원문: ` 뒤에 싣는다. 입력의 끝만으로 온 고장 `Ended(EndReason::Fault)`도 줄이 있고, 닫힘의 끝은 줄이 없다). 닫을 때 마지막 답의 영수증 실패(`finish_output`)는 버리지 않고 stderr 한 줄과 `output_failed`(2, 4가 먼저)로 센다. 답하지 않은 시작 동안의 상실은 그 시작의 답이 정한다: `Ending::awaiting`, `started`(실행 폴더가 생김: 끊긴 실행), `rejected`(폴더 전 거부: 쥔 것 없음. 답이 오지 않으면 쥔 것으로 친다) | `error_message_in`, `Ending`, `Ending::turn`, `holds`, `lose`, `loss_line`, `transport_words` |
| `engine_output.rs` | 엔진 모드의 stderr: 한도 있는 큐와 따로 도는 쓰기 스레드 | `EngineDiagnostics` |
| `run_bridge.rs`, `run_bridge/debug.rs`, `run_bridge/person.rs` | 제어 소유자와 실행 일꾼 하나 사이의 한도 있는 통신: 진행, 디버그 조작, 사람의 물음과 답 | 내부 |
| `monitor.rs` | 받은 관찰을 모니터 묶음으로 투영(벤치 연결과 시뮬레이션 실행이 함께 씀). 읽기를 계획하지 않는다 | 내부 |
| `machine.rs` | 호스트 전용 PC 저장의 증거, 장비 잠금의 수명, 고아 프로세스 찾기와 회복 | `MachineLocks`, `OrphanRecovery`, `SystemProcesses` |
| `permits.rs` | `hbs permit list`(읽기만)와, 엔진 모드의 `permit.manage`(`manage`: 목록과 거두기. 제어 소유자가 벤치 작업자를 거치지 않고 곧바로 답한다, 꾸러미 UXR-W3I) | `permit_list`, `PermitListFormat` |
| `probe_report.rs` | 나눠도 되는 탐침 사실(가린 장치) | `RedactedDevice`, `IdentityResult` |
| `console.rs`, `console/tests/flow.rs` | 네이티브 콘솔과 전원 알림을 엔진 안전 입력으로. 시험은 같은 신호를 주입한다 | 내부 |
| `output.rs` | stdout의 결과 줄: 다시 읽어 접은 기록의 투영, `ux.md` 3절의 고정 낱말. 실행 묶음의 기록은 마지막 줄 앞에 묶음의 줄(7.1절의 3a행, SUITE-N2). 테스트 줄 바로 뒤에 넘긴 슬롯마다의 `슬롯 시간 넘김` 줄(7.1절의 2f행, SLOT-N2) | 내부 |
| `text.rs` | `hbs run`과 `hbs fmt`가 stderr에 쓰는 메시지 표(바이트 계약) | 내부 |
| `diagnostic.rs` | stderr의 진단 줄과 파일 바이트의 사람 위치 | 내부 |
| `error.rs` | 결과 전에 멈춘 까닭과 종료 코드 | `CliError`, `exit_code` |
| `presentation.rs` | 프로세스 전체의 표시 언어 선택 | `label`, `is_english` |
| `reading.rs` | `hbs_files`의 판독기를 콘솔 언어의 한도 초과 낱말과 함께 | 내부 |
| `utc.rs` | 실행 폴더 이름의 `started_utc`. 날짜는 `hbs_schema::UtcTime`이 계산한다(꾸러미 UXR-T3) | 내부 |
| `link.rs`, `why.rs`, `intake.rs` | `hbs_link`의 `session`, `Why`, `intake`를 다시 내보냄. `intake.rs`에는 받기의 단위 시험이 있다 | |
| `link_schema.rs` | 고른 카탈로그 선언을 링크의 데이터 입력으로 투영 | 내부 |
| `reply.rs` | 답 해석에 줄 카탈로그 선언 고르기(해석 자체는 `hbs_link::reply`)와 그 단위 시험 | 내부 |
| `peer.rs` | 단위 시험 실행 파일 안의 시험 상대(`#[cfg(test)]`) | |
| `bench/mod.rs` | 벤치 세션이 함께 쓰는 것(기술 파일, 열기 검사, PC 잠금)과 `probe` | 내부 `probe` |
| `bench/layers.rs`, `bench/layers/tests.rs` | 벤치의 두 층(ADR 0057, 꾸러미 LB-N): 벤치를 쓰는 모든 길이 공용 층과 로컬 층을 한 번 읽고 합친다(`load`). 여는 장비의 잠금 키는 `connection.rs`의 `device_key` 하나가 짓고, 세션의 실행과 수동 요청은 `selection.rs`의 `same_bench`로 연결이 고정한 두 층과 견준다. 명령의 첫 줄 `hbs: 벤치 로컬 층: …`, 거부한 로컬 층의 진단 줄, 엔진이 받은 `bench_local`의 대조(`client_saw`, `bench_local_mismatch`), 근거의 출처(`source_of`), 기록 머리의 층(`recorded`), `쓸 수 없음(주소 없음)`의 글. 단위 시험이 곁의 파일에 있다 | 내부 `load`, `LoadedBench`, `Said` |
| `bench/selection.rs`, `bench/target.rs` | 장비를 열기 전에 벤치 바이트와 DUT의 모든 층을 고정, 열기 대상 설정 | 내부 |
| `bench/connection.rs`, `bench/bus_open.rs`, `bench/discovery.rs` | 고른 팩 드라이버 띄우기와 열기, 버스 열기 의도, 장비를 열지 않는 후보 조회 | 내부 |
| `bench/execute.rs` | 맞춘 계획이 고른 장비만 묶고 엔진에 세션을 준다 | `BenchPlan`, `execute` |
| `bench/drive.rs`, `bench/drive/commands.rs`, `bench/drive/live.rs` | 벤치 실행의 루프: 엔진 효과를 끝점으로, 코드 명령, 살아 있는 세션의 조작 | 내부 |
| `bench/interactive.rs`, `bench/service.rs` | 엔진 모드의 상주 벤치 일꾼(어댑터, 잠금, 하나뿐인 권한)과 한도 있는 세션 우편함 | 내부 |
| `bench/manual.rs`, `bench/manual_scope.rs` | 수동 요청 하나의 증거와, 사람이 넣은 범위를 레지스트리와 무장·가드 규칙에 대기 | 내부 |
| `bench/observation.rs` | 디스크에서 읽은 선언과 이 세션이 관찰한 것을 가르기, 보호의 되읽기 | 내부 |
| `bench/recovery.rs` | `hbs safe --bench`와 `bench.recover`: 끊긴 실행이 기록한 계획만 다시 실행 | `safe` |
| `packs/mod.rs` | 호스트의 팩 명령(저장 뿌리와 설치 경로는 명시 입력) | 내부 |
| `packs/testing.rs`, `packs/testing/tests.rs`, `packs/projection.rs`, `packs/command_test.rs`, `packs/command_vectors.rs` | `hbs pack test`: 선언한 스키마만 적합성 사례로, 코드 명령 팩의 프로토콜 적합성. 실행 드라이버의 `test_peer`는 `framing.kind`로 복호기를 고르고(`rsp_framing`, `test_peer`), RSP 가상 타깃이면 `hbs_plan::validate_rsp_peer`와 쌍둥이 모델 `projection::rsp_model`을 쓴다(꾸러미 REV-DBG-N). `testing/tests.rs`는 손 기준 `fixtures/s14/debugger/`의 시험이다. 메모리 벡터의 까닭은 콘솔 언어이고 연결 고장은 `hbs_link::command::Fault`의 `words`다(꾸러미 FU3-ENG). 카탈로그의 고장은 그 철자(`projection.rs`). 꾸러미 CALC-N2: 손 계산 벡터(`command_vectors.rs`가 파일을 사례로 읽고, 사례의 인자를 선언의 타입으로 읽고, 답을 철자로 견준다. `command_test.rs`가 형식 벡터 뒤에 한 연결에서 돌린다), 계산 명령의 형식 벡터는 그 명령의 첫 `outputs` 사례의 인자, 확인된 제품 자리의 팩은 허용 기록 없이(`pinned_for_test`) | 내부 |
| `packs/trust.rs` | `hbs pack enable`, `hbs pack dev`(같은 확인에 개발 중 기록, 프로젝트 자리만), `hbs pack disable`(그 팩의 허용을 모두 거둠)과 `hbs pack list`: 사람의 확인, 신뢰 기록. `pack list`는 대응표가 있는 선택된 팩의 줄 아래에 대응표 줄(명령 수, 바깥 타입과 그것을 주는 팩, `map_line`, 꾸러미 REV-CSV1)을 쓴다. `pack list <폴더>`는 위의 프로젝트를 찾기 전에 `given_folder`가 그 경로가 폴더인지 보고, 아니면(없는 경로, 파일) `쓸 수 없음(폴더 없음)` / `Unavailable (No such folder)`로 아무것도 쓰지 않고 2다(검토 BB3-FN의 F8, 꾸러미 BB3-FIX-FN. 앞에는 프로젝트 안의 없는 폴더가 부모 프로젝트의 팩을 0으로 보였다) | 내부 `given_folder` |
| `packs/management.rs`, `packs/management/tests.rs` | 엔진 모드의 팩 관리자: 게시와 신뢰 변경, 실린 템플릿을 프로젝트에 두기(`template`), 허용 뒤 바뀐 파일의 목록(`changes`), 적합성 시험(`test`)(꾸러미 UXR-W3H, UXR-W3O). 기대 다이제스트(`expected_digest`)를 견주고(`stated`, `mismatch`), zip은 `from_archive`가 준비 폴더로 풀어 같은 길(`act`)로 검사·설치한 뒤 준비 폴더를 지운다(ADR 0060) | 내부 |
| `packs/install.rs` | `hbs pack digest`와 `hbs pack install --expect`: 폴더의 팩 다이제스트나 zip의 SHA-256을 짓고 견준 뒤 `management::apply`로 검사와 설치 | 내부 |
| `packs/next_step.rs`, `packs/next_step/tests.rs` | 팩 거부의 다음 할 일(꾸러미 REV-HINT, 리뷰 R-11): 까닭 뒤의 `· 다음 할 일: …`. 글은 `hbs_schema::next_step`에 있고(꾸러미 PKG-HINT-G, 팩 관리자와 함께 쓴다) 이 모듈은 거기에 경로의 글과 매니페스트의 인터프리터를 넘긴다. 실제 팩 자리(받은 사용자 자리의 `<id>\<판>`, `hbs_files::project_pack_place`, 모르는 프로젝트는 꼴)와 있는 명령(`pack digest`, `pack install --expect`, `pack enable`, `pack dev`, `pack test`, 선언한 인터프리터의 `--interpreter`). `trust.rs`(`place`, `enable_inner`), `command_test.rs`(`pinned_for_test`), `management.rs`(`act`)가 부른다 | 내부 |
| `packs/command.rs`, `packs/command/host.rs`, `packs/command/values.rs` | 실행의 코드 명령 호스트 하나(벤치와 시뮬레이션이 함께 씀): 팩마다 연결, 콜백을 엔진 입력으로, 값 검사. 계산 명령(꾸러미 CALC-N1)의 콜백은 호스트가 `computed_command`로 거부하고, 계산 출력은 그 호출의 타입으로 읽어 엔진이 받은 순간을 붙이며, 실패의 `detail`은 엔진에 주는 원인의 글이 된다. 엔진과 기록에 주는 고장의 글은 `Fault::detail`이라 바이트가 앞과 같다(`values.rs`의 `run`, `invoked`, `finished_on`, 꾸러미 FU3-ENG). 인코딩하지 못한 값의 고장은 `hbs_link`의 `Fault::unencodable`을 부른다(꾸러미 BB3-FIX-FN: 이 파일의 사본을 지웠다) | 내부 |
| `fixtures/console_tests.rs`, `fixtures/protection_tests.rs`, `fixtures/late_observation_tests.rs` | 단위 시험 파일(`#[path]`로 `console.rs`, `bench/observation.rs`가 포함. 늦은 사다리 결과의 관찰은 꾸러미 ENG-LATE). `fixtures` 기능 모듈이 아니다. `fixtures/stall_tests.rs`는 위 `session.rs`의 줄 | |

**입구.** 라이브러리 함수가 하위 명령마다 하나다(위 표). 시험은 실행 파일 대신 이 함수를 같은 프로세스에서 부르기도 한다(`tests/check/calls.rs`, `tests/fmt/calls.rs`, `tests/convert/mod.rs`). 설치 배치는 `Install::beside`, 한도는 `HostLimits`.

**주의.**

- `hbs_link`를 링크하는 유일한 크레이트다(DR-4). 장비 호출은 엔진의 가드가 만든 `CheckedCall`을 `hbs_link`가 보낸다. 이 크레이트에는 원시 연결도 호출 길도 없다(`tests/link/mod.rs`가 소스를 훑는다).
- `hbs_rpc::end_recorded`를 부르는 유일한 크레이트다(`machine.rs`의 고아 회복). 엔진은 `Cooperative`, 어댑터와 시뮬레이터는 `SafeOnEof`로 띄운다.
- `Win32_UI_WindowsAndMessaging`은 전원 알림용이다. 창을 앞으로 가져오거나 입력을 합성하지 않는다(`no-window-control`).
- 실장비 연결과 무장은 안전 관문 뒤에 있다(`AGENTS.md` 3절). 시험의 벤치는 `hbs_testkit`의 루프백 바이트 상대, 재생 상대, 시험용 저장 뿌리뿐이다. 실제 `hbs.exe`로 이 PC의 저장소에 쓰는 시험은 없다(`tests/fx_cli2/permits.rs` 머리).
- 스레드: `engine_control.rs`, `engine_output.rs`, `bench/interactive.rs`, `bench/service.rs`, `peer.rs`(시험).
- `#[path]`로 다른 자리의 파일을 단위 시험으로 넣는 곳이 있다: `bench/mod.rs`(`tests/gate/rehearsal.rs`), `packs/projection.rs`(`tests/pack_projection/mod.rs`), `bench/observation.rs`(`src/fixtures/protection_tests.rs`, `src/fixtures/late_observation_tests.rs`), `console.rs`(`src/fixtures/console_tests.rs`, 그 안에서 `src/console/tests/flow.rs`), `session.rs`(`src/fixtures/stall_tests.rs`). 이 파일들을 옮기면 그 `#[path]`도 바뀐다.
- 메시지의 글(`text.rs`, `load_text.rs`, `output.rs`)은 바이트 계약이다. 고치면 [hbs_cli.md](../../interfaces/hbs_cli.md)의 표와 시험이 함께 바뀐다(계약 변경).
- `Install::templates`는 `hbs.exe` 곁의 `templates` 폴더를 가리킨다. 기준 트리에서 이 함수를 부르는 것은 시험(`tests/surface/stage_three.rs`)뿐이다.
- `testBins.map`: `hbs_simhost`, `hbs_testkit`, `hbs_driver_std`, `hbs_driver_t32`, `hbs_driver_gdb`(RSP 적합성 시험이 띄운다. 주도 세션의 정책 조정 `8d66467`, 판정 J195·J197), `hbs_adapter`, `hbs_cmd_calc`.

**시험.** 대상 `tests/hbs_cli.rs`와 모듈 폴더 쉰넷(꾸러미 CSVD가 `convert`를, SLOT-N2가 `slot_run`을 더했다. `pack_projection`은 `packs/projection.rs`가 `#[path]`로 넣는 단위 시험이라 따로다). 무리:

| 무리 | 폴더 | 보는 것 |
|---|---|---|
| 명령줄과 실행 파일 | `args`, `binary`, `exit`, `install`, `limits`, `surface`, `stage_options` | `parse_args`의 표, 사용법 오류, 종료 코드, 설치 배치 |
| 적재, 검사, 계획, 정리, 변환, 계산 | `load`, `check`, `fmt`, `convert`, `headers`, `results`, `calc` | 적재 오류, `check`·`plan`의 수용, `fmt`의 파일 일, `convert`의 인자와 엄격한 변환·초안(꾸러미 CSVD), 기록 머리 |
| 시뮬레이션 실행 | `scenarios`(실제 `hbs-sim.exe`와 재생 상대), `streams`, `run_digests`, `slot_run`, `suites`(실행 묶음, 꾸러미 SUITE-N1·N2) | 1·2단계 시나리오의 결과 줄과 기록, 스트림 받기, 실행 입력 다이제스트, 슬롯이 든 테스트를 실제 `hbs.exe`와 시뮬레이터로 끝까지(꾸러미 SLOT-N2: `fixtures/s13/slot/csv/d_same_slot.hbt`와 프로필 `gw`·`gw_late`) |
| 링크와 관문 | `link`, `gate`, `machine_host` | 원시 호출 없음, 답 해석, 다시 열기, 고아와 충돌 |
| 벤치와 엔진 모드 | `bench_run`, `control`, `demo_v2`, `pack_commands`(`pkx.rs`, `hint.rs`), `ahead`(`pack_commands/ahead.rs`: 혼자 도는 적합성 사례의 모듈, 꾸러미 GATE-SPLIT. `pack_commands/`의 `shipped.rs`(제품 팩·템플릿마다 한 사례, 꾸러미 LOAD-7)·`rsp.rs`(RSP 디버거 템플릿)·`external.rs`와 `fx_conf/mod.rs`, `calc/product.rs`, `bench_run/interactive/conformance.rs`를 묶는다), `pack_projection`, `conformance_data`, `lb_n`(벤치의 두 층, 꾸러미 LB-N) | 루프백 상대와 실제 표준 드라이버로 하는 벤치 실행, 제어 통로, 팩 명령, 템플릿과 벡터의 다이제스트 |
| 수정 꾸러미의 회귀 | `fx_*` 스물하나, `bb_fn`, `bb3_fn`, `aic_cli`, `export` | 판정마다의 고친 동작(이름이 그 꾸러미다). `bb3_fn`(꾸러미 BB3-FIX-FN)은 실제 `hbs.exe`로 마지막 답을 쓰지 못한 엔진(2), 폴더 전에 거부된 시작 뒤 입력의 끝(0), 잘린 마지막 줄(stderr 한 줄과 0), UTF-8이 아닌 제어 줄의 16진(` · ` 뒤), `hbs help extra`, 읽지 못한 `hbs export`의 준 철자 경로를 본다 |
| 공용 | `support` | 경로, 설치 배치, 프로젝트 파일. `support/lease.rs`의 `Lease`가 제어 쪽 심장박동(0.5 s 간격, 엔진의 3 s 기한)의 하나뿐인 도움이다(꾸러미 BB3-FIX-FN이 `tests/` 일곱 곳의 사본을 모았다. 첫 박동은 곧바로다). `hbs_engine_client`의 `tests/real/mod.rs`에 사본 하나가 남았다(판정 J100) |

- 실행이나 열린 벤치를 기다리는 프로세스 시험의 제어 쪽은 앱처럼 0.5 s마다 심장박동을 제때 보낸다(진행 사건이 이어져도, 답이나 상대의 바이트를 기다리는 동안에도. `tests/control`, `tests/fx_stop`, `fx_pause`, `fx_start`, `fx_ask2`, `fx_live`, `fx_simmon`, `tests/gate/rehearsal.rs`, `tests/bench_run/interactive`의 `Client::journal_line`과 `Client::received`). 심장박동 만료를 보는 사례만 보내지 않는다. 기록을 쓰지 못해 세션이 스스로 끝나는 사례는 `Client::until_closed`로 닫힘을 본 뒤 입력을 닫는다. 데모 팩의 응답 기한 200 ms에 기대는 `recovery` 셋은 그 기한을 늘린 복사본(`Case::patient_driver`)으로 돈다(꾸러미 FU3-ENG, [hbs_cli.md](../../interfaces/hbs_cli.md)의 「꾸러미 FU3-ENG」).
- 사건이 정하는 시험(꾸러미 FU3-FIX-C, main `c9fed135`, 리뷰 C-F5~C-F8, [hbs_cli.md](../../interfaces/hbs_cli.md)의 「꾸러미 FU3-FIX-C」). `tests/control`의 `lost_control`은 입력을 곧바로 닫는 사례 밖에서는 입력의 끝 사례도 심장박동 사례도 시뮬레이터의 준비 줄까지 심장박동을 제때 보내고, 심장박동 사례는 그 뒤에 보내지 않는다(앞에는 심장박동 사례가 처음부터 보내지 않았다). `an_unread_control_pipe_cannot_block_the_run_safety_worker`의 입력은 첫 요청이 엔진이 모르는 메서드(그 바이트 그대로의 답이 파이프보다 크다)이고 그 뒤는 실행을 쥔 동안 `busy`로 거부되는 `engine.shutdown`이며, 요청마다 심장박동이 따른다. 그래서 엔진이 받기 큐(사건 16개, `hbs_rpc::EVENT_CAPACITY`)를 따라가고 세션은 보내기 큐가 차서(`output_failed`) 끝난다. `tests/bench_run/interactive.rs`의 `Client::journal_line(path, awaited, matches)`는 기다리는 줄의 이름 `awaited`를 받고, `JOURNAL_WAIT`(= `support::PROGRAM.case`, 60 s) 안에 그 줄이 오지 않으면 일지 경로와 그 이름으로 실패한다.
- 판정을 제품의 기한이 정하는 적합성 시험(`hbs pack test`의 `tests/pack_commands`, `tests/fx_conf`)은 `support::supervised_alone`(`hbs_testkit::supervise_alone`)으로 같은 시험 프로세스의 다른 감독된 사례 없이 혼자 돈다(꾸러미 FU3-CONF, main `baf777ae`, 판정 J82·J83). 제품 팩과 템플릿의 적합성은 팩마다 한 사례다: `tests/pack_commands/shipped.rs`의 `ahead::shipped::<팩>_…` 아홉, 각자 혼자(꾸러미 LOAD-7, main `906ec4c`, 판정 J186. 앞의 한 사례 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`를 나눴다).
- 실시간에 기대던 시험(꾸러미 LOAD-5, LOAD-6, [hbs_cli.md](../../interfaces/hbs_cli.md)의 그 절): 시뮬레이터의 멈춤은 위 `session::stall_tests`가 `Host::pace`로 보고, 연습 상대는 머리 지시 `! ready`(`hbs_testkit`의 `DIRECTIVE_READY`)의 일지 줄 `# ready`를 기다린 뒤 요청을 보내며, 데모 팩 200 ms에 기대던 `bench_run` 사용자는 응답 기한을 늘린 복사본(`Case::patient_driver`)으로 돈다. 남은 실시간 경계(제품 상수: 호출 5 s, 재시작 5 s, 심장박동 3 s, 외부 명령 5 s)의 실패 셋(gdb의 잘린 답, std 터널 사례의 팩 `reply_timeout`, `bench_run::interactive::callback_faults`)은 꾸러미 LOAD-10의 몫이다(판정 J196).

fixture 폴더: `fixtures/s1`~`s5`, `s7`~`s10`, `s13/slot`과 `templates/`. 제품 팩 자리는 `hbs_files::fixtures::product_place()`로 받는다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_cli --all-features`(먼저 `testBins.map`의 실행 파일을 짓는다), 그리고 `hbs_engine_client`, 앱의 `hbstudio` 시험.

## hbs_simhost

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_simhost` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs-sim.exe`(진입점 `src/main.rs`), `hbs-sim-faults.exe`(시험 전용, `src/bin/hbs-sim-faults/main.rs`) |
| 계약 | 44의 호스트 몫과 24·44의 넓힘: [hbs_sim.md](../../interfaces/hbs_sim.md) 17~27절(호스트), 28~31절(3단계 결함 모드, EOF의 안전 계획, 서빙의 넓힘). 쌍둥이 자체는 [hbs_sim](pure.md#hbs_sim) |
| 책임(설계 11장) | 시뮬레이터 호스트 |
| `src` | 13 파일, 3451줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench), [hbs_sim](pure.md#hbs_sim). IO: `hbs_rpc`, `hbs_wire`, `hbs_files`. 외부: `futures`(실행기). `hbs_adapter`에는 의존하지 않는다(`layers.json`은 허락한다). 쓰는 크레이트는 없다. `hbs_cli`, `hbs_link`, `hbs_engine_client`, `hbstudio`의 시험이 실행 파일을 쓴다(`testBins.map`).

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-sim` | `src/main.rs` | 넷씩 묶은 `--input <종류> <다이제스트> <경로>`. 종류는 `type`(하나 이상), `units`(많아야 하나), `dut`(프로필 사슬, 잎이 먼저, `PROFILE_CHAIN_MAX`까지), `sim`(모델, 많아야 하나)의 차례다. 그 밖은 사용법 오류(종료 2) | `hbs.exe`의 시뮬레이션 실행(`hbs_cli`의 `run.rs`, `session.rs`)과 `hbs pack test`의 쌍둥이(`packs/testing.rs`) |
| `hbs-sim-faults` | `src/bin/hbs-sim-faults/main.rs` | `hbs-sim`과 같다. 실행 파일 곁의 결함 계획 `<파일 이름>.faults`를 읽고 일지 `<파일 이름>.journal`을 쓴다 | 시험만. 시험이 설치 배치에 `hbs-sim.exe`라는 이름으로 놓는다. 제품 설치에 들지 않는다 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 두 실행 파일의 라이브러리 | `host`, `fault_host` |
| `main.rs` | `hbs-sim.exe`: 인자를 `host`에 넘기고 그 종료 코드로 끝낸다. 결함 계획을 읽지 않는다 | |
| `bin/hbs-sim-faults/main.rs` | `hbs-sim-faults.exe`: 결함 계획을 가진 같은 호스트 | |
| `args.rs` | 인자 벡터의 해석 | `parse`, `Inputs`, `Input`, `Kind`, `UsageError` |
| `start.rs` | 시작: 입력을 다이제스트에 대어 정확한 바이트로 읽고, 단위 표, `hbs.exe`와 같은 크레이트로 복호, 프로필 사슬, 레지스트리와 세계, 레지스트리 다이제스트. 첫 실패에서 멈춘다 | `session`, `StartError` |
| `serve.rs` | stdin과 stdout으로 묶음 A·B를 서빙: 사건을 하나씩, 요청마다 답 하나(그 앞에 그 요청이 낳은 `device.event`), credit이 있을 때만 메시지 | `serve`, `policy`, `Ended` |
| `session.rs`, `session/eof.rs` | 세션 상태와 요청마다의 답(22절의 검사 차례), stdin의 끝과 전송 실패 뒤의 저장된 안전 계획 | `Session`, `Answer`, `Reply`, `eof_safe` |
| `stream.rs` | 세션의 구독과 `device.event` 메시지 | `Streams`, `Outgoing`, `NewSubscription` |
| `text.rs` | 사람에게 보이는 글(거절의 `detail`, stderr 줄). 계약이 아니다 | `one_line`, `bounded_detail` |
| `faults.rs`, `faults/decode.rs` | 결함 시뮬레이터의 시작 몫: 곁의 계획 파일 읽기와 적용, 닫힌 판 있는 문법 | `read_plan`, `apply`, `FAULTS_SUFFIX`, `JOURNAL_SUFFIX` |
| `safety.rs` | 안전 결과와 결함 시뮬레이터의 덧붙이기 일지 | `Journal` |

**입구.** `hbs_simhost::host`(제품), `hbs_simhost::fault_host`(시험). 둘 다 프로그램 이름을 뺀 인자를 받고 종료 코드를 돌려준다.

**주의.**

- 쌍둥이 쪽은 기술 파일을 해석하지 않는다(DR-6). `api` 규칙 `twins-no-descriptor-parsing`이 `hbs_bench::descriptor`, `hbs_bench::template`, 그 fixture, `hbs_files::LoadedDescriptor`, `hbs_files::load_registry`를 시험까지 막는다. `reach` 규칙이 드라이버 크레이트를 막는다.
- 시간은 가상이다. 쌍둥이는 기다리지 않고, 답을 기다리는 한도는 `hbs.exe` 쪽(`HostLimits`)에 있다.
- 시뮬레이션 통과는 드라이버를 증명하지 않는다(I13).
- 제품 호스트는 결함 계획을 읽지 않는다. 결함 길은 `hbs-sim-faults.exe`만 탄다([hbs_sim.md](../../interfaces/hbs_sim.md) 28.5절).
- `testBins.map`: `hbs_testkit`.

**시험.** 대상 `tests/hbs_simhost.rs`와 `start`, `session`, `streams`, `bundle_b`, `twins`, `ends`, `faults`(`execution`, `safety`), `transcripts`, `reissues`, `premises`, `stage_two_premises`, `support`(`sessions`). 실제 시뮬레이터를 감독기 아래 띄우고 사건(답, stdin의 끝, 종료)으로 몬다. fixture 폴더: `fixtures/s2`(1단계 대화록 대신 다시 낸 `a_<id>`)와 `conformance/debugger@1.vectors`. 1단계 프로필과 타입의 바이트는 `hbs_bench`, `hbs_catalog`의 fixture로 받는다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_simhost --all-features`, 그리고 `hbs_cli`, `hbs_link`, `hbs_engine_client`.

## hbs_driver_std

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_driver_std` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs-driver-std.exe`, 진입점 `src/main.rs`(라이브러리 없음) |
| 계약 | 35(기술 파일 모델과 템플릿 언어)의 드라이버 몫: [hbs_driver_std.md](../../interfaces/hbs_driver_std.md). 기술 파일의 모델은 [hbs_bench](pure.md#hbs_bench) |
| 책임(설계 11장) | 기술 파일 실행기 |
| `src` | 12 파일, 4265줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_catalog](pure.md#hbs_catalog), [hbs_bench](pure.md#hbs_bench). IO: `hbs_files`, `hbs_wire`, `hbs_adapter`, `hbs_transport`. 쓰는 크레이트는 없다. `hbs_cli`, `hbs_link`의 시험이 실행 파일을 쓴다.

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-driver-std` | `src/main.rs` | `--descriptor <상대 경로> --manifest <상대 경로>`, 각각 한 번. 작업 폴더가 기준이다 | `hbs.exe`(벤치 실행, `hbs pack test`, 엔진 모드의 벤치). 자리는 `hbs.exe` 곁(`Install::driver_std`) |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `main.rs` | 적재, 신원, `hbs_adapter::serve`. 적재 실패도 프로토콜 답 하나로 | |
| `load.rs` | 인자, 나열된 팩 바이트와 선언한 타입. 의미 검증은 호스트에 남는다. 읽지 못한 글은 `Debug` 꼴이 아니다(꾸러미 FU3-ENG, main `5c76336`): 매니페스트는 `manifest read: ` 뒤에 `InputError::message_in`의 글(`<경로> · <크기와 한도의 글>`이나 `<경로> · OS message: <원문>`), TOML이 아니면 `TomlError::message_in`, 디코더의 발견은 `<종류> <시작>..<끝>: <메시지>`, 나열한 파일은 `<파일>: <까닭>`. 드라이버는 언어를 고르지 않아 영어다. `type declarations: {:?}` 하나는 남았다. TOML이 아닌 나열한 파일의 글 `<파일>: TOML syntax <시작>..<끝> · parser message: <메시지>`(해석기가 범위를 주지 않으면 자리 없음)는 도움 함수 `syntax`가 짓고, 단위 시험은 손으로 지은 값만 쓴다(해석기를 돌리지 않는다. 꾸러미 FU3-FIX-C, main `c9fed135`, 리뷰 C-F23) | `arguments`, `load`, `Loaded` |
| `driver.rs` | 드라이버: `hbs_adapter`의 `Device` 구현, 열기와 제어 | `Driver` |
| `config.rs` | 주소와 설정을 명시적으로 고르기(짐작한 전송이나 암묵의 시리얼 값 없음) | `OpenConfig`, `Address`, `open` |
| `action.rs` | 고른 끝점, 멤버, 선언한 데이터 타입만 묶기 | `Action`, `Reply` |
| `template.rs` | 응답 전체를 선언한 부분에 맞추기. 두 가지로 갈라지면 모호함으로 드러낸다 | `send`, `reply`, `MAX_BYTES` |
| `format.rs` | 값의 정확한 철자(자르기, 반올림, 재시도 없음) | `hex`, `spell`, `parse` |
| `frame.rs` | 계약 35의 프레임과 검사합(CRC, MBAP) | `crc`, `wrap`, `decode_reply`, `MBAP_BYTES`, `MAX_PDU` |
| `register.rs` | 레지스터의 정확한 이진 철자(계약 35의 32.3.1) | `spell`, `read`, `spell_integer`, `read_integer` |
| `slcan.rs` | LAWICEL SLCAN 프레임 | `bus_frame`, `validate` |
| `io.rs` | 열린 채널마다 IO 소유자 하나, 작업, 취소, 터널 상대. 부분 진행 뒤에 다시 보내지 않는다 | `Handle`, `Job`, `Port`, `DEVICE_QUEUE_MAX`, `SLICE` |
| `worker.rs` | 장치마다의 루프: 안전 요청의 FIFO, Modbus TCP 번호 매기기 | `Worker` |

**입구.** 실행 파일뿐이다. 시험은 프로세스를 띄워 프로토콜로 말한다.

**주의.**

- 장비 통신은 `hbs_transport`를 거친다. 시험은 포트를 열지 않는다. 바깥 바이트 상대는 `hbs_testkit`의 127.0.0.1 루프백뿐이다(`tests/runtime/modbus_tcp.rs` 머리).
- `main.rs`가 `#[cfg(test)]`와 `#[path]`로 `tests/codecs/mod.rs`를 단위 시험으로 넣는다(라이브러리가 없어서 통합 시험은 코덱을 부를 수 없다).
- 스레드: `io.rs`.
- 실린 템플릿은 모두 `템플릿(미검증)`이다. 적합성 통과는 자기 시뮬레이션과의 일치이고 실장비 검증이 아니다([conformance.md](../../interfaces/conformance.md) 6절).
- `testBins.map`: `hbs_testkit`.

**시험.** 대상 `tests/hbs_driver_std.rs`와 `runtime`(`shipped`, `modbus_tcp`, `relay_eof`, `slcan`. 꾸러미 LOAD-9가 팩 사본이나 드라이버 세션마다 한 사례로 나눴다: `shipped.rs`의 `runtime::shipped::<팩>_initializes_with_exact_bytes_and_rejects_a_wrong_digest` 다섯이 앞의 `five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest`를, `relay_eof`의 둘이 `ascii_and_hex_eof_finish_all_eight_channels_…`를 대신한다. [hbs_driver_std.md](../../interfaces/hbs_driver_std.md)의 「꾸러미 LOAD-9」), `startup`(`data/startup.lines`), 단위 시험 `codecs`(`modbus_tcp`, `registers`). fixture 폴더: `fixtures/s3`, `s4`, `s9`, `packs/std`, `templates/`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_driver_std --all-features`, 그리고 `hbs_cli`, `hbs_link`.

## hbs_driver_gdb

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_driver_gdb` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs-driver-gdb.exe`, 진입점 `src/main.rs`(라이브러리 `src/lib.rs`) |
| 계약 | 40: [hbs_driver_gdb.md](../../interfaces/hbs_driver_gdb.md) |
| 책임(설계 11장) | GDB RSP 드라이버 |
| `src` | 5 파일, 1848줄 |

**의존.** 순수: [hbs_schema](pure.md#hbs_schema), [hbs_bench](pure.md#hbs_bench), [hbs_catalog](pure.md#hbs_catalog). IO: `hbs_wire`, `hbs_files`(`executable_pack`, `debugger_layout`), `hbs_adapter`, `hbs_transport`. 쓰는 크레이트는 없다.

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-driver-gdb` | `src/main.rs` | 없음(인자가 있으면 거절). 작업 폴더의 팩 파일을 읽고, 실행 중인 파일이 그 팩이 나열한 네이티브 드라이버일 때만 돈다 | `hbs.exe`가 디버거 팩의 실행 드라이버로 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 한도 있는 RSP 프레임(검사합은 이스케이프를 포함한 보낸 바이트) | `encode_packet`, `decode_packet`, `FrameError`, `MAX_PACKET_BYTES`, `layout` |
| `session.rs` | all-stop RSP 세션: ACK는 전송의 증거, 확인한 정지 패킷만 대상 상태를 바꾼다, 잃은 답에 재시도 없음. 정지에서 잃은 질의 뒤의 안전 detach(`safe_detach`, 꾸러미 REV-DBG-N) | `Session`, `State`, `Stopped`, `Reset` |
| `backend.rs` | 열린 디버거마다 RSP 세션 하나. 제어가 IO 일꾼의 세션을 잡지 않고 읽기를 취소한다. 적합성 터널의 채널 `TunnelChannel`과 `tunnel.read`(REV-DBG-N) | `Backend` |
| `target.rs` | 대상의 표현은 선언한 열기 인자에서만. 길은 TCP 또는 적합성 터널(`Route`) | `Target`, `Route`, `open` |
| `main.rs` | 팩 파일 읽기, 신원, `hbs_adapter::serve` | |

**입구.** 실행 파일이 첫째다. 라이브러리의 `encode_packet`, `decode_packet`, `session::Session`은 시험(`tests/framing.rs`)과 `backend.rs`가 쓴다.

**주의.** 스레드: `session.rs`. 시험의 GDB 상대는 `hbs_testkit`의 루프백 상대다(실제 GDB 서버나 대상 없음). 전송과 적합성의 범위는 [hbs_driver_gdb.md](../../interfaces/hbs_driver_gdb.md)다.

**시험.** 대상 `tests/framing.rs`와 `native`(`conformance/debugger@1.vectors`의 첫 벡터만 읽는다. RSP 교환의 결함은 결함마다 한 사례다: `a_refused_rsp_read_…`, `a_lost_rsp_read_…`, `a_cancelled_rsp_wait_…`, `a_disconnected_rsp_read_…`, 꾸러미 LOAD-9), `template`(디버거 팩 템플릿 `templates/rsp_debugger/`의 매니페스트와 빈 배치, 파일 넷, 그 폴더에서 나열된 이름으로만 시작하는 것, 꾸러미 ONB-2·REV-DBG-N). 템플릿에 대고 도는 적합성은 `hbs_cli`의 `tests/pack_commands/rsp.rs`다. fixture 폴더: `fixtures/s3`, `s5`(`s5/debugger/`), `conformance/debugger@1.vectors`, `templates/rsp_debugger/`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_driver_gdb --all-features`.

## hbs_driver_t32

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_driver_t32` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs-driver-t32.exe`, 진입점 `src/main.rs`(라이브러리 `src/lib.rs`) |
| 계약 | 40: [hbs_driver_t32.md](../../interfaces/hbs_driver_t32.md) |
| 책임(설계 11장) | TRACE32 드라이버 |
| `src` | 5 파일, 1045줄 |

**의존.** `hbs_driver_gdb`와 같다(순수 셋, `hbs_wire`, `hbs_files`, `hbs_adapter`, `hbs_transport`). TRACE32 Remote API는 `hbs_transport::t32`가 적재한다.

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-driver-t32` | `src/main.rs` | 없음. `hbs-driver-gdb`와 같은 팩 확인 | `hbs.exe`가 디버거 팩의 실행 드라이버로 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | `T32_GetState`가 보고한 상태(bootstall은 멈춤의 확인이 아니다). 정수에서 상태로는 `From<i32>`이다. 시험만 부르던 `state_result`는 꾸러미 FU-ENG이 거뒀다(main `6ca81d7`) | `DebuggerState` |
| `backend.rs` | 연결과 끊기, 제어 확인, 표본 | `Backend`, `Control`, `Opened`, `connect`, `disconnect` |
| `operations.rs` | 호출 하나: 주소, 폭, 마스크, 바이트 차례를 확인한 읽기와 쓰기, 관찰 | `invoke` |
| `target.rs` | 선언한 열기 인자에서 대상 | `Target`, `open` |
| `main.rs` | 팩 파일 읽기, 신원, `hbs_adapter::serve` | |

**입구.** 실행 파일이 첫째다. 라이브러리의 `DebuggerState`(`DebuggerState::from`)는 `operations.rs`가 쓰고, `tests/states.rs`의 첫 시험이 같은 `DebuggerState::from`을 본다. 상태 코드가 0이 아닌 질의는 `hbs_transport::t32::RemoteApi::state`가 out 인자를 읽기 전에 `ApiError::Status`로 끝낸다(꾸러미 FU-ENG, main `6ca81d7`).

**주의.** 시험의 TRACE32는 `hbs_testkit`의 cdylib 대역(`hbs_testkit.dll`, `t32_standin.rs`)이다. 벤더 DLL을 열지 않는다. 구현한 호출과 범위는 [hbs_driver_t32.md](../../interfaces/hbs_driver_t32.md)의 "구현한 호출과 범위" 절이다.

**시험.** 대상 `tests/states.rs`와 `native`(DLL 결함 넷, 호출 오류 넷, EOF의 저장한 halt 세 세션, ELF 셋이 저마다 한 사례, 꾸러미 LOAD-9), `template`(디버거 팩 템플릿 `templates/t32_debugger/`의 매니페스트, 빈 배치와 다이제스트가 아닌 자리 표시, 시험용 DLL의 다이제스트를 적은 템플릿이 열리는 것, 꾸러미 ONB-2. 그 시험은 LOAD-9가 셋으로 나눴다). fixture 폴더: `fixtures/s3`, `s5`, `conformance/debugger@1.vectors`, `templates/t32_debugger/`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_driver_t32 --all-features`.

## hbs_cmd_calc

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_cmd_calc` |
| 계층 | 실행 파일(창 없음) |
| 실행 파일 | `hbs-cmd-calc.exe`, 진입점 `src/main.rs`(라이브러리 없음) |
| 계약 | 39의 넓힘(P2-C): [hbs_catalog.md](../../interfaces/hbs_catalog.md#계산-코드-명령-팩-calc-계약-변경-p2-c-adr-0059) 「계산 코드 명령 팩 `calc`」, 묶음 D [hbs_wire.md](../../interfaces/hbs_wire.md) 32절과 「P2-C」, [ADR 0059](../../adr/0059-calc-code-commands.md) |
| 책임(설계 11장) | 제품 팩 `calc`의 계산 코드 명령 프로그램: 묶음 D를 stdio로 말하고 인자만으로 값을 낸다 |
| `src` | 5 파일, 1635줄 |

**의존.** `hbs_schema`(`Decimal`, `Quantity`, 제품 단위표), `hbs_rpc`(`serve_stdio`), `hbs_wire`(묶음 D와 `initialize`의 코덱, 인자의 읽기 `arg_from_wire`, 값의 철자 `value_to_wire`), `futures`(`block_on`), `regex`(이 크레이트에만, 기능 `std`·`unicode-perl`·`unicode-case`). 계층 규칙 9: 장비, 엔진, 링크, 저장소, 모델, UI 크레이트에 닿지 않는다(`layers.json`의 reach 규칙). 쓰는 쪽: 없다(실행 파일). `hbs_cli`의 시험이 그 실행 파일을 쓴다(`testBins.map`).

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-cmd-calc` | `src/main.rs` | 없음 | `hbs.exe`가 제품 팩 `calc`의 코드 명령 프로세스로(`hbs_cli`의 `packs/command/host.rs`, `hbs pack test`의 `packs/command_test.rs`). 팩 폴더 `packs\calc\`의 `bin\` |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `main.rs` | `serve::run`의 종료 코드로 끝난다 | |
| `serve.rs` | stdio의 묶음 D: `initialize`(프로토콜 1, 한 번, 받은 `manifest_sha256`을 돌려줌), `command.run`(결과 `done`과 출력 `value` 하나, 또는 `failed`와 `detail`), 그 밖의 거부(오류 답 `rejected`·`unsupported`와 까닭 글). 요청마다 답을 다 쓴 뒤 다음을 받는다. stdin EOF면 0, 연결이 깨지면 1과 stderr 한 줄 | `run` |
| `calc.rs` | 명령 열둘: 선언대로 인자 읽기(`Args`: `quantity`는 그 단위의 차원, `like:a`는 `a`의 차원, 제품 단위표의 단위만), 계산, 닫힌 까닭 여덟 | `run`, `Failure`, `Refusal`, `Stop` |
| `number.rs` | 정규형 철자, 유효숫자 12자리 짝수 쪽 반올림의 나눗셈(긴 나눗셈, `u128` 안), 캡처한 수(앞자리 0, 12자리 반올림)와 정수(십진·16진) | `canonical`, `quotient`, `read_number`, `read_int`, `Base`, `SIGNIFICANT` |
| `pattern.rs` | 정규식: 크기 한도 `PATTERN_SIZE_MAX`(1 MiB) 안의 컴파일, 어디든 맞음, 캡처 무리 하나의 첫 맞음 | `compile`, `matches`, `captured`, `PATTERN_SIZE_MAX` |

**입구.** 실행 파일이 하나뿐이다. 명령 하나를 고치려면 `calc.rs`의 `run`의 갈래와 `packs/calc/pack.toml`의 선언이 같아야 한다(매니페스트는 손 fixture의 바이트이고 계약 변경 꾸러미의 몫이다). 같음은 `hbs_cli`의 `tests/calc/product.rs`(형식 벡터와 손 계산 벡터)가 본다.

**주의.** 정규식 크레이트는 이 크레이트에만 있다(api 규칙 `regex-only-in-calc`). 부동소수를 쓰지 않는다. 담지 못하는 수는 `overflow`이고 0이나 빈 글로 바꾸지 않는다. 기다림에 한도가 없다(호스트가 실제 시간 한도로 끝낸다). 스레드는 `hbs_rpc`의 것뿐이다.

**시험.** 단위 시험 `src/calc.rs`, `number.rs`, `pattern.rs`(명령마다의 값, 까닭 여덟, 반올림, 철자, 캡처의 문법, 크기 한도, 선언 밖의 인자). 대상 `tests/hbs_cmd_calc.rs`와 `process`(감독된 일꾼에서 `run_bounded`로: 손 대화록 `fixtures/s11/calc/calc.transcript`와 `program.transcript`에 바이트 그대로, stdin EOF에서 0). fixture 폴더: `fixtures/s11/calc`. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_cmd_calc --all-features`, 그리고 `hbs_cli`의 `tests/calc`(`.\tools\cargo.ps1 build -p hbs_cmd_calc --bins --all-features`를 먼저).

## hbs_testkit

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_testkit` |
| 계층 | 개발 전용(dev 의존으로만) |
| 실행 파일 | `hbs-peer.exe`(진입점 `src/main.rs`), cdylib `hbs_testkit.dll`(`crate-type = ["rlib", "cdylib"]`) |
| 계약 | 47과 그 넓힘: [hbs_testkit.md](../../interfaces/hbs_testkit.md) |
| 책임(설계 11장) | 한도 있는 감독기, 원문 fixture로 답하는 결함 상대, 가짜 GDB 상대, 대역 디버거 DLL |
| `src` | 18 파일, 4949줄 |

**의존.** 없다(`hbs_*`도 외부 크레이트도 없다). Windows 호출은 extern 선언으로 직접 한다(`api` 규칙 `ffi`의 예외). 쓰는 쪽: dev 의존으로 서른 크레이트(이 파일의 나머지 열일곱 가운데 `hbs_wire`를 뺀 열여섯, 모델 셋, 뷰 열, `hbstudio`).

**바이너리.**

| 이름 | 진입점 | 인자 | 쓰는 쪽 |
|---|---|---|---|
| `hbs-peer` | `src/main.rs` | 받은 인자를 그대로 일지에 `# arg ` 줄로 적는다. 대본은 실행 파일 곁의 `<파일 이름>.script`, 일지는 `<파일 이름>.journal` | 시험이 설치 배치에 다른 프로그램의 이름(`hbs-sim.exe`, 드라이버, 엔진, 에이전트)으로 놓는다 |
| `hbs_testkit.dll` | `src/t32_standin.rs`(`#[unsafe(export_name = "T32_Init")]` 같은 내보내기) | ABI 호출 | `hbs_driver_t32`의 시험, `hbs_cli`의 `tests/bench_run/interactive/dll_fault.rs` |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 표면 | `supervise`, `supervise_alone`, `Limits`, `Role`, `run_bounded`, `start_bounded`, `scratch_dir`, `TestSignal`, `loopback_peer` |
| `supervisor.rs` | 한도 있는 감독기(TS-11): 시험 사례 하나가 자기 Windows Job 안의 일꾼 프로세스로 다시 돌고, 일꾼이 통과해야 통과한다. 감독 쪽은 일꾼을 띄우기 전에 시험 프로세스의 차례를 받는다: `supervise`는 공유 차례, `supervise_alone`은 혼자 차례다(꾸러미 FU3-CONF, main `baf777ae`). 차례를 기다린 시간은 사례 한도에 들지 않는다 | `supervise`, `supervise_alone`, `Limits`, `Role` |
| `turns.rs` | 시험 프로세스 하나의 감독된 사례들의 차례(꾸러미 FU3-CONF): 공유 차례끼리는 함께 쥐고, 혼자 차례는 쥔 차례가 없을 때 하나씩 받는다. 혼자 차례가 기다리거나 쥐어진 동안 새 공유 차례는 기다려서, 뒤에 온 공유 사례가 혼자 사례를 밀어내지 않는다. 기다림은 차례를 돌려주는 사건으로 끝나고(시계 없음), panic한 사례의 차례도 돌아온다. 다른 시험 프로세스는 막지 않는다. 단위 시험이 있다 | 내부 `Turns`, `Sharing`, `TURNS` |
| `held.rs` | 다른 프로세스의 Job에 든 구성원 하나를 시험이 놓을 때까지 끝나지 않게 쥔다(꾸러미 SIM-REAP) | `hold_member`, `HeldMember` |
| `job.rs` | Windows Job 객체: 감독기와 `run_bounded`의 소유 나무. 완료 메시지 대신 구성원 목록을 본다 | 내부 |
| `bounded.rs` | 감독된 일꾼에서 프로그램 하나를 인자 벡터로 한도 있게 돌리기. `run_closed_stdout`은 첫 입력 바이트 전에 stdout의 읽는 끝을 닫아, 그 뒤 프로그램의 stdout 쓰기가 모두 실패하게 한다(제어 쪽이 사라진 때. 꾸러미 BB3-FIX-FN이 엔진의 마지막 답 쓰기 실패를 보려고 더했다) | `run_bounded`, `run_closed_stdout`, `Bounded` |
| `unread.rs`, `lines.rs` | stdout을 읽지 않은 채 도는 한도 있는 프로그램: 입력을 나눠 쓰고 stderr를 줄마다 받아, 시험이 프로그램이 쓴 줄(사건)로 입력의 차례를 정한다(꾸러미 LOAD, 판정 J119. 앞의 `run_unread_stdout`을 대신함). `lines.rs`는 띄운 프로그램의 출력 파이프 하나를 제 스레드에서 끝까지 읽어 줄이나 표지로 내준다(`Started`의 stdout, `Unread`의 stderr) | `start_unread_stdout`, `Unread` |
| `started.rs` | stdout 표지 뒤에 뿌리만 끝낼 수 있는 한도 있는 나무 | `start_bounded`, `Started` |
| `scratch.rs` | `target\testkit\` 아래의 새 배타 폴더 | `scratch_dir` |
| `signal.rs` | 이름 있는 한도 있는 프로세스 시험 장벽(잠자지 않고 사건으로) | `TestSignal` |
| `journal.rs` | 덧붙이기 일지의 줄을 타이머 없이 기다리기 | `wait_for_journal_line` |
| `stderr.rs` | 건너뛴 stderr를 보고하는 사건 스트림의 바이트 단언 | `StreamedStderr` |
| `loopback.rs` | 127.0.0.1 연결 하나: 누적 바이트 수 뒤에 원시 바이트로 답한다(GDB, Modbus TCP, 벤치 바이트 상대로 쓰인다). 그 뒤의 연결(재시작이 연 것)은 받자마자 닫거나(`close_later_connections`, 꾸러미 LOAD-2) 붙잡아 두고(`hold_later_connections`, 꾸러미 ENG-LATE) 그 수를 센다 | `loopback_peer`, `LoopbackPeer`, `loopback_lines`, `loopback_disconnect`, `probe_loopback_port`, `close_later_connections`, `hold_later_connections`, `later_connections`, `wait_later_connections` |
| `peer.rs` | 재생 상대의 파일 규칙: 대본 꼴, 지시, 종료 코드. 머리 지시 `! ready`는 상대가 요청을 받기 시작하기 바로 전에 일지에 `# ready`를 쓰게 한다(시험이 그 줄을 기다려 시작의 실시간 가정을 없앰, 꾸러미 LOAD-5) | `script_path`, `journal_path`, `SCRIPT_FORMAT`, `EXIT_BEYOND_SCRIPT`, `DIRECTIVE_CAPTURE`, `DIRECTIVE_READY`, `JOURNAL_READY` |
| `main.rs`, `replay_script.rs` | `hbs-peer.exe`: k번째로 받은 줄에 대본의 k번째 요청 줄의 답 줄을 원시 바이트로 답하고 그 뒤의 지시를 따른다. JSON을 모른다. `replay_script.rs`는 대본의 바이트 문법 | |
| `measurement.rs` | 창 없는 측정 프로그램이 함께 쓰는 통계와 빌드 식별 | `Stats`, `commit` |
| `t32_standin.rs` | 계약 40 ABI의 독립 상대(시험 라이브러리 안의 상태만, 벤더 코드 없음, 포트와 장비 없음). 호출은 시험이 고른 것(`trace32-test.fault`)을 먼저 읽고 그 뒤에 사건 줄(`trace32-test.events`)을 쓴다: 사건을 본 시험이 쓴 다음 선택은 다음 호출을 바꾸고 이 호출을 바꾸지 않는다(꾸러미 FU3-CONF, main `baf777ae`) | |

**입구.** 프로세스를 띄우는 시험은 `supervise`로 감싸고, 안에서 `run_bounded`나 `start_bounded`로 띄우고, `scratch_dir`에 쓴다. 판정을 제품의 기한이 정하는 사례는 `supervise` 대신 `supervise_alone`으로 감싼다([hbs_testkit.md](../../interfaces/hbs_testkit.md) 18절). 상대가 필요하면 `hbs-peer.exe`와 `peer::script_path`, 바이트 상대는 `loopback_peer`.

**주의.**

- `devOnly`: dev 의존으로만 나온다. 제품에 들어가지 않는다.
- `sets.spawn`에 들어 `spawn`, `ffi`의 예외이고, `device`의 예외다(TS-6: 127.0.0.1 루프백만). 자기 사본 `clippy.toml`을 갖는다.
- `reach` 규칙이 `hbs_wire`를 막는다(DR-5). 재생 상대는 코덱 없이 손으로 쓴 원문 줄로 답한다. 제품 지식이 없다.
- Windows 전용이다. 프로세스를 이름으로 찾지 않고 창을 읽지 않으며 자기 Job의 구성원만 만진다(`job.rs` 머리). 잠자기로 맞추지 않고 사건으로 기다린다(`AGENTS.md` 12절).
- 스레드: `bounded.rs`, `loopback.rs`, `started.rs`.

**시험.** 대상 `tests/hbs_testkit.rs`와 `cases`(`supervise`, `run_bounded`, `started`, `scratch`, `peer`, `directives`, `loopback`, `breakaway`, `support`). fixture 폴더는 쓰지 않는다. 고친 뒤: `.\tools\cargo.ps1 test -p hbs_testkit --all-features`, 그리고 이것으로 프로세스 시험을 하는 크레이트(특히 `hbs_rpc`, `hbs_cli`, `hbs_simhost`, `hbs_link`).

## hbs_gate

| 항목 | 내용 |
|---|---|
| 경로 | `crates/hbs_gate` |
| 계층 | 도구(`layers.json`의 `tool`, 꾸러미 E-C) |
| 실행 파일 | `hbs-gate.exe`, 진입점 `src/main.rs`(라이브러리 없음) |
| 계약 | [ADR 0069](../../adr/0069-native-gate-for-allsigned-pcs.md), [tools/README.md](../../../tools/README.md)의 "Commands", "Gate stages"(「Where each stage runs」, handoff file), "cmd.exe entries" |
| 책임(설계 11장) | 네이티브 gate: `tools\gate.ps1`의 단계가 꾸러미 E-1~E-4에서 하나씩 옮겨 온다. 꾸러미 E-1 뒤에는 `inputs`, `toolchain`, `paths`, `format`의 하나뿐인 구현이다. 옮기지 않은 단계가 남아 있으면 `[gate] INCOMPLETE (not run here: …)`와 끝 코드 2로 끝나고 PASS를 내지 않는다. `-Handoff <파일>`로 부르면(`gate.ps1`) 남은 단계가 읽을 값을 넘김 파일(gate 트리의 `target\hbs-gate\handoff-<번호>.txt`, 새 파일만)로 쓰고 `[gate] HANDED OVER …`와 끝 코드 4로 끝난다. PASS의 0이 아니고, `gate.ps1`만 이어받는다 |
| `src` | 12 파일(꾸러미 E-1의 트리). 그 곁에 `catch-clauses.ps1`(`format` 단계의 PowerShell 몫)과 `clippy.toml`(spawn-ban 없는 뿌리 사본) |

**의존.** 없다(`hbs_*`도 외부 크레이트도 없다). 계층 규칙 10: 어느 크레이트도 그것에 닿지 않는다(`reach` 규칙), 앱 실행 폴더에 없다. api 규칙 `spawn`의 예외(`@tool`)이고, 꾸러미 E-1부터 git, cargo, rustc, PowerShell(catch 절 확인)을 argv로 띄운다. 그래서 `clippy.toml`을 갖고, gate의 `layers` 단계가 `@spawn`처럼 그 사본을 본다. 쓰는 쪽: `tools\gate.cmd`(짓고 인자 그대로 띄운다), `tools\gate.ps1`(자기 저장소에서 짓고 `-Handoff`로 띄운다), `tools\test-gate.ps1`의 gate 사례와 cmd.exe 사례.

**바이너리.**

| 이름 | 진입점 | 인자 | 띄우는 쪽 |
|---|---|---|---|
| `hbs-gate` | `src/main.rs` | `gate.ps1`의 것: `-Mode core -Scope <범위 파일> [-Tree <경로>]`, `-Mode full [-StageEnd] [-Tree <경로>]`, 그리고 `gate.ps1`이 붙이는 `-Handoff <파일>` | `tools\gate.cmd`가 `ops\env.cmd`와 `tools\cargo.cmd build -p hbs_gate --locked` 뒤에. `tools\gate.ps1`이 `cargo build --manifest-path crates\hbs_gate\Cargo.toml --locked` 뒤에 |

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `main.rs` | 이 PC의 host(파일, 환경 변수 셋, 프로그램 띄우기, 줄 찍기)로 `gate::run`을 부르고 그 끝 코드로 끝난다. 자기 트리는 `CARGO_MANIFEST_DIR`의 두 단계 위다. 줄을 쓰지 못하면 1 | `ThisPc`, `own_tree` |
| `host.rs` | 바깥과 닿는 자리의 trait: 파일 읽기와 쓰기, 경로의 종류(링크 포함), 변수, argv로 띄우는 프로그램과 그 출력의 갈 곳, 줄 | `Host`, `Program`, `Output`, `Entry`, `Ran` |
| `gate.rs` | 한 번의 실행: 단계마다 `[gate] START`, 실패는 `[gate]   <세부>` 줄(200줄까지)과 `[gate] FAIL [<단계>]: <이유>`. 끝은 INCOMPLETE(2) 또는 넘김 파일과 HANDED OVER(4) | `run`, `report`, `Failure` |
| `args.rs` | 인자: 이름은 글자 크기를 가리지 않고 `-Name:value`도 받는다. 줄인 이름과 이름 없는 값은 모르는 인자다 | `parse`, `Arguments`, `Run`, `Mode` |
| `scope.rs` | 범위 파일: UTF-8, BOM, 주석, 줄마다의 오류, 보호 집합의 glob(글자 크기 무시). `base`는 소문자 40자리만 | `parse`, `Scope`, `glob_matches`, `is_protected` |
| `inputs.rs` | `inputs` 단계: 인자, git, `-Tree`가 작업 트리의 꼭대기인지, 범위 파일, base(커밋, HEAD의 조상), 바뀐 경로 넷의 합(UTF-16 서수 차례) | `run`, `Inputs`, `git_paths` |
| `toolchain.rs` | `toolchain` 단계: cargo가 PATH에, 변수 셋이 비었는지, 트리에서 `rustc -vV`가 1.98.1 / msvc인지 | `run` |
| `paths.rs` | `paths` 단계: 바뀐 경로마다 범위 파일이 허락하는지(보호 경로는 정확한 `protected`, `vendor/` 아래는 `path vendor/**` 자체) | `run`, `below_vendor` |
| `format.rs` | `format` 단계: 트리의 파일(git ls-files, 있는 것), `.cmd`의 ASCII와 CRLF, LF와 ASCII, 링크, catch 절(PowerShell로 `catch-clauses.ps1`를 띄워 받는다), `cargo fmt --all -- --check` | `run`, `Files`, `is_catch_script` |
| `handoff.rs` | 넘김 파일의 바이트: NUL로 끝나는 `<종류>\t<값>` 레코드 | `bytes` |
| `stages.rs` | 단계 열하나의 차례, 모드, 여기서 도는지. INCOMPLETE 줄 | `incomplete_line` |
| `scripted.rs` | 시험만: 각본대로 답하는 host(파일, 프로그램의 답, 부른 것과 찍은 줄의 기록) | `Scripted` |

**입구.** 단계를 옮기는 꾸러미는 `stages.rs`의 표에 옮긴 단계를 적고 그 단계의 모듈을 더하며, `gate.ps1`에서 그 단계를 지우고 그 단계가 읽던 값은 넘김 파일에 더한다(`handoff.rs`와 `gate.ps1`의 `Read-Handoff`, README의 꼴). 같은 결함 트리가 `gate.ps1`과 `gate.cmd`에서 같은 FAIL 줄을 내는지 자체 시험(`Assert-GateFailBoth`)으로 본다(ADR 0069 결정 5).

**주의.** 실패 세부의 금지어 가리기(`?`)는 `gate.ps1`이 `hbs-gate.exe`의 줄에 한다. `gate.cmd`로는 그대로 찍힌다(E-2에서 훑기와 함께 옮긴다). `catch-clauses.ps1`은 보호 경로 `tools\` 밖, 이 크레이트 곁에 있다. 고칠 때 ASCII와 LF를 지킨다.

**시험.** 단위 시험은 모듈마다(`scripted.rs`의 host로 프로그램 없이). 진입점과 실제 PowerShell은 `tools\test-gate.ps1`: gate 사례(`gate.ps1` 경유와 `<사례>-through-gate-cmd`), `Test-GateCmd`(`gate-cmd-*`), catch 절 스크립트(`catch-clauses-script-*`). 고친 뒤: `.\tools\cargo.ps1 test -p hbs_gate --all-features`, 그리고 gate를 바꾸므로 `tools\test-gate.ps1`.

## 데이터 폴더

저장소 뿌리의 데이터 폴더 넷이다. `packs/`, `templates/`, `conformance/`는 제품이 싣는 데이터이고, `fixtures/`는 시험에만 쓰는 데이터다. 규칙은 [fixtures/README.md](../../../fixtures/README.md)의 "규칙" 1~8이고, 제품 데이터의 덧붙임은 `packs/std/`뿐 아니라 `templates/`와 `conformance/`에도 걸린다(그 README의 3단계 절 "templates").

- **손으로 만든다.** 기준 파일은 계약 문서와 설계에서 쓴다. 시험 대상 코드가 낸 것을 옮기지 않는다. 다이제스트는 독립 도구로 센다(규칙 2).
- **구현 꾸러미에게는 읽기 전용이다.** 구현 꾸러미의 범위에는 `fixtures/`, `packs/`, `docs/interfaces/`, 크레이트의 `src/fixtures/`가 없고, gate의 `paths` 단계가 범위 밖의 편집을 거절한다. 틀려 보이는 기준은 고치지 않고 보고에 적는다(규칙 3).
- **다시 만드는 것은 계약 변경 꾸러미뿐이다.** 꼴이 바뀌면 그 파일의 판 필드를 올린다. 인용된 입력을 고치면 다이제스트 파일, 기록, 대화록이 같은 꾸러미에서 함께 바뀐다(규칙 4, [interfaces.md](../interfaces.md) 1절).
- **바이트.** LF, BOM 없음, 올바른 UTF-8(규칙 5). 값은 지어낸 자리표시 값이다: 주소는 `192.0.2.0/24`와 `sim:<역할>`, 식별자는 `EXAMPLE0001` 같은 가짜(규칙 6).
- **증명 팩.** 바깥 팩 `demo`의 이름은 `packs/`, `templates/`, `conformance/`와 크레이트의 제품 `src/`에 나오지 않는다. gate의 `scans` 단계가 본다([tools/README.md](../../../tools/README.md)의 "Scans", [demo-pack.md](../../interfaces/demo-pack.md) 5절).

### packs/std

제품 팩 `std` 하나가 든 제품 팩 자리다. 설치에서는 `hbs.exe` 곁의 `packs\`(`hbs_files::PRODUCT_PACKS`, `Install::packs`)이고, 시험은 저장소의 이 폴더를 `hbs_files::fixtures::product_place()`에서 받는다. 계약은 [hbs_catalog.md](../../interfaces/hbs_catalog.md) 17절이다.

| 파일 | 내용 |
|---|---|
| `pack.toml` | 매니페스트: `id = "std"`, `version = "0.7.1"`, `host_api`, `license = "MIT OR Apache-2.0"`([ADR 0048](../../adr/0048-license-mit-or-apache-2.0.md)), `files` 목록(여덟), `[[type]]` 여섯. 0.7.1이 바꾼 것은 이 파일의 `version`과 `license`뿐이고, 아래 타입 파일 여섯(그 쌍둥이 포함)과 `csv-map.toml`은 0.7.0의 바이트다 |
| `csv-map.toml` | 테스트 CSV 형식의 명령 대응 표(`version = 1`, `[[command]]`). 형식은 [scenario-csv.md](../../interfaces/scenario-csv.md) |
| `types/supply.type.toml` | `supply@1`(전원)과 그 쌍둥이 |
| `types/relay.type.toml` | `relay@1` |
| `types/debugger.type.toml` | `debugger@1` |
| `types/console.type.toml` | `console@1` |
| `types/can.type.toml` | `can@1` |
| `types/raw.type.toml` | `raw@1` |

- **읽는 곳.** 제품: `hbs_files::load_registry`(제품 자리의 팩마다 `hbs_files::product_state`로 상태를 매긴다), 그 위의 `hbs.exe`와 앱. 시험: `hbs_catalog`의 fixture(`TEXT_STD_SUPPLY` 같은 바이트), `hbs_files`의 `tests/std_pack_files`, `tests/product_check`, `tests/registry_load`, `hbs_driver_std`의 시험.
- **고칠 때.** 한 바이트라도 바꾸면 팩 다이제스트가 바뀐다. 그래서 `hbs_files`의 `PRODUCT_PACK_TABLE`(`src/product.rs`), 지금 std의 손 다이제스트 `fixtures/s7/csv/std.digests`, 그 다이제스트를 인용하는 기록과 대화록이 함께 바뀐다(`fixtures/s2/digests/`의 `std.txt`와 `registry.txt`는 얼린 std 0.3.0을 인용하는 2·3단계 기준이다, [fixtures/README.md](../../../fixtures/README.md)). 개정의 선례는 [hbs_catalog.md](../../interfaces/hbs_catalog.md) 17.4~17.7절이고 재발행의 방법은 [fixtures/README.md](../../../fixtures/README.md)의 2단계 절 "규칙에 덧붙임" 7이다. 계약 변경 꾸러미의 일이다.
- 옛 std의 얼린 사본이 둘 있다: `fixtures/s1/types/supply.type.toml`(1단계 바이트)과 `fixtures/s4/frozen-product/packs/std/`(`hbs_files::fixtures::frozen_product_place()`).

### packs/calc

제품 팩 `calc` 하나가 든 폴더다(꾸러미 CALC-N2, [ADR 0059](../../adr/0059-calc-code-commands.md)). 설치에서는 `hbs.exe` 곁의 `packs\calc\`이고 그 `bin\hbs-cmd-calc.exe`가 프로그램이다(빌드가 짓는다. 저장소에는 없다. 앱 실행 폴더에는 `ops\build-app.*`가 지어 넣는다). 계약은 [hbs_catalog.md](../../interfaces/hbs_catalog.md#계산-코드-명령-팩-calc-계약-변경-p2-c-adr-0059)의 「계산 코드 명령 팩 `calc`」이다.

| 파일 | 내용 |
|---|---|
| `pack.toml` | 매니페스트: `id = "calc"`, `version = "1.0.0"`, `command_vectors`, 계산 코드 명령 열둘. `fixtures/s11/calc/pack.toml`의 바이트 그대로다 |
| `vectors/calc.vectors.toml` | 손 계산 벡터 31. `fixtures/s11/calc/calc.vectors.toml`의 바이트 그대로다 |

- **읽는 곳.** 제품: `hbs_files::load_registry`(제품 자리의 팩마다 `product_digest`와 `product_state`로 확인한다: 프로그램을 뺀 선언의 다이제스트, `PRODUCT_PROGRAM_PACKS`), `hbs pack test`. 시험: `hbs_files`의 `tests/product_check`(저장소에서는 프로그램이 없어 `제품(미검증)`), `hbs_cli`의 시험 지원 `calc_pack`(프로그램과 함께 설치에 옮긴다)과 `tests/calc/product.rs`.
- **고칠 때.** 한 바이트라도 바꾸면 선언의 다이제스트가 바뀐다. 그래서 `PRODUCT_PROGRAM_PACKS`(`hbs_files` `src/product.rs`), 손 다이제스트 `fixtures/s11/calc/calc.digests`, `fixtures/s11/calc/`의 손 fixture가 함께 바뀐다. 계약 변경 꾸러미의 일이다.

### templates

설치 폴더의 `templates\`에 실리는 제품 데이터다. 팩 발견 자리 밖이어서 레지스트리와 std 다이제스트에 들지 않는다. 기술 파일 템플릿 여덟, Python 참조 어댑터 하나, 디버거 팩 템플릿 둘은 모두 `템플릿(미검증)`이다(각 파일의 머리 줄). 앱 실행 폴더(`ops\build-app.*`)는 디버거 팩 템플릿의 폴더에 그 드라이버 실행 파일을 넣는다(꾸러미 ONB-2). 제품 팩의 프로그램은 같은 식으로 `packs\calc\bin\`에 넣는다(꾸러미 CALC-N2). 표준과 지은 값의 경계는 [conformance.md](../../interfaces/conformance.md) 6절이다. 기술 파일 템플릿 여덟의 파일과 팩 다이제스트의 손 기준은 `fixtures/s4/transport/templates.digests`(판 4. `file|` 28줄과 `pack|` 8줄, 꾸러미 FU-ENG가 판 3에 `conformance/debugger@1.vectors`의 줄을 더했다, main `6ca81d7`)이고, `python_relay`와 `welcome`은 거기에 들지 않는다. 코드에서 설치 자리를 가리키는 것은 `Install::templates`다.

| 폴더 | 내용 | 읽는 곳 |
|---|---|---|
| `ascii_relay` | `pack.toml`, `relay.driver.toml`: `relay@1`, TCP, 지은 ASCII 명령 | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands`. `hbs_driver_std`의 `tests/runtime` |
| `hex_relay` | `pack.toml`, `relay.driver.toml`: `relay@1`, TCP, 지은 16진 프레임 | 위와 같다 |
| `hid_relay` | `pack.toml`, `relay.driver.toml`: `relay@1`, HID | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands` |
| `modbus_relay` | `pack.toml`, `relay.driver.toml`: `relay@1`, 시리얼, Modbus | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands`. `hbs_driver_std`의 `tests/runtime` |
| `modbus_tcp_supply` | `pack.toml`, `supply.driver.toml`: `supply@1`, Modbus TCP, 지은 레지스터 지도 | `hbs_cli`의 `tests/conformance_data`, `tests/fx_conf` |
| `python_relay` | `pack.toml`, `adapter.py`: `relay@1`, TCP, 코드 드라이버(인터프리터 `python`)와 메모리 터널용 `[driver.test_peer]` | `hbs_cli`의 `tests/pack_commands/external.rs` |
| `rsp_debugger` | `pack.toml`, `target.toml`, `conformance-target.toml`: `debugger@1`, TCP, 실행 드라이버 `hbs-driver-gdb.exe`(앱 실행 폴더에서 함께 든다), 아무것도 선언하지 않은 타깃 배치, RSP 가상 타깃 `[driver.test_peer]`와 그 시험용 배치(꾸러미 REV-DBG-N) | `hbs_driver_gdb`의 `tests/template`. `hbs_cli`의 `packs::testing::tests`, `tests/pack_commands/rsp.rs`. `hbs_view_bench`의 `tests/setup`(안내의 표, 프로젝트 팩 자리에 복사한 팩) |
| `scpi_serial_supply` | `pack.toml`, `supply.driver.toml`: `supply@1`, 시리얼, SCPI | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands` |
| `scpi_supply` | `pack.toml`, `supply.driver.toml`: `supply@1`, TCP, SCPI | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands`. `hbs_driver_std`의 `tests/runtime` |
| `slcan_can` | `pack.toml`, `can.driver.toml`: `can@1`, 시리얼, SLCAN | `hbs_cli`의 `tests/conformance_data`, `tests/pack_commands`, `tests/bench_run/commands.rs`. `hbs_driver_std`의 `tests/codecs`, `tests/runtime` |
| `t32_debugger` | `pack.toml`, `target.toml`: `debugger@1`, TCP, 실행 드라이버 `hbs-driver-t32.exe`(같다), `api_sha256`의 자리 표시, 아무것도 선언하지 않은 타깃 배치 | `hbs_driver_t32`의 `tests/template`. `hbs_view_bench`의 `tests/setup`(안내의 표) |
| `welcome` | `hbstudio.toml`, `board.dut.toml`, `board.sim.toml`, `welcome.hbt`: 환영 쪽의 예제 프로젝트(콘솔 `uart` 하나) | `hbs_workspace`의 `src/example.rs`가 `include_bytes!`로 싣는다. `hbs_cli`의 `tests/fx_eng3` |

고칠 때: 파일의 머리 줄(`# hbs-descriptor <판> - 템플릿(미검증)`, 표준의 근거)과 표의 구분을 지킨다. 바이트를 바꾸면 `fixtures/s4/transport/templates.digests`가 함께 바뀌므로 계약 변경 꾸러미의 일이다([fixtures/README.md](../../../fixtures/README.md)의 3단계 절 "templates").

### conformance

적합성 벡터 판 1이다. 파일마다 첫 줄이 `hbs-vectors 1`이고, `hbs_link`의 `conformance::builtin_vectors`가 `include_str!`로 싣는다(`src/conformance/vectors.rs`). 실행하는 것은 `hbs pack test`다. 계약은 [conformance.md](../../interfaces/conformance.md) 4~5절이다.

| 파일 | 벡터 | 쓰이는 타입 | 그 밖에 읽는 곳 |
|---|---|---|---|
| `common.vectors` | 여섯 | 모든 타입(`@TYPE@`을 타입 id로 바꾼다) | |
| `supply@1.vectors` | 하나(SCPI 출력 바이트) | `supply@1` | |
| `supply-serial@1.vectors` | 하나(시리얼 SCPI) | `supply@1` | |
| `relay@1.vectors` | 셋 | `relay@1` | |
| `relay-hid@1.vectors` | 하나(HID 보고서) | `relay@1` | |
| `can@1.vectors` | 둘 | `can@1` | |
| `debugger@1.vectors` | 둘(`debugger_state`, RSP 템플릿의 손 바이트 `rsp_hand_bytes`) | `debugger@1` | `hbs_simhost`의 `tests/twins`, `hbs_driver_gdb`와 `hbs_driver_t32`의 `tests/native`(첫 벡터만), `hbs_cli`의 `packs::testing::tests`(둘째 벡터의 합계) |

일곱 모두의 다이제스트가 `fixtures/s4/transport/templates.digests`의 `file|` 줄에 든다(판 4. 판 3에는 `debugger@1.vectors`가 빠져 여섯이었다, 꾸러미 FU-ENG, main `6ca81d7`. REV-DBG-N이 `rsp_hand_bytes`를 옮겨 오며 그 줄의 해시만 바꿨다). `hbs_cli`의 `tests/conformance_data`가 판과 줄 수, 그리고 저장소 `conformance/`의 파일마다 줄이 있는지(그 반대도)를 본다. 고칠 때의 규칙은 templates와 같다. 벡터의 값은 고른 시험 자극이지 장비 정격이 아니다(`supply@1.vectors`의 머리 줄).

### fixtures

시험에만 쓰는 데이터다. 단계마다 폴더 하나(`s1`~`s7`)와 수정 꾸러미의 폴더(`s8`, `s9`), AI 조작의 폴더(`s10`)가 있다. 파일마다의 주인 계약, 판 필드, 비교하는 방법은 [fixtures/README.md](../../../fixtures/README.md)의 표에 있고, 여기서는 폴더의 지도만 적는다. "읽는 크레이트"는 `src`나 `tests`의 코드(주석 밖)가 그 폴더의 경로를 적은 크레이트다. 시험이 주인 크레이트의 fixture 함수(`hbs_files::fixtures::example_project()` 같은 것)로 받는 경우는 그 주인 크레이트로 센다.

| 폴더 | 파일 | 첫 단 하위 폴더 | 읽는 크레이트 | README 절 |
|---|---|---|---|---|
| `README.md` | 1 | 규칙, 파일과 주인의 표, 단계마다의 절 | 사람 | |
| `s1` | 96 | `digests`, `project`(1단계 프로젝트: `duts/`, `tests/`), `runs`(기준 기록, 변형 줄, `digest_texts/`), `script`(`lossless/`, `diag/`), `transcripts`(묶음 A 대화록, 변형 줄), `types`(1단계 `supply.type.toml`의 얼린 사본) | `hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_files`, `hbs_record`, `hbs_run_store`, `hbs_runs`, `hbs_script`, `hbs_view_results`, `hbs_view_run`, `hbs_wire`, `hbstudio` | [파일과 주인](../../../fixtures/README.md#파일과-주인) |
| `s2` | 282 | `checks`(정적 검사 사례), `demo`(바깥 팩 `demo`의 프로젝트, 기록, 대화록), `digests`, `errors`(오류 말뭉치), `example`(설계 14장의 예제 프로젝트, 이미지 포함), `plans`(`.plan` 글), `runs`(2단계 기준 기록, `a_<id>`), `script`(`lossless/`, `diag/`, `fix/`, `fmt/`), `transcripts`(묶음 B 대화록, `a_<id>`) | `hbs_adapter`, `hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_debug`, `hbs_engine_client`, `hbs_files`, `hbs_link`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_runs`, `hbs_script`, `hbs_simhost`, `hbs_view_bench`, `hbs_view_command`, `hbs_view_diagram`, `hbs_view_problems`, `hbs_view_results`, `hbs_view_source`, `hbs_view_steps`, `hbs_wire`, `hbs_workspace`, `hbstudio` | [2단계](../../../fixtures/README.md#2단계-fixturess2) |
| `s3` | 141 | `adapter`(런타임 사례), `catalog`(벤더 색인), `cli`, `conformance`(적합성 상대의 팩과 대화록), `control`(제어 대화록과 대본), `demo`, `descriptors`(기술 파일 말뭉치), `digests`, `driver_std`, `gate`(안전 관문의 벤치·프로필·결함 계획), `link`, `runs`(계약 53의 줄), `store`(PC 저장소 견본), `transcripts`, `user`(사용자 팩 자리의 판들) | `hbs_adapter`, `hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_driver_gdb`, `hbs_driver_std`, `hbs_driver_t32`, `hbs_engine`, `hbs_engine_client`, `hbs_files`, `hbs_link`, `hbs_machine_store`, `hbs_record`, `hbs_run_store`, `hbs_runs`, `hbs_station`, `hbs_view_bench`, `hbs_view_run`, `hbs_wire`, `hbs_workspace`, `hbstudio` | [3단계](../../../fixtures/README.md#3단계-fixturess3) |
| `s4` | 51 | `bench`(벤치 화면의 행과 낱말), `control`(벤치 제어 대화록과 재생 상대의 대본), `frozen-product`(얼린 제품 팩 자리), `protected_supply`, `transport`(HID·SLCAN 사례, `templates.digests`) | `hbs_catalog`, `hbs_cli`, `hbs_driver_std`, `hbs_engine_client`, `hbs_files`, `hbs_station`, `hbs_transport`, `hbs_view_bench`, `hbs_view_dut`, `hbs_wire`, `hbs_workspace`, `hbstudio` | [4단계](../../../fixtures/README.md#4단계-fixturess4) |
| `s5` | 50 | `control`(디버그·모니터·수동·코드 명령의 제어), `debugger`(네이티브 디버거 팩과 대화록), `demo`(코드 명령이 든 `demo` 팩), `store`, `ui`(디버거 키) | `hbs_cli`, `hbs_driver_gdb`, `hbs_driver_t32`, `hbs_engine_client`, `hbs_files`, `hbs_link`, `hbs_machine_store`, `hbs_runs`, `hbs_shell`, `hbs_wire`, `hbs_workspace`, `hbstudio` | [5단계](../../../fixtures/README.md#5단계-fixturess5) |
| `s6` | 42 | `acp`(ACP 메시지), `author`, `knowledge`(지식 스냅샷과 MCP), `review`(제안 검토), `scenario` | `hbs_agent`, `hbs_assist`, `hbs_files`, `hbs_knowledge_mcp`, `hbs_plan`, `hbs_view_conversation`, `hbs_wire`, `hbstudio` | [6단계](../../../fixtures/README.md#6단계-fixturess6) |
| `s7` | 62 | `author`, `control`, `csv`(테스트 CSV), `d26`, `diagnostics`, `ends`(기록 판 2·3의 끝), `export`(JUnit·CSV 내보내기), `paths`, `ports`, `stop` | `hbs_catalog`, `hbs_cli`, `hbs_files`, `hbs_plan`, `hbs_record`, `hbs_runs`, `hbs_view_results`, `hbs_view_source`, `hbs_wire`, `hbstudio` | [7단계](../../../fixtures/README.md#7단계-fixturess7) |
| `s8` | 45 | `multi_profile`(범용성 검토의 회귀 프로젝트), `multi_profile_variants`, `procedure_layers` | `hbs_cli`, `hbs_workspace`, `hbstudio` | [s8](../../../fixtures/README.md#수정-꾸러미의-폴더-fixturess8) |
| `s9` | 85 | `ai_turns`, `bench_wizard`, `conformance`, `credit`, `live`, `measurements`, `new_project`, `operator`(사람의 줄, 기록 판 4), `register`(레지스터와 Modbus TCP), `safe`, `sim_command`, `sim_monitor`, `start`, `twin` | `hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_control_mcp`, `hbs_driver_std`, `hbs_engine_client`, `hbs_link`, `hbs_record`, `hbs_runs`, `hbs_script`, `hbs_view_bench`, `hbs_view_results`, `hbs_view_run`, `hbs_wire`, `hbs_workspace`, `hbstudio` | [s9](../../../fixtures/README.md#수정-꾸러미의-폴더-fixturess9) |
| `s10` | 21 | `control`(계약 59의 손 기준: 표, 파이프 줄, 동작 결과, 시작한 쪽이 든 기록과 대화록) | `hbs_agent`, `hbs_assist`, `hbs_cli`, `hbs_control_mcp`, `hbs_runs`, `hbs_view_conversation`, `hbs_view_results`, `hbs_wire`, `hbstudio` | [s10](../../../fixtures/README.md#ai-조작의-폴더-fixturess10) |

하위 폴더마다 그것을 만든 꾸러미, 주인, 읽는 시험은 README의 그 소절(`### s9/live` 같은 것)에 있다.

고칠 때:

- 넓힘이 바꾸는 바이트는 옛 기준을 고치지 않고 새 폴더에 옆으로 쓴다(README의 3단계 절 머리). 물러난 1단계 기준은 얼린 기준으로 남는다(2단계 절 덧붙임 5). 기준을 제자리에서 다시 낸 선례와 그 방법은 2단계 절 덧붙임 6, 7에 있다.
- 제품 자리의 경로(`packs/std/`)를 시험에 글로 적지 않는다. 시험은 `hbs_files::fixtures::product_place()`에서 받고, 바이트는 주인 크레이트의 fixture에서 받는다(README의 2단계 절 덧붙임 1).
- Rust fixture는 크레이트의 `src/fixtures/`에 `fixtures` 기능 뒤로 두고, 그 모듈을 부를 수 있는 곳은 `tests/`와 `src/fixtures/` 안뿐이다([tools/README.md](../../../tools/README.md)의 "Fixture paths (S1-C plan C-2, OD-24)").
- 순수 크레이트는 파일을 읽지 못하므로 데이터를 `include_str!`, `include_bytes!`로 박는다. 그 경로는 저장소 안에서 git이 무시하지 않는 파일이어야 한다(README의 규칙 1).

