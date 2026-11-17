# T043 r1 보고
- Instruction-Rev: 10
- task: T043-knowledge-channel | round: 1 | status: done
- branch: task/T043-knowledge-channel | commit: 011fc90f522b56e3498d186306416071693b4916 | gate: PASS

## 변경 요약

`hbs_knowledge_mcp` 라이브러리와 native stdio MCP 실행 파일을 추가했다. Studio가 공급한 Catalog와 대역 선언을 v1 스냅샷으로 저장할 바이트/읽기 표면, 실행 argv 생성, 검색·명령 상세·버전 조회를 제공한다. `docs/interfaces/hbs_knowledge_mcp.md`에 새 접점을 제안했다. 실제 에이전트 및 hilbench를 실행하지 않았다.

## 수용 기준별 근거

| 기준 | 확인 근거 |
|---|---|
| 1 | `independent_fixture_and_roundtrip_preserve_every_field`, `small_generated_catalogs_roundtrip_all_variants_and_states`: 손으로 작성한 JSON/메모리 Catalog 독립 대조, 180개 작은 생성 입력, 전체 variant·세 상태·두 대역 구분·HC 순서/중복·한글/CRLF KB |
| 2 | `bad_snapshot_kinds_and_no_panics_on_arbitrary_bytes`, `snapshot_byte_limit_is_inclusive_and_writer_reports_excess`, `native_server_exposes_each_snapshot_problem_and_rejects_bad_argv`: 6종 오류, 잠근 파일/폴더, 1,024개 작은 임의 바이트와 잘린 모든 fixture 접두사 |
| 3 | `native_server_literal_roundtrip_and_eof`, `literal_requests_and_raw_replies_for_revisions_tools_and_fields`, `distinct_errors_keep_connection_and_ping_alive`, `failed_initialization_cannot_restart_and_unique_alias_is_complete`: 세 개정과 미지원 개정, tools capability만, initialized 전 거절 |
| 4 | wire.rs의 손으로 쓴 TOOLS 전체 원문과 list 응답 대조. 목록은 검색·상세·버전 셋뿐이며 문서 §4와 일치 |
| 5 | 전체 command/versions 응답을 fixture와 대조. 이름/alias 유일·모호·없음과 index 없음, 빈 alias, 검색 순서 및 33건 중 32건 표시 시험 |
| 6 | 정상/도메인 실패는 payload.surrogate, 프로토콜 오류는 error.data.surrogate, 목록은 _meta.surrogate. Declared/NotDeclared 원문 시험. 스냅샷 실패는 별도 unavailable |
| 7 | `distinct_errors_keep_connection_and_ping_alive`, `boundaries_notifications_and_arbitrary_lines_are_deterministic`, `duplicate_parameter_error_contains_original_bytes_and_decoded_key`: JSON, 중복, 메서드, 도구, 인자, 줄 한도와 다음 ping 원문 대조. FB-9의 중첩 인자 원문도 보존 |
| 8 | native 서버 ping 빈 결과 및 stdin EOF 종료 코드 0. LF 없는 마지막 조각은 명시 오류 후 EOF 종료 |
| 9 | 실제 서버를 각 스냅샷 오류로 띄워 initialize -32020과 구분된 kind를 확인. 빈 카탈로그로 바꾸지 않음 |
| 10 | 작은 임의 stdin 512개에 같은 입력의 응답 바이트 반복 대조, 깊은 JSON 포함. 메모리/실제 서버 기대 응답 직접 대조 |
| 11 | `argv_has_one_shape_and_never_builds_a_shell_string`, 두 native 프로세스 시험: 한글/공백 경로, argv 누락/추가/상대 경로의 exit 2 및 stderr |
| 12 | `existing_i10_mcp_client_lists_and_calls_the_native_server`: 접점 10 McpClient로 initialize → list → search → EOF; 기대 목록과 도구 result 원문 대조 |
| 13 | 아래 소스 경계 검색 및 gate 의존 방향 검사 |
| 14 | 아래 무응답 임시 변경 시험: 30초에서 실패, 감독이 띄운 트리 회수, target 실행 프로세스 0 |
| 15 | 접점 문서 §1~6: Rust 표면/형식/도구/오류/개정/한도/등록부 4.9 대조/보장 밖/fixture와 검증 |
| 16 | 아래 normal/dev tree 원문, 새 외부 패키지 없는 lock diff, 전체 gate PASS |

