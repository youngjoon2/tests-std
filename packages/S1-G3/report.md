# S1-G3 보고
- rev: 14 | package: S1-G3 | status: done
- branch: pkg/S1-G3 | commit: 1ca98bf8435a979ba3632e6e923196b285a1037b | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S1-G3\report.md` 쓰기를 막았다. brief의 보고 절에 따라 같은 내용을 여기에 넣는다. 주도 세션이 그 파일에 옮겨 주세요.)

## 변경 요약

계약 45의 `Documents` 본문을 채웠다. 공개 표면은 그대로다. 오류 넷의 `NotInThisStage` 갈래만 없앴다.

- `crates/hbs_workspace/src/documents.rs`: `open`, `edit`, `undo`, `redo`, `save`, `close`의 본문. 열린 문서마다 `Entry`를 둔다. `Entry`에는 지금 스냅샷, `TextBuffer`, 정규 경로, 마지막으로 읽었거나 쓴 글, 합치기 조건이 있다. 항목은 열린 순서다.
- `src/disk.rs`(새 파일): 배경 실행기에서 도는 파일 일이다. 정규 경로를 얻고(`std::fs::canonicalize`), 읽고 해석하고(크기를 먼저 본다), 세 걸음으로 저장하고(비교, 임시 파일, 바꾸기), 실패한 저장의 임시 파일을 지운다.
- `src/span.rs`(새 파일): 편집의 `span`(위치 순서로 첫 패치부터 끝 패치까지)과 되돌리기·다시 하기의 가장 작은 바꾸기. 경계 사례의 단위 시험 넷이 같은 파일에 있고, fixture는 쓰지 않는다.
- `src/errors.rs`: `NotInThisStage` 넷을 없앴다.
- `src/ids.rs`: 제품 코드가 `DocumentId::from_raw`를 부르게 되어 그 `expect(dead_code)`를 없앴다. 크레이트 안쪽 함수 `OpenRequest::from_raw`를 더했다(공개 표면이 아니다).
- `src/lib.rs`: 새 모듈 둘을 들였다.
- `tests/documents/`: 골격 시험 여섯을 동작 시험 서른으로 바꿨다.
  - `mod.rs`: 공개 API만 쓰는 도우미.
  - `cases.rs` 2개, `open.rs` 9개, `edit.rs` 11개, `save.rs` 6개, `close.rs` 2개.
  - 모든 시험이 `FILE_NAMES` 경로(한글과 공백)에 쓴다.

시험 결과:
- 통합 시험 51개가 통과한다. 지원·표면·fixture 시험이 21개, 문서 시험이 30개다.
- 단위 시험 4개와 문서 시험 2개도 통과한다.

## 수용 기준별 근거

1. **편집 사례의 바이트 시험.** `cases::every_edit_case_keeps_its_bytes_through_open_edit_undo_redo_and_save`가 `edit_cases()` 여덟마다 다음을 한다.
   - 처음 바이트를 빈 폴더의 `FILE_NAMES` 경로에 쓰고, 열고, 스냅샷 바이트를 견준다.
   - 패치를 한 호출로 적용하고 `edited`와 `last_change`(앞 판, 뒤 판, `Edit`, `edit_span`)를 견준다.
   - 되돌려서 `initial`과 `undo_span`을 견준다.
   - 다시 해서 `edited`와, `undo_span`의 `old`와 `new`를 맞바꾼 것을 견준다.
   - 세 변경이 `Changed` 셋으로 나오고, 각 사건의 스냅샷이 호출이 돌려준 것과 같은 `Arc`다.
   - 저장한 뒤 파일을 다시 읽어 `edited`와 견준다. 폴더에는 대상 파일 하나만 있다.
   - `dirty`는 편집 뒤 참, 되돌린 뒤 거짓, 다시 한 뒤 참, 저장 뒤 거짓이다.
2. **경로, 줄바꿈, 열기 오류.**
   - 경로: 모든 시험이 `한글 폴더\벤치 시험 1.hbt`를 쓴다.
   - BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음: 1번 시험과 `cases::every_byte_document_opens_and_saves_unchanged`. 뒤의 시험은 네 문서마다 바이트, 줄바꿈의 차례, BOM, 첫 스냅샷의 판과 플래그, 편집 없이 저장한 뒤의 파일 바이트를 본다.
   - UTF-8이 아닌 바이트: `open::bytes_that_are_not_utf8_are_an_open_error_with_the_offset`. `NOT_UTF8_ERROR`가 준 경로와 함께 오고, 열린 문서가 없다.
   - 한도: `open::a_file_over_the_limit_is_too_large_and_a_file_at_the_limit_opens`. 한도를 넘는 파일은 `OVER_LIMIT_ERROR`이고, 한도와 같은 파일은 열리며 바이트가 같다.
   - 읽지 못한 파일: `open::a_file_that_cannot_be_read_is_an_io_error_with_its_cause`. 없는 파일은 `NotFound`/2, 폴더는 `PermissionDenied`/5, 공유 없이 잡힌 파일은 os 32다.
3. **실패한 저장.** 두 시험 모두 오류의 `step`이 실패한 걸음을 적는다.
   - `save::a_save_that_fails_before_a_temporary_file_exists_keeps_the_document_unsaved`(`remove_target_folder`): 오류는 `Io { WriteTemporary, NotFound }`다. `dirty`가 참이고, `save_error`가 사건의 오류와 같고, `saving`이 비었고, 판이 그대로이고, 폴더가 다시 생기지 않는다.
   - `save::a_save_that_fails_at_the_replace_step_removes_its_temporary_file`(`hold_target_open`): 오류는 `Io { Replace, os_code 있음 }`이다. 대상 바이트가 그대로이고, 폴더에 대상 하나뿐이고, `dirty`와 `save_error`가 있다. 잡은 것을 놓은 뒤의 저장은 시작할 때 `save_error`를 비우고 쓴다.
4. **늦게 끝난 저장과 한 파일에 한 문서.**
   - `save::a_late_save_result_does_not_clear_a_newer_edit`: 저장을 시작한 뒤 편집한다. `Saved`는 저장한 판을 적고, 스냅샷은 새 판이고 `dirty`다. 파일에는 저장한 바이트가 있다. 그 편집을 되돌리면 쓴 바이트라서 깨끗하다.
   - `open::other_spellings_and_letter_cases_of_a_path_are_one_document`: 대문자, 소문자, `.`, `..` 네 철자가 한 id다. `ids()`가 하나이고, 스냅샷이 같은 `Arc`이고, 경로는 처음 철자다.
   - `open::two_opens_of_one_file_at_once_give_one_document`: 두 요청을 함께 낸다. 스케줄러 씨앗 32개로 돈다.
5. **계약 문서의 보장 절.**
   - `WithPrevious`: `edit::with_previous_joins_the_newest_edit_step`, `edit::undo_redo_and_a_save_start_end_the_run_that_with_previous_joins`, `edit::patches_the_text_core_refuses_change_nothing`(거부된 호출 뒤에도 합친다).
   - 사건의 차례: `edit::the_events_of_a_document_come_in_order`(`Changed`가 판 순서이고 각자 앞 판을 적는다, `Saved`가 오고, `Closed`가 마지막이다)와 `open::ids_keep_the_opening_order_and_are_never_reused`.
   - 스냅샷: `edit::snapshots_are_immutable_and_shared_until_the_document_changes`. 바뀌기 전까지 같은 `Arc`이고 옛 스냅샷은 그대로다. 저장의 시작과 끝은 새 스냅샷을 내지만 판이 같고 글의 `Arc`를 나눠 쓴다. 시작에는 사건이 없다.
   - 숨은 저장 없음: `save::nothing_but_save_writes_the_file`, `close::close_removes_the_document_and_drops_unsaved_edits`.
   - 한 파일에 열기 오류가 둘일 때는 크기를 먼저 본다(설계 결정 2). `open::a_file_over_the_limit_that_is_not_utf8_is_too_large`가 확인한다.
6. **스텁 없음.** `crates/hbs_workspace` 안에 `NotInThisStage`가 없다(grep 0건). `tests/documents/`의 골격 시험 여섯은 위의 동작 시험으로 바뀌었다.
7. **gate.** 핵심 gate가 PASS다(아래).

시험이 잡는 변이. 하나씩 직접 넣어 보고 되돌렸다.

| 변이 | 잡은 시험 |
|---|---|
| 읽기가 끝난 뒤 열린 문서를 다시 보지 않음(두 요청이 둘 다 읽는 경우) | `two_opens_of_one_file_at_once_give_one_document`(씨앗 1) |
| 저장의 시작이 합치기 조건을 끊지 않음 | `undo_redo_and_a_save_start_end_the_run_that_with_previous_joins`, `a_late_save_result_does_not_clear_a_newer_edit` |
| 되돌리기와 다시 하기가 합치기 조건을 끊지 않음 | `undo_redo_and_a_save_start_end_the_run_that_with_previous_joins` |
| `dirty`가 스냅샷의 정체만 봄 | `dirty_compares_the_bytes_with_the_bytes_read` |
| 한도를 넘는 파일에서 크기보다 UTF-8을 먼저 봄 | `a_file_over_the_limit_that_is_not_utf8_is_too_large` |
| 바꾸기가 실패한 뒤 임시 파일을 지우지 않음 | `a_save_that_fails_at_the_replace_step_removes_its_temporary_file` |
| 임시 파일에 쓰기가 실패한 뒤 지우지 않음 | 잡는 시험 없음("남은 것" 2) |

## 설계 결정과 이유

1. **열기는 두 걸음이다.**
   - 첫 걸음은 배경에서 정규 경로를 얻는다. 전경에서 그 파일의 문서가 열려 있으면 그 id로 `Opened`를 답하고 끝낸다.
   - 열린 문서가 없으면 둘째 걸음이 배경에서 정규 경로를 읽고 해석한다. 전경에서 열린 문서를 한 번 더 보고, 그래도 없으면 새 문서를 만든다.
   - 그래서 3.2절 1번("파일을 다시 읽지 않는다")을 지키고, 두 요청이 함께 읽은 경우에도 한 파일에 한 문서가 된다.
   - `ids()`의 순서는 첫 `Opened`를 낼 때 항목을 더하는 데서 나온다.
2. **한 파일에 열기 오류가 둘이면 `TooLarge`다(결정 8절 2).**
   - 연 파일의 크기를 먼저 본다. 한도를 넘으면 한 바이트도 읽지 않는다(ER-6 "그 파일은 열지 않고").
   - 읽기는 한도보다 한 바이트 더까지만 읽는다. 그래서 크기를 본 뒤에 커진 파일도 `TooLarge`이고 통째로 읽히지 않는다. 그때 `bytes`는 읽은 뒤의 크기와 읽은 양 가운데 큰 값이다.
3. **경로.** 스냅샷과 `OpenFailed`의 경로는 준 그대로다. 읽기와 저장은 정규 경로로 한다. 한 파일에 한 문서를 가린 것이 그 정규 경로이기 때문이다.
4. **합치기 조건은 항목마다 플래그 하나다.**
   - 바이트를 바꾼 편집이 켠다.
   - 걸음을 옮긴 되돌리기와 다시 하기, 그리고 저장의 시작이 끈다.
   - 오류인 호출과 바이트가 같은 호출은 건드리지 않는다(10절 6번).
   - `WithPrevious`이고 플래그가 켜져 있을 때만 `apply_merged`를 부른다.
5. **빈 패치 목록.** 판을 확인한 뒤 버퍼를 부르지 않고 지금 스냅샷을 돌려준다. 결과는 `hbs_text.md` 4.2절 5번과 같다. 그래서 편집의 `span`을 셈할 때 패치는 언제나 하나 이상이다.
6. **되돌리기와 다시 하기의 `span`.** `tests/fixture`의 모형과 같은 차례로 센다(결정 8절 1).
   - 앞에서 같은 바이트를 세고 스칼라 경계로 물린다.
   - 남은 것 안에서 뒤에서 세고, 그것도 경계로 물린다.
7. **저장 안 됨.** 마지막으로 읽었거나 쓴 `Arc<TextDocument>`를 둔다. 같은 `Arc`인지, 길이, 바이트의 차례로 견준다(3.12절 2번). 되돌려서 처음 글에 오면 버퍼가 같은 `Arc`를 되돌리므로 첫 비교에서 끝난다.
8. **저장.**
   - 비교 걸음은 아는 바이트보다 한 바이트 더까지만 읽는다. 파일이 없으면(`NotFound`) 새로 쓴다.
   - 임시 파일은 대상 폴더의 `.hbs-save-<프로세스 번호>-<서비스 안의 번호>.tmp`다. `create_new`로 만들기 때문에, 그 이름의 파일이 이미 있으면 덮지 않고 `WriteTemporary`의 오류가 된다.
   - `write_all` 뒤 `sync_all`로 디스크까지 내리고, 파일을 닫고, `std::fs::rename`으로 대상을 바꾼다.
   - 실패하면 임시 파일을 지운다.
9. **첫 문서 id의 안쪽 값은 2다.** `fixtures::snapshot_lf`는 안쪽 값 1로 id를 짓고 그것을 어느 `Documents`도 내주지 않은 id라고 적었다. 서비스가 2부터 세면 그 스냅샷의 id가 열린 문서를 가리키는 일이 없다. id에는 순서가 없으므로 밖에서 보이는 차이는 없다.
10. **`cx.notify()`를 부르지 않는다.** 계약은 바뀜을 사건으로만 알린다. 저장의 시작은 호출의 답이 알린다. 계약이 정하지 않은 알림은 더하지 않았다.
11. **배경 일의 끝.** 작업은 detach한다. 그 사이 서비스가 풀려났으면 전경의 `update`가 실패하고 작업은 거기서 멈춘다. 알릴 상대가 없기 때문이다.
12. **함께 낸 두 열기의 시험은 `#[gpui::test(iterations = 32)]`다.** 씨앗은 0..31로 정해져 있어서 시험은 결정적이다. 씨앗 1에서 두 요청이 둘 다 읽는 갈래를 지난다(위 변이 표).

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-G3\scope.txt base=3a9f896b78455a78f2443d3cb5b614d758b9298b; 12 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 12 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 132 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 486 files outside legacy/ (486 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_workspace]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 55 file(s) from 5 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 그 내용 그대로 커밋했다. 작업 트리는 깨끗하다. 남은 `NotInThisStage` 84건은 다른 크레이트의 것이다.

