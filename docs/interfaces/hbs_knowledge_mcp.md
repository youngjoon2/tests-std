# 지식 통로 접점 제안 — hbs_knowledge_mcp

- 상태: T043 r1 제안. 등록부 번호·확정은 매니저의 일이다.
- 범위: Studio가 공급한 `Catalog`의 스냅샷 형식과 조회 전용 stdio MCP 서버.
- 도구 이름·인자·결과·스냅샷 형식은 Studio의 계약이다. hilbench wire 계약이 아니다.
- 근거: 요구 AI-3·AI-5, `interfaces.md` 4.5·4.9·4.10, M5 결정 1.1·1.2.

## 1. 호출자에게 주는 Rust 표면과 실행

| 표면 | 계약 |
|---|---|
| `Snapshot { catalog: Catalog, surrogate: Surrogate }` | 해석을 마친 카탈로그와 명시적으로 전달한 대역 표시. 두 값을 수정·추론하지 않는다 |
| `Surrogate::Declared { scenario: String } / NotDeclared` | 접점 7 §6의 구분을 독립 타입으로 전달한다. `hbs_hilbench`에는 의존하지 않는다. 호출자가 같은 대상의 표시를 옮겨야 한다 |
| `FORMAT_VERSION: u64 = 1` | Studio 스냅샷 형식 판 |
| `encode_snapshot(&Snapshot) -> Result<Vec<u8>, SnapshotError>` | 파일을 쓰지 않고 UTF-8 JSON 바이트를 만든다. compact JSON, 마지막 LF 없음. 객체 키 순서는 아래 형식/fixture 순서로 고정 |
| `decode_snapshot(&[u8]) -> Result<Snapshot, SnapshotError>` | 모든 항목과 근거를 복원한다. 잘못된 스냅샷을 빈 Catalog로 대신하지 않는다 |
| `load_snapshot(&Path) -> Result<Snapshot, SnapshotError>` | 지정된 일반 파일 하나를 한 번 읽는다. 크기 확인 후에도 최대 한도+1 바이트만 읽어 증가한 파일을 검출한다 |
| `server_args(&Path) -> Result<Vec<OsString>, LaunchArgsError>` | 절대 스냅샷 경로를 argv 두 개로 만든다. 실행 파일 경로 검색·실행·파일 확인을 하지 않는다 |
| `parse_server_args(impl IntoIterator<Item=OsString>)` | argv[0]을 제외한 인자를 받고 `Result<PathBuf, LaunchArgsError>`를 반환한다 |
| `serve(Result<Snapshot, SnapshotError>, impl BufRead, impl Write, impl Write) -> io::Result<()>` | 이미 읽은 불변 스냅샷 또는 그 실패로 stdin→stdout 서비스를 실행한다. 마지막 writer는 stderr 진단용이다. 시험에서는 메모리 스트림을 넣을 수 있다 |

실행 형식은 **`hbs_knowledge_mcp.exe --snapshot <절대 경로>`** 하나다. 이름과 경로는 예시이고 실행 파일의 실제 위치는 조립자가 정한다. 옵션 순서 변경, 누락, 추가, 상대 경로는 stderr에 원인을 쓰고 exit 2다. 한글·공백을 포함한 경로는 하나의 native argv로 전달한다. 셸 인용 문자열을 만들지 않는다. 환경 변수·설정·PATH 검색·대체 위치는 없다.

정상 stdin EOF는 exit 0이다. stdin 읽기/stdout 쓰기/stderr 진단 실패는 stderr에 원인을 쓰고 exit 1이다. 스냅샷 문제는 아래처럼 초기화 오류로 전달하며 EOF까지 서버가 살아 있고 exit 0이다. 이 종료 코드는 지식이 유효하다는 뜻이 아니다.

호출자는 스냅샷을 작업공간 밖의 대화별 위치에 쓰고 절대 경로를 전달한다. 생성 시점·위치·정리와 ACP `session/new.mcpServers` 구성은 이 접점 밖이다. `encode_snapshot`은 파일 쓰기를 하지 않으며 서버도 어떤 파일도 쓰지 않는다.

## 2. 스냅샷 v1

최상위 필드는 다음 순서다. JSON 객체 필드 순서는 읽을 때 무관하지만, 모든 필드는 필수이고 추가 필드는 거절한다. 목록의 순서·중복과 모든 문자열의 철자·빈 값·공백·CRLF·Unicode는 보존한다. KB 본문은 복원 후 UTF-8 바이트가 입력 본문과 같다. JSON의 escape 표기 자체를 보존하는 형식은 아니다.

