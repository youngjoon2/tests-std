# S2-G3 보고
- rev: 14 | package: S2-G3 | status: done
- branch: pkg/S2-G3 | commit: d2f81847b4b576f004831059a6eb0d4c6eff3bc0 | gate: PASS

## 변경 요약

### 행 1

- **커밋**: `d2f81847b4b576f004831059a6eb0d4c6eff3bc0`(base `5013299`). 이 꾸러미의 행은 이것 하나다. 핵심 gate는 이 커밋과 같은 바이트의 작업 트리에서 돌았다. 커밋한 뒤 작업 트리는 깨끗하다.

- **한 일.** 계약 27 행 a가 단계 표지로 둔 자리에 본문을 썼다. `CreateError`, `SaveError`, `ReloadError`, `ProjectError`의 `NotInThisStage`를 지웠다. 이제 `crates/hbs_workspace`의 `.rs` 파일에 단계 표지가 없다.
  - **문서**(`documents.rs`, `disk.rs`, `version.rs`, `ids.rs`, `errors.rs`)
    - `create`
      - 상대 경로는 호출이 바로 `NotAbsolute`로 거절한다.
      - 배경 실행기에서 차례로 본다: 부모 폴더(없으면 `ParentMissing`), 그 자리(무엇이 있으면 `Exists`), 정규 경로(정규 부모 폴더에 파일 이름을 붙인 것). 그 밖의 실패는 `Io`다.
      - 전경에서 열린 문서와 정규 경로를 견준다. 같으면 `AlreadyOpen`이다.
      - 결과는 빈 글의 문서다. 파일은 쓰지 않는다.
      - 기준 바이트가 없다(`known: None`). 그래서 첫 저장까지 `dirty`이고, 첫 저장 때 그 자리에 생겨 있는 파일은 빈 파일이라도 `ChangedOnDisk`다.
    - `save_with`
      - `save`는 이제 `save_with(IfUnchanged)`다.
      - `Overwrite { seen }`은 비교 걸음에서 찾은 판이 `seen`일 때만 쓴다. `seen`이 "파일 없음"이면 파일이 없을 때만 쓴다.
      - `writes_running`에 든다.
    - `reload`
      - 열기의 규칙(크기 먼저, 그다음 UTF-8)으로 배경에서 읽는다.
      - 읽은 바이트가 지금 글과 다르면, 가장 작은 바꾸기 하나를 원인 `Reload`의 이력 한 걸음으로 적용한다. 사건은 `Changed` 다음 `Reloaded`다.
      - 바이트가 같으면 `Reloaded`만 나오고 `dirty`만 거짓이 된다.
      - 실패하면 `ReloadFailed`이고 아무것도 바뀌지 않는다.
      - 저장 중이면 `Saving`, 없는 id는 `UnknownDocument`다.
    - 비교 걸음은 파일을 64 KiB씩 읽어 판을 낸다. 파일 전체를 메모리에 쥐지 않는다(결정 11절).
  - **프로젝트**(`project.rs`, 새 파일 `scan.rs`)
    - **걷기**: 재귀 없는 반복문으로 깊이 먼저 걷고, 폴더마다 `sibling_order`로 정렬한다.
      - 나열 규칙: 이름이 `.`으로 시작하는 폴더와 `target`, `runs` 폴더는 나열하지도 들어가지도 않는다.
      - 링크는 `Link`이고 들어가지 않는다.
      - 깊이 한도(`TooDeep`), 항목 한도(`Truncated`), 나열하지 못한 폴더(`Unreadable`, 지우지 않고 남김), 뿌리를 나열하지 못함(`Failed`).
      - 스냅샷은 배경에서 `ProjectSnapshot::new`로 짓는다.
    - **한 번에 하나**: 훑기가 도는 동안 새 요청이 오면 멈춤 표지를 세운다. 그사이의 요청은 하나로 합쳐진다. 멈춘 훑기의 결과는 놓지 않는다.
    - **상태**: `Scanning { previous }`(같은 뿌리의 마지막 스냅샷, 처음이면 `None`), `Ready`, `Failed`. `close` 뒤는 `NoFolder`다.
    - **입력 세대**: `Saved`, 놓은 훑기의 끝, `open_folder`, 연 폴더의 `close`마다 하나 오른다.
    - `Created` 뒤와 만든 문서의 첫 `Saved` 뒤에는 연 폴더를 다시 훑는다.
  - **설정 읽기**(`settings.rs`)
    - `new`가 첫 읽기를 시작한다. `reload`는 다시 읽고, 읽는 동안 온 호출은 그 뒤의 한 번으로 합친다.
    - 파일 상태: 없으면 `Missing`. 크기를 먼저 보고 넘으면 `TooLarge`. 읽지 못하면 `Unreadable`. UTF-8이 아니거나 `parse_toml`이 거절하면 `Broken`. 그 밖은 `Read`.
    - 값은 27.7의 7의 표대로 해석한다. 모르는 뿌리 키는 파일의 차례로 `unknown`에 든다.
    - 경로: 읽기마다 값이 있는 경로 키에 `std::fs::metadata`를 한 번 묻고, 그 답을 다음 `Changed`로 알린다.
    - 더 새 읽기가 시작된 뒤에 온 옛 경로 답은 놓지 않는다.
  - **UI 상태**(`ui_state.rs`)
    - `load`는 배경에서 파일을 한 번 읽는다.
    - 받지 않은 파일은 `ui-state.rejected-<n>.json`으로 옮긴다(n은 비어 있는 가장 작은 수). 옮기지 못하면 `kept_as: None`이다.
    - 쓰기는 한 번에 하나다. 기다리는 상태는 더 새 상태로 바뀐다.
    - 쓰기는 문서 저장의 임시 파일·바꾸기 걸음을 쓴다. 그 걸음을 `disk::write_replacing`으로 빼서 둘이 함께 쓴다.
    - `load`의 답 전에 온 `save`는 그 답을 기다린다.
    - `NoFolder`, `Unreadable`, `Rejected { kept_as: None }` 뒤에는 모든 `save`가 `SaveRefused`다.
    - `idle`이 동작한다.
  - **시험**
    - 모듈: `documents2`(`create`, `overwrite`, `reload`), `project`(`listing`, `state`), `settings`, `ui_state`(옆에 손으로 쓴 자료 파일 `v1.json`, `version_2.json`, `repeated_member.json`).
    - `navigate`는 행 a의 시험이 27.6을 덮어 더할 것이 없다. 그래서 비워 두고 그 까닭을 머리 주석에 적었다.
    - 소스 안의 단위 시험: `version.rs`(판의 사슬), `scan.rs`(링크 규칙, 나열 규칙).
    - 단계 표지를 보던 행 a의 시험은 새 동작의 시험으로 다시 썼다.

