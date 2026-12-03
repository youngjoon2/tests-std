# 의존성 대장

hbstudio가 쓸 수 있는 외부 크레이트, 요청 절차, 기각한 것과 그 이유, 허용 라이선스, 허용 git 출처를 적는다. 주도 세션만 고친다. 매니페스트가 이 대장과 다르면 결함이다. 5장과 6장은 `deny.toml`의 정책과 같아야 한다(`deny.toml`이 이 두 장을 가리킨다).

## 1. 허용 크레이트

"도입됨"은 지금 작업공간의 매니페스트에 있다는 뜻이다. "미도입"은 허용됐지만 어느 매니페스트에도 없다는 뜻이다. 피벗 전에 도입했던 것 가운데 그 크레이트가 작업공간을 떠난 것은 미도입으로 되돌렸다. 판은 도입하는 꾸러미에서 정하고 그때 이 표를 채운다.

| 크레이트 | 용도 | 쓸 수 있는 곳 | 라이선스 | 상태 | 비고 |
|---|---|---|---|---|---|
| gpui | UI 프레임워크 | 모델·UI 계층 | Apache-2.0 | 도입됨. 뿌리 `[workspace.dependencies]`에 고정 커밋으로 둔다. `hbs_ui`, `hbs_shell`, `hbs_workspace`, `hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio`, 그리고 3단계의 `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`(S3-C0), 6단계의 `hbs_assist`, `hbs_view_conversation`, `hbs_view_review`의 일반 의존. 시험에는 `test-support` 기능을 켠 dev 의존 | Zed 저장소의 한 커밋에 고정한다: v1.28.1 태그의 `e8bc16acee5ae1937600d571d441c4b5d7b0d288` |
| gpui_platform | gpui의 플랫폼 백엔드 선택 | UI 계층(실행 파일, 예제, 시험) | Apache-2.0 | 도입됨. `hbs_ui`의 dev 의존, `hbstudio` 실행 파일의 일반 의존. 개발용 장면 예제 `uix_scenes`는 `hbstudio`의 dev 의존에서 `test-support`를 켜 자기 창의 렌더 결과를 PNG로 읽는다(ADR 0051) | gpui와 같은 커밋 |
| serde | 직렬화 | IO·모델·UI 계층 | MIT OR Apache-2.0 | 도입됨(=1.0.229. `hbs_rpc`: 겹친 키를 거절하는 읽기. `hbs_wire`(6단계부터 ACP와 지식 MCP의 serde 구조체, `derive`, S3-C 판정 86절의 13). `hbs_shell`: 배치의 글. `hbs_workspace`: UI 상태의 글. `hbs_machine_store`: PC 단위 저장 파일의 serde 구조체, `derive`, S3-C0) | 순수 계층에서는 쓰지 않는다 |
| serde_json | JSON(장비 프로토콜, 제어 프로토콜, 기록 줄, ACP, MCP, UI 상태 파일, PC 단위 저장 파일. 도구 계층: gate의 정책 파일과 cargo 메타데이터) | IO·모델·UI 계층, 도구 계층(`hbs_gate`, [ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md)) | MIT OR Apache-2.0 | 도입됨(=1.0.154. `hbs_rpc`, `hbs_wire`, `hbs_shell`, `hbs_workspace`, `hbs_machine_store`(S3-C0), 6단계의 `hbs_agent`, `hbs_knowledge_mcp`, AI 조작의 `hbs_control_mcp`(꾸러미 AIC-C, ADR 0045)) | 기능은 모든 선언에서 `preserve_order`와 `raw_value`다. gpui가 작업공간 빌드에서 켜는 기능을 그대로 선언해, 빌드 선택에 따라 JSON 바이트가 달라지지 않게 한다. 순수 계층에서는 쓰지 않는다 |
| futures | 실행기에 묶이지 않는 채널과 비동기 조합. `block_on`(아래 예외) | IO·모델 계층. UI 크레이트는 시험과 예제의 dev 의존으로 | MIT OR Apache-2.0 | 도입됨(=0.3.34. 기본 기능 없이 `std`와 `async-await`. `hbs_rpc`, `hbs_cli`, `hbs_engine_client`, `hbs_station`, `hbs_runs`, 6단계의 `hbs_agent`, `hbs_assist`, AI 조작의 `hbs_control_mcp`(꾸러미 AIC-C, 앱 쪽 끝의 `BoxFuture`)의 일반 의존. `hbs_cli`는 매니페스트에 `executor`를 켜지 않고 `futures::executor::block_on`을 부른다(`src/engine_control.rs`, `src/session.rs`, `src/bench/interactive.rs`). 일반 의존 `hbs_link`가 켠 `executor`가 기능 통합으로 들어와 컴파일된다. `hbs_simhost`, `hbs_link`, `hbs_adapter`는 `executor`를 더한 일반 의존(`block_on` 예외. 뒤의 둘은 S3-C0). 계산 코드 명령의 프로그램 `hbs_cmd_calc`도 같다(`block_on` 예외, 꾸러미 CALC-N2). `hbs_driver_std`는 `futures`에 의존하지 않는다: S3-C0이 같은 꼴로 넣은 의존을 main `df6221c`(S3-CLN)가 뺐다. 시험에는 `executor`를 더한 dev 의존) | 고정 커밋의 Zed 매니페스트가 0.3.34를 요구한다 |
| log | 로그 facade | 순수 계층을 뺀 전부 | MIT OR Apache-2.0 | 미도입 | |
| anyhow | 오류 묶음 | 실행 파일과 gpui 호출 경계에서만 | MIT OR Apache-2.0 | 미도입 | 크레이트 경계의 오류에는 쓰지 않는다(`quality-rules.md` ER-1) |
| windows | Win32 호출 | Win32 호출이 필요한 IO·모델·실행 파일 크레이트 전부(아래 규칙) | MIT OR Apache-2.0 | 도입됨(=0.62.2. Windows 대상 의존: `hbs_rpc`(프로세스 트리와 Windows 작업 개체. 시험의 콘솔 기능 하나는 dev 의존), `hbs_files`(사용자 폴더 자리: Win32_System_Com, Win32_UI_Shell, S2-C4. 5단계가 팩 설치 게시의 핸들 기반 이름 바꾸기와 파일 정체 확인을 위해 Win32_Storage_FileSystem을 더했다, S3-C 판정 80절), `hbs_run_store`(5단계 기록 삭제의 격리와 정리: 같은 핸들·같은 볼륨에서 이름 바꾸기와 지우기, 재분석 지점과 파일 정체 확인. Win32_Foundation, Win32_Storage_FileSystem. 판정 80절), `hbs_transport`(시리얼 1부의 열기, 설정, 기한, 제어선 읽기, 읽기·쓰기, 비우기: Win32_Devices_Communication, Win32_Foundation, Win32_Storage_FileSystem, 그리고 `CreateFileW`가 드는 Win32_Security와 `ReadFile`·`WriteFile`이 드는 Win32_System_IO. DLL 적재 기능은 없다. S3-C0. 4단계 S4-N1이 장치 열거와 HID를 위해 더했다: Win32_Devices_DeviceAndDriverInstallation(SetupDi 인터페이스 열거), Win32_Devices_Properties(장치 노드 속성), Win32_Devices_FunctionDiscovery(`PKEY_Hardware_SerialNumber`. COM·HID 노드가 이 값을 주는지는 실장비 미검증), Win32_Devices_SerialCommunication(COM 인터페이스의 USB VID·PID), Win32_Devices_HumanInterfaceDevice(HID GUID, VID·PID, 보고서 크기와 큐), Win32_System_Ioctl(`GUID_DEVINTERFACE_COMPORT`), Win32_System_Threading(겹친 IO 완료 사건). 주도 세션 승인, S3-C 판정 77절의 13. 5단계가 TRACE32 DLL 적재(`LoadLibraryExW`, `GetProcAddress`)를 위해 Win32_System_LibraryLoader를 더했다. 위의 "DLL 적재 기능은 없다"는 3·4단계의 글이다. 판정 80절), `hbs_adapter`(시스템 공통 단조 카운터 `QueryPerformanceCounter`: Win32_System_Performance, S3-C0), `hbs_cli`(콘솔 제어 처리기: Win32_System_Console. 무장 중 절전 막기: Win32_System_Power, `PowerCreateRequest`가 드는 Win32_System_Threading. 절전 알림 등록: Win32_System_Power와 그 등록 함수가 드는 Win32_UI_WindowsAndMessaging. 핸들과 오류 코드: Win32_Foundation. S3-C0), `hbs_agent`(6단계 에이전트 사본의 부모 핸들 기준 생성·조회·정리 `NtCreateFile`·`NtOpenFile`: Wdk_Foundation, Wdk_Storage_FileSystem과 그 두 함수가 드는 Win32_Security, Win32_Storage_FileSystem, Win32_System_IO. 핸들과 NTSTATUS 변환: Win32_Foundation. Windows 이름의 서수 대소문자 비교: Win32_Globalization. 시험의 재분석 지점도 Win32_System_IO. 직접 `extern`/`link` 선언은 없다. S3-C 판정 83절의 2), `hbs_control_mcp`(AI 조작 통로의 이름 있는 파이프, 계약 59의 6.3절. 구현 꾸러미 AIC-M: 앱 쪽의 만들기와 겹친 IO의 읽기·쓰기·연결 Win32_System_Pipes, Win32_Storage_FileSystem, Win32_System_IO, 그 사건과 이 프로세스의 토큰 Win32_System_Threading, 이 사용자만의 보안 서술자 Win32_Security, 핸들과 오류 코드 Win32_Foundation. 판정 AIC-C의 요청 5. 표의 임의 값(파이프 이름 128비트, 비밀 256비트)의 `BCryptGenRandom` Win32_Security_Cryptography는 판정 AIC-M의 요청 1로 받았다. 시험이 파이프의 DACL을 다시 읽는 Win32_Security_Authorization은 dev 의존이다(판정 AIC-M의 검토 F1, 꾸러미 AIC-M2). 직접 `extern`/`link` 선언은 없다), `hbstudio`(Windows 대상 dev 의존 `Win32_UI_WindowsAndMessaging`은 개발용 장면의 자기 창을 활성화 없이 화면 밖에 두는 `GetSystemMetrics`와 `SetWindowPos`에 쓴다(ADR 0051). 제품 창의 바깥 모서리: 앱이 여는 창마다 DWM 모서리 속성을 주는 `DwmSetWindowAttribute` Win32_Graphics_Dwm, 창 핸들 `HWND` Win32_Foundation. 주도 세션 승인, 꾸러미 WIN-CORNER의 지시 판단 1, [ADR 0049](../adr/0049-square-window-corners.md). 직접 `extern`/`link` 선언은 없다)) | gpui가 쓰는 것과 같은 판이다. Windows 그래프의 windows는 0.62.2 하나여야 한다 |
| raw-window-handle | 창의 플랫폼 핸들. gpui의 `Window`가 이 크레이트의 `HasWindowHandle`을 구현하고, gpui는 이 크레이트를 다시 내보내지 않는다 | 창의 Win32 핸들이 필요한 실행 파일 크레이트(`hbstudio`) | MIT OR Apache-2.0 OR Zlib | 도입됨(=0.6.2, 기본 기능(기본으로 켜지는 기능이 없다). `hbstudio`의 Windows 대상 의존: 앱이 여는 창의 Win32 핸들을 얻어 DWM 모서리 속성을 준다. 개발용 장면 예제도 이 핸들로 자기 창의 위치를 정한다. 주도 세션 승인, 꾸러미 WIN-CORNER의 지시 판단 1, [ADR 0049](../adr/0049-square-window-corners.md)) | lock에 이미 있던 판이다(gpui와 `gpui_windows`의 그래프). Windows 그래프에 새로 드는 패키지는 없다 |
| proptest | 속성 시험 | 모든 크레이트의 시험(dev 의존으로만) | MIT OR Apache-2.0 | 도입됨(=1.12.0, 기본 기능 없이 `std`. 순수 크레이트 열(`hbs_debug` 포함), `hbs_files`, `hbs_machine_store`의 dev 의존) | 제품에 링크되지 않는다. 순수 크레이트의 "외부 크레이트 없음"은 일반 의존 기준이다 |
| sha2 | SHA-256. 입력 다이제스트, 팩의 신뢰 해시, 매니페스트 해시, 이미지 해시 | 다이제스트를 계산하는 IO 계층(`hbs_files`). 도구 계층(`hbs_gate`: gate의 `vendor` 단계가 `vendor\`의 `.cargo-checksum.json`과 대조하는 파일의 SHA-256, ADR 0069). 순수 계층은 불투명한 값만 받는다 | MIT OR Apache-2.0 | 도입됨(=0.10.9, 기본 기능(`std`). `hbs_files`) | 판 =0.10.9, 기본 기능(`std`). lock에 이미 있는 판이다. 0.11은 lock에 없는 패키지로 옮겨 가므로 쓰지 않는다. 기각한 대안: `windows` 크레이트의 CNG(unsafe 호출과 상태 코드 처리가 든다) |
| toml_edit | TOML 해석. 범위를 보존해서 편집 국소성을 지킨다 | TOML 코덱(`hbs_files`). 도구 계층(`hbs_gate`: gate가 읽는 `Cargo.lock`, 매니페스트, `.cargo\config.toml`, ADR 0069). 순수 계층에서는 쓰지 않는다 | MIT OR Apache-2.0 | 도입됨(=0.22.27, 기본 기능 없이 `parse`. `hbs_files`). 승인은 소유자 결정 O4의 권장 기본값이다. 소유자가 달리 답하면 이 행을 고친다 | 해석 전용이다. 판은 도입하는 꾸러미가 정한다(lock에는 gpui 그래프로 0.22.27과 0.25.19가 이미 있다. Windows 그래프에 드는 판을 확인해 고정한다). TOML을 흉내 낸 자체 형식은 만들지 않는다 |
| miniz_oxide | 팩 zip의 DEFLATE 풀기(raw DEFLATE, `inflate::core`) | 팩 아카이브를 읽는 IO 계층(`hbs_files`의 `executable_pack::archive`) 하나. `tools/policy/layers.json`의 api 규칙 `inflate-in-files`가 다른 크레이트에서 그 이름을 막는다 | MIT OR Zlib OR Apache-2.0 | 도입됨(=0.9.1, 기본 기능 없이. `hbs_files`. 소유자 결정 J113의 1, 주도 세션 승인, 꾸러미 PKX, [ADR 0060](../adr/0060-pack-install-ux-and-zip.md)) | lock에 이미 있던 판이다(gpui 그래프의 `flate2`, `png`가 앱 실행 파일에 링크한다). 그래서 `vendor\`와 `third-party\`에는 이미 소스와 라이선스가 있었고, Windows 그래프에 새로 드는 패키지는 없다(의존 `adler2`, `0BSD OR MIT OR Apache-2.0`). `#![forbid(unsafe_code)]`인 순수 Rust다. 압축(`deflate`) 모듈과 할당하는 도우미는 기능 `with-alloc` 뒤에 있어 `hbs_files`의 선언으로는 켜지지 않는다(앱 실행 파일에서는 gpui 그래프가 켠다). zip의 레코드 해석과 CRC-32는 `hbs_files`의 코드다. 기각한 대안: `zip`(쓰기를 끌 수 없고 의존이 여럿), `zune-inflate`(lock에 있으나 쓰는 곳과 시험이 좁다) |
| hdrhistogram | gpui `profiler` 기능의 프레임 시간 집계 | 측정 전용 예제. 주 작업공간에는 들이지 않는다 | MIT OR Apache-2.0 | 보류. 피벗 전에 승인됐다. 측정 꾸러미가 생길 때 주도 세션이 다시 확인한다 | 주 작업공간에 두면 기능이 합쳐져 모든 gpui 시험이 `profiler`로 빌드된다 |
| regex | 계산 코드 명령의 정규식 매칭과 캡처(`calc.matches`, `calc.capture_number`, `calc.capture_int`) | `hbs_cmd_calc` 하나의 일반 의존. 다른 어느 크레이트도 쓰지 않는다(순수 계층, 언어의 `matches`, 기술 파일의 템플릿 포함) | MIT OR Apache-2.0 | 도입됨(=1.13.1, 뿌리 `[workspace.dependencies]`는 기본 기능 없이, `hbs_cmd_calc`가 `std`, `unicode-perl`, `unicode-case`를 켠다. 승인은 소유자의 답 J113의 2(2026-12-02, [ADR 0059](../adr/0059-calc-code-commands.md)), 꾸러미 CALC-N2) | 선형 시간 엔진이라 패턴이 실행 시간을 폭발시키지 않는다(역참조와 둘러보기가 없다). 켠 기능: `std`(이 크레이트가 요구한다), `unicode-perl`(기본 유니코드 모드의 `\d`, `\w`, `\s`, `\b`), `unicode-case`(`(?i)`). 켜지 않은 것: 성능 기능 `perf`(지연 DFA, 한 번 지나는 DFA, 한도 있는 되짚기, `aho-corasick`·`memchr`의 리터럴 찾기. 장비 글 한 줄에는 Pike VM만으로 글 길이에 선형이다)와 유니코드 속성 표(`\p{…}`는 잘못된 패턴 `pattern_invalid`다). lock에 이미 있던 판이다(gpui 그래프가 기본 기능으로 링크한다): `regex` 1.13.1, `regex-automata` 0.4.18, `regex-syntax` 0.8.11. 그래서 받기 단계가 없었고(네트워크를 쓰지 않았다) `vendor\`와 `third-party\`에는 이미 소스와 라이선스가 있었으며, Windows 그래프에 새로 드는 패키지는 없다. 이 기능으로는 `aho-corasick`과 `memchr`이 링크되지 않는다. 다른 크레이트의 사용은 `tools/policy/layers.json`의 api 규칙 `regex-only-in-calc`가 막는다 |

**`futures`의 `block_on` 예외.** 비동기 런타임은 없다([설계 7장](../design/07-engine.md)). gpui가 있는 프로세스에서는 gpui 실행기만 쓴다. gpui가 없는 프로세스(엔진 호스트 `hbs_link`와 `hbs_cli`, 어댑터 런타임, 드라이버와 시뮬레이터 실행 파일, 계산 코드 명령의 프로그램 `hbs_cmd_calc`)는 스레드를 쓰고, `hbs_rpc`의 future를 호출 스레드에서 막아 기다린다. 그 용도로 이 크레이트들은 `futures`의 `executor` 기능을 일반 의존으로 켤 수 있다. `hbs_cli`는 스스로 켜지 않고, 일반 의존 `hbs_link`가 켠 `executor`를 기능 통합으로 받아 쓴다(위 표의 `futures` 행). 쓰는 것은 `block_on`뿐이다. `thread-pool` 기능은 켜지 않는다. 다른 실행기를 더하지 않는다.

**`windows`의 기능 규칙.** 판은 하나(=0.62.2)다. 크레이트마다 필요한 기능만 켜고 그 목록은 그 크레이트의 매니페스트가 원천이다. 설계가 예상하는 용도는 다음과 같다: 프로세스와 Windows 작업 개체와 종료 정책(`hbs_rpc`), 시리얼·HID·DLL 적재(`hbs_transport`), 콘솔 제어 처리기·절전 알림·고해상도 타이머와 단조 카운터(`hbs_cli`, `hbs_adapter`), 파일과 known folder와 잠금과 핸들 기반 이름 바꾸기(`hbs_files`, `hbs_run_store`, `hbs_workspace`), 에이전트 사본의 핸들 기준 생성과 정리(`hbs_agent`), 앱이 여는 창의 DWM 모서리 속성(`hbstudio`: Win32_Graphics_Dwm, Win32_Foundation, ADR 0049), 개발용 장면에서 자기 창을 활성화하지 않고 옮기기(`hbstudio`의 Windows dev 의존 Win32_UI_WindowsAndMessaging, ADR 0051), AI 조작 통로의 이름 있는 파이프(`hbs_control_mcp`: 앱 쪽의 만들기와 이 사용자만의 보안 서술자, 서버 쪽의 열기. 계약 59의 6.3절. 기능(Win32_System_Pipes, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_Foundation, Win32_System_Threading)은 주도 세션이 받았고(판정 AIC-C의 요청 5), 구현 꾸러미 AIC-M이 그 범위의 `crates/hbs_control_mcp/Cargo.toml`과 `Cargo.lock`에 더했다. 표의 임의 값에 드는 Win32_Security_Cryptography(`BCryptGenRandom`)는 판정 AIC-M의 요청 1로 받았다. 그중 Win32_Security_Authorization은 시험만 쓰므로(파이프의 DACL을 다시 읽음) dev 의존이다. 제품 의존에는 제품 코드가 쓰는 기능만 둔다(판정 AIC-M의 검토 F1, 꾸러미 AIC-M2)). `hbs_machine_store`는 `windows`를 쓰지 않는다: PC 단위 저장은 프로세스와 OS 잠금을 다루지 않고, 살아 있음은 호스트가 값으로 준다(S3-C0). 기능을 더하는 것도 매니페스트 변경이고 2장의 절차를 따른다. 순수 계층에서는 쓰지 않는다.

- "쓸 수 있는 곳"에서 고정된 것은 둘이다: 순수 계층은 외부 크레이트 0건(일반 의존 기준), anyhow는 실행 파일과 gpui 경계에서만.
- 도구 계층(`hbs_gate`, [ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md))은 제품 실행 파일이 아니다: 앱 실행 폴더에 없고, 그 의존은 `third-party\`의 목록(제품 실행 파일이 링크하는 패키지)에 들지 않는다. `serde_json`, `sha2`, `toml_edit` 행의 도구 계층 사용처는 허락이다. 매니페스트에 넣는 것은 그것이 필요한 단계를 옮기는 꾸러미(E-1~E-4)이고 2장의 절차를 따른다. 계약 꾸러미 E-C는 의존을 들이지 않았다.
- 라이선스 칸은 각 패키지 매니페스트의 `license` 칸에서 옮겼다. gate의 cargo-deny가 다시 본다.
- cargo-deny는 gate의 라이선스·출처 검사에 쓰는 도구이고 의존성이 아니다.

## 2. 요청 절차

1. 구현 에이전트가 꾸러미의 보고서에 요청을 적는다: 크레이트 이름과 판, 쓸 크레이트, 사유(허용된 것이나 직접 구현으로 안 되는 이유), 라이선스, Windows 그래프에 새로 드는 패키지.
2. 주도 세션이 정한다. 승인하면 1장 표에, 기각하면 4장 표에 기록한다. 허용 라이선스 목록(5장) 밖이면 소유자가 정한다.
3. 매니페스트에 넣는 것은 범위 파일이 그 `Cargo.toml`과 `Cargo.lock`을 `protected`로 적은 꾸러미에서만 한다. 승인만으로는 추가하지 않는다.

지켜야 할 것:

- 모든 `Cargo.toml`, `Cargo.lock`, `deny.toml`은 보호 경로다. 판 변경과 기능 추가도 매니페스트 변경이다.
- 크레이트를 작업공간에 넣는 일(뿌리 매니페스트, lock 파일, gate의 계층 정책)은 계약을 병합하는 커밋이 한다. 병렬 worktree는 그 파일들을 건드리지 않는다([설계 12장](../design/12-migration.md)). 그 파일들(뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`)을 크레이트를 들일 때 고치는 것은 계약 꾸러미의 에이전트다. 그 꾸러미의 범위 파일이 이 파일들을 `protected`로 정확히 적는다. 주도 세션은 수락하고 병합한다. 그런 꾸러미는 한 번에 하나만 돈다. 크레이트를 들이지 않는 정책 조정은 주도 세션이 직접 커밋한다([lead.md](../process/lead.md) 10절).
- lock 파일이 충돌하면 손으로 합치지 않고 다시 생성한다.
- `Cargo.lock`의 변경이 제품 실행 파일이 링크하는 패키지나 그 판을 바꾸면, 같은 꾸러미가 `tools\third-party.ps1`로 `third-party/`를 다시 짓는다. 그러지 않으면 gate의 `layers` 단계가 실패한다(5장). 그 꾸러미의 범위 파일은 `path third-party/**`를 적는다.
- gpui 고정 커밋은 단계 경계에서만 올린다. 올릴 때마다 3장의 patch 항목을 다시 대조하고 IME 시험을 회귀 기준으로 쓴다.
- 요청 없이 들어온 의존성은 결함이다. gate가 보호 경로 변경으로 잡는다.

