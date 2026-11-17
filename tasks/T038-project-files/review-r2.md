# T038 r2 리뷰
- task: T038-project-files | round: 2 | reviewed_commit: f4c64b3559603046e9d88cc8786956407f3867fd
- main_at_review: cda7561f4bb974e77cff509f90e4be97391754eb | merge_tree: 901b46ae8b69513ba4ae81c46ee45de49451ade3
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

이 작업의 첫 리뷰다. r1은 구현 전에 막힘으로 보고됐고, 결정 전달 `fix-r2.md`가 결정 여섯과 수용 기준 16·17을 더했다. 기준은 지시서(`brief.md`)와 `fix-r2.md`다.

## 수행한 검증

### 시험 병합과 gate

- review worktree는 깨끗했다. main cda7561에 detached로 서서 f4c64b3을 `--no-ff`로 시험 병합했다. 충돌은 없었고 트리는 901b46ae8b69513ba4ae81c46ee45de49451ade3이다.
- gate는 **main의 사본**(`D:\hbstudio\tools\gate.ps1`)으로 PowerShell 도구에서 직접 돌렸다(09:33:37~09:36:23, PASS).
  - 인자: `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T038-project-files\brief.md -ChangeBase cda7561f4bb974e77cff509f90e4be97391754eb`
  - 실행 맥락: High, SeBackupPrivilege·SeRestorePrivilege Disabled.
  - 시험 결과 줄 64개가 모두 ok이고 FAILED는 0개다. `hbs_project`는 17개다.
  - 구조 검사는 9개 모듈로 T039의 행을 통과했다. 라이선스·출처도 통과했고 바뀐 경로는 9개다.
- 바뀐 경로(`git diff --stat`)는 지시서의 수정 가능 경로 안이다.
  - 루트 `Cargo.toml`의 members 한 줄과 `Cargo.lock`의 `hbs_project` 항목 8줄(의존 `hbs_doc`, `windows`)
  - `crates/hbs_project/**`의 여섯 파일과 `docs/interfaces/hbs_project.md`
  - lock에 새 외부 패키지는 없다.