## 설계 결정과 이유

- v1은 객체마다 필수 필드를 정확히 검사한다. Knowledge의 status/value/evidence와 내부 enum의 type 태그를 사용한다. `Other("Action")`은 Action으로 승격하지 않는다. HC ID의 순서·중복·선행 0, alias 중복/빈 값과 KB 본문을 그대로 복원한다.
- 스냅샷 최대 65,536바이트, stdin payload 최대 65,536바이트, 검색/모호 후보 최대 32건이다. 모두 코드 상수이고 이유는 문서 §2.3·3.2·4에 있다. 응답은 접점 10의 262,144바이트 한도를 확인한다. 큰 카탈로그는 명시적인 사용 불가이며 조용한 축약을 하지 않는다.
- 스냅샷 실패는 initialize -32020에서 kind/detail/excerpt로 전달한다. 카탈로그를 사용할 수 없는 세션을 Ready로 만들지 않으며, 읽지 못한 대역 표시는 NotDeclared 대신 unavailable이다.
- 이름 충돌을 임의 해소하지 않는다. 모호한 이름은 후보들과 total/truncated를 주고, index로 특정 기록을 조회한다. 검색은 Catalog::search를 그대로 호출하며 매칭 근거 HC-188도 별도로 전달한다.
- text content의 JSON payload는 세 지원 MCP 개정에서 공통이다. 실제 에이전트의 해석은 검증하지 않았다. stdout에는 MCP 응답과 LF만, 진단은 stderr만 사용한다.
- 시험의 원문 요청은 literal이고 기대값은 문서 계약과 손으로 작성한 fixture다. 중복 키를 검사하는 새 스캐너 대신 hbs_rpc의 Message/object_fields를 재사용한다.

### 도구와 결과 예

모두 `surrogate:{"status":"declared","scenario":"fake-knowledge"}`가 붙는 손으로 만든 가짜 지식이다.

| 도구 | 인자 예 | 결과 예 |
|---|---|---|
| studio_knowledge_search | `{"query":"fake-a"}` | status ok, index 0/FakeAlpha 한 건, total 1, truncated false, matching_evidence HC-188 |
| studio_knowledge_command | `{"index":0}` | 허용 키는 알려진 빈 목록, effect는 제공 안 됨, kind는 미검증 Other("Action"), 대기 성격은 미검증 Conditional, KB 본문 `가짜 지식\r\n둘째 줄\n"예시" 😀\t`와 Partial 상태 등 전체 값 |
| studio_knowledge_versions | `{}` | runner=알려짐 fake-runner, catalog=제공 안 됨, kb=미검증 빈 문자열, HC 근거 `[HC-161, HC-004, HC-161]` |

### 무응답 시험과 정리

`serve`의 `writeln!(output, "{reply}")?;` 한 줄을 임시로 `let _ = reply;`로 바꿨다. 제품 환경 변수/실행 옵션을 추가하지 않았다. `cargo test -p hbs_knowledge_mcp --locked -j 4 --test process native_server_literal_roundtrip_and_eof -- --exact`를 실행하고 finally에서 원본 소스를 복원했다. 변경은 커밋에 없다.

```text
waiting for test native_server_literal_roundtrip_and_eof (all peer replies/events and cleanup), limit=30s, elapsed=30.0270995s: Err("deadline exceeded")
worker-stderr.tail:
waiting for literal server response
mutation_exit=101 elapsed_seconds=32.4945376
remaining_target_processes=0
```

