# hbs_link — 어댑터 호스팅 (계약 32b)

S3-C2b b1의 호스팅 표면을 S3-N4l이 구현했다. 적합성 실행기는 팩이 선언한 벡터를 같은 링크로 실행하고 그 증거와 진단을 반환한다. CLI의 연결·받기·응답 판정은 이 크레이트에 있고, catalog 선언을 작은 값으로 옮기는 일만 CLI에 남는다. 제품 벤치 세션은 관문 뒤 연결한 CLI의 잠금·열기·무장 절차를 따른다.

## 1. 책임과 표면

엔진의 장비 포트는 `Effect::Call` / `Input::Reply`다. 별도의 엔진 실행기나 가드를 만들지 않는다. `EndpointHost`는 접속점 이름마다 프로세스 하나, 호스트 스레드 하나와 유한 호출 큐를 보유한다. 한 접속점의 막힌 IO가 다른 접속점의 안전 요청을 막지 않는다.

| 표면 | 뜻 |
|---|---|
| `EndpointHost::new()` | 빈 호스트. IO 없음 |
| `launch(EndpointLaunch)` | 접속점 추가. 같은 이름과 17번째 접속점은 띄우기 전 거부 |
| `invoke(&Name, CheckedCall, deadline_ms) -> Ticket` | 장비 동작의 유일한 입구. 토큰을 값으로 소비하고 한 번만 보냄 |
| `control(&Name, ControlRequest) -> Option<Ticket>` | 초기화·열기·안전 계획·안전화·구독·장벽·credit·cancel·kick·health·가상 진행·닫기·shutdown. invoke나 원시 method/body 없음 |
| `safety(SafetyEffect)` | 엔진 사다리의 프로세스 효과. 기록부 효과는 CLI에 그대로 넘김 |
| `next(Duration) -> Option<LinkEvent>` | 기한 있는 받기. 답/엔진 입력/실제 연결 상실/호스트 효과 |

`session::Link`는 시뮬레이션 한 연결의 순차 진행을 위한 표면이다. EndpointHost와 같은 Worker, CheckedCall 해체 함수, 응답·구독 처리를 사용한다. CLI에는 원시 연결이나 invoke를 만드는 길이 없다. EndpointHost의 `bind_role`·`bind_device`는 검사를 마친 열기 답을 명시적인 역할·장비 이름에 묶는다. `subscriptions`는 연결별 구독 표를 제공한다. `TypeDeclaration`, `ReadingDeclaration`, `FieldDeclaration`은 선택된 타입 id·채널 여부와 읽기의 필드 타입·출처 상한만 담고, 단위 표는 별도로 받는다. link가 catalog나 files에 의존하거나 선언을 다시 선택하지 않는다.

`LinkEvent::Answer`는 Ticket, 답/송신 전 거부/연결 끝/기한의 Answer와, invoke이면 소비한 CallParts를 함께 준다. `Stream`은 받는 순서를 지킨 device.event이고, `Diagnostic`은 같은 연결의 stderr·고정 진단 바이트다. `Device`와 `Engine`은 엔진 입력, `Lost`는 Closed/Unresponsive와 실제 원인이다. `Host`는 기록부·시계 일을 넘긴다. 메시지나 입력을 빈 성공으로 바꾸지 않는다.

`now`는 호스트 생성 시점을 원점으로 한 단조 시각이다. `next`는 기다리기 전이 아니라 답을 꺼내는 순간 그 시계를 읽는다. 가상 시계는 `safety_at(now, effect)`와 `next_at(now, limit)`을 써서 IO 대기가 가상 시각을 늘리지 않게 한다. 안전·health 답의 구간은 요청 시각부터 답을 꺼낸 시각까지다. `record_failed(now, detail)`은 원인 그대로 RecordFailed 입력을 만든다. 이 입력을 엔진에 전달하고 그 효과를 계속 수행하는 실행 고리는 CLI의 몫이다.

Ticket은 요청 대응 값이고 장비 호출 권한이 아니다. 공개 생성자가 없다. ControlRequest에는 묶음 A·B·C의 위 제어 구조체만 있으며 `device.invoke`를 지을 수 없다. invoke를 짓는 곳은 CheckedCall을 소비한 길과 34c의 비공개 TunnelCall 길 둘뿐이다. 그 타입은 주소를 받지 않으며 크레이트 밖에서 이름을 부를 수 없다. 표면의 컴파일 거부 시험이 이를 확인한다.

LinkError는 `kind`와 실제 이유 `detail`을 보존한다. 오류 종류는 EndpointLimit, DuplicateEndpoint, UnknownEndpoint, ProductUnverified, NotAllowed, Launch, Protocol, Transport, Deadline, Closed, QueueFull, InvalidVector다. 오류를 빈 성공, 기본 스키마, 다른 연결로 바꾸지 않는다.

## 2. 띄우기와 허가

EndpointLaunch는 접속점 이름, 해석이 끝난 실행 파일 절대 경로, argv, 팩 폴더, 명시한 환경 변수 쌍, EndpointRole을 받는다. 셸·PATH 탐색·자동 재시작·환경 상속은 없다. 실행 파일 해석은 팩 매니페스트의 run이나 설치 목록의 제품 실행 파일만 따른다. 기술 파일 드라이버의 정확한 argv는 `hbs_driver_std.md` 계약 35를 따른다. cwd는 팩 폴더, 제품 기술 파일 드라이버는 환경 쌍을 지정하지 않고, rpc가 OS API로 얻은 SystemRoot 하나만 있는 환경을 만든다(판정 37, Winsock 초기화용). 환경 변수 읽기·부모 환경 상속은 없다. API 실패는 띄우기 전 오류다.

시뮬레이터를 포함하여 모든 접속점은 `Termination::SafeOnEof`다. 호출자는 종료 정책을 고를 수 없다. 연결을 놓으면 stdin 끝을 전하며 프로세스를 죽이지 않는다. 강제 종료는 엔진 안전 사다리의 EndAdapter 처리 한 자리에서만 `Connection::terminate`를 부른다. 안전 전용 재시작은 RestartSafeOnly가 명시한 한 번뿐이며 같은 argv/팩/신원 대상에 `mode: safe_only`로 열어 저장한 계획을 다시 보내고 안전 지령과 가드가 허용한 확인 읽기를 한다. 시뮬레이터는 세계를 다시 만들지 않고 재시작 불가를 보고한다.

재시작 자료는 `register_restart(RestartPlan)`으로 등록한다. 초기화 값과 각 DeviceOpen은 이전에 보낸 것과 같아야 하고, 등록한 장비와 세션 설명의 접속점·장비 이름이 정확히 맞아야 한다. 앞 프로세스의 종료가 확인되지 않으면 새 프로세스를 열지 않는다. 재시작은 별도 스레드에서 같은 실행 인자로 초기화하고 safe_only로 연다. 끝점·채널·정격·그룹 또는 보고된 신원이 달라지면 거부한다. 성공은 새 원격 device id로 라우팅하고 기존 계획을 엔진이 다시 저장하게 한다. 그 뒤 일반 열기·구독·가상 진행을 거부하며 invoke는 가드를 지난 CheckedCall의 종류가 Reading이고 원인이 SafeConfirm일 때만 전송한다. 어댑터는 기존 device.invoke 바이트를 그대로 받아 기술 파일에 선언된 무인자 읽기인지, 장비·끝점·채널이 저장 계획에 있는지 확인한다. 재시작 한도는 한 회이며 실패도 회수를 쓴다.

EndpointRole::Driver에는 팩·드라이버와 호스트가 현재 다이제스트로 판정한 AdapterAdmission이 있다. ProductVerified는 검증한 제품 팩, PackEnabled는 그 다이제스트로 허용한 팩이다. ProductUnverified는 동명의 오류, NotAllowed(Detail)는 이유를 보존한 거부이며 둘 다 프로세스를 띄우기 전에 거부한다. 이는 저장된 팩 상태의 새 판정기가 아니고 CLI가 레지스트리/신뢰 저장소의 판정을 전달하는 값이다. 원래 상태와 근거는 호스트가 기록한다. 연습 세션도 같은 띄우기 검사를 통과한다. 엔진의 무장 전 거부는 둘째 울타리다.

`fixtures` 기능 뒤의 practice는 Simulator(실행 파일·입력 파일), ScriptedPeer(실행 파일·대본·일지), Memory, Tunnel(실행 파일·기술 파일)만 받는다. 접속점마다 EndpointRole도 받아 공통 허가 검사를 생략하지 않는다. TransportAddress, 벤치 주소, 주소에서 짓는 생성자는 없다. 제품 의존은 이 기능을 켜지 않으며 제품 호출자도 없다. 이는 실장비 연결을 여는 우회로가 아니다.

