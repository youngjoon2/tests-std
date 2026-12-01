# BB3-FIX-FN 수정 회차 1 (주도 세션)
- reviewed_commit: 25b22d63332127c667d7c73d36b4753bda570642 (주도 세션이 보고를 받음, J100)

## 결함

**N1 [주요] 바꾼 발췌 꼴(FN-F9)을 기대하는 범위 밖의 시험이 옛 꼴로 남았다.**
- 자리: `crates/hbs_assist/src/display.rs` 539·540행. 보고의 요청 1이다.
- 실패 방식: 전체 gate에서 이 시험이 실패한다. 기대는 `… EXAMPLE.exe ff 01`이고, 제품의 새 꼴은 `… EXAMPLE.exe · ff 01`이다.
- 범위: `scope.txt`에 `path crates/hbs_assist/src/display.rs`를 더했다.
- 같은 꼴이 다른 크레이트에도 남았는지 찾는다. 범위 밖이면 보고한다.

## 판정 (J100)
- **보고의 요청 2.** `hbs_engine_client/tests/real/mod.rs`의 `Lease` 사본은 열어 둔다. 크레이트가 달라 `hbs_cli`의 시험 도움을 쓸 수 없다. 이어받기 안내 3.4절의 열린 줄이다.
- **보고의 요청 4.** 조작 서버의 인자 오류는 1로 둔다. 계약 59 6.1절이 그 코드와 글을 적었다. `control-mcp` 정책은 바꾸지 않는다.

## 할 것
- N1을 고치고, 같은 worktree와 가지에 커밋을 더한다.
- 핵심 gate를 다시 통과시킨다.
- `report.md`의 본문을 새로 써서 마지막 메시지로 낸다. 「변경 요약」 맨 앞에 N1에서 한 일을 적는다.
- 마지막 줄은 `REPORT BB3-FIX-FN <커밋> gate=PASS|FAIL`이다.
