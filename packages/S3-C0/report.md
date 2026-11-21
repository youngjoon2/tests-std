# S3-C0 보고
- rev: 15 | package: S3-C0 | status: done
- branch: pkg/S3-C0 | commit: e90cd7ac07b0066be1a01f8189f7cc4bb9319bc8 | gate: PASS

## 변경 요약

### 셋째 행(판정 11절)

- 커밋: `e90cd7ac07b0066be1a01f8189f7cc4bb9319bc8`. 둘째 행의 커밋 `c0d17f2` 위에 하나를 더했다. 보고한 커밋은 다시 쓰지 않았다.
- 바뀐 파일은 열일곱이고 모두 범위 파일 안이다(`git diff --stat c0d17f2 HEAD`: 17 files, +71 −45). 작업 트리는 깨끗하다.
  - `windows` 기능: `crates/hbs_transport/Cargo.toml`, `crates/hbs_cli/Cargo.toml`. 주석만 바뀐 것: `crates/hbs_adapter/Cargo.toml`.
  - `[features]` 주석의 절 이름: 새 매니페스트 열(`hbs_link`, `hbs_machine_store`, `hbs_station`, `hbs_runs`, `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_view_run`, `hbs_view_results`)과 `crates/hbstudio/Cargo.toml`.
  - 문서와 정책: `docs/architecture/dependencies.md`(18행, 26행), `tools/README.md`(`machine-store-app` 글머리), `tools/policy/layers.json`(`testBins.about` 한 줄).
  - `Cargo.lock`은 그대로다. 기능만 더했고 gate의 `--locked`가 지났다.
- 같은 worktree에서 전체 gate(`-Mode full`)와 핵심 gate가 PASS했다. 핵심 gate는 커밋 앞과 뒤에 한 번씩 돌렸다(아래 "gate 출력").
- fix.md의 고칠 것마다 한 일
  1. **고침. K1, K2, F1: 계획된 Win32 부름이 크레이트를 홀로 빌드해도 컴파일되도록 기능을 켰다.** 부름마다의 기능과 원본의 줄은 아래 표에 있다.
     - `hbs_transport`: `Win32_Security`와 `Win32_System_IO`를 더했다. 이제 `Win32_Devices_Communication`, `Win32_Foundation`, `Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_IO`다.
       - K2의 두 길이 모두 컴파일된다. 하나는 std로 열고 읽고 쓰는 길이고, 다른 하나는 `CreateFileW`·`ReadFile`·`WriteFile`의 길이다. 계약 32c가 어느 쪽을 고르든 뒤의 행이 매니페스트를 고칠 일이 없다.
       - DLL 적재 기능(`Win32_System_LibraryLoader`)은 켜지 않았다(ADR 0032 D, OD-77 (a)).
     - `hbs_cli`: `Win32_UI_WindowsAndMessaging`, `Win32_System_Threading`, `Win32_Foundation`을 더했다. 이제 `Win32_Foundation`, `Win32_System_Console`, `Win32_System_Power`, `Win32_System_Threading`, `Win32_UI_WindowsAndMessaging`이다.
       - 절전 알림을 등록하는 함수 넷은 모두 `Win32_UI_WindowsAndMessaging` 아래에 있다. 깃발 타입이 그 모듈에 있기 때문이다. 이 기능이 없으면 S3-N4e가 그 부름을 컴파일하지 못했다(K1).
       - 절전 막기도 두 길이 모두 컴파일된다. 하나는 `SetThreadExecutionState`이고, 다른 하나는 `PowerCreateRequest`·`PowerSetRequest`·`PowerClearRequest`다.
       - `PowerCreateRequest`가 드는 `Win32_System_Threading`은 지금도 `hbs_rpc`의 선언에서 기능 통일로 들어온다. 그래도 기능 목록의 원천은 그 크레이트의 매니페스트라서 여기에 적었다(대장 1장의 `windows` 기능 규칙).
       - `Win32_Foundation`은 어느 Win32 기능을 켜도 함께 켜진다(windows `Cargo.toml:376` `Win32 = ["Win32_Foundation"]`). 그래서 빌드는 바뀌지 않는다. 이 크레이트가 핸들과 `CloseHandle`을 쓰므로 `hbs_transport`, `hbs_rpc`처럼 적었다.
     - `hbs_adapter`: 기능은 그대로 `Win32_System_Performance`다. 두 함수에 다른 cfg가 없다는 것을 원본으로 확인했고, 그 사실을 주석에 적었다.
     - 매니페스트 주석: 세 크레이트 모두 부름마다 드는 기능을 적었다. 선언한 기능이 열지 않는 API를 연다고 적은 글은 없앴다. F1이 든 "power notifications (Win32_System_Power)"와 "CreateFileW (Win32_Storage_FileSystem)"다.
     - 대장 18행(F1): `windows` 행에 적힌 세 크레이트의 사용처를 같은 사실로 고쳤다.
  2. **확인 수단(K1)의 결과.** 같은 worktree에서 기능 통일 없이 크레이트마다 따로 돌렸다. 셋 다 지났다(출력은 아래 "확인한 것").
     - `.\tools\cargo.ps1 check -p hbs_transport --locked`: 종료 0.
     - `.\tools\cargo.ps1 check -p hbs_cli --locked`: 종료 0. 새 기능 집합으로 `Checking windows v0.62.2`가 다시 돌았다.
     - `.\tools\cargo.ps1 check -p hbs_adapter --locked`: 종료 0.
     - 골격이 비어 있어서 이 셋은 부름을 보지 않는다. 그래서 두 가지를 더 확인했다.
       - 기능 줄: `cargo tree -p <크레이트> -e normal`로, 크레이트 홀로의 빌드에서 켜지는 `windows` 기능을 보았다.
         - 고치기 전에는 `hbs_transport`에 `Win32_Security`와 `Win32_System_IO`가 없었고, `hbs_cli`에 `Win32_UI_WindowsAndMessaging`이 없었다.
         - 고친 뒤에는 모두 있다.
       - 이름 확인: `hbs_transport`와 `hbs_adapter`의 `src/lib.rs`(범위 안)에 계획된 이름을 `use`로 부르는 임시 줄을 넣고 `cargo check -p`를 돌렸다.
         - 고치기 전에는 `CreateFileW`, `ReadFile`, `WriteFile` 셋만 E0432로 풀리지 않았다. 컴파일러가 원본의 cfg 줄(`FileSystem/mod.rs:359`, `:2112`, `:2870`)을 가리켰다.
         - 고친 뒤에는 두 크레이트 모두 지났다.
         - 임시 줄은 되돌렸고 커밋하지 않았다.
         - `hbs_cli`의 `src`는 범위 밖이라 이 확인을 하지 않았다.
  3. **고침. F2.** `tools/README.md`의 `machine-store-app` 글머리에서 끝 문장을 Step 0 3.7절의 사실대로 바꿨다.
     - 규칙에는 허용 목록 꼴이 없다. 좁힌 규칙은 쓰는 표면을 열거하고(`paths`에 모듈과 타입, `idents`에 메서드 이름), 열거한 것만 막는다.
     - 그래서 읽기 전용 표면과 `fixtures`의 쓰는 함수는 열거되지 않으므로 지나간다. 뒤에 더한 쓰기 항목도 목록에 더할 때까지 지나간다(한계 (i)).
     - 값의 메서드, `Deref`, 트레이트로 닿는 것은 `paths`가 보지 못한다(한계 (ii)).
  4. **고침. F3.** 수용 7의 글을 "worktree 안에서는 확인 못 함. 사본 탐침의 결과는 참고이고 그 방식은 다시 쓰지 않는다"로 고쳤다. 같은 글이 있던 "계약과 다른 점, 남은 것"과 요청 2도 같은 뜻으로 고쳤다.
  5. **F4: 가를 수 없다고 적었다.** 수용 8의 근거를 그렇게 고쳤다.
     - 이 가지의 핵심 gate는 바뀐 파일의 주인 크레이트를 언제나 고른다. 그 가운데 `hbs_engine_client`와 `hbs_cli`의 `testBins`가 이미 `hbs_cli`, `hbs_simhost`, `hbs_testkit`을 짓게 한다.
     - 그래서 `hbs_station`, `hbs_runs`, `hbstudio` 세 줄을 지워도 빌드 줄은 같다. 이 가지의 어떤 gate 출력도 세 항목을 따로 가르지 못한다.
     - 이 행이 확인한 것은 맵 열쇠의 철자가 크레이트 이름과 같다는 것뿐이다. gate는 열쇠를 검증하지 않고 이름으로 찾기만 한다(`gate.ps1:1738-1742`). 그래서 철자가 틀린 열쇠는 말없이 빠진다.
  6. **고침. F5와 앞 행의 요청 9.** 새 매니페스트 열 곳의 `[features]` 주석이 드는 절 이름을 "The `fixtures` feature in the manifests"로 고쳤다.
     - base에 있던 넷 가운데 `hbstudio`는 이 꾸러미의 범위 안이다(`protected crates/hbstudio/Cargo.toml`). 그래서 함께 고쳤다.
     - 범위 밖인 셋(`hbs_ui:10`, `hbs_shell:10`, `hbs_view_source:10`)은 그대로 두었다("리드에게 요청" 9).
  7. **고침. K4.** `dependencies.md` 26행의 예상 용도 목록에서 `hbs_machine_store`를 뺐다. 그리고 판정 6절 2의 문장을 더했다. `hbs_machine_store`는 `windows`를 쓰지 않는다. PC 단위 저장은 프로세스와 OS 잠금을 다루지 않고, 살아 있음은 호스트가 값으로 준다.
  8. **고침. K6.** `layers.json`의 `testBins.about`이 자기 항목도 포함하도록 고쳤다. 맵과 다른 칸은 그대로다.
     - 대개는 다른 작업공간 크레이트의 실행 파일이다. 시험이 띄우는 시험 전용 실행 파일이면 자기 패키지를 적을 수 있다(`hbs_adapter`: `hbs-adapter-rig`, N OD-44 (a)).
     - cargo는 자기 패키지의 실행 파일을 통합 시험을 위해 스스로 짓는다. 그래서 그런 항목은 그 실행 파일을 먼저 지을 뿐이다.