전체 32.4945376초에는 재컴파일 2.06초가 포함된다. 감독은 T040/T056의 전체-case 30초, 시작/회수 각 10초를 재사용한다. 미래/동기 read/spawn/wait/Drop까지 감독의 소유 Job 안에 있다. 성공 case 폴더는 자동 삭제한다. 실패 시 진단 보존 계약에 따라 이번 초기 기대 문자열 작성 오류 1건과 무응답 주입 1건의 폴더만 target/knowledge-tests 아래 남겼다. 원래 구현으로 실행한 성공 case 폴더는 남지 않는다. 최종 프로세스 확인은 아래 추가 결과에 있다.

### 소스 경계 검색

```text
rg -n 'Command::|std::process|std::net|Tcp|Udp|File::create|OpenOptions|fs::write|write_all|create_dir|remove_|rename|std::env::|env!|option_env!|hilbench_' crates/hbs_knowledge_mcp/src
→ main.rs의 std::env::args_os().skip(1) 한 건. argv 읽기이며 환경 변수 읽기가 아님.
rg -n 'unwrap\(|expect\(|dbg!|todo!|sleep|unsafe' crates/hbs_knowledge_mcp/src
→ 0건.
rg -n 'hbs_(hilbench|agent|project)' crates/hbs_knowledge_mcp/Cargo.toml crates/hbs_knowledge_mcp/src
→ 0건.
```

추가 수동 검토: 파일 IO는 snapshot.rs의 File::open/metadata/take/read_to_end뿐이다. main.rs의 ExitCode는 종료 결과이며 프로세스 생성이 아니다. 쓰기 표면은 stdout/stderr 및 호출자가 준 메모리 writer뿐이다. 테스트의 프로세스/fixture 파일 쓰기는 제품 src와 분리했다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 11 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-665f6c2a9be54625950bd25249738bda.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

새 지식 통로를 `docs/interfaces/hbs_knowledge_mcp.md`에 제안한다. 상대 트랙 fixture는 `crates/hbs_knowledge_mcp/fixtures/fake-v1.json`, 메모리 입력 예는 `tests/support/fixture.rs`다. 기존 확정 접점과 등록부는 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

수정 범위를 벗어난 변경 없음. 실제 에이전트 실행, session/new 연결, 대화 조율, snapshot 위치/생성 시점/삭제, 실행 파일 배치 결정은 지시서대로 제외했다. 사용자 화면 확인이 필요한 UI 변경은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

직접 일반 의존은 hbs_catalog, hbs_rpc, serde_json =1.0.154(preserve_order/raw_value)다. dev futures =0.3.34(std/async-await/executor, 기본 feature 없음)는 접점 10의 비동기 클라이언트/시험 감독 구동에 쓴다. 루트 Cargo.toml은 member 한 줄만 추가했고 lock은 새 로컬 패키지 10줄만 추가했다. 외부 패키지/버전 변경 없음.

외부 코드를 가져오지 않았다. 공식 MCP 규격은 접점 문서 §3에 링크했다. 기존 저장소의 hbs_rpc/tests/support/bounded.rs(T040/T056)를 path module로 재사용하고 그 상대 모듈 worker_output.rs도 함께 컴파일한다. 다른 패키지 파일은 수정하지 않았다. CLI raw 시험은 이 감독 아래 native exe/개별 argv/숨긴 콘솔/셸 없음 규칙을 따른다. 별도의 계약 시험은 실제 hbs_rpc::connect와 McpClient를 사용한다.

