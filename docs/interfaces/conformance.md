# 적합성 벡터와 판정 (계약 34c)

소유 크레이트는 hbs_link다. 런타임은 hbs_adapter(34r), 기술 파일 구조/템플릿은 hbs_bench(35), 바이트 드라이버는 hbs_driver_std다. hbs_link와 CLI는 adapter나 driver_std를 링크하지 않는다. S3-C2b b1은 표면과 판정 계약, C3b e는 벡터 데이터와 표준 바이트 기대, C3b f는 데모, N6c는 실행 본문이다. 현재 복호·실행·판정 함수는 NotInThisStage이며 통과나 수준을 만들어내지 않는다.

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

벡터는 제품 데이터 `conformance/<type>@<major>.vectors`, 첫 줄 `hbs-vectors 1`이며 hbs_link가 싣는다. C3b e/f 전에 임의의 벡터를 생성해 수용의 근거로 삼지 않는다. EOF 한가함·막힌 호출·중단 불가 호출, 안전 계획, 신원 질의/열기의 sent, 기한·취소·스트림·오류·프로토콜 판을 실제 프로세스로 확인할 행은 C3b/N6c/GATE가 채운다. 실제 COM/HID/DLL/장비/바깥 네트워크는 열지 않는다.
