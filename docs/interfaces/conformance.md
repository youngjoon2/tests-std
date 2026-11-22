# 적합성 벡터와 판정 (계약 34c)

소유 크레이트는 hbs_link다. 런타임은 hbs_adapter(34r), 기술 파일 구조/템플릿은 hbs_bench(35), 바이트 드라이버는 hbs_driver_std다. hbs_link와 CLI는 adapter나 driver_std를 링크하지 않는다. S3-C2b b1은 표면과 판정 계약, C3b e는 벡터 데이터·복호와 표준 바이트 기대, C3b f는 데모, N6c는 실행 본문이다. 현재 실행·판정 함수는 NotInThisStage이며 통과나 수준을 만들어내지 않는다.

## 1. 표면과 격리

Vector는 id, TypeId, Capability, 순서 있는 VectorStep을 가진다. Invoke는 Verb/Reading 구분, 선언된 member와 타입 있는 인자를 가진다. StoreSafePlan은 판과 명시한 항목을 가진다. 나머지 단계는 열기·안전화·취소·kick·health·구독·credit·장벽·EOF 세 경우·바이트 기대·답 원문 기대·닫기다. 구체 자료 문법과 단계별 기대는 C3b e가 이 문서를 넓혀 고정한다. 이름에서 장비 뜻이나 안전 동작을 짓지 않는다.

decode_vectors(text)는 벡터 목록을 준다. ConformanceSession::open(ConformanceRequest), run()은 실제 드라이버 프로세스와 메모리의 [sim] 바이트 상대를 연결한다. 요청은 제품 실행 파일/팩 폴더, ConformanceKey, 이미 복호한 Descriptor 값과 벡터다. 실제 포트 주소·장비 설정·TransportAddress는 받지 않는다. 제품 실행 파일 경로는 호스트가 설치 목록으로 확인한 값이다. 기술 파일 팩은 허용 전에도 이 시험을 할 수 있다. 코드 팩은 별도의 허용 없이는 실행하지 않는다(코드 팩은 5단계).

드라이버를 터널 전송으로만 열고, 받은 바이트는 일지에 적는다. 비공개 TunnelCall은 터널 내부에서만 만들며 외부 이름·생성자·주소 입력이 없다. 이 호출은 일반 장비 연결이나 가드 우회에 재사용할 수 없다. 실행 연결과 달리 tunnel.write는 Normal로 받아 잃지 않는다. EOF도 SafeOnEof와 기한을 사용한다.

## 2. 판정과 다이제스트

ConformanceKey는 pack id, version, 현재 pack_digest, driver id다. 팩 digest는 매니페스트 files의 기술 파일·타입·관련 자료를 덮는 기존 팩 해시다. 다른 digest의 결과를 현재 증거로 쓰지 않는다. 실행 결과를 run.jsonl로 만들지 않고 CLI가 PC 저장소의 같은 키에 능력별 결과를 저장한다.

Capability는 기존 기록의 Base, Group(Name), SafetyEof다. CapabilityLevel은 기존 VerificationLevel을 재사용하며 Declared / SelfSimulated 두 값뿐이다. 고정 문구는 `선언됨` / `자기 시뮬레이션과 일치`다. 실장비 읽기/동작·안전 검증이나 `--require verified` 충족을 뜻하지 않는다. 저장소의 SelfSimulation과 기록의 SelfSimulated는 같은 두 번째 수준으로 호스트가 명시적으로 대응한다.

judge(key, vectors, failures)는 ConformanceReport를 준다. 보고에는 key, Verdict(Passed=`passed`, Failed=`failed`), 능력별 수준, 실패한 vector id/0부터 세는 step/원인/송신·수신 원문 바이트가 있다. 필수 벡터 하나라도 실패하거나 누락되면 그 능력은 Declared다. 빈 벡터·실행하지 않은 단계·알 수 없는 결과는 통과가 아니다. 해당 능력의 모든 필수 벡터를 실행해 통과했을 때만 SelfSimulated다. 전체 판정은 하나라도 실패하면 Failed다. C3b e가 SafetyEof 필수 벡터를 명시한다. 현재 해시로 이 능력이 통과하지 않으면 엔진은 observe를 넘는 무장을 거부한다(HB-27).

## 3. 독립성과 이름 붙은 한계

L-CONF-PARSER: [sim] 상대와 드라이버는 hbs_bench의 템플릿 문법 해석기를 공유한다. 같은 문법 파서 결함이 양쪽에 비칠 수 있다. 상대는 드라이버의 요청 인코더와 응답 파서를 부르지 않는다. C3b e의 표준 바이트 기대값은 제품이 독립적으로 손으로 쓰고 규격과 절을 적는다. 통과는 그 기대와 자기 시뮬레이션의 일치만 뜻한다.

