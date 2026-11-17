# T051 r1 리뷰
- task: T051-project-files-followup | round: 1 | reviewed_commit: 027f2a91aa2170b149fddd2b9ceee7581c2041e5
- main_at_review: d9a11143013e6e683b0fd412a148f39586260e1b | merge_tree: 3f5f6a1e840f6cb49b0b6d8e7e5c42998cba6899
- gate_on_merge: PASS(2회차. 1회차는 이 작업이 바꾸지 않은 시험 하나에서 FAIL, 관찰 1) | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- 작업의 기준 커밋은 e6740dbc다. 요청받은 main d9a1114에 detached로 서서 027f2a9를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 3f5f6a1e840f6cb49b0b6d8e7e5c42998cba6899다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(High, 백업·복원 권한이 꺼진 맥락).
  - 1회차(12:32:46~12:33:27): FAIL. `hbs_hilbench`의 `inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates`가 작업자 종료 코드 101로 끝났고 문구가 없었다. 관찰 1에 적었다.
  - 2회차(12:34:37~12:36:06, 같은 트리): PASS. 시험 결과 줄 505개가 모두 ok, 합계 505 passed, FAILED 0이다.
- 판정 직전에도 main은 d9a1114 그대로였다.
- 바뀐 경로는 다섯이고 모두 수정 가능 경로 안이다.
  - 제품: `crates/hbs_project/src/windows.rs`
  - 시험: `src/windows/tests.rs`, 새 `src/windows/tests/followup.rs`, 새 `tests/delete-acl.ps1`
  - 문서: `docs/interfaces/hbs_project.md`(허용된 보호 경로)
  - 매니페스트와 lock은 바뀌지 않았다.
- `tests/delete-acl.ps1`의 바이트: 비 ASCII 0, CR 0, BOM 없음(AGENTS 5절).

### 두 실행 맥락(WU-10)

| 맥락 | 백업·복원 권한 | `hbs_project` 시험 |
|---|---|---|
| PowerShell 도구 직접(gate 2회차) | 사용 안 함 | 21개 통과 |
| Git Bash → `powershell.exe -NoProfile` | `whoami /priv`가 둘 다 "사용" | `cargo test --locked -j 4 --no-fail-fast -p hbs_project -- --nocapture` 21 passed |

- 긴 경로 시험이 출력한 관측은 두 맥락에서 같았다. 보고서와 문서의 표와도 같다.
  - 250 일반: 목록 ok, 저장은 `set temporary attributes` 코드 3
  - 280 일반: 목록 `enumerate` 코드 3, 읽기 ok, 저장 코드 3
  - 250·280 확장 경로: 모두 ok
- 끝난 뒤 review worktree `target` 아래의 `t038-files-*` 폴더는 0개였다.

### 구현을 읽기 전에 문서에서 센 기대(TS-5)

지시서의 결정 1~5에서 아래를 먼저 적었다.
- **읽기 쪽(열기, 감지, 저장의 확인 읽기).** 읽기 접근만 요청하고 공유는 셋 다 허용한다.
  - 다른 handle이 공유 1(READ)이나 3(READ|WRITE)로 열고 있을 때: 읽기 성공, 감지는 "읽지 못함"이 아님, 저장은 원인이 보이는 실패, 원본 그대로, 곁 파일 없음.
  - 공유 0: 셋 다 코드 32와 메시지가 있는 실패다.
- **ACL.** 파일 DELETE와 부모 FILE_DELETE_CHILD를 함께 거부한 상태: 읽기 성공, 저장은 원인이 보이는 실패(접근 거부 5로 예상), 원본 그대로.
- **확인 읽기.** 바꾸기 직후 공유 1/3 handle: 저장됨. 공유 0: 실패이고 백업이 남으며 그 자리가 보인다.
- **루트 폴더.** 루트 junction이면 대상의 목록이 나온다. 안의 junction은 따라가지 않는다. 루트가 파일이면 종류가 담긴 오류, 대상 없는 링크이면 코드와 메시지가 담긴 오류다.
- **긴 경로.** 성공하거나, 원인이 보이는 실패이고 원본과 이웃이 그대로다. panic하지 않는다.
- **기존 시험.** 기대가 바뀌는 것은 V9의 둘과, 매니저가 허용한 루트 링크 거절 단정뿐이다.

