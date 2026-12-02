# SUITE-N1 수정 회차 2 (주도 세션)
- reviewed_commit: 3f7ec94764f30700708aaafaa4ef89990199d6cd

- **N1.** main `68be7acc7602468f36567b3f54f89e95bc3bca94`(KEY-N1, CALC-N2 병합)을 이 가지에 합친다.
  - 충돌은 `docs/spec/functional-spec.md`다. 두 쪽을 모두 남긴다.
  - CALC-N2가 `tools/`와 앱 폴더를 바꿨으니, 합친 뒤 핵심 gate는 새 도구로 돈다.
  - `scope.txt`의 base를 그 커밋으로 옮겼다.
- 핵심 gate를 다시 통과시킨다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1).
- 마지막 줄은 `REPORT SUITE-N1 <커밋> gate=PASS|FAIL`.