## 3. 나중에 정할 후보

| 항목 | 정하는 시점 | 지금 아는 것 |
|---|---|---|
| gpui를 쓰는 데 더 필요한 크레이트 | 필요해질 때 | 직접 의존은 gpui, gpui_platform 둘로 충분했다. 창의 Win32 핸들을 얻는 `raw-window-handle`은 꾸러미 WIN-CORNER가 2장 절차로 받았다(1장 표, ADR 0049). 더 필요해지면 2장 절차로 받는다 |
| Zed `[patch.crates-io]` 복제 | 복제 0건으로 시작했다 | 고정 커밋의 patch는 gpui를 git 의존으로 쓰는 쪽에 자동 적용되지 않는다. Windows 그래프에 들어오는 대상은 async-task 하나이고 crates.io의 판이 쓰였다. Zed의 async-task fork에는 waker 관련 수정이 있다. 실행기 이상이 보이면 이 patch를 먼저 의심한다 |
| 벤더 통신 라이브러리 | 필요한 장비가 나올 때 | VISA, USB-TMC, HiSLIP은 첫 릴리스에 없다. 대비책은 사용자의 VISA DLL을 어댑터에서 적재하는 것이고 크레이트가 아니다([설계 12장](../design/12-migration.md) 4단계) |

자산(크레이트가 아닌 것):

