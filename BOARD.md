# BOARD
updated: 2026-11-17 14:52 | Instruction-Rev: 10 | main@db6eb47 | origin: 동기 | Codex 한도: 정상

진행 중인 것만 짧게 적는다(사용자 지시 2026-11-17: "개발단계니까 개발 리뷰 반영을 제외하고 복잡한 프로세스 지양하자", `docs\process\manager.md` 1절). 병합된 작업의 이력은 `git log`와 `tasks\`에 있다. 13:23까지의 긴 보드는 coord  `BOARD.md`다. 결정은 `notes\manager-decisions-M5-M7.md`.

## 사용자 요약
- main에 있는 것: M1~M4의 코어 전부, M5·M6의 앞 조각들(14:05 T043: AI용 조회 전용 지식 통로, 14:18 T053: 실행 상태, 14:45 T046: AI 대화와 턴의 조율), UI의 첫 조각 둘(T049: gpui와 빈 창, T054: 위젯 키트 1차와 견본 창. 13:59 병합). 제품 화면은 아직 빈 창 하나다. 실제 hilbench 연동은 전부 미검증이다(대역과 가짜 서버로만 확인).
- 작업 중: dev-a T058(한글 입력창), dev-b T061 r2(U3b 모델 계층의 서비스. 뷰 U4~U6이 기다린다). 리뷰 중: T055(셸과 키트의 영역 범위 포커스 순환). 초안 중: M5 A3·A5(reviewer-hbstudio-2). 다음: 원문 뷰(U4).
- 사용자 확인 둘이 기다린다: T049의 빈 창(2분), T054의 키트 견본(약 9분). 아래 표.
- 13:2x 사용자 결정: lock을 바꾸는 작업도 바꾸는 패키지 항목이 다르고 새 외부 패키지가 겹치지 않으면 함께 진행한다(옛 결정 대기 16번 (가)). 개발 → 리뷰 → 수정 밖의 절차는 가볍게 한다.

## 사용자 확인
| 무엇 | 할 일 | 기대 |
|---|---|---|
| T049 빈 창 (2분) | `D:\hbstudio-wt\review-2\target\release\hbstudio.exe`를 빈 폴더에 복사해 탐색기로 실행하고 제목 표시줄의 X로 닫는다. 다시 실행해 Alt+F4로 닫는다 | 제목이 hbstudio인 빈 창 하나, 콘솔 창 없음, 닫으면 프로세스가 남지 않음(닫은 뒤 알려 주시면 매니저가 프로세스를 확인한다) |
| T054 키트 견본 (약 9분) | PowerShell에서 `& 'D:\hbstudio-wt\dev-b\target\release\examples\gallery.exe'`. 먼저 파일의 SHA-256이 `4901D386D14539DDCD195A06EB531BE5D9D7B72793093711709FA89E7762A1A5`인지 본다(다시 빌드되면 바뀐다). 점검표 12항목은 `tasks\T054-widget-kit\report-r1.md`의 "사용자 확인 필요" | 항목마다 정상 / 문제 / 미확인. 스파이크의 테마·목록 점검을 대신한다 |
| 뒤에: T058 한글 입력(15분), T055 셸 | 나오는 대로 안내한다 | |

## 결정 대기 (말씀이 없으면 적힌 방향대로 간다)
| # | 여쭐 것 | 지금 방향 |
|---|---|---|
| 2 | dev-b를 인자 없는 `ccodex`로 다시 띄울지(지금은 매니저가 `-m`, `-c`를 붙여 띄운 세션) | 그대로 둔다. 정상 동작 중 |
| 5 | Zed의 코드 자체를 가져올지(UI·테마·설정·AI 대화 코드는 GPL) | 가져오지 않는다. 모양·구성·동작만 따른다 |
| 6 | 2026-11-16 23:11~23:33(T004)과 21:14~21:34(T002)에 개발자가 창 목록·창 상태 읽기 도구를 썼다. 사용자의 다른 창이 읽혔을 수 있다 | 사용자가 판단한다. 재발 방지는 했다(`AGENTS.md` 3절) |
| 7 | rustup에 남은 쓸 수 없는 GNU 툴체인 폴더(약 0.8 GiB. 10:13의 이동으로 지금은 `D:\rust-home\.rustup` 아래) | 매니저가 지운다(권고). 답을 기다린다 |
| 8 | 00:3x에 메모리 부족으로 중단된 변이 시험의 재실행, 새 Codex 창 dev-c·dev-d의 사용 | 재실행하지 않고, 두 창은 쓰지 않는다 |
| 9 | 설정 목록(ADR 0009·0011. 계획 5.5의 넷에서 늘렸다) | 이대로 |
| 11 | C: 여유 공간 | 지켜본다. 15 GiB 아래로 내려가면 배분을 멈추고 알린다 |
| 12 | 세션들이 관리자 권한으로 돈다 | 그대로 둔다 |
| 14 | coord 이력의 옛 커밋 다섯에 사용자 프로필 아래 경로의 글자가 남았다(파일에서는 지웠다) | 그대로 둔다. 이력을 고쳐 쓰지 않는다 |
| 17 | **사용자 파일의 자리**(설정 파일, UI 상태 파일, AI 작업공간. `quality-rules.md` ST-6이 "미정"). 셸(T055)은 이것 없이 간다. 파일을 읽고 쓰는 작업(모델 계층) 전에 정한다 | (가) 권고: Zed처럼 나눈다. 설정은 Roaming AppData 아래 `hbstudio\`, UI 상태와 AI 작업공간은 Local AppData 아래 `hbstudio\`. 폴더는 Windows의 known folder API로 얻는다(환경 변수를 읽지 않는다). (나) 셋 다 Local AppData 아래 한 곳 |

## 세션
| 세션 | 종류 | pane | 작업 폴더 | 지금 | last_seq |
|---|---|---|---|---|---|
| manager-hbstudio | claude | w1:p1 | D:\hbstudio | - | - |
| reviewer-hbstudio-1 | claude | w1:p3 | D:\hbstudio (review worktree `D:\hbstudio-wt\review`) | 쉰다(14:35). 다음: 리뷰가 오는 대로 | - |
| reviewer-hbstudio-2 | claude | w1:p5 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-2`) | T055 리뷰(요청 14:52). 그 뒤 M5 A3·A5 초안(14:46 부탁), T061·T058 리뷰 | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T058 r1 (14:52 배분). T055는 리뷰 중 | 986 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T061 r2 (14:42) | 966 |
| dev-c, dev-d | codex | w1:p7, w1:p8 | worktree만 만들어 두었다 | 쓰지 않는다(결정 대기 8) | - |