N4l에서 불충분한 경로 전용 표면을 보완했다(작은 계약 변경). Simulator 입력은 종류(Type/Units/Dut/Sim), 명시한 다이제스트, 경로다. 파일명에서 종류를 추측하지 않는다. Tunnel은 팩 폴더와 manifest 상대 경로도 받아 driver_std의 두 필수 옵션을 정확히 만든다. 이 연습 접속점은 DeviceOpen의 주소가 TunnelAddress가 아니면 거부한다. ScriptedPeer의 대본·일지는 testkit의 실행 파일 곁 이름과 같아야 한다. Memory는 주소와 실행 파일이 없는 빈 상대이며, 프로세스 요청을 성공으로 흉내 내지 않는다.

## 3. 큐와 받기

ENDPOINTS_MAX=16, STREAM_BUDGET=8, STREAM_CREDIT=1, RECEIVE_RESERVE=8이다. reserve ≥ budget × credit, reserve < EVENT_CAPACITY, budget ≤ FLOW_SEND_SLOTS와 엔진 접속점 상한의 일치를 컴파일 때 단언한다. 값은 코드 상수이며 설정이 없다. 장비별 kick 수는 엔진의 MAX_KICK_DEVICES_PER_CONNECTION을 넘길 수 없고 무장을 거부하여 알린다.

보내는 칸은 safe=Urgent, kick=Kick, cancel/credit=Flow, 나머지 요청=Normal이다. 재시도와 자동 재연결은 없다. 한 접속점의 호출 큐는 사다리의 긴급 제어를 일반 호출 뒤에서 기다리게 하지 않는다. 살아 있는 Flow 칸의 QueueFull은 그 접속점 멈춤으로 사다리를 타며, Closed는 실제 끝 이유를 기다려 포트 상실로 보고한다. 두 경우 모두 안전화를 건너뛰지 않는다. 전송이 거부되고 이 끝점의 Lost가 큐에 있거나 실제 종료 이유를 기다리면 LinkError::loss_endpoint()는 해당 끝점이다. 호출자는 그 오류로 실행을 끝내거나 포트 상실을 합성하지 않고 이미 등록된 Lost 하나를 받아 엔진에 넘긴다. 거절된 미결 요청은 NotWritten, 이미 쓴 요청의 답 상실은 Written(ReplyLost)이다. 다른 끝점의 확인 읽기와 정산은 계속한다. 이 표식이 없는 오류는 원래 원인을 보존한다.

접속점 작업 큐의 칸 수는 Urgent 1, Kick 8, Flow 8, Normal 16이다. 작업자는 RPC에 넣는 일만 하고 장비 응답을 기다리지 않는다. 요청·진단 받기는 접속점 사이를 차례로 돌며 배치 상한과 답 우선 규칙을 지킨다. 진행 요청은 접속점마다 RPC의 32개와 긴급 1개 이내, 호스트 효과 큐는 16×33 이내다. 코드 상수인 전달 대기 한도 10 s, 강제 종료 대기 한도 5 s를 넘기면 원인이 있는 실패다. 일반 응답 한도는 10 s이고 안전 요청은 엔진이 준 deadline_ms보다 먼저 끊지 않는다. 상한을 늘리는 설정은 없다.

받기는 아래 기존 계약을 동작 그대로 옮긴다. 변경을 뜻하는 문장만 다음 절에 명시했다.

| 기존 자리 | 이 문서의 자리와 유지하는 규칙 |
|---|---|
| hbs_cli 5절 | 기한 있는 요청/종료 대기, 코드 상수. 이 절의 reserve가 기존 0을 대신함 |
| hbs_cli 9절 | CheckedCall 하나의 장비 입구, 한번 송신, 기한 중 사건 섬기기 |
| hbs_cli 11절 | 결과/오류의 CallReply·ExchangeOutcome 대응, 원문 보존 |
| hbs_cli 21.2~21.13 | 아래의 구독 표·항목 읽기·워터마크·받는 차례·기록 후 credit |

실행 연결의 알림 중 device.event만 Normal이다. log, 모르는 알림, 어댑터 요청은 Lossy이며 unsupported 답과 버린 수의 기존 규칙을 지킨다. 적합성 연결만 tunnel.write도 Normal로 받는다. 실행 연결에서 tunnel.write를 임의로 처리하지 않는다. 요청 future의 답보다 먼저 도착한 사건을 먼저 섬기고, 한 번의 배치 뒤 답과 기한을 다시 확인한다. 무한 stderr/log가 답이나 기한을 굶기지 못한다.

구독 표는 subscription → stream/역할/읽기/남은 credit이다. 복호 → 알려진 구독 → credit → 선언한 필드/타입/출처 상한/시계 → 워터마크 순서로 검사한다. 알아듣지 못한 항목은 원문 Raw이며 0이나 성공으로 바꾸지 않는다. 메시지 수준의 모르는 멤버는 모든 항목과 LineThrough를 Raw로 만들고, 경로와 원문을 기록 줄에 전달한다(기록 계약 53). 이는 2단계의 모르는 멤버 유실 한계를 닫는 변경이다.

엔진에 사건을 넘기고 기록을 덧붙인 다음 credit을 돌려준다. 중단 중에도 이미 받은 유효한 구독의 credit을 돌려주는 기존 차례를 지킨다. 기록 쓰기 실패는 엔진의 중단 입력으로 알리며 사다리를 건너뛰지 않는다. 종료 이유는 hbs_record 5.4의 단일 목록을 사용하고 QueueFull·Closed·기한·알아듣지 못함을 섞지 않는다. 2단계 credit 초과를 관측하지 못하는 한계는 이 계약이 새 검출기로 고친다고 주장하지 않는다.

## 4. 엔진 효과와 프로토콜

| 엔진 효과 | 하는 일 |
|---|---|
| Call | CheckedCall 소비 → device.invoke, 답 → Input::Reply |
| StoreSafePlan / Safety::StorePlan | device.safe_plan, 저장 답과 판 보존 |
| Safe / Safety::Safe | device.safe, 채널별 지령 여부와 원인 보존 |
| Subscribe / Mark | device.subscribe / device.mark, 구독·장벽 답 |
| Safety::Cancel / CancelSimulator | device.cancel. 시뮬레이터도 같은 길 |
| Safety::Kick / Health | device.kick / device.health |
| Safety::EndAdapter | 사다리 한 자리에서 terminate, 결과를 안전 입력으로. 늦게 열린 재시작의 닫기(꾸러미 ENG-LATE)도 같은 효과, 같은 처리 |
| Safety::RestartSafeOnly | 위 2절의 한 번 재시작, 성공·불가·실패를 그대로 |
| Safety::Journal | CLI로 효과를 넘기고 그 저장 답을 엔진에 돌림 |
| WaitUntil / WakeAt | 호스트 시계/가상 진행, 장비 동작을 발명하지 않음 |
| Record / Capture / Finished | CLI의 기록·수명 책임. 링크가 PC 저장소를 열지 않음 |

안전 요청의 항목과 순서는 엔진이 지은 계획뿐이다. 보내는 것이 없는 역할은 사다리와 비상 길에서도 끝 상태 줄을 만들지 않는다. 장비 단위 safe 답의 채널 목록이 비어 있어도 안전 상태를 추정하지 않는다. 회차 지연은 판정 32의 공통 기준이며 링크가 뒤 장비의 delay를 다시 계산하지 않는다.

## 5. 시험과 구현 경계

b1의 호스팅 단계 표지 시험은 N4l에서 실제 거부·실행 시험으로 바뀌었다. N6c가 적합성 실행과 벡터의 실제 결과 시험을 연결했다. N4l은 s1_boot, s3_cycle, s2_flash, suite, stream_faults, pair, demo_fan, 아홉 a_<id>의 기존 프로세스 기대를 바꾸지 않고 통과한다. 새 제어·재시작 손 대화록은 fixtures/s3/link에 있다.

N4l의 추가 시험은 argv/cwd/명시 환경, 17번째 접속점의 사전 거부, 허가 사전 거부, cancel/kick/health의 한번 송신과 칸, drop 뒤 EOF, reserve, credit 거절 두 갈래, 보내는 것이 없는 역할, 사다리의 단일 종료 자리를 닫는다. 관문은 결함 장치/시뮬레이터 위에서만 증명한다. 실장비 검증은 아니다. 적합성은 `conformance.md`를 따른다.

## 6. N4e의 순차 제어 이음 (작은 계약 보완)

