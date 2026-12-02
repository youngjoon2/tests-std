# 적합성 벡터와 판정 (계약 34c)

소유 크레이트는 hbs_link다. 런타임은 hbs_adapter(34r), 기술 파일 구조/템플릿은 hbs_bench(35), 바이트 드라이버는 hbs_driver_std다. hbs_link와 CLI는 adapter나 driver_std를 링크하지 않는다. S3-C2b b1은 표면과 판정 계약, C3b e는 벡터 데이터·복호와 표준 바이트 기대, C3b f는 데모, N6c는 실행과 판정 본문이다.

## 1. 표면과 격리

Vector는 id, TypeId, Capability, 순서 있는 VectorStep을 가진다. Invoke는 Verb/Reading 구분, 선언된 member와 타입 있는 인자를 가진다. StoreSafePlan은 판과 명시한 항목을 가진다. 나머지 단계는 열기·안전화·취소·kick·health·구독·credit·장벽·EOF 세 경우·바이트 기대·답 원문 기대·닫기다. 구체 자료 문법과 단계별 기대는 C3b e가 이 문서를 넓혀 고정한다. 이름에서 장비 뜻이나 안전 동작을 짓지 않는다.

decode_vectors(text)는 벡터 목록을 준다. ConformanceSession::open(ConformanceRequest), run()은 실제 드라이버 프로세스와 메모리의 [sim] 바이트 상대를 연결한다. 요청은 제품 실행 파일/팩 폴더, ConformanceKey, 이미 복호한 Descriptor 값과 벡터다. 실제 포트 주소·장비 설정·TransportAddress는 받지 않는다. 제품 실행 파일 경로는 호스트가 설치 목록으로 확인한 값이다. 기술 파일 팩은 허용 전에도 이 시험을 할 수 있다. 코드 팩은 별도의 허용 없이는 실행하지 않는다(코드 팩은 5단계).

드라이버를 터널 전송으로만 열고, 받은 바이트는 일지에 적는다. 비공개 TunnelCall은 터널 내부에서만 만들며 외부 이름·생성자·주소 입력이 없다. 이 호출은 일반 장비 연결이나 가드 우회에 재사용할 수 없다. 실행 연결과 달리 tunnel.write는 Normal로 받아 잃지 않는다. EOF도 SafeOnEof와 기한을 사용한다.

## 2. 판정과 다이제스트

ConformanceKey는 pack id, version, 현재 pack_digest, driver id다. 팩 digest는 매니페스트 files의 기술 파일·타입·관련 자료를 덮는 기존 팩 해시다. 다른 digest의 결과를 현재 증거로 쓰지 않는다. 실행 결과를 run.jsonl로 만들지 않고 CLI가 PC 저장소의 같은 키에 능력별 결과를 저장한다.

Capability는 기존 기록의 Base, Group(Name), SafetyEof다. CapabilityLevel은 기존 VerificationLevel을 재사용하며 Declared / SelfSimulated 두 값뿐이다. 고정 문구는 영어와 한국어의 짝이다: `Declared` / `선언됨`, `Matches own simulation` / `자기 시뮬레이션과 일치`(판단 D-17, ux 3절). `hbs_link::conformance::level_text_in(level, lang)`이 고른 언어의 문구를 주고, `level_text`는 명령줄이 고른 언어를 쓴다. 적합성 결과의 노트(`형식만 본다` / `Form only`, `제공 안 됨` / `Not provided`와 그 본문)도 고른 언어 하나다. 실패의 원인 글(`StepFailure`의 `detail.text`), 바이트 상대의 거부 글(`peer: …` / `상대: …`), 실행 준비·판정·벡터 자료의 거부 글(`InvalidVector`의 `detail`)도 같은 고른 언어 하나다(뒤에 바뀜: FU-ENG, main `6ca81d7`. 전에는 영어만이었다). 두 언어의 글은 `hbs_schema::human_format!`의 제품 틀 둘로 짓고 팩·장비·전송의 값은 그대로 넣는다. 원인의 종류(`detail.kind`의 `conformance_failed`, `not_executed`), 전송 낱말(`outcome_unknown`, `rejected`, 오류 종류), 드라이버와 시뮬레이터가 답에 실은 원문은 언어와 상관없이 그대로다. 선택 출처(`Selection::source`)는 제품의 영어 철자 그대로이고 노트가 그것을 고른 언어의 글로 보인다. 이 글들은 PC 저장소에 쓰지 않는다(저장하는 것은 능력별 수준뿐이다). 시험: `hbs_link`의 `conformance::runner::tests`(고른 언어가 없는 영어의 `a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison`, 한국어의 `the_failure_of_a_wrong_byte_peer_state_reads_in_korean_when_korean_is_selected`), `conformance::peer_tests::modbus`(상대의 거부 원인, 한국어와 영어), `hbs_cli`의 `tests/fx_conf`(`hbs pack test`의 실패 줄, 한국어와 영어). 적합성 연결은 제품 링크와 같은 칸에 쓴다: `device.cancel`과 credit은 flow 칸이다(`hbs_link::session::lane`, FR-FNB-20). 실장비 읽기/동작·안전 검증이나 `--require verified` 충족을 뜻하지 않는다. 저장소의 SelfSimulation과 기록의 SelfSimulated는 같은 두 번째 수준으로 호스트가 명시적으로 대응한다.

