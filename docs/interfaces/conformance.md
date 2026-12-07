# 적합성 벡터와 판정 (계약 34c)

소유 크레이트는 hbs_link다. 런타임은 hbs_adapter(34r), 기술 파일 구조/템플릿은 hbs_bench(35), 바이트 드라이버는 hbs_driver_std다. hbs_link와 CLI는 adapter나 driver_std를 링크하지 않는다. S3-C2b b1은 표면과 판정 계약, C3b e는 벡터 데이터·복호와 표준 바이트 기대, C3b f는 데모, N6c는 실행과 판정 본문이다.

## 1. 표면과 격리

Vector는 id, TypeId, Capability, 순서 있는 VectorStep을 가진다. Invoke는 Verb/Reading 구분, 선언된 member와 타입 있는 인자를 가진다. StoreSafePlan은 판과 명시한 항목을 가진다. 나머지 단계는 열기·안전화·취소·kick·health·구독·credit·장벽·EOF 세 경우·바이트 기대·답 원문 기대·닫기다. 구체 자료 문법과 단계별 기대는 C3b e가 이 문서를 넓혀 고정한다. 이름에서 장비 뜻이나 안전 동작을 짓지 않는다.

decode_vectors(text)는 벡터 목록을 준다. ConformanceSession::open(ConformanceRequest), run()은 실제 드라이버 프로세스와 메모리의 [sim] 바이트 상대를 연결한다. 요청은 제품 실행 파일/팩 폴더, ConformanceKey, 이미 복호한 Descriptor 값과 벡터다. 실제 포트 주소·장비 설정·TransportAddress는 받지 않는다. 제품 실행 파일 경로는 호스트가 설치 목록으로 확인한 값이다. 기술 파일 팩은 허용 전에도 이 시험을 할 수 있다. 코드 팩은 별도의 허용 없이는 실행하지 않는다(코드 팩은 5단계).

드라이버를 터널 전송으로만 열고, 받은 바이트는 일지에 적는다. 비공개 TunnelCall은 터널 내부에서만 만들며 외부 이름·생성자·주소 입력이 없다. 이 호출은 일반 장비 연결이나 가드 우회에 재사용할 수 없다. 실행 연결과 달리 tunnel.write는 Normal로 받아 잃지 않는다. EOF도 SafeOnEof와 기한을 사용한다.

## 2. 판정과 다이제스트

ConformanceKey는 pack id, version, 현재 pack_digest, driver id다. 팩 digest는 매니페스트 files의 기술 파일·타입·관련 자료를 덮는 기존 팩 해시다. 다른 digest의 결과를 현재 증거로 쓰지 않는다. 실행 결과를 run.jsonl로 만들지 않고 `hbs_cli`가 PC 저장소의 같은 키에 능력별 결과를 저장한다: 명령줄 `hbs pack test`와, 앱의 [적합성 시험]을 받은 엔진(`pack.manage`의 `test`, 꾸러미 UXR-W3O)이 같은 함수로 한다.

Capability는 기존 기록의 Base, Group(Name), SafetyEof다. CapabilityLevel은 기존 VerificationLevel을 재사용하며 Declared / SelfSimulated 두 값뿐이다. 고정 문구는 영어와 한국어의 짝이다: `Declared` / `선언됨`, `Matches own simulation` / `자기 시뮬레이션과 일치`(판단 D-17, ux 3절). `hbs_link::conformance::level_text_in(level, lang)`이 고른 언어의 문구를 주고, `level_text`는 명령줄이 고른 언어를 쓴다. 적합성 결과의 노트(`형식만 본다` / `Form only`, `제공 안 됨` / `Not provided`와 그 본문), 실패의 원인 글(`StepFailure`의 `detail.text`), 바이트 상대의 거부 글(`peer: …` / `상대: …`)은 두 언어를 함께 지닌 글(`LocalizedText`)이고, 명령줄은 고른 언어의 반쪽을, 앱에 가는 제어 통로의 답은 둘 다를 쓴다(뒤에 바뀜: 꾸러미 UXR-W3O, `hbs_link.md`의 그 절. 전에는 고른 언어 하나였고, FU-ENG의 main `6ca81d7` 앞에는 영어만이었다). 실행 준비·판정·벡터 자료의 거부 글(`InvalidVector`의 `detail`)은 여전히 고른 언어 하나다(이름 붙은 한계, ACC-7.29). 두 언어의 글은 `hbs_schema::human_format!`의 제품 틀 둘로 짓고 팩·장비·전송의 값은 그대로 넣는다. 원인의 종류(`detail.kind`의 `conformance_failed`, `not_executed`), 전송 낱말(`outcome_unknown`, `rejected`, 오류 종류), 드라이버와 시뮬레이터가 답에 실은 원문은 언어와 상관없이 그대로다. 선택 출처(`Selection::source`)는 제품의 영어 철자 그대로이고 노트가 그것을 고른 언어의 글로 보인다. 이 글들은 PC 저장소에 쓰지 않는다(저장하는 것은 능력별 수준뿐이다). 시험: `hbs_link`의 `conformance::runner::tests`(고른 언어가 없는 영어의 `a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison`, 한국어의 `the_failure_of_a_wrong_byte_peer_state_reads_in_korean_when_korean_is_selected`), `conformance::peer_tests::modbus`(상대의 거부 원인, 한국어와 영어), `hbs_cli`의 `tests/fx_conf`(`hbs pack test`의 실패 줄, 한국어와 영어). 적합성 연결은 제품 링크와 같은 칸에 쓴다: `device.cancel`과 credit은 flow 칸이다(`hbs_link::session::lane`, FR-FNB-20). 실장비 읽기/동작·안전 검증이나 `--require verified` 충족을 뜻하지 않는다. 저장소의 SelfSimulation과 기록의 SelfSimulated는 같은 두 번째 수준으로 호스트가 명시적으로 대응한다.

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

