# T114 r1 보고
- Instruction-Rev: 13
- task: T114-connect-ui | round: 1 | status: done
- branch: task/T114-connect-ui | commit: 3da0a924e8fe86c4c54c67fb40425029f1a05f1c | gate: PASS

## 변경 요약

- 상태 표시줄에 hilbench 연결 항목을 추가했다. 명시적 연결·다시 연결·협조적 끊기, 상태·대역·연동 미검증·다음 연결 적용 안내와 상세 팝업을 제공한다.
- 시작 Reload 뒤 동일한 설정·Workspace·지식 공급과 시작 때 얻은 SettingsLocations로 연결 서비스를 만든다. Studio가 서비스 수명을 보관하고, 프로젝트를 열면 실행 저장소가 열린다. 자동 연결·재연결·재시도는 없다.
- 연결·검사 사용 불가 사유를 모델의 사람용 문구로 옮겼다. 검사 패널은 연결 사유에 상태 표시줄 안내를 보이며 도구 목록 원문 펼치기를 유지한다.
- 접점 문서의 19.2.1·21.2.1과 두 패키지 README, 사용자 확인 필요 점검표를 작성했다. 새 패널·메뉴·설정·앱 키는 없다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | 최종 gate paths·dependencies PASS. 새 뷰 일반 의존은 gpui·hbs_project·hbs_ui뿐이다. 연결 뷰와 검사 가용성 코드에 IO 크레이트 이름이나 IO 타입의 match/Debug 출력이 없다. |
| 2 상태·사유 | 새 뷰의 pointer_actions_submit_once_and_preserve_pending_close, surrogate_and_changed_setting_follow_the_same_session, action_failure_keeps_original_description_and_rejection_is_immediate, disconnected_reasons_and_recent_events_are_prepared_by_the_model, unavailable_location_setting_and_storage_keep_reasons_and_disable_connect. 모델의 connection_text_* 세 시험이 여섯 상태·세 대역·모든 연결 거절·전송/스트림/driver 해제와 사건 문구를 확인한다. |
| 3 조작 | pointer_actions_submit_once_and_preserve_pending_close와 tab_enter_space_reach_actions_and_details_without_app_bindings에서 포인터·Tab·Enter·Space, 연결 한 번·끊기 한 번·미완료 close 유지·비활성 요청 0회를 확인한다. action_failure_*는 원래 실패 문구와 현재 조건의 즉시 거절을 확인한다. |
| 4 모델 문구 | connection_consumer.rs에 새 시험 6개. 기존 실패 description/원래 타입·사건 바이트 보존, 상태·거절·도구/경로·검사 갈래, 파일 오류의 경로·작업명·원래 IO 메시지·OS 코드 유무를 검증한다. |
| 5 조립 | registered_connection_opens_one_run_without_queries_and_drives_inspection_availability: 시작·프로젝트 열기에서 연결 0회/지식 조회 0회, 실행 서비스 동일 엔터티, 등록 항목 그리기, 명시적 클릭 후 연결 1회 및 같은 검사 서비스의 Available 전환, 동일 지식 Arc, 숨긴 패널과 별개 수명. |
| 6 검사 패널 | unavailable_reasons_are_visible_and_disable_both_actions 기존 시험의 연결/도구/원천 문구와 연결 안내·일반 경로 표시 단정을 갱신했다. 등록 검사 패널 시험은 실제 그리기 텍스트의 연결 안내와 r0→r1 Studio 진단 갱신을 확인한다. |
| 7 기존 | 전체 gate에서 기존 상태줄 2rem 높이·셸 영역 기반 탭 찾기·설정 키/IME·메뉴 첫 항목·닫기 확인·파일 수·없는 hilbench 경로의 조회 0회 시험을 유지했다. |
| 8 사용자 점검 | crates/hbstudio/README.md의 연결·hilbench 검사 15분 점검표. 정상/classified/init-error/no-tools/exit, 고정 검사 오류·위치·잘림, 설정 변경·끊기·임차 오류와 좁은 창/DPI를 적었다. 실제 앱·실제 대역·화면은 사용자 확인 필요다. |
| 9 보고 | 본 보고의 문구표·조립 순서·기존 단정 변경 이유·후속 후보·시험 수/시간·gate 원문. |