judge(key, vectors, results)는 ConformanceReport를 준다. VectorResult는 정확한 벡터, 실행을 끝낸 단계 수, 실패와 주석이다. 실패 목록만으로 실행을 입증하지 않는다. 보고에는 key, Verdict(Passed=`passed`, Failed=`failed`), 능력별 수준, 실패한 타입/능력/vector id/0부터 세는 step/원인/송신·수신 원문 바이트와 단계별 주석이 있다. 필수 벡터 하나라도 실패하거나 누락되면 그 능력은 Declared다. 빈 벡터·실행하지 않은 단계·알 수 없는 결과는 통과가 아니다. 해당 능력의 모든 필수 벡터를 실행해 통과했을 때만 SelfSimulated다. 전체 판정은 하나라도 실패하면 Failed다. C3b e가 SafetyEof 필수 벡터를 명시한다. 현재 해시로 이 능력이 통과하지 않으면 엔진은 observe를 넘는 무장을 거부한다(HB-27).

### 꾸러미 FU3-ENG: 실패 글 안의 다른 크레이트의 값

2절의 실패 글(`StepFailure`의 `detail.text`), 상대의 거부 글, 실행 준비·벡터 자료의 거부 글에 다른 크레이트 값의 `Debug` 꼴이 들지 않는다(handover 3.4 「FU-ENG 남은 것 3」). 앞에는 `hbs_rpc` 오류의 `to_string()`(그 안의 종류도 `Debug` 꼴)과 전송 복호 오류의 `{:?}`가 그대로 들었다.

- `hbs_rpc` 오류는 그 작업과 원문, 연결의 끝·응답 없음·프로세스의 끝·버린 수는 고른 언어의 글이고, 모두 `hbs_rpc`가 짓는다(`Error::said`, `EndReason::said` 들, `hbs_rpc.md`의 「사람이 읽는 글」, 수정 회차 F4).
- 전송의 부호화·복호 오류는 `WireError::message_in`, 값이 선언 타입으로 읽히지 않은 것은 `value_fault_in`(받은 원문), 양의 계산은 `quantity_fault_in`(두 차원, 수의 오류), 벡터 자료의 양은 `QuantityParseError::message_in`이다. 원문의 사실은 남는다(F5). 모르는 응답 필드는 이름을 `, `로 잇는다.
- 독립 쌍둥이와 다른 값은 `<이름>=<전송 철자>`를 `, `로 잇는다(`independent twin differs: expected …, actual …; received …`). 철자는 인자 노트와 같은 `Run::shown`이다.
- 원인의 종류, 전송 낱말, 드라이버와 시뮬레이터가 답에 실은 원문은 그대로다. 저장하는 것은 앞처럼 능력별 수준뿐이다.
- 시험: `hbs_link`의 `words::tests`, 2절의 시험(`independent twin differs`를 담는 실패 글), 대표 사례의 글(F6): 상대 레지스터의 양(`conformance_peer::modbus`의 `the_peers_register_spelling_and_expected_bytes_are_fx_fmts_hand_bytes`: `1 A`를 볼트 레지스터에 쓰면 `상대: 레지스터의 양: 차원이 다르다: current와 voltage`), 벡터 자료의 양(`vectors::a_quantity_the_vectors_cannot_read_is_said_in_words`: `vector line 5: Unknown unit missing`).