벡터는 제품 데이터 `conformance/<type>@<major>.vectors`, 첫 줄 `hbs-vectors 1`이며 hbs_link가 싣는다. 공통 몫은 `common.vectors`다. EOF 한가함·막힌 호출·중단 불가 호출, 안전 계획, 신원 질의/열기의 sent, 기한·취소·스트림·오류·프로토콜 판을 실제 프로세스로 확인할 행은 N6c/GATE가 채운다. 실제 COM/HID/DLL/장비/바깥 네트워크는 열지 않는다.

## 4. 벡터 자료 판 1 (C3b e)

UTF-8/LF, 끝 LF 필수다. 빈 줄과 첫 글자가 `#`인 줄만 주석이다. 그 밖의 줄은 `|`로 칸을 나눈다. 공백 제거·탈출·인용·모르는 줄 건너뛰기는 없다. 값 안의 `|`/CR/LF는 이 자료 판에 없고 필요하면 별도 계약 변경이다. 파일 256 KiB, 벡터 128개, 벡터당 단계 512개가 상한이다. 빈 목록·빈 벡터·겹친 id·덜 닫힌 벡터·모르는 단계·나쁜 값·상한 초과는 InvalidVector이며 1부터 세는 줄과 이유를 남긴다.

`vector|id|type@major|capability|template`로 열고 `end`로 닫는다. capability는 `base`, `safety_eof`, `group:<선언 이름>`이다. template은 `*`(모든 기술 파일) 또는 손 바이트가 적용되는 드라이버의 정확한 id다. 이름으로 프레이밍이나 타입 뜻을 추론하지 않는다. `builtin_vectors(kind)`는 common의 타입 칸에만 `@TYPE@`을 주어진 TypeId로 치환하고, supply@1/relay@1의 별도 표를 덧붙인다. 외부 팩 타입도 같은 common을 받는다. 그룹마다 공통 declarations 벡터를 해당 Group으로 복제하는 것은 실행 준비의 몫이다.

| 줄 | 뜻 |
|---|---|
| `handshake|판` | 새 프로세스의 정확한 protocol 판. 999 거부는 protocol_mismatch 기대와 묶는다 |
| `open`, `check-open`, `close` | 터널 열기, identify 선언만 썼으며 sent/신원 응답이 실제 일지와 같은지 검사, 닫기 |
| `declarations` | 이 타입/능력의 실제 선언으로 차례를 짓는다. 5절의 독립 기대를 사용한다 |
| `invoke|verb 또는 reading|멤버` | 선언한 멤버 호출. 다른 종류나 존재하지 않는 이름은 실행 준비 오류 |
| `arg|이름|타입|값` | 바로 앞 invoke에 인자를 더한다. 같은 이름은 거부. quantity는 제품 단위 표의 `12 V`, int/bool/word/text/bytes/address는 명시한 값. bytes는 두 자리 hex와 공백, address는 u64 십진수 |
| `safe-plan|판`, `entry|채널|안전 verb|delay_ms|grace_ms` | 명시한 계획과 항목. entry는 바로 앞 계획에 붙고 채널 중복/빈 채널은 거부 |
| `safe-declared|판` | 열린 채널과 타입의 고정/위치별 안전 선언으로 계획을 만든다. 모든 위치를 별도로 확인한다. 안전 없는 타입은 명시한 빈 계획과 그 사실을 확인한다 |
| `safe`, `cancel`, `kick`, `health` | 동일한 이름의 장비 제어. 미선언 kick/health는 제공 안 됨을 검사하며 정상으로 채우지 않는다 |
| `subscribe|멤버`, `credit`, `mark` | 선언 스트림, credit 한도와 장벽 경계 검사 |
| `eof-idle`, `eof-blocked`, `eof-noninterruptible` | 한가함/터널 응답을 보류한 호출/유예 있는 호출에서 stdin을 닫는다. 저장한 마지막 계획의 바이트와 유예·자체 종료 기한을 독립 일지로 확인한다 |
| `bytes|hex 바이트|근거` | 직전 동작 하나가 낸 전체 바이트(명시한 OPC 포함). 앞 열기나 다음 호출의 바이트를 섞지 않는다. 비거나 근거 없는 기대는 거부 |
| `reply|원문`, `error|종류` | 직전 응답의 원문 또는 타입 있는 오류. 모르는 오류 종류는 거부 |
| `twin` | 직전 읽기, 또는 safe 뒤 선언된 확인 읽기를 독립 타입 쌍둥이 값과 비교 |
| `format|이유` | 쌍둥이 값 없는 읽기의 명시적인 형식 검사. 값 일치로 보고하지 않는다 |

bytes와 twin은 같은 직전 호출의 서로 다른 관찰이다. bytes가 읽기의 답을 덮어쓰지 않는다. 각 벡터는 새 프로세스/초기 상태에서 시작하며 이전 벡터의 상태로 통과하지 않는다. template이 다른 표는 그 드라이버의 필수 집합에 속하지 않지만, 적용되는 표를 실행 중 생략하면 실패다.

## 5. 필수 집합과 독립 값

