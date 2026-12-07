# hbs_transport: 기한 있는 바이트 통신 (계약 32c)

S3-C3a b의 계약이며 S3-N5a가 TCP와 Windows 시리얼의 플랫폼 열기·IO·제어선 읽기를 구현했다. 시험은 아래의 루프백 TCP와 포트를 열지 않는 설정·변환 검사다. 제품의 실장비 길은 안전 관문 뒤 S3-ON이 열며, 통신 라이브러리의 구현 자체가 그 허가가 되지 않는다.

## 1. 자리와 경계

- IO 크레이트다. 드라이버 실행 파일만 링크한다. 엔진·시뮬레이터·모델·뷰는 직접 쓰지 않는다. 탐침도 드라이버를 거친다([설계 11장](../design/11-modules.md) 규칙 3).
- 주소의 해석과 정규형은 [hbs_bench.md](hbs_bench.md) 31.2절의 `TransportAddress`다. 이 크레이트는 그 값을 받고 글을 다시 해석하지 않는다. 잠금 키는 항상 정규 주소이며, 신원·unit을 붙이지 않는다([hbs_machine_store.md](hbs_machine_store.md) 10절).
- 3단계 주소는 IPv4 TCP와 COM 번호다. 공개 듣기 함수, 장치 나열, USB 신원 주소 해석, HID, DLL 적재가 없다. TRACE32 적재는 5단계다. COM 제어선 읽기는 [ADR 0032](../adr/0032-stage-3-contract-decisions.md) D의 잠정 (b)에 따라 1부에 든다.
- FFI는 `hbs_rpc`, `hbs_testkit`, `hbs_transport`에 허용된다. 장비 API와 `std::net`은 `hbs_transport`와 `hbs_testkit`(루프백)뿐이다(Step 0 F-8의 고친 문장). 실제 시험 허용 범위는 꾸러미 지시를 따른다. C3a b는 TCP도 쓰지 않는다.
- 비동기 런타임, 재연결, 실패한 명령의 재전송, 설정 읽기, 환경 변수, 대체 경로가 없다. 스레드에서 막아 부르는 작은 표면이다. 열기의 `open_effects`를 더 안전한 것으로 바꾸어 주장하지 않는다.
- 기술 파일 프레이밍 `modbus_tcp`([hbs_bench.md](hbs_bench.md) 32.5.1)도 이 크레이트의 TCP 채널을 그대로 쓴다. MBAP 머리, 트랜잭션 번호, 답의 길이는 드라이버의 몫이며 이 크레이트에 새 표면이나 기본 포트는 없다(주소의 포트는 늘 명시한 값이다).

## 2. 공개 표면

| 표면 | 뜻 |
|---|---|
| `open(TransportAddress, ChannelSettings, Instant) -> Result<Box<dyn Channel>, TransportError>` | 값으로 받은 주소·설정과 기한을 검사하고 TCP 또는 Windows 시리얼을 연다 |
| `validate_open(address, settings)` | IO 없는 검증. 공개 enum을 직접 지은 범위 밖 값도 거부한다 |
| `Channel: Send` | `write_all`, `read`, `read_available`, `read_exact`, `read_until`, `purge`, `close`, `control_lines` |
| `ChannelSettings::Tcp / Serial(SerialSettings)` | 주소 종류와 반드시 맞는다. 암묵적 시리얼 기본값이 없다 |
| `SerialSettings::to_dcb()` | 순수 검증과 `DcbSettings` 투영. 실제 장치의 지원은 증명하지 않는다 |
| `memory::pair()` | 서로 다른 수신 큐를 가진 양방향 `MemoryChannel` 둘 |
| `ControlLines` | 읽은 CTS, DSR, ring, carrier의 네 bool. 출력 DTR/RTS의 되읽기나 장비 신원이 아니다 |

열기는 연결 대상의 존재·장비 신원·무장 상태를 확인하지 않는다. 쓰기 성공은 바이트를 전송 계층에 넘겼다는 뜻이며 장비 응답이나 명령 도달의 확인이 아니다. 기술 파일의 응답 기한은 상위 드라이버의 몫이다. 주소의 포트와 신원은 오류 문맥에 원문대로 남기고 새 주소로 고쳐 재시도하지 않는다.

### 2.1 읽기와 쓰기의 규칙