#### 계획된 Win32 부름과 기능(고칠 것 1의 표)

- 원본: 이 PC의 cargo 레지스트리에 있는 windows-0.62.2 사본이다. 경로는 그 크레이트의 `src/Windows/Win32/` 아래다. 바깥 네트워크는 쓰지 않았다.
- 마지막 칸에 적은 cfg는 그 항목 바로 위의 `#[cfg(feature = ...)]` 줄이다. "없음"은 모듈의 cfg 말고 다른 cfg가 없다는 뜻이다.
- 모듈의 cfg
  - `Devices/mod.rs:11` `Win32_Devices_Communication`, `Storage/mod.rs:17` `Win32_Storage_FileSystem`.
  - `System/mod.rs`: `:17` `Win32_System_Console`, `:55` `Win32_System_IO`, `:87` `Win32_System_Performance`, `:91` `Win32_System_Power`, `:139` `Win32_System_Threading`.
  - `UI/mod.rs:29` `Win32_UI_WindowsAndMessaging`.
  - `Win32/mod.rs`: `:7` `Win32_Foundation`, `:23` `Win32_Security`.
- 기능끼리의 의존(windows `Cargo.toml`)
  - `:376` `Win32 = ["Win32_Foundation"]`, `:387` `Win32_Devices = ["Win32"]`, `:393` `Win32_Devices_Communication = ["Win32_Devices"]`.
  - 나머지 기능도 같은 꼴로 `Win32`에 이른다. 그래서 `Win32_Foundation`은 어느 기능을 켜도 켜진다.
- 계획의 출처
  - `hbs_transport`: N 계획의 계약 32c와 부록 `part-adapter.md` 1.3절의 1, 2, 6.
    - 계약 32c는 시리얼 1부의 열기, 설정, 기한, 읽기·쓰기, 비우기다. 제어선 읽기는 OD-8 (b)에 따른다.
    - TCP는 `std::net`이다. DLL 적재는 3단계에 없다(ADR 0032 D, OD-77 (a)).
  - `hbs_cli`: N 계획 6절, 7.4절의 S3-N4e, OD-31, OD-90. 부록 `part-proto.md` 1.2절의 3과 2절의 매니페스트 행.
  - `hbs_adapter`: N 계획 6절, `part-adapter.md` 2절(시스템 공통 단조 카운터).

| 크레이트 | 계획된 일 | 부름과 그 타입·상수 | 기능 | 원본의 줄과 cfg |
|---|---|---|---|---|
| `hbs_transport` | 시리얼 열기, std 길 | `std::fs::OpenOptions`(`OpenOptionsExt::share_mode(0)`), `AsRawHandle`의 값을 `HANDLE`로 | std. `HANDLE`은 `Win32_Foundation` | `Foundation/mod.rs:5291` `HANDLE`, 없음 |
| | 시리얼 열기, windows 길 | `CreateFileW` | `Win32_Storage_FileSystem` + **`Win32_Security`** | `Storage/FileSystem/mod.rs:359` `#[cfg(feature = "Win32_Security")]`, `:361` 함수 |
| | | `FILE_SHARE_NONE`, `OPEN_EXISTING`, `FILE_ATTRIBUTE_NORMAL` | `Win32_Storage_FileSystem` | `:4608`, `:7334`, `:4045`, 없음 |
| | | `GENERIC_READ`, `GENERIC_WRITE` | `Win32_Foundation` | `Foundation/mod.rs:5287-5288`, 없음 |
| | 시리얼 열기, 번호 길 | `OpenCommPort` | `Win32_Devices_Communication` | `Devices/Communication/mod.rs:116`, 없음 |
| | 설정 | `GetCommState`, `SetCommState`, `SetupComm`, `DCB`, `NOPARITY`, `ODDPARITY`, `EVENPARITY`, `ONESTOPBIT`, `TWOSTOPBITS` | `Win32_Devices_Communication` | `:90`, `:141`, `:167`, `:360`, `:713`, `:714`, `:389`, `:716`, `:772`, 없음 |
| | 기한 | `GetCommTimeouts`, `SetCommTimeouts`, `COMMTIMEOUTS` | `Win32_Devices_Communication` | `:95`, `:146`, `:308`, 없음 |
| | 제어선 읽기(OD-8 (b)) | `GetCommModemStatus`, `MS_CTS_ON`, `MS_DSR_ON`, `MS_RING_ON`, `MS_RLSD_ON` | `Win32_Devices_Communication` | `:75`, `:709-712`, 없음 |
| | 읽기·쓰기, std 길 | `std::io::Read`, `std::io::Write` | std | |
| | 읽기·쓰기, windows 길 | `ReadFile` | `Win32_Storage_FileSystem` + **`Win32_System_IO`** | `Storage/FileSystem/mod.rs:2112` `#[cfg(feature = "Win32_System_IO")]`, `:2114` 함수 |
| | | `WriteFile` | `Win32_Storage_FileSystem` + **`Win32_System_IO`** | `:2870` `#[cfg(feature = "Win32_System_IO")]`, `:2872` 함수 |
| | | `FlushFileBuffers` | `Win32_Storage_FileSystem` | `:894`, 없음 |
| | 비우기 | `PurgeComm`, `PURGE_RXCLEAR`, `PURGE_TXCLEAR` | `Win32_Devices_Communication` | `Devices/Communication/mod.rs:121`, `:759`, `:761`, 없음 |
| | 지금 있는 만큼 읽기(받은 바이트 수) | `ClearCommError`, `COMSTAT` | `Win32_Devices_Communication` | `:39`, `:353`, 없음 |
| | 닫기와 타입 있는 오류 | `CloseHandle`, `GetLastError`, `INVALID_HANDLE_VALUE`, `ERROR_FILE_NOT_FOUND`, `ERROR_ACCESS_DENIED`, `ERROR_SHARING_VIOLATION` | `Win32_Foundation` | `Foundation/mod.rs:2`, `:27`, `:5703`, `:2355`, `:1143`, `:3988`, 없음 |
| | TCP | `std::net` | std | |
| `hbs_cli` | 콘솔 제어 처리기 | `SetConsoleCtrlHandler`, `PHANDLER_ROUTINE`(되돌리는 값은 `windows::core::BOOL`) | `Win32_System_Console` | `System/Console/mod.rs:396`, `:921`, 없음. `BOOL`은 `windows_core`에 있다(`lib.rs:18` `pub use windows_core as core`) |
| | | `CTRL_C_EVENT`, `CTRL_BREAK_EVENT`, `CTRL_CLOSE_EVENT`, `CTRL_LOGOFF_EVENT`, `CTRL_SHUTDOWN_EVENT` | `Win32_System_Console` | `:782`, `:780`, `:781`, `:783`, `:784`, 없음 |
| | 무장 중 절전 막기, 첫째 길 | `SetThreadExecutionState`, `ES_CONTINUOUS`, `ES_SYSTEM_REQUIRED`, `EXECUTION_STATE` | `Win32_System_Power` | `System/Power/mod.rs:507`, `:965`, `:967`, `:971`, 없음 |
| | 무장 중 절전 막기, 둘째 길 | `PowerCreateRequest` | `Win32_System_Power` + **`Win32_System_Threading`** | `Power/mod.rs:115` `#[cfg(feature = "Win32_System_Threading")]`, `:117` 함수 |
| | | `REASON_CONTEXT`, `POWER_REQUEST_CONTEXT_SIMPLE_STRING` | `Win32_System_Threading` | `System/Threading/mod.rs:3063`, `:2568`, 없음 |
| | | `PowerSetRequest`, `PowerClearRequest`, `PowerRequestSystemRequired`, 그리고 `CloseHandle` | `Win32_System_Power`, `Win32_Foundation` | `Power/mod.rs:332`, `:105`, `:1782`, `Foundation/mod.rs:2`, 없음 |
| | 절전 알림 등록, 첫째 길 | `PowerRegisterSuspendResumeNotification` | `Win32_System_Power` + **`Win32_UI_WindowsAndMessaging`** | `Power/mod.rs:294` `#[cfg(feature = "Win32_UI_WindowsAndMessaging")]`, `:296` 함수 |
| | | `DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS`, `PDEVICE_NOTIFY_CALLBACK_ROUTINE`, `PowerUnregisterSuspendResumeNotification` | `Win32_System_Power` | `:836`, `:1244`, `:364`, 없음 |
| | 절전 알림 등록, 둘째 길 | `RegisterSuspendResumeNotification` | `Win32_System_Power` + **`Win32_UI_WindowsAndMessaging`** | `:479` `#[cfg(feature = "Win32_UI_WindowsAndMessaging")]`, `:481` 함수 |
| | | `UnregisterSuspendResumeNotification`, `HPOWERNOTIFY` | `Win32_System_Power` | `:517`, `:1073`, 없음 |
| | 알림의 깃발과 사건 | `REGISTER_NOTIFICATION_FLAGS`, `DEVICE_NOTIFY_CALLBACK`, `PBT_APMSUSPEND`, `PBT_APMRESUMESUSPEND`, `PBT_APMRESUMEAUTOMATIC` | `Win32_UI_WindowsAndMessaging` | `UI/WindowsAndMessaging/mod.rs:5587`, `:3073`, `:5417`, `:5415`, `:5412`, 없음 |
| | (계획 밖, 참고) 전원 설정 알림 | `PowerSettingRegisterNotification`, `RegisterPowerSettingNotification` | 위 등록 함수와 같다 | `Power/mod.rs:347`, `:472`, 같은 cfg |
| `hbs_adapter` | 단조 카운터 | `QueryPerformanceCounter`, `QueryPerformanceFrequency` | `Win32_System_Performance` | `System/Performance/mod.rs:866`, `:871`, 없음 |

