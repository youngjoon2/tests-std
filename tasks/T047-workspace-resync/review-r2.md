# T047 r2 리뷰
- task: T047-workspace-resync | round: 2 | reviewed_commit: d738b9c1541bfe1067705036832dcc281509fb54
- main_at_review: 24a91c933a45c0d0bda9f70a9f7bd192c13d132e | merge_tree: 19ed1067c90178ccb8afdf592d3310e16ee8461b
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

이 작업의 첫 리뷰다. r1은 구현 전의 막힘 보고였다. 기준은 지시서(`brief.md`)와 결정 전달 `fix-r2.md`(결정 12~16, 수용 기준 19·20)다.

## 수행한 검증

### 시험 병합과 gate

- 처음 시험 병합은 요청의 main e6740db 위에서 했다(트리 499a8792).
  - 그 트리의 첫 gate(main 사본, 10:42:03~10:43:06)는 tests 단계에서 실패했다. T047과 무관한 `hbs_hilbench`의 `job_tests::abandoning_pending_job_calls_sends_no_cancellation_or_retry`에서, T040 감독의 작업자가 0.69초 만에 종료 코드 101로 끝났다(관찰 3).
  - 같은 트리로 다시 돌린 gate(10:43:33~10:45:11)는 PASS였다.
- 판정 직전에 main이 24a91c9(T045)로 움직였다. 그래서 그 위에서 다시 시험 병합했다. 충돌은 없고 트리는 19ed1067이다.
  - T045는 `crates/hbs_plan`과 그 접점 문서만 바꾸었다.
  - 그 위의 gate(main 사본)는 아래 "gate 출력"이다.
- 바뀐 경로 10개는 지시서의 수정 가능 경로 안이다(`crates/hbs_agent/**`, `docs/interfaces/hbs_agent.md`). 매니페스트와 lock은 바뀌지 않았다.
- 실행 맥락
  - gate와 변이는 PowerShell 도구 직접 실행이다(High, SeBackupPrivilege·SeRestorePrivilege Disabled).
  - 두 번째 맥락은 Git Bash에서 띄운 `powershell.exe`다(두 권한 "사용", 아래).

### 구현을 읽기 전에 지시서에서 세운 기대

- **결정 2의 셋**: 밖에 쓰지 않는다, 밖을 지우지 않는다, 밖의 내용을 내지 않는다. 시작 때 이미 있는 어떤 객체에도 데이터를 쓰지 않는 것이 가장 단순한 길이다. 쓰기는 새로 만든 객체에만, 지우기는 확인한 그 객체에만 해야 한다.
- **고정의 공유 조건**
  - 지울 객체를 고정한 handle이 지우기 공유(FILE_SHARE_DELETE)를 허용하면 안 된다. 허용하면, 확인한 뒤 에이전트가 그 객체를 작업공간 밖으로 옮길 수 있다(같은 볼륨). 그러면 이 모듈이 handle로 지운 것이 밖의 파일이 된다.
  - 쓰기 공유를 막지 않으면 확인 뒤 내용이 바뀔 수 있다. 다만 내용은 쓰지 않으므로 이것은 덜 중요하다.
