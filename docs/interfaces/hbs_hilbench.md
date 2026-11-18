# 접점 7 — CLI 조회·명령 지식 공급, MCP 검사와 job 제안

1~8절은 T022의 조회 접점과 T026의 오류 관측값을 설명한다. 범위는 호출자가 지정한 실행 파일의 capabilities, catalog, KB status/search/get 조회와 접점 5 스냅샷 공급이다. 9절은 T027의 검사이며, T036은 검사와 job이 함께 쓰는 세션 변경 및 **10절의 mock 시작·조회·취소**를 제안한다. T036 변경은 리뷰·병합 전에는 확정이 아니다. 실제 hilbench를 찾거나 실행하지 않았으며 모든 제공 값은 **연동 미검증**이다. 조회 시험은 손으로 쓴 응답 바이트, 검사·job 시험은 손으로 쓴 응답과 크레이트 내부의 가짜 MCP 서버를 쓴다. 결과 파일, UI, 설정, 조회 시점·보관·백그라운드 조율은 포함하지 않는다.

근거: 문서 01 §5 L60~L66·§7 L96~L99, 문서 04 §1 L10~L19·§2 L26~L33·§5 L67~L74·§6 L84, 가정 대장 HC-196~HC-204, T022 매니저 결정 a~k.

## 1. 접점 등록부 4.7과의 대조

| 등록부의 보장(원래 순서) | 이번 표면과 검증 범위 |
|---|---|
| 실제 설치본과 대역이 같은 접점 뒤에 있고 capabilities로 구분 | 동일 Request/Query 경로. 아래 대역 표시는 메타데이터일 뿐 해석 우회 조건이 아니다. 바이트 fixture로 시험했으며 대역 프로세스 계약 시험은 T024다. |
| 필수 누락·모르는 schema·빈 출력은 원문 오류 | Shape/UnknownSchema/EmptyStdout. 필드 경로, 원문 바이트 발췌, stderr, 종료 관측값. |
| ok는 판정이 아님 | 공개 응답에 TC 판정·PASS나 ok 필드를 만들지 않았다. 성공은 조회 요청의 성공이다. |
| 연결 끊김·취소·busy·결과 불명 구분 | CLI는 Execution과 Envelope를 분리하고 code 원문을 보존한다. 조회의 숫자 종료 코드에 busy 의미를 붙이지 않는다. MCP는 10절의 StartOutcome/GetJobOutcome/CancelOutcome와 원래 McpError로 구분한다. |
| 시작·취소는 한 번만 전송 | 10절의 각 시작·취소·job 조회는 호출당 최대 한 번이다. CLI 조회 Request::execute는 hbs_rpc::run 한 번뿐이고 실패·부분 카드에 재시도·이어 읽기가 없다. |
| 강제 종료 금지 | 모든 요청은 Termination::Cooperative다. 종료·kill API가 없다. |
| 응답 종류마다 가정 ID·상태 | Query::contracts 및 오류의 contracts, 제공 값의 Evidence. 아래 표에 전체 목록. |
| 잘림·페이지 표시 | KB 검색은 항상 MoreUnknown, get은 Partial/Complete와 continuation 원문. 캡처 한도 초과는 오류. 검사·결과·로그 페이지는 후속 작업. |
| 모르는 enum 보존 | 오류 code, lifecycle 세 문자열, effect, 기능 이름을 변환하지 않는다. schema/tool/KB status/기능 값/continuation은 RawJson. |
| 지원 판단은 capabilities만 | features 원문만 공급한다. schema·tool·버전이나 명령 이름에서 지원을 추론하는 API가 없다. UI 활성화 결정은 후속 작업. |

## 2. 공개 표면과 사용 순서

| 표면 | 계약 |
|---|---|
| Query | Capabilities / Catalog / KbStatus / KbSearch { query, kind, top_k } / KbGet { id }. 검색 인자 세 개는 String이며 숫자 변환·trim 없이 argv 한 항목씩 넘긴다. kind 값 집합을 제한하지 않는다. |
| KbId::supplied(value) | 입력 id를 변환 없이 사용. 빈 문자열도 입력 그대로. |
| KbId::for_command(name) | HC-162의 미검증 일반화를 명시적으로 선택한다. cmd: 접두사를 붙이며 이 조회의 모든 근거에 HC-162가 추가된다. 응답 id가 없을 때 요청 id로 채우지는 않는다. |
| Request::new(Option<PathBuf>, cwd, Query) | 실행 파일 누락·빈 경로는 MissingExecutable. 경로 탐색·설정·환경 읽기를 하지 않는다. 경로와 CWD의 실행 전 유효성 검사는 접점 10이 맡는다. |
| Request::launch_spec(), query() | 실행 전 읽기 전용 검사. 요청의 정책을 바꾸는 가변 참조는 없다. |
| Request::execute(self).await | 요청을 소비해 run 한 번 호출한다. 부모 환경 상속 + HILBENCH_BUSY_POLICY=fail 덮어쓰기, Cooperative, stdin 닫고 끝까지 캡처. 타임아웃·재시도·다른 전송 경로 없음. |
| Query::decode(&Output) | 프로세스 없는 해석 표면. Output은 hbs_rpc의 stdout/stderr 바이트와 Exit다. 실제 execute도 같은 해석을 쓴다. |
| Query::finish(Result<Output, hbs_rpc::RunError>) | run 결과와 실행 전 거절·실행 오류의 공개 어댑터. 원래 RPC 오류 종류·경로·발췌와 제공된 stdout/stderr/종료 관측값을 보존한다. |
| Query::contracts() | 고정 행 목록과 DocumentedUnverified / AssumedUnverified. 둘 모두 미검증이다. 성공 이전에도 조회 가능. |
| Reply | Capabilities / Catalog / KbStatus / KbSearch / KbGet. 각 변형에 해당 타입과 Evidence. |
| Capabilities | schema 원문, features의 정확한 이름→원문 값, Surrogate, Evidence. 기능 객체의 순서는 의미로 사용하지 않는다. |
| CatalogReply | schema/tool 원문, 입력 순서의 Vec<Command>, Evidence. 하나라도 형태가 틀리면 이 값 자체가 나오지 않는다. |
| KbStatus | data 원문과 Evidence. 내부 의미와 버전을 해석하지 않는다. |
| KbSearch | 순서·중복을 보존한 SearchHit { id, snippet }, requested_top_k, MoreUnknown, Evidence. snippet은 본문 타입이 아니다. |
| KbGet | 접점 5 KbCard, Continuation { next_part, next_offset }, Evidence. KbCard에는 본문 근거 필드가 없어 KbGet.evidence가 본문 근거도 담는다. |
| RawJson::as_str() | 검증된 JSON 값 토큰 그대로. 객체 순서·내부 공백·숫자 토큰·escape를 재직렬화하지 않는다. 토큰 바깥의 구분 공백은 포함하지 않는다. |
| KnowledgeSnapshot::new(Capabilities, CatalogReply, KbStatus) | 세 성공 결과를 소유한다. catalog()가 불변 접점 5 Catalog를 반환한다. capabilities(), catalog_schema(), catalog_tool(), catalog_evidence(), kb_status()로 원래 메타데이터·근거를 본다. |

호출자는 동일 실행 파일·CWD에서 얻은 세 응답을 묶고, 요청 당시 revision과 연결해야 한다. 이 계층은 응답들의 설치본 동일성이나 동시성을 확인하지 않는다. 세 버전(runner/catalog/kb)은 모두 NotProvided다(HC-158 위치 미정). schema·tool·KB status의 내용으로 버전을 채우지 않는다.

호출 예(실행은 호출자가 선택한 백그라운드 실행기에서 수행):

```rust
use hbs_hilbench::{Error, Query, Reply, Request};
use std::path::PathBuf;

async fn query_catalog(exe: PathBuf, cwd: PathBuf) -> Result<Reply, Error> {
    Request::new(Some(exe), cwd, Query::Catalog)?.execute().await
}
```

이 IO 모듈은 실행기나 스레드 조율 의존을 더하지 않는다. RPC의 프로세스·파이프 대기는 백그라운드에서 수행되지만, 반환 후 JSON 해석은 future를 poll하는 실행기에서 수행된다. 큰 응답을 포그라운드에서 해석하지 않도록 모델 계층이 전체 작업을 백그라운드에 둔다(PF-3).

## 3. 조회별 wire 계약

모든 요청은 호출자가 준 executable/CWD를 그대로 쓰고 환경 정책은 부모 상속 + 고정 한 쌍 덮어쓰기다. 아래 인자는 shell 문자열이 아닌 argv 목록이다. 응답 전체는 UTF-8 JSON 객체 하나여야 하며 오류이면 부분 성공을 내지 않는다(HC-156·HC-196).

| 조회 | argv | 기대 형태 | 해당 형태 오류 |
|---|---|---|---|
| Capabilities | capabilities, --json | envelope 아닌 객체. schema 필수·비 null 원문, features 필수 객체. 값은 원문. HC-197 | schema/features 누락·null, features의 잘못된 타입 |
| Catalog | catalog, --json | schema/tool 필수·비 null 원문, commands 필수 배열. HC-198·199 | 메타데이터 누락·null, 배열/원소 오류. 원소 오류는 index와 원소 발췌 |
| KbStatus | kb, status, --json | HC-200 envelope. data 필수·비 null 원문. HC-201 | envelope 오류, data 누락·null |
| KbSearch | kb, search, 질의, --kind, kind, --top-k, top_k, --json | envelope data 객체의 results 배열. 원소 id/snippet 필수 문자열. HC-202 | data/results/원소/id/snippet 형태 오류 |
| KbGet | kb, get, id, --json | envelope data 객체. body 필수 문자열, id 선택 문자열, sources 선택 문자열 배열, 두 continuation 선택 비 null 원문. HC-203 | body/id/sources/continuation 형태 오류 |

catalog의 name은 필수 문자열이고 aliases/allowed_keys는 선택 문자열 배열이다. lifecycle은 선택 객체이며 role/family/context_param은 각각 선택 문자열, effect는 선택 문자열이다(HC-199). 선택 키가 없으면 Knowledge::NotProvided다. 키가 있고 빈 문자열·배열이면 그 빈 값을 제공한 것이다. 분류·역할·증거 종류·KB 카드 목록은 채우지 않는다. 명령 이름이나 role 값이 의미를 암시해도 동일하다(HC-154·HC-190, 문서 03 §3 L51).

행이 정한 키의 null은 형태 오류다. 모르는 추가 키의 값은 해석하지 않고 있어도 허용한다. features 안의 개별 기능 값과 opaque JSON 내부는 의미를 읽지 않으므로 null을 포함한 원문을 보존한다. features 자체·schema/tool/data·continuation이 null인 경우와 다르다. 배열의 순서·중복과 디코딩한 문자열의 Unicode·공백·개행은 그대로다.

HC-196 ⑦(T022 r2 매니저 결정 1)에 따라, 키를 읽는 객체에서 같은 키가 두 번 이상 나오면 응답 전체를 Shape(DuplicateKey { key })로 거절한다. 모르는 추가 키도 포함하며, JSON escape를 푼 문자열로 비교한다. 어느 값도 선택하지 않는다. 대상은 다섯 조회의 최상위, capabilities의 features, catalog의 commands 원소와 lifecycle, KB envelope의 error, search/get의 data, search의 results 원소다. Studio 대역 표시 hbstudio_surrogate 객체에도 같은 규칙을 적용한다. 오류의 path는 중복이 있는 객체, key는 escape를 푼 키다. catalog 안에서는 path에 원소 index가 있고 발췌는 해당 명령 원소 전체의 앞부분이다.

값 전체를 RawJson으로 넘기는 schema/tool, 기능 항목 값, status의 data, next_part/next_offset 내부는 중복 검사 대상이 아니다. 그 안의 중복 키·escape·공백을 원문 그대로 보존한다. 해석하지 않는 추가 키의 값 내부도 검사하지 않는다. 실제 hilbench가 중복 키를 내는지는 미정이며 이 읽기 규칙도 **연동 미검증**이다.

KB envelope는 schema_version이 정확한 JSON 정수 토큰 1이어야 하고 ok는 boolean이다. ok=true이면 data 필수/error 금지, false이면 error 필수/data 금지다. error는 code/message 필수 문자열 객체이며 모르는 code도 그대로다(HC-200). error 문자열을 객체로 고쳐 읽지 않는다.

## 4. 오류·원문·한도

| ErrorKind | 구분 |
|---|---|
| MissingExecutable | 호출자가 경로를 주지 않음. 실행 안 함. |
| Execution | 원래 hbs_rpc::Error를 보관. 실행 전 거절·Spawn·IO·CaptureLimit 등 세부 종류가 유지됨. |
| CaptureLimit | 직접 decode에 접점 10 한도를 넘긴 stdout 또는 stderr가 들어옴. |
| EmptyStdout | 빈 바이트 또는 JSON 공백(space/tab/CR/LF)만 있는 출력. |
| InvalidUtf8 | UTF-8이 깨진 첫 위치(valid_up_to). stdout은 원래 바이트 발췌. |
| InvalidJson | JSON 문서 하나가 아님: 깨짐·여러 문서·뒤 로그·BOM 등. parser 진단 포함. |
| Shape | 필드 또는 객체 경로, 아래 `ShapeProblem` 종류, 해당 값 또는 부모 원문 발췌. catalog 항목에서는 원소 발췌. |
| UnknownSchema | schema_version이 비 null이지만 정확한 정수 토큰 1이 아님. 2, "1", 1.0, 1e0, boolean, 객체 모두 포함. 누락은 Shape(Missing), null은 Shape(Null). |
| Envelope | ok=false인 유효한 오류 객체의 code/message 원문. 숫자 종료 코드가 무엇이든 이 오류를 유지. |
| ExitMismatch | 유효한 성공 형태지만 종료 코드가 Some(0)이 아님. Exit { code: None }도 성공으로 만들지 않음. |
| ContractDefinition | 고정 HC 표의 ID 문법이 코드 수정으로 깨진 내부 공급자 오류. |

`ShapeProblem`은 `#[non_exhaustive]`다(T036, T027 리뷰 F3). 앞으로 종류가 늘 수 있으므로 외부 호출자는 wildcard 갈래를 두고 모르는 오류도 경로·발췌와 함께 표시해야 한다. 현재 전체 종류는 다음과 같다. 조회의 기존 오류 의미는 바뀌지 않는다.

| 종류 | 의미 |
|---|---|
| `Missing` | 필수 키 누락 |
| `Null` | 알려진 필드에 허용하지 않은 null |
| `ExpectedObject`, `ExpectedArray`, `ExpectedString`, `ExpectedBoolean` | 요구한 JSON 타입과 다름 |
| `ExpectedInteger` | 정수 토큰이 아님. 검사 line, job exit_code 등. `1.0`·`1e0`은 정수가 아님 |
| `ExpectedNumber` | job progress가 JSON 숫자가 아님. 유효한 숫자는 크기·정밀도·범위를 바꾸지 않고 원문으로 보관 |
| `ExpectedStringOrInteger` | 검사 tc/sequence 또는 job current_tc/current_sequence가 문자열도 정수도 아님 |
| `ExpectedStringOrObject` | 검사 오류 원소가 문자열도 객체도 아님 |
| `ExpectedSingleText` | content가 text 원소 하나가 아님 |
| `ForbiddenField` | envelope의 ok와 함께 올 수 없는 data/error 키가 있음 |
| `DuplicateKey { key }` | 읽는 객체의 키가 escape를 푼 뒤 겹침 |
| `JobIdMismatch` | job 조회 응답의 선택 job_id가 요청한 값과 다름 |