```json
{"format_version":1,"surrogate":{"status":"not_declared"},"versions":{"runner":{"status":"not_provided"},"catalog":{"status":"not_provided"},"kb":{"status":"not_provided"}},"commands":[]}
```

### 2.1 값·근거·대역

| 값 | JSON |
|---|---|
| 제공 안 됨 | `{"status":"not_provided"}`. value/evidence 필드를 넣지 않는다 |
| 알려짐 | `{"status":"known","value":T,"evidence":{"status":"confirmed"}}` |
| 미검증 | `{"status":"unverified","value":T,"evidence":{"status":"unverified","contracts":["HC-004","HC-0004","HC-004"]}}` |
| 대역 선언 없음 | `{"status":"not_declared"}`. 실제 설치본이라는 뜻이 아니다 |
| 대역 선언 | `{"status":"declared","scenario":"fake-knowledge"}`. scenario 원문 그대로 |

`Knowledge<T>`의 상태와 근거가 어긋나면 Shape다. 미검증의 HC ID는 한 개 이상이고 `ContractId`의 문법(`HC-` + ASCII 숫자 3개 이상)을 따른다. 실제 대장 행의 존재를 검사하지 않으며 순서·중복·선행 0을 바꾸지 않는다. 미제공을 빈 문자열·빈 배열로 바꾸지 않고 `Other`를 알려진 variant로 승격하지 않는다.

### 2.2 Catalog의 구조

`versions`는 `runner`, `catalog`, `kb` 각각 `Knowledge<String>`이다. 상호 일치나 호환성을 판정하지 않는다. `commands`는 다음 필드 순서의 객체 목록이다.

| 필드 | 형식 |
|---|---|
| `name`, `name_evidence` | 문자열, §2.1의 Evidence 객체. 이름은 Command에서 항상 제공된 값이다 |
| `aliases`, `allowed_params` | `Knowledge<string[]>` |
| `lifecycle` | `role`, `family`, `context_param` 각각 `Knowledge<String>` |
| `effect` | `Knowledge<String>` |
| `kind` | `Knowledge<CommandKind>` |
| `roles` | `Knowledge<CommandRole[]>` |
| `evidence_kind` | `Knowledge<EvidenceKind>` |
| `wait_behavior` | `Knowledge<WaitBehavior>` |
| `kb_cards` | `Knowledge<KbCard[]>` |

variant는 `{"type":"Action"}`처럼 내부 Rust 이름을 태그로 쓴다. `CommandKind`는 `Action/Expect/Wait`, `CommandRole`은 `ResourceStart/ResourceStop/ContextDefinition/ContextReference`, `EvidenceKind`는 `ReceptionWindow/StateCapture/StoredResult`다. 각 타입의 `Other(String)`은 `{"type":"Other","value":"원문"}`이다. `Other("Action")`과 `Action`은 별개다.

WaitBehavior는 `{"type":"Direct"}`, `{"type":"Conditional","timeout_param":"원문 키"}`, `{"type":"Other","value":"원문"}`다. 모르는 v1 태그는 형식 오류다. 공급자가 모르는 의미를 전달할 때는 Catalog의 `Other`를 사용한다. 이 서버는 공급 원문을 임의로 새 variant로 해석하지 않는다.

KB 카드는 `id: Knowledge<String>`, `body: String`, `sources: Knowledge<string[]>`, `coverage: Knowledge<"Complete"|"Partial">` 순서다. 카드 목록의 Evidence가 본문에도 적용되고 카드의 id/sources/coverage는 별도의 상태와 근거를 가진다. 완독 정보 미제공을 Complete로 바꾸지 않는다. 출처 문자열은 경로 열기 요청이 아니다.

### 2.3 문제와 한도

`SnapshotError`는 `kind`, 원인 `detail`, 처음 최대 256바이트 `excerpt`를 갖는다. 타입으로 분기하며 메시지 비교를 요구하지 않는다. UTF-8이 아닌 발췌도 byte 배열로 보존한다. 파일 열기/metadata 실패와 크기 사전 거절에는 아직 읽은 바이트가 없어 excerpt가 빈 배열이다.

| Rust kind / wire kind | 원인 |
|---|---|
| `Missing / missing` | 파일 또는 경로 없음 |
| `ReadFailed / read_failed` | 잠금, 접근 거절, 일반 파일이 아님, 읽기/metadata 오류. OS 원인을 detail에 표시 |
| `TooLarge / too_large` | 65,536바이트 초과. 읽기와 쓰기 모두 거절 |
| `InvalidUtf8 / invalid_utf8` | UTF-8 아님 |
| `UnsupportedVersion / unsupported_version` | 정수 format_version이 1 이외 |
| `Shape / shape` | JSON/필수 필드/타입/태그/상태·근거 불일치/HC 문법/중복 키/추가 필드 오류 |

