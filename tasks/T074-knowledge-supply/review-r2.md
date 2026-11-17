# T074 r2 리뷰
- task: T074-knowledge-supply | round: 2 | reviewed_commit: c9d31666961f4cede0b0a8a839f5aad2b5232eaf
- main_at_review: 80549f9078fc041ad1989613822e9aa4a821c735 | merge_tree: d2f16c6798887b7b33fe5ad852fddc3309231e2d | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요(주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1은 막힘 보고(리뷰 없음)였고, 이것이 이 작업의 첫 리뷰다. 보고를 보고 스스로 시작했다(20:15, START 보냄).

## 수행한 검증

1. **시험 병합과 gate**
   - 시작 전 여유 commit은 13.8 GiB였다. review worktree는 깨끗했다.
   - `switch --detach 80549f9`, `merge --no-ff --no-edit c9d3166`. 충돌은 없다. 시험 병합 커밋은 `a62e9aa`, 트리는 `d2f16c67`이다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 18개
     - Paths 13개 승인
     - 통과한 시험 856개(`hbs_project` 117, `hbs_view_knowledge` 2)
     - 20:15:18~20:20:05(287초), 최소 여유 commit 9.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 13개(+1709)
   - `hbs_project`: 새 `knowledge.rs`, `knowledge\{backend,tests}.rs`, `fixtures\knowledge.rs`, `lib.rs` 한 줄, `workspace.rs`에 `ProjectGeneration`을 더함
   - 새 `crates\hbs_view_knowledge\**`
   - 접점 2 문서
   - members 한 줄, lock의 `hbs_view_knowledge` 항목
   - `hbs_view_knowledge`의 일반 의존은 gpui, `hbs_ui`, `hbs_project`이고, dev 의존은 gpui `test-support`, `hbs_shell`(fix-r2 결정 1)이다. 새 외부 패키지는 없다. `hbstudio`는 바뀌지 않았다.
3. **두 실행 맥락**(r1 보고서가 시험 코드의 파일 IO를 적었으므로)

   | 맥락 | 권한 | `hbs_project` / `hbs_view_knowledge` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | 117 / 2 ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 117 / 2 ok(20:20:35~20:21:00) |

## 지시서의 결정과 기준

- **경로(결정 2)**
  - 실행 파일은 설정 snapshot의 hilbench `PathState`에서만 얻는다.
  - `FilePresent`만 조회하고, `Unavailable`·`Checking`은 조회하지 않는다. `Checking`은 "사용 불가(설정 경로 확인 중)"로 보인다.
  - PATH나 다른 위치를 찾지 않는다.
- **조회(결정 4)**
  - `backend::Installed`가 `hbs_hilbench::Request::new(Some(exe), root, Query)`의 `execute`로만 프로세스를 띄운다(R3).
  - 세 조회를 차례로 하고, 하나라도 실패하면 그 조회와 원인(접점 7의 오류와 stdout·stderr 발췌)을 담은 `KnowledgeFailure`다.
  - 해석은 `Query::finish`(접점 7)에 맡긴다. 스냅샷과 `Catalog`의 복제는 `background_spawn` 안이다.
- **한 번에 하나와 늦은 결과(결정 5)**
  - 조회 중의 `reload`는 `QueryInProgress`로 거절한다.
  - 경로나 프로젝트가 바뀌면 `generation`을 새로 만들어 늦게 끝난 결과를 버린다.
  - 새 경로의 조회는 앞의 비행이 끝난 뒤 `start`에서 나간다.
  - 끝나지 않는 조회는 "조회 중"이고 시작 시각과 실행 파일을 보인다. 강제 종료, 재시도, 시간 한도는 없다.
- **ABA**: `Workspace`에 `ProjectGeneration`을 더해 A→B→A의 합쳐진 알림도 새 세대로 본다(T064 표면에 더하기).
- **표시(결정 6)**
  - 상태 다섯 가지를 보인다.
  - 대역은 불러온 지식이 쓰이는 동안(같은 경로를 다시 불러오는 중 포함) 시나리오와 함께 보인다. "연동 미검증"도 붙는다.
  - 판 셋은 "제공 안 됨", 프로필은 "사용 불가(설치본에 프로필 기능 없음)"이다.
- **매니저 질문(fix-r2 결정 2)**: 분류·대기 성격·역할·증거 종류를 이름이나 lifecycle로 채우지 않았다. 공급과 뷰의 원문에서 `lifecycle`, 분류, `RowKind`, 명령 이름 비교를 찾은 결과 0건이다. 지식은 `KnowledgeSnapshot`의 `Catalog` 그대로다.
- **수용 기준 10**: 상태 표시줄 항목을 실제 `Registry::add_status(StatusItem::new(...))`와 `Shell::new`로 등록한다. 생성 콜백이 셸 생성 때 한 번 불리는지, 실제 셸이 그린 문구가 따라 바뀌는지를 시험한다.

## 변이 시험

`cargo test -p hbs_project -p hbs_view_knowledge -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 20:21:10~20:23:12. 시작 전 여유 commit 13.6 GiB). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| **K1** | **조회 실패 때 프로젝트의 지식을 없음으로 두지 않음**(`knowledge.rs`의 실패 갈래 `p.set_catalog(None, cx)`) | **살아남음(F1)** |
| K2 | 늦은 결과도 넣음(세대 검사를 뺌) | 잡힘: 시험 넷 |
| K3 | 조회 중의 다시 불러오기를 받음 | 잡힘: 시험 둘 |
| **K4** | **경로나 프로젝트가 바뀔 때 지식을 먼저 없음으로 두지 않음**(`reconcile`의 `previous.update(... set_catalog(None ...))`) | **살아남음(F1)** |
| K8 | 앞 조회가 끝나기 전에 새 조회를 시작 | 잡힘: 시험 셋 |
| V1 | 대역 표시를 뺌 | 잡힘: `shell_registered_status_tracks_project_path_and_keyboard_reload` |
| V2 | "연동 미검증"을 뺌 | 잡힘: 같은 시험 |

## 결함

**F1 [주요] 실패와 경로 변경 때 프로젝트의 지식이 없음이 되는지를 시험이 보지 않는다.** 수용 기준 3("실패하면 지식은 없음", "다시 불러오기에 실패하면 앞서 불러온 지식도 없음이 된다")과 기준 4("경로가 바뀌면 지식이 먼저 없음이 되고"), 결정 3("다른 설치본에서 온 지식을 쓰지 않는다")과 결정 4("앞서 불러온 지식을 대신 쓰지 않는다", FB-1).

- 실패 방식
  - `crates/hbs_project/src/knowledge.rs`의 실패 갈래에서 `p.set_catalog(None, cx)`를 빼도(변이 K1) 모든 시험이 통과한다.
  - `reconcile`에서 경로나 프로젝트가 바뀔 때의 `previous.update(cx, |p, cx| p.set_catalog(None, cx))`를 빼도(변이 K4) 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    - 같은 경로를 다시 불러오다 실패하면 공급 상태는 "실패"인데, 프로젝트의 계획·Studio 검사·다이어그램은 앞서 불러온 지식으로 계속 계산된다.
    - 설정에서 다른 설치본으로 경로를 바꾸면 새 조회가 끝날 때까지(끝나지 않는 조회면 계속) 앞 설치본의 지식으로 계산된다.
  - 화면은 "실패"나 "조회 중"을 보이지만, 계획은 낡은 지식이나 다른 설치본의 지식을 쓴다.
- 지금 시험이 잡지 못하는 이유
  - `every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts`(186~204행)와 `path_change_clears_immediately_serializes_and_discards_even_aba_results`(226~247행)는 공급 서비스 자신의 `snapshot().loaded`만 단정한다.
  - 프로젝트(`Project`)나 파생 모델이 받은 지식은 단정하지 않는다.
  - 성공 갈래(`sequential_queries_publish_snapshot_and_recalculate_existing_document`)만 프로젝트의 지식과 파생 세대를 단정한다.
- 지금 코드는 맞다. 그러나 이 작업의 핵심 약속(낡은 지식이나 다른 설치본의 지식으로 대신하지 않음)을 지키는 시험이 없다.

## 관찰

1. **판 표시가 원문 상수다**(`presentation.rs`의 "runner 판: 제공 안 됨" 등).
   - `hbs_hilbench`의 `KnowledgeSnapshot`이 지금 세 판을 늘 `NotProvided`로 만들므로(`model.rs:161`) 지금은 맞다.
   - 그러나 접점 7이 판을 주게 되면 이 화면은 있는 값을 "제공 안 됨"으로 보인다. `loaded.catalog.versions()`에서 그리면 그 일이 없다. 불러오기 전에는 판이 없으므로 무엇을 보일지는 따로 정해야 한다.
2. `KnowledgeQuery::label()`의 `capabilities`, `catalog`, `KB status`는 화면 문구다. 조회를 만드는 데 쓰이지 않아 R3(인자·도구 이름은 `hbs_hilbench`에만)과 부딪히지 않는다. 다만 CLI의 낱말과 같은 글자이므로, 이것이 화면 이름이라는 것을 주석에 적어 두면 좋겠다.
3. `KnowledgeQuery::decode`는 시험용 어댑터지만 공개 표면이다(`hbs_project::knowledge`). 소비자가 그것으로 응답을 지어낼 수 있다. 시험 전용이면 `pub(crate)`나 fixture 모듈로 좁힐 수 있다.
4. 시험 코드가 `target\` 아래에 배타 폴더를 만들고, 가짜 exe·TC 바이트를 쓰고, 성공하면 지운다(r1 보고). 두 맥락에서 같게 돌았다.
