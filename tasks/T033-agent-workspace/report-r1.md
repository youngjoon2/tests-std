# T033 r1 보고
- Instruction-Rev: 9
- task: T033-agent-workspace | round: 1 | status: done
- branch: task/T033-agent-workspace | commit: 5b12c0109eeaf91500b374ad4f01e5c81e6425f8 | gate: PASS

## 변경 요약

- `hbs_agent`에 현재 문서 스냅샷의 바이트 그대로 복사, 턴 종료 뒤 수집, 기준 revision을 가진 행 비교 제안, 선택 적용, 소유 표시를 확인한 정리를 구현했다.
- 사용자 TC 경로는 받지 않는다. `Attachment`는 호출자 문서 ID, 작업공간 파일 이름, `Arc<Document>`, `Revision`을 받는다. 제안 적용은 메모리의 Editor에만 수행하고 파일을 다시 읽거나 저장하지 않는다.
- 루트와 조상의 reparse point를 거절하고 Windows 디렉터리 handle로 경로 치환을 막는다. 첨부 파일·표시도 nofollow로 검사한다. 실제 junction을 사용해 수집·정리와 외부 sentinel 보존을 확인했다.
- 공개 접점 설명, 작은 가짜 `BASE`/`TARGET` fixture, 계약·경로 안전 시험 26개를 추가했다. 변경은 허용된 8개 파일뿐이며 커밋 뒤 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 위치: `crates/hbs_agent/tests/workspace_contract.rs`(아래 C), `crates/hbs_agent/tests/workspace_safety.rs`(아래 S), `crates/hbs_agent/src/filesystem.rs`의 `#[cfg(test)]` 모듈(아래 U). 기대값 옆에 지시서 수용 기준 번호, I1/I3/AI-4/ST-3 등의 근거를 적었다.

| 기준 | 근거 |
|---|---|
| 1 | C `prepare_copies_current_unsaved_bytes_and_unicode_names_exactly`: 현재 미저장 스냅샷, BOM·CRLF/LF 혼합·끝 줄바꿈 없음, 한글·공백·BMP 밖 문자 파일명과 폴더 경로. |
| 2 | C `invalid_roots_are_rejected_before_writing`, `invalid_and_duplicate_names_and_document_ids_write_nothing`: 상대/없는/파일/비어 있지 않은 루트, 경로 탈출·ADS·장치 예약명·대소문자 중복·표시 이름 충돌·동일 문서 ID를 쓰기 전에 거절. S `root_and_ancestor_junctions_are_rejected_before_writes`도 확인. |
| 3 | C `collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory`: 여섯 상태와 폴더, 빈 결과 파일을 구분. C `unreadable_result_retains_io_error_kind_code_and_message`: 실제 Windows 파일 공유 잠금의 종류·번호·원문 메시지 보존. S `attached_and_extra_junctions_are_not_followed_or_deleted_through`: 첨부 자리가 junction이면 Link 오류. |
| 4 | C `extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals`, `extra_entry_budget_reports_truncation_deterministically`: 상대 경로, 종류, 파일 크기, 재귀 열거, 한도·결정적 순서. S `inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree`: 깊이 잘림. S의 junction/ordinal case/unpaired UTF-16 시험: 링크 대상은 열거하지 않고, 대소문자만 바뀐 첨부는 중복 표시하지 않으며 별개 파일과 잘못된 UTF-16 이름은 누락·손실하지 않음. |
| 5 | C 수집 상태 시험과 작은 임의 바이트 시험에서 두 번 수집한 결과가 동일하고 파일 바이트가 그대로임을 확인. |
| 6 | C `bom_line_endings_and_final_newline_changes_remain_visible`: 전체 CRLF 변환·BOM 제거·끝 줄바꿈 제거가 원문과 ChangePart로 드러남. `small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo`는 깨진 행의 진단도 그대로 확인. |
| 7 | C `selected_hunks_apply_once_and_empty_selection_preserves_history`, `all_selected_hunks_share_one_undo_and_apply_without_workspace_io`, `stale_and_diff_rejections_leave_document_revision_and_history_unchanged`: 세 구간 중 하나/전체/빈 선택, 한 undo, 재적용·사용자 편집·undo 뒤 낡음, 동일 revision의 BaseMismatch, 잘못된 선택을 거절하고 원문·revision·undo/redo 보존. |
| 8 | C `all_selected_hunks_share_one_undo_and_apply_without_workspace_io`: 수집 뒤 파일을 바꾸고 작업공간을 정리해도 수집 당시 제안으로 적용하고 한 번에 되돌림. |
| 9 | S `unmarked_and_modified_markers_never_authorize_deletion`, `marker_copy_to_different_folder_is_not_ownership`, `marker_junction_and_replaced_workspace_root_are_not_followed`: 소유 검사, 다른 Workspace 값 없이 경로만으로 정리, 표시 복사·변조·링크 거절. S `locked_file_reports_original_io_and_remaining_entries_without_retry`, `root_delete_lock_is_rejected_before_removing_contents_or_marker`: 실제 파일/루트 공유 잠금, 원인·잔여 경로, 소유 표시 보존. junction 시험은 중첩 일반 폴더 안의 junction도 포함. |
| 10 | C Sandbox와 S Tree의 모든 정상 종료에서 형제 폴더 sentinel 바이트 보존 확인. S `hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes`: 내부 hardlink 이름만 지워지고 외부 바이트 보존. U `directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes`: 실제 root·ancestor rename이 거절되고 내부 파일 쓰기는 동작. |
| 11 | C의 고정 seed 작은 임의 바이트 64건(최대 48바이트), UTF-8 결과 32건(최대 6조각), 이름 48건×반복 2회. 재수집·원문·전체 적용·undo·오류 결정을 검사. S의 unpaired UTF-16 파일명도 실제 생성해 원문 PathBuf 보존 확인. |
| 12 | 제품 소스 검색과 diff 검토: 환경 변수·설정 읽기, 프로세스·네트워크 호출, 임시 위치 선택 없음. 테스트의 `env!("CARGO_MANIFEST_DIR")`는 target 아래 시험 폴더를 정하는 컴파일 시 상수이며 제품 기능에 없음. |
| 13 | `docs/interfaces/hbs_agent.md` 1~9절: 4.9 전체 보장 대조, API·순서, 결과·목록·한도, 호출자 계약·비보장, 미확정값 미구현, fixture 예제. |
| 14 | `hbs_agent` 일반 의존에 `hbs_doc` 한 줄과 lock의 해당 연결만 추가. 외부 패키지 추가 없음. 최종 gate의 의존·라이선스·경로 검사 PASS. |