시험 수와 시간:

- 새 시험 14개: 모델 문구 6개, 연결 뷰 7개, 실행 파일 조립 1개.
- 최종 전체 gate: 140개 결과 묶음 합계 1,471 passed / 0 failed / 0 ignored. 묶음의 시험 시간 합계는 188.91초이며 빌드·도구 단계 시간과 구별한다.
- 최종 gate 경과는 251.0075655초(약 4분 11초), 종료 코드 0이다.

| 대상 | 최종 gate 시험 수 | 시험 시간 |
|---|---:|---:|
| 모델 connection_consumer | 23 (기존 17 + 새 6) | 0.11초 |
| hbs_view_connection | 7 | 0.15초 |
| hbs_view_problems | 17 | 1.95초 |
| hbstudio | 44 (기존 43 + 새 1) | 26.90초 |

통합 시험 실패 수정 뒤 진단 명령은 `cargo test --locked -j 2 -p hbstudio --bin hbstudio assembly_tests::panels::registered_connection_opens_one_run_without_queries_and_drives_inspection_availability -- --exact`였다. 1 passed, 1.56초, 빌드 포함 68.7453132초로 통과했고 이후 전체 gate도 통과했다. 모든 cargo는 하나씩, -j 2로 실행했다.

## 설계 결정과 이유

연결 항목은 연결/다시 연결, 끊기, 상태 요약 순서의 한 줄이다. Tab 순서도 같다. 긴 오류 사유가 조작 단추를 화면 밖으로 밀지 않도록 단추를 앞에 뒀다. 셸의 기존 가로 스크롤·초점 항목 드러내기를 사용한다. 요약을 누르면 창 크기 안의 스크롤 팝업으로 상세를 읽으며 상태 표시줄 높이는 바뀌지 않는다. 긴 사유를 넣은 400px GPUI 시험 창에서 단추의 좌표와 비활성 키 동작을 검증했다. 실제 DPI의 시각 품질은 사용자 점검 사항이다.

항목 문구(접점 2 §21·UX §3):

| 스냅샷 | 표시 | 동작 |
|---|---|---|
| NotConnected | 연결 안 됨 | 연결 |
| Unavailable | 사용 불가(사람용 이유) | 조건에 따라 연결 가능/비활성 |
| Connecting | 연결 중 | 연결·끊기 비활성 |
| Connected | 연결됨 | 다시 연결·끊기; 새 연결 조건은 별도 적용 |
| Disconnecting | 끊는 중 | 연결·끊기 비활성 |
| Disconnected | 끊김(전송 끝/사건 스트림 끝/사건 구동기 해제 등) | 다시 연결 |
| Unchecked / NotDeclared / Declared | 대역 여부 확인 안 됨 / 표시 없음 / 대역 시나리오 원문 | 실제 hilbench라는 추정 없음 |
| integration_notice / applies_on_reconnect | 연동 미검증 / 다시 연결하면 적용 | 기존 모델 값 그대로 |

더한 모델 문구(접점 2 §19.2.1·21.2.1):

| 표면 | 출력 |
|---|---|
| ConnectionViewSnapshot::text() | ConnectionText의 status·connect_unavailable·surrogate·details |
| ConnectionStatus Display | 여섯 상태와 사용 불가/끊김 이유 |
| ConnectionUnavailable Display | 프로젝트 없음, 실행 기록을 여는 중, 위치/저장소 오류, 실행 파일 설정 확인 중/사용 불가/제공 안 됨, 진행 중, 열기/동작 실패 |
| 연결 details | 실행 파일·작업 폴더·상태 폴더, 현재 연결 거절, 실패 원래 description, 연결 관찰·최근 사건, 계약 ID |
| InspectionUnavailable Display | 연결, 도구·경로, 원천, 바깥 변경, 진행 중, 등록 안 됨, 서비스 닫힘. 미저장 편집은 기존 저장 후 검사 안내 |
| InspectionUnavailable::details() | 연결 관찰·최근 사건 또는 요청 경로·작업공간·계약 ID. 도구 목록 원문은 기존 필드 유지 |

