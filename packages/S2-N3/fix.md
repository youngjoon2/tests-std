# S2-N3 수정 회차 (문서만)
- reviewed_commit: c17605f4a6bf54deee5f4a30c2357f240fd73c8f | base: 61b3063c394f48fb1e313ef5dbb1a4126d69d973 | 검토: 없음(주도 세션이 보고서를 읽고 정했다, `S2-C\decisions.md` 17절)

보고서의 요청 1과 2를 받아들였다. 코드는 고치지 않는다. `docs/interfaces/hbs_text.md`만 고친다. 같은 worktree와 가지에 커밋을 더하고, 핵심 gate를 다시 통과시키고, `report.md`를 그 자리에 새로 쓴다.

D1. 4.8절 8번: 홀로 있는 CR로 끝나는 내용은 CRLF 줄에도 있다(`a\r\r\n`의 내용은 `a\r`). "둘이다"와 (a)의 문장이 그 경우를 포함한다. 동작은 4번과 6번이 정한 그대로다.
D2. 4.8절 밖에 남은 단계 문장이 지금의 코드와 맞는다: 머리의 상태, 코드 블록의 `NotInThisStage` 줄, 2절의 두 갈래 문단, 5절의 "S2-N3 전에"와 두 거절의 차례 문장(이제 4.8절 10번이 정했다), 7절 표의 `move_lines` 행, 9절의 2단계 문단(`tests/skeleton/`은 없다).
