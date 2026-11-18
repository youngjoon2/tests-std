# T112 r2 보고
- Instruction-Rev: 13
- task: T112-slot-structure | round: 2 | status: done
- branch: task/T112-slot-structure | commit: c40f8de350c14c9d8767488556ea7f3f5fb25618 | gate: PASS

## 변경 요약

슬롯 패널에서 행 앞·슬롯 끝 삽입, 행 삭제·복제·이동, 행·슬롯·TC 번호 변경, 슬롯·TC 복제·삭제, 새 슬롯·새 TC를 SlotCommand의 미리보기와 명시적 반영으로 수행한다. 실제 편집은 기존 모델의 한 이력 단계다.

r2 결정대로 네 칸 입력은 InsertRow에만 둔다. NewSlot·NewTestCase는 번호·자리로 네 칸이 빈 행 하나를 만들며, 이후 값 편집은 별도 단계다. r1 빈 커밋 뒤에 이어서 커밋하고 rebase하지 않았다.

넣을·지울 원문, 옮길 행의 전후 물리 줄과 기존 다섯 계획 영향을 가상 목록에 표시한다. 삭제 원문의 깨진 줄 표시와 이유, 목록 밖 개수 요약을 요청 당시 게시 문서에서 백그라운드로 준비한다. 구조 입력·미리보기·줄바꿈 선택 대기는 기존 닫기 조회에 포함된다.

## 수용 기준별 근거

| 기준 | 시험·근거 |
|---|---|
| 1 경계·기존 동작 | gate 경로 검사. 기존 KEYMAP 18개 그대로, 기존 시험 기대값 변경 없음. editing_tests.rs는 공용 시험 helper의 가시성만 조정 |
| 1-1 닫기 | structure_draft_and_preview_are_in_close_query_through_receipt: 입력·Calculating·Ready·Submitted·실제 완료. 번호 폼, 취소, Stale, NewlineRequired도 관련 시험에서 조회 |
| 1-2 원문·깨진 줄 | deleted_raw_rows_keep_exact_source_and_only_their_own_model_diagnostics, group_deletions_list_disjoint_model_rows_and_exclude_unplaced_short_row, unresolved_and_quoted_line_break_rows_are_rejected_without_fabricated_removals, deletion_summary_is_visible_and_short_raw_row_is_explicitly_deletable |
| 2 행 명령 | row_structure_keys_preview_exact_bytes_and_one_undo: 앞·끝 삽입/삭제/복제/이동 End·Before. BOM·CRLF/LF·주석·빈 줄·EOF 없음, 손계산한 전체 바이트, 한 번 Undo |
| 3 번호 | renumber_none_empty_and_unreadable_numbers_remain_distinct: Row·Slot·TC 각각 TC/Sequence의 None·Some(빈 문자열), 01 글자와 미배치. 복제·생성 시험에서 빈 초기값 |
| 4 그룹·생성 | group_structure_includes_separated_rows_and_preserves_comments, new_slot_and_case_use_explicit_document_positions_and_blank_cells: 떨어진 행 전부, 원문 목록, 반영과 한 번 Undo |
| 5 줄바꿈 | header_only_new_case_requires_explicit_newline_and_retries_with_lf: 끝 줄바꿈 없는 헤더에서 실패 원인→명시적 LF→빈 행 생성 |
| 6 legacy | legacy_timeout_group_copy_is_an_explained_failure_without_writes: 슬롯·TC 복제 원인·문서·디스크·이력 불변 |
| 7 ID | inserted_preview_ids_never_change_selection_or_cursor: 복제 삽입/Undo 이력으로 live와 preview 새 ID가 다른 상황을 만들고 기존 선택·커서 유지, 실제 새 게시 행 표시 |
| 8 키 | 기존 키 시험, 새 구조 조작 키 시험, keyboard_only_insertion_reaches_every_field_and_structure_does_not_delete_a_param, insert_command_uses_alias_spelling_and_composition_blocks_confirmation. 초기 install_keymap 뒤 install_text_input_keymap |
| 9 비용 | ten_thousand_row_document_tc_duplication_keeps_both_lists_virtualized: 실제 1만 행 문서의 TC 복제 미리보기, 시작/중간/끝 두 목록의 생성 수·paint 수 상한 |
| 10 사용자 확인 | 아래 10분 점검표. 실제 Windows 모양·IME는 사용자 확인 필요 |
| 11 보고·gate | 아래 키·자리·비용·검증 기록과 최종 gate |

