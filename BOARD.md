# BOARD
updated: 2026-11-17 17:51 | Instruction-Rev: 10 | main@863639d | origin: 동기 | Codex 한도: 정상

진행 중인 것만 짧게 적는다(사용자 지시 2026-11-17: "개발단계니까 개발 리뷰 반영을 제외하고 복잡한 프로세스 지양하자", `docs\process\manager.md` 1절). 병합된 작업의 이력은 `git log`와 `tasks\`에 있다. 13:23까지의 긴 보드는 coord  `BOARD.md`다. 결정은 `notes\manager-decisions-M5-M7.md`.

## 사용자 요약
- main에 있는 것: M1~M4의 코어 전부, M5·M6의 앞 조각들(14:05 T043: AI용 조회 전용 지식 통로, 14:18 T053: 실행 상태, 14:45 T046: AI 대화와 턴의 조율, 15:3x T062: 붙인 범위와 프롬프트, "모른다"고 밝힌 값), UI의 첫 조각 셋(T049: gpui와 빈 창, T054: 위젯 키트 1차와 견본 창, T055: 셸. 14:59 병합), 화면이 쓸 모델 서비스(T061. 15:14 병합), 한글 입력창(T058. 15:50 병합), 연결 종료 통지(T063. 16:04 병합), 다이어그램 뷰 1차(T066. 17:00 병합. 아직 실행 파일에 잇지 않았다). 제품 화면은 셸의 틀까지다(패널은 아직 없다). 실제 hilbench 연동은 전부 미검증이다(대역과 가짜 서버로만 확인).
- 작업 중: dev-a T064 r3(원문 뷰의 시험), dev-b T069(T066 경미 둘). 리뷰 중: T068(키트 3차). 기다림: T067(설정 1차. T064 r3 뒤 rebase), T065(탐색 뷰. T064 뒤). 17:0x 사용자의 중간 요구사항 다섯(플러그인·프로필·DUT, 새 스크립트 형식, 반응성)의 방향 점검 초안을 리뷰어 둘이 쓰는 중이다. 결정 대기 18·19.
- 사용자 확인 둘이 기다린다: 셸과 창(약 10분), 키트 견본과 한글 입력(약 9분 + 15분). 아래 표.
- 13:2x 사용자 결정: lock을 바꾸는 작업도 바꾸는 패키지 항목이 다르고 새 외부 패키지가 겹치지 않으면 함께 진행한다(옛 결정 대기 16번 (가)). 개발 → 리뷰 → 수정 밖의 절차는 가볍게 한다.

## 사용자 확인
| 무엇 | 할 일 | 기대 |
|---|---|---|
| 셸과 창 (약 10분. T049의 빈 창 점검을 함께 한다) | `D:\hbstudio-wt\review\target\release\hbstudio.exe`(main bd2a3c2의 release, SHA-256 `75A6DD23EDA19A4FC7FE6AAE2AC92676BC1D758A079641B00981886A9DC0D158`)를 빈 폴더에 복사해 탐색기로 실행한다. 볼 것: 콘솔 창 없이 창 하나, 작업 표시줄의 이름 hbstudio / 제목 표시줄 끌기와 두 번 클릭(최대화·복원) / 최대화 버튼에 포인터를 올릴 때 스냅 레이아웃 / 네 변·모서리로 크기 조절, 최대화 때 잘림 없음 / 최소화·최대화·닫기 버튼 / Alt+Space 시스템 메뉴 / 좁은 창에서 영역과 상태 표시줄의 모양 / 첫 화면 깜빡임 / 배율이 다른 화면이 있으면 옮겨 보기 / X로 닫은 뒤, 다시 실행해 Alt+F4로 닫은 뒤 프로세스가 남지 않음 | 항목마다 정상 / 문제 / 미확인. 프로세스가 남았는지는 닫은 뒤 알려 주시면 매니저가 확인한다 |
| 키트 견본과 한글 입력 (약 9분 + 15분. 나눠 해도 된다) | 견본 하나로 둘 다 본다: `D:\hbstudio-wt\review\target\release\examples\gallery.exe`(main 2f99783의 release, SHA-256 `EA652910ECE057A3630DB85FDBC6E5195B4544E5D156C0501093AA8410558DC1`). 점검표 둘: 키트 12항목은 `tasks\T054-widget-kit\report-r1.md`의 "사용자 확인 필요", 한글 입력 15항목은 `tasks\T058-text-input\report-r2.md`의 "사용자 IME 점검표"(메모장과 같은 순서로 비교한다. 그 표의 실행 명령 대신 이 release를 쓴다) | 항목마다 정상 / 문제 / 미확인(한글 입력은 같음 / 다름 / 확인 못함). 10번(다른 창으로 갔다 복귀할 때 "한한" 중복)은 알려진 한계를 실제로 보는 항목이다 |

## 결정 대기
없다. 16:5x에 사용자가 정했다: "리뷰어 셋 유지. 그외 권고대로 진행". 그래서 옛 결정 대기 2·5·6·7·8·9·11·12·14·17번은 모두 적혀 있던 방향(권고)대로 닫혔다. 실행한 것 둘: 7번의 쓸 수 없는 GNU 툴체인 폴더를 `rustup toolchain uninstall`로 지웠다(840 MiB, MSVC 툴체인은 그대로), 17번의 파일 자리를 `quality-rules.md` ST-6에 적었다(main 1814c55. 설정은 Roaming AppData, UI 상태와 AI 작업공간은 Local AppData의 `hbstudio\`). 목록은 결정 기록 8절 27.

| # | 여쭐 것 | 권고 |
|---|---|---|
| 18 | **플러그인·프로필·DUT(사용자 요구 1~3).** 초안 `notes/drafts/direction-review-profiles.md`(reviewer-hbstudio-1). 문서 01~05에 프로필·플러그인·cmm이 없다 | 권고: 보드 의존 명령과 프로필의 실제 동작은 hilbench의 새 기능으로 요청한다(제안 P9). hbstudio는 프로필 고르기·표시, 프로필별 명령 지식과 그 출처, 실행 입력의 bench 설정으로 DUT 전환을 맡는다. 정의 파일은 편집하지 않는다. 17:5x 여쭘 |
| 19 | **새 스크립트 형식과 반응성(사용자 요구 4·5).** 초안 `notes/drafts/direction-review-format-perf.md`(reviewer-hbstudio-3) | 권고: hbstudio의 저작 형식(들여쓰기 DSL, 한 줄이 한 행)과 같은 의미의 CSV 생성. 슬롯 화면(M2)을 먼저 하고 hilbench 제안을 함께 낸다. 반응성은 끊김 없음(60Hz 기준 R1~R5, 개발용 측정 실행 파일, 사용자 점검표). 17:5x 여쭘 |

## 세션
| 세션 | 종류 | pane | 작업 폴더 | 지금 | last_seq |
|---|---|---|---|---|---|
| manager-hbstudio | claude | w1:p1 | D:\hbstudio | - | - |
| reviewer-hbstudio-1 | claude | w1:p3 | D:\hbstudio (review worktree `D:\hbstudio-wt\review`) | T068 리뷰(요청 17:43. 방향 점검 초안은 17:45에 냈다) | - |
| reviewer-hbstudio-3 | claude | w1:p9 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-3`) | 쉰다(17:49. 방향 점검 초안을 냈다) | - |
| reviewer-hbstudio-2 | claude | w1:p5 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-2`) | 쉰다(16:49. 키트 3차 초안을 끝냈다). 다음: T065·T067 리뷰 | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T064 r3 (17:43). 다음: T067 r2(rebase) | 1119 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T069 r1 (17:43). T068은 리뷰 중 | 1122 |
| dev-c, dev-d | codex | w1:p7, w1:p8 | worktree만 만들어 두었다 | 쓰지 않는다(결정 대기 8) | - |

## 작업 (진행 중과 다음)
| id | 제목 | 담당 | 상태 | 브랜치 | 다음(누가) |
|---|---|---|---|---|---|
| T064 | 원문 뷰(U4, `hbs_view_source`. 첫 제품 화면) | dev-a | r3 작업 중(17:43, fix-r3: 시험의 주요 1과 경미 1) | task/T064-source-view | 보고 → 리뷰(reviewer-hbstudio-1) |
| T065 | 탐색 뷰(U5, `hbs_view_explorer`: 폴더 열기와 전환, 파일 안의 TC, 검색) | dev-b 또는 dev-a | 지시서 준비됨(초안 reviewer-hbstudio-1) | - | T064 병합 뒤 배분 → 리뷰(reviewer-hbstudio-2) |
| T068 | 위젯 키트 3차: 콤보박스와 자동완성 목록(`hbs_ui`, 접점 3에 더하기. M2 명령 입력이 쓴다) | dev-b | 리뷰 중(보고 17:4x, gate PASS) | task/T068-kit-combobox | 리뷰(reviewer-hbstudio-1, 요청 17:43) → 병합 → 사용자 점검(10분) |
| T069 | T066 리뷰 경미 둘(이유 문구의 Debug 형식, 기준 5의 단정) | dev-b | 작업 중(17:43, 기준 863639d) | task/T069-diagram-minors | 보고 → 리뷰(reviewer-hbstudio-2) |
| T067 | 설정 1차: 설정 파일과 설정 화면(`hbs_project` 설정, `hbs_view_settings`. 실행 파일에 잇기는 다음 작업) | dev-a | 보고 17:4x(gate PASS). main(T066 병합 뒤)과 members·lock이 겹쳐 rebase가 필요하다 | task/T067-settings | dev-a의 T064 r3 뒤 r2(rebase) → 리뷰(reviewer-hbstudio-2) |

## 리뷰 대기열
| 작업 | 회차 | 커밋 | 요청 | 상태 |
|---|---|---|---|---|
| T064 | r2 | 826a6623e6ae963e2f19cfdd1d5f2eea5f50b1e6 | 16:33 | 판정 16:4x: 수정 필요(주요 1, 경미 1). r3은 dev-a의 T067 뒤 |
| T068 | r1 | ba2a20f1d3898be7e4eeefe361a459666b7911aa | 17:43 | 리뷰 중(reviewer-hbstudio-1) |

## 운영 메모 (계속 유효한 것만)
- Codex의 `/new` 대화상자("Where should the new conversation run?")는 매니저가 1번으로 답한다(사용자 허락 2026-11-16). 모델 변경·업데이트·로그인·결제의 대화상자는 사용자에게 묻는다. 세션·창을 열거나 닫지 않는다.
- 실제 AI 에이전트를 띄우는 실행은 지시서가 명시한 경우만 한다. 제품은 띄우기 전에 사용자 확인을 받는다(ADR 0012).
- 메모리 여유가 적다. cargo는 worktree마다 하나씩, gpui가 든 빌드는 `-j 4`. 16:5x에 빌드 셋이 겹쳐 메모리가 바닥나 매니저의 백그라운드 대기 둘(dev-a T067, dev-b T068)이 멈췄다(Claude Code가 정지). 리뷰어 셋에게 gate·빌드 전에 여유 commit 8 GiB 이상을 확인하게 했다. 17:01에 `reviewer.md` 3절에 넣었다(개발자는 턴 안에서 기다리지 않으므로 `AGENTS.md`에는 넣지 않았다). 대기를 다시 걸지는 사용자에게 물었다.
- 기록만 해 둔 후속 후보: T066 리뷰 경미 2(일부 이유 문구가 Debug 형식, 기준 5의 단정 하나), 다이어그램을 보이는 문서에 잇고 패널로 등록하기(T064·T065 뒤), 명령 지식의 공급(실행 파일에 없어 제품 화면은 모두 미확정), 창을 닫을 때의 미저장 확인(U4 초안에서 범위 밖. 실제로 쓰기 전에 한다), T046 리뷰 경미 1(취소한 턴 다음의 정상 턴을 지키는 시험이 없다)과 관찰 5(대화를 모델 계층에 붙이는 지시서는 hbs_project의 승인 목록에 hbs_catalog와 hbs_knowledge_mcp를 넣는다), T053 리뷰 관찰(사건 비우기는 호출자가 EventDriver를 모델 수명 내내 돌리는 데 기댄다. gpui 연결 작업의 수용 기준으로 옮긴다), T060 리뷰 관찰 2(대역 계약 시험과 `hbs_agent` 시험 지원의 drive가 같은 꼴. 드문 실패가 보이면 작업으로), T049 리뷰 관찰 1(gate의 gpui 규칙이 이름으로만 본다), 옛 보드의 gate 후속들.