구현과 시험의 기대가 이것과 같았다.

### 질문: 기존 시험의 기대가 그 밖에 바뀌지 않았는가

`src/windows/tests.rs`의 diff를 처음부터 끝까지 읽었다. 기대가 바뀐 곳은 정확히 셋이다.

| 시험 | 바뀐 것 | 허용 |
|---|---|---|
| `exclusive_and_deny_delete_locks_…` → `sharing_controls_reads_but_deny_delete_still_prevents_save_without_side_files` | 공유 3의 읽기와 감지가 실패에서 성공으로 바뀌었고, 공유 1이 더해졌다. 공유 0의 읽기·감지 실패와, 모든 공유의 저장 실패(32), 원본, 정리, 곁 파일 없음은 그대로다 | V9 |
| `post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning` | AfterReplace 때 잡는 handle의 공유가 1에서 0으로 바뀌었다. BeforeBackupCleanup의 공유 1과 경고 기대는 그대로다 | V9 |
| `listing_is_sorted_bounded_lossless_and_never_follows_junctions` | `list_directory(linked).is_err()`가 목록 성공(`never-enumerated.csv` 하나)으로 바뀌었다. 정렬, 한도, 이름, 속성, 안의 링크를 따라가지 않음, 바깥 파일의 바이트는 그대로다 | 매니저 판단(결정 3) |

그 밖의 변경:
- `run_peer`를 `run_script`로 일반화했다. 같은 `peer.ps1`과 같은 인자, 10초 상한, 창 없음 그대로이고, 단정의 문구만 달라졌다.
- 새 도우미 `assert_io_code`는 코드에 더해 메시지, 작업, 경로가 비어 있지 않음을 단정한다. 기대를 늘린 것이지 줄인 것이 아니다.

### 질문: 결정 1의 접근 구분이 실제로 그러한가

- **읽기.** `read_handle`은 `access_mode(READ)`, `share_mode(SHARE_ALL)`, 백업 의도 없음이다(`windows.rs:321-330`).
  - 열기, 감지, 저장 전 비교, 바꾸기 뒤 확인 읽기, 정리의 ID 확인이 모두 이것을 쓴다(`:335`, `:557`).
  - 정리의 삭제는 handle을 닫은 뒤 `fs::remove_file`로 한다. 그래서 DELETE 접근을 쥔 handle이 필요 없다.
- **저장의 교체 접근 검사.** `writable`(`:473` 이하)에 READ|DELETE 열기를 더하고 바로 닫는다. 이 함수는 임시를 쓰기 전(`:582`)과 바꾸기 직전(`:645`)의 두 곳에서 불린다.
  - 바꾸기 직전 검사가 실패해도 `replace`의 오류이므로 임시가 정리된다(`:608-621`).
- **탐침 P1.** 임시를 쓰는 동안(`Stage::TemporaryFlushed`) 다른 handle이 공유 1/3으로 대상을 잡게 하는 시험을 잠시 넣었다. 저장은 `check replacement access` 코드 32로 실패했다. 정리 오류 0, 원본 그대로, 곁 파일이 없었다. 기존 시험에는 이 순간을 보는 것이 없다.
- 일반 파일의 내용 열기에 `FILE_FLAG_BACKUP_SEMANTICS`를 쓰지 않는다. 그래서 백업 권한이 켜진 맥락에서도 ACL 거부가 그대로 적용된다(위 두 맥락의 결과가 같음).

### 질문: ACL 시험이 시험 폴더 안에서만 바꾸고 되돌리는가

