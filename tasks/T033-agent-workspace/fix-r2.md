# T033 r2 수정 전달
- task: T033-agent-workspace | round: 2 | based_on: review-r1.md
- rebase: 필요 없음. 브랜치 `task/T033-agent-workspace`의 r1 커밋(5b12c0109eeaf91500b374ad4f01e5c81e6425f8) 위에 새 커밋으로 고친다. main(c6626237fe69034ef0be94d1be99ceb3410e123a) 위의 시험 병합에는 충돌이 없었다.
- 지금 worktree는 `task/T034-catalog-wait`에 있다(깨끗하다. 그 작업은 리뷰 중이다). `task/T033-agent-workspace`로 옮겨 일한다. T034 브랜치는 건드리지 않는다.

r1에서 확인된 것: 수용 기준 14개 가운데 3번(F1)과 13번의 일부(F2)를 뺀 나머지가 충족이다. 원문 보존, 낡음, undo 한 번, 한도 넷, 링크를 따라가지 않는 것, 표시의 복사와 변조 거절, hardlink는 이름만 지우는 것, 손으로 쓴 `CompareStringOrdinal` 선언과 그 전제가 맞다. 작업공간 밖에 쓰거나 지우는 길은 리뷰어가 찾지 못했다. 리뷰어의 변이 8개 가운데 다섯이 걸렸고, 살아남은 셋 가운데 둘은 등가 변이이고 하나가 F3이다.

**시험 병합 트리의 gate는 실패했다(시험 하나. F1).** 네 gate는 통과로 보고됐다. 두 실행의 차이는 실행 권한이다. 리뷰어가 적은 자기 세션의 맥락은 아래와 같다.

> - 이 세션의 실행 맥락(F1의 원인과 관계됨)
>   - 관리자이고 무결성 수준은 High다(`WindowsPrincipal.IsInRole(Administrator)` = True, `whoami /groups`).
>   - `whoami /priv`에서 SeBackupPrivilege와 SeRestorePrivilege는 Disabled다.
>   - 개발자의 실행 맥락은 알지 못한다. 보고서의 gate는 통과다.

## 반드시 고칠 결함

> F1 [주요] `crates/hbs_agent/src/filesystem.rs` `open_entry`(파일 열기에도 `BACKUP_SEMANTICS` 0x0200_0000), 그리고 `crates/hbs_agent/tests/workspace_contract.rs`의 `unreadable_result_retains_io_error_kind_code_and_message`.
> - 어긴 요구: 수용 기준 3("읽지 못함: IO 오류. 원인이 원문으로 있다"). 시험 병합 트리의 gate 통과(`reviewer.md` 6절의 PASS 조건).
> - 실패 방식
>   - 관리자 권한(High 무결성) 프로세스에서 gate를 돌리면 이 시험이 실패한다. 다른 handle이 `share_mode(0)`으로 연 결과 파일을 `collect`가 `Unchanged`로 읽는다. 기대는 `Unreadable`이다. 세 번 다시 돌려도 같다.
>   - 원인(탐침 P3): 같은 맥락에서 `FILE_FLAG_BACKUP_SEMANTICS`가 든 열기는 배타 공유 락을 무시하고 읽는다. 그 플래그가 없는 열기는 32로 실패한다.
>   - 그래서 제품의 동작도 실행 권한에 따라 갈린다. 에이전트가 아직 쓰는 중이라 결과 파일을 배타로 잡고 있어도, 관리자로 실행된 hbstudio는 그것을 읽어 변경 없음이나 변경 제안을 낸다. 보통 권한이면 "읽지 못함"이다.
>   - 접점 문서 7절의 "쓰기·삭제 공유를 허용하지 않아 경로 치환을 막는다"는 이 모듈이 다른 handle을 막는 쪽만 말한다. 다른 handle의 락이 이 모듈에 어떻게 작용하는지는 적혀 있지 않다.
>   - 재현: 관리자 PowerShell에서 gate를 돌리거나, `cargo test -p hbs_agent --test workspace_contract unreadable_result`를 실행한다.
> - 덧붙임: 이 시험이 실패하면 시험 폴더가 `target\t033-tests` 아래에 남는다(panic으로 정리에 닿지 않음).

