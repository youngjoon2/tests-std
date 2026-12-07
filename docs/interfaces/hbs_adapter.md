# hbs_adapter: 제품 어댑터 런타임 (계약 34r)

S3-C3a c의 계약과 S3-N5b의 본문이다. 제품 stdio 서빙, 독립 EOF 감시, 저장 안전 계획과 실행, 공통 단조 시각을 구현한다. 실장비를 여는 것은 이 크레이트가 아니라 드라이버다.

## 1. 책임과 공개 표면

이 크레이트는 `hbs_rpc::serve_stdio` 위에서 장비용 묶음 A·B·C를 받는다. 전송 필드와 철자는 [hbs_wire.md](hbs_wire.md) 3·17·24절의 것이다. 장비 통신은 transport를 링크한 드라이버 실행 파일이 한다. 이 크레이트는 transport·bench에 닿지 않는다. 시뮬레이터 호스트는 옮겨 오지 않는다(OD-47). 적합성 벡터·판정·수준·보고서·세션은 hbs_link의 34c이며 C2b b1/N6c가 채운다.

| 표면 | 뜻 |
|---|---|
| `Device: Send` | IO 작업자가 소유한다. control, attach, open, invoke, validate_safe_plan, safe_item, subscribe, close |
| `DeviceControl: Send + Sync` | IO 작업자와 독립인 Arc 핸들. cancel, kick, health, tunnel_read |
| `AdapterIdentity` | 프로토콜의 PeerInfo와 매니페스트 다이제스트. 장비 신원이나 신뢰의 증거가 아니다 |
| `AdapterLimits`, `PRODUCT_LIMITS` | EOF 종료 기한·안전 계획 시작 지연의 선언. 실행 파일의 코드 값이며 새 사용자 설정이 아니다 |
| `serve(device, identity, limits)` | stdio를 서빙하고 AdapterExit 또는 AdapterError |
| `Stamp`, `stamp()` | 시스템 공통 단조 ns. 값의 구성자는 비공개이며 clock은 언제나 Adapter |
| `watch_eof(future)` | 독립 종료 신호를 기다리는 경계. serve는 IO 작업자와 별도 감시자에서 Server::termination을 준다 |
| `SavedPlans::new/with_limits/opened/closed/store/close_round/execute` | 성공한 열기의 선언과 장치별 마지막 판, 같은 안전 실행기. `SafeScope::Device`는 명시적 safe, AllOpened는 EOF/전송 상실 |
| `intake(Method)`, `priority(Method)`, `policy()` | 아래 받는 칸과 실행 차례. 정책을 모든 수신 메시지에 쓴다 |

Device를 쥔 mutex에서 막힌 invoke와 EOF 감시·취소·kick·터널 수신을 함께 잠그지 않는다. 그래서 제어 동작을 DeviceControl로 갈랐다. 호출자는 control 핸들을 서빙 전에 받고, 장비 IO와 별도의 bounded 경로에서 쓴다. 이 분리는 막힌 드라이버를 안전하게 만든다는 보장이 아니다. 드라이버도 제어 핸들 안에서 같은 잠금을 기다리지 않아야 하며, 지키지 않으면 런타임의 종료 기한이 마지막 경계다.

Device는 open에서 DeviceOpened를, invoke에서 CallOutput을 준다. CallOutput은 Outcome과 이름·ArgValue·Origin인 ReturnedValue만 가진다. 런타임이 호출 앞뒤를 stamp로 감싸 wire의 시각과 clock을 붙인다. safe_item은 Commanded 또는 이유를 가진 NotCommanded다. Commanded는 안전 상태에 도달했다는 뜻이 아니다(HB-17).

attach로 주는 OutputSender는 DRIVER_OUTPUT_SLOTS만큼만 담는다. `try_send(DriverOutput) -> Result<(), DeviceError>`는 기다리지 않는다. DriverOutput은 Sample, Tunnel, Log다. Sample은 구독 id, 읽은 범위의 Stamp(이른 경계는 Option), 도착 Stamp, 출처와 자료를 가진다. 드라이버가 시간을 모르면 earliest=None이고 도착 시각만 찍는다. 손실 없는 Sample/Tunnel의 과부하를 버리고 계속 성공하지 않는다. 드라이버와 런타임은 그 실패로 연결을 끝내고 저장 계획을 실행한다. Log만 손실 허용이다. 출력 때문에 EOF 감시자가 막히지 않는다.

S3-N5b의 작은 계약 보완: 골격의 std SyncSender는 중간 전달 스레드에 쌓인 항목과 mark의 수신 사이에 장벽을 세울 수 없었다. OutputSender의 성공은 런타임 dispatch 큐에 이미 넣었다는 뜻이다. mark는 같은 큐의 잠금 안에서 앞 항목을 떼어 장벽 앞 자료로 삼는다. 중간 전달 큐·스레드·폴링은 없다. 손실 없는 과부하는 드라이버가 반환 오류를 무시해도 런타임 자체가 연결 상실로 기록한다. 손 기준 `fixtures/s3/adapter/stream-barrier.cases`가 앞 항목·뒤 항목·credit 대기·과부하를 구분한다.

## 2. 받는 분류와 차례

RPC의 받는 칸은 Urgent/Normal/Lossy 셋이다. 보내는 Lane::Kick/Flow와 다른 개념이다. 킥용 받는 칸을 새로 만들지 않는다. 수신 뒤 런타임의 DispatchPriority가 Safe < Kick < Flow < Normal < Log 순서를 지킨다(HB-18). 같은 우선순위는 받은 차례다. 이미 쓰는 프레임을 자르거나 한 장비에 동시에 두 명령을 쓰는 의미가 아니다.

| Method | 받는 칸 | 처리 칸 | 제품 런타임의 소비 |
|---|---|---|---|
| Initialize | Normal | Normal | 악수·다이제스트·두 기한 선언 |
| DeviceOpen | Normal | Normal | 주소/설정은 드라이버, 열린 순서와 모드는 런타임 |
| DeviceSafePlan | Normal | Normal | 마지막 판 저장 |
| DeviceInvoke | Normal | Normal | 하나의 일반 장비 호출 |
| DeviceSafe | Urgent | Safe | 저장한 계획 실행 |
| DeviceClose | Normal | Normal | 닫고 그 장치의 계획·구독 제거 |
| Shutdown | Normal | Normal | 정상 끝내기 |
| SimAdvance | Normal | Normal | 제품 어댑터는 unsupported |
| DeviceSubscribe | Normal | Normal | 스트림 구독 |
| DeviceMark | Normal | Normal | credit 안에서 앞 항목을 비운 뒤 장벽 답 |
| DeviceCredit | Normal | Flow | 구독의 메시지 credit |
| DeviceEvent | Normal | Normal | 반대 방향 메시지이므로 장치에 넘기지 않음 |
| Log | Lossy | Log | 반대 방향 메시지, 손실 허용 진단 |
| DeviceCancel | Normal | Flow | 원 호출을 이름으로 취소 |
| DeviceKick | Normal | Kick | 선언한 watchdog 경로 |
| DeviceHealth | Normal | Normal | 건강 보고, 무장 승인 아님 |
| TunnelWrite | Normal | Normal | 드라이버→호스트의 손실 없는 바이트 |
| TunnelRead | Normal | Normal | 호스트→드라이버 메모리 끝의 바이트 |