- **ID 비교**: 확인한 객체의 참조를 비교가 끝날 때까지 쥐고 있어야 같은 file ID가 다른 객체에 재사용되지 않는다.
- **새 파일**: 반드시 "이미 있으면 실패"(FILE_CREATE)로 만든다. 열거나 덮는 갈래(FILE_OPEN_IF)가 있으면 그 사이에 놓인 밖의 hardlink에 쓴다.
- **이름**: 붙인 이름이 여러 구성요소면, 중간 폴더의 junction을 따라 밖에 쓰는 길이 생긴다. 그래서 이름 규칙을 먼저 확인했다.
  - 결과: `valid_name`이 `/`와 `\`를 거절하므로 이름은 구성요소 하나뿐이다.
  - 모든 열기와 만들기는 루트 handle 아래의 단일 이름이고 `FILE_OPEN_REPARSE_POINT`다.
- **결정 10의 범위**: "그 파일을 지우거나 바꾸지 않는다"는 그 호출에만 한정되지 않는다. 거절한 이름을 이 모듈의 소유로 기록하면, 다음 턴의 정리(결정 4)가 그 파일을 지운다. 그러니 소유 이력에 넣지 않아야 한다.

### 구현 대조(질문 1·3)

- 순서는 `remove_slot`(`resync.rs:123-167`)이다.
  1. 속성만 여는 handle(공유 모두 허용)로 종류를 본다.
  2. 일반 폴더는 `Directory`, 그 밖의 것은 `Other`, 새 이름의 일반 파일·hardlink는 `Occupied`다.
  3. 같은 이름을 DELETE·READ_DATA·READ_ATTRIBUTES와 공유 READ만으로 다시 연다(`pin_entry`, `windows.rs`).
  4. 두 handle의 file ID와 종류가 같아야 한다. 첫 handle은 비교 뒤에 놓는다.
  5. 고정한 handle의 종류를 다시 확인한다.
  6. 그 handle에 `SetFileInformationByHandle(FileDispositionInfo)`를 건다.
  7. 닫은 뒤 같은 이름을 다시 본다.
  - 기대와 같다. 고정 중에는 이름 바꾸기와 지우기가 공유 위반이 된다. 그래서 고정한 객체를 밖으로 옮길 수 없다(변이 V4가 이것을 확인).
- 새 파일은 루트 handle 아래 `NtCreateFile(FILE_CREATE)`다(`create_file`). 시작 때 있던 파일을 쓰기로 여는 갈래가 없다. 앞 턴 파일에 바깥 hardlink가 붙어 있어도 이름만 지우고 새 파일을 만든다(결정 13, 수용 기준 20의 시험).
- **질문 3: resync 루트의 WRITE 공유**
  - `prepare`·`collect`·`cleanup`은 그대로 `DirectoryGuard::acquire(root, cleanup)`이다. 이것은 `acquire_with_root_sharing(root, cleanup, false)`라 루트의 공유 인자가 `is_root && !false = is_root`로 전과 같다.
  - resync만 루트를 READ·WRITE 공유로 연다. DELETE 공유는 없다. 그래서 루트의 이름 바꾸기와 지우기는 여전히 막힌다.
  - 검증한 소유 표시 handle을 호출 내내 쥐어서, 루트가 비지 않으므로 루트를 reparse point로 바꿀 수도 없다.
  - 결정 2의 근거는 루트의 잠금이 아니라 항목마다의 고정·비교·handle 삭제·FILE_CREATE다. 그래서 루트 공유를 넓힌 것이 결정 2를 약하게 하지 않는다고 본다. 아래 변이 V1~V4가 그 각 고리를 시험이 잡는다는 것을 보인다.
- 근거 문서
  - 더한 API는 `SetFileInformationByHandle` 하나다. unsafe 위에 전제가 있고, API·`FILE_DISPOSITION_INFO`·MS-FSA 2.1.5.15.3과 2.1.5.5의 링크가 소스와 문서 10.3절에 있다.
  - `FILE_DISPOSITION_INFO`를 1바이트 BOOLEAN으로 넘기는 것은 공식 구조체 정의와 같다.

### 변이 시험(질문 2)

- 변이는 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_agent`를 돌렸다. PowerShell 직접 실행이고, 끝마다 원래 바이트로 되돌렸다.
- 끊길 때까지의 상한은 300초였고, 끊긴 실행은 없었다.
- 변이가 남긴 `target\t047-*` 시험 폴더는 링크를 따라가지 않고 지웠다. 끝난 뒤 `git status --porcelain`은 비어 있다.
- 개발자의 K1~K3은 V1~V3과 같은 자리다.

| # | 변이 | 결과 | 잡은 시험 |
|---|---|---|---|
| V1 | 확인한 handle과 고정한 handle의 file ID 비교를 없앰(종류 비교는 남김). K1 | 잡힘 | `resync_check_use_swaps_are_rejected_without_touching_outside` |
| V2 | `FILE_CREATE`를 `FILE_OPEN_IF` 값으로 바꿈. K2 | 잡힘 | 같은 시험(밖 sentinel의 바이트) |
| V3 | 고정 뒤 삭제 직전의 종류 재확인을 없앰. K3 | 잡힘 | `resync_junction_cleared_after_pinning_is_reported_and_preserved` |
| V4 | 고정 handle이 지우기 공유도 허용 | 잡힘 | `resync_pinned_names_cannot_be_replaced_during_use`(고정 중 지우기·이름 바꾸기가 실패해야 함) |
| V5 | 삭제 뒤 같은 이름의 재확인을 무시(늘 성공) | **살아남음** | 없음(관찰 1) |
| V6 | 실패한 문서도 다음 수집의 기준본으로 남김 | 잡힘(5개) | 공개 fixture, AC14 시험 둘, 경쟁 시험, 자리 종류 시험 |
| V7 | 새 이름의 일반 파일(Occupied)을 지우고 진행 | 잡힘(3개) | 자리 종류 시험, 임의 입력 시험, 공개 fixture |
| V8 | Occupied로 거절한 이름도 소유 이력에 넣음(`if replace \|\| created` → `if true`) | **살아남음** | 없음(F1) |
| V9 | 일반 폴더를 거절하지 않고 진행 | 잡힘(4개) | 정리·자리 종류·임의 입력 시험 |
| V10 | 제거에 실패한 이전 이름을 이력에서 뺌 | 잡힘 | `resync_retire_links_folders_and_failed_baseline_recovery` |

