# T027 r2 보고
- Instruction-Rev: 9
- task: T027-hilbench-inspect | round: 2 | status: done
- branch: task/T027-hilbench-inspect | commit: 7f31bc575546572bde6f6ae2101a6415e8b05b93 | gate: PASS

## 변경 요약

- r1 커밋 위에서 이어 작업했다. r1의 `serde` 직접 의존 삭제는 유지했고 rebase하지 않았다.
- 호출자가 소유하는 MCP 검사 세션을 추가했다. 실행 요청 구성 → 연결 → 초기화와 도구 확인 → 저장 파일 경로의 단일 검사 요청 → stdin 닫기와 종료 대기를 제공한다. 타이머·재시도·재연결·강제 종료·다른 검사 경로는 없다.
- 문자열 오류/위치 오류, 세 잘림 상태, envelope 오류/도구 실패/MCP 오류/응답 없음/형태 오류를 구분한다. 원문, 요청 기록, 알려진 위치 값의 원래 글자, 미검증 근거를 보존한다.
- `wire.rs`에만 검사 연동 문자열과 해석을 더하고 기존 조회의 중복 키 판독·envelope 함수를 공유했다. 기존 조회 동작과 시험은 수정하지 않았다.
- 접점 문서 9절, 손으로 쓴 fixture, 가짜 서버와 해석·속성 시험을 추가했다. 실제 hilbench는 찾거나 실행하지 않았다.

## 수용 기준별 근거

아래 연결 시험은 `src/inspect_tests.rs`, 해석 시험은 `tests/inspect_decode.rs`에 있다. fixture 근거는 `fixtures/inspect-README.md`에 있다. 경로는 모두 `crates/hbs_hilbench/` 기준이다.