이 표, 9절의 `driver.discover`, 「P3-C2」의 표(묶음 E의 다섯)가 Method::ALL 24개를 빠짐없이 덮는다. 모르는 요청과 응답, 알려진 알림 메서드를 잘못 요청으로 보낸 메시지는 Normal이다. 모르는 알림은 Lossy다. safe를 알림으로 보내면 Normal이며 긴급 예약 칸을 차지하지 않는다. 분류가 잘못된 방향·봉투를 유효하게 만들지는 않는다. 본문·방향·종류를 검사한 뒤 잘못된 요청에 오류를 답하고, 잘못된 알림에는 답을 만들어 보내지 않는다.

`RECEIVE_RESERVE=4`로 로그·stderr가 일반/긴급 마지막 네 칸을 차지하지 못한다. rpc의 추가 긴급 예약 칸도 그대로다. 일반 요청을 작업자에서 하나씩 끝낼 때까지 수신을 멈추면 안 된다. 별도 수신자는 bounded 분류 큐를 계속 채우고, 다음 작업을 고를 때 위 차례를 적용한다. 큐가 넘치면 손실 없이 연결 실패로 드러내고 EOF와 같은 안전 실행으로 간다. 로그 홍수 때문에 safe/cancel이 장비 IO 뒤에 묻히면 계약 위반이다.

## 3. 안전 계획, 종료와 기한

### 3.1 저장과 명시적 안전화

S3-N5b의 작은 계약 보완: 기존 `DeviceOpened`에는 끝점과 채널만 있고 안전 동작 목록은 없다. 런타임이 target의 이름을 보고 안전함을 추측하지 않도록 `Device::validate_safe_plan(&self, &SafePlan) -> Result<(), DeviceError>`를 필수 콜백으로 둔다. 기본 통과 구현은 없다. 이 콜백은 드라이버가 가진 선언으로 판 전체의 안전 동작을 확인하며 장비 IO나 상태 변경을 하지 않는다. `SavedPlans::store`는 `(&SafePlan, &dyn Device)`를 받고 구조·끝점·채널·한도를 검사한 뒤 이 콜백을 통과해야 판을 바꾼다. 실패 종류와 원문은 `AdapterError::Device(DeviceError)`로 보존한다. 제품 런타임도 같은 입구를 쓴다. 손 기준은 `fixtures/s3/adapter/plan-validation.cases`다.

`opened(&DeviceOpened)`는 성공한 열기를 순서대로 등록하고 `closed(&str)`는 그 선언·계획을 없앤다. 같은 id의 중복 열기는 거부하며 다시 열면 새로운 열린 순서다. `new`의 한도는 PRODUCT_LIMITS이고 다른 코드 한도의 실행 파일은 `with_limits`를 쓴다. 지연 또는 유예의 최댓값에 선언한 latency_bound를 더한 값이 EOF 기한 이상이거나 넘치면 저장을 거절한다. 이는 시작할 남은 시간이 없다는 검사이며 장비의 응답 시간을 보장하지 않는다. 회차를 닫는 요청은 `close_round`를 부르고 execute는 같은 회차 시작을 유지한다.

- 장치가 열려 있어야 저장한다. 장치별 revision은 이전보다 커야 한다. 같거나 작은 판은 wire의 out_of_range다. 한 판 전체가 검사되어 저장되기 전에는 stored를 답하지 않는다. 실패하면 이전 판이 남고 성공한 것처럼 답하지 않는다. 알지 못하는 장치/끝점/채널/안전 항목을 바꾸어 보내지 않는다.
- 빈 계획도 저장할 수 있다. 미저장(None)과 저장된 빈 계획을 구분한다. 역할의 안전 위치와 어떤 동작이 안전인지는 호스트의 타입/계획 계약이 정한다. 런타임이 이름에서 안전 동작을 추론하지 않는다.
- 실행은 마지막 저장 판의 항목만 쓴다. 시작 지연이 작은 항목부터, 같으면 장치를 연 차례, 그다음 그 장치 계획 안의 차례다. 지연은 실행 시작에서 잰 절대 기준이다. 같은 장치의 진행 중 호출에 저장 유예가 있으면 실행 시작부터 그 유예까지 먼저 기다린다. 유휴 채널에 유예를 붙이지 않는다. 시작 가능 시각은 실행 시작 + max(시작 지연, 적용되는 유예)이며 앞 항목이 늦으면 가능한 다음 시각으로 미뤄진다. 이미 명령 중인 IO와 안전 명령을 겹치지 않는다.
- 유예 0의 진행 중 호출은 독립 control.cancel을 먼저 요청한다. 유예가 있는 호출은 완료 또는 유예 끝 뒤 취소를 요청한다. 취소 뒤에도 IO 작업자가 돌아오지 않으면 같은 장비에 새 명령을 동시에 보내지 않는다. 종료 기한에 끝내고 미지령/미완료로 드러낸다. Rust 작업 스레드를 임의로 강제 종료하지 않는다.
- 항목 하나의 거절은 뒤 항목의 시도를 막지 않는다. safe_item에 주는 기한은 전체 안전 요청/EOF 기한의 남은 구간을 넘지 않는다. 전체 기한 뒤에는 새 장비 IO를 시작하지 않는다. 아직 못 한 항목도 성공으로 생략하지 않는다. 뒤에 더함(계약 변경 P3-C2A, ADR 0075): 세션 항목에 주는 기한은 남은 구간을 아직 시도하지 않은 항목의 수로 나눈 몫이다(아래 「P3-C2A」의 SO9). 동작 항목의 기한은 이 줄 그대로다.
- device.safe와 EOF는 SavedPlans의 같은 실행기를 쓴다. safe의 답은 채널별 commanded와 선택 이유다. 장비 상태 확인은 엔진의 몫이다. 응답을 쓴 뒤에도 장치가 안전하다고 단정하지 않는다.
- **안전화 회차(판정 32, S3-N2 작은 계약 변경).** 접속점마다 열린 회차 하나의 시작 시각을 보관한다. 회차가 없을 때 받은 첫 device.safe나 stdin EOF(전송 실패 포함)가 그 시각을 정한다. 잇따른 device.safe와 사다리의 둘째 안전 요청, 열린 회차의 EOF는 같은 기준을 쓰며 지연을 다시 더하지 않는다. device.safe 이외의 장비 요청(device.close, 확인 읽기, safe_plan 포함)과 연결 끝에서 회차를 닫는다. device.kick, device.cancel, credit은 예외로 닫지 않는다. 기한은 각 요청의 남은 한도이고 회차 기준과 섞지 않는다. 손 기준 `fixtures/s3/adapter/safety-round.cases`의 네 경우(두 장비, 둘째 요청, 새 회차, EOF)를 S3-N5b의 주입 시계 시험이 닫는다.