문구는 모델 변경 처리 때 준비한다. render에서 IO·정렬·사건 문구 계산을 하지 않는다. 최근 사건은 원래 순서이며 긴 원문은 앞부분 256자와 잘림 표시를 제공한다. 원래 사건·바이트·오류 타입은 그대로다. 원래 동작 실패 description도 수정 없이 상세에 싣는다. 없는 경로는 제공 안 됨으로 보인다. 연결됨을 기능 지원이나 job 성공으로 쓰지 않는다.

조립 순서:

1. 시작 때 얻은 SettingsLocations로 SettingsService를 만들고 Reload 완료를 기다린다.
2. 같은 settings/workspace로 KnowledgeSupply를 만든다.
3. 같은 세 엔터티와 보관한 locations로 ConnectionService를 만든다. 제품은 new, 시험은 같은 factory 인자로 with_backend를 주입한다.
4. Studio가 지식·연결 서비스를 보관하고 셸에 connection 상태 항목을 등록한다.
5. 프로젝트 열기와 지식 전달은 기존 연결 모델에 맡긴다. 검사 패널은 기존 프로젝트의 실행/검사 서비스를 읽는다. 별도 지식 전달이나 연결 호출을 추가하지 않았다.

기존 시험 변경:

- registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run은 이름과 단정을 with_run/사람용 연결 사유로 바꿨다. Studio 진단·revision 갱신 의미는 유지한다.
- 검사 패널의 기존 Dormant·ToolAbsent 단정을 각각 연결 안 됨·검사 도구 제공 안 됨으로 바꿨다. 같은 시험의 ScriptMismatch Debug 단정도 요청 파일과 열린 문서가 다름으로 바꿨다.
- 지시서의 문제 3 목록 외에 registered_command_reads_the_studio_supply_and_injected_selected_command에도 run().is_none() 단정이 있었다. 새 조립에서 필연적으로 달라지는 이 부수 단정만 is_some()으로 바꿨다. 동일 지식 공급자·선택 명령·원문/출처·조회 3회라는 시험 목적은 유지했다.
- 기존 지식 fixture는 연결 fixture가 포함하는 동일 모듈을 use 별칭으로 공유한다. 중복 모듈 컴파일을 피하면서 기존 시험 자료와 동작은 유지한다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T114-connect-ui\brief.md
```

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 23 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-504d865350d94cdba5ab3a3e55343eb4.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T114_GATE_EXIT=0
T114_GATE_SECONDS=251.0075655
~~~

초기 실패와 수정:

1. 연결 fixture가 내부에서 knowledge fixture를 포함하는데 조립 시험이 별도로도 포함하여 duplicate_mod 경고가 났다. 동일 모듈 use 별칭으로 수정했다.
2. 그 공유로 불필요해진 기존 knowledge trait import 세 개를 제거했다.
3. 새 뷰 시험의 focus_handle 참조와 cx 가변 대여가 겹쳐, 먼저 핸들을 clone한 뒤 focus를 호출하도록 수정했다.
4. 전체 공유 fixture 중 해당 소비자가 쓰지 않는 공개 필드·메서드에 dead_code 경고가 났다. 재사용 fixture 모듈에만 allow(dead_code)를 두고 이유를 주석에 적었다. 제품 코드나 시험 실행을 생략하지 않는다.
5. 새 통합 시험의 동작 단정은 통과했으나 마지막 임시 폴더 삭제에서 Windows 공유 위반이 났다. 시험이 보관한 서비스 핸들을 App::update 밖에서 내려놓아 GPUI 엔터티 해제 처리가 남아 있었다. 기존 검사 서비스 시험과 같은 App::update 안의 drop으로 바꾸고, 실행 서비스 WeakEntity가 해제됐다는 단정을 추가했다. 표적 시험은 1 passed, 1.56초(빌드 포함 68.7453132초)로 통과했다. 제품 수명 로직은 변경하지 않았다.

~~~text
error: file is loaded as a module multiple times: `crates\hbstudio\src\..\..\hbs_project\fixtures\knowledge.rs`
  |
  = help: replace all but one `mod` item with `use` items
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#duplicate_mod
  = note: `-D clippy::duplicate-mod` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(clippy::duplicate_mod)]`

