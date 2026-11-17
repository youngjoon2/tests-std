# T038 r2 보고
- Instruction-Rev: 10
- task: T038-project-files | round: 2 | status: done
- branch: task/T038-project-files | commit: f4c64b3559603046e9d88cc8786956407f3867fd | gate: PASS

## 변경 요약

`hbs_project` 패키지와 접점 2의 파일 표면을 처음 구현했다. 폴더 하나의 제한된 목록, 무손실 UTF-8 읽기, 바이트 기준 바깥 변경 감지, 관찰한 상태에만 쓰는 저장을 제공한다. 바꾸기 뒤 대상의 바이트가 요청 문서와 같은지 읽어 확인한 때에만 Saved다. 다르거나 읽지 못하면 원본 백업을 지우지 않고 실패 원인과 원본 경로를 반환한다.

r1의 중단 기록을 접점 설명으로 다시 쓰고 탐침 스크립트를 제품 패키지에서 삭제했다. `fixtures::MIXED_TC`·`PLAIN_TC`와 컴파일되는 공개 표면을 제공한다. 실제 UI·gpui 서비스, revision 연결은 이번 범위 밖이다.

r2 지시대로 r1 커밋을 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd 위로 rebase했다. rebase된 r1은 329b842이며 충돌은 없었다. 기준에 있는 AGENTS.md는 Instruction-Rev 10이므로 이 보고서도 10이다. 파일 내용·브랜치 이외의 다른 작업자 변경을 건드리지 않았다.

## 수용 기준별 근거

시험은 `crates/hbs_project/src/windows/tests.rs`에 있다. 아래 이름의 공통 접두사 `windows::tests::`는 생략한다.

| 기준 | 근거 |
|---|---|
| 1 목록 | `listing_is_sorted_bounded_lossless_and_never_follows_junctions`: CsV, 제외되는 txt, 하위 폴더, 실제 junction, 숨김·시스템, 한글·공백·BMP 밖 이름, 짝 없는 UTF-16 이름, UTF-16 순서와 작은 한도. 파일 symlink 생성은 권한 의존이므로 하지 않았다. |
| 2 읽기 | `lossless_open_and_save_fixtures_and_new_identity`: BOM, CRLF/LF 혼합, 끝 줄바꿈 없음, 한글, 주석·빈 행·깨진 행·빈 파일의 원문과 스냅샷 바이트·크기. fixture의 바이트 성질도 직접 단정한다. |
| 3 읽기 오류 | `errors_missing_directory_invalid_utf8_and_size_are_distinct`, `exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files`: 없음/폴더/비 UTF-8 위치/16 MiB 초과/잠금의 32와 메시지. 큰 파일 시험은 set_len을 써서 큰 버퍼를 만들지 않는다. |
| 4 저장 | `lossless_open_and_save_fixtures_and_new_identity`: fixture 모두의 저장 round-trip, 새 파일 ID, 새 기준으로 Unchanged. 수정 문서는 충돌 재호출 시험과 속성 보존 시험에서도 확인한다. Saved에는 판정·실행 상태가 없다. |
| 5 실패 보존 | 실제 공유 잠금 시험, `read_only_and_multiple_hard_links_leave_original_and_no_side_files`, `parent_removed_from_path_preserves_moved_original`, 종류 변경 시험, `failure_after_temporary_flush_cleans_up_and_preserves_original`. 폴더/부모 변경은 시험이 원본을 다른 자리로 옮긴 뒤 일으켜 그 원문 보존을 검사한다. OS 1175·1176·1177 각각은 재현했다고 주장하지 않고 설명 문서 5절에 공식 실패 갈래를 적었다. |
| 6 기존 이름 보호 | `occupied_temporary_and_backup_names_are_preserved`: 이름을 고른 직후 확인 전에 기존 파일을 놓고 바이트·항목 수를 검사. `changes_during_temporary_write_are_checked_again_before_replacement`: 임시 작성 중 생긴 백업 이름도 마지막 확인에서 거절하고 보존. |
| 7 백업 정리 실패 | `post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning`: 실제 deny-delete handle로 정리 실패를 만들어 Saved + 남은 백업 경로·원인 32를 확인. 새 문서와 옛 원본 모두 검사. |
| 8 외부 변경 | `changed_deleted_and_directory_conflicts_never_overwrite_and_confirmed_state_is_conditional`, `junction_kind_change_is_a_conflict_without_touching_target`, `changes_during_temporary_write_are_checked_again_before_replacement`: 바이트/삭제/폴더/junction, 관찰 상태로 승인 후 저장 성공과 재변경 시 재거절, 임시 작성 중 바뀜. |
| 9 성질 계승 | `preserves_hidden_system_creation_time_and_named_stream`: 대체 스트림·숨김·시스템·생성 시각. 설명 문서 5절은 공식 계승 계약과 직접 시험하지 않은 ACL 등의 범위를 구분한다. |
| 10 감지 | `byte_detection_ignores_mtime_only_and_detects_bytes_with_restored_mtime`, 변경·삭제·종류·읽기 오류 시험. 바이트가 같고 mtime만 다르면 Unchanged, 같은 길이의 바이트를 바꾸고 mtime을 복원하면 Changed. |
| 11 비간섭 | `concurrent_peer_moves_work_during_each_operation_and_all_handles_close`: 목록 검색 handle/읽기 handle/임시 파일 handle이 살아 있는 시험 지점에서 별도 PowerShell 프로세스가 부모·조상 안으로 옮겨 넣고 이름을 바꾼다. list/open/detect/save 각각 실행됨을 단정하고 반환 뒤 대상·부모의 rename도 확인한다. |
| 12 실행 맥락 | PowerShell 직접 실행, High, 백업·복원 권한 Disabled. 아래 맥락 절 참조. 실제 잠금·junction·hard link를 사용하며 권한이나 토큰을 바꾸지 않았다. 권한 Enabled 맥락은 리뷰어 검증 사항이다. |
| 13 결정성·panic | `small_generated_bytes_and_names_are_deterministic_without_panics`: 고정 seed의 96개 작은 바이트 입력, 임의 unpaired surrogate 이름, 장치·NUL·ADS·드라이브 상대·wildcard 경로. 같은 입력의 읽기/오류 결과를 대조하고 UTF-8이면 무손실 저장한다. |
| 14 접점 문서 | `docs/interfaces/hbs_project.md` 1~8절: 표면·사용 순서, 목록·한도, 스냅샷·감지, 저장·실패 갈래, 성질, 보장 밖, 모델 계층 4.2와 대조, 시험 위치. |
| 15 의존·gate | hbs_doc과 Windows 대상 windows 0.62.2만 일반 의존. 기준과의 Cargo.lock diff는 hbs_project 항목뿐. 최종 gate 출력은 아래 원문. |
| 16 저장 뒤 불일치 | `post_replace_mismatch_retains_original_backup_and_reports_cause_and_path`: 마지막 검사 다음 지점에서 임시를 다른 파일로 바꾼다. 실제 ReplaceFileW 뒤 Failed/VerificationMismatch, 백업 경로, 백업의 원본 바이트, 대상의 바뀐 바이트, 임시 부재를 함께 검사한다. sleep이나 백업 충돌의 문서 밖 동작을 기대값으로 쓰지 않는다. 검증 분기를 없애면 저장이 Ok가 되어 이 시험의 unwrap_err에서 실패한다. |
| 17 보장 밖 문서 | 설명 문서 6절: 확인과 바꾸기 사이·정확히 같은 이름이라는 조건, r1 탐침의 관찰과 공식 계약의 구별, 결정 2가 원본은 남기지만 다른 프로그램의 그 파일은 보호하지 못한다는 한계. |

