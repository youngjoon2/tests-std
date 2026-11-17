# BOARD
updated: 2026-11-17 19:38 | Instruction-Rev: 11 | main@cd15706 | origin: 동기 | Codex 한도: 정상

진행 중인 것만 짧게 적는다(사용자 지시 2026-11-17: "개발단계니까 개발 리뷰 반영을 제외하고 복잡한 프로세스 지양하자", `docs\process\manager.md` 1절). 병합된 작업의 이력은 `git log`와 `tasks\`에 있다. 13:23까지의 긴 보드는 coord  `BOARD.md`다. 결정은 `notes\manager-decisions-M5-M7.md`.

## 사용자 요약
- main에 있는 것: M1~M4의 코어 전부, M5·M6의 앞 조각들(T043: AI용 조회 전용 지식 통로, T053: 실행 상태, T046: AI 대화와 턴의 조율, T062: 붙인 범위와 프롬프트, "모른다"고 밝힌 값), UI 조각들(T049: gpui와 빈 창, T054: 위젯 키트 1차와 견본 창, T055: 셸, T058: 한글 입력창, T068: 콤보박스와 자동완성. 17:55 병합), 화면이 쓸 모델 서비스(T061), 연결 종료 통지(T063), 다이어그램 뷰 1차(T066과 경미 수정 T069. 아직 실행 파일에 잇지 않았다), revision의 표시 글자(T070. 18:28 병합), 설정 1차(T067. 18:39 병합. 설정 파일과 설정 화면. 실행 파일에 잇기는 조립 2차), 키트 스크롤 막대(T071. 18:45 병합. 뷰에서 켜기는 조립 2차), 원문 뷰(T064. 18:11 병합. 첫 제품 화면: 실행 파일에서 CSV를 열고 줄을 고치고 저장한다). 실제 hilbench 연동은 전부 미검증이다(대역과 가짜 서버로만 확인).
- 작업 중: dev-a T074(명령 지식 공급 1차 = K), dev-b T065 r2(탐색 뷰의 rebase). 리뷰 중: T072(reviewer-hbstudio-2, START 19:4x). 18:5x 운영 변경(결정 기록 33, `notes\process-change-2026-11-17.md`): 리뷰어가 짝 개발자를 읽기만으로 지켜보다 보고가 오면 스스로 리뷰를 시작한다. 짝은 reviewer-2 코어(dev-a), reviewer-3 UI(dev-b), reviewer-1 초안과 대신 리뷰. 순서: dev-a T072 → K → M2-B, dev-b T065 → T073 → M2-A → 조립 2차 → M2-C → M2-D → M2-E.
- 17:5x 사용자 결정(중간 요구사항 다섯, 결정 기록 29): 네 질문 모두 권고대로. 18:24에 main에 반영했다(70e5b20, Instruction-Rev 11): ADR 0013(프로필은 hilbench에 기능으로 요청, P9), ADR 0014(저작 형식 `.hbtc`와 생성 CSV, P10), 요구사항 PRF·FMT·NFR-8, `quality-rules.md` 1장의 반응성 목표 R1~R6, 로드맵의 저작 형식 F1~F5. P9·P10은 기존 제안서와 함께 사용자가 hilbench 쪽에 전한다.
- 사용자 확인이 기다린다: 셸·창·원문 뷰(약 10분 + 10분. 새 release 준비됨), 키트 견본·한글 입력·콤보박스(약 9분 + 15분 + 10분. 새 release 견본 준비됨). 아래 표.
- 13:2x 사용자 결정: lock을 바꾸는 작업도 바꾸는 패키지 항목이 다르고 새 외부 패키지가 겹치지 않으면 함께 진행한다. 개발 → 리뷰 → 수정 밖의 절차는 가볍게 한다.

## 사용자 확인
| 무엇 | 할 일 | 기대 |
|---|---|---|
| 셸, 창, 원문 뷰 (약 10분 + 10분. T049의 빈 창 점검을 함께 한다) | `D:\hbstudio-wt\review\target\usercheck\hbstudio-6dc4db0.exe`(main 6dc4db0의 release, 원문 뷰 포함, SHA-256 `F1C719232C919FD278D241CCA684A0C60E3D5FAD369F0D5991C0E8E2B5FCF608`. 옛 bd2a3c2 빌드는 쓰지 않는다). 빈 폴더에 복사해 탐색기로 실행한다. 원문 뷰는 `tasks\T064-source-view\report-r3.md`의 "사용자 확인 필요 점검표"(약 10분)를 따른다. 열어 볼 CSV는 복사본을 쓴다(창을 닫을 때 미저장 확인이 아직 없어 고친 것을 잃을 수 있다). 셸과 창에서 볼 것: 콘솔 창 없이 창 하나, 작업 표시줄의 이름 hbstudio / 제목 표시줄 끌기와 두 번 클릭(최대화·복원) / 최대화 버튼에 포인터를 올릴 때 스냅 레이아웃 / 네 변·모서리로 크기 조절, 최대화 때 잘림 없음 / 최소화·최대화·닫기 버튼 / Alt+Space 시스템 메뉴 / 좁은 창에서 영역과 상태 표시줄의 모양 / 첫 화면 깜빡임 / 배율이 다른 화면이 있으면 옮겨 보기 / X로 닫은 뒤, 다시 실행해 Alt+F4로 닫은 뒤 프로세스가 남지 않음 | 항목마다 정상 / 문제 / 미확인. 프로세스가 남았는지는 닫은 뒤 알려 주시면 매니저가 확인한다 |
| 키트 견본, 한글 입력, 콤보박스 (약 9분 + 15분 + 10분. 나눠 해도 된다) | 견본 하나로 셋 다 본다: `D:\hbstudio-wt\review\target\usercheck\gallery-73713b6.exe`(main 73713b6의 release, SHA-256 `01B79F27E9C09836374E394914ADCD91EB4D36FCF844E8D17277304DAF09090A`). 옛 견본(main 2f99783)은 쓰지 않는다. 점검표 셋: 키트 12항목은 `tasks\T054-widget-kit\report-r1.md`의 "사용자 확인 필요", 한글 입력 15항목은 `tasks\T058-text-input\report-r2.md`의 "사용자 IME 점검표"(메모장과 같은 순서로 비교한다. 그 표의 실행 명령 대신 이 release를 쓴다), 콤보박스 7항목은 `tasks\T068-kit-combobox\report-r1.md`의 "사용자 확인 필요"(그 표의 debug 경로 대신 이 release를 쓴다) | 항목마다 정상 / 문제 / 미확인(한글 입력은 같음 / 다름 / 확인 못함). 한글 입력 10번(다른 창으로 갔다 복귀할 때 "한한" 중복)은 알려진 한계를 실제로 보는 항목이다 |

## 결정 대기
없다. 17:5x에 사용자가 18·19를 권고대로 정했다(결정 기록 29). 16:5x의 결정(옛 2·5·6·7·8·9·11·12·14·17번을 권고대로)은 결정 기록 27.

## 세션
| 세션 | 종류 | pane | 작업 폴더 | 지금 | last_seq |
|---|---|---|---|---|---|
| manager-hbstudio | claude | w1:p1 | D:\hbstudio | - | - |
| reviewer-hbstudio-1 | claude | w1:p3 | D:\hbstudio (review worktree `D:\hbstudio-wt\review`) | 초안·대신 리뷰 담당. 역할 문서 고칠 초안(19:3x). 리뷰: T073, 측정 실행 파일 | - |
| reviewer-hbstudio-3 | claude | w1:p9 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-3`) | UI(dev-b) 짝. T065 r2를 지켜본다(r1 diff 읽기 먼저). 다음: M2-A, 조립 2차 | - |
| reviewer-hbstudio-2 | claude | w1:p5 | D:\hbstudio (review worktree `D:\hbstudio-wt\review-2`) | 코어(dev-a) 짝. T072를 지켜본다. 다음: K, M2-B | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T074 r1 (K, 19:38). T072는 리뷰 중. 다음: M2-B | 1222 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T065 r2 (19:34, rebase). 다음: T073, M2-A | 1212 |
| dev-c, dev-d | codex | w1:p7, w1:p8 | worktree만 만들어 두었다 | 쓰지 않는다(결정 대기 8) | - |