- 소스 여섯 파일과 설명 문서에 CR이 없다. `tests/peer.ps1`은 541바이트이고 ASCII가 아닌 바이트가 0개다.
- 시험 뒤 review의 `target\`에 `t038-files-*` 폴더가 0개 남았다. worktree는 깨끗하다.

### 두 실행 맥락(WU-10, 질문 6)

| 맥락 | 권한 | `cargo test -p hbs_project` |
|---|---|---|
| PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | 17 passed |
| Git Bash에서 띄운 powershell.exe | 두 권한 모두 "사용"(Enabled. `whoami /priv /fo csv`의 셋째 칸) | 17 passed, 같은 시험 이름 |

- 제품 코드(`src/windows.rs`)는 어느 열기에도 `FILE_FLAG_BACKUP_SEMANTICS`를 넘기지 않는다. 직접 넘기는 플래그는 `OPEN_REPARSE_POINT`(0x0020_0000)뿐이다.
- 백업 의도는 시험의 junction 만들기 한 곳에만 있다. 시험이 만든 폴더 handle(`tests.rs:706-711`의 0x0220_0000)이고 주석에 그렇게 적혀 있다.
- 표준 라이브러리의 `fs::symlink_metadata`가 안에서 어떤 플래그로 여는지는 확인하지 못했다. 이 PC의 툴체인에 rust-src가 없다. 두 맥락의 결과는 같다.

### 구현을 읽기 전에 문서에서 계산한 기대

공식 문서([ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew), 2025-07-01판의 Return value)에서 각 실패 갈래에 원본이 어디 남는지를 먼저 적었다. 백업 이름은 늘 준다는 조건(결정 6)이다.

| 갈래 | 공식 문서의 문장 | 기대(원본의 자리) |
|---|---|---|
| 1176 | "If lpBackupFileName was specified, the replaced and replacement files retain their original file names." | 대상 이름 |
| 1177 | "The file to be replaced still exists with a different name. If lpBackupFileName is specified, it will be the name of the replaced file." 새 파일은 원래 이름(임시 이름)에 남는다 | **백업 이름**. 대상 이름은 비어 있을 수 있다. 백업을 지우면 원본이 사라진다 |
| 1175 | "The replaced and replacement files retain their original file names." | 대상 이름 |
| 그 밖 | "the replaced and replacement files will retain their original file names. In this scenario, a backup file does not exist" | 대상 이름 |
| 접근 | 대상은 GENERIC_READ·DELETE·SYNCHRONIZE와 공유 READ·WRITE·DELETE로, 새 파일은 공유 없이 연다 | 대상을 지우기 공유 없이 연 handle이 있으면 바꾸기가 실패한다. 임시 handle은 부르기 전에 닫혀야 한다 |

그래서 원본이 사라지지 않으려면 세 가지가 필요하다. 1177에서 결과가 백업 자리를 가리킨다. 실패 정리가 백업 이름을 지우지 않는다. 결정 2의 불일치에서도 백업을 지우지 않는다. 구현은 셋 다 그렇다.
- `windows.rs:649-654`: 1177일 때만 `original_path`가 백업이다.
- `windows.rs:584-594`: 실패 정리는 임시 이름에만 하고, 파일 ID가 맞을 때만 한다.
- `windows.rs:658-670`: 바꾸기 뒤 대상을 다시 읽어 바이트가 다르거나 읽지 못하면 백업 자리를 실어 실패로 끝낸다. 백업을 지우는 것은 일치한 뒤의 `remove_owned` 하나뿐이다(672행).

설명 문서 5절의 표도 위 문장과 갈래마다 같다.

### 탐침: 읽기가 DELETE 접근을 요구하는 것(질문 5)

review worktree에 커밋하지 않는 통합 시험 하나를 임시로 두고 돌렸다(PowerShell 직접, 권한 Disabled). 공개 표면(`open_file`, `list_directory`)만 썼다. 폴더는 review `target\` 아래에 만들고 끝에 지웠다. 시험 파일도 지웠다.

| # | 상태 | `std::fs::read` | `open_file` |
|---|---|---|---|
| P1a | 다른 handle이 공유 READ만 허용하고 열고 있음 | 4바이트 읽음 | `Io { code: 32 }`(공유 위반) |
| P1b | 다른 handle이 공유 READ\|WRITE(지우기 공유 없음) | 4바이트 읽음 | `Io { code: 32 }` |
| P1c | 공유 READ\|DELETE | 읽음 | 읽음 |
| P1d | 공유 READ\|WRITE\|DELETE | 읽음 | 읽음 |
| P2 | 읽기 전용 속성인 파일을 처음 엶 | (해당 없음) | 읽음 |
| P3a | Everyone에 파일의 DELETE(`icacls /deny *S-1-1-0:(DE)`)만 거부 | 읽음 | 읽음(부모 폴더가 하위 지우기를 허용하므로) |
| P3b | P3a에 더해 부모 폴더의 하위 지우기(`(DC)`)도 거부 | 2바이트 읽음 | `Io { code: 5 }`(접근 거부) |

- 처음에 `(D)`로 거부했더니 표준 읽기까지 5로 실패했다. icacls의 간단한 권한 `D`가 SYNCHRONIZE까지 막기 때문으로 보인다. 그래서 그 결과는 버리고 특정 권한 `(DE)`로 다시 쟀다.
- 결론: 다른 프로그램이 읽기 공유만 허용하고(지우기 공유 없이) 연 파일과, 읽을 수는 있지만 지울 권한이 없는 파일(P3b)은 보기만 하려 해도 `open_file`이 거절한다. 같은 읽기를 쓰는 `detect_change`도 "읽지 못함"이 된다.
- 이것은 지시서의 문장을 그대로 따른 결과다. 판단은 "지시서의 문제" 1에 적는다.
- 개발자의 시험 둘이 이 동작을 고정하고 있다(아래 변이 V9). `exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files`(공유 3에서 읽기 오류 32를 기대)와 `post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning`(바꾸기 뒤 확인 읽기를 지우기 공유 금지 handle로 실패시킴)이다.

### 변이 시험

`src/windows.rs`에 변이를 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_project --lib`를 돌렸다. PowerShell 직접 실행이다. 끝마다 원래 바이트로 되돌렸다. 시험 프로세스를 끊을 상한은 300초였는데, 끊긴 실행은 없었다. 변이가 남긴 시험 폴더(V8에서 17개)는 링크를 따라가지 않고 지웠다. 끝난 뒤 `git status --porcelain`은 비어 있다.