session::Link::cancel은 CallSerial의 device.cancel 알림 하나를 보낸다. next_or는 미결 Exchange의 원래 기한을 보존하며 장비 사건, 호출자의 제어 future, 호출자의 wake 기한을 함께 기다린다. 호출자 기한만 지난 것은 Ok(None)이고 장비 응답 기한이 지난 것과 구별한다. 기한을 다시 시작하거나 호출을 재전송하지 않는다.

Link::discard(CheckedCall)는 권한 토큰을 소비해 CallParts만 돌리며 아무 바이트도 보내지 않는다. 기록 실패 전에 엔진이 이미 발행했지만 호스트가 아직 제출하지 않은 호출에 NotSent를 돌려주는 자리다. 해체한 메타데이터로 호출 권한을 다시 만들 수 없다. invoke와 이 거부는 같은 해체 함수를 사용하고 CLI에는 토큰 해체나 원시 invoke 표면이 없다.

## 적합성 실행의 진단 수집 (계약 34)

EOF 안전화는 자식이 쓴 바이트를 [RPC의 유한 stderr 수집](hbs_rpc.md)으로 보존한다. 장비 대화록은 독립적으로 정상 수신해야 한다. 진단 버스트가 장비 메시지의 받는 큐 자리를 차지하지 않는다. 자식과 IO 작업자 회수 뒤 진단 수집의 완료와 실행 기록 상한을 확인한다. 수집 오류, 한도 초과, 장비 메시지 유실은 각각 구체적인 실패다. EOF 적합성은 마지막으로 저장한 계획의 각 항목에 대해 차례·동작·전송 결과를 어댑터 진단과 대조하고 끝 줄을 확인한다. 명령 바이트와 순서, 자식 종료, 독립 쌍둥이의 확인은 따로 검사한다. 진단과 실제 출력 중 하나라도 빠지면 실패한다.

### 적합성 상대의 Modbus TCP와 레지스터 (FX-CONF, 판정 99의 GEN-R-13, FX-FMT의 요청 1)

`hbs pack test`의 바이트 상대(`[sim]`의 메모리 상대)와 러너가 `modbus_tcp` 프레이밍과 `reg` 자리(`hbs_bench.md` 32.3.1, 32.5.1)를 읽고 쓴다. 근거는 그 절의 공개 규격(MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3, Application Protocol V1.1b3 4.1과 7)뿐이고, 상대는 드라이버의 프레임·레지스터 코드를 링크하지 않는다(`conformance.md` 3절의 독립성).

- **유닛.** 러너는 `modbus_rtu`와 `modbus_tcp` 장비를 모두 `device.open.unit = "1"`로 연다. 메모리 시험이 명시한 대표값이며 장비 기본값이 아니다. IP 주소로 부르는 서버에 흔한 255를 가정하지 않으므로, 열기의 unit을 쓰지 않고 다른 값을 박은 드라이버는 상대의 유닛 검사에서 실패한다.
- **요청의 대조.** 상대는 받은 프레임의 MBAP 머리에서 프로토콜 번호 0, 길이(유닛과 PDU의 바이트 수), 유닛 1, PDU 1~253바이트를 본다. 트랜잭션 번호는 이 열기 뒤 상대가 받은 마지막 번호의 다음이어야 한다(첫 요청 1, 하나씩, 0xFFFF 다음 0). 어긋나면 그 원인을 이름 붙인 실패다: `peer: Modbus TCP request transaction <받은 번호> is not <기대 번호>, the next number since the open` / `상대: Modbus TCP 요청의 트랜잭션 <받은 번호>은 열기 뒤의 다음 번호 <기대 번호>가 아니다`, 프로토콜, 길이, 유닛, 짧은 머리, PDU 길이. 상대의 거부 글은 모두 고른 언어 하나다(아래 「FR 수정 FX-CLI」의 글의 언어, 뒤에 바뀜: FU-ENG, main `6ca81d7`). 러너가 장비를 다시 열면(`device.open`) 번호는 1부터 다시 세고 선언 상태는 남는다(새 연결, 같은 장비).
- **답.** 상대의 답은 요청의 트랜잭션 번호와 유닛을 그대로 머리에 싣는다. 체크섬은 없다.
- **기대 바이트.** 러너가 짓는 요청 바이트도 같은 번호 규칙이다: 열기의 신원·정상 열기 질의는 1, 2, 명시 안전화와 EOF 안전화의 요청은 그 직전에 상대가 받은 마지막 번호의 다음부터, EOF 뒤 모델 관찰의 질의는 상대의 다음 번호(그 답도 같은 번호)다. 줄 프레이밍의 프레임은 번호를 갖지 않으며, 번호를 잘못 준 프레임은 짓지 않고 실패한다.
- **`reg`의 철자.** 상대는 자기 레지스터 철자로 바이트를 짓는다: 정수를 높은 바이트부터 자르고 16비트 워드의 차례와 각 워드의 바이트 차례에 놓는다. 양은 배율 단위로 정확히 바꾼 값을 배율로 나눈 정수 count이며, 정수배가 아니거나 형의 범위 밖이면 짓지 않고 실패한다. 요청의 `reg` 캡처는 `2 × 폭`의 16진 숫자이며 text 상태에는 받은 토큰 그대로 담긴다(단위·count 변환 없음). 정수 레지스터의 캡처는 int 상태에 그 정수로 담긴다(`s`형은 2의 보수). sim reply는 text 상태를 토큰 그대로(폭이 다르면 실패), 정수 레지스터는 int 상태를 그 count로 쓴다. 배율 있는 레지스터를 int 상태에서 쓰지 않는다(`hbs_plan` 19.3.1이 먼저 거부한다).
- **잘못된 답의 사례.** 공통 declarations의 오류 사례(잘못된 답, 취소, 답 없음, `conformance.md` 5절)에 `modbus_tcp`는 둘을 더한다. 둘 다 막힌 읽기의 붙잡은 답에서만 짓는다.
  - 다른 트랜잭션의 답(붙잡은 답의 번호 + 1): `outcome_unknown`과 원문이고 재송신이 없어야 한다. 그 뒤 정상 교환은 장비에 쓰기 전에 오류여야 한다(응답 대응 상실).
  - 예외 답(요청의 기능 코드 + 0x80, 예외 코드 4): 결과가 `rejected`(장비의 거부)여야 하고, 다음 읽기가 자기 답을 읽어 독립 쌍둥이와 같아야 한다(응답 대응 유지).
  - 잘못된 답은 기존처럼 바이너리 프레임의 마지막 바이트를 뺀 답이다. MBAP 길이가 남은 바이트를 기다리게 하므로 기술 파일의 reply_timeout 뒤 `outcome_unknown`과 원문이다.
  - 두 사례가 규칙대로 끝나면 단계 노트를 고른 언어 하나로 남긴다: `Modbus TCP answer to another transaction: outcome_unknown with its raw bytes; the next exchange was refused before its write` / `Modbus TCP 다른 트랜잭션의 답: 원문과 함께 outcome_unknown이고 다음 교환은 쓰기 전에 거부됐다`, `Modbus TCP exception reply: the device's refusal (outcome rejected); the next exchange read its own answer` / `Modbus TCP 예외 답: 장비의 거부(outcome rejected)이고 다음 교환은 자기 답을 읽었다`. 어기는 드라이버의 실패 글은 `an exchange after the answer to another transaction was not refused before its write` / `다른 트랜잭션의 답 뒤의 교환이 쓰기 전에 거부되지 않았다`, `a Modbus TCP exception reply is not the device's refusal (outcome rejected)` / `Modbus TCP 예외 답이 장비의 거부(outcome rejected)가 아니다`, `the exchange after a Modbus TCP exception reply did not read its own answer` / `Modbus TCP 예외 답 뒤의 교환이 자기 답을 읽지 못했다`다.
