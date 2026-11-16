# hbs_hilbench_double

가정 계약의 실행 가능한 명세인 개발 전용 콘솔 실행 파일이다. 실제 hilbench가
아니며 모든 응답은 **연동 미검증**이다. 대역 시험의 통과는 실제 hilbench 연동
완료가 아니다(TS-10). 제품 패키지는 이 패키지에 의존하지 않는다.

일반·build 의존, 라이브러리, example, build script가 없다. dev 의존은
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
`HILBENCH_BUSY_POLICY`도 읽지 않는다. stdin을 읽거나 기다리지 않고, 파일 쓰기,
네트워크, 자식 프로세스, sleep, 창 생성 없이 응답 후 종료한다.

받는 argv는 문서 04 §1 L10~L14(HC-004)의 순서 그대로다.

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

MCP(`mcp serve` 포함), `bench`, `config setup/probe`, `inspect`, 실행 시작·취소,
`--mock` 옵션, 빠진 `--json`, 인자 순서 변경, 추가 인자, 시나리오 선택 인자는
지원하지 않는다. 이 요청들과 모르는 실행 파일 이름에는 stdout을 비운 채 받은
이름 또는 argv 원문을 debug 표기로 stderr에 적고 exit 64로 끝난다. 문자열 안의
제어 문자·따옴표 등은 escape되어 인자 경계를 구분할 수 있다. 불투명 값 자리의
`--mock` 같은 문자열은 옵션이 아니므로 그대로 받는다.

이 오류 형식과 exit 64/74는 대역 자신의 계약이다. hilbench의 오류 형식이나
코드 의미를 주장하지 않는다. stderr 쓰기 자체가 실패하면 exit 74다.
정상처럼 보이는 응답으로 요청 오류를 숨기지 않는다.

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

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이
아니다(연동 미검증, TS-10).
