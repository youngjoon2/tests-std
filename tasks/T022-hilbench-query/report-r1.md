# T022 r1 보고
- Instruction-Rev: 8
- task: T022-hilbench-query | round: 1 | status: blocked
- branch: task/T022-hilbench-query | commit: 7d35924403d630efc8b927c34442e23b652118d0 | gate: PASS

## 변경 요약

허용 범위의 조회 클라이언트·엄격한 해석·명령 지식 공급·접점 문서·가짜 바이트 fixture 구현과 검증을 완료하고 커밋했다. 새 시험 15개를 포함한 전체 gate가 PASS다. 작업 트리는 깨끗하다.

**남은 차단 사항은 수용 기준 3의 실행 실패 진단이다.** 접점 10의 `run`이 `Err`를 반환하면 종료 코드와 stdout/stderr 한 쌍을 제공하지 않는다. 캡처 오류 때 이미 관측한 다른 스트림이나 종료 값도 이 반환형에서 사라진다. 이 작업은 원래 RPC 오류와 제공된 발췌를 보존하고, 나머지를 `None`(관측값 제공 안 됨)으로 노출했다. 없는 값을 0/빈 바이트로 만들거나 재실행하지 않았다. 수용 기준 3을 모든 실행 실패에 문자 그대로 충족하려면 범위 밖 접점 10의 확장이 필요하여, 전체 작업 완료로 보고하지 않는다. 아래 요청을 남기고 종료한다.

구현 내용:
- 다섯 CLI 조회의 argv 구성, 부모 환경 상속과 고정 busy 정책, Cooperative, 1회 실행.
- UTF-8·JSON 문서 하나·필수/선택/null/타입·KB envelope·정수 schema version·종료 코드의 구분된 오류.
- opaque JSON은 `RawValue`에서 원문 토큰으로 보존. catalog 한 항목의 실패는 전체 실패.
- 제공 값마다 조회 경로와 형태의 미검증 근거를 전달. 버전 셋·분류·역할·증거 종류는 미제공.
- 검색은 항상 더 있는지 모름, KB get은 본문·출처·부분/전부와 continuation 원문. 이어 읽기 없음.
- Studio 대역 표시와 시나리오 이름, 접점 7 설명, 독립적으로 손으로 쓴 JSON fixture 9개.

## 수용 기준별 근거

시험 이름은 별도 표시가 없으면 `crates/hbs_hilbench/tests/queries.rs`다.