한도 판정→UTF-8→JSON/중복 키→형식 판→각 필드 순서로 검사한다. 판을 읽을 수 없는 입력은 Shape다. 중복 키는 escape를 푼 이름으로 모든 객체에서 검사하며 **접점 10의 `object_fields`**를 쓴다. Value를 먼저 파싱해 serde_json의 기본 깊이 제한을 적용하고 그 뒤 RawValue의 객체를 순회한다. 별도 중복 키 스캐너는 없다.

64 KiB는 대화 한 건의 스냅샷 메모리와 MCP text의 이중 JSON 인코딩 크기를 제한하기 위한 Studio 정책이다. hilbench 데이터 크기를 관측한 값이 아니다. 큰 지식을 조용히 줄이지 않고 호출자가 사용 불가 원인을 표시하도록 실패한다.

## 3. MCP 수명과 오류

규격 근거: [lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle), [stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports), [tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools), [ping](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/ping). 접점 10이 사용하는 초기화 계열의 세 개정만 지원한다. 실제 에이전트가 선택하는 개정은 **연동 미검증**이다.

### 3.1 초기화와 전송

지원 요청 판 `2025-11-25`, `2025-06-18`, `2024-11-05`에는 같은 판을 답한다. 나머지 문자열에는 지원 최신 판 `2025-11-25`를 제안한다(lifecycle의 Version Negotiation). 동의할 수 없는 클라이언트는 연결을 닫아야 한다. 신계열의 discovery나 batch를 지원한다는 뜻이 아니다.

`initialize`의 protocolVersion 문자열, capabilities 객체, clientInfo.name/version 문자열이 필수다. 성공 응답은 protocolVersion, `capabilities:{"tools":{}}`, `serverInfo:{"name":"hbs_knowledge_mcp","version":"0.1.0"}`, 상태 해석을 설명하는 instructions를 준다. 서버가 받는 `notifications/initialized`까지 완료한 뒤에만 도구를 쓸 수 있다. 초기화 요청은 한 번뿐이며 실패 후 재시도하지 않는다. 메시지 envelope 자체가 깨져 initialize인지 정할 수 없는 경우에는 초기화 시도로 간주하지 않는다.

스냅샷 실패는 **initialize의 -32020 오류**다. `error.data.detail`에 §2.3의 kind/detail/excerpt를 넣어 원인을 전달하고 Ready가 되지 않는다. 아직 대역 표시를 신뢰할 수 없어 `surrogate:{"status":"unavailable"}`로 표시한다. `NotDeclared`로 대체하지 않는다. 이후 ping과 EOF는 처리한다. 도구마다 같은 실패를 되풀이하는 대신 초기화에서 기능 전체를 사용 불가로 만드는 결정이다.

stdio는 UTF-8/LF 한 줄 한 메시지이며 CRLF도 받는다. stdout에는 JSON-RPC 응답과 LF만 쓰고 flush한다. 진단은 stderr다. 유효한 알림·응답에는 응답을 보내지 않는다. 예상 밖 알림/응답은 stderr에 진단한다. `ping`은 초기화 전후 모두 빈 result `{}`로 답한다. 서버에서 ping, 타임아웃, 재시도, 재연결, 강제 종료를 만들지 않는다.

### 3.2 JSON-RPC 오류

오류는 `{"jsonrpc":"2.0","id":ID,"error":{"code":N,"message":"...","data":{"surrogate":표시,"detail":상세 또는 null}}}`다. 식별 불가 ID는 null이다. 문자열 ID와 정수 토큰을 그대로 돌려준다(큰 정수도 반올림하지 않음). MCP에서 허용하지 않는 null·소수 ID는 거절한다.

| 코드 | 구분 |
|---|---|
| -32700 | JSON 또는 UTF-8 파싱 실패. 원문 byte excerpt 포함 |
| -32600 | JSON-RPC 구조/ID/batch 오류, EOF 앞 LF 누락 |
| -32601 | 모르는 메서드 |
| -32602 | 잘못된 초기화/도구 인자·모양, 지원하지 않는 cursor 등 |
| -32010 | 초기화 미완료 또는 두 번째 초기화 |
| -32011 | 겹친 객체 키. Message 파서 또는 `object_fields`로 검사. envelope는 원문 512바이트, params는 원문 256바이트까지 excerpt로 보임 |
| -32012 | 모르는 도구 이름 |
| -32013 | stdin 줄 한도 초과 |
| -32014 | 응답 프레임 한도 초과. 데이터 일부를 성공처럼 내지 않는다 |
| -32020 | 스냅샷 사용 불가 |