- **실패 글.** 장비의 거부(`rejected` 결과)는 `the device refused the call (outcome rejected): <답 원문>` / `장비가 호출을 거부했다(outcome rejected): <답 원문>`으로 따로 이름 붙인다. 그 밖의 실패 글은 그대로다. 뒤에 바뀜(FU-ENG, main `6ca81d7`): 실패 글은 모두 고른 언어 하나이고 원문은 그대로다.
- **손 기준과 시험.** `fixtures/s9/conformance/peer.cases`(이 상대의 요청·답·거부와 잘못된 답, 유닛 1), FX-FMT의 `fixtures/s9/register/values.cases`·`integers.cases`·`mbap.cases`(상대의 레지스터 철자와 러너의 기대 바이트가 드라이버가 따르는 손 바이트와 같다). 시험: `conformance::peer_tests::modbus`, `conformance::runner::tests::wrong_answers_are_made_from_the_held_reply_alone`, 실제 제품 드라이버·시뮬레이터와의 `hbs_cli` `fx_conf`(`hbs_cli.md` 22.6.1). 두 잘못된 답의 판정은 손으로 쓴 재생 드라이버 대화록 `fixtures/s9/conformance/tcp-*.transcript`에 대고 본다. 규칙을 지키는 드라이버가 둘, 어기는 드라이버가 셋이다(다른 트랜잭션의 답 뒤에도 대응을 지킴, 예외를 `outcome_unknown`으로 냄, 예외 뒤 대응을 잃음). 시험은 `conformance::runner::tests::the_answer_to_another_transaction_must_lose_the_association`과 `an_exception_reply_must_be_the_devices_refusal_and_keep_the_association`이다. 대화록의 요청 줄은 문서이고 일지와 견주지 않는다. 시험은 상대가 드라이버에 넣은 바이트를 직접 본다.
- **한계.** 통과는 자기 시뮬레이션과의 일치일 뿐 실장비 검증이 아니다. 실제 Modbus TCP 장비·게이트웨이는 미검증이다. 바깥 네트워크와 장비는 열지 않는다.

## 벤치 장비의 여러 끝점

열기 답의 각 끝점은 식별자, 선언에 맞는 타입, 채널, 능력 그룹, 정격을 각각 보존한다. 배선에서 쓰는 끝점이 빠졌거나 식별자가 겹치면 연결을 거부한다. 저장할 안전 계획은 각 항목의 끝점과 채널을 그대로 전달한다. 안전 응답의 등록 여부와 중복을 그 쌍으로 확인하며, 보고되지 않은 항목은 확인되지 않은 채로 남는다. 뒤에 넓힘(계약 변경 P3-C2A, ADR 0075): 저장한 계획이 한 쌍에 동작 항목을 둘 이상 지니면 그 쌍을 항목 수만큼 든 응답을 받는다(`hbs_cli.md`의 「P3-C2A」). 복구에서도 배선마다 같은 끝점의 채널·정격·그룹과 원래 신원을 검사한다.

## 5단계 계약 39 · 코드 명령

활성 명령 하나에 대한 팩 연결이 host.invoke·host.wait·host.record 요청을 상단에 전달한다. 결과가 오거나 연결이 끝나면 해당 ID의 콜백 수명을 닫는다. 링크는 팩이 보내는 장비 핸들을 받지 않으며 장비에는 기존 CheckedCall만 보낸다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

console의 언어를 고르는 hbs_link::text::{select, language}는 CLI와 링크 진단이 공유하는 프로세스별 선택이다. 선택 전 영어이고, 같은 값은 다시 선택할 수 있다. Why::reason_in(sim_reply, language)은 기한과 원문이 있는 연결 이유를 선택한 언어로 표시한다. 기존 reason과 detail은 기록용 표현을 유지한다.

## FR 수정 FX-CLI (판정 96)

- **글의 언어(FR-FNB-15, 판단 D-17).** `Why::reason`은 호스트가 고른 콘솔 언어(`text::select`)를 쓴다(이전에는 한국어 고정). `conformance::level_text`도 그 언어이고 `level_text_in(level, lang)`이 고른 언어의 짝을 준다. 적합성 노트는 고른 언어 하나이고 값은 Debug 꼴이 아닌 전송 글이다. 뒤에 바뀜(FU-ENG, main `6ca81d7`): 적합성의 실패 글, 바이트 상대의 거부 글, 실행 준비·판정·벡터 자료의 거부 글(`LinkError`의 `detail`, 종류 `InvalidVector`)도 같은 고른 언어 하나다(`conformance.md` 2절). 짓는 길은 노트와 같다: `conformance` 모듈의 `human!`이 `hbs_schema::human_format!`에 `text::language()`를 준다. 원인의 종류와 전송 낱말, 받은 원문은 그대로다.
- **적합성 연결의 칸(FR-FNB-20).** 적합성 연결은 제품 링크의 `lane(method)`로 쓴다: `device.cancel`과 credit은 flow 칸이다. 시험: `lanes::each_host_method_goes_on_the_lane_of_its_class`.
- **시뮬레이터의 stderr(FR-VER-4).** 링크는 시뮬레이터가 stderr에 쓴 마지막 1024바이트(`STDERR_TAIL_BYTES`)를 받은 그대로 지니고 `Ended::stderr`로 준다. 호스트가 시작 실패의 결함 `detail.text`에 싣는다(`hbs_cli.md`). stderr를 받은 그대로 오류 흐름에 쓰는 것은 그대로다.
- 장비 열기 답의 끝점 불일치 글은 영어다(`endpoints of device <d>: opened [..], wired [..]`).

## 꾸러미 FU3-ENG: 코드 명령 연결의 고장과 다른 크레이트의 글

- **`command::Fault`(E3).** 코드 명령 연결(`PackProcess`)의 고장은 `Fault { detail, words }`다. `detail`은 실행 호스트가 엔진에 주고 기록이 지니는 글(`CallReply`의 `detail`)로, 앞의 `String`과 바이트가 같다(그 안의 `Debug` 꼴도 그대로). `words`는 같은 고장을 사람이 읽는 두 언어 글이고 `hbs pack test`가 콘솔 언어의 것을 쓴다. `Fault::said(words)`는 영어 글이 `detail`인 것, `Fault::kept(detail, words)`는 `detail`을 앞대로 지니는 것이다. `Fault::unencodable(&WireError)`는 코덱이 부호화를 거절한 값의 고장이다(`detail`은 그 `Debug`, `words`는 `WireError::message_in`). 명령 연결과 `hbs_cli`의 실행 호스트(`packs/command/values.rs`)가 이 하나를 쓴다(꾸러미 BB3-FIX-FN: 앞에는 두 크레이트에 같은 몸의 함수가 따로 있었다). `PackProcess::open`, `start`, `answer`, `answer_memory`, `finish_test`의 오류, `ProcessEvent::Detail`과 `ProcessEvent::Closed`, `CompletionError::Lost`가 `Fault`다. `CompletionError::words`는 결과 없이 끝난 호출의 글이다(명령의 오류 답과 읽지 못한 답은 받은 줄 그대로). `MemoryCallbacks`는 까닭을 두 언어(`LocalizedText`)로 준다. 콜백 거부의 철자(`undeclared_role`, `invalid_value` 같은 것, `bind_callback`)는 그대로다.
- **`words`(E4).** 다른 크레이트의 값을 사람이 읽는 글로 짓는 곳이다: `value_fault_in`(`ValueFault`: 받은 원문, 모르는 단위의 기호), `decimal_fault_in`(`DecimalError`: 수가 아니게 되는 바이트 자리 들), `quantity_fault_in`(`QuantityError`: 두 차원의 낱말, 수의 오류, 두 온도 단위). 차원의 낱말은 제품 낱말, 팩 차원의 이름, 낱말 없는 제품 차원 둘의 `data`, `data rate`이고, 이 크레이트가 모르는 차원은 제품 표에서 그것을 재는 단위들로 `the dimension of <기호>, …` / `<기호>, …의 차원`, 단위도 없으면 `a dimension without a word or a unit` / `낱말도 단위도 없는 차원`이다(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F15: 앞에는 모두 한 글 `dimension without a word`라 어느 차원인지 보이지 않았다. 시험 `words::tests::a_dimension_without_a_word_is_named_by_its_units`). 원문의 사실은 남는다(FU3-ENG F5): 앞의 `Debug` 꼴에 있던 차원과 수의 오류를 뺀 글이었다. `hbs_rpc` 값(오류, 끝 사유, 응답 없음, 프로세스의 끝, 버린 수)의 글은 여기서 짓지 않고 `hbs_rpc`의 `said`가 짓는다(F4, `hbs_rpc.md`의 「사람이 읽는 글」): 앞에는 여기의 `rpc_error`, `end_reason_in` 들이 `hbs_engine_client`와 같은 글을 따로 지었다. 적합성의 실패 글(`conformance` 모듈)과 명령 연결의 `words`가 이것과 `hbs_rpc`의 `said`, `WireError::message_in`, `QuantityParseError::message_in`을 쓴다. 다른 크레이트 값의 `Debug` 꼴은 적합성 실패 글에 들지 않는다(`conformance.md` 2절의 「FU3-ENG」). 장비와 운영체제의 원문은 원문 그대로다.
- **남은 것.** 적합성 밖의 `Debug` 꼴(`host.rs`, `restart.rs`, `session.rs`의 연결 고장 `detail`)은 기록이나 벤치 오류의 바이트라 이 꾸러미에서 바꾸지 않았다.

## 꾸러미 ENG-LATE: 늦은 재시작 결과와 호스트의 끝 (판정 J128)