## 3. 독립성과 이름 붙은 한계

L-CONF-PARSER: [sim] 상대와 드라이버는 hbs_bench의 템플릿 문법 해석기와, 레지스터 자리의 배치 검사(`RegisterLayout::consistent`, FX-CONF)를 공유한다. 같은 해석기·검사의 결함이 양쪽에 비칠 수 있다. 상대는 드라이버의 요청 인코더와 응답 파서를 부르지 않는다. C3b e의 표준 바이트 기대값은 제품이 독립적으로 손으로 쓰고 규격과 절을 적는다. 통과는 그 기대와 자기 시뮬레이션의 일치만 뜻한다.

벡터는 제품 데이터 `conformance/<type>@<major>.vectors`, 첫 줄 `hbs-vectors 1`이며 hbs_link가 싣는다. 공통 몫은 `common.vectors`다. EOF 한가함·막힌 호출·중단 불가 호출, 안전 계획, 신원 질의/열기의 sent, 기한·취소·스트림·오류·프로토콜 판을 실제 프로세스로 확인할 행은 N6c/GATE가 채운다. 실제 COM/HID/DLL/장비/바깥 네트워크는 열지 않는다.

## 4. 벡터 자료 판 1 (C3b e)

UTF-8/LF, 끝 LF 필수다. 빈 줄과 첫 글자가 `#`인 줄만 주석이다. 그 밖의 줄은 `|`로 칸을 나눈다. 공백 제거·탈출·인용·모르는 줄 건너뛰기는 없다. 값 안의 `|`/CR/LF는 이 자료 판에 없고 필요하면 별도 계약 변경이다. 파일 256 KiB, 벡터 128개, 벡터당 단계 512개가 상한이다. 빈 목록·빈 벡터·겹친 id·덜 닫힌 벡터·모르는 단계·나쁜 값·상한 초과는 InvalidVector이며 1부터 세는 줄과 이유를 남긴다.

`vector|id|type@major|capability|template`로 열고 `end`로 닫는다. capability는 `base`, `safety_eof`, `group:<선언 이름>`이다. template은 `*`(모든 기술 파일) 또는 손 바이트가 적용되는 드라이버의 정확한 id다. 이름으로 프레이밍이나 타입 뜻을 추론하지 않는다. `builtin_vectors(kind)`는 common의 타입 칸에만 `@TYPE@`을 주어진 TypeId로 치환하고, supply@1/relay@1의 별도 표를 덧붙인다. 외부 팩 타입도 같은 common을 받는다. 그룹마다 공통 declarations 벡터를 해당 Group으로 복제하는 것은 실행 준비의 몫이다.

| 줄 | 뜻 |
|---|---|
| `handshake|판` | 새 프로세스의 정확한 protocol 판. 999 거부는 장비 오류 rejected 기대와 묶는다(제어 오류 protocol_mismatch와 구분) |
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

`modbus_tcp` 프레이밍의 기술 파일에는 공통 declarations의 오류 사례(`malformed`, `cancel`, `no_reply`)에 잘못된 답 둘이 더해진다(FX-CONF, [hbs_link.md](hbs_link.md) 「적합성 상대의 Modbus TCP와 레지스터」). 둘 다 막힌 읽기의 붙잡은 답에서만 짓는다. 사례마다 바이트 요청은 한 번만 나가야 하고(재송신 없음), 사례 뒤에 장비를 닫았다 다시 연다.

