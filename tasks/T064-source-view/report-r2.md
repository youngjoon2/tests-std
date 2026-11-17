# T064 r2 보고

- Instruction-Rev: 10
- task: T064-source-view | round: 2 | status: done
- branch: task/T064-source-view | commit: 826a6623e6ae963e2f19cfdd1d5f2eea5f50b1e6 | gate: PASS
- 기준: 2f99783b34ee493757af0188f9503936be36df9c. v2의 허락에 따라 r1의 빈 커밋을 버리고 이 기준으로 rebase했다.

## 변경 요약

`hbs_view_source`를 중앙 원문 패널로 등록했다. 물리 줄의 가상 목록, 원문 내용 편집, 위·아래 삽입, 삭제·이동, 공유 선택, 공통 undo/redo, 명시적 저장, 외부 변경 감지와 확인 후 다시 읽기를 제공한다. 줄 번호·종류·진단과 문서의 저장 상태를 함께 표시한다.

`hbs_project::workspace::Workspace`에 열린 프로젝트와 보이는 문서를 추가했다. 파일 열기 메뉴는 gpui 파일 고르기 API를 사용하고, 고른 경로의 열기와 문서 재사용은 T061 서비스에 맡긴다. 기존 T061 공개 표면과 매니페스트는 바꾸지 않았다.

제품의 파일 IO·프로세스 실행 코드는 추가하지 않았다. 파일을 직접 만드는 코드는 창 없는 시험과 `target` 아래 사용자 점검용 가짜 fixture 생성뿐이다. 실제 앱·AI 에이전트·hilbench는 실행하지 않았다.

## 수용 기준별 근거

아래 원문 시험은 `crates/hbs_view_source/src/tests.rs`, Workspace 시험은 `crates/hbs_project/src/workspace/tests.rs`에 있다. 모두 최종 gate에 포함됐다.