## 설계 결정과 이유

1. **문서 정체성과 revision을 분리했다.** 같은 바이트인 다른 문서는 허용하고 같은 AttachmentId는 거절한다. ID와 Editor 대응, snapshot과 revision의 올바른 짝은 호출자가 보장해야 한다. 기준 revision은 제안 내부에 고정하고 적용 순간에도 확인한다.
2. **반영 경로는 접점 1 하나다.** `Proposal::apply`는 낡음 확인 후 `Editor::apply_diff`를 한 번 호출한다. BaseMismatch와 선택 오류를 바꾸지 않는다. 제안에는 diff 원문이 있으므로 작업공간 수명과 독립이다.
3. **결과를 여섯 상태로 구분했다.** 변경 없음 / 변경 제안 / UTF-8 아님 / 없어짐 / 너무 큼 / 읽지 못함. 폴더는 NotFile, 심볼릭 링크·junction·기타 reparse point는 Link를 가진 읽지 못함이다. 빈 파일은 정상 UTF-8 제안이고 없어짐은 삭제 제안이 아니다.
4. **한도는 코드 상수다.** 파일별 결과 1 MiB, 잘못된 UTF-8 발췌 64바이트, 새 항목과 열거 오류 합계 256개, 목록 탐색 깊이 32다. 원시 버퍼·목록·재귀 비용을 제한하는 Studio 한도이고 hilbench 허용 크기의 가정이 아니다. TooLarge 시험은 작은 파일의 `set_len`으로 만들었으며 큰 버퍼를 만들지 않았다.
5. **새 항목은 metadata 목록뿐이다.** 각 폴더의 이름 순서로 깊이 우선 열거하고 bounded BTreeMap으로 앞쪽 항목만 유지한다. 일반 파일만 크기가 있고 폴더·링크는 None이다. 잘림과 열거 오류를 함께 내보내며 링크로 내려가지 않는다.
6. **표시로 소유를 확인하고 자동 복구하지 않는다.** 표시에는 판과 canonical root 경로를 기록한다. 원래 핸들 없이 이후 프로세스가 정리할 수 있고 다른 폴더에 표시만 복사하면 거절된다. 이것은 위조 방지 인증 수단은 아니다. IO 실패 때 부분 공간과 원인을 보여 주며 rollback·재시도·readonly 속성 변경을 하지 않는다.
7. **Windows 경로를 실제 OS 동작으로 검증했다.** 속성만 조회하는 디렉터리 handle은 공유 제약을 만들지 못하므로 `FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES`를 사용한다. 정리 루트에는 DELETE 권한도 먼저 요청한다. 파일 이름은 사전 보수적 Unicode 대문자 충돌 검사와 Windows ordinal 검사를 하며, 수집·정리의 제외 비교는 ordinal을 사용해 별개인 SS/ß를 섞지 않는다. `~`는 8.3 별칭과 충돌하는 첨부를 예방하기 위해 거절한다.

링크 시험은 이 PC에서 **실행할 수 있었다**. 테스트가 자기 target 하위에 실제 Windows junction을 직접 만들었고 첨부 자리, 새 항목, 중첩 폴더, root·ancestor·marker 대체를 시험했다. 심볼릭 링크 생성 권한에 의존한 건너뛰기는 없다. 실제 junction 및 hardlink의 외부 sentinel은 정리 뒤에도 같은 바이트였다.

시험 후 남은 작업공간 확인:

```text
T033 residual fixtures: safety=0, contracts=0, pins=0
```