## 설계 결정과 이유

### 입력·키·단추·자리

기존 편집 자리에서 한 대상의 구조 폼을 연다. InsertRow는 Command ComboBox와 Params·WindowTime·Description TextInput, 그룹 복제·생성은 빈 번호 입력이다. Renumber는 두 번호 모두 그대로(None)에서 시작하며 토글한 새 글자만 Some으로 전달한다. trim·번호 계산·충돌 검사·값 보정은 없다. 명령 후보는 기존 catalog 검색과 철자/alias 경로를 재사용한다.

| 키 | 동작 |
|---|---|
| Alt+I / Alt+Shift+I | 선택 행 앞 / 그 슬롯 끝 삽입 |
| Alt+Delete | 커서의 행·슬롯·TC 삭제 미리보기 |
| Alt+D | 행 복제 미리보기 / 슬롯·TC 복제 번호 입력 |
| Alt+R | 행·슬롯·TC 번호 바꾸기 |
| Alt+M | 행 이동 |
| Alt+N / Alt+Shift+N | 새 슬롯 / 새 TC |
| Alt+B / Alt+A / Alt+E | 폼의 자리: 현재 커서 행 앞 / 뒤 / 끝 |
| Alt+1 / Alt+2 | TC# / Sequence 그대로·새 글자 토글 |
| Alt+L / Alt+C | NewlineRequired에 LF / CRLF로 재요청 |
| Ctrl+Shift+Enter | 구조 폼 확정→미리보기. 입력·확정 단추의 Enter도 동일 |
| 기존 Ctrl+Enter / Escape / Ctrl+Z | 반영 / 입력·미리보기 버림 / 한 번 되돌리기 유지 |

새 16개 바인딩은 HbsSlot 문맥의 STRUCTURE_KEYMAP에 있고 기존 18개 KEYMAP은 그대로다. 기존 Insert·Ctrl+Insert·Delete는 Params 쌍용이다. Params 쌍 커서에서는 부모 행 구조 명령을 열지 않고 데이터 행을 먼저 고르도록 안내한다. 예약 F키·셸 키를 쓰지 않는다. 구조 열기 단추 8개는 패널 폭에 따라 줄바꿈한다. 기존 목록·접기 Tab 순환에 끼워 넣지 않고, 폼의 입력·자리·번호·줄바꿈 단추는 보일 때만 순환에 참여한다.

행 삽입은 현재 행 앞 또는 슬롯 끝, 이동은 원래 슬롯 끝, 새 슬롯·새 TC는 문서 끝에서 시작한다. 열린 폼에서 목록 커서를 옮기고 Alt+B/A/E 또는 자리 단추로 목적지를 고정한다. 행 삽입·이동에는 뒤 자리를 제공하지 않고 모델의 Before/End만 쓴다. 고정된 원래 대상과 목적지는 게시 문서에서 조회한 물리 줄·TC/Sequence로 표시한다. 주석/빈 줄을 어느 그룹에 귀속시키거나 경계를 보정하지 않는다. 다른 슬롯을 목적지로 고르면 RowOutsideSlot 원인이다.

처음 줄바꿈은 None이며 NewlineRequired에만 LF·CRLF 선택을 연다. 재요청은 보관한 원래 명령의 줄바꿈만 바꾸고 문서 stamp·catalog 세대를 다시 검사한다. 자동 재요청이나 재반영은 없다. 대기 중 번호/내용이 남으므로 닫기 조회에 포함하고, 버튼이 사라질 때 목록으로 포커스를 복원한다.

### 원문·깨진 줄·비용

모델의 PreviewRow.source를 변경 없이 넣고 끝 줄바꿈 종류를 별도 문구로 보인다. 긴 줄의 전체 내용은 기존 TruncatedLabel 툴팁이다. 줄을 다시 CSV 칸으로 해석하거나 어느 슬롯의 행이라는 이름을 붙이지 않는다. 이동은 모델이 보고한 전후 물리 줄만 보인다.

