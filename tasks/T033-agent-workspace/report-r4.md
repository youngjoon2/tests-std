# T033 r4 보고
- Instruction-Rev: 9
- task: T033-agent-workspace | round: 4 | status: done
- branch: task/T033-agent-workspace | commit: 6fef39299037dc6e5ad89b88f340d68c33ce8e77 | gate: PASS

## 변경 요약

- r3 F1을 수정했다. 새 항목 목록과 정리 실패의 남은 목록은 검증된 루트에서 열린 디렉터리 handle로 이름·종류·크기를 함께 얻는다. 하위 폴더를 부모 handle 기준으로 열며, 목록에서 절대 경로의 `read_dir`·`symlink_metadata`로 되돌아가지 않는다.
- 종류 검사 뒤 하위 폴더가 junction으로 바뀌는 수집·정리 실패·삭제 시험과 열거 중 전환 후 원복 시험을 추가했다. r3 코드에 같은 시험 지점만 넣은 gate에서 세 목록 시험이 실제 외부 이름·종류·크기 누출로 실패했다. 삭제 시험은 기존 코드에서도 외부를 보존했고 수정 후에도 통과한다.
- `FILE_FULL_DIR_INFO` 해석, 독립 ABI 배치, 실제 여러 조회 버퍼에 걸친 목록과 반복 수집을 검증한다. 기존 r3 시험과 기대값은 변경하지 않았다.
- 지정된 main `c7044fcabf5dbd836f04577c225872696f0eb0ce` 위로 rebase했다. T032 ACP 부분과 T036을 유지하고 작업공간 부분만 합쳤다.
- 일반 파일인 소유 표시의 접근 권한 이름을 `FILE_LIST_DIRECTORY`에서 `FILE_READ_DATA`로 바로잡았다. 두 상수의 값은 1로 같고 동작은 바뀌지 않는다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1·2 준비와 쓰기 전 거절 | 기존 `workspace_contract`의 준비·이름·중복·루트·미저장 편집·바이트 시험 그대로 통과. 준비의 빈 폴더 확인도 열린 루트 handle 열거로 변경했다. |
| 3 결과 여섯 상태 | 기존 `collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory`, `unreadable_result_retains_io_error_kind_code_and_message` 그대로 통과. |
| 4 새 항목 목록 | `collection_directory_changed_to_junction_during_query_hides_outside_metadata`, `transient_directory_junction_during_query_never_publishes_target_metadata`. 외부 항목과 외부 오류 경로가 없고 지속된 전환은 `Link` 등 원인이 있는 상태다. 기존 정적 링크·잠긴 파일 metadata·unpaired UTF-16·한도 시험도 유지했다. |
| 5·6 불변 수집·원문 | 기존 반복 수집·BOM·CRLF·마지막 개행 시험 그대로. 새 `inventory_spans_query_buffers_and_restarts_with_the_same_bounded_result`는 300개 긴 이름을 두 번 수집하여 동일한 앞 256개와 잘림을 검증한다. |
| 7·8 선택 반영 | 기존 세 구간 부분 선택·빈 선택·낡음·기준 불일치·undo·작업공간 없는 반영 시험 그대로 통과. 적용 코드는 바꾸지 않았다. |
| 9·10 정리·밖을 건드리지 않음 | `cleanup_remaining_directory_changed_to_junction_hides_outside_metadata`, `deletion_directory_changed_to_junction_preserves_outside_tree`; 기존 marker·root·ancestor·hardlink·배타 잠금 시험 그대로 통과. |
| 11 임의 입력 | 기존 작은 이름·바이트 속성 시험 그대로. 새 레코드 시험은 잘못된 길이·다음 offset·경로 구분자·음수 크기를 `InvalidData`로 거절하고 UTF-16 원문을 보존한다. |
| 12 설정 없음 | 새 환경 변수·설정·fallback 없음. 위치는 계속 호출자가 준다. |
| 13 설명 문서 | T033 부분 1·2·4·5·7·8절에 동시 변경 조건, 세 결과의 외부 경계, 실제 handle 열거, 영향과 한계를 기록했다. 에이전트 쓰기 중단을 호출자 계약으로 요구하던 문장은 제거했다. T032 부분은 그대로다. |
| 14 의존성 | main 대비 일반 의존에 `hbs_doc` 한 줄만 추가. `Cargo.lock`도 `hbs_agent`의 그 연결 한 줄뿐. 외부 패키지 추가 없음. gate dependency PASS. |
| 15 밖의 작업 비간섭 | 기존 `ancestors_allow_other_process_file_operations_during_every_workspace_operation` 그대로 통과. 조상의 WRITE 공유는 변경하지 않았다. |
| 16 root·ancestor 바꿔치기 | 기존 transient ancestor, empty root, copied marker, cleanup handoff, before/after final close 시험 그대로 통과. |
| 17 실행 맥락 | 이번 gate는 PowerShell 직접 실행, High 무결성, SeBackupPrivilege·SeRestorePrivilege 둘 다 Disabled. 이 맥락의 배타 잠금 시험 통과. Enabled 맥락은 실행하지 않았으며 아래에 구분했다. |
| 18 Windows API 근거 | 새 함수 선언 없이 기존 `GetFileInformationByHandleEx`의 디렉터리 열거 클래스를 사용한다. 아래 공식 근거와 각 unsafe의 전제를 소스에 기록했다. |
| 19 결정적 경쟁 시험 | 네 시험 모두 실제 `FSCTL_SET_REPARSE_POINT`로 빈 폴더를 바꾸며 hook 횟수를 검증한다. sleep·확률 경쟁 없음. r3 F1 코드에서 세 목록 시험 실패를 실제 확인했다. |
| 20 상수 이름 | `windows::read_file`의 일반 파일 접근은 `FILE_READ_DATA`다. 값 1과 공유·옵션은 동일하다. |
| 21 rebase | 지정 기준 커밋이 HEAD의 조상이다. T032 소스·시험과 T036이 포함된 `hbs_hilbench`는 기준 대비 diff가 없고 gate에서 그대로 통과했다. 손으로 합친 자리는 아래에 적었다. |

