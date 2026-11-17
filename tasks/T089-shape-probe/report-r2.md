# T089 r2 보고
- Instruction-Rev: 13
- task: T089-shape-probe | round: 2 | status: done
- branch: task/T089-shape-probe | commit: a120b154cd889e4a1a8e16a486f53dca68c1439d | gate: PASS

## 변경 요약

- `hbs_hilbench`에 형태 probe 모듈과 16줄의 콘솔 실행 파일을 추가했다. 명시한 실행 파일·작업 폴더·새 보고 경로 셋만 받는다.
- CLI 조회 3회, catalog에서 명확히 읽은 첫 이름의 KB get/search, MCP initialize/list/close를 차례로 수행한다. 실패·건너뜀·종료 미관측을 구별한다.
- 원문을 검증한 뒤 키 순서·중복을 보존하는 형태 나무를 만들고, 문자열 값과 같은 키를 가린다. MCP의 허용된 연동 이름도 비공개 값 위치에서 발견되면 가린다. 실제로 공개한 이름은 한 목록에 모은다.
- 각 대기 전에 완전한 JSON 보고를 저장한다. MCP 초기화 응답은 목록 조회 전에, 목록 응답은 종료 대기 전에 저장한다. 보고·깊이·배열 형태·노드·이름 및 metadata 예산에 상한이 있다.
- README, 접점 7의 14절, 독립 shape fixture와 시험을 추가했다. `hbs_rpc` 및 기존 접점은 바꾸지 않았다. r1 커밋 위에 이어서 커밋했으며 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 번호 | 근거 |
|---|---|
| 1 | gate의 19개 모듈 구조·의존 검사 PASS. 새 패키지 없음. 변경 13개 경로 전부 승인 범위. 기존 조회·MCP 시험도 전체 gate에서 통과했다. |
| 2 | 실제 실행 파일 시험 `executable_reports_wrong_count_and_existing_destination_with_usage`: 잘못된 인자 수·기존 보고에 종료 1, 사용법·원인, 기존 바이트와 빈 작업 폴더 보존. 대역 계약의 `argument_errors_and_exclusive_creation_leave_report_and_workspace_untouched`는 검증 뒤 파일 생성 경쟁까지 검사한다. 독점 생성이 외부 호출보다 먼저인 경로도 확인했다. |
| 3 | 대역 `normal_double_reports_five_queries_and_mcp_messages_without_remote_values`: CLI 다섯 단계와 MCP 초기화·목록·닫기의 순서, 정상 종료·UTF-8·한 JSON·빈 stderr, catalog 5개·search 2개, 도구 5개, inspect의 path/type/required를 독립 기대값으로 단정한다. r2대로 MCP는 메시지별 형태이며 스트림 통계를 만들지 않는다. |
| 4 | `injected_query_failures_do_not_skip_later_independent_steps`: duplicate-command의 DuplicateKey 형태 표시, non-utf8의 2바이트/UTF-8=false, exit-mismatch의 exit 17. 실패 뒤 KB status와 MCP 종료가 있으며, 읽을 이름이 없는 경우만 KB 두 단계를 건너뛴다. |
| 5 | `fixed_seed_private_values_and_keys_across_stages_never_escape`: 고정 seed 192개 한글·가짜 경로·숫자 모양 문자열과 같은 단계/다음 단계 키의 비노출. MCP description/version/default 제외, 앞선 비공개 값과 같은 허용 이름 제외, 같은 응답 내 허용 위치와 비공개 위치가 겹치는 경우도 별도 시험한다. 정상 대역의 명령 이름·카드 id·본문·버전도 보고에 없다. |
| 6 | `query_specs_are_exact_read_only_commands_with_cooperative_termination`의 정확한 argv 단정, 정상 대역의 다섯 응답과 초기화/목록/닫기 순서, 제품 호출 경로 검토를 함께 사용했다. probe의 MCP 호출은 initialize/list_tools/close뿐이며 call_tool·검사·job·debug API를 호출하지 않는다. 대역 자체에 요청 로그 기능은 없으므로 별도 수신 기록 파일을 얻었다고 주장하지 않는다. |
| 7 | `values_beyond_shape_depth_and_node_limits_still_redact_keys`, `large_arrays_count_repeated_shapes_and_bound_distinct_shapes`, `report_budget_omits_details_without_losing_stage_errors`, `privacy_saturation_and_long_names_are_explicit_and_bounded`. 생략 이후 문자열 값도 키 가림에 반영되며 보고 크기는 상한 안이다. |
| 8 | 접점 문서 14절과 `crates/hbs_hilbench/README.md`. 사용 명령은 자리표시 경로만 사용한다. |
| 9 | 최종 gate PASS, 262.675초. 전체 시험 1,102건 통과. 117개 결과 묶음의 cargo 보고 실행 시간 합계 174.13초이며 gate 전체 경과 시간과 구별한다. 업무 시험은 unit 15건 + 실제 CLI 1건 + 대역 계약 3건을 추가했다. 새 대역 시험 대상에서 공용 감독·폴더 시험 2건도 실행된다. |
| 10 | 누적 문자열 가림 속성 시험, 깊이·노드 한도 이후의 값 가림, `shared_shape_fixture_has_order_duplicates_and_redacted_value_key`, MCP 허용 위치 충돌 시험. `disclosed_names`는 최종적으로 출력한 응답 유래 이름에서 생성한다. 나중 응답이 앞선 키를 가리는 경우도 저장 파일에서 확인했다. |
| 11 | README에 전체 이름 목록 검토, 민감한 이름이 남으면 전송하지 않고 알릴 것, 빈 작업 폴더, 무응답 시 먼저 부분 보고를 복사하고 probe PID만 종료할 것, hilbench 강제 종료 금지, 버전 별도 기재를 안내했다. |