## 설계 결정과 이유

### 저장과 r2 결정 1~4

- 결정 1: 임시는 create_new, 백업은 부재 검사다. 처음 확인 시 기존 파일이 있으면 원인이 보이는 오류로 끝낸다. 다른 이름을 고르는 재시도는 없다. 확인 이후의 정확히 같은 이름에 대한 외부 경쟁은 문서의 보장 밖으로 명시했다.
- 결정 2: ReplaceFileW 성공만으로 Saved를 만들지 않는다. 대상 바이트의 새 읽기와 문서 원문 비교가 성공해야 한다. 불일치·읽기 실패는 백업 경로를 original_path에 넣고 백업을 남긴다. 일반 실패 정리는 임시 파일에만 적용한다.
- 결정 3: CoCreateGuid의 새 GUID와 원래 이름 앞 80 UTF-16 단위를 조합한 `.hbstudio-GUID.tmp/.bak`이다. 같은 폴더이며 `.csv`로 끝나지 않는다. 임시 생성은 배타적이고 사용 직전에 임시 ID·바이트와 백업 부재를 다시 확인한다.
- 결정 4: 조건·관찰·지키는 것/못 지키는 것을 설명 문서 6절에 적었다. r1의 기존 백업 이름 덮임은 관찰로만 남겼다. 해당 탐침을 제품에서 지웠으며 그 덮임을 자동 시험의 기대값으로 쓰지 않는다.

저장 절차는 원문 임시 쓰기 → 숨김·시스템 속성 설정 → FlushFileBuffers → 대상/임시/백업 최종 검사 → 백업을 준 ReplaceFileW(flags=0) → 대상 바이트 검증 → 백업 정리다. 읽기 전용 속성은 풀지 않으며 ReadOnly라는 typed 원인으로 반환한다. Windows가 실제 반환한 오류와 스스로 확인한 속성 거절을 구분하기 위해 가짜 Win32 코드를 만들지 않는다.

