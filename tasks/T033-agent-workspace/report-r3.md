# T033 r3 보고
- Instruction-Rev: 9
- task: T033-agent-workspace | round: 3 | status: done
- branch: task/T033-agent-workspace | commit: e1f2806b8ce3ace2386f4a3b2f3e54720cd972de | gate: PASS

## 변경 요약

- F2의 조상 고정을 handle 상대 열기로 교체했다. 조상 handle은 READ·WRITE를 공유하고 DELETE는 공유하지 않는다. 루트만 READ 공유다. 준비·수집·정리와 마지막 root close 직전에 같은 프로세스 및 별도 시험 프로세스가 조상 폴더 안의 다른 파일·폴더를 만들고, 지우고, 이름 바꾸고, 옮겨 넣는 것을 확인했다.
- 일시적인 조상 junction 전환·원복, 빈 루트의 표시 생성 직전 reparse 전환, 같은 경로의 다른 root+복사된 표시를 거절한다. 외부 sentinel과 외부 작업공간은 보존된다.
- 정리의 마지막 절대경로 삭제를 없앴다. 검증된 표시 handle을 유지한 채 root를 부모 handle 기준으로 delete-on-close로 다시 열고, 마지막 표시와 root도 그 객체를 닫아 지운다. close 뒤 생긴 교체 root는 오류로 알리고 건드리지 않는다.
- r2 F1의 일반 결과 파일 플래그 수정과 F3의 통합 시험은 변경하지 않았다. 두 통합 시험 파일의 r2 대비 diff는 없다. 설명 문서 7·8절의 F2 미해결 설명을 실제 동작과 남는 범위로 바꿨다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| r3 결정 1: 허용 API 범위 | 직접 FFI를 선택했다. native open·identity 조회만 `filesystem/windows.rs`에 두고 bytes read/write/sync, metadata, 목록과 내부 트리 IO는 std다. 새 dependency·lock 변경 없음. 아래 API 표 참조. |
| r3 결정 2: 외부 작업 비간섭 | `ancestors_allow_other_process_file_operations_during_every_workspace_operation`: prepare_pinned, collect_pinned, cleanup_pinned, before_root_close 4곳에 실제 진입했음을 [1,1,1,1]로 검증한다. 각 시점에서 시험이 만든 조상 base/a/b의 파일·폴더 create/delete/rename/moveinto가 성공한다. 같은 프로세스와 별도 native 시험 exe 양쪽을 실행한다. |
| r3 결정 2: 고정 획득 중 교체 | `transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup`: 부모 검사 뒤 child를 옮기고 parent에 junction 설정, child 열기 뒤 junction 제거·원복. 준비·수집·정리 각각 Err, 두 hook 실행, 외부 sentinel 동일, 외부 표시 생성 없음. sleep·경쟁 확률에 기대지 않는다. |
| r3 결정 2: 빈 루트의 제자리 교체 | `empty_root_reparse_before_marker_create_never_writes_into_target`: WRITE_ATTRIBUTES-only handle로 실제 root junction 전환 후 최초 상대 생성이 외부에 쓰지 않으며 Err. |
| r3 결정 2: 작업 전 다른 root | `copied_marker_at_same_path_does_not_authorize_a_replacement_root`: 원래 root를 옮기고 같은 경로에 새 root와 복사 표시를 둔다. collect·cleanup은 NotOwned이고 교체 root sentinel 보존. |
| r3 결정 2: 정리 handle 인계 | `live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff`: root pin이 없는 정확한 구간에도 살아 있는 marker 때문에 root/ancestor rename 실패, 표시 보존. |
| r3 결정 2: 정리 마지막 교체 | `root_reparse_at_final_close_reports_link_without_deleting_target`: 마지막 빈 root에 junction을 설정하면 Link 오류이고 대상 sentinel 보존. `replacement_root_after_final_close_is_reported_and_never_deleted`: 원래 root close 뒤 다른 root를 만들면 CleanupIncomplete이고 새 sentinel 보존, 재삭제 없음. |
| r2 F1·F3 / 원 기준 3·9 | 기존 `unreadable_result_retains_io_error_kind_code_and_message`, `exclusive_marker_lock_prevents_collection_and_deletion`, `marker_copy_to_different_folder_is_not_ownership` 그대로 PASS. |
| 원 기준 9·10 | 기존 junction·표시 변조·root 교체·hardlink·실제 파일/루트 공유 잠금 시험 그대로 PASS. 기대값 완화 없음. |
| 원 기준 1·2·4~8·11~14 | 기존 계약/안전 시험 및 최종 gate PASS. 공개 결과 여섯 상태, revision·diff·undo, 내용/목록 한도와 의존성은 유지. 소유 표시는 아래처럼 강화했다. |