- **바꾸는 것.** `tests/delete-acl.ps1`이 바꾸는 것은 `<Root>\parent`의 DACL과 `<Root>\parent\<파일>`의 DACL, 둘뿐이다.
  - 바꾸기 전 DACL을 SDDL(Access 부분만)로 `<Root>` 안의 두 파일에 저장한다.
  - 거부 규칙은 Everyone에 대한 것이다. 파일에는 Delete, 부모에는 DeleteSubdirectoriesAndFiles를 건다. 상속 플래그가 없어서 다른 항목으로 번지지 않는다.
- **Root가 가리키는 곳.** `Tree::new`가 worktree `target` 아래에 새로 배타적으로 만든 폴더다. `Tree::drop`도 root가 `target` 안인지를 단정한다.
- **되돌리기.** `AclGuard`가 Drop에서 `Restore`를 돌린다. 시험은 되돌린 뒤 실제 `fs::remove_file`이 성공함을 단정한다.
- **fixture 확인.** 시험이 거부 상태를 독립적으로 확인한다. std 읽기는 성공하고, DELETE 열기는 실제로 코드 5다.
- **결과.** 저장은 코드 5의 실패이고, 원본 그대로, 정리 오류 0, 곁 파일이 없다.
- **흠 하나.** 되돌리기 guard가 되감기 중에도 panic할 수 있다(F1).

### 질문: 루트 junction의 목록, 그 안의 링크를 따라가지 않음

- **코드.** `list_directory`는 루트의 항목 종류가 Junction이나 SymbolicLink일 때만 `fs::metadata`로 대상을 따라가 폴더인지 확인한다. 열거는 기존 검색 자료의 reparse 정보로 분류하고 따라 내려가지 않는다.
- **시험.** `selected_junction_root_preserves_listing_contract_and_rejects_missing_target`가 다음을 본다.
  - 반환 경로가 고른 루트 그대로다.
  - 순서는 UTF-16 단위 오름차순이다. 짝 없는 surrogate가 든 이름은 맨 끝이다.
  - 숨김·시스템, 작은 한도의 truncated, 같은 결과의 반복
  - 안의 junction은 항목(`EntryKind::Junction`)으로만 나오고 바깥 파일 이름이 없다.
  - 루트가 파일이면 `NotFile(File)`이고, 대상이 지워진 junction이면 코드 2|3과 메시지, 경로가 담긴 오류다.
- **변이 V4.** 루트 링크를 다시 거절하게 하면 이 시험과 기존 목록 시험이 잡는다.

### 질문: 정리 단계 틈의 문서, 긴 경로 결과

- **정리 단계의 틈.** 문서 6절 "보장하지 않는 것"에 새 항목이 있다. 4절의 실패 정리 문장도 "확인 시점에"로 고쳐 6절을 가리킨다.
  - 조건: ID 확인 handle을 닫은 뒤 경로로 지우는 사이에, 바깥 프로그램이 정확히 그 이름에 자기 파일을 놓는다.
  - 결과: 그 파일이 지워질 수 있다.
  - 이유: 결정 4. GUID가 든 정확한 이름을 짧은 틈에 쓰기는 일부러 하지 않으면 어렵다.
  - 임시 생성 직후 ID 조회가 실패한 갈래의 같은 한계도 적었다.
- **긴 경로.** 문서 8절의 표가 위 두 맥락의 관측과 같다. 이 PC의 관측이라고 적었고, 일반 규칙으로 쓰지 않았다(지시서의 추측 금지).
  - 시험은 결정 5대로 목록과 저장의 "성공 또는 원인이 보이는 실패"를 허용한다.
  - 성공이면 내용과 목록, 실패면 원본을 확인하고, 모든 경우에 이웃 파일과 폴더의 항목 수(2)를 단정한다.
  - 읽기는 네 경우 모두 성공으로 고정했다.
- **`interfaces.md` 4.2와의 충돌.** 4.2는 모델 계층의 상태·revision·저장 실패 원칙만 적는다. 이 작업의 접근, 루트 링크, 긴 경로와 부딪히는 문장은 없다.

### 질문: 다른 프로그램을 막지 않음(T038 수용 기준 11)