error: could not compile `hbstudio` (bin "hbstudio" test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T114_GATE_EXIT=1
T114_GATE_SECONDS=48.7656521
~~~

~~~text
error: unused imports: `KnowledgeBackend`, `KnowledgeSource`, and `QueryFuture`
  --> crates\hbstudio\src\assembly_tests.rs:11:17
   |
11 |     knowledge::{KnowledgeBackend, KnowledgeQuery, KnowledgeSource, QueryFuture},
   |                 ^^^^^^^^^^^^^^^^                  ^^^^^^^^^^^^^^^  ^^^^^^^^^^^
   |
   = note: `-D unused-imports` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(unused_imports)]`

error: could not compile `hbstudio` (bin "hbstudio" test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T114_GATE_EXIT=1
T114_GATE_SECONDS=38.251741
~~~

~~~text
error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
   --> crates\hbs_view_connection\src\tests.rs:111:13
    |
111 |             window.focus(&self.status.read(cx).details_focus, cx);
    |             ^^^^^^^-----^^^^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^^
    |             |      |                       |
    |             |      |                       immutable borrow occurs here
    |             |      immutable borrow later used by call
    |             mutable borrow occurs here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `hbs_view_connection` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T114_GATE_EXIT=1
T114_GATE_SECONDS=24.0841229
~~~

~~~text
error: fields `supply`, `opens`, and `locations` are never read
   --> crates\hbs_view_connection\src\..\..\hbs_project\fixtures\connection.rs:304:9
    |
300 | pub struct Harness {
    |            ------- fields in this struct
...
304 |     pub supply: Entity<KnowledgeSupply>,
    |         ^^^^^^
...
308 |     pub opens: Arc<AtomicUsize>,
    |         ^^^^^
309 |     pub locations: SettingsLocations,
    |         ^^^^^^^^^
    |
    = note: `-D dead-code` implied by `-D warnings`
    = help: to override `-D warnings` add `#[expect(dead_code)]` or `#[allow(dead_code)]`

error: methods `run`, `connect`, `disconnect`, and `reload_knowledge` are never used
   --> crates\hbs_view_connection\src\..\..\hbs_project\fixtures\connection.rs:412:12
    |