- 굵게 적은 기능이 이 행이 더한 것이다. 나머지 이름은 앞 행부터 있던 기능으로 이미 열려 있었다.
- 켜지 않은 것
  - `Win32_System_LibraryLoader`(DLL 적재, OD-77 (a)).
  - `Win32_System_SystemServices`. `REASON_CONTEXT`의 `Version` 칸에 넣는 상수 `POWER_REQUEST_CONTEXT_VERSION`이 이 모듈에 있다(`System/SystemServices/mod.rs:3056`, 값 `0u32`). 부름은 이 기능 없이 컴파일된다. 그 상수를 이름으로 부를 때만 이 기능이 든다("리드에게 요청" 10).
- 계획 밖이지만 이 기능 집합으로 함께 열리는 것
  - `WaitCommEvent`(`Devices/Communication/mod.rs:176` `Win32_System_IO`, `:178` 함수). 사건 대기는 2부(4단계)의 것이다.
  - `Win32_UI_WindowsAndMessaging`은 창 API(창 만들기와 활성화, 메시지 보내기)도 연다("리드에게 요청" 11).
- 링크되는 DLL(같은 원본의 `link!` 줄)
  - `PowerRegisterSuspendResumeNotification`: `powrprof.dll`(`Power/mod.rs:297`).
  - `RegisterSuspendResumeNotification`, `UnregisterSuspendResumeNotification`: `user32.dll`(`:482`, `:518`).
  - `OpenCommPort`: `api-ms-win-core-comm-l1-1-1.dll`(`Devices/Communication/mod.rs:117`).
  - 어느 길을 고를지는 S3-N4e와 계약 32c가 정한다.

#### 확인한 것(고칠 것 2)

- 크레이트 홀로의 `cargo check`. 모두 이 worktree에서 토큰 스크립트로 돌렸고 종료 0이다.
  ```
  > cargo check -j 2 -p hbs_transport --locked
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s
  > cargo check -j 2 -p hbs_cli --locked
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.36s
  > cargo check -j 2 -p hbs_adapter --locked
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.75s
  ```
- 크레이트 홀로의 빌드에서 켜지는 `windows` 기능
  - 명령은 `.\tools\cargo.ps1 tree -p <크레이트> -e normal --target x86_64-pc-windows-msvc --locked --offline -f '{p} {f}'`이다. 아래는 그 출력의 `windows v0.62.2` 줄이다.
  - `-e normal`은 dev 의존의 기능을 빼고 본다. `-p hbs_rpc`의 출력에 dev 의존이 켜는 `Win32_System_Console`이 나오지 않는 것으로 확인했다.
  - 고치기 전
    - `hbs_transport`: `Win32,Win32_Devices,Win32_Devices_Communication,Win32_Foundation,Win32_Storage,Win32_Storage_FileSystem,default,std`
    - `hbs_cli`: `Win32,Win32_Foundation,Win32_Security,Win32_System,Win32_System_Com,Win32_System_Console,Win32_System_Diagnostics,Win32_System_Diagnostics_ToolHelp,Win32_System_JobObjects,Win32_System_Power,Win32_System_Threading,Win32_UI,Win32_UI_Shell,default,std`
    - `hbs_adapter`: `Win32,Win32_Foundation,Win32_Security,Win32_System,Win32_System_Diagnostics,Win32_System_Diagnostics_ToolHelp,Win32_System_JobObjects,Win32_System_Performance,Win32_System_Threading,default,std`
  - 고친 뒤
    - `hbs_transport`: `Win32,Win32_Devices,Win32_Devices_Communication,Win32_Foundation,Win32_Security,Win32_Storage,Win32_Storage_FileSystem,Win32_System,Win32_System_IO,default,std`
    - `hbs_cli`: `Win32,Win32_Foundation,Win32_Security,Win32_System,Win32_System_Com,Win32_System_Console,Win32_System_Diagnostics,Win32_System_Diagnostics_ToolHelp,Win32_System_JobObjects,Win32_System_Power,Win32_System_Threading,Win32_UI,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,default,std`
    - `hbs_adapter`: 고치기 전과 같다.
  - 표의 cfg가 요구하는 기능은 모두 고친 뒤의 줄에 들어 있다.
- 이름 확인(범위 안의 임시 줄, 커밋하지 않음)
  - `crates/hbs_transport/src/lib.rs` 끝에 `#[cfg(windows)] #[allow(unused_imports)] mod row3_probe { use windows::Win32::...; }`를 두었다.
    - 표에 있는 `hbs_transport`의 이름 가운데 서른일곱을 `use`로 불렀다. `Devices::Communication`에서 스물하나, `Foundation`에서 아홉, `Storage::FileSystem`에서 일곱이다.
    - 부르지 않은 것은 `ODDPARITY`, `EVENPARITY`, `TWOSTOPBITS`다. 같은 모듈에 있고 cfg가 없다.
  - 고치기 전 `cargo check -p hbs_transport --locked --offline`은 종료 101이었다. 풀리지 않은 이름은 셋뿐이었고, 컴파일러가 cfg 줄을 가리켰다(레지스트리까지의 경로는 줄였다).
    ```
    error[E0432]: unresolved import `windows::Win32::Storage::FileSystem::CreateFileW`
    ...\windows-0.62.2\src\Windows\Win32\Storage\FileSystem\mod.rs:361:15
    359 | #[cfg(feature = "Win32_Security")]
    error[E0432]: unresolved import `windows::Win32::Storage::FileSystem::ReadFile`
    ...\windows-0.62.2\src\Windows\Win32\Storage\FileSystem\mod.rs:2114:15
    2112 | #[cfg(feature = "Win32_System_IO")]
    error[E0432]: unresolved import `windows::Win32::Storage::FileSystem::WriteFile`
    ...\windows-0.62.2\src\Windows\Win32\Storage\FileSystem\mod.rs:2872:15
    2870 | #[cfg(feature = "Win32_System_IO")]
    error: could not compile `hbs_transport` (lib) due to 3 previous errors
    ```
  - 고친 뒤 같은 명령은 `Checking windows v0.62.2`, `Checking hbs_transport`, `Finished`로 끝났다(종료 0).
  - `crates/hbs_adapter/src/lib.rs`에는 `QueryPerformanceCounter`, `QueryPerformanceFrequency`의 `use`를 두고 `cargo check -p hbs_adapter --locked --offline`을 돌렸다. 종료 0이다.
  - 두 파일은 원래 바이트로 되돌렸다. 그 뒤 `git status`에 `src` 파일이 나오지 않았고, 두 gate는 되돌린 트리에서 돌렸다.
  - `hbs_cli`의 `src`는 범위 밖이라 이 확인을 하지 않았다. `hbs_cli`의 근거는 원본의 cfg와 위의 기능 줄이다.