### 3.2 독립 EOF 경로

serve는 RPC 종료 신호를 IO 작업자와 별도 감시자에서 기다린다. stdin EOF뿐 아니라 읽기 실패, 손실 없는 큐 넘침, stdout/Receipt 실패, 사건 흐름의 비정상 끝에도 같은 저장 계획을 실행한다. 부모가 어느 순간 죽었는지에 따라 안전 동작이 달라지지 않는다(판정 27절, HB-16). stdout이 죽은 뒤 답을 쓰려고 안전화를 기다리게 하지 않는다.

정상 shutdown은 새 일반 호출을 막고 열린 장치의 안전 처리를 끝낸 뒤 닫고 응답·종료한다. 장치가 이미 닫혀 있으면 그 장치를 다시 열어 안전화하지 않는다. 안전 도중의 EOF는 같은 실행을 한 번만 이어 가며 항목을 다시 보내지 않는다. 닫힘을 두 번 관찰했다고 두 안전 계획을 병렬로 실행하지 않는다.

열린 장치에 저장한 계획이 없으면 그 장치에는 아무것도 보내지 않는다. 타입의 고정 안전 상태를 대신 만들지 않는다. 다른 장치의 저장 계획은 계속한다. 미저장과 빈 계획은 각각 이름을 붙인다. EOF/전송 실패에서는 아래 stderr 줄을 LF로 쓴다. CR/LF가 값 안에 있으면 U+240D/U+240A로 보인다. 실패한 stderr도 안전화를 중지시키지 않는다.

```text
hbs-adapter: eof-safe <장치> no plan
hbs-adapter: eof-safe <장치> empty plan
hbs-adapter: eof-safe <장치> <차례> <동작> commanded
hbs-adapter: eof-safe <장치> <차례> <동작> not commanded (<이유>): <상세>
hbs-adapter: eof-safe end
```

차례는 계획 안에서 1부터 센다. 이유는 wire SafeReasonKind의 철자이며 새 이유 목록이 아니다. 미저장/빈 계획 줄은 열린 순서로 항목 줄 앞에 온다. end는 계획 처리를 끝까지 한 경우만 쓰며 기한 강제 종료나 중간 실패를 숨기지 않는다. 이는 장비의 확인 읽기를 했다는 줄이 아니다. 시뮬레이터의 확인 읽기 표를 그대로 가져오지 않는다.

| AdapterExit | 코드 | 뜻 |
|---|---|---|
| Done | 0 | 정상 종료, 또는 EOF 안전 계획의 모든 항목을 지령함. 물리적 도달 판정 아님 |
| NoSafePlan | 70 | 열린 장치 중 하나 이상에 계획이 미저장 |
| SafetyIncomplete | 71 | 항목 미지령 등 안전 실행이 온전히 끝나지 않음 |
| Deadline | 72 | 선언한 EOF 종료 기한에 끝남. 완료했다고 주장하지 않음 |
| Protocol | 73 | 복구할 수 없는 서빙/프로토콜 실패 |
| Io | 74 | 전송·장치 제어 실패로 연결을 끝냄 |

여러 원인이면 Deadline > SafetyIncomplete > NoSafePlan > Io > Protocol > Done 순서로 종료 코드를 정하고 개별 근거를 지우지 않는다. 빈 계획은 미저장이 아니다. 열린 장치가 없으면 end 줄 하나이며 미저장 장치가 있다고 지어내지 않는다. 70 이상은 이 어댑터 프로세스의 코드이지 hbs 실행 기록의 종료 코드가 아니다.

### 3.3 선언한 한도

제품 기본은 EOF_DEADLINE_MS=5,000, LATENCY_BOUND_MS=100이다. 전자는 EOF 관찰부터 프로세스 끝까지, 후자는 신호를 받아 저장 계획을 시작하는 런타임 지연의 상한이다. 시작 지연·유예·장비 응답 시간 자체를 100ms 안으로 줄인다는 뜻이 아니다. 5초는 끝없이 붙잡힌 어댑터를 남기지 않는 기본 코드 상한이고, 100ms는 이벤트 기반 dispatch의 선언이다. 둘 다 물리적 안전 도달 보장이 아니며 적합성에서 실제 프로세스 끝을 검증한다.

각 실행 파일은 코드로 AdapterLimits를 제공하고 initialized의 기존 선택 멤버 둘로 선언한다. 0, 지연 한도가 EOF 기한보다 큼, 시각 덧셈 오버플로는 InvalidLimits로 서빙 전에 거부한다. 값을 올리는 환경 변수나 사용자 옵션은 없다. 엔진의 T1/T2·최악 시간 계산은 [hbs_engine.md](hbs_engine.md) 17절의 것이며 이 상수가 대신 정하지 않는다. 계획의 지연 때문에 기한 안 실행을 약속할 수 없다면 저장을 거부하고 이유를 보인다. 이미 저장한 계획 중 기한에 못 한 것은 미완료다.

상한: 장치 16, 장치당 안전 항목 128, 구독 8, 드라이버 출력 큐 16, 한 원문 응답 65,536바이트다. 큐/항목이 무한히 쌓이지 않게 한 코드 상수다. 초과를 묵살·잘라 성공시키지 않는다. 원문 응답 상한은 transport의 한 부름 상한과 같고, 최대 16진 표현도 RPC 256 KiB 줄 안에 든다. 나머지 설명 때문에 줄 상한을 넘으면 직렬화 실패가 연결 실패로 보인다.

## 4. 취소, kick, health와 safe_only