| 기준 | 결과와 근거 |
|---|---|
| 1 | `five_requests_preserve_argv_paths_environment_and_cooperative_lifetime`: 다섯 argv, 실행 경로/CWD, 한글·공백·따옴표·빈 문자열·top-k 철자, 상속 + override, Cooperative. 실행 함수는 run 호출 하나다. |
| 2 | `absent_path_and_rpc_failures_never_become_query_success`: 경로 부재/빈 경로 거절, ScriptShim/Spawn/CaptureLimit 원래 오류 보존. 소스 검색으로 환경 읽기·파일 탐색·직접 프로세스 API 없음. |
| 3 | **부분 충족/접점 10 변경 필요.** `invalid_bytes_and_json_are_distinct_bounded_failures`, `schema_version_requires_exact_integer_one`, `field_shapes_enforce_required_optional_null_and_exclusivity`, `exit_and_envelope_success_matrix_uses_no_bench_code_meanings`. 캡처된 Output의 모든 오류에는 원래 exit와 제한된 stdout/stderr 발췌가 붙는다. 실행 실패는 source만 제공되므로 진단 셋을 None으로 명시. |
| 4 | `exit_and_envelope_success_matrix_uses_no_bench_code_meanings`: 세 KB 조회 모두 0/비 0 × 성공/ok:false. 1/2/4/0xffffffff/음수/숫자 없는 종료도 의미를 지어내지 않음. |
| 5 | `schema_version_requires_exact_integer_one`: 2/-1/0/"1"/1.0/1e0/boolean/object/array는 UnknownSchema, 누락은 Missing, null은 Null. 문서 4절에 명시. |
| 6 | `field_shapes_enforce_required_optional_null_and_exclusivity`, snapshot/card/search 시험: 필수 누락, 선택 미제공, 빈 값, null, 다른 타입, 추가 키, 순서·중복·글자. |
| 7 | `opaque_metadata_and_surrogate_marker_are_preserved_without_inference`, snapshot/card/envelope 시험: 미래 기능/code/lifecycle/effect, schema/tool/status/continuation의 숫자 토큰·escape·공백 보존. |
| 8 | `all_response_contract_lists_include_route_shape_and_unverified_status`: 다섯 종류 전체 HC 목록과 문서 명시/가정 미검증 상태를 독립 기대값으로 대조. id 조립 시험은 HC-162 추가 검증. |
| 9 | 제품 연동 문자열은 `src/wire.rs` 한 곳. `ALLOWED_KEYS`는 현재 31줄이며 HC-199 키 이름 변경 시 그 상수 한 줄과 독립 fixture/기대값을 수정한다. |
| 10 | `catalog_snapshot_retains_order_missing_empty_and_all_value_evidence`: capabilities/catalog/status 성공 결과로 스냅샷. 모든 제공 필드에 catalog Evidence. 세 버전은 미제공. |
| 11 | 같은 시험: Wait/WaitTime/ExpectCanRx, ResourceStart와 ReceptionWindow를 암시하는 값에도 분류·역할·증거 종류 미제공. |
| 12 | `catalog_rejects_whole_list_with_element_location_and_excerpt`: commands[1] 오류, index·원소 발췌, stdout 접두사 밖의 오류도 식별. 실패에 스냅샷이 나오지 않음. |
| 13 | `search_keeps_order_duplicates_snippets_and_unknown_completeness`: 목록 순서·중복·원문, requested_top_k=03, 빈 결과도 MoreUnknown. |
| 14 | `cards_keep_body_sources_and_opaque_continuations_separate`, `command_id_mapping_is_explicit_and_taints_card_evidence`: 본문 CRLF·출처·id, 두 continuation/각각 하나/false/0/빈 문자열, Complete/Partial, HC-162 전파. |
| 15 | snapshot 시험: KB status의 data 내부를 그대로 보존하며 버전 추론 없음. |
| 16 | capabilities 시험: schema 원문, 미래 기능 이름/값, 기능별 의미 추론 없음. |
| 17 | 같은 시험: 대역 표시 있음/없음과 잘못된 표시, 대역 표시가 있어도 잘못된 features 거절. 문서 6절에 모양 명시. |
| 18 | `tests/properties.rs::arbitrary_small_outputs_are_total_and_deterministic`: 고정 seed 22, 1,024회 × 다섯 조회. stdout 최대 256바이트, stderr 최대 64바이트, 임의 i64/None. panic 없음. |
| 19 | 같은 시험과 `every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic`: 동일 입력의 결과 동일. 정상 fixture의 모든 접두사와 각 바이트 손상도 확인. |
| 20 | `docs/interfaces/hbs_hilbench.md`: 등록부 4.7 각 줄 대조, 공개 API, 조회 표, 오류·가정, 대역, fixture, 호출자 금지 가정. |
| 21 | 일반 의존은 hbs_rpc/hbs_catalog/serde_json뿐. gate 의존 방향·외부 50패키지 라이선스/출처 검사와 전체 단계 PASS. |

## 설계 결정과 이유