| 기준 | 근거 |
|---|---|
| 1 | `launch_spec_and_lexical_paths_are_exact_without_process_or_file_reads`: 한글·공백 실행 파일과 작업 폴더, 정확한 네 argv 원소, CWD, 부모 환경 상속+busy fail 덮어쓰기, Cooperative를 실제 프로세스 없이 검사한다(HC-005/212, 문서 04 §1 L15·§6 L84~85). |
| 2 | `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`, `tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates`, `initialization_failures_remain_unavailable_with_original_mcp_reason`: 초기화 뒤 목록 1회, 정확한 이름/path 속성/알 수 없는 required 거절, required 생략/빈 배열/path 허용, 중복 도구 거절, 목록 원문, T026 중복 오류와 properties 내부 중복의 구분, 초기화 거절/미지원 개정/깨진 결과/종료/tools capability 미제공을 확인한다(HC-163/209). |
| 3 | `silence_remains_pending_until_close_or_caller_abandonment_without_retry`, `call_failures_preserve_original_mcp_results_and_never_resend`: 응답 대기는 stdin close 또는 서버 종료 뒤 원래 NoResponse로 끝나고 재시작하지 않는다. 시험 Fixture의 Drop도 stdin close+wait로 자기 프로세스를 회수한다(I8). |
| 4 | `launch_spec_and_lexical_paths_are_exact_without_process_or_file_reads`, `bad_paths_never_reach_server`: 정확한 path 한 인자, 역슬래시만 변환, 빈/상대/형제 폴더/부모 탈출/다른 드라이브/다른 UNC 공유/폴더 자체 거절과 미전송. ASCII 대소문자, 안쪽의 부모 참조, 한글·공백도 확인한다(HC-210). |
| 5 | `call_failures_preserve_original_mcp_results_and_never_resend`, `silence_remains_pending_until_close_or_caller_abandonment_without_retry`: RPC 거절·서버 종료·형태 오류·envelope/도구 오류·무응답·future 포기에서 수신 기록의 tools/call은 한 번이다. initialize/list도 재전송하지 않고 취소 메시지도 없다(I7). |
| 6 | `strict_carrier_envelope_and_known_field_types`, `failure_classes_are_distinct_and_tool_failure_retains_envelope_detail`, `call_failures_preserve_original_mcp_results_and_never_resend`: HC-207의 유일한 자리, 단일 JSON, 필수/타입/null/모르는 schema, busy/모르는 code, isError 우선과 envelope 세부 오류, JSON-RPC 거절/NoResponse/T026 InvalidResult의 원래 응답·구분을 확인한다. domain 형태 오류도 전체 응답을 유지한다. |
| 7 | `mixed_errors_keep_order_spelling_raw_and_limited_scope`, `bad_element_rejects_whole_list_with_index_and_original_element`, `duplicate_read_objects_fail_and_opaque_interiors_remain_raw`: 순서, 메시지 없는 위치 객체, 모든 위치 원문, 알려진 필드 타입, 원소 index와 발췌, 원문 값 내부의 중복 보존, samples, 세 잘림 상태를 확인한다(HC-088/196/211). |
| 8 | `empty_errors_and_three_truncation_states_never_claim_pass`: 빈 오류 목록도 LimitedStatic/NotProvided이며, 결과 타입에 PASS·실행 가능 필드가 없다. `limitation()`은 필수값/build/HW 준비 미보장과 Batch 참조 한계를 명시한다(HC-086/109, Q-17). |
| 9 | `mixed_errors_keep_order_spelling_raw_and_limited_scope`: 큰 정수·-0·문자열 공백/0 접두사·명령 이름을 그대로 보존하고 `row_reference()`로 반환한다. line은 기준 미정의 토큰으로만 보존한다(HC-211/166, Q-15). |
| 10 | `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`: 원래 경로, 송신 경로, 작업 폴더, MCP 개정, 도구 객체 원문, 결과 원문이 요청에 묶인다(문서 02 §5 L87, I3). revision과 저장 바이트는 호출자 책임이다. |
| 11 | 연결 시험에서 경로·형태 HC 목록과 미검증 상태를 확인한다. 해석 시험의 공통 helper도 성공/실패 모든 분기에서 `InspectOutcome::contracts()`의 HC-211 제공을 확인한다. 공개 Request/Ready/Unavailable/Response에도 같은 26개 근거가 있다. |
| 12 | `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`: 가짜 서버는 초기화와 검사 응답 전에 각각 ping을 보내고 실제 답을 받은 뒤에만 결과를 준다. 공개 표면대로 호출자가 `drive`로 사건과 응답을 함께 구동한다. 수신 기록에서 ping 답 둘을 확인한다(HC-193, 결정 6). |
| 13 | 제품 소스에서 `hilbench_inspect_script`, `HILBENCH_BUSY_POLICY` 등을 검색해 `src/wire.rs`만 확인했다(시험·fixture 제외). 전체 검사 상수는 wire.rs 62~85행이고 HC 주석이 붙어 있다. HC-211의 tc가 바뀌면 81행 `TC` 상수를 고친다. |
| 14 | `arbitrary_small_tool_results_are_total_and_deterministic`: 작은 임의 도구 결과 1,024개와 세 envelope fixture의 모든 문자 경계 접두사·각 문자 손상을 처리한다. panic은 시험 실패이며 동일 입력의 결과가 같다(ER-5). |
| 15 | 기존 `queries.rs`, `duplicates.rs`, `properties.rs`를 수정하지 않았다. 조회 본체 의미도 바꾸지 않았다. 전체 gate 통과. |
| 16 | `docs/interfaces/hbs_hilbench.md` 9.1~9.6에 수명·사건 구동·경로 판정·입출력·오류·잘림·검사 한계·행 찾기 전달·금지 가정을 적었다. |

`inspect_fixture_bytes_are_utf8_lf_without_bom`은 네 JSON fixture의 UTF-8/BOM 없음/LF도 검증한다.

## 설계 결정과 이유