개발 중에는 초기 unit 10건(0.28초)과 대역 시험 대상 5건(공용 시험 2건 포함, 3.18초)을 먼저 실행했다. 이후 추가한 시험을 포함한 최종 결과는 위 전체 gate다.

## 설계 결정과 이유

1. **r1 차단 해소:** r2 결정대로 원래 stdout 통계는 CLI만 기록한다. MCP에는 반환받은 초기화·목록 응답의 형태와 종료 관측을 기록한다. 보고와 README에 MCP 스트림 전체를 관측하지 않는다고 명시한다. 접점 10 확장이나 우회 전송 계층을 만들지 않았다.
2. **원문 기반 형태:** serde_json RawValue가 UTF-8 JSON 하나인지 검증한다. 별도의 제한된 token 순회는 그 검증된 원문에서 키 순서·중복·숫자 토큰 모양을 보존한다. Value 객체로 먼저 변환해서 중복 키를 지우지 않는다. 원격 scalar 값은 타입으로만 바꾼다.
3. **누적 가림:** 모든 문자열 값을 별도로 훑어 깊이·노드·배열 생략 때문에 비공개 값이 누락되지 않게 했다. 64비트 해시 충돌은 추가 가림만 일으키며 해시를 보고하지 않는다. 포화나 불완전한 응답에서는 이름 전체를 가린다. MCP 허용 위치는 토큰 주소로 구별하므로 같은 글자가 description 등 다른 위치에 나오면 여전히 비공개다.
4. **검토 가능한 보고:** 실제로 남긴 응답 유래 이름은 `disclosed_names`로 모은다. 키로만 등장한 민감한 이름은 자동 판별하지 못한다는 한계를 안내한다. 보고 자체의 고정 필드·상태·타입 어휘는 그 목록의 대상이 아니다.
5. **기존 IO와 실행기:** CLI와 MCP의 실행 인자는 기존 wire 함수를 사용한다. MCP 초기화와 목록을 각각 받아 초기화 완료분부터 저장하기 위해 기존 McpClient를 직접 구동한다. 사건은 응답·닫기와 함께 소비하며 한 poll의 사건 수를 제한해 응답을 굶기지 않는다. futures executor를 승인대로 일반 의존 한 줄로 추가했다.
6. **새 파일과 부분 결과:** 파일을 create_new로 먼저 예약하고, 매 대기 전에 seek/write/set_len/sync_data한다. 보고 경로가 작업 폴더 안에 있으면 거절하고 부모의 실경로도 비교한다. 키 가림 후 보고가 짧아질 때 옛 꼬리가 남지 않는 시험이 있다. 쓰기 중 강제 중단까지 원자적 저장이라고 주장하지 않는다.
7. **한도:** 깊이 16, 배열 형태 16, 메시지당 노드 2,048, 값 비교 8,192, 이름 256바이트, schema metadata 예산 512, 단계 상세 32 KiB, 전체 파일 512 KiB, 사건 오류 64개다. 상세를 생략해도 단계 통계·오류와 생략 표시는 남긴다. 기존 RPC 캡처·프레임·목록 한도는 그대로다.

## gate 출력

지시서가 지정한 gate를 사용했다. r2 실행 기록:

