# T051 r1 보고
- Instruction-Rev: 10
- task: T051-project-files-followup | round: 1 | status: done
- branch: task/T051-project-files-followup | commit: 027f2a91aa2170b149fddd2b9ceee7581c2041e5 | gate: PASS

## 변경 요약

- 읽기·감지·저장 후 확인 읽기에서 DELETE 접근을 제거했다. 저장의 교체 접근 검사는 임시 작성 전과 바꾸기 전 각각 별도로 유지한다.
- 사용자가 선택한 루트 junction/폴더 symbolic link는 대상 폴더를 열거한다. 목록 안의 링크는 종류만 표시하고 따라가지 않는다.
- 정리의 ID 확인과 경로 삭제 사이 경쟁을 접점 문서의 보장 밖에 명시했다. 저장 순서와 기존 실패 갈래는 유지했다.
- 공유 잠금, 삭제 권한 거부 ACL, 선택된 루트 junction, 긴 일반·확장 경로를 시험했다. 패키지 시험은 17개에서 21개가 됐다.
- 변경 파일은 `crates/hbs_project/**`의 네 파일과 `docs/interfaces/hbs_project.md`뿐이다. 작업 트리는 커밋 후 깨끗하다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `sharing_controls_reads_but_deny_delete_still_prevents_save_without_side_files`: 공유 1(READ), 3(READ\|WRITE)에서 읽기 바이트 동일·감지 Unchanged. 저장은 코드 32와 메시지·작업·경로를 가진 실패. 원본 그대로, 임시·백업 없음 |
| 2 | 같은 시험의 공유 0: 읽기·감지·저장 모두 코드 32와 비어 있지 않은 원문 메시지를 단정 |
| 3 | `followup::readable_file_with_both_delete_rights_denied_can_open_but_cannot_save`: Everyone에 파일 DELETE와 부모 FILE_DELETE_CHILD를 함께 거부. 표준 읽기는 성공하고 별도 DELETE 열기는 실제 코드 5로 거부되어 fixture를 독립 확인. 제품 읽기·감지는 성공, 저장은 코드 5, 원본 그대로, 정리 오류·잔여 파일 없음. DACL 복원 후 파일 삭제 성공 |
| 4 | `post_replace_read_sharing_without_delete_sharing_is_saved`: AfterReplace에서 공유 1/3 handle을 연 채 Saved와 새 바이트·스냅샷·백업 없음 단정. `post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning`: 공유 0 확인 읽기 실패 시 코드 32·백업 위치·옛 원문 유지. 백업 정리의 공유 1 실패는 기존 Saved 경고 유지 |
| 5 | `followup::selected_junction_root_preserves_listing_contract_and_rejects_missing_target`: 루트 junction, 내부 junction 미탐색, CSV 확장자, UTF-16 순서, 작은 한도와 truncated, 숨김·시스템, 한글·공백·BMP 밖 문자·짝 없는 surrogate, 파일 루트 거절, 대상 없는 junction의 코드·메시지 오류. 기존 `listing_is_sorted_bounded_lossless_and_never_follows_junctions`도 통과 |
| 6 | `followup::long_normal_and_verbatim_paths_preserve_files_on_failure_or_save_exact_bytes`: 대상 250/280 UTF-16 단위 × 일반/확장 경로 네 경우. 목록·읽기·저장, 원본·이웃 파일, 임시·백업 없음 단정. 아래 관측표 참고 |
| 7 | 접점 문서 2·3·4·6·8절에 접근 구분, 루트 링크, 정리 경쟁의 조건·결과·이유, 긴 경로 관측을 기록. `docs/architecture/interfaces.md` 4.2와 새로 어긋나는 문장 없음 |
| 8 | `concurrent_peer_moves_work_during_each_operation_and_all_handles_close` 포함 기존 시험 통과. 원래 V9의 두 시험과, 결정 3과 직접 충돌하는 기존 루트 거절 단정의 처리 내역은 아래에 명시 |
| 9 | gate PASS. 매니페스트·Cargo.lock 차이 없음. 구조 9개 모듈, 외부 라이선스 50개, 허용 경로 5개 통과 |

## 설계 결정과 이유

### 접근과 공유의 전후