| # | 변이 | 결과 | 잡은 시험 |
|---|---|---|---|
| V1 | 바꾸기 뒤 바이트 확인을 없앰(`if false && !matches`) | 잡힘 | `post_replace_mismatch_retains_original_backup_and_reports_cause_and_path` |
| V2 | 불일치 갈래에서 백업을 지운 뒤 실패를 돌려줌 | 잡힘 | 같은 시험(백업의 원본 바이트 단정) |
| V3 | 바꾸기 직전의 백업 이름 재확인(633행)을 없앰 | 잡힘 | `changes_during_temporary_write_are_checked_again_before_replacement` |
| V4 | 임시를 `create_new` 대신 `create`+`truncate`로 엶 | 잡힘 | `occupied_temporary_and_backup_names_are_preserved` |
| V5 | 목록이 도는 동안 그 폴더를 공유 READ로 열어 둠 | 잡힘 | `concurrent_peer_moves_work_during_each_operation_and_all_handles_close` |
| V6 | 읽는 동안 부모 폴더를 공유 READ로 열어 둠 | 잡힘 | 같은 시험 |
| V7 | 저장의 임시 쓰기 동안(쓰기~flush) 부모 폴더를 공유 READ로 열어 둠 | 잡힘 | 같은 시험 |
| V8 | `open_file`이 돌아온 뒤에도 대상의 handle(공유 READ)을 남김 | 잡힘(17개 모두 실패) | 같은 시험 포함 전부 |
| V9 | 읽기 handle에서 DELETE 접근을 뺌 | 잡힘 | 질문 5의 두 시험 |

