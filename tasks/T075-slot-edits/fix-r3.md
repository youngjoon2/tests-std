# T075 r3 수정 전달
- task: T075-slot-edits | round: 3 | based_on: review-r2.md
- rebase: 필요 없음. 브랜치 `task/T075-slot-edits`의 r2 커밋(c29d767b08426d8cec12c2b63cf1e76a1a39228f)에 이어서 커밋한다(지금 main 4e642fd 위의 시험 병합에 충돌이 없다).

## 반드시 고칠 결함

review-r2.md의 F1을 그대로 옮긴다.

**F1 [주요] 대신된 요청의 늦은 결과가 지금 미리보기로 게시되지 않는다는 것을 시험이 보지 않는다.** 수용 기준 7("계산 중에 새 미리보기를 요청하면 앞의 결과가 지금 미리보기로 게시되지 않는다", "시험 실행기의 순서 제어로 재현한다")과 결정 3("마지막 요청이 이긴다").

- 실패 방식
  - `crates/hbs_project/src/service/slots.rs`의 완료 처리에서 `&& state.id == id`를 빼도 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다. 같은 기준으로 A, 그다음 B를 요청하고, B가 계산 중일 때 A가 끝난다.
    - 지금 미리보기(ID는 B)의 상태가 A의 결과로 `Ready`가 된다. 화면은 B의 미리보기로 A의 바뀌는 셀과 영향을 보인다.
    - 그때 B의 ID로 반영하면 A의 편집이 제출된다. ID 검사, freshness(같은 stamp·세대), Worker의 stamp 재검사를 모두 통과한다.
- 지금 시험이 잡지 못하는 이유
  - `latest_request_wins_and_catalog_generation_invalidates_without_retargeting`은 첫 계산 하나만 멈춘다.
  - 풀어 준 뒤 앞 계산의 완료와 기다리던 요청의 계산이 한 번에 모두 끝나므로, 최종 상태만 본다.
  - 앞 계산이 끝나고 마지막 요청이 아직 계산 중인 사이의 상태를 단정하는 시험이 없다.

## 후속 후보

이번 회차에 고치지 않는다. review-r2.md의 관찰 1이다.

1. legacy Timeout 헤더 파일에서는 슬롯 창 쓰기와 슬롯·TC 복제가 `UnavailableColumn`으로 거절된다. 화면(M2-C)이 그 원인을 보여야 하고, 이것을 접점 2 문서 14절에 적어 둘 수 있다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 보류: 후속 후보(legacy Timeout 파일에서 슬롯 창과 복제가 UnavailableColumn으로 거절되는 것을 문서와 화면에 보이기)는 이번에 고치지 않는다. M2-C(슬롯 편집 화면)에서 다룬다.
- 리뷰 깊이: 가벼운(시험을 더하는 회차다. 고친 결함마다 변이 하나).
- 배분: dev-a의 T081 r2 뒤. 그때 main이 움직였으면 매니저가 rebase 줄을 고친다.

## 범위

위 결함만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서와 fix-r2 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T075-slot-edits\report-r3.md(형식은 r2와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md -ChangeBase 93c83413f65ad598046ba4ca2642bcd0c77fd823`
- 창의 마지막 줄: `REPORT T075 r3 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.
- 빌드: gate는 `tools\gate.ps1` 그대로 돌린다(이제 `-j 2`). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