삭제 판정은 요청 당시 게시 Arc<Document>의 RowId→물리 줄을 사용한다. LineKind::Unresolved 또는 그 줄의 진단이 있으면 깨진 줄이며, 해당 이유를 원문 뷰와 같은 낱말로 표시한다. 진단 순서를 가정하지 않고 HashMap으로 묶으며 헤더 진단을 다른 행에 붙이지 않는다. 요약도 같은 백그라운드 준비에서 계산하고 목록 밖에 둔다.

| 자료 | 실제 모델 동작과 표시 |
|---|---|
| 정상 데이터 행 | DeleteRow 및 해당 DeleteSlot/DeleteTestCase에 포함. 그 줄 진단이 없으면 깨진 표시 없음 |
| 다섯 칸 ColumnCount | DeleteRow 가능, 오류·컬럼 수 이유 표시. TC/Sequence를 확정할 수 없어 그룹 색인에서 빠져 그룹 삭제에는 미포함 |
| 비정수 WindowTime | DeleteRow와 해당 그룹 삭제에 포함, 미확정·WindowTime 표기 이유 표시 |
| LineKind::Unresolved·인용 안 줄바꿈 | 모델이 DeleteRow의 UnresolvedRowBoundary로 거절하며 그룹 색인에서도 빠짐. 성공 미리보기나 깨진 삭제 수를 지어내지 않음 |
| CRLF·LF 혼합 | 원문과 끝 줄바꿈을 유지. 모델이 해당 줄에 MixedLineEndings 진단을 준 경우 그 이유로 깨진 표시 |
| 마지막 행 끝 줄바꿈 없음 | 삭제 원문에 줄바꿈을 추가하지 않고 없음으로 표시 |

삽입 행은 미리보기 ID로 원래 문서에서 분류를 찾을 수 없어 깨진 줄 표시를 붙이지 않는다. 원문은 모두 표시한다. 미리보기 ID로 새 행을 선택하거나 포커스를 옮기지 않는다. 반영 뒤 새 게시 결과를 표시하고 기존 커서·공유 선택 규칙을 유지한다.

목록은 기존 고정 높이 가상 목록(6행 영역)을 재사용한다. 준비와 진단 순회·문구 생성은 백그라운드, render는 고정 컨트롤과 보이는 범위만 만든다. 1만 행 비용 시험의 복제 대상 TC는 1행이고 다른 TC에 9999행을 둔다. 실제 영향 미리보기 목록이 1만 개 이상이며 시작·중간·끝에서 주 목록 생성 <40, 미리보기 생성 <16과 paint+4 이하를 단정한다. 모델 §14.5의 K회 전체 재해석 비용 때문에 1만 행 전체를 한꺼번에 복제하는 메모리/시간 부하는 만들지 않았다. 릴리스 지연 목표를 측정한 결과는 아니다.

## gate 출력

최종 4차 gate PASS. 실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T112-slot-structure\brief.md
```

- 추가 시험 20개, 슬롯 뷰 총 78개(기존 58개 포함): 11.19초.
- hbstudio 조립·닫기 시험 43개: 25.31초. T103·T108 시험 포함.
- 워크스페이스 전체 1410개 통과, 실패·무시 0개(doctest 포함). 각 시험 바이너리가 출력한 실행 시간의 합은 307.48초이며 전체 경과 시간과 다르다.
- 최종 gate 경과 시간: 390.8238276초. clippy 8.57초, test profile 빌드 21.75초. 시간은 디버그 빌드의 관측값이며 성능 보장값이 아니다.
- 최종 git diff --check 통과. r1 뒤의 단일 구현 커밋, 변경 13개 모두 허용 경로 안이며 작업 트리는 깨끗하다.

슬롯 뷰와 실행 파일 시험 결과 원문:

```text
test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.19s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.31s
```

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-3739ff0460934d4c905185100e398813.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

앞선 실패와 수정, 실패 부분 원문:

1차 실패: 62.388142초. 선택의 hbs_doc::SlotKey를 명령의 hbs_plan::SlotKey로 명시 변환했다.
```text
error[E0308]: mismatched types
   --> crates\hbs_view_slot\src\panel\structure.rs:134:80
    |