- `another_transaction`(다른 트랜잭션의 답): 붙잡은 답의 번호에 1을 더한 답(0xFFFF 다음은 0)이다. 결과는 원문을 담은 `outcome_unknown`이어야 하고, 그 뒤 정상 교환은 장비에 쓰기 전에 오류여야 한다(응답 대응 상실). 어기면 `an exchange after the answer to another transaction was not refused before its write` / `다른 트랜잭션의 답 뒤의 교환이 쓰기 전에 거부되지 않았다`로 실패한다.
- `exception`(예외 답): 요청의 기능 코드 + 0x80, 예외 코드 4의 답이다(Application Protocol V1.1b3 7). 결과는 `rejected`(장비의 거부)여야 하고, 다음 읽기가 자기 답을 읽어 독립 쌍둥이와 같아야 한다(응답 대응 유지). 어기면 `a Modbus TCP exception reply is not the device's refusal (outcome rejected)` / `Modbus TCP 예외 답이 장비의 거부(outcome rejected)가 아니다` 또는 `the exchange after a Modbus TCP exception reply did not read its own answer` / `Modbus TCP 예외 답 뒤의 교환이 자기 답을 읽지 못했다`로 실패한다.
- 두 사례가 규칙대로 끝나면 고른 언어 하나의 단계 노트가 남는다: `Modbus TCP answer to another transaction: outcome_unknown with its raw bytes; the next exchange was refused before its write` / `Modbus TCP 다른 트랜잭션의 답: 원문과 함께 outcome_unknown이고 다음 교환은 쓰기 전에 거부됐다`, `Modbus TCP exception reply: the device's refusal (outcome rejected); the next exchange read its own answer` / `Modbus TCP 예외 답: 장비의 거부(outcome rejected)이고 다음 교환은 자기 답을 읽었다`.
- `modbus_tcp`의 `malformed`(바이너리 프레임의 마지막 바이트를 뺀 답)는 MBAP 길이가 남은 바이트를 기다리게 하므로 기술 파일의 reply_timeout 뒤 원문을 담은 `outcome_unknown`이다. 장비의 거부(`rejected` 결과)는 실패 글에서 `the device refused the call (outcome rejected): <답 원문>` / `장비가 호출을 거부했다(outcome rejected): <답 원문>`으로 따로 이름 붙는다.
- 두 판정은 손으로 쓴 재생 드라이버 대화록 `fixtures/s9/conformance/tcp-*.transcript`(규칙을 지키는 드라이버 둘, 어기는 드라이버 셋, 독립 쌍둥이 하나)에 대고 본다. 실제 제품 드라이버의 통과 실행(`hbs_cli`의 `fx_conf`)은 두 노트로 두 사례가 돌았음을 본다. 실제 Modbus TCP 장비와 게이트웨이는 실장비 미검증이다.

## 6. 실리는 템플릿과 표준 기대

설치 `templates/<이름>/`의 기술 파일 템플릿 여덟 팩은 발견 자리 밖에 있고 레지스트리/std digest에 들지 않는다. 모두 `템플릿(미검증)`이며 각 파일 머리에 표준과 지은 값을 가른다. 현재 파일과 pack digest는 `fixtures/s4/transport/templates.digests` 판 3에 있다(뒤에 바뀜: 판 4, 아래, main `6ca81d7`). 3단계 당시의 바이트 기준은 `fixtures/s3/digests/conformance.txt`에 있다. 3단계 기준 판 2는 Modbus 국번의 원천을 바로잡은 판이다. 4단계 기준 판 2는 일곱 기술 파일의 명시적 템플릿 지정을 포함했고, 판 3은 여덟째 `templates/modbus_tcp_supply`의 두 파일과 팩을 더했다(FX-CONF, 파일 27, 팩 8). 판 4는 판 3까지 빠져 있던 `conformance/debugger@1.vectors`의 줄을 더했다(FU-ENG, 파일 28, 팩 8). 이제 `conformance/`의 벡터 파일 일곱이 모두 든다. 파일 SHA와 pack의 정렬된 `file <path> sha256:...` 줄 SHA를 독립 SHA-256으로 적었다. 기준 바이트는 드라이버 코덱 출력으로 만들지 않았다.