- **링크는 늦음을 모른다.** 재시작과 종료의 결과는 언제 오든 지금처럼 그대로 엔진 입력이 된다(`Restarted`, `AdapterEnded`). 늦음(사다리의 기한 뒤)은 엔진이 그 답의 시각으로 정한다(`hbs_engine.md` 17.9.1절). 늦게 성공한 재시작의 끝점은 다른 재시작처럼 새 연결로 라우팅되고, 엔진은 그 끝점에 `EndAdapter`만 보낸다. 링크는 그것을 사다리의 종료와 같이 처리한다(`terminate`, 결과는 `AdapterEnded`). 안전 전용 끝점의 일반 호출 거부(2절)는 그대로다.
- **재시작의 한도(`restart::bound`).** 한 시도는 띄우기, 그리고 `initialize`와 장비마다의 `device.open`의 전달과 답이다. 기다림마다 10 s(`restart.rs`의 `REPLY_LIMIT`, 작업자의 전달 한도와 같다). 그래서 장비 n개의 시도는 많아야 (1 + 2 × (1 + n)) × 10 s 안에 결과를 낸다. 엔진이 늦은 답을 기한 없이 기다려도 되는 까닭이다.
- **`finish`는 진행 중인 재시작을 기다린다.** 재시작이 스레드에서 도는 끝점(앞 어댑터는 끝났고 새 연결은 아직 없다)을 앞에는 건너뛰었다. 그러면 그 시도가 연 어댑터가 호스트와 그 잠금보다 오래 살 수 있었다. 이제 `finish`는 먼저 살아 있는 모든 어댑터에 EOF를 주고 거둔다(앞과 같다). 그다음에 진행 중인 재시작의 결과를 위 한도 안에서 기다리고, 시도가 연 어댑터를 같은 방법으로 끝낸다(stdin 닫기와 거두기, 목록에 그 끝점과 종료). 그래서 재시작을 기다리는 일이 다른 어댑터의 EOF 안전화를 늦추지 않는다(수정 회차 1, 판정 J150의 F1). 시도의 진단 바이트는 받은 그대로 `err`에 쓴다(쓰기 실패는 연결의 다른 진단처럼 알리지 않는다). 실패한 시도는 프로세스를 쥐지 않으므로 목록에 없다. 한도를 넘으면 그 끝점은 `StillRunning`이고(그 시도가 끝나지 않았다는 뜻이다. 시도가 띄운 프로세스가 있는지는 모른다), 호스트(`hbs_cli`의 `DriverHost::finish`)는 잠금을 풀지 않는다.
- **끝난 끝점의 거부(수정 회차 1).** 종료가 확인된 끝점(`AdapterEnded` done)은 연결 상실을 알리지 않는다(`poll_endpoint`). 그래서 그 끝점에 보낸 요청의 거부는 연결 상실을 이름 붙이지 않는다(`LinkError::loss_endpoint()`가 `None`). 전에는 늦게 닫힌 끝점(연결 값이 남아 있다)의 거부가 그 끝점을 이름 붙여, 호출자(`hbs_cli`의 고리)가 오지 않을 `Lost`를 기다렸다. 엔진은 끝난 접속점에 보내지 않으므로(`hbs_engine.md` 17.9.1절) 제품 길에서는 이 거부가 나지 않는다. 이것은 그 약속을 링크에서도 지키는 것이다.
- **시험(`src/host.rs`의 단위 시험).** `finish_ends_every_live_adapter_before_it_waits_for_a_restart`(재생 상대 하나와 시험이 쥔 재시작 하나. 재시작이 끝점 목록의 앞에 있고, 그 결과는 살아 있는 어댑터가 끝난 뒤에야 온다. 잡는 변이: 재시작을 먼저 기다리는 `finish`(그 시도가 한도를 넘겨 `StillRunning`)), `finish_lists_a_restart_still_running_past_its_bound_and_nothing_for_one_without_a_process`(한도를 넘은 시도는 `StillRunning`, 실패한 시도는 진단만, 결과 없이 끝난 스레드는 아무것도 없음. 잡는 변이: 도는 시도를 목록에서 빼서 잠금을 풂, 실패한 시도를 목록에 넣음, 진단을 버림).
- **시험(`hbs_cli`의 `tests/link/restart.rs`, 재생 상대를 드라이버로).** `finish_waits_for_a_restart_in_flight_and_ends_the_adapter_it_opened`(재시작을 내자마자 `finish`: 그 끝점이 목록에 종료와 함께 있고, 그 프로세스는 재시작의 두 요청만 받았고, 진단이 쓰였다. 잡는 변이: 재시작 중인 끝점을 건너뛰는 `finish`), `an_adapter_a_restart_opened_ends_on_end_adapter_unused`(재시작이 연 어댑터가 `EndAdapter`로 끝나 종료가 확인되고, 그 전에 보낸 것은 재시작의 요청뿐이며, 그 뒤 살아 있는 손잡이가 없고, 그 뒤의 요청은 연결 상실을 이름 붙이지 않고 거부된다. 잡는 변이: 재시작한 끝점이 종료를 거부함, 그 전에 무엇을 보냄, 끝난 끝점의 거부가 연결 상실을 이름 붙임).

## 꾸러미 FU3-CONF: 혼자 도는 러너의 프로세스 시험 (판정 J78, J82)

- 재생 드라이버와 재생 쌍둥이로 러너를 돌리는 프로세스 시험(`tests/conformance_process`, 시험 이름 `conformance::runner::tests::…`의 일곱)은 `hbs_testkit::supervise_alone`(`hbs_testkit.md` 18절)으로 감독한다. 작업자는 이 크레이트의 단위 시험 실행 파일에서 다른 감독된 시험이 돌지 않는 동안 돈다.
- 까닭: 러너는 띄우기와 재생 상대의 답마다 제품의 `LIMIT`(5 s, `conformance/connection.rs`)까지 기다린다. 기한은 제품의 것이라 그대로 두고(판정 J78), 같은 실행 파일의 다른 프로세스 시험이 주는 부하가 그 기한을 넘기지 않게 한다.
- 기다리는 사건: 지금 도는 감독된 시험이 모두 차례를 돌려줌. 그 뒤 작업자 안의 사건(재생 상대의 답, 일지, 끝)은 앞과 같다. 제품 드라이버로 돌리는 `hbs pack test`의 시험은 `hbs_cli.md`의 「꾸러미 FU3-CONF」다.
- **시험.** `words::tests`의 `a_value_fault_keeps_what_was_received`와 `a_quantity_fault_keeps_its_dimensions_and_its_number`(손으로 쓴 글), `command::process::tests::each_fault_keeps_the_detail_of_base_and_says_it_in_words`(연결의 고장마다 `detail`이 base의 식이 짓던 바이트이고 `words`가 두 언어인 것: `transport`의 `to_string()`, 응답 없음·끝 사유·사건의 `Debug` 꼴, 받은 줄, 정해진 글. F6), `hbs_cli`의 `src/packs/command/values.rs`, `src/packs/command_test.rs`, `tests/pack_commands/external.rs`(`hbs_cli.md`의 「꾸러미 FU3-ENG」).

## 적합성 상대의 RSP 가상 타깃 (계약 변경 REV-DBG-C, ADR 0068)

이 절은 계약이고 꾸러미 REV-DBG-N이 구현했다(별도 검토). 구현이 정한 것은 절 끝의 「REV-DBG-N」이다. 상대가 무엇에 어떻게 답하는지(받는 패킷의 닫힌 목록, 상태, 정지 답, 거부의 낱말과 글, 노트, 상한, 쌍둥이와의 견줌, 필수 집합)는 [conformance.md](conformance.md)의 「RSP 가상 타깃 상대」, 선언의 꼴은 [hbs_bench.md](hbs_bench.md) 36절이다. 이 절은 이 크레이트의 표면과 러너의 몫이다.

