# hbs_hilbench_double

가정 계약의 실행 가능한 명세인 개발 전용 콘솔 실행 파일이다. 실제 hilbench가
아니며 모든 응답은 **연동 미검증**이다. 대역 시험의 통과는 실제 hilbench 연동
완료가 아니다(TS-10). 제품 패키지는 이 패키지에 의존하지 않는다.

일반 의존은 MCP 줄의 JSON을 읽고 쓰는 `serde_json =1.0.154` 하나다.
build 의존, 라이브러리, example, build script가 없다. dev 의존은
시험이 응답 JSON의 형태를 읽기 위한 `serde_json =1.0.154`와, 계약 시험이 공개
접점을 호출하기 위한 워크스페이스의 `hbs_hilbench`, `hbs_catalog`다.
대역 실행 파일은 클라이언트의 소스·타입·fixture를 사용하지 않고 가정 대장의
행을 직접 옮겼다. 계약 시험도 클라이언트 내부 구현에서 기대값을 만들지 않는다.

## 지정과 호출

앱의 **설정 1: hilbench 실행 파일 경로**에 빌드 결과
`target/debug/hbs_hilbench_double.exe`의 절대 경로를 넣는다. 대역 전용 스위치는
없다(ST-5). 다른 시나리오를 쓰려면 그 실행 파일을 아래 이름으로 복사하고
설정 1에 사본의 경로를 넣는다. 한글과 공백이 든 경로도 사용할 수 있다.

확장자를 뺀 파일 이름으로만 고른다. 비교는 ASCII 대소문자를 무시한다.

- `hbs_hilbench_double`: `normal`
- `hbs_hilbench_double-<시나리오>`: 아래 표의 시나리오. `-normal`도 허용한다.
- 목록 밖 이름, 접미사 없음, 추가 문자·점·공백은 오류다.

자기 실행 파일의 이름은 `current_exe()`로 얻는다. `argv[0]`, 환경 변수,
설정 파일, 현재 폴더, 실행 파일 옆의 파일, 시계로 시나리오를 바꾸지 않는다.
`HILBENCH_BUSY_POLICY`도 읽지 않는다. CLI 조회는 stdin을 읽거나 기다리지 않고
응답 후 종료한다. MCP 서버는 stdin의 줄을 읽고 EOF에서 종료한다. 두 경로 모두
파일 쓰기, 네트워크, 자식 프로세스, sleep, 창 생성이 없다.

CLI 조회 argv는 문서 04 §1 L10~L14(HC-004)의 순서 그대로다.

```text
capabilities --json
catalog --json
kb status --json
kb search <질의> --kind <kind> --top-k <n> --json
kb get <id> --json
```

질의·kind·n·id는 의미를 해석하지 않는 인자 한 개씩이다. 한글, 공백,
따옴표, 빈 문자열 등 어떤 값도 받는다. `--top-k`도 숫자로 검사하지 않는다.
이 값들은 고정 응답을 바꾸지 않는다. 실제 검색기나 KB 저장소를 구현하지 않는다.

## 대역 표시

capabilities의 최상위에 다음 객체를 둔다. `features` 안이 아니다.

```json
{"hbstudio_surrogate":{"scenario":"normal"}}
```

`scenario`는 선택된 소문자 시나리오 이름이다. 이는 **hbstudio가 정한 대역
계약**이며 hilbench의 사실이나 HC 행이 아니다(가정 대장 0절, T023 결정 1).
대역 표시가 없다고 실제 hilbench로 확인되었다는 뜻도 아니다.
catalog나 KB 응답 하나만으로는 대역에서 온 것인지 알 수 없으므로 같은 실행
파일의 capabilities와 묶어야 하며, 그 연결은 모델 계층의 일이다(접점 7 §6).

## 시나리오

대상 밖 조회는 정상과 같은 응답이다. capabilities의 대역 표시는 선택한 이름을
반영한다. 모든 fixture는 stderr가 비며, 표에 명시한 경우 외에는 종료 코드 0이다.
같은 이름·인자는 항상 같은 바이트와 종료 코드를 낸다.

