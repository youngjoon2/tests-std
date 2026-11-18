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
`bench`, `config setup/probe`, `inspect`, CLI 실행 시작·취소,
`--mock` 옵션, 빠진 `--json`, 인자 순서 변경, 추가 인자, 시나리오 선택 인자는
지원하지 않는다. 이 요청들과 모르는 실행 파일 이름에는 stdout을 비운 채 받은
이름 또는 argv 원문을 debug 표기로 stderr에 적고 exit 64로 끝난다. 문자열 안의
제어 문자·따옴표 등은 escape되어 인자 경계를 구분할 수 있다. 불투명 값 자리의
`--mock` 같은 문자열은 옵션이 아니므로 그대로 받는다.

이 오류 형식과 exit 64/74는 대역 자신의 계약이다. hilbench의 오류 형식이나
코드 의미를 주장하지 않는다. stderr 쓰기 자체가 실패하면 exit 74다.
정상처럼 보이는 응답으로 요청 오류를 숨기지 않는다.

## MCP 검사·실행 서버

다음 argv만 서버를 시작한다(문서 04 §1 L15, HC-005).

```text
mcp serve --workspace <dir>
```

`<dir>`은 한글·공백·빈 문자열을 포함한 불투명한 인자 하나다. 서버는 폴더를
열거나 만들지 않고 `path`가 가리키는 파일도 읽지 않는다. 두 값으로 시나리오나
응답을 바꾸지 않는다(T029 결정 5). 인자 순서 변경·누락·추가는 위의 exit 64
계약을 따른다. 실제 hilbench의 경로 처리와 workspace 경계는 미정이다(Q-13).

`mcp-*`와 `job-*` 시나리오 이름으로 CLI 조회를 호출하면 정상 CLI 응답을 내며 capabilities의
`hbstudio_surrogate.scenario`만 선택한 이름이다. 위 CLI 시나리오 이름으로
서버를 시작하면 정상 MCP 동작이다. 모든 시나리오는 실행 파일 이름으로만 고른다.

서버는 UTF-8 JSON-RPC 메시지를 한 줄씩 읽고, stdout에 메시지 하나와 LF 하나를
쓴 뒤 flush한다. 일반 로그는 stdout에 섞지 않는다(HC-192, 문서 04 §1 L20).
정상 동작의 stderr는 비어 있다. 받은 줄의 목록이나 요청 기록 파일은 만들지
않는다. 실제 hilbench가 아니며 **대역 통과는 연동 완료가 아니다**(TS-10).

### 메서드와 초기화

| 메서드 | 동작 | 근거 |
|---|---|---|
| `initialize` | 개정 `2025-11-25`, `capabilities.tools`, 자리표시 `serverInfo`로 답한다 | HC-163, T029 결정 1, MCP lifecycle |
| `notifications/initialized` | 초기화 응답 뒤 받는 알림이며 답하지 않는다 | MCP lifecycle·basic |
| `tools/list` | 정상은 검사 도구 하나와 실행 도구 넷. 다음 페이지가 없으므로 `nextCursor`를 내지 않는다 | HC-209·HC-216, T037 결정 1, MCP tools |
| `tools/call` | `hilbench_inspect_script`와 문자열 `arguments.path`에 고정 검사 결과, 아래 실행 도구 넷에는 job 응답을 낸다 | HC-085·HC-207~HC-211·HC-215~HC-224 |
| `ping` | 받은 요청 ID로 빈 결과 `{}`를 보낸다 | MCP ping |

초기화 결과는 `protocolVersion`, `capabilities`, `serverInfo`를 가진다.
`serverInfo.name`은 `placeholder-hbstudio-surrogate`, `serverInfo.version`은
`placeholder-version`이다. 둘 다 실제 hilbench의 식별자가 아닌 자리표시다.
선택 필드인 `instructions`는 내지 않는다. 일반 호출은
초기화 응답 뒤 `notifications/initialized`까지 받아야 가능하다. 그 전의
`tools/list`·`tools/call`과 두 번째 `initialize`를 거절하는 것은 순서 결함을
드러내기 위한 **대역 자신의 계약**이다(T029 결정 4).

정상 검사 도구의 `inputSchema`는 다음과 같다. 실행 도구의 schema는 아래 실행 도구 절에 있다.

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
| 실행 도구의 `arguments`가 객체가 아님, 모르는 키, 필수 키 누락, 문자열 아닌 값, `mode`가 `"mock"`이 아님 | 해당 ID, `-32602`, `Invalid job arguments` |
| initialized 전 도구 요청(검사·실행 모두) | 해당 ID, `-32002`, `Server is not initialized` |
| 두 번째 `initialize` | 해당 ID, `-32600` Invalid Request |
| ping을 기다리는 중 추가 검사 호출 | 해당 ID, `-32002` 대역 상태 오류 |
| 줄 길이 1 MiB 상한 초과 | `id:null`, `-32600`; 그 줄을 끝까지 버리고 다음 줄을 계속 받음 |
| 한 프로세스의 두 번째 실행 시작(첫 job이 terminal이어도 같음) | `ok:false` envelope, code `busy`, message `placeholder-job-error-message` |
| terminal 전 결과 요약 요청 | `ok:false` envelope, code `placeholder-job-not-terminal`, message `placeholder-job-error-message` |
| `job-start-rpc-error`의 시작 | 해당 ID, `-32000`, `placeholder-job-start-error` |
| `job-start-exit`의 시작, `job-cancel-exit`의 취소 | 응답 없이 exit 17 |
| `job-start-silent`의 시작 | 응답 없이 입력을 계속 받음. EOF에서 exit 0 |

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

`mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`는 `tools/list` 응답 뒤에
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

목록에 없는 실행 도구 넷의 호출은 `-32602`, `Unknown tool`로 거절한다.
목록에 있으나 schema 주입이 있는 도구의 직접 호출은 기존 인자 검사를 따른다.
클라이언트는 schema가 맞지 않으면 호출 전에 기능을 사용 불가로 둔다(HC-216).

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

조회용 MCP 도구, `hilbench_start_batch`, artifact/log 도구, resources, prompts, logging, 목록 변경
알림, 페이지 나눔, 2026-07-28 계열과 다른 개정 응답은 구현하지 않는다.
스키마에 따른 범용 인자 검사, 파일 검사, 경로 정규화·경계 확인, 파일 기록도
하지 않는다. `path`는 문자열인지 확인할 뿐이며, 실행 인자는 아래 표의 키와 문자열 타입만
검사한다(`mode`는 `mock`만 허용). 클라이언트가 workspace 안의
절대 경로만 보내는지는 T027, 그 클라이언트로 이 대역을 호출하는 시험은 T030의
범위다. 실제 hilbench의 개정·서버 요청·검사 키·경로 표기·겹친 키 여부는 계속
미정이다(Q-08·Q-13·Q-15·Q-16·Q-47·Q-53).

## MCP 실행 도구

정상 목록은 `hilbench_inspect_script` 다음에 `hilbench_start_run`,
`hilbench_get_job`, `hilbench_cancel_job`, `hilbench_result_summary`를 알린다.
CLI 전용 시나리오도 같은 목록이다. 기존 `mcp-*` 시나리오의 검사 응답과 도구
목록 주입은 T029·T030의 바이트를 유지한다. `job-*`의 검사 응답은 정상과 같다.
도구 이름과 키는 HC-215~HC-224에서 옮겼다. `inputSchema`의 문자열 타입과
`required` 목록은 **대역이 고른 모양**이며, 실제 hilbench의 스키마를 확인한
것이 아니다(T037 결정 1, HC-216·HC-217).

| 도구 | `inputSchema` |
|---|---|
| `hilbench_start_run` | `{"type":"object","properties":{"script":{"type":"string"},"mode":{"type":"string"},"bench_config":{"type":"string"},"elf_path":{"type":"string"},"report":{"type":"string"}},"required":["script","mode"]}` |
| `hilbench_get_job` | `{"type":"object","properties":{"job_id":{"type":"string"}},"required":["job_id"]}` |
| `hilbench_cancel_job` | `{"type":"object","properties":{"job_id":{"type":"string"}},"required":["job_id"]}` |
| `hilbench_result_summary` | `{"type":"object","properties":{"job_id":{"type":"string"}},"required":["job_id"]}` |

인자는 객체여야 하고 표에 없는 키, 빠진 필수 키, 문자열이 아닌 값은 거절한다.
`mode`는 `"mock"`만 받는다(HC-169·HC-217, T037 결정 3). `script`,
`bench_config`, `elf_path`, `report`는 불투명한 문자열이다. 빈 문자열,
한글·공백·따옴표도 정규화하지 않으며 값을 해석하거나 경로를 열지 않는다.
시나리오와 응답은 인자의 내용으로 고르지 않는다. 조회 응답의 `job_id`만 받은
문자열을 그대로 되돌려 준다(HC-218·HC-220). 빈 job ID도 유효한 대역 입력이다.

실행 응답은 `content`의 text 원소 하나에 envelope JSON 하나를 싣는다.
envelope은 `schema_version:1`, `ok:true`와 `data`, 또는 `ok:false`와 문자열
`error.code`·`error.message`를 가진다(HC-215·HC-208). 주입 시나리오는 아래
표에서 정한 부분만 다르다. `ok:true`는 요청 성공이며 TC PASS나 HW 결과가
아니다(문서 04 §5 L74). terminal 여부와 종료 코드, SUMMARY는 서로 구별한다
(문서 05 §4 L63~L64, §5 L68~L76).

대역은 **파일을 쓰지 않는다**. 상태와 결과 파일을 만들지 않고,
`script`·`--workspace` 등 경로 인자로 파일을 읽지도 않는다. job 상태는 현재
프로세스의 메모리에만 있다. 새 프로세스는 이전 프로세스의 상태를 이어받지
않으며, 어떤 `job_id`에도 선택한 시나리오의 고정 상태 열을 처음부터 낸다.
이를 재연결 입력의 시험에 쓴다(HC-097·HC-168, M6 결정 5). 실제 worker나
workspace/state-dir 저장소를 재현하는 것이 아니다.

시계를 읽거나 sleep하지 않는다. 유효한 조회 호출이 상태 열을 하나씩 진행시키고
마지막 상태에서는 멈춘다. 취소 호출은 취소 쪽 상태 열로 전환한다(T037 결정 2).
이 순서는 **대역 자신의 계약**이며 실제 hilbench의 상태 순서·속도나 취소에
걸리는 시간을 정하지 않는다. 실제 hilbench가 아니며 **대역 통과는 연동 완료가
아니다**(TS-10). MCP mock이 지원하는 명령 범위도 가정하지 않는다(HC-094).

### 상태의 순서와 고정 값

