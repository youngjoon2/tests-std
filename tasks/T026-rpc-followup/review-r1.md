# T026 r1 리뷰
- task: T026-rpc-followup | round: 1 | reviewed_commit: 59cf621e23849b7ff22acfac8a5540a783d58c66
- main_at_review: 0b18d61de6f3f49f7772103644c75cf0b7f5c20b | merge_tree: 4bc6d6320c01ea948e106c1ddfd7d9deb6ab3098
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- 시험 병합은 매니저가 정한 main 0b18d61(T024 병합 뒤)에서 했다. `switch --detach 0b18d61`, `merge --no-ff --no-edit 59cf621`. 충돌은 없다.
  - 기준 5744336 뒤로 main에서 바뀐 경로와 T026의 경로가 겹친 것은 `Cargo.lock`뿐이다.
  - T026은 `hbs_rpc` 항목에 serde 한 줄을, T024는 `hbs_hilbench_double` 항목에 두 줄을 넣었다. 병합된 lock의 `hbs_rpc` 항목은 futures, serde, serde_json, windows다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 0b18d61…`로 돌렸다. PASS, `GATE_EXIT=0`이다(05:35:09~05:36:58). 출력은 맨 아래에 있다.
  - 바뀐 경로는 20개이고 모두 지시서의 수정 가능 경로 안이다.
  - 시험 310개가 통과했다.
  - T024의 계약 시험(`crates/hbs_hilbench_double/tests/contract.rs`) 4개와 대역 시험 10개가, 바뀐 `run`·`Query::finish` 위에서 컴파일되고 통과했다. 실행 전 거절의 진단이 "제공 안 됨"인 시험(`invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics`)도 포함한다.
- gate, 탐침, 변이 실행 뒤마다 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 지시서의 매니저 결정 1, `interfaces.md` 4.10, FB-9, HC-196 ⑦이다.

- **읽는 객체에서 키가 겹치면 거절한다.** 모르는 키와 escape로 다르게 적은 같은 키도 포함한다. 읽는 객체는 다음과 같다.
  - JSON-RPC: 메시지 객체, `error` 객체
  - initialize: 결과, `capabilities`, `capabilities.tools`, `serverInfo`
  - tools/list: 결과, 도구 항목, `inputSchema`, 알려진 개정의 `outputSchema`
  - tools/call: 결과, `content`의 객체 원소
- **원문으로 넘기는 값의 안쪽에서 겹치면 오류가 아니고 원문이 바뀌지 않는다.** `params`, `result`의 안쪽(JSON-RPC 층), error `data`, `_meta`, `properties`(그 이름들과 각 값), `structuredContent`, `content` 원소 안의 값, 확장 필드, 2024-11-05의 `outputSchema`가 그렇다.
- **겹친 키가 없는 입력은 전과 같다**(수용 기준 8). 오류의 종류와 수락 여부를 모두 포함한다.
- **실행 실패**: 원래 오류와, 관측한 stdout·stderr(각 한도 안)·종료 값. 관측하지 못한 것은 None이다.

### 소스 읽기

- `json.rs` `object_fields`
  - 한 객체의 키를 escape를 풀어 읽고, 겹치면 `DuplicateKey { key }`를 낸다.
  - 그 밖의 모든 deserialize 실패는 `ExpectedObject`가 된다. 키 문자열을 디코딩하지 못한 경우도 포함된다(F1).
- `protocol.rs` `Message::parse`: 메시지 객체에서 나온 `ObjectError`를 종류와 관계없이 `ErrorKind::DuplicateKey`로 바꾼다(F1). error 객체는 둘을 나눈다(`DuplicateKey` / `InvalidResponse`).
- `mcp/wire.rs`
  - `Check::object`가 `object_fields`를 쓴다. `ExpectedObject`는 `WrongType`이 된다.
  - `_meta`·`properties`·`structuredContent`는 첫 글자로 객체인지만 본다(`object_shape`).
  - `tool_result`는 `{`로 시작하는 `content` 원소마다 `Check::object`를 부른다.
- `process.rs` `run`/`capture`/`finish_run`
  - 첫 읽기 전에는 `None`, 읽은 뒤에는 `Some`이다. 한도 초과는 `limit`까지 보관하고 계속 비운다.
  - 정리 실패에도 종료 값이 남는다. 대표 오류 순서는 전과 같다.
- `hbs_hilbench`
  - `Error::execution`이 관측값을 기존 512바이트 `Excerpt`와 `Exit`로 옮긴다.
  - `wire.rs`의 visitor는 `object_fields`로 바뀌었다. 지운 코드와 공통 코드는 같은 줄이다.
  - 제품 소스에 `serde::`의 직접 사용은 0건이다. 매니페스트의 serde 줄은 매니저 지시대로 결함으로 세지 않았다.

### 탐침(review worktree의 임시 단위 시험. `src/mcp/` 아래 자식 모듈로 `Message::parse`와 `wire`의 검사를 직접 부름. 돌린 뒤 지움)

같은 탐침을 T026 코드와, `crates/hbs_rpc`와 lock만 기준 5744336으로 되돌린 코드에서 돌려 비교했다.

| # | 입력 | T026 | 기준 |
|---|---|---|---|
| A3 | error `data` 안의 겹친 키 | 통과(원문 보존) | 통과 |
| A4 | 알림 `params` 안의 겹친 키 / 알림 최상위의 겹친 키 | 통과 / `DuplicateKey`(x) | 통과 / 통과 |
| A5 | `"\u00e9"`와 `"é"` | `DuplicateKey`("é") | 통과 |
| A6 | `id`와 `ID` | 통과(다른 키) | 통과 |
| A7 | `"a\/b"`와 `"a/b"` | `DuplicateKey` | 통과 |
| A8 | surrogate 쌍 escape와 그 글자 | `DuplicateKey` | 통과 |
| A9 | 빈 키 두 번 | `DuplicateKey`("") | 통과 |
| A12 | 겹친 `id`와 틀린 `jsonrpc` | `DuplicateKey` | — |
| A15, A16 | 틀린 escape `\q`, 날 제어 문자 키 | `InvalidJson` | `InvalidJson` |
| **A1, A13, A14** | **짝 없는 surrogate escape 키 하나**(`"\ud800"`, `"\udc00"`, `"\ud800\u0041"`). 겹친 키 없음 | **`DuplicateKey`**("message: ExpectedObject") | `InvalidJson` |
| A2 | error 객체 안의 같은 키 | `InvalidResponse` | `InvalidResponse` |
| B1 | initialize 결과의 `_meta` 두 번 | `DuplicateKey` @ result | 통과 |
| B2 | `_meta` 안의 겹친 키 | 통과 | 통과 |
| B3, B5 | `capabilities`·`serverInfo`의 확장 키 두 번 | `DuplicateKey` @ 그 객체 | 통과 |
| B4, B5b, B5c | `capabilities.resources`·`serverInfo.icons`·`capabilities.tools.x` 안의 겹친 키 | 통과(원문 보존) | 통과 |
| B5e | 2024-11-05 initialize 결과의 확장 키 두 번 | `DuplicateKey` @ result | 통과 |
| B6 / B6b | 도구 항목의 확장 키 두 번 / `annotations` 안의 겹친 키 | `DuplicateKey` @ tools[0] / 통과 | 통과 |
| B7 | `inputSchema`의 `$schema` 두 번 | `DuplicateKey` @ inputSchema | 통과 |
| B8 | `properties` 안의 이름 `path` 두 번 | 통과(원문 보존) | 통과 |
| B9 / B9b / B9c | 2025 `outputSchema`의 확장 키 두 번 / 2024 `outputSchema` 안의 `type` 두 번 / 2024 도구 항목에 `outputSchema` 두 번 | `DuplicateKey` / 통과 / `DuplicateKey` @ tools[0] | 통과 |
| B9d, B9e | 목록 결과의 `_meta` 두 번, 둘째 도구의 `name` 두 번 | `DuplicateKey` @ result / tools[1] | 통과 |
| B10 | `content`의 비객체 원소(`"x"`, 1, null, 배열 안의 겹친 키) | 통과 | 통과 |
| B11 / B11b | content 원소의 `annotations` 안 겹침 / 둘째 원소의 `type` 두 번 | 통과 / `DuplicateKey` @ content[1] | 통과 |
| B12 / B13 | 2024 결과의 `structuredContent` 두 번 / 그 안의 겹침 | `DuplicateKey` @ result / 통과 | 통과 |
| B15, B16 | 결과 확장 값 안의 겹침, `type` 없는 content 원소 | 통과 | 통과 |
| B5d, B9f, B14 | 읽는 객체(capabilities, 도구 항목, 결과)에 짝 없는 surrogate 키 | `WrongType` | `WrongType`(전과 같음) |
| **B14b, B17** | **content 원소에 짝 없는 surrogate 키**(`"\ud800"`, `"\udc00"`). 겹친 키 없음 | **`InvalidResult WrongType` @ content[0]** | 통과 |
| B18 | content 원소 값 안의 짝 없는 surrogate | 통과 | 통과 |

- 겹친 키가 있는 입력의 결과는 결정 1의 목록과 모두 맞다.
- 겹친 키가 없는 입력 가운데 결과가 바뀐 것은 굵게 쓴 두 줄뿐이다(F1).

### 변이(한 번에 하나. 대상 패키지와 시험 묶음만 실행. 매번 원래 바이트로 되돌림)

| 변이 | 결과 |
|---|---|
| X1 `object_fields`가 겹친 키를 뒤의 값으로 덮음 | 걸림(9개: hbs_rpc의 J·I·L·C 시험, 실제 연결의 두 시험, hbs_hilbench의 T022 겹친 키 시험) |
| X2 error 객체의 겹친 키를 `InvalidResponse`로 | 걸림(`duplicate_survey_rpc_rows_and_decoded_keys_are_rejected`) |
| X3 content 원소 검사를 끔 | 걸림(`duplicate_survey_list_and_call_rows_fail_whole_operations`) |
| X5 정리 실패에서 종료 값을 버림 | 걸림(`read_and_wait_failures_keep_only_observed_values`) |
| X6 읽기 실패에서 받은 앞부분을 버림 | 걸림(같은 시험) |
| X7 한도 초과에서 받은 바이트를 버림 | 걸림(2개, 실제 프로세스 시험 포함) |
| X8 조회 진단에 stdout을 넘기지 않음 | 걸림(`execution_failures_attach_supplied_observations_without_inventing_values`) |
| X9 초기화 guard의 stdin 닫기를 지움(T020 F2) | 걸림(`initialization_failure_and_abandonment_close_stdin_before_explicit_close`) |
| X10 2024-11-05를 구조화 개정으로(T020 F2) | 걸림(`opaque_interiors_and_old_revision_extensions_are_preserved`) |
| X11 알려진 개정의 `outputSchema`를 모양만 봄 | 걸림(`duplicate_survey_list_and_call_rows_fail_whole_operations`) |
| X12 메시지 객체의 겹친 키를 `InvalidJson`으로 | 걸림(3개, 실제 연결의 두 시험 포함) |

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | J1~J12와 C6이 `DuplicateKey`이고 키와 원문 줄이 붙는다. 여섯 키 각각 값의 두 순서가 시험에 있다. X1·X12에서 실패한다 |
| 2 | 충족 | 실제 연결 시험이 있다. 기다리는 요청 둘 앞에 J1·J2와 역순의 겹친 id를 보낸다. 사건 장벽 뒤에 두 future가 모두 Pending이고, 이어 온 정상 응답으로 각각 끝난다. J10·J11은 tools/call 중에 서버가 보내고, 사건 두 개와 송신 기록에 답이 없음을 단정한다 |
| 3 | 충족 | J8·J9, error 안의 모르는 키. X2에서 실패한다 |
| 4 | 충족 | 메시지 `"\u0069d"`, serverInfo `"\u0065xtra"`. 탐침 A5·A7·A8 |
| 5 | 충족 | I1~I6과 `capabilities.tools`가 초기화 실패이고 `server_info()` None, `NotReady`다. L1~L7과 outputSchema가 목록 전체 실패다. C1~C5와 content 원소의 모르는 키가 호출 실패다. 모두 객체 경로·키·원문을 단정하고, 다음 페이지나 재전송이 없다 |
| 6 | 충족 | 목록의 여섯 가지가 두 opaque 시험에 있다. 탐침 B2·B4·B6b·B8·B11·B13·B15 |
| 7 | 충족 | 31행 표가 접점 문서와 보고서에 있고, 시험이 각 행을 손으로 정한 입력으로 고정한다 |
| 8 | 충족(F1) | 기존 시험의 기대값은 타입 맞춤(`error.error.kind`, `.into()`) 밖에는 바뀌지 않았다. 다만 겹친 키가 없는 두 입력의 결과가 바뀌었다(F1) |
| 9, 10 | 충족 | stdout·stderr 각각 한도 초과에서 정확한 앞부분, 다른 스트림, 종료 23. 상대 경로와 Spawn 실패는 셋 다 None. 읽기·대기 실패는 주입 시험이고, 실제 OS 실패를 재현하지 않은 이유가 보고서에 있다. X5~X7에서 실패한다 |
| 11 | 충족 | 성공 경로의 `Output`은 같다. 기존 시험 통과 |
| 12 | 충족 | 손으로 만든 `RunError`에서 512바이트 발췌·truncated·원래 종료 값을 본다. 미관측과 관측한 빈 스트림을 구분한다. X8에서 실패한다 |
| 13 | 충족 | T022의 duplicates·properties 시험은 바뀌지 않았다. queries는 타입 맞춤 한 곳과 새 시험뿐이다. T024의 계약 시험도 병합 트리에서 통과한다 |
| 14 | 충족 | 리뷰어의 400회 수치(166·171, 1 µs 미만, 종료 신호 뒤, 다음 조회에서 끝)가 T020 r1 리뷰의 표와 같다. 개발자의 80회 관측, 쉬지 않는 재조회와 CPU 사용, 끝나지 않으면 정리도 끝나지 않음이 적혀 있다. `windows.rs`는 바뀌지 않았다 |
| 15 | 충족 | 두 시험이 있다. 보고서의 두 변이를 X9·X10으로 다시 돌려 실패를 확인했다 |
| 16 | 충족(F1) | `hbs_rpc.md`의 문장이 새 동작을 말한다(L29 근처). 다만 "content 원소가 객체이면 바로 그 객체의 중복 키만 검사한다"는 F1의 입력에서 사실과 다르다 |
| 17 | 충족 | 의존 변경은 `hbs_rpc`의 serde =1.0.229(승인됨)와 lock 한 줄뿐이다. gate PASS |

## 매니저가 물은 것

1. **4.10의 목록과 구현·접점 문서가 같은가.** 겹친 키가 있는 입력에서는 같다(탐침 B 표).
   - 읽는 객체(메시지·error·initialize 결과·capabilities·capabilities.tools·serverInfo·목록 결과·도구 항목·inputSchema·알려진 개정의 outputSchema·호출 결과·content 객체 원소)는 거절한다.
   - 원문으로 넘기는 값은 보존한다(params·error data·`_meta`·`properties`·structuredContent·content 원소의 값·확장 필드·2024의 outputSchema).
   - `properties`는 이름들 자체도 원문으로 넘긴다(B8). 4.10은 "`properties`의 각 값"만 적지만, 이 층이 그 이름들을 읽지 않으므로 원칙에 맞는다. 다음 작업에 넘길 사실: T027은 `inputSchema.properties`에서 `path`를 읽는다(HC-209). 그래서 그 이름의 겹침은 T027의 읽기가 FB-9대로 다뤄야 한다. 접점 10은 거절하지 않는다.
2. **31개 경우의 결과.** 모두 거절이다. 시험의 입력이 조사 표의 입력과 같다. 각 결과의 객체 경로·키를 시험이 단정한다.
3. **J1·J2가 실제 연결에서 확인됐는가.** 그렇다. 대역 프로세스가 기다리는 요청 둘 앞에 겹친 id 셋을 보낸다. 사건 장벽 뒤 두 요청이 모두 끝나지 않았고, 정상 응답으로는 끝난다. X1·X12에서 이 시험이 실패한다.
4. **content 원소에 더한 검사가 겹친 키만인가.** 거의 그렇다. 필수 필드·필드 타입·비객체 원소의 수락은 전과 같다(B10·B16). 예외가 하나 있다. 겹친 키가 없어도, 키에 짝 없는 surrogate escape가 있는 객체 원소는 이제 `WrongType`으로 거절된다(F1의 둘째).
5. **hbs_hilbench 조회의 결과와 오류의 뜻이 그대로인가.** 그렇다.
   - 지운 visitor와 `object_fields`는 같은 코드이고, 오류 대응(`DuplicateKey`/`ExpectedObject` → `ShapeProblem`)도 같다.
   - T022의 시험과 T024의 계약 시험이 기대값을 바꾸지 않고 통과한다.
   - 바뀐 것은 실행 실패의 진단뿐이다. 관측값이 있으면 붙고, 없으면 전처럼 None이다.

## 결함

F1 [경미] `crates/hbs_rpc/src/json.rs`의 `object_fields` 오류 대응(`map_err`: 겹친 키 밖의 모든 실패가 `ExpectedObject`). 이것을 쓰는 두 곳에서 드러난다.
- 어긴 요구: 수용 기준 8("겹친 키가 없는 입력의 동작 … 바뀌지 않는다"), 수용 기준 16(접점 문서가 동작과 같다).
- 실패 방식: 키 문자열에 짝 없는 surrogate escape가 있는 객체를 읽을 때다. 이 escape는 serde_json이 RawValue로는 받지만 `String`으로는 풀지 못한다.
  - **(가) JSON-RPC 줄.** `{"jsonrpc":"2.0","id":"rpc:1","result":{},"\ud800":1}`이 `ErrorKind::DuplicateKey`, detail "message: ExpectedObject"가 된다(`protocol.rs`의 `map_err`가 종류를 가리지 않는다).
    - 그 줄에는 겹친 키가 없다. 기준 코드에서는 `InvalidJson`이었다.
    - `"\udc00"`, `"\ud800\u0041"`도 같다.
    - 연결 동작(사건 하나, 다음 줄 계속)은 같다. 사건의 종류만 사실과 다르게 "겹친 키"가 된다.
  - **(나) tools/call의 content 원소.** `{"content":[{"type":"text","\ud800":1}]}`이 `InvalidResult { kind: WrongType, field: "result.content[0]" }`로 호출 실패가 된다.
    - 기준 코드는 content 원소를 읽지 않았으므로 통과시켜 원문으로 넘겼다.
    - 접점 문서와 보고서는 "content 원소가 객체이면 바로 그 객체의 중복 키만 검사한다"고 적는다.
  - 재현: 두 입력을 `Message::parse`와 `wire::tool_result`(2025-11-25 연결)에 넣는다. 기준 5744336과 비교한 탐침 표의 굵은 두 줄이다.
- 경미로 본 이유
  - 두 경우 모두 결과는 원문이 붙은 거절이다. 성공처럼 보이는 값이나 잃는 원문이 없다.
  - 대상 입력은 키에 짝 없는 surrogate가 있는 객체로 좁다. 값 안의 짝 없는 surrogate는 영향이 없다(A17·B18).
  - 결함은 오류 종류의 이름과, 문서가 말하지 않은 거절 하나다. 수용 기준 8의 문장을 엄격히 읽으면 미충족이라는 점을 밝혀 둔다.
- 참고(결함 아님): 읽는 객체(capabilities, 도구 항목, 결과)에서 같은 입력이 `WrongType`이 되는 것은 기준 코드도 같았다(B5d·B9f·B14).

## 관찰(결함 아님)

- 새 단위 시험 `mcp/tests.rs`는 `OpenProcess(PROCESS_SYNCHRONIZE)`와 `WaitForSingleObject(INFINITE)`로 자기가 띄운 시험 실행 파일만 기다린다. 창이나 다른 프로세스를 읽지 않는다. 시간 한도가 없다는 점은 다른 대역 시험과 같다.
- `ObjectError`와 `object_fields`가 접점 10의 공개 표면이 됐다. hbs_hilbench가 쓴다. 문서 표에 들어 있다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 상대의 출력**: 실제 hilbench나 MCP 서버, 에이전트가 겹친 키나 짝 없는 surrogate 키를 내는지. 설치본이 없고 문서에 없다.
- **실제 OS의 읽기·대기 실패에서의 관측값**: 개발자와 같이 재현하지 않았다. 주입 시험과 코드 읽기로만 봤다.
- **Job 상태의 개발자 관측(80회)**: 임시 코드라 다시 돌리지 않았다. 수치가 T020 r1의 리뷰어 관측과 같은 형태인지만 대조했다.
- **성능**: 메시지마다 객체 하나를 더 읽는 비용을 측정하지 않았다. 값은 빌린 조각이고 안쪽을 다시 읽지 않는다(코드 읽기).

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T026-rpc-followup\brief.md -ChangeBase 0b18d61de6f3f49f7772103644c75cf0b7f5c20b`이고, 시간은 05:35:09~05:36:58이다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T026-rpc-followup\brief.md; change-base=0b18d61de6f3f49f7772103644c75cf0b7f5c20b
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.96s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.43s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.43s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.92s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.31s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.91s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