| 이름 | 대상 조회 | 출력 | 근거 |
|---|---|---|---|
| `normal` | 다섯 모두 | 정상 형태, capabilities 대역 표시 | HC-196~HC-204 |
| `empty-output` | 다섯 모두 | stdout 0바이트, exit 0 | HC-080, 문서 04 §2 L33 |
| `non-utf8` | catalog | 바이트 `FF FE`, exit 0 | HC-156 |
| `two-json` | capabilities | `{}\n{}\n` 두 JSON 문서 | HC-156 |
| `schema-2` | KB 셋 | 정수 `schema_version:2` | HC-200 |
| `schema-string` | KB 셋 | 문자열 `schema_version:"1"` | HC-200 |
| `error-zero` | KB 셋 | `ok:false`, error code `busy`, message, exit 0 | HC-200·HC-204, 문서 04 §5 L71 |
| `error-nonzero` | KB 셋 | `ok:false`, error code `placeholder-error`, message, exit 17 | HC-200·HC-204 |
| `missing-name` | catalog | `commands[1]`에서 필수 `name` 누락 | HC-199 |
| `null-values` | catalog, kb get | `commands[0].aliases:null`, `data.sources:null` | HC-196 ④, HC-199·HC-203 |
| `extra-keys` | 다섯 모두 | 최상위 `placeholder_extra` 추가. 모르는 키의 내부에는 null도 있음 | HC-196 ⑤ |
| `next-offset` | kb get | 본문과 `next_offset:7`, `next_part` 없음 | HC-203 |
| `next-part` | kb get | 본문과 `next_part:"placeholder-part"`, `next_offset` 없음 | HC-203 |
| `exit-mismatch` | catalog | 정상 응답, exit 17 | HC-204 |
| `capabilities-envelope` | capabilities | 정상 객체를 KB 형태 envelope의 `data` 안에 넣음 | HC-197 위반 |
| `features-array` | capabilities | `features:[]` | HC-197 위반 |
| `empty-lists` | catalog, kb search | `commands:[]`, `data.results:[]` | HC-196 ③, HC-198·HC-202 |
| `duplicate-top` | KB 셋 | 최상위에 `"ok":false,"\u006fk":true`를 순서대로 두고 정상 `data`를 유지. escape를 푼 `ok`가 겹쳐 전체 형태 오류, 객체 경로 `$` | HC-196 ⑦, HC-200, 접점 7 §3·§4 |
| `duplicate-command` | catalog | `commands[1]`에 `"name":"WaitTime","name":"placeholder-duplicate-name"`을 순서대로 둠. 전체 형태 오류, 객체 경로 `$.commands[1]`와 원소 발췌 | HC-196 ⑦, HC-199, 접점 7 §3·§4 |
| `duplicate-opaque` | catalog, kb status | catalog의 `schema`·`tool`, status의 `data` 각각에 `{"placeholder-key":1, "placeholder-key":2}`. 성공이며 쉼표 뒤 공백과 두 키를 포함한 원문 그대로 보존 | HC-196 ⑦, HC-198·HC-201, 접점 7 §3 |

capabilities 자체가 깨지는 `empty-output`, `two-json`은 대역 표시도 없다.
`capabilities-envelope`에서는 잘못 감싼 `data` 안에 표시가 있고,
`features-array`에서는 최상위 표시를 유지한다. 나머지는 모두 최상위 표시가 있다.
exit 17은 임의의 주입 값이다. 조회의 0 아닌 코드에 bench의 의미를 붙이지 않는다
(HC-204, 가정 대장 14.4절).
겹친 키 시나리오는 대역이 주입하는 상황이다. 실제 hilbench가 같은 키를 두 번
내는지는 미정이며, `duplicate-top`과 `duplicate-command`에서 어느 값도 골라
정상으로 만들지 않는다. 세 새 시나리오의 대상 밖 조회는 위의 정상 유지 규칙을
따른다. 기존 시나리오의 응답 바이트에는 영향을 주지 않는다.

## 응답 표와 출처

응답은 [src/responses.rs](src/responses.rs)에 손으로 적은 JSON 조각과 필드 표로
모여 있다. 키 상수 다음에 HC ID와 문서 근거를 적었다. 필드 이름을 바꿀 때는
이 파일의 해당 상수 한 곳을 바꾸며, 별도의 기대값을 가진 시험도 새 계약으로
검토한다. 예를 들어 HC-199의 `allowed_keys` 이름 변경은 `ALLOWED_KEYS` 상수다.