- **계획과 달라진 곳과 이유**
  1. **판(`DiskVersion`)은 `hbs_files::digest`의 사슬이다.**
     - 문서 27.3의 3은 판을 "파일 바이트 전체의 다이제스트(`hbs_files::digest`, SHA-256)"라고 적었다.
     - 그러나 결정 11절은 파일 전체를 메모리에 쥐지 않고 계산하라고 한다. `hbs_files`에는 흐름의 다이제스트가 없고 `digest(&[u8])`뿐이다.
     - 그래서 64 KiB 조각마다 고리를 잇는다. 첫 고리는 빈 바이트의 다이제스트다. 다음 고리는 앞 고리의 글(71바이트) 뒤에 조각을 붙인 바이트의 `hbs_files::digest`다.
     - 마지막 조각만 짧을 수 있으므로, SHA-256에 충돌이 없는 한 같은 판은 같은 바이트다.
     - 표현이 비공개라 관찰되는 동작(같음, `of`, `missing`, `is_missing`)은 그대로다. `DiskVersion::of`도 같은 사슬로 계산한다. 1단계 시험과 행 a의 시험이 고치지 않은 채 통과한다.
  2. **다시 읽기의 `span`.** 계약은 다시 읽기의 `span`을 정하지 않았다. 되돌리기와 같은 가장 작은 바꾸기(3.5의 4)를 패치 하나로 적용하고 그것을 `span`으로 낸다. 그래서 바뀌지 않은 줄은 `LineId`를 지킨다.
  3. **다시 읽는 동안 시작한 저장.**
     - 계약은 저장 중의 `reload`만 거절하고, 다시 읽는 동안의 `save`는 막지 않는다.
     - 그 저장이 읽기 뒤에 썼으면, 읽은 바이트는 파일보다 낡았다.
     - 그래서 두 조건이 모두 맞을 때만 읽기를 놓는다: 저장이 돌지 않고, 그 읽기가 시작된 뒤에 파일을 쓴 저장이 없다. 아니면 저장이 끝난 뒤 다시 읽는다(G-10).
     - 이 규칙을 빼면 시험 `a_reload_does_not_place_a_read_older_than_a_write`이 실패하는 것을 직접 확인했다. 규칙이 없으면 사용자의 편집이 사라진다.

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **행 a의 단계 표지 자리가 모두 본문을 갖고, 그 표지가 크레이트에서 사라졌다.**
   - 27.11 표의 S2-G3 칸을 모두 채웠다.
     - 문서: `create`, `save_with`, `reload`. `writes_running`이 `save_with`의 쓰기도 센다.
     - 프로젝트: `Saved` 구독, `open_folder`, `rescan`, `close`.
     - 설정: 시작의 읽기와 `reload`.
     - UI 상태: `UiStateStore::load`, `save`, `idle`.
   - `crates/hbs_workspace`에서 `NotInThisStage`를 찾으면 하나도 나오지 않는다. 남은 것은 문서 `hbs_workspace.md`의 글뿐이다(요청 1).
