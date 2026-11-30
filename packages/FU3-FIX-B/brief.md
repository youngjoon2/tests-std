# FU3-FIX-B 독립 리뷰의 고침: 화면 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. GUI 실물 확인은 그 문서의 같은 이름의 절대로 허락한다. 이 worktree는 `D:\hbstudio-wt\g2`다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/FU3-FIX-B`, base main `baf777ae1c651f362e49959613a56c718b08ebd2`.
- **판정.** `D:\hbstudio-wt\coord\packages\FU3-REVIEW\judgment.md`를 끝까지 읽는다. 네 몫은 그 「나눔」의 FU3-FIX-B 줄과 J86, J87이다.
- **결함의 글.** 결함과 실패 방식은 아래 파일에 있다. 고치는 방법은 네가 정한다.
  - 같은 폴더의 `review-B.md`(B-F1~F4)
  - `review-C.md`(C-F2, C-F11~F17, C-F22, C-F24)
  - `review-D.md`(D-F2, D-F3)
  - 판정 파일 `packages/FR/judgment.md`의 J80의 2와 J81의 1

## 목표 (판정의 요지)

- **B-F1(J86).** 원문·CSV 도구 줄에서 진단 수와 팩 항목이 겹치지 않는다. 두 언어, 두 테마, 확대·축소에서 진단 수의 아이콘과 숫자가 온전하다. 그 상태(범위 있음, 미검증 팩, +4)를 잡는 창 없는 시험이 있다.
- **B-F2(J87).** 잘린 덩이의 줄은 온전한 글을 툴팁에 지닌다. 단계 Details, 다이어그램 Selected와 머리 줄이 그렇다. 시험이 있다.
- **B-F3.** 첨부 칩 줄이 다시 재는 동안 사라지지 않는다.
- **B-F4.** 팩 표시 글을 한 곳에서 짓는다.
- **J80의 2.** Timeline 역할 이름의 크기가 견본 `--lbl`이다.
- **J81의 1.** 프로젝트 범위 문제 패널의 현재 층은 신선도 낱말과 아이콘을 생략한다(`ux.md` 3절). 열린 문서 범위와 같다. 시험이 있다.
- **C-F2, C-F11~F17, C-F22, C-F24.** 리뷰가 이름 붙인 변이를 잡는 시험이 있다. fixture는 손으로 만든다(TS-5).
- **D-F2, D-F3.** 계약 문서의 낡은 시험 이름과 화면 글(`hbs_view_steps.md`, `hbs_view_diagram.md`)을 코드에 맞춘다. `scenario-csv.md`의 괄호도 맞춘다.

## 수용 기준

1. 위 항목마다 고침과 그것을 잡는 시험이 보고에 있다. 시험은 고치기 전에는 실패하고 고친 뒤에는 통과한다.
2. 장면 도구로 다시 찍은 그림이 보고에 있다:
   - +4 영어 CSV 도구 줄
   - +4 단계 Details
   - Timeline 역할 이름
   - 프로젝트 범위 문제 패널(장면이 있으면)
3. 핵심 gate PASS(기본 설정).

## 하지 않는 것

- `scope.txt` 밖은 고치지 않는다. 그 몫은 FU3-FIX-A, FU3-FIX-C, FU3-FIX-D다. 설명서·기능 사양서·코드 지도의 몫은 「문서에 고칠 것」에 적는다.

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-FIX-B <커밋> gate=PASS|FAIL`.
