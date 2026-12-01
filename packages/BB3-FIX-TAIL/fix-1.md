# BB3-FIX-TAIL 수정 회차 1 (주도 세션, 판정 J105)
- reviewed_commit: d3da4e0aa55aaa2d6943455b5f4b431bd5f02036

1회차 보고(`report-1.md`)를 받아들였다. 보고의 요청 셋을 아래처럼 판정한다. N1~N3을 이 회차에서 한다. 범위(`scope.txt`)를 넓혔다.

## 할 것

**N1. 시험 이름 (요청 1, 받아들임).** `held_path.rs`의 `a_folder_that_is_a_reparse_point_holds_the_names_below_it`이 이름으로 J101이 바로잡은 주장을 한다.
- 시험 이름을 사실에 맞게 바꾼다.
- `docs/interfaces/hbs_files.md`의 시험 목록도 함께 바꾼다.

**N2. `io_text_in`의 `ErrorKind` 철자 (요청 2, J85에 맞춘다).** `hbs_workspace::document_words::io_text_in`은 지금 글이 비고 운영체제 코드도 없으면 `ErrorKind`의 `Debug` 철자를 낸다.
- 바꿀 동작: 운영체제의 오류 코드가 있으면 그 시스템의 글을 싣는다. 없으면 `시스템의 글 없음` / `No system text`다. 표준 라이브러리의 영어 표시 글도 시스템의 글이 아니다(J85).
- 맞출 문서: 계약 `hbstudio.md`의 문구 함수 표 ER-2, `hbs_workspace.md`
- 시험: 두 언어로, 코드 있음과 코드 없음을 함께 본다.
- 그 함수를 쓰는 다른 화면의 글이 바뀌면 바뀐 곳의 목록(전과 뒤)을 보고에 적는다.

**N3. 문서.** 1회차 보고의 「문서에 고칠 것」 셋과 N2가 바꾼 사실을 고친다.
- 설명서 「AI가 제안한 새 파일」의 글 표
- 코드 지도 `app.md`
- 용어집의 `시스템의 글 없음`

**요청 3(새 파일 메모의 두 꼴)은 그대로 둔다.**
- 대상을 쥐지 않은 경우는 오류 값이 없는 다른 경우다.
- 설명서의 글 표가 두 꼴과 각각의 경우를 적는다(N3에 포함).

## 보고

- 같은 worktree와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.
- 핵심 gate를 다시 통과시킨다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다. 「변경 요약」 맨 앞에 N1~N3마다 한 일을 적는다.
- 마지막 줄은 `REPORT BB3-FIX-TAIL <커밋> gate=PASS|FAIL`이다.