2. **`hbs_workspace.md` 행 a의 사례 목록마다 시험이 있다.**
   - **프로젝트 훑기**(`project/listing.rs`)
     - `the_invented_project_scans_as_snapshot_small`: `snapshot_small()`의 항목과 파일 목록. 빈 폴더 `drafts`, 점 폴더, `target`, 깊이 1의 `runs`가 함께 든다.
     - `the_entries_of_a_folder_are_in_the_contract_order`: 한글, 빈칸, 대문자와 소문자, 소문자로 같은 두 이름. 같은 두 이름은 `k.txt`와 켈빈 기호 U+212A다. 파일 시스템은 둘을 다른 이름으로 두지만 `char::to_lowercase`로는 같으므로, 바이트로 가린다.
     - `dot_target_and_runs_folders_are_left_out_at_any_depth`: 깊이 0과 그 아래에서 빠진다. `Target` 폴더, 이름이 `runs`인 파일, `.gitignore`는 나열된다.
     - `a_folder_that_cannot_be_listed_stays_with_its_failure`: 다른 핸들이 공유 없이 잡은 폴더가 `Unreadable`로 남는다. 풀린 뒤 다시 훑으면 안의 항목이 나열된다.
     - `a_root_that_cannot_be_listed_is_failed`: 없는 뿌리와 파일인 뿌리.
     - `the_entry_bound_truncates_the_scan`: 한도 0, 3, 5, 6.
     - `the_depth_bound_lists_a_folder_without_entering_it`: 한도 0과 1.
     - 링크(함수 수준): `src/scan.rs`의 `a_link_is_a_link_whatever_it_names`, `only_folders_are_left_out_by_name`.
   - **프로젝트 상태**(`project/state.rs`)
     - `the_refused_calls_change_nothing`: `NotAbsolute`, 폴더 없는 `rescan`(`NoFolder`), 폴더 없는 `close`.
     - `a_rescan_shows_the_previous_snapshot_while_it_runs`: `previous`가 있는 `Scanning`. 세대가 오르고, 파일 감시가 없다.
     - `requests_while_a_scan_runs_merge_and_the_stopped_scan_is_not_placed`: 훑는 중의 요청이 합쳐지고, 멈춘 결과는 놓지 않는다.
     - `close_shows_no_folder_and_stops_the_scan`.
     - `every_saved_document_raises_the_input_generation`: 실패한 저장은 입력 세대를 올리지 않는다.
     - `a_created_document_rescans_when_created_and_when_first_saved`.
     - `previous`가 없는 처음 `Scanning`은 도우미 `scan`이 부를 때마다 확인한다.
   - **문서**(`documents2/`)
     - `create.rs`
       - 실패 넷: `Exists`(파일과 폴더). `ParentMissing`(없는 폴더, 파일 아래). `AlreadyOpen`(`.`과 `..`이 든 철자. 만든 문서에도, 파일이 지워진 연 문서에도). `Io`(이름에 `|`가 듦).
       - `NotAbsolute`이면 요청이 없다.
       - 저장할 때까지 `dirty`이고, 빈 글로 되돌려도 그렇다. 파일을 쓰지 않는다.
       - 첫 저장 전에 생긴 파일(빈 파일과 바이트가 있는 파일)은 `ChangedOnDisk`다. 파일이 없는 채 첫 저장하면 새로 쓴다.
       - 함께 낸 두 `create`는 문서 하나가 된다.
     - `reload.rs`
       - 바이트, `dirty` 거짓, 되돌리기와 다시 하기.
       - 원인 `Reload`의 `Changed`와 그 뒤의 `Reloaded`. 다시 읽은 걸음에 뒤의 편집이 합쳐지지 않는다.
       - 같은 바이트면 이력 걸음 없이 `Reloaded`만 나온다.
       - 저장 중이면 `Saving`, 없는 id는 `UnknownDocument`다.
       - 실패 셋(없는 파일, 길이로 적은 `DOCUMENT_MAX_BYTES + 1`바이트 파일, UTF-8이 아닌 파일): 같은 `Arc`가 남는다.
       - 바이트 그대로: BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음, `DOC_ODDITIES`.
       - 저장과 엇갈린 읽기, 다시 읽는 중에 닫힌 문서.
     - `overwrite.rs`
       - `ChangedOnDisk`가 판을 싣는다.
       - 본 판의 `Overwrite`는 쓴다. 그 사이 디스크가 또 바뀌었으면 쓰지 않고 새 판을 싣는다.
       - "파일 없음"을 본 판의 세 경우.
       - 3 MiB 파일의 판.
       - 실패하는 걸음마다 `leftover: None`(`Compare`, `Replace`, `WriteTemporary`).
       - `writes_running`, `InProgress`, `UnknownDocument`.
     - 문서 시험은 모두 `FILE_NAMES`의 한글과 빈칸이 든 경로에 쓴다.
   - **설정 읽기**(`settings/mod.rs`)
     - `each_settings_case_reads_as_its_snapshot`
       - 일곱 글마다 읽기 전에 `snapshot_not_read()`이고, 읽기 뒤 첫 `Changed`가 그 글의 스냅샷이다.
       - 깨진 글은 해석기의 글이 비지 않는다. 범위와 글은 견주지 않는다.
       - 경로를 물었으면 다음 `Changed`가 경로만 바꾼다.
     - `without_folders_nothing_is_read`: `NoFolder`.
     - `a_missing_file_leaves_every_setting_unset`: `Missing`. 값은 모두 `Unset`, 경로 키는 `Empty`.
     - `a_file_that_cannot_be_used_leaves_every_value_unknown`
       - `Unreadable`: 다른 핸들이 잠근 파일.
       - `TooLarge`: 길이로 적은 `SETTINGS_MAX_BYTES + 1`바이트. 한도와 같은 크기는 `Read`다.
       - `Broken`: UTF-8이 아닌 파일.
     - `an_invalid_value_keeps_its_raw_text`: 머리 표, BOM, CRLF.
     - `each_set_path_is_asked_about_once_per_read`: `Usable`, `Missing`, `NotAFile`, `Io`, `Empty`. 폴링하지 않고, 다시 읽으면 다시 묻는다.
     - `reload_reads_again_and_merges_the_calls_made_while_reading`, `the_path_answers_of_an_older_read_are_not_placed`.
   - **UI 상태**(`ui_state/mod.rs`)
     - 글 셋: `a_version_1_file_is_loaded`, `a_file_of_another_version_is_kept_aside`, `a_file_with_a_repeated_member_is_kept_under_the_next_free_name`.
     - 너무 큰 글: `an_oversized_file_is_kept_aside_unread`.
     - 옮긴 경우마다 옮긴 이름과 그 바이트가 그대로인지 본다.
     - `a_refused_file_that_cannot_be_moved_stays_and_saves_are_refused`: `kept_as: None`, 그 뒤 `SaveRefused`.
     - `a_missing_file_is_missing_and_a_save_writes_it`, `an_unreadable_file_refuses_every_save`, `without_folders_the_load_is_no_folder_and_saves_are_refused`.
     - `quick_saves_end_with_the_newest_state`: 세 번 빠르게 저장하면 답이 둘이고 파일은 셋째 상태다. `idle`도 본다.
     - `a_save_before_the_load_answered_waits_for_it`, `a_path_that_is_not_unicode_fails_the_save_and_writes_nothing`.
   - **이동**: 행 a의 시험(`surface/contract27/context.rs`)이 27.6을 덮는다.