| 필드/동작 | 근거 | 표 위치 |
|---|---|---|
| `schema`, `features`와 기능 이름/값 | HC-157·HC-197, 문서 04 §1 L18 | `capabilities` |
| `schema`, `tool`, `commands` | HC-075·HC-159·HC-198, 문서 04 §2 L26 | `catalog` |
| `name`, `aliases`, `allowed_keys`, `lifecycle`, `effect` | HC-159·HC-199, 문서 01 §5 L60 | `catalog` |
| lifecycle의 `role`, `family`, `context_param` | HC-199, 문서 03 §5 L66 | `catalog` |
| `schema_version`, `ok`, `data`, `error`, `code`, `message` | HC-076·HC-081·HC-200, 문서 04 §2 L27·§5 L67/L71 | `envelope` |
| status의 해석하지 않는 `data` | HC-161·HC-201, 문서 04 §1 L12 | `response` |
| `results`, `id`, `snippet` | HC-161·HC-202, 문서 04 §1 L13, 문서 01 §5 L62 | `search` |
| `body`, `id`, `sources`, `next_part`, `next_offset` | HC-161·HC-203, 문서 01 §5 L61~L63 | `get` |
| `placeholder_extra` | HC-196 ⑤의 모르는 키 주입. hilbench 필드가 아님 | `object` |
| `hbstudio_surrogate.scenario` | T023 결정 1. HC 행이 아닌 대역 계약 | `capabilities` |
| UTF-8 JSON 한 문서, stdout, 종료 코드 | HC-156·HC-204 | `response`, `main.rs::run` |
| argv 모양, 네이티브 실행 파일 | HC-004·HC-102·HC-155, 문서 04 §1 L10~L14·§6 L84 | `main.rs::query` |

정상 catalog에는 `Wait`, `WaitTime`, `ExpectCanRx`, `SendCanMsgOnce`,
`SetContextValue`를 넣었다. alias `WaitTime`, Params 키 `waitTime`, KB id
`cmd:ExpectCanRx`는 인계 문서의 예시다. 이 가짜 catalog에서의 연결·중복이
실제 설치본에서도 맞다는 주장은 하지 않는다. 선택 필드와 lifecycle 하위 키의
있음·빈 값·없음을 각각 보이며, 명령 분류·역할·증거 종류 키는 넣지 않았다.
정상 search는 동일한 예시 id를 두 번 주고 서로 다른 snippet을 준다.
정상 get에는 본문·출처 목록이 있고 이어 읽기 키는 없다.

`placeholder`로 시작하는 schema, tool, 기능 이름/값, lifecycle 문자열,
effect, 본문, 출처 식별자, 오류 값은 모두 지어낸 자리표시 값이다. 버전,
지원 기능, 실행 의미, 판정, 실제 장비 또는 파일 경로를 나타내지 않는다.
`sources`의 `placeholder-source:1`도 출처 형태의 가짜 식별자이며 파일 링크가 아니다.
KB status는 내용 미정이므로 자리표시 문자열을 그대로 준다(HC-201).

### 정상 fixture의 고정 값

다음 표는 계약 시험의 독립 기대값을 위한 대역의 설계값이다. hilbench의 실제
목록이나 의미를 주장하지 않는다. 선택 필드의 없음·빈 값과 중복 배열의 보존은
HC-196 ③·⑥, 형태는 HC-199와 접점 7 §3·§5를 따른다. `없음`은 키를 내지
않는다는 뜻이며, 빈 문자열 `""`·빈 배열 `[]`·빈 객체 `{}`와 구별한다.

| 순서·name | aliases | allowed_keys | lifecycle | effect |
|---|---|---|---|---|
| 0 · `Wait` | `["WaitTime","WaitTime"]` | `["waitTime","waitTime"]` | `{"role":"placeholder-start","family":"placeholder-family","context_param":"placeholder-context"}` | `"placeholder-effect"` |
| 1 · `WaitTime` | `[]` | `[]` | `{"role":"","family":""}` | `""` |
| 2 · `ExpectCanRx` | 없음 | 없음 | 없음 | 없음 |
| 3 · `SendCanMsgOnce` | 없음 | 없음 | `{"context_param":""}` | 없음 |
| 4 · `SetContextValue` | 없음 | 없음 | `{}` | 없음 |

분류·역할·증거 종류·KB 카드 목록을 채우는 키는 모든 명령에서 없다. `WaitTime`
조회는 `Wait`의 중복 alias와 이름이 `WaitTime`인 별도 명령을 모두 포함하므로
접점 5의 조회 결과는 모호하다. 제공된 각 값의 근거는 접점 7 §5의 catalog 전체
HC 목록이며 모두 미검증이다. 세 버전은 제공하지 않는다(HC-158의 위치 미정).