134 |                 Some(SelectionTarget::Slot(slot)) => SlotCommand::DeleteSlot { slot },
    |                                                                                ^^^^ expected `hbs_plan::SlotKey`,
 found `hbs_doc::SlotKey`
    |
    = note: `hbs_doc::SlotKey` and `hbs_plan::SlotKey` have similar names, but are actually distinct types
note: `hbs_doc::SlotKey` is defined in crate `hbs_doc`
   --> crates\hbs_doc\src\diff.rs:8:1
    |
  8 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^
note: `hbs_plan::SlotKey` is defined in crate `hbs_plan`
   --> crates\hbs_plan\src\model.rs:21:1
    |
 21 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^

error[E0308]: mismatched types
   --> crates\hbs_view_slot\src\panel\structure.rs:144:21
    |
144 |                     slot,
    |                     ^^^^ expected `hbs_plan::SlotKey`, found `hbs_doc::SlotKey`
    |
    = note: `hbs_doc::SlotKey` and `hbs_plan::SlotKey` have similar names, but are actually distinct types
note: `hbs_doc::SlotKey` is defined in crate `hbs_doc`
   --> crates\hbs_doc\src\diff.rs:8:1
    |
  8 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^
note: `hbs_plan::SlotKey` is defined in crate `hbs_plan`
   --> crates\hbs_plan\src\model.rs:21:1
    |
 21 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^

error[E0308]: mismatched types
   --> crates\hbs_view_slot\src\panel\structure.rs:161:77
    |
161 |                     Some(SelectionTarget::Slot(slot)) => NumberTarget::Slot(slot),
    |                                                          ------------------ ^^^^ expected `hbs_plan::SlotKey`, fo
und `hbs_doc::SlotKey`
    |                                                          |
    |                                                          arguments to this enum variant are incorrect
    |
    = note: `hbs_doc::SlotKey` and `hbs_plan::SlotKey` have similar names, but are actually distinct types
note: `hbs_doc::SlotKey` is defined in crate `hbs_doc`
   --> crates\hbs_doc\src\diff.rs:8:1
    |
  8 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^
note: `hbs_plan::SlotKey` is defined in crate `hbs_plan`
   --> crates\hbs_plan\src\model.rs:21:1
    |
 21 | pub struct SlotKey {
    | ^^^^^^^^^^^^^^^^^^
note: tuple variant defined here
   --> crates\hbs_project\src\slots.rs:57:5
    |
 57 |     Slot(SlotKey),
    |     ^^^^

For more information about this error, try `rustc --explain E0308`.
    Checking hbs_view_explorer v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_explorer)
error: could not compile `hbs_view_slot` (lib) due to 3 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

2차 실패: 40.7102903초. 시험 모듈에 gpui::AppContext trait import를 추가했다.
```text
error[E0599]: no method named `new` found for mutable reference `&mut gpui::TestAppContext` in the current scope
  --> crates\hbs_view_slot\src\preview_structure_tests.rs:59:26
   |
59 |         let project = cx.new(|cx| Project::new(self.root.clone(), cx));
   |                          ^^^ method not found in `&mut gpui::TestAppContext`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `AppContext` which provides `new` is implemented but not in scope; perhaps you want to import it
   |
 3 + use gpui::AppContext;
   |

    Checking hbs_view_source v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_source)
For more information about this error, try `rustc --explain E0599`.
error: could not compile `hbs_view_slot` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

3차 실패: 697.8506667초. 끝 줄바꿈 없는 EOF 복제 시험이 NewlineRequired를 먼저 확인하고 명시적 LF로 재요청하도록 수정했다. 제품의 줄바꿈 계약은 유지했다.
```text
failures:

---- preview::structure::tests::inserted_bytes_and_explicit_move_locations_are_displayed_without_live_id_assumptions stdout ----