- cancel은 호출 글을 DeviceControl로 넘긴다. 이미 끝난/모르는 호출은 장치에 새 바이트를 보내지 않는다. 알림이므로 성공 답·취소 완료를 지어내지 않는다. 원래 호출의 답이 결과를 말한다. 기한이 지나면 그 호출은 outcome_unknown이고 재전송하지 않는다.
- kick은 선언된 watchdog 경로만 부른다. 알림이라 답이 없고, 정상 kick마다 stderr를 쌓지 않는다. 지원 안 함·거절·IO 실패가 확인되면 실패 근거를 적고 서빙을 실패로 끝내 저장 계획으로 간다. 거절을 성공으로 숨긴 채 무장된 연결을 유지하지 않는다. 호스트는 연결 상실을 보고 해제한다. 이것은 호스트의 매번 kick 성공 확인을 만들어 내지는 않는다.
- health는 드라이버가 확인한 상태를 Healthy/Unhealthy/Unknown으로 옮긴다. 질의/근거가 없으면 Unknown과 그 이유이며 Healthy로 채우지 않는다. 드라이버가 Unsupported를 내도 Unknown 보고에 이유를 남긴다. 읽기 실패는 원인 있는 오류다. 상태가 좋은 것은 무장 허가가 아니다.
- SafeOnly에서 safe_plan, safe, close, shutdown을 처리한다. 안전화 뒤 읽기는 기술 파일이 선언한 무인자 읽기이며 저장된 안전 계획과 장비·끝점·채널이 일치할 때만 device.invoke로 받는다. 동작, 인자 있는 요청, 계획 밖의 읽기, subscribe와 health는 장비 IO 전에 Rejected다. cancel/kick/credit으로 일반 동작이나 재무장을 시작할 수 없다. 터널 수신은 진행 중인 안전 IO에 바이트를 전달한다.
- 링크는 가드를 지난 SafeConfirm 원인의 읽기만 안전 전용 연결에 보낸다. 전송 필드는 기존 device.invoke와 같다. 확인 읽기가 보고한 값으로 끝 상태를 정한다. safe 응답의 commanded는 안전 동작의 모든 바이트를 보냈는지를 말한다. 전송 뒤의 응답 오류는 reason에 함께 남긴다.

## 5. 시각, 출처, 실패의 원문

stamp는 Windows 시스템 공통 QueryPerformanceCounter/QueryPerformanceFrequency만 쓴다(OD-26). 정수 u128로 counter × 1,000,000,000 / frequency를 계산하고 u64 범위를 검사한다. 실패·음수·주파수 0·오버플로는 원인 있는 Clock 오류이며 Instant 상대값이나 0으로 대신하지 않는다. 공통 카운터 원점이므로 서로 다른 프로세스 시작 시각을 빼지 않는다. 사용 기능은 S3-C0이 둔 Win32_System_Performance 하나다.

Stamp의 clock은 Adapter다. 호출의 값은 실행 앞뒤 범위, 장치 시각이 없는 사건은 earliest=None과 도착 시각이다. 시간 구간은 역전되지 않고 각 구독의 관찰 시각도 뒤로 가지 않는다. 호스트의 엔진 시계로 옮길 수 있는지는 호스트가 실제 설치 실행 파일을 알아야 한다. peer 이름이나 드라이버가 말한 기한만으로 공통 시계를 믿지 않는다. 코드 팩·결함 상대의 임의 시각은 원문 기록이지 부재 판정 증거가 아니다.

출처 상한은 타입 정의다. 드라이버는 그보다 낮출 수만 있고 되읽지 못한 값은 Commanded다. CallOutput/StreamSample의 출처가 호스트가 아는 원천을 바꾸지 않는다. 장비 응답의 Rejected와 접촉 전 ErrorKind::Rejected를 구분한다.

DeviceError는 wire의 여섯 ErrorKind와 선택 설명·받은 원문 바이트를 가진다. spelling은 wire의 as_str을 호출한다. 런타임은 원문을 기존 data.detail의 자유 글에 `received_hex=<소문자 16진>`으로 덧붙인다(설명이 있으면 `; ` 뒤). 새 묶음 A 멤버나 오류 종류를 만들지 않는다. None과 빈 원문은 다르다. 틀린 바이트를 값/0/성공으로 바꾸지 않는다. 기한 뒤의 결과는 outcome_unknown이고 같은 요청을 다시 쓰지 않는다.

## 6. 스트림과 터널

구독·credit·seq·mark·watermark의 뜻은 wire 17절 B1~B17 그대로다. credit은 항목 수가 아닌 event 메시지 수다. 메시지를 보내기 전에 차감하고, 부족하면 bounded 대기한다. 0을 기본 credit으로 바꾸지 않는다. 구독 id는 연결에서 재사용하지 않는다. mark는 그 스트림에 쌓인 앞 항목을 credit 안에서 모두 보낸 뒤 마지막 seq로 답하고, credit 대기 중에도 수신·취소·EOF는 계속 진행된다. 처리한 앞 항목이 없는 경우만 seq 0이다.

through는 그 시각까지 보지 못한/잡고 있는 항목이 없다는 증거가 있을 때만 낸다. 벽시각이 흘렀거나 큐가 비었다는 이유만으로 지어내지 않는다. 모르는 시각은 없음으로 보인다. 3단계 기술 파일 스트림은 줄 프레이밍에 한한다(C3a d/N5c).

메시지 수준 모르는 멤버는 수신 호스트가 받은 순서의 경로·원문 JSON으로 기록한다(wire 23·26절, record 20절, N4l/N4r). 항목 해석에 모르는 필드가 없다고 메시지의 추가 멤버를 지우지 않는다. 어댑터의 로그로 대신 기록하지 않는다. 제품 런타임이 알지 못하는 뜻을 해석하거나 송신 값에 기본값을 끼우지 않는다.

터널 주소는 적합성 전용이고 실제 벤치 주소가 아니다. 드라이버 실행 파일이 transport 메모리 쌍과 wire의 TunnelRead/Write를 잇는다. adapter는 수신 바이트를 독립 DeviceControl::tunnel_read로 전달하고 드라이버가 보낸 DriverOutput::Tunnel을 알림으로 쓴다. 바이트는 손실 없는 Normal이며 스트림 credit에 묶지 않는다. 장비 IO가 답을 기다리는 동안에도 터널 수신을 넘길 수 있어야 한다. 어댑터에 transport 간선을 더하지 않는다([hbs_transport.md](hbs_transport.md) 4절).

## 7. 시험 전용 실행 파일과 단계 경계

hbs-adapter-rig는 제품 배치에 들지 않는 testBins 실행 파일이다. 실제 장치·포트·네트워크를 열지 않는다. 설치 전 인자·일지 실패는 코드 74이며 stdout을 열지 않는다.

N5b의 rig는 제품의 serve에 시험 Device 구현을 넘긴다. 인자는 `--case <idle|blocked|grace|safe-failure|stream> --journal <절대 경로> [--after-owner-exit]`다. 일지는 target 아래 scratch의 새 파일로만 만들며, 기존 파일·쓰기 실패면 서빙 전에 실패한다. 환경 변수·숨은 옵션이 없다. 호출 읽음, 취소 수신, 안전 항목·유예 완료, 마지막 end를 일지에 순서대로 flush한다. 시작 판은 `hbs-adapter-journal 1`이다. 각 항목은 한 LF 줄이며 장치·호출 식별은 EXAMPLE 같은 손 값이다. 기다림은 요청 수신·EOF·취소·프로세스 끝 사건으로 풀며 sleep하지 않는다. 실제 런타임을 복제한 가짜 서버나 소스 재사용은 없다.