| 응답 | 고정 값 | 근거 |
|---|---|---|
| capabilities | `schema`는 `"placeholder-capabilities-schema"`, `features`는 `{"placeholder-feature":{"placeholder-value":"placeholder-supported"}}` | HC-197, 접점 7 §3 |
| catalog | `schema`는 `"placeholder-catalog-schema"`, `tool`은 `"placeholder-tool"` | HC-198, 접점 7 §3 |
| kb status | `data`는 `"placeholder-kb-status"` | HC-201, 접점 7 §3 |
| kb search | id `cmd:ExpectCanRx` 두 항목. snippet은 순서대로 `placeholder-snippet-first`, `placeholder-snippet-second`. 결과는 항상 더 있는지 모름 | HC-196 ⑥, HC-202, 접점 7 §2·§3 |
| kb get | id `cmd:ExpectCanRx`, body는 `placeholder 본문` + LF + `placeholder-only`, sources는 `["placeholder-source:1"]`. 정상은 이어 읽기 키 없음, 카드 전부 | HC-203, 접점 7 §2·§3 |
| KB 오류 주입 | `error-zero`·`error-nonzero`의 message 모두 `placeholder-error-message`. code와 exit는 시나리오 표대로 | HC-200·HC-204, 접점 7 §4 |

`next-offset`과 `next-part`의 본문·id·sources는 정상 get과 같으며, 시나리오 표의
이어 읽기 키 하나만 추가된다. 해당 카드는 부분이며 이어 읽기 호출은 하지
않는다(HC-203, T024 결정 2). 근거 HC 목록과 문서 명시/가정의 상태는 접점 7
§5를 그대로 기대하며, 어느 것도 실제 설치본에서 확인됨으로 올리지 않는다.

## 지원하지 않는 요청과 오류

아래 MCP 절의 정확한 `mcp serve --workspace <dir>` 외 MCP argv,
`bench`, `config setup/probe`, `inspect`, 실행 시작·취소,
`--mock` 옵션, 빠진 `--json`, 인자 순서 변경, 추가 인자, 시나리오 선택 인자는
지원하지 않는다. 이 요청들과 모르는 실행 파일 이름에는 stdout을 비운 채 받은
이름 또는 argv 원문을 debug 표기로 stderr에 적고 exit 64로 끝난다. 문자열 안의
제어 문자·따옴표 등은 escape되어 인자 경계를 구분할 수 있다. 불투명 값 자리의
`--mock` 같은 문자열은 옵션이 아니므로 그대로 받는다.

이 오류 형식과 exit 64/74는 대역 자신의 계약이다. hilbench의 오류 형식이나
코드 의미를 주장하지 않는다. stderr 쓰기 자체가 실패하면 exit 74다.
정상처럼 보이는 응답으로 요청 오류를 숨기지 않는다.

## MCP 검사 서버

다음 argv만 서버를 시작한다(문서 04 §1 L15, HC-005).

```text
mcp serve --workspace <dir>
```

`<dir>`은 한글·공백·빈 문자열을 포함한 불투명한 인자 하나다. 서버는 폴더를
열거나 만들지 않고 `path`가 가리키는 파일도 읽지 않는다. 두 값으로 시나리오나
응답을 바꾸지 않는다(T029 결정 5). 인자 순서 변경·누락·추가는 위의 exit 64
계약을 따른다. 실제 hilbench의 경로 처리와 workspace 경계는 미정이다(Q-13).

MCP 시나리오 이름으로 CLI 조회를 호출하면 정상 CLI 응답을 내며 capabilities의
`hbstudio_surrogate.scenario`만 선택한 이름이다. 위 CLI 시나리오 이름으로
서버를 시작하면 정상 MCP 동작이다. 두 종류 모두 실행 파일 이름으로만 고른다.

서버는 UTF-8 JSON-RPC 메시지를 한 줄씩 읽고, stdout에 메시지 하나와 LF 하나를
쓴 뒤 flush한다. 일반 로그는 stdout에 섞지 않는다(HC-192, 문서 04 §1 L20).
정상 동작의 stderr는 비어 있다. 받은 줄의 목록이나 요청 기록 파일은 만들지
않는다. 실제 hilbench가 아니며 **대역 통과는 연동 완료가 아니다**(TS-10).

### 메서드와 초기화

| 메서드 | 동작 | 근거 |
|---|---|---|
| `initialize` | 개정 `2025-11-25`, `capabilities.tools`, 자리표시 `serverInfo`로 답한다 | HC-163, T029 결정 1, MCP lifecycle |
| `notifications/initialized` | 초기화 응답 뒤 받는 알림이며 답하지 않는다 | MCP lifecycle·basic |
| `tools/list` | 검사 도구 하나. 다음 페이지가 없으므로 `nextCursor`를 내지 않는다 | HC-209, T029 결정 2, MCP tools |
| `tools/call` | `hilbench_inspect_script`와 문자열 `arguments.path`를 받아 고정 검사 결과를 낸다 | HC-085·HC-207~HC-211 |
| `ping` | 받은 요청 ID로 빈 결과 `{}`를 보낸다 | MCP ping |