- 수용 기준 11의 시험은 확인과 조작 사이를 묶지 않은 구현에서 실패한다. ID 비교를 뺀 경우(V1), 덮는 생성(V2), 재확인을 뺀 경우(V3), 고정을 느슨하게 한 경우(V4) 모두다.

**V8의 결과 탐침.** 커밋하지 않는 통합 시험 하나를 임시로 두고, 공개 표면만으로 두 턴을 돌렸다. 시험 파일과 폴더는 끝에 지웠다.
- 순서: 빈 `prepare`. 에이전트 역할로 `agent.csv`(바이트 `agent bytes`)를 둔다. 그 이름의 문서로 `resync` → `Occupied`. 다음 턴 `resync(vec![])`.
- 원래 코드: 둘째 턴의 `retired`가 비어 있고, `agent.csv`가 `agent bytes` 그대로다.
- V8: 둘째 턴의 `retired`가 `[("agent.csv", Ok)]`이고, `agent.csv`가 없어졌다.

### 두 실행 맥락(질문 6, 수용 기준 13)

| 맥락 | 권한 | `cargo test -p hbs_agent` |
|---|---|---|
| PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | lib 38, acp 16, workspace_contract 14, workspace_resync 1, workspace_safety 13. 모두 ok |
| Git Bash에서 띄운 powershell.exe | 두 권한 "사용"(`whoami /priv /fo csv`의 셋째 칸) | 같은 수, 모두 ok |

- 결과가 갈리지 않는다. 배타 handle의 자리는 두 맥락 모두 문서별 원인 32다(`resync_retire_links_folders_and_failed_baseline_recovery`).
- 제품 코드는 일반 파일을 백업 의도로 열지 않는다. `open_relative`의 옵션은 `FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT`이고 `FILE_OPEN_FOR_BACKUP_INTENT`가 없다.
- T033 시험(`workspace_contract` 14, `workspace_safety` 13, 단위 시험)은 기대값을 바꾸지 않았다. 바뀐 것은 시험 helper 둘(`exercise_ancestor_files`, `reparse`)의 가시성뿐이다.

### 시험의 상한과 폴더(TS-11, TS-12)

- 다른 프로세스 시험(`resync_ancestors_allow_same_and_other_process_file_operations`)은 자기 시험 실행 파일을 창 없이 띄운다.
  - `WaitForSingleObject` 10초를 넘으면 자기 자식만 끝내고 거둔 뒤 실패한다.
  - 작업자가 실제로 들어갔다는 표지가 stdout에 없으면 실패한다("zero worker cases must fail").