- **요청.** `ConformanceRequest`의 상대 선언은 지금 `descriptor: Descriptor` 하나다. REV-DBG-N이 이것을 둘 가운데 하나인 값으로 바꾼다: 기술 파일 상대(`Descriptor`, 지금 그대로)와 RSP 가상 타깃(`hbs_bench::descriptor::rsp::RspPeer`). 둘을 함께 지니는 꼴은 없다. 이름과 꼴은 REV-DBG-N이 정하고 이 문서에 적는다. `preparation::validate`는 RSP 상대에서 `debugger@1` 하나인 타입 사례와 `[order]`가 덮는 동작을 다시 본다(호스트의 binding 검사와 같은 규칙, 실행 전 거부는 `InvalidVector`가 아니라 실행 준비의 거부 글이다).
- **상대.** RSP 가상 타깃은 기존 바이트 상대(`conformance/peer.rs`)와 같은 자리에 선다: 러너가 드라이버의 `tunnel.write` 바이트를 넣고 답 바이트를 받아 `tunnel.read`로 돌려준다. 패킷이 여러 쓰기에 나뉘어 와도 모으고, 쓰기 하나에 패킷과 확인 응답이 여럿 와도 받은 차례로 처리한다. 프레임, 합계, 탈출, 확인 응답은 상대 자신의 계산이고 `hbs_driver_gdb`(제품 바이너리 크레이트)에 의존하지 않는다. 의존 간선은 늘지 않는다(`hbs_bench`는 이미 의존한다).
- **붙잡기와 잘못된 답.** 막힌 교환과 오류 사례는 지금처럼 상대의 답 하나(`+`와 답 패킷)를 붙잡는다. `malformed`는 그 마지막 바이트를 뺀 것, `bad_checksum`은 답 패킷의 합계 끝 숫자를 바꾼 것이고 모두 붙잡은 답에서만 짓는다(FX-CONF의 원칙). `no_stop_reply`는 그 호출 동안 상대가 정지 답 패킷을 보내지 않게 하는 상대의 상태다(확인 응답 `+`는 보낸다). 사례 뒤에는 지금처럼 장비를 닫았다 다시 열고, 상대는 새 연결의 규칙(`conformance.md`)으로 돌아간다.
- **모델 관찰.** EOF 뒤와 명시 안전화 뒤 러너는 바이트 없이 가상 타깃의 실행 상태(`halted`, `running`, `detached`)를 묻는다. 일지에 넣지 않는다(지금의 `inspect_peer`와 같은 자리). 바이트 기대는 상대가 RSP 규칙으로 짓는다(`halt` 위치에서 도는 타깃은 0x03, `disconnect` 위치에서 멈춘 타깃은 `$D#44`).
- **선택 출처.** `[given]`의 값에서 온 열기 입력과 호출 인자의 출처 철자는 `pack conformance input`이고 노트의 글은 `팩이 선언한 적합성 입력`이다(`declarations.rs`의 출처 목록에 더한다).
- **러너의 차례.** RSP 상대에서 `declarations`는 `[order].declarations`, 안전 벡터의 준비는 `[order].prime.<위치>`, 막힌 호출은 타입이 `timing = "blocks"`로 선언한 첫 제공 동작이다. 기술 파일 상대의 차례는 바뀌지 않는다.
- **시험(초안, REV-DBG-N).** `conformance::peer_tests`에 RSP 모듈: `fixtures/s14/debugger/rsp-peer.cases`를 줄마다 그대로(교환, 노트, 거부의 낱말, 모델 관찰). `conformance::runner::tests`: 재생 드라이버 대화록 `fixtures/s14/debugger/rsp-*.transcript`의 틀린 넷(`rsp-wrong-checksum`, `rsp-no-stop-reply`, `rsp-eof-no-halt`, `rsp-truncated-resend`)이 각자의 글로 실패하고 지키는 둘(`rsp-no-stop-reply-kept`, `rsp-truncated-kept`)이 노트와 함께 통과하는지. 대화록의 요청 줄은 문서이고 일지와 견주지 않는다(FX-CONF와 같다). 시험은 상대가 드라이버에 넣은 바이트와 드라이버의 답을 본다. 감독은 「꾸러미 FU3-CONF」의 `supervise_alone`이다.
- **한계.** L-CONF-RSP-PEER, L-CONF-RSP-RESET, L-CONF-RSP-RUN(`conformance.md`). 통과는 자기 시뮬레이션과의 일치일 뿐 실장비 검증이 아니다. 루프백 TCP와 실제 GDB 서버는 열지 않는다.
- **REV-DBG-N.** 구현이 정한 것이다.
  - 요청: `ConformanceRequest.peer: TestPeer`이고 `TestPeer`는 `Descriptor(Descriptor)`와 `Rsp(RspTarget)` 둘이다. `RspTarget { peer: RspPeer, settings: Vec<(Name, Value)>, target: Vec<(Name, Value)>, inputs: Vec<GivenArgument>, blocking: Option<Name> }`이고 `GivenArgument { member, parameter, value }`다. 값은 호스트가 `hbs_plan::validate_rsp_peer`로 읽은 `[given]`이다. `blocking`은 타입이 `timing = "blocks"`로 선언한 첫 제공 동작이다.
  - 모듈: 가상 타깃은 `conformance/peer_rsp.rs`의 `VirtualTarget`이다. `conformance/connection.rs`의 `BytePeer`가 기술 파일 상대(`Peer`)와 가상 타깃 가운데 하나를 터널 뒤에 둔다. 러너의 RSP 몫은 `conformance/runner/rsp.rs`다.
  - 열기 값과 호출 인자: 벡터에 쓴 값, `[given]`의 값, 선택 규칙의 차례다. `[given]` 값의 출처 철자는 `pack conformance input`이다. 경로 값은 쓴 꼴 `'…'`로 보낸다.
  - 붙잡은 답(바이트 장벽까지, EOF 뒤)은 드라이버에 닿지 않았으므로 상대가 그 `+`를 기다리지 않는다(`VirtualTarget::kept`).
  - 오류 사례: `malformed`, `cancel`, `no_reply`, `bad_checksum`, 그다음 `no_stop_reply`다. 러너는 답과 새 쓰기 가운데 먼저 오는 것을 기다리므로(`Child::until_answer_or_write`) 다시 쓴 요청은 곧바로 실패한다. 원문 검사는 앞의 `+`를 뺀 답 패킷이다.
  - 도는 타깃의 막힌 호출: 가상 타깃이 콘솔 출력 패킷 하나(`VirtualTarget::console`)를 보내고 러너가 드라이버의 `+`를 기다린 뒤 EOF를 보낸다. 어댑터는 EOF를 아직 줄에 있는 요청보다 먼저 다루기 때문이다.
  - 명시 안전화 뒤에는 안전 동작의 `confirmed_by` 읽기만 확인하고, EOF 뒤에는 `state`의 모델 관찰만 한다. 쌍둥이 항목이 없는 동작은 노트 `형식만 본다: <동작>에는 독립 쌍둥이 항목이 없다. …`다.
  - 실행 준비의 RSP 거부는 `LinkErrorKind::NotAllowed`다.
  - 글과 그 밖의 결정은 [conformance.md](conformance.md)의 「구현에서 정한 것」이다.
  - 시험: `conformance::peer_rsp::tests`(`tests/conformance_rsp/mod.rs`, 여섯, 손으로 적은 가상 타깃으로 `rsp-peer.cases`와 `rsp-safety.cases`), `conformance::runner::tests::rsp`(`tests/conformance_process/rsp.rs`, 일곱, 재생 드라이버 대화록 열과 재생 쌍둥이 둘 `fixtures/s14/debugger/rsp-twin.transcript`, `rsp-twin-wrong-state.transcript`. 수정 회차 1이 셋을 더했다: 합계가 틀린 답의 확인 응답과 값 받아들임, 막힌 호출이 콘솔 출력에 확인 응답이 아닌 것을 씀, 모델 관찰에서 쌍둥이와 어긋남). `peer_rsp::tests`에는 `}` 뒤 날것의 `#`(검토 F5)이 더해져 일곱이다.

## P3-C2 · 묶음 E의 호스팅, 팩 프로세스의 시작 (계약 변경 P3-C2, ADR 0061 결정 6·13, ADR 0062 결정 5)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 링크 몫이다. 몸은 [hbs_wire.md](hbs_wire.md)의 「P3-C2」, 엔진의 규칙은 [hbs_engine.md](hbs_engine.md)의 「P3-C2」, 호스트가 실행을 짜는 일은 [hbs_cli.md](hbs_cli.md)의 「P3-C2」다. 구현은 꾸러미 P3-N4이고 별도 검토를 받는다(안전).