정상 시작의 `data`는 `{"job_id":"placeholder-job-id","status":"queued"}`다
(HC-218, 문서 04 §5 L67). 한 프로세스는 시작을 한 번만 받아들인다. 그 뒤의
시작은 첫 job이 terminal이어도 `busy` envelope이다. 시작 전에 다른 job ID로
조회한 사실만으로 최초 시작을 막지는 않는다. 최초 시작은 앞선 조회·취소의 상태를
비우고 정상 상태 열의 처음으로 되돌린다. 시작·조회·취소에서 실제 작업이나
TC 실행이 생기는 것은 아니다.

| 사건·조회 순서 | `status` | 나머지 `data` | 근거 |
|---|---|---|---|
| 정상 시작 | `queued` | `job_id:"placeholder-job-id"` | HC-218 |
| 정상 첫 조회 | `running` | 받은 `job_id`, `progress:25`, `phase:"placeholder-running"`, `sequence:11`, `current_tc:"007"`, `current_sequence:3` | HC-220·HC-221 |
| 정상 두 번째 조회 | `running` | 받은 `job_id`, `progress:100`, `phase:"reporting"`, `sequence:12`, `current_tc:"007"`, `current_sequence:3` | HC-100·HC-220·HC-221 |
| 정상 세 번째 이후 조회 | `passed` | 받은 `job_id`, `exit_code:0` | HC-220 |
| 취소 뒤 첫 조회 | `cancelling` | 받은 `job_id` | HC-098·HC-172·HC-222 |
| 취소 뒤 두 번째 이후 조회 | `cancelled` | 받은 `job_id`, `exit_code:0` | HC-172·HC-220 |
| `job-reconnect` 첫 조회 → 두 번째 이후 | `running` → `passed` | 첫 조회는 정상 첫 조회의 진행 값, terminal은 `exit_code:0` | HC-097·HC-168 |
| `job-reporting`의 모든 조회 | `running` | 정상 두 번째 조회와 같은 100·reporting 진행 값 | HC-100 |
| `job-cancel-passed` 취소 뒤 첫 조회 → 두 번째 이후 | `cancelling` → `passed` | terminal은 `exit_code:0` | HC-098·HC-172 |

`sequence`는 기록 순번이고 `current_sequence`가 슬롯 위치다. 숫자 11·12와
3, 문자열 `"007"`은 둘을 혼동하지 않도록 서로 다르게 고른 가짜 좌표다
(문서 04 §5 L80). phase의 `placeholder-running`도 실제 phase 목록이 아니다.
terminal 응답은 진행 키를 내지 않는다. `exit_code`의 0·17은 주입 값이며,
CLI bench 종료 코드의 뜻이나 PASS를 붙이지 않는다(HC-220, 가정 대장 14.4절).

취소의 정상 `data`는 `{}`이고 `ok:true`다(HC-222). 이 답은 취소 요청을
받았다는 뜻이다. terminal 후의 취소나 반복 취소도 같은 답을 내지만 상태 열을
되감지 않는다. 취소 인자의 `job_id` 내용은 취소 답이나 상태 열을 바꾸지 않는다.
결과 요약도 인자의 ID로 별도 job을 찾지 않는다. 현재 프로세스의 상태 열이
terminal일 때만 정상 요약을 낸다. terminal 전에는 위 오류 표의
`placeholder-job-not-terminal`을 낸다. 이 두 규칙은 대역 자신의 계약이다.

### 결과 요약의 고정 값

정상 `hilbench_result_summary`의 `data`는 다음과 같다(HC-223·HC-224).

```json
{
  "run": {"passed": true},
  "test_cases": ["placeholder-tc-first", "placeholder-tc-second"],
  "command_results": {"placeholder-command-result": "placeholder-only"},
  "reporting_complete": true,
  "warnings": [],
  "files": {
    "placeholder-result": {"exists": true},
    "placeholder-timing": {"exists": true}
  }
}
```

모든 값은 가짜이며 실제 판정·장비·파일을 나타내지 않는다. `files`의 키 이름도
자리표시다. 배열 원소는 원문 보존을 시험하는 문자열이며 실제 TC 결과 구조를
정하지 않는다. `command_results`는 TC 수와 별개인 불투명 값이다(문서 05
§5 L75, HC-120). `run.passed`는 terminal 종류와 무관한 고정 값이므로 이것만
보고 취소·빈 TC·누락 결과를 PASS로 만들면 안 된다(HC-112·HC-113).

`job-empty-tc`는 `test_cases:[]`, `job-report-incomplete`는
`reporting_complete:false`와 `files.placeholder-timing.exists:false`만 바꾼다.
`job-summary-empty`는 `data:{}`이며 없는 값을 기본 판정으로 채우지 않는 상황이다.
`job-summary-not-found`는 `ok:false`, code `not_found`다. envelope 오류의
message는 모두 `placeholder-job-error-message`다.
RESULT·TIMING·TRACE·BLF·BATCH_SUMMARY의 내용이나 파일 경로는 내지 않는다.
artifact/log 도구의 이름과 인자도 가정하지 않는다(HC-216, Q-55·Q-56).

### job 시나리오

기존 27개와 T048에서 더한 10개 접미사의 대상 이외 메시지는 정상과 같다. 같은 시나리오와 메시지
순서는 실행마다 같은 바이트를 낸다. 요청 ID와 조회의 job ID만 응답에 들어간다.
아래 기대는 계약을 받는 층이 해야 할 처리이며 이 대역 자체 시험이 그 층의
구현까지 확인했다는 뜻은 아니다. 해석기를 연결하는 끝에서 끝까지 시험은
`tests/run_contract.rs`(T048)다.