- V5~V7은 시험이 띄운 다른 프로세스의 `Move-Item`이 공유 위반으로 실패해서 잡혔다(`tests.rs:603`의 종료 성공 단정). 각 변이가 잡은 handle은 열기에 성공했다. 기록에 그 열기의 실패 표지가 없다.
- 그래서 "도는 동안"은 실제로 이 모듈의 handle이 살아 있는 시점이다: 목록의 검색 handle, 읽기 handle, 저장의 임시 handle.
- 결정 2의 확인(V1·V2), 결정 1·3의 배타 생성과 직전 재확인(V3·V4), 수용 기준 11(V5~V8)이 모두 시험으로 고정되어 있다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 목록 | 확인됨 | `listing_is_sorted_bounded_lossless_and_never_follows_junctions`. 대소문자 섞인 `.CsV`, 제외되는 `.txt`, 하위 폴더, 실제 junction(따라가지 않음. 바깥 파일이 목록에 없음), 숨김·시스템, 한글·공백·BMP 밖 문자, 짝 없는 UTF-16, UTF-16 순서, 작은 한도의 "넘었음". 순서는 설명 문서 2절 |
| 2 읽기 | 확인됨 | `lossless_open_and_save_fixtures_and_new_identity`. BOM, CRLF·LF 혼합, 끝 줄바꿈 없음, 한글, 주석·빈 행·깨진 행, 빈 파일. fixture의 바이트 성질을 시험이 직접 단정한다(TS-8). 디스크 상태의 내용은 문서 3절. 다만 지우기 공유가 막힌 파일과 지울 권한이 없는 파일은 읽지 못한다(탐침 P1·P3b, 지시서의 문제 1) |
| 3 읽기 오류 | 확인됨 | 없음, 폴더, 잠금 32(공유 0과 3), UTF-8 아님(`valid_up_to: 3`), 너무 큼(`set_len`으로 16 MiB+1) |
| 4 저장 | 확인됨 | 네 fixture의 저장 round-trip, 새 파일 ID, 저장 뒤 Unchanged. `Saved`에 판정이나 실행 가능을 뜻하는 값이 없다(`lib.rs`의 `Saved { disk, remaining_backup }`) |
| 5 실패 보존 | 확인됨 | 공유 0·3 잠금, 읽기 전용, 폴더로 바뀜, 부모가 옮겨짐, hard link 둘, 바꾸기 직전 잠금(실제 ReplaceFileW 실패). 원본 바이트, 남은 임시·백업 없음, 원인을 단정한다. 1175·1176·1177은 공식 문서의 문장과 문서 5절이 같다(위 표) |
| 6 기존 이름 보존 | 확인됨 | 이름을 고른 직후에 놓은 임시·백업 이름의 파일이 그대로이고, 원인이 보이는 오류(`NameOccupied` 또는 80)로 끝난다. V3·V4 |
| 7 백업 정리 실패 | 확인됨 | 지우기 공유 금지 handle을 정리 직전에 잡으면 `Saved`이고, `remaining_backup`에 경로와 32가 있다. 새 바이트와 백업의 옛 바이트를 둘 다 본다 |
| 8 바깥 변경 | 확인됨 | 바이트 변경, 지워짐, 폴더, junction. 관찰 상태로 다시 부르면 쓰고, 또 바뀌었으면 다시 거절한다. 임시 쓰기 중의 대상 변경도 거절한다 |
| 9 성질 | 확인됨 | 대체 스트림, 숨김·시스템, 만든 시각을 실제로 시험한다. 문서 5절이 공식 계약과 시험한 것을 구분한다 |
| 10 감지 | 확인됨 | 수정 시각만 바뀌면 Unchanged, 같은 길이 바이트를 바꾸고 시각을 되돌리면 Changed, 지워짐·종류·읽지 못함 |
| 11 다른 프로그램을 막지 않음 | 확인됨 | 다른 프로세스(PowerShell)가 각 handle이 살아 있는 시점에 부모와 조상 안으로 옮겨 넣고 이름을 바꾼다. 네 함수 모두에서 그 지점이 실제로 불렸음을 단정한다(`count == 1`). 반환 뒤 대상과 부모의 이름을 바꾼다. V5~V8 |
| 12 실행 맥락 | 확인됨 | 보고서에 High·Disabled가 있다. 리뷰어가 두 맥락에서 돌렸고 17개 모두 같다. 권한이 필요한 파일 symlink는 시험하지 않고 문서 6절에 적었다 |
| 13 결정성·panic | 확인됨 | 고정 seed의 작은 입력 96개, 짝 없는 surrogate 이름, NUL·ADS·드라이브 상대·wildcard·예약 장치·끝 공백. 같은 입력은 같은 결과다 |
| 14 설명 문서 | 확인됨 | 1~8절이 요구 항목을 모두 담는다. 7절 표가 `interfaces.md` 4.2의 여덟 줄과 하나씩 대응한다. "호출자가 가정하면 안 되는 것" 다섯은 6절 끝의 두 항목에 있다. 정확성은 F1 |
| 15 의존·gate | 확인됨 | 일반 의존은 `hbs_doc`과 Windows 대상의 `windows =0.62.2`(Foundation, Storage_FileSystem, System_Com)뿐이다. lock에 새 외부 패키지가 없다. gate PASS. dev 의존의 기능 하나는 관찰 1 |
| 16 바꾸기 뒤 불일치 | 확인됨 | 마지막 확인 뒤(바꾸기 직전 지점)에 임시를 다른 파일로 바꾼다. `Failed { VerificationMismatch }`이고, 백업 자리에 원본 바이트가 있고, 대상에는 바뀐 바이트가 있다. sleep 없음. V1·V2 |
| 17 보장 밖 문서 | 확인됨 | 문서 6절에 다음이 있다: 조건(확인과 바꾸기 사이, 정확히 그 이름), r1 탐침의 관찰을 관찰로 적은 것, 공식 문서에 없음, 결정 2가 지키는 것과 지키지 못하는 것 |

매니저가 물은 것에 대한 답