Base는 declared_base, protocol_refusal 및 일치하는 template의 손 바이트 벡터다. Group은 그 그룹의 선언된 동작·읽기·스트림을 모두 덮는 declarations다. SafetyEof는 safe_explicit, safe_eof_idle, safe_eof_blocked, safe_eof_noninterruptible 전부다. 하나만 누락되어도 SelfSimulated가 될 수 없다. EOF는 답이 없으므로 어댑터 성공 응답을 기대값으로 대신 쓰지 않는다. 저장 계획의 바이트·순서·마지막 판·유예와 종료를 관찰한다. 유예 사례는 터널의 응답을 사건 장벽으로 붙잡고 명시한 grace를 주며 실제 장비를 중단 불가하다고 선언하지 않는다.

타입 이름에 분기해 안전 verb나 확인 읽기를 만들지 않는다. 선택한 타입의 verb/reading/stream, confirmed_by, safe의 선언이 원천이다. 동작 뒤의 확인 읽기와 그 타입의 읽기를 실제 드라이버와 **독립 타입 쌍둥이**에 같은 차례·인자로 보내 비교한다. 쌍둥이 값은 hbs-sim.exe의 기존 타입 쌍둥이 경로에서 얻으며 [sim] 상대나 driver_std가 계산하지 않는다. 실행 준비가 선택 타입/인자/그룹과 설치 simulator 경로를 값으로 공급하는 세부 표면은 N6c가 이 계약을 유지하며 채운다(두 크레이트에 새로운 의존 간선을 더하지 않는다). 쌍둥이가 없는 읽기는 그 원인을 결과에 `형식만 본다`로 남기고 타입·필드·원천 상한·원문만 검사한다. 이 제외는 해당 읽기에 한정하며 안전/EOF 벡터 생략을 허용하지 않는다.

선택 인자는 타입의 명시한 default, range 안의 결정적 대표값, 선언 enum 순서에서 만들고 출처를 보고한다. 값을 만들 수 없는 종류는 실패/쓸 수 없음이지 0·통과가 아니다. 바이트 전송 기한 초과, 취소 뒤 재송신 없음, 잘못된 응답의 원문, 스트림 credit/mark는 공통 declarations의 실행 검사다. 이것들의 기한은 코드 상수와 기술 파일 reply_timeout이며 새 설정은 없다.

## 6. 실리는 템플릿과 표준 기대

설치 `templates/<이름>/`의 네 팩은 발견 자리 밖에 있고 레지스트리/std digest에 들지 않는다. 모두 `템플릿(미검증)`이며 각 파일 머리에 표준과 지은 값을 가른다. 파일 및 pack digest 기준은 `fixtures/s3/digests/conformance.txt`다. 파일 SHA와 pack의 정렬된 `file <path> sha256:...` 줄 SHA를 독립 SHA-256으로 적었다. 기준 바이트는 드라이버 코덱 출력으로 만들지 않았다.

| 템플릿 | 표준인 몫 | 지은 몫 |
|---|---|---|
| scpi_supply | [SCPI-99](https://www.ivifoundation.org/downloads/SCPI/scpi-99.pdf) vol.1 4.1.3.4/4.1.3.6의 IEEE 공통 질의; vol.3 7.1.2.1/7.1.2.2/7.2.1.1의 출력·설정·측정 명령 | 단일 채널 1, 예제 범위, timeout, 가짜 신원, 이상적인 무부하 모델 |
| modbus_relay | [Application V1.1b3](https://www.modbus.org/file/secure/modbusprotocolspecification.pdf) 6.1/6.5의 기능·PDU; [Serial V1.02](https://www.modbus.org/file/secure/modbusoverserial.pdf) 2.5.1/2.5.1.2/6.2.2의 RTU·CRC | 채널 0→코일 0, 손 세션의 device.open.unit = 1(기본값 아님), 통신 설정과 timeout, 접점 모델 |
| ascii_relay | 설계 14장의 예제 문법이며 장비 표준 아님 | 명령·응답·채널 1..8·전송·접점 모델 전부 |
| hex_relay | 장비 표준 없음 | 프레임·채널 0..7·응답·sum8 전부 |

바이트 기대 줄마다 규격과 절 또는 `Invented`를 적는다. RTU의 선택 unit/coil이 포함된 전체 프레임은 그 선택을 전제로 규격 인코딩을 검사하는 값이며 해당 주소 대응이 규격이라는 뜻이 아니다. 템플릿의 통과는 실장비 검증 수준을 높이지 않는다.

거부 팩은 `fixtures/s3/conformance/malformed`(기술 파일 template-syntax, 프로세스 시작 전 거부), `wrong_sim`(문법/타입은 맞지만 close 뒤 state가 독립 쌍둥이와 어긋남)이다. `refusals.cases`가 기대 단계·원인을 고정한다. C3b e는 자료와 복호/타입 검사를 확인하고 실제 실패 벡터/원문 보고는 N6c/N6가 확인한다.