## 작업 (진행 중과 다음)
| id | 제목 | 담당 | 상태 | 브랜치 | 다음(누가) |
|---|---|---|---|---|---|
| T055 | 셸과 패널 등록(`hbs_shell`, 접점 4)과 키트의 영역 범위 포커스 순환 | dev-a | 리뷰 중(r2 보고 14:49, gate PASS) | task/T055-shell | 리뷰(reviewer-hbstudio-2, 요청 14:52) → 병합 → 사용자 셸 점검 |
| T058 | 한글 입력창(`hbs_ui`, 접점 3에 더하기) | dev-a | 작업 중(14:52, 기준 db6eb47. T055가 먼저 병합되면 rebase) | task/T058-text-input | 보고 → 리뷰(reviewer-hbstudio-2) |
| T061 | 모델 계층의 서비스(U3b, gpui): 열린 문서, revision과 낡음, 백그라운드 계산, 공유 선택. 뷰 U4~U6이 이것을 기다린다 | dev-b | r2 작업 중(14:42, brief-v2). r1은 지시서가 내부 의존을 gpui만 승인했고 포그라운드 편집 요구가 hbs_doc의 전체 재해석과 부딪쳐 멈췄다 | task/T061-model-services | 보고 → 리뷰(reviewer-hbstudio-2) |

## 리뷰 대기열
| 작업 | 회차 | 커밋 | 요청 | 상태 |
|---|---|---|---|---|
| T055 | r2 | ffab4b3b65677b143b9dc82ec1af5e29be51e8c0 | 14:52 | 리뷰 중(reviewer-hbstudio-2) |

## 운영 메모 (계속 유효한 것만)
- Codex의 `/new` 대화상자("Where should the new conversation run?")는 매니저가 1번으로 답한다(사용자 허락 2026-11-16). 모델 변경·업데이트·로그인·결제의 대화상자는 사용자에게 묻는다. 세션·창을 열거나 닫지 않는다.
- 실제 AI 에이전트를 띄우는 실행은 지시서가 명시한 경우만 한다. 제품은 띄우기 전에 사용자 확인을 받는다(ADR 0012).
- 메모리 여유가 적다. cargo는 worktree마다 하나씩, gpui가 든 빌드는 `-j 4`.
- 기록만 해 둔 후속 후보: T046 리뷰 경미 1(취소한 턴 다음의 정상 턴을 지키는 시험이 없다)과 관찰 5(대화를 모델 계층에 붙이는 지시서는 hbs_project의 승인 목록에 hbs_catalog와 hbs_knowledge_mcp를 넣는다), T053 리뷰 관찰(사건 비우기는 호출자가 EventDriver를 모델 수명 내내 돌리는 데 기댄다. gpui 연결 작업의 수용 기준으로 옮긴다), T060 리뷰 관찰 2(대역 계약 시험과 `hbs_agent` 시험 지원의 drive가 같은 꼴. 드문 실패가 보이면 작업으로), T049 리뷰 관찰 1(gate의 gpui 규칙이 이름으로만 본다), 옛 보드의 gate 후속들.
