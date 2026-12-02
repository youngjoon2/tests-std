# 조회 전용 지식 통로 (계약 41)

지식 서버는 제품 실행 파일과 같은 디렉터리에 배포하는 stdio 실행 파일이다. 앱의 조작은 이 서버가 아니라 따로 둔 조작 서버(계약 59, `hbs_control_mcp.md`)가 받는다. 이 서버의 규칙(프로세스, 네트워크, 쓰기 없음, 조회 전용)은 그대로다(ADR 0045). 실행 인자는 `--snapshot <절대 경로>` 한 쌍이다. 앱은 대화 전용 Local AppData 디렉터리 아래에서 편집 사본과 별도인 디렉터리에 가린 입력을 쓴다. 서버는 이 파일을 한 번 열어 불변 값으로 보관한다. 에이전트의 경로 인자, 장비 탐색, 프로세스 실행, 사용자 파일 쓰기를 받는 도구는 없다.

## 스냅샷과 쪽

`hbs_wire::knowledge::Snapshot`이 판 2를 인코딩하고 읽는다. 머리는 판, 레지스트리 세대와 내용 다이제스트, 선택한 프로필 이름(없으면 null), 순서 있는 항목을 갖는다. 타입은 id·그룹·선택적 도움말, 명령은 선언한 매개변수·출력·도움말과 효과, 역할은 타입·필요 그룹·결합 여부를 공개한다. 한계·레일·기능 표지·변수는 선택한 프로필에서 가져온다. 역할이 결합되지 않았음(false)과 결합 정보를 제공할 수 없음(null)을 구별한다. 벤치의 주소·시리얼·장비 신원·호스트 이름, 대상 설정 표와 프로필의 원본 바이트를 담을 자리는 없다. 사본 편집에 필요한 파일 선택은 계약 42에서 다룬다.

쪽은 시작 위치 offset부터 최대 64개이며 같은 스냅샷의 판·세대·다이제스트·프로필을 포함한다. total은 실제 항목 수다. 다음 항목이 있을 때만 next_offset이 있다. 끝 위치와 같은 offset은 빈 쪽으로 읽을 수 있다. 끝을 넘는 위치는 오류다. 모르는 판, 겹친 키, 형식에 없는 필드, 크기 한도 초과는 오류로 보인다. 스냅샷 파일의 상한은 16 MiB다.

## MCP

악수는 initialize, notifications/initialized 순서다. 초기화가 끝난 뒤 tools/list와 tools/call을 제공한다. `knowledge_page(offset)`는 같은 머리의 다음 쪽을 돌려준다. `check(text)`는 정적 진단, `plan(text)`는 그 입력의 계획과 진단을 돌려준다. 두 도구는 열린 파일이나 엔진에 요청하지 않는다. 계산에 필요한 선언이 없으면 미해석과 해당 원인을 유지한다. 스냅샷을 읽지 못한 경우 악수에서 실패 원인을 전한다. execute나 등록되지 않은 도구는 오류다. 원래 JSON-RPC 식별자와 요청·응답 경계는 계약 10을 따른다.

계약 기준은 [손 스냅샷](../../fixtures/s6/knowledge/snapshot-v2.json)이다. 기계 위치·장비 주소의 표지는 스냅샷의 출력에 없고 자동 시험 입력에서만 사용한다. 이 계약의 판 번호는 묶음 A~D의 공개 안정 여부와 독립적이다.

### 원문의 정적 계산

대화가 시작될 때 만든 스냅샷의 `static_input`에는 정적 결합에 필요한 공개 선언만 담는다. 단위와 타입 핀, 역할의 한계 연결, 명령 인자와 효과·시간 선언을 복원한다. 실행 파일, 배선과 대상 설정, 신원 조건, 메모리 영역과 이미지 경로는 이 형식에 없다. 보호된 기본값이나 표현할 수 없는 안전 조건을 가진 선언은 이름과 이유가 응답의 `unavailable`에 남는다. 정적 선언이 없는 판 2 스냅샷은 쪽을 읽을 수 있고, 계산 요청에는 선언이 없다는 오류를 돌려준다.