조회·검사·실행 계약 및 직접 job 시험은 `tests/support/bounded.rs`의 시험 전용
감독 아래에서 돈다. 시험 하나의 응답·사건·정리 전체 상한은 360초이며,
진행이나 출력으로 연장하지 않는다. CPU 둘을 공유하며 peer를 차례로 띄우는
시험의 누적 작업을 위한 상한이다. 직접 메시지·EOF 기다림은 한 번당 10초다.
작업자는 stdin 장벽 뒤 Windows Job에 속한 다음에만 대역을 띄운다.
정상 대역 종료는 stdin EOF와 종료 대기다. 작업자 실패나 무응답 때 감독이
자신의 Job만 회수한다(회수 상한 60초). 회수 실패에도 시험 이름, 기다린 작업,
두 상한과 경과 시간, 작업자 출력 꼬리를 남긴다. 성공 시에도 회수 경과 시간을
따로 기록한다. 제품의 Cooperative 정책은 바뀌지 않는다.
작업자의 stdout/stderr는 파일로 직접 가고, 감독은 회수 시도 뒤 마지막 64 KiB만
진단으로 읽는다. 출력량이나 사건 큐 소비 속도가 시험 결과를 바꾸지 않는다.
실제 시험 진입 기록이 없으면 exit 0이어도 실패한다(TS-11, T056).
폴더는 `target` 아래 배타적으로 새로 만들고 충돌 시 다음 이름을 고른다.
이전 폴더를 열거나 지우지 않으며 성공한 시험의 폴더는 지운다(TS-12).

| 파일 이름의 시나리오 접미사 | 대상·출력 | 근거 | 받는 층의 기대 |
|---|---|---|---|
| `job-start-tool-error-envelope` | 시작: `isError:true`, `ok:false`, code `placeholder-tool-refusal`, message `placeholder-job-error-message` | HC-219 | 해석기: `NotStarted`, 오류 원문 유지 |
| `job-start-tool-error-success` | 시작: `isError:true`, 정상 `ok:true` envelope | HC-219 | 해석기: 도구 실패 증거를 가진 `Unknown`, 시작됨으로 만들지 않음 |
| `job-get-exit` | 조회: 응답 없이 exit 17 | HC-097·HC-220 | 해석기: `Failed(Mcp(NoResponse))`, job terminal 증거 아님 |
| `job-cancel-rpc-error` | 취소: JSON-RPC `-32000`, message `placeholder-job-cancel-error` | HC-222 | 해석기: `Unknown(Mcp(Rejected))`, 재전송 없음 |
| `job-summary-exit` | terminal 뒤 요약: 응답 없이 exit 17 | HC-223 | 해석기: `Failed(Mcp(NoResponse))` |
| `job-cancel-rejected` | 취소: `ok:false`, code `unknown_job`, message `placeholder-job-error-message` | HC-222 | 해석기: `Rejected`, 오류 원문 유지 |
| `job-get-error` | 조회: `ok:false`, code `placeholder-query-error`, message `placeholder-job-error-message` | HC-220 | 해석기: `Envelope`, 찾지 못함과 구별 |
| `job-terminal-error` | 모든 조회: `status:"error"`, 받은 job ID, `exit_code:0`; 정상 요약 | HC-096·HC-220·HC-224 | 해석기: terminal, 요약의 `JobNotPassed(error)`와 `run.passed:true` 모두 유지 |
| `job-queued` | 모든 조회: `status:"queued"`, 받은 job ID, 진행·종료 코드 없음 | HC-096·HC-220 | 해석기: active, terminal 전 요약은 로컬 거절 |
| `job-summary-no-id` | 목록: 요약 도구의 `properties:{}`, 나머지는 정상 | HC-216·HC-223, T048 결정 8 | 준비: 요약 `ArgumentAbsent("job_id")`와 요약 근거 목록. 다른 네 기능 유지 |
| `job-busy` | 시작: `ok:false`, code `busy` | HC-103·HC-218, 문서 04 §5 L71 | 해석기: busy, 모델: 기존 job 종료·자동 재시작 없음 |
| `job-start-exit` | 시작: 답 없이 exit 17 | HC-099·HC-219 | 접점 10: 응답 없이 끝남, 해석기·모델: 결과 불명·새 실행 차단 |
| `job-start-silent` | 시작: 답 없이 EOF까지 입력을 받음 | HC-099·HC-219 | 접점 10: 응답 없음, 해석기·모델: 결과 불명·재전송 없음 |
| `job-start-no-id` | 시작: `ok:true`이나 `data.job_id` 없음 | HC-218·HC-219 | 해석기: 형태 오류, 모델: 결과 불명 |
| `job-start-duplicate-envelope` | 시작: text 안 envelope 최상위에 겹친 `ok` 키 | HC-215·HC-219·HC-196 ⑦ | 해석기: 형태 오류, 모델: 결과 불명 |
| `job-start-duplicate-result` | 시작: 도구 결과 객체에 겹친 `isError` 키 | HC-215·HC-219, 접점 10·FB-9 | 접점 10: 형태 오류, 모델: 결과 불명 |
| `job-start-rpc-error` | 시작: JSON-RPC `-32000`, message `placeholder-job-start-error` | HC-219 | 접점 10: JSON-RPC 오류, 모델: 결과 불명 |
| `job-start-tool-error-text` | 시작: envelope 없는 `isError:true` | HC-215·HC-219 | 해석기: 도구 실패, 모델: 결과 불명 |
| `job-reconnect` | 어느 job ID의 조회에도 `running` → `passed` 고정 순서 | HC-097·HC-168 | 해석기·모델: ID 보존과 재연결 후 조회. 이전 프로세스 상태 상속 아님 |
| `job-reporting` | 모든 조회: `progress:100`, `phase:"reporting"`, `status:"running"` | HC-100 | 해석기·모델: active 유지, 완료로 바꾸지 않음 |
| `job-no-location` | active 조회: `current_tc`는 있으나 `current_sequence` 없음 | HC-101·HC-221 | 해석기·모델: 슬롯 위치 없음, sequence를 위치로 대신하지 않음 |
| `job-cancel-passed` | 취소: `ok:true`; 뒤 조회는 `cancelling` → `passed` | HC-098·HC-172 | 해석기·모델: 취소 접수와 실제 terminal 구분 |
| `job-cancel-exit` | 취소: 답 없이 exit 17 | HC-222 | 접점 10: 응답 없이 끝남, 해석기·모델: 취소 결과 불명·재전송 없음 |
| `job-empty-tc` | terminal `passed`, 요약의 `test_cases:[]` | HC-113·HC-224 | 결과 해석기·모델: 실행된 TC 없음, PASS로 채우지 않음 |
| `job-report-incomplete` | 요약: `reporting_complete:false`, timing 자리표시 파일 `exists:false` | HC-121·HC-224 | 결과 해석기·모델: 보고 미완·파일 없음 |
| `job-summary-not-found` | 요약: `ok:false`, code `not_found` | HC-107·HC-223·HC-224 | 결과 해석기·모델: 결과 없음, PASS로 채우지 않음 |
| `job-summary-empty` | 요약: `ok:true`, `data:{}` | HC-223·HC-224 | 결과 해석기·모델: 각 값 제공 안 됨 |
| `job-unknown-status` | 조회: `status:"placeholder-status"` | HC-220·FB-2 | 해석기·모델: 모르는 상태 원문 보존, 완료 단정 없음 |
| `job-unknown-error` | 시작: `ok:false`, code `placeholder-error-code` | HC-107·HC-218 | 해석기·모델: 시작되지 않음, 모르는 code 원문 표시 |
| `job-unknown-job` | 조회: `ok:false`, code `unknown_job` | HC-107·HC-220 | 해석기·모델: job을 찾지 못함, 실패·끝남으로 바꾸지 않음 |
| `job-not-found` | 조회: `ok:false`, code `not_found` | HC-107·HC-220 | 해석기·모델: job을 찾지 못함, 실패·끝남으로 바꾸지 않음 |
| `job-access-denied` | 시작: `ok:false`, code `access_denied` | HC-107·HC-218 | 해석기·모델: 시작되지 않음, 접근 거부 원인 표시 |
| `job-id-mismatch` | 조회: `data.job_id:"placeholder-mismatched-job-id"` | HC-220 | 해석기: 보낸 ID와 다르면 형태 오류 |
| `job-exit-code` | terminal 조회: `status:"failed"`, `exit_code:17` | HC-111·HC-220 | 해석기·모델: 17 원문 표시, CLI bench 의미를 붙이지 않음 |
| `job-no-tools` | 목록: 검사 도구만 | HC-216 | 해석기·모델: 실행 기능 사용 불가, 다른 도구·CLI로 대체 없음 |
| `job-no-start` | 목록: 실행 시작 도구만 없음 | HC-216 | 해석기·모델: 시작 사용 불가, 조회·취소·요약은 별도 판별 |
| `job-extra-required` | 목록: 시작 도구 `properties`와 `required`에 `placeholder-required` 추가 | HC-216·HC-217 | 해석기·모델: 시작 사용 불가, 모르는 인자 생성 없음 |