## 설계 결정과 이유

### 동시 변경을 견디는 방법

`inventory`가 `OwnedGuard`의 검증된 루트 handle을 받는다. 각 폴더에서 `GetFileInformationByHandleEx(FileFullDirectoryRestartInfo=15)`로 시작하고 `FileFullDirectoryInfo=14`로 이어 간다. 기록의 이름·속성·크기를 함께 사용하므로 이름을 얻은 뒤 바뀐 경로의 metadata를 읽는 틈도 없다. 하위 폴더는 단일 이름으로 `NtOpenFile`을 호출하고 `FILE_OPEN_REPARSE_POINT`와 handle metadata 확인을 거쳐 재귀한다. 기존 조상과 소유 표시의 고정은 계속 살아 있다.

각 열거의 전후에 handle의 종류를 검사한다. 지속된 링크 전환은 그 폴더에서 모은 기록을 버리고 해당 경로의 `Link` 오류로 나온다. 이미 부모 목록에서 얻은 `Directory` 항목과 같은 경로의 오류가 함께 있을 수 있다. 잠금·지원하지 않는 조회·다른 IO 실패는 원래 OS 종류·코드·메시지를 보존한다. 전환과 원복 사이의 조회에도 외부로 가지 않는 근거는 종류 재검사만이 아니라 handle 객체 자체에 대한 열거다.

조회 버퍼는 8바이트 정렬의 128 KiB 고정 메모리다. 이름 시작 위치는 trailing padding이 포함된 `size_of` 대신 `offset_of!(FileFullDirInfo, file_name)`로 구한다. 다음 기록 offset·정렬·범위·짝수 UTF-16 바이트 길이·단일 component를 검사한다. 일반 파일의 음수 크기는 오류다. `.`과 `..`는 제외하고 짝 없는 UTF-16은 `OsString::from_wide`로 보존한다. 오류를 경로 기반 조회로 우회하지 않는다. 출력 예산 256개와 깊이 32는 그대로다.

