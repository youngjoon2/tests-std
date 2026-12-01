# BB3-FIX-TAIL 수정 회차 2 (주도 세션, 판정 J106)
- reviewed_commit: 66523e805037186a832765cac91fa94842052719

수정 회차 1의 보고(`report-2.md`)를 받아들인다. 요청 1을 받아들인다.

## 할 것
- **N4.** `crates/hbs_assist/src/unopened.rs`가 열지 않은 파일의 거부 세부에 `IoFailure::message`(코드 없는 오류면 표준 라이브러리의 영어 글)를 그대로 싣는다. J85 규칙(운영체제 코드가 있으면 그 시스템의 글, 없으면 `시스템의 글 없음` / `No system text`)에 맞춘다. 두 언어의 시험, 계약 `hbs_assist.md`, 바뀐 글이 설명서나 용어집에 있으면 그것도 고친다. `scope.txt`에 `crates/hbs_assist/**`와 `docs/interfaces/hbs_assist.md`를 더했다.
- 같은 꼴을 `hbs_assist` 안에서 더 찾으면 같이 고치거나, 사람의 글이 아닌 까닭을 적는다.

같은 worktree와 가지에 커밋을 더하고, 핵심 gate를 다시 통과시키고, 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N4). 마지막 줄은 `REPORT BB3-FIX-TAIL <커밋> gate=PASS|FAIL`.