실행 드라이버의 `[[driver]]`에서 선택 표 `test_peer`는 계약 35의 기술 파일 본문을 매니페스트 안에 둔다. 적합성의 바이트 상대·프레이밍·선언된 채널과 비교 기대값을 제공한다. 기술 파일 드라이버는 기존 기술 파일을 사용한다. 같은 드라이버에 둘을 선언하면 키 충돌이다. 코드를 적재해 기댓값을 만들지 않는다. 표가 없는 실행 드라이버의 터널 적합성은 이유와 함께 사용할 수 없다. 이 표는 벤치 장비 설정이나 실장비 주소를 공급하지 않는다. 뒤에 더함(계약 변경 REV-DBG-C, ADR 0068): `framing = { kind = "rsp" }`인 `test_peer`는 기술 파일이 아니라 RSP 가상 타깃의 선언이다(끝의 「RSP 가상 타깃 상대」, `hbs_bench.md` 36절). 표가 없는 실행 드라이버의 거부 글은 그 결과(능력 수준 `선언됨`, 장비별 승인 없이는 무장되지 않음)를 말한다(`hbs_cli.md`의 「REV-DBG-C」).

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

## RSP 가상 타깃 상대 (계약 변경 REV-DBG-C, ADR 0068)

GDB Remote Serial Protocol(RSP) 디버거 팩의 실행 드라이버가 장비 없이 Base와 SafetyEof를 `자기 시뮬레이션과 일치`까지 올리는 상대다([ADR 0068](../adr/0068-debugger-conformance-peer.md)). 선언은 실행 드라이버의 `[driver.test_peer]`이고 `framing = { kind = "rsp" }`다. 그 표의 꼴과 진단은 [hbs_bench.md](hbs_bench.md) 36절, 상대의 표면은 [hbs_link.md](hbs_link.md)의 「적합성 상대의 RSP 가상 타깃」, 드라이버의 몫은 [hbs_driver_gdb.md](hbs_driver_gdb.md)의 「REV-DBG-C」, CLI의 투영과 글은 [hbs_cli.md](hbs_cli.md)의 「REV-DBG-C」다.

**지금 판.** 계약은 꾸러미 REV-DBG-C가 썼고 구현은 꾸러미 REV-DBG-N이다. `hbs_bench::descriptor::rsp::decode_rsp_peer`가 선언을 읽고, `hbs_plan::validate_rsp_peer`가 binding을 보며, `hbs_link`의 가상 타깃(`conformance/peer_rsp.rs`)이 터널에서 답한다. `hbs pack test`는 템플릿 `rsp_debugger`를 Base와 SafetyEof 모두 `자기 시뮬레이션과 일치`로 낸다. 구현이 정한 것은 아래 「구현에서 정한 것」이다. 손 기준은 `fixtures/s14/debugger/`와 `conformance/debugger@1.vectors`의 둘째 벡터다(`fixtures/README.md`).

### 근거와 독립성