두 겹친 키 시나리오는 같은 객체 안의 직접 멤버에 키를 두 번 적는다. JSON
값으로 다시 직렬화해서 중복을 지우지 않으며, 시험도 원문에서 해당 객체의
겹침을 확인한다. 모르는 상태·오류 code와 ID 어긋남의 값은 모두 대역의 주입
값이다. 실제 hilbench의 상태나 오류 목록을 제안하는 것이 아니다.

### 실행 응답의 출처

실행 상태와 응답 표는 [src/job.rs](src/job.rs), 목록 연결은
[src/mcp_responses.rs](src/mcp_responses.rs), 요청 분기는
[src/mcp.rs](src/mcp.rs)에 있다. 응답의 필드 묶음마다 아래 HC 행을 주석으로
적었다. 해석기나 RPC 클라이언트의 소스·타입·fixture를 사용하지 않았다.

| 필드·동작 | 근거 |
|---|---|
| 결과의 `content`, `type`, `text`, `isError`, envelope의 `schema_version`, `ok`, `data`, `error.code`·`message` | HC-215 → HC-207·HC-208·HC-196 |
| 실행 도구 이름, `inputSchema`의 `properties`·`required` | HC-216·HC-217, T037 결정 1 |
| 시작의 `job_id`·`status`, busy | HC-218, 문서 04 §5 L67·L71 |
| 시작 응답 유실·겹친 키·오류 주입 | HC-219·HC-196 ⑦ |
| 조회의 `job_id`·`status`·`exit_code` | HC-220, 문서 04 §5 L75, 문서 05 §5 L68 |
| `progress`, `phase`, `sequence`, `current_tc`, `current_sequence` | HC-221·HC-100·HC-101, 문서 04 §5 L79~L80 |
| 취소의 `ok:true`·불투명 `data`와 취소 뒤 조회 | HC-222·HC-172, 문서 04 §5 L77 |
| 요약의 `run.passed`, `test_cases`, `command_results`, `reporting_complete`, `warnings`, `files.*.exists` | HC-223·HC-224, 문서 05 §4 L63~L64·§5 L69·L75~L76 |
| 고정 상태 열·두 번째 시작 busy·terminal 전 요약 오류 | T037 결정 2와 대역 자신의 계약 |