초기화 실패가 그 세션의 Ready 진입을 막는 것 외에는 오류 뒤 다음 줄을 계속 처리한다. LF 없는 마지막 조각에는 -32600을 답하고 EOF로 정상 종료한다. 한도를 넘은 줄은 한도+CR 한 바이트까지만 보관하고 LF/EOF까지 비운 후 -32013 하나를 답한다. 알림은 인자가 잘못되어도 JSON-RPC 응답을 만들지 않고 stderr로 진단한다. envelope 중복처럼 유효한 알림인지 판단할 수 없는 입력은 id:null 오류다.

메시지 envelope는 `hbs_rpc::Message`로 읽는다. params는 이 서버가 소비하는 JSON 모델이므로 그 안의 모든 객체의 중복 키를 확인한다. 초기화에는 확장 필드를 허용하지만 알려진 필드의 타입은 검사한다. 도구/list/ping의 params는 명시된 필드와 객체 `_meta`만 허용한다. 도구의 arguments는 §4 schema와 정확히 같아야 한다.

한도는 설정이 아닌 코드 상수다. `MAX_REQUEST_BYTES=65,536`은 검색 문자열/이름/인덱스 요청에 필요한 것보다 넉넉하면서 응답에 돌려줄 ID 크기를 제한한다. 응답은 접점 10의 `MAX_LINE_BYTES=262,144`를 넘지 않는다. JSON 깊이는 serde_json 기본 제한을 따른다. 세 한도 모두 외부 입력을 무한히 쌓지 않기 위한 Studio 결정이다.

## 4. 에이전트 조회 도구 계약

`tools/list`는 아래 세 도구를 표 순서로 한 페이지에 반환한다. nextCursor, 목록 변경 알림, 실행·검사·파일 쓰기 도구는 없다. 목록의 `_meta.surrogate`에도 표시를 싣는다. 이름에 `hilbench_` 접두사를 쓰지 않는다.

| 이름 | arguments | 결과 payload |
|---|---|---|
| `studio_knowledge_search` | `{"query":string}` | `status:"ok"`, `matches:[{index,name,name_evidence}]`, `total`, `truncated`, `matching_evidence` |
| `studio_knowledge_command` | `{"name":string}` 또는 `{"index":nonnegative integer}` 정확히 하나 | 성공: `status:"ok"`, `index`, `command`(§2.2 전체). 이름 조회에는 matching_evidence도 붙음 |
| `studio_knowledge_versions` | `{}` 또는 arguments 생략 | `status:"ok"`, `versions`(§2의 독립된 세 Knowledge 값) |

모든 정상/도메인 실패 payload는 `surrogate`로 시작한다. MCP 결과는 `content:[{"type":"text","text":"payload JSON"}],isError:boolean`이다. 세 개정에서 공통인 text content만 사용하며 structuredContent/outputSchema는 내지 않는다. 프로토콜 오류에도 `error.data.surrogate`를 붙인다. 스냅샷 불능의 unavailable을 제외하면 §2.1의 두 대역 구분을 그대로 보존한다.

검색은 접점 5의 `Catalog::search`를 직접 호출한다. ASCII 대소문자만 무시하는 이름·alias 부분 검색이며 원래 명령 순서다. 빈 query는 0건이다. 중복 alias는 그대로 저장하되 하나의 command를 여러 번 반환하지 않는다. 실제 매칭 근거 `HC-188`은 입력 이름의 검증 근거와 별도로 `matching_evidence`에 남긴다.

`MAX_SEARCH_RESULTS=32`: 검색과 모호한 이름 후보의 첫 32건만 내고 `total`은 전체 개수, `truncated`는 초과 여부다. 한 답에서 검토할 목록과 출력량을 제한하기 위한 Studio 값이며 실제 카탈로그 크기의 가정이 아니다. 반환된 index는 해당 스냅샷의 0 기반 위치다. 명령 이름을 유일 ID로 만들지 않는다. 생략된 위치도 index로 상세를 조회할 수 있다.

이름 상세는 `Catalog::lookup`을 직접 사용한다. 유일하면 전체 command, 없으면 `status:"not_found"`, 겹치면 `status:"ambiguous",candidates,total,truncated`를 반환한다. 뒤 둘은 `isError:true`이고 빈 성공이나 첫 후보 선택이 아니다. 범위 밖의 정수 index도 not_found다. 음수/소수/문자열 index, name과 index를 함께 준 경우는 -32602다. name의 빈 문자열은 명시적으로 제공된 빈 이름/alias와 매칭할 수 있다.