1. IO에는 절대 단조 기한 `Instant`를 준다. 조각마다 새 기한을 만들지 않는다. 기한이 이미 지났으면 Timeout이며 버퍼나 큐를 소비하지 않는다. 플랫폼 열기도 이 규칙을 쓴다.
2. `read`는 한 바이트 이상을 기다리고 버퍼 길이 이하를 읽는다. 빈 버퍼는 기한 검사 뒤 0을 돌려줄 수 있다. 상대 EOF는 Closed다. `read_available`은 기다리지 않고 지금 있는 만큼만 읽으며, 열린 빈 큐는 0, 닫혀서 비어 있는 큐는 Closed다.
3. `read_exact`는 버퍼를 채운다. `read_until`은 종결 바이트를 포함해 읽되 그 뒤 바이트를 소비하지 않는다. 종결자는 비면 EmptyTerminator, 버퍼 끝까지 못 찾으면 Limit이다. 둘 다 같은 기한으로 조각을 이어 읽을 뿐 실패한 부름을 다시 보내지 않는다.
4. `TransportError.transferred`는 이 호출에서 이미 읽거나 쓴 접두의 길이다. 읽은 접두는 호출자가 준 버퍼에 남는다. 쓰기 오류의 접두는 이미 상대에 도달했을 수 있으므로 다시 보내지 않는다. 뒤의 일부 쓰기는 아직 쓰지 않은 접미만 이어 쓰는 것이며 재전송이 아니다.
5. `purge`는 자기 수신 바이트만 비운다. 장비에 비우기 명령을 보내거나 송신 완료를 기다리는 함수가 아니다. `close`는 자원을 놓으며 중복 호출은 성공한다. drop도 닫힌 사실을 상대에 알린다.
6. `MAX_TRANSFER_BYTES = 65_536`이다. 한 부름의 입력/버퍼와 메모리 방향별 큐의 상한이다. 초과한 부름은 소비 전에 Limit이다. 큰 데이터는 호출자가 명시적으로 나눈다. 읽기 도우미는 호출자 버퍼 밖에 누적하지 않는다. 코드 상수인 이유는 부름 하나가 무한 메모리를 잡지 못하게 하기 위해서다.

### 2.2 오류

`TransportError`는 `kind`, 작업 이름 `operation`, 위의 `transferred`를 가진다. 화면 문구가 아니라 타입 있는 자료다. UI/CLI는 자기 계약의 고정 문구로 보여준다.

| `TransportErrorKind` | 구분 |
|---|---|
| `AddressUnavailable { code, detail }` | 없는 주소/포트, 연결 거절 등 열 대상에 닿지 못함 |
| `Busy { code, detail }` | 다른 프로세스가 독점한 장치. 단순 권한 거부를 무조건 Busy로 바꾸지 않는다 |
| `Timeout` | 정한 기한 안에 요청한 IO를 마치지 못함 |
| `Closed` | 자기 끝 또는 상대의 닫힘. 응답이 없다는 이유만으로 Closed라고 하지 않는다 |
| `Io { code, detail }` | 나머지 OS 실패. 코드가 없으면 None이며 0으로 바꾸지 않는다. OS의 설명을 보존한다 |
| `Settings(SettingsProblem)` | 보레이트, 데이터 비트, 정지 비트 조합, 주소와 설정 종류의 불일치 |
| `Address(AddressRefusal)` | 연결 대상이 아닌 주소나 직접 지은 범위 밖 주소 |
| `Limit { limit }`, `EmptyTerminator` | 바이트 상한, 빈 종결자 |
| `Unsupported` | 메모리/TCP에서 제어선 읽기처럼 제공하지 않는 연산 |
| `Poisoned` | 메모리 큐 동기화가 내부 panic으로 훼손됨. 성공으로 복구하지 않는다 |

열기 전에 `0.0.0.0`, 제한 브로드캐스트 `255.255.255.255`, 멀티캐스트 `224.0.0.0/4`, 포트 0, COM 0 또는 4096 초과를 거부한다(판정 24절 11). 서브넷의 directed broadcast 여부는 주소 하나만으로 알 수 없다. 이 표는 네트워크 설정을 조회하거나 넷마스크를 추정하지 않는다는 한계가 있다. 주소 별칭과 USB 재연결 후 COM 번호 변경의 잠금 한계는 machine_store 10절이다.

## 3. 시리얼 설정과 DCB 표