327 | impl Harness {
    | ------------ methods in this implementation
...
412 |     pub fn run(&self) -> Entity<RunService> {
    |            ^^^
...
416 |     pub fn connect(&self) -> Result<(), ConnectionUnavailable> {
    |            ^^^^^^^
...
420 |     pub fn disconnect(&self) -> Result<(), ConnectionUnavailable> {
    |            ^^^^^^^^^^
...
430 |     pub fn reload_knowledge(&self) {
    |            ^^^^^^^^^^^^^^^^

error: struct `Sandbox` is never constructed
  --> crates\hbs_view_connection\src\..\..\hbs_project\fixtures\knowledge.rs:80:12
   |
80 | pub struct Sandbox(pub PathBuf);
   |            ^^^^^^^

error: could not compile `hbs_view_connection` (lib test) due to 3 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
T114_GATE_EXIT=1
T114_GATE_SECONDS=20.76946
~~~

~~~text
failures:

---- assembly_tests::panels::registered_connection_opens_one_run_without_queries_and_drives_inspection_availability stdout ----

thread 'assembly_tests::panels::registered_connection_opens_one_run_without_queries_and_drives_inspection_availability' (33900) panicked at crates\hbstudio\src\..\..\hbs_project\fixtures\knowledge.rs:109:46:
called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    assembly_tests::panels::registered_connection_opens_one_run_without_queries_and_drives_inspection_availability

test result: FAILED. 43 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.80s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
[gate] FAIL [tests]: cargo failed (exit 101)
T114_GATE_EXIT=1
T114_GATE_SECONDS=762.983809
~~~

## 접점

- 추가 제안: 접점 2 §19.2.1·21.2.1의 사람용 문구 API. 기존 서비스 조건·전이·원문 필드는 바꾸지 않았다.
- 새 뷰 생성: ConnectionStatusView::new(Entity<ConnectionService>, Entity<UiAppearance>, cx). 관찰 표면은 presentation() -> &ConnectionPresentation이다. 생성/키보드/표시 계약은 crates/hbs_view_connection/README.md에 있다.
- 소비자 fixture는 기존 crates/hbs_project/fixtures/connection.rs의 Harness·Peer를 그대로 쓴다. 추가 문구 소비자 시험은 tests/connection_consumer.rs다.

## 지시서와 다른 점, 남은 것

- 지시서가 열거하지 않은 명령 패널 시험의 run 없음 부수 단정과 검사 Source ScriptMismatch 문구 단정도 새 동작에 맞췄다. 위의 이유와 범위를 제외한 기존 시험 의미는 바꾸지 않았다. 수정 가능 경로 밖 변경은 없다.
- 검사 결과 쪽 Debug 문구는 지시서대로 남겼다. 후속 후보는 위치 지원, MCP 원래 오류, 도구 isError/envelope, 검사 응답 형태 오류, 결과 불명의 응답 없음/전송 오류, MCP 거절·기타 오류, 미확정 위치 이유, P4 행 잇기의 바이트 차이·읽기 실패·원천 불일치/미지원 등이다.
- 실제 앱·대역 실행 파일·실제 에이전트를 이번 추가 시험에서 띄우지 않았다. 데스크톱 입력·스크린샷·실제 창 상태 읽기를 하지 않았다. GPUI TestPlatform의 입력·좌표·그리기 기록만 썼다.
- 실제 hilbench 연동, 실제 화면·한글 IME·높은 DPI와 대역 조합은 README 점검표대로 사용자 확인 필요다.
- 검증 로그와 metadata는 target 아래 로컬 생성물로 남겼다. 성공한 시험 폴더는 fixture가 정리한다.
- 중간 통합 시험 실패의 진단 폴더도 target 아래에 남겼다. 최종 성공한 시험은 임시 폴더 삭제까지 완료한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 새 workspace member hbs_view_connection. 일반 의존 gpui·hbs_project·hbs_ui, dev 의존 gpui test-support와 futures =0.3.34(std·async-await·executor, 기본 기능 없음).
- hbstudio 일반 의존에 새 뷰, dev 의존에 같은 futures를 더했다.
- Cargo.lock은 새 뷰 항목과 hbstudio 의존 두 줄만 변경됐다. 외부 패키지 버전·checksum·추가 외부 패키지 변경은 없다. 기존 lock에서 offline cargo metadata로 갱신했다.
- 외부 코드·자산 복사 없음. 저장소의 지식 상태 뷰 패턴, 키트, 공개 fixture와 NoopTextSystem 텍스트 기록기를 재사용했다. GPUI 공개 API는 기존 고정 Apache-2.0 출처를 따른다.

## "연동 미검증"으로 둔 가정

기존 run::INTEGRATION_NOTICE와 계약 ID 목록을 그대로 보인다. 기존 HC-097·HC-168 및 검사/실행 계약 상태를 승격하지 않는다. 대역 표시 없음은 실제 hilbench의 증거가 아니고, 연결/끊김은 job 성공/취소/실패가 아니다. Studio 상태 폴더를 hilbench state-dir로 해석하지 않는다. 새 가정 목록 제안은 없다.

## 매니저에게 요청

추가 의존성·범위·접점 변경 요청 없음. 사용자 확인 필요 점검표와 위 검사 결과 문구 후속 후보를 남긴다.

## 사용자 지시

> [dev-b] T114 r1: D:\hbstudio-wt\coord\tasks\T114-connect-ui\brief.md를 읽고 수행