| 일지 줄 | 뜻 |
|---|---|
| `open <장치> <모드>` | 시험 장치 열기 |
| `invoke <장치> <호출> <동작>` | 콜백 진입, 재전송 횟수의 근거 |
| `cancel <호출>`, `released <호출>` | 독립 제어 수신과 IO 작업자 복귀 |
| `safe <장치> <채널> <동작>` | 안전 항목 시도, 성공 선언과 다름 |
| `kick <장치>`, `health <장치>` | 독립 제어 콜백; 이 시험 장치는 두 능력을 unsupported로 선언 |
| `subscribe <장치> <구독>` | 스트림 콜백 |
| `tunnel-read <터널> <바이트 수>` | IO 작업자와 독립인 메모리 입력 |
| `close <장치>`, `end <코드>` | 장치 닫기와 런타임 반환 |

idle은 즉시 반환한다. blocked/grace의 invoke는 cancel을 기다리며, `tunnel`은 터널 입력으로 풀리고 `uncancellable`은 풀리지 않는다. `raw_error`는 원문 `00ff0d0a`를 오류로 돌려준다. 안전 동작 선언은 off/fail이고 safe-failure에서 fail만 장치 거절이다. stream은 구독할 때 손 자료 one/two/three를 낸다. overflow는 credit 없이 보관 한도를 넘기는 표본을 보내고 호스트가 stdin을 열어 둔 동안 저장 계획이 실행되는지 확인한다. `invoke-entered <호출>` log는 시험이 콜백 진입을 기다리는 사건이다. 종료 기한에 걸리면 마지막 일지 쓰기로 다시 막히지 않고 곧 코드 72로 끝나며 end 줄을 지어내지 않는다. 일지의 손 기준은 `fixtures/s3/adapter/rig-journal.cases`다.

기존 단계 표지 다섯 자리와 rig의 임시 종료는 없어졌다. InvalidLimits는 여전히 stdio·스레드·드라이버 콜백 전에 거부된다. 스레드 가운데 IO는 장치 하나를 소유하고, 제어는 별도의 우선순위 큐를 쓴다. 수신, EOF 감시, stdout receipt 감시, stderr 쓰기도 별도다. 모든 큐는 코드 상한이며 로그·진단의 손실은 개수를 드러낸다. stderr 실패는 안전 항목을 막지 않는다. 서빙의 반환값을 받은 제품 실행 파일은 그 코드로 끝내야 하며, 반환 후 장비 작업을 계속하는 확장은 없다.

wire가 별도 기한을 싣지 않는 store/subscribe/close/health/kick/tunnel 콜백에는 받은 때부터 해당 실행 파일의 EOF 기한을 내부 한도로 준다. invoke/open/safe는 받은 때부터 wire의 기한이다. 알 수 없는 메서드와 본문 멤버는 unsupported, 본문 모양 오류는 rejected이며 재시도하지 않는다. recoverable RPC 형식 오류는 null id 오류를 쓰고 다음 메시지를 받는다. 정상 shutdown의 안전 처리에도 같은 실행기를 쓰되 EOF가 관찰되기 전에는 eof-safe 진단을 쓰지 않는다.

| 사례 | 기대 | 구현/검증 |
|---|---|---|
| 모든 A·B·C Method | 하나의 받는 칸과 처리 차례, 새 Method가 빠지면 시험 실패 | C3a c |
| 모르는 요청/알림·잘못된 log 요청/safe 알림 | 요청은 손실 없음, 가짜 긴급 승격 없음 | C3a c |
| 한가함·막힌 호출·유예 있는 진행 중 호출의 EOF | 저장한 마지막 계획의 같은 순서, 일지·끝 사건으로 기한 내 종료 | N5b |
| 장치 둘의 시작 지연·동률·유휴 유예 | 지연/열린 순서/항목 순서, 유휴 채널 유예 없음 | N5b |
| 미저장·빈 계획·아무 장치도 없음 | 서로 다른 줄·코드, 안전 계획을 지어내지 않음 | N5b |
| explicit safe와 EOF, 앞 항목 실패 | 같은 지령 순서·이유, 뒤 항목 계속 | N5b |
| 일반 큐 포화·로그 홍수 | safe, kick, cancel/credit 우선; EOF가 IO와 독립 | N5b |
| 호출 기한 초과 | outcome_unknown, 장치 일지에 원 요청 한 번 | N5b |
| 값/사건의 시계·구간·기한 선언 | Adapter만, 역전 없음, 두 실제 선언값 | N5b |
| safe_only의 invoke/health/구독 | 저장된 장비·끝점·채널의 선언된 무인자 읽기만 invoke 허용, 그 밖은 접촉 전 Rejected | N5b |
| 모르는 메서드·겹친 키 | Unsupported/형식 오류, 유효한 다음 요청은 처리 | N5b |
| credit 부족·mark 대기·EOF | event가 credit 초과하지 않음, mark 전에 쌓인 것 송신, EOF 안전 실행 | N5b |
| 닫힌 stdout·출력 큐 실패 | stdin EOF와 같은 안전 계획, 실패를 성공으로 표시하지 않음 | N5b |
| 터널 수신과 장비 응답 대기 | 같은 바이트, IO 작업자 뒤에서 교착하지 않음 | N5b/N5c |

적합성 통과는 실장비 검증이 아니다. safe 응답은 도달이 아니고, EOF 뒤 모든 외부 코드 어댑터가 반드시 끝난다고 가정하지 않는다. 프로세스 끝은 엔진의 사다리·생존자 기록이 따로 확인한다. 어댑터의 시각을 엔진 시각으로 섞지 않고 kick 알림을 성공 응답으로 읽지 않는다. `[sim]` 상대가 실제 장비를 닮았다는 것도 이 런타임의 보장이 아니다.

## 8. 초기화 전에 실패한 실행 파일의 답 (S3-C3a d의 작은 계약 보강)

`reject_initialize(error: &hbs_wire::device::ErrorObject, deadline: Instant) -> Result<(), AdapterError>`는 장치 생성 전에 초기화 실패를 답하는 공통 경계다. driver_std에 rpc 간선을 더하지 않고 봉투/stdio를 이 크레이트에 둔다. 단계 전용 대체 서버가 아니라 descriptor 읽기 실패에도 쓰는 제품 경로다.

이 함수는 wire로 오류 본문을 인코딩하고 rpc::serve_stdio를 한 번 부른다. 첫 메시지가 initialize 요청이어야 하며 그 id로 주어진 오류를 한 번 응답한다. 같은 절대 기한으로 입력과 쓰기 receipt를 기다리고 flush가 끝나면 output을 닫고 Ok를 준다. 입력 EOF/잘못된 첫 메시지/기한은 Protocol, stdio·쓰기 실패는 Io다. 장비/안전 계획/시각/Device hook은 만들거나 부르지 않으며 재시도하지 않는다. 반환 Ok는 오류 응답이 전송되었다는 뜻이다.

