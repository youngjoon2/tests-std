# FU3-FIX-D 독립 리뷰 뒤의 문서 마무리 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 이 꾸러미는 GUI를 띄우지 않는다. 코드는 고치지 않는다(문서 꾸러미).
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/FU3-FIX-D`, base는 `scope.txt`의 `base`(독립 리뷰의 고침 셋이 든 main)다.
- **판정.** `D:\hbstudio-wt\coord\packages\FU3-REVIEW\judgment.md`의 FU3-FIX-D 줄과, 조율 가지 `packages/FR/judgment.md`의 J84~J91이다.
- **함께 도는 꾸러미.** FU3-FIX-E(g1)가 엔진이 쓴 글의 자리(J91)를 고친다. 계약 문서(`docs/interfaces/`)는 이 꾸러미의 범위가 아니다. 설명서와 기능 사양서는 J91의 규칙(엔진이 쓴 글도 「글의 자리」를 따름)으로 적는다.

## 문제와 목표

1. **R1 리뷰 D의 남은 넷(`packages/FU3-REVIEW/review-D.md`).**
   - D-F4: 설명서의 AI 조작 줄을 계약 59와 같은 조건으로 적는다. 다음 세 가지가 여기에 든다.
     - 「글의 자리」(J84): 안은 상대 경로, 밖은 역할 이름, 고른 파일은 받은 인자.
     - 경로 거부의 까닭(J85).
     - 가림은 앱이 지은 글에만 쓴다는 것(J68).
   - D-F5: `docs/process/lead.md` 1장 표와 `CLAUDE.md`의 Codex 세션 예외가 설계 목차 D3와 같은 사실을 든다. UIX-B와 BB2·BB2-FIX의 두 Codex 세션이 그것이다.
   - D-F6: 문서 목차(`docs/README.md`, `docs/README.ko.md`)에서 `third-party/README.md`에 닿는다.
   - D-F7: 기능 사양서 FS-PCK-5의 「확인한 자리」와 1.14절의 펼침표·행 아이콘 색 줄을 고친다.
2. **R2 고침 꾸러미의 「문서에 고칠 것」.** 원천은 조율 가지의 다음 보고다.
   - `packages/FU3-FIX-A/report.md`(1회차)와 그 2회차(`packages/FU3-FIX-A/report-2.md`)
   - `packages/FU3-FIX-B/report.md`
   - `packages/FU3-FIX-C/report.md`
   - `packages/FU3-CONF/report.md`
   - 항목마다 지금 코드에서 사실을 다시 확인하고 고친다. 보고의 말을 그대로 옮기지 않는다.
   - `docs/spec/ux.md` 3절에 FU3-FIX-A가 지은 새 고정 글을 더한다. 경로 거부의 까닭 넷과 역할 이름 아홉(`엔진 폴더` 포함), 각각 두 언어다.
3. **R3 이어받기 안내(`docs/process/handover.md`).**
   - 머리의 기준 커밋을 이 꾸러미의 base로 바꾼다.
   - 2.1절에 다음을 더한다: FU3-CONF, 독립 리뷰 FU3-REVIEW, 고침 FU3-FIX-A·B·C. 근거는 판정 파일의 절이다.
   - 3.1절에 새 소유자 확인을 더한다. 조율 가지 `packages/FR/owner-checks.md`의 N절과 같다.
   - 3.4절의 줄마다 지금 상태를 맞춘다.
     - 「닫힘(꾸러미 FU3-DOC)」 두 줄에는 병합 커밋 `76d88d55`를 적는다(J81의 2).
     - J78의 적합성 기한 줄은 FU3-CONF로 닫혔고, 남은 한계는 다른 프로세스의 부하다(J83).
     - 이번에 닫힌 리뷰 지적, 그리고 새로 열린 줄을 반영한다. 새로 열린 줄은 다음과 같다:
       - J88의 C-F22 손 조립 레지스트리, 프로젝트 범위 장면, J86의 404 DIP 한계
       - J90의 흔들리는 자체 시험 `tokens-vanishing-slot-file-is-busy`와 `hbs_driver_std`의 dev 의존 `hbs_text`
       - FU3-FIX-C의 C-F7(받기 큐 16과 testkit API)
4. **R4 품질 규칙(`docs/architecture/quality-rules.md`) TS-11.** 감독기에 `supervise_alone`(FU3-CONF)을 덧붙인다.

## 필독
- worktree의 `AGENTS.md` 전체(특히 2·10·13절).
- 위 R1~R4의 원천 파일, `docs/process/handover.md` 전체.

## 수용 기준
1. R1~R4의 항목마다 고침 또는 이유가 보고에 있다. 항목 번호와 원천 보고를 적는다.
2. 문서 안의 코드 이름이 base의 트리에 있다. 보고에 확인한 방법을 적는다.
3. 핵심 gate PASS(`links` 단계 포함).

## 추측 금지
- 코드에 없는 동작을 문서에 쓰지 않는다. 판정이 없는 어긋남은 고치지 말고 보고한다.
- 결정 기록(`docs/adr/`)의 승인된 본문은 고치지 않는다.

## 보고
공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-FIX-D <커밋> gate=PASS|FAIL`.