| 기준 | 근거 |
|---|---|
| 1 | 아래 cargo tree 원문. gate 구조·라이선스 검사 PASS. 일반 직접 의존은 승인된 네 개뿐이다. |
| 2 | 제품 소스는 hbs_doc/hbs_project/hbs_ui/gpui만 사용한다. 모든 문서 조작은 OpenDocument::submit, 파일 열기는 Project::open이다. |
| 3 | `draws_exact_physical_lines_bom_endings_unknown_and_unresolved_kinds`: BOM, CRLF/LF/CR 혼합, 끝 개행 없음, 주석·빈 줄·헤더·알 수 없는 명령 이름·깨진 행·인용 개행 후보를 그리기 기록의 번호/원문/종류로 검증한다. |
| 4 | `fifty_thousand_lines_construct_only_viewport_at_start_middle_end`: 50,000줄의 0/25,000/49,999 위치에서 생성 행 수가 그린 행 수+4 이하이며 40 미만이다. |
| 5 | `long_line_preview_is_bounded_but_input_keeps_full_value`: 한글 100,000글자를 가진 줄은 512 scalar까지만 그리며 잘림 표시가 있고, 입력값은 전체와 같다. |
| 6 | `diagnostics_never_use_a_different_stamp_during_preparation`: 새 스냅샷에 이전 준비 결과를 주입해도 종류·진단을 그리지 않는다. 첫 보기 시험은 진단 표시도 확인한다. |
| 7 | `workspace_switch_empty_error_and_missing_selection_are_visible`: 열기 실패 원인과 이전 문서 유지, 닫힘 뒤 snapshot=None/list count=0. render에는 열린 문서 없음과 오류 원문이 있다. |
| 8 | `line_confirm_cancel_noop_and_stale_preserve_bytes_and_input`: 내용 범위 밖 BOM/혼합 개행/앞뒤 바이트 동일, Esc 취소, 무변경 확정 때 DocumentEvent 0건과 stamp 불변을 확인한다. |
| 9 | 같은 시험과 `externally_removed_nonrow_keeps_draft_and_restores_list_focus`: 외부 편집·삭제 뒤 입력 보관/목록 포커스, 다시 열어 확정하면 Stale, 문서 불변. |
| 10 | `insert_above_below_empty_eof_choice_and_undo_are_single_transactions`, `row_delete_move_selection_rejection_and_form_history`, `nonrow_moves_and_deletes_keep_bom_mixed_endings_and_one_undo`, `empty_document_can_insert_first_line_and_reject_multiline_without_changes`: 첫 줄/EOF/빈 값/개행 선택/단일 이력/거절/행 선택 추적. 인용 개행의 미확정 경계는 DeleteRow/MoveRow 거절을 그대로 표시한다. |
| 11 | `row_delete_move_selection_rejection_and_form_history`: 직접 보낸 SetCell과 원문 편집을 같은 이력에서 차례로 되돌린다. 입력 중 단축키 시험은 문서 undo/redo가 나가지 않음을 확인한다. |
| 12 | 원문 편집 시험의 dirty→undo→clean, `save_success_conflict_failure_and_activation_reload_confirmation`의 시험 시각 600초 전진 후 디스크 불변. 자동 저장·타이머 없음. |
| 13 | 저장 시험에서 저장됨/충돌/실패 문구를 last_saves에서 검증하고 실패·충돌 뒤 dirty를 확인한다. 이 값은 render의 패널 머리에 연결된다. 실패는 시험 파일의 Win32 공유 모드 잠금으로 만든다. |
| 14 | 같은 저장 시험: 활성 사건 하나당 Detected 1건, 외부 변경 상태, 미저장 재읽기 확인·취소·승인, 확인 버튼 제거 후 목록 포커스, 승인 뒤 새 이력. |
| 15 | Workspace의 `visible_changes_notify_and_close_clears_even_with_external_handle`, 원문 문서 전환 시험. 다른 프로젝트/닫힌 문서의 표시를 거절하며 닫힘을 관찰해 비운다. |
| 16 | Workspace의 `opens_parent_project_reuses_documents_and_publishes_failures`: 첫 파일 부모 root, 프로젝트 재사용, 동일 파일 동일 엔터티, 오류 원인. `concurrent_open_uses_latest_choice_and_project_switch_rejects_old_completion`: 늦은 열기 완료 및 이후 잘못된 경로 요청도 격리한다. |
| 17 | `shared_selection_navigates_to_row_and_nonrow_clears_it`, 행 이동 시험, 문서 전환/삭제 시험: 외부 선택 reveal, 목록에서 Row 선택/비행 줄에서 clear, Missing 강조 제거. |
| 18 | `input_context_excludes_document_shortcuts_and_composition_actions`: Ctrl+Z/Y/S와 편집 조작 차단, 조합 중 Enter/Esc/화살표 보호. `sibling_input_regions_keep_tab_boundaries_and_hidden_draft_restores_focus`: 입력창을 가진 형제 FocusRegion 둘의 Tab 경계. `pointer_double_click_buttons_and_wheel_preserve_hidden_input_and_focus`: 가짜 더블 클릭·휠·버튼으로 보관/복원/확정과 포커스 검증. |
| 19 | hbstudio 변경은 Workspace 생성, 메뉴/중앙 패널 등록 및 필수 키맵 초기화 순서뿐이다. 기존 hbstudio 3개 시험과 region_focus 3개, hbs_shell/hbs_ui 시험이 그대로 통과했다. |
| 20 | 아래 사용자 확인 필요 점검표. 실제 실행 대신 빌드만 완료했다. |
| 21 | 아래 시험 수·시간, gate 출력, 출처·라이선스. |
| 22 | 최종 gate PASS. 기준부터 변경된 17개 파일 모두 승인 경로다. 커밋 후 작업 트리 깨끗함. |

추가로 `compact_layout_keeps_input_visible_inside_normal_source_region`은 시험 플랫폼의 900×520 창에서 형제 영역이 있어도 입력창이 창 내부에 있고 원문 목록에 양수 높이가 남는지 확인한다. 실제 픽셀 가독성 검증은 아니다.

## 설계 결정과 이유

### 편집과 줄바꿈

