# KEY-N1 보고
- rev: 24 | package: KEY-N1 | status: done
- branch: pkg/KEY-N1 | commit: c3df05397895b0ec7cebaf8ddb879bf6c7f8e3d2 | gate: PASS

> 주도 세션이 옮김(요약).

- **구현.** 골격 함수 여섯을 구현하고 `NotInThisStage`와 `KeymapError`를 지웠다. 더한 읽기는 `shown_key`와 `composition_bindings`다.
- **시험 44개.**
  - 키 696개와 둘짜리 4000개의 왕복, 오류 넷
  - `keymap.cases` 15사례를 그대로 맞춘다.
  - 잠긴 묶음 속성 시험 1500벌
  - 충돌 넷
  - panic 없음: 트리 6000, 글 20000
- **11.3 읽기.** 인라인 배열은 행이 아니다(`not-rows`). 수식키 자리의 모르는 낱말은 `unknown-key`다. 트리와 글이 어긋나면 raw는 빈 글이다.
- **빈 곳 셋.**
  - 고정 기본 묶음이 `make_safe`나 `no-key` 동작에 붙을 수 있다.
  - 한 동작의 문맥이 겹칠 수 있다.
  - 고정 묶음과 같은 키의 사용자 `bind`에 이유가 없다.
- **요청.**
  - 바이트 → `parse_toml` → `decode`의 속성 시험을 둘 곳을 정해 달라.
  - 빈 곳 셋을 정해 달라.
  - `proptest`를 dev 의존으로 둘지 정해 달라.

REPORT KEY-N1 c3df05397895b0ec7cebaf8ddb879bf6c7f8e3d2 gate=PASS