3. **1단계 계약 45의 시험이 고치지 않은 채 통과한다.** `tests/documents/**`, `tests/surface/**`, `tests/fixture/**`는 고치지 않았다. 핵심 gate의 시험 단계에서 통합 시험 159개가 모두 통과했다.
4. **핵심 gate가 통과한다**: 아래 "gate 출력".

- **G-16(S2-G3 → S2-G3b)**
  - 시험은 `kind`, `index`, `unsaved`, `set`, `reset`, `move_lines`에 대해 아무것도 단언하지 않는다.
  - S2-G3b의 테스트 색인과 `unsaved`는 문서 사건 뒤에 더 새 스냅샷을 놓을 수 있다. 그래서 문서 사건이 낀 프로젝트 시험은 정확한 사건 목록 대신 상태와 입력 세대만 본다(`project::split`).
  - 훑기의 끝은 앞의 두 사건(`Ready`, `InputsChanged`)만 고정한다. 그 뒤의 사건은 같은 뿌리의 `Ready`이기만 하면 된다(`project::ended`).
  - 깨진 설정 파일은 `BrokenFile`을 빼고 견준다. 행 a2가 그 같음을 바꿔도 이 시험은 그대로 통과한다.

## 설계 결정과 이유

- **판의 사슬**
  - 조각 크기는 코드 상수 `PIECE`(64 KiB)이고, 파일을 읽는 버퍼도 64 KiB다.
  - 기억한 바이트가 있을 때(`IfUnchanged`)는 기억한 길이보다 한 바이트 더까지 읽어 견준다. 다르면 그 앞부분을 사슬에 넣고 나머지를 버퍼로 읽는다. 본 판과 만든 문서는 처음부터 버퍼로 읽는다.
  - 단위 시험: 나눠 넣은 바이트의 판이 한 번에 넣은 판과 같고, 조각 경계에서 다른 바이트는 다른 판이다.
  - 통합 시험: 3 MiB 파일의 판이 `DiskVersion::of(그 바이트)`다.