- 줄 편집은 시작 스냅샷의 `Line::content`에 대한 Replace 한 개다. 줄 끝 개행은 범위 밖이다. 확정 전 입력은 TextInput에만 있고 무변경 확정은 submit하지 않는다. CR/LF 입력은 거절한다.
- 삽입은 선택 줄의 개행, 없으면 바로 앞 줄의 개행을 쓴다. 둘 다 없으면 LF/CRLF 버튼을 선택한다. 빈 문서도 같은 선택을 거친다. EOF에 개행이 없으면 기존 마지막 바이트 뒤에 구분자와 새 줄 및 그 줄의 끝 개행을 추가한다. 빈 값도 실제 빈 물리 줄이 된다. 기존 바이트는 고치지 않는다.
- 데이터 후보·미확정 행은 DeleteRow/MoveRow만 사용한다. MoveRow의 Before(row)/End 접점에 따라 데이터 후보 행 순서에서 한 칸 옮긴다. 주석·빈 줄·헤더는 이웃 물리 줄과 이동하며 원문 삭제+삽입 두 Replace를 한 요청/한 이력으로 보낸다. 개행 없는 EOF를 건너 이동할 때 필요한 구분자를 명시적으로 추가하고, undo는 원래 바이트를 복원한다.
- UnresolvedRowBoundary 등 모델의 거절은 원인을 표시하고 끝낸다. 인용 개행 후보를 뷰에서 별도 CSV 행으로 해석하거나 원문 치환으로 재시도하지 않는다.
- 원문 편집/폼 편집/undo/redo/save/detect/reload의 상태 원천은 모두 T061 OpenDocument다. 뷰에는 Editor나 별도 이력이 없다.

### 준비와 표시

- LineIndex는 이 뷰의 백그라운드 실행기에서 스냅샷 stamp마다 한 번 준비한다. UI에만 필요한 한국어 종류/진단/물리 줄 인덱스이므로 모델 접점을 넓히지 않았다. 진단 입력의 순서는 가정하지 않는다.
- 결과 게시와 render에서 모두 현재 stamp인지 검사한다. 준비 전에는 원문·줄 번호와 준비 중 안내만 보인다. render에서 문서 전체 순회·해석·정렬·IO를 하지 않는다. 제거한 큰 준비 값/스냅샷은 백그라운드에서 해제한다.
- 줄당 원문은 앞 512 Unicode scalar까지 만든다. 보통 CSV 화면 폭보다 여유를 두면서 초장문 비용을 제한하는 상수다. 폭의 잘림은 키트 TruncatedLabel, 접두부 제한은 추가 `… 잘림`으로 표시한다. 전체 값은 입력창에서 볼 수 있다. 공백·탭·NBSP를 다른 기호로 바꾸지 않는다.
- 줄에는 종류 아이콘/문구, 진단 개수와 첫 진단을 표시한다. 선택 줄의 모든 진단은 아래 VirtualList에 있고 입력 중에는 편집 공간을 위해 이 보조 목록을 숨긴다. 심각도와 DiagnosticKind의 한국어 문구는 exhaustive 상수 매칭이다.

### 키와 포커스

| 조작 | 키/문맥 |
|---|---|
| 목록 이동 | 키트 Up/Down/Home/End |
| 편집 시작 | Enter, SourceList / 더블 클릭 |
| 확정·취소 | TextInput의 비조합 Enter·Escape |
| 아래·위에 삽입 | Ctrl+Enter / Ctrl+Shift+Enter, SourceCommands |
| 지우기 | Ctrl+Delete, SourceCommands |
| 위·아래로 이동 | Alt+Up / Alt+Down, SourceCommands |
| undo·redo | Ctrl+Z / Ctrl+Y, SourceCommands |
| 저장·다시 읽기 | Ctrl+S / Ctrl+Shift+R, SourceCommands |

앱은 셸과 원문 바인딩 뒤에 키트 조합 보호를 마지막으로 등록한다. 예약 키와 셸 KEYMAP은 사용하지 않는다. draft가 있으면 SourceCommands/SourceList 문맥 자체를 제거해 조합 중이 아닌 입력도 문서 단축키에서 제외한다. 버튼들은 키트 Button이고 셸 FocusRegion 안에 있다.

스크롤로 편집 줄이 숨거나 다른 편집으로 stamp가 바뀌면 입력을 보관하고 restore_hidden_focus로 목록에 돌아간다. 물리 줄에는 안정된 ID가 없으므로 외부 변경 뒤 삭제/이동 여부를 추측하지 않는다. 보관한 입력을 다시 열 수 있지만 원래 base는 유지해 Stale을 우회하지 않는다. 보이는 문서 자체가 달라지면 확정 전 입력을 버렸다는 안내를 보인다. 이미 submit한 조작은 이전 문서에서 처리하며, 오래된 완료가 새 draft를 닫지 않도록 draft 정체성을 확인한다.

### 저장과 문서 전환