공개 Win32 [DCB 명세](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-dcb)의 값과 조합 제약을 따른다. 목록은 이 계약이 고른 1부의 지원 범위이며 장비가 전부 지원한다는 주장이 아니다. `SetCommState` 실패는 그대로 오류다. 설정을 가까운 값으로 깎거나 바꾸지 않는다.

| 입력 | 받는 값 | DCB 값 |
|---|---|---|
| baud | 110, 300, 600, 1200, 2400, 4800, 9600, 14400, 19200, 38400, 57600, 115200, 128000, 256000 | BaudRate에 같은 수. Win32가 나열한 CBR 값으로 닫은 목록 |
| data_bits | 5, 6, 7, 8 | ByteSize에 같은 수 |
| parity | None / Odd / Even / Mark / Space | Parity 0 / 1 / 2 / 3 / 4, fParity는 None에서만 0 |
| stop_bits | One / OneAndHalf / Two | StopBits 0 / 1 / 2 |
| flow | None | fOutxCtsFlow=0, fOutX=fInX=0 |
| flow | Cts | fOutxCtsFlow=1, fOutX=fInX=0. 송신 CTS 감시만 하며 RTS는 지정한 수준 그대로 |
| flow | XonXoff | fOutxCtsFlow=0, fOutX=fInX=1 |
| dtr / rts | 필수 bool | fDtrControl / fRtsControl: false=0(DISABLE), true=1(ENABLE) |

5비트와 Two, 6·7·8비트와 OneAndHalf의 조합은 거부한다. 나머지 속도와 데이터 비트도 이유를 가진 Settings 오류다. 패리티·정지·흐름은 닫힌 enum이므로 모르는 글을 이 값으로 바꾸는 해석기는 기본값을 채우면 안 된다.

모든 설정에서 fBinary=1, fAbortOnError=1이다. 시리얼 입출력이 오류로 끝나면 다음 작업에 앞서 ClearCommError로 회선 오류 상태를 해제한다. 실패한 작업은 그 전송 바이트 수와 오류를 돌려주고 다시 보내지 않는다. 장비 TCP 접속은 열 때 TCP_NODELAY를 켜서 짧은 안전 명령과 다음 확인 질의를 지연 없이 내보낸다. fOutxDsrFlow, fDsrSensitivity, fTXContinueOnXoff, fErrorChar, fNull은 0이다. 따라서 수신 NUL을 버리거나 패리티 오류 바이트를 대체하지 않는다. XON/XOFF 글은 0x11/0x13, 두 문턱은 128바이트다. N5a의 시리얼 큐 요청은 65,536바이트이고 그 안에서 이 작은 문턱으로 흐름을 제어한다. 예약 칸과 안 쓰는 문자는 0, DCBlength는 실제 DCB의 크기다.

자동 DTR/RTS handshake와 RTS toggle은 1부 표에 없다. 콘솔의 열 때 DTR/RTS 수준을 명시하라는 [설계 3장](../design/03-device-types.md)의 요구를 덮어쓰지 않기 위해서다. Cts는 자동 RTS handshake라는 뜻이 아니다. 두 수준을 바꾸는 장비의 물리적 영향은 `open_effects` 선언과 소유자의 확인 대상이며, 이 순수 표가 그 영향을 없애지 않는다.

## 4. 메모리 쌍과 적합성 터널

쌍은 프로세스·장치·네트워크·작업 스레드를 만들지 않는다. 한쪽의 write_all은 다른 쪽 수신 큐에 순서대로 같은 바이트를 넣는다. 방향별 큐가 꽉 차면 수신이 공간을 내거나 끝이 닫히거나 기한이 끝날 때까지 Condvar로 기다린다. 부름의 모든 바이트를 넣을 공간을 확보한 뒤 한 번에 넣으므로 이 구현의 쓰기 오류 진행량은 0이다. 실제 OS 채널은 부분 쓰기가 가능하다.

상대가 닫혀도 이미 받은 바이트는 먼저 읽는다. 다 읽은 다음 Closed다. 자기 끝을 닫으면 자기 미소비 수신 큐만 버리고 상대에게 이미 보낸 바이트는 보존한다. drop은 poison 상태에서도 닫힘을 표시하고 깨우지만, IO 부름은 poison을 실패로 드러낸다. 유휴 폴링과 sleep은 없다.