`check`와 `plan`은 받은 UTF-8 원문을 그대로 해시하고 같은 문서 파서·정적 계획기로 검사한다. `source_digest`는 BOM·줄 끝을 포함한 원문의 SHA-256이고, `registry_digest`와 `registry_generation`은 대화 시점 레지스트리의 값이다. 진단에는 종류·심각도·층·반열린 바이트 범위·원문 조각이 있다. `plan`은 여기에 표준 계획 텍스트와 파일 준비·테스트·정리별 시간선을 더한다. 동작 길이와 조건 성립 시각은 미정이며 반복은 펼치지 않는다.

한 번에 테스트 한 파일만 받는다. 외부 import, 다른 프로필과 그룹 본문이 필요하면 계획기에 해당 입력이 없다는 진단이 보인다. `duts` 줄이 이름 지은 프로필 가운데 선택한 프로필 밖의 것은 계획의 입력에 `Listed::NotLoaded`로 들고 그 이름에 `dut-profile-unreadable` 경고가 선다. 그 이유는 두 언어 글이다: `the snapshot holds only the selected profile` / `스냅샷에는 고른 프로필만 있다`(꾸러미 FX-CLEAN, 판정 96의 FX-CLI5 요청 2. 그 앞에는 두 언어 문장에 같은 철자 `profile_outside_snapshot` 하나가 들었다). 응답의 진단은 글을 싣지 않으므로(아래 「지식 판 2의 멤버」) 이 글은 계획의 진단에만 있다. 시험: `src/calculate.rs`의 단위 시험(`tests/unit/calculate.rs`)의 `a_profile_outside_the_snapshot_is_said_in_each_language`. RPC 프레임 한도와 원문 131,072바이트, 물리 줄 본문 65,536바이트 한도를 각각 적용한다. [stdio 기준 입력](../../fixtures/s6/knowledge/static-v2.jsonl)은 같은 CRLF 원문의 진단과 5 ms 계획을 읽는다.

### 지식 판 2의 멤버

스냅샷 머리는 순서대로 snapshot_version(2), registry_generation, registry_digest, selected_profile이다. entries와 선택적인 static_input이 따른다. 쪽 응답은 같은 머리에 offset, total, next_offset, entries가 붙는다. 끝의 next_offset은 null이다. 손 기준은 fixtures/s6/knowledge의 all-declarations-v2.json과 all-declarations-page-v2.json이다.

| entries의 kind | 선언별 멤버 |
|---|---|
| device_type | id, title, help, groups |
| command | id, category, title, help, parameters, outputs, needs_groups, effects, unresolved_effect_lines |
| role | name, device_type, needs, bound(true·false·null) |
| limit | name, minimum, maximum |
| rail | name, nominal, minimum, maximum, max_current |
| feature | name |
| variable | name, value |

parameters의 각 항목은 name, value_type, required, primary, limit, help, default, range를 담는다. range는 양 끝 값 둘 또는 null이다. outputs는 name, value_type, unit, origin, class다. 선언 값은 type과 value로 적는다. text·integer·quantity·word·unit·role의 value는 문자열, boolean은 참·거짓, bytes는 0~255 정수의 배열이다. withheld에는 value가 없다.

| static_input의 멤버 | 값 |
|---|---|
| units | pack과 units를 담은 객체의 배열. 안쪽 원소는 [기호, 차원, 계수 문자열] |
| pins | [타입 이름, 주판]의 배열 |
| devices | id, per_channel, safe, limits, groups, verbs, readings, streams, 그리고 선택 멤버 protections(FX-D26). safe는 none 또는 fixed·by_role 선언. protections는 보호를 선언한 그룹마다 group과 protects(`"hardware"`, 또는 `{"watchdog":{"armed":{reading, field, word} 또는 null}}`)이고 그룹의 파일 차례다. 선언한 그룹이 없는 타입에는 멤버가 없다 |
| commands | name, major, kind, source, params, groups, timing, typical, poll_period, effects, pair, outputs |
| vendors | pack, driver, device_type, vendor, action, params |
| conflicts | device_type, vendor, action, packs |
| profile | 선택이 없으면 null. links의 각 항목은 role, feeds, switches, limits([이름, 한계] 쌍), safe를 갖는다. safe_order와 allow_unguarded([역할, 벤더 또는 null, 동작] 쌍의 배열)도 포함한다. |
| unavailable | 정적 의미를 제공하지 못한 이름·이유의 배열 |