- 시험 폴더는 `target\t047-<pid>-<번호>`이고 `create_dir`이 성공한 이름만 쓴다. 겹치면 다음 번호로 넘어가 기존 폴더를 열지 않는다.
- 성공하면 지우고, gate 뒤 남은 `t047-*`는 0개였다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 다시 맞춘 바이트와 새 기준 | 확인됨 | BOM, CRLF·LF 혼합, 끝 줄바꿈 없음, 한글·공백·BMP 밖 이름. 그 뒤 `collect`가 새 revision 기준(Unchanged/Proposal) |
| 2 더하기·빼기·이름 바꾸기 | 확인됨 | 문서별 결과와 `retired`의 결과 |
| 3 이름·겹침 검사 | 확인됨 | `validate_attachments`를 그대로 부르고, 거절 뒤 디스크와 값이 그대로 |
| 4 소유 표시·루트 | 확인됨 | 표시 없음·변조·링크, junction 루트, 교체 루트, 일시적 조상 junction |
| 5 다른 항목 그대로 | 확인됨 | 전후 목록과 바이트 대조 |
| 6~10 자리의 종류 | 확인됨 | hardlink(밖 바이트 그대로), 파일 symlink·junction(이름만 지움), 폴더(거절, 내용 그대로), 새 이름의 일반 파일(Occupied), 앞 턴 이름의 링크·폴더. V7·V9 |
| 11 도중에 바뀜 | 확인됨 | 세 시점과 세 꼴, 고정 뒤 간격. 묶지 않은 구현에서 실패(V1~V4) |
| 12 밖을 막지 않음 | 확인됨 | 같은 프로세스와 다른 프로세스의 조상 매트릭스, 두 시점 |
| 13 두 실행 맥락 | 확인됨 | 위 표 |
| 14 맞추지 못한 문서 | 확인됨 | 실패한 문서는 기준본이 없다. 다른 성공은 새 기준으로 수집. V6 |
| 15 panic 없음 | 확인됨 | 작은 결정적 임의 입력 80개 |
| 16 T033 시험 | 확인됨 | 기대값 변경 없음 |
| 17 매니페스트·lock, gate | 확인됨 | 바뀌지 않음, gate PASS |
| 18 설명 문서 | 확인됨 | 2절의 순서가 "대화 시작에 `prepare` 한 번, 턴마다 `resync`, 끝에 `cleanup`"이다. 10절(문서별 결과, 일부 실패 뒤의 상태, 자리별 처리, 동시 변경과 근거). 8절의 보장 밖(표시 위조와 관리자 프로세스는 T033부터 있고, 다시 맞춘 뒤의 변경을 더함). ACP 부분은 설정 2~5 한 문장만 |
| 19 결정 12의 문서 | 확인됨 | 8절 첫 항목: 조건, 결과, 이유, 공식 문서(CreateHardLinkW)와 이 PC의 관측의 구분 |
| 20 앞 턴의 바깥 이름 | 확인됨 | `resync_prior_turn_outward_alias_keeps_previous_bytes`: 바깥 이름은 앞 턴 바이트 그대로, 자리는 새 일반 파일, 그 뒤 안쪽 편집도 밖으로 번지지 않음 |

결정 10의 "그 파일을 지우거나 바꾸지 않는다"는 동작으로는 지켜진다(V8 탐침의 원래 코드). 그러나 그것을 고정하는 시험이 없다(F1).

매니저가 물은 것: 1 위 "구현 대조"와 V1·V2·V4. 2 V1~V3. 3 위 "질문 3". 4 기준 19·20. 5 기준 14와 V6. 6 위 표. 7 기준 18과 공개 fixture.
- 공개 fixture(`tests/workspace_resync.rs`)의 순서는 T046이 쓸 꼴이다: 빈 `prepare` → 턴마다 `resync`와 문서별·이전 이름 결과의 확인 → `collect` → `cleanup`.

## 결함

F1 [주요] `crates/hbs_agent/src/filesystem/resync_tests.rs`(새 이름의 Occupied를 보는 시험들)와 `resync.rs:92-97`. 어긴 요구: 지시서 결정 10("그 파일을 지우거나 바꾸지 않는다. 에이전트가 만든 내용이 사라지지 않게 한다"), 수용 기준 9, 설명 문서 10.2절("새 이름의 기존 일반 파일을 `Occupied`로 거절한 경우에는 이력에 넣지 않는다"), `reviewer.md` 6절의 "동작을 잡지 못하는 테스트".
   실패 방식:
   - 거절한 이름을 소유 이력에 넣는 회귀(V8)가 모든 시험을 통과한다.
   - 그 회귀에서는 다음 턴에 그 이름의 문서를 붙이지 않으면, 정리(결정 4)가 에이전트가 만든 파일을 지운다.
   - 재현(공개 표면): 빈 `prepare` → 루트에 `agent.csv`를 씀 → 그 이름의 문서로 `resync`(결과 `Occupied`) → `resync(vec![])`.
     - 기대: 둘째 턴에 그 이름의 제거 결과가 없고, `agent.csv`가 그대로다.
     - V8에서의 관찰: `retired`에 `("agent.csv", Ok)`, 파일 없음.
   - 지금의 코드는 기대대로 동작한다. 결함은 이 보장을 지키는 시험이 없다는 것이다. 수용 기준 9의 시험은 같은 호출 안에서만 바이트를 본다.