이 함수 자체는 단계 표지가 아니다. C3a d의 driver_std 골격이 전달하는 임시 unsupported 설명은 N5c에서 실제 초기화 실패의 원인으로 바뀐다. 감독기 아래 driver_std의 손 initialize/EOF/잘못된 첫 메시지 시험이 답·flush·종료를 관찰한다.

### 8.1 N5c가 확인한 제어 경로 분리

건강 질의가 기다리는 답을 tunnel.read가 넣어야 하므로 둘은 같은 제어 작업자 뒤에 서지 않는다. cancel·kick·health·tunnel의 네 고정 작업자가 하나의 한도 있는 제어 큐에서 자기 종류만 가져간다. 각 종류 안에서는 수신 차례를 지키고 새 종류나 프로토콜 필드는 없다. IO 작업자와 EOF dispatch는 별도다. 실제 기술 파일 드라이버의 건강 질의 중 터널 응답, 응답 대기 중 kick·cancel 시험이 이전의 상호 대기를 잡는다.

### N6 실제 적합성에서 확인한 출력 완료 순서

IO 작업자가 OutputSender에 성공적으로 넘긴 바이트 알림은 그 IO 완료 응답보다 먼저 stdout에 넘긴다. 완료 큐가 출력 큐를 앞지를 수 있으므로, 완료 처리에서 원자적인 출력 경계를 배출한 뒤 답을 쓴다. EOF 종료는 stdout Receipt뿐 아니라 아직 dispatch에 남은 출력도 없어야 한다. 확인 응답이 없는 마지막 안전 명령을 완료 답 또는 프로세스 종료가 앞질러 잃는 일을 막는다. 핵심 회귀는 완료를 먼저 꺼낸 큐 상태와 실제 8채널 ASCII 안전화 바이트 전체를 각각 단언한다.

부모 종료 시험의 rig 선택 `--after-owner-exit`은 일지 폴더의 `owner-exit.barrier` 공유 잠금이 풀려야 첫 안전 항목을 실행한다. 감독자는 부모의 종료를 확인한 뒤 독점 잠금을 놓는다. 이 갈래에서 EOF 안전 진단을 쓸 때 부모의 파이프 읽기 손잡이도 닫혀 있다. idle의 다른 갈래는 부모가 stdin을 먼저 닫고 어댑터의 자발적 종료를 관찰한 뒤 감독자가 부모를 끝낸다. 양쪽 모두 같은 두 채널을 같은 차례로 안전화하고 닫는다. 앞 갈래의 진단 쓰기 실패는 74, 뒤 갈래의 정상 EOF는 0이다.

## 9. 후보 열거 요청

초기화된 세션이 [장비 탐색 계약](hbs_wire.md)을 받으면 일반 IO 작업으로 선택한 드라이버에 질의한다. 이 호출은 후보를 열지 않고 열린 장비, 안전 계획과 채널 상태도 만들지 않는다. 드라이버가 이 전송에 열거를 제공하지 않으면 명시적인 미지원 오류를 반환한다. 진행 중인 탐색과 EOF 안전화에 같은 장비 핸들을 넘기지 않는다.

GDB가 독립 상태 질의로 이미 정지한 대상을 확인하면 저장한 정지 바이트를 보내지 않는다. 이때 로컬 안전 항목은 `AlreadyAtTarget`, EOF 일지는 `not commanded (already_at_target)`이고 안전 라운드를 끝낼 수 있다. 호스트의 채널 끝 상태는 별도 확인 읽기로 정한다.

## P3-C2 · 묶음 E의 어댑터 몫 (계약 변경 P3-C2, ADR 0061 결정 6)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)의 어댑터 런타임 몫이다. 몸과 철자는 [hbs_wire.md](hbs_wire.md)의 「P3-C2」, 엔진이 계획을 짓는 규칙은 [hbs_engine.md](hbs_engine.md)의 「P3-C2」다. 구현은 꾸러미 P3-N4이고 별도 검토를 받는다(안전). 꾸러미 P3-N3W가 `Method`의 갈래와 함께 아래 표(`intake`, `priority`의 `DispatchPriority::SessionStop`)를 넣었다. `Device`의 콜백과 세션 표는 아직 없다.

- **지금(P3-N3W).** 런타임은 묶음 E를 읽고 돌리지 않는다. `device.session_start`는 `unsupported`(안전 전용 장치는 `rejected`), `device.session_update`·`read`·`stop`은 `rejected`(모르는 id)이고 드라이버에 닿지 않는다. 세션 항목이 든 계획은 `SavedPlans::store`가 통째로 거절한다(`unsupported`): 항목의 `target`은 동작이 아니고, 항목을 빼고 저장하면 멈추지 않을 세션을 멈춘다고 답한 것이 된다. 앞에 저장한 계획과 판이 그대로 남고 `device.safe`와 EOF는 그것을 실행한다. `artifact_dir`이 든 호출은 `unsupported`, 표지 인자가 든 호출은 `rejected`다. 시험: `plans::a_plan_that_stops_a_session_is_refused_and_the_stored_plan_runs`, `serving::every_request_of_a_session_is_refused_before_the_driver`, `serving::a_plan_that_stops_a_session_leaves_the_stored_plan_to_safe_and_eof`, `serving::a_call_with_a_folder_or_a_marker_does_not_reach_the_driver`. P3-N4가 이 거절을 아래 규칙으로 바꾼다.

- **받는 칸과 처리 차례(2절에 더함).**

| Method | 받는 칸 | 처리 칸 | 제품 런타임의 소비 |
|---|---|---|---|
| DeviceSessionStart | Normal | Normal | 선언한 세션의 시작. 같은 id의 두 번째 시작과 `max_live`를 넘는 시작은 장비 IO 전에 `rejected` |
| DeviceSessionUpdate | Normal | Normal | 선언의 `update`에 든 인자의 갱신 |
| DeviceSessionRead | Normal | Normal | 상태와 선언 필드 |
| DeviceSessionStop | Normal | SessionStop | 세션의 정지 |
| DeviceSessionEvent | Normal | Normal | 반대 방향 메시지이므로 장치에 넘기지 않음 |

  처리 차례는 Safe < Kick < Flow < **SessionStop** < Normal < Log이다: 세션의 정지는 안전 다음, 일반 호출보다 앞이다(DRAFT-3 A3의 「정지는 `safe` 다음, `invoke`보다 앞」). 받는 칸을 새로 만들지 않는다. 이 차례는 `quality-rules.md` HB-18에도 적었다(수정 회차 1, 결정 14). 뒤에 좁힘(계약 변경 P3-C2A, ADR 0075): `SessionStop`은 기다리는 요청 가운데의 자리다. Kick과 Flow처럼 진행 중인 IO 곁에서 처리되지 않고, 진행 중인 IO와 기다리는 안전화를 앞지르지 않는다(아래 「P3-C2A」의 SO1, SO2).