## 작업 (진행 중과 다음)
| id | 제목 | 담당 | 상태 | 브랜치 | 다음(누가) |
|---|---|---|---|---|---|
| T065 | 탐색 뷰(U5, `hbs_view_explorer`: 폴더 열기와 전환, 파일 안의 TC, 검색) | dev-b | r2 작업 중(19:34. rebase만: main cd15706과 `Cargo.toml`·`Cargo.lock`·`hbs_ui/NOTICE.md` 충돌). r1 보고 19:12 | task/T065-explorer-view | 보고 → 리뷰(reviewer-hbstudio-3, 전체) |
| T072 | 저작 형식 1차: 형식 명세, 무손실 해석, CSV 생성과 대응표(새 순수 모듈 `hbs_script`, 새 접점. 로드맵 F1) | dev-a | 리뷰 중(보고 19:4x, e8173b1. reviewer-hbstudio-2 START) | task/T072-script-format | 리뷰 → 병합 |
| T074 | 명령 지식 공급 1차(K): 설치본 조회로 프로젝트의 명령 지식을 채우기, 상태와 대역 표시(`hbs_project`, `hbs_view_knowledge`. 실행 파일 조립은 조립 2차) | dev-a | 작업 중(19:38, 기준 cd15706. 초안 reviewer-hbstudio-1) | task/T074-knowledge-supply | 보고 → 리뷰(reviewer-hbstudio-2, 전체) |
| T073 | 창을 닫을 때의 미저장 확인(`hbstudio`, `hbs_view_source`. 실제로 쓰기 전에 막는다) | dev-b | 지시서 초안 있음(reviewer-hbstudio-3, `notes\drafts\close-unsaved-brief.md`) | - | T065 병합 뒤 dev-b → 리뷰(reviewer-hbstudio-1) |