1. **원본이 사라지는 갈래가 없는가.** 없다. 보고서의 표와 문서 5절은 시험과 공식 문서로 받쳐진다. 실패를 만들 수 있는 갈래는 시험이 있고, 1175·1176·1177은 공식 문서의 Return value 문장과 갈래마다 같다(위 "문서에서 계산한 기대"). 코드가 1177에서 백업 자리를 돌려주고, 실패 정리에서 백업을 지우지 않는다. 그래서 공식 문서의 문장으로 충분하다고 본다.
2. **결정 2.** "저장됨"은 바꾸기 뒤 대상을 새로 읽어 바이트가 같을 때만 나온다(`windows.rs:658-670`). 다르거나 읽지 못하면 백업이 남고 `original_path`가 백업이다. V1·V2에서 수용 기준 16의 시험이 실패한다.
3. **결정 1·3·4.** 확인 시점에 있던 임시·백업 이름의 파일은 그대로다(수용 기준 6). 임시는 `create_new`로만 만든다(V4). 백업 이름은 임시 handle을 닫고 대상을 다시 확인한 뒤, `ReplaceFileW` 바로 앞에서 다시 확인한다(633행, V3). 문서 6절은 결정 4대로다. 다만 정리 단계의 같은 종류 틈은 문서에 없다(F1).
4. **수용 기준 11.** 시험의 "도는 동안"은 실제로 이 모듈의 handle이 살아 있는 시점이다. 반환 뒤에 handle이 남지 않는다. 코드에서 모든 handle이 RAII(`File`, `Search`)로 함수 안에서 닫히고, V8이 잡혔다. 부모 폴더를 잡아 두는 변이 V5~V7도 실패한다.
5. **읽기의 DELETE 접근.** 실제로 그렇다(탐침 P1a·P1b·P3b). 지시서의 문장을 따른 결과라 결함으로 세지 않고 "지시서의 문제" 1에 적었다.
6. **두 실행 맥락.** 같다(17/17). 제품 코드에 백업 의도로 여는 곳이 없다.
7. **`tests/peer.ps1`.**
   - 시험이 `powershell.exe`를 `CREATE_NO_WINDOW`와 argv로 띄운다. stdin과 stdout은 null이다.
   - 기다리는 자리는 `WaitForSingleObject`의 10초 하나다. 넘으면 "peer exceeded the 10s test bound"로 실패한다(TS-11).
   - 실패하면 `Peer`의 Drop이 자기 자식만 끝내고 거둔다. 스크립트는 자식 프로세스를 띄우지 않는다.
   - 시험 폴더는 `target\t038-files-<GUID>`이고 `create_dir`로 새로 만든다. 다른 실행의 폴더를 열거나 지우지 않는다. 링크를 따라가지 않고 정리한다(TS-12).
   - 제품 모듈의 시험이 프로세스를 직접 띄우는 것은 `hbs_agent`의 시험(T033)에 선례가 있다.
8. **Windows API와 unsafe.**
   - unsafe 블록 8개마다 SAFETY 주석과 공식 문서 링크가 있다: FindClose, FindFirstFileW, FindNextFileW, GetFileInformationByHandle, CoCreateGuid, SetFileAttributesW, FlushFileBuffers, ReplaceFileW. 상수의 근거(CreateFileW, file attribute constants, `WIN32_FIND_DATAW.dwReserved0`의 reparse tag)도 있다.
   - 목록은 찾기 자료의 종류로 분류하고 따라가지 않는다. 목록의 루트가 junction이면 거절한다(관찰 2).
   - 읽기는 파일 링크를 따라가고, junction과 폴더는 파일이 아니라고 거절한다. 저장은 링크와 hard link 여럿을 거절한다(결정 3·8).
   - 종류를 처음 본 뒤 `OPEN_REPARSE_POINT`로 다시 열어, 그 사이에 링크로 바뀐 경우를 잡는다.
9. **설명 문서.** 동작과 맞는다(위 대조). 다만 정리 단계의 틈이 빠져 있다(F1). `interfaces.md` 4.2의 여덟 줄과 7절 표가 대응한다. "가정하면 안 되는 것" 다섯이 있다.
10. **의존과 gate.** 위 15.

## 결함

F1 [경미] `crates/hbs_project/src/windows.rs:524-537`(`remove_owned`)과 `docs/interfaces/hbs_project.md` 4절 끝 문단·6절. 어긴 요구: 지시서 "이 모듈이 만들지 않은 파일은 바뀌지 않는다"(결정 6). 같은 종류의 틈을 보장 밖으로 둔 것은 `fix-r2.md` 결정 1·4인데, 거기서 정한 범위는 "확인 뒤, 바꾸기 전"이다.
   실패 방식:
   - `remove_owned`는 정리할 이름을 열어 파일 ID를 확인한다. 그 handle을 닫은 뒤 경로로 `fs::remove_file`을 부른다.
   - 그 사이에 다른 프로그램이 그 이름의 파일을 치우고 정확히 같은 이름으로 자기 파일을 놓으면, 이 모듈이 그 파일을 지운다.
   - 이 함수를 쓰는 곳은 둘이다. 저장 성공 뒤의 백업 정리(672행)와, 실패 뒤의 임시 정리(585행)다. 둘 다 "바꾸기 전"이 아니어서 결정 1이 정한 보장 밖의 범위에 들지 않는다.
   - 문서 4절은 "다른 ID·링크이면 삭제하지 않"는다고만 적고, 확인과 삭제 사이의 이 틈을 6절에 두지 않았다. 결정 1의 이유(그 짧은 틈에 정확히 같은 이름을 쓰는 일은 일부러 하지 않으면 일어나기 어렵다)는 이 틈에도 같다. 그래서 동작보다는 문서가 보장을 넓게 말하는 흠으로 본다.
   - 코드를 읽어 확인했다. 그 사이에 시험 지점이 없어서 재현하지 않았다.