**오류 경로 표기:** 객체의 시작은 `$`, 멤버는 점과 escape를 푼 키 이름을 붙인 `$.data.errors`, 배열 원소는 0부터 세는 대괄호 index를 붙인 `$.data.errors[1].tc`다. text 안의 envelope은 별도 JSON 문서이므로 다시 `$`에서 시작한다. MCP carrier는 `$.result.content[0].text`, 도구 목록 해석은 `$[0].inputSchema.properties` 같은 꼴이다. 필드 오류는 그 필드, `DuplicateKey`는 중복이 있는 객체의 경로를 가리키고 실제 중복 키는 별도 `key` 값이다. 임의 키에 점이나 대괄호가 있어도 추가 escape 없이 그대로 붙인다(예: `$.data.files.FAKE-ONLY.a.exists`). 표시용 진단 경로이며 기계적으로 되짚는 JSONPath 문법을 보장하지 않는다. 기존 표기를 바꾸지 않는다.

오류에는 Query::contracts 목록과 Diagnostics가 있다. 캡처된 출력의 경우 stdout/stderr 각각 앞 512바이트와 truncated 표시, Exit 원래 값이 붙는다. catalog의 늦은 원소 오류는 stdout 접두사와 별도로 그 원소의 발췌가 있다. 비 UTF-8도 byte로 보존하며 로그 파일에 자동 저장하지 않는다. 512바이트는 접점 10과 같은 작은 진단 예산으로 고정했다(ST-3/FB-1).

**실행 실패의 관측값(T026):** hbs_rpc::run의 RunError에서 원래 error는 Execution의 source로, observed의 stdout/stderr는 각각 앞 512바이트와 truncated 표시로, exit는 원래 값으로 옮긴다. 관측하지 못한 필드는 각각 None(제공 안 됨)이다. 읽기로 관측한 빈 스트림은 Some인 빈 발췌로 구별한다. Some(Exit { code: None })은 종료를 관측했지만 숫자 코드가 없는 경우로, 종료 미관측 None과 다르다. 캡처 한도 초과도 한도까지 받은 앞부분과 다른 스트림·종료 값이 보인다. 재실행하거나 값을 채우지 않는다. 응답을 받은 뒤의 decode 오류와 성공 경로는 그대로다.

중복 키 판독은 접점 10의 `object_fields`를 공유한다. 기존 HC-196 ⑦의 검사 범위·Shape 오류·발췌·원문 보존 의미는 그대로이고 자체 visitor 구현은 제거했다.

판정 순서: 캡처 한도 → 빈 출력 → UTF-8 → JSON 한 문서 → 객체/필드/envelope → 종료 코드. 그래서 비정상 종료의 깨진 출력도 그 형태 오류를 보이고 종료 코드를 함께 전달한다. 성공 형태 + 0만 성공이며, 유효한 ok=false는 종료 코드 0과 비 0 모두 Envelope다(HC-204). bench의 종료 코드 의미를 조회에 적용하지 않는다.

입력 한도는 접점 10의 MAX_CAPTURE_BYTES(각 스트림 8 MiB)다. 초과 캡처는 RPC가 계속 비우고 오류를 낸다. 직접 해석 표면에도 같은 한도를 적용한다. 알려진 계층별로 빌린 RawValue를 읽어 중첩 opaque 값을 반복 복제하거나 응답 크기의 제곱 비용을 만들지 않는다. serde Visitor가 디코딩한 키를 BTreeMap에 넣기 전에 중복을 거절한다. 오류 문자열을 비교해 종류를 정하지 않는다. 문자열·배열과 실제 출력 값은 소유한다.

## 5. 가정과 값의 근거

아래 순서가 Query::contracts와 제공 Evidence의 순서다. HC-004·075·076·102·011은 문서 명시지만 **미검증**, 나머지는 **가정·미검증**이다. 성공·오류에서 같은 표를 쓴다. 인계 문서나 가정 대장 파일을 런타임에 읽지는 않는다.

| 조회 | 전체 HC 목록 |
|---|---|
| capabilities | HC-004, HC-102, HC-155, HC-156, HC-157, HC-196, HC-197, HC-204 |
| catalog | HC-004, HC-075, HC-102, HC-155, HC-159, HC-196, HC-198, HC-199, HC-204 |
| kb status | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-201, HC-204 |
| kb search | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-202, HC-204 |
| kb get | HC-004, HC-076, HC-102, HC-155, HC-011, HC-161, HC-196, HC-200, HC-203, HC-204. id 조립을 선택했으면 HC-162 추가. |

이는 지시서가 지정한 assumed-query-shapes 초안 §3.3 목록이다. HC-196의 공통 JSON 규칙은 모든 종류에 적용한다. 목록 밖의 의미를 추가로 추론하지 않는다. 카드 출처는 HC-012의 문서 의미대로 로컬 파일로 열지 않는 문자열이다.

catalog의 제공된 이름·aliases·allowed_params·lifecycle 세 값·effect 각각에 catalog 조회의 전체 Evidence가 붙는다. 미제공 필드는 근거 없는 빈 값으로 대체하지 않는다. KB 카드 id/sources/coverage와 KbGet.evidence에도 전체 get 근거가 있다. 카드 원문을 명령에 붙이는 후속 공급자는 KbGet.evidence를 Command.kb_cards의 Evidence로 사용하고 연결 대상 명령을 명시적으로 결정해야 한다. 본문이나 검색 id에서 명령 대응을 추측하는 API는 없다.

연동 문자열·해석·상태 표의 유일한 제품 위치는 `crates/hbs_hilbench/src/wire.rs`다. 예를 들어 HC-199의 allowed_keys 키가 바뀌면 ALLOWED_KEYS 상수 한 줄과 독립 fixture/기대값을 고친다. 공개 내부 필드 allowed_params나 hbs_catalog를 wire 변경에 맞춰 바꿀 필요가 없다. 가정 대장은 매니저 소관이며 이번 작업에서 추가한 hilbench 가정은 없다.

## 6. Studio 대역 표시

capabilities 최상위의 선택 키 하나다.

```json
{"schema":"FAKE-QUERY-SCHEMA","features":{},"hbstudio_surrogate":{"scenario":"fake-query-complete"}}
```

키 `hbstudio_surrogate`가 있으면 대역임을 선언하며 값은 객체, scenario는 필수 문자열이다. 시나리오 이름은 원문 그대로 보존하고 값 목록을 고정하지 않는다. 표시가 없으면 Surrogate::NotDeclared, 있으면 Declared { scenario }다. null·잘못된 타입·scenario 누락·중복 키는 Shape 오류다. 추가 키의 값은 해석하지 않는다. 이것은 가정 대장 §0과 T022 결정 f가 위임한 **Studio 개발 대역 계약**이며 hilbench의 사실이나 새 HC 행이 아니다.

대역 표시는 연동 검증 상태와 독립적이다. 없다고 실제 hilbench로 확인된 것이 아니며, 있어도 모든 가정은 여전히 미검증이다. 표시 여부로 파서나 오류 정책을 바꾸지 않는다. 모델 계층은 이 값을 같은 실행 대상의 후속 응답과 연결해 화면에 대역 사용을 계속 표시해야 한다. 조회마다 capabilities를 자동 호출하지 않는다.

## 7. fixture와 확인 범위

공용 바이트는 `crates/hbs_hilbench/fixtures/`의 JSON 9개와 README.md에 있다. README는 각 파일의 HC 행·가짜 여부·예상 종료/출력 정책을 밝힌다. tests/queries.rs는 공개 표면과 독립 부정 리터럴, tests/properties.rs는 고정 seed 22의 임의 작은 바이트 1,024회 × 다섯 조회 및 정상 fixture의 모든 접두사·각 바이트 손상을 확인한다. 테스트용 외부 의존은 추가하지 않았다. 문자열의 CRLF·Unicode와 fixture의 LF/BOM 없음도 시험한다.

T023은 이 해석 코드나 타입에서 응답을 생성하지 않고 가정 대장에서 별도로 대역을 만든다. T024는 Request 실행과 이 공개 해석 표면을 사용할 수 있다. 이 작업에는 실제 프로세스를 띄우는 시험·대역 패키지·실제 연동 확인이 없다. 전체 gate의 기존 다른 모듈 시험은 해당 모듈의 가짜 프로세스를 사용할 수 있다.

tests/duplicates.rs의 손으로 쓴 입력과 기대값은 r2 리뷰의 여덟 입력, 다섯 조회와 각 해석 대상 객체의 중복, 모르는 키·escape를 푼 동일 키, 원문 값 내부의 중복 보존, 원소 위치·발췌·종료 값, 종료 코드보다 형태 오류가 먼저임을 고정한다. 이 입력의 접두사·바이트 손상도 panic 없이 결정적으로 처리하는지 검사한다.

## 8. 호출자가 가정하면 안 되는 것

- 조회가 끝난다: 타임아웃이 없으며 Cooperative 프로세스나 파이프가 끝나지 않으면 계속 대기한다.
- ok=true가 TC 판정이다: 조회 요청의 성공일 뿐이다.
- NotProvided이면 그 명령에 그 성질이 없다: 제공 정보가 없을 뿐이다.
- 검색 결과가 전부다, 또는 snippet이 본문이다: 항상 더 있는지 모름이며 카드는 get 결과다.
- 두 continuation 중 하나가 false/0/빈 문자열이면 끝이다: 키가 존재하면 Partial이다. 이어 읽는 인자를 지어내 호출하지 않는다.
- 대역 표시가 없으면 실제 설치본으로 확인됐다: 실제 확인은 가정 대장 16·17절 근거가 필요하다.
- 세 버전이 NotProvided이면 같은 버전이다: 비교 정보 자체가 없다.
- schema/tool 값이나 lifecycle/effect로 지원·분류·역할을 알 수 있다: 원문만 보존한다.
- 실행 오류에 관측하지 못한 종료 코드·stderr도 들어 있다: Diagnostics의 None과 원래 RPC source를 확인한다.

## 9. MCP 검사 (T027, T036의 공용 세션 변경 제안)

이 절은 저장된 파일 하나의 제한된 정적 검사다. CLI 조회는 1~8절 그대로이며 검사 실패 때 조회, 다른 도구, 캐시, Studio 검사로 대체하지 않는다. 같은 MCP 세션의 job 시작·조회·취소는 10절이다. Batch 검사·build 검사·결과 파일은 범위 밖이다. 실제 연동은 **미검증**이다. 근거는 문서 04 §1 L15·§2 L28·§3 L39/L44~L45·§6 L85/L89·§7 L100, 문서 02 §5 L85~L87, HC-207~HC-212다.

### 9.1 세션의 소유와 사용 순서

| 표면 | 계약 |
|---|---|
| `SessionRequest::new(Option<PathBuf>, workspace)` | 호출자가 지정한 실행 파일과 열린 작업 폴더를 받는다. 빈 실행 파일, 빈/상대/지원하지 않는 작업 폴더 표기를 거절한다. 파일·환경을 읽거나 경로를 탐색하지 않는다. |
| `launch_spec()`, `contracts()` | 실행 전 argv·CWD·환경·종료 정책과 근거를 확인한다. 가변 정책 참조는 주지 않는다. |
| `connect().await` | 접점 10으로 한 번 연결하고 `(Session, McpEvents)`를 반환한다. 아직 초기화하지 않았으며 어떤 도구도 호출할 수 없다. 실행 파일과 작업 폴더의 존재 등 실행 전 검사는 접점 10이 맡는다. |
| `session.prepare().await` | 최초 poll에서 준비를 시작한다. initialize → initialized 쓰기 완료 → 전체 tools/list → 기능별 도구 확인 순서다. 초기화·나열 성공이면 `SessionReady`. 초기화·나열 실패면 `Unavailable`과 stdin 닫기다. 개별 도구의 부재·schema 문제는 준비 전체 실패가 아니다. 준비를 한 번 시작한 세션에서 다시 호출하면 로컬 오류다. |
| `ready()` | 준비 성공 뒤에만 `Some(&SessionReady)`. 작업 폴더, 원래 ServerInfo, 기능별 `inspect/start/get/cancel: Result<RawJson, UnavailableReason>`, 모든 목록 페이지, 공용 세션의 미검증 근거를 갖는다. |
| `session.inspect(path)` | 검사 도구와 경로를 확인한 뒤 tools/call 하나를 즉시 큐에 넣고 독립적인 `InspectPending` future를 준다. 준비 전·검사 사용 불가·잘못된 경로면 보내기 전에 `Unavailable`. MCP의 로컬 전송 거절도 future의 `InspectResponse`에 남는다. |
| `close_stdin()` / `close()` | 앞의 것은 준비 상태를 해제하고 stdin을 닫는다. 뒤의 것은 같은 닫기 뒤 자식과 IO의 회수를 기다린다. 강제 종료·프로토콜 취소·타이머는 없다. |
| `pid()`, `end_reason()` | 자기 세션의 PID와 접점 10의 종료 이유다. 다른 프로세스 조회는 없다. |
| `termination()` → `hbs_rpc::TerminationSignal` | 접점 10의 복제 가능한 `Future<Output = EndReason>`를 그대로 넘긴다. 처음 정해진 전송 종료 이유를 알리며 `end_reason()`과 값이 같다. 세션을 빌리거나 소유하지 않는다. |

호출자는 작업 폴더마다 **한 Session**을 보관하고 검사와 job에 같이 쓴다(Q-11, HC-168). 이 모듈에 전역 연결 registry는 없으므로 같은 작업 폴더로 중복 connect하지 않는 것은 모델 계층의 책임이다. 검사 도구가 없더라도 job 도구를 쓸 수 있고, 시작 도구가 없어도 조회할 수 있다. 네 도구 모두 사용 불가인 목록도 준비가 완료된 세션으로 남으며 stdin을 닫지 않는다. 호출자는 이유와 목록 원문을 표시한 후 필요에 따라 명시적으로 닫는다. 초기화·나열 실패 또는 준비 중단 뒤에는 다시 준비하지 않고 세션을 회수한다.

실행 요청은 `mcp`, `serve`, `--workspace`, 호출자가 준 작업 폴더의 **네 argv 원소**다. CWD도 그 폴더다(HC-005). 환경은 부모 상속과 `HILBENCH_BUSY_POLICY=fail` 덮어쓰기이고, 종료 정책은 반드시 `Cooperative`다(HC-212, I8). 제품에 실행기나 스레드를 더하지 않았다. 호출자는 IO 및 응답 해석 작업을 자신의 백그라운드 실행기에서 구동한다.

**사건 구동은 호출자 책임이다.** `connect`가 반환한 `McpEvents`를 준비 중, 검사·job 응답 대기 중, 유휴 중, 닫기 중에 계속 소비해야 한다. 응답 future 하나만 기다리면 서버가 역방향 ping의 답을 기다리는 동안 끝나지 않을 수 있다. 접점 10이 ping에 답하고, 그 사건과 쓰기 결과를 호출자에게 준다. 모르는 알림과 원문도 호출자에게 남으며 목록 변경 알림 때문에 이 모듈이 재나열하지 않는다. 실행 중 오류·알림을 UI로 옮기는 조율 역시 호출자 책임이다.

