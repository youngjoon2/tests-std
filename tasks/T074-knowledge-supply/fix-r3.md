# T074 r3 수정 전달
- task: T074-knowledge-supply | round: 3 | based_on: review-r2.md
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운 | 배분: dev-a의 T075 뒤
- rebase: 필요 없음(리뷰 때 main 80549f9. 매니저가 보낼 때 main이 움직였으면 매니저가 이 줄을 고친다)

## 반드시 고칠 결함

review-r2.md의 F1을 그대로 옮긴다.

**F1 [주요] 실패와 경로 변경 때 프로젝트의 지식이 없음이 되는지를 시험이 보지 않는다.** 수용 기준 3("실패하면 지식은 없음", "다시 불러오기에 실패하면 앞서 불러온 지식도 없음이 된다")과 기준 4("경로가 바뀌면 지식이 먼저 없음이 되고"), 결정 3("다른 설치본에서 온 지식을 쓰지 않는다")과 결정 4("앞서 불러온 지식을 대신 쓰지 않는다", FB-1).

- 실패 방식
  - `crates/hbs_project/src/knowledge.rs`의 실패 갈래에서 `p.set_catalog(None, cx)`를 빼도 모든 시험이 통과한다.
  - `reconcile`에서 경로나 프로젝트가 바뀔 때의 `previous.update(cx, |p, cx| p.set_catalog(None, cx))`를 빼도 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    - 같은 경로를 다시 불러오다 실패하면 공급 상태는 "실패"인데, 프로젝트의 계획·Studio 검사·다이어그램은 앞서 불러온 지식으로 계속 계산된다.
    - 설정에서 다른 설치본으로 경로를 바꾸면 새 조회가 끝날 때까지(끝나지 않는 조회면 계속) 앞 설치본의 지식으로 계산된다.
- 지금 시험이 잡지 못하는 이유
  - 실패 시험(`every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts`)과 경로 변경 시험(`path_change_clears_immediately_serializes_and_discards_even_aba_results`)은 공급 서비스 자신의 `snapshot().loaded`만 단정한다.
  - 프로젝트나 파생 모델이 받은 지식은 단정하지 않는다.

## 후속 후보

이번 회차에 고치지 않는다. review-r2.md의 관찰 1~3이다.

1. 판 표시가 원문 상수다. 접점 7이 판을 주게 되면 있는 값을 "제공 안 됨"으로 보인다.
2. `KnowledgeQuery::label()`이 화면 이름이라는 주석이 없다.
3. 시험용 `KnowledgeQuery::decode`가 공개 표면이다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 보류: 후속 후보 1~3은 이번에 고치지 않는다. 1(판 표시 상수)은 접점 7이 판을 주게 될 때, 2(label 주석)와 3(시험용 decode의 공개)은 조립 2차나 다음 지식 작업에서 다룬다.
- 리뷰 깊이: 가벼운(시험을 더하는 회차다. 고친 결함마다 변이 하나).

## 범위

위 결함만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서와 fix-r2 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\report-r3.md(형식은 r2와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 80549f9078fc041ad1989613822e9aa4a821c735`
- 창의 마지막 줄: `REPORT T074 r3 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.
