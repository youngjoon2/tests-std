# 접점 7 제안 — CLI 조회와 명령 지식 공급

T022 r1의 첫 제안에 r2의 중복 키 오류 규칙을 반영했다. 리뷰·병합 전에는 확정이 아니다. 범위는 호출자가 지정한 실행 파일의 capabilities, catalog, KB status/search/get 조회와 접점 5 스냅샷 공급이다. 실제 hilbench를 찾거나 실행하지 않았으며 모든 제공 값은 **연동 미검증**이다. 시험은 손으로 쓴 가짜 응답 바이트만 사용한다. MCP, 검사, job, 실행 시작·취소, 결과 파일, UI, 설정, 조회 시점·보관·백그라운드 조율은 포함하지 않는다.

근거: 문서 01 §5 L60~L66·§7 L96~L99, 문서 04 §1 L10~L19·§2 L26~L33·§5 L67~L74·§6 L84, 가정 대장 HC-196~HC-204, T022 매니저 결정 a~k.

## 1. 접점 등록부 4.7과의 대조

| 등록부의 보장(원래 순서) | 이번 표면과 검증 범위 |
|---|---|
| 실제 설치본과 대역이 같은 접점 뒤에 있고 capabilities로 구분 | 동일 Request/Query 경로. 아래 대역 표시는 메타데이터일 뿐 해석 우회 조건이 아니다. 바이트 fixture로 시험했으며 대역 프로세스 계약 시험은 T024다. |
| 필수 누락·모르는 schema·빈 출력은 원문 오류 | Shape/UnknownSchema/EmptyStdout. 필드 경로, 원문 바이트 발췌, stderr, 종료 관측값. |
| ok는 판정이 아님 | 공개 응답에 TC 판정·PASS나 ok 필드를 만들지 않았다. 성공은 조회 요청의 성공이다. |
| 연결 끊김·취소·busy·결과 불명 구분 | 이번 CLI 범위에서는 Execution과 Envelope를 분리하고 code 원문을 보존한다. busy code를 다른 오류로 합치지 않는다. MCP 연결·취소·job 결과 불명은 후속 작업이다. 조회의 숫자 종료 코드에 busy 의미를 붙이지 않는다. |
| 시작·취소는 한 번만 전송 | 시작·취소는 범위 밖. 조회 Request::execute는 hbs_rpc::run 한 번뿐이고 실패·부분 카드에 재시도·이어 읽기가 없다. |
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
| Shape | 필드 또는 객체 경로, Missing/Null/ExpectedObject/ExpectedArray/ExpectedString/ExpectedBoolean/ForbiddenField/DuplicateKey { key }, 해당 값 또는 부모 원문 발췌. catalog 항목에서는 원소 발췌. |
| UnknownSchema | schema_version이 비 null이지만 정확한 정수 토큰 1이 아님. 2, "1", 1.0, 1e0, boolean, 객체 모두 포함. 누락은 Shape(Missing), null은 Shape(Null). |
| Envelope | ok=false인 유효한 오류 객체의 code/message 원문. 숫자 종료 코드가 무엇이든 이 오류를 유지. |
| ExitMismatch | 유효한 성공 형태지만 종료 코드가 Some(0)이 아님. Exit { code: None }도 성공으로 만들지 않음. |
| ContractDefinition | 고정 HC 표의 ID 문법이 코드 수정으로 깨진 내부 공급자 오류. |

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