`src/inspect_tests.rs`의 `drive`와 `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`가 컴파일·실행되는 동시 구동 예다. 테스트만 `futures` executor를 직접 의존한다. 제품 사용자는 이미 쓰는 실행기에서 사건 소비 작업을 별도로 두거나 응답 future와 함께 poll하면 된다. 사건/응답 future는 세션의 프로세스 소유권을 연장하지 않으므로 검사와 종료 대기가 끝날 때까지 호출자가 세션을 보관한다.

T063은 동기 조회뿐이던 `end_reason()`에 `termination()`을 더한다. 신호는 `McpEvents` 소비·보관, 대기 요청, 자식 종료와 독립적이다. stdout EOF만 생기고 자식과 stderr가 남아 있어도 기다리는 쪽을 깨우며, 종료 뒤 얻거나 처음 기다리는 신호에도 같은 이유가 즉시 나온다. 각 호출과 복제는 독립된 관측자이며 하나를 놓아도 다른 관측자를 취소하지 않는다. 이 모듈은 이유를 해석하거나 다른 상태로 바꾸지 않는다. 신호를 보관해도 세션·연결·프로세스의 수명을 늘리지 않고, 새 스레드·타이머·폴링이나 일반 의존을 더하지 않는다. CLI 조회에는 이 표면을 붙이지 않는다.

신호는 프로세스가 끝났다는 뜻도, `Ended`가 곧 온다는 뜻도, 모든 사건을 받았다는 뜻도 아니다. job의 종료·성공·실패로 바꾸지 않는다. 기존 사건 구동 책임과 `Cooperative` 종료 정책은 그대로이며, 신호를 받은 것만으로 세션을 강제 종료하지 않는다. `src/termination_tests.rs`의 두 감독 시험은 준비를 마친 세션의 stdout만 닫고 커널 사건 장벽으로 자식과 stderr를 유지하여, 대기 요청·사건 소비 없이 같은 종료 이유가 오는 것과 신호를 보관한 채 `close` 및 세션 해제가 회수까지 이르는 것을 확인한다. 실제 hilbench가 언제 stdout을 닫는다는 보장은 아니다.

준비 future를 처음 poll하기 전에 버리면 요청은 아직 없다. 시작한 뒤 버리면 그 세션의 준비는 다시 시작할 수 없다. 초기화 중의 포기는 접점 10의 초기화 guard가 stdin을 닫고, 나열 중 포기는 원격 취소가 아니다. 이 경우에도 호출자가 세션을 닫아 회수한다. 검사 future를 버려도 이미 보낸 요청은 취소·재전송되지 않는다. 서버가 응답하지 않으면 응답/연결 종료/호출자 포기까지 대기한다. EOF를 무시하는 서버의 `close` 역시 끝나지 않을 수 있다.

### 9.2 도구 확인과 경로

HC-209에 따라 정확한 이름 `hilbench_inspect_script`가 하나 있고, 그 `inputSchema.properties`에 `path` 키가 있고, `required`가 생략됐거나 `path` 외의 키가 없어야 한다. `required: []`도 가능하다. 같은 이름이 여러 개면 모호하여 사용하지 않는다. 속성의 값 안쪽은 JSON Schema 검증 없이 원문으로 두며 타입이나 다른 인자를 추측하지 않는다. 이 모듈이 읽는 `properties` 객체의 겹친 키는 형태 오류다. 그 아래 속성 schema의 겹친 키는 원문으로 남는다.

도구가 없거나 schema가 맞지 않으면 `SessionReady.inspect`에 이유가 있고, 검사 호출은 이유와 얻은 목록 전체가 붙은 `Unavailable`이다. 다른 기능과 stdin은 유지한다. 접점 10의 초기화·목록 오류는 원래 `McpError`와 그 응답이 보존된다. 목록은 준비할 때 한 번만 얻는다(접점 10이 pagination을 제공하면 그 한 번의 전체 나열 안에서 모든 페이지를 읽는다). 도구가 나중에 바뀌지 않는다고 보장하지 않는다.

경로는 **파일 시스템을 읽지 않는 Windows 글자·구성요소 비교**다. 판단 규칙은 다음과 같다.