1. **사건 구동은 호출자에게 둔다.** 세션 수명과 백그라운드 실행기가 모델 계층의 책임이므로, 세션과 별도 McpEvents를 제공한다. connect는 아직 미준비 상태이며 prepare가 초기화/목록 검증을 마친 뒤에만 검사할 수 있다. 사건을 유휴 중에도 소비해야 함을 API 주석과 문서에 명시했다. 제품 실행기 또는 일반 futures 의존은 추가하지 않았다.
2. **요청은 즉시 한 번 큐에 넣고, 응답 future는 세션을 소유하지 않는다.** 요청 당시 메타데이터를 future가 소유하여 결과를 revision에 묶는 자료로 남긴다. future 포기는 원격 취소가 아니며 재전송하지 않는다. 준비를 한 번 시작한 세션은 실패·포기해도 다시 준비하지 않는다.
3. **경로는 파일을 읽지 않는 보수적인 Windows 글자 비교다.** 드라이브/UNC 루트와 구성요소로 비교하고 `.`/`..`는 비교 중에만 정리한다. ASCII 대소문자만 무시한다. 장치 접두사, 비 Unicode, Win32에서 다른 글자로 해석될 수 있는 구성요소 등은 오류로 드러낸다. 송신은 역슬래시만 바꾼 원래 글자다. symlink/junction·8.3·실제 존재·저장·물리적 경계는 보장하지 않는다. 그 책임과 한계를 문서에 명시했다.
4. **결과를 판정으로 만들지 않는다.** 오류가 없다는 보고와 제한된 검사 범위, build 미제공을 별도 값으로 낸다. 문자열 오류를 분석하거나 위치를 추측하지 않는다. 위치 객체의 메시지가 없어도 원문과 제공된 위치 값은 남는다.
5. **이미 읽는 객체만 엄격하게 검증한다.** 조회와 같은 `hbs_rpc::object_fields`와 envelope 함수를 재사용한다. T026의 MCP 형태 오류는 그대로 올리고, 이 모듈의 내부 객체 중복은 domain 형태 오류다. RawJson 내부의 중복·숫자·escape는 재해석하지 않는다.
6. **isError는 도구 실패가 우선이다.** 그 안의 envelope 해석 결과 또는 해석 오류를 함께 남긴다. isError가 없거나 false여도 envelope의 ok가 별도로 유효해야 검사 결과다. 모든 실제 응답은 전체 Message를 보존한다.

## gate 출력