초기화 결과는 `protocolVersion`, `capabilities`, `serverInfo`를 가진다.
`serverInfo.name`은 `placeholder-hbstudio-surrogate`, `serverInfo.version`은
`placeholder-version`이다. 둘 다 실제 hilbench의 식별자가 아닌 자리표시다.
선택 필드인 `instructions`는 내지 않는다. 일반 호출은
초기화 응답 뒤 `notifications/initialized`까지 받아야 가능하다. 그 전의
`tools/list`·`tools/call`과 두 번째 `initialize`를 거절하는 것은 순서 결함을
드러내기 위한 **대역 자신의 계약**이다(T029 결정 4).

정상 도구의 `inputSchema`는 다음과 같다. 다른 도구나 실행 도구를 알리지 않는다.

```json
{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}
```

정상 검사 결과는 `content`의 text 원소 하나에 envelope JSON 문서 하나를 싣는다.
`schema_version`은 정수 1, `ok`는 true이며 `data.errors`에는 문자열 오류와
`message`·`line`·`tc`·`sequence`·`command`를 가진 위치 객체가 순서대로 있다.
`command_samples`는 해석하지 않는 자리표시 값이고 `truncated`는 false다.
모든 내용은 가정 HC-207~HC-211에서 옮긴 가짜 fixture다. `ok:true`는 요청 성공이며
TC PASS나 HW 준비를 뜻하지 않는다. 줄 번호의 기준도 정하지 않는다(HC-166).

| 정상 `data`의 고정 값 | 내용 |
|---|---|
| `errors[0]` | 문자열 `placeholder-string-error` |
| `errors[1]` | `message:"placeholder-location-error"`, `line:7`, `tc:"007"`, `sequence:3`, `command:"placeholder-command"` |
| `command_samples` | `{"placeholder-sample":"placeholder-only"}` |
| `truncated` | `false` |

TC의 문자열과 Sequence의 정수는 타입 구분을 보이기 위한 가짜 좌표다. 실제
파일의 행을 나타내지 않는다. `mcp-extra-tool`의 가짜 이름은
`placeholder-unrelated-tool`, `mcp-extra-required`의 추가 키는
`placeholder-required`이며 둘 다 hilbench 도구·인자에 대한 제안이 아니다.

### MCP 시나리오

표의 대상 이외 메시지는 정상과 같다. `normal`은 위 정상 응답이며, CLI 전용
시나리오도 MCP에서는 이 동작을 한다. 같은 시나리오와 메시지 순서는 같은
바이트를 낸다. 클라이언트 ID는 해당 응답에 그대로 들어간다. 아래의 "해석기"는
`hbs_hilbench` 검사 해석, "접점 10"은 `hbs_rpc`의 MCP 층이다. 수락으로 적은
경우도 TC 통과라는 뜻은 아니다.