- **만든 문서의 정규 경로**
  - 파일이 없으면 `canonicalize`를 부를 수 없다. 그래서 정규 부모 폴더에 파일 이름을 붙인다.
  - `ParentMissing`: 부모가 없거나, 부모 자리에 폴더가 아닌 것이 있을 때(`NotFound`, `NotADirectory`).
  - 파일 이름이 없는 경로(뿌리, `..`로 끝남)는 폴더를 가리키므로 `Exists`다.
- **다시 읽기**
  - 저장이 도는 동안 끝난 읽기는 쌓아 두었다가 저장이 끝나면 다시 읽는다.
  - 읽기를 시작할 때와 끝날 때 그 문서가 파일을 쓴 횟수(`writes`)를 견준다.
  - 다시 읽은 걸음 뒤의 편집은 그 걸음에 합쳐지지 않는다.
  - 바이트 비교와 바꾸기 계산은 전경에서 한다. 그 비용은 편집처럼 `DOCUMENT_MAX_BYTES`가 묶는다(PF-3의 주).
- **프로젝트**
  - `previous`는 마지막으로 놓은 스냅샷이 같은 뿌리일 때 그것이다. `Failed`를 지나도 남고, `close`에서 잊는다.
  - 같은 뿌리를 훑는 중의 `rescan`은 걷기를 멈추고 다시 시작한다. 상태는 그대로이므로 `Changed`가 없다.
  - 스냅샷 세대는 시작한 훑기마다 오른다. 멈춘 훑기도 번호를 쓴다.
  - 입력 세대는 놓은 훑기의 끝에만 오르고, 멈춘 훑기에서는 오르지 않는다.
  - 폴더의 나열이 중간에 실패하면 그 폴더 전체가 `Unreadable`이다. 일부만 넣으면 `ProjectSnapshot::new`의 `Depth` 규칙에 걸린다.
  - 걷기가 계약의 차례를 어기면 깨진 내부 불변식이므로 `panic!`이다.
- **링크**
  - `entry_kind`는 항목 자신의 종류를 `EntryType` trait으로 받는다. `DirEntry::file_type`은 링크를 따라가지 않는다.
  - 그래서 단위 시험이 가짜 종류로 네 조합을 본다.
  - 걷기는 `Folder`에만 들어간다.