## 이전 결함의 상태

없음. r1은 리뷰 없이 막힘으로 끝났다. `fix-r2.md`의 결정 1~6과 수용 기준 16·17은 위 대조대로 반영됐다. 결정 5(탐침 스크립트를 제품 폴더에서 지움)도 반영됐다. 브랜치의 트리에 `probes/`가 없다.

## 지시서의 문제

1. **"다른 프로그램이 잠근 파일"의 예가 읽기에도 걸린다**(지시서 "그 밖의 제약", 질문 5).
   - 지시서는 "예: 공유 없이 연 파일, 지우기 공유를 허용하지 않고 연 파일"을 들고 "읽기·저장 모두 Win32 오류 코드와 메시지를 원문으로 보인다"고 적었다.
   - 읽기에서 다른 handle의 지우기 공유 금지를 드러내려면 읽기가 DELETE 접근을 요청해야 한다. 개발자는 그렇게 했다. 그 결과 지울 권한이 없는 파일도 읽기에서 거절된다는 것을 문서 3절에 적었다.
   - 이것은 목표 2("파일 하나를 읽어 접점 1의 문서와 … 준다")와 부딪힌다. 다음 두 경우에 사용자는 내용을 보기만 하는 것도 할 수 없다(탐침 P1a·P1b·P3b).
     - 다른 프로그램이 읽기 공유를 허용하고 지우기 공유 없이 연 파일
     - 읽을 수 있지만 지울 권한이 없는 폴더의 파일
   - 바꿀 수 없다는 사실은 저장 때도 드러난다. 저장은 결국 대상을 DELETE 접근으로 연다(공식 문서의 ReplaceFileW 접근 권한).
   - 개발자는 지시서의 문장을 그대로 따랐고 한계를 문서에 밝혔다. 그래서 개발자의 결함으로 세지 않는다.
   - 매니저가 정할 일: 읽기에서 이 경우를 오류로 둘지, 읽기를 허용할지. 바꾸면 이 동작을 고정한 개발자의 시험 둘(변이 V9가 실패시킨 둘)과 문서 3절이 따라 바뀐다.

## 관찰(결함 아님)

1. **dev 의존의 `windows` 기능.** `Cargo.toml`의 `[target.'cfg(windows)'.dev-dependencies]`가 같은 판(=0.62.2)에 `Win32_System_Threading`을 하나 더 켠다. 시험의 상한 있는 기다림(`WaitForSingleObject`, TS-11)에 쓴다.
   - 새 패키지는 없다. 제품 빌드의 기능에는 들어가지 않는다.
   - 지시서의 "승인된 의존성 변경"은 일반 의존만 적었고, dev 의존의 기능은 언급하지 않았다. 보고서는 이를 밝혔다. `dependencies.md`의 windows 행에 `hbs_project`를 넣을 때 함께 적을지는 매니저가 정한다.
2. **목록의 루트가 junction이면 거절한다**(문서 2절, `windows.rs:222-228`, 시험 772행).
   - 사용자가 고른 폴더 자체가 junction이면(예: 다른 드라이브로 이어 둔 TC 폴더) 그 폴더를 목록으로 볼 수 없다. 조상에 junction이 있는 경우는 된다.
   - 결정 3의 "따라가지 않는다"를 루트에도 적용한 읽기다. 화면 작업에서 이 경우를 사용자에게 어떻게 보일지 정할 때 참고한다.