- **세션 표(수정 회차 1, 판정 J206의 F1과 결정 10).** 런타임은 장치마다 그 프로세스가 받은 세션을 `session_id`로 지닌다(그 선언 이름, 끝점, 채널, 마지막 상태, 사건의 `seq`).
  - **넣는 때.** `device.session_start`를 받은 순간, 장비 IO 전에 넣는다(상태 「시작 중」). 「받은 순간」은 런타임이 그 시작을 처리하려고 꺼낸 순간이다: 기다리는 시작은 표에 없다(계약 변경 P3-C2A, 아래 「P3-C2A」의 SO5). 그래서 시작이 진행 중일 때 온 `device.safe`나 EOF도 그 세션 항목을 비켜 가지 않는다: 진행 중인 IO를 겹치지 않는 지금 규칙(3.1절: 유예, 취소)대로 시작이 끝나거나 취소된 뒤 그 세션을 멈춘다. 시작이 취소되어 드라이버가 세션이 섰는지 모르면 상태는 `unknown`이고 정지를 시도한다.
  - **빼는 때.** 정지의 답을 쓴 뒤(그 세션이 끝난 상태로), 또는 장치를 닫을 때(그 장치의 세션을 먼저 멈추고)다. 스스로 끝난 세션은 정지가 올 때까지 남는다(엔진이 범위 끝에 놓는다). 뺀 id를 다시 받으면 모르는 id다.
  - **이름의 유일함.** 같은 id가 표에 있는 동안 그 id의 시작은 `rejected`다. 한 연결의 수명 안에서 이름을 다시 쓰지 않는 것은 호스트의 몫이다(엔진의 세션 일련은 엔진의 세션 전체에서 이어 센다, `hbs_engine.md`의 「P3-C2」).
  - **상한.** 장치마다 `SESSIONS_MAX` = 64(코드 상수, P3-N4가 3.3절의 상한 목록에 더한다. 구독 8, 안전 항목 128과 같은 결의 수이고 측정 근거는 없다). 세는 것은 표에 든 세션(시작 중, 도는 것, 끝났지만 정지를 아직 받지 않은 것)이다. 넘는 시작은 `rejected`다. 엔진의 안전 계획 상한(`SAFE_PLAN_ENTRIES_MAX` 128)이 먼저 걸리면 그 시작은 엔진이 보내지 않는다.
- **사건.** 드라이버가 세션의 상태 변화를 런타임에 알리고(출력 큐의 손실 없는 항목, `DriverOutput`의 갈래), 런타임이 `seq`를 매겨 `device.session_event`로 쓴다. 손실 없는 항목이므로 넘치면 지금처럼 연결 실패이고 저장 계획을 실행한다(1절). 뒤에 고침(계약 변경 P3-C2A): 한 세션의 사건은 하나이고 런타임은 세션마다 그 자리를 출력 큐 밖에 지닌다(`hbs_link.md`의 「P3-C2A」의 SE).
- **안전 계획의 세션 항목(3.1절에 더함).** `validate_safe_plan`은 `session_id`가 있는 항목의 `target`이 그 끝점 타입이 선언한 세션인지 본다(장비 IO 없음). 아직 시작하지 않은 id도 받는다: 엔진은 시작 전에 저장한다. 실행할 때 세션 항목은 그 id의 세션을 멈추고, 그 프로세스에 그 id가 없으면 아무것도 보내지 않는다. 실행 차례(시작 지연, 연 차례, 항목 차례)는 그대로이고 엔진이 세션 항목을 먼저 쓴다.
- **`device.safe`의 답.** 동작 항목은 지금처럼 `channels`, 세션 항목은 `sessions`(`commanded`, 그 뒤의 `state`, 시도한 정지가 끝나지 않았을 때만 `reason`)다. 이미 끝난 세션은 `commanded: false`와 그 끝 상태, 모르는 id는 `commanded: false`와 `unknown`이다.
- **EOF와 전송 실패(3.2절에 더함).** 같은 저장 계획을 같은 실행기로 실행하므로 세션 항목이 먼저 멈춘다. 일지의 줄을 더한다:

```text
hbs-adapter: eof-safe <장치> <차례> session <session_id> stopped
hbs-adapter: eof-safe <장치> <차례> session <session_id> not commanded (<이유>): <상세>
hbs-adapter: eof-safe <장치> <차례> session <session_id> not live <상태>
```

  `not live`는 이미 끝났거나(그 끝 상태) 이 프로세스가 모르는(`unknown`) id다. 장비에 사는 세션은 그 다음의 `stopped_by` 동작 항목이 핸들 없이 멈춘다. 어댑터에 사는 세션은 프로세스가 끝나면 함께 끝난다.
- **safe_only(4절에 더함).** 안전 전용 연결은 세션 항목이 든 계획을 저장하고 실행한다(다시 연 프로세스는 그 id를 모르므로 `not live unknown`이고, `stopped_by` 동작이 장비의 세션을 멈춘다). `device.session_start`, `update`, `read`는 장비 IO 전에 `rejected`다. `device.session_stop`은 모르는 id라 `rejected`다.
- **아티팩트.** 런타임은 `artifact_dir`을 드라이버에 넘기고 그 안을 읽지 않는다. 드라이버가 낸 보고(이름, 크기, 다이제스트)를 답에 싣는다. 선언 밖의 이름은 드라이버의 잘못이고 런타임은 그 보고를 고치지 않는다(호스트가 알아듣지 못함으로 받는다).
- **비밀.** 런타임과 드라이버는 받은 비밀의 값을 stderr와 `log`에 쓰지 않는다. 쓰더라도 호스트가 그 줄을 가린다(`hbs_wire.md`의 「P3-C2」의 가림). 팩 프로세스로부터의 보호는 하지 않는다(ADR 0062 결정 6).
- **시험(P3-N4).** `hbs-adapter-rig`에 세션 사례(시작, 사건, EOF에서 세션 먼저, 모르는 id의 `not live`, safe_only의 거부)를 더하고 일지의 손 기준에 위 줄을 더한다(`fixtures/s3/adapter/rig-journal.cases`의 판을 올리는 것은 그 꾸러미의 지시가 허락할 때). 세션이 사는 중의 EOF와 safe-only 재시작 뒤의 정지는 적합성의 필수 벡터이고 P3-C3이 쓴다.

