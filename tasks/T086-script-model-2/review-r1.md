# T086 r1 리뷰
- task: T086-script-model-2 | round: 1 | reviewed_commit: 75c769e5e63479608bee1cd9876862dd3902a6e2
- main_at_review: 4c4520c39c4a7997e7ecff5029b7edb639d57117 | merge_tree: a41a3cd8cd60f388480bacd46a878ead02a300ec | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(03:02, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 03:02:49에 여유 commit 11.9 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 4c4520c다.
   - `merge --no-ff --no-edit 75c769e`. 충돌은 없다. 시험 병합 커밋은 `98be096`, 트리는 `a41a3cd8`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 4c4520c`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 19개 승인
     - 통과한 시험 1043개
     - 03:02:50~03:08:13, 최소 여유 commit 8.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 실행 기록 상태 파일과 형식 파일을 쓴다.

   | 맥락 | 권한 | `hbs_project` 단위 / 계약 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 197 / 4 ok(03:11:29~03:11:43) |

5. **바뀐 경로**: 19개(+2770/−50). `crates\hbs_project\**`와 `docs\interfaces\hbs_project.md`뿐이다. 매니페스트와 lock은 바뀌지 않았다. `hbs_script`·`hbs_doc`·`hbs_plan`은 바뀌지 않았다(결정 1).

## 기존 표면

- T075의 `slots.rs`는 더하기만 했다.
  - `SlotError`에 형식 쪽 변형 넷.
  - `SlotPreview`에 `authoring: Option`(CSV는 `None`).
  - 몇 함수가 `pub(crate)`가 됐다.
  - CSV 원천의 번역과 미리보기는 그대로다.
- 기존 CSV 슬롯 시험의 변경은 지식 fixture의 경로뿐이다(`crate::fixtures::plan_knowledge`).
- T082 lifecycle 시험의 `Rejected(SlotCommandsPending)` 기대는 결정 2가 허락한 대로 새 동작(Ready 미리보기)으로 바뀌었다.

## 지시서의 결정(골라 본 것)

- **결정 2: 형식 원천의 슬롯 명령**
  - 번역은 `authoring\slot_edits.rs` 한 곳에서 `hbs_script` 편집 묶음을 만든다.
  - 반영은 형식 원천 worker 큐, 기준 재검사, 한 이력 단계다.
  - 반영 전 확인이 있다. 영향 계산용 `EditSession`의 결과 바이트가 형식 편집을 적용해 다시 생성한 CSV와 다르면 `SourceCorrespondence`로 거절한다(`slot_edits.rs` 828행).
  - 빈 Command는 형식 문법으로 나타낼 수 없어 그 CSV 행을 raw로 넣는다. 가짜 명령을 넣지 않는다.
- **결정 3: 위치**
  - `locate_row`·`locate_slot`·`rows_for_line`이 있다.
  - 다른 문서나 편집기 수명의 stamp는 `NoCorrespondence`다. 지금 계획에 없는 행은 `NotInCurrentPlan`이다. 계획이 `Err`면 `NoPlan`이다.
  - 줄 번호나 가까운 줄로 고르지 않는다.
- **결정 4: 실행 기록**
  - `authoring_start_availability`는 다음을 모두 만족할 때만 시작을 받는다: `dirty` 거짓, 계획 Ok, 산출물 `Matches`, 형식 파일의 디스크 변경 없음.
  - 기록은 형식 경로와 `saved_source` 바이트를 담는다.
  - 결과 행의 형식 줄은 기록의 형식 바이트로 다시 생성한 CSV가 기록한 CSV 바이트와 같을 때만 대응을 쓴다. 다르면 `CsvMismatch`다.
  - 상태 파일은 판 2로 쓰고 판 1·2를 읽는다. 모르는 판은 거절한다. `authoring` 키는 판 2에서만 받는다. 판 1 기록은 "형식 없음"이다.
- **결정 5: Wait 경고**
  - 다음을 모두 만족하는 행만 경고다: 계획의 분류가 `Determined(Wait)`, 직접 대기의 근거가 WindowTime, 생성 대응의 `WindowOrigin::Slot`.
  - 분류나 대기가 `Undetermined`면 "확인 못 함"에 이유와 함께 넣는다. 이름으로 Wait를 정하지 않는다.
  - 파생 결과의 stamp가 계획 stamp와 다르면 `Stale`, 계획이 `Err`면 `NoPlan`이다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(03:08:33~03:10:52. 시작 전 같은 확인을 다시 했다: 여유 commit 11.9 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| T1 | 형식 미리보기 요청 때 기준이 낡았어도 `stale`로 두지 않음 | 살아남음(관찰 1) |
| T2 | 형식 미리보기 반영의 freshness 검사를 뺌 | 잡힘: 시험 둘 |
| T4 | 원천이 dirty여도 실행 시작 | 잡힘: `authoring_start_checks_all_source_states_and_persists_both_files_before_reopening` |
| T5 | 산출물이 `Matches`가 아니어도 실행 시작 | 잡힘: 같은 시험 |
| T6 | 기록에서 다시 생성한 CSV가 달라도 대응을 씀 | 잡힘: `run_source_mapping_regenerates_bytes_and_returns_historical_numbers_only_when_changed` |
| T7 | 위치 조회가 문서·편집기 수명을 보지 않음 | 잡힘: `locations_use_current_source_ids_within_a_lifetime_and_never_retarget` |
| T8 | Wait 경고가 파생 결과의 stamp를 보지 않음 | 잡힘: `inherited_wait_warning_uses_supplied_classification_origin_and_exact_analysis_stamp` |
| T9 | Wait 경고가 명시 waitTime 행도 넣음 | 잡힘: 같은 시험 |

## 결함

없음.

## 관찰

1. **변이 T1이 살아남았다.** 낡은 기준으로 요청한 형식 미리보기가 `Failed(Stale)` 대신 `Ready`(freshness는 `Stale`)가 된다. 반영은 반영 때의 freshness 검사(T2가 시험한다)가 `Stale`로 막는다. 그래서 낡은 미리보기가 반영되지는 않는다. 다만 요청 때 낡은 기준이 `Failed(Stale)`가 되는 것(T075와 같은 규칙)을 단정하는 시험이 없다. 경미한 시험 빈틈이다.
2. **빈 Command의 새 행은 raw CSV 줄이 된다**(InsertRow·NewSlot·NewTestCase). raw의 TC#·Sequence는 글자이므로, 형식에서 뒤에 그 슬롯의 번호를 바꾸면 그 raw 행은 따라가지 않는다. 가짜 명령을 넣지 않는 선택은 맞다. F4가 그 행을 raw로 보여야 한다.
3. **슬롯·TC 지우기는 그 블록의 주석·빈 줄·raw 줄도 지운다.** 지시서 결정 2의 "그 키의 블록의 줄들"을 따른 것이고, 미리보기의 `removed()`에 그 raw 행이 드러난다. 다만 raw는 그 슬롯의 행이라는 보장이 없는 원문 줄이다(`AGENTS.md` 2절 6). 이것을 그대로 둘지는 매니저가 정할 일이다.
4. **시험 폴더 정리.** T084·T085 리뷰의 변이 실행이 review worktree의 `target\t084-tests`에 남긴 시험 폴더 30개를 이번에 지웠다. 그때 놓친 것이다. 이번 변이의 것도 지웠다.