```text
> cargo tree --locked -p hbs_knowledge_mcp -e normal
hbs_knowledge_mcp v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_knowledge_mcp)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_catalog)
├── hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
│   ├── futures v0.3.34
│   │   ├── futures-channel v0.3.34
│   │   │   ├── futures-core v0.3.34
│   │   │   └── futures-sink v0.3.34
│   │   ├── futures-core v0.3.34
│   │   ├── futures-io v0.3.34
│   │   ├── futures-sink v0.3.34
│   │   ├── futures-task v0.3.34
│   │   └── futures-util v0.3.34
│   │       ├── futures-channel v0.3.34 (*)
│   │       ├── futures-core v0.3.34
│   │       ├── futures-io v0.3.34
│   │       ├── futures-macro v0.3.34 (proc-macro)
│   │       │   ├── proc-macro2 v1.0.107
│   │       │   │   └── unicode-ident v1.0.27
│   │       │   ├── quote v1.0.47
│   │       │   │   └── proc-macro2 v1.0.107 (*)
│   │       │   └── syn v3.0.10
│   │       │       ├── proc-macro2 v1.0.107 (*)
│   │       │       ├── quote v1.0.47 (*)
│   │       │       └── unicode-ident v1.0.27
│   │       ├── futures-sink v0.3.34
│   │       ├── futures-task v0.3.34
│   │       ├── memchr v2.8.3
│   │       ├── pin-project-lite v0.2.17
│   │       └── slab v0.4.12
│   ├── serde v1.0.229
│   │   └── serde_core v1.0.229
│   ├── serde_json v1.0.154
│   │   ├── foldhash v0.2.0
│   │   ├── indexmap v2.14.2
│   │   │   ├── equivalent v1.0.3
│   │   │   └── hashbrown v0.17.1
│   │   ├── itoa v1.0.19
│   │   ├── memchr v2.8.3
│   │   ├── serde_core v1.0.229
│   │   └── zmij v1.0.23
│   └── windows v0.62.2
│       ├── windows-collections v0.3.2
│       │   └── windows-core v0.62.2
│       │       ├── windows-implement v0.60.2 (proc-macro)
│       │       │   ├── proc-macro2 v1.0.107 (*)
│       │       │   ├── quote v1.0.47 (*)
│       │       │   └── syn v2.0.119
│       │       │       ├── proc-macro2 v1.0.107 (*)
│       │       │       ├── quote v1.0.47 (*)
│       │       │       └── unicode-ident v1.0.27
│       │       ├── windows-interface v0.59.3 (proc-macro)
│       │       │   ├── proc-macro2 v1.0.107 (*)
│       │       │   ├── quote v1.0.47 (*)
│       │       │   └── syn v2.0.119 (*)
│       │       ├── windows-link v0.2.1
│       │       ├── windows-result v0.4.1
│       │       │   └── windows-link v0.2.1
│       │       └── windows-strings v0.5.1
│       │           └── windows-link v0.2.1
│       ├── windows-core v0.62.2 (*)
│       ├── windows-future v0.3.2
│       │   ├── windows-core v0.62.2 (*)
│       │   ├── windows-link v0.2.1
│       │   └── windows-threading v0.2.1
│       │       └── windows-link v0.2.1
│       └── windows-numerics v0.3.1
│           ├── windows-core v0.62.2 (*)
│           └── windows-link v0.2.1
└── serde_json v1.0.154 (*)

> cargo tree --locked -p hbs_knowledge_mcp -e dev
hbs_knowledge_mcp v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_knowledge_mcp)
[dev-dependencies]
└── futures v0.3.34

final_target_processes=0
```

## "연동 미검증"으로 둔 가정

실제 AI 에이전트의 MCP 클라이언트 개정·도구 결과 해석·도구 사용 여부와 사용자 MCP 상속 격리는 미검증이다. 실제 hilbench/HW/명령 wire 형식에 대한 새 가정은 만들지 않았다. assumed-contract에 추가할 새 hilbench 행 제안 없음. 공급 Catalog의 기존 HC ID와 미검증 상태를 그대로 전달한다. 대역 선언 부재를 실물 연결 확인으로 표시하지 않는다.

## 매니저에게 요청

새 접점의 리뷰·등록부 확정을 요청한다. 추가 의존성/다른 접점 변경/범위 확대 요청은 없다. 후속 대화 조율에서 호출자 책임(snapshot 저장 위치와 생명주기, 서버 exe 배치, ACP 연결)을 이어야 한다.

## 사용자 지시

> [dev-a] T043 r1: D:\hbstudio-wt\coord\tasks\T043-knowledge-channel\brief.md를 읽고 수행