## P3-C2A · 세션의 정지와 안전화의 차례 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 어댑터 런타임 몫이고 이 규칙(SO)의 주인은 이 절이다. 「P3-C2」의 처리 차례와 세션 표를 글자로 정한다. 계약만 있고 구현은 어댑터와 링크의 조각이다(별도 검토: 안전). 지금(P3-N3W)의 `dispatch`는 일반 요청보다 앞선 처리 칸의 메시지를 진행 중인 IO와 기다리는 안전화가 있어도 내준다: 세션의 정지에 장비 IO를 붙이는 조각이 같은 변경에서 아래 차례로 바꾼다.

「진행 중인 IO」는 IO 작업자가 하고 있는 일 하나, 「기다리는 요청」은 받았고 아직 IO 작업자에 넘기지 않은 요청, 「안전 실행」은 저장한 계획을 실행하는 일(`device.safe` 하나, 또는 연결의 끝이 부른 것)이다.

- **SO1(세션의 요청은 IO 작업자의 일이다).** 세션의 시작, 갱신, 읽기, 정지의 드라이버 콜백은 IO 작업자가 부른다(`DeviceControl`의 일이 아니다). 런타임은 진행 중인 IO가 끝나기 전에 다른 IO를 시작하지 않는다(3.1절). `device.session_stop`도 진행 중인 IO를 기다리고 그것의 취소를 청하지 않는다. kick, cancel과 credit, `tunnel.read`만 지금처럼 그 곁에서 처리된다.
- **SO2(고르는 차례).** IO 작업자가 비면 런타임은 연결의 끝이 부른 안전 실행, 기다리는 `device.safe`(받은 차례), 기다리는 `device.session_stop`(받은 차례), 그 밖의 기다리는 요청(받은 차례)의 차례로 고른다. 그래서 기다리는 안전화가 있으면 어떤 세션의 요청도 그보다 먼저 장비에 닿지 않고, 정지는 다른 일반 요청보다 먼저 닿는다. 처리 칸 `SessionStop`은 이 셋째 자리의 이름이다.
- **SO3(안전화가 온 때의 진행 중인 세션 호출).** 3.1절의 취소 규칙을 `device.invoke`처럼 받는다: 그 호출의 `call`로 독립 `control.cancel`을 청하고 유예는 그 세션의 끝점과 채널에 저장된 것이다(엔진은 세션의 호출에 유예를 저장하지 않는다). 정지가 진행 중이어도 같다. 그 호출이 돌아온 뒤 안전 실행의 세션 항목이 그 세션을 멈춘다.
- **SO4(앞질린 시작과 갱신은 실행하지 않는다).** 그 장치의 `device.safe`의 답(오류 답이어도 같다)을 쓰기 전에 받았고 아직 IO 작업자에 넘기지 않은 `device.session_start`와 `device.session_update`는 장비에 닿지 않고, 그 안전의 답 뒤에 받은 차례대로 오류 `not_sent`로 답한다. 기다리는 `device.session_start`보다 같은 `session_id`의 정지가 먼저 처리되면 그 정지는 `rejected`(모르는 id)이고 그 시작은 `not_sent`다. `device.session_read`는 앞질려도 실행한다(관찰이다).
- **SO5(세션 표에 넣는 때).** 런타임은 `device.session_start`를 처리하려고 꺼낸 순간(IO 작업자에 넘기기 전)에 그 id를 표에 넣는다. 「P3-C2」의 「받은 순간」을 이렇게 읽는다. 기다리는 시작의 id는 표에 없다: 안전 실행의 그 세션 항목은 아무것도 보내지 않고 `commanded: false`, `state: unknown`이다.
- **SO6(정지의 답은 표의 상태다. 안전 실행 뒤에도 같다).** 표의 세션이 이미 끝났으면(`stopped`, `finished`, `failed`: 안전 실행이 멈췄거나 스스로 끝났다) 장비에 정지를 다시 지령하지 않고 `outcome: done`과 그 끝 상태(선언했으면 `artifacts`)로 답한 뒤 표에서 뺀다. `running`이나 `unknown`이면 정지를 한다: 안전 실행 뒤라는 것만으로 거절하지 않는다. 표에 없는 id는 지금처럼 `rejected`다.
- **SO7(연결의 끝).** stdin EOF와 전송 실패에서 기다리던 세션 요청은 실행하지 않는다(지금 규칙: 끝내는 중에는 요청을 받지 않는다). 저장 계획이 한 번 실행되어 세션 항목이 세션을 멈춘다.
- **SO8(safe_only).** 「P3-C2」 그대로다.
- **SO9(세션 항목의 몫, 3.1절에 더함).** 안전 실행(`device.safe`와 연결의 끝 모두)이 세션 항목에 주는 기한은 그 항목을 시작하는 순간의 남은 구간(그 안전 요청의 기한이나 EOF 종료 기한까지)을 그 실행이 아직 시도하지 않은 항목의 수(그 항목을 포함해 세션 항목과 동작 항목 모두)로 나눈 몫이다. 정지가 그 기한 안에 끝나지 않으면 드라이버는 그 기한에 까닭과 함께 돌아오고(`safe_item`의 기한과 같은 약속), 런타임은 그 항목을 그 결과로 끝내고 다음 항목으로 간다. 쓰지 않은 몫은 남은 구간에 남고 다음 세션 항목의 몫은 그때 다시 센다. 몫이 0이면(남은 구간이 없다) 그 항목을 시작하지 않고(`commanded: false`, 런타임이 지닌 상태, `reason`의 `kind`는 `io`), 0보다 크면 아무리 짧아도 그 몫 그대로 준다: 최소 기한을 지어내지 않는다. 동작 항목의 기한은 지금 그대로 남은 구간이다. 그래서 멈추지 않는 세션 하나가 채널의 안전 동작을 시작조차 못 하게 하지 않는다(받아 줄 사다리가 없는 stdin EOF에서도). 받은 기한에 돌아오지 않는 드라이버는 지금과 같은 이름 붙은 한계다(3.1절).
- **세션 사건을 보내는 쪽.** 한 세션의 사건은 하나다. 런타임은 표의 세션마다 그 사건 하나의 자리를 드라이버 출력 큐 밖에 지니고 보내는 큐에 자리가 날 때 쓴다(`hbs_link.md`의 「P3-C2A」의 SE).
- **안전화가 세션 때문에 늦어지는 길.** 요청으로 온 세션의 일은 진행 중인 IO 하나만큼만 안전 실행의 시작을 늦추고 그 한도는 다른 호출과 같다(SO2, SO3). 안전 실행 안에서 세션 항목이 쓰는 것은 SO9의 몫까지다.
- **손 사례.** `fixtures/s15/bundle_e/stop-order.cases`(사례 스물): 정지, 안전화, 진행 중인 IO가 겹치는 차례마다 장비에 닿는 명령과 답(열넷), 안전 실행이 항목마다 주는 기한(시각이 든 여섯, SO9). 이 꾸러미는 시험을 더하지 않았다. 구현 조각이 `hbs-adapter-rig`의 사건과 주입한 시계로 옮긴다.