## 계약과 다른 점, 남은 것

1. **공개 표면.** 바꾸지 않았다. 없앤 것은 `NotInThisStage` 넷뿐이고, 더한 것은 크레이트 안쪽의 `OpenRequest::from_raw`뿐이다.
2. **임시 파일을 지우지 못한 경우.**
   - 실패한 저장이 임시 파일을 지우려다 그것마저 실패하면 임시 파일이 남는다.
   - `SaveError::Io`에는 원인을 하나만 담을 수 있다. 그래서 서비스는 실패한 걸음의 오류만 알리고 두 번째 원인은 알리지 못한다(`disk.rs`의 주석에 적었다).
   - 임시 파일을 만든 뒤에 쓰기가 실패하는 경우(디스크가 찬 경우 같은)를 만들 시험 수단이 없다. 그 갈래의 지우기는 시험하지 않았다(위 변이 표의 마지막 줄).
3. **"다시 읽지 않는다"는 구조로 지킨다.** 열린 파일의 요청은 읽기 전에 답하므로 파일을 읽지 않는다. 그러나 읽더라도 열린 문서를 먼저 보므로 답은 같다. 그래서 읽지 않았다는 사실은 표면으로 관찰되지 않는다. 시험은 파일의 지금 바이트와 상관없이 같은 문서가 답하는 것을 본다.
4. **두 요청이 함께 읽는 경우.** 한 파일의 두 요청이 둘 다 열린 문서를 찾지 못한 채 읽기에 들어가면 파일은 두 번 읽힌다. 그래도 문서는 하나다. `open`의 문서 주석에 적었다.
5. **WU-10.** 서비스가 직접 여는 파일(`File::open`, `OpenOptions`)은 백업 의도 없이 연다. `std::fs::canonicalize`가 안에서 파일을 어떻게 여는지는 확인하지 못했다. 이 PC에 rust-src가 없다. 그 함수는 계약이 정했다.
6. **이 PC에서 관찰한 원인 값.** 폴더를 열 때는 `PermissionDenied`/5, 공유 없이 잡힌 파일은 os 32이고, 시험이 확인한다. 공유 위반의 `ErrorKind`는 시험하지 않는다.
7. **절차에서 벗어난 것 하나.** 작업 중 `cargo fmt -p hbs_workspace`를 토큰 스크립트 없이 한 번 직접 돌렸다. 빌드 없이 서식만 정리했다. 그 뒤의 서식 확인과 모든 빌드는 `tools\cargo.ps1`로 했다.
8. **화면.** 이 꾸러미에 화면은 없다. 창을 띄우거나 화면을 읽지 않았다.

## 의존성과 lock 변경

없음. `Cargo.lock`과 매니페스트를 고치지 않았다.

## 리드에게 요청

1. **두 번째 원인(남은 것 2).** 저장이 임시 파일을 지우지 못한 원인을 표면에 둘지 정해 주세요. 계약 27에서 `SaveError`를 넓히는 것과, 지금처럼 걸음의 오류만 알리는 것 가운데 하나입니다.
2. **열기 오류의 차례.** 결정 8절 2에 대한 답(한 파일에 열기 오류가 둘이면 크기를 먼저 보고 `TooLarge`다)을 `hbs_workspace.md`의 4절과 10절 10번에 적어 주세요. 지금 두 곳은 정하지 않았다고 적혀 있습니다.
3. **`notify`.** 2단계의 원문 뷰가 `cx.observe`로 서비스를 지켜보려 한다면, 서비스는 지금 `notify`를 부르지 않습니다(설계 결정 10). 필요하면 계약에 적어 주세요.