- 요청 구성과 바이트 해석을 공개적으로 분리했다. T022 시험은 실행 없이 같은 해석 경로를 확인하고 T024는 Request를 실행할 수 있다. 실행은 hbs_rpc만 수행한다.
- Query의 top_k도 문자열로 받는다. 예시 5를 고정하거나 숫자로 변환하여 호출자 철자를 바꾸지 않는다. kind의 값 집합도 추정하지 않는다.
- 알려진 계층은 빌린 `RawValue`로 읽고 opaque 값은 원문 토큰으로 보관한다. serde derive나 Value의 숫자 변환을 사용하지 않는다. 배열/문자열은 순서와 글자를 그대로 소유한다.
- 필드/인자/환경 이름/schema 값/HC 표/형태 해석을 wire.rs로 모아 가정 수정 범위를 제한했다.
- 모든 성공 제공 값의 Evidence는 경로와 형태 전체 목록이다. 문서 명시 행도 실제 확인 전이므로 미검증이다. 분류·역할·증거 종류와 버전은 채울 근거가 없어 미제공이다.
- KB 이어 읽기는 없음. 키가 false/0/빈 값이라도 존재하면 Partial이며 원문을 준다. 검색은 항상 MoreUnknown이다.
- Error의 진단은 stdout/stderr 각 512바이트와 잘림 표시다. `Some(Exit { code: None })`과 관측값 부재 `None`을 구분했다. 오류 객체의 code/message는 원문 문자열을 유지한다.
- 신뢰할 수 없는 응답에 제품 타이머·재시도·fallback·새 설정을 넣지 않았다. 해석은 poll하는 실행기에서 실행되므로 모델 계층이 전체 작업을 백그라운드에서 수행해야 한다.
- 새 테스트 의존을 추가하지 않기 위해 작은 결정적 생성기로 속성을 검사했다. 기존 외부 패키지 추가 없이 byte domain과 정상 형태 주변 손상을 함께 다룬다.

## gate 출력

총 두 번 실행했다. 첫 실행은 새 코드의 고정 목록 수명 오류(E0515)로 clippy 단계에서 실패했다. const 블록으로 고친 뒤 두 번째 gate가 PASS했다. 지시서에 명시된 hbs_rpc 간헐 실패는 **0회**였다. 아래는 첫 실패 출력과 최종 실행의 새 시험 결과·마지막 요약부 원문이다. PowerShell의 NativeCommandError 표기는 cargo 진행 출력을 stderr에서 재전달한 wrapper 표시이며 최종 gate 판정은 마지막 줄이다.

### 첫 gate 실패 원문

```text
[gate] START inputs
> git merge-base --is-ancestor c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 HEAD
> git merge-base --is-ancestor c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md; change-base=c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-a
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
powershell :     Checking hbs_doc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_doc)
위치 줄:4 문자:1
+ powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -B ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (    Checking hb...crates\hbs_doc):String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
    Checking hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_plan)
    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench)
    Checking hbs_agent v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_agent)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_debug)
error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
    | | _________________________________-
 80 | ||             REQUEST,
 81 | ||             documented("HC-102"),
 82 | ||             assumed("HC-155"),
...   ||
 87 | ||             assumed("HC-204"),
 88 | ||         ],
    | ||_________- temporary value created here
...   |
146 | |          ],
147 | |      }
    | |______^ returns a value referencing data owned by the current function

error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
 80 | |              REQUEST,
 81 | |              documented("HC-102"),
...   |
 89 | |          Query::Catalog => &[
    | | ____________________________-
 90 | ||             REQUEST,
 91 | ||             documented("HC-075"),
 92 | ||             documented("HC-102"),
...   ||
 98 | ||             assumed("HC-204"),
 99 | ||         ],
    | ||_________- temporary value created here
...   |
146 | |          ],
147 | |      }
    | |______^ returns a value referencing data owned by the current function

error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
 80 | |              REQUEST,
 81 | |              documented("HC-102"),
...   |
100 | |          Query::KbStatus => &[
    | | _____________________________-
101 | ||             REQUEST,
102 | ||             documented("HC-076"),
103 | ||             documented("HC-102"),
...   ||
109 | ||             assumed("HC-204"),
110 | ||         ],
    | ||_________- temporary value created here
...   |
146 | |          ],
147 | |      }
    | |______^ returns a value referencing data owned by the current function

error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
 80 | |              REQUEST,
 81 | |              documented("HC-102"),
...   |
111 | |          Query::KbSearch { .. } => &[
    | | ____________________________________-
112 | ||             REQUEST,
113 | ||             documented("HC-076"),
114 | ||             documented("HC-102"),
...   ||
120 | ||             assumed("HC-204"),
121 | ||         ],
    | ||_________- temporary value created here
...   |
146 | |          ],
147 | |      }
    | |______^ returns a value referencing data owned by the current function

error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
 80 | |              REQUEST,
 81 | |              documented("HC-102"),
...   |
122 | |          Query::KbGet { id } if id.assembled => &[
    | | _________________________________________________-
123 | ||             REQUEST,
124 | ||             documented("HC-076"),
125 | ||             documented("HC-102"),
...   ||
133 | ||             assumed("HC-162"),
134 | ||         ],
    | ||_________- temporary value created here
...   |
146 | |          ],
147 | |      }
    | |______^ returns a value referencing data owned by the current function

error[E0515]: cannot return value referencing temporary value
   --> crates\hbs_hilbench\src\wire.rs:78:5
    |
 78 | /      match query {
 79 | |          Query::Capabilities => &[
 80 | |              REQUEST,
 81 | |              documented("HC-102"),
...   |
135 | |          Query::KbGet { .. } => &[
    | | _________________________________-
136 | ||             REQUEST,
137 | ||             documented("HC-076"),
138 | ||             documented("HC-102"),
...   ||
145 | ||             assumed("HC-204"),
146 | ||         ],
    | ||_________- temporary value created here
147 | |      }
    | |______^ returns a value referencing data owned by the current function

For more information about this error, try `rustc --explain E0515`.
error: could not compile `hbs_hilbench` (lib) due to 6 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_hilbench` (lib test) due to 6 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