검증 명령은 수정 지시서대로 원래 brief를 사용했다. cargo는 순차 실행했다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md
```

최종 gate는 종료 코드 0이다. 로그는 `target/T027-gate-r2-final.log`다. 먼저 format 1건과 컴파일 1건을 수정했고, 중간 전체 gate도 통과했다(`target/T027-gate-r2-3.log`). 그 뒤 근거 접근자·추가 실패 사례·fixture 바이트 검증을 보강한 최종 트리로 다시 gate를 통과했다. 아래에는 실패 부분과 최종 요약부를 원문 그대로 싣는다.

format 수정 전:

```text
Diff in \\?\D:\hbstudio-wt\dev-a\crates\hbs_hilbench\src\inspect_tests.rs:588:
 async fn seen(events: &mut McpEvents) {
     loop {
         match events.next().await {
-            Some(McpEvent::Transport(Event::Message(message))) if matches!(message.kind, MessageKind::Notification { ref method } if method == "fixture/request_seen") => {
+            Some(McpEvent::Transport(Event::Message(message))) if matches!(message.kind, MessageKind::Notification { ref method } if method == "fixture/request_seen") =>
+            {
                 return;
             }
             Some(_) => {}
[gate] FAIL [format]: cargo failed (exit 1)
```

상수 수명 수정 전:

```text
error[E0515]: cannot return reference to temporary value
   --> crates\hbs_hilbench\src\wire.rs:546:5
    |
546 |        &[
    |  ______^-
    | | ______|
547 | ||         documented("HC-005"),
548 | ||         documented("HC-077"),
549 | ||         documented("HC-082"),
...   ||
572 | ||         assumed("HC-212"),
573 | ||     ]
    | ||     ^
    | ||_____|
    |  |_____returns a reference to data owned by the current function
    |        temporary value created here

For more information about this error, try `rustc --explain E0515`.
error: could not compile `hbs_hilbench` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_hilbench` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 요약부:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-0117e5f3607846ee88d3104ff2ea8908.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 새 표면: `InspectRequest`, `InspectSession`, `InspectReady`, `InspectUnavailable`과 그 이유, `InspectPending`, `InspectRecord`, `InspectResponse`, `InspectOutcome`, `Inspection`, `InspectDiagnostic`, `InspectLocation`, `InspectTruncation`, `InspectionScope`, `BuildInspection`, 경로 오류 값이다. 공개 타입은 `src/inspect.rs`에 있고 crate root에서 노출한다.
- 공통 `ShapeProblem`에 검사에 필요한 네 형태 종류를 더했다. 기존 조회의 필드·뜻·오류 동작은 바꾸지 않았다.
- 사건 구동: 호출자가 McpEvents를 초기화/검사/유휴/닫기 중 계속 소비한다. 실제 동시 구동 예는 `src/inspect_tests.rs::drive`와 ping 시험이다.
- 작업 폴더 안팎: `src/inspect_path.rs`, 설명 문서 9.2의 글자·구성요소 비교다. 파일 IO 없이 판단한다.
- 가짜 서버: `src/inspect_tests.rs::peer_entry`, test cfg 안에서만 컴파일되며 자기 시험 실행 파일만 libtest 인자로 띄운다. 기록은 `target/inspect-tests/`다. 제품 실행 파일이나 설정을 더하지 않았다.
- 상대 트랙용 fixture: `fixtures/inspect-tool.json`, `inspect-mixed.json`, `inspect-empty.json`, `inspect-busy.json`. 근거는 `fixtures/inspect-README.md`다.
- 연동 문자열의 유일한 제품 모듈: `src/wire.rs`. 예를 들어 HC-211의 tc 키 변경은 81행 `const TC: &str = "tc";`와 독립 fixture/기대값을 고친다. 내부 공개 필드나 행 찾기 접점에 wire 이름을 전파하지 않는다.

## 지시서와 다른 점, 남은 것

- 지시서와 다른 범위 변경 없음. r2가 승인한 시험용 futures 의존만 추가했다. 접점 10은 변경하지 않았다.
- 지시서상 범위 밖인 실제 `mcp serve --workspace` argv의 대역 실행 계약 시험은 T030이다. 이 작업은 해당 argv·환경·종료 정책의 구성을 프로세스 없이 검사하고, MCP 연결 시험은 libtest 인자의 내부 가짜 서버로 수행했다.
- 모델 계층의 저장 여부/revision 연결, 실제 행 찾기, UI, Batch/build 검사, job 실행·취소는 남아 있는 별도 범위다. 이 작업의 수용 기준 1~16에서 미완료로 남긴 항목은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- `fix-r2.md` 결정 1에 따라 `futures = =0.3.31`, default-features=false, std/async-await/executor를 dev-dependency로만 더했다. 기존 hbs_rpc 시험과 같은 구성이다. 라이선스는 MIT OR Apache-2.0이며 gate licenses/sources 검사 통과.
- r2의 lock 변경은 `hbs_hilbench` 항목의 `futures` 연결 한 줄뿐이다. 새 외부 패키지·버전 변경은 없다. r1의 serde 연결 삭제도 유지된다.
- 제품 일반 의존이나 비동기 실행기를 추가하지 않았다. 외부 소스 코드를 가져오지 않았다. 가짜 서버와 사건 동시 구동은 저장소 안의 기존 hbs_rpc 시험 사용 패턴을 참고했다.

## "연동 미검증"으로 둔 가정

모든 응답 종류와 로컬 거절에서도 근거를 제공한다. DocumentedUnverified와 AssumedUnverified 둘 모두 실제 연동 확인은 아니다.

- 문서 명시·미검증: HC-005, HC-077, HC-082, HC-085, HC-086, HC-087, HC-088, HC-095, HC-102, HC-103, HC-107, HC-109.
- 가정·미검증: HC-163, HC-164, HC-166, HC-167, HC-192, HC-193, HC-196, HC-200, HC-207, HC-208, HC-209, HC-210, HC-211, HC-212.
- 새 hilbench 계약 가정 제안 없음. 실제 서버의 개정·프레이밍·역방향 요청·envelope 자리/형태·위치 키·경로 수용·busy 환경 변수 효과를 확인했다고 주장하지 않는다. 대역 통과는 연동 확인이 아니다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T027 r2: D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\fix-r2.md를 읽고 수행