- **세션의 호출은 `CheckedCall`이다.** `EndpointHost`의 장비 호출 입구는 가드가 만든 `CheckedCall` 하나 그대로이고, 그 호출의 종류(`CallKind`의 세션 갈래, P3-N2)에 따라 `device.session_start`, `update`, `read`, `stop`을 쓴다. 날 묶음 E의 몸을 받는 입구는 두지 않는다(1절의 `compile_fail`과 같은 뜻). 안전 계획의 세션 항목은 지금의 `StoreSafePlan` 길로 간다.
- **받기(3절에 더함).** `device.session_event`는 Normal로 받는 손실 없는 알림이고 받은 차례대로 엔진의 입력이 된다. 연결에 맞지 않는 사건(모르는 장치, 그 연결이 시작하지 않은 `session_id`, 빈 `seq`)은 알아듣지 못함이고 그 원문을 기록에 남긴다(그 세션은 엔진이 `unknown`으로 둔다). 뒤에 고침(계약 변경 P3-C2A): 아래 「P3-C2A」의 SE1~SE5.
- **근거와 아티팩트의 대조.** 집계 읽기의 답에 `basis`가 없거나 구간이 뒤집혔으면, 선언 밖의 아티팩트 이름을 보고했으면, 세션의 시작·갱신·읽기 답이 `artifacts`를 지녔으면 그 답은 알아듣지 못함이다(`hbs_wire.md`의 「P3-C2」의 받는 쪽 규칙). 아티팩트의 잼은 호스트가 호출이 끝난 뒤 한다(`hbs_run_store.md`의 「P3-C2」): 링크는 답을 받은 순간을 그 호출의 끝으로 적고(잼에 든 시간을 호출의 구간에 넣지 않는다) 잰 결과를 답과 함께 엔진에 준다.
- **비밀.** 벤치 연결에는 `secret` 인자의 값을 싣고, 시뮬레이터 연결에는 표지를 싣는다(`session::ArgSlot`). 링크가 남기는 어댑터의 `log`와 stderr 줄(`LOG_LINES_MAX`)은 줄마다 쓰기 전에 가린다(`hbs_wire::secret::redact`). 줄을 자르거나 수를 줄이는 것은 가린 뒤다(수정 회차 1, 판정 J206의 결정 12).
- **코드 명령 팩의 프로세스(J199, 5단계 계약 39 절을 고친다).** 호스트는 실행의 계획이 부르는 코드 명령 팩마다 프로세스 하나를 실행을 시작할 때 띄우고 `initialize`를 마친다(`PackProcess`). 그 시작과 인사의 기한은 `PACK_START_DEADLINE_MS`(30,000 ms, 코드 상수)이고 띄운 순간부터 알아들은 `initialize` 답까지다. 명령 호출의 기한(`CALL_DEADLINE_MS`, 5,000 ms)은 `command.run`을 보낸 순간부터 센다: 프로세스의 시작이 그 안에 들지 않는다. 시작하지 못한 팩(띄우기 실패, 기한, 인사 실패)의 명령은 그 실행에서 「쓸 수 없음(이유)」이고 다시 띄우지 않는다. 프로세스는 실행의 끝(안전 순서 포함)에 닫는다. 팩마다 활성 명령이 하나인 규칙(`hbs_wire.md` 32절)은 그대로다.
  - **수의 근거.** 꾸러미 LOAD-10이 부하 아래(Idle, 부하 8)에서 잰 팩 프로세스의 시작은 가장 길게 5.3 s였다(`hbs_cli.md`의 「꾸러미 LOAD-10」). 30 s는 그 다섯 배 남짓이고, 실행마다 한 번이라 실행의 시간 판정에 들지 않는다. 그 밖의 측정 근거는 없다(ADR 0061에 적음).
- **시뮬레이션(꾸러미 P3-SES).** 시뮬레이션 연결(`session::Link`)은 묶음 E를 보내고 받는다: 세션의 답은 `reply::session`, 안전의 답은 저장한 계획에 대어 `reply::safe_planned`(SR2~SR4), 세션 사건은 `intake::Sessions`(SE1~SE5, `Intake::Budgeted`)가 읽는다. 아래 「지금」은 벤치 연결(`EndpointHost`)의 것이고, 세션의 호출도 그 연결에서는 오류다. 벤치 연결에 온 세션 사건은 SE4대로 그 연결을 잃게 한다.
- **지금(P3-N3W).** 링크는 세션을 돌리지 않고, 코덱이 새로 읽는 멤버를 모르는 멤버였을 때와 같이 받는다. `sessions`가 든 `device.safe`의 답(`reply::safe_done`, `reply::session_safe`)과 `artifacts`가 든 `device.invoke`의 답(`reply::invoked`)은 통째로 알아듣지 못함이고 원문이 남는다. 집계의 `basis`는 꾸러미 P3-AGG가 위 규칙대로 받는다: 호스트가 `ReadingDeclaration::aggregate`로 그 읽기가 집계임을 알리고, 근거가 있는 답은 `CallReply::Aggregate`다. 이 판이 모르는 시계의 근거와 `done`이 아닌 답의 근거도 알아듣지 못함이다. 집계의 답은 값이 없는 선언 필드를 빼도 된다. 적합성도 그런 답(`basis`가 든 답 포함)을 실패로 본다. `artifacts`가 든 `command.run`의 답은 알아듣지 못함이고, 표지 인자가 든 콜백은 `invalid_body`로 거절한다. 세션 항목이 든 계획(`ControlRequest::SafePlan`)은 보내지 않는다(`LinkErrorKind::Protocol`): 그 계획을 실행한 `device.safe`의 답을 이 링크가 읽지 못한다. `device.session_event`의 받는 분류는 꾸러미 P3-SES부터 `Budgeted`이고 `Received::SessionEvent`다(아래 「P3-C2A」의 SE1). 시험: `tests/bundle_e`, `command.rs`·`command/process.rs`·`conformance/observations.rs`의 단위 시험.
- **시험(P3-N4).** 재생 상대로: 세션의 시작이 저장 계획의 답 뒤에만 나감(엔진 효과의 차례), 세션 사건의 받기와 빈 `seq`의 알아듣지 못함, 근거·아티팩트 대조의 알아듣지 못함, 비밀의 값이 시뮬레이터 연결과 일지에 없음, 팩 프로세스가 첫 명령 전에 시작하고 그 시작이 호출 기한에 들지 않음(시작이 느린 상대로), 시작하지 못한 팩의 명령이 「쓸 수 없음」. 이 꾸러미(P3-C2)의 시험은 `tests/surface`의 `a_pack_process_starts_under_its_own_bound`(상수의 값과 그것이 호출 기한보다 큼)다.

## 계약 변경 UXR-C4 · 앱의 적합성 시험은 같은 러너다 (ADR 0072의 결정 4)

팩 관리자의 [적합성 시험](`pack.manage`의 작업 `test`, `hbs_wire.md`의 「UXR-C4」)은 엔진 호스트(`hbs_cli`)가 명령줄 `hbs pack test`와 같은 함수로 돌린다. 이 크레이트의 표면은 아래 「꾸러미 UXR-W3O」만큼 넓어졌다.

- **같은 길.** 적합성 세션(`ConformanceSession::open`, `run`), 제품 벡터, 독립 바이트 상대와 타입 쌍둥이, 판정(`judge`)이 명령줄의 것 그대로다. 앱을 위한 다른 러너, 줄인 벡터 집합, 건너뛰는 단계가 없다.
- **같은 기한.** 연결의 `LIMIT`(5 s)과 호출의 기한(4 s)은 제품의 코드 상수 그대로다(「꾸러미 FU3-CONF」). 앱의 요청이 그것을 늘리거나 줄이는 멤버를 싣지 않는다.
- **같은 격리.** 드라이버는 터널 전송으로만 열리고 실제 포트 주소와 장비 설정을 받지 않는다(`conformance.md` 1절). 앱의 시험도 실제 장비를 열 길이 없다.
- **링크.** 이 크레이트를 링크하는 것은 여전히 `hbs_cli`뿐이다(`AGENTS.md` 5절의 4). 모델과 화면은 엔진 클라이언트로만 닿는다.
- **결과의 글.** 제어 통로의 답은 두 언어를 함께 싣는다(`hbs_wire.md`의 「UXR-C4」의 `text`). 그래서 실패의 원인 글과 노트를 두 언어로 짓게 표면을 넓혔다(아래 「꾸러미 UXR-W3O」).
- **3단계와의 차례.** P3-C3이 적합성의 벡터와 상대를 넓히고 P3-N4가 이 크레이트를 고치는 중이다. 앱의 시험은 같은 함수를 부르므로 그 변경을 따로 따라가지 않는다. 묶음 O(꾸러미 UXR-W3O)는 그 꾸러미들보다 먼저 병합되었다.

## 꾸러미 UXR-W3O · 적합성의 글은 두 언어다 (계약 변경 UXR-C4의 구현, ADR 0072의 결정 4)