- 1회: 6.370초, clippy 실패. 중첩 if 경고를 실제 코드에서 고쳤으며 경고 억제를 추가하지 않았다.
- 2회: 329.766초, PASS.
- 2회 뒤 코드 검토에서 schema metadata의 중복 키를 ExpectedObject와 구별하도록 보완하고 회귀 시험을 추가했다.
- 3회: 262.675초, 최종 PASS. 그 뒤 제품·시험·문서 코드는 바꾸지 않고 커밋했다.

1회 실패 부분 원문:

```text
error: this `if` statement can be collapsed
  --> crates\hbs_hilbench\src\probe\shape.rs:42:13
   |
42 | /             if !tail.starts_with(':') {
43 | |                 if let Ok(value) = serde_json::from_str::<String>(token) {
44 | |                     let hash = fingerprint(&value);
45 | |                     self.values.insert(hash);
...  |
53 | |             }
   | |_____________^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
   = note: `-D clippy::collapsible-if` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
help: collapse nested if block
   |
42 ~             if !tail.starts_with(':')
43 ~                 && let Ok(value) = serde_json::from_str::<String>(token) {
44 |                     let hash = fingerprint(&value);
...
51 |                     }
52 ~                 }
   |

error: could not compile `hbs_hilbench` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_hilbench` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 요약부 원문:

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

원본 로그·시간은 자기 worktree의 `target/T089-gate-r2-{1,2,3}.log`와 대응 `-time.txt`에 있다. 최종 git diff --check도 통과했다.

## 접점

- 접점 7의 **14절만 추가**했다. 1~13절과 기존 공개 API는 그대로다.
- 새 공개 표면: `probe::ProbeRequest::from_args`, `ProbeRequest::run`, `ProbeError`, 사용법·상한 상수. 실행 파일 이름은 `hbs_hilbench_probe`다.
- 상대 트랙이 읽을 fixture: `crates/hbs_hilbench/fixtures/probe-input.json`, `probe-shape.json`. 입력과 독립 기대값을 시험에서 대조한다.
- 접점 10 변경 없음. 기존 CLI·MCP·대역 구현 변경 없음.

## 지시서와 다른 점, 남은 것

- r2에서 정한 CLI/MCP 관측 구분을 적용했다. 그 외 기능 범위 변경 없음.
- 현재 대역의 CLI는 즉시 응답하고 MCP는 stdin EOF에서 종료한다. 초기화·목록·EOF 뒤 종료를 무기한 붙잡는 시나리오가 없고, 대역 본체는 이번 허용 경로 밖이다. 따라서 **대역으로 실제 무기한 대기를 재현한 시험은 하지 못했다.** 대신 미완료 future와 독립적으로 파일 체크포인트를 읽을 수 있는 시험, 실제 실행 경로의 대기 전 저장 순서 확인, 사용자 안내를 제공했다. 지시서 결정 10.2가 허용한 보고 사항이다.
- 기존 대역은 수신 요청 기록 파일을 만들지 않는다. 금지 호출 검증은 위 6번의 argv·응답 순서·호출 경로 확인이며 별도 원격 수신 로그 증거는 없다.
- 실제 hilbench 실행·장비·화면 확인은 하지 않았다. 사용자가 실제 설치 PC에서 실행하고 이름 목록을 검토하는 일이 남는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 `futures =0.3.34` 일반 의존 한 줄만 추가했다. default-features=false, std/async-await/executor. 기존 dev 선언은 그대로다.
- 이미 lock에 있는 의존이므로 Cargo.lock 변경 및 새 외부 패키지 없음. gate의 Windows 대상 normal/build/dev 라이선스·출처 검사 PASS. futures는 허용된 MIT OR Apache-2.0이다.
- 외부 코드 복사 없음. 실제 CLI 시험의 커널 대기는 저장소의 기존 시험 감독과 같은 Windows API를 직접 선언한 작은 시험 경계이며, 자기 자식의 핸들만 사용한다. 테스트 밖 unsafe·프로세스 직접 실행을 추가하지 않았다.

## "연동 미검증"으로 둔 가정

HC-004·005·095·156·162·163·196~204 및 기존 MCP 전송 가정은 그대로 미검증이다. 대역 통과를 실제 형태·동작 확인으로 바꾸지 않았다. hilbench 버전 위치(HC-158)를 추정하지 않으며 보고에 버전을 기록하지 않는다. 새 hilbench 가정 제안은 없다.

## 매니저에게 요청

없음. 지정한 전체 리뷰를 요청한다. 실제 설치본 보고를 받을 때 사용자 별도 버전 정보와 이름 검토 여부를 함께 확인해야 한다.

## 사용자 지시

> [dev-a] T089 r2: D:\hbstudio-wt\coord\tasks\T089-shape-probe\fix-r2.md를 읽고 수행