3. **바꾸기 뒤 확인 읽기가 실패하는 경우.** 저장은 실제로 일어났지만 결과는 `Failed`다. 대상에는 새 바이트가, 백업 이름에는 원본이 있다.
   - 확인 읽기가 실패하는 예: 바꾸기 직후 다른 프로그램이 새 파일을 지우기 공유 없이 연 경우. 이것도 질문 5와 같은 읽기 방식에서 온다.
   - 다음 저장은 옛 기준과 다르므로 "바깥에서 바뀜"으로 거절된다. 그 관찰에는 사용자 자신의 새 바이트가 보인다.
   - 결정 2("다르거나 읽지 못하면 실패")대로이고 원본은 남는다. 서비스 작업이 이 경우를 화면에 어떻게 보일지 정할 때 참고한다.

## 확인하지 못한 것과 이유

- `ReplaceFileW`의 1175·1176·1177과 전원 끊김: 만들 방법이 없다. 공식 문서의 문장과 코드로만 대조했다.
- 파일 symlink: 만들려면 권한이 필요하다. 개발자도 시험하지 않았다. 코드의 reparse 분기를 읽었을 뿐이다.
- 경로가 MAX_PATH(260) 가까이 긴 경우. 이 모듈은 임시·백업 이름에 원래 이름보다 50 UTF-16 단위쯤 긴 이름을 쓴다. `ReplaceFileW`, `SetFileAttributesW`, `FindFirstFileW`는 받은 경로를 그대로 넘긴다. 시험의 경로는 모두 `\\?\`가 붙은 정규 경로라서 긴 일반 경로의 저장·목록은 시험되지 않았다. 나도 확인하지 않았다. 실패한다면 원인이 보이는 실패이고 원본은 남는다고 코드에서 읽었다.
- 표준 라이브러리의 메타데이터 조회가 안에서 어떤 플래그로 여는지(rust-src 없음). 두 맥락의 결과가 같다는 것까지만 확인했다.
- ACL·암호화·압축·보안 리소스 속성의 계승: 공식 계약만 있다. 개발자도 독립 시험하지 않았다.
- 실제 화면·사용자 흐름: 이 작업에는 화면이 없다. 서비스와 화면 연결은 다음 작업이다.
- 실제 hilbench가 필요한 것: 없음. 이 작업은 hilbench를 다루지 않는다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`), PowerShell 도구에서 직접, 09:33:37~09:36:23. 다른 패키지의 시험 줄은 줄였다(시험 결과 줄 64개 모두 ok, FAILED 0).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor 7f07ca00d261db065bb8a7d29cdbc1b8c1396405 HEAD
> git merge-base --is-ancestor cda7561f4bb974e77cff509f90e4be97391754eb HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T038-project-files\brief.md; change-base=cda7561f4bb974e77cff509f90e4be97391754eb
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
[gate] START tests
     Running unittests src\lib.rs (target\debug\deps\hbs_project-83ccef583206e82d.exe)

running 17 tests
test windows::tests::parent_removed_from_path_preserves_moved_original ... ok
test windows::tests::read_only_and_multiple_hard_links_leave_original_and_no_side_files ... ok
test windows::tests::exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files ... ok
test windows::tests::failure_after_temporary_flush_cleans_up_and_preserves_original ... ok
test windows::tests::junction_kind_change_is_a_conflict_without_touching_target ... ok
test windows::tests::preserves_hidden_system_creation_time_and_named_stream ... ok
test windows::tests::byte_detection_ignores_mtime_only_and_detects_bytes_with_restored_mtime ... ok
test windows::tests::post_replace_mismatch_retains_original_backup_and_reports_cause_and_path ... ok
test windows::tests::listing_is_sorted_bounded_lossless_and_never_follows_junctions ... ok
test windows::tests::errors_missing_directory_invalid_utf8_and_size_are_distinct ... ok
test windows::tests::post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning ... ok
test windows::tests::changed_deleted_and_directory_conflicts_never_overwrite_and_confirmed_state_is_conditional ... ok
test windows::tests::changes_during_temporary_write_are_checked_again_before_replacement ... ok
test windows::tests::occupied_temporary_and_backup_names_are_preserved ... ok
test windows::tests::lossless_open_and_save_fixtures_and_new_identity ... ok
test windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics ... ok
test windows::tests::concurrent_peer_moves_work_during_each_operation_and_all_handles_close ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s

   Doc-tests hbs_project

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-23a56a9a7f0d46c1bccb2ee158512846.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
