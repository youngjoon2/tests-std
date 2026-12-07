# UXR-DOC3 물결 3 문서의 끝 정리 (문서만, N 차선, Opus)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`를 끝까지 읽는다. GUI 실물 확인은 없다.

## 문제와 목표

UXR-DOC2가 base로 삼은 커밋 뒤에 UXR-T2와 UXR-T3이 들어왔고, UXR-DOC2의 범위 밖에 낡은 줄이 남았다. 남은 것을 닫아 문서가 지금 main을 말하게 한다. 원천은 코드와 시험이다.

1. `packages\UXR-T2\report.md`의 「문서에 고칠 것」 모두. 설명서에서 앞 모습을 적은 두 자리(변경 검토의 포커스, 「지금 판의 한계」의 허가 목록)와 이어받기 3.4절. 물결 3의 구현이 끝났으므로 이어받기의 「지금 상태」와 「열린 일」.
2. `packages\UXR-T3\report.md`의 「문서에 고칠 것」과 `packages\UXR-T3\review.md`의 F1(회수의 오류에는 원문 표지가 없고 두 언어에 같은 글이 나온다: ADR 0070의 이름 붙은 한계, 3단계 엔진 꾸러미 뒤의 언어 꾸러미).
3. `packages\UXR-DOC2\report.md`의 「문서에 고칠 것」 가운데 문서 줄.
4. `packages\GATE-SPLIT\report.md`의 요청 2 가운데 `hbs_cli.md`.
5. 이어받기의 열린 일에 하나를 더한다: 시험이 띄우는 진짜 `hbs.exe`가 이 PC의 `%LOCALAPPDATA%\hbstudio`를 쓴다(코드로만 봄). 꾸러미 TEST-STORE가 맡는다.

## 범위 밖

코드와 시험(주석 포함). 설명서의 사진. ADR의 본문. 제품이 계약을 어긴 곳을 찾으면 문서를 제품에 맞추지 말고 보고에 적는다.

## 수용 기준

1. 위 다섯의 줄마다 한 일의 표가 보고에 있다. 적은 동작마다 코드나 시험의 근거가 있다.
2. 자동 시험으로 확인한 것, 소유자 확인이 필요한 것, 실장비 미검증을 섞지 않는다.
3. 문서를 읽는 시험이 통과하고 링크가 살아 있고 private 값이 없다.
4. 핵심 gate PASS.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\t2-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 글을 다 썼는데 아직 없으면 턴을 `WAIT UXR-DOC3`으로 끝낸다.

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-DOC3 <커밋> gate=PASS|FAIL`.