| 템플릿 | 표준인 몫 | 지은 몫 |
|---|---|---|
| scpi_supply | [SCPI-99](https://www.ivifoundation.org/downloads/SCPI/scpi-99.pdf) vol.1 4.1.3.4/4.1.3.6의 IEEE 공통 질의; vol.3 7.1.2.1/7.1.2.2/7.2.1.1의 출력·설정·측정 명령 | 단일 채널 1, 예제 범위, timeout, 가짜 신원, 이상적인 무부하 모델 |
| modbus_relay | [Application V1.1b3](https://www.modbus.org/file/secure/modbusprotocolspecification.pdf) 6.1/6.5의 기능·PDU; [Serial V1.02](https://www.modbus.org/file/secure/modbusoverserial.pdf) 2.5.1/2.5.1.2/6.2.2의 RTU·CRC | 채널 0→코일 0, 손 세션의 device.open.unit = 1(기본값 아님), 통신 설정과 timeout, 접점 모델 |
| ascii_relay | 설계 14장의 예제 문법이며 장비 표준 아님 | 명령·응답·채널 1..8·전송·접점 모델 전부 |
| hex_relay | 장비 표준 없음 | 프레임·채널 0..7·응답·sum8 전부 |
| slcan_can | ACCES의 고전 CAN 표준·확장 데이터, 원격 요청, O·C·f·CR·BEL | 예제의 115200 8N1, 250 ms, 자동 시작 꺼짐, 손 메모리 상대와 표본 |
| hid_relay | Ontrak ADU100 출력 ID 1과 7바이트 본문, 보고서 크기 | 예제 기한 250 ms, 메모리 접점 모델과 초기값 |
| scpi_serial_supply | SCPI 공통 질의와 출력·전압·전류 명령 | 시리얼 배선·포트 설정, 응답 기한과 이상적인 무부하 모델 |
| modbus_tcp_supply | [Application V1.1b3](https://www.modbus.org/file/secure/modbusprotocolspecification.pdf) 6.1/6.3/6.4/6.5/6.12의 기능·PDU와 7의 예외 답; Messaging on TCP/IP Implementation Guide V1.0b 3.1.3의 MBAP 머리 | 채널 1, 코일 0이 출력, holding 0x0000·0x0001이 전압 설정·전류 한계, input 0x0010·0x0011이 측정 전압·전류(각각 부호 없는 16비트 하나, 높은 바이트 먼저, 0.01 V·0.001 A), 250 ms timeout, 신원 질의 없음(`identify = "none"`), 유닛은 벤치 장비의 unit, 이상적인 무부하 모델. 실제 Modbus TCP 장비와 게이트웨이는 실장비 미검증 |

바이트 기대 줄마다 규격과 절 또는 `Invented`를 적는다. RTU의 선택 unit/coil이 포함된 전체 프레임은 그 선택을 전제로 규격 인코딩을 검사하는 값이며 해당 주소 대응이 규격이라는 뜻이 아니다. 템플릿의 통과는 실장비 검증 수준을 높이지 않는다.

거부 팩은 `fixtures/s3/conformance/malformed`(기술 파일 template-syntax, 프로세스 시작 전 거부), `wrong_sim`(문법/타입은 맞지만 close 뒤 state가 독립 쌍둥이와 어긋남)이다. `refusals.cases`가 기대 단계·원인을 고정한다. C3b e는 자료와 복호/타입 검사를 확인하고 실제 실패 벡터/원문 보고는 N6c/N6가 확인한다.

## 7. 실행 준비와 관찰 (N6c)

ConformanceRequest의 `descriptor_file`은 팩 매니페스트 기준 상대 파일이며 `declarations`는 검사된 선언의 투영이다. TypeCase는 타입, 채널 여부, 드라이버가 제공하는 그룹, 동작·읽기·스트림·안전 위치와 채널별 독립 쌍둥이 역할을 가진다. Parameter는 이름·타입·required·default·range의 스키마다. 실제 벤치의 설정이나 주소를 담지 않는다. settings/target도 이 스키마로 주며 선택기는 default, 포함 범위의 아래 끝, 선언 enum의 첫 낱말, bool 도메인의 false 순으로 고른다. 선택할 수 없는 선택 매개변수는 생략하고 필수 매개변수는 실패한다. 선택 출처와 값을 단계 주석에 적는다. RTU의 국번 1과 Modbus TCP의 유닛 1은 메모리 시험에서 명시한 대표값이며 장비 기본값이 아니다: 러너는 `modbus_rtu`와 `modbus_tcp` 장비를 모두 `device.open.unit = "1"`로 연다(FX-CONF, [hbs_link.md](hbs_link.md) 「적합성 상대의 Modbus TCP와 레지스터」). Modbus TCP에서 열기의 unit을 쓰지 않고 다른 값을 박은 드라이버는 상대의 유닛 검사에서 실패한다. 그러나 열기의 unit을 무시하고 1을 박은 드라이버는 이 시험이 잡지 못한다. RTU의 국번 1과 같은 한계다.

TwinSource는 설치된 simulator의 절대 경로, 해시를 붙인 Type/Units/Dut/Sim 입력의 절대 경로와 registry_digest다. 기존 `hbs-sim.exe --input`과 묶음 C를 사용한다. 타입마다 제공 그룹에 해당하는 required_vectors를 짓고 모든 필수 벡터의 정확한 내용을 검사한 뒤 프로세스를 연다. 선언하지 않은 타입·그룹이나 중복 결과로 수준을 만들 수 없다. 여러 타입이 같은 능력을 제공하면 모두 통과해야 그 능력이 SelfSimulated다.

바이트 상대는 채널마다 분리한 상태와 전체 요청의 유일한 매치를 사용한다. set과 capture는 답의 가지와 map까지 확인한 뒤 한 번에 반영한다. 응답에는 선언 상태만 쓰고 이름에서 값을 만들지 않는다. 프레이밍과 sum8/xor8/Modbus CRC는 드라이버 구현을 부르지 않고 계산한다. Modbus TCP의 MBAP 머리(트랜잭션 번호, 프로토콜, 길이, 유닛)와 `reg` 자리의 철자도 상대 자신의 계산이다(FX-CONF, [hbs_link.md](hbs_link.md) 「적합성 상대의 Modbus TCP와 레지스터」). 한 프레임 64 KiB, 채널 1024개, 템플릿 매치 작업 131072회·동시 후보 512개가 상한이며 넘으면 실패한다. 한 자식의 실제 송수신·알림·보류 일지는 1 MiB/4096항목이고 요청·종료의 호스트 상한은 각각 5 s다. 호출 deadline은 4 s로 하여 타입 있는 실패를 받을 여유를 둔다. 이들은 설정이 아닌 코드 상수다.

각 안전 위치를 새 프로세스에서 확인한다. 안전 verb 이외의 제공 동작으로 상태를 바꾼 뒤 명시한 안전화 및 EOF를 시험한다. EOF 직전 마지막 계획을 다시 저장하고 채널 순서를 뒤집어 앞 판을 잘못 쓰는 구현을 잡는다. EOF 뒤에는 stdin에 답을 넣을 수 없으므로 stdout의 실제 안전 명령과 순서·종료를 관찰하고, 그 명령이 바꾼 메모리 상대의 상태를 독립 쌍둥이 읽기와 견준다. 이 마지막 상태 질의는 모델 관찰이며 실제 EOF 뒤 송수신 일지에 넣지 않는다. 명시적 안전화는 채널별 commanded도 확인한다. 스트림은 선언한 [sim] 표본으로 필드·타입·출처·시계·credit·mark·stop을 검사하고 `형식만 본다`를 남긴다.

이름 붙은 한계: L-CONF-EOF-REPLY — stdin을 닫은 뒤 터널에 질의 답을 줄 수 없다. OPC/echo 확인을 받았다고 주장하지 않으며, 안전 명령 전에 error_drain 답을 요구하는 기술 파일은 EOF 안전 바이트를 입증하지 못해 SafetyEof가 Declared에 머문다. L-CONF-BLOCKING-READ — 제공된 level 읽기가 없는 타입은 응답을 보류할 선언된 호출을 선택할 수 없으므로 해당 기한·취소·EOF 막힘 벡터가 실패한다. L-CONF-STREAM-PARAM — device.subscribe에 인자 필드가 없어 필수 스트림 인자의 default가 없으면 시험할 수 없음으로 실패한다. 어느 한계도 필수 벡터를 생략하거나 통과로 바꾸지 않는다.

N6c 회귀 시험은 손으로 쓴 replay-driver/replay-twin 대화록과 replay.cases 판 1을 사용한다. 실제 프로세스의 요청 일지를 전체 대조하며, 같은 잘못된 상태를 바이트 상대와 드라이버 답에 넣어도 독립 쌍둥이에서 실패하는지, 정상 종료해도 안전 바이트가 없으면 실패하는지, 드라이버 응답 시계가 다르면 실패하는지 확인한다. 실리는 템플릿과 데모의 제품 실행 파일 전체 시험은 N6가 수행한다.

N6의 실제 실행으로 좁힌 기대: 미선언 health는 adapter 계약대로 이유가 있는 Unknown이며 장비 IO가 없어야 한다. protocol 999의 장비 오류는 Rejected다. protocol_mismatch는 엔진 제어 오류이며 장비 벡터에서 쓰지 않는다. 손 common.vectors와 digest 기준도 함께 고쳤다. 모든 템플릿과 demo는 실제 제품 드라이버 및 독립 simulator를 거쳐 검사한다.

L-CONF-EOF-REPLY에서도 저장된 모든 안전 명령 바이트·순서, 독립 쌍둥이 상태와 종료 0을 요구한다. stdin EOF 뒤 reply/OPC를 받을 수 없으면 명령 전송은 완료되고 확인 실패의 원문이 진단에 남는다. 전송 전 error_drain이 실패해 안전 명령이 빠지거나 종료 71 등 0 이외의 코드면 실패다. 명시적 safe는 제공한 응답과 별도 확인 읽기까지 검사한다.

Parameter.test_value는 호스트가 명시한 메모리 시험 자극이다. 기존 default/range/enum/bool 선택이 먼저이고, 필수 입력에 다른 선택 근거가 없을 때만 타입 검사를 거쳐 쓰고 출처를 보고한다. CLI의 수치 1 정책은 hbs_cli.md 22.9와 손 n6.cases에 적는다. 장비의 읽기값을 만드는 규칙이 아니다. SafePosition.verb=None은 타입이 명시한 아무 동작도 하지 않는 안전 위치이며, 그 위치를 시험에서 지우지 않고 빈 계획 기여로 유지한다. close/open으로 통신 오염을 풀 때 독립 쌍둥이 상태는 유지하며, 역할을 같은 simulator 세션에서 중복해서 열지 않는다. mark는 credit을 만들지 않으므로 보류 표본을 시험할 때 필요한 credit을 먼저 준 뒤 장벽을 확인한다.

## 5단계 계약 34c · 허용한 실행 드라이버와 독립 메모리 상대

실행 드라이버의 `[[driver]]`에서 선택 표 `test_peer`는 계약 35의 기술 파일 본문을 매니페스트 안에 둔다. 적합성의 바이트 상대·프레이밍·선언된 채널과 비교 기대값을 제공한다. 기술 파일 드라이버는 기존 기술 파일을 사용한다. 같은 드라이버에 둘을 선언하면 키 충돌이다. 코드를 적재해 기댓값을 만들지 않는다. 표가 없는 실행 드라이버의 터널 적합성은 이유와 함께 사용할 수 없다. 이 표는 벤치 장비 설정이나 실장비 주소를 공급하지 않는다.

실행은 선택한 팩 id·판·자리·현재 다이제스트의 허용 기록이 있어야 한다(바로잡음: 코드는 이 계약을 넣은 병합(main `30399e8`)부터 프로젝트 자리 팩의 개발 중 허용도 받는다. 그 팩 id·판·프로젝트 자리의 기록 가운데 `development_folder`가 그 팩 폴더와 같은 것은 다이제스트를 보지 않고 허용이고, 명시 허용과 둘 다 있으면 개발 중 허용을 쓴다. 어느 쪽이든 시작하기 전에 고정한 파일의 다이제스트가 지금 팩의 것과 다르면 `적합성 시작 전 팩이 바뀜`으로 거부한다. 실행 드라이버와 코드 명령의 적합성이 같은 판단 `hbs_cli`의 `src/packs/command_test.rs`의 `pinned_for_test`를 쓴다. 개발 허용 기록의 꼴은 [hbs_machine_store.md](hbs_machine_store.md)의 신뢰 항목이다). 인터프리터는 그 기록의 절대 경로와 고정 인자를 사용한다. 파일·인터프리터의 핸들은 벡터와 자식 종료까지 고정한다. 벡터 종류·판정·독립 쌍둥이·안전 EOF의 바이트 및 기록 기준은 기술 파일 드라이버와 같다. [손 매니페스트](../../fixtures/s5/debugger/python-relay-manifest.toml)

## 손 계산 벡터 (계약 변경 P2-C, ADR 0059)

코드 명령 팩이 매니페스트의 `command_vectors`로 나열한 파일(`hbs_bench.md` 35절, 꼴은 `hbs_catalog.md`의 「계산 코드 명령 팩 `calc`」)을 `hbs pack test`가 돌린다. 구현은 꾸러미 CALC-N2다.

- **무엇을 보는가.** 사례마다 `command.run` 하나(그 사례의 `args`, `roles` `{}`, 기한은 팩 시험의 `LIMIT`)를 보내고 답을 견준다: `outcome`(`outputs`가 있으면 `done`, `failed`가 있으면 `failed`), 출력의 이름과 값(값의 철자: 정규형의 수, 단위 기호, `as`, 낱말), 출처가 선언의 것(`calc`는 `computed`)임, 계산 출력에 `t`와 `clock`이 없음, 실패의 `detail`이 기대한 까닭 낱말임. 사례는 파일 차례로 같은 연결에서 돈다.
- **무엇을 보지 않는가.** 장비, 콜백, 가상 시계. 계산 명령은 장비에 닿지 않으므로 메모리 상대가 없다. 벡터의 기대값은 사람이 손으로 쓴 것이고 그 명령의 코드로 지은 것이 아니다(TS-5): 같은 저자의 착오를 막지는 못한다. 그래서 `calc`의 벡터는 계약 꾸러미가 계산을 손으로 해 썼다.
- **검증 수준.** 손 계산 벡터의 통과는 그 코드 명령의 계산을 확인한 것이다. 장비 능력의 검증 수준을 올리지 않는다.
- **형식 벡터와의 관계.** 형식 벡터(`hbs_cli.md`의 「코드 명령 팩의 실행·적합성」)는 그대로 돈다. 계산 명령의 형식 벡터는 출력이 `computed`임과 시각이 없음을 본다.
- **형식 벡터의 인자(꾸러미 CALC-N2가 정함).** 형식 벡터의 인자 선택(기본값, 범위의 아래 끝, 열거의 첫 낱말, 거짓, 수치 1)은 따르는 차원의 인자(`quantity`, `like:<a>`)와 글 인자에 값을 지을 근거가 없다: 차원을 고르면 이름에서 뜻을 지어내는 것이고(정직성 1), 글은 무엇이든 지어낸 값이다. 그래서 계산 명령(출력이 모두 `computed`)의 형식 벡터는 그 팩의 손 계산 벡터에서 그 명령의 첫 사례 가운데 `outputs`를 기대하는 사례의 인자를 그대로 쓴다: 팩이 명시한 적합성 입력이다(`hbs_cli.md` 「코드 명령 팩의 실행·적합성」의 "명시한 적합성 입력"). 인자는 선언의 타입으로 읽는다(`quantity`는 그 단위의 차원, `like:<a>`는 `a`가 받은 차원). 그런 사례가 없으면 앞의 선택 그대로이고, 고를 근거가 없는 인자가 있으면 그 명령의 형식 벡터가 그 까닭으로 실패한다(0이나 통과로 바꾸지 않는다). 계산이 아닌 명령의 형식 벡터는 바뀌지 않는다.
- **돌리는 법(꾸러미 CALC-N2).**
  - 손 계산 벡터는 형식 벡터 뒤에 돈다. 파일이 꼴이 아니면(판, 모르는 멤버, `outputs`와 `failed` 가운데 정확히 하나가 아님, `unit`과 `as`를 함께, 모르는 `as`, 사례 4096개 초과) 아무것도 띄우지 않고 팩의 오류(종료 2)다: 일부만 읽어 돌리지 않는다.
  - 사례의 명령은 그 팩의 계산 명령이어야 한다. 아니면 그 사례는 호출 없이 실패한다(메모리 상대가 없으므로 콜백에 답할 수 없다).
  - 사례는 그 사례가 쓴 인자만 보낸다(기본값을 더하지 않는다). 인자는 선언의 타입으로 읽어 보낸다. 읽지 못하면 그 사례는 호출 없이 실패한다.
  - 계산 명령의 콜백은 실행 호스트처럼 `rejected`, `computed_command`로 거부하고, 그 호출의 결과를 기다린 뒤 그 사례를 실패로 센다.
  - 답은 먼저 실행 호스트와 같은 선언 대조(`hbs_cli`의 `values::finished_on`: 출력의 이름과 수, 출처 `computed`, 시각 없음, 호출의 타입과 단위)를 지나야 하고, 그다음 사례와 견준다.
  - 사례의 번호는 파일 안의 차례다(1부터). 연결은 팩에 하나이고, 실행 선언이 다른 명령의 사례에서만 새로 연다. 마지막 사례 뒤 입력을 닫고 프로그램이 0으로 끝나야 한다. 아니면 팩의 줄 `<팩> 손 계산 벡터 실패 · <까닭>` / `<pack> hand computation vectors failed · <reason>`이 그 까닭을 말한다.
- **손 기준.** `fixtures/s11/calc/calc.vectors.toml`(31 사례, 명령 열둘, 까닭 일곱).