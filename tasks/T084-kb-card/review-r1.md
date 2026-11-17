# T084 r1 리뷰
- task: T084-kb-card | round: 1 | reviewed_commit: e9e0e6e5a9b6caf8088b74128538aea96e01f3db
- main_at_review: 8fb66577a2be3044b82d2908387734cd1f6b069c | merge_tree: 96a56e6a946c683fb500af2b78307f2c98d15318 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(00:10, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 00:10:42에 여유 commit 12 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 8fb6657이다.
   - `merge --no-ff --no-edit e9e0e6e`. 충돌은 없다. 시험 병합 커밋은 `ae5f240`, 트리는 `96a56e6a`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 8fb6657`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 6개 승인
     - 통과한 시험 976개
     - 00:10:43~00:18:03, 최소 여유 commit 8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 6개(+1272/−2)
   - `hbs_project`: `src\knowledge.rs`, `src\knowledge\{backend,cards,cards_tests}.rs`, `fixtures\cards.rs`
   - `docs\interfaces\hbs_project.md`(13.6절)
   - 매니페스트와 lock은 바뀌지 않았다.

## 지시서의 결정

- **결정 1: 무엇을 요청하나**
  - `request_card`는 불러온 지식의 Arc를 잡고, 백그라운드에서 `catalog.lookup`을 한다. `Unique`면 정식 이름으로 `KbId::for_command`(HC-162)를 만든다. alias를 입력해도 id는 정식 이름이다.
  - Missing·Ambiguous·지식 없음·다시 불러오는 중은 조회 없이 사용 불가와 이유다.
- **결정 2: 조회의 자리**
  - `KnowledgeBackend::card`(기본은 `BackendUnsupported`)를 더했다. 주입 backend가 구현하지 않으면 설치본 실행으로 대체하지 않는다.
  - `Installed::card`는 `hbs_hilbench`의 `Request::execute`로만 실행한다(R3).
  - 공급의 세 조회(`KnowledgeQuery::ALL`)는 그대로다.
  - 한 실행 자리를 함께 쓴다.
    - 공급의 `start`는 카드 비행 중이면 기다린다.
    - `start_card`는 공급이 기다리거나 비행 중이면 기다린다.
    - 카드가 끝나면 공급을 먼저, 카드를 다음에 시작한다.
    - 공급의 세 조회는 비행 하나이므로 그사이에 카드가 끼지 않는다.
- **결정 3: 결과와 묶임**
  - 결과에는 요청 id와 응답(접점 5의 `KbCard`와 이어 읽기 원문)이 따로 있다. 실패는 접점 7의 오류를 그대로 담는다.
  - 결과는 `LoadedKnowledge` Arc와 그 catalog 안의 명령 index에 묶인다.
  - 같은 지식·같은 명령은 캐시에서 다시 쓴다(실패 포함). 다시 불러오거나 경로·프로젝트가 바뀌면 지금 선택의 결과를 낡음으로 표시하고, 캐시와 대기 요청을 버린다.
- **결정 4: 여러 요청**: 진행 중 조회는 끝까지 기다리고 그 결과를 캐시에 남긴다. 대기는 마지막 하나다. 진행 중인 명령을 다시 고르면 대기를 비우고 재전송하지 않는다.
- **PF-3**: lookup, 조회, 해석은 백그라운드다. 폐기한 결과·캐시와 서비스 해제 때의 카드 묶음은 백그라운드에서 해제한다. 포그라운드는 Arc 비교, 최대 8건의 캐시 비교, 상태 교체다.
- **PF-4·FB-1**: 시간 한도·kill·재시도·폴링이 없다. 부분은 부분이고, 응답 id를 고쳐 쓰지 않는다.
- **결정 5**: 접점 2 문서 13.6절에 요청, 상태, 묶임과 낡음, 이어 읽기를 하지 않는 것, 대역의 같은 카드, 캐시 한도, 비용, 가정 금지가 있다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(00:18:36~00:20:31. 시작 전 같은 확인을 다시 했다: 여유 commit 11.4 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| K1 | 공급이 카드 비행을 기다리지 않음 | 잡힘: 시험 셋(`supply_waits_for_card_then_runs_three_queries_without_interleaving` 포함) |
| K2 | 카드가 공급의 대기(`pending`)를 보지 않음 | 살아남음. 같은 뜻의 변이다(아래) |
| K3 | 캐시를 다시 쓰지 않음 | 잡힘: 시험 넷 이상 |
| K4 | 다시 불러와도 낡음으로 표시하지 않음 | 잡힘: 시험 넷 이상 |
| K5 | 지금 요청이 아닌 결과도 게시 | 잡힘: 시험 둘 |
| K6 | 진행 중인 명령을 다시 고르면 대기에 다시 넣음 | 잡힘: `returning_to_active_request_cancels_waiter_without_sending_duplicate` |

**K2는 같은 뜻의 변이다.** "공급이 기다림, 공급 비행 없음, 카드 비행 없음"은 오래 남는 상태가 아니다.
- `reconcile`·`reload`는 `pending`을 세운 뒤 바로 `start`를 부른다. 카드 비행이 없으면 공급 비행이 곧 생긴다.
- 카드가 끝날 때는 `start`가 `start_card`보다 먼저 불려 공급 비행이 먼저 생긴다.
- 공급이 기다리는 동안 공급 상태는 `Querying`이라서 `request_card`는 `KnowledgeReloading`으로 먼저 돌아간다.

그래서 `start_card`의 `pending` 검사는 두 번째 보호이고, 빼도 관찰되는 동작이 같다.

## 결함

없음.

## 관찰

1. **캐시 한도 8에서 새 이름을 거절한다.** 지식 한 세대에 서로 다른 명령의 카드를 여덟 개 본 뒤에는 아홉 번째부터 `CacheLimit`이다. 다시 볼 수 있는 길은 지식을 다시 불러오는 것뿐이다(13.6절에 적혀 있다).
   - 지시서가 수명과 상한을 개발자에게 맡겼고, 재전송을 피하려고 축출 대신 거절을 고른 이유도 보고서에 있다.
   - 다만 M2-D의 명령 설명 패널은 선택을 자주 바꾼다. 축출한 뒤 다시 고르면 새 요청으로 보낼지(같은 요청의 재전송이 아니다), 지금처럼 거절할지는 M2-D 전에 정해 두면 좋겠다.
2. **실패도 캐시에 남는다.** 일시적인 실행 실패라도 같은 지식에서는 다시 조회하지 않는다. 사용자가 다시 해 보려면 지식을 다시 불러와야 한다. 지시서의 "같은 요청을 다시 보내지 않는다"와 맞다. M2-D가 그 길을 보여야 한다.
3. `CardQuery::decode`는 뷰 fixture용으로 공개된 어댑터다. T074 관찰 3(시험용 `decode`의 공개)과 같은 성격이다.
4. 새 시험은 주입 backend로 프로세스 없이 돈다. 파일 IO는 T074의 기존 시험 틀과 같다. 두 번째 실행 맥락은 돌리지 않았다.