예를 들어 HC-220의 `exit_code` 이름이 바뀌면 `src/job.rs`의 terminal 응답 키,
[tests/job.rs](tests/job.rs)의 독립 기대 키, 이 README의 상태 표·시나리오 표를
같이 검토한다. 이 수정과 시험의 통과는 실제 hilbench에서 확인했다는 뜻이 아니다.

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

[tests/job.rs](tests/job.rs)는 해석기 없이 실제 실행 파일과 argv로 실행 도구의
목록·인자 오류·상태 열·취소·요약·27개 주입 시나리오를 확인한다. stdout 원문
바이트를 읽으며 겹친 키는 같은 객체의 직접 멤버인지 검사한다. 대역의 줄을
기다리는 자리에는 시험 쪽 시간 상한을 두고, 실패해도 시험이 띄운 자식 프로세스를
정리한다. 대역 자체는 시간 상한이나 sleep을 쓰지 않는다. 재연결은 A에서 시작해
받은 ID를 A 종료 뒤 B에 보내서 확인한다. B가 A의 상태를 이어받는다고 보지
않는다. 프로세스 수와 gate의 패키지 전체 시험 시간은 T037 보고서에 적는다.

`src/mcp.rs`의 메모리 스트림 시험은 정상과 27개 job 시나리오를 각각 새 세션으로
두 번 재생해 출력 바이트·종료 코드의 동일성을 확인한다. 두 번째에는 시작의
불투명 문자열 값과 선택 인자 유무를 바꾸며, 응답이 달라지지 않는지도 확인한다.
이 시험은 자식 프로세스를 더 띄우지 않는다.

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이
아니다(연동 미검증, TS-10).

## P11 `classified` 시나리오 (T078)

`hbs_hilbench_double-classified.exe`로 복사하면 capabilities의 features에
`"command_classification":{"schema":1}`을 더하고 대역 표시는 `classified`다(HC-226).
catalog는 [fixtures/classified.json](fixtures/classified.json)의 가짜 명령 집합이다.
응답은 HC-198·199·226~230에서 직접 옮긴 JSON이며 클라이언트 코드·타입·fixture를
사용하지 않는다. KB status/search/get 및 MCP 동작은 정상 시나리오와 같다.
이것은 제안 계약을 포함한 대역 상대 시험이며 실제 hilbench 연동은 **미검증**이다.

분류·대기 성격·역할·증거는 아래 가짜 명령에만 공급한다. `FakeUnclassified`에는
네 키가 모두 없다. 수기 [견본 CSV](fixtures/classified.csv)는 문서 03 §1의 네 규칙,
§3의 직접 대기 둘과 조건 대기, §2·§4의 증거 셋을 따라가는 자료다. CSV의 각 데이터
행 앞 주석에 절·줄을 적었다. 아래 행 번호는 CSV 파일의 물리적 줄이다.

표의 `미제공`은 키 없음 또는 `undetermined`, `[]`는 제공한 빈 역할 목록이다.
제공 값은 모두 미검증이며 HC-226과 각 키의 HC-227~230 근거를 가진다. 빈 역할 목록의
`complete:true`와 시작/종료 역할의 `complete:false`는 타입만 확인한다. 현재 접점 5와
계획 계산에 완전함을 옮기지 않는다. 자원·context의 구체적 연결은 여전히 미확정이다.

| CSV 줄 / TC·Sequence | 가짜 명령 | 분류 | 대기 성격 | 역할 | 증거 종류 | 따라가는 문서 03의 예 |
|---|---|---|---|---|---|---|
| 3 / 1·1 | FakePulse | Action | 미제공 | [] | 미제공 | §1 L14·L19~L20: 100ms Action |
| 5 / 1·1 | FakePulse | Action | 미제공 | [] | 미제공 | §1 L9·L14·L20: 두 번째 300ms Action |
| 7 / 1·1 | FakeReceive | Expect | 미제공 | [] | 수신 구간 | §1 L19~L20, §2 L36, §4 L55~L56: Expect 1000이어도 공유 300ms |
| 9 / 1·1 | FakeCapture | Expect | 미제공 | [] | 상태 확보 | §1 L19, §2 L36, §4 L57~L58: 창 끝 부근 지점 |
| 11 / 1·1 | FakeStored | Expect | 미제공 | [] | 저장 결과 | §1 L19, §2 L36, §4 L59: 저장 데이터 연결 |
| 13 / 1·2 | FakeReceive | Expect | 미제공 | [] | 수신 구간 | §1 L15: Expect-only 100/300 중 300ms |
| 15 / 1·2 | FakeCapture | Expect | 미제공 | [] | 상태 확보 | §1 L15, §4 L57: Expect-only 100/300 중 300ms |
| 17 / 1·3 | FakePulse | Action | 미제공 | [] | 미제공 | §1 L16: cycle 0 Action+Expect 최소 5ms |
| 19 / 1·3 | FakeReceive | Expect | 미제공 | [] | 수신 구간 | §1 L16·L19: Expect 1000이 cycle을 늘리지 않음 |
| 21 / 1·4 | FakePulse | Action | 미제공 | [] | 미제공 | §1 L17: cycle 0 Action-only 추가 공유 대기 없음 |
| 23 / 1·5 | FakeDirect | Wait | Direct | [] | 미제공 | §3 L42~L45: waitTime 50 / WindowTime 100 |
| 25 / 1·6 | FakeDirect | Wait | Direct | [] | 미제공 | §3 L46~L47: waitTime 100 / WindowTime 0 |
| 27 / 1·7 | FakeDirect | Wait | Direct | [] | 미제공 | §3 L43: waitTime 없이 WindowTime 25 |
| 29 / 1·8 | FakeConditional | Action | Conditional, 키 `timeout` | [] | 미제공 | §3 L49~L51: 가짜 상한 200 / cycle 75, 실제 충족 시점 미확인 |
| 31 / 2·1 | FakeStart | Action | 미제공 | ResourceStart, ContextDefinition | 미제공 | §2 L32·L37~L38, §5 L67~L68: 역할 후보 |
| 33 / 3·1 | FakeStop | Action | 미제공 | ResourceStop, ContextReference | 미제공 | §2 L37~L38, §5 L67~L68: TC 경계 뒤 역할 후보 |
| 35 / 4·1 | FakeUnclassified | 미제공 | 미제공 | 미제공 | 미제공 | §3 L51: 이름 추론 없이 미확정 유지 |