**판 2의 넓힘(FX-D26, FR 판정 99의 D-26).** `devices`의 선택 멤버 `protections`는 판 2를 넓힌 것이고 판을 올리지 않았다(주도 세션의 판정). 이 문서 첫머리의 "형식에 없는 필드는 오류" 규칙은 그대로다: 이 넓힘부터의 독자는 `protections`를 형식의 멤버로 받고, 그 밖의 모르는 멤버는 지금처럼 오류다. 이 넓힘 전의 독자는 `protections`를 형식에 없는 필드로 거부한다. 스냅샷은 대화마다 같은 빌드가 쓰고 읽으므로 그 길은 생기지 않는다. 멤버가 없는 원소는 보호 선언이 없는 타입으로 읽고, 지금 손 기준(`all-declarations-v2.json` 등)의 바이트는 그대로다. 꼴과 시험은 `hbs_wire.md`의 「지식 정적 입력의 보호 선언」이다.

**판 2의 넓힘(CALC-N1, ADR 0059).** `commands`의 인자와 출력의 `ty`가 코드 명령의 따르는 타입 셋을 싣는다: 인자 `quantity`는 `"any_quantity"`, 인자 `like:<a>`와 출력 `like = "<a>"`는 `{"like":"<a>"}`, 출력 `like_unit = "<u>"`는 `{"like_unit":"<u>"}`다(`hbs_schema::ValueType`의 `AnyQuantity`, `Like`, `LikeUnit`). 계산 출력의 `origin`은 `"computed"`다. 판을 올리지 않은 넓힘이고(위 문단과 같은 까닭: 스냅샷은 대화마다 같은 빌드가 쓰고 읽는다), 계산 명령이 없는 레지스트리의 바이트는 그대로다. 꼴과 시험은 `hbs_wire.md`의 「지식 정적 입력의 따르는 타입」이다.

check와 plan의 응답 본문은 source_digest, registry_digest, registry_generation, selected_profile, diagnostics, unavailable이다. diagnostics 원소는 severity, layer, kind, range([시작, 끝] 바이트), excerpt다. plan에는 원문 계획 문자열 plan과 timeline이 더 있다. timeline은 setup, tests, teardown이며 각 테스트에는 title, line, skipped, watches, setup, body, teardown이 있다. 각 단계는 line, range, item을 갖는다. item의 블록은 parts로 중첩되며 길이는 nanoseconds 또는 unknown(슬롯이면 slot 포함)이다. 사람의 줄은 kind `ask`, `operator`이고 길이는 늘 unknown `person`이다(FX-ASK2, `hbs_wire.md`의 「지식 계산의 사람의 줄」). check-result-v2.json과 plan-result-v2.json은 같은 CRLF 입력의 손 기준이다. 미등록 도구의 프로토콜 오류는 unknown-tool-v2.json에 있다.

## 프레임, 수명과 오류 (판정 86)

호스트는 작업 디렉터리 밖에서 만든 사본과 상위 폴더의 핸들을 대화가 끝날 때까지 보유한다. 지식 서버는 시작할 때 스냅샷을 한 번 읽는다. 초기화 뒤 원본 경로의 바이트가 달라져도 처음 읽은 선언을 사용한다.

요청과 응답 각각은 LF를 제외하고 262,144바이트까지다. 쪽당 64개 안에서 요청 id와 이스케이프한 content를 포함해 응답 한도에 드는 연속된 항목을 돌려준다. 한 항목도 들어가지 않으면 이름을 담은 entry_frame_limit 결과다. 위치가 끝과 같으면 빈 쪽이고, 끝을 넘으면 offset_range다. check와 plan의 디코딩한 원문은 131,072바이트까지이며 물리 줄의 내용은 공유 한도 65,536바이트까지다. JSON 이스케이프를 포함한 요청 프레임 한도도 적용한다.

도구 이름·요청 구조 오류는 -32602다. 도구의 입력 검사, 계산, 응답 크기 오류는 isError가 true인 결과다. content의 text에는 reason의 닫힌 철자와 detail의 값이 있다.

| 서버 코드 | 뜻 |
|---|---|
| -32010 | 초기화 순서 또는 중복 |
| -32011 | 중복 객체 키 |
| -32013 | 요청 프레임 한도 |
| -32014 | 식별자를 포함한 최소 응답도 한도 초과 |
| -32020 | 스냅샷 읽기 또는 판 검사 실패 |