| 파일 이름의 시나리오 접미사 | 대상·출력 | 근거 | 받는 층의 기대 |
|---|---|---|---|
| `mcp-no-tools` | list: `tools:[]`, 이후 준비 경계 알림·ping·수신 확인(아래 설명) | HC-209, 대역 자체 수명 계약 | 해석기: 검사 사용 불가, 준비 뒤에도 stdin 유지 |
| `mcp-no-path` | list: 검사 도구의 `properties`에 `path` 없음 | HC-209 | 해석기: 검사 사용 불가 |
| `mcp-extra-required` | list: `required`에 `path` 외 자리표시 키 추가 | HC-209 | 해석기: 검사 사용 불가 |
| `mcp-duplicate-properties` | list: 검사 도구의 `inputSchema.properties` 객체 안에 `path`가 두 번 | HC-209, 접점 7 §9.2·FB-9, T030 결정 2 | 해석기: 겹친 키 형태 오류로 검사 사용 불가. 접점 10은 속성 안쪽을 읽지 않음 |
| `mcp-extra-tool` | list: 검사 도구와 가짜 도구 하나 | HC-209 | 해석기: 정확한 검사 이름만 선택, 수락 |
| `mcp-non-text` | call: `content` 원소가 text가 아님 | HC-207 | 해석기: envelope 자리의 형태 오류 |
| `mcp-two-content` | call: text 원소 둘 | HC-207 | 해석기: envelope 자리의 형태 오류 |
| `mcp-tool-error` | call: `isError:true`와 `ok:false` envelope | HC-207 | 해석기: 도구 실패, envelope 오류 원문도 표시 |
| `mcp-tool-error-text` | call: `isError:true`, envelope 없는 일반 text | HC-207 | 해석기: 도구 실패 |
| `mcp-busy` | call: `ok:false`, `error.code:"busy"` | HC-208·HC-103·HC-107 | 해석기: envelope 오류 |
| `mcp-unknown-error` | call: `ok:false`, 모르는 자리표시 error code | HC-208·HC-107 | 해석기: code를 그대로 보이는 envelope 오류 |
| `mcp-schema-2` | call: `schema_version:2` | HC-208·HC-200 | 해석기: 모르는 schema 버전 |
| `mcp-duplicate-envelope` | call: text 안 envelope 최상위의 `ok`가 두 번 | HC-208·HC-196 ⑦ | 해석기: 형태 오류 |
| `mcp-duplicate-data` | call: text 안 `data.errors` 키가 두 번 | HC-208·HC-196 ⑦ | 해석기: 형태 오류 |
| `mcp-duplicate-result` | call: 결과 객체의 `isError`가 true, false 순으로 두 번 | HC-207, 접점 10·FB-9 | 접점 10: 형태 오류 |
| `mcp-duplicate-content` | call: content 원소의 `text` 키가 두 번 | HC-207, 접점 10·FB-9 | 접점 10: 형태 오류 |
| `mcp-null` | call: `truncated:null` | HC-208·HC-196 ④ | 해석기: 형태 오류 |
| `mcp-extra-keys` | call: 가정 행에 없는 자리표시 키 추가 | HC-208·HC-196 ⑤ | 해석기: 확장 필드를 해석하지 않고 수락 |
| `mcp-no-message` | call: 위치 객체의 `message` 없음 | HC-211 | 해석기: 오류 아님, 그 항목은 원문으로 표시 |
| `mcp-location-type` | call: 위치 객체의 `tc`가 boolean | HC-211·HC-196 ④ | 해석기: 형태 오류 |
| `mcp-truncated` | call: `truncated:true` | HC-211 | 해석기: 잘림으로 수락 |
| `mcp-no-truncated` | call: `truncated` 없음 | HC-211 | 해석기: 잘림 여부 모름으로 수락 |
| `mcp-empty-errors` | call: `errors:[]` | HC-211·HC-086 | 해석기: 오류 보고 없음, 통과로 바꾸지 않음 |
| `mcp-ping` | call: 서버 ping의 빈 결과를 받은 뒤 검사 결과 | HC-193, T027 결정 6 | 접점 10: ping 응답, 해석기: 이후 결과 수락 |
| `mcp-silent` | call: 결과 없이 EOF까지 입력을 받음 | T027 수용 기준 3 | 접점 10·해석기: EOF 뒤 응답 없이 끝남 |
| `mcp-exit` | call: 결과 없이 exit 17 | T027 수용 기준 3 | 접점 10·해석기: 응답 없이 끝남 |
| `mcp-rpc-error` | call: JSON-RPC `-32000` 오류 | T027 수용 기준 6 | 접점 10·해석기: JSON-RPC 오류 |
| `mcp-init-error` | initialize: JSON-RPC `-32602` 오류 | HC-163, T029 결정 1 | 접점 10: 초기화 거절, 해석기: 사용 불가 |

겹친 키 다섯 시나리오는 JSON 값으로 다시 직렬화해 중복을 없애지 않고 원문에
두 키를 직접 쓴다. 실제 서버가 중복 키를 내는지는 미정이다. 시험도 전송된
원문에서 두 키가 같은 JSON 객체의 직접 멤버로 남아 있는지 확인한다. 다른
객체나 배열의 다른 원소로 옮겨진 키는 중복으로 세지 않는다.

### 대역 자신의 오류와 종료

다음 오류 코드·메시지와 종료 코드는 대역의 계약이다. 실제 hilbench의 오류나
종료 의미가 아니다. JSON-RPC의 표준 오류 이름과 코드는 규격을 따른다.

| 입력 | 처리 |
|---|---|
| JSON으로 읽을 수 없는 줄 | `id:null`, `-32700` Parse error |
| 잘못된 메시지, 요청 전용 메서드에서 빠진 ID | 검출 가능한 ID 또는 `null`, `-32600` Invalid Request |
| 수신 객체의 겹친 키(escape를 푼 이름으로 비교) | 요청은 `id:null`, `-32600`; 응답·알림은 stderr 진단만 하고 상태를 바꾸지 않음 |
| 모르는 메서드의 요청 | 해당 ID, `-32601` Method not found |
| 모르는 도구, 없거나 문자열이 아닌 `path`, 잘못된 초기화 인자 | 해당 ID, `-32602` Invalid params |
| initialized 전 도구 요청 | 해당 ID, `-32002` 대역 상태 오류 |
| 두 번째 `initialize` | 해당 ID, `-32600` Invalid Request |
| ping을 기다리는 중 추가 검사 호출 | 해당 ID, `-32002` 대역 상태 오류 |
| 줄 길이 1 MiB 상한 초과 | `id:null`, `-32600`; 그 줄을 끝까지 버리고 다음 줄을 계속 받음 |