- 로그는 `D:\hbstudio-wt\g1\target\s3c0\row3\`에 있다.
  - `check-<크레이트>.log`, `tree-<크레이트>.log`(고친 뒤).
  - `probe-transport-before.log`, `probe-transport-after.log`, `probe-adapter-after.log`.
  - `gate-full-row3.log`, `gate-core-row3-precommit.log`, `gate-core-row3.log`.
  - 고치기 전의 `cargo tree` 출력은 파일로 남기지 않았다. 위의 "고치기 전" 줄은 그때의 출력에서 옮긴 것이다.

### 둘째 행(판정 8절의 3)

- 커밋: `c0d17f201fb10d5f1bc59859ffabfbe4e629c10e`. 앞 행의 커밋 `21108c1` 위에 하나를 더했다. 보고한 커밋은 다시 쓰지 않았다.
- 바뀐 파일은 넷이다: `crates/hbs_files/Cargo.toml`, `crates/hbs_workspace/Cargo.toml`, `tools/policy/layers.json`, `Cargo.lock`. 모두 범위 파일 안이다(`protected crates/hbs_files/Cargo.toml`은 주도 세션이 더했다). 작업 트리는 깨끗하다.
- 같은 worktree에서 전체 gate(`-Mode full`)와 핵심 gate가 PASS했다. 핵심 gate는 커밋 앞과 뒤에 한 번씩 돌렸다.
- fix.md의 더할 것마다 한 일
  1. **고침. `hbs_files` → `hbs_plan`의 일반 간선.**
     - `crates/hbs_files/Cargo.toml`의 `[dependencies]`에 `hbs_plan.workspace = true`를 더했다. 근거 주석도 달았다. S3-CX의 import 매핑이 `hbs_plan::ImportSource`를 부르고, `layers.json`이 `@pure_data`로 그 간선을 허용한다는 내용이다.
     - `layers.json`의 `hbs_files` 항목은 이미 `@pure_data`라서 바꾸지 않았다.
     - `hbs_files`의 `fixtures` 기능은 그대로 두었고, `hbs_plan/fixtures`를 전달하지 않았다(아래 "설계 결정과 이유"의 8).
     - 순환은 없다. `hbs_plan`은 `hbs_files`에 의존하지 않는다.
  2. **고침. `hbs_workspace`의 `fixtures`가 `hbs_plan/fixtures`를 켠다.** `hbs_workspace`는 이미 `hbs_plan`에 일반으로 의존한다(계약 27 행 b). 그래서 기능 줄만 더했고 간선은 더하지 않았다.
  3. **고침. `hbs_workspace`의 `fixtures`가 `hbs_machine_store/fixtures`를 켠다.**
     - 일반 간선 `hbs_machine_store`는 앞 행에 있다. 여기서는 기능 줄만 더했다.
     - `machine-store-app` 규칙은 그대로다.
     - 기능 목록은 한 줄 배열에서 여러 줄 배열로 바꾸었다(`hbs_files`, `hbs_plan`, `hbs_machine_store`의 꼴). 두 줄의 근거 주석도 더했다.
  4. **고침. `testBins.map`에 `"hbs_simhost": ["hbs_testkit"]`을 넣었다.** `hbs_cli` 줄 바로 다음에 한 줄을 더했다. `testBins.about`과 다른 줄은 그대로 두었다. `testBins.about`은 셋째 행이 고쳤다.
- `Cargo.lock`의 바뀜
  - 토큰 스크립트로 `--locked` 없이 `cargo metadata --format-version 1 --offline`을 돌려 다시 썼다. `update`는 쓰지 않았다.
  - 한 줄이 늘었고 지운 줄은 없다. `hbs_files` 항목의 `dependencies`에 `"hbs_plan"`이 생겼다.
  - 새 패키지, 새 외부 패키지, 판이 바뀐 패키지는 없다.
  - 기능 줄(2, 3)과 `layers.json`(4)은 lock을 바꾸지 않는다.
- 위 넷 밖의 매니페스트, 정책, 문서는 고치지 않았다. 의존성 대장(`docs/architecture/dependencies.md`) 1장은 외부 크레이트의 사용처만 적으므로 이 행에서 바뀔 줄이 없다.
- 첫 전체 gate가 지난 뒤 `hbs_workspace`의 새 주석 한 줄을 고쳤다. 처음에는 근거로 `tools/README.md`의 "Fixture paths"를 적었다. 그 규칙은 실제로는 "The `fixtures` feature in the manifests" 항목에 있어서 그 이름으로 바꿨다. 고친 뒤 전체 gate와 핵심 gate를 다시 돌렸다.

### 본문(앞 행)

- 커밋: `21108c1b7b57c6c993c7d1353822a123cc79541c`. base는 `b1900cc`이고, 이 행의 커밋은 그것 하나였다.
  - 바뀐 경로는 57이었다(둘째 행까지 58).
  - 핵심 gate(이 꾸러미의 범위 파일)와 전체 gate(`-Mode full`)가 같은 worktree에서 PASS했다. 핵심 gate는 커밋 뒤에 한 번 더 돌려 PASS를 다시 확인했다.
- 한 일
  - 뿌리 `Cargo.toml`: `members`에 열다섯을 더했다(N 일곱 다음에 G 여덟). `[workspace.dependencies]`에 path 항목 열다섯을 더했다. 구성원은 38이다.
  - 새 크레이트 열다섯은 각각 셋을 가진다.
    - 매니페스트: `[package]`의 작업공간 필드와 `[lints] workspace = true`.
    - 크레이트 doc 주석만 든 `src\lib.rs`. `hbs_driver_std`는 `fn main() {}`만 든 `src\main.rs`다.
    - doc 주석만 든 통합 시험 대상 `tests\<크레이트>.rs` 하나.
    - 공개 항목, `NotInThisStage`, `fixtures` 모듈, 손으로 지은 값은 없다.
  - `crates\hbs_debug\clippy.toml`은 `tools\policy\clippy-pure.toml`의 바이트 사본이다.
  - 시험 전용 실행 파일 둘. 둘 다 doc 주석과 `fn main() {}`뿐이다.
    - `hbs_simhost`의 `[[bin]] hbs-sim-faults`(`src\bin\hbs-sim-faults\main.rs`).
    - `hbs_adapter`의 `[[bin]] hbs-adapter-rig`(`src\bin\hbs-adapter-rig\main.rs`).
  - 기존 매니페스트 넷
    - `hbs_cli`
      - 일반 의존: `hbs_link`, `hbs_machine_store`, 그리고 Windows 대상 `windows`의 `Win32_System_Console`·`Win32_System_Power`(셋째 행이 기능 셋을 더했다).
      - dev 의존: `hbs_link`·`hbs_engine`·`hbs_machine_store`의 `fixtures`.
      - `[features]`는 두지 않았다.
    - `hbs_simhost`: `[[bin]]` 하나만 더했다. 의존 줄은 그대로다.
    - `hbs_workspace`: 일반 `hbs_machine_store`, dev로 그 `fixtures`.
    - `hbstudio`: 일반으로 새 여덟, dev로 새 여덟의 `fixtures`.
  - `Cargo.lock`: `update` 없이, `--locked` 없는 `cargo metadata --offline`으로 다시 썼다(아래 "의존성과 lock 변경").
  - `tools\policy\layers.json`
    - `crates.hbs_workspace.deps`에 `hbs_machine_store`.
    - `testBins.map`에 지시 표 그대로 아홉 줄.
    - `api`에 규칙 `machine-store-app` 하나.
    - 그 밖의 `crates`, `sets`, `pureOrder`, `reach`, 기존 `api` 규칙, `testBins.about`은 그대로였다.
  - 판정 6절 2의 첫 항("같은 병합에서 맞춘다")에 따라 문서 둘을 고쳤다.
    - `tools\README.md` 금지 API 절의 규칙 목록에 `machine-store-app` 글머리 하나.
    - `docs\architecture\dependencies.md` 1장 표의 사용처 줄 여섯(`gpui`, `serde`, `serde_json`, `futures`, `windows`, `proptest`). `serde_json`의 용도 칸에 "PC 단위 저장 파일"을 더했다.
- 계획과 달라진 곳과 이유
  - 수용 7(V-8의 첫째)은 worktree의 `hbs_workspace` 파일로 보이지 못했다. 판정 6절 2가 범위 밖 파일의 임시 변경을 막았기 때문이다.
    - 대신 이 worktree의 `target\` 아래에 커밋의 사본(따로 된 저장소)을 만들고, 이 worktree의 gate를 `-Tree`로 그 사본에 돌렸다. 이 방식은 다시 쓰지 않는다(판정 11절의 K5).
    - worktree의 범위 밖 파일은 고치지 않았다.
    - 수용 7의 판정은 "확인 못 함"이다. 사본의 결과는 참고로 "수용 기준별 근거"의 7에 있다.
  - 판정 6절 2의 둘째 항(부록의 dev 간선)에 따라 지시 표에 없던 것 둘을 넣었다.
    - `hbs_machine_store`의 dev `proptest`: `part-engine.md` 2절의 "필요하면".
    - `hbs_adapter`의 dev `hbs_schema` `fixtures`: `part-adapter.md` 2절의 "위 크레이트의 `fixtures`". 위 크레이트 `hbs_rpc`, `hbs_wire`, `hbs_schema` 가운데 `fixtures` 기능이 있는 것은 `hbs_schema` 하나다.
  - **사고 하나(AGENTS 6절 위반, 확인 필요).**
    - V-8 탐침의 첫 시도에서, 사본에 든 `rust-toolchain.toml`이 worktree의 rustup override보다 가까웠다. 그래서 rustup이 기계 기본 host로 `1.98.1-x86_64-pc-windows-gnu`를 자동으로 설치했다.
    - gate는 toolchain 단계에서 "Wrong toolchain ... host=x86_64-pc-windows-gnu"로 멈췄다. 빌드는 없었다.
    - toolchain은 설치하지도 지우지도 않는다는 규칙이 있어서 지우지 않았다.
    - 그때의 `rustup toolchain list`: `stable-x86_64-pc-windows-gnu (default)`, `1.98.1-x86_64-pc-windows-gnu`(이번에 생김), `1.98.1-x86_64-pc-windows-msvc (active)`. override 목록은 바뀌지 않았다.
    - 두 번째 시도부터 세 가지를 바꿨고, 그 뒤로 설치는 없었다.
      - 사본의 `rust-toolchain.toml`을 지웠다.
      - 그 프로세스에 `RUSTUP_AUTO_INSTALL=0`을 두었다.
      - gate를 돌리기 전에 사본의 활성 toolchain이 `1.98.1-x86_64-pc-windows-msvc (directory override for 'D:\hbstudio-wt\g1')`인지 확인했다.
    - 둘째 행과 셋째 행은 `target\` 아래 사본을 쓰지 않았다. 셋째 행은 toolchain을 설치하거나 지우지 않았다.
- 주도 세션에 넘길 요청은 맨 끝 "리드에게 요청"에 있다.

## 수용 기준별 근거

1. 핵심 gate와 전체 gate가 PASS다(아래 "gate 출력", 셋째 행의 커밋).
   - 전체 gate의 기본 기능 빌드 줄: `Executables built with default features: ... hbs-sim-faults (hbs_simhost), ... hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std); 37 workspace crate(s) built, none with fixtures on`.
   - 새 실행 파일 셋이 `fixtures` 없이 지어졌다.
   - 둘째 행의 기능 줄(`hbs_workspace`의 `fixtures`)은 dev 간선으로만 켜진다. 그래서 이 줄과 매니페스트의 `fixtures` 경로 검사(`layers`)가 그대로 지났다.
2. `[gate] Layers: 38 workspace crate(s) checked against the policy`.
   - 새 열다섯의 이름과 계층은 `layers.json` `crates`의 항목(바꾸지 않음)과 설계 11장 표 그대로다.
     - N: IO 다섯, 실행 파일 `hbs_driver_std`, 순수 `hbs_debug`.
     - G: UI 여섯, 모델 `hbs_station`, `hbs_runs`.
   - 크레이트마다 `tests\<크레이트>.rs`가 하나다. gate 시험 단계에서 `Running tests\hbs_<크레이트>.rs`로 돌았고, `integrationTests.max` = 1을 지난다.
3. 새 소스는 `//!` doc 주석뿐이다. 실행 파일이면 거기에 `fn main() {}`이 더해진다.
   - `[gate] Scans: ... stage-stub marker NotInThisStage found 0 time(s)`.
   - `src\fixtures\`는 없다.
   - 시험 대상은 컴파일되고, 시험 0개로 지난다.
4. 간선과 기능, 그리고 그것을 쓸 행(계획에서):

   | 크레이트 | 더한 간선·기능 | 쓸 행 |
   |---|---|---|
   | `hbs_machine_store` | 일반 `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `serde`(`derive`), `serde_json` | 계약 51 S3-C1 g, 본문 S3-N3(N OD-40 (a)) |
   | | dev `hbs_testkit`, `proptest` | S3-C1 g, S3-N3(고아와 둘째 엔진의 프로세스 시험, 저장 파일의 속성 시험) |
   | | 기능 `fixtures` | S3-C1 g(시험 자리에 신뢰 기록을 쓰는 함수, N OD-42). 쓰는 곳: `hbs_cli` dev(S3-N6, S3-GATE), `hbs_workspace` dev(S3-GW2), `hbs_workspace`의 `fixtures`(둘째 행, S3-GW2) |
   | `hbs_transport` | 일반 `hbs_schema`, `hbs_bench`(S3-CB의 주소 타입). Windows `Win32_Devices_Communication`, `Win32_Foundation`, `Win32_Storage_FileSystem`, 그리고 셋째 행의 `Win32_Security`, `Win32_System_IO` | 계약 32c S3-C3a b, 본문 S3-N5a(시리얼 1부의 열기, 설정, 기한, 제어선 읽기, 읽기·쓰기, 비우기. 부름마다의 기능은 셋째 행의 표) |
   | | dev `hbs_testkit` | S3-N5a(루프백 TCP 상대, L-4) |
   | `hbs_link` | 일반 `hbs_schema`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_rpc`, `hbs_wire`, `futures`(`executor`) | 계약 32b·34c S3-C2b b1, 본문 S3-N4l, S3-N6c |
   | | dev `hbs_testkit` | S3-N4l, S3-GATE |
   | | 기능 `fixtures`(연습 세션 호스팅, ADR 0032 C 3) | S3-C2b b1, S3-N4l. 쓰는 곳: `hbs_cli` dev(S3-GATE) |
   | `hbs_engine_client` | 일반 `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`. dev `futures`(`executor`), `hbs_testkit` | 계약 33d S3-C2a a3, 본문 S3-N4c, S3-N4e(`crates/hbs_engine_client/tests/**`) |
   | `hbs_adapter` | 일반 `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`(`executor`). Windows `Win32_System_Performance` | 계약 34r S3-C3a c, 본문 S3-N5b(`Stamp`, 시계 `adapter`) |
   | | dev `hbs_testkit`, `hbs_schema`(`fixtures`). `[[bin]] hbs-adapter-rig` | S3-C3a c, S3-N5b(N OD-44 (a)) |
   | `hbs_driver_std` | `[[bin]] hbs-driver-std`. 일반 `hbs_adapter`, `hbs_transport`, `hbs_wire`, `hbs_files`, `hbs_bench`, `hbs_catalog`, `hbs_schema`, `futures`(`executor`). dev `hbs_testkit` | 계약 35 S3-C3a d, 본문 S3-N5c(루프백 상대) |
   | `hbs_debug` | 일반 `hbs_text`, `hbs_schema`, `hbs_plan`. dev `proptest`와 그 셋의 `fixtures`. `clippy.toml` | 계약 54 S3-C4 d, 본문 S3-N7 |
   | `hbs_cli` | 일반 `hbs_link` | S3-N4l(호스트 고리 옮김), S3-N4e |
   | | 일반 `hbs_machine_store` | S3-N6(허가와 적합성 결과 읽기, 잠금) |
   | | Windows `Win32_System_Console`, `Win32_System_Power`, 그리고 셋째 행의 `Win32_Foundation`, `Win32_System_Threading`, `Win32_UI_WindowsAndMessaging` | S3-N4e(콘솔 제어 처리기, 무장 중 절전 막기, 절전 알림 등록. 부름마다의 기능은 셋째 행의 표) |
   | | dev `hbs_link`·`hbs_engine`·`hbs_machine_store`의 `fixtures` | S3-GATE, S3-N6(Step 0 3.5, 4절 S3-C0의 4) |
   | `hbs_simhost` | `[[bin]] hbs-sim-faults` | S3-C1 d(골격), 결함 모드 본문 S3-F1 |
   | | `testBins` `hbs_testkit`(둘째 행) | S3-C1 d, S3-F1의 `hbs_simhost` 시험이 `hbs-peer.exe`를 띄운다(`part-engine.md` 2절, 판정 8절의 3이 받은 앞 보고의 요청 4) |
   | `hbs_files` | 일반 `hbs_plan`(둘째 행) | S3-CX(import 매핑이 `hbs_plan::ImportSource`를 부른다, S3-CX 지시 수용 6, 판정 8절의 3) |
   | `hbs_workspace` | 일반 `hbs_machine_store`, dev 그 `fixtures` | G 행 d1, S3-GW2(G OD-35) |
   | | 기능 `fixtures`에 `hbs_plan/fixtures`(둘째 행) | S3-CGa1(S3-C4p의 손 값 `hbs_plan::fixtures`, 판정 8절의 2와 3) |
   | | 기능 `fixtures`에 `hbs_machine_store/fixtures`(둘째 행) | S3-GW2(`hbs_workspace`의 `src/fixtures/`가 저장의 fixture를 부른다, 앞 보고의 요청 5) |
   | `hbs_view_steps`, `hbs_view_command` | G 계획 6.1절의 일반·dev 간선, 기능 `fixtures` | 계약 56 S3-CGa a1, 본문 S3-G1, S3-GW1 |
   | `hbs_view_problems`, `hbs_view_diagram` | 같다 | 계약 57 S3-CGb b1, 본문 S3-G2 |
   | `hbs_station`, `hbs_runs` | 같다(`futures`는 일반, `hbs_runs`는 dev `hbs_record` `fixtures`) | 계약 36 S3-CGc c1, 본문 S3-G3 |
   | `hbs_view_run`, `hbs_view_results` | 같다(dev `hbs_runs` `fixtures`) | 계약 58 S3-CGc c2, 본문 S3-G4 |
   | `hbstudio` | 일반 새 여덟, dev 새 여덟의 `fixtures` | G 행 b2, d2, S3-G5a, S3-G5b |

   - 이 밖의 간선과 외부 크레이트는 없다. 지시 표 밖의 `windows` 기능은 셋째 행이 판정 11절(fix.md 고칠 것 1)에 따라 더한 다섯뿐이다(`hbs_transport`의 둘, `hbs_cli`의 셋).
   - 기능 전달(`fixtures = [...]`)은 "설계 결정과 이유"의 2와 8에 있다.
5. `Cargo.lock`은 base보다 209줄이 늘었고 지운 줄은 0이다. 앞 행이 208줄, 둘째 행이 1줄이다. 셋째 행은 lock을 바꾸지 않았다.
   - 새 `[[package]]`는 열다섯이고 모두 `hbs_*`다(`version = "0.1.0"`, source와 checksum 없음). 패키지 수는 659에서 674가 되었다.
   - 기존 항목은 의존 줄만 바뀌었다.
     - `hbs_cli`: +`hbs_link`, +`hbs_machine_store`, +`"windows 0.62.2"`.
     - `hbs_workspace`: +`hbs_machine_store`.
     - `hbstudio`: +새 여덟.
     - `hbs_files`: +`hbs_plan`(둘째 행).
     - 새 `hbs_transport`, `hbs_adapter` 항목에는 `"windows 0.62.2"`가 있다.
   - 새 외부 패키지도, 판이 바뀐 패키지도 없다.
   - Windows 그래프는 앞 행에서 확인했다. 둘째 행과 셋째 행은 외부 의존의 판을 바꾸지 않았다.
     - `cargo tree --workspace --all-features --target x86_64-pc-windows-msvc -i windows@0.57.0`과 `-i windows@0.61.3`은 "nothing to print"다.
     - `-i windows@0.62.2 --depth 1`은 `accesskit_windows`, `gpui`, `gpui_windows`, `hbs_adapter`, `hbs_cli`, `hbs_files`, `hbs_rpc`, `hbs_transport`를 보인다.
     - 그러므로 Windows 그래프의 `windows`는 0.62.2 하나다.
6. `git diff b1900cc -- tools/policy/layers.json`의 바뀜은 아래뿐이다.
   - `hbs_workspace` 줄 하나.
   - `api` 배열 끝의 규칙 하나.
   - `testBins.map`. 한 줄 맵이 열 줄 맵이 되었다. 지시 표의 아홉 줄에 둘째 행의 `hbs_simhost` 한 줄(fix.md 더할 것 4)이 더해졌다.
   - `testBins.about`의 글(셋째 행, 판정 11절의 K6).
7. V-8의 첫째: **worktree 안에서는 확인 못 함. 사본 탐침의 결과는 참고이고 그 방식은 다시 쓰지 않는다.**
   - 판정 6절 2대로 worktree의 범위 밖 파일(`hbs_workspace`의 `src`와 `tests`)은 고치지 않았다. 범위 안에서는 이 규칙에 걸리는 파일을 만들 수 없다. 그래서 이 커밋의 worktree에서는 이 기준을 보이지 못했다. 주도 세션이 규칙을 좁힐 때 직접 본다(판정 6절 2).
   - 참고: 앞 행의 사본 탐침(판정 11절 K5가 다시 쓰지 않게 한 방식)
     - 탐침 스크립트는 이 worktree의 `target\s3c0\probe-v8.ps1`이다.
     - 탐침이 한 일
       1. `git archive 21108c1b... -- . ':(exclude)legacy'`로 사본을 `target\s3c0\probe-v8\`에 풀고, 따로 `git init`했다.
       2. `crates\hbs_workspace\src\lib.rs` 끝에 `pub type ProbeStore = hbs_machine_store::ProbeItem;`를 넣었다.
       3. `crates\hbs_workspace\tests\hbs_workspace.rs` 끝에 `fn probe_store_path() { let _ = hbs_machine_store::ProbeItem; }`를 rustfmt 꼴로 넣었다.
       4. 사본에서 커밋하고, 이 worktree의 gate로 사본을 검사했다.
     - 명령: `powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio-wt\g1\tools\gate.ps1 -Mode full -Tree D:\hbstudio-wt\g1\target\s3c0\probe-v8`
     - 실패 줄(원문):
       ```
       [gate] START layers
       > cargo metadata --format-version 1 --all-features --locked
       [gate]   hbs_workspace: crates/hbs_workspace/src/lib.rs:116: [machine-store-app] uses hbs_machine_store::ProbeItem (forbidden: hbs_machine_store)
       [gate]   hbs_workspace: crates/hbs_workspace/tests/hbs_workspace.rs:68: [machine-store-app] uses hbs_machine_store::ProbeItem (forbidden: hbs_machine_store)
       [gate] FAIL [layers]: 2 layer violation(s) (listed above)
       ```
     - 사본이 커밋과 다른 곳
       - `legacy\`가 없다. Windows tar가 그 안의 파일 이름 하나를 쓰지 못한다. `legacy\`는 작업공간과 모든 훑기 밖이고, full 모드에는 paths 단계가 없다.
       - `rust-toolchain.toml`이 없다. 위 사고 때문에, 사본이 worktree의 override 아래에 들게 하려고 뺐다.
       - 탐침 두 줄이 있다.
       - 빌드를 막는 `probe-backstop.txt`(UTF-8이 아닌 바이트)가 있다. layers가 지나더라도 scans에서 멈춰 사본을 빌드하지 않게 하려는 것이다.
     - layers의 위반은 이 두 줄뿐이었다.
   - 둘째 행과 셋째 행은 이 규칙을 바꾸지 않았다. `hbs_workspace`의 `fixtures`가 `hbs_machine_store/fixtures`를 켜도, 규칙은 `src/fixtures/`와 `tests/`에서도 그 크레이트의 모든 경로를 막는다. 두 행 모두 이것을 다시 탐침하지 않았다.
8. V-7: **gate 출력으로는 세 항목(`hbs_station`, `hbs_runs`, `hbstudio`)이 각각 작동하는지 가를 수 없다.**
   - 핵심 gate의 시험 단계는 `> cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins --all-features --locked`로 실행 파일을 지었고, 그 뒤 `cargo test`가 지났다.
   - 이 줄은 세 항목을 가르지 못한다.
     - 핵심 모드는 선택된 크레이트마다 `testBins.map`의 목록을 합치고 겹침을 없앤다(`gate.ps1:1738-1745`).
     - 이 가지의 선택에는 바뀐 파일의 주인 크레이트가 언제나 든다. 그 가운데 `hbs_cli`(`hbs_simhost`, `hbs_testkit`, `hbs_driver_std`)와 `hbs_engine_client`(`hbs_cli`, `hbs_simhost`, `hbs_testkit`)의 목록이, 세 항목이 부르는 패키지(`hbs_testkit`, `hbs_cli`, `hbs_simhost`)를 이미 모두 담고 있다.
     - 그래서 세 줄을 지워도 같은 빌드 줄이 나온다. 다른 범위 파일로 돌려도 바뀐 파일의 주인은 선택된다. 그래서 이 가지에서는 G 크레이트만 고르는 실행을 만들 수 없다.
   - 이 행이 확인한 것
     - 맵의 열쇠 열 개와 값이 모두 작업공간 크레이트의 패키지 이름과 같다. `crates\*\Cargo.toml`의 `name`과 스크립트로 대조했다.
     - gate는 열쇠를 검증하지 않고 선택된 크레이트 이름으로 찾기만 한다(`gate.ps1:1740`). 그래서 철자가 틀린 열쇠는 말없이 빠진다. 철자가 맞으므로, 그 크레이트가 선택되면 그 목록이 쓰인다. 이것은 코드를 읽고 얻은 결론이고 실행으로 본 것은 아니다.
   - 가를 수 있는 때: 바뀐 파일이 G 크레이트에만 있는 행의 핵심 gate다. 예를 들어 S3-CGc c1에서 `hbs_station`과 `hbs_runs`만 선택되면, 빌드 줄은 `-p hbs_testkit` 하나가 된다.
   - 빈 G 여덟은 `hbs_engine_client`, `hbs_machine_store`로 가는 간선을 지닌 채 `layers`(deps, reach, gpui 종류), `api`, clippy, 통합 시험 대상 규칙을 지났다.
9. 핵심 gate는 `[gate] Paths: 58 changed path(s) authorized`를 냈다. 셋째 행의 열일곱 파일은 모두 앞 행까지의 58 경로 안에 있다. 바뀐 경로는 범위 파일의 `path`와 `protected`에 든 것뿐이다. 아래는 모두 그대로다.
   - 기존 크레이트의 `src`와 `tests`. 범위가 연 `crates/hbs_simhost/src/bin/`만 바뀌었다. 셋째 행의 이름 확인 줄은 범위 안의 `src/lib.rs` 둘에 잠시 두었다가 되돌렸고, 커밋하지 않았다.
   - `fixtures\`, `packs\`.
   - `layers.json` 밖의 `tools\`. 범위가 연 `tools/README.md`만 바뀌었다.
   - `docs\`. 범위가 연 `docs/architecture/dependencies.md`만 바뀌었다.
   - `crates\hbs_rpc\Cargo.toml`.

## 설계 결정과 이유

1. **시험 전용 실행 파일 둘의 이름과 자리.**
   - `hbs-sim-faults`(`hbs_simhost`): 계획의 가칭을 그대로 썼다. 제품 이름 `hbs-sim`과 짝이 보이고, 계획과 부록이 이미 이 이름을 쓰므로 S3-C1 d가 문서에 옮길 것이 없다. 버린 안은 `hbs-sim-fault`(단수)와 `hbs-fault-sim`(제품 접두에서 벗어남)이다.
   - `hbs-adapter-rig`(`hbs_adapter`): "시험 장치"를 rig로 옮겼다. `names.json`에 든 낱말이 아니다. 버린 안:
     - `hbs-adapter-probe`: `hbs probe`의 탐침과 헷갈린다.
     - `hbs-adapter-mock`: 가짜를 뜻하는 낱말은 옛 어휘 쪽이다.
     - `hbs-adapter-test`: cargo의 시험 실행 파일과 헷갈린다.
   - 소스 자리는 `src\bin\<이름>\main.rs`이고 `[[bin]]`에 경로를 적었다.
     - 뒤의 행이 그 실행 파일에 모듈을 더할 때 `src\bin\<이름>\` 아래에 둘 수 있다.
     - `src\bin\` 바로 아래의 `.rs` 파일이 cargo의 자동 발견으로 다른 실행 파일이 되는 일도 피한다.
   - `hbs_simhost`에는 라이브러리 대상이 없다. `src\lib.rs`를 더하면 cargo가 매니페스트를 바꾸지 않고도 찾는다. 그 경로는 S3-C1 d의 범위 `crates/hbs_simhost/src/**` 안이다.
2. **N 일곱의 `[features]`와 기능 전달.**
   - `fixtures`는 다른 크레이트의 매니페스트가 이름으로 부르는 크레이트에만 두었다. W-6의 뜻(손 기준은 크레이트를 넘는 것만 둔다)을 따른 것이다. N에서는 `hbs_machine_store`, `hbs_link`이고, 여기에 G 여덟이 더해진다.
   - `hbs_transport`, `hbs_engine_client`, `hbs_adapter`, `hbs_driver_std`, `hbs_debug`에는 기능이 없다. 계획 어디에도 그 `fixtures`를 dev로 켜는 소비자가 없다.
   - 둔 `fixtures`는 그 크레이트의 일반 작업공간 의존 가운데 `fixtures`가 있는 것을 모두 켠다. fixture 코드는 일반 의존만 이름으로 부를 수 있고, 뒤의 행은 매니페스트를 고치지 못하기 때문이다(T-13, G-27, `hbs_view_source`의 전례 주석).
   - 특히 `hbs_link/fixtures`는 `hbs_engine/fixtures`를 켠다. 연습 세션의 엔진 쪽 갈래가 `hbs_engine`의 `fixtures` 뒤에 있기 때문이다(ADR 0032 C 3).
   - 이 기능은 dev 간선으로만 켜진다. gate의 매니페스트 경로 검사와 기본 기능 빌드가 지났다.
   - 버린 안: G 여덟을 기존 `hbs_ui`, `hbs_shell`처럼 `fixtures = []`로 두는 것. 그러면 `hbstudio`의 시험 빌드에서 `hbs_runs`의 fixture가 `hbs_record::fixtures`의 손 기록을 쓸 길이 없다.
3. **`hbs_adapter`의 단조 카운터 기능은 `Win32_System_Performance`다.**
   - `QueryPerformanceCounter`와 `QueryPerformanceFrequency`가 그 모듈에 cfg 없이 있다(windows-0.62.2 소스 `Win32/System/Performance/mod.rs:866`, `:871`).
   - QPC는 시스템 공통이다. 그래서 다른 프로세스(엔진 호스트)가 읽은 같은 카운터 값과 견줄 수 있다. 설계 7장의 "시스템 공통 단조 카운터"다.
   - 버린 안
     - `GetTickCount64`(`Win32_System_SystemInformation`): 해상도가 밀리초다.
     - `QueryUnbiasedInterruptTime`(`Win32_System_WindowsProgramming`): 잠든 시간을 빼는, 뜻이 다른 카운터다.
4. **`hbs_machine_store`의 `serde` `derive`.**
   - N OD-40 (a)가 저장 파일의 모양을 이 크레이트의 serde 구조체로 정했다.
   - 뒤의 행은 기능을 더할 수 없으므로 지금 `derive`를 켰다(`hbs_workspace`, `hbs_shell`의 전례).
   - serde_derive는 이미 lock에 있어 lock은 바뀌지 않았다.
5. **`testBins.map`의 `hbs_adapter: ["hbs_adapter"]`.** N OD-44 (a)대로 두었다. 핵심 gate가 `-p hbs_adapter --bins`를 지었고 문제는 없었다. `testBins.about`은 셋째 행이 이 항목을 포함하도록 고쳤다.
6. **`api` 규칙.** Step 0 3.7절의 꼴 그대로이고 `about`에 근거를 적었다. 넓히거나 좁히지 않았다.
7. **매니페스트 주석.** 간선마다 계획의 근거와 그것을 쓸 행을 짧은 영어 주석으로 적었다. 기존 매니페스트의 꼴이다.
8. **둘째 행: `hbs_files`의 `fixtures`는 `hbs_plan/fixtures`를 전달하지 않는다.**
   - 이 결정은 위 2의 규칙(일반 작업공간 의존의 `fixtures`를 모두 켠다)에서 벗어난다. 이유는 셋이다.
     - fix.md가 든 것은 일반 간선 하나이고, 그 밖의 매니페스트 변경은 막았다("하지 않을 것").
     - S3-CX의 import 매핑은 `hbs_plan::ImportSource` 타입을 부를 뿐이다. 계획과 S3-CX 지시 어디에도 `hbs_files::fixtures`가 `hbs_plan::fixtures`를 부르는 곳이 없다.
     - `hbs_files`를 dev로 부르는 크레이트(`hbs_workspace`, `hbs_cli`)는 `hbs_plan`의 `fixtures`를 따로 켠다.
   - 버린 안: 전달 줄을 더하는 것. 위 2의 꼴과는 맞지만 fix.md 밖이다.
   - 뒤의 행이 필요로 하면 주도 세션이 병합 전에 정한다("리드에게 요청"의 8).
9. **둘째 행: 자리와 꼴.**
   - `testBins.map`의 `hbs_simhost` 줄은 `hbs_cli` 줄 다음에 두었다. 같은 실행 파일 묶음(`hbs_simhost`, `hbs_testkit`)을 쓰는 N 엔진 쪽 줄끼리 모은 것이다. 맵의 순서는 gate에 뜻이 없다.
   - `hbs_workspace`의 `fixtures`는 항목이 다섯이 되어 여러 줄 배열로 바꾸었다(`hbs_files`, `hbs_plan`, `hbs_machine_store`의 꼴).
10. **셋째 행: 갈리는 길은 모두 컴파일되게 했다.**
    - 시리얼(K2): std 길과 windows 길 가운데 어느 쪽을 쓸지는 계약 32c가 고른다. 뒤의 행은 매니페스트를 고칠 수 없다(T-13). 그래서 두 길에 드는 `Win32_Security`와 `Win32_System_IO`를 모두 켰다(fix.md 고칠 것 1).
    - 같은 까닭으로 절전 막기와 절전 알림 등록도 두 길을 다 열었다.
      - 절전 막기: `SetThreadExecutionState`, 그리고 `PowerCreateRequest`의 꼴.
      - 절전 알림 등록: `PowerRegisterSuspendResumeNotification`, 그리고 `RegisterSuspendResumeNotification`.
      - 둘째 길들에 더 드는 기능은 `Win32_System_Threading` 하나다. 그 기능은 이미 기능 통일로 `hbs_cli`의 빌드에 켜져 있어 빌드가 바뀌지 않는다.
    - 버린 안: 한 길만 여는 것. 그러면 계약 행이 할 선택을 이 비계가 미리 정하게 된다. 계획은 그 선택을 정하지 않았다.
11. **셋째 행: 기능 통일로 이미 켜진 기능도 그 크레이트의 매니페스트에 적었다.**
    - 해당하는 것은 `hbs_cli`의 `Win32_System_Threading`(`hbs_rpc`에서 온다)과 `Win32_Foundation`(windows의 `Win32` 기능에서 온다)이다.
    - 대장 1장 규칙에서 기능 목록의 원천은 그 크레이트의 매니페스트다. 다른 크레이트의 기능이 바뀌어도 이 크레이트의 부름이 깨지지 않게 하려는 것이다.
    - 빌드는 바뀌지 않는다(위 기능 줄의 고치기 전과 뒤).
12. **셋째 행: `Win32_System_SystemServices`는 켜지 않았다.**
    - 계획된 부름이 이 모듈에서 쓰는 것은 상수 `POWER_REQUEST_CONTEXT_VERSION`(값 0) 하나다. 부름 자체는 이 기능 없이 컴파일된다.
    - 5654줄짜리 모듈을 상수 이름 하나 때문에 켜는 것은 "필요한 기능만"(대장 1장)을 넘는다고 보았다.
    - 주도 세션이 다르게 보면 기능 한 줄을 더하면 된다("리드에게 요청" 10).
13. **셋째 행: `hbstudio`의 `[features]` 주석도 고쳤다.** fix.md 6은 base의 넷을 "범위 밖이면" 그대로 두라고 했다. 그 가운데 `hbstudio`의 매니페스트는 이 꾸러미의 `protected` 줄에 있어서 범위 안이다.
14. **셋째 행: 확인의 꼴.**
    - 컴파일은 크레이트 홀로의 `cargo check`로 확인했고, 켜진 기능은 `cargo tree -e normal`로 보았다.
    - 이름은 범위 안 `src/lib.rs`에 넣은, 커밋하지 않는 `use` 줄로 확인했다. `use`는 cfg로 빠진 항목에서 E0432로 실패한다. 함수를 부르지 않으므로 `unsafe` 없이 이름만 확인할 수 있다.
    - 사본을 `-Tree`로 검사하는 탐침은 쓰지 않았다(fix.md "하지 않을 것").

## gate 출력

핵심 gate는 커밋 `e90cd7ac07b0066be1a01f8189f7cc4bb9319bc8` 위에서 깨끗한 작업 트리로 돌렸다. 명령은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S3-C0\scope.txt`이다. 커밋 전의 같은 내용에서도 PASS했다(`gate-core-row3-precommit.log`). 요약부 원문:

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S3-C0\scope.txt base=b1900ccaa95510b8e3559306bef7637da701c7f5; 58 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 58 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 353 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1566 files outside legacy/ (1564 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 345 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_runs, hbs_simhost, hbs_station, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_steps, hbs_workspace, hbstudio]; crate entries [hbs_machine_store, hbs_transport, hbs_link, hbs_engine_client, hbs_adapter, hbs_driver_std, hbs_debug, hbs_view_steps, hbs_view_command, hbs_view_problems, hbs_view_diagram, hbs_station, hbs_runs, hbs_view_run, hbs_view_results, hbs_cli, hbs_simhost, hbs_workspace, hbstudio]; readers of changed files []; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1355 file(s) from 86 dep-info file(s); none under legacy/, every .rs file scanned; 433 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins --all-features --locked
> cargo test -j 2 -p hbs_adapter -p hbs_cli -p hbs_debug -p hbs_driver_std -p hbs_engine_client -p hbs_files -p hbs_link -p hbs_machine_store -p hbs_runs -p hbs_simhost -p hbs_station -p hbs_transport -p hbs_view_command -p hbs_view_diagram -p hbs_view_problems -p hbs_view_results -p hbs_view_run -p hbs_view_steps -p hbs_workspace -p hbstudio --all-features --locked
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 gate는 같은 worktree에서 돌렸다. 그때 작업 트리의 내용은 커밋 `e90cd7a`와 같았다. 그 뒤로 고친 것 없이 그대로 커밋했다. 명령은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full`이다. 요약부 원문:

```
[gate] mode=full tree=D:\hbstudio-wt\g1
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 353 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1566 files outside legacy/ (1564 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 345 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: whole workspace
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2583 file(s) from 130 dep-info file(s); none under legacy/, every .rs file scanned; 503 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo build -j 2 --workspace --bins --all-features --locked
[gate] Executables to build with default features (no --all-features): hbs-peer (hbs_testkit), hbstudio (hbstudio), hbs-sim (hbs_simhost), hbs-sim-faults (hbs_simhost), hbs (hbs_cli), hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std)
> cargo build -j 2 --workspace --bins --locked --message-format=json
[gate] Executables built with default features: hbs-peer (hbs_testkit), hbstudio (hbstudio), hbs-sim (hbs_simhost), hbs-sim-faults (hbs_simhost), hbs (hbs_cli), hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std); 37 workspace crate(s) built, none with fixtures on; that build took 3.8 s, a wait for a build slot included
> cargo test -j 2 --workspace --all-features --locked
[gate] PASS (full: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

로그는 `D:\hbstudio-wt\g1\target\s3c0\` 아래에 있다.
- 셋째 행(`row3\`): `gate-full-row3.log`(위 전체 gate), `gate-core-row3-precommit.log`(커밋 전 핵심 gate, PASS), `gate-core-row3.log`(위 커밋 뒤 핵심 gate).
- 둘째 행: `gate-full-row2.log`, `gate-full-row2b.log`, `gate-core-row2.log`, `gate-core-row2b.log`.
- 앞 행: `gate-core-1.log`, `gate-core-2.log`, `gate-full-1.log`, `probe-v8.log`.

## 계약과 다른 점, 남은 것

- 수용 7: worktree 안에서는 확인 못 함이다. 사본 탐침의 결과는 참고이고 그 방식은 다시 쓰지 않는다(위 7, 판정 6절 2와 11절 K5).
- 수용 8: gate 출력으로는 `testBins`의 세 항목을 따로 가를 수 없다(위 8). G 크레이트만 고르는 뒤의 행에서 보인다.
- 쓰지 않는 간선과 기능
  - 새 간선과 기능은 지금 어느 코드도 쓰지 않는다. 크레이트가 비어 있기 때문이다. 둘째 행의 `hbs_files` → `hbs_plan`과 기능 줄 둘, 셋째 행의 `windows` 기능 다섯도 마찬가지다.
  - gate는 이것을 보지 않는다(Step 0 3.2절). 단계 끝 점검과 S3-R이 볼 일이다(판정 4절의 9).
- 기능 통일(K3)
  - gate는 크레이트를 홀로 빌드하지 않는다. 셋째 행이 맞춘 "크레이트 홀로의 빌드에서도 컴파일됨"을 뒤의 행에서 지켜 주는 장치는 없다.
  - g 차선의 `--workspace` 빌드에서는, 그 크레이트가 켜지 않은 기능의 부름도 gpui의 기능 덕에 컴파일된다.
  - 셋째 행은 이번에 한 번 손으로 확인했을 뿐이다("리드에게 요청" 12).
- 장비 안전
  - 동작하는 코드는 없다. 실행 파일 셋은 `fn main() {}`이다.
  - 시험은 장비, 포트, DLL, 네트워크를 열지 않는다. 시리얼, 콘솔, 절전 기능 줄은 아무것도 부르지 않는다.
  - 셋째 행도 코드를 더하지 않았다. 임시 `use` 줄은 이름만 불렀고 커밋하지 않았다. DLL 적재 기능은 켜지 않았다.
- toolchain 사고(위 "본문(앞 행)"): `1.98.1-x86_64-pc-windows-gnu`가 설치된 채 남아 있다. 둘째 행과 셋째 행은 toolchain을 설치하거나 지우지 않았다.
- base의 매니페스트 셋(`hbs_ui`, `hbs_shell`, `hbs_view_source`)의 `[features]` 주석은 범위 밖이라 아직 "Fixture paths"를 든다.

## 의존성과 lock 변경

- 새 외부 크레이트도 판 변경도 없다. 들인 것은 넷뿐이다.
  - 지시의 두 표에 있는 것.
  - 부록의 dev 간선 둘: `hbs_machine_store`의 dev `proptest`, `hbs_adapter`의 dev `hbs_schema` `fixtures`(판정 6절 2).
  - 둘째 행의 작업공간 간선 하나(`hbs_files` → `hbs_plan`)와 기능 줄 둘.
  - 셋째 행의 `windows` 기능 다섯(판정 11절): `hbs_transport`의 `Win32_Security`, `Win32_System_IO`와 `hbs_cli`의 `Win32_Foundation`, `Win32_System_Threading`, `Win32_UI_WindowsAndMessaging`. 셋째 행은 lock을 바꾸지 않았다.
- `Cargo.lock`의 바뀜은 위 수용 5에 있다. 둘째 행의 바뀜은 `hbs_files` 항목의 `"hbs_plan"` 한 줄이다.
- 의존성 대장(`docs\architecture\dependencies.md` 1장)에 적은 새 사용처. 판정 6절 2에 따라 앞 행의 커밋에서 맞췄다. `windows`의 줄은 셋째 행이 고쳤다(18행, 26행).
  - `gpui`: `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`의 일반 의존. 시험에서는 `test-support`를 켠 dev 의존이다.
  - `futures`
    - 일반 의존: `hbs_engine_client`, `hbs_station`, `hbs_runs`.
    - `executor`를 더한 일반 의존(`block_on` 예외): `hbs_link`, `hbs_adapter`, `hbs_driver_std`.
    - dev 의존으로 `executor`: `hbs_engine_client`.
  - `windows`(모두 Windows 대상, =0.62.2)
    - `hbs_transport`: `Win32_Devices_Communication`, `Win32_Foundation`, `Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_IO`.
    - `hbs_adapter`: `Win32_System_Performance`.
    - `hbs_cli`: `Win32_Foundation`, `Win32_System_Console`, `Win32_System_Power`, `Win32_System_Threading`, `Win32_UI_WindowsAndMessaging`.
    - 26행의 예상 용도에서 `hbs_machine_store`를 뺐다. 그 크레이트는 `windows`를 쓰지 않는다(판정 6절 2).
  - `serde`(`derive`)와 `serde_json`: `hbs_machine_store`. `serde_json`의 용도 칸에 "PC 단위 저장 파일"을 더했다.
  - `proptest`: `hbs_debug`와 `hbs_machine_store`의 dev 의존.

## 리드에게 요청

1. **toolchain 사고.**
   - V-8 탐침의 첫 시도에서 rustup이 `1.98.1-x86_64-pc-windows-gnu`를 자동으로 설치했다(AGENTS 6절 위반). 지우지 않았다.
   - 지울지는 주도 세션과 소유자가 정한다. 판정 11절 K5에서 소유자에게 물었다.
2. **V-8의 첫째.** 이 꾸러미의 worktree 안에서는 확인 못 함이다. 사본 탐침의 결과(수용 7)는 참고이고 그 방식은 다시 쓰지 않는다. 판정 6절 2대로 주도 세션이 규칙을 좁힐 때 직접 본다.
3. **`testBins.about`의 글: 셋째 행에서 처리했다**(fix.md 고칠 것 8). 자기 항목(`hbs_adapter`)도 포함하는 글이 되었다. 낱말을 확인해 주기 바란다.
4. **부록에만 있던 `testBins` 줄: 둘째 행에서 처리했다.** `hbs_simhost: [hbs_testkit]`을 넣었다(fix.md 더할 것 4).
5. **`hbs_workspace`와 `hbstudio`의 `fixtures` 전달.**
   - `hbs_workspace`: 둘째 행에서 처리했다. `fixtures`가 `hbs_plan/fixtures`와 `hbs_machine_store/fixtures`를 켠다(fix.md 더할 것 2, 3).
   - 그래도 `machine-store-app` 규칙은 지금 `hbs_workspace`의 `src/fixtures/`와 시험에서도 그 크레이트의 모든 경로를 막는다. S3-GW2가 그 fixture를 부르려면 규칙을 좁힐 때 그 길을 열어야 한다.
   - `hbstudio`의 `fixtures = []`는 그대로다. fix.md에 없는 일이다.
6. **작성자가 정한 것의 확인**(T-14의 꼴).
   - 실행 파일 이름 `hbs-sim-faults`와 `hbs-adapter-rig`.
   - 기능 `Win32_System_Performance`.
   - `fixtures` 전달의 규칙(설계 결정 2)과 둘째 행의 예외(설계 결정 8).
   - `hbs_machine_store`의 `serde` `derive`와 dev `proptest`.
   - 셋째 행에서 정한 것: 갈리는 길을 모두 연 것(설계 결정 10), 통일로 이미 켜진 기능도 적은 것(11), `Win32_System_SystemServices`를 켜지 않은 것(12).
7. **같은 병합에서 맞춘 문서**(판정 6절 2의 첫 항). 낱말을 확인해 주기 바란다.
   - 앞 행: `tools\README.md`의 `machine-store-app` 글머리와 `dependencies.md` 1장의 여섯 줄.
   - 셋째 행: README 그 글머리의 좁힘 문장(F2), `dependencies.md` 18행과 26행(F1, K4).
8. **`hbs_files`의 `fixtures`와 `hbs_plan/fixtures`(둘째 행, 설계 결정 8).** 전달 줄을 넣지 않았다. S3-CX나 다른 뒤의 행에서 `hbs_files`의 `src/fixtures/`가 `hbs_plan::fixtures`를 불러야 한다면, 그 줄은 병합 전에 들어가야 한다(T-13).
9. **`[features]` 주석의 절 이름: 셋째 행에서 처리했다**(fix.md 고칠 것 6).
   - 새 매니페스트 열 곳과 `hbstudio`를 고쳤다.
   - 범위 밖인 base의 셋은 아직 "Fixture paths"를 든다: `crates/hbs_ui/Cargo.toml:10`, `crates/hbs_shell/Cargo.toml:10`, `crates/hbs_view_source/Cargo.toml:10`. 고칠지는 주도 세션이 정한다.
10. **`POWER_REQUEST_CONTEXT_VERSION`(셋째 행, 설계 결정 12).**
    - S3-N4e가 `PowerCreateRequest`의 길을 고르면 `REASON_CONTEXT { Version, .. }`에 넣을 값은 `0`이다.
    - 그 상수의 이름은 `Win32_System_SystemServices`(`System/SystemServices/mod.rs:3056`)에 있고, 이 기능은 켜지 않았다. 부름은 이 기능 없이도 컴파일된다.
    - 상수를 이름으로 부르게 하려면 병합 전에 `hbs_cli`에 기능 한 줄이 들어가야 한다(T-13).
11. **`hbs_cli`의 `Win32_UI_WindowsAndMessaging`은 창 API도 연다.**
    - 절전 알림 등록에 이 기능이 든다(K1). 그런데 같은 기능이 창 만들기와 활성화, 메시지 보내기(예: `CreateWindowExW`, `SetForegroundWindow`, `PostMessageW`)도 `hbs.exe`에서 부를 수 있게 한다.
    - 설계 11장은 `hbs_cli`를 창 없는 실행 파일로 둔다. AGENTS 4절은 창 활성화와 닫기를 금한다.
    - 지금 이 부름들을 막는 `api` 규칙은 없고, 검토만 본다. 정책 조정을 할지(예: `hbs_cli`에 그 이름들을 막는 `idents`)는 주도 세션이 정한다. 이 행은 정책을 바꾸지 않았다(fix.md "하지 않을 것").
12. **크레이트 홀로의 빌드를 지키는 수단(K3과 이어짐).**
    - g 차선의 gate는 `--workspace`와 gpui를 고른 선택에서 기능을 통일해 빌드한다. 그래서 크레이트 홀로의 빌드에서 빠진 기능을 보지 못한다. 셋째 행 전의 `CreateFileW`, `ReadFile`, `WriteFile`과 절전 알림 등록이 그 예다.
    - N 차선의 핵심 gate는 gpui가 없는 선택이라 크레이트 홀로의 빌드에 더 가깝다. 그래도 함께 선택된 크레이트끼리는 기능이 통일된다.
    - S3-N5a, S3-N4e, S3-N5b를 병합할 때나 S3-R에서 `.\tools\cargo.ps1 check -p hbs_transport --locked`를 따로 돌리기를 권한다. `hbs_cli`와 `hbs_adapter`도 같은 꼴로 돌린다.