| 자산 | 라이선스 | 규칙 |
|---|---|---|
| One Dark / One Light 색 값 | MIT | 값만 가져오고 MIT 고지를 단다 |
| IBM Plex Sans KR Regular·SemiBold, D2Coding Regular | SIL Open Font License 1.1 | 키트가 IBM Plex Sans KR 1.1.0과 NAVER D2Coding 1.4.0의 원본 TTF를 포함한다. 원본 배포처·파일 크기·SHA-256과 두 라이선스 본문은 [키트 고지](../../crates/hbs_ui/NOTICE.md)에 있다 |
| Lucide 아이콘 | ISC | Lucide 원본에서 가져온다. Zed의 아이콘 폴더에는 Zed 전용 그림과 벤더 로고가 섞여 있다 |

## 4. 기각한 것

기각은 직접 의존에 대한 것이다.

| 크레이트 | 기각 이유 | 대신 |
|---|---|---|
| tokio, 그 밖의 두 번째 비동기 런타임(smol 등) | 8장 | gpui 실행기, 스레드, `futures` |
| rmcp (공식 MCP Rust SDK) | tokio와 tokio-util이 필수 의존이다 | `hbs_rpc`의 자체 MCP stdio 클라이언트 |
| agent-client-protocol (공식 ACP Rust SDK) | 변동이 크다 | 자체 JSON-RPC 계층 위의 ACP 클라이언트 |
| github-copilot-sdk (Rust) | tokio 기반이고 CLI를 기본으로 번들한다. AI 연동 경로는 ACP 하나다 | ACP |
| csv | CSV는 결과 내보내기에만 쓴다. 자체 작성기로 충분하다 | 자체 CSV 작성기 |
| 정규식 엔진(regex 등) | 설계가 쓰지 않기로 했다. `matches`는 양 끝이 고정된 와일드카드이고, 기술 파일의 템플릿 언어에는 자체 문법이 있다([설계 4장](../design/04-packs.md), [6.4절](../design/06-script-format.md)). 예외 하나: 계산 코드 명령의 프로그램 `hbs_cmd_calc`는 `regex`를 쓴다(1장의 행, [ADR 0059](../adr/0059-calc-code-commands.md)). 이 기각은 그 밖의 모든 자리에 그대로다 | 자체 구현 |
| gpui-kit, gpui-component | 자체 위젯을 쓴다. 제3자 gpui 스냅샷을 정확한 판에 고정해 쓰고 호환이 자주 깨진다 | 자체 위젯 키트(`hbs_ui`) |
| crates.io의 gpui 0.2.2 | 갱신이 없고 Windows 한글 IME 수정이 빠져 있다 | Zed 저장소 커밋 고정 |
| gpui-pre 등 제3자 gpui 스냅샷 | 공식 배포가 아니다 | Zed 저장소 커밋 고정 |
| nucleo-matcher | MPL-2.0이라 5장 목록 밖이다 | 순수 계층의 자체 검색(문자 단위, 한글 포함) |
| fuzzy-matcher, sublime_fuzzy | 2020년 이후 릴리스가 없다 | 위와 같음 |
| notify | CC0-1.0이라 5장 목록 밖이다 | 없음. 파일 감시는 설계에 없는 기능이다 |
| YAML 크레이트(serde_yaml 계열) | 읽을 YAML이 없다. 프로젝트 파일은 TOML이다 | `toml_edit` |
| win32job, process-wrap, command-group | 필요한 Win32 호출은 허용된 windows 크레이트로 직접 할 수 있다 | windows |
| Zed의 GPL 크레이트: ui, theme, editor, rope, text, fuzzy, markdown, picker, menu, settings, workspace, debugger_ui, dap, icons, assets 등 | GPL-3.0-or-later. 의존도 코드 복사도 할 수 없다(7장) | 자체 구현 |