| 결과 | 원본 위치 | 반환과 정리 |
|---|---|---|
| 쓰기 전 검사·임시 생성·쓰기·flush 실패 | 대상 | 원인, 생성된 자기 임시만 정리 |
| 임시 쓰는 동안 바깥 변경 | 외부 변경 상태/외부가 옮긴 자리 | Conflict의 새 관찰, 자기 임시 정리 |
| ReplaceFileW 1175·1176 | 대상 | 원인, 자기 임시 정리 |
| ReplaceFileW 1177 | 백업 | 원인과 original_path=백업, 백업 유지, 자기 임시 정리 |
| 기타 ReplaceFileW 오류 | 대상 | 원인, 자기 임시 정리. 속성 병합 완료는 가정하지 않음 |
| 바꾸기 뒤 불일치·읽기 실패 | 백업 | 실패와 백업 경로, 백업 유지 |
| 바꾸기·검증 뒤 백업 삭제 실패 | 새 문서=대상, 원본=백업 | Saved + remaining_backup 경로·원인 |

위 OS 실패 갈래는 [ReplaceFileW 공식 문서](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)의 계약이다. 오류 1175·1176·1177의 독립 강제 재현이나 전원 차단 복구를 주장하지 않는다.

### 경로·스냅샷·한도

DiskSnapshot은 경로와 관찰값을 외부에서 바꿀 수 없는 토큰이다. 바이트와 종류로 비교하고 메타데이터의 같음으로 내용을 대신하지 않는다. 한 번의 저장 과정에서도 임시 쓰기 전과 실제 바꾸기 전에 각각 비교한다. Conflict의 관찰이 다음 조건부 저장의 기준이므로 사용자가 본 상태 뒤의 또 다른 변경을 거절할 수 있다.

목록은 UTF-16 ordinal 정렬의 첫 4096개를 bounded map으로 골라 같은 폴더의 결정성을 유지한다. 전체 열거 시간까지 제한하는 것은 아니다. 내용 한도 16 MiB는 지시서 결정 9 그대로다. 설정·환경 변수·타이머·스레드가 없으며 모든 함수는 호출 스레드에서 끝난다.

읽기는 READ|DELETE 접근과 모든 공유를 허용한다. DELETE는 다른 handle이 지우기 공유를 막은 경우 읽기에도 원인 32를 내기 위한 선택이며, DELETE 권한이 없는 ACL에서 읽기가 거절될 수 있다는 제약을 문서에 적었다. 일반 파일의 내용 읽기에 BACKUP_SEMANTICS를 주지 않는다. 조상 폴더를 고정하지 않는다.

시험이 잡은 경로 처리 문제도 수정했다. NUL과 모호한 경로는 절대 경로 변환 전에도 검사한다. `X:파일`은 드라이브별 현재 폴더에 의존하므로 거절한다. 시험 도우미는 PowerShell 5.1 provider가 처리할 수 있게 자체 fixture의 canonical 로컬 드라이브 경로에서 verbatim prefix만 제거해 argv로 넘긴다. 셸 문자열을 조립하지 않으며 CREATE_NO_WINDOW로 콘솔 창을 만들지 않는다.

### 지킨 성질과 남는 범위

BOM·줄바꿈·끝 줄바꿈·깨진 행의 원문을 그대로 쓰고, 숨김·시스템·생성 시각·대체 스트림을 실제 시험했다. ReplaceFileW의 ACL·압축·암호화·객체 ID 등 계승은 공식 계약을 근거로 하고 모든 속성 조합을 독립 시험하지 않았다. 새 파일 ID로 바뀌므로 저장 후 스냅샷을 새로 읽는다. 파일 symlink 최초 읽기와 저장 거절은 구현했으나 symlink 생성 권한에 기대는 시험은 하지 않았다.

이 접점은 조상 변경·대상의 마지막 검사 이후 변경·임시/백업 이름의 마지막 검사 이후 정확히 같은 이름의 변경을 원자적으로 막지 않는다. 특히 다른 프로그램이 그 틈에 만든 파일의 보존은 보장하지 않는다. 바꾸기 뒤 내용이 다르면 원본 백업을 남기는 보호는 그 틈에서도 적용한다. 외부가 이후 백업까지 직접 지우는 공격, 전원 차단·프로세스 강제 종료 후 자동 복구는 범위 밖이다. 남을 수 있는 임시·백업의 이름과 정리 오류를 문서에 밝혔다.

### 실행 맥락과 시험 정리

