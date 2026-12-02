# KEY-N2 보고 (수정 회차 1)
- rev: 24 | package: KEY-N2 | status: done
- branch: pkg/KEY-N2 | commit: e10b24d9c56669b4023856c1db1c723f2b3720e8 | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **읽기 4.** 새 머리 앞의 빈 줄은 하나다. 마지막 줄이 이미 빈 줄이면(빈칸·탭만 있는 줄 포함) 더하지 않는다.
- **왕복.** 속성 시험 `a_removed_row_appended_again_gives_the_bytes_back`(256건)과 손 시험을 더했다. 기존 국소성 시험 둘에도 왕복 검사를 넣었다.
- **정책.** `knowledge-files-digest`에 함수 셋을 더했다. 자체 시험은 590 PASS다.
- **예외.** 끝 줄바꿈이 없는 문서는 지우고 다시 더하면 줄바꿈 하나가 늘어난다. 지우기 규칙 (c) 때문이다. 앱이 쓰는 파일은 늘 줄바꿈으로 끝나므로 이 예외에 닿지 않는다. 42.1의 4에 적었다.

REPORT KEY-N2 e10b24d9c56669b4023856c1db1c723f2b3720e8 gate=PASS