`FakeConditional`의 Action 분류와 상한 200·cycle 75는 이 가짜 명령에만 정한 예시다.
실제 조건 대기 명령의 분류·단위·cycle 기여를 정한 것이 아니다. 계획 수치는 문서의
규칙을 옮긴 사용자 점검 기대값이며 이 패키지에서는 `hbs_plan`을 사용하거나 시험하지
않는다. `tests/contract.rs`의 `classified_snapshot_supplies_only_fake_p11_semantics_and_other_queries_stay_normal`은
실제 대역 조회와 클라이언트 스냅샷의 아홉 명령·네 필드·미검증 근거, 견본의 명령 대응,
KB 조회의 정상 유지를 단정한다. 정상 시나리오에서는 네 필드가 모두 미제공이다.

사용자 점검은 **K와 조립 2차가 병합된 뒤** 한다. 빌드된 대역을 자기 `target/` 아래
`hbs_hilbench_double-classified.exe`로 복사하고 설정 1에 그 사본의 절대 경로를 넣는다.
견본 CSV를 열어 명령 지식이 대역·연동 미검증으로 표시되는지 확인하고, 슬롯 화면에서
위 공유 창·직접 대기·조건 상한의 구분을, 다이어그램에서 증거 셋의 모양을 확인한다.
FakeUnclassified와 구체적 자원 연결은 미확정으로 남아야 한다. 실제 실행이나 HW 결과와
같다고 해석하지 않는다(HC-151~HC-153, 문서 03 §5 L70~L73).

## P1 디버그 제안 시나리오 (T087)

이 구성은 **제안 포함·연동 미검증**이다. `src/debug.rs`가 HC-231~235와 P1에서
직접 작성한 응답을 만든다. 클라이언트 코드·타입·fixture를 사용하지 않는다.
capabilities에는 `debug_control`의 schema 1, pause_points `["slot_start"]`,
modes `["mock"]`, max_pause_ms 600000을 알린다. MCP 목록에는 기존 도구와
시작의 debug property, 제어 넷과 이벤트 도구를 더한다. 정식 시작에는 debug가
없고 기존 job 응답을 사용한다. 일반 `normal`에는 디버그 capability가 없다.

가짜 슬롯은 **(1,1), (1,2), (2,1), (2,2), (3,1)**이다. 문서 03 §1의 TC# →
Sequence 오름차순이며 script 파일을 열어 확인한 목록이 아니다. 각 슬롯의 명령은
FakeDebugCommand 하나이고 source_line은 `{"placeholder-row":"opaque"}`다.
breakpoint verified는 이 고정 목록에 쌍이 있는지만 뜻한다.

| 시나리오 접미사 | 동작·주입 |
|---|---|
| `job-debug` | 정상 제안 계약 상태 기계 |
| `job-debug-stale` | 제어를 받으면 stale_pause, 상태는 유지 |
| `job-debug-not-paused` | 제어를 받으면 not_paused, 상태는 유지 |
| `job-debug-not-enabled` | 제어를 받으면 debug_not_enabled, 상태는 유지 |
| `job-debug-silent` | continue/step을 적용하되 응답을 내지 않음. get은 사용 가능하며 EOF에서 종료 |
| `job-debug-limit` | 첫 get에서 error terminal, debug.paused_ms 600001, data의 placeholder-terminal-reason은 placeholder-pause-limit |
| `job-debug-event-gap` | 이벤트 페이지 첫 원소 seq를 after_seq+2로 바꿔 간격 오류 주입 |
| `job-debug-missing-tool` | capability는 있지만 목록에 step 도구 없음 |
| `job-debug-recovery` | 별도 프로세스의 고정 복구 자료: TC1·Seq2 앞 step 정지, pause_seq 2, 제어 수신 수 1. 이전 프로세스의 상태를 저장·상속하는 구현이 아님 |

상태 기계의 차례는 다음과 같다. 모두 **대역 자신의 결정적 동작**이며 실제
hilbench의 스케줄링·시간·안전 종료 규칙이라는 뜻이 아니다.

1. debug 시작의 pause_on_entry=true이면 첫 슬롯 앞 entry 정지, pause_seq=1.
   false이면 정지 횟수 0으로 실행하며 첫 슬롯 breakpoint가 있으면 정지한다.
2. continue/step은 받은 순번을 확인한 뒤 resumed를 기록하고 running 응답을 낸다.
   step(slot/tc)은 pending_stop에 해당 단위를 넣는다. 옛 순번은 stale_pause,
   정지가 아니면 not_paused다. 정식 job 제어는 debug_not_enabled다.