PowerShell 직접 실행, Mandatory Label High(S-1-16-12288). whoami /priv의 SeBackupPrivilege와 SeRestorePrivilege는 모두 Disabled였다. 권한·토큰을 바꾸지 않았고 Git Bash를 거치는 Enabled 맥락은 실행하지 않았다. 두 맥락의 동일성은 리뷰어의 추가 실행으로 확인해야 한다.

각 시험은 `target/t038-files-GUID`를 create_dir로 새로 만들어 기존 폴더를 재사용하지 않는다. Drop 정리는 현재 worktree의 canonical target 하위인지 확인하고 junction을 따라가지 않으며, 실패 중에도 수행한다. peer는 소유한 자식 process handle로 10초 이내 완료를 기다리고 정리한다. 최종 시험 후 잔여 폴더 수: 0. 실제 AI 에이전트·hilbench·장비 실행, 화면 읽기, 입력 합성은 없었다.

## gate 출력

검증은 PowerShell에서 지시된 gate와 ChangeBase로 실행했다. 초기에는 lock 생성 누락, Windows crate 경로/HRESULT 메서드, clippy 지적을 수정했고 시험에서는 NUL 오류 분류·도우미 경로·드라이브 상대 경로를 바로잡았다. 아래는 마지막 실패의 원문 부분과 최종 gate 마지막 요약부다. 변이 시험은 별도로 실행하지 않았다.

```text
---- windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics stdout ----

thread 'windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics' (66356) panicked at crates\hbs_project\src\windows\tests.rs:846:9:
assertion `left == right` failed: name: "x:y.csv"
  left: Missing
 right: InvalidPath
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics

test result: FAILED. 16 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.99s

error: test failed, to rerun pass `-p hbs_project --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9fb577c6620b46218d16dbcf8e2168d7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2 파일 쪽 첫 제안이다. public 표면은 `crates/hbs_project/src/lib.rs`, 소비자 fixture는 `src/fixtures.rs`, 설명은 `docs/interfaces/hbs_project.md`다. `open_file → detect_change/save_file → Conflict 관찰로 조건부 재호출` 순서와 오류·남은 백업 처리를 설명했다. 접점 1은 Document::parse/as_bytes만 쓰고 수정하지 않았다. 다른 모듈의 공개 접점도 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

수정 가능 경로 밖 변경 없음. 별도 환경의 권한 Enabled 시험, 파일 symlink 생성 시험, ACL·암호화·압축의 모든 조합, OS 1175·1176·1177 각각의 강제 재현은 수행하지 않았다. 허용된 junction·hard link·실제 잠금 시험과 공식 API 계약/한계 문서로 구분했다. gpui 서비스·revision·실행 연결·UI 검증은 원래 범위 밖이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

워크스페이스 members에 hbs_project 한 줄, 새 매니페스트에 hbs_doc과 Windows 대상 windows=0.62.2를 추가했다. 제품 feature는 Foundation, Storage_FileSystem, System_Com이고 시험 전용은 System_Threading이다. Cargo.lock의 기준 대비 차이는 hbs_project와 hbs_doc/windows 연결만이다. 새 외부 패키지는 없다. windows의 라이선스는 MIT OR Apache-2.0이며 gate가 의존 그래프 전체의 출처·라이선스를 검사한다.

외부 구현을 복사하지 않았다. API 서명·상수·공식 계약을 보고 직접 작성했다. 제품 API의 근거 링크와 unsafe 전제는 windows.rs 각 호출에 있다(CreateFileW/OpenOptions, FindFirst/Next/Close, GetFileInformationByHandle, CoCreateGuid, SetFileAttributesW, FlushFileBuffers, ReplaceFileW, HRESULT_FROM_WIN32). junction 시험의 DeviceIoControl 선언과 mount-point buffer는 공식 REPARSE_DATA_BUFFER 문서를 근거로 직접 작성했다. 시험 프로세스 대기는 공식 WaitForSingleObject 계약을 따른다. Zed 저장소의 소스를 열거나 옮기지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 파일 읽기는 접점 1의 UTF-8 제한을 그대로 사용하며 실제 hilbench의 인코딩·명령 동작을 새로 추정하지 않는다. r1 백업 이름 충돌 결과는 Windows 탐침 관찰로만 문서화했고 공식 사실이나 테스트 기대값으로 확대하지 않았다.

## 매니저에게 요청

새 의존성·범위 변경 요청이나 차단 질문은 없다. 승인·병합 때 접점 2의 파일 쪽 상태를 확정하고, dependencies.md의 windows 사용처 표에 이번 지시서가 승인한 hbs_project를 반영할 수 있다. 권한 Enabled 맥락의 패키지 시험은 지시서대로 리뷰어가 확인해야 한다.

## 사용자 지시

> [dev-a] T038 r2: D:\hbstudio-wt\coord\tasks\T038-project-files\fix-r2.md를 읽고 수행