터널 주소는 `TransportAddress`가 아니다(bench 31.8절). `hbs_driver_std`가 터널 알림의 바이트와 메모리 쌍 한 끝 사이를 잇는다. 이 실행 파일이 wire와 transport에 모두 닿으므로 전송 키는 wire, 바이트 큐는 transport에 남는다. adapter는 드라이버가 제공한 장치/터널 훅을 호출하고 transport에 새 간선을 만들지 않는다. 구체적인 훅은 C3a c, 실행 본문은 N5b/N5c가 닫는다. 이 행은 터널 메시지를 해석하지 않는다(판정 24절 10의 자리 선택).

## 5. 플랫폼 구현의 근거와 미검증 범위

TCP의 connect/read/write 기한은 std로 구현한다. 시리얼은 `OpenOptions`의 read/write·공유 없음·생성 없음(Win32의 OPEN_EXISTING)으로 열고 설정하며, 읽기/쓰기/비우기/닫기를 한 소유자가 맡는다. 수신 대기는 [COMMTIMEOUTS](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-commtimeouts)의 한정된 시간 값으로 구현하고 0이 무기한을 뜻하는 조합을 기한 계산에 쓰지 않는다. 현재 부름의 남은 기한으로 계산하며 OS의 밀리초 해상도·스케줄링 지터는 물리적 안전 도달의 보장이 아니다.

제어선은 [GetCommModemStatus](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getcommmodemstatus)의 0x10/0x20/0x40/0x80 비트를 CTS/DSR/ring/carrier로 읽는다. 지원하지 않는 하드웨어나 실패는 오류이며 모두 false인 성공으로 바꾸지 않는다. USB의 주소 선택은 7절에 있다.

S3-C0 보고 셋째 행에서 고정한 windows 0.62.2 기능 표를 따른다. 아래 기능은 이미 매니페스트에 있고 이 행이 변경하지 않는다.

| 부름 | 필요한 기능 |
|---|---|
| CreateFileW, OPEN_EXISTING, 공유 없음 | Win32_Storage_FileSystem + Win32_Security |
| ReadFile, WriteFile | Win32_Storage_FileSystem + Win32_System_IO |
| GetCommState, SetCommState, SetupComm, DCB | Win32_Devices_Communication |
| GetCommTimeouts, SetCommTimeouts, COMMTIMEOUTS | Win32_Devices_Communication |
| ClearCommError, COMSTAT, PurgeComm | Win32_Devices_Communication |
| GetCommModemStatus와 네 입력 비트 | Win32_Devices_Communication |
| HANDLE, CloseHandle, GetLastError와 오류 코드 | Win32_Foundation |

