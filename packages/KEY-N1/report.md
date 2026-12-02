# KEY-N1 보고 (수정 회차 1)
- rev: 24 | package: KEY-N1 | status: done
- branch: pkg/KEY-N1 | commit: 937c81603846dd08b1d24a8551526e7dc602bdd3 | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **빈 곳 1.** `no-key` 동작의 기본 묶음은 고정이든 아니든 거절한다(`DefaultForNoKey`).
  - 예외는 확인 창 취소인 키 하나짜리 고정 `escape`다.
  - `make_safe`에는 그 예외도 없다.
- **빈 곳 2.** `CatalogError::DuplicateContext`.
- **빈 곳 3.** 고정 묶음과 같은 키·문맥의 `bind`는 `fixed-key`로 거절한다(8.1의 9). `check_candidate`도 같다.
- **시험.** 47개, 손 fixture 기대는 그대로다.
- **요청.** 빈 곳 1의 예외(고정 `escape`)를 확인해 달라.

REPORT KEY-N1 937c81603846dd08b1d24a8551526e7dc602bdd3 gate=PASS