초기화 인자는 문자열 `protocolVersion`, 객체 `capabilities`, 문자열 `name`과
`version`을 가진 `clientInfo`를 요구한다. 지원 개정 응답은 항상 `2025-11-25`다.
첫 초기화의 인자가 틀려도 그 시도는 끝났으며 두 번째 초기화를 받지 않는다.
입력 오류 응답 뒤에도 연결을 유지하며, 잘못된 요청을 정상 결과로 바꾸지 않는다.
1 MiB는 대역 자신의 메모리 한도이며 hilbench가 정한 한도가 아니다.
입력 JSON의 문법은 `serde_json`으로 검사한다. 그 뒤 키만 별도로 훑어 같은
객체의 중복 키를 찾고, `Value`가 고른 마지막 값으로 진행하지 않는다(FB-9).

알림에는 응답하지 않는다. 알 수 없는 알림, 대응하지 않는 응답, 잘못된 응답은
stderr로 진단하고 계속한다. 위 "빠진 ID" 규칙은 `initialize`, `tools/list`,
`tools/call`, `ping`처럼 이 대역이 요청으로만 받는 메서드의 잘못된 호출에
적용한다. `notifications/initialized` 같은 정상 알림과 구분되는 대역 계약이다.

`mcp-ping`은 `placeholder-ping-1`부터 순서대로 ID를 정해 ping을 보낸다.
그 ID의 `result:{}`를 받아야 보류한 검사 결과를 내며, 응답 전에는 결과를
내지 않는다. 보류하는 검사는 하나뿐이다. EOF가 먼저 오면 결과를 만들지 않는다.
`mcp-silent`도 EOF를 받으면 끝난다. 정상 EOF 종료 코드는 0이고 `mcp-exit`의
호출 중 종료는 17이다. stdin/stdout 오류는 기존 오류 출력 경로를 따른다
(exit 64, stderr 쓰기까지 실패하면 74). 서버는 타임아웃, sleep, 재시도,
강제 종료, 별도 shutdown 메서드를 사용하지 않는다.

`mcp-no-tools`는 `tools/list` 응답 뒤에
`notifications/placeholder-ready-boundary` 알림, ID가 `placeholder-ready-ping`인
서버 `ping`을 이 순서로 보낸다. 그 ID의 `result:{}`를 실제로 받아야
`notifications/placeholder-ready-confirmed` 알림을 한 번 보낸다. 알림에는
`jsonrpc`와 `method`만 있다. 확인 전 EOF면 확인 알림 없이 exit 0으로 끝난다.
도구 목록이나 검사 응답 내용은 바뀌지 않는다. 이 메시지 순서는 준비 뒤 stdin의
수명을 검증하기 위한 **대역 자신의 계약**이며 실제 hilbench 동작이 아니다.
계약 시험은 경계 알림을 소비하면 준비 future가 반환할 때까지 사건을 더
소비하지 않는다. 따라서 ping 응답은 반드시 준비 반환 뒤에 나가고, 확인 알림은
명시적 close 전에 대역이 그 응답을 받았다는 증거다. 종료 상태를 읽는 시점이나
정해진 시간 동안 프로세스가 살아 있다는 관찰에 기대지 않는다.

### MCP 응답의 출처

검사 응답은 [src/mcp_responses.rs](src/mcp_responses.rs), 수명과 오류 처리는
[src/mcp.rs](src/mcp.rs)에 있다. 응답 표의 필드 묶음마다 HC ID 또는 MCP 규격의
절을 주석으로 달았다. CLI의 [src/responses.rs](src/responses.rs)와 검사 표는
해석기 코드·타입·fixture를 사용하지 않고 각각 가정 행에서 직접 옮겼다.

