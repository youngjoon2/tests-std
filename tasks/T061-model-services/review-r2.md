# T061 r2 리뷰
- task: T061-model-services | round: 2 | reviewed_commit: 2f714ea9a9f9ee75910f6c4d8eae6f71050cbc00
- main_at_review: bd2a3c2939b77f0a53c5b4bef71f49ba5a4e37f7 | merge_tree: ac62ea776547c23a184addc6015283d1caa8fc6d | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 지시서: `brief-v3.md`. 이 작업의 첫 리뷰다. 기준 16의 사건 없는 EOF 통지는 v3로 범위 밖이다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach bd2a3c2`, `merge --no-ff --no-edit 2f714ea`. 충돌은 없다. 시험 병합 커밋은 `123e45e`, 트리는 `ac62ea77`이다.
   - main의 gate 사본으로 돌렸다. 지시서는 `brief-v3.md`, `-ChangeBase`는 bd2a3c2다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 13개
     - Paths 18개 승인
     - 통과한 시험 682개(그 가운데 `hbs_project` 83개)
     - 15:07:27~15:09:40(133초), 최소 여유 commit 9.0 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**
   - 18개(+3389 −78): `crates/hbs_project/**`(새 모듈 다섯과 시험, 성능 example), 접점 2 문서, lock의 `hbs_project` 항목 네 줄
   - 매니페스트에는 gpui, `hbs_plan`, `hbs_catalog`, `hbs_agent`가 일반 의존으로, gpui `test-support`가 dev 의존으로 들었다. 모두 승인된 것이다.
   - `gpui_platform`과 새 외부 패키지는 없다.

## 두 실행 맥락(지시서 "그 밖의 제약", WU-10)

| 맥락 | 무결성, 권한 | `hbs_project` 시험 |
|---|---|---|
| PowerShell 도구 직접(gate) | High. SeBackupPrivilege·SeRestorePrivilege Disabled | 83개 ok |
| Git Bash에서 띄운 `powershell.exe` | High. 두 권한 사용(System32의 `whoami.exe /priv`) | 83개 ok(15:10:11~15:10:55) |

결과가 갈리지 않는다. 개발자의 수와도 같다.

## 포그라운드 경로(물은 것): 전체 순회·해석·IO가 없다

코드를 읽어 확인했다.

- **편집과 저장**(`service.rs`)
  - 문서마다 백그라운드 작업 하나(`Worker::run`)가 `Editor`를 쥔다.
  - 백그라운드에서 하는 일
    - `apply`, `undo`, `redo`, `Proposal::apply`
    - 미저장 판정(`same_content`, 문서 전체 비교)
    - `detect_change`, 다시 읽기(`open_file`)
    - 저장 IO(따로 `spawn`)
  - 포그라운드의 `OpenDocument::publish`가 하는 일
    - 준비된 `DocumentSnapshot`을 바꿔 끼운다. 옛 값은 백그라운드에서 버린다.
    - 파생 모델과 선택에 새 입력(`Arc`)을 넘긴다.
    - 알림과 receipt를 보낸다.
- **열기**: 읽기·해석·`Editor` 생성은 백그라운드다. 포그라운드는 열린 문서 수만큼 파일 정체성(볼륨, 파일 ID)을 견주는 것뿐이다. 겹친 열기의 버릴 값은 백그라운드에서 버린다.
- **파생 계산**(`derived.rs`)
  - `update_input`은 입력을 바꿔 끼우고, 계산 중이 아니면 하나를 시작한다.
  - 계산(`calculate_analysis`)은 백그라운드다.
  - `finish`는 stamp와 지식 세대가 지금과 같을 때만 적용하고, 아니면 최신 입력으로 한 번 다시 시작한다.
- **선택**(`selection.rs`)
  - 행 선택의 존재 확인은 `Document::row`다. 이것은 `HashMap<RowId, usize>` 색인이다(hbs_doc `lib.rs`의 `row_positions`). 문서를 훑지 않는다.
  - 슬롯·TC 선택의 확인과 "위치로 이동"(`lookup`)은 백그라운드다.
- **실행 서비스**(`run_service.rs`)
  - `RunModel::open`(상태 폴더 IO)과 스냅샷 준비는 백그라운드다.
  - `EventDriver`는 모델의 수명 동안 따로 돈다. 포그라운드는 준비된 스냅샷만 바꿔 끼운다.
- 타이머와 폴링은 없다. 시험이 아닌 코드에 `sleep`이나 `Timer`가 없다.

## 지시서의 결정과 기준(요점)

- **결정 3**
  - 요청은 보낸 순서대로 처리된다. 실패는 그 receipt에 남고, 다음 요청은 계속 처리된다.
  - `Edit.base`와 `ApplyProposal.base`는 세 값 stamp로 낡음을 검사한다.
- **결정 4**
  - 저장은 캡처한 스냅샷을 쓴다. 성공하면 저장 기준을 그 문서로 바꾼다. 저장 중의 편집은 미저장으로 남는다.
  - 겹친 저장과 저장 중의 다시 읽기는 `SaveInProgress`다.
- **결정 8**
  - `RevisionStamp`는 (`DocumentId`, `EditorId`, `Revision`)이다. 두 ID는 `Arc` 정체성으로 견준다.
  - 실행 기록(`RunSource`)도 같은 `freshness`를 부른다(접점 절의 T053 전과 후).
- **결정 9**: 모호·없음·오류는 선택을 바꾸지 않는다. 낡은 조회 결과는 선택을 덮지 않는다. 다시 읽은 뒤의 같은 RowId는 다시 묶이지 않는다.
- **v3**: 사건 없이 stdout EOF만 기록되는 종료는 접점 2 문서 10.6절과 머리말에 한계로 적혀 있다. 폴링이나 타이머로 우회하지 않았다.

## 변이 시험

`cargo test -p hbs_project -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 15:11:05~15:12:34). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| P1 | 현재·낡음을 revision 숫자만으로 | 잡힘: `freshness_requires_document_editor_and_revision…`, `run::tests::source_bytes_revision_and_freshness…` |
| P2 | 미저장을 이력 유무로 | 잡힘: `save_snapshot_allows_edits…` |
| P3 | 저장 성공 뒤 저장 기준을 바꾸지 않음 | 잡힘: 같은 시험 |
| P4 | 입력마다 계산을 새로 시작(합치지 않음) | 잡힘: `paused_calculation…coalesces…`, `catalog_changes_win…` |
| P5 | 낡은 계산 결과도 적용 | 잡힘: 같은 둘 |
| P6 | 낡은 조회 결과가 선택을 바꿈 | 잡힘: `stale_lookup_result_is_kept_without_replacing_selection` |
| P7 | 다시 읽은 뒤 같은 RowId를 있음으로 | 잡힘: `…cannot_rebind_after_reload`, 통합 시험 |
| P8 | 다시 읽어도 `EditorId`를 그대로 | 잡힘: 통합 시험, `…reload_invalidates_the_proposal` |
| P9 | 겹친 저장을 받음 | 잡힘: `save_snapshot_allows_edits_and_rejects_overlapping_save_or_reload` |
| P10 | 같은 파일의 중복 열기를 합치지 않음 | 잡힘: 열기 시험 셋 |
| P11 | 실행 서비스가 `EventDriver`를 돌리지 않음 | 잡힘: `gpui_service_drains_idle_events_notifies_disconnect_and_releases_all_owners` |

- 변이 실행이 남긴 실패 시험의 폴더 10개(`target\t061-services-*`, `t053-model-*`. 15:11 뒤)는 확인한 뒤 지웠다.
- 성능 example은 `target\t061-perf-*` 아래만 쓰고 끝에 지운다(코드 확인).

## 결함

없음.

## 관찰

1. **수용 기준 16의 한 경우는 범위 밖으로 남았다**(v3).
   - 응답 대기도 사건도 없을 때 사건 없는 stdout EOF로 끊기면, `RunObserver`를 직접 읽으면 끊김이 보인다. 그러나 `RunService`의 스냅샷은 깨지 않는다.
   - 개발자가 임시 진단으로 관측했다: `observer=Disconnected(Transport(StdoutClosed)); gpui=Connected`.
   - 실행 패널이 붙기 전에 `hbs_rpc`의 종료 이유 통지 작업이 필요하다(보고서 "매니저에게 요청").
2. **파일 정체성으로 합치는 열기는 열 때마다 파일을 읽고 해석한 뒤 합친다.** 이미 열린 큰 파일을 다시 열면 백그라운드에서 한 번 더 해석한다(포그라운드 비용은 아니다). 지금은 결정 2를 지키는 데 문제가 없다.
3. 보고서의 측정(release 1만 행: 열기 중앙값 10 ms, 분석 65 ms, 합 75 ms)은 개발자가 잰 값이다. 리뷰에서 다시 재지 않았다.
