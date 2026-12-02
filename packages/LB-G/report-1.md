# LB-G 보고
- rev: 24 | package: LB-G | status: done
- branch: pkg/LB-G | commit: dc79a58ea1c130b3f3ecb9a4a06acf257ae7555e | gate: PASS

> 주도 세션이 옮김(요약).

- **앱이 로컬 층을 보낸다.** `saved_bench_files`가 두 층을 읽는다. 로컬 층을 읽지 못하면 그 누름이 끝나고 엔진에 아무것도 보내지 않는다.
- **값마다의 층.** 선언 행은 `LayeredBench`에서, 관찰 행은 엔진 근거의 `source`에서 온다. 주소가 없으면 `쓸 수 없음(주소 없음)`이다.
- **「이 PC」 구역.** `LocalSection`이 확정 즉시 범위 패치로 쓴다. 디스크가 바뀌었거나, 무장 중이거나, 문서가 dirty면 쓰지 않는다.
- **그 밖.** 안전 잠금에 `BenchLocal`을 더했다. 탐색에 `이 PC` 자식 행이 생긴다.
- **시험.** 재생 엔진이 받은 몸과 손 sha256을 견준다. 읽을 수 없는 층에서는 journal이 비어 있다. 구역의 바이트와 국소성도 본다.
- **요청.** 결정 2(스냅샷 대신 패널 선언과 엔진 근거), 결정 3(즉시 쓰기), 결정 5(안전 잠금)를 확인해 달라. `runtime.md`도 고쳐 달라.

REPORT LB-G dc79a58ea1c130b3f3ecb9a4a06acf257ae7555e gate=PASS