## 이전 결함의 상태

없음. r1은 리뷰 없이 막힘으로 끝났다. `fix-r2.md`의 결정 12~16은 반영됐다.
- 결정 12·13: 8절과 수용 기준 20의 시험.
- 결정 15: r1의 조사 시험을 "이 PC의 관측, 보장 밖"으로 이름과 주석을 맞춰 남겼다(`resync_probe_tests.rs`).
- 결정 16: r1의 설정 번호 문장은 그대로다.

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **V5가 살아남는다.** 삭제 뒤 같은 이름을 다시 보는 검사(`resync.rs:162-166`)를 무시해도 모든 시험이 통과한다.
   - 이 검사가 바꾸는 것은 보고뿐이다. 이전 이름의 제거 직후 에이전트가 같은 이름에 새 항목을 놓으면, 제거 결과가 `Changed`에서 `Ok`가 된다.
   - 이번 문서의 자리에서는 그 뒤의 `FILE_CREATE`가 어차피 실패한다. 밖을 지키는 성질에는 영향이 없다.
2. **새 시험이 파일 symlink를 만든다**(`resync_tests.rs`의 `symlink_file` 다섯 곳). T033의 시험에는 없던 것이다.
   - Rust 표준 라이브러리 문서는 Windows에서 symlink 만들기가 권한이 필요한 일이라, 개발자 모드나 SeCreateSymbolicLinkPrivilege, 관리자 실행이 없으면 실패하기 쉽다고 적는다.
   - 지금은 모든 세션이 관리자(High)로 돌아 통과한다. 권한이 없는 맥락에서는 이 시험들이 준비 단계에서 panic해 gate가 실패할 것이다. 확인하지는 않았다. 보고서와 문서에 이 전제가 없다.
   - T038 지시서는 같은 문제를 "권한 없이 만들 수 있는 것(junction, hard link)으로 고정"으로 다뤘고, T047 지시서는 파일 symlink의 처리를 수용 기준 7·10으로 요구했다. 어느 쪽으로 할지는 매니저가 정할 일이다.
3. **드문 시험 실패(T047과 무관).** e6740db 위 첫 gate의 `hbs_hilbench` `job_tests::abandoning_pending_job_calls_sends_no_cancellation_or_retry`에서, 감독 작업자가 0.69초 만에 종료 코드 101로 끝났다. 다시 돌리면 통과했다. T042 리뷰의 관찰 1과 같은 무리로 보인다. 실패 사례 폴더가 review worktree의 `target\` 아래(`inspect-tests` 또는 같은 시험 지원 코드의 폴더)에 남아 있을 수 있다. 지우지 않았다.
4. **부분 쓰기 파일은 수집의 extras로 보인다.** 새 파일을 만든 뒤 쓰기가 실패하면, 그 이름은 소유 이력에 남고 기준본은 없다. `collect.extras`에는 그 파일이 다른 항목과 같은 꼴로 보인다(`resync_write_failure_…`의 단정). 문서 10.2절에 적혀 있다. 화면이 이 항목을 "에이전트가 만든 것"으로 보이지 않게 하는 일은 T046의 몫이다.

## 확인하지 못한 것과 이유

- 권한이 없는(관리자가 아닌) 맥락에서의 시험(관찰 2): 이 PC의 세션은 모두 관리자이고, 창 없이 제한 토큰 프로세스를 띄우는 길을 쓰지 않았다.
- 다른 파일시스템(네트워크 드라이브, FAT)과 ACL 조합: 시험은 이 PC의 NTFS뿐이다.
- 실제 에이전트가 살아 있을 때의 동작: 시험 코드가 에이전트 역할을 한다. 실제 에이전트는 띄우지 않았다(지시서).
- 관찰 3의 원인: 이 리뷰의 범위가 아니다. reviewer-hbstudio-2가 조사 중이다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`), PowerShell 도구에서 직접, 10:51:19~10:52:56, 시험 병합 트리 19ed1067. 시험 줄은 줄였다(시험 결과 줄 68개 모두 ok, FAILED 0).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor e03d6a80b7154cdd617806c5e2c11f97115391e5 HEAD
> git merge-base --is-ancestor 24a91c933a45c0d0bda9f70a9f7bd192c13d132e HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md; change-base=24a91c933a45c0d0bda9f70a9f7bd192c13d132e
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-ddc3f09b16734c4aa24a07ae841ce2c8.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