- **설정**
  - 읽기가 합쳐지면 앞 읽기도 `Changed`를 낸다. 그 읽기의 경로 물음은 건너뛰고, 다음 읽기가 묻는다.
  - UTF-8 검사는 `parse_toml` 앞에서 `std::str::from_utf8`로 한다.
- **UI 상태**
  - 한 저장소는 파일을 한 번 읽는다. 뒤의 `load`는 같은 `Arc`로 답하고, 읽는 동안 온 `load`는 그 답이 오면 하나씩 답한다.
  - 임시 파일 이름은 문서 저장의 꼴 `.hbs-save-<프로세스>-<n>.tmp`이고, 번호는 저장소가 따로 센다.
  - 옮길 이름은 `symlink_metadata`로 빈 이름을 찾은 뒤 `fs::rename`으로 옮긴다.
- **시험의 잠금**
  - 다른 프로그램이 잡은 파일과 폴더는 `OpenOptionsExt::share_mode(0)`으로 만든다. 폴더에는 `FILE_FLAG_BACKUP_SEMANTICS`를 더한다(`documents2::lock_file`, `lock_folder`).
  - 권한이 필요 없고, Win32 호출이나 외부 함수가 없다.
  - 이 PC에서 그렇게 잡은 폴더의 나열과 파일 열기가 공유 위반으로 실패하는 것을 시험으로 확인했다.
- **가져온 코드**: 없다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G3\scope.txt base=50132999eff3605de8a88d9dc2971a4bd6269e76; 23 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 23 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 222 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 286 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 883 files outside legacy/ (883 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 65 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_workspace]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 165 file(s) from 10 dep-info file(s); none under legacy/, every .rs file scanned; 3 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 159 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`stage-stub marker ... 65 time(s)`는 작업 트리 전체의 수다. `crates/hbs_workspace`에서 나온 것은 없다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점**
  1. `DiskVersion`이 사슬이다(변경 요약 1). 문서 27.3의 3과 27.13의 읽기 1의 글과 다르다.
  2. **다시 읽는 중에 닫힌 문서.**
     - 27.3의 4는 "호출이 `Ok`이면 `Reloaded`나 `ReloadFailed`가 꼭 하나 뒤따른다"라고 한다.
     - 그러나 `close`는 다시 읽는 동안에도 받는다(`CloseError`에 그 갈래가 없다).
     - 닫힌 문서에는 `Closed` 뒤에 답을 내지 않는다. 3.11의 "`Closed`가 마지막"을 지키기 위해서다.
     - 시험: `a_document_closed_while_it_reloads_gets_no_later_answer`.
  3. **버퍼가 다시 읽기를 거절할 때.** `EditError::Exhausted`(판이나 줄 id 2^64개를 다 씀)를 실을 갈래가 `ReloadFailed`의 `OpenError`에 없다. 그래서 `panic!`이다. 바꾸기는 스칼라 경계에 있으므로 그 밖의 거절은 없다.
  4. **UI 상태의 둘째 원인이 보이지 않는다(ER-4).**
     - 옮기기가 실패한 원인은 `Rejected { kept_as: None }`에 둘 자리가 없다.
     - 쓰기가 실패한 걸음과 지우지 못한 임시 파일은 `UiStateSaveFailure::Io(IoFailure)`에 둘 자리가 없다. 실패한 걸음의 `IoFailure`만 싣는다.
  5. **옮길 이름의 경주.** std에는 덮어쓰지 않는 이름 바꾸기가 없다. 빈 이름을 확인한 뒤 `rename`하기 전에 다른 프로그램이 그 이름의 파일을 만들면, 그 파일이 덮어써진다.
