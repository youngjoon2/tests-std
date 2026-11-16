# T033 r3 리뷰
- task: T033-agent-workspace | round: 3 | reviewed_commit: e1f2806b8ce3ace2386f4a3b2f3e54720cd972de
- main_at_review: 383aeb410d6bea633a0fe718c17e7aa5ac36fd98 | merge_tree: 1a9bbd7323eb709bc1e2b82edd32740e16607661
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

대상은 r1 뒤의 두 커밋(r2 9f402f2, r3 e1f2806)을 포함한 브랜치 전체다. 기준은 fix-r2.md, fix-r3.md, report-r2.md, report-r3.md다. 매니저가 정한 대로 main 383aeb4(T032 병합 전) 위에서 판정했다. 리뷰 도중 main은 c3c551b(T032)와 ee78cee(문서)로 움직였다.

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- **인수 점검**
  - r2 9f402f2가 e1f2806의 조상이다.
  - r2 → r3 차이는 6개 파일, +1125 −38이다(`filesystem.rs`, 새 `filesystem/{attack_tests,tests,windows}.rs`, `workspace.rs`, 설명 문서).
  - 매니페스트와 lock은 r1의 것 그대로다(`hbs_doc` 한 줄씩).
- **시험 병합**: `switch --detach 383aeb4`, `merge --no-ff --no-edit e1f2806`. 충돌은 없다.
- **gate**: main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 383aeb4…`로 돌렸다. PASS, `GATE_EXIT=0`이다(07:32:50~07:35:15). 출력은 맨 아래에 있다.
  - 바뀐 경로는 11개이고 모두 허용 범위다. 시험은 375개가 통과했다.
  - hbs_agent는 단위 9개, `workspace_contract` 14개, `workspace_safety` 13개다.
- **실행 맥락**(`reviewer.md` 3절)
  - 판정의 gate는 PowerShell 도구에서 직접 돌렸다. SeBackupPrivilege와 SeRestorePrivilege는 Disabled다(같은 호출 안의 `whoami /priv`).
  - 둘째 맥락: Git Bash에서 띄운 `powershell.exe`이고, 두 권한이 **Enabled**다(`C:\Windows\System32\whoami.exe /priv /fo csv`). 여기서 `cargo test -p hbs_agent --no-fail-fast`를 돌렸고 결과는 9/14/13, 모두 통과다. 첫째 맥락과 같다.
  - 아래 탐침 T3도 두 맥락에서 같은 결과였다.
- **남은 것**
  - gate 뒤 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.
  - 정상 실행 뒤에는 빈 `target\t033-tests`, `target\t033-safety` 두 폴더가 남는다(관찰 4).
  - 변이 실행에서 실패한 시험은 junction을 포함한 시험 트리를 남겼다(`t033-r3-*`, `t033-safety\*`). 모두 이 worktree의 `target\` 아래이고, 링크의 대상도 같은 시험 트리 안이었다. reparse point를 먼저 링크로만 지운 뒤 나머지를 지웠다. 끝에 `target\` 아래 `t033*`는 없다.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 지시서의 제약과 수용 기준, fix-r2 결정 1~3, fix-r3 결정 1~3, WU-10이다.
- **밖을 막지 않는다**: 준비·거두기·정리 동안 조상 폴더 안의 다른 항목을 다른 프로세스가 만들고, 지우고, 이름 바꾸고, 옮겨 넣을 수 있다. 루트와 조상 자체가 막히는 것은 받아들인다.
- **바뀐 경로 너머에 쓰거나 지우지 않는다**: 조상이나 루트가 작업 전·고정을 얻는 도중·작업 도중에 링크나 다른 폴더로 바뀌어도 그 너머에 쓰지 않고, 지우지 않고, 그 너머에서 읽은 것을 결과로 내지 않는다.
- **원래 제약**(지시서 "경로 안전", 수용 기준 4)
  - 결과를 거둘 때 링크를 따라 작업공간 밖을 읽지 않는다.
  - 새 항목의 링크는 따라가지 않고 링크라고만 적는다.
  - 에이전트가 작업공간 안에 만든 것을 신뢰하지 않는다.
- **WU-10**: 잠긴 파일은 어느 권한 맥락에서도 원인이 보이는 오류다. 일반 파일을 백업 의도로 열지 않는다.
- **Windows API**: 공식 문서의 서명·배치·계약만 쓴다. unsafe마다 전제가 있다(fix-r3 결정 1).

### 소스 읽기(r2 → r3 차이 전부와 병합 상태의 `filesystem.rs` 전체)

- **`windows.rs`(새 파일, 직접 선언)**
  - 상수 열넷은 공식 값과 같다: `FILE_LIST_DIRECTORY` 1, `FILE_WRITE_DATA` 2, `FILE_READ_ATTRIBUTES` 0x80, `DELETE` 0x1_0000, `SYNCHRONIZE` 0x10_0000, 공유 1·2, `FILE_CREATE` 2, `FILE_SYNCHRONOUS_IO_NONALERT` 0x20, `FILE_NON_DIRECTORY_FILE` 0x40, `FILE_DELETE_ON_CLOSE` 0x1000, `FILE_OPEN_REPARSE_POINT` 0x20_0000, `FILE_ATTRIBUTE_NORMAL` 0x80, `OBJ_CASE_INSENSITIVE` 0x40.
  - 구조체 넷(`UNICODE_STRING`, `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`, `FILE_ID_INFO`)은 공개 C 배치와 같다. `FILE_ID_INFO`는 `u64` + `[u8; 16]`, 24바이트이고 정렬은 8이다.
  - 함수 넷의 서명은 공식 문서와 인자 순서·형까지 같다: `NtOpenFile`, `NtCreateFile`(인자 열하나), `RtlNtStatusToDosError`, `GetFileInformationByHandleEx`. `FileIdInfo` 클래스는 18(0x12)이다.
  - 제품 소스의 unsafe 9곳과 extern 6곳은 매니저의 인수 점검과 같다. unsafe마다 전제 주석이 있다.
- **handle의 소유**
  - 반환된 handle만 `File::from_raw_handle`로 한 번 감싼다. 부모 handle은 빌리기만 한다.
  - NULL과 `INVALID_HANDLE_VALUE`를 거절한다.
  - 이름 버퍼와 `UNICODE_STRING`은 동기 호출이 끝날 때까지 살아 있다(`SYNCHRONIZE` + `FILE_SYNCHRONOUS_IO_NONALERT`).
- **이름 검사(`relative_name`)**
  - 빈 이름, `.`, `..`, NUL, `/`, `:`, `\`를 거절한다.
  - 길이는 32768 단위에서 자른 뒤 `u16` 바이트 수를 확인한다. 아주 긴 이름도 할당이 커지지 않는다.
- **`DirectoryGuard::acquire`**
  - 드라이브 루트만 std로 연다: 0x81, 공유 READ|WRITE, `BACKUP_SEMANTICS|OPEN_REPARSE_POINT`.
  - 그 아래는 부모 handle 기준으로 한 이름씩 `NtOpenFile`로 연다. 조상은 READ|WRITE를 공유하고 DELETE는 공유하지 않는다. 루트는 READ만 공유한다.
  - 자식을 열기 전과 후에 부모의 종류를 다시 본다. 연 자식은 metadata로 링크·비디렉터리를 거절한다.
- **`prepare`**: 표시는 루트 handle 기준 `NtCreateFile(FILE_CREATE)`로 만든다. 만든 뒤 루트 종류를 다시 보고, 표시 handle을 DELETE 공유 없이 끝까지 쥔다.
- **`owned`**
  - 표시를 루트 handle 기준으로 연다(공유 READ, 백업 의도 없음).
  - 내용 판 2는 고정 문자열 + `FileIdInfo` 24바이트 + canonical 경로(UTF-16LE)다. 길이와 내용을 정확히 비교한다.
- **`cleanup`**
  1. 소유를 확인한다.
  2. 표시를 쥔 채 루트 고정을 놓고, 부모 handle 아래에서 루트를 `DELETE_ON_CLOSE`로 다시 연다.
  3. 내용을 지운다(`remove_dir_all` 등. r1 그대로).
  4. 표시를 닫고 delete-on-close로 다시 열어 지운다.
  5. 루트 종류를 마지막으로 확인하고 루트 handle을 닫는다.
  6. 그 경로가 아직 있으면 `CleanupIncomplete`를 낸다. 그 경로를 다시 열거하거나 지우지 않는다.
- **바뀌지 않은 곳**: `inventory_dir`(새 항목 목록)는 r1 그대로다. 하위 폴더를 `symlink_metadata`로 보고, `open_read(path, true)`(OPEN_REPARSE_POINT + 링크 재확인)로 쥔 뒤, 같은 **절대 경로**로 `fs::read_dir`를 부른다(F1).

### 공식 문서 대조(물은 1의 "문서에 없는 동작")

| 기대는 동작 | 문서 |
|---|---|
| `RootDirectory` 기준 상대 열기 | NtCreateFile의 `ObjectAttributes`: "If this value is non-NULL, the ObjectName member specifies a file name relative to this directory" |
| `Attributes`에 `OBJ_CASE_INSENSITIVE` | 같은 곳: "This value can be zero or OBJ_CASE_INSENSITIVE" |
| `FILE_DIRECTORY_FILE`을 쓰지 않음 | 같은 문서가 이 옵션과 함께 쓸 수 있는 옵션을 제한한다(`OPEN_REPARSE_POINT`, `DELETE_ON_CLOSE`는 목록에 없음). 코드 주석과 같다 |
| 비어 있지 않은 루트를 `DELETE_ON_CLOSE`로 열기 | MS-FSA 2.1.5.1.2 "Open of an Existing File"과 2.1.5.1.2.1의 접근 검사에 디렉터리가 비었는지 보는 단계가 없다. 거절은 읽기 전용(`STATUS_CANNOT_DELETE`)과 공유 충돌뿐이다 |
| 비어 있지 않은 폴더는 reparse point가 되지 못함 | MS-FSA FSCTL_SET_REPARSE_POINT: "If Open.File.FileType == DirectoryFile and Open.File.DirectoryList is not empty, the operation MUST be failed with STATUS_DIRECTORY_NOT_EMPTY"(태그 구분 없음) |
| 열린 파일을 품은 폴더는 이름이 바뀌지 않음 | FILE_RENAME_INFORMATION: "A directory cannot be renamed if it or any of its subdirectories contains a file that has open handles" |

문서에 없는 동작이나 배치에 기대는 곳은 찾지 못했다. 이름만의 흠이 하나 있다(관찰 3).

### 탐침(review worktree의 임시 시험. 돌린 뒤 `git checkout`으로 되돌림. 입력은 아래와 같다)

| # | 입력 | 결과 |
|---|---|---|
| T1 | **매번 재현**: 표시만 있는 작업공간 안에 빈 폴더 `sub`를 만든다. `inventory_dir`가 `sub`를 쥔 직후(`open_read` 뒤, `read_dir` 전)에 임시 checkpoint를 넣고, 시험의 `reparse()`로 `sub`를 `outside`를 가리키는 junction으로 바꾼다. 그다음 `collect()` | 새 항목 목록에 **`sub\sentinel`(File, 18), `sub\child`(Directory), `sub\child\workspace`(Directory), `sub\child\workspace\sentinel`(File, 17)**이 나온다. 모두 작업공간 밖 `outside`의 항목과 크기다(F1) |
| T2 | **훅 없이**: 같은 작업공간에서 다른 스레드가 `sub`를 junction↔폴더로 계속 바꾸는 동안 `collect()`를 400번 부른다 | 400번 가운데 **2번 밖의 항목이 목록에 나왔다**. 118번은 링크로 적혔고, 280번은 평범한 폴더였다. 바꾼 횟수는 1452번이다 |
| T3 | 작업공간 안의 폴더를 다른 handle이 공유 0으로 쥔 채 `collect()`, 이어서 `cleanup()` | PowerShell 맥락과 Git Bash 맥락(백업 권한 Enabled) 모두 같다. 목록은 `locked`(Directory)와 OS 32 오류다. 정리는 OS 32 오류로 끝나고 남은 목록(항목 2, 오류 1)을 낸다. 잠금을 놓은 뒤의 정리는 성공한다 |

### 변이(한 번에 하나. `cargo test -p hbs_agent --no-fail-fast`. PowerShell 도구에서 띄운 맥락. R2F1은 두 맥락)

| 변이 | 결과 |
|---|---|
| M1(개발자의 것) 조상의 `FILE_SHARE_WRITE`를 뺌 | 걸림(`ancestors_allow_other_process_file_operations…`, `transient_ancestor_junction…`) |
| M2(개발자의 것) 자식을 부모 handle 대신 절대 경로로 엶 | 걸림(`transient_ancestor_junction…`) |
| N1 조상이 DELETE도 공유 | 살아남음. 관찰 1 |
| N2 표시를 경로 기준 `create_new`로 만듦 | 걸림(`empty_root_reparse_before_marker_create…`) |
| N3 표시를 만든 뒤 루트 종류를 다시 보지 않음 | 살아남음. 관찰 1 |
| N4 표시의 파일 ID를 0으로 | 걸림(`copied_marker_at_same_path…`) |
| N5 닫은 뒤 남은 루트를 성공으로 | 걸림(`replacement_root_after_final_close…`) |
| N6 마지막 루트 종류 검사를 무시 | 걸림(`root_reparse_at_final_close…`) |
| N7 상대 열기에서 `FILE_OPEN_REPARSE_POINT`를 뺌 | 걸림(2개) |
| N8 루트도 WRITE를 공유 | 살아남음. 관찰 1 |
| R2F3 표시 내용 비교를 끔(r1 F3) | 걸림(2개) |
| R2F1 일반 파일 열기에 `BACKUP_SEMANTICS`를 되살림(r1 F1) | PowerShell 맥락: **살아남음**. Git Bash 맥락: 걸림(`unreadable_result_retains_io_error_kind_code_and_message`). 관찰 2 |

## 이전 결함

| 결함 | 상태 | 근거 |
|---|---|---|
| r1 F1 [주요] 일반 파일을 백업 의도로 열어 남의 배타 잠금을 넘어 읽음 | 해결 | 일반 파일 열기와 handle 상대 열기에 백업 의도가 없다. `unreadable_result…`가 두 맥락에서 통과한다. 플래그를 되살리면 백업 권한 맥락에서 그 시험이 실패한다(R2F1). 잠긴 폴더(T3)도 두 맥락이 같다 |
| r1 F2 [주요] 조상 고정이 조상 폴더 안의 rename·옮겨 넣기를 막음 | 해결 | 조상이 WRITE를 공유한다. 네 시점(prepare_pinned, collect_pinned, cleanup_pinned, before_root_close) 각각에서 같은 프로세스와 별도 시험 프로세스의 만들기·지우기·이름 바꾸기·옮겨 넣기(파일과 폴더)가 성공한다. M1에서 실패한다. 경로 안전 쪽은 M2·N2·N4·N5·N6·N7이 걸린다 |
| r1 F3 [경미] 같은 길이의 다른 폴더로 복사한 표시를 시험이 고정하지 않음 | 해결 | R2F3에서 `marker_copy_to_different_folder_is_not_ownership`과 `copied_marker_at_same_path…`가 실패한다 |

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| fix-r3 결정 1 | 충족 | 직접 선언(나)를 골랐다. 서명·배치·상수가 공식 문서와 같다. 범위는 handle 기준 열기와 `FileIdInfo` 확인뿐이다. 데이터 읽기·쓰기·목록은 std다. 새 의존과 lock 변경은 없다 |
| fix-r3 결정 2(밖을 막지 않음) | 충족 | 위 r1 F2 칸 |
| fix-r3 결정 2(루트·조상이 바뀌어도 너머에 쓰거나 지우지 않음) | 충족 | 고정을 얻는 도중의 junction(M2), 빈 루트의 제자리 전환(N2), 같은 경로의 다른 루트(N4), 정리 인계 구간의 rename 차단, 마지막 close 전의 전환(N6), close 뒤의 교체 루트(N5). 각 시험에서 밖의 sentinel이 그대로다 |
| 1, 2, 5~8 | 충족 | r1 시험 그대로 통과, 기대값 완화 없음(두 통합 시험 파일의 r2 → r3 차이 없음) |
| 3 | 충족 | 여섯 상태. 잠긴 결과는 두 맥락 모두 `Unreadable`과 OS 32다 |
| 4 | **미충족(F1)** | 정적인 링크는 따라가지 않고 링크로 적는다(시험). 목록을 만드는 도중에 빈 하위 폴더가 링크로 바뀌면 그 링크를 따라 밖의 항목을 목록에 낸다(T1, T2) |
| 9, 10 | 충족 | junction·표시 변조·루트 교체·hardlink·실제 잠금 시험이 그대로 통과한다. 정리의 끝은 delete-on-close다. 닫은 뒤 남은 경로는 `CleanupIncomplete`로만 알리고 건드리지 않는다 |
| 11, 12 | 충족 | 속성 시험. 설정·환경 변수 읽기가 없다(검색). 시험 코드의 `env!("CARGO_MANIFEST_DIR")`는 컴파일 시점 값이다 |
| 13 | 충족 | 7절과 8절이 r3의 동작과 맞다. 8절에 F1의 한계가 정확히 적혀 있다 |
| 14 | 충족 | gate PASS |

## 매니저가 물은 것

1. **직접 선언과 unsafe.**
   - 함수 넷, 구조체 넷(물으신 셋 + `FILE_ID_INFO`), 상수 열넷이 공식 문서와 맞다(위 "소스 읽기").
   - unsafe마다 전제가 적혀 있고, 그 전제가 코드와 맞다(동기 완료, 버퍼 수명, 정렬, 반환 handle만 소유).
   - 기대는 동작 다섯은 공식 문서에 근거가 있다(위 대조표). 비어 있지 않은 루트를 delete-on-close로 여는 것도 MS-FSA의 열기 절차에 막는 단계가 없다.
   - 문서에 없는 동작에 기대는 곳은 찾지 못했다.
2. **F2의 두 요구.** 함께 지켜진다.
   - 개발자의 두 변이는 실제로 걸린다(M1, M2).
   - 내 변이 가운데 경로 안전을 끈 것(N2·N4·N5·N6·N7)도 모두 걸렸다.
   - 살아남은 N1·N3·N8은 같은 성질을 다른 장치가 지키는 경우로 보인다(관찰 1).
   - 다만 루트 **안쪽** 목록에는 같은 종류의 경쟁이 남아 있다(F1, 물으신 6).
3. **정리의 끝.**
   - delete-on-close: 루트를 지우는 것은 검증한 객체의 close다. 경로로 다시 지우는 단계가 없다. 비어 있지 않을 때 열기가 성공하는 것은 MS-FSA와 맞다.
   - 실패한 정리(T3)는 루트를 지우지 않고, 다음 정리가 된다.
   - close 뒤 같은 경로에 생긴 폴더는 `CleanupIncomplete`이고 그 안의 sentinel이 그대로다(N5가 걸림).
   - 내용 판 2(볼륨 일련번호 + 128비트 파일 ID): 같은 경로에 새 폴더를 만들고 표시를 복사하면 거절된다(N4가 걸림).
   - 판 1의 표시는 승인하지 않는다(문서 1절의 표시 문단).
4. **r2의 F1과 F3.** 그대로다. 두 통합 시험 파일은 r2와 바이트가 같다.
   - 두 맥락 모두 통과한다.
   - 내용 비교를 끄면 걸린다(R2F3).
   - 백업 의도를 되살리면 백업 권한 맥락에서만 걸린다(R2F1, 관찰 2).
5. **시험이 띄우는 프로세스와 흔적.**
   - 띄우는 것은 자기 시험 실행 파일(`current_exe()`, `CREATE_NO_WINDOW`, argv, stdin EOF 동기화)뿐이다.
   - 작업자 쪽은 stdin으로 받은 경로가 `target`의 직계 `t033-r3-*`인지 확인한다.
   - 만들고 옮기는 곳은 시험이 만든 `target\t033-r3-*` 트리 안이다. junction의 대상도 같은 트리 안이다.
   - 정상 실행 뒤 프로세스는 0개이고, 빈 폴더 둘이 남는다(관찰 4). 실패한 시험은 junction이 든 트리를 남긴다(fix-r2 결정에서 결함이 아닌 것으로 정한 종류).
6. **목록 경쟁(개발자가 따로 적은 한계).** 실제로 재현했다(T1 매번, T2 훅 없이 400번에 2번). **8절에 적는 것으로는 받아들이기 어렵고, 결함으로 본다(F1, 주요).** 이유는 셋이다.
   - 지시서의 제약 "결과를 거둘 때 링크를 따라 작업공간 밖을 읽지 않는다"와 수용 기준 4 "링크는 따라가지 않고 링크라고만 적는다"는 조건이 없다. fix-r3 결정 2도 같은 종류의 경쟁에 대해 "그 너머에서 읽은 것을 결과로 내지 않는다"를 요구했다(그 결정은 루트·조상을 말한다).
   - 8절이 기대는 호출 순서("에이전트의 쓰기를 멈춘 뒤 수집")를 호출자가 턴마다 지킬 수단이 없다.
     - 수집은 턴이 끝날 때 한다(수용 기준 3, 결정 4).
     - 에이전트의 프로세스 트리는 세션을 닫을 때까지 살아 있다(T032 문서: 취소는 프로세스 종료가 아니고, 회수는 `close`).
     - 에이전트는 자체 도구로 쓴다(T003).
     - 그래서 턴이 끝난 뒤에도 에이전트가 띄운 프로세스가 수집과 같은 때에 돌 수 있다.
   - T2처럼 훅 없이 되풀이하는 프로세스로도 일어난다.

   쓰기와 지우기가 아니라는 점은 맞다.
   - 밖의 **이름, 종류, 크기**만 나오고 내용은 읽지 않는다.
   - 정리의 삭제 경로(`remove_dir_all`, 링크만 지우는 `remove_dir`/`remove_file`)에는 같은 경쟁이 없다(코드 읽기).
   - 목록은 이 모듈에서 화면(호출자)으로만 가고 에이전트에게는 가지 않는다.

   그래도 결과는 밖의 항목이 "에이전트가 작업공간에 만든 것"으로 보이는 잘못된 목록이다. 그래서 경미가 아니라 수용 기준 미충족으로 적는다.

## 결함

F1 [주요] `crates/hbs_agent/src/filesystem.rs` `inventory_dir`의 하위 폴더 내려가기(`metadata(&path)` → `open_read(&path, true)` → `inventory_dir(…, &path, …)` → `names(dir)`의 `fs::read_dir(path)`). r1부터 있던 코드이고 **1회차 리뷰에서 내가 놓친 것**이다. 개발자가 r3 보고서와 설명 문서 8절에 먼저 적었다.
- 어긴 요구
  - 수용 기준 4("링크는 따라가지 않고 링크라고만 적는다")
  - 지시서 "경로 안전"("결과를 거둘 때 링크(심볼릭 링크, junction)를 따라 작업공간 밖을 읽지 않는다", "에이전트는 작업공간 안에 무엇이든 만들 수 있다. 그것을 신뢰하지 않는다")
- 실패 방식
  - 작업공간 안의 빈 하위 폴더가 목록 검사(종류 확인과 nofollow 열기) 뒤, 같은 경로의 `read_dir` 전에 속성 전용 handle로 junction이 되면, `collect()`의 `extras`에 그 junction 대상의 항목이 나온다.
    - 나오는 것은 상대 경로(`sub\…`), 종류, 크기다.
    - 그 아래 폴더로도 내려간다. 한도는 256개, 깊이 32다.
    - 기대: 그 폴더는 링크로 적히거나 원인이 보이는 오류로 나오고, 밖의 항목은 목록에 없다.
  - 재현 1(매번): 탐침 T1. 개발자의 `attack_tests.rs`에 있는 `reparse()`와 `with_hook`을 쓰고, `inventory_dir`의 `Ok(_guard)` 갈래 첫머리에 checkpoint 하나를 넣는다. 결과는 `sub\sentinel` File 18, `sub\child` Directory, `sub\child\workspace` Directory, `sub\child\workspace\sentinel` File 17.
  - 재현 2(훅 없음): 탐침 T2. 다른 스레드가 `sub`를 junction과 폴더로 번갈아 바꾸는 동안 `collect()`를 400번 부르면 2번 밖의 항목이 나왔다.
  - 정리가 실패할 때의 `CleanupError.remaining`도 같은 `inventory`로 만든다. 정리의 삭제 자체에서는 같은 경쟁을 찾지 못했다.
  - 8절의 "호출자는 에이전트 쓰기를 멈춘 뒤 수집해야 한다"는 턴마다 수집하는 흐름에서 호출자가 지킬 수 없다(물은 6의 둘째 이유).

## 관찰(결함 아님)

1. **살아남은 변이 셋은 다른 장치가 같은 성질을 지키는 경우로 보인다.**
   - N1(조상이 DELETE도 공유): 열린 handle이 든 폴더는 이름을 바꿀 수 없다(FILE_RENAME_INFORMATION). 비어 있지 않은 폴더는 지울 수 없다. 그래서 단위 시험의 조상 rename 실패가 그대로다.
   - N3(표시를 만든 뒤 루트 재확인 없음): 빈 루트가 junction이 된 경우에도 `prepare`가 오류로 끝났다. 밖에 쓰지도 않았다(시험 통과). 어느 단계가 실패했는지는 확인하지 않았다.
   - N8(루트도 WRITE 공유): 루트 안에 만드는 일은 루트를 여는 공유와 관계없다. 속성 전용 handle은 공유 검사를 받지 않는다. 그래서 관찰되는 차이가 없다.
2. **r1 F1의 회귀는 백업 권한 맥락에서만 잡힌다.**
   - 일반 파일 열기에 `BACKUP_SEMANTICS`를 되살린 변이(R2F1)는 PowerShell 맥락(백업 권한 Disabled)에서 hbs_agent 시험을 모두 통과한다. Git Bash 맥락에서만 `unreadable_result…`가 실패한다.
   - 그래서 그 회귀는 PowerShell 맥락의 gate(개발자의 gate, 병합 뒤 main의 gate)로는 드러나지 않고, `reviewer.md` 3절의 둘째 맥락 실행으로만 드러난다.
3. **이름만의 흠.** `windows.rs`의 `read_file`은 일반 파일(표시)을 여는데 접근 권한을 `FILE_LIST_DIRECTORY`라는 이름의 상수로 준다. 값(1)은 `FILE_READ_DATA`와 같아서 동작은 맞다. NtCreateFile 문서는 디렉터리에 `FILE_READ_DATA`를 쓰지 말고 `FILE_LIST_DIRECTORY`를 쓰라고 한다. 여기는 그 반대 방향의 이름 쓰임이다.
4. **빈 폴더 둘이 남는다.** gate 한 번 뒤 `target\t033-tests`, `target\t033-safety`가 빈 채로 남는다. `target\` 아래라 규칙 위반은 아니다(T032의 `target\acp-tests`와 같은 종류).
5. **gate의 시험 시간 한도(매니저가 물은 것).**
   - 찬성한다. T032 F3의 변이 넷은 각각 150초가 지나도 끝나지 않았다. 감시 없이는 gate가 실패하지 않고 멈춘다.
   - 이번 gate에서 가장 오래 걸린 시험 실행 파일은 `tests\cli.rs` 35.68초, `tests\contract.rs` 18.10초, `tests\edit_properties.rs` 17.41초다(이 PC).
   - 한도를 넘었을 때 끝내는 대상은 gate가 띄운 시험 프로세스뿐이어야 한다(`AGENTS.md` 3절).

## 지시서의 문제

이 작업의 두 번째 "수정 필요"다(r1 수정 필요, r2는 막힘으로 리뷰 없음). 원인으로 보이는 것은 다음과 같다.

- 지시서는 수집·정리 **도중에** 작업공간이 바뀌는 경우를 다루는지 말하지 않는다.
  - "경로 안전"과 수용 기준 4는 거둘 때 이미 있는 링크를 전제로 읽힌다.
  - fix-r2·fix-r3 결정 2는 동시 변경의 요구를 **루트와 조상**에만 적었다.
  - 그래서 개발자는 루트 안쪽 목록의 경쟁을 범위 밖의 한계로 보고 8절에 적었다. 이 리뷰는 원래 제약의 문구로 결함으로 봤다.
- 그 한계가 기대는 전제("에이전트의 쓰기를 멈춘 뒤 수집")를 지시서와 T032의 설계가 주지 않는다.
  - 수집은 턴 끝이고, 에이전트의 프로세스 트리는 세션을 닫을 때까지 산다.
  - 수집할 때 에이전트(와 그 자손)가 아직 쓸 수 있다는 것을 위협 모델에 넣는지, 이 모듈의 보장인지 호출자의 계약인지 정해야 이 결함의 범위가 닫힌다.

## 확인하지 못한 것과 이유

- **NTFS가 아닌 파일시스템(ReFS, FAT, 네트워크)과 다른 Windows 판**
  - delete-on-close, 파일 ID, reparse 동작은 이 PC의 NTFS(D:)에서만 봤다.
  - `FileIdInfo`를 지원하지 않으면 오류로 끝난다는 것은 코드 읽기로만 확인했다.
- **관리자인 다른 프로세스가 이 모듈의 공유 고정을 넘는지**: 개발자의 문서대로 확인하지 않았다. 둘째 맥락은 같은 프로세스 안의 handle만 썼다.
- **N3이 실패를 낸 단계**: 확인하지 않았다(관찰 1).
- **실제 에이전트가 수집 도중에 폴더를 바꾸는 일**: 에이전트를 띄우지 않았다(`AGENTS.md` 3절). T2는 시험 스레드로 흉내 낸 것이다.
- **T032와 합친 뒤의 동작**: 이 판정은 T032 병합 전의 main 383aeb4 위다. 같은 파일 넷에서 충돌이 예상된다(매니저 메시지).

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. PowerShell 도구에서 직접 돌렸다(SeBackupPrivilege Disabled). 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md -ChangeBase 383aeb410d6bea633a0fe718c17e7aa5ac36fd98`이고, 시간은 07:32:50~07:35:15다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md; change-base=383aeb410d6bea633a0fe718c17e7aa5ac36fd98
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.41s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.38s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 35.68s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.51s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.28s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.64s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0 END 07:35:15
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