- 근거는 공개 규격 문서뿐이다: GDB 설명서의 부록 「Remote Protocol」의 쪽 「Overview」(패킷 `$본문#합계`, 합계는 보낸 바이트의 256 나머지 합, 확인 응답 `+`와 `-`, 탈출 `}`와 0x20 XOR, run-length는 답에만, 지원하지 않는 패킷의 빈 답), 「Packets」(`?`, `c`, `s`, `m`, `M`, `p`, `P`, `Z`, `z`, `D`), 「Stop Reply Packets」(`S AA`, `T AA n:r;…`, `swbreak`·`hwbreak`), 「General Query Packets」(`qSupported`, `qRcmd`), 「Interrupts」(패킷 밖의 바이트 0x03, 멈춘 동안 받은 인터럽트는 다음 재개 때 멈춤). reset의 고정 명령은 각 서버의 공개 문서다([OpenOCD](https://openocd.org/doc/html/General-Commands.html), [pyOCD](https://pyocd.io/docs/command_reference.html), [SEGGER](https://kb.segger.com/J-Link_GDB_Server)). GDB와 GDB 서버의 소스는 열지 않는다(LC-2).
- 상대는 드라이버의 코덱(`hbs_driver_gdb`의 `encode_packet`, `decode_packet`, 세션)과 타깃 배치 읽기(`hbs_files::debugger_layout`)를 부르지 않는다. 프레임, 합계, 탈출, 상태는 상대 자신의 계산이다. 시작 상태는 팩의 `[virtual_target]`이고 드라이버는 그것을 모른다: 드라이버가 받는 것은 `[given]`의 열기 값(예: 시험용 타깃 배치 파일)뿐이다. 둘은 팩 저자가 따로 쓴다.
- 가상 타깃은 낮은 바이트부터이고 바이트 주소다. 정지 신호 번호 05(연결·단계·reset 뒤)와 02(인터럽트)는 상대가 고른 값이다(규격이 정하지 않는다).

### 상태와 받는 패킷

가상 타깃의 실행 상태는 셋이다: `halted`(멈춤, 마지막 정지 답을 지님), `running`(돎, 인터럽트를 기다림), `detached`(`D` 뒤, 디버거 없이 돎). 새 벡터의 새 프로세스마다 새 가상 타깃이고 처음은 `halted`이며 마지막 정지 답은 신호 05다. 러너가 같은 벡터 안에서 장비를 다시 열면(`device.open`) 새 연결이다: 실행 상태는 `halted`(서버가 붙을 때 멈춤), 마지막 정지 답은 05, 기다리던 인터럽트와 확인 응답은 버리고, 메모리·레지스터·중단점은 남는다.

정지 답은 선언한 레지스터 가운데 `expedite = true`인 것이 있으면 `T<신호>`와 그 레지스터마다 `<번호 16진>:<값의 바이트 16진>;`(선언 차례)이고, 없으면 `S<신호>`다. 상대가 보내는 패킷은 탈출할 바이트가 없다(모두 16진 글과 `:`, `;`, `,`, `+`).

| 받은 것 | `halted` | `running` | `detached` |
|---|---|---|---|
| `?` | 마지막 정지 답 | 거부 `running` | 타깃을 멈추고 신호 05의 정지 답, → `halted` |
| `c` | `+`만, → `running`. 기다리던 인터럽트가 있으면 `+`와 신호 02의 정지 답, `halted`에 머묾 | 거부 `running` | 거부 `detached` |
| `s` | `+`와 신호 05의 정지 답(곧바로 멈춤, L-CONF-RSP-RUN). 기다리던 인터럽트가 있으면 신호 02 | 거부 `running` | 거부 `detached` |
| 0x03(패킷 밖) | 답 없음. 인터럽트 하나를 기다리게 둔다(둘째부터 겹치지 않음) | 신호 02의 정지 답, → `halted` | 신호 02의 정지 답, → `halted` |
| `m addr,len` | 모든 바이트가 한 메모리 구간 안이면 그 16진, 아니면 `E01` | 거부 `running` | 거부 `detached` |
| `M addr,len:XX…` | 한 쓸 수 있는 구간 안이고 숫자가 `2 × len`개면 쓰고 `OK`, 아니면 `E01` | 거부 `running` | 거부 `detached` |
| `p n` | 선언한 레지스터면 그 바이트(낮은 바이트부터) 16진, 아니면 `E01` | 거부 `running` | 거부 `detached` |
| `P n=r…` | 선언하고 쓸 수 있으며 숫자가 `2 × bytes`개면 쓰고 `OK`, 아니면 `E01` | 거부 `running` | 거부 `detached` |
| `Z0`/`Z1,addr,kind` | 선언한 종류(`software`는 0, `hardware`는 1)이고 `kind`가 선언한 `size`면 넣고 `OK`. 선언하지 않은 종류는 빈 답(지원 안 함). `kind`가 다르면 `E01` | 거부 `running` | 거부 `detached` |
| `z0`/`z1,addr,kind` | 넣어 둔 것이면 빼고 `OK`, 없으면 `E01`. 선언하지 않은 종류는 빈 답 | 거부 `running` | 거부 `detached` |
| `D` | `OK`, → `detached` | 거부 `running` | 거부 `detached` |
| `qSupported[:…]` | 선언한 중단점 종류의 `swbreak+` 또는 `hwbreak+` 하나. 선언이 없으면 빈 답 | 거부 `running` | 거부 `detached` |
| `qRcmd,<16진>` | 선언한 reset 서버의 고정 명령이면 `OK`와 그 상태(아래), 다른 글이면 `E01`. reset 선언이 없으면 빈 답 | 거부 `running` | 거부 `detached` |
| 그 밖의 패킷 | 빈 답(`$#00`)과 단계 노트 하나 | 거부 `running` | 거부 `detached` |
| `+` | 상대가 보낸 마지막 패킷의 확인 응답 | 같음 | 같음 |
| `-` | 상대가 보낸 마지막 패킷을 한 번 다시 보낸다 | 같음 | 같음 |

- 모든 패킷에 상대는 먼저 `+`를 보낸다. 답 패킷을 보낸 뒤에는 드라이버의 `+`를 기다린다: 그 전에 온 다음 패킷은 거부 `acknowledgment`다. `c`의 `+`는 답 패킷이 아니다.
- reset 고정 명령: `openocd`는 `reset halt`(→ `halted`, 신호 05)와 `reset run`(→ `running`), `pyocd`는 `reset halt`(→ `halted`)와 `reset`(→ `running`), `jlink`는 `reset`(→ `halted`). 명령 글은 `qRcmd` 뒤의 16진을 바이트로 푼 것과 정확히 같아야 한다.
- 목록 밖 패킷의 노트: `RSP packet outside the virtual target's list answered empty: <본문>` / `가상 타깃의 목록 밖 RSP 패킷에 빈 답을 했다: <본문>`. 본문은 받은 그대로(탈출을 푼 바이트, 인쇄할 수 없는 바이트는 `\xNN`)다.

### 상대의 거부

거부는 그 벡터의 실패이고 원인 글은 고른 언어 하나다(2절). 단계의 송신·수신 원문은 그대로 남는다.

| 낱말 | 무엇 | 글 |
|---|---|---|
| `checksum` | 받은 패킷의 합계가 보낸(탈출한) 바이트의 합이 아니다. 탈출을 푼 본문의 합을 쓴 드라이버도 여기 걸린다. 날것의 `#`은 늘 본문의 끝이라 `}` 바로 뒤의 `#`은 탈출 안에서 끝난 패킷이고 이 낱말로 거부한다(`peer: RSP packet ends inside an escape`, 수정 회차 1의 검토 F5) | `peer: RSP packet checksum <hh> is not <hh>, the sum of its transmitted bytes` / `상대: RSP 패킷의 합계 <hh>는 보낸 바이트의 합 <hh>가 아니다` |
| `run-length` | 요청 본문에 탈출하지 않은 `*` | `peer: RSP request with run-length encoding` / `상대: RSP 요청에 run-length 부호가 있다` |
| `outside` | 패킷 밖의 바이트가 `+`, `-`, 0x03이 아니다 | `peer: byte <hh> outside an RSP packet` / `상대: RSP 패킷 밖의 바이트 <hh>` |
| `running` | 타깃이 도는 동안 인터럽트 밖의 패킷(all-stop) | `peer: RSP packet while the target runs (all-stop)` / `상대: 타깃이 도는 동안의 RSP 패킷(all-stop)` |
| `acknowledgment` | 상대의 답 패킷을 확인 응답하기 전의 다음 패킷 | `peer: RSP packet before the acknowledgment of the target's reply` / `상대: 타깃의 답을 확인 응답하기 전의 RSP 패킷` |
| `detached` | 떨어진 타깃에 `?`와 인터럽트 밖의 패킷 | `peer: RSP packet to a detached target` / `상대: 떨어진 타깃에 RSP 패킷` |
| `bound` | 아래 상한을 넘음 | `peer: RSP bound exceeded: <무엇>` / `상대: RSP 상한을 넘었다: <무엇>` |

### 상한

코드 상수이고 설정이 없다: 받는 패킷 본문 4096바이트, `m`·`M`의 길이 2048바이트, 넣어 둔 중단점 64개, 벡터 하나의 목록 밖 노트 64개. 선언의 상한(메모리 구간 16개, 구간 4096바이트, 레지스터 64개, 차례 64개)은 `hbs_bench.md` 36절이다. 일지와 기한은 7절 그대로다.

### 독립 쌍둥이와의 견줌

- 쌍둥이는 `hbs-sim.exe`의 `debugger@1` 쌍둥이 그대로다. 상대나 드라이버가 쌍둥이 값을 계산하지 않는다.
- **메모리.** 쌍둥이의 `memory` 표(주소마다 정수 하나, 읽기는 `memory[addr] & mask`)는 비어서 시작하므로, CLI가 쌍둥이 입력 `Sim`으로 가상 타깃의 메모리를 그 표에 넣는 모델(효과 `put`, `hbs_bench.md` 5.1)을 투영한다. 구간의 주소 A마다 값은 A부터 그 구간 안의 많아야 8바이트를 낮은 바이트부터 이은 정수다. 그래서 A의 `read8`·`read16`·`read32`·`read64`가 마스크로 같은 바이트를 본다. 투영의 꼴(조건과 규칙)은 REV-DBG-N이 정하고 손 기준으로 고정한다.
- **쓰기.** 쌍둥이에는 쓰기 동작의 항목이 없다. 쓰기는 상대의 답(`OK`, `E01`)과 템플릿 드라이버의 손 바이트로 보고 쌍둥이와 견주지 않는다. 그래서 `[given]`은 쓰기와 읽기의 주소를 다르게 둔다: 같은 주소면 뒤 읽기가 쌍둥이와 어긋나 실패한다(가리지 않는다).
- **레지스터.** 쌍둥이에 `reg` 읽기 항목이 없으므로 `형식만 본다`이고 그 까닭이 노트로 남는다(5절).
- **상태.** 실행 상태와 `debugger@1`의 `state` 낱말의 대응은 `halted` → `halted`, `running` → `running`, `detached` → `disconnected`다. 이 대응은 RSP 상대가 `debugger@1`만 받기 때문에 선언된 사실이다(이름에서 짓지 않는다).
- **모델 관찰.** EOF 뒤 러너는 바이트를 보내지 않고 가상 타깃의 실행 상태를 묻고(일지 밖), 위 대응으로 쌍둥이의 확인 읽기와 견준다. 명시 안전화 뒤에는 지금처럼 드라이버의 확인 읽기와 쌍둥이를 견주고, 가상 타깃의 실행 상태도 같은 대응으로 본다. 어긋나면 `EOF state differs from independent twin at state: expected <낱말>, virtual target <상태>` / `state에서 EOF 뒤 상태가 독립 쌍둥이와 다르다: 기대 <낱말>, 가상 타깃 <상태>`다.

### 필수 집합을 어떻게 덮는가

- **열기 값.** 세션은 `[given].settings`·`[given].target`의 값으로 드라이버를 연다. 선택 규칙(7절)보다 먼저이고, 쓰지 않은 키만 규칙대로 고른다. 호출 인자는 `[given].inputs`가 먼저이고 나머지는 규칙과 CLI의 수치 1이다. 출처의 철자는 `pack conformance input`이고 노트는 `팩이 선언한 적합성 입력`이다. 장비 주소는 받지 않는다: 열기의 주소는 터널이다(1절).
- **Base.** `declared_base`의 `declarations`는 `[order].declarations`의 차례로 동작을 부르고(확인 읽기와 쌍둥이 견줌은 지금처럼 동작마다), 그다음 타입의 레벨 읽기를 선언 차례로 부른다. 그래서 차례는 읽기가 될 상태(`halted`)에서 끝나야 한다. 사건 읽기 `halted`의 구독은 지금처럼 구독·장벽·credit을 보고, 표본은 상대가 낸 정지가 있을 때만 오므로 `형식만 본다`이다. kick과 health는 선언이 없으므로 「제공 안 됨」의 검사 그대로다. `protocol_refusal`은 그대로다. 템플릿 드라이버 `example.rsp_debugger`에는 손 바이트 벡터 `rsp_hand_bytes`가 더해진다. REV-DBG-N이 그것을 `fixtures/s14/debugger/rsp-bytes.vectors`에서 `conformance/debugger@1.vectors`의 둘째 벡터로 옮겼다. 그래서 `fixtures/s4/transport/templates.digests`의 그 파일 줄이 `sha256:0e2ceb875fb4a17b8ab5ae173e65f74d821aa7cdce6e76969bf8443c07e7a2ba`로 바뀌었다(판은 그대로 4다).
- **오류 사례.** 막힌 읽기는 지금처럼 첫 제공 레벨 읽기(`state`)이고 `halted`인 타깃에서 `?`를 붙잡는다. 공통 셋(`malformed`, `cancel`, `no_reply`)은 그대로다: `malformed`는 붙잡은 답(`+`와 정지 답)의 마지막 바이트를 뺀 것이고, 드라이버는 원문과 함께 `outcome_unknown`이며 요청을 다시 쓰지 않아야 한다(재송신 없음). `rsp`는 둘을 더한다. 사례마다 장비를 닫았다 다시 연다.
  - `bad_checksum`: 붙잡은 정지 답의 합계 끝 숫자를 바꾼 답. 드라이버는 원문과 함께 `outcome_unknown`이어야 하고 그 패킷에 `+`를 쓰지 않으며 요청을 다시 쓰지 않는다(`-`는 써도 되고 상대는 이 사례에서 다시 보내지 않는다). 어기면 `an RSP reply with a wrong checksum was acknowledged or its value taken` / `합계가 틀린 RSP 답을 확인 응답했거나 그 값을 받아들였다`. 지키면 노트 `RSP reply with a wrong checksum: outcome_unknown with its raw bytes, no acknowledgment` / `합계가 틀린 RSP 답: 원문과 함께 outcome_unknown이고 확인 응답이 없다`.
  - `no_stop_reply`: 타입의 첫 안전 위치 가운데 동작이 있는 것(`debugger@1`은 `halt`)의 `[order].prime`으로 타깃을 그 위치에서 떼어 놓고, 그 위치의 동작을 부르되 상대는 정지 답을 보내지 않는다(패킷의 `+`는 보낸다). 호출은 `done`이 아니어야 하고(기한 뒤 `outcome_unknown`이나 타입 있는 오류), 다음 확인 읽기는 그 위치의 확인 값(`halted`)이 아니어야 한다. 어기면 `a stop was confirmed without a stop reply (an acknowledgment is transport evidence)` / `정지 답 없이 정지를 확인했다(확인 응답은 전달의 증거일 뿐이다)`. 지키면 노트 `RSP halt without a stop reply: not confirmed` / `정지 답 없는 RSP 정지: 확인하지 않았다`.
- **SafetyEof.** 네 벡터를 위치마다 새 프로세스에서 돈다(7절). 준비는 그 위치의 `[order].prime`이다(안전 동작 밖의 모든 동작이 아니다). 막힌 호출(`safe_eof_blocked`, `safe_eof_noninterruptible`)은 타입이 `timing = "blocks"`로 선언한 첫 제공 동작(`wait_halt`, 인자는 위 규칙)이다: 그것이 쓴 바이트가 있으면 그 쓰기를 기다려 답을 붙잡는다. 도는 타깃처럼 쓰는 것이 없으면 타깃의 콘솔 출력 패킷 하나에 대한 드라이버의 `+`를 기다린 뒤 stdin을 닫는다(REV-DBG-N이 바꿈: 아래 「구현에서 정한 것」 2). `safe_eof_noninterruptible`의 유예는 기술 파일의 `reply_timeout`이 없으므로 코드 상수 50 ms다. 기대는 아래와 같다(손 기준 `rsp-safety.cases`). `leave` 위치는 보내는 것이 없고 계획의 몫이 비었음을 지금처럼 확인한다.

| 벡터 | 위치 | 준비 | 막힌 호출 | 드라이버가 쓰는 바이트 | 가상 타깃의 끝 | 쌍둥이 |
|---|---|---|---|---|---|---|
| `safe_explicit` | `halt` | `connect`, `go` | 없음 | `03`, 정지 답 뒤 `+` | `halted` | `halted` |
| `safe_explicit` | `disconnect` | `connect` | 없음 | `$D#44`, `OK` 뒤 `+` | `detached` | `disconnected` |
| `safe_eof_idle` | `halt` | `connect`, `go` | 없음 | `03` | `halted` | `halted` |
| `safe_eof_idle` | `disconnect` | `connect` | 없음 | `$D#44` | `detached` | `disconnected` |
| `safe_eof_blocked`, `safe_eof_noninterruptible` | `halt` | `connect`, `go` | `wait_halt`(쓴 것 없음) | `03` | `halted` | `halted` |
| `safe_eof_blocked`, `safe_eof_noninterruptible` | `disconnect` | `connect` | `wait_halt`의 `$?#3f`(답을 붙잡음) | `$D#44` | `detached` | `disconnected` |

  - 바이트는 명시 안전화에서는 `device.safe`를 보낸 뒤 그 답까지(뒤따르는 확인 읽기의 바이트는 빼고), 그 밖에는 EOF 뒤 드라이버가 쓴 전부다. EOF 뒤에는 답이 없으므로(L-CONF-EOF-REPLY) 안전 항목은 이유 있는 명령함이고, 끝 줄과 종료 0은 지금처럼 확인한다. 「준비」의 차례는 위 손 팩의 것이다: 다른 팩은 자기 `[order].prime`이다. 바이트 기대는 RSP의 규칙(`halt` 위치에서 도는 타깃은 인터럽트, `disconnect` 위치에서 멈춘 타깃은 `D`)으로 상대가 짓고 드라이버 코덱을 부르지 않는다.
  - `disconnect`의 막힌 줄은 드라이버의 계약을 요구한다: 질의의 답을 잃어 응답 대응이 없는 세션에서도, 그 질의 전에 확인한 상태가 정지였으면 `$D#44`를 쓴다(`hbs_driver_gdb.md`의 「REV-DBG-C」). 정지를 확인하지 못한 세션(도는 중이거나 모름)에서 `disconnect`가 `D`를 쓰면 실패다(`saved safe bytes/order differ`).

### 구현에서 정한 것 (REV-DBG-N)

계약이 열어 둔 자리와, 구현에서 계약의 글자만으로는 돌지 않아 정한 것이다. 코드는 `hbs_link`의 `conformance/peer_rsp.rs`, `conformance/runner/rsp.rs`, `conformance/connection.rs`다.

1. **붙잡은 답에는 확인 응답이 필요 없다.** 러너가 드라이버에 넣지 않은 답(바이트 장벽까지 붙잡은 답, EOF 뒤의 답)은 드라이버에 닿지 않았다. 그래서 상대는 그 답의 `+`를 기다리지 않는다(`VirtualTarget::kept`). 막힌 질의의 잃은 답 뒤에 드라이버가 쓰는 `$D#44`는 거부 `acknowledgment`가 아니다.
2. **도는 타깃의 막힌 호출.** 도는 타깃의 `wait_halt`는 아무것도 쓰지 않는다. 그리고 같은 stdin에서 요청이 EOF보다 먼저여도 어댑터가 그 호출을 시작했다는 증거가 아니다: 어댑터는 EOF의 손실을 아직 줄에 있는 요청보다 먼저 다루고 서빙을 끝낸다(`hbs_adapter`의 dispatch). 그래서 요청을 보낸 뒤 가상 타깃이 콘솔 출력 패킷 하나 `$O68627320636f6e666f726d616e63650a#03`(글 `hbs conformance` 줄바꿈, GDB 설명서 「Stop Reply Packets」)을 보내고, 러너는 드라이버의 `+`를 기다린다. 그 `+`가 호출이 터널을 읽고 있다는 증거이고 호출의 유일한 쓰기여야 한다. 아니면 `the blocked call on a running target wrote <hex> for the target's console output, not its acknowledgment` / `도는 타깃의 막힌 호출이 타깃의 콘솔 출력에 확인 응답이 아닌 <hex>를 썼다`다. 그 `+`는 EOF 전이므로 안전 바이트에 들지 않는다.
3. **명시 안전화 뒤의 확인.** RSP 상대에서는 안전 동작이 선언한 `confirmed_by` 읽기(`debugger@1`은 `state`)만 드라이버에게 읽고 쌍둥이와 견준다. 떨어진 타깃은 메모리 읽기에 답하지 않기 때문이다. 그다음 가상 타깃의 실행 상태를 모델 관찰로 본다. EOF 뒤에는 `state`의 모델 관찰만 하고, 맞으면 노트 `EOF state: the independent twin value agrees with the run state of the virtual target; no device reply after EOF is claimed` / `EOF state: 독립 쌍둥이 값이 가상 타깃의 실행 상태와 같다. EOF 뒤의 장비 답은 주장하지 않는다`다.
4. **쌍둥이의 모델(`Sim` 입력).** CLI가 선언에서 따로 짓는다: `[initial.<역할>] state = "halted"`(가상 타깃은 `halted`로 시작하고 대응은 `halted` → `halted`)와, 메모리 구간의 주소마다 규칙 하나 `[[rule]] when = [] after = "0 s" put = { role = "<역할>", table = "memory", key = "0x…", value = "0x…" }`다. 지은 DUT 프로필이 `sim = "conformance.sim.toml"`로 그 모델을 부른다. 손 기준은 `fixtures/s14/debugger/twin-memory.sim.toml`이다. 시작 상태를 넣지 않으면 쌍둥이는 `disconnected`로 시작해 `leave` 위치의 확인이 가상 타깃과 어긋난다.
5. **경로 설정.** 열기의 경로 값(`target_layout`)은 쓴 꼴 `'…'`로 드라이버에 간다. 스키마의 `default`와 같은 글이고 드라이버는 `hbs_catalog::read_setting_value`로 읽는다.
6. **오류 사례.** 차례는 `malformed`, `cancel`, `no_reply`, `bad_checksum`, 그다음 `no_stop_reply`다. 러너는 답이나 새 쓰기 가운데 먼저 오는 것을 기다린다(`Child::until_answer_or_write`). 그래서 다시 쓴 요청은 곧바로 `<사례> resent the byte request` / `<사례>에서 바이트 요청을 다시 보냈다`로 실패한다. `bad_checksum` 뒤의 `-` 하나는 받는다. 원문 검사는 붙잡은 답에서 앞의 `+`를 뺀 답 패킷의 16진이 드라이버 답에 있는지다. `malformed`를 지키면 노트 `Truncated RSP reply: outcome_unknown with its raw bytes; the request was not written again` / `잘린 RSP 답: 원문과 함께 outcome_unknown이고 요청을 다시 쓰지 않았다`다. `no_stop_reply`는 그 위치의 동작을 쌍둥이에도 준 뒤 쌍둥이의 확인 읽기를 확인 값으로 삼고, 드라이버의 확인 읽기가 그것과 같으면 정지를 확인한 것으로 본다.
7. **쌍둥이 항목이 없는 동작.** `debugger@1` 쌍둥이에는 쓰기, 중단점, `step`, `wait_halt`의 항목이 없다. 쌍둥이가 따로 지원하지 않는다고 답하면 노트 `Form only: <동작> has no independent twin entry; <답>` / `형식만 본다: <동작>에는 독립 쌍둥이 항목이 없다. <답>`이다. kick과 health의 노트는 `Not provided: the RSP virtual target declares no kick` / `제공 안 됨: RSP 가상 타깃에 kick 선언 없음`과 health의 같은 꼴이다.
8. **실행 준비의 거부.** `preparation::validate`가 RSP 상대에서 binding 규칙을 다시 보고 어기면 `LinkErrorKind::NotAllowed`로 거부한다(벡터의 `InvalidVector`가 아니다).

### 이름 붙은 한계

- **L-CONF-RSP-PEER.** 상대와 드라이버는 같은 공개 규격 문서의 같은 읽기에서 나왔다. 같은 착오가 양쪽에 있으면 통과한다. 실제 GDB 서버의 방언, 비멈춤(non-stop) 방식, 확인 응답 없는 방식(`QStartNoAckMode`), 확장 패킷, 스레드는 보지 못한다. 손 바이트 벡터와 손 사례(`rsp-peer.cases`)가 그 읽기를 사람의 손으로 고정한다.
- **L-CONF-RSP-RESET.** 선언한 서버 하나의 고정 reset 명령만 본다. 그 명령의 뜻(멈춤 또는 돎)도 같은 공개 문서의 같은 읽기다. 다른 서버의 명령과 실제 reset의 효과(주변 장치, 플래시)는 보지 못한다.
- **L-CONF-RSP-RUN.** 가상 타깃은 코드를 실행하지 않는다. `s`는 곧바로 멈추고 PC가 움직이지 않으며, `c`는 인터럽트로만 멈춘다. 중단점에 닿은 정지(`swbreak`·`hwbreak` 이유), 프로그램이 바꾸는 메모리, 정지 사건의 `breakpoint` 이유는 보지 못한다.
- **L-CONF-RSP-WRITE (수정 회차 1).** `debugger@1`의 쌍둥이에는 쓰기(`write8`~`write64`, `write_reg`), 중단점, `step`, `wait_halt`의 항목과 `reg` 읽기 항목이 없다. 그래서 이 동작들은 독립 쌍둥이와 견주지 않고 「형식만 본다」 노트를 남긴다. 쓰기 값의 바이트 차례와 패킷 꼴은 손 바이트 벡터 `rsp_hand_bytes`가 잡는데, 그 벡터는 템플릿 드라이버 id `example.rsp_debugger`에만 붙는다(4절의 템플릿 벡터 규칙). 그래서 드라이버 id가 다른 RSP 팩은 쓰기를 가상 타깃의 답(`OK`, `E01`)과 그 뒤의 읽기로만 시험받는다. 판정이 바뀌지 않는 까닭: 이 한계는 지금도 노트로 드러나고, 통과의 낱말은 그대로 `자기 시뮬레이션과 일치`이며 실장비 검증이 아니다. 쓰기와 읽기의 주소가 겹치는 선언은 뒤 읽기가 쌍둥이와 어긋나 실패한다(가리지 않는다).
- **L-CONF-RSP-SAFEWAIT (수정 회차 1).** 터널 세션의 안전 항목은 가상 타깃의 답을 많아야 `TUNNEL_SAFE_REPLY`(2 s, `hbs_driver_gdb`) 기다린다. 터널의 입력은 호스트의 stdin뿐이라 EOF 뒤에는 답이 올 수 없고(L-CONF-EOF-REPLY), 항목은 EOF 차례인지 명시 안전화인지 모른다. 그래서 적합성의 안전 항목(명시 안전화 포함)은 벤치의 TCP 길(EOF 기한까지 기다림)과 다른 기한으로 돈다. 판정이 바뀌지 않는 까닭: 명시 안전화에서 가상 타깃은 받은 바이트에 곧바로 답하므로 2 s 안에 확인이 끝나고, EOF 뒤에는 어느 길에서도 확인할 수 없어 결과가 이유 있는 명령함이다. 기대 바이트와 끝 상태의 판정은 기다림의 길이와 상관없다.
- 어느 한계도 필수 벡터를 생략하거나 통과로 바꾸지 않는다. 통과는 `자기 시뮬레이션과 일치`이고 실장비 검증이 아니다.
### TRACE32

TRACE32 드라이버(`hbs_driver_t32`)는 벤더 DLL을 부르고 터널에 바이트를 내지 않으므로 바이트 상대가 설 수 없다. 상대를 두지 않는다(소유자 답 J161 Q4, ADR 0068 결정 7). `hbs pack test`는 그 팩을 지금처럼 아무것도 띄우지 않고 거부하고 능력별 수준은 `선언됨`이다. 거부 글은 [hbs_cli.md](hbs_cli.md)의 「REV-DBG-C」다.

### 손 기준과 시험

- `fixtures/s14/debugger/`: `pack/`(RSP 팩의 손 매니페스트와 두 배치), `rsp-peer.cases`(가상 타깃의 교환·노트·거부·모델 관찰), `rsp-safety.cases`(위 표), `peer-decode.cases`(선언의 진단), `twin-memory.sim.toml`(쌍둥이 모델의 손 기준), 재생 드라이버 대화록 `rsp-*.transcript`(틀린 넷과 지키는 둘)와 재생 쌍둥이 `rsp-twin.transcript`. 템플릿 드라이버의 손 바이트는 `conformance/debugger@1.vectors`의 `rsp_hand_bytes`다. 꼴과 뜻은 `fixtures/README.md`의 「디버거 적합성 상대의 폴더」다.
- `hbs_link`의 `conformance::peer_rsp::tests`(`tests/conformance_rsp/mod.rs`, 여섯): 상대가 `rsp-peer.cases`를 줄마다 그대로 내는지, 노트의 본문과 새 연결, 붙잡은 답과 정지 답을 보내지 않는 상태, `rsp-safety.cases`의 바이트와 끝 상태, 콘솔 출력 패킷, 프레임의 탈출과 합계.
- `hbs_link`의 `conformance::runner::tests::rsp`(`tests/conformance_process/rsp.rs`, 넷, 재생 쌍둥이 `rsp-twin.transcript`): 합계가 틀린 패킷이 상대의 거부인지, 정지 답 없는 정지(틀린 것과 지키는 것), EOF에서 정지 지령이 빠지면 안전 바이트에서 실패하는지, 잘린 답(지키는 것과 다시 쓰는 것). 수정 회차 1(검토 F2)이 셋을 더했다: `a_reply_with_a_wrong_checksum_must_be_neither_acknowledged_nor_taken`, `a_blocked_call_must_acknowledge_the_running_targets_console_output`, `a_run_state_that_differs_from_the_twin_fails_the_model_observation`(대화록 `rsp-bad-checksum-*`, `rsp-blocked-console-wrong`, `rsp-safe-explicit`, 쌍둥이 `rsp-twin-wrong-state`).
- `hbs_cli`의 `packs::testing::tests`(일곱): 손 팩의 복호와 binding, 템플릿이 손 팩의 상대를 그대로 싣는지, 배치, 손 바이트 벡터, 사례의 합계, `peer-decode.cases`의 사례마다의 진단(종류, 층, 자리), 안전 사례, 쌍둥이 모델.
- `hbs_cli`의 `tests/pack_commands/rsp.rs`(셋): 템플릿 폴더와 지은 `hbs-driver-gdb.exe`, 실제 `hbs-sim.exe`로 `hbs pack test`가 Base와 SafetyEof를 `자기 시뮬레이션과 일치`로 내는지(포트와 주소 없음), 쓰기 주소를 읽기와 겹치게 고친 사본이 쌍둥이 견줌에서 `read16`으로 실패하는지(`wrong_sim`과 같은 꼴: 가상 타깃의 메모리가 쌍둥이가 지닌 선언 값과 달라진다), TRACE32 템플릿이 아무것도 띄우지 않고 거부되는지.
