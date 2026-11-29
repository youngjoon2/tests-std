# UIX-B 소유자 리뷰 회차의 세 번째 고침 (주도 세션)

- reviewed_commit: 46e83e37e9c72f2f3189217c231cd361ceb7d9a6(UIX 가지. 네 끝 커밋 `4fecef74`가 합쳐진 판) | 결정: ADR 0054
- 주도 세션이 네 가지 `pkg/UIX-B`를 이 커밋으로 빨리 감기(fast-forward)했다. `D:\hbstudio-wt\g2`의 HEAD가 이 커밋이다. 범위 파일의 base도 이 커밋으로 옮겼다.
- 먼저 `D:\hbstudio-wt\coord\packages\UIX\owner-review-3.md`를 끝까지 읽는다. 고칠 것은 거기 1절의 표 넷(`compare-A3.md`~`compare-D3.md`, 같은 폴더)에서 네 몫(`D:\hbstudio-wt\coord\packages\UIX\owner-review.md` 3절 나눔의 오른쪽 열: 뷰 크레이트)이다. 2절의 판정 J45~J55와 앞의 J9~J44를 따른다.
- 차례는 `owner-review-3.md` 3절이다. 새 키트 자리가 필요 없는 뷰의 줄을 먼저 한다. UIX의 키트·셸 커밋을 주도 세션이 알리면 그 커밋을 네 가지에 합치고(`--no-ff`, 충돌은 네가 푼다) 나머지를 한다.
- 끝: 네 크레이트의 시험과 clippy가 통과한다. 핵심 gate가 조립(`hbstudio`) 시험으로만 실패하면 그 시험 이름과 까닭을 보고에 적는다. 바뀐 화면을 이 가지의 장면으로 찍어 견본과 견준다. `report.md`를 그 자리에 새로 쓴다. 「변경 요약」 맨 앞에는 네 몫의 줄마다 파일 이름을 붙인 번호로 고침 또는 이의와 근거를 적고, 「문서 몫」에는 공통 문서에 넣을 바뀜을 적는다. 마지막 줄 `REPORT UIX-B <커밋> gate=PASS|FAIL`.
- 커밋 메시지는 영어로 핵심만, 귀속 줄 없이 쓴다.
