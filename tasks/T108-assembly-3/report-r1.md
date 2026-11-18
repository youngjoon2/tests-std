# T108 r1 보고
- Instruction-Rev: 13
- task: T108-assembly-3 | round: 1 | status: done
- branch: task/T108-assembly-3 | commit: 10f031a8a1c0cce42da664cd81884a3faac6936b | gate: PASS

## 변경 요약

실행 파일에 명령 설명·검사 패널을 등록하고, 설정 창 키 등록과 슬롯의 닫기 확인 조회를 연결했다. 기존 Workspace, 지식 공급, 창별 UiAppearance를 전달하며 새 공급자나 실행 서비스를 만들지 않는다.

| 영역 | 제목 | 생성 함수 |
|---|---|---|
| 오른쪽 | 명령 설명 | hbs_view_command::create(workspace, knowledge, appearance, window, cx) |
| 아래 | 검사 | hbs_view_problems::create(workspace, appearance, window, cx) |

슬롯 패널 생성 시 CloseGuard::set_slot에 전달한다. 닫기 확인은 기존 원문 조회와 슬롯 조회를 합쳐 같은 문서 엔터티를 한 번만 표시한다. 설정 창의 Escape·Ctrl+W·Ctrl+F는 hbs_view_settings::install_keymap으로 등록하며, 기존 Ctrl+, 등록과 함께 입력창 보호 등록보다 먼저 호출한다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths·의존성 검사 PASS. crates/hbstudio/**와 Cargo.lock의 hbstudio 의존 두 줄만 변경. 뷰·셸·키트·모델·다른 매니페스트 변경 없음. |
| 2 명령 설명 | registered_command_reads_the_studio_supply_and_injected_selected_command: 오른쪽 등록과 그리기, 주입 전용 FakeAssemblyOnly 이름·허용 키 표시, 대역·연동 미검증, 등록 패널의 카드 요청이 Studio가 보관한 같은 공급자의 결과에 도달함을 검증. 요청 명령과 LoadedKnowledge Arc 동일성도 검사. |
| 3 검사 | registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run: 아래 등록·Studio 검사 목록·r0→r1 변경, hilbench 사유/결과 없음 문구, Project::run() None 확인. |
| 4 설정 키 | settings_clean_keys_close_only_settings_and_clear_the_retained_handle; settings_search_shortcut_returns_to_search_and_ctrl_comma_remains_inert; settings_escape_cancels_path_draft_before_closing_and_ctrl_w_discards_it; settings_registered_keys_are_suppressed_by_composition_after_product_startup. |
| 5 닫기 | slot_draft_native_and_menu_close_preserve_cancel_and_discard_without_writes; slot_draft_discard_never_confirms_or_writes_input; slot_ready_preview_cancel_keeps_preview_and_menu_discard_keeps_file; slot_calculating_preview_is_guarded_before_background_completion; source_and_slot_drafts_for_one_document_have_one_close_row. 실제 등록 슬롯 뷰를 편집하고 모델 미리보기 셀·원문·파일 바이트·대화 단추·창 수명을 확인. |
| 6 기존 시험 | T073 닫기, T103 모양·설정 창 수명·메뉴 첫 항목, T106 설정 조작 시험의 기존 단정을 유지. 가운데 탭 찾기만 수정했으며 아래 설명. |
| 7 시작 | missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries: 없는 가짜 설정 1 경로에서도 주 창과 새 패널이 그려지고 backend 조회는 0회. 기존 Test::new도 창 반환 시 조회 0회를 계속 단정. |
| 8 사용자 점검 | crates/hbstudio/README.md의 15분 점검표. 대역 세 사본, classified.csv, 부분 카드용 FAKE-card.csv 준비를 포함. 실제 Windows 점검은 사용자 확인 필요. |
| 9 보고·검증 | 이 보고의 등록표·문구·시험 설명·gate 원문·수와 시간. |

최종 gate는 345.949초, 종료 코드 0이다. 완료된 Cargo 결과 134개 블록의 합계는 1373 passed / 0 failed / 0 ignored이며, 블록에 표시된 실행 시간 합계는 258.73초다(빌드·도구 단계 시간과 구별).

| 대상 | 수 | 실행 시간 |
|---|---:|---:|
| 최종 gate의 hbstudio 단위 시험 | 43 (기존 31 + 새 12) | 27.59초 |
| 실행 파일 진단 시험 | 43 passed / 0 failed / 0 ignored | 29.51초, 빌드 포함 135.099초 |

새 시험은 패널 조립 3개, 설정 키 4개, 슬롯 닫기 확인 5개다. 진단 명령은 `cargo test --locked -j 2 -p hbstudio --bin hbstudio`였으며 최종 gate를 대체하지 않았다. 모든 cargo는 한 번에 하나, -j 2로 실행했다.

## 설계 결정과 이유

- 패널 생성 콜백은 기존 조립 패턴을 따른다. 명령 설명과 지식 상태 항목은 Studio가 보관한 공급자 엔터티를 공유한다. 새 패널을 위해 지식을 다시 조회하거나 실행 서비스를 열지 않는다.
- CloseGuard는 뷰별 상태를 해석하지 않고 각 뷰의 공개 uncommitted_documents 결과를 합친다. 슬롯 뷰가 생성되지 않았으면 조회할 슬롯이 없다. 문서 엔터티 동일성으로 중복을 제거하므로 같은 파일 이름의 서로 다른 문서를 합치지 않는다.
- 안내 DRAFT는 `편집 중인 입력을 먼저 확정하거나 취소하고, 미리보기를 반영하거나 버리세요`, 줄 표시는 `확정 전 입력·미반영 미리보기`로 바꿨다. 원문의 줄 입력과 슬롯의 칸·미리보기를 함께 덮는다. 고정 상태 어휘인 저장됨·Studio 검사·hilbench 검사·연동 미검증의 의미는 바꾸지 않았다. 취소는 입력을 남기며, 저장하지 않고 닫기는 입력 확정이나 문서 저장을 요청하지 않는다.
- assembly_tests의 assert_registered_panel_paint는 `tab-bar` 이름 대신 Shell::frame의 가운데 영역과 계약상 2rem 탭 높이로 클릭 지점을 찾는다. 아래 검사 패널에도 같은 이름의 탭 막대가 생기기 때문이다. Home/Right/End 전환, 왼쪽 배경 사각형, 글꼴·색·실제 행 그리기 단정은 그대로다. 메뉴 첫 항목과 기존 설정 시험은 바꾸지 않았다.
- 기존 Test::new의 초기화 본문을 with_tree로 나눠, 새 시작 시험이 생성한 target 임시 폴더 안의 미생성 파일 경로를 최초 설정으로 넘길 수 있게 했다. 기존 시험은 같은 Sandbox 생성·설정 읽기·창 생성 경로와 단정을 유지한다.
- 새 패널 시험은 기존 명령 패널의 NoopTextSystem 기반 TextPaint 기록기를 재사용한다. GPUI에 제출된 텍스트와 셸 배치를 확인하며 화면 캡처나 다른 창 열거가 아니다. 설정 IME 시험은 private 입력에 접근하지 않고 HbsSettings 문맥의 키트 입력으로 제품 초기화의 보호 등록을 검증한다.
- 계산 중 미리보기는 test executor를 진행시키기 전 Enter 사건 직후에 닫기 요청을 보내 확인한다. sleep·폴링·실제 대역 프로세스 없이 계산 중 상태를 재현한다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T108-assembly-3\brief.md
```

Final gate (exit 0):

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-4c2a0142d2014ebe91b850074670d48a.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

Gate 1 (exit 1, 49.220 seconds):

~~~text
error[E0616]: field `action` of struct `gpui::KeyBinding` is private
   --> crates\hbstudio\src\settings_window\tests.rs:147:44
    |
147 |                     .any(|binding| binding.action.name().ends_with(action))
    |                                            ^^^^^^ private field
    |
help: a method `action` also exists, call it with parentheses
    |
147 |                     .any(|binding| binding.action().name().ends_with(action))
    |                                                  ++

error[E0599]: no method named `focus_handle` found for reference `&hbs_view_source::SourceView` in the current scope
   --> crates\hbstudio\src\assembly_panel_tests.rs:183:39
    |
183 |         window.focus(&source.read(cx).focus_handle(cx), cx);
    |                                       ^^^^^^^^^^^^ method not found in `&hbs_view_source::SourceView`

error[E0599]: no method named `focus_handle` found for reference `&hbs_view_source::SourceView` in the current scope
   --> crates\hbstudio\src\close\slot_tests.rs:247:60
    |
247 |     f.cx.update(|window, cx| window.focus(&source.read(cx).focus_handle(cx), cx));
    |                                                            ^^^^^^^^^^^^ method not found in `&hbs_view_source::So
urceView`

error[E0502]: cannot borrow `cx` as mutable because it is also borrowed as immutable
  --> crates\hbstudio\src\assembly_panel_tests.rs:75:9
   |
74 |     let test = cx.foreground_executor().block_test(Test::new(
   |                --                       ---------- immutable borrow later used by call
   |                |
   |                immutable borrow occurs here
75 |         &mut cx,
   |         ^^^^^^^ mutable borrow occurs here

error[E0502]: cannot borrow `cx` as mutable because it is also borrowed as immutable
  --> crates\hbstudio\src\assembly_panel_tests.rs:92:31
   |
90 |     let test = cx
   |                -- immutable borrow occurs here
91 |         .foreground_executor()
92 |         .block_test(Test::new(&mut cx, Some("{}"), false));
   |          ----------           ^^^^^^^ mutable borrow occurs here
   |          |
   |          immutable borrow later used by call

Some errors have detailed explanations: E0502, E0599, E0616.
For more information about an error, try `rustc --explain E0502`.
error: could not compile `hbstudio` (bin "hbstudio" test) due to 5 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
~~~

Gate 2 (exit 1, 12.014 seconds):

~~~text
error: unnecessary use of `clone` to create a slice from a reference
  --> crates\hbstudio\src\close\slot_tests.rs:70:9
   |
70 | /         assert_eq!(
71 | |             slot.read_with(&self.cx, |panel, _| panel.uncommitted_documents()),
72 | |             [document.clone()]
73 | |         );
   | |_________^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_s
lice_refs
   = note: `-D clippy::cloned-ref-to-slice-refs` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::cloned_ref_to_slice_refs)]`

error: unnecessary use of `clone` to create a slice from a reference
   --> crates\hbstudio\src\close\slot_tests.rs:183:5
    |
183 | /     assert_eq!(
184 | |         slot.read_with(&f.cx, |panel, _| panel.uncommitted_documents()),
185 | |         [document.clone()]
186 | |     );
    | |_____^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_
slice_refs

error: unnecessary use of `clone` to create a slice from a reference
   --> crates\hbstudio\src\close\slot_tests.rs:268:9
    |
268 | /         assert_eq!(
269 | |             guard
270 | |                 .source
271 | |                 .as_ref()
...   |
275 | |             [document.clone()]
276 | |         );
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_
slice_refs

error: unnecessary use of `clone` to create a slice from a reference
   --> crates\hbstudio\src\close\slot_tests.rs:277:9
    |
277 | /         assert_eq!(
278 | |             guard
279 | |                 .slot
280 | |                 .as_ref()
...   |
284 | |             [document.clone()]
285 | |         );
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_
slice_refs

error: unnecessary use of `clone` to create a slice from a reference
   --> crates\hbstudio\src\close\slot_tests.rs:286:9
    |
286 |         assert_eq!(guard.drafts(cx), [document.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_
slice_refs

error: could not compile `hbstudio` (bin "hbstudio" test) due to 5 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
~~~

Gate 3 (exit 1, 532.405 seconds):

~~~text
failures:

---- assembly_tests::settings_keys::settings_registered_keys_are_suppressed_by_composition_after_product_startup stdout ----

thread 'assembly_tests::settings_keys::settings_registered_keys_are_suppressed_by_composition_after_product_startup' (60640) panicked at crates\hbstudio\src\settings_window\tests.rs:144:13:
assertion failed: bindings.iter().any(|binding| binding.action().name().ends_with(action))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- assembly_tests::panels::missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries stdout ----

thread 'assembly_tests::panels::missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries' (55344) panicked at crates\hbstudio\src\assembly_panel_tests.rs:67:9:
command-panel

---- assembly_tests::panels::registered_command_reads_the_studio_supply_and_injected_selected_command stdout ----

thread 'assembly_tests::panels::registered_command_reads_the_studio_supply_and_injected_selected_command' (15352) panicked at crates\hbstudio\src\assembly_panel_tests.rs:67:9:
command-panel

---- assembly_tests::panels::registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run stdout ----

thread 'assembly_tests::panels::registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run' (52116) panicked at crates\hbstudio\src\assembly_panel_tests.rs:67:9:
command-panel


failures:
    assembly_tests::panels::missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries
    assembly_tests::panels::registered_command_reads_the_studio_supply_and_injected_selected_command
    assembly_tests::panels::registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run
    assembly_tests::settings_keys::settings_registered_keys_are_suppressed_by_composition_after_product_startup

test result: FAILED. 39 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.88s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
[gate] FAIL [tests]: cargo failed (exit 101)
~~~

앞선 실패는 시험 준비·API 사용의 오류였으며 최종 코드에서 해결했다. gate 1은 private KeyBinding 필드 접근, SourceView에 없는 Focusable 호출, executor borrow를 고쳤다. gate 2는 시험 기대값의 불필요한 Entity clone을 slice::from_ref로 바꿨다. gate 3은 요소 ID를 debug selector로 조회하던 새 시험을 실제 selector·텍스트 기록으로 바꾸고, 일반 입력창의 Escape 예약을 설정 창 action 등록과 구별했다. 기존 시험 단정이나 제품 동작을 실패에 맞춰 바꾸지 않았다. 위 출력에 각 실패의 원문을 포함했다.

## 접점

공개 접점의 추가·변경·제안 없음. 기존 패널 생성 함수, SlotPanel::uncommitted_documents, hbs_view_settings::install_keymap을 소비한다. CloseGuard::set_slot은 실행 파일 내부 조립 접점이다. 다른 트랙이 소비할 새 fixture는 없다.

## 지시서와 다른 점, 남은 것

제품 범위 이탈 없음. 실행 서비스는 열지 않았고 `Project::run()`은 None이다. 따라서 hilbench 검사에는 `사용 불가(실행 서비스가 열리지 않음)`과 `결과 없음 · 연동 미검증`이 보인다. 통과나 문제 없음으로 표현하지 않는다. 실행 서비스 열기·연결·검사 서비스 지식 전달은 T107/C2 후속 범위다.

사용자 점검표에서 부분 카드용 FAKE-card.csv와 ExpectCanRx 행 선택을 추가했다. 대역 next-offset/next-part는 classified가 아닌 정상 catalog를 돌려주어 classified.csv의 Fake 명령으로는 카드를 찾을 수 없기 때문이다. 대역 README 및 responses의 시나리오 선택을 확인한 보완이며 실제 hilbench 의미를 추측하지 않는다.

실제 앱·견본 실행, 데스크톱 입력 합성, 화면·창 상태 읽기, 실제 hilbench·장비·AI 프로세스 실행은 하지 않았다. 실제 한글 IME·DPI·배치와 대역 세 시나리오의 앱 조합은 README 점검표대로 사용자 확인 필요다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 경로 의존 hbs_view_command·hbs_view_problems 두 줄만 추가했다. dev 의존은 추가하지 않았다. Cargo.lock의 hbstudio 항목에 동일한 두 줄만 추가됐으며 새 패키지·외부 버전·checksum 변경은 없다. 기존 lock에서 offline cargo metadata로 해석을 갱신했다. 외부 코드·자산 복사 없음. 저장소의 기존 시험 기록기와 주입 fixture를 사용했다. GPUI 공개 API는 기존 고정 Apache-2.0 출처를 따른다.

읽기 범위 실수: 설정 시험 API 검색 중 하위 작업이 cargo 체크아웃 전체에 rg를 적용하여 허용 목록 밖 패키지의 일치 줄 일부가 출력됐다. 해당 소스 본문을 추가로 열거나 복사·사용하지 않았고 이후 검색은 허용된 gpui 경로로 제한했다. 허용 밖 의존이나 코드를 변경에 포함하지 않았다.

## "연동 미검증"으로 둔 가정

새 가정·가정 목록 제안 없음. 명령 카드 HC-162·HC-203, 기존 공급자의 대역·연동 미검증 표시를 유지했다. 주입 backend의 성공과 창 없는 그리기 시험을 실제 hilbench·Windows 검증으로 승격하지 않는다.

## 매니저에게 요청

추가 의존성·접점 변경 요청 없음. README의 사용자 점검표와 후속 연결 화면 범위는 위와 같다.

## 사용자 지시

> [dev-b] T108 r1: D:\hbstudio-wt\coord\tasks\T108-assembly-3\brief.md를 읽고 수행