## 5. 허용 라이선스

허용: **Apache-2.0, MIT, BSD, ISC, Zlib, Unicode.** 여러 라이선스 중 고르는 표기(OR)는 하나라도 허용이면 된다.

| 경우 | 처리 |
|---|---|
| 목록 안 | 2장 절차만 따른다 |
| MPL, CC0 등 목록 밖이지만 GPL 계열이 아닌 것 | 쓰지 않는다. gpui 의존 트리에서 나오면 소유자가 건별로 정하고 결과를 ADR과 이 문서에 적는다 |
| GPL, LGPL, AGPL 계열 | 0건이어야 한다. 기능 플래그로 뺄 수 없는 것이 나오면 소유자 결정 지점이다 |
| 라이선스 표기가 없거나 불분명 | 목록 밖으로 본다 |

- dev 의존과 빌드 의존에도 같은 목록을 적용한다.
- gate의 라이선스 검사 설정(`deny.toml`)은 이 장과 같아야 한다. SPDX 식별자로는 이렇게 읽는다: Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, Unicode-DFS-2016. 0BSD, Unlicense, CC0-1.0, MIT-0, BSL-1.0, `Apache-2.0 WITH LLVM-exception`은 목록에 없다.
- **검사 범위는 Windows 대상(`x86_64-pc-windows-msvc`)의 의존 그래프다**(소유자 결정 2026-11-17, [ADR 0022](../adr/0022-carried-over-decisions.md)의 4). dev 의존과 build 의존을 포함한다.
  - 그 그래프 안에서는 이 장의 허용 목록, 6장의 허용 출처, GPL 계열 0건이 그대로다.
  - 그래프 밖의 패키지(lock에만 있는 다른 OS 전용 패키지)는 검사하지 않는다. 그렇다고 허용 목록에 드는 것은 아니다.
  - 다른 OS를 지원하게 되면 다시 본다.