> F2 [주요] `crates/hbs_agent/src/filesystem.rs` `DirectoryGuard::acquire`(드라이브 루트부터 작업공간까지의 모든 조상을 공유 READ로 엶). `prepare`, `collect`, `cleanup`이 그동안 이 guard를 잡는다.
> - 어긴 요구
>   - 작업공간 밖에 영향을 주지 않는다는 지시서의 제약("이 모듈이 쓰는 곳은 호출자가 준 작업공간 폴더 안뿐이다")의 취지
>   - `AGENTS.md` 5절(이 PC는 사용자의 다른 프로그램과 여러 세션이 함께 쓴다)
>   - 접점 문서가 동작을 다 말한다는 수용 기준 13
> - 실패 방식
>   - guard를 잡은 동안 **어느 프로세스든** 그 조상 폴더 안으로 파일을 옮기거나 그 안에서 이름을 바꾸면 ERROR_SHARING_VIOLATION(32)으로 실패한다(탐침 P1, 다른 프로세스는 P2).
>   - 결정 2의 자리(사용자별 앱 데이터 폴더 아래)라면 조상은 `C:\`, `C:\Users`, 사용자 홈, `AppData`, `Local`, 앱 폴더다. 예:
>     - 홈 폴더에서 임시 파일을 쓰고 rename으로 저장하는 프로그램은 그동안 저장이 실패한다(설정 파일의 원자적 저장이 흔히 이 방식이다).
>     - 결정 2가 같은 앱 데이터 폴더에 둘 설정·UI 상태 파일을 rename으로 저장하면 hbstudio 자신의 저장도 실패한다.
>   - 그 시간
>     - `prepare`·`collect`는 첨부 수와 한도로 짧다.
>     - `cleanup`은 에이전트가 만든 트리 전체를 `remove_dir_all`로 지우는 동안이다. 트리의 크기에 한도가 없으므로 그만큼 길어진다.
>   - 접점 문서 7절은 조상 handle을 잡는 것만 적고, 다른 프로그램의 rename이 막힌다는 것은 적지 않는다. 8절에도 없다.
> - 단위 시험 `directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes`는 조상 자체의 rename이 막히는 것만 확인한다. 조상 안으로의 rename이 막히는 것은 의도된 동작인지 문서와 시험 어디에도 없다.

리뷰어의 탐침이다(review worktree의 임시 단위 시험. 리뷰 "탐침" 절의 표 그대로).

> | # | 입력 | 결과 |
> |---|---|---|
> | P1 | `target\…\a\b\ws`에 `DirectoryGuard`를 잡은 채, 같은 프로세스의 다른 handle로 파일 조작 | rename: `other\f1 → a\f1`, `other\f2 → b\f2`, `a\x → a\y`, `other\f4 → base\f4`가 모두 **OS 오류 32(ERROR_SHARING_VIOLATION)**. 조상 밖 폴더 안의 rename, 조상 안의 파일 만들기·지우기·폴더 만들기는 성공. guard를 놓으면 같은 rename이 성공 |
> | P2 | 같은 guard를 잡은 채 **다른 프로세스**(PowerShell `Move-Item`)가 `other\f.tmp → a\f.txt` | 실패("다른 프로세스에서 사용 중"). guard를 놓으면 성공 |
> | P3 | 같은 프로세스에서 `share_mode(0)`로 파일을 연 채, 다른 열기 옵션으로 다시 열기 | std 기본 읽기: 32. `share_mode(1)`만: 32. `REPARSE`만: 32. **`BACKUP_SEMANTICS`가 있으면(모듈의 `open_entry`와 같은 옵션 포함) 열리고 3바이트가 읽힘.** 모듈의 `read_result`도 `Ok(3)` |

## 함께 고칠 것 (경미. 같은 파일이고 작아서 이 회차에 넣는다)

> F3 [경미] `crates/hbs_agent/tests/workspace_safety.rs` `marker_copy_to_different_folder_is_not_ownership`와 `owned`의 내용 비교.
> - 어긴 요구: 시험 규칙(동작이 깨지면 실패해야 한다). 수용 기준 9와 관련된다.
> - 실패 방식
>   - 표시 내용의 비교(`actual != expected`)를 끈 변이 A2에서 hbs_agent의 시험이 모두 통과한다(기준선의 F1 실패 제외).
>   - 복사 시험은 표시를 `outside`(7자)로 옮기고, 원래 루트는 `workspace`(9자)다. 그래서 앞의 길이 비교만으로 거절된다.
>   - 같은 길이의 다른 폴더로 복사한 표시를 내용으로 거절하는 것은 시험이 고정하지 않는다. 지금의 코드는 그것을 거절한다(코드 읽기).

## 매니저 결정

1. **결과 파일을 읽은 결과는 실행 권한에 따라 갈리지 않는다(F1).**
   - 다른 handle이 배타로 잡고 있는 결과 파일은 관리자 권한(High 무결성)에서도 보통 권한에서도 "읽지 못함"이고, 원인이 원문으로 붙는다(수용 기준 3 그대로).
   - 남의 잠금을 넘어 읽은 내용으로 "변경 없음"이나 "변경 제안"을 내지 않는다.
   - 같은 종류의 갈림이 이 모듈의 다른 자리(첨부 자리의 종류 판정, 새 항목 열거, 표시 확인, 정리)에도 있는지 네가 확인하고 결과를 보고서에 적는다.
2. **이 모듈은 작업공간 폴더 밖에서 다른 프로세스의 파일 작업을 막지 않는다(F2).**
   - 준비, 거두기, 정리가 도는 동안에도, 작업공간 루트의 조상 폴더들 안에서 다른 프로세스가 다른 항목을 만들고, 지우고, 이름을 바꾸고, 그 안으로 옮겨 넣는 일이 성공해야 한다. 리뷰의 탐침 P1과 P2에서 실패한 조작이 모두 성공해야 한다.
   - 받아들이는 것은 둘이다. 작업공간 루트 폴더 자체와 그것을 품은 조상 폴더 자체를 옮기거나 지우거나 이름을 바꾸는 일이 그동안 막히는 것(열린 항목이 든 폴더에서 Windows가 보통 그렇게 한다). 작업공간 루트 안쪽의 작업이 그동안 막히는 것(설명 문서에 적는다).
   - 정리가 큰 트리를 지우는 동안에도 같다. 걸리는 시간에 한도가 없는 일을 하는 동안 밖의 작업을 막는 것은 받아들이지 않는다.
   - 지켜야 할 것은 그대로다: 링크를 따라가지 않는다, 표시가 없는 폴더를 지우지 않는다, 루트나 조상이 링크로 바뀐 너머에 쓰거나 지우지 않는다(수용 기준 2, 9, 10과 그 시험들).
   - 두 요구(밖을 막지 않는다, 바뀐 경로 너머에 쓰거나 지우지 않는다)를 함께 만족하는 방법은 네가 정한다. 함께 만족할 수 없는 자리가 있으면 구현으로 한쪽을 고르지 말고 멈춘다. 어느 보장이 어느 영향과 맞바뀌는지와 선택지를 보고서에 적고 `status: blocked`로 보고한다. 매니저가 정한다.
3. **실행 맥락.** 리뷰어와 매니저의 세션은 관리자 권한(High 무결성)으로 돈다. r2의 gate는 그 맥락에서 다시 돌고, 병합 뒤 main의 gate도 그렇다.
   - 네 세션의 맥락(관리자 여부와 무결성 수준)을 보고서에 적는다. 확인은 `whoami /groups`의 Mandatory Label 줄처럼 자기 프로세스의 정보로만 한다.
   - 권한 상승을 시도하지 않는다(`runas`, `Start-Process -Verb RunAs` 등). 사용자의 화면에 승인 창이 뜨고 입력이 필요하다.
   - 네 세션에서 F1을 재현할 수 없으면 재현하지 못했다고 적는다. 그리고 고친 뒤의 동작이 권한에 따라 갈리지 않는다고 보는 근거를 적는다.

## 기각하거나 보류한 것과 이유

- 기각한 것은 없다.
- F1의 덧붙임(그 시험이 실패하면 시험 폴더가 `target\t033-tests` 아래에 남는다)은 결함으로 보지 않는다. 실패한 시험의 흔적이고 `target\` 아래다. 바꾸지 않아도 된다.
- 리뷰 "확인하지 못한 것"의 둘째(관리자로 실행된 에이전트가 이 모듈의 고정을 넘을 수 있는지)를 막는 일은 이 회차의 요구가 아니다. 설명 문서의 "보장하지 않는 것"에 아는 만큼만 적는다. 확인하지 못한 것은 "확인하지 못함"으로 적는다.

## 범위

- 위 결함 셋과 매니저 결정. 그 밖의 변경은 하지 않는다. 공개 표면을 바꾸면 보고서 "접점" 절에 전과 후로 적는다.
- 시험으로 고정할 것(기대값은 손으로 정한다)
  - 결정 1: 다른 handle이 배타로 잡은 결과 파일이 "읽지 못함"으로 나온다. 지금의 그 시험이 관리자 권한에서도 통과해야 한다.
  - 결정 2: 준비, 거두기, 정리 각각이 도는 동안 작업공간 루트의 조상 폴더 안으로 옮겨 넣기와 그 안에서의 이름 바꾸기가 성공한다. 이 요구가 깨지면 실패하는 시험이어야 한다.
  - F3: 이름 길이가 같은 다른 폴더로 복사한 표시가 내용 비교로 거절된다. 내용 비교를 끄면 실패해야 한다.
  - 수용 기준 9와 10의 기존 시험(junction, 표시의 변조, 루트 바꿔치기, hardlink, 실제 잠금)은 그대로 통과해야 한다. 기대값을 약하게 고치지 않는다. 고쳐야 하는 시험이 있으면 무엇을 왜 고쳤는지 보고서에 적는다.
- 시험이 만드는 폴더와 링크는 지금처럼 자기 worktree의 `target\` 아래에만 둔다. 조상 폴더 안의 조작을 시험할 때도 `target\` 아래에 시험이 만든 폴더들 안에서만 한다. `target\` 폴더 자체, worktree 루트, `D:\hbstudio-wt`, 드라이브 루트에서 파일을 만들거나 옮기지 않는다.
- 설명 문서 `docs/interfaces/hbs_agent.md`가 고친 동작과 같아야 한다. 적을 것은 셋이다: 다른 handle의 잠금이 이 모듈의 읽기에 어떻게 작용하는지(F1), 이 모듈이 도는 동안 다른 프로그램에 주는 영향(F2. 작업공간 밖과 안을 나눠서), 보장하지 않는 것.
- 수정 가능 경로와 그 밖의 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md`)와 같다. 새 의존은 없다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T033-agent-workspace\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음". 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 보고서에 더 적을 것
  - 네 세션의 실행 맥락(결정 3)
  - 권한에 따라 갈릴 수 있는 다른 자리를 확인한 결과(결정 1)
  - 결정 2의 두 요구를 함께 만족한 방법과 남는 위험
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T033-agent-workspace\brief.md`
- 창의 마지막 줄: `REPORT T033 r2 <커밋> gate=PASS|FAIL`