- `concurrent_peer_moves_work_during_each_operation_and_all_handles_close`가 두 맥락 모두에서 통과했다.
- 읽기 handle은 공유 셋을 모두 허용하고 DELETE를 요청하지 않는다. 교체 접근 검사의 handle은 열자마자 닫는다.

### 변이와 탐침

하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_project -- --nocapture`로 돌렸다. PowerShell에서 직접 돌렸고, 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록(`target\zz-t051-*.log`)은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| V1 | 읽기 handle이 다시 READ\|DELETE를 요청 | 잡힘(3개): 공유 시험, 확인 읽기 저장됨 시험, ACL 시험 |
| V2 | `writable`의 교체 접근 검사를 없앰(+ 탐침 P1) | 살아남음. 관찰 2 |
| V4 | 루트 링크를 다시 거절 | 잡힘(2개): 루트 junction 시험, 기존 목록 시험 |
| P1 | 임시를 쓰는 동안 공유 1/3 handle(실제 코드) | 통과: `check replacement access` 코드 32, 정리 오류 0, 곁 파일 없음 |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 지우기 공유 없는 handle(공유 1·3) | 확인됨 | 공유 시험. 읽기 바이트 같음, 감지 Unchanged, 저장 32와 메시지·작업·경로, 원본, 곁 파일 없음. V1 |
| 2 공유 없는 handle(0) | 확인됨 | 같은 시험. 읽기·감지·저장 모두 32와 메시지 |
| 3 읽을 수 있지만 지울 권한 없음(P3b) | 확인됨 | ACL 시험. 시험 폴더 안의 두 DACL만 바꾸고 되돌린다. F1(경미) |
| 4 바꾸기 뒤 확인 읽기 | 확인됨 | 공유 1/3은 Saved와 새 바이트, 백업 없음. 공유 0은 32와 백업 위치, 옛 원문 |
| 5 루트 junction | 확인됨 | 위 질문. V4 |
| 6 긴 경로 | 확인됨 | 250/280 × 일반/확장. 두 맥락의 관측이 같다 |
| 7 설명 문서 | 확인됨 | 2·3·4·6·8절. 4.2와 어긋나는 문장 없음 |
| 8 T038 기준 11과 기존 시험 | 확인됨 | 기대 변경은 셋이다. 둘은 V9, 하나는 매니저 판단으로 허용 |
| 9 매니페스트·lock, gate | 확인됨 | 변경 없음. gate 2회차 PASS |

## 결함

### F1 [경미] ACL 되돌리기 guard가 되감기 중에도 panic할 수 있다

- **위치.** `crates/hbs_project/src/windows/tests/followup.rs`의 `impl Drop for AclGuard`. 이것이 `run_script`(`src/windows/tests.rs:631` 이하)를 부르고, `run_script`는 `.spawn().unwrap()`, 10초 상한의 `assert_eq!`, 성공 `assert!`를 가진다.
- **어긴 요구.** 같은 파일의 `Tree::drop`(`tests.rs:107-117`)은 `std::thread::panicking()`이면 panic하지 않고 기록만 남긴다. guard는 그 규칙을 따르지 않는다. T056이 다룬 것과 같은 꼴의 위험이다.
- **실패 방식.**
  - 상태: ACL 시험의 단정이 실패해 되감기가 시작되고, 그 사이 `Restore` 실행이 실패한다(PowerShell이 뜨지 않음, 10초 초과, 0이 아닌 종료).
  - 관찰: Drop 안에서 두 번째 panic이 나 시험 실행 파일 전체가 중단된다. 다른 시험의 결과가 사라지고 Windows 오류 보고가 뜰 수 있다.
  - 기대: 처음의 단정 실패가 그대로 보고된다. 되돌리기 실패는 원인과 함께 기록된다.
  - 이번 실행에서는 일어나지 않았다. 일부러 재현하지 않았다(중단 경로).

## 이전 결함의 상태

이 작업은 T038 r2 리뷰의 항목을 이어받았다.

| T038 r2 항목 | 상태 | 근거 |
|---|---|---|
| 지시서의 문제 1 / 관찰 3(읽기의 DELETE 접근, 탐침 P1a·P1b·P3b) | 해결 | 수용 기준 1·3·4 |
| 관찰 2(루트 junction 거절) | 해결 | 수용 기준 5 |
| F1(정리 단계의 틈이 문서에 없음) | 해결 | 문서 6절 |
| 확인하지 못한 것(긴 경로) | 해결 | 수용 기준 6 |

## 지시서의 문제

1. **"기대를 바꾼 기존 시험은 V9의 둘뿐"과 결정 3의 충돌.** 기존 목록 시험이 루트 junction의 거절을 단정하고 있어, 결정 3을 따르면 그 단정이 바뀔 수밖에 없다. 개발자가 보고서에 밝혔고, 매니저가 허용했다. 그 밖의 기대는 바뀌지 않았다(위 질문).

## 관찰(결함 아님)

1. **gate 1회차의 실패는 T056 이전 감독의 알려진 꼴이다.**
   - `hbs_hilbench`의 `inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates`가 101로 끝났고, 기록에는 `waiting at …` 줄과 backtrace 안내만 있고 단정 문구가 없었다.
   - 조사 노트(`notes\crash-c0000409.md`)의 사슬과 같은 꼴이다. 이 시험 병합 트리에는 T056이 들어 있지 않다.
   - 이 작업은 `hbs_hilbench`를 건드리지 않았고, 같은 트리의 2회차 gate에서 통과했다.
2. **교체 접근 검사는 관찰되는 결과로는 가를 수 없다**(V2).
   - 검사를 없애도 모든 시험과 탐침 P1이 통과한다. `ReplaceFileW` 자체가 같은 원인으로 실패하기 때문이다: 공유 1/3이면 `replace`의 32, ACL이면 5. 임시도 정리된다.
   - 검사가 주는 것은 임시를 만들기 전에 더 일찍 실패하는 것뿐이다. 결정 1("바꾸기 전에 바꿀 수 있는지 확인")을 따른 설계이고, 수용 기준이 요구하는 결과는 어느 쪽이든 같다.
3. **폴더 symbolic link와 "파일을 가리키는 루트 링크"는 시험되지 않았다.** 폴더 symlink는 권한이 필요해 지시서가 junction으로 대신하게 했다. 루트 링크가 파일을 가리키는 경우는 코드상 `NotFile` 오류다(`windows.rs`의 `!target.is_dir()` 갈래). 시험으로 만들지는 않았다.

## 확인하지 못한 것과 이유

- 폴더 symbolic link를 루트로 쓴 경우: 만들 권한이 필요하다(관찰 3).
- F1의 이중 panic 경로: 일부러 일으키지 않았다.
- 긴 경로의 다른 Windows 설정(긴 경로를 켠 시스템 등): 이 PC 하나의 관측이다. 문서도 그렇게 적었다.
- 실제 창에서의 동작, 실제 hilbench·에이전트: 이 작업과 관계없다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 3f5f6a1e, `-ChangeBase d9a11143013e6e683b0fd412a148f39586260e1b`다.

1회차(12:32:46~12:33:27, FAIL). 실패 부분만 옮긴다:

```text
test inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates ... FAILED
---- inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates stdout ----
thread 'inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates' (7340) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:203:5:
waiting for test inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates (all peer replies/events and cleanup), limit=30s, elapsed=361.7446ms: Ok(Ok(Exit { code: Some(101) }))
waiting at crates\hbs_hilbench\src\inspect_tests.rs:154:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.65s
error: test failed, to rerun pass `-p hbs_hilbench --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

2회차(12:34:37~12:36:06, PASS). 시험 줄은 줄였다(시험 결과 줄 505개 모두 ok, 합계 505 passed, FAILED 0):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T051-project-files-followup\brief.md; change-base=d9a11143013e6e683b0fd412a148f39586260e1b
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