| 위치 | 전 | 후 | 공유 |
|---|---|---|---|
| 파일 읽기·감지·저장 전 내용 비교·바꾸기 후 확인 읽기 | GENERIC_READ\|DELETE | GENERIC_READ | READ\|WRITE\|DELETE, 그대로 |
| 저장 대상의 교체 접근 사전 검사 | 위 읽기가 DELETE 검사까지 겸함 | `writable`에서 GENERIC_READ\|DELETE를 별도 요청하고 즉시 닫음. 초기 검사와 직전 검사 두 곳 | READ\|WRITE\|DELETE, 그대로 |
| 실제 교체 대상 | ReplaceFileW의 GENERIC_READ·DELETE·SYNCHRONIZE | 동일 | READ\|WRITE\|DELETE |
| 임시 생성 | read·write·create_new | 동일 | READ\|WRITE\|DELETE |
| 정리 ID 확인 | 공통 읽기 함수의 GENERIC_READ\|DELETE | GENERIC_READ로 ID를 확인한 뒤 경로 삭제 | READ\|WRITE\|DELETE. 지우기 공유 금지는 실제 삭제에서 오류로 남음 |

- 근거: [CreateFileW의 dwDesiredAccess/dwShareMode](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew). 다른 handle의 공유와 접근이 호환되어야 한다. READ만 필요한 관찰이 DELETE 공유까지 요구하지 않게 했다.
- 근거: [ReplaceFileW의 lpReplacedFileName/lpReplacementFileName](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew). 실제 교체의 접근·공유와 백업을 사용하는 절차는 그대로다. 사전 검사는 예약이 아니므로 검사 뒤 접근 조건이 바뀌면 실제 ReplaceFileW가 실패할 수 있다.
- 일반 파일의 내용 열기에 BACKUP_SEMANTICS를 쓰지 않으며 제품의 토큰·ACL을 조절하지 않는다. 새 unsafe나 Windows 크레이트 기능은 추가하지 않았다.
- 루트 링크에만 [std::fs::metadata](https://doc.rust-lang.org/std/fs/fn.metadata.html)의 대상 조회를 적용했다. 내부 항목은 기존 검색 자료의 reparse tag로 분류한다. 폴더를 잠그는 handle을 유지하지 않는다.
- 정리 경쟁은 결정 4대로 문서화했다. 성공 후 백업 정리·실패 후 임시 정리에서 ID 확인 handle을 닫고 삭제하는 사이 정확히 같은 이름의 외부 파일이 들어오면 그 파일이 삭제될 수 있다. 임시 생성 직후 ID 조회 자체가 실패한 경로 삭제 갈래의 같은 한계도 적었다. 새로운 원자적 삭제 방식을 도입하지 않았다.

### 기대를 바꾼 기존 시험

1. `exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files`를 `sharing_controls_reads_but_deny_delete_still_prevents_save_without_side_files`로 바꿨다. 공유 3의 읽기 실패 기대를 읽기 성공으로 바꾸고 공유 1도 추가했다. 공유 0 및 저장 실패·원본·정리 기대는 유지했다(T051 결정 1, V9).
2. `post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning`의 확인 읽기 실패 fixture를 공유 1에서 공유 0으로 바꿨다. 읽을 수 없는 경우의 실패·백업 보존 기대와 백업 정리 실패 fixture는 유지했다. 공유 1/3에서 저장 성공은 새 시험으로 검증한다(T051 결정 2, V9).
3. 지시서에는 위 둘 외 기존 기대를 바꾸지 말라는 문장이 있지만, 기존 목록 시험의 `list_directory(linked).is_err()`는 결정 3 및 수용 기준 5의 루트 링크 허용과 직접 충돌한다. 이 단정만 선택한 링크의 목록 성공으로 고쳤다. 내부 링크 미탐색·정렬·한도·이름·속성의 기존 기대는 그대로다. 이번 목표를 만족하기 위한 최소 변경이며 이 불일치를 숨기지 않고 보고한다.

### 긴 경로 관측

NUL과 확장 경로 접두사를 제외한 UTF-16 길이다. 대상 이름은 8단위, 부모는 241/271단위, 임시·백업은 300/330단위다. 한 성분은 255단위 미만이다. 두 권한 맥락 모두 다음과 같았다.

| 대상 | 경로 | 목록 | 읽기 | 저장 |
|---|---|---|---|---|
| 250 | 일반 | 성공 | 성공·원문 동일 | `set temporary attributes`, 코드 3. 원본·이웃 그대로, 임시·백업 없음 |
| 280 | 일반 | `enumerate`, 코드 3 | 성공·원문 동일 | `set temporary attributes`, 코드 3. 원본·이웃 그대로, 임시·백업 없음 |
| 250 | 명시적 확장 경로 | 성공 | 성공·원문 동일 | 성공·요청 바이트 동일, 임시·백업 없음 |
| 280 | 명시적 확장 경로 | 성공 | 성공·원문 동일 | 성공·요청 바이트 동일, 임시·백업 없음 |

코드 3의 원문 메시지는 `지정된 경로를 찾을 수 없습니다.`였다. 이 PC의 관측을 모든 Windows의 규칙으로 일반화하지 않았다. 시험은 목록·저장의 성공 또는 원인이 있는 실패를 허용하고 각 경우의 바이트와 정리를 검증한다. 읽기는 네 경우의 성공을 고정했다. 경로를 다른 형식으로 바꿔 재시도하는 제품 동작은 추가하지 않았다.

### 실행 맥락과 정리

- 기본 세션: High(`S-1-16-12288`), SeBackupPrivilege Disabled, SeRestorePrivilege Disabled. PowerShell 도구 직접 실행, Rust 1.98.1 MSVC. 패키지 시험 21개와 전체 gate 통과.
- 별도 실행: PowerShell 시험 실행기의 현재 토큰에서 두 권한을 Enabled로 설정한 뒤 같은 패키지 시험을 직접 실행했다. `whoami`로 High/Enabled를 확인했고 21개 모두 통과했다. 종료 전 저장해 둔 이전 상태를 복원했으며 두 권한 Disabled를 확인했다. cargo는 gate 종료 뒤 하나만 실행했다.
- 별도 실행기는 `target/t051-enabled-context.ps1`, 기록은 `target/t051-enabled-context.log`에 있다. 제품/자동 시험에 토큰 변경 코드를 넣지 않았다. Win32 계약에 따라 현재 토큰만 열고 이전 상태를 저장·복원했다: [OpenProcessToken](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-openprocesstoken), [LookupPrivilegeValueW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-lookupprivilegevaluew), [AdjustTokenPrivileges](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-adjusttokenprivileges).
- ACL 시험은 자기 GUID 폴더 안 파일·부모의 DACL만 바꾼다. 원래 DACL을 저장하고 guard에서 복원한 뒤 실제 삭제를 확인한다. 자식 PowerShell은 창 없이 argv로 실행하며 10초 사건 대기 상한과 자기 자식 정리를 사용한다. sleep 없음.
- 시작 전과 두 맥락 시험 종료 뒤 `target/t038-files-*` 폴더는 각각 0개다. 링크 대상도 자기 fixture 안이며 정리는 링크를 따라가지 않는다. 로컬 로그·별도 실행기만 `target`에 남았다.

## gate 출력

실행 명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T051-project-files-followup\brief.md
```

전체 기록은 자기 worktree의 `target/t051-gate.log`다. 실패 부분은 없음. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-5a4e8e7495444db090d7815be85207a7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 2 파일 IO의 동작만 바꿨다. 공개 타입·함수 시그니처의 전후 차이는 없음.
- 읽기와 감지는 지우기 공유 없는 읽기 가능 파일을 허용한다. 저장의 확인 읽기도 같은 규칙이다. 목록은 사용자가 선택한 루트 폴더 링크를 허용한다.
- 기존 소비자 fixture `crates/hbs_project/src/fixtures.rs`는 그대로다. 새 수용 시험은 `src/windows/tests/followup.rs`, 접점 설명은 `docs/interfaces/hbs_project.md`다.
- `docs/architecture/interfaces.md` 4.2의 명시 저장·실패 원인 계약과 어긋나는 새 문장 없음. 서비스·UI·revision 연결은 건드리지 않았다.

## 지시서와 다른 점, 남은 것

- 기존 기대 변경을 두 시험으로 제한한 문장과 루트 링크 허용 목표의 충돌은 위에 명시했다. 결정 3에 필요한 기존 루트 거절 단정 하나를 추가로 변경했다.
- 폴더 symbolic link 생성 시험은 하지 않았고, 지시서가 허용한 junction으로 루트·내부 링크를 시험했다. 파일 symlink 생성은 범위 밖이라 하지 않았다.
- 정리 경쟁은 결정 4대로 보장 밖이며 구현으로 제거하지 않았다. 긴 일반 경로 지원을 확대하지 않았고 오류·보존을 확인했다.
- 기존 ReplaceFileW 1175·1176·1177의 강제 재현 및 전원 차단 시험은 하지 않았다. 기존 공식 계약 설명을 유지했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·Cargo.lock·Windows feature 변경 없음. 외부 코드를 가져오지 않았다. API 의미는 코드와 문서에 연결한 Rust/Microsoft 공식 문서를 사용했다.

## "연동 미검증"으로 둔 가정

없음. hilbench·장비·실제 AI 에이전트 실행 없음.

## 매니저에게 요청

새 접점·의존성 요청 없음. 지시서의 기존 시험 변경 제한을 정리할 때, 결정 3과 충돌하는 기존 루트 링크 거절 단정도 변경 대상으로 명시하면 좋겠다. 실제 변경과 근거는 위에 기록했다.

## 사용자 지시

> [dev-a] T051 r1: D:\hbstudio-wt\coord\tasks\T051-project-files-followup\brief.md를 읽고 수행