3. 실행 중 get 하나가 가짜 슬롯 하나를 진행한다. slot_started, command_started,
   command_finished, slot_finished를 이 순서로 기록하고 다음 경계의 step 예약,
   pause 예약 또는 breakpoint를 검사한다. 정지하면 paused 이벤트와 pause_seq를
   하나 늘린다. 마지막 슬롯 뒤에는 passed terminal이고 정지 관련 선택 키를 뺀다.
4. pause는 다음 경계의 slot 예약이다. breakpoint 교체는 목록 전체를 바꾸며
   verified를 즉시 응답한다. get 전이면 현재 슬롯은 아직 진행되지 않는다.
5. 취소는 기존 cancel_job으로 받고 다음 조회에서 cancelled를 보인다. resumed는
   만들지 않는다. 정지 한도 시나리오의 error와 자리표시 사유는 P1의 미정 사항을
   표준화한 것이 아니다.

paused_ms는 정지마다 고정 4200이고 한도는 600000이다. 시계를 읽지 않는다.
이벤트 t_ms는 순번×10인 가짜 값이다. after_seq·선택 limit로 고정 기록을 나누고
last_seq는 이번 페이지 끝(비었으면 after_seq), more는 남은 기록 유무다. wait_ms는
검사하지만 대기하지 않는다. 같은 기록 상태·after_seq·limit에서는 동일한 바이트다.
이벤트 요청은 실행 상태를 진행시키지 않는다. source_line을 실제 행에 연결하지 않는다.

data의 `placeholder-control-count`는 대역만의 수신 기록이다. 거절된 제어도 센다.
`tests/debug_contract.rs`는 정상 제어 순서, TC step, 취소, 일반 실행 유지, 모든 주입,
이벤트 이어 읽기와 같은 페이지 재조회를 실제 실행 파일로 확인한다. silent에서는
step 한 번 뒤 조회의 수신 수 1과 pause_seq 2를 단정하고, stdin EOF 뒤 그 대기 결과가
Unknown임을 확인한다. 그 뒤 별도 recovery 프로세스에는 시작·제어 없이 get만 보낸다.
이는 재연결 읽기 계약의 fixture 시험이며 실제 worker 지속의 증명이 아니다.
## P4 원본 행 식별자 시나리오 (T094)

HC-181·236~240/P4 초안에 따라 손으로 작성한 **제안 포함·연동 미검증** 응답이다.
`src/locator.rs`는 클라이언트 타입이나 파서를 사용하지 않는다. 아래 새 시나리오만
키를 추가하며 기존 시나리오의 capability와 응답 바이트는 그대로다.
모든 새 시나리오는 P1 도구도 알리며 정식 시작은 기존 job 상태 열을 사용한다.

| 시나리오 | source_locator의 attached 또는 주입 |
|---|---|
| inspect-locator | inspect, results |
| job-locator | progress, results |
| job-debug-locator | events, results |
| locator-all | inspect, progress, events, results |
| locator-not-object | capability false |
| locator-missing | attached 누락 |
| locator-duplicate | schema 키 두 번 |
| locator-type | attached false |
| locator-schema | schema 2 |
| locator-partial | inspect, placeholder-future만 알림. 다른 곳에는 source_line 객체·script_sha256 객체를 넣어 읽지 않는지 시험 |
| locator-line-zero / locator-line-negative / locator-line-string | 네 곳 알림. 줄 번호에 각각 0, -1, 문자열 "5" 주입 |
| locator-hash-uppercase / locator-hash-short | 네 곳 알림. 해시에 대문자 A 64글자 또는 소문자 a 63글자 주입 |

정상 schema는 정수 1이다. 붙인 곳이 일부인 경우에도 이 대역은 다른 곳에 같은
이름의 키를 보낼 수 있다. capability로 알리지 않은 곳은 해석하지 않아야 한다.

| 고정 가짜 값 | 의미와 위치 |
|---|---|
| 소문자 a 64글자 | 정상 script_sha256. **어떤 실제 바이트의 해시도 아닌 자리표시 값** |
| 5 | inspect 위치 오류의 source_line. 기존 line 7과 의도적으로 다름. 문자열 오류는 미제공 |
| 11, 12 | 정식 job의 첫째·둘째 running 조회. terminal에는 source_line 미제공 |
| 21, 22, 31, 32, 41 | P1 가짜 슬롯 (1,1), (1,2), (2,1), (2,2), (3,1)의 명령 이벤트 줄 번호. command_started/finished에만 붙임 |
| 같은 다섯 번호 | 디버그 get에서 아직 끝나지 않은 현재 가짜 슬롯의 줄 번호. terminal에는 미제공 |

스크립트 파일을 열지 않고, hash를 계산하지 않고, 물리 행과의 일치를 확인하지
않는다. 검사 data, 진행 data, 이벤트 조회 data, 정식 job SUMMARY data에 가짜
해시를 붙인다. 기존 P1의 디버그 job SUMMARY 미지원은 그대로다. RESULT를 주는
도구는 추가하지 않는다(HC-216). 열 번째 CSV 열은 클라이언트
`fixtures/result-locator.csv`와 `tests/source_locator.rs`에서 바이트로만 시험한다.

`tests/locator_contract.rs`는 실제 대역 실행 파일로 네 곳의 값, capability 이유,
모든 주입 갈래, 부분 지원에서 원문 보존을 확인한다. 실제 hilbench·HW 확인이 아니다.