| 필드·동작 | 근거 |
|---|---|
| `jsonrpc`, `id`, `result` 또는 `error.code`·`error.message` | JSON-RPC 2.0 §4·§5, MCP basic |
| 초기화 결과의 `protocolVersion`, `capabilities.tools`, `serverInfo.name`·`version` | MCP 2025-11-25 lifecycle·tools 및 schema.ts의 InitializeResult·Implementation, HC-163 |
| `tools`, `name`, `inputSchema`, `type`, `properties.path`, `required` | MCP tools·schema.ts의 Tool, HC-085·HC-209 |
| `content`, 원소의 `type`·`text`, `isError` | MCP tools·schema.ts의 CallToolResult·TextContent, HC-207 |
| text 아닌 주입의 `type:"image"`, `data`, `mimeType` | MCP schema.ts의 ImageContent. 내용은 실제 이미지가 아닌 가짜 bytes |
| `schema_version`, `ok`, `data`, `error.code`·`message` | HC-208·HC-200, 문서 04 §2 L28·§5 L67/L71 |
| `errors`, 위치 객체의 `message`·`line`·`tc`·`sequence`·`command`, `command_samples`, `truncated` | HC-211, 문서 02 §5 L85~L86 |
| 서버 `ping`와 빈 결과 | MCP ping, HC-193 |
| UTF-8, 줄 단위, stdout 메시지만 | MCP transports, HC-192, 문서 04 §1 L20 |

규격 근거는 MCP `2025-11-25`의 [basic](https://modelcontextprotocol.io/specification/2025-11-25/basic/index),
[lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle),
[transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports),
[tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools),
[ping](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/ping),
[공식 schema.ts](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-11-25/schema.ts),
[JSON-RPC 2.0](https://www.jsonrpc.org/specification)이다.
가정이 바뀌면 해당 응답 표와 독립 기대값을
함께 검토한다. 예를 들어 HC-211의 `truncated` 이름 변경은 검사 응답 표의
해당 키와 누락·null·true 주입, [tests/mcp.rs](tests/mcp.rs)의 기대 키 및 이
README 표를 바꿔야 한다. 실제 hilbench의 변경을 대역 시험 통과만으로 확인한
것처럼 기록하지 않는다.

### 지원 범위

조회용 MCP 도구, 실행·취소·job 도구, resources, prompts, logging, 목록 변경
알림, 페이지 나눔, 2026-07-28 계열과 다른 개정 응답은 구현하지 않는다.
스키마에 따른 범용 인자 검사, 파일 검사, 경로 정규화·경계 확인, 파일 기록도
하지 않는다. `path`는 문자열인지 확인할 뿐이다. 클라이언트가 workspace 안의
절대 경로만 보내는지는 T027, 그 클라이언트로 이 대역을 호출하는 시험은 T030의
범위다. 실제 hilbench의 개정·서버 요청·검사 키·경로 표기·겹친 키 여부는 계속
미정이다(Q-08·Q-13·Q-15·Q-16·Q-47·Q-53).

## 검증 범위

[tests/cli.rs](tests/cli.rs)는 빌드된 실행 파일을 `target/` 아래 한글·공백 폴더에
복사해 호출하고, 실제 stdout 바이트를 JSON으로 읽어 필수 필드와 형태를 검증한다.
시나리오별 주입, 다른 조회의 정상 유지, stderr/exit, 파일명과 인자 오류,
재실행의 동일성, 열린 stdin을 기다리지 않는 종료도 확인한다.
겹친 키는 JSON 객체로 읽기 전에 stdout 바이트에서 중복과 escape를 확인한다.
`search_rejects_type_in_the_fourth_argument_position`은 넷째 인자만 `--type`으로
바꾼 완전한 검색 요청이 exit 64와 stderr 원문으로 거절되는지 고정한다.

[tests/contract.rs](tests/contract.rs)는 대역 사본을 `hbs_hilbench`의 공개
`Request::execute`로 호출하고, 다섯 조회의 값·오류·근거·원문과 접점 5 스냅샷을
가정 대장, 접점 7 문서와 위 표에서 계산한 기대값으로 확인한다. 실행 파일과
CWD 모두 한글·공백 경로를 사용한다. 조회마다 요청 하나를 한 번 실행하며
sleep·재시도·이어 읽기를 쓰지 않는다.

[tests/mcp.rs](tests/mcp.rs)는 해석기를 쓰지 않고 실제 실행 파일과 argv로 서버를
띄운다. 한 세션 안에서 초기화·알림·도구 요청 순서, 오류 후 연결 유지, 각
시나리오의 필드와 타입을 확인한다. 겹친 키는 원문으로 확인하고, ping의 빈
결과 전에는 검사가 끝나지 않는 것과 열린 호출이 있는 상태의 EOF 종료도
확인한다. 이 시험은 대역 자신의 계약을 검증하며 T030의 클라이언트 계약 시험과
구분된다. 프로세스 수와 gate에서 걸린 전체 시험 시간은 T029 보고서에 적는다.

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이
아니다(연동 미검증, TS-10).