시험의 검출력도 실제 변이로 확인했다.

- M1: native 조상의 FILE_SHARE_WRITE를 0으로 바꾸자 외부 파일 rename 시험이 OS 32로 실패했다. transient 시험도 공격 fixture의 rename이 막혀 실패했다.
- M2: child의 부모-handle 상대 열기를 절대경로 OpenOptions로 바꾸자 transient 시험의 준비 단계가 잘못 성공해 `prepare followed the transient junction`으로 실패했다. 다른 비간섭 시험은 통과해 두 요구가 별개임도 확인했다.
- 두 변이는 모두 제거한 뒤 최종 gate를 실행했다. 변이를 코드에 남기거나 ignore로 숨기지 않았다.

## 설계 결정과 이유

### Windows API 선택과 근거

결정 1의 **(나) 직접 선언**을 골랐다. 필요한 API가 네 개이며 공개 C 구조체로 표현 가능하다. 새 패키지나 feature 없이 기존 ordinal 비교와 같은 방식으로 국소화했다. undocumented 구조체, OBJ_DONT_REPARSE의 불명확한 user-mode 조합, nightly API를 쓰지 않는다. 각 unsafe 블록에는 buffer·alignment·lifetime·동기 완료·handle 소유권의 전제를 적었다.

| API | 사용하는 계약과 공식 근거 |
|---|---|
| NtOpenFile | 살아 있는 RootDirectory와 단일 이름으로 자식 항목 자체를 연다. FILE_OPEN_REPARSE_POINT, 공유 모드, 필요할 때 DELETE_ON_CLOSE를 사용한다. [NtOpenFile](https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntopenfile), [OBJECT_ATTRIBUTES](https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_object_attributes) |
| NtCreateFile | FILE_CREATE로 기존 항목을 덮어쓰지 않고 root handle 아래 새 표시/첨부 파일을 연다. 반환된 std File로만 bytes를 쓴다. [NtCreateFile](https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-ntcreatefile) |
| GetFileInformationByHandleEx | FileIdInfo로 열린 root의 볼륨 일련번호+128비트 파일 ID를 읽어 표시를 같은 실제 디렉터리에 묶는다. [함수](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [FILE_ID_INFO](https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_info), [FILE_ID_128](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-file_id_128) |
| RtlNtStatusToDosError | native 오류를 원래 Win32 코드로 변환하여 std io::Error의 종류·번호·원문 메시지를 보존한다. [공식 문서](https://learn.microsoft.com/windows/win32/api/winternl/nf-winternl-rtlntstatustodoserror) |

UNICODE_STRING, OBJECT_ATTRIBUTES, IO_STATUS_BLOCK의 repr(C) 선언은 각각 [UNICODE_STRING](https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_unicode_string), [OBJECT_ATTRIBUTES](https://learn.microsoft.com/windows/win32/api/ntdef/ns-ntdef-_object_attributes), [IO_STATUS_BLOCK](https://learn.microsoft.com/windows-hardware/drivers/ddi/wdm/ns-wdm-_io_status_block)의 공개 배치를 따른다. 함수 서명 근거는 선언 옆에도 남겼다. 기존 CompareStringOrdinal은 변경하지 않았다.

시험 전용 DeviceIoControl은 공개 FSCTL_SET_REPARSE_POINT/DELETE_REPARSE_POINT와 REPARSE_DATA_BUFFER를 쓴다. 공식 링크와 unsafe 전제는 `attack_tests.rs`의 helper에 있다. 외부 코드를 복사하지 않았다.

### 비간섭과 경로 안전을 함께 유지하는 방법

1. 드라이브 루트의 std handle 하나에서 시작해 조상을 단일 component의 native 상대 열기로 얻는다. 부모 검사를 통과한 절대 문자열로 다시 내려가지 않는다. 각 handle의 metadata에서 reparse와 비디렉터리를 거절한다. 부모와 자식이 모두 고정된 뒤 부모는 비울 수 없어 reparse point로 만들 수 없다.
2. 조상에 WRITE 공유를 허용하므로 그 안의 다른 항목을 rename·moveinto할 수 있다. 조상 자체의 DELETE 공유는 거부하고 root는 기존처럼 WRITE·DELETE 공유를 거부한다. 작업공간 밖 조작을 막는 짧은 별도 임계구간도 만들지 않았다.
3. 빈 root는 WRITE_ATTRIBUTES-only 접근으로 제자리 junction 전환이 가능함을 별도 target 탐침으로 확인했다. 따라서 최초 표시 생성은 root handle 기준이며, 반환 뒤 root 종류를 다시 확인하고 그때부터 표시 handle을 유지한다. 표시는 DELETE 공유를 하지 않아 root가 비워지거나 다른 이름으로 옮겨지지 못한다. 표시를 읽을 때도 root-relative 일반 파일 열기이며 백업 의도를 주지 않는다.
4. root 삭제는 소유 확인 뒤에만 delete-on-close handle로 전환한다. 기존 root pin을 놓는 짧은 인계 구간은 아직 열린 표시가 보호한다. [디렉터리 rename 규칙](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)과 [비어 있지 않은 디렉터리의 reparse 제한](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/4aeefef8-92c3-4abc-af7a-a610caf8a165)이 근거다. 비어 있지 않은 root에 delete-on-close 열기가 성공하고 후속 std 내용 읽기/삭제가 가능하며 마지막 close가 root를 지우는 것을 target 탐침과 실제 정리 시험에서 확인했다.
5. 마지막 marker도 root-relative delete-on-close 열기이며 root는 그 handle을 닫아 지운다. 마지막 root 종류 검사에서 링크이면 Link 오류를 낸다. close 뒤 같은 경로가 있으면 CleanupIncomplete로 알릴 뿐 그 교체 경로를 다시 열거하거나 삭제하지 않는다. 순간적으로 생겼다가 사라진 모든 변경을 기록하는 감사 기능은 아니다. 상대 열기와 객체 고정으로 외부 대상을 사용하지 않는 것이 보장 근거다.

close가 삭제의 원래 OS 결과를 반환하지 않는 제약은 숨기지 않았다. 남은 root의 직접 원인을 모르면 CleanupIncomplete이며, metadata 확인 자체의 IO 오류가 있으면 그 오류를 반환한다. 전 단계가 실패했을 때는 기존처럼 원인과 안전하게 얻은 잔여 목록을 반환한다. 표시 고정을 놓은 뒤 실패한 경우에는 외부 경로를 열거하지 않도록 목록을 비워 두고 root와 오류를 반환한다. 설정·fallback·재시도를 추가하지 않았다.

### 실행 맥락

자기 프로세스의 WindowsPrincipal 관리자 역할은 True, Mandatory Label은 High(S-1-16-12288)다. 권한 상승이나 토큰 변경을 하지 않았다. r2에서도 같은 맥락의 r1 baseline이 통과했으므로 **리뷰어 F1 실패 원인이 실행 권한이었다고 단정하지 않는다**. 이번에는 r2 수정과 그 시험을 유지한 채 High 맥락의 gate를 통과했다. 리뷰어 환경의 재실행을 대신한다고 주장하지 않는다.

### 상태·한도와 생성물

결과 여섯 상태와 한도는 그대로다: 변경 없음 / 변경 제안 / UTF-8 아님 / 없어짐 / 너무 큼 / 읽지 못함. 파일별 1 MiB, 잘못된 UTF-8 발췌 64바이트, 목록+오류 256개, 깊이 32다.

정상 실행한 r3 fixture는 정리됐고, 두 의도적 변이 실패가 남긴 `target/t033-r3-*` 디렉터리 3개는 흔적으로 남겼다. r2의 의도적 F3 변이 흔적 `target/t033-safety` 1개도 그대로다. `t033-tests`와 `t033-pin-*` 잔여는 0개다. 정상/변이 로그, ASCII 탐침, 보고 초안은 모두 자기 target 아래에 있다. 실제 junction 생성과 hardlink 시험을 실행했으며 정상 시험 외부 sentinel은 보존됐다.

## gate 출력

지시서의 gate를 사용했다. 첫 구현 gate PASS 뒤 마지막 root 종류 검사를 보강했고, 두 변이 gate에서 의도한 실패를 확인한 뒤 원복하여 최종 gate를 실행했다. 실제 실패 부분은 다음과 같다.

M1 (WRITE 공유 제거):

```text
failures:

---- filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup stdout ----

thread 'filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup' (52844) panicked at crates\hbs_agent\src\filesystem\attack_tests.rs:172:49:
called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation stdout ----

thread 'filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation' (64448) panicked at crates\hbs_agent\src\filesystem\tests.rs:122:36:
called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }


failures:
    filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup
    filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation

test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p hbs_agent --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

M2 (절대경로 child 열기):

```text
failures:

---- filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup stdout ----

thread 'filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup' (41764) panicked at crates\hbs_agent\src\filesystem\attack_tests.rs:187:9:
prepare followed the transient junction
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

error: test failed, to rerun pass `-p hbs_agent --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 gate의 추가 시험 집계 및 마지막 요약부 원문:

```text
running 9 tests
test filesystem::race_tests::external_file_worker ... ok
test filesystem::tests::directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes ... ok
test filesystem::attack_tests::empty_root_reparse_before_marker_create_never_writes_into_target ... ok
test filesystem::race_tests::replacement_root_after_final_close_is_reported_and_never_deleted ... ok
test filesystem::attack_tests::root_reparse_at_final_close_reports_link_without_deleting_target ... ok
test filesystem::race_tests::live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff ... ok
test filesystem::attack_tests::copied_marker_at_same_path_does_not_authorize_a_replacement_root ... ok
test filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup ... ok
test filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

     Running tests\workspace_contract.rs (target\debug\deps\workspace_contract-832371eb02bdb7f4.exe)

running 14 tests
test invalid_roots_are_rejected_before_writing ... ok
test invalid_and_duplicate_names_and_document_ids_write_nothing ... ok
test stale_and_diff_rejections_leave_document_revision_and_history_unchanged ... ok
test all_selected_hunks_share_one_undo_and_apply_without_workspace_io ... ok
test selected_hunks_apply_once_and_empty_selection_preserves_history ... ok
test unreadable_result_retains_io_error_kind_code_and_message ... ok
test extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals ... ok
test prepare_copies_current_unsaved_bytes_and_unicode_names_exactly ... ok
test collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory ... ok
test bom_line_endings_and_final_newline_changes_remain_visible ... ok
test small_arbitrary_names_repeat_the_same_acceptance_or_rejection_without_writes_on_error ... ok
test extra_entry_budget_reports_truncation_deterministically ... ok
test small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo ... ok
test small_arbitrary_bytes_are_deterministic_and_never_repaired ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests\workspace_safety.rs (target\debug\deps\workspace_safety-c5823601d13eee2d.exe)

running 13 tests
test attached_and_extra_junctions_are_not_followed_or_deleted_through ... ok
test root_delete_lock_is_rejected_before_removing_contents_or_marker ... ok
test exclusive_marker_lock_prevents_collection_and_deletion ... ok
test hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes ... ok
test root_and_ancestor_junctions_are_rejected_before_writes ... ok
test exclusive_extra_file_lock_does_not_turn_metadata_into_content ... ok
test ordinal_case_renames_are_not_extras_and_do_not_delete_the_marker_early ... ok
test marker_junction_and_replaced_workspace_root_are_not_followed ... ok
test locked_file_reports_original_io_and_remaining_entries_without_retry ... ok
test external_unpaired_utf16_filename_is_preserved_without_panicking ... ok
test unmarked_and_modified_markers_never_authorize_deletion ... ok
test marker_copy_to_different_folder_is_not_ownership ... ok
test inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-5c722c1656c1486b8c5780804bf485d0.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 공개 함수·타입 시그니처와 fixture는 그대로다. 새 오류 variant는 `WorkspaceErrorKind::CleanupIncomplete`다. 전에는 마지막 `remove_dir` IO 오류만 있었고, 이제 검증한 객체의 close 뒤 그 경로가 남아 있으면 삭제 원인을 추측하지 않고 이 상태를 낸다.
- `WORKSPACE_MARKER` 파일 이름은 그대로지만 내용 판은 1→2다. canonical 경로만 있던 표시에 볼륨/파일 ID 24바이트를 추가해 같은 경로의 다른 root도 구분한다. 이전 내용 판 표시는 승인하지 않으며 기존 데이터를 자동 변환·삭제하지 않는다. 이것은 미확정 작업공간 접점의 안전 보정이며 폐기한 형식을 위한 호환 분기는 없다.
- 접점 1이나 다른 모듈 공개 표면 변경 없음. 상대 트랙 fixture는 `hbs_agent::fixtures::BASE`, `TARGET` 그대로다.

## 지시서와 다른 점, 남은 것

요청된 F2 root·조상 고정과 비간섭은 구현·검증했다. r2 F1·F3 시험을 고치거나 기대값을 완화하지 않았다. 새 의존성, 보호 경로 예외 사용, 다른 브랜치 변경 없음.

읽기 검토에서 **기존 내부 목록 재귀의 별도 한계**를 찾았다. 작업공간 내부의 빈 하위 폴더는 metadata 검사 뒤 속성 전용 handle로 일시 reparse point가 될 수 있고, 기존 `inventory_dir`의 절대경로 `read_dir`가 외부 metadata를 열거할 가능성이 있다. 이번에 닫은 것은 작업공간 root와 조상 교체 경로이며, 그 아래의 동시 재귀 열거 전체를 새로 구현한 것은 아니다. 이 내부 경쟁은 코드 검토상 판단이고 별도 실행 재현 시험은 하지 않았다. 정해진 호출 순서는 에이전트 쓰기가 멈춘 뒤 collect/cleanup이며, 문서 8절에 그 한계를 명시했다. 범위 밖 수정을 섞지 않았고 후속 판단을 요청한다.

관리자인 다른 프로세스가 공유 고정을 넘는 경우, 모든 ACL·파일시스템 조합, 소유 표시의 악의적 위조나 hardlink 격리는 보장하지 않는다. file-ID 조회를 지원하지 않으면 오류로 끝내며 약한 경로 비교로 대신하지 않는다. 내부 트리의 크기/삭제 시간 상한도 추가하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 dependency·Cargo.toml·Cargo.lock 변경 없음. 직접 작성한 Windows FFI만 추가했다. 공식 API 문서로 서명·상수·구조체·소유권을 확인했고 외부 소스 코드를 가져오지 않았다. GPL Zed 코드를 읽거나 복사하지 않았다. subprocess 시험은 현재 native test exe만 CREATE_NO_WINDOW와 argv로 실행하며 환경 변수·셸·실제 에이전트를 쓰지 않는다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실제 AI 에이전트·hilbench·장비를 실행하지 않았다. 관리자 공격자의 고정 우회와 모든 파일시스템 조합은 검증하지 않았다고 문서에 적었다.

## 매니저에게 요청

r3 변경과 r2 F1·F3의 함께 리뷰를 요청한다. 추가 의존성·수정 범위 승인은 필요 없다. 위에서 구분한 내부 목록 재귀의 동시 reparse 경쟁은 기존 별도 한계로 후속 조사/수정 범위를 판단해 달라. 이번 root·조상 F2의 성공을 내부 모든 파일시스템 경쟁에 대한 보장으로 확대하지 않았다.

## 사용자 지시

> [dev-b] T033 r3: D:\hbstudio-wt\coord\tasks\T033-agent-workspace\fix-r3.md를 읽고 수행
