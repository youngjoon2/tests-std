Instruction-Rev: 8

# T022 r2 보고

- task: T022-hilbench-query | round: 2 | status: done
- branch: task/T022-hilbench-query | commit: d076f04a2f379a332d8e757bdffef15cf39aea1e | gate: PASS
- 기준: r1의 7d35924403d630efc8b927c34442e23b652118d0 위에 새 커밋. rebase 없음. T017 브랜치 변경 없음.

## 변경 요약

- F1 해결: 키를 해석하는 객체의 중복 키는 응답 전체의 형태 오류다. 앞이나 뒤의 값을 고르지 않는다. 모르는 키와 escape를 푼 뒤 같은 키도 포함한다.
- `ShapeProblem::DuplicateKey { key }`에 디코딩한 키를, `ErrorKind::Shape.path`에 해당 객체 경로를 제공한다. catalog 원소의 index·발췌와 stdout/stderr·종료 관측값을 유지한다.
- schema/tool, 기능 값, status data, continuation 내부는 검사하지 않고 중복 키·공백·escape·숫자 토큰을 원문 그대로 보존한다.
- 독립 입력과 기대값으로 회귀 시험 7개를 추가하고 접점 설명을 HC-196 ⑦에 맞췄다.
- gate 첫 실행 PASS. 전체 229개 시험 통과(hbs_hilbench 22개: 새 시험 7, 기존 조회 13, 기존 속성 2). 실패·재실행·알려진 hbs_rpc 간헐 실패 모두 0회.

## 수용 기준별 근거

기존 시험은 `tests/queries.rs`, 새 시험은 `tests/duplicates.rs`다. 번호는 brief의 수용 기준이다. r2에서 바뀌지 않은 계약도 이번 gate로 회귀 확인했다.

| 기준 | 근거 |
|---|---|
| 1 | `five_requests_preserve_argv_paths_environment_and_cooperative_lifetime`: 다섯 argv·실행 경로·환경·Cooperative 유지. 실행 경로 변경 없음. |
| 2 | `absent_path_and_rpc_failures_never_become_query_success`. 제품 소스에 환경 읽기·파일 탐색·직접 프로세스/네트워크 호출 추가 없음. |
| 3 | 새 `assert_duplicate` 공통 검증: 오류 종류·경로·키·제한된 원문 발췌·비 UTF-8 stderr·원래 종료 값. 실행 실패의 진단 부재는 `decision-1.md`가 수용한 기존 경계를 유지한다. |
| 4 | 기존 `exit_and_envelope_success_matrix_uses_no_bench_code_meanings`와 새 중복 시험의 종료 값 0/1/0xffffffff/None. 중복은 종료 코드보다 먼저 형태 오류. |
| 5 | 기존 `schema_version_requires_exact_integer_one`. 새 `review_eight_duplicate_responses_are_shape_errors`가 schema_version 2→1 중복의 우회를 막음을 확인. |
| 6 | 기존 `field_shapes_enforce_required_optional_null_and_exclusivity`. 새 `known_duplicates_cover_remaining_interpreted_objects`, `unknown_and_escaped_keys_are_checked_at_every_interpreted_object`: 모든 해석 대상 객체의 중복 검사. |
| 7 | 새 `opaque_values_keep_duplicate_keys_and_exact_json_tokens`: schema/tool/기능 값/status data/두 continuation 원문 비교. `unparsed_extensions_and_distinct_decoded_keys_remain_allowed`: 미해석 확장 값과 서로 다른 키/객체 허용. |
| 8 | 기존 `all_response_contract_lists_include_route_shape_and_unverified_status`. 새 공통 검증에서 오류의 HC-196/AssumedUnverified 확인. |
| 9 | 연동 문자열·해석은 `src/wire.rs` 한 곳. allowed_keys 변경은 ALLOWED_KEYS 상수 한 줄과 독립 fixture/기대값의 변경이다. |
| 10 | 기존 `catalog_snapshot_retains_order_missing_empty_and_all_value_evidence`. 스냅샷 공급 계약 변경 없음. |
| 11 | 같은 기존 시험: 분류·역할·증거 종류는 계속 미제공. 추론 경로 추가 없음. |
| 12 | 기존 `catalog_rejects_whole_list_with_element_location_and_excerpt`와 새 `catalog_duplicate_after_stdout_prefix_keeps_element_index_and_excerpt`: 명령/lifecycle 중복도 전체 실패, commands[1] 위치와 stdout 접두사 밖 원소 발췌 보존. |
| 13 | 기존 `search_keeps_order_duplicates_snippets_and_unknown_completeness`. 새 시험은 search data와 results 원소의 중복 키 거절. |
| 14 | 기존 `cards_keep_body_sources_and_opaque_continuations_separate`, `command_id_mapping_is_explicit_and_taints_card_evidence`. 새 원문 시험에서 두 continuation 내부 중복을 보존하고 Partial 확인. |
| 15 | 새 원문 시험: status data의 results 중복도 그대로 제공하며 의미를 읽지 않음. 기존 snapshot 시험도 통과. |
| 16 | 기존 `opaque_metadata_and_surrogate_marker_are_preserved_without_inference`와 새 features 중복 거절/기능 값 원문 보존 시험. |
| 17 | 새 리뷰 재현·known·unknown 시험: 대역 표시의 최상위 중복과 그 객체의 scenario/추가 키 중복 모두 오류. |
| 18 | 기존 `properties::arbitrary_small_outputs_are_total_and_deterministic`, `every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic`. 새 `duplicate_input_prefixes_and_corruptions_are_total_and_deterministic`: 다섯 조회 중복 입력의 접두사·바이트 손상에서 panic 없음. |
| 19 | 위 속성 시험 및 새 중복 사례 전체에서 동일 입력의 결과 동일. 정상 응답/오류의 독립 기대값은 조회 시험과 새 회귀 시험으로 확인. |
| 20 | 접점 문서 3·4·6·7절: 중복 대상·원문 경계·key/path·미검증·대역·시험 설명 반영. |
| 21 | r2에서 승인한 serde 의존 추가. gate 의존 방향·외부 50패키지 라이선스/출처·경로 검사 PASS. |