thread 'preview::structure::tests::inserted_bytes_and_explicit_move_locations_are_displayed_without_live_id_assumptions' (71628) panicked at crates\hbs_view_slot\src\preview_structure_tests.rs:336:10:
called `Result::unwrap()` on an `Err` value: NewlineRequired
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    preview::structure::tests::inserted_bytes_and_explicit_move_locations_are_displayed_without_live_id_assumptions

test result: FAILED. 77 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.22s

error: test failed, to rerun pass `-p hbs_view_slot --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```


## 접점

기존 SlotPanel/create, frame, editing_frame, preview_phase, uncommitted_documents의 서명과 의미를 유지했다. EditFrame에는 position과 preview_summary 관측값을 더했다. 새 키 목록 STRUCTURE_KEYMAP을 공개한다. 다른 모듈의 접점 변경이나 fixture 요구는 없다.

T108 CloseGuard는 기존 조회로 구조 입력·미리보기를 받으므로 실행 파일을 바꾸지 않았다. 미반영·낡음·제출과 receipt 완료를 구분한다. NewSlot/NewTestCase의 네 칸 입력을 한 단계로 지원하는 모델 확장은 이번 범위 밖이며 fix-r2 결정대로 후속이다.

## 지시서와 다른 점, 남은 것

fix-r2의 입력 범위 정정을 적용했다. 새 슬롯·새 TC의 네 칸은 빈 값이고 채우기는 별도 편집이다. 실제 Windows 입력기·모양 점검은 아래 사용자 확인 대상으로 남는다.

### 사용자 확인 필요 점검표 (10분)

준비: T108과 이 작업이 병합된 main 실행 파일, T105 점검표의 개발 대역 classified와 fixtures/classified.csv 복사본. 이번 작업에서는 실행 파일이나 실제 에이전트를 띄우지 않았고 화면·창 상태 조회와 데스크톱 입력을 하지 않았다.

1. 행 앞·슬롯 끝 넣기, Command 후보와 네 칸 입력을 키보드만으로 수행한다.
2. 삭제 원문/복제 원문/이동 전후 줄 미리보기, 명시적 반영, 한 번 Undo를 확인한다.
3. 행·슬롯·TC 번호에서 그대로와 빈 새 글자가 다르고 01이 보정되지 않는지 확인한다.
4. 떨어진 슬롯·TC 행의 복제·삭제 전체 목록과 주석/빈 줄 보존을 확인한다.
5. 새 슬롯·새 TC의 번호·앞/뒤/끝 자리, 네 칸이 빈 행, 이후 별도 값 편집을 확인한다.
6. 헤더만 있고 끝 줄바꿈 없는 파일에서 LF·CRLF 선택과 재요청을 확인한다.
7. 삭제 미리보기의 깨진 줄 이유·요약, CRLF/LF/없음, 긴 원문 툴팁을 확인한다.
8. legacy Timeout 복제 거절 원인과 파일 무변경을 확인한다.
9. 구조 입력·미리보기·줄바꿈 대기 중 닫기 확인, 취소 후 포커스, 한글 조합 중 Enter를 확인한다.
10. 좁은 패널·큰 글꼴·두 테마에서 단추 줄바꿈과 두 목록 스크롤을 확인하고 대역·연동 미검증 표시를 확인한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경 없음. 저장소의 기존 위젯·슬롯 편집·시험 helper를 재사용했다. 진단 문구는 의존 경계를 넘지 않도록 원문 뷰의 기존 한국어 표와 대조해 이 뷰에 작성했다. 외부 코드 도입 없음, GPL 코드 열람·복사 없음. 기존 GPUI 고지는 NOTICE.md 그대로다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 CSV 편집과 catalog 비교, 계획 영향의 미검증 표시는 유지한다. Studio 계획을 실제 hilbench 실행·HW 결과로 해석하지 않는다. 실제 hilbench·장비·네트워크 시험은 수행하지 않았다.

## 매니저에게 요청

차단 요청 없음. 병합 뒤 사용자 점검표 수행이 필요하다. 새 슬롯·새 TC의 네 칸을 생성과 함께 한 단계로 받는 확장은 fix-r2대로 후속 후보에 남는다.

## 사용자 지시

> [dev-b] T112 r2: D:\hbstudio-wt\coord\tasks\T112-slot-structure\fix-r2.md를 읽고 수행