마지막 저장 결과는 문서 엔터티별로 유지한다. 저장됨/충돌/실패는 현재 dirty와 별도 표시하며, 저장 중에도 T061의 상태를 그대로 본다. visible 변경과 창 활성 때만 DetectChange를 한 번 보낸다. 자동 저장·자동 재읽기·폴링은 없다. 미저장 재읽기의 확인·취소는 버튼과 Tab/Enter로 가능하며 닫힌 확인 컨트롤의 포커스도 목록으로 복원한다.

## gate 출력

최종 실행:

```powershell
.\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md
```

- 최종 gate: 120.73초, exit 0. 전체 739 passed, 0 failed, 0 ignored. 출력의 각 test result 소요 시간 합은 89.21초이며 컴파일·gate 부대 시간을 포함한 wall time과 다르다.
- 새 원문 시험 17개: 1.00초. Workspace 추가 시험 3개는 hbs_project의 86개 lib 시험에 포함되며 이 묶음은 1.84초다. 세 개만의 시간은 별도로 재지 않았다.
- 첫 r2 gate는 10.13초에 `let_unit_value`로 실패했다. 단위 반환 함수의 불필요한 let 바인딩을 제거했다. 두 번째 gate는 135.86초 PASS였고, 이후 재읽기 포커스와 늦은 요청 완료 처리를 보강해 위 최종 gate를 다시 실행했다.
- 점검용 `cargo build --locked -p hbstudio -j 4` 성공. cargo 출력 소요 시간 57.20초. 실행 파일은 띄우지 않았다.
- 전체 기록: 이 worktree의 `target/t064/gate-r2-1.log`, `gate-r2-2.log`, `gate-r2-3.log`, 각 `*-time.json`, `tree-r2.log`, `build-r2.log`.

최초 실패 부분 원문:

```text
error: this let-binding has unit value
  --> crates\hbs_view_source\src\lib.rs:82:21
   |
82 | /                     let _ = workspace
83 | |                         .update(cx, |workspace, cx| workspace.report_open_error(error, cx));
   | |____________________________________________________________________________________________^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_unit_value
   = note: `-D clippy::let-unit-value` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::let_unit_value)]`
help: omit the `let` binding
   |
82 -                     let _ = workspace
82 +                     workspace
   |

error: could not compile `hbs_view_source` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_view_source` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d40be707e4094829a40e6113c59ee890.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2의 추가 제안은 `docs/interfaces/hbs_project.md` 11절이다. `Workspace::default`, `project`, `visible`, `set_project`, `show_document`, `open_path`, `is_opening`, `open_error`, `report_open_error` 및 `WorkspaceError`를 공개한다. T061 10절은 수정하지 않았다.

U5는 같은 Workspace 엔터티를 관찰하고 show_document/set_project로 상태를 바꿀 수 있다. 반환된 열기 Task는 소유하거나 detach한다. 닫힌 문서는 visible=None으로 게시한다. 늦은 열기 완료는 Superseded로 구분하며 새 요청의 상태를 덮지 않는다. 소비자 fixture는 `src/workspace/tests.rs` 및 기존 `fixtures::PLAIN_TC`, `MIXED_TC`다. 다른 뷰를 참조하는 접점은 없다.

## 지시서와 다른 점, 남은 것

- v2 머리의 회차·기준·report-r2 지정이 하단에 남아 있는 r1 보고 문구보다 최신이므로 이를 적용했다. 검증도 brief-v2.md를 넘겼다. report-r1은 바꾸지 않았다.
- 실제 Windows 파일 고르기, 한글 IME, 글꼴 대체, 높은 DPI, 픽셀 가독성과 체감 성능은 관찰하지 않았다. 시험 플랫폼 결과를 실제 화면과 같다고 주장하지 않는다. 아래 점검표로 남긴다.
- 창 닫기 전 미저장 확인, 탐색/폼/설정/검사/실행 패널은 범위 밖이다. 지금은 창을 닫으면 저장하지 않은 편집을 잃는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 외부 패키지 없음. Cargo.lock은 새 workspace 패키지 hbs_view_source와 hbstudio의 hbs_project/hbs_view_source 연결만 추가했다. hbs_project/Cargo.toml은 불변이다.

`cargo tree --locked -p hbs_view_source -e normal --depth 1` 출력:

```text
hbs_view_source v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_source)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_doc)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_ui)
```

원문 패널과 편집 조립은 새 코드다. GPUI API와 시험 구성은 기존 hbs_ui/hbs_shell 및 Apache-2.0 GPUI의 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`을 참고했다. 경로는 `crates/gpui/src/app/context.rs`, `app.rs`, `platform.rs`, `window.rs`, `elements/canvas.rs`, `app/test_context.rs`다. `crates/hbs_view_source/NOTICE.md`와 `LICENSE-GPUI-APACHE`에 출처/라이선스를 두었다. GPL 앱 코드는 읽거나 옮기지 않았고 새 아이콘·글꼴·색상 자산을 들여오지 않았다. 기존 키트의 자산/NOTICE를 그대로 이용한다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 이 패널은 hbs_doc 원문과 진단을 표시하며 hilbench의 실행·인용·명령·시간 해석을 추가하지 않는다. 미확정 문법 후보는 원래 분류/진단과 바이트를 보존한다. 표시한 문서 진단은 hilbench 검사나 HW 결과가 아니다.

