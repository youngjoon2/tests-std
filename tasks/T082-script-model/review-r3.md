# T082 r3 리뷰
- task: T082-script-model | round: 3 | reviewed_commit: c9dce633d6dd43b5682f9e89c148e845c532f57b
- main_at_review: 79e035fb322b40702e3c06ffa5a37279d593b79a | merge_tree: cd17d7df6b2ed85db85f741972f4f94910114abc | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요(주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1·r2는 막힘 보고였고 리뷰하지 않았다. 이것이 이 작업의 첫 리뷰다. 보고를 보고 스스로 시작했다(01:40, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.
- 매니저가 볼 것으로 짚은 둘: 계획 없는 상태가 빈 문서나 낡은 계획을 현재 계획처럼 보이지 않는지, 기존 소비자의 코드가 그대로인지.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 01:41:19에 여유 commit 12.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 79e035f다. 브랜치 기준 bb939e1 뒤에 T085가 병합된 main이다.
   - git만으로 먼저 충돌이 없음을 확인했다. 그다음 `merge --no-ff --no-edit c9dce63`. 시험 병합 커밋은 `e2f4033`, 트리는 `cd17d7df`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 79e035f`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 22개 승인
     - 통과한 시험 1028개
     - 01:41:21~01:46:42, 최소 여유 commit 8.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 이 작업은 실제 파일을 만들고 바꾼다(`create_file`, 교체 저장, 가져오기).

   | 맥락 | 권한 | `hbs_project` 단위 / 계약 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 182 / 4 ok(01:49:50~01:50:05) |

5. **바뀐 경로**: 22개(+3263/−15). `crates\hbs_project\**`, `Cargo.lock`(hbs_project → hbs_script 한 줄), `docs\interfaces\hbs_project.md`, `docs\interfaces\hbs_script.md`(한 줄). 모두 지시서가 허락한 경로다.

## 매니저의 둘

### 기존 소비자의 코드

그대로다.
- main 대비 diff에서 `hbs_project` 밖의 바뀐 코드는 없다(lock 한 줄과 문서뿐).
- `workspace.rs`·`workspace\`의 diff는 0줄이다.
- 뷰(`hbs_view_*`)와 실행 파일(`hbstudio`)은 바뀌지 않았다.
- `DocumentSnapshot`의 정의는 그대로다. `service.rs`의 변경은 `Project`에 형식 문서 목록·가져오기 정체를 더하고, 지식을 형식 문서에도 넘기는 것뿐이다.
- 기존 표면에 더한 것
  - `RevisionStamp`에 `source_revision: Option`. CSV 문서에서는 `None`이라 동등성이 전과 같다.
  - `DerivedModel`에 `suspend`·`has_input`. `available`이 늘 참인 CSV 경로의 동작이 같다. 다만 낡은 결과가 끝날 때 알림이 하나 더 난다.
  - `SelectionModel`에 `suspend_document`.

### 계획 없는 상태

한 형식 문서 안에서는 명시적이다.
- `AuthoringSnapshot.plan`은 `Result<Arc<GeneratedPlan>, Arc<PlanError>>`이고, 진단이 있으면 `Err`다. 빈 문서나 다른 문서를 넣지 않는다.
- 처음부터 진단이 있으면 `DerivedModel`이 아예 없다. 나중에 진단이 생기면 `DerivedModel::suspend`로 입력을 멈춘다. 마지막 결과는 원래 stamp 그대로 `Stale`로 남는다. 진행 중이던 계산의 결과는 적용하지 않는다.
- 변이 A1(suspend를 뺌)이 잡혔다.
- **공유 선택(`SelectionModel`) 쪽은 아래 F1이다.**

## 지시서의 결정(골라 본 것)

- **저장(결정 7)**
  - `io::save_source`의 순서: 원천의 디스크 기준 검사 → 생성 CSV 관찰 → 원천 저장. CSV는 다음을 모두 만족할 때만 저장 전 관찰 스냅샷 기준으로 쓴다: 원천 저장 성공, 지금 계획 성공, 저장 전 상태 `Matches`.
  - 결과는 두 파일을 따로 알린다. 원천 실패면 CSV는 `Skipped(SourceSaveFailed)`다.
  - 변이 A3(Matches가 아니어도 씀)이 잡혔다.
- **명시적 생성(결정 8)**
  - 미리보기는 원천 stamp와 관찰한 디스크 스냅샷을 private으로 가진다. 반영은 stamp 검사 뒤에만 한다.
  - 없는 CSV는 `create_file`로만 만든다. 그사이 이름이 생기면 Conflict이고, 바꿔 쓰지 않는다.
  - 변이 A4(stamp 검사를 뺌)가 잡혔다.
- **새 파일(결정 10)**
  - `create_file`은 `create_new(true)`로만 연다. 쓰고 다시 읽어 확인한다. 실패하면 자기 ID가 맞는 파일만 지운다.
  - 변이 A5(만들기를 덮어쓰기로)가 `new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced`에 잡혔다.
- **stamp(결정 4)**
  - 원천은 `SourceStamp`를 쓴다. 유효 계획은 기존 `RevisionStamp::new(...)`에 `.with_source_revision(...)`을 붙인다. `new`·`revision()`의 서명은 그대로다.
  - 변이 A6(source revision을 붙이지 않음)이 잡혔다(인용만 바뀐 경우 시험 포함).
- **행 ID(fix-r2)**: 매 생성의 `csv_to_source` 전체를 그 원천의 `line_id`에 이어 `GeneratedDocument<LineId>`에 넘긴다. 생성 수명은 한 형식 편집기 동안이고, Reload 성공과 재열기만 새 수명이다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(01:47:03~01:48:50. 시작 전 같은 확인을 다시 했다: 여유 commit 12.2 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 실패한 시험이 남긴 시험 폴더 6개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| A1 | 계획 오류 때 `DerivedModel`을 멈추지 않음 | 잡힘: `current_plan_disappears_on_error_and_last_derived_result_remains_stale_until_repaired` |
| **A2** | **계획 오류 때 `SelectionModel::suspend_document`를 부르지 않음**(`authoring\service.rs`의 publish) | **살아남음(F1)** |
| A3 | 저장 전 CSV가 `Matches`가 아니어도 CSV를 씀 | 잡힘: 시험 둘 |
| A4 | 명시적 생성의 원천 stamp 검사를 뺌 | 잡힘: `generation_preview_binds_source_and_disk_and_creates_only_missing_outputs` |
| A5 | `create_file`이 있는 파일을 덮어씀 | 잡힘: `new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced` |
| A6 | 계획 stamp에 source revision을 붙이지 않음 | 잡힘: 시험 둘 |

## 결함

**F1 [주요] 계획이 없어질 때 공유 선택의 진행 중 위치 조회·선택 검사를 멈추는 것을 시험이 보지 않는다.** fix-r3 결정 2("빈 문서나 낡은 계획을 현재 계획처럼 보이지 않는다")와 접점 2 문서 §15(927행: "오류 때는 해당 문서의 진행 중 위치 조회·선택 검사를 중단하고 마지막 선택과 검사 당시 stamp만 유지한다(`suspend_document`)").

- 실패 방식
  - `crates/hbs_project/src/authoring/service.rs`의 publish에서 `Err(_) => selection.suspend_document(self.snapshot.stamp.document_id(), cx)`를 빼도(변이 A2) 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    1. 형식 문서의 유효 계획 위에서 위치 이동(`SelectionModel::navigate`)을 요청한다.
    2. 그 조회가 백그라운드에서 끝나기 전에, 원천 편집으로 진단이 생겨 계획이 `Err`가 된다.
    3. 계획이 `Err`이면 `refresh`가 불리지 않으므로 navigation의 `current_stamp`는 옛 stamp로 남는다.
    4. 조회가 끝나면 `finish_navigation`이 `freshness() == Current`로 보고, 옛 계획의 행을 `Presence::Present`로 공유 선택에 넣는다.
  - 지금 원천에는 계획이 없는데, 공유 선택은 옛 계획에서 찾은 행을 "있음"으로 가리키게 된다. 진행 중이던 선택 검사(presence)도 같은 길로 옛 문서의 결과를 게시한다.
- 지금 시험이 잡지 못하는 이유
  - 공유 선택을 쓰는 시험(`generated_identity_tracks_moves_insertions_deletion_undo_and_shared_selection`)은 유효 계획 사이의 이동만 본다.
  - 계획이 `Err`가 되는 동안 진행 중인 navigate·presence가 있는 경우를 만드는 시험이 없다.
- 지금 코드는 맞다.

## 관찰

1. **공유 선택은 계획 오류 동안 마지막 선택과 그 stamp를 남긴다.** 접점 문서는 "소비자가 형식 snapshot의 plan 상태를 먼저 본다"고 정한다. F4의 화면이 이 순서를 지켜야, 남은 `Present`를 지금 원천의 사실로 보이지 않는다.
2. 두 파일 저장은 원자적이지 않다(보고서와 문서가 적는다). 원천 저장 성공·CSV 쓰기 실패는 `Saved`와 `Written(Err)`로 함께 알리고, CSV를 다시 관찰한다.
3. 1만 줄 측정(debug): 칸 편집부터 새 계획 게시까지 171.984ms, 가져오기 미리보기 161.537ms(보고서).