r2의 여덟 재현 입력을 그대로 넣었다. 추가로 모르는 키, 같은 값 반복, 비인접 중복, `ok`/`\u006fk`, 한글/BMP 밖 문자와 escape의 동일성, 빈 키, 구두점·개행이 든 키를 검사한다. KB status의 안쪽 거절 대상은 error이며 성공 data 내부는 원문 보존 대상이다.

## 설계 결정과 이유

- 공통 `object` 읽기를 serde Visitor로 바꿨다. JSON escape를 푼 String 키를 기존 BTreeMap에 넣기 전에 entry로 중복을 확인한다. 기존 객체 호출부가 같은 규칙을 사용하므로 조회별 중복 정책이나 별도 재귀 파서를 만들지 않았다.
- 중복 발견 시 즉시 오류를 반환하며 키를 별도 값으로 전달한다. serde 오류 메시지를 비교하거나 파싱하지 않는다. 중복이 아닌 객체 타입 오류는 기존 ExpectedObject다.
- 값은 계속 빌린 RawValue다. 원문 내부를 재귀적으로 map으로 만들지 않아 중복·큰 수·escape를 보존하고 입력 크기의 제곱 비용을 추가하지 않는다. 객체 색인은 기존 BTreeMap을 유지한다.
- JSON 한 문서 검증 → 객체/필드 해석 → 종료 코드 판정 순서를 유지했다. 깨진 JSON은 InvalidJson, 유효한 JSON의 중복은 Shape다.
- HC-196 ⑦는 fix-r2의 매니저 결정으로 적용했다. 실제 hilbench가 이 입력을 내는지는 미정이며 가정 대장은 수정하지 않았다.

## gate 출력

자기 worktree에서 `ops\env.ps1`로 Rust 1.98.1 MSVC를 확인한 뒤 지정된 gate를 실행했다. gate 1회 PASS, 실패 없음. 알려진 `malformed_input_is_visible_and_connection_continues` 간헐 실패 0회. 아래는 새 시험과 마지막 요약부 원문이다.