- **읽기**(주도 세션이 받아들이거나 고친다)
  1. 다시 읽기의 패치와 `span`은 가장 작은 바꾸기다.
  2. 다시 읽는 동안 저장이 시작되었으면 그 읽기를 놓지 않고, 저장이 끝난 뒤 다시 읽는다.
  3. 만든 문서의 정규 경로는 정규 부모 폴더와 파일 이름이다. 부모 자리에 폴더가 아닌 것이 있어도 `ParentMissing`이다.
  4. 같은 뿌리의 `open_folder`도 입력 세대를 올린다. 멈춘 훑기는 올리지 않는다. 스냅샷 세대 번호는 멈춘 훑기도 쓴다.
  5. `previous`는 `Failed`를 지나도 남고 `close`에서 잊는다.
  6. 만든 문서 뒤의 다시 훑기는 그 경로가 뿌리 아래인지 보지 않는다.
  7. 나열이 중간에 실패한 폴더는 전체가 `Unreadable`이다.
  8. UTF-8이 아닌 설정 파일의 `BrokenFile`은 처음 틀린 바이트의 범위와 std `Utf8Error`의 글을 갖는다. `parse_toml`은 `valid_up_to`만 준다.
  9. 로밍 폴더가 없으면 설정은 `Missing`이다. 경로 물음에서는 `NotFound`만 `Missing`이고, `NotADirectory`는 `Io`다.
  10. `UiStateStore`는 파일을 한 번만 읽고, 뒤의 `load`에는 같은 답을 준다. 폴더가 없으면 `load`가 그 호출 안에서 `NoFolder`로 답한다.
- **남은 것**
  - 실제 링크로 "따라가지 않음"을 보는 시험은 없다(27.12 확인할 것 6, 결정 11절). 규칙은 `entry_kind`와 `listed`의 단위 시험이 본다.
  - `leftover: Some`을 보는 시험은 수단이 없다(27.12 확인할 것 5). 문서 저장에도 UI 상태 쓰기에도 그렇다.
  - 설정 fixture의 머리 주석은 "no test asks the disk about them"이다. 그러나 서비스는 `all_keys`를 읽으면 그 안의 `C:\hbs-fixture\...` 경로를 `metadata`로 묻는다. 시험은 그 답을 단언하지 않고, `NotChecked`가 아니라는 것만 본다. 그 경로는 이 PC에 없다.
  - 한 폴더에 항목이 아주 많으면, 정렬하려고 그 폴더의 이름을 모두 메모리에 든다. 항목 한도는 나열한 항목 수만 묶고, 한 폴더의 나열은 묶지 않는다.

## 의존성과 lock 변경

없음. 다음은 고치지 않았다: 매니페스트, lock, 정책, 문서, `src/fixtures/**`, `tests/surface/**`, `tests/fixture/**`, `tests/support/**`, `tests/hbs_workspace.rs`, `tests/documents/**`.

## 리드에게 요청

1. **문서의 단계 글 정리**(문서 꾸러미)
   - `hbs_workspace.md` 2절의 `SaveError` 줄과 27.2의 `SaveError`, `CreateError`, `ReloadError`, `ProjectError`에서 `NotInThisStage`를 지운다.
   - 27.11 표, 27.13의 3, 머리의 "상태" 문단을 S2-G3이 본문을 쓴 상태에 맞춘다.
   - `tests/hbs_workspace.rs`의 머리 주석("Until then they hold the tests that see the stage stubs")도 낡았다. 이 꾸러미의 범위 밖이라 고치지 않았다.
2. **판의 정의**: 둘 가운데 하나를 정해 달라.
   - 27.3의 3을 사슬의 정의로 고친다.
   - 또는 `hbs_files`에 바이트를 나눠 받는 다이제스트를 둔다(N 차선). 그러면 `DiskVersion`을 그것으로 바꾸는 일은 `version.rs` 안의 변경뿐이다.
3. **계약의 빈 자리**(계약과 다른 점 2~4): 다시 읽는 중에 닫힌 문서의 답, `ReloadFailed`의 버퍼 거절, UI 상태의 옮기기 실패 원인과 쓰기의 걸음·`leftover`. 받아들이면 문서에 적고, 아니면 계약 변경 꾸러미가 갈래를 더해 달라.
4. **읽기 1~10의 판정.** 화면에 닿는 것은 `ux.md`(S2-D2)에 적어 달라: 다시 읽은 걸음을 되돌리기로 되돌릴 수 있음, 옮기지 못한 UI 상태 파일은 그 자리에 남고 그 프로세스는 아무것도 쓰지 않음.
5. **설정 fixture의 주석**("no test asks the disk about them")을 다음 계약 행(S2-CGb2)에서 고칠지 정해 달라.

ROW 행 1 d2f81847b4b576f004831059a6eb0d4c6eff3bc0 gate=PASS