- UTF-8로 표현되는 드라이브 절대 경로(`C:/...`) 또는 UNC(`//server/share/...`)만 받는다. drive-relative, root-relative, 빈 경로, 비 Unicode 경로, 장치/확장 접두사(`//?/`, `//./`)는 구분되는 오류다.
- 비교할 때만 두 구분자를 `/`로 통일한다. 빈 구성요소와 `.`를 제거하고 `..`는 앞 구성요소를 지운다. 드라이브/공유 루트 위로 나가면 거절한다.
- 드라이브 또는 UNC server/share가 같고, 파일의 정규화된 구성요소가 작업 폴더의 구성요소로 시작해야 한다. 폴더 자체와 같은 경로는 파일로 받지 않는다. 접두사만 같은 형제 폴더, 다른 드라이브/공유, `..`로 밖에 도달하는 경로는 거절한다.
- 비교는 ASCII 대소문자만 무시한다. 비 ASCII 글자는 그대로 비교한다. Win32에서 다르게 정리될 수 있는 끝의 점/공백, 제어문자, 콜론·와일드카드 등의 구성요소는 거절한다.
- 예약 장치 이름 CON, PRN, AUX, NUL, COM1~9, LPT1~9, COM/LPT 뒤 위첨자 ¹·²·³를 `DevicePath`로 거절한다. 대소문자 차이, 확장자가 붙은 이름, 디렉터리 위치도 포함한다. 예를 들어 작업 폴더 안의 `NUL`, `sub/nul`, `NUL.csv`도 보내지 않는다. 근거는 Microsoft [파일 이름 규칙](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file#naming-conventions)이며 확장자 앞 공백까지 거절하는 것은 보수적인 Studio 선택이다. T027 리뷰의 이 PC에서 NUL이 장치로 변한 관측을 모든 Windows API의 변환 규칙으로 일반화하지 않는다. 검사 path와 실행 script 모두 같은 `inspect_path` 판정을 쓴다.
- 이 판정은 symlink/junction, 8.3 이름, 실제 디스크의 대소문자·Unicode 동등성, 파일의 존재·종류·저장 상태를 확인하지 않는다. 물리적 경계의 보안 보장이 아니다. 호출자가 열린 작업 폴더와 실제 저장 파일의 대응을 책임진다.

송신에는 비교용으로 정리한 경로를 쓰지 않는다. **호출자가 준 절대 경로에서 역슬래시만 슬래시로 바꾼 글자**를 `{"path": "..."}` 한 인자에 넣는다(HC-210). 한글·공백·숫자·`.`·`..` 표기를 더 고치지 않는다. 원래 PathBuf와 송신 문자열을 둘 다 요청 기록에 남긴다. 파일 내용은 읽거나 보내지 않는다.

### 9.3 결과와 원문

`InspectResponse`는 `request`, `outcome`, 원래 `Message`, `contracts`를 갖는다. `InspectRecord`에는 원래 파일 경로, 송신 경로 문자열, 작업 폴더, 협상된 MCP 개정, 선택한 도구 객체 원문이 있다. 모델 계층은 **요청할 때의 파일·저장 바이트·revision**과 이 future를 함께 보관해 결과의 현재/낡음을 결정한다(문서 02 §5 L87, I3). 이 모듈이 revision을 추정하지 않는다.

`InspectRecord::finish`는 실제 호출에도 쓰는 처리 표면이며 `Result<Message, McpError>`를 받아 원문과 요청을 묶는다. `Inspection::decode(&Message)`는 프로세스 없이 domain 부분만 읽는 fixture 표면이다. 실제 호출에서는 먼저 접점 10의 MCP 검증을 통과한다. 도구 결과의 모르는 필드와 `structuredContent`, envelope의 모르는 필드는 `Message` 원문에 그대로 있다.

| `InspectOutcome` | 의미 |
|---|---|
| `Inspection` | 유효한 `ok:true`의 검사 보고. 판정 아님. |
| `Envelope { code, message }` | 유효한 `ok:false`. busy나 모르는 code를 바꾸지 않는다. |
| `ToolFailure { envelope }` | `isError:true`가 우선한다. 안의 envelope은 `Ok(Inspection)` 또는 `Err(ErrorKind)`로 보존한다. error envelope이면 code/message도 여기에 있고, envelope가 없거나 깨졌으면 그 해석 오류가 함께 있다. |
| `Invalid(ErrorKind)` | HC-207~211의 위치·JSON·schema·타입·겹친 키 오류. 필드 경로와 발췌가 붙는다. |
| `Mcp(McpError)` | 접점 10의 `Rejected`, `NoResponse`, `Transport`, `InvalidResult` 등을 그대로 보존한다. 원래 응답·형태 오류 종류·필드 경로를 domain 오류로 바꾸지 않는다. |

envelope 자리는 `content` 배열의 단 하나인 `type:"text"` 객체의 `text` 문자열이다. 문자열은 JSON 문서 하나여야 한다. structuredContent에서 대신 찾지 않는다(HC-207). envelope은 기존 조회와 같은 함수로 읽는다. schema_version은 정확한 정수 토큰 `1`만, ok는 boolean만 받고, true이면 data 필수/error 금지, false이면 error 필수/data 금지다. code/message는 문자열이다(HC-208·200).

MCP 층이 읽는 결과 객체·content 객체의 겹친 키는 접점 10에서 `InvalidResult(DuplicateKey)`가 된다. 이 모듈이 읽는 envelope/data/error/위치 객체와 properties의 겹친 키는 기존 `hbs_rpc::object_fields`로 거절한다. 모르는 키도 바로 그 객체에서 겹치면 오류다. 원문 그대로 넘기는 값의 안쪽은 읽지 않는다. 별도의 중복 키 판독기나 조회 전용 호환 분기는 없다.

유효한 data는 `Inspection`이다.

| 값 | 계약 |
|---|---|
| `errors: Vec<InspectDiagnostic>` | 필수 배열의 순서와 중복을 유지한다. Text는 글자 그대로, Location은 아래 원문과 알려진 선택 값을 가진다. 각 항목의 `source()`는 `hilbench 검사(inspect)`다. |
| `InspectLocation` | 원소 전체 `raw`, 선택 `message`, 선택 `line` 정수 토큰, 선택 `tc`/`sequence` 정수 토큰 또는 문자열, 선택 `command` 문자열. 필수 키는 없다. message가 없으면 표시 내용은 원소 원문이다. |
| `InspectTruncation` | `Truncated` / `NotTruncated` / `Unknown`. truncated가 없으면 Unknown이다. false여도 검사 범위가 완전하다는 뜻은 아니다. |
| `command_samples` | 선택 원문 JSON. 제한된 샘플일 뿐이고 해석하지 않는다(HC-087). |
| `scope`, `build`, `limitation()` | 항상 LimitedStatic, NotProvided. “제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다. Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다.”라는 한계를 갖는다(HC-086, Q-17). |

알려진 키의 null과 다른 타입은 오류다. 오류 원소가 문자열/객체가 아니어도 전체 검사 결과가 형태 오류이며, 원소 index가 든 필드 경로와 해당 원소의 앞 512바이트 발췌가 붙는다. 앞부분만 성공으로 내거나 오류 원소를 버리지 않는다. 원문 응답은 접점 10의 한 줄 한도(256 KiB) 안에서 통째로 유지한다. 목록은 접점 10의 페이지·바이트·도구 한도를 따른다. 큰 입력에 비례하는 무한 큐나 별도 설정은 없다.

검사가 쓰는 `ShapeProblem`의 전체 정의는 4절이다. 특히 line 타입 오류는 `ExpectedInteger`, tc/sequence 타입 오류는 `ExpectedStringOrInteger`, 오류 원소 타입은 `ExpectedStringOrObject`, content 개수·종류는 `ExpectedSingleText`로 구분한다. 각각 유효한 envelope을 가진 text 원소 둘도 `ExpectedSingleText`다. 이 네 종류와 원소 두 개 거절은 `two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit` 시험으로 고정한다.

### 9.4 위치를 행 찾기에 넘기기

P4가 알리는 원본 행 값은 16절의 별도 읽기 결과로 제공한다. 기존 `line`과 아래 참조는 그대로다.

`InspectLocation::row_reference()`는 `(Option<&str>, Option<&str>, Option<&str>)`, 즉 TC#/Sequence/명령 이름이다. 정수는 큰 수나 `-0`도 JSON의 숫자 글자 그대로이고, 문자열은 JSON 인용만 해제한 값이다. 공백·0 접두사·이름의 의미를 고치지 않는다. TC#와 Sequence가 모두 있으면 모델 계층이 접점 1의 `ExternalReference { tc, sequence, command }`로 넘길 수 있다. 하나라도 없으면 빈 문자열/0으로 만들지 않고 위치 부족으로 표시한다. `hbs_hilbench`는 `hbs_doc`에 의존하지 않으며 실제 행 찾기는 하지 않는다.

line도 원문 정수 토큰이지만 번호의 기준이 미정이므로 행 이동에 쓰지 않는다(HC-166, Q-15). 메시지의 글자에서 위치를 추출하지 않는다. 찾은 결과가 모호하면 모델 계층이 후보를 표시하며 첫 행을 고르는 일도 이 모듈은 하지 않는다.

### 9.5 미검증 근거와 시험

`InspectResponse`, 검사 호출의 `Unavailable`, `InspectOutcome::contracts()`와 `Feature::Inspect.contracts()`는 아래 검사 근거 목록을 준다. 프로세스 없는 해석 표면도 결과 종류마다 이 목록을 제공한다. `SessionRequest`, `SessionReady`, 연결·준비의 `Unavailable`는 아래 목록과 10.6절 job 목록의 합집합을 HC ID 순서로 준다. 문서 명시도 실제 연동 확인을 뜻하지 않는다.

- DocumentedUnverified: HC-005, HC-077, HC-082, HC-085, HC-086, HC-087, HC-088, HC-095, HC-102, HC-103, HC-107, HC-109.
- AssumedUnverified: HC-163, HC-164, HC-166, HC-167, HC-192, HC-193, HC-196, HC-200, HC-207, HC-208, HC-209, HC-210, HC-211, HC-212.

제품 연동 문자열은 계속 `src/wire.rs` 한 곳이다. HC-211에서 위치 `tc` 키가 바뀌면 그 파일의 `TC` 상수 한 줄과 독립 fixture/기대값을 수정한다. 공개 `InspectLocation.tc`나 행 찾기 접점은 wire 키 이름에 의존하지 않는다.

fixture의 근거는 `fixtures/inspect-README.md`, 결과 해석·속성 시험은 `tests/inspect_decode.rs`, 연결·ping·수신 기록 시험은 `src/inspect_tests.rs`에 있다. 실제 argv의 끝에서 끝까지 실행 시험은 T030이며 이 작업은 argv 구성을 프로세스 없이 확인한다. 가짜 서버는 libtest argv로 자기 시험 실행 파일만 다시 띄운다. 새 제품 실행 파일·환경 분기·설정은 없다.

### 9.6 호출자가 가정하면 안 되는 것

- 빈 errors가 통과, ok가 TC 판정, false truncated가 완전한 검사라는 가정. 모두 제한된 검사 보고다.
- 이 모듈이 파일을 저장하거나 저장 여부·존재·물리적 포함 관계를 확인한다는 가정. 저장 상태와 revision은 모델 계층의 책임이다.
- 줄 번호로 행을 찾을 수 있다는 가정. 원문 보존만 하며 기준은 미정이다.
- 도구 목록이 세션 동안 불변이라는 가정. 시작 시점의 스냅샷이며 변경 알림을 받고도 자동 재나열하지 않는다.
- 검사가 반드시 끝나고 세션 close도 반드시 끝난다는 가정. 타이머·강제 종료가 없고, 사건 스트림도 호출자가 계속 구동해야 한다.
- future를 버리면 원격 검사도 취소된다는 가정. 이미 보낸 요청을 취소·재전송하지 않는다.
- 대역 통과나 연결 성공이 실제 hilbench의 연동 확인이라는 가정. 모든 위 근거는 미검증이다.

## 10. MCP job 수명과 진행 (T036 제안)

mock 실행 하나의 시작, job 하나의 조회 한 번, 취소 요청 한 번을 다룬다. 같은 세션의 terminal job 결과 요약은 11절이다. 파일 읽기, hardware·Batch 실행, 준비·Flash 인자는 이 표면에 없다. 시작 입력 확정, 실행 복사본·revision 연결, 결과 불명과 job_id 보관, 새 실행 차단, 조회 반복·간격, 관찰 멈춤과 재연결은 호출하는 모델 계층의 책임이다. 타이머·스레드·자동 재시도·자동 재연결은 없다. 실제 hilbench 연동은 **미검증**이다.

### 10.1 준비, 기능별 도구와 사용 불가

9.1절의 `SessionRequest` → connect → prepare 순서로 작업 폴더당 세션 하나를 연다. 검사와 job이 같은 MCP 연결, ServerInfo, 도구 목록을 공유한다. 도구 목록은 한 번 얻고 기능마다 이름이 정확히 같은 도구 하나, 보내는 키의 properties 존재, required의 알려진 키 여부를 확인한다(HC-209·216). 속성의 내부 JSON Schema는 검증하거나 타입을 추론하지 않는다.

| 기능 / SessionReady 필드 | 도구 | 항상 보내는 키 | 추가로 아는 선택 키 |
|---|---|---|---|
| 검사 / inspect | hilbench_inspect_script | path | 없음 |
| 시작 / start | hilbench_start_run | script, mode | bench_config, elf_path, report |
| 조회 / get | hilbench_get_job | job_id | 없음 |
| 취소 / cancel | hilbench_cancel_job | job_id | 없음 |

같은 이름의 도구가 둘이면 `AmbiguousTool`, 없으면 `ToolAbsent`, 필요한 property가 없으면 `ArgumentAbsent(key)`, 모르는 required가 있으면 `UnsupportedRequired(keys)`다. 이 모듈이 읽는 properties 객체의 중복은 Shape이고, 접점 10이 읽는 목록·descriptor·inputSchema의 중복은 준비 전체의 Mcp(InvalidResult)다. 사용 불가 기능을 다른 도구나 CLI로 대신하지 않는다.

시작의 세 선택 키는 **호출 시 실제 입력**으로 검사한다. 주어진 키가 properties에 없으면 버리지 않고 `ArgumentAbsent`, required에 있지만 입력이 없으면 `MissingRequired(keys)`로 보내기 전에 거절한다. required가 생략되거나 비었어도 항상 키는 보낸다. 부재/null/타입 오류를 정상 기본값으로 바꾸지 않는다.

`Unavailable`에는 `reason`, 작업 폴더, 검사·시작 경로 검증 시 `requested_path`, 받은 목록 전체(있는 경우), 근거 목록이 있다. 실행 파일 누락, 작업 폴더 경로 문제, 접점 10 실행 오류, 초기화·나열 오류, 준비 전·중복 준비, 파일 경로 문제, schema 문제도 각각 `UnavailableReason`으로 구분한다. 개별 도구가 없어도 다른 기능을 쓸 수 있으며, 모두 없어도 ready와 stdin은 유지된다. 초기화·나열 실패면 ready는 없고 stdin을 닫는다. 호출자가 close로 종료 대기까지 회수한다.

### 10.2 시작 입력과 세 결과

`MockRun { script, bench_config: Option<PathBuf>, elf_path: Option<PathBuf>, report: Option<String> }`의 모든 제공 값은 호출자가 명시적으로 확정한 값이어야 한다(문서 04 §3 L40·§4 L59, HB-6). `Session::start_mock(input)`는 동기적으로 검증 후 한 요청을 큐에 넣고 `JobPending<StartRecord, StartOutcome>`를 반환한다. 이 표면에는 hardware를 선택하는 mode 인자가 없으며 항상 `mode:"mock"`이다(HC-169·217).

script는 9.2절의 절대 경로·작업 폴더 포함 판정과 송신 표기를 그대로 쓴다. bench_config·elf_path는 같은 절대 경로 표기 검사를 거치되 작업 폴더 밖이어도 허용한다(문서 04 §4 L53~54의 예, 매니저 결정 3). 이 둘도 역슬래시만 슬래시로 바꾼다. report는 주어진 문자열 그대로다. 선택값이 없으면 키를 보내지 않으며 예시값을 기본값으로 쓰지 않는다. 준비 전·기능 사용 불가·잘못된 경로·인자 schema 문제는 요청을 보내지 않는 Unavailable이다. 큐에 넣으려 할 때 발생하는 MCP 전송 거절은 아래 결과 불명으로 보수적으로 남는다.

| StartOutcome | 뜻 |
|---|---|
| `Started(StartedJob)` | 유효한 ok:true의 data 객체에서 필수 문자열 job_id와 status를 읽었다. `id`, `status`와 data 전체 원문을 보관한다. 요청 수락이며 TC PASS가 아니다 |
| `NotStarted(JobRejection)` | 형태가 맞는 ok:false envelope의 code/message. `is_busy()`는 정확한 busy만 식별하며 모르는 code도 원문 그대로다 |
| `Unknown(JobFailure)` | 그 밖의 모든 경우. NoResponse, JSON-RPC 거절, 결과 객체·envelope·data 형태 오류, job_id 누락, envelope 없는 isError, isError와 ok:true 등을 포함한다. 실행이 이미 시작됐을 수 있다 |

HC-219에 따라 `isError:true`여도 형태가 맞는 ok:false envelope이 있으면 NotStarted다. `isError:true`와 ok:true는 도구 실패 증거로 남으며 Started가 아니다. 검사·조회·취소는 HC-207의 도구 실패 우선 규칙을 유지한다. 이 차이는 시작의 중복 실행 방지용 세 갈래 규칙이며 파서의 관대한 fallback이 아니다.

`StartRecord`는 원래 MockRun, 실제 송신 script 문자열, `JobRecord`를 가진다. JobRecord에는 기능, workspace, 협상 개정, 도구 객체 원문, 실제 arguments JSON이 있다. `JobResponse`는 request/outcome/원래 Message/contracts를 묶는다. MCP 오류이면 Message 대신 McpError 내부의 원래 응답을 확인한다. 응답을 얻지 못했으면 없는 그대로다. 모델 계층은 Unknown과 이 기록을 보관하고 해소 전 새 실행을 막아야 한다(I7, 문서 04 §5 L78). 이 모듈은 실패 뒤 시작을 다시 보내지 않는다.

### 10.3 조회, 상태, 종료 코드와 진행

P4의 진행 줄 번호와 해시는 16절에서 capability에 따라 읽는다. 아래 슬롯 참조를 보완하거나 바꾸지 않는다.

`Session::get_job(JobId)`는 `{"job_id": <보관한 문자열 그대로>}`로 한 번만 호출하며 `JobPending<JobRecord, GetJobOutcome>`를 준다(HC-220). 반복과 간격은 호출자의 일이다.

| GetJobOutcome | 뜻 |
|---|---|
| `Snapshot(JobSnapshot)` | 유효한 ok:true의 data. status는 필수 문자열, job_id는 선택 문자열이며 있으면 요청과 같아야 한다 |
| `NotFound(JobRejection)` | 유효한 ok:false의 unknown_job 또는 not_found. job 완료나 TC 실패로 바꾸지 않는다 |
| `Envelope(JobRejection)` | 그 밖의 ok:false code/message 원문 |
| `Failed(JobFailure)` | 형태 오류, 도구 실패, JSON-RPC 거절, 응답 없이 연결 끝남 등을 세부 종류와 원문 증거로 유지 |

`JobStatus { raw, state }`는 원래 문자열과 `JobState`를 함께 보관한다. queued/running/cancelling만 active, passed/failed/error/cancelled만 terminal이다(문서 04 §5 L75, HC-096). 다른 값은 Unknown이며 `is_active()`와 `is_terminal()` 둘 다 false다. 빈 문자열도 Unknown으로 보관한다. 모르는 상태의 job을 끝난 것으로 단정하지 말고 모델 계층에서 조회를 이어 간다(HC-220). terminal의 passed도 TC 결과 판정은 아니다.

`JobSnapshot.observed_exit_code`는 선택 정수의 원래 토큰이다. 큰 정수나 -0도 고치지 않으며 bench의 0/1/2/4 의미를 붙이지 않는다. terminal이 아닌 상태에도 제공되면 관측값으로 남기되 `terminal_exit_code()`는 None이다. terminal이어도 종료 코드가 없으면 None이다. 선택 error는 원문 JSON으로, 모르는 data 키는 data 전체 원문으로 보관한다. 알려진 키의 null은 형태 오류다(HC-196·220).

`JobProgress`는 같은 조회 data의 선택 필드다(HC-221).

| 값 | 표현과 의미 |
|---|---|
| progress | `Option<String>`의 JSON 숫자 토큰. 100, 지수·소수·큰 수의 글자를 그대로 보관하며 완료로 해석하지 않는다 |
| phase | 선택 문자열 원문. reporting도 완료가 아니다 |
| sequence | 선택 RawJson. 기록 순번이며 타입을 추가로 가정하지 않고 위치로 쓰지 않는다 |
| current_tc, current_sequence | 각각 선택 문자열 또는 정수 토큰. 문자열은 인용만 풀고 정수는 원래 숫자 글자 그대로 |
| row_reference() | 둘 다 있을 때만 `Some((tc, sequence))`. 하나라도 없으면 None. 원래 빈 문자열은 보존하지만 부재를 빈 값이나 0으로 채우지 않는다 |

행 찾기는 모델 계층이 접점 1에 맡긴다. 이 값은 슬롯 위치이며 명령 단위 실행 사건이 아니다(문서 03 §6, 문서 04 §5 L79~80). 진행 필드 없는 terminal 응답에도 100이나 reporting을 생성하지 않는다. 계획·실제 위치·실측은 구분해야 한다.

### 10.4 취소, 보관과 재연결

`Session::cancel_job(JobId)`도 job_id 인자 하나를 한 번만 보내고 `JobPending<JobRecord, CancelOutcome>`를 준다(HC-165·222).

- `Accepted { data }`: ok:true의 data 원문. **취소 요청 수락**일 뿐 취소 완료가 아니다(문서 04 §5 L77). 어떤 terminal로 끝나는지는 후속 조회로 확인한다.
- `Rejected(JobRejection)`: ok:false의 code/message 원문. unknown_job 등도 그대로다.
- `Unknown(JobFailure)`: 응답 없음, JSON-RPC 오류, 형태 오류, 도구 실패. “취소 요청의 결과 불명”이며 StartOutcome::Unknown과 별도 타입이다. 다시 보내지 않고 이미 보관한 job_id로 조회한다. 이것만으로 새 실행 차단을 요구하는 것은 아니다(HC-222).

`JobId::as_str()`은 저장 가능한 UTF-8 문자열을 그대로 빌려주고, `JobId::from_saved(String)`은 바이트를 고치지 않고 복원한다. trim·빈 값 거절·식별자 문법 추측은 없다. JSON 송신 때 필요한 인용만 하므로 한글·공백·따옴표·빈 문자열도 같은 값으로 다시 보낸다.

재연결은 호출자가 기존 세션을 close한 뒤 **같은 workspace**로 SessionRequest/connect/prepare를 다시 수행하고 저장했던 JobId로 get_job을 호출한다(HC-097·168). close는 stdin 닫기와 종료 대기이며 강제 종료가 없다. 연결 종료는 worker나 job의 종료 증거가 아니고, 미응답 조회는 Mcp(NoResponse)다. state-dir 위치·보관 기간·실제 재조회 가능 여부는 미검증이다.

### 10.5 사건 구동, 엄격한 해석과 수명

job의 future를 기다리는 동안에도 **McpEvents를 계속 구동**해야 한다. 9.1절과 같은 요구다. 시험의 `drive`는 응답 future와 사건 스트림을 함께 poll하며, 가짜 서버가 초기화·도구 응답 전에 보낸 ping에 실제 답을 받아야 다음 응답을 준다. 제품에 실행기를 추가하지 않는다.

각 job 메서드는 호출 즉시 최대 한 번 큐에 넣는다. 반환 future는 세션을 빌리지 않으므로 close나 다른 조작과 함께 구동할 수 있다. future를 버려도 이미 보낸 요청을 취소·재전송하지 않는다. 세션은 응답과 회수가 끝날 때까지 호출자가 소유해야 한다. 응답 없는 도구, EOF를 무시하는 서버에는 시간 상한이 없다.

carrier/envelope 읽기는 9.3절과 같은 함수다(HC-215). structuredContent로 대신 읽지 않으며 content 원소가 둘이면 둘 다 유효한 envelope이어도 거절한다. 중복 키를 읽는 함수도 같은 `hbs_rpc::object_fields`다. JobFailure::Invalid는 ErrorKind를, ToolFailure는 envelope의 data 원문 또는 envelope 해석 오류를, Mcp는 접점 10 오류를 보관한다. MCP 결과 객체 중복은 InvalidResult이며 domain 오류로 바꾸지 않는다. 조회·검사와 같은 방식으로 원문은 응답과 오류 내부에 남는다. 취소 data와 error 등 해석하지 않는 값의 내부 중복은 보존한다.

`StartOutcome::decode`, `GetJobOutcome::decode(message, id)`, `CancelOutcome::decode`는 실제 호출과 같은 domain 해석 함수다. 유효한 MCP 결과 Message를 받는 프로세스 없는 시험 표면이며, 실제 호출이 수행하는 접점 10 검증·한도를 대신하지 않는다. live 메시지는 접점 10의 256 KiB 줄 한도와 목록 한도를 따른다. 원문/구조 복제는 응답 크기에 선형이며 임의 깊이 전체를 재귀 복제하지 않는다.

### 10.6 미검증 근거와 fixture

job 성공·실패 outcome의 contracts(), JobFailure::contracts(), JobResponse.contracts, job 호출의 Unavailable, Feature::Start/Get/Cancel.contracts()는 다음 목록을 준다. 연결·준비의 근거는 이 목록과 9.5절 검사의 합집합이다.

- DocumentedUnverified: HC-005, HC-077, HC-082, HC-089, HC-090, HC-092, HC-094, HC-095, HC-096, HC-097, HC-098, HC-099, HC-100, HC-101, HC-102, HC-103, HC-107, HC-108.
- AssumedUnverified: HC-163, HC-165, HC-167, HC-168, HC-169, HC-170, HC-171, HC-173, HC-192, HC-193, HC-196, HC-200, HC-207, HC-208, HC-209, HC-210, HC-212, HC-215, HC-216, HC-217, HC-218, HC-219, HC-220, HC-221, HC-222.

`fixtures/job-README.md`와 job-tools/start/running/busy.json은 상대 트랙이 쓸 손으로 쓴 예다. `tests/job_decode.rs`는 상태·진행·오류·작은 임의 입력의 해석 시험, `src/job_tests.rs`는 `src/inspect_tests.rs`의 test-only peer를 사용한 수명·기능별 거절·송신 기록 시험이다. 기록은 자기 worktree의 target/inspect-tests 아래에만 남는다. 대역 패키지나 실제 hilbench에서 수집한 응답이 아니다.

연동 문자열은 `src/wire.rs` 한 모듈이다. 예를 들어 HC-220의 exit_code 키 변경은 `EXIT_CODE` 상수와 독립 fixture/기대값을 바꾸면 된다. 공개 observed_exit_code 필드나 호출자의 타입을 wire 철자에 맞춰 바꿀 필요가 없다.

호출자가 가정하면 안 되는 것:

- ok:true 또는 상태 passed가 TC PASS다.
- progress=100 또는 reporting이면 완료다.
- 이 모듈이 job 조회를 반복하거나 실패한 시작·취소를 재전송한다.
- 시작 결과 불명이면 실행되지 않았다.
- 연결이 끊기면 job도 끝났다.
- 취소 요청이 수락되면 취소가 완료됐다.
- 모르는 상태는 terminal이거나 active다.
- 대역 통과 또는 연결 성공이 실제 hilbench 연동 확인이다.

## 11. MCP 결과 요약 (T041 제안)

문서 04 §3 L41~42와 문서 05 §5 L68~73의 순서대로 기존 job 조회를 먼저 받고 terminal을 확인한 뒤 SUMMARY 하나를 요청한다. 이 표면은 **MCP mock 결과**를 다루며 실장비 결과가 아니다(문서 05 §4). 실제 hilbench의 인자와 응답 형태는 HC-215·216·223·224의 **연동 미검증** 가정이다. 종합 판정, 실행 상태와 화면 표시는 모델 계층이 맡는다. 이 모듈은 SUMMARY의 사실과 완전한 결과로 볼 수 없는 이유만 낸다.

### 11.1 더한 표면과 호출 순서

| 표면 | 계약 |
|---|---|
| `Feature::Summary` | 기존 Inspect/Start/Get/Cancel에 더한 결과 요약 기능. `contracts()`는 아래 근거 목록 |
| `SessionReady.summary` | 기존 네 기능에 더한 `Result<RawJson, UnavailableReason>`. 준비 시 같은 도구 목록에서 독립적으로 확인 |
| `SessionReady.summary_contracts` | 준비 결과만으로도 요약의 사용 가능/불가 판정 근거를 얻는 결과 요약 근거 목록. `summary`가 오류여도 동일한 목록 |
| `Session::result_summary(&JobSnapshot)` | 호출자가 이미 받은 조회 snapshot을 참조한다. terminal이 아니면 보내기 전에 `UnavailableReason::JobNotTerminal(JobStatus)`. active 셋과 Unknown 모두 거절하며 원래 상태를 유지 |
| 반환 `JobPending<SummaryRecord, SummaryOutcome>` | terminal이면 즉시 결과 요약 하나만 큐에 넣는다. 추가 조회·재전송·다른 도구·CLI·파일 읽기는 없음 |
| `SummaryRecord` | `call: JobRecord`에 workspace, 협상 개정, 선택 도구와 실제 arguments 원문을, `observed_job`에 요청 근거인 조회 snapshot을 보관 |
| `JobResponse<SummaryRecord, SummaryOutcome>` | 요청 기록, 결과 갈래, 원래 Message, 결과 요약 근거 목록. MCP 오류의 원문 응답은 원래 McpError 안에 남음 |
| `SummaryRecord::finish(Result<Message, McpError>)` | 실제 요청과 동일한 결과 묶기. `SummaryOutcome::decode(&Message, &JobSnapshot)`는 프로세스 없는 domain 시험 표면 |

사용 순서는 9절의 connect/prepare → `get_job` → `GetJobOutcome::Snapshot`과 terminal 확인 → `result_summary(&snapshot)` → 결과/원문/근거 표시다. 같은 workspace에서 받은 해당 job의 조회를 넘기는 것은 호출자의 책임이다. 시작 응답은 `JobSnapshot`이 아니므로 이 요청의 입력으로 쓰지 않는다. 공개 decode는 domain 응답 해석용이며 live 호출의 terminal 선검사나 접점 10의 MCP 검증·줄 한도를 대신하지 않는다.

`hilbench_result_summary`라는 이름의 도구가 정확히 하나, `inputSchema.properties`에 `job_id`, `required`에 `job_id` 이외의 키가 없어야 한다(HC-216). 각각 부재/중복/인자 없음/모르는 필수 인자는 `ToolAbsent`/`AmbiguousTool`/`ArgumentAbsent`/`UnsupportedRequired`로 구분한다. 읽는 properties의 중복은 Shape다. 사용 불가에는 목록 원문과 요약 근거가 붙는다. 이 기능의 문제로 검사·시작·조회·취소나 stdin을 닫지 않는다. 9.1절의 네 기능에 이 다섯 번째 기능을 더하며, 다섯 기능 모두 사용 불가여도 준비한 세션은 유지한다.

송신 인자는 `{"job_id": <snapshot.id의 보관 문자열 그대로>}` 하나뿐이다(HC-223). result_dir를 넣거나 경로를 조립하지 않는다. 비정상 종료 코드를 포함해 관측 snapshot을 그대로 보관하고 의미를 붙이지 않는다(HC-220, HC-111 미적용). 요약과 조회는 서로를 수정하지 않는다. 9.1·10.5절처럼 요청/응답/유휴/종료 중 McpEvents를 계속 구동한다. future 포기는 취소가 아니고, 제품에 타이머·자동 재시도·재연결은 없다.

### 11.2 결과 갈래와 엄격한 해석

| `SummaryOutcome` | 의미 |
|---|---|
| `Summary(Box<ResultSummary>)` | 유효한 ok:true와 SUMMARY 객체. 완료·통과 판정이 아님 |
| `NotFound(JobRejection)` | ok:false의 unknown_job 또는 not_found. job을 찾지 못함이며 완료/실패로 바꾸지 않음(HC-107) |
| `Envelope(JobRejection)` | 나머지 ok:false의 원래 code/message. 모르는 code 포함 |
| `Failed(JobFailure)` | Invalid의 형태 오류, ToolFailure의 isError, Mcp의 JSON-RPC 오류/연결 종료/잘못된 MCP 결과를 구분. 원문·필드 경로·세부 원인은 기존 타입 그대로 |

carrier/envelope은 9.3·10.5절과 같은 함수로 읽는다(HC-215). isError가 참이면 NotFound조차 도구 실패 안의 증거이며 요약으로 내지 않는다. 구조화 결과를 대신 읽거나 깨진 일부 필드로 요약을 만들지 않는다. 모든 알려진 키의 null·타입 오류, 읽는 객체(`data`, `run`, `files`, 각 파일 값)의 escape를 푼 중복 키는 **요약 전체** 형태 오류다(결정 D). 알려지지 않은 키도 읽는 객체에서 중복이면 오류다. 원문은 Message 및 오류 발췌에 남는다. 읽지 않는 값의 내부 중복·큰 수·소수·지수·문자열 escape·한글·BMP 밖 글자는 원문 그대로 둔다.

### 11.3 SUMMARY 사실

`ResultSummary`는 원래 `observed_job`, `facts: SummaryFacts`, `limitations`, `unavailable`를 갖는다. 다음 값은 모두 선택이며 `None`은 **제공 안 됨**이다. 제공된 빈 객체·배열과 구별한다.

| HC-224 키 | 공개 값과 읽기 |
|---|---|
| run | `Option<SummaryRun>` 객체. `raw`는 객체 전체 원문 |
| run.passed | `SummaryRun.passed: Option<bool>`, `facts.reported_passed()`. 받은 참/거짓일 뿐 이 모듈의 판정이 아님 |
| test_cases | `Option<Vec<RawJson>>`. 원소의 모양·상태를 추정하지 않고 순서·중복·원문 보존. `executed_tc_count()`는 제공된 배열 길이만 Some, 부재는 None |
| command_results | `Option<RawJson>`. null은 오류이며 그 외 타입은 가정하지 않음. TC 수에 섞거나 보완하지 않음(HC-120) |
| reporting_complete | `Option<bool>` |
| warnings | `Option<Vec<RawJson>>`. 원소 해석 없이 순서·원문 보존 |
| files | `Option<BTreeMap<String, SummaryFile>>`. 키는 불투명한 이름, 값은 객체. `exists: Option<bool>`과 `raw`로 존재 여부와 다른 키의 원문을 보존. exists 부재는 모름 |
| 그 밖의 키 | `facts.data` 전체 원문. run/file의 추가 키는 각각 raw에도 있음. 도구·이미지 식별 정보나 준비 실패의 키를 새로 가정하지 않음 |

### 11.4 완전한 결과로 볼 수 없는 이유와 얻을 수 없는 자료

`SummaryLimitation`은 다음 경우를 각각 표현한다(결정 E, HC-112·113·120·121). 이유의 순서는 TC 수, 판정 제공 여부, 보고 완료 여부, 파일 이름순, 경고, job 상태, 자료 종류 순이다. 호출자는 이 순서를 판정 우선순위로 사용하지 않는다.

| 경우 | 값 |
|---|---|
| test_cases가 빈 배열 | `NoExecutedTestCases`: 실행된 TC 없음. 이때만 count가 Some(0) |
| test_cases 부재 | `ExecutedTcCountNotProvided`: 실행 TC 수 제공 안 됨 |
| run 또는 passed 부재 | `VerdictNotProvided`: 판정 제공 안 됨 |
| reporting_complete 거짓 / 부재 | `ReportingIncomplete` / `ReportingCompletenessNotProvided` |
| 파일 exists 거짓 / 부재 | `FileAbsent(name)` / `FileExistenceUnknown(name)` |
| warnings가 비어 있지 않음 | `WarningsPresent`, 원소는 facts.warnings 원문 |
| job 상태가 passed가 아님 | `JobNotPassed(JobStatus)`, failed/error/cancelled 상태와 SUMMARY의 boolean을 모두 그대로 유지 |
| 결과 행·실측 시간·증거 내용 등 | 종류별 `ContentUnavailable(UnavailableContent)` |

빈 data 객체는 TC 수·판정·보고 완료 여부의 세 미제공 이유와 아래 여섯 획득 불가 이유를 갖는다. 거짓인 run.passed는 제공된 사실이며 이 모듈이 종합 실패 판정을 만들지 않는다. job 상태와 boolean이 달라도 한쪽을 고치지 않는다.

`unavailable`는 항상 여섯 `UnavailableContent { kind, reason: NoRetrievalToolAssumed }` 값이다. 종류는 `ResultRows`(RESULT와 실패 행), `Timing`(TIMING과 실측 시간), `Trace`, `Snapshots`, `Blf`, `BatchSummary`다. 각각 **얻을 수 없음 — 받는 도구를 가정하지 않음(HC-216)**이며 같은 값이 limitations에도 들어간다(결정 A). 파일 이름을 이 종류들과 맞추지 않는다. files가 파일 있음/없음을 알려도 내용은 계속 획득 불가다. 실측을 0이나 결과 행을 빈 배열로 만들지 않는다. 호출자가 준 RESULT 바이트 해석기는 15절에 있다. Batch 해석과 디스크 읽기는 없다(결정 B).

### 11.5 근거·검증과 호출자가 가정하면 안 되는 것

SummaryOutcome의 모든 갈래와 그 안의 실패 증거, JobResponse, Feature::Summary, 획득 불가 자료, 요약 호출의 Unavailable에는 결과 요약 근거 목록이 있다. outcome/response/feature/content의 `contracts()` 또는 `contracts`를 사용한다(안의 공용 JobFailure 자체 메서드는 기존 job 공통 목록이다). 목록은 10.6절 job 목록에 DocumentedUnverified HC-091·112~121, AssumedUnverified HC-174·177·223·224를 더한 것이다. 따라서 HC-215·216·223·224와 HC-091·112·113·120·121을 포함하며 Confirmed로 올리지 않는다. 연결·준비의 공용 근거 목록은 기존 검사·job 목록을 유지한다. 준비의 요약 도구 확인도 HC-223의 인자 가정에 기대므로, `SessionReady.summary_contracts`에 결과 요약의 전체 근거 목록을 별도로 제공한다. `summary`의 사용 불가를 표시할 때 이 목록을 함께 사용한다. 다른 네 기능과 준비 전체의 공용 근거는 바뀌지 않는다.

`fixtures/README.md`의 summary-*.json은 독립적으로 손으로 쓴 가짜 자료다. `tests/summary_decode.rs`는 엄격한 해석·원문·누락·작은 입력의 결정성 시험, `src/summary_tests.rs`는 실제 송신 바이트/수·기능별 사용 불가·오류·terminal 차단을 시험한다. 검사 schema 오류 세 경우에도 준비 후 새 조회의 실제 응답으로 stdin이 열린 것을 확인한다. 모든 peer 시험은 T040 감독/대기 상한 아래에서 수행하고 성공 기록은 정리된다. 이 모듈의 새 시험은 실제 hilbench·장비·대역 패키지를 실행하지 않는다. 전체 gate에는 기존 대역 계약 시험도 포함된다.

호출자가 가정하면 안 되는 것:

- ok:true, job 상태 passed, 종료 코드 0, run.passed:true 또는 이 조합이 TC PASS다.
- 이유 목록이 비었으면 PASS다. 현재는 실측을 포함한 획득 불가 이유가 항상 있지만, 앞으로도 빈 목록을 판정으로 쓰지 않는다.
- 실행 TC 수가 제공 안 됨이면 0이다. command_results로 보완해도 된다.
- files의 exists:true면 파일 내용을 얻을 수 있거나 완전한 증거다.
- 이 요약이 실장비 결과다. 이 표면은 MCP mock 결과만 다룬다(문서 05 §4).
- 실제 hilbench의 data가 이 JSON 모양이다. Q-34·37·56과 HC-223·224는 연동 미검증이며 다른 모양은 형태 오류다.

## 12. P11 명령 분류 제안 계약 (T078)

이 절은 앞선 조회 접점에 HC-226~HC-230의 **제안·연동 미검증** 읽기를 더한다.
실제 hilbench가 제안을 받아들였거나 같은 키를 쓴다는 주장이 아니다. 현재 설치본처럼
capability가 없으면 1~8절의 결과와 동일하며 네 의미 필드는 모두 `NotProvided`다.
명령 이름·alias·Params 키·lifecycle·effect·KB 본문으로 값을 추론하지 않는다.

### 12.1 생성과 실패

2절의 생성자 표면은 `KnowledgeSnapshot::new(Capabilities, CatalogReply, KbStatus)
-> Result<KnowledgeSnapshot, Error>`로 바뀐다. 같은 일을 하는 다른 생성자는 없다.
`Query::Catalog`는 HC-199의 기본 필드를 읽고 P11 값은 아직 해석하지 않는다.
`CatalogReply.commands`는 읽기 전용 `commands() -> &[Command]`로 바뀌며, 여기의
네 의미 필드는 미제공이다. 내부에는 명령 원소의 정확한 JSON과 조회 당시 진단을
보관한다. 원소와 명령 목록의 대응이 외부 수정으로 어긋나지 않는다. 원문 보관량은
응답 크기에 비례하고 기존 캡처 상한을 따른다. 스냅샷 생성 뒤 원소 원문은 해제한다.

세 응답을 묶을 때 capability를 확인하고 P11 값을 접점 5의 `Command`에 채운다.
이 단계에서 하나라도 형태가 틀리면 전체 생성이 실패한다. 오류는 기존 `ErrorKind::Shape`로
원소 index를 포함한 경로, 해당 원소 발췌, catalog 조회 당시 stdout/stderr 발췌·잘림·
종료 관측값을 보존한다. 부분 Catalog를 내지 않는다. 오류의 contracts에는 기존 catalog
행과 HC-197·HC-226~HC-230이 붙는다. 생성 실패 때 재조회나 대체 생성은 없다.
T074 공급은 이 실패를 기존 `KnowledgeFailure`의 catalog 조회 실패로 게시하고 지식을
비운다. 실제 오류 검사는 KB status까지 세 응답을 받은 뒤 일어난다.

### 12.2 capability와 값의 이동

`features.command_classification`의 값은 원문 `RawJson`으로 계속 보존한다(HC-197).
HC-226 ②에 따라 객체이며 중복되지 않은 `schema`가 정확한 JSON 정수 토큰 `1`일 때만
읽는다. 부재·잘못된 형태·누락·겹친 schema·모르는 schema는 capabilities 오류가 아니며
P11 키를 읽지 않는다. `1.0`, `1e0`, 문자열 `"1"`을 정수 1로 고치지 않는다.
읽는 객체의 중복 키는 escape를 푼 이름으로 검사한다(HC-196).

| 선택 키 | 접점 5로 옮기는 규칙 | 근거 |
|---|---|---|
| `kind` | 문자열 `action / expect / wait` → `Action / Expect / Wait`; 나머지 문자열은 `Other(원문)` | HC-227 |
| `wait` | 객체의 필수 문자열 `kind`가 `direct` → `Direct`, `conditional` → `Conditional { timeout_param }`. 후자는 필수 문자열 `timeout_param`을 빈 문자열까지 그대로 보존. 다른 kind에서는 timeout_param을 읽지 않음. 그 밖의 kind는 `Other(원문)` | HC-228 |
| `roles` | 객체의 필수 문자열 배열 `items`: `resource_start / resource_stop / context_define / context_reference` → 네 내부 역할. 다른 문자열은 `Other`. 순서·중복 보존. 필수 boolean `complete`는 형태만 확인하고 접점 5에는 옮기지 않음 | HC-229 |
| `evidence` | 문자열 `reception_window / state_capture / stored_result` → `ReceptionWindow / StateCapture / StoredResult`; 다른 문자열은 `Other(원문)` | HC-230 |

키가 없으면 그 필드는 제공 안 됨이다. `kind`, `wait.kind`, `evidence`의 정확한
`"undetermined"`도 제공 안 됨이며 그 이유를 별도로 보관하지 않는다. roles는 결정할 수
없으면 키를 빼는 계약이다. `roles.items`의 `"undetermined"`는 다른 모르는 문자열처럼
`Other`이고, 빈 목록은 제공된 빈 목록이다. null·잘못된 타입·필수 내부 키 누락·읽는
객체의 중복은 형태 오류다. 미지원 capability에서는 이 내부 형태를 검사하지 않는다.
명령 객체 자체의 중복 등 기존 HC-199 검사는 그대로다.

제공된 각 값은 `KnowledgeStatus::Unverified`이며 근거는 기존 catalog 조회 행에
HC-197·HC-226과 해당 키의 행을 더한다. 기존 이름·메타데이터와 `catalog_evidence()`의
기본 조회 근거는 유지한다. 의미 필드의 근거는 해당 `Knowledge::evidence()`에서 읽는다.
역할 목록의 완전함은 계산에 쓰지 않으며 빈 목록을 역할 없음의 증명으로 삼지 않는다.

### 12.3 fixture와 한계

`crates/hbs_hilbench/tests/classification.rs`는 수기 바이트로 capability 부재·미지원
schema·겹친 schema, 네 필드의 알려진/모르는/미제공 값, 오류 원소의 위치·발췌·진단을
검증한다. 공용 `fixtures/classification-*.json`은 T074의 창 없는 공급 실패 시험에도 쓴다.
대역의 `classified` 시나리오와 `fixtures/classified.csv`는 독립적으로 작성했고,
`crates/hbs_hilbench_double/tests/contract.rs`가 실제 대역 조회 → 스냅샷 → Catalog를
검증한다. 문서 03의 계획 계산과 화면은 이 계약 시험의 대상이 아니다.

가정하면 안 되는 것:

- 대역의 분류가 실제 명령의 분류다.
- capability가 없으면 해당 명령에 분류나 역할이 없다. 공급 정보가 없을 뿐이다.
- 미검증 값을 읽었으므로 실제 실행·HW 결과나 시간 의미가 확인됐다.
- `complete:true`를 읽었으므로 현재 접점 5가 역할의 완전함을 계산한다.
- P11의 네 키가 문서 03 §4의 모든 명령별 예외를 표현한다.
- 대역의 계획 시간 화면이 실제 실행 시간과 같다. HC-151~HC-153의 가정도 남아 있다.

## 13. P1 mock 디버그 제안 계약 (T087)

HC-231~235의 **제안·연동 미검증** 표면이다. 실제 hilbench가 이 이름과 형식을
받아들였다는 뜻이 아니다. 문서 04 §1의 capabilities 확인과 기존 MCP 세션 위에
더하며 `hbs_debug`의 live 모델, `hbs_project`의 조율, 화면은 이 접점에 포함하지 않는다.
정지는 슬롯 시작 전 경계이고 명령 이벤트는 관찰이다(P1 2·7절). hardware와 Batch
시작 표면은 없다. capability가 없으면 디버그는 이유와 함께 사용 불가이며 기존
`start_mock`·조회·취소의 송신과 동작은 유지한다. 정식 시작에는 `debug`를 보내지 않는다.

### 13.1 사용 가능 판정

`DebugAvailability::assess(&Capabilities, &ToolList)`와
`Session::debug_availability(&Capabilities)`가 같은 판정을 한다. 후자는 준비한
세션의 목록을 사용한다. capabilities는 호출자가 **같은 실행 대상**에서 CLI로 받은
것이어야 한다. 자동 조회·캐시·버전 추측은 없다. 기존 `Feature` enum은 그대로이며
`DebugFeature::{Start, Continue, Step, Pause, SetBreakpoints, Events}`를 따로 둔다.

`DebugAvailability`에는 capability `raw`, 판정 `result`, 미검증 `contracts`가 있다.
지원이면 `DebugCapability`의 pause_points·modes 전체 글자 목록과 선택 max_pause_ms를
준다. 모르는 목록 원소도 순서대로 보존한다. 사용 불가 이유는 다음과 같다.

| 이유 | 조건 |
|---|---|
| `CapabilityAbsent` | debug_control 키 없음 |
| `UnknownSchema(raw)` | 정수 schema가 정확한 토큰 1이 아님 |
| `Shape(ErrorKind)` | 객체/필수 키/타입/null/읽는 객체의 중복 오류 |
| `SlotStartAbsent` | pause_points에 정확한 slot_start 없음 |
| `MockAbsent` | modes에 정확한 mock 없음 |
| `Tool { feature, reason }` | 해당 이름이 없거나 여러 개, 보낼 property 없음, 모르는 required, schema 형태 오류 |
| `Request(NotPrepared)` | 준비된 세션 목록 없음 |

제어 넷과 이벤트 도구가 정확히 하나씩 있고 시작 도구에 debug property가 있어야
한다. 인자 확인은 기존 HC-216과 같다. 이벤트의 limit·wait_ms property는 실제로
보낼 때 검사한다. 모든 판정에서도 capability 원문과 목록을 보존하고 capability
값이 잘못됐다고 CLI capabilities 전체를 실패로 바꾸지 않는다(HC-197·231).

### 13.2 시작·제어·이벤트 요청

| 표면 | 입력과 결과 |
|---|---|
| `start_debug_mock(&Capabilities, MockRun, DebugOptions)` | 기존 경로·선택 인자 검증 뒤 `pause_on_entry`와 `breakpoints`를 항상 싣는다. `JobPending<DebugStartRecord, StartOutcome>` |
| `debug_control(&Capabilities, JobId, DebugControl)` | Continue(pause_seq), Step(pause_seq, Slot/Tc), Pause, SetBreakpoints(전체 목록) 중 하나. `JobPending<DebugRecord, DebugControlOutcome>` |
| `debug_events(&Capabilities, JobId, DebugEventsRequest)` | after_seq는 필수, limit·wait_ms는 Some일 때만 송신. limit 0은 로컬 오류. `JobPending<DebugRecord, DebugEventsOutcome>` |

각 메서드는 사용할 수 있는지 확인한 뒤 **호출 시 한 번만 큐에 넣는다**. future를
버려도 취소·재전송하지 않는다. 취소는 기존 cancel_job이다. 이 모듈은 타이머,
폴링, 재연결, 상태 적용 여부 판단을 하지 않는다. 9절처럼 준비·응답 대기·종료 중
McpEvents를 계속 구동한다. 응답 없는 호출은 응답 또는 연결 종료까지 대기한다.
호출자는 그 대기 중에도 별도 get_job을 보낼 수 있다. NoResponse가 된 뒤에는
호출자가 필요에 따라 새 세션을 준비해 저장한 job ID로 조회한다. 연결 종료를 job
종료로 해석하거나 시작·제어를 다시 보내지 않는다.

`DebugNumber`는 정수 토큰을 기계 정수 범위로 줄이지 않는다. `new(u64)` 또는
`from_token(&str)`로 생성하고 `as_str()`로 읽는다. 음수·소수·지수는 받지 않으며
번호·경과 시간·순번을 반올림하지 않는다. breakpoint의 순서와 중복은 호출자 값
그대로다. `DebugOptions`에 필드 기본값은 없다.

로컬 실패 `DebugUnavailable`에는 상세 이유, capability 원문, workspace, 도구
목록, 근거가 있다. `DebugRecord`에는 기능, workspace, 협상 개정, 도구와 송신
arguments 원문, 사용 가능 판정이 있다. `DebugStartRecord`는 여기에 원래 MockRun,
DebugOptions, 송신 script를 보관한다. 응답은 기존 JobResponse로 원래 Message와
함께 보관한다. transport 오류의 원문은 McpError 안에 남는다.

### 13.3 결과와 상태

디버그 시작도 `StartOutcome::{Started, NotStarted, Unknown}` 세 결과다.
`StartedJob::debug()`는 data의 선택 debug를 읽으며, StartOutcome 해석 때도 같은
규칙으로 검증하므로 잘못된 debug를 성공으로 통과시키지 않는다. 기존 공개
StartedJob 구성은 유지하며 직접 만든 data도 accessor에서 검증한다.

제어 결과 `DebugControlOutcome`은 `Accepted(Box<DebugAccepted>)`,
`Rejected(DebugRejection)`, `Unknown(JobFailure)`다. 수락에는 받은 status,
필수 debug, data 원문이 있다. 수락은 슬롯 완료를 뜻하지 않는다. 거절에는 원래
code·message와 `StalePause / NotPaused / NotEnabled / UnsupportedMode / Other`가
있다. HC-219처럼 isError와 유효한 ok:false는 거절, isError와 ok:true는 불명이다.
형태 오류·응답 없음·JSON-RPC 실패도 불명이며 수락이나 거절로 바꾸지 않는다.

`JobSnapshot.debug: Option<Box<DebugSnapshot>>`는 HC-234의 선택 값이다.
정식 job에서 부재는 None이다. DebugSnapshot은 schema, state, pause_seq, reason,
next_slot, paused_ms, max_pause_ms, pending_stop, breakpoints, last_event_seq와
객체 원문을 준다. state·reason·pending_stop의 알려진 값은 enum으로, 모르는
문자열은 `Other(원문)`으로 남긴다. 미제공과 모르는 값은 구별한다. next_slot과
받은 breakpoint의 tc·sequence는 HC-234가 정한 정수 토큰 그대로이며, verified는
받은 boolean이다. 읽는 모든 객체의 중복 키는 escape를 푼 이름으로 검사한다.

정지 중 status는 기존 running이다. terminal이면 state·reason·next_slot·pending_stop이
없을 수 있으며 pause_seq는 필수다. 한도 초과의 terminal 종류와 사유 관례는
정하지 않는다. 받은 status와 data 원문을 그대로 보관한다(P1 13절 5).
paused_ms·max_pause_ms는 받은 관측값만이며 시계로 늘리거나 남은 시간을 계산하지 않는다.

### 13.4 이벤트와 근거

`DebugEventsOutcome::{Events, Rejected, Failed}`는 조회 결과, envelope 거절,
형태/도구/transport 오류를 구별한다. `DebugEvents`는 events, last_seq, more,
data 원문이다. 각 `DebugEvent`에는 seq, t_ms, kind, 선택 부가 값 fields,
source_line, 원소 raw가 있다. 알려진 kind는 enum, 모르는 kind는 Other(문자열)다.
HC-235가 부가 값의 타입을 정하지 않으므로 fields는 RawJson으로 보존한다.
source_line 원문 JSON은 그대로 보관한다. P4가 events를 알리는 경우의 타입 검사와 별도 값은 16절을 따른다. 이 모듈은 행에 잇지 않는다.
seq는 after_seq 다음부터 정확히 1씩 늘어야 한다. 누락·중복·역순·간격은 응답 전체
형태 오류다. 큰 정수도 십진 토큰으로 검사하며 수치 변환으로 정밀도를 잃지 않는다.
last_seq와 more는 제공된 값이며 자동 이어 읽기는 하지 않는다.

T091의 `DebugEvent::slot()`은 `Result<DebugEventSlot, DebugEventSlotUnavailable>`을
준다. 성공의 tc·sequence는 각각 `DebugNumber`이며, 둘 다 음 아닌 JSON 정수 토큰인
경우뿐이다. 0과 기계 정수 범위를 넘는 토큰도 그대로 보존한다. 이 판정은 HC-235의
"있으면 P1 7절의 뜻"에 대한 **Studio의 해석**이지 실제 hilbench의 값 타입 확인이 아니다.
키 이름을 찾고 숫자를 해석하는 곳은 wire 모듈뿐이다. accessor는 fields·raw·source_line을
바꾸지 않고, 슬롯이 없어도 이벤트나 페이지를 거절하지 않는다.
기존 decode는 부가 값의 null을 페이지 형태 오류로 거절한다. 이 규칙도 그대로이며,
직접 구성한 DebugEvent에 null 원문을 넣었을 때만 accessor의 InvalidNumber가 된다.

| 없음의 이유 | 뜻 |
|---|---|
| `BothAbsent` | 두 값 모두 미제공 |
| `Missing(DebugSlotComponent::Tc / Sequence)` | 지정한 값이 미제공이고 다른 하나만 있음 |
| `InvalidNumber { component, raw }` | 지정한 값이 음 아닌 정수 토큰이 아님. 문자열·음수·소수·지수·null·다른 JSON 값의 원문을 보존 |

여러 문제가 겹치면 미제공을 먼저, 둘 다 있을 때는 TC 다음 Sequence 순으로 검사해
첫 이유를 준다. 나머지 값도 원래 fields에 남는다. 공용 바이트는
`fixtures/debug-event-slot.json`이며 `tests/debug_decode.rs`의 `event_slot_*` 세 시험이
없음·잘못된 값의 손으로 쓴 응답 바이트를 포함한다.

조회의 보일 이름은 `Query::label() -> &'static str`로 얻는다(T091). Capabilities는
`capabilities`, Catalog는 `catalog`, KbStatus는 `KB status`, KbSearch는 `KB search`,
KbGet은 `KB get`이다. 글자는 wire 모듈이 소유하며 입력 검색어·ID를 이름에 섞지 않는다.
이 표시는 조회의 성공·지원·실제 연동 검증을 뜻하지 않는다.

`DebugControlOutcome::decode`, `DebugEventsOutcome::decode`는 프로세스 없는
시험 표면이다. 기존 start/get decode와 같은 carrier·envelope 검증을 쓴다.
실제 MCP 호출의 프로토콜 검증·줄 한도를 대신하지 않는다. 해석·원문 보관 비용은
입력 크기에 선형이다. `DebugFeature::contracts`, 사용 가능/불가 결과, 새 response와
outcome의 근거는 기존 job 목록에 HC-178·181·197·231~235를 더한다. 이 제안 행들은
기존 ContractStatus의 AssumedUnverified로 노출하며 확인됨으로 승격하지 않는다.
기존 start/get 결과가 debug를 읽거나 debug 내부 형태 오류를 관측한 경우에는
outcome과 response의 근거도 디버그 목록이다. 디버그가 없는 job과 공용 세션 준비의
근거 목록은 기존 그대로다. 공용 JobFailure 자체 메서드는 기존 job 공통 목록이다.

공용 fixture는 `crates/hbs_hilbench/fixtures/debug-README.md`에 있다.
`tests/debug_decode.rs`는 손으로 쓴 바이트, `src/debug_tests.rs`는 송신·포기·ping,
대역 `tests/debug_contract.rs`는 실제 실행 파일의 CLI와 MCP 계약을 검증한다.

호출자가 가정하면 안 되는 것:

- 대역의 정지·이벤트·복구 fixture가 실제 hilbench의 동작이다.
- 경계 정지가 판정에 영향을 주지 않는다.
- paused_ms가 지금 시각까지의 경과이거나 max_pause_ms의 권장값이 정해졌다.
- 이벤트 t_ms와 TIMING이 같은 시계다.
- P4 capability와 같은 바이트의 해시 확인 없이 source_line으로 원문 행을 찾을 수 있다.
- capability와 대역 시험 통과로 실제 연동 또는 HW 결과가 검증됐다.

## 14. 조회 형태 probe (T089)

`hbs_hilbench_probe`는 이 패키지의 별도 콘솔 실행 파일이다. Studio 실행 파일의
설정이나 명령줄 옵션을 늘리지 않는다. 사용법은 `crates/hbs_hilbench/README.md`다.
T089 r2에 따라 CLI의 캡처 통계와 MCP의 메시지 관측을 구별한다. **연동 미검증**이며
가정 대장 16절의 형태 대조 자료일 뿐 동작 확인이나 가정 상태 변경을 수행하지 않는다.
HC-004·005·095·156·162·163·196~204에 의존한다.

### 14.1 호출 표면과 수명

| 표면 | 계약 |
|---|---|
| `probe::ProbeRequest::from_args(impl IntoIterator<Item = OsString>)` | 프로그램 이름을 뺀 정확히 세 인자: 실행 파일, 작업 폴더, 보고 경로. 모두 명시한 절대 경로다. 실제 exe·폴더와 보고 부모를 확인한다. 보고는 작업 폴더 밖이며 기존 파일·폴더·링크를 거절한다. 부모와 작업 폴더의 실경로를 비교한다. |
| `ProbeRequest::run(self).await` | 보고를 `create_new`로 먼저 예약한다. 검증 이후 누군가 같은 파일을 만든 경우도 실행 전에 거절한다. CLI 3회 → 조건부 KB 2회 → MCP 초기화·목록 → cooperative close. 자동 재시도, 도구 호출, 설정·실행·검사는 없다. |
| `probe::ProbeError { operation, kind }` | 로컬 입력·파일 오류. 고정 작업명과 오류 종류만이며 경로·원격 오류 본문이 없다. CLI는 사용법도 출력하고 종료 코드 1을 반환한다. 원격 단계 실패는 보고에 남기며 나머지 단계가 계속된다. |
| `MAX_REPORT_BYTES`, `MAX_SHAPE_DEPTH`, `MAX_ARRAY_SHAPES` | 각각 512 KiB, 16, 16. 설정이나 옵션으로 바꾸지 않는다. |

실행 파일은 인자 처리, probe PID 안내, futures executor 구동과 로컬 오류 표시만 한다.
CLI argv와 MCP 실행 인자는 기존 `wire` 함수로 만든다. KB id는 `KbId::for_command`다.
catalog의 `commands`를 읽을 수 있으면 입력 순서에서 처음으로 중복 없이 문자열 name을
읽은 원소를 고른다. 뒤 원소의 오류나 비정상 종료는 그 이름을 지우지 않는다. 요청
종류별 기존 해석기의 오류는 별도로 남는다. 이름이 없으면 KB 두 단계에
`Skipped / NoCommandName`을 남긴다. 이름을 보고에 복사하지 않는다.

MCP는 기존 `McpClient`의 initialize와 list_tools를 각각 한 번 구동한다. 목록의
페이지 처리는 접점 10 그대로다. `McpEvents`를 응답과 close 대기 중 함께 소비하고,
닫은 뒤 남은 사건도 소비한다. 기존 `Session::prepare`가 일괄 반환하는 초기화·목록을
probe에서는 나누어 받아 초기화 결과부터 저장한다. 접점 10 및 기존 Session의 동작은
바뀌지 않는다. 목록 오류에서는 클라이언트가 오류를 반환하므로 오류 종류만 적고,
공급되지 않은 성공 페이지나 메시지를 만들어 넣지 않는다.

각 외부 대기 전에 끝난 단계들의 JSON을 같은 예약 파일에 쓰고 길이를 정리한 뒤
`sync_data`한다. MCP 응답도 **close를 기다리기 전에** 저장한다. 무응답·종료 지연에는
직전의 완전한 JSON과 대기 위치가 남는다. 시간 제한·강제 종료는 없다. 프로세스 강제
중단·전원 차단·쓰기 실패 순간까지 원자적 갱신을 보장하지 않는다. 쓰기 실패는 즉시
로컬 오류이며, 남아 있던 MCP의 stdin은 소유권 해제로 닫히지만 강제로 종료하지 않는다.

### 14.2 보고 판 1

최상위는 UTF-8 JSON 객체 하나다. 원격 숫자·boolean 값은 복사하지 않고 타입만 남긴다.
종료 코드·길이·개수·중복 표시 등 probe 자체의 관측치는 값으로 적는다.

| 키 | 의미 |
|---|---|
| `probe_report: 1` | 로컬 보고 형식 판 |
| `integration: "Unverified"` | 실제 hilbench 및 동작을 확인했다고 주장하지 않음 |
| `complete`, `active` | 전체 수집 종료 여부와 현재 대기 작업. complete는 각 조회 성공이나 TC PASS가 아니다. |
| `mcp_observation` | `This probe does not observe the entire MCP stream.`라는 고정 안내 |
| `stages` | 순서대로 Capabilities, Catalog, KbStatus, KbGet, KbSearch, McpInitialize, McpListTools(페이지별), McpClose. 연결 실패 때는 McpConnect 오류. |
| `disclosed_names` | 실제 보고에 남은 모든 **응답 유래** 이름의 정렬·중복 제거 목록. 보고 자체의 고정 필드·타입·상태 어휘는 대상이 아니다. |
| `report_size_limited`, `privacy_limited` | 보고 크기 생략, 이름 가림의 포화 또는 불완전한 관측 |
| `mcp_errors`, `omitted_mcp_errors` | 사건에서 받은 오류 종류와 저장 한도 밖 오류 수. 메시지·발췌는 없다. |

CLI 단계에는 `exit_observed`, `exit_code`, `stdout_bytes`, `stdout_complete`,
`stdout_utf8`, `stdout_one_json`, `stderr_empty`, `failure`가 있다. 관측하지 못한
항목은 null이다. exit_observed=true인데 exit_code=null이면 종료는 관측했으나
숫자 코드가 없었다. run 실패의 stdout은 접점 10이 제공한 캡처분으로 한정하고
stdout_complete=false를 적는다. 없는 stdout을 빈 객체로 만들지 않는다.

MCP 응답 단계에는 메시지별 `shape`와 허용한 `metadata`만 있다. 스트림 바이트 수,
줄 끝, 스트림 전체 UTF-8·단일 JSON 여부를 기록하지 않는다. 응답 대신 오류가 오면
기존 오류 종류와 안전한 하위 종류만 적는다. McpClose의 exit_observed와 exit_code는
실제 종료 관측에만 따른다. MCP 응답 원문·에러 발췌·서버 버전은 파일에 저장하지 않는다.

형태 나무는 다음과 같다.

- 스칼라: `{"type":"null|boolean|integer|number|string"}`. true/false는 boolean이다.
  숫자 토큰에 점·e·E가 있으면 number, 그 밖은 integer다. 크기나 부동소수점으로
  변환하지 않는다. 문자열의 값과 길이는 없다.
- 객체: `type: object`, 입력 순서의 `fields` 배열. 원소는 `key`, `duplicate`,
  `shape`다. JSON escape를 푼 키가 앞에서 나왔으면 duplicate=true다. 생략한
  뒤 필드 수는 `omitted_fields`다.
- 배열: `type: array`, 전체 `count`, `variants`의 `{shape,count}` 목록과
  `omitted_elements`. 표시되는 같은 형태는 한 번만 모은다. 생략 수는 형태 수 또는
  노드 한도 때문에 분류하지 못한 원소 수이고 전체 count에서는 빼지 않는다.
- 깊이·노드 한도: `{"omitted":"Depth|Nodes"}`. 크기 예산에서 단계 상세 전체를
  빼면 그 단계의 통계·오류를 유지하고 `details_omitted: "ReportBytes"`를 붙인다.

이름은 `{"literal":"이름"}` 또는 `{"redacted":"이유"}`다. 이유는 StringValue,
NameBytes, PrivacyLimit, IncompleteObservation이다. `metadata.protocol`, 도구의
`tool`, property의 `property`, schema의 `types`와 `required`도 이 이름 표기를 쓴다.
schema의 properties 및 items를 깊이 한도 안에서 읽고 description/default/enum
등의 값을 복사하지 않는다. 제공되지 않은 schema 항목은 만들지 않는다. 잘못된
항목은 종류 오류, 한도는 omitted 또는 omitted_* 개수로 나타낸다.

### 14.3 이름 가림과 한도

모든 유효한 응답의 문자열 값은 나무 생략 부분까지 별도로 훑는다. 그 값과 같은
JSON 키는 글자로 내보내지 않는다. MCP 협상 개정·도구 이름·property 이름·타입·
required 이름은 명시한 예외 위치에서만 공개할 수 있다. 같은 글자가 다른 비공개
값 위치에도 있거나 앞선 CLI 값에 있으면 그 예외 이름도 가린다. 문자열 토큰의
위치로 예외를 구별하며, 같은 글자 전체를 허용하는 방식이 아니다. 나중 응답에서
발견한 값은 기존 단계의 키에도 다시 적용한다. required의 허용된 이름과 같은
일반 형태 나무의 키는 가려져도, schema metadata의 명시적 이름은 남을 수 있다.

값 비교에는 보고에 내보내지 않는 64비트 해시를 쓴다. 충돌은 이름을 추가로 가리는
방향뿐이다. 8,192개에 닿으면 이후 이름 전부를 가린다. 잘못된 JSON·비 UTF-8,
캡처 실패, MCP 오류로 값 집합을 완전하게 읽을 수 없는 경우도 전부 가린다.
키로만 등장한 민감한 이름의 의미를 추론하지 않으므로 사용자 검토는 필수다.

나무는 메시지당 노드 2,048개, 깊이 16, 배열당 형태 16개까지다. 원소 수를 세고
문자열 값을 가리는 순회는 생략 이후에도 계속된다. 이름은 256 UTF-8 바이트까지,
MCP schema metadata는 메시지당 항목 예산 512개까지다. 단계 상세는 32 KiB,
전체 보고는 이름 목록 포함 512 KiB다. MCP 사건 오류는 64개까지 저장한다.
모두 사람의 검토량과 메모리를 제한하는 Studio 상수이며 hilbench의 한도가 아니다.
CLI stdout·stderr 캡처, MCP 프레임·목록 페이지 한도는 접점 10 그대로다.

### 14.4 시험과 fixture

`fixtures/probe-input.json`과 `fixtures/probe-shape.json`은 키 순서·중복·값과 같은
키의 가림을 보이는 독립 fixture다. `src/probe/tests.rs`는 숫자 토큰, 잘못된 stdout,
고정 seed 값 비노출, 누적 가림, 깊이·배열·크기 한도와 파일 체크포인트를 검증한다.
`tests/probe_cli.rs`는 실제 probe 실행 파일의 잘못된 인자·기존 보고 거절을 검증한다.
대역 `tests/probe.rs`는 정상 5개 CLI 응답과 MCP 메시지, duplicate-command,
non-utf8, exit-mismatch, 생성 경쟁을 시험한다. 대역은 이 클라이언트의 생성 코드에
의존하지 않는다. 실제 hilbench에서 수행한 시험은 없다.

## 15. 호출자가 준 RESULT 바이트 읽기 (T092 추가 제안)

리뷰·병합 전에는 확정 접점이 아니다. 입력은 파일 바이트와 기대 헤더(16절)이고, 파일 IO·경로·도구
호출·job 식별·행 대응·화면은 없다. SUMMARY와 `ResultSummary.unavailable`도 그대로다.
실제 hilbench에서 확인하지 않은 **연동 미검증** 해석이다. 근거는 문서 05 §5
L70·L75~76, §6 L83~91 및 HC-116·121·124~128·146·175·225다.

### 15.1 표면과 원문

`ResultFile::parse(&[u8], ResultHeader) -> Result<ResultFile, hbs_catalog::InvalidContractId>`를
호출한다. 바이트의 오류는 `shape_errors` 안에 있다. 반환 `Err`는 내부 고정 근거
ID를 잘못 정의한 프로그래밍 오류만 나타낸다. `Ok`는 형식 정상이나 실행 성공을
뜻하지 않으므로 `shape_errors`, 각 줄의 `kind`·`problems`를 함께 확인한다.

| 표면 | 계약 |
|---|---|
| `as_bytes()`, `bytes(Span)` | 입력 바이트 전체와 반개구간 대여. 비 UTF-8도 보존하며 변환·복구 없음 |
| `parts: Vec<ResultPart>` | 파일 순서의 `Bom(Span)`·`Line(ResultLine)`·`Undecoded(Span)`. 범위를 이어 붙이면 입력 전체이며 겹침·누락 없음 |
| `ResultLine` | 1부터의 물리 `number`, 줄바꿈 포함 `span`, 내용만의 `content`, `ending`, `kind`, `cells`, `problems` |
| `ResultCell` | 원문 `span`과 `decoded: Option<String>`. 인용만 풀고 공백·dash·빈 값·큰 수 유지. 인용 오류 셀은 None이며 같은 위치의 Csv 문제와 원문이 남음 |
| `ResultLine::values()` | `Row`에서만 `Some(ResultValues)`이며 아홉 셀을 빌린 문자열. 그 밖은 None |
| `shape_errors` | UTF-8 오류 위치, 헤더 없음, 헤더 원문 범위·물리 번호·다른 셀 자리와 문법 문제 |
| `evidence` | 결과와 모든 형태 오류에 동일한 `ResultEvidence`. 공유된 `ContractId`·상태 목록과 인코딩 정책 |

비 UTF-8은 전체가 `Undecoded` 한 구간이고 `InvalidUtf8 { valid_up_to, error_len }`
형태 오류다. 줄 번호나 BOM·헤더를 추측하지 않는다. UTF-8만 읽는 결정은
`ResultEncodingPolicy::Utf8OnlyUnverifiedProposal`로 명시한다. 이는 T092 결정 2의
Studio 정책이며 가정 대장 HC-225에 추가 제안 중이다. TC 파일의 HC-186이 RESULT의
인코딩을 정했다고 주장하지 않는다. 입력의 원래 바이트는 오류에서도 그대로다.

### 15.2 헤더·행·복구

접점 1 §11의 `CsvText`를 사용한다. 그 API와 `Document`는 동일한 물리 줄 스캐너와
셀 토큰화를 쓴다. RESULT 쪽에서는 쉼표·인용·줄바꿈을 직접 훑지 않는다. 입력
전용 헤더 진단·번호 읽기·슬롯·Params·dash 의미는 호출하거나 옮기지 않는다.

선행 빈 줄·주석처럼 보이는 줄·공백만 있는 줄은 원문과 함께 `NonRow`로 남긴다.
그 다음 첫 후보 한 줄만 헤더로 검사하며, 뒤에서 대체 헤더를 찾지 않는다.
`ResultHeader::Original`의 헤더 이름과 순서는 정확히 `TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode`다(HC-124·225). P4의 열 번째 열과 기대 헤더 선택은 16절을 따른다.
모든 이름이 인용된 형태도 정상이다. 대소문자·순서·누락·추가·넷째 `Params`는
형태 오류다. `ResultHeaderDifference`의 `index`는 0부터이며 예상 이름, 실제 셀
범위·인용을 푼 값이 있다. 없는 쪽은 None, 인용 오류는 실제 범위와 문법 문제로
구별한다. 후보가 없으면 `MissingHeader`다.

`ResultLineKind`는 Header / Row / Unbound / Broken / NonRow다. 정상 헤더 아래
아홉 셀의 경계·문자를 읽을 수 있는 행만 Row다. 헤더가 잘못됐으면 셀은 남아도
Unbound이며 컬럼별 `values()`는 없다. 아홉 셀이 아니거나 인용 위치가 잘못됐으면
Broken이다. `ResultLineProblem`은 셀 수의 기대/실제 또는 위치를 가진 Csv 사유다.
P4 헤더에서는 열 개의 셀 경계를 요구하며, SourceLine 값만 틀리면 Row와 아홉 값을 유지하고 16절의 행 문제를 더한다.

`ResultValues`의 `tc`, `sequence`, `command`, `parameters`, `window_time`,
`description`, `details`, `result`, `reason_code`는 모두 원문에서 인용만 푼
문자열이다. 번호·시간·판정·미실행·실패 원인·Params 쌍으로 바꾸지 않는다.
Details의 `Executed=No`도 글자 그대로다(문서 05 §6 L89). 뒤의 호출자는
`tc`·`sequence`·`command`를 그대로 접점 1의 `ExternalReference`에 전달할 수
있지만, 여기서는 조회하지 않는다. 같은 명령의 반복 행도 각각 파일 순서로 남는다.

맨 앞 BOM과 CR/LF/CRLF는 그대로다. 여러 줄 셀은 가정하지 않는다. 물리 줄바꿈에서
열린 인용이 생기면 그 줄부터 EOF까지 QuotedLineBreak이고, 뒤의 줄을 다시 셀로
나누지 않는다. 그 뒤의 #·빈 줄도 Broken이지 NonRow가 아니다. 줄바꿈 없는 EOF에서
열린 인용은 UnclosedCsvQuote다. 어느 경우도 파일이 잘렸다고 단정하지 않는다.
단독 CR·혼합 줄바꿈은 원래처럼 셀 경계를 유지하고 Csv 문제 및 별도 한계를 남긴다.
헤더 뒤의 주석처럼 보이는 줄·빈 줄·공백 줄은 NonRow와 원문으로 보존한다.
RESULT가 그런 줄을 허용한다는 주장은 없다.

### 15.3 한계·근거·비용·fixture

`limitations`에는 항상 `InputCorrespondenceUnknown`과 `ReportingCompletenessUnknown`이
있다. 행 수·순서는 실행 TC 수나 입력 행 대응이 아니며(HC-175·225), 파일만으로
보고 완료를 알 수 없다. SUMMARY의 reporting_complete·files.*.exists 등과 함께
봐야 한다(HC-121). 목록 순서는 판정 우선순위가 아니고 빈 목록도 완전함의 계약이 아니다.

조건부 이유는 NoRows(헤더 뒤 데이터 후보 없음), ShapeErrorsPresent,
BrokenLinesPresent, OpenQuoteAtEnd, NonRowLinesPresent, CsvConventionsUnverified다.
NoRows는 실패 없음·PASS가 아니다(HC-113). 잘못된 데이터 후보나 열린 인용의
후속 물리 구역이 있으면 NoRows로 숨기지 않는다. 비 UTF-8에는 행 개수를 알 수 없어
NoRows를 붙이지 않는다. TIMING과 실측 시간은 여전히 미확인이다(문서 05 §7 L98).

근거 목록은 DocumentedUnverified HC-113·116·121·124~128,
AssumedUnverified HC-146·175·225다. Confirmed 값이 없다. 인코딩은 별도의 위
제안 표식을 함께 표시한다. 출력에서 읽은 값에 실행 성공·미실행·완전함을 붙이면 안 된다.

해석과 파생 보관량은 입력 바이트·물리 줄·셀 수에 선형이다. 스캐너는 열린 인용
이후를 재토큰화하지 않고, RESULT는 번호 색인·정렬·Params 처리를 만들지 않는다.
근거 목록은 형태 오류와 공유한다. 공용 가짜 fixture와 바이트 성질은
`crates/hbs_hilbench/fixtures/README.md`의 T092 표에 있다. `tests/result_read.rs`는
작은 생성 입력·fixture 접두사·단일 바이트 변형에서 원문 범위의 완전한 분할을
확인한다. 실제 hilbench·장비·네트워크·파일 읽기 없이 `include_bytes!`만 사용한다.

## 16. P4 원본 행 식별자 제안 계약 (T094)

HC-181·236~240과 P4 초안(미전달)에 따른 **제안 포함·연동 미검증** 표면이다.
실제 hilbench 지원이나 해시의 일치를 확인하지 않는다. 해시 계산, 실행 복사본과의
비교, 줄 번호로 행 찾기, 낡음 표시는 뒤의 모델 계층 작업이다. 여러 줄 셀,
Batch·include·FUNC의 식별 의미는 미확정이다.

### 16.1 capability와 읽기 입력

`SourceLocatorAvailability::assess(&Capabilities)`는 CLI features의 source_locator
원문과 판정을 보관한다. `at(SourceLocatorPlace::{Inspect, Progress, Events, Results})`
각각은 사용 가능 `Ok(())` 또는 `SourceLocatorUnavailable` 이유다. capabilities는
**그 MCP 응답을 낸 실행 파일**에서 얻어야 한다. DebugAvailability처럼 호출자가
대상의 동일성을 책임지며 자동 CLI 호출·캐시·응답 키로 지원 추정은 없다.

| 이유 | 조건 |
|---|---|
| CapabilityAbsent | capability 없음 |
| NotObject | capability 값이 객체가 아님(null 포함) |
| Missing(path) | schema 또는 attached 없음 |
| DuplicateKey(key) | 읽는 객체의 키 겹침 |
| WrongType { path, problem } | schema가 정수 토큰이 아님, attached가 문자열 배열이 아님, null 등 |
| UnknownSchema(raw) | 정수 schema가 정확한 토큰 1이 아님 |
| NotAttached(place) | 유효한 attached에 그곳의 정확한 글자가 없음 |
| InvalidRaw(error) | 내부 RawJson 불변식 위반을 숨기지 않는 오류 |

capability가 잘못되어도 CLI 응답 자체는 성공이고 원문이 남는다. attached의 순서,
중복, 모르는 글자는 capability.attached와 raw에 보존한다. 모르는 글자를 해석하지 않는다.

이 판정 객체에 원래 MCP `Message`를 주어 아래 메서드를 호출한다. 기존 Session의
검사·조회·이벤트·요약 응답에서 `response: Some(message)`를 사용할 수 있다.
응답이 없는 transport 실패는 기존 McpError 그대로이며 메시지를 만들어 넣지 않는다.
P4 소비자는 **새 읽기 결과의 outcome과 contracts**를 사용한다. 원래 요청 기록은
기존 response.request에 남는다. 기존 capability 없는 decode도 같은 해석기를 사용한다.

| 메서드 | 추가 입력 | 결과의 outcome |
|---|---|---|
| read_inspection | 없음 | InspectOutcome |
| read_progress | &JobId | GetJobOutcome |
| read_events | &DebugNumber(after_seq) | DebugEventsOutcome |
| read_summary | &JobSnapshot | SummaryOutcome |

`SourceLocatorRead<T>`는 outcome, source, 원래 Message 복사본 response, 근거 contracts를
갖는다. `source: None`은 그곳을 알리지 않거나 응답이 성공하지 않았다는 뜻이다.
두 경우는 capability.at과 outcome으로 구별한다. 알린 곳의 정상 응답은
`Some(SourceLocatorData)`이며 값이 하나도 없어도 Some이다.

### 16.2 값, 오류와 원문

SourceLocatorData의 script_sha256은 선택 `ScriptSha256`이며 source_lines는
`Vec<Option<SourceLine>>`이다. 검사에서는 errors와 같은 길이·순서(문자열 오류는 None),
이벤트에서는 events와 같은 길이·순서다. 진행에서는 원소 하나, 요약에서는 빈 배열이다.
각 None은 제공 안 됨이다. 유효한 앞 원소만 부분 성공으로 제공하지 않는다.

SourceLine.as_str()은 1 이상의 숫자 토큰 그대로다. 기계 정수로 축소하지 않으며
0·음수·소수·지수·문자열·null은 필드 경로와 발췌가 있는 형태 오류다.
ScriptSha256.as_str()은 인용을 푼 소문자 16진 64글자이며 raw()는 escape를 포함한
원래 JSON 토큰이다. 길이·대문자·16진 밖 글자·타입 오류를 거절한다.

형태 오류는 검사·조회·이벤트·요약 응답 전체의 기존 오류 갈래에 들어간다.
source에는 부분 값이 남지 않고 response에는 전체 바이트가 남는다. isError의
기존 우선순위도 유지한다. 알리지 않은 곳에서는 P4 키를 읽지 않으며, 위치 raw,
job data, DebugEvent.source_line/raw, SUMMARY facts.data와 Message의 원문은 그대로다.
line·슬롯·tc/sequence로 source_line을 채우거나 그 반대로 하지 않는다.

새 읽기의 contracts는 기존 outcome 목록에 HC-181·236과 해당 HC-237~240을
`ContractStatus::ProposedUnverified`로 더한다. 해당 ID가 이미 있으면 제안 상태로
표시하고 중복하지 않는다. 오류에도 같은 근거를 둔다. 원래 outcome의 공통
contracts()는 기존 계약 목록이므로 P4 소비자는 바깥 읽기 결과의 contracts를 쓴다.
확인됨 상태는 없다. 사용 가능 판정의 contracts()도 HC-181·236 제안 근거다.

### 16.3 RESULT 헤더와 셀

`ResultHeader::from_availability(&availability)`로 기대 헤더를 정해
`ResultFile::parse(bytes, header)`에 전달한다. Results 사용 가능이면 SourceLocator,
그 밖에는 Original이다. 호출자가 이미 판정을 보관했다면 enum을 직접 전달할 수 있다.
해석기는 하나이며 CSV 헤더를 보고 모드를 고르지 않는다. Original은 기존 아홉 열,
SourceLocator는 끝에 SourceLine을 더한 정확히 열 개의 열이다. 서로의 헤더를 주면
형태 오류다. 기존 fixture는 Original을 명시한다.

정상 Row의 `source_line`은 선택 SourceLine이다. 빈 셀은 제공 안 됨, 앞자리 0 없는
양의 십진 글자는 값이다. 다른 글자는 `InvalidSourceLine { span, evidence }` 행 문제와
원문 셀로 남으며 Row 및 values()의 아홉 값은 유지된다. 이 문제는
BrokenLinesPresent 한계에도 반영한다. header/UTF-8 형태 오류와 행 문제의 근거에는
기존 목록 및 HC-181·236·240의 ProposedUnverified가 있다. 해시가 없어도 줄 번호 값은
보존하지만 행 대응에 사용할 수 있다는 뜻은 아니다. RESULT 획득 도구는 여전히 없다.

공용 바이트는 `fixtures/result-locator.csv`, 독립 기대값은 `tests/source_locator.rs`,
실제 대역 실행 파일 시험은 대역 `tests/locator_contract.rs`다. 모든 값은 가짜이며
대역 README의 고정 값 표를 따른다.

## 17. 송신 없는 검사 사전 판정 (T099 r2 추가 제안)

`Session::inspect_availability(&self, path: &Path) -> Result<(), Unavailable>`는
9절의 검사 호출이 **보내기 전에** 하는 검사를 수행한다. 준비 여부, 검사 도구의
사용 가능 여부, Windows 경로 구성요소·작업 폴더 포함 관계, 인자 구성의 순서와
실패 이유가 `Session::inspect`와 같다. 두 공개 함수는 하나의 비공개 요청 준비
함수를 공유하며 경로 판독기나 도구 판정을 별도로 만들지 않는다.

이 호출은 프로세스·송신 큐·준비 상태·연결 상태를 바꾸지 않는다. 연결·초기화·
tools/list·tools/call·파일 IO는 없고, 성공해도 요청을 예약하지 않는다. 실패에는
기존 `Unavailable`의 reason, workspace, requested_path, tool_list 원문과 검사
contracts가 그대로 있다. 도구와 연결의 상태는 호출한 순간의 관찰일 뿐이다.

실제 검사 호출의 공개 표면과 동작은 9절 그대로다. `inspect`는 다시 같은 준비
함수를 거친 뒤 한 번 큐에 넣는다. 사전 판정 성공은 전송 성공·파일 존재·저장본
일치·검사 완료를 보장하지 않는다. 전송 종료 상태의 해석, 디스크/문서의 대응과
저장 상태는 호출자 책임이다. 경로 검사는 여전히 글자와 구성요소의 비교이며
symlink/junction의 물리적 경계 확인이 아니다.

`src/inspect_availability_tests.rs`는 기존 시험 파일을 바꾸지 않고 추가했다.
기존 시험 전용 상대와 TS-11 감독을 사용하여 준비 전·도구 부재·잘못된 경로의
이유와 원문을 실제 호출의 거절과 비교한다. 유효 경로를 반복 조회한 뒤에도
PID·준비 값·종료 상태가 유지되고, 명시적 검사 한 번만 수신되는 것을 확인한다.
실제 hilbench 연동 검증은 아니다. 새 wire 계약·설정·의존성은 없다.
