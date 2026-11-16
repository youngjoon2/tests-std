# BOARD
updated: 2026-11-16 21:36 | Instruction-Rev: 2 | main@3ba94e2 | origin: 미인증 | Codex 한도: 정상

## 사용자 요약 (5줄 이내)
- 부트스트랩이 끝났다: 저장소, MSVC 1.98.1 툴체인, worktree 4개, 지침서와 문서, Codex 두 세션 재시작(GPT-6-Astra ultra).
- M0 진행 중: T001(뼈대와 gate)과 T002(gpui 고정 빌드, S1)는 보고가 끝나 리뷰 중이다. T003(ACP·MCP 스파이크)은 dev-a가 진행 중이다.
- S1 보고 결과(리뷰어 확인 전): Zed v1.28.1 커밋에 고정한 gpui가 patch 없이 dev·release 빌드되고 한글·영문 창이 뜬다. 캡처: `tasks\T002-gpui-spike\window-r1.png`.
- 저장소가 이 디스크에만 있다. GitHub 인증 1회가 필요하다: 매니저 프롬프트에 `! git ls-remote https://github.com/youngjoon2/hb-studio.git`.
- Copilot CLI 설치와 로그인은 스파이크 S6의 Copilot 부분 전까지 필요하다. 그 밖의 스파이크는 기다리지 않는다.

## 결정 대기
| # | 여쭐 것 | 선택지와 권고 | 막힌 작업 |
|---|---|---|---|
| - | 없음 | | |

## 세션
| 세션 | 종류 | pane | 작업 폴더 | 진행 작업 | last_seq |
|---|---|---|---|---|---|
| manager-hbstudio | claude | w1:p1 | D:\hbstudio | - | - |
| reviewer-hbstudio | claude | w1:p3 | D:\hbstudio | 대기 (역할 문서 숙지 회신, Instruction-Rev 2) | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T003 r1 (21:32에 `ccodex`만으로 재실행, 하단 표시 "GPT-6-Astra xhigh") | 88 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T002 r1 보고 완료. `ccodex`로 재실행 예정 | 89 |

## 작업
| id | 제목 | 담당 | 상태 | 회차 | 브랜치 | 커밋 | 다음 행동(누가) |
|---|---|---|---|---|---|---|---|
| T001 | 워크스페이스 뼈대와 gate | dev-a | in_review (보고 21:29, 인수 21:31) | r1 | task/T001-workspace-gate | 2ead586b308f7e817835ffc2bca3c33e8c28d18b | 리뷰(리뷰어) |
| T002 | gpui 고정 빌드 스파이크 (S1) | dev-b | in_review (보고 21:34, 인수 21:35). 병합하지 않는 스파이크 | r1 | task/T002-gpui-spike | 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 | 검증 + S4·S5(리뷰어) |
| T003 | ACP 에이전트와 MCP 전달 스파이크 (S6·S7) | dev-a | dispatched (21:33) | r1 | task/T003-acp-spike | - | 보고 대기 → 인수 점검(매니저) |

## 리뷰 대기열
| id | 회차 | 커밋 | 요청 시각 | 상태 |
|---|---|---|---|---|
| T001 | r1 | 2ead586b308f7e817835ffc2bca3c33e8c28d18b | 2026-11-16 21:31 | 요청함 |
| T002 | r1 (+S4, S5) | 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 | 2026-11-16 21:36 | 요청함 |

## 다음 작업 후보 (지시서 미작성)
- 무손실 문서 코어 1차 (`hbs_doc` 접점 제안 포함). dev-a.
- 한글 IME 입력창(S2), 가상 목록 규모(S3), 창 없는 테스트와 캡처(S8). dev-b, T002 통과 뒤.
- 빌드 시간 측정(S4), 라이선스 검사(S5). 리뷰어, T002 보고 뒤 같은 커밋에서.

## 열린 결정 (지금 막는 작업은 없다. 적힌 시점 전에 정한다)
| 시점 | 정할 것 | 누가 |
|---|---|---|
| S2 | 한글 글꼴. 글꼴을 번들하면 OFL이 허용 라이선스 목록 밖이다 | 사용자 |
| M1 전 | 테마 설정이 없으므로 다크·라이트를 OS 설정에 따를지 하나로 고정할지 | 매니저 권고 후 사용자 |
| M1 전 | 화면 캡처 자동화를 돌려도 되는 시점 | 사용자 |
| M2 전 | 접힌 슬롯의 "목적"(문서 01 §6)을 무엇에서 가져오는지. 문서에 낱말만 있다 | 사용자 또는 hilbench 측 |
| M2 전 | 문서 01 §6 좌측의 "템플릿"을 범위에 넣을지. 지금은 만들지 않는다 | 사용자 |
| M2 전 | 실행 모델이 문서가 이름으로 규정한 명령(Wait, WaitTime)을 코드에 알고 있어도 되는지. "이름으로 추론하지 않는다"와의 경계 | 매니저 |
| M2 전 | 체크리스트 닫는 단계 정리: AC-3.2는 슬롯 카드만으로 닫히게, AC-4.1·4.5는 M4(계약 테스트)와 M6(기능)으로 나눔, AC-2.4와 CFG-1·2의 단계 | 매니저 |
| M4 전 | hilbench MCP 개정 가정(HC-163), 대역 fixture의 임시 JSON 키 이름을 누가 정하는지 | 매니저 |
| M5 전 | 에이전트 실행 파일 경로 설정이 비었을 때의 동작 | 매니저 |
| 가능할 때 | hilbench 측에 확인 질문(`docs\contracts\questions-for-hilbench.md`)과 제안서 P1~P8 전달 | 사용자 |

## 관측 기록 (운영 문서에 반영할 것)
- `/quit`는 `herdr agent prompt`로 보내면 Codex가 끝나고 셸로 돌아온다.
- 실행 줄은 인자 없는 `ccodex`다(사용자 지시, 2026-11-16 21:3x: "ccodex 로 실행하면됨"). 지금 두 세션은 매니저가 `-m gpt-6-astra -c 'model_reasoning_effort="ultra"'`를 붙여 띄운 상태로 T001·T002를 하고 있다. 각 작업의 보고가 끝나 창이 비면 `ccodex`만으로 다시 띄운다. 그 전에는 끊지 않는다.
- 참고 관측: worktree 폴더에서 `ccodex`만으로 띄운 직후의 하단 표시는 dev-a "default", dev-b "xhigh"였다(재시작 전 `D:\hbstudio`에서는 둘 다 "ultra").
- 새 worktree 폴더에서 처음 띄우면 "Trust this folder?" 대화상자가 `blocked`로 잡힌다. 사용자가 이 두 경로에 한해 매니저의 수락을 허락했다(2026-11-16).
- `ops\dispatch.ps1` 첫 사용: 한글 한 줄이 깨지지 않고 도착, `prompt --wait` 뒤 상태 `working`, 턴이 끝나면 `done`.
- 사용자 허락(2026-11-16): 작업이 바뀔 때의 `/new`는 묻지 않고 보낸다. Codex 재시작은 매번 여쭙는다.