## 매니저에게 요청

새 의존성이나 범위 밖 접점 변경 요청 없음. Workspace 11절 제안을 리뷰·병합 후 U5가 공유할 수 있다. 실제 Windows 확인은 아래 사용자 점검표에 남겼다.

## 사용자 지시

> [dev-a] T064 r1: D:\hbstudio-wt\coord\tasks\T064-source-view\brief.md를 읽고 수행

> [dev-a] T064 r2: D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md를 읽고 수행

## 사용자 확인 필요 점검표 (약 9분 30초)

아래는 미실시 점검표다. 개발자가 실제 창을 열거나 입력을 합성하지 않았다. 준비한 파일은 모두 가짜 데이터이며 커밋하지 않는 `D:\hbstudio-wt\dev-a\target\t064\manual-r2`에 있다.

실행 명령:

```powershell
& 'D:\hbstudio-wt\dev-a\target\debug\hbstudio.exe'
```

1. **파일 열기·기본 표시 (1분)**: 앱 메뉴의 파일 열기…로 `sample.csv`를 연다. 주석·빈 줄·헤더·깨진 행·미확정 행의 원문, 번호, 진단을 확인한다. 같은 파일을 다시 열었을 때 같은 편집 상태인지 본다.
2. **한글 IME·포커스 (2분)**: 주석 줄을 Enter/더블 클릭으로 연다. 한글 조합 중 Enter·Esc가 문서를 확정/취소하지 않는지, 조합 확정 뒤 Enter가 줄 편집을 확정하는지 본다. 다른 줄은 Esc 취소한다. 입력 중 Ctrl+Z/Y/S가 문서를 조작하지 않는지, Tab이 현재 영역 안에서 도는지 확인한다.
3. **삽입·삭제·이동·공통 이력 (1분 30초)**: 버튼이나 Ctrl+Enter/Ctrl+Shift+Enter, Ctrl+Delete, Alt+Up/Down을 사용한다. 빈 값도 줄을 만드는지, Ctrl+Z/Y가 조작 한 번씩 되돌리고 되살리는지 본다. 미확정 경계에서 삭제/이동을 거절하고 원문을 유지하는지 확인한다.
4. **저장·충돌·실패·외부 변경 (2분)**: sample.csv를 편집하고 Ctrl+S의 저장됨을 확인한다. 미저장 편집이 있을 때 다른 프로그램에서 그 가짜 파일을 바꾼 뒤 Studio로 돌아와 디스크 변경 표시를 확인한다. 다시 읽기의 계속 편집/편집 버리고 다시 읽기를 확인한다. `read-only.csv`는 읽기 전용으로 준비했다. 이 파일을 편집·저장해 실패 원인과 미저장 유지를 확인한다.
5. **긴 줄·가상화 (1분 30초)**: `long.csv`의 잘림 표시와 Enter 후 전체 입력의 가로 이동을 본다. `50000.csv`에서 Home/End·휠로 처음/끝과 중간 구간을 넘겨 보며 끊김을 확인한다. 스크롤로 편집 줄이 숨으면 입력 보관 안내와 목록 포커스, 보관한 입력 열기가 동작하는지 본다.
6. **높은 DPI·종료 (1분 30초)**: 높은 DPI 환경에서 한글, 버튼, 줄 번호/진단과 입력창의 겹침·가독성을 확인한다. 이 항목은 해당 환경이 없으면 확인 필요로 남긴다. **지금은 창을 닫으면 저장하지 않은 편집을 잃는다.** 필요한 변경을 명시적으로 저장한 뒤 종료한다.