알려짐/미제공/미검증, 모든 근거와 KB 본문은 snapshot과 같은 JSON 모델로 반환한다. `not_provided`는 **제공 안 됨**, `unverified`는 **미검증**이라는 instructions와 도구 설명을 함께 준다. 이름/KB/키로 분류·시간·역할을 추론하거나 없는 필드를 채우지 않는다.

예: fixture에서 `query:"fake-a"`는 index 0의 FakeAlpha 한 건이고 matching_evidence는 HC-188이다. 버전은 runner=알려짐 `fake-runner`, catalog=제공 안 됨, kb=미검증 빈 문자열이며 근거 `[HC-161,HC-004,HC-161]`가 유지된다. 모두 손으로 만든 가짜 값이다.

## 5. 경계·보장하지 않는 것

`interfaces.md` 4.9의 지식 통로 줄과 대조: 세 도구 모두 메모리 조회뿐이다. 실행·취소·검사·장비 제어·파일 쓰기 진입점이 없다. hilbench MCP 서버를 넘기거나 호출하지 않는다. 일반 직접 의존은 `hbs_catalog`, `hbs_rpc`, `serde_json`이고 hbs_hilbench/hbs_agent/hbs_project 의존은 없다. 라이브러리와 실행 파일에 프로세스 생성·네트워크·파일 쓰기·환경 변수 읽기가 없다. `args_os`는 위 argv만 읽는다.

보장하지 않는 것:

- 에이전트가 이 도구를 실제로 사용하거나 정보를 올바르게 해석한다는 것.
- 에이전트가 스냅샷 파일을 바꾸지 않는다는 것(T003). 작업공간 밖 위치는 접근 제어 경계가 아니다. 읽은 뒤에는 메모리 사본이 고정되지만 읽는 동안 다른 주체가 파일을 바꾸는 경쟁이나 신뢰성 인증은 보장하지 않는다.
- 실제 에이전트의 MCP 클라이언트와 맞는다는 것. **연동 미검증**이며 실제 에이전트 실행은 이 작업에 없다.
- 대역 표시가 없으면 실제 hilbench라는 것. 선언이 있어도 제공 지식의 검증 수준은 그대로다.
- 이 서버만 에이전트에게 도구를 준다는 것. 사용자의 MCP 서버가 함께 뜰 수 있다(T003, 결정 대기 3번에서 다룬 문제). 이후 ADR 0012의 실제 실행 확인·격리 정책도 호출자 측 책임이며 이 통로가 상속을 차단하지 않는다.
- 스냅샷의 최신성, 버전 호환성, 실제 실행/HW 결과. 이것은 공급 지식의 읽기 통로다.

새 hilbench 가정을 만들지 않았다. Catalog가 가진 HC ID는 그대로 전달할 뿐이다.

## 6. fixture와 검증

- `crates/hbs_knowledge_mcp/fixtures/fake-v1.json`: 다른 트랙이 사용할 수 있는 손으로 작성한 v1 파일. 실제 명령/장비 정보 없음. LF로 끝나는 JSON이며 본문 내부 CRLF는 escape로 표기된다.
- `tests/support/fixture.rs`: 동일한 값을 직접 만든 Catalog. writer 바이트와 literal fixture를 직접 대조한다.
- `tests/support/wire.rs`: 규격과 이 문서에서 손으로 정한 요청/응답. 서버 파서를 사용해 기대값을 만들지 않는다.
- snapshot 시험: 180개의 작은 생성 Catalog, 모든 variant/상태/대역, 1,024개의 작은 임의 바이트와 fixture의 모든 잘린 접두사.
- protocol 시험: 원문 응답 대조, 세 개정+미지원 판 협상, 초기화 순서, 모호/없음/한도, 중복 키·JSON·인자 오류, ping/EOF, 512개 작은 임의 입력의 결정성.
- process 시험: 한글·공백 경로, 실제 파일 잠금 등 모든 스냅샷 실패, 잘못된 argv, native stdio 왕복과 접점 10 `McpClient` 왕복.
- 프로세스 시험 전체는 접점 10의 T040/T056 감독을 재사용한다. 한 case 120초의 고정 전체 상한(진행·출력으로 연장하지 않음), 생성/회수 각 10초. sleep 없이 사건·deadline으로 판정하고 감독의 OwnedTree가 실패한 worker와 그 자손까지 회수한다. 성공 시 독점 생성한 case 폴더를 지운다. 제품에는 이 시험 상한이 없다.

위 시험은 가짜 클라이언트와 우리 서버의 일치만 확인한다. 실제 에이전트·hilbench·네트워크·장비를 실행하지 않는다.