정리의 `remove_dir_all` 경로는 바꾸지 않았다. 종류 검사 직후 junction을 삽입하는 시험에서 링크 자체만 제거되고 외부 sentinel 둘의 존재·바이트가 유지된다. 성공한 정리는 반환형이 `()`이므로 사라진 항목의 `Link` 상태를 따로 반환하지 않는다. 실패하면 원인과 안전한 남은 목록을 검증한다. 기존 삭제 보장이 이미 충족된 부분을 재구현하지 않았다.

### Windows API와 배치의 공식 근거

| 사용 | 근거 |
|---|---|
| 기존 `GetFileInformationByHandleEx`의 두 열거 클래스, 동기 호출, 오류 | [함수](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [FILE_INFO_BY_HANDLE_CLASS](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class) |
| `FILE_FULL_DIR_INFO`의 C 필드·8바이트 정렬·FileNameLength·NextEntryOffset | [공식 구조체](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_full_dir_info). 독립 시험이 size 72, align 8, EndOfFile 40, FileAttributes 56, FileNameLength 60, EaSize 64, FileName 68을 확인한다. |
| 열린 객체의 목록, metadata 지연 가능성 | [MS-FSA 2.1.5.6.3 Directory Information Queries](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/fa8194e0-53ec-413b-8315-e8fa85396fd8). `Open.File.DirectoryList` 순회 계약에서 handle 조회가 경로를 다시 해석하지 않는다는 결론을 도출했다. |
| 종료 오류 18만 정상 끝으로 취급 | [System Error Codes 0–499](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)의 `ERROR_NO_MORE_FILES`. 다른 오류는 그대로 반환한다. |
| 디렉터리·reparse·device 속성 | [File Attribute Constants](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants) |
| 부모 handle 아래 단일 component 열기, `FILE_READ_DATA` 이름 | 기존 [NtOpenFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntopenfile), [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile) 계약을 유지한다. |

추가된 unsafe는 query 호출과 초기화된 `Vec<u64>`의 읽기 전용 byte slice 변환이다. live handle, 동기 호출, 버퍼 수명·정렬·크기, 파싱 중 가변 접근 없음의 전제를 각 블록 옆에 적었다. 공개 구조체 외의 배치나 undocumented API에 기대지 않는다.

### rebase에서 합친 곳

r3 끝 `e1f2806b8ce3ace2386f4a3b2f3e54720cd972de`까지 세 커밋을 지정 main 위로 rebase했다. r1 적용에서 세 파일이 충돌했고 다음처럼 해결했다. r2·r3은 그대로 적용됐다.

- `Cargo.lock`: T032의 `futures`, `hbs_rpc`, `serde_json`을 유지하고 `hbs_doc`만 더했다.
- `crates/hbs_agent/src/lib.rs`: T032의 crate 설명과 `pub mod acp`를 그대로 두고 작업공간 모듈·공개 재내보내기·fixture를 덧붙였다.
- `docs/interfaces/hbs_agent.md`: T032 원문 전체를 앞에 두고 T033 문서를 뒤에 합쳤다. T032 문서 prefix를 기준 커밋과 바이트 비교했다.
- `crates/hbs_agent/Cargo.toml`은 충돌 없이 자동 병합됐고 `hbs_doc.workspace = true` 한 줄만 기준 대비 추가됐다.

T032의 `src/acp`, `tests/acp.rs`, `tests/acp_support`와 T036이 포함된 `crates/hbs_hilbench`는 지정 기준과 diff가 없다. r3의 `workspace_contract.rs`, `workspace_safety.rs`, 기존 `filesystem/tests.rs`도 바꾸지 않았다. `attack_tests.rs`는 기존 시험 뒤에 새 시험을 추가했으며 기존 기대값은 유지했다.

### 실행 맥락과 생성물

`whoami /groups /fo csv`의 자기 토큰 Mandatory Label은 High(S-1-16-12288)이고 `whoami /priv /fo csv`에서 SeBackupPrivilege와 SeRestorePrivilege는 모두 Disabled다. 권한을 켜거나 상승하지 않았고 Git Bash를 통해 Enabled 토큰을 만들지도 않았다. 따라서 이번 개발자 검증은 Disabled 맥락의 결과이며, `reviewer.md` 3절의 Enabled 맥락 확인을 대신했다고 주장하지 않는다.

이번 r4의 정상 시험과 F1 기준 실행 시험은 만든 트리를 정리했다. 목록 assertion은 junction 복원과 정상 정리가 끝난 뒤 평가하므로 의도한 F1 실패도 새 junction을 남기지 않았다. 최종 hbs_agent 실행 뒤 `target/t033*`의 디렉터리 이름 목록은 시작 전과 같다: 이전 r3 실패 흔적 3개, `t033-safety`(이전 하위 1개), 빈 `t033-tests`다. 기존 흔적은 지우거나 수정하지 않았다. 새 로그·조립 중 helper 사본·보고 초안은 자기 `target` 아래에만 있다. 모든 신규 링크의 양쪽 끝은 각 시험이 만든 target 하위 트리 안이었다.

## gate 출력

검증 명령은 매번 자기 worktree에서 `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief-v2.md`다. cargo는 겹쳐 실행하지 않았다.

최초 조립 중 gate는 아직 호출부에 연결하지 않은 새 helper의 미사용 항목과 clippy 표기 경고로 실패했다. suppress하지 않고 helper 연결 순서를 정리했으며 `is_multiple_of`·`as_chunks`로 고쳤다. 다음은 그 실패 부분 원문이다.

```text
error: constant `FILE_FULL_DIRECTORY_INFO` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:35:7
   |
35 | const FILE_FULL_DIRECTORY_INFO: i32 = 14;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `-D dead-code` implied by `-D warnings`
   = help: to override `-D warnings` add `#[expect(dead_code)]` or `#[allow(dead_code)]`

error: constant `FILE_FULL_DIRECTORY_RESTART_INFO` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:36:7
   |
36 | const FILE_FULL_DIRECTORY_RESTART_INFO: i32 = 15;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: constant `FILE_ATTRIBUTE_DIRECTORY` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:38:7
   |
38 | const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0010;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^

error: constant `FILE_ATTRIBUTE_DEVICE` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:39:7
   |
39 | const FILE_ATTRIBUTE_DEVICE: u32 = 0x0040;
   |       ^^^^^^^^^^^^^^^^^^^^^

error: constant `FILE_ATTRIBUTE_REPARSE_POINT` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:40:7
   |
40 | const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: constant `ERROR_NO_MORE_FILES` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:42:7
   |
42 | const ERROR_NO_MORE_FILES: i32 = 18;
   |       ^^^^^^^^^^^^^^^^^^^

error: constant `DIRECTORY_BUFFER_BYTES` is never used
  --> crates\hbs_agent\src\filesystem\windows.rs:46:7
   |
46 | const DIRECTORY_BUFFER_BYTES: usize = 128 * 1024;
   |       ^^^^^^^^^^^^^^^^^^^^^^

error: struct `FileFullDirInfo` is never constructed
  --> crates\hbs_agent\src\filesystem\windows.rs:49:8
   |
49 | struct FileFullDirInfo {
   |        ^^^^^^^^^^^^^^^

error: struct `DirectoryEntry` is never constructed
  --> crates\hbs_agent\src\filesystem\windows.rs:64:19
   |
64 | pub(super) struct DirectoryEntry {
   |                   ^^^^^^^^^^^^^^

error: function `enumerate_directory` is never used
   --> crates\hbs_agent\src\filesystem\windows.rs:370:15
    |
370 | pub(super) fn enumerate_directory(
    |               ^^^^^^^^^^^^^^^^^^^

error: function `invalid_directory_record` is never used
   --> crates\hbs_agent\src\filesystem\windows.rs:413:4
    |
413 | fn invalid_directory_record() -> io::Error {
    |    ^^^^^^^^^^^^^^^^^^^^^^^^

error: function `directory_field` is never used
   --> crates\hbs_agent\src\filesystem\windows.rs:420:4
    |
420 | fn directory_field<const N: usize>(bytes: &[u8], offset: usize) -> io::Result<[u8; N]> {
    |    ^^^^^^^^^^^^^^^

error: function `parse_directory_page` is never used
   --> crates\hbs_agent\src\filesystem\windows.rs:428:4
    |
428 | fn parse_directory_page(
    |    ^^^^^^^^^^^^^^^^^^^^

error: manual implementation of `.is_multiple_of()`
   --> crates\hbs_agent\src\filesystem\windows.rs:445:32
    |
445 |         if name_length == 0 || name_length % 2 != 0 || name_length > u16::MAX as usize {
    |                                ^^^^^^^^^^^^^^^^^^^^ help: replace with: `!name_length.is_multiple_of(2)`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#manual_is_mult
iple_of
    = note: `-D clippy::manual-is-multiple-of` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_is_multiple_of)]`

error: manual implementation of `.is_multiple_of()`
   --> crates\hbs_agent\src\filesystem\windows.rs:451:26
    |
451 |         if next != 0 && (next % 8 != 0 || next < name_end || next >= bytes.len()) {
    |                          ^^^^^^^^^^^^^ help: replace with: `!next.is_multiple_of(8)`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#manual_is_mult
iple_of

error: using `chunks_exact` with a constant chunk size
   --> crates\hbs_agent\src\filesystem\windows.rs:458:14
    |
458 |             .chunks_exact(2)
    |              ^^^^^^^^^^^^^^^ help: consider using `as_chunks` instead: `as_chunks::<2>().0.iter()`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#chunks_exact_t
o_as_chunks
    = note: `-D clippy::chunks-exact-to-as-chunks` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::chunks_exact_to_as_chunks)]`

error: could not compile `hbs_agent` (lib) due to 16 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_agent` (lib test) due to 8 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

r3 F1 코드에 새 시험 지점과 시험만 붙인 기준 실행의 실패 부분 원문이다. 외부 sentinel은 보존했고 시험 트리를 먼저 정리한 뒤 이 assertion을 실행했다. 삭제 시험은 이 기준 실행에서도 통과했다.

```text
failures:

---- filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata stdout ----

thread 'filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata' (77436) panicked at crates\hbs_agent\src\filesystem\attack_tests.rs:286:5:
outside metadata escaped into entries: ExtraListing { entries: [ExtraEntry { relative_path: "sub", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace\\sentinel", kind: File, size: Some(17) }, ExtraEntry { relative_path: "sub\\sentinel", kind: File, size: Some(18) }], truncated: false, errors: [] }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata stdout ----

thread 'filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata' (35556) panicked at crates\hbs_agent\src\filesystem\attack_tests.rs:286:5:
outside metadata escaped into entries: ExtraListing { entries: [ExtraEntry { relative_path: "sub", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace\\sentinel", kind: File, size: Some(17) }, ExtraEntry { relative_path: "sub\\sentinel", kind: File, size: Some(18) }], truncated: false, errors: [] }

---- filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata stdout ----

thread 'filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata' (71776) panicked at crates\hbs_agent\src\filesystem\attack_tests.rs:286:5:
outside metadata escaped into entries: ExtraListing { entries: [ExtraEntry { relative_path: "hbstudio-workspace-v1.marker", kind: File, size: Some(221) }, ExtraEntry { relative_path: "locked.bin", kind: File, size: Some(17) }, ExtraEntry { relative_path: "sub", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace", kind: Directory, size: None }, ExtraEntry { relative_path: "sub\\child\\workspace\\sentinel", kind: File, size: Some(17) }, ExtraEntry { relative_path: "sub\\sentinel", kind: File, size: Some(18) }], truncated: false, errors: [] }


failures:
    filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata
    filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata
    filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata

test result: FAILED. 14 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.48s

error: test failed, to rerun pass `-p hbs_agent --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

수정본 전체 gate가 한 번 통과한 뒤 실제 조회 버퍼 경계·독립 ABI 시험을 더하고 최종 gate를 다시 통과했다. 최종 `hbs_agent` 시험 부분과 마지막 요약부 원문은 다음과 같다.

```text
Running unittests src\lib.rs (target\debug\deps\hbs_agent-6b68636a6c936593.exe)

running 21 tests
test acp::policy::tests::lexical_scope_is_component_based_and_fails_closed ... ok
test filesystem::race_tests::external_file_worker ... ok
test acp::tests::all_fourteen_updates_are_known_future_variants_are_not_errors ... ok
test acp::tests::every_interpreted_object_rejects_decoded_duplicate_keys ... ok
test filesystem::windows::directory_record_tests::directory_record_layout_matches_the_published_windows_abi ... ok
test filesystem::windows::directory_record_tests::directory_records_preserve_names_and_stop_at_the_last_entry ... ok
test filesystem::windows::directory_record_tests::directory_records_reject_invalid_bounds_and_components ... ok
test acp::tests::small_malformed_bytes_and_field_permutations_do_not_panic ... ok
test filesystem::tests::directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes ... ok
test filesystem::attack_tests::empty_root_reparse_before_marker_create_never_writes_into_target ... ok
test filesystem::race_tests::live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff ... ok
test filesystem::attack_tests::root_reparse_at_final_close_reports_link_without_deleting_target ... ok
test filesystem::attack_tests::deletion_directory_changed_to_junction_preserves_outside_tree ... ok
test filesystem::race_tests::replacement_root_after_final_close_is_reported_and_never_deleted ... ok
test filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata ... ok
test filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata ... ok
test filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata ... ok
test filesystem::attack_tests::copied_marker_at_same_path_does_not_authorize_a_replacement_root ... ok
test filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup ... ok
test filesystem::attack_tests::inventory_spans_query_buffers_and_restarts_with_the_same_bounded_result ... ok
test filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s

     Running tests\acp.rs (target\debug\deps\acp-2e5cdcc06b438527.exe)

running 16 tests
test peer::descendant ... ok
test peer::entry ... ok
test cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive ... ok
test handshake_raw_fields_updates_and_all_stop_reasons ... ok
test close_reaps_descendant_and_does_not_touch_another_session ... ok
test fixed_policy_denies_execute_outside_and_relative_paths_once ... ok
test malformed_updates_permissions_and_response_keep_raw_and_connection ... ok
test missing_reject_once_cancels_for_policy_and_caller_denial ... ok
test pending_permission_bound_denies_overflow_and_cancels_the_rest ... ok
test pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens ... ok
test response_loss_is_not_normal_stop_and_preserves_process_exit ... ok
test launch_errors_are_original_and_do_not_fallback ... ok
test startup_mismatch_authentication_errors_and_duplicates_close_tree ... ok
test unsupported_content_busy_turn_and_late_decisions_never_send ... ok
test unsupported_requests_reply_once_unknown_notifications_never_reply ... ok
test updates_after_session_response_do_not_depend_on_future_poll_order ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.78s

     Running tests\workspace_contract.rs (target\debug\deps\workspace_contract-a00caf5c20ca54f0.exe)

running 14 tests
test invalid_and_duplicate_names_and_document_ids_write_nothing ... ok
test invalid_roots_are_rejected_before_writing ... ok
test selected_hunks_apply_once_and_empty_selection_preserves_history ... ok
test all_selected_hunks_share_one_undo_and_apply_without_workspace_io ... ok
test unreadable_result_retains_io_error_kind_code_and_message ... ok
test extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals ... ok
test prepare_copies_current_unsaved_bytes_and_unicode_names_exactly ... ok
test stale_and_diff_rejections_leave_document_revision_and_history_unchanged ... ok
test collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory ... ok
test bom_line_endings_and_final_newline_changes_remain_visible ... ok
test small_arbitrary_names_repeat_the_same_acceptance_or_rejection_without_writes_on_error ... ok
test extra_entry_budget_reports_truncation_deterministically ... ok
test small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo ... ok
test small_arbitrary_bytes_are_deterministic_and_never_repaired ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s

     Running tests\workspace_safety.rs (target\debug\deps\workspace_safety-03b5b3333995835c.exe)

running 13 tests
test attached_and_extra_junctions_are_not_followed_or_deleted_through ... ok
test hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes ... ok
test exclusive_marker_lock_prevents_collection_and_deletion ... ok
test exclusive_extra_file_lock_does_not_turn_metadata_into_content ... ok
test root_and_ancestor_junctions_are_rejected_before_writes ... ok
test external_unpaired_utf16_filename_is_preserved_without_panicking ... ok
test unmarked_and_modified_markers_never_authorize_deletion ... ok
test ordinal_case_renames_are_not_extras_and_do_not_delete_the_marker_early ... ok
test locked_file_reports_original_io_and_remaining_entries_without_retry ... ok
test root_delete_lock_is_rejected_before_removing_contents_or_marker ... ok
test marker_junction_and_replaced_workspace_root_are_not_followed ... ok
test marker_copy_to_different_folder_is_not_ownership ... ok
test inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-2b8bd327748b48459733f67ff1532195.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 함수·타입·결과 variant·소유 표시 형식은 r3와 같다. 바뀐 `inventory`는 private 구현이다. `hbs_agent::fixtures::BASE`, `TARGET`을 그대로 쓸 수 있다. T032 ACP 접점이나 다른 모듈 접점은 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

요청된 F1, 결정 9, rebase, 문서 수정과 수용 기준 19 시험을 수행했다. 이전 충족 시험의 기대값은 바꾸지 않았다. 새 parser/버퍼 경계 시험은 안전한 열거의 ABI·메모리·후속 조회 동작을 확인하기 위한 것이다.

수집 후의 변경, 쓰는 중인 파일의 원자적 스냅샷, 관리자 프로세스의 고정 우회, 표시의 위조와 hardlink 격리는 보장하지 않는다. 모든 ACL·파일시스템·Windows 판 조합과 Enabled 권한 맥락은 이번 세션에서 검증하지 않았다. 지원하지 않는 file-ID/열거 조회는 오류로 끝낸다. 에이전트 프로세스 자체의 외부 접근을 막는 sandbox도 아니다. 이러한 한계에 내부 junction 경쟁을 다시 포함시키거나 쓰기 중단을 호출자 조건으로 떠넘기지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

기준 main 대비 일반 의존 `hbs_doc`와 lock의 연결 한 줄만 추가된다. r4 자체의 새 외부 의존·feature·패키지는 없다. FFI와 parser는 공식 문서를 보고 직접 작성했으며 외부 구현 소스를 가져오지 않았다. GPL Zed 코드를 열거나 복사하지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실제 AI 에이전트·hilbench·네트워크·장비를 실행하지 않았다. gate의 기존 가짜 프로세스 시험과 시험 코드의 파일 변경만 사용했다. 기존 ACP의 실제 연동 미검증 표시는 유지했다.

## 매니저에게 요청

r4 리뷰를 요청한다. 새 의존성·경로·접점 변경 승인은 필요 없다. 수용 기준 17의 Enabled 맥락은 기존 리뷰 절차대로 별도 확인이 필요하다.

## 사용자 지시

> [dev-b] T033 r4: D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief-v2.md를 읽고 수행