- **글의 타입.** 실패의 원인(`StepFailure::detail`)은 `FailureDetail { kind: String, text: LocalizedText }`, 노트(`StepNote::text`)는 `LocalizedText`다. 앞에는 명령줄이 고른 언어 하나의 글이었다. 러너, 바이트 상대, 선택기(`select_parameters`의 오류)가 글을 두 언어로 함께 짓고(`human!`), 명령줄은 고른 언어의 반쪽을, 제어 통로의 답은 둘 다를 쓴다. 종류의 철자, 전송 낱말, 드라이버와 시뮬레이터가 답에 실은 원문은 앞처럼 그대로다. `hbs_rpc` 오류의 글은 두 언어에서 같다.
- **노트의 능력.** `StepNote::capability`를 더했다(그 노트를 낸 벡터의 능력). 같은 id의 벡터가 능력마다 있어(`declared_group`) 벡터 id로는 능력을 알 수 없다.
- **한 글로 남은 것.** 실행 준비, 벡터 자료, 판정의 거부(`LinkError::detail`)는 앞처럼 고른 언어 하나다(`here!`). 이 크레이트의 이름 붙은 한계다.
- **그대로인 것.** 벡터, 단계, 기한, 판정, 격리. 실제 포트를 열 길이 없는 것도 그대로다.
- **시험.** `conformance_rsp`와 `conformance_peer`의 거부 글이 두 반쪽을 함께 보고, `conformance_process`의 두 시험이 고른 언어의 반쪽을 본다. 앱의 길은 `hbs_cli`의 `tests/bench_run/interactive/conformance.rs`다.

## 꾸러미 SIM-REAP · 끝난 프로세스의 끝 (계약 변경)

- **`finish`의 답.** `session::Link::finish`의 `Ended::reaped`와 `EndpointHost::finish`의 목록은 `hbs_rpc`의 `Reaped`다(`hbs_rpc.md`의 「한도 있는 회수」). 프로세스의 끝을 다 확인한 것은 `Exited`뿐이다. `Unsettled`는 그 프로세스는 끝났으나 Job에 남은 구성원이나 파이프의 끝이 한도 안에 확인되지 않은 것이고, 남은 구성원이 장비를 쥐고 있을 수 있다. `StillRunning`은 프로세스의 종료를 보지 못한 것이다. 한도, EOF를 주는 차례, 아무것도 강제로 끝내지 않는 것은 그대로다.
- **전달이 늦은 거두기.** 끝점의 작업자가 거두기를 제 한도(`DISPATCH_LIMIT`) 안에 하지 못하면 프로세스의 종료만 본다: 보았으면 `Unsettled`, 아니면 `StillRunning`이다. 앞에는 언제나 `StillRunning`이었다.
- **마지막 글.** `finish`는 어느 답에서나 그때까지 받은 사건을 한 묶음까지 말한다(앞과 같다). 그것이 전부인 것은 `Exited`일 때다. `Ended::stderr`도 `Exited`가 아니면 그때까지 읽은 마지막 1024바이트다.
- **적합성.** 러너(`conformance`)와 코드 명령의 시험(`PackProcess::finish_test`)은 앞처럼 `Exited`만 깨끗한 끝으로 받는다. 거두기(`reap_within`)의 답으로 짓는 실패의 글은 `Reaped::said`라 끝난 프로세스를 실행 중이라고 하지 않는다. 이름 붙은 한계: 러너는 거두기 앞에서 연결의 끝 사건을 기다리고, 그 사건은 Job 정리와 파이프의 끝 뒤에 온다. 그래서 드라이버는 끝났으나 Job에 구성원이 남은 때에는 거두기에 닿지 않고 EOF 뒤 종료의 기한이 지났다는 글이 나오며, 정리도 한도를 넘기면 끝난 드라이버에도 한도 안에 끝나지 않았다는 글이 붙는다(SIM-REAP의 검토 F3. 이 꾸러미 앞부터 그렇다).
- **시험의 자리(`fixtures` 기능).** `Link::stamp`, `Link::exited(limit)`, `EndpointHost::exited(endpoint, limit)`: 프로세스의 신원과, 그 프로세스 자신의 종료를 한도 안에 보았는지. 쓰는 시험은 `hbs_cli.md`의 「꾸러미 SIM-REAP」에 있다.

## P3-C2A · 세션 사건의 받기, 안전의 답과 보내는 차례 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 링크 몫이고 세션 사건의 규칙(SE)의 주인은 이 절이다. 계약만 있고 구현은 어댑터와 링크의 조각이다(별도 검토: 안전).

- **안전의 답.** 링크는 장치마다 그 프로세스에 보낸 `device.safe_plan`과 그 결과를 지니고, `reply::safe_done`과 `reply::session_safe`가 `hbs_cli.md`의 「P3-C2A」(SR2~SR4)로 읽는다. 안전 전용 재시작이 새 프로세스로 라우팅하면 그 장치의 판을 비운다. 적합성 실행기의 읽기는 바뀌지 않는다(세션이 든 벡터는 P3-C3).
- **보내는 차례.** 세션 요청은 지금처럼 Normal 칸이고 링크는 정지를 앞세워 쓰지 않는다: 앞세우는 것은 어댑터가 받은 뒤의 차례다(`hbs_adapter.md`의 「P3-C2A」의 SO2). 호스트는 한 세션의 요청을 그 앞 요청의 답 뒤에 보낸다.
- **세션 사건(SE).** 세션 사건은 유한하고, 상한을 지킨 상대의 사건은 잃지도 넘치지도 않는다.
  - **SE1(상한과 받는 칸).** 한 세션은 사건을 많아야 하나 낸다: 요청 없이 `running`을 떠난 그 한 번(`finished`, `failed`, `unknown`)이고 `seq`는 1이다. 사건을 낸 세션, 답이 끝난 상태를 말한 세션, 시작의 답 전인 세션은 내지 않는다. 링크는 `device.session_event`를 `hbs_rpc`의 자리를 세는 칸으로 받는다(`hbs_rpc.md`의 「P3-C2A」). 자리는 `SESSION_EVENT_BUDGET` = 64(코드 상수)이고 받는 큐의 16칸 밖이라 스트림, `log`, stderr가 쓰지 못한다. `Lossy`로 받는 길은 없다: 세션의 시작을 쓰게 하는 변경이 같은 변경에서 분류를 바꾼다.
  - **SE2(버리지 않는다).** 받은 사건은 수의 상한으로 자르지 않고 받은 차례대로 엔진에 준다.
  - **SE3(사건을 기다리는 세션).** 링크는 연결마다 사건을 아직 낼 수 있는 세션을 센다: 시작을 썼고, 끝난 것으로 알지 못하고(답이 말한 끝난 상태, 서지 않은 시작, 닫은 장치), 사건을 받지 않은 세션이다. 그 세션의 사건(`seq` 1, 아는 상태 철자)은 그 세션의 사건이다. `seq`가 1이 아니거나 상태 철자나 멤버를 모르면 「P3-C2」대로 그 세션만 `unknown`이고(`event_gap`, `not_understood`) 연결은 이어진다.
  - **SE4(계약 밖의 사건).** 사건을 기다리는 세션의 것이 아닌 사건(둘째 사건, 답으로 끝났거나 시작의 답 전이거나 시작하지 않은 세션의 사건, 읽히지 않는 몸)은 쓸 수 없는 `device.event`처럼 그 연결을 잃게 한다: 포트를 잃은 이유 `not_understood`와 받은 `params`의 글이다(`hbs_cli.md` 21.3절, 21.6절). 자리를 넘겨 온 사건은 여느 손실 없는 메시지의 규칙으로 가고 16칸도 차 있으면 지금처럼 `QueueFull`이다. 연결이 끝나면 그 연결의 끝나지 않은 세션은 모두 `unknown`이다(`hbs_engine.md`의 「P3-C2」).
  - **SE5(자리의 수).** SE3의 세션이 `SESSION_EVENT_BUDGET`이면 그 연결의 새 `device.session_start`를 쓰지 않는다: 결과 `NotSent`, 자세한 것 `{kind: session_budget}`(구독의 `stream_budget`과 같은 꼴). 그래서 날아올 수 있는 세션 사건은 언제나 자리의 수 이하이고, 같은 입력의 시뮬레이션이 호스트가 받아 내는 속도에 따라 달리 끝나지 않는다. 수 64에는 측정 근거가 없다(ADR 0075).
  - **보내는 쪽.** 어댑터 런타임과 시뮬레이터 호스트도 세션 사건 때문에 제 보내는 큐를 넘치게 하지 않는다: 세션마다 사건 하나의 자리를 지니고 앞의 쓰기가 끝난 뒤 쓴다.
- **손 사례.** `fixtures/s15/bundle_e/session-events.cases`(사례 열다섯)와 `safe-reply.cases`(주인 `hbs_cli.md`). 이 꾸러미는 시험을 더하지 않았다. 구현 조각이 재생 상대로 옮기고, 꾸러미 P3-N3W의 `tests/bundle_e`가 `Lossy`를 고정한 시험은 그 변경에서 함께 바뀐다.
