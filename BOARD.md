# BOARD
updated: 2026-11-17 16:46 | Instruction-Rev: 10 | main@3100ed9 | origin: 동기 | Codex 한도: 정상

진행 중인 것만 짧게 적는다(사용자 지시 2026-11-17: "개발단계니까 개발 리뷰 반영을 제외하고 복잡한 프로세스 지양하자", `docs\process\manager.md` 1절). 병합된 작업의 이력은 `git log`와 `tasks\`에 있다. 13:23까지의 긴 보드는 coord  `BOARD.md`다. 결정은 `notes\manager-decisions-M5-M7.md`.

## 사용자 요약
- main에 있는 것: M1~M4의 코어 전부, M5·M6의 앞 조각들(14:05 T043: AI용 조회 전용 지식 통로, 14:18 T053: 실행 상태, 14:45 T046: AI 대화와 턴의 조율, 15:3x T062: 붙인 범위와 프롬프트, "모른다"고 밝힌 값), UI의 첫 조각 셋(T049: gpui와 빈 창, T054: 위젯 키트 1차와 견본 창, T055: 셸. 14:59 병합), 화면이 쓸 모델 서비스(T061. 15:14 병합), 한글 입력창(T058. 15:50 병합), 연결 종료 통지(T063. 16:04 병합). 제품 화면은 셸의 틀까지다(패널은 아직 없다). 실제 hilbench 연동은 전부 미검증이다(대역과 가짜 서버로만 확인).
- 작업 중: dev-a T067(설정 1차), dev-b T066(다이어그램 뷰 1차). T064(원문 뷰)는 시험 하나를 고칠 r3이 남았다(dev-a의 T067 뒤). 준비됨: T065(탐색 뷰. T064 뒤). 초안 중: 키트 3차(콤보박스, reviewer-hbstudio-2).
- 사용자 확인 둘이 기다린다: 셸과 창(약 10분), 키트 견본과 한글 입력(약 9분 + 15분). 아래 표.
- 13:2x 사용자 결정: lock을 바꾸는 작업도 바꾸는 패키지 항목이 다르고 새 외부 패키지가 겹치지 않으면 함께 진행한다(옛 결정 대기 16번 (가)). 개발 → 리뷰 → 수정 밖의 절차는 가볍게 한다.

## 사용자 확인
| 무엇 | 할 일 | 기대 |
|---|---|---|
| 셸과 창 (약 10분. T049의 빈 창 점검을 함께 한다) | `D:\hbstudio-wt\review\target\release\hbstudio.exe`(main bd2a3c2의 release, SHA-256 `75A6DD23EDA19A4FC7FE6AAE2AC92676BC1D758A079641B00981886A9DC0D158`)를 빈 폴더에 복사해 탐색기로 실행한다. 볼 것: 콘솔 창 없이 창 하나, 작업 표시줄의 이름 hbstudio / 제목 표시줄 끌기와 두 번 클릭(최대화·복원) / 최대화 버튼에 포인터를 올릴 때 스냅 레이아웃 / 네 변·모서리로 크기 조절, 최대화 때 잘림 없음 / 최소화·최대화·닫기 버튼 / Alt+Space 시스템 메뉴 / 좁은 창에서 영역과 상태 표시줄의 모양 / 첫 화면 깜빡임 / 배율이 다른 화면이 있으면 옮겨 보기 / X로 닫은 뒤, 다시 실행해 Alt+F4로 닫은 뒤 프로세스가 남지 않음 | 항목마다 정상 / 문제 / 미확인. 프로세스가 남았는지는 닫은 뒤 알려 주시면 매니저가 확인한다 |
| 키트 견본과 한글 입력 (약 9분 + 15분. 나눠 해도 된다) | 견본 하나로 둘 다 본다: `D:\hbstudio-wt\review\target\release\examples\gallery.exe`(main 2f99783의 release, SHA-256 `EA652910ECE057A3630DB85FDBC6E5195B4544E5D156C0501093AA8410558DC1`). 점검표 둘: 키트 12항목은 `tasks\T054-widget-kit\report-r1.md`의 "사용자 확인 필요", 한글 입력 15항목은 `tasks\T058-text-input\report-r2.md`의 "사용자 IME 점검표"(메모장과 같은 순서로 비교한다. 그 표의 실행 명령 대신 이 release를 쓴다) | 항목마다 정상 / 문제 / 미확인(한글 입력은 같음 / 다름 / 확인 못함). 10번(다른 창으로 갔다 복귀할 때 "한한" 중복)은 알려진 한계를 실제로 보는 항목이다 |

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
| reviewer-hbstudio-1 | claude | w1:p3 | D:\hbstudio (review worktree `D:\hbstudio-wt\review`) | 쉰다(16:45). 다음: T064 r3 리뷰 | - |
| reviewer-hbstudio-3 | claude | w1:p9 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-3`) | 쉰다(16:20. U7 초안을 끝냈다). 다음: T066 리뷰 | - |
| reviewer-hbstudio-2 | claude | w1:p5 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-2`) | 키트 3차(콤보박스·자동완성) 초안(16:46 부탁). 다음: T065·T067 리뷰 | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T067 r1 (16:33 배분). T064는 리뷰 중 | 1078 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T066 r1 (16:06 배분) | 1068 |
| dev-c, dev-d | codex | w1:p7, w1:p8 | worktree만 만들어 두었다 | 쓰지 않는다(결정 대기 8) | - |

## 작업 (진행 중과 다음)
| id | 제목 | 담당 | 상태 | 브랜치 | 다음(누가) |
|---|---|---|---|---|---|
| T064 | 원문 뷰(U4, `hbs_view_source`. 첫 제품 화면) | dev-a | 수정 필요(16:4x, review-r2: 시험의 주요 1 "마지막 열기 요청만 게시"가 한 완료 순서만 본다, 경미 1. 코드는 맞다). fix-r3 준비됨 | task/T064-source-view | dev-a의 T067 뒤 r3 → 리뷰(reviewer-hbstudio-1) |
| T065 | 탐색 뷰(U5, `hbs_view_explorer`: 폴더 열기와 전환, 파일 안의 TC, 검색) | dev-b 또는 dev-a | 지시서 준비됨(초안 reviewer-hbstudio-1) | - | T064 병합 뒤 배분 → 리뷰(reviewer-hbstudio-2) |
| T066 | 다이어그램 뷰 1차(M3 DIAG-1·2·3·6, `hbs_view_diagram`. hbs_project·hbstudio를 건드리지 않는다) | dev-b | 작업 중(16:06, 기준 3100ed9) | task/T066-diagram-view | 보고 → 리뷰(reviewer-hbstudio-3) |
| T067 | 설정 1차: 설정 파일과 설정 화면(`hbs_project` 설정, `hbs_view_settings`. 실행 파일에 잇기는 다음 작업) | dev-a | 작업 중(16:33, 기준 3100ed9. T064가 먼저 들어오면 rebase) | task/T067-settings | 보고 → 리뷰(reviewer-hbstudio-2) |

## 리뷰 대기열
| 작업 | 회차 | 커밋 | 요청 | 상태 |
|---|---|---|---|---|
| T064 | r2 | 826a6623e6ae963e2f19cfdd1d5f2eea5f50b1e6 | 16:33 | 판정 16:4x: 수정 필요(주요 1, 경미 1). r3은 dev-a의 T067 뒤 |

## 운영 메모 (계속 유효한 것만)
- Codex의 `/new` 대화상자("Where should the new conversation run?")는 매니저가 1번으로 답한다(사용자 허락 2026-11-16). 모델 변경·업데이트·로그인·결제의 대화상자는 사용자에게 묻는다. 세션·창을 열거나 닫지 않는다.
- 실제 AI 에이전트를 띄우는 실행은 지시서가 명시한 경우만 한다. 제품은 띄우기 전에 사용자 확인을 받는다(ADR 0012).
- 메모리 여유가 적다. cargo는 worktree마다 하나씩, gpui가 든 빌드는 `-j 4`.
- 기록만 해 둔 후속 후보: 창을 닫을 때의 미저장 확인(U4 초안에서 범위 밖. 실제로 쓰기 전에 한다), T046 리뷰 경미 1(취소한 턴 다음의 정상 턴을 지키는 시험이 없다)과 관찰 5(대화를 모델 계층에 붙이는 지시서는 hbs_project의 승인 목록에 hbs_catalog와 hbs_knowledge_mcp를 넣는다), T053 리뷰 관찰(사건 비우기는 호출자가 EventDriver를 모델 수명 내내 돌리는 데 기댄다. gpui 연결 작업의 수용 기준으로 옮긴다), T060 리뷰 관찰 2(대역 계약 시험과 `hbs_agent` 시험 지원의 drive가 같은 꼴. 드문 실패가 보이면 작업으로), T049 리뷰 관찰 1(gate의 gpui 규칙이 이름으로만 본다), 옛 보드의 gate 후속들.