개발 중 실패했던 junction 분류 시험과 root 잠금 시험의 자기 fixture도 경로를 target 하위로 확인하고, 링크 자체와 명시한 파일만 지운 뒤 외부 sentinel이 그대로임을 확인했다. 현재 `target/t033-safety`와 `target/t033-tests`에는 항목이 없고 `target/t033-pin-*` 폴더도 없다. 빌드 산출물과 로컬 gate 로그만 target에 남는다.

## gate 출력

지시서의 명령으로 최종 gate를 실행했다. 아래는 추가 시험의 최종 집계와 마지막 요약부 원문이다. 최종 실행에 실패 부분은 없다.

```text
running 1 test
test filesystem::tests::directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-085bed95b2d74770aae7809b9c9746c9.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 gate가 lock 연결 미생성, 큰 CleanupError의 clippy 경고, 테스트 helper의 unwrap lint, junction 삭제 종류 판단, 속성 전용 root 잠금 시험에서 실패했다. 각각 lock 연결 생성, 잔여 목록 Box 보관, 테스트 전용 이유 있는 lint 허용, reparse 항목의 DIRECTORY 속성 사용, 목록 접근을 포함한 directory pin과 실제 rename 시험으로 수정한 뒤 위 최종 gate를 통과했다.

## 접점

- 제안: 접점 9의 작업공간·변경 제안 부분. `Workspace`, `Attachment`, `Collection`, `Proposal`과 typed 오류·상태를 공개한다. 설명은 `docs/interfaces/hbs_agent.md`다.
- 사용: 확정된 접점 1의 Document·Editor·Revision·DocumentDiff·apply_diff. 다른 모듈의 공개 접점은 바꾸지 않았다.
- 상대 트랙 fixture: `hbs_agent::fixtures::BASE`, `TARGET`. 세 행 변경 구간을 가진 작은 가짜 주석 문서이고 파일 IO 없이 사용 가능하다. 문서 9절에 전체 호출 예제가 있다.

## 지시서와 다른 점, 남은 것

- 수정 범위나 의존성의 이탈은 없다. ACP 연결(T032), 화면, 위치 선정, 잔여 공간 탐색, 슬롯 프롬프트, 미확정값 선언 표시는 지시서대로 구현하지 않았다.
- 작업공간은 sandbox가 아니다. 에이전트의 외부 변경·중간 변경·삭제했던 새 파일을 이 모듈이 증명하거나 감사하지 않는다. stable std에서 hardlink의 외부 별칭을 판별하는 기능도 없으며 hardlink 격리를 보장하지 않는다.
- 표시 자체를 쓰다가 실패하면 불완전 표시 때문에 정리 소유 검사도 실패할 수 있다. 모든 내용과 표시를 지운 뒤 마지막 빈 root 삭제만 경쟁/IO로 실패하면 unmarked root가 남을 수 있다. 이 경우 남은 root와 원인을 반환하고 자동 재시도하지 않는다. 기존 root 삭제 잠금은 내용 삭제 전에 거절하도록 보강했다. 접점 문서 3·7절에 제한을 명시했다.
- 1 MiB는 원시 결과 파일별 한도다. 문서 파싱·diff 메타데이터의 총 메모리나 최악 비교 시간을 보장하는 한도는 아니다. 모델 계층은 백그라운드 호출과 보관한 스냅샷 수를 관리해야 한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 `hbs_doc.workspace = true`만 추가했고 Cargo.lock의 hbs_agent 의존 목록에 hbs_doc 연결 한 줄만 바뀌었다. 외부 패키지는 추가하지 않았다.
- 외부 소스 코드를 가져오지 않았다. 파일 IO는 표준 라이브러리다. Windows 문자열 비교와 테스트의 junction 생성용 Win32 선언·버퍼 조립은 직접 작성했다.
- API 계약 참고: [CompareStringOrdinal 공식 문서](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-comparestringordinal), [Rust OpenOptionsExt](https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html), [Rust remove_dir_all](https://doc.rust-lang.org/std/fs/fn.remove_dir_all.html). 제품 source에 문자열 비교 API의 근거 URL과 unsafe 전제 주석을 남겼다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정을 만들지 않았다. 실제 에이전트·hilbench·장비는 실행하지 않았으며 테스트가 작은 작업공간의 파일을 바꿨다. ACP 프로세스의 격리·권한·사용자 MCP 상속을 이 시험으로 검증했다고 주장하지 않는다. 에이전트가 모른다고 밝힌 값의 표시·적용 차단은 매니저 결정 5에 따라 미구현으로 명시했다.

## 매니저에게 요청

접점 9 작업공간 부분의 리뷰·확정을 요청한다. 추가 의존성이나 수정 범위 요청은 없다. 결정 1의 overview.md 책임 보충과 T032 병합 순서에 따른 후속 rebase 전달은 매니저 절차를 따른다. 이 회차에서 임의 rebase나 다른 브랜치 수정은 하지 않았다.

## 사용자 지시

> [dev-b] T033 r1: D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md를 읽고 수행