### 최종 gate 새 시험 원문

```text
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-43be92eee1e54dbc.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-641eb72d053544a3.exe)

running 2 tests
test arbitrary_small_outputs_are_total_and_deterministic ... ok
test every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests\queries.rs (target\debug\deps\queries-26b7cc22eb5957b3.exe)

running 13 tests
test absent_path_and_rpc_failures_never_become_query_success ... ok
test five_requests_preserve_argv_paths_environment_and_cooperative_lifetime ... ok
test command_id_mapping_is_explicit_and_taints_card_evidence ... ok
test opaque_metadata_and_surrogate_marker_are_preserved_without_inference ... ok
test catalog_rejects_whole_list_with_element_location_and_excerpt ... ok
test invalid_bytes_and_json_are_distinct_bounded_failures ... ok
test search_keeps_order_duplicates_snippets_and_unknown_completeness ... ok
test cards_keep_body_sources_and_opaque_continuations_separate ... ok
test catalog_snapshot_retains_order_missing_empty_and_all_value_evidence ... ok
test all_response_contract_lists_include_route_shape_and_unverified_status ... ok
test schema_version_requires_exact_integer_one ... ok
test field_shapes_enforce_required_optional_null_and_exclusivity ... ok
test exit_and_envelope_success_matrix_uses_no_bench_code_meanings ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 최종 gate 마지막 요약부 원문

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d3d3abcf80b04ce69e1e5cd6badedfa8.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 제안: 접점 7의 조회 부분. Request, Query, KbId, Reply와 다섯 응답 타입, RawJson, Contract/ContractStatus, Error/Diagnostics, KnowledgeSnapshot. 설명은 `docs/interfaces/hbs_hilbench.md`.
- fixture: `crates/hbs_hilbench/fixtures/`의 JSON 9개와 README.md. 가정 행에서 손으로 작성한 가짜 데이터다. T023은 같은 행에서 독립 작성하고 T024가 공개 실행/해석 표면을 사용할 수 있다.
- 연동 문자열의 한 곳: `crates/hbs_hilbench/src/wire.rs`. HC-199의 allowed_keys 변경은 31줄 ALLOWED_KEYS 상수와 fixture/독립 기대값의 변경이다.
- 대역 모양: capabilities 최상위 `"hbstudio_surrogate":{"scenario":"fake-query-complete"}`. 객체 존재가 대역 선언이며 scenario는 필수 문자열. 누락은 NotDeclared로 실제 검증을 뜻하지 않는다. 가정 대장 §0이 위임한 Studio 대역 계약이고 새 hilbench 사실이 아니다.
- hbs_catalog와 hbs_rpc의 기존 공개 표면은 변경하지 않았다. 접점 10 확장 요청은 아래에 적었다.

## 지시서와 다른 점, 남은 것

- 수용 기준 3의 실행 실패 진단 셋은 접점 10이 제공하지 않아 완전 충족하지 못했다. 출력 해석 오류에서는 모두 보존하며, 실행 실패에서는 원래 source와 데이터 부재를 드러낸다. 범위 밖 코드를 수정하지 않았다.
- 실제 hilbench·대역 프로세스·MCP·장비·화면을 사용하지 않았다. T023/T024와 실제 연동 확인은 이번 범위 밖이다.
- 실행 결과 보관·revision·대역 표시를 동일 실행 대상과 연결하는 책임, UI 활성화와 KB 본문 의미 해석은 모델/UI의 후속 작업이다.
- gate 후 수정은 접점 문서 표의 구두점 한 글자뿐이며 제품/시험 코드는 gate 통과한 것과 같다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 일반 의존 `hbs_catalog.workspace = true`, `serde_json = { version = "=1.0.154", features = ["raw_value"] }`를 추가했다. serde_json raw_value는 hbs_rpc에서 이미 쓰는 feature다.
- Cargo.lock은 hbs_hilbench의 의존 목록에 hbs_catalog/serde_json 두 줄만 추가했다. 새 외부 패키지·버전·테스트 의존은 없다. serde derive 없음.
- 외부 소스 코드를 가져오지 않았다. serde_json의 허용 라이선스는 MIT OR Apache-2.0이며 gate가 외부 패키지 전체를 검사했다.

## "연동 미검증"으로 둔 가정

| 응답 | HC 목록 |
|---|---|
| capabilities | HC-004, HC-102, HC-155, HC-156, HC-157, HC-196, HC-197, HC-204 |
| catalog | HC-004, HC-075, HC-102, HC-155, HC-159, HC-196, HC-198, HC-199, HC-204 |
| kb status | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-201, HC-204 |
| kb search | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-202, HC-204 |
| kb get | HC-004, HC-076, HC-102, HC-155, HC-011, HC-161, HC-196, HC-200, HC-203, HC-204. id를 조립하면 HC-162 추가. |

HC-004/075/076/102/011은 문서 명시·미검증이고 나머지는 가정·미검증이다. 새 hilbench 가정 행 제안은 없다. HC-154/158/190의 미정 정보를 채우지 않았고, 대역 표시는 hilbench 가정 행이 아니다.

## 매니저에게 요청

수용 기준 3의 모든 실행 오류에도 관측 가능한 진단을 보존하려면 접점 10의 `run` 실패 반환이 원래 오류와 함께 **획득한 stdout/stderr 발췌와 종료 관측값**을 제공하도록 별도 작업을 배정해 주기 바란다. 실행 전 거절·캡처/읽기 실패·wait 실패별로 없는 데이터는 계속 미제공이어야 한다. 현재 `process.rs::run`은 `stdout?`, `stderr?`, `exit?`에서 나머지 관측값을 반환하지 않는다.

질문: 이 접점 확장 후 T022에 연결하는 수정 회차를 배정할 것인가, 아니면 현재의 source 보존 + 미제공 표시를 수용 기준 3의 허용 경계로 명시할 것인가? 이 결정 전에는 기준 3 전체 완료를 주장하지 않는다. 다른 접점·의존 변경 요청은 없다.

## 사용자 지시

> [dev-a] T022 r1: D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md를 읽고 수행