```text
     Running tests\duplicates.rs (target\debug\deps\duplicates-4a42e685aee39a42.exe)

running 7 tests
test opaque_values_keep_duplicate_keys_and_exact_json_tokens ... ok
test unparsed_extensions_and_distinct_decoded_keys_remain_allowed ... ok
test review_eight_duplicate_responses_are_shape_errors ... ok
test known_duplicates_cover_remaining_interpreted_objects ... ok
test catalog_duplicate_after_stdout_prefix_keeps_element_index_and_excerpt ... ok
test unknown_and_escaped_keys_are_checked_at_every_interpreted_object ... ok
test duplicate_input_prefixes_and_corruptions_are_total_and_deterministic ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-4f71c5b550324732a15294cfff5395d0.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 변경 전: ShapeProblem은 Missing/Null/ExpectedObject/ExpectedArray/ExpectedString/ExpectedBoolean/ForbiddenField. 중복 키는 조용히 뒤 값으로 덮어썼다.
- 변경 후: `ShapeProblem::DuplicateKey { key: String }` 추가. Shape.path는 객체 경로, key는 escape를 푼 키다. catalog에서는 원소 index와 원소 발췌를 유지한다. enum을 완전 매칭하는 소비자는 새 변형을 다뤄야 한다.
- Request/Query/Reply·성공 값·hbs_catalog/hbs_rpc 공개 표면 변경 없음.
- 공용 fixture는 기존 `crates/hbs_hilbench/fixtures/`의 JSON 9개 그대로다. r2의 손으로 쓴 가짜 입력과 기대값은 `crates/hbs_hilbench/tests/duplicates.rs`에 있다.
- 연동 문자열은 `crates/hbs_hilbench/src/wire.rs` 한 곳. HC-199의 ALLOWED_KEYS는 32줄이다.
- capabilities의 대역 모양은 그대로 `{"hbstudio_surrogate":{"scenario":"fake-query-complete"}}`다. 표시 객체도 중복 거절 대상이다. 동일 실행 파일의 응답들을 연결하는 책임은 모델 계층에 남는다.

## 지시서와 다른 점, 남은 것

없음. F1과 매니저 결정 1 범위만 수정했다. gate 통과 이후 제품·시험·설명 문서 변경 없음. 커밋 후 작업 트리는 깨끗하다.

실제 hilbench·T023 대역·MCP·장비·화면·AI 에이전트를 실행하지 않았다. 실제 연동과 T024 계약 시험은 이번 범위 밖이다. 접점 10의 실행 실패 진단 확장은 `decision-1.md`에 따른 별도 후속 작업이며 이 회차의 미완료가 아니다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- fix-r2가 승인한 `serde = "=1.0.229"`를 일반 의존에 추가했다. derive는 사용하지 않는다. 기존 lock의 패키지이며 MIT OR Apache-2.0이다.
- Cargo.lock 변경은 hbs_hilbench dependencies에 serde 한 줄 추가뿐이다. 외부 패키지 추가·버전 변경·다른 feature 변경 없음.
- 외부 소스 코드를 가져오지 않았다. gate가 외부 50패키지의 라이선스·출처를 검사했다.

## "연동 미검증"으로 둔 가정

| 응답 | HC 목록 |
|---|---|
| capabilities | HC-004, HC-102, HC-155, HC-156, HC-157, HC-196, HC-197, HC-204 |
| catalog | HC-004, HC-075, HC-102, HC-155, HC-159, HC-196, HC-198, HC-199, HC-204 |
| kb status | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-201, HC-204 |
| kb search | HC-004, HC-076, HC-102, HC-155, HC-161, HC-196, HC-200, HC-202, HC-204 |
| kb get | HC-004, HC-076, HC-102, HC-155, HC-011, HC-161, HC-196, HC-200, HC-203, HC-204. id 조립 시 HC-162 추가. |

HC-004/075/076/102/011은 문서 명시·미검증, 나머지는 가정·미검증이다. 중복 규칙은 HC-196 ⑦이며 새 가정 행 제안 없음. main에 반영된 대장 내용은 fix-r2의 인용으로 적용했고 이 브랜치의 대장은 변경하지 않았다. 대역 표시 자체는 Studio 계약이다.

## 매니저에게 요청

없음. F1에 이견 없음.

## 사용자 지시

> [dev-a] T022 r2: D:\hbstudio-wt\coord\tasks\T022-hilbench-query\fix-r2.md를 읽고 수행