시리얼 설정·열기·입력선 읽기, HID 보고서 전송과 SetupAPI 장치 열거는 **실장비 미검증**이다. COM/HID/벤더 DLL과 바깥 네트워크를 시험에서 열지 않는다. 설정 표 시험이나 메모리 쌍 통과가 실제 USB 어댑터의 수준·초기 파형·기한·안전 동작을 검증하지 않는다. 값이 있는 제어선 보고의 검증 범위는 [묶음 C 동결 기록](hbs_wire.md#142-묶음-c의-동결-계약-33-acc-313-3단계-끝)에 있다. 탐침이 성공해도 검증 수준을 올리지 않는다.

## 6. 플랫폼 구현과 사례 표

`SystemChannel`은 실제 채널 하나의 소유권과 공통 상한·기한 검사·부분 쓰기 고리를 맡는다. TCP와 Windows 시리얼은 내부 `Device` 구현이다. close는 그 자원을 한 번 놓고, 그 뒤 호출은 Closed다. 이 크레이트에는 단계 표지가 없다. Windows 외의 시리얼은 Unsupported이며 다른 통신 방식으로 바꾸지 않는다.

TCP의 `read_available`은 한 부름 동안만 nonblocking으로 바꾸고 원래 blocking 방식으로 복구한다. 복구 실패는 읽은 길이와 앞 읽기 결과를 담은 Io이며, 다음 IO를 막는다. purge는 같은 비대기 읽기로 자기 수신만 비우며 각 계속 읽기 앞에 원래 기한을 검사한다. 유휴 폴링·재연결은 없다.

시리얼은 DCB 표의 모든 칸을 새로 채운 뒤 SetupComm·SetCommState를 적용한다. ReadFile·WriteFile이 알려준 진행량은 실패에도 보존한다. blocking 읽기는 interval과 multiplier를 MAXDWORD, constant를 남은 양의 밀리초로 두어 첫 바이트 또는 기한을 기다린다. available 읽기는 interval=MAXDWORD, 나머지 읽기 두 칸=0으로 즉시 돌아온다. 쓰기는 multiplier=0, 양의 constant다. 밀리초는 올림하고 MAXDWORD-1에서 제한하므로 예외적으로 긴 기한도 무기한 OS 요청이 되지 않는다. 이 한도보다 긴 요청은 더 이른 OS Timeout이 될 수 있다. 수신 비우기는 PURGE_RXCLEAR만 쓴다.

이름 붙은 한계: 시리얼의 동기 열기·설정은 호출 전후 기한을 검사하지만 장치 드라이버 내부에서 멎은 Win32 부름을 이 계층이 취소할 수는 없다. 부모의 프로세스 안전 사다리와 실제 어댑터의 유한 기한 검증은 별도다. 실제 USB 드라이버의 동작을 이 시험으로 확인했다고 하지 않는다. OS 오류는 종류·원래 코드·설명을 유지하며, 공유 위반(32·33)만 Busy다. 권한 거부(5)는 Io로 남는다.

| 사례 | 기대 | 닫는 꾸러미 |
|---|---|---|
| 기한 지난 TCP·COM 입력, 잘못된 설정·특수 주소 | 각각 Timeout 또는 그 순수 원인; IO 0회 | C3a b, N5a |
| DCB 표 모든 값, 불가능한 조합 | 표의 정확한 숫자 또는 이름 있는 거부 | C3a b, N5a |
| 메모리 양방향·쪼갠 쓰기·NUL·종결자 뒤 바이트 | 순서와 바이트 보존, 읽기 범위 국소성 | C3a b |
| 빈 열린 큐·이미 지난 기한·상대 닫힘·부분 읽기 | 각각 0/Timeout/Closed, 접두와 진행량 보존 | C3a b |
| 비우기·drop·상한 | 자기 수신만 비움, 상대 잔여 보존, 무제한 성장 없음 | C3a b |
| 127.0.0.1:0 시험 듣기에 TCP 연결·왕복 | 같은 바이트, 문서의 주소 값을 받음 | N5a(자기 시험에만 듣기) |
| 아무도 듣지 않는 루프백·무응답·EOF | AddressUnavailable/Timeout/Closed 구별; 시간 길이 아닌 사건으로 단언 | N5a |
| IO의 부분 쓰기·읽기·기한과 수신 비우기 | 진행량·원인 보존, 재전송 없음 | N5a |
| 시리얼 단독 컴파일·제어선 형식 | 기능 누락 없음, 코드 검토; 실제 포트 시험 없음 | N5a, 소유자 확인 |

기한이 지난 메모리 읽기는 이미 지난 Instant로 시험한다. 타이밍 길이를 재거나 sleep하지 않는다. 실제 IO의 시계는 주입한 순수 시계가 아니므로 이 사례만으로 OS 지터를 검증했다고 하지 않는다. 크레이트를 넘는 손 fixture와 fixture 기능은 없다.

N5a의 TCP 시험은 모두 한도 있는 감독기 안에서 127.0.0.1:0 듣기를 만든다. 준비된 수신 바이트는 한 바이트의 blocking peek 사건으로 확인하고, available/purge 뒤의 바이트를 검사한다. 무응답은 열린 상대가 응답을 쓰기 전에 Timeout으로 관찰하며, 이어 응답과 EOF를 차례로 보낸다. 걸린 시간을 단언하지 않는다. 순수한 가짜 Device는 부분 쓰기의 접미·진행량·원래 기한·재시도 없음과 상한·닫힘 경계를 본다. 시리얼 시험은 DCB의 실제 네이티브 비트와 모든 지원 조합, 기한 구조체, 제어선 비트·실패 변환만 검사한다. COM 장치는 열지 않는다. DLL 적재 수용 행은 판정 24.8·ADR 0032 D에 따라 3단계 범위에서 빠진다.

## 7. 2부의 시리얼 제어와 HID 보고서

1부의 DCB 설정과 명시적 DTR·RTS 초기 수준을 유지한다. 2부의 baud는 0을 거절하며 그 밖의 요청한 양의 DWORD를 그대로 설정한다. 드라이버가 받아들이는지는 SetCommState 결과로 확인한다. 드라이버가 사용할 수 있는 출력선 제어는 열 때 선언한 DTR·RTS의 초기 수준이다. 전송 중 수동으로 출력선이나 break를 바꾸는 계약은 없다. Win32 시리얼 설정과 입력선 읽기는 실장비 미검증이다. [DCB](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-dcb)

HID 입력과 출력은 방향별 ID와 전체 크기를 따로 선언한다. 실제 컬렉션의 입력·출력 크기와 대조하고 호출마다 한 보고서만 처리한다. 첫 바이트가 ID이고 번호가 없는 보고서의 ID는 0이다. 길이에는 ID도 들어간다. NUL과 끝 바이트를 그대로 보존한다. 다른 ID, 0인 전체 길이, 부족하거나 남는 바이트는 이유를 가진 오류다. 부분 쓰기 후 남은 바이트만 새 보고서로 보내는 동작은 금지한다. 한 기한이 지난 I/O는 취소하고 완료를 회수한 뒤 버퍼와 핸들을 놓는다. 입력 반복은 ReadFile, 출력은 WriteFile을 쓴다. 실장비 미검증. [입력 보고서](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/obtaining-hid-reports) · [컬렉션 찾기](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/finding-and-opening-a-hid-collection) · [손 벡터](../../fixtures/s4/transport/hid.cases)

탐색은 열거 함수가 제공한 후보 메타데이터만 읽는다. 장비 파일 열기, 장비 질의, 네트워크 스캔을 하지 않는다. 기계의 현재 COM 번호와 HID 인터페이스 경로는 열 때에만 해석되는 값이다. USB 신원 또는 위치를 지닌 후보의 안정된 주소와 구분한다. 일치하는 인스턴스가 하나일 때만 그 인스턴스를 연다. 시험에서는 후보 목록을 주입한다.

Windows 열거는 현재 인터페이스의 SetupAPI 정보 집합과 devnode 속성만 읽는다. 위치 경로, 제조사, 버스가 보고한 설명을 사용한다. 인터페이스 속성의 VID·PID와 장치 노드의 명시적 PKEY_Hardware_SerialNumber가 모두 있으면 신원 주소를 낸다. 같은 후보를 보고된 위치로도 선택할 수 있다. 장비 인스턴스 ID에서 시리얼 번호를 추측하지 않는다. 한 인터페이스의 위치 경로가 여러 개면 정렬상 첫 위치를 정규 주소로 사용한다. 서로 다른 인터페이스의 정규 주소가 같으면 선택이 모호해 열 수 없다. 시리얼 번호가 제공되지 않으면 단서에서 비워 둔다. COM·HID 장치 노드가 PKEY_Hardware_SerialNumber를 제공한다는 보장은 확인하지 못했다. VID·PID·시리얼 주소와 위치 주소의 실제 열거·연결은 실장비 미검증이다. [Windows 장치 인스턴스 ID](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/device-instance-ids) Win32 2부는 위치 방식으로 선택한 USB를 열 수 있다. VID·PID·시리얼 선택은 열거 메타데이터가 세 값을 모두 제공할 때에만 일치한다. USB 장비의 시리얼을 알아내려고 탐색 중 장비를 열지 않는다. [장비 인터페이스 열거](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/enumerating-installed-device-interface-classes)

### Windows 탐색의 행별 진단과 HID 완료 관찰

목록의 생성·열거 자체와 기한·개수 상한 오류는 전체 요청의 실패다. 한 인터페이스의 경로·속성 형식이나 식별자가 잘못되면 그 행의 번호와 오류를 보관하고 다음 행을 읽는다. 유효한 주소가 정확히 하나와 맞아야 열 수 있다. 일치가 없을 때는 관련 속성 진단도 호출자에게 전달한다. 열거만으로 장비 핸들을 열지 않는다.

HID의 0 ms 완료 관찰에서 Windows의 `ERROR_IO_INCOMPLETE`는 해당 IO가 아직 진행 중이라는 뜻이다. 사용 가능 여부 조회는 취소를 거두고, 취소 전에 완료한 경우 실제 바이트를 돌려준다. 마감 시각에 취소 요청과 완료가 겹치면 완료된 실제 보고서를 반환하고, 취소가 확인된 경우에만 기한 종료로 분류한다. [Microsoft GetOverlappedResultEx](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-getoverlappedresultex)

ID 한 바이트뿐인 HID 입력 배치는 보고서로 읽을 수 있다. 비어 있지 않은 버퍼에 대한 blocking 바이트 읽기는 이 배치에서 Unsupported이며 보고서를 소비하지 않는다.

USB 열기에서 속성 없음과 읽기 실패를 구별한다. 읽지 못한 행이 요청한 식별자 또는 위치와 일치할 가능성이 남으면 다른 행 한 개가 일치해도 열지 않는다. 이미 읽은 속성이 요청과 다르면 그 행은 후보 수에서 제외한다. 탐색은 주소를 낼 수 있는 행과 원래 오류를 함께 돌려준다.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **새 모듈 `words`.** `TransportError`의 필드(`operation: &'static str`, 종류의 `detail: String`)와 동작은 그대로다. 다른 크레이트가 그 필드로 오류를 짓고 견주기 때문이다. 글은 그 곁에서 짓는다: `Words { english, korean }`(`text(korean: bool)`), `operation(name) -> Option<Words>`와 `detail(text) -> Option<Words>`(이 크레이트가 쓴 작업 이름과 세부의 표에서 찾는다), `TransportError::operation_words`.
- **`description_in(korean: bool)`.** `TransportError`(작업, 무엇이 잘못되었는지, 이미 옮긴 바이트와 보낸 머리), `TransportErrorKind`, `SettingsProblem`, `AddressRefusal`(`&'static str`), `hid::ReportError`, Windows의 `t32::ApiError`. 이 크레이트는 `hbs_schema`에 의존하지 않으므로 언어는 `bool`이다.
- **원문 표지.** 표에 없는 세부는 밖의 글이고 그대로 보인다: OS 코드가 있으면 `OS raw text: ` / `운영체제 원문: ` 뒤에, 없으면(다른 크레이트가 지은 오류, 예: 터널의 고장) `Raw text: ` / `원문: ` 뒤에. 이 크레이트는 `hbs_schema`에 의존하지 않아 표지를 선언에서 읽지 못하고 선언의 낱말 그대로 쓴다(꾸러미 UXR-L3가 영어의 이름 없는 표지를 소문자 `raw text`에서 선언의 `Raw text`로 맞췄다. `hbs_cli`의 `tests/language_sources/`의 `the_markers_written_out_are_the_declared_words`가 본다). 다른 크레이트가 준 작업 이름은 역따옴표 안의 철자다.
- **수.** `1 byte` / `<n> bytes` / `<n>바이트`, `1 interface matches the address` / `<n> interfaces match the address`, `1 data bit` / `<n> data bits`, `1 stop bit` / `1.5 stop bits` / `2 stop bits`(꾸러미 UXR-T3. 시험 `the_refused_bits_are_singular_at_one`).
- **쓰는 쪽.** `hbs_driver_std`가 설정·탐색·장비 전송의 실패를 한국어로 말할 때 쓴다.
- **시험.** `tests/words/unit.rs`(`src/words.rs`의 단위 시험으로 붙는다): `every_table_entry_has_its_own_korean_words_and_one_english_key`, `failures_the_crate_makes_are_said_in_both_languages`, `os_text_keeps_the_raw_marker_and_a_foreign_operation_stays_a_spelling`.

## 꾸러미 UXR-FIN: 선언의 표지

- **의존.** `hbs_schema`에 의존한다(계층 규칙의 `@pure_data` 안, `tools/policy/layers.json`은 그대로). 표에 없는 세부의 표지를 선언에서 읽는다: OS 코드가 있으면 `RawSource::Os`, 없으면 `RawSource::Unnamed`의 `marked_in`. 글은 UXR-L1의 것과 같다. 언어는 여전히 `korean: bool`이고 표지를 지을 때만 `Language`로 바꾼다.
- **시험.** `hbs_cli`의 `tests/language_sources/`의 손 목록 `WRITES_MARKERS`와 그 시험 `the_markers_written_out_are_the_declared_words`를 지웠다. 이 크레이트도 표지를 선언에서 읽는 크레이트이므로 `no_old_raw_marker_stands_in_product_code`가 글자로 친 표지(`Raw text:`, `원문:`)를 막는다. 이 크레이트의 `tests/words/unit.rs`가 두 언어의 표지 글을 그대로 본다.