## 리뷰 대기열
| 작업 | 회차 | 커밋 | 요청 | 상태 |
|---|---|---|---|---|

## 운영 메모 (계속 유효한 것만)
- Codex의 `/new` 대화상자("Where should the new conversation run?")는 매니저가 1번으로 답한다(사용자 허락 2026-11-16). 모델 변경·업데이트·로그인·결제의 대화상자는 사용자에게 묻는다. 세션·창을 열거나 닫지 않는다.
- 실제 AI 에이전트를 띄우는 실행은 지시서가 명시한 경우만 한다. 제품은 띄우기 전에 사용자 확인을 받는다(ADR 0012).
- **18:5x부터 운영 규칙은 `notes\process-change-2026-11-17.md`가 역할 문서보다 우선한다**(역할 문서는 다음 문서 커밋에서 고친다). 매니저는 REVIEW-REQUEST를 보내지 않는다. 리뷰어가 START·VERDICT·BLOCKED·CONFLICT를 보낸다.
- 메모리 여유가 적다. cargo는 worktree마다 하나씩, gpui가 든 빌드는 `-j 4`. 16:5x에 빌드 셋이 겹쳐 메모리가 바닥나 매니저의 백그라운드 대기 둘이 멈췄다(Claude Code가 정지). 리뷰어는 gate·빌드 전에 여유 commit 8 GiB 이상을 확인한다(`reviewer.md` 3절). 대기를 다시 걸지는 사용자에게 물었다. 그동안 개발자 상태는 리뷰어 메시지가 올 때마다 확인한다.
- 기록만 해 둔 후속 후보: T069의 남은 한 곳(다이어그램 낡음 표시의 revision 글자는 T070의 표시 글자로 고칠 수 있다. T070 리뷰 관찰: 다시 읽기 뒤 r0부터 다시 세므로 "다시 읽기 전"을 함께 보일지. 다이어그램을 실행 파일에 잇는 작업에 넣는다), T069 리뷰 관찰(항목 번호와 "슬롯 M" 용어를 M2 명령 설명 패널과 맞추기), 뷰에서 스크롤 막대 켜기(T071 뒤, 원문 뷰와 다이어그램 각 한 줄. Page 키가 막대 켜짐에 묶여 함께 들어온다), T071 리뷰 경미 F1(막대 없는 목록의 키 동작이 그대로임을 시험이 잡지 못한다), T067 리뷰 관찰(읽기 전용 파일의 원인 문구까지 시험하기, 설정 1번의 기본 위치 가정을 가정 목록에 올릴지는 K 지시서에서 정한다), T068 리뷰 관찰 2(Tab 닫기가 시험 배치에서 포커스 이탈과 구분되지 않는다, 조합 중 클릭은 기준 밖), 다이어그램을 보이는 문서에 잇고 패널로 등록하기(T064·T065 뒤), 명령 지식의 공급(실행 파일에 없어 제품 화면은 모두 미확정. 프로필 갈래는 "미지원"으로 시작), 창을 닫을 때의 미저장 확인(실제로 쓰기 전에 한다), T046 리뷰 경미 1(취소한 턴 다음의 정상 턴을 지키는 시험이 없다)과 관찰 5(대화를 모델 계층에 붙이는 지시서는 hbs_project의 승인 목록에 hbs_catalog와 hbs_knowledge_mcp를 넣는다), T053 리뷰 관찰(사건 비우기는 호출자가 EventDriver를 모델 수명 내내 돌리는 데 기댄다. gpui 연결 작업의 수용 기준으로 옮긴다), T060 리뷰 관찰 2(대역 계약 시험과 `hbs_agent` 시험 지원의 drive가 같은 꼴), T049 리뷰 관찰 1(gate의 gpui 규칙이 이름으로만 본다), 옛 보드의 gate 후속들.