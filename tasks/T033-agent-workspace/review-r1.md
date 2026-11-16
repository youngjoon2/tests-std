# T033 r1 리뷰
- task: T033-agent-workspace | round: 1 | reviewed_commit: 5b12c0109eeaf91500b374ad4f01e5c81e6425f8
- main_at_review: c6626237fe69034ef0be94d1be99ceb3410e123a | merge_tree: 1a2ee0700bcfbf2ca805dd7c82f3c53f75f488ae
- gate_on_merge: FAIL(시험 1개) | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- 시험 병합은 매니저가 정한 main c662623에서 했다. `switch --detach c662623`, `merge --no-ff --no-edit 5b12c01`. 충돌은 없다.
- 기준 13a1b6b 뒤로 main에서 바뀐 경로와 T033의 경로는 겹치지 않는다(경로 목록 비교).
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase c662623…`로 돌렸다. **FAIL, `GATE_EXIT=1`**(06:16:48~06:17:00). 출력은 맨 아래에 있다.
  - 실패: `workspace_contract::unreadable_result_retains_io_error_kind_code_and_message`, "expected unreadable, got Unchanged"(F1).
  - 같은 시험을 세 번 더 돌렸고 세 번 모두 같았다. 간헐 실패가 아니다.
- `cargo test -p hbs_agent --no-fail-fast`: 실패는 그 하나다. 단위 1개, 계약 13/14, 안전 11/11이 통과했다.
- 이 세션의 실행 맥락(F1의 원인과 관계됨)
  - 관리자이고 무결성 수준은 High다(`WindowsPrincipal.IsInRole(Administrator)` = True, `whoami /groups`).
  - `whoami /priv`에서 SeBackupPrivilege와 SeRestorePrivilege는 Disabled다.
  - 개발자의 실행 맥락은 알지 못한다. 보고서의 gate는 통과다.
- 남은 프로세스: 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.
- 남은 폴더
  - F1이 실패할 때마다 `target\t033-tests\contract-*`가 하나씩 남았다. panic으로 `sandbox.finish()`에 닿지 않기 때문이다.
  - 변이 실행이 남긴 `target\t033-safety\*`(junction 포함. 대상은 모두 같은 폴더 안), `target\t033-pin-*`도 있었다.
  - 모두 reparse point를 먼저 링크로만 지운 뒤 지웠다. 끝에 target 아래 남은 항목은 빈 `t033-safety` 폴더뿐이다.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 지시서의 수용 기준과 제약, `interfaces.md` 4.9, I1·I3, AI-4다.
- 준비: 원문 바이트 그대로 쓴다. 쓰기 전에 다음을 거절한다.
  - 상대 경로, 없거나 비어 있지 않은 루트
  - `..`, 절대 경로, 드라이브, 구분자, 예약 이름, 대소문자만 다른 이름
- 거두기: 여섯 상태로 나뉜다. 링크는 따라가지 않는다. 두 번 거둬도 같다.
- 반영: revision이 다르면 낡음이다. `BaseMismatch`는 그대로 올라온다. undo 한 번으로 되돌아간다.
- 정리: 표시가 있는 폴더만 지운다. 링크 너머는 지우지 않는다. 실패는 원인과 남은 것으로 보인다.
- **작업공간 밖에는 어떤 영향도 주지 않는다**(제약 "사용자 파일에 쓰지 않는다", 수용 기준 10. `AGENTS.md` 5절: 이 PC는 사용자의 다른 프로그램과 여러 세션이 함께 쓴다).

### 소스 읽기(제품 코드 전부와 시험의 뼈대)

- **`filesystem.rs`**
  - `open_entry`: `OPEN_REPARSE_POINT | BACKUP_SEMANTICS`(0x0020_0000 | 0x0200_0000), 공유 READ(1). 디렉터리는 `FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES`(0x81)이고, 정리 루트에는 `DELETE`(0x1_0000)를 더한다. 열린 handle의 metadata로 링크·종류를 다시 본다. 상수 값은 Win32의 값과 맞다.
  - `DirectoryGuard::acquire`: 루트의 모든 조상을 드라이브 루트부터 열어 둔다. `Disk`·`VerbatimDisk` 접두사만 받는다.
  - `same_name`: 손으로 쓴 `CompareStringOrdinal` 선언(kernel32, `extern "system"`, 인자 다섯, 반환 1/2/3, 0은 실패)이다. Win32 서명과 맞다. 두 버퍼는 NUL로 끝나고, 길이 -1을 쓴다. 이름에 NUL이 없다는 전제는 맞다. 첨부 이름은 제어 문자를 거절하고, 파일시스템 이름에는 NUL이 없다. 제품 코드의 unsafe는 이 한 곳뿐이다.
  - `valid_name`: 제어 문자와 `<>:"/\|?*~`, 끝의 점·공백, 255 UTF-16 단위 초과, 예약 이름(CON, PRN, AUX, NUL, CONIN$, CONOUT$, COM/LPT 1~9와 ¹²³)을 거절한다.
  - `prepare`: 이름 검사 → guard → 비었는지 → 표시 → 첨부 순서다. `create_new`, `sync_all`을 쓴다.
  - `owned`: 표시의 길이와 내용(판 문자열 + canonical 루트 경로 UTF-16LE)을 비교한다.
  - `read_result`: metadata 검사 → nofollow 열기 → 크기 → `take(MAX+1)`.
  - `inventory`: 이름 순서로 고른다. 폴더마다 handle을 잡고 내려간다. 항목과 오류의 합에 한도가 있다.
  - `delete_contents`: 링크는 `remove_dir`/`remove_file`로 링크만 지운다. 폴더는 std `remove_dir_all`이다(Windows에서 링크를 따라가지 않는다). 표시는 마지막에 지운다.
- **`workspace.rs`**
  - `Proposal::apply`: 낡음 검사 뒤 `apply_diff`를 한 번 부른다.
  - `collect`: guard를 잡은 채 문서마다 상태를 정한다. `NotFound`만 없어짐이다.
  - 한도 넷은 코드 상수이고 ST-3 근거 주석이 있다. `MAX_EXTRA_DEPTH`는 `MAX_EXTRA_ENTRIES`와 한 주석을 나눈다.
- **guard의 수명**: 함수 안에서만 잡는다. `prepare`, `collect`, `cleanup`이 끝나면 놓는다. `Workspace` 값은 guard를 들고 있지 않다.

### 탐침(review worktree의 임시 단위 시험. `filesystem.rs` 끝에 붙였다가 지움)

| # | 입력 | 결과 |
|---|---|---|
| P1 | `target\…\a\b\ws`에 `DirectoryGuard`를 잡은 채, 같은 프로세스의 다른 handle로 파일 조작 | rename: `other\f1 → a\f1`, `other\f2 → b\f2`, `a\x → a\y`, `other\f4 → base\f4`가 모두 **OS 오류 32(ERROR_SHARING_VIOLATION)**. 조상 밖 폴더 안의 rename, 조상 안의 파일 만들기·지우기·폴더 만들기는 성공. guard를 놓으면 같은 rename이 성공 |
| P2 | 같은 guard를 잡은 채 **다른 프로세스**(PowerShell `Move-Item`)가 `other\f.tmp → a\f.txt` | 실패("다른 프로세스에서 사용 중"). guard를 놓으면 성공 |
| P3 | 같은 프로세스에서 `share_mode(0)`로 파일을 연 채, 다른 열기 옵션으로 다시 열기 | std 기본 읽기: 32. `share_mode(1)`만: 32. `REPARSE`만: 32. **`BACKUP_SEMANTICS`가 있으면(모듈의 `open_entry`와 같은 옵션 포함) 열리고 3바이트가 읽힘.** 모듈의 `read_result`도 `Ok(3)` |

### 변이(한 번에 하나. `cargo test -p hbs_agent --no-fail-fast`. 기준선에서 실패하는 F1의 시험은 판정에서 뺌)

| 변이 | 결과 |
|---|---|
| A1 `is_link`가 늘 거짓 | 걸림(junction 시험 셋) |
| A2 표시 내용 비교를 끔(길이 비교는 남김) | **살아남음**(F3) |
| A3 metadata 크기 검사를 끔 | 살아남음. 뒤의 `take(MAX+1)`과 길이 검사가 같은 일을 하는 등가 변이 |
| A4 `NotFound`를 없어짐으로 보지 않음 | 걸림 |
| A5 낡음 검사를 끔 | 걸림(2개) |
| A6 대문자 집합의 중복 검사를 끔 | 살아남음. `CompareStringOrdinal` 비교가 같은 일을 하는 등가 변이(시험한 입력에서) |
| A7 빈 루트 검사를 끔 | 걸림 |
| A8 guard의 공유를 READ|WRITE|DELETE로 | 걸림(단위 시험) |

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | 미저장 편집 바이트, BOM·CRLF/LF 혼합·끝 줄바꿈 없음, 한글·공백·BMP 밖 이름과 경로(계약 시험) |
| 2 | 충족 | 루트와 이름의 거절, 대소문자 중복, 같은 문서 ID 거절. A7에서 실패한다 |
| 3 | **미충족(F1)** | 여섯 상태와 폴더·링크 자리의 처리가 문서와 시험에 있다. 하지만 "읽지 못함"의 시험이 이 실행 맥락에서 실패한다. 락이 걸린 결과가 "변경 없음"으로 나온다 |
| 4 | 충족 | 상대 경로, 종류, 크기, 링크는 따라가지 않음, 한도와 잘림, 깊이 |
| 5 | 충족 | 두 번 거둬 같음(계약 시험) |
| 6 | 충족 | 전체 CRLF, BOM 제거, 끝 줄바꿈 제거가 변경으로 보이고 `ChangePart`로 드러난다 |
| 7, 8 | 충족 | 하나·전체·빈 선택, undo 한 번, 낡음 셋, `BaseMismatch`. 거둔 뒤 작업공간을 지워도 반영된다. A5에서 실패한다 |
| 9 | 충족(F3) | 표시 없음·변조·복사·링크 거절, 다른 값으로 정리, 실제 잠금에서 원인과 남은 것. 다만 표시의 내용 비교는 시험이 고정하지 않는다(A2) |
| 10 | 충족(F2는 별개) | 형제 폴더 sentinel 바이트 보존, junction 너머 보존, hardlink는 이름만 지움. **쓰기는 밖에 하지 않지만 밖의 rename을 막는다(F2)** |
| 11 | 충족 | 고정 seed의 작은 임의 입력 |
| 12 | 충족 | 제품 소스에 환경 변수·설정 읽기와 자리 고르기가 없다(검색). 시험의 `env!("CARGO_MANIFEST_DIR")`는 컴파일 시 상수다 |
| 13 | 대체로 충족(F2) | 1~9절에 표면·상태·한도·4.9 대조·가정하면 안 되는 것이 있다. F2의 영향은 적혀 있지 않다 |
| 14 | 충족 | 일반 의존 `hbs_doc` 한 줄과 lock 한 줄. 외부 패키지 없음 |

## 매니저가 물은 것

1. **손으로 쓴 Win32 선언과 unsafe.**
   - 제품의 FFI는 `CompareStringOrdinal` 하나다. 서명, 반환 값, NUL 종료와 길이 -1, SAFETY 주석의 전제가 모두 맞다.
   - 지시서가 외부 패키지를 막았으므로 windows 크레이트 대신 직접 선언한 것은 받아들일 만하다. kernel32는 std가 이미 연결한다.
   - 워크스페이스 lint와 gate의 clippy는 통과했다.
   - 시험의 `DeviceIoControl`(junction 만들기)도 같은 방식이다.
   - 상수 값(열기 플래그, 접근 권한, 속성 비트)은 Win32 값과 맞다.
   - 다만 `BACKUP_SEMANTICS`를 파일 열기에도 쓰는 것이 F1의 원인이다.
2. **작업공간 밖에 쓰거나 지우는 길.** 찾지 못했다.
   - 링크는 handle에서 다시 확인하고 따라가지 않는다. 정리는 링크를 링크로만 지운다. 폴더는 std `remove_dir_all`로 지운다.
   - 조상은 handle로 고정한다. 표시의 복사·변조는 거절한다. hardlink는 이름만 지운다.
   - 시험의 폴더는 `target\t033-tests`, `target\t033-safety`, `target\t033-pin-*`뿐이다. junction의 대상도 그 안이다. 변이 실행이 남긴 junction의 대상을 직접 확인했다.
   - 대신 **밖의 rename을 막는다(F2).**
   - 관리자로 실행된 에이전트가 `BACKUP_SEMANTICS`로 조상을 바꿔치기할 수 있는지는 확인하지 않았다(확인하지 못한 것).
3. **원문 보존과 낡음, undo.** 충족이다(수용 기준 6·7).
4. **한도 넷.** 코드 상수이고, ST-3 근거 주석이 있다(`workspace.rs` 9~17행). 접점 문서 5절에도 있다.
5. **"남은 것"의 제한.** 접점 문서에 드러나 있다.
   - 표시 쓰기 실패: 3절 61행
   - 마지막 빈 루트 삭제 실패: 7절 117행
   - hardlink: 8절 126행
   - 모두 원인과 남은 것을 돌려주고 다시 시도하지 않으므로 받아들일 만하다고 본다.

## 결함

F1 [주요] `crates/hbs_agent/src/filesystem.rs` `open_entry`(파일 열기에도 `BACKUP_SEMANTICS` 0x0200_0000), 그리고 `crates/hbs_agent/tests/workspace_contract.rs`의 `unreadable_result_retains_io_error_kind_code_and_message`.
- 어긴 요구: 수용 기준 3("읽지 못함: IO 오류. 원인이 원문으로 있다"). 시험 병합 트리의 gate 통과(`reviewer.md` 6절의 PASS 조건).
- 실패 방식
  - 관리자 권한(High 무결성) 프로세스에서 gate를 돌리면 이 시험이 실패한다. 다른 handle이 `share_mode(0)`으로 연 결과 파일을 `collect`가 `Unchanged`로 읽는다. 기대는 `Unreadable`이다. 세 번 다시 돌려도 같다.
  - 원인(탐침 P3): 같은 맥락에서 `FILE_FLAG_BACKUP_SEMANTICS`가 든 열기는 배타 공유 락을 무시하고 읽는다. 그 플래그가 없는 열기는 32로 실패한다.
  - 그래서 제품의 동작도 실행 권한에 따라 갈린다. 에이전트가 아직 쓰는 중이라 결과 파일을 배타로 잡고 있어도, 관리자로 실행된 hbstudio는 그것을 읽어 변경 없음이나 변경 제안을 낸다. 보통 권한이면 "읽지 못함"이다.
  - 접점 문서 7절의 "쓰기·삭제 공유를 허용하지 않아 경로 치환을 막는다"는 이 모듈이 다른 handle을 막는 쪽만 말한다. 다른 handle의 락이 이 모듈에 어떻게 작용하는지는 적혀 있지 않다.
  - 재현: 관리자 PowerShell에서 gate를 돌리거나, `cargo test -p hbs_agent --test workspace_contract unreadable_result`를 실행한다.
- 덧붙임: 이 시험이 실패하면 시험 폴더가 `target\t033-tests` 아래에 남는다(panic으로 정리에 닿지 않음).

F2 [주요] `crates/hbs_agent/src/filesystem.rs` `DirectoryGuard::acquire`(드라이브 루트부터 작업공간까지의 모든 조상을 공유 READ로 엶). `prepare`, `collect`, `cleanup`이 그동안 이 guard를 잡는다.
- 어긴 요구
  - 작업공간 밖에 영향을 주지 않는다는 지시서의 제약("이 모듈이 쓰는 곳은 호출자가 준 작업공간 폴더 안뿐이다")의 취지
  - `AGENTS.md` 5절(이 PC는 사용자의 다른 프로그램과 여러 세션이 함께 쓴다)
  - 접점 문서가 동작을 다 말한다는 수용 기준 13
- 실패 방식
  - guard를 잡은 동안 **어느 프로세스든** 그 조상 폴더 안으로 파일을 옮기거나 그 안에서 이름을 바꾸면 ERROR_SHARING_VIOLATION(32)으로 실패한다(탐침 P1, 다른 프로세스는 P2).
  - 결정 2의 자리(사용자별 앱 데이터 폴더 아래)라면 조상은 `C:\`, `C:\Users`, 사용자 홈, `AppData`, `Local`, 앱 폴더다. 예:
    - 홈 폴더에서 임시 파일을 쓰고 rename으로 저장하는 프로그램은 그동안 저장이 실패한다(설정 파일의 원자적 저장이 흔히 이 방식이다).
    - 결정 2가 같은 앱 데이터 폴더에 둘 설정·UI 상태 파일을 rename으로 저장하면 hbstudio 자신의 저장도 실패한다.
  - 그 시간
    - `prepare`·`collect`는 첨부 수와 한도로 짧다.
    - `cleanup`은 에이전트가 만든 트리 전체를 `remove_dir_all`로 지우는 동안이다. 트리의 크기에 한도가 없으므로 그만큼 길어진다.
  - 접점 문서 7절은 조상 handle을 잡는 것만 적고, 다른 프로그램의 rename이 막힌다는 것은 적지 않는다. 8절에도 없다.
- 단위 시험 `directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes`는 조상 자체의 rename이 막히는 것만 확인한다. 조상 안으로의 rename이 막히는 것은 의도된 동작인지 문서와 시험 어디에도 없다.

F3 [경미] `crates/hbs_agent/tests/workspace_safety.rs` `marker_copy_to_different_folder_is_not_ownership`와 `owned`의 내용 비교.
- 어긴 요구: 시험 규칙(동작이 깨지면 실패해야 한다). 수용 기준 9와 관련된다.
- 실패 방식
  - 표시 내용의 비교(`actual != expected`)를 끈 변이 A2에서 hbs_agent의 시험이 모두 통과한다(기준선의 F1 실패 제외).
  - 복사 시험은 표시를 `outside`(7자)로 옮기고, 원래 루트는 `workspace`(9자)다. 그래서 앞의 길이 비교만으로 거절된다.
  - 같은 길이의 다른 폴더로 복사한 표시를 내용으로 거절하는 것은 시험이 고정하지 않는다. 지금의 코드는 그것을 거절한다(코드 읽기).

## 관찰(결함 아님)

- 제품 코드는 `Workspace` 값에 guard를 들고 있지 않다. guard는 함수 안에서만 잡는다. 그래서 F2는 그 세 함수가 도는 동안의 일이다.
- 표시가 비밀이 아니고 hardlink를 가르지 못한다는 점, 에이전트의 쓰기가 끝난 뒤 거두라는 호출 순서는 문서 8절에 있다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **보통 권한(Medium 무결성)에서의 실행**: 이 세션은 관리자 권한이다. 보통 권한으로 시험을 돌려 F1이 사라지는지는 확인하지 않았다. 새 창을 여는 방법(`runas`)만 있어서다. 개발자의 gate는 통과로 보고됐다.
- **관리자로 실행된 에이전트가 `BACKUP_SEMANTICS`로 guard를 넘을 수 있는지**: guard의 공유 제한이 그런 열기에도 작용하는지는 시험하지 않았다. P3은 반대 방향(이 모듈이 남의 락을 넘는 것)만 봤다.
- **실제 에이전트**: 띄우지 않았다. 시험과 탐침은 파일을 직접 바꿨다.
- **긴 정리의 실제 시간**: 큰 트리를 만들어 재지 않았다(메모리·디스크 부담).

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md -ChangeBase c6626237fe69034ef0be94d1be99ceb3410e123a`이고, 시간은 06:16:48~06:17:00이다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md; change-base=c6626237fe69034ef0be94d1be99ceb3410e123a
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test unreadable_result_retains_io_error_kind_code_and_message ... FAILED
thread 'unreadable_result_retains_io_error_kind_code_and_message' (59508) panicked at crates\hbs_agent\tests\workspace_contract.rs:384:18:
expected unreadable, got Unchanged
test result: FAILED. 13 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
[gate] FAIL [tests]: cargo failed (exit 101)
GATE_EXIT=1
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다. 실패한 시험의 이름과 panic 줄은 남겼다.)
