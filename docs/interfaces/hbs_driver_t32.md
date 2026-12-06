# hbs_driver_t32 · 계약 40

hbs-driver-t32는 사용자별로 지정한 절대 경로의 TRACE32 Remote API 라이브러리를 장비 통신 층을 통해 사용한다. 대상은 현재 빌드와 같은 비트 수의 DLL이다. 파일 검색이나 다른 DLL로의 대체가 없다. 로드 실패와 선택한 심벌 부재는 이유를 보인다. 바이너리를 배포하거나 실제 DLL을 시험에서 적재하지 않는다.

## ABI와 끝 상태

함수 반환 코드와 out 인자를 분리한다. T32_GetState의 반환이 0일 때만 상태 정수를 소비한다. 0은 디버그 시스템이 내려간 상태, 1은 bootstall, 2는 정지, 3은 실행이다. 다른 정수는 원문을 보존한다. T32_Break 성공만으로 정지를 확인하지 않는다. 새 T32_GetState가 정지를 답해야 한다. 설정·연결에는 T32_Config, T32_Init, T32_Attach, 종료에는 T32_Exit를 사용한다. 문서화된 주소 폭·접근 종류와 출력 버퍼의 크기를 검사한다. 사용자 문자열을 명령문으로 조립하지 않는다. [Lauterbach Remote API for C](https://www2.lauterbach.com/pdf/api_remote_c.pdf)

## 적합성

대역은 testkit에서 만든 x64 cdylib다. 제품 경로는 사용자가 택한 DLL을 받고 시험은 독립 산출물의 경로만 준다. [손 상태 표](../../fixtures/s5/debugger/state.lines)는 반환 코드, 호출 차례, 별도의 읽기를 고정한다. 기한·EOF 시험은 감독된 프로세스에서 수행한다. 블로킹 벤더 함수가 기한 안에 끝난다는 보장은 검증하지 못하면 선언하지 않는다. flash 그룹은 초기화에서 거부한다. 심벌 그룹의 제공 조건은 아래 ELF 계약을 따른다. 실장비 미검증이다.

## 구현한 호출과 범위

채널은 `T32_RequestChannelNetTcp`로 받고 `T32_SetChannel`을 거친다. NODE와 PORT는 벤치의 TCP 주소에 적힌 값이다. 채널을 끝낼 때는 `T32_Exit`와 `T32_ReleaseChannel`의 결과를 각각 확인한다. 정지·계속·한 단계·리셋은 Break, Go, Step, ResetCPU이며 실행 상태는 GetState로 따로 읽는다. 블로킹 함수가 끝나는 시간을 보장할 수 없어 EOF 및 지연 상한은 악수에 싣지 않는다.

32비트 바이트 주소의 ReadMemory와 WriteMemory는 data 클래스 0을 쓴다. 여러 바이트의 순서, 쓸 수 있는 영역·레지스터·폭은 팩에 선언한다. 이름 있는 레지스터는 ReadRegisterByName과 WriteRegisterByName의 하위·상위 32비트로 주고받는다. 프로그램 중단점은 WriteBreakpoint의 프로그램 클래스 1, 크기 1, 실행 마스크 1 또는 그 중단점을 지우는 0x101을 쓴다. PC 쓰기는 거부한다. 심벌 그룹은 명시한 ELF 파일·기계·엔디언·바이트 주소 단위가 맞을 때만 제공한다. 플래시 프로그래밍은 검증된 장비별 절차가 없어 지원하지 않는다. [Remote API for C](https://www2.lauterbach.com/pdf/api_remote_c.pdf)

독립 시험 DLL은 모드, 주소 종류, 길이, 바이트 순서와 등록 이름을 검사한다. EOF 시험은 유휴·대기 중·직전 호출 거부에서 안전 계획의 halt와 exit를 별도 일지에 기록한다. 실장비 검증은 소유자 확인 필요다.

돌아오지 않는 DLL 호출은 프로세스 안에서 중단할 수 없다. 제어 EOF에서 이 호출이 저장한 정지를 막아 기한이 지나면 호스트는 그 장비의 끝 상태를 ‘안전 미확인’으로 기록한다. 기한 만료와 마지막으로 확인한 호출이 원인 근거이며, DLL에 정지를 지령했다는 증거는 실제 호출이 있어야 생긴다.

## 제품의 디버거 팩 템플릿 (꾸러미 ONB-2, IMP-003)

- **템플릿.** `templates/t32_debugger/`의 `pack.toml`과 `target.toml`이다(`# hbs-template 1 · 템플릿(미검증)`). 팩 id와 드라이버 id는 `example.t32_debugger`, `implements = ["debugger@1"]`, `transports = ["tcp"]`, `open_effects = ["bytes"]`, `groups = []`, `identify = "none"`, `run = { program = "hbs-driver-t32.exe" }`이고, `files`는 `pack.toml`, `hbs-driver-t32.exe`, `target.toml`이다. 설정은 `api_library`(기본값 없음: 그 PC의 DLL의 절대 경로를 벤치 파일이 준다), `api_sha256`(기본값은 자리 표시 `sha256:write-the-sha-256-of-the-api-dll-here`: 다이제스트가 아니므로 사람이 그 PC의 DLL의 SHA-256을 적기 전에는 장비 열기가 `admitted pack does not declare the vendor DLL digest`로 거부되고 DLL을 적재하지 않는다), `byte_order`(기본값 없음), `address_unit_bytes`(기본값 `1`, 이 드라이버가 받는 값), `target_layout`(기본값 `'target.toml'`)이다. `target.toml`은 1판이고 아무것도 선언하지 않는다. GDB 서버 배치의 중단점과 reset 선언은 이 드라이버가 거부하므로 꼴에 없다.
- **앱 실행 폴더.** `ops\build-app.ps1`과 `ops\build-app.cmd`가 이 bin을 지어 `target\app\templates\t32_debugger\hbs-driver-t32.exe`에 둔다. 그 폴더가 그대로 이 드라이버의 팩이다. 벤더 DLL은 싣지 않는다([설명서 「디버거 팩」](../manual/README.md#디버거-팩)).
- **검증 수준.** 템플릿은 미검증이고 능력별 수준은 `선언됨`이다. 실장비 검증은 없다.
- 시험: `template::the_template_lists_and_runs_this_driver_for_the_debugger_type`, `template::the_template_declares_no_target_no_library_and_asks_the_bench_for_the_rest`(빈 배치, 자리 표시가 다이제스트가 아님, 기본값 없는 `api_library`·`byte_order`), `template::the_completed_template_opens_with_its_digest`(시험용 DLL의 다이제스트를 적은 템플릿은 악수와 장비 열기를 받는다), `template::the_shipped_template_loads_no_library`(그대로의 템플릿은 열기에서 거부된다), `template::the_driver_under_a_name_the_template_does_not_list_is_refused`(나열되지 않은 이름의 실행 파일은 악수에서 거부된다). 셋은 꾸러미 LOAD-9가 한 시험을 사례마다 나눈 것이다([hbs_driver_std.md](hbs_driver_std.md)의 「꾸러미 LOAD-9」). 벤더 DLL과 포트는 쓰지 않는다.

## 적합성 상대 없음 (계약 변경 REV-DBG-C, ADR 0068)

- **관찰만 유지(소유자 답 J161 Q4).** 이 드라이버는 벤더 DLL의 함수를 부르고 터널에 바이트를 내지 않는다. 그래서 `hbs pack test`의 메모리 상대(바이트 상대, RSP 가상 타깃)가 설 자리가 없다. 템플릿 `t32_debugger`에는 `[driver.test_peer]`가 없고 그대로다. 제품은 벤더 API를 흉내 내는 대역 DLL을 싣지 않는다(위: 바이너리를 배포하지 않는다). 시험의 대역은 지금처럼 testkit이 짓고 제품에 실리지 않는다.
- **`hbs pack test`.** 상대 없는 실행 드라이버이므로 아무것도 띄우지 않고 거부한다(종료 2, 저장소 기록 없음). 거부 글은 `hbs_cli.md`의 「REV-DBG-C」다: 상대가 없다는 사실과 그 결과(능력 수준 `선언됨`, 벤치에서 무장하려면 장비마다 확인하지 않은 안전의 사람 승인, 무인 허가로는 무장되지 않음). 글은 드라이버 이름에서 까닭을 짓지 않는다. 까닭은 템플릿의 머리 주석과 이 절이 적는다.
- **벤치에서.** 엔진의 무장 검사(`Session::check_arm`)는 SafetyEof가 `자기 시뮬레이션과 일치`가 아닌 장비를 무장 요청의 `approve_unverified_safety`에 그 장비가 있을 때만 받고, 무인 허가(`check_unattended`)는 받지 않는다(HB-27). 그래서 이 팩의 `connect`, `halt`, `go`, `step`(효과 `stimulate`)은 사람의 장비별 승인 없이는 무장되지 않고, 무장 없이 되는 것은 관찰이다. 실장비 검증은 소유자 확인 몫이다.
- 다른 길(대역 DLL을 싣기, HB-27에 벤더 DLL 드라이버의 다른 문을 열기)은 ADR 0068의 「다른 길」이다.
- **REV-DBG-N.** 거부 글은 구현되었다(`hbs_cli`의 `tests/pack_commands/rsp.rs`의 `the_trace32_template_is_refused_with_the_result_of_having_no_peer`). `native` 시험은 `conformance/debugger@1.vectors`의 첫 벡터 `debugger_state`만 읽는다(둘째 벡터 `rsp_hand_bytes`는 RSP 템플릿의 것이다).

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **안의 짝(`src/fault.rs`).** `Fault`는 `Driver { kind, text: LocalizedText }`(이 드라이버가 짓는 실패)와 `Passed(DeviceError)`(다른 크레이트가 짓고 말한 실패: 디버거 공통 검사와 `hbs_adapter`의 출력 송신, `hbs_files`의 팩·배치·벤더 DLL 읽기)다. `failure`, `unsupported`, `described()`(전체 글. 영어는 안전의 이유와 열기·닫기·초기화의 글이 늘 지닌 전송 오류의 `Debug` 꼴, 한국어는 낱말), `kept_debug(english, korean)`, `api_korean`, `image_korean`, `clock_korean`.
- **경계 둘.** `Fault::wire()`가 `DeviceError`의 `detail`에, `fault::wire_text`가 글 하나만 싣는 자리(일지 줄, 안전의 이유, 거부된 `initialize`)에 영어 글을 쓴다. 바이트는 짝 앞과 같다.
- **한국어 글은 아직 나가지 않는다.** 전송(`hbs_wire`)과 어댑터(`hbs_adapter`)는 이름 붙은 한계의 크레이트이고 글 하나를 싣는다(`ux.md` 13.1). 두 글을 싣게 되면 바뀌는 것은 위 두 경계뿐이다.
- **원문 표지.** 한국어 글에서 넘겨받은 `DeviceError`의 세부는 `엔진 원문: ` 뒤에 선다.
- **팩 파일.** 팩과 설정은 `hbs_files`의 `Files::member_paired`, `debugger_layout::settings_paired`로 읽는다.
- **시험.** `src/backend.rs`: `the_backend_failures_are_paired_and_send_their_english_unchanged`, `safety_reasons_and_composed_failures_keep_their_english_and_are_worded_in_korean`. `src/operations.rs`: `the_argument_refusals_are_paired_and_send_their_english_unchanged`.

## 꾸러미 UXR-L3: 표지를 선언에서 읽는다

한국어 반쪽의 원문 표지(`엔진 원문`, `운영체제 원문`, 이름 없는 `원문`)는 `fault.rs`의 `korean_raw`가 선언(`hbs_schema::language::RawSource`)에서 읽는다. 앞에는 글 리터럴에 쳤다. 글의 바이트는 같다. `hbs_cli`의 언어 원본 시험(`tests/language_sources/`의 `no_old_raw_marker_stands_in_product_code`)이 이 크레이트의 리터럴에서 다시 친 표지를 찾는다.