- 고지문(의존성 라이선스, One 테마의 MIT 고지, Lucide의 ISC 고지, 두 글꼴의 OFL 1.1 본문, 고쳐 쓴 Apache-2.0 코드의 출처)은 설치본에 포함한다. 설치본은 앱 실행 폴더 `target\app\`이고 고지문은 그 `notices\`에 든다([tools/README.md](../../tools/README.md)의 「App folder」).
  - **의존성 라이선스.** 제품 실행 파일 여섯과 제품 팩의 프로그램(calc의 `hbs-cmd-calc.exe`, 꾸러미 CALC-N2)이 링크하는 외부 패키지마다 이름, 판, 출처, 매니페스트의 라이선스 식, 그 패키지 소스에 든 라이선스 파일의 본문이 저장소의 [third-party/](../../third-party/README.md)에 있다. 대상은 `x86_64-pc-windows-msvc`, 보통 의존, 제품이 켜는 기능이고 판은 `Cargo.lock`의 것이다. 본문은 cargo가 읽는 소스(저장소의 `vendor\`, 6장)의 파일을 바이트 그대로 옮긴 것이고, 같은 본문은 한 번만 둔다. 앱 실행 폴더에는 `notices\third-party\`로 통째로 든다.
  - **라이선스 파일이 없는 패키지.** 소스에 라이선스 파일이 없는 패키지는 그 사실과 매니페스트의 라이선스 식을 목록에 적는다. 본문은 정책(`tools/policy/layers.json`의 `appFolder.notices.thirdParty.borrowed`)이 정한, 같은 라이선스인 다른 링크 패키지의 파일을 싣고 목록이 그 사실을 적는다.
  - **어긋남.** gate의 `layers` 단계가 `cargo tree`(오프라인)로 링크되는 패키지를 다시 구해 목록과 견준다. 패키지가 더해지거나 빠지거나, 판이나 라이선스 식이 바뀌거나, 본문이 빠지거나 바이트가 다르면 실패한다.
  - **다시 짓기.** 의존성을 바꾸는 계약 꾸러미는 `Cargo.lock`을 바꾼 뒤 `tools\vendor.ps1`로 `vendor\`를, `tools\third-party.ps1`로 이 폴더를 다시 짓는다. 두 스크립트 모두 네트워크를 쓰지 않는다. 쓰는 법은 [tools/README.md](../../tools/README.md)의 「Vendored sources」와 「Third-party licenses」에 있다.
  - **나머지 고지문.** One의 MIT, Lucide의 ISC, 두 글꼴의 OFL 1.1, GPUI 개작의 Apache-2.0과 두 `NOTICE.md`는 정책 `appFolder.notices`가 적은 파일이다. 트리의 경로 그대로 `notices\`에 든다.
- 팩의 `license` 칸(SPDX)은 팩 작성자가 적는 표시이고 이 목록의 검사 대상이 아니다. 화면은 그 값을 그대로 보인다.

## 6. 허용 출처

| 출처 | 용도 | 조건 |
|---|---|---|
| crates.io | 1장의 크레이트 | `Cargo.lock`으로 판 고정 |
| `https://github.com/zed-industries/zed` | gpui, gpui_platform과, 그 둘이 끌어오는 같은 저장소의 크레이트(모두 Apache-2.0) | 한 커밋에 고정(`rev`). 이 저장소에서 오는 것은 전부 같은 커밋이다. 직접 의존으로 쓰는 것은 1장의 것뿐이다 |
| patch 출처 | Zed `[patch.crates-io]` 중 복제할 것 | 없음. 생기면 이 표에 한 줄씩 적는다(저장소, 리비전, 대상 크레이트, 이유) |

그 밖의 git 출처와 다른 레지스트리는 허용하지 않는다. gpui의 lock에는 Windows 그래프에 들어오지 않는 git 출처가 더 있다. 허용 출처가 아니며, Windows 그래프 밖이라 검사 범위에 들지 않는다(5장). 외부 코드를 저장소에 옮겨 쓰는 경우의 규칙은 [quality-rules.md](quality-rules.md) 9장에 있다.

**저장소에 담은 소스**(소유자 지시 2026-12-01, 판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md)). 위 출처에서 온 패키지의 소스는 저장소의 `vendor\`에 있고, cargo는 그곳만 읽는다(`.cargo\config.toml`, 오프라인). 출처를 바꾸는 것이 아니다. `Cargo.lock`, `cargo metadata`, gate의 출처 검사는 위의 출처를 그대로 본다.

| 무엇 | 규칙 |
|---|---|
| 담는 패키지 | `Cargo.lock`의 외부 패키지 전부(crates.io, git). 폴더 `vendor\<이름>-<판>\` 하나씩 |
| 소스를 담는 것 | 작업공간 전체를 `x86_64-pc-windows-msvc`로 빌드할 때(normal·build·dev 의존, 모든 기능) 컴파일되는 패키지. `cargo vendor`가 복사한 파일을 바이트 그대로 담는다. git 출처의 심볼릭 링크는 같은 커밋에서 그것이 가리키는 파일의 바이트를 담는다. 그 코드는 모두 5장의 검사 그래프 안에 있다 |
| 매니페스트만 담는 것 | 나머지(다른 OS 전용, 어느 빌드도 켜지 않는 기능 뒤의 것). cargo가 lock 전체를 해석하는 데 필요한 `Cargo.toml`과, 타깃마다 소스 자리의 빈 파일만 둔다. 그래서 lock에 있는 MPL-2.0(`cbindgen`, `dwrote`, `option-ext`)과 GPL·LGPL을 고를 수 있는 패키지(`r-efi`, `self_cell`)의 코드는 저장소에 없다 |
| 짓는 것 | `tools\vendor.ps1`이 `Cargo.lock`과 cargo의 캐시에서 오프라인으로 짓는다. 손으로 고치지 않는다. `Cargo.lock`을 바꾸는 꾸러미는 같은 꾸러미에서 다시 짓는다 |
| 확인 | gate의 `vendor` 단계: 패키지 폴더의 집합, 파일마다 SHA-256, 매니페스트만 담는 꼴, `.cargo\config.toml`의 글. 라이선스는 `dependencies` 단계의 cargo-deny가 본다 |
| 라이선스 파일 | 패키지마다 자기 라이선스 파일을 그대로 지닌다. 앱 실행 폴더의 고지문은 `third-party\`가 이것을 읽어 만든다(5장) |

## 7. Zed 크레이트 규칙

소유자 결정 D5다.

- Zed 저장소에서 쓸 수 있는 것은 Apache-2.0인 크레이트뿐이다: `gpui` 계열과 `sum_tree`, `collections`, `util`, `refineable`, `http_client`. 직접 의존으로 선언할 수 있는 것은 1장의 표에 있는 것뿐이고, 나머지는 2장의 절차로 받는다.
- gpui가 끌어오는 같은 저장소의 전이 의존(Apache-2.0)은 lock에 들어와도 된다. 직접 의존으로 쓰지 않는다.
- `vendor\`에 담기는 Zed 크레이트는 lock에 있는 것(21개, 모두 Apache-2.0)뿐이다. Windows 빌드가 컴파일하는 14개는 소스를, 나머지 7개는 매니페스트와 빈 대역 파일만 담는다(6장). GPL인 Zed 크레이트는 lock에 없으므로 담기지도 않는다.
- GPL인 Zed 크레이트에는 의존하지 않고, 그 소스를 열지도 옮기지도 않는다. 목록은 `quality-rules.md` LC-2에 있다. 목록에 없는 크레이트는 열기 전에 그 `Cargo.toml`의 license 칸을 확인한다.
- Zed의 화면을 따를 때의 근거는 동작과 공개 문서다([zed-reference.md](../spec/zed-reference.md)). 에디터, 완성, 탭, 명령 팔레트도 같다.
- 드라이버와 기술 파일을 쓸 때도 같다. GPL 드라이버 소스를 열지 않고 벤더의 공개 설명서만 근거로 삼는다(LC-6).

## 8. 비동기 런타임 규칙

- tokio를 쓰지 않는다. 두 번째 비동기 런타임을 더하지 않는다. 직접 의존으로도, tokio를 필수로 끌어오는 크레이트로도 들이지 않는다.
- GUI 프로세스의 비동기는 gpui 실행기만 쓴다.
- 엔진, 어댑터, 드라이버, 시뮬레이터는 스레드를 쓴다. `hbs_rpc`의 future는 호출 스레드에서 막아 기다린다(1장의 `block_on` 예외).
- 순수 크레이트에는 스레드와 시계도 없다([overview.md](overview.md) DR-1).
