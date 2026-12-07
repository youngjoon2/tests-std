# 이어받기 안내

main `14f634d`(`14f634db5bab0cf5cda8cb9fc3a2d78de790e57a`) 기준이다. 이 저장소를 처음 이어받는 사람(새 주도 세션, 구현·검토 에이전트, 사람 기여자)이 어디서 시작하고, 지금 무엇이 끝났고 무엇이 열려 있고, 처음에 무엇을 할지 적는다. 이 문서는 주도 세션이 고친다.

- 2절과 3절은 기준 커밋의 사진이다. 그 뒤의 상태는 실시간 원천에서 읽는다: 조율 가지 `coord`의 `BOARD.md`(보드), 조율 가지 `coord`의 `packages/FR/owner-checks.md`(소유자 확인 목록), [수용 체크리스트](../spec/requirements.md#4-수용-체크리스트). 이 PC에서 조율 가지는 `D:\hbstudio-wt\coord`에 있다([setup.md](setup.md) 2절).
- 절차는 되풀이하지 않는다. 주도 세션의 절차는 [lead.md](lead.md), 꾸러미의 흐름과 파일 형식은 [workflow.md](workflow.md), 에이전트의 규칙은 [AGENTS.md](../../AGENTS.md), 이 PC의 배치는 [setup.md](setup.md), 도구는 [tools/README.md](../../tools/README.md)다.
- 진행 이력(꾸러미마다의 지시, 보고, 판정)은 git과 조율 가지에 있다. 판정의 원천은 조율 가지 `coord`의 `packages/FR/judgment.md`(판정 파일)다. 7단계 뒤의 개선 계획(IMP)부터의 판정 J112~는 조율 가지 `coord`의 `packages/IMP/plan.md`(개선 계획) 5~7절에, UI/UX·언어 리뷰(UXR)와 gate를 빠르게 하는 꾸러미(GATE)의 판정은 `packages/UXR-W/judgment.md`에 있다.

## 1. 누가 무엇을 먼저 읽는가

역할을 정하는 규칙은 [AGENTS.md](../../AGENTS.md) 0절과 [CLAUDE.md](../../CLAUDE.md)에 있다. 여기서는 역할마다 읽는 차례만 적는다.

| 읽는 사람 | 차례 | 그다음 |
|---|---|---|
| 새 주도 세션 | [CLAUDE.md](../../CLAUDE.md) → [lead.md](lead.md) → 보드 → [설계 목차](../design/README.md) | 이 문서의 2~4절, [코드 지도의 색인](../architecture/code-map/README.md). 보드를 실제 상태와 대조한다([lead.md](lead.md) 2절) |
| 구현·검토 에이전트 | [AGENTS.md](../../AGENTS.md)와 꾸러미의 `brief.md`. 둘이 역할 문서 전부다 | 지시의 "필독". 코드의 자리는 [코드 지도](../architecture/code-map/README.md)(크레이트 표, 기능에서 코드로, 고치는 법) |
| 사람 기여자 | [저장소 README](../../README.ko.md) → [문서 목차](../README.ko.md) → [설계 목차](../design/README.md)와 설계 0~2장 | [overview.md](../architecture/overview.md), [코드 지도](../architecture/code-map/README.md), [실행 구조](../architecture/runtime.md), [기능 사양서](../spec/functional-spec.md), [workflow.md](workflow.md) |

새로 들어온 문서 다섯이 지도 노릇을 한다. 규범이 아니다. 규범(설계, 계약, [ux.md](../spec/ux.md), [requirements.md](../spec/requirements.md))과 다르면 규범이 맞다.

| 문서 | 물음 |
|---|---|
| [기능 사양서](../spec/functional-spec.md) | 지금 무엇을 할 수 있고, 어디까지 확인했는가 |
| [실행 구조](../architecture/runtime.md) | 프로세스, 통로, 스레드, 흐름, 디스크 위의 상태가 어떻게 도는가 |
| [코드 지도의 색인](../architecture/code-map/README.md) | 뿌리 폴더와 크레이트 54개, 기능은 어느 코드에, 자주 하는 변경은 어디를 고치는가 |
| [pure.md](../architecture/code-map/pure.md), [io.md](../architecture/code-map/io.md), [app.md](../architecture/code-map/app.md) | 크레이트 안에서 파일마다 무엇을 하는가 |

## 2. 지금 상태 (main `7e4c32e`)

기준은 이 문서 머리의 main `14f634d`이다. 절 제목의 `7e4c32e`는 앞 기준이다(제목은 앵커라 그대로 둔다). 앞 기준 main `9531520`에서 `14f634d`로 옮긴 것은 문서 정리 꾸러미 UXR-DOC3(문서만)다: 2.1절의 UXR 물결 3과 gate의 줄과 문서 정리의 줄, 3.1절, 3.4절의 「UI/UX 리뷰(UXR) 뒤」 표, 4절. 그 앞의 기준 main `e69884a`에서 `9531520`으로 옮긴 것은 문서 정리 꾸러미 UXR-DOC2(문서만)다: 2.1절의 다섯 줄, 2.2절의 수, 3.1~3.3절, 3.4절의 「UI/UX 리뷰(UXR) 뒤」 표와 그 앞 표들의 닫힘, 4절. 그 앞의 기준 main `6288a53`(꾸러미 VENDOR-DOC가 고침)에서 `e69884a`로 옮긴 것은 문서 정리 꾸러미 DOC-REV(문서만)다: 2.1절의 개선 계획 줄, 2.2절의 수, 3.1절과 3.3절의 더한 줄, 3.4절의 「개선 계획(IMP) 뒤」 표와 그 앞 표들의 닫힘(개선 물결의 병합 커밋으로 적었다), 4.1절의 명령. 앞 판의 「닫힘(꾸러미 FU3-DOC)」은 그 꾸러미의 병합 `76d88d5`로 적었다. 3.4절의 「닫힘(`811cd59`)」은 이 문서를 고친 꾸러미 FU3-FIX-D(문서만, 판정 J92)가, 「닫힘(`e63f52e`)」은 꾸러미 FU3-FIX-E(코드와 문서, 앞 판에는 「닫힘(꾸러미 FU3-FIX-E)」으로 적었다)가 닫은 것이다. 세 번째 블랙박스 검토의 고침(꾸러미 BB3-FIX-OP, BB3-FIX-UI, BB3-FIX-FN, BB3-FIX-TOOL, BB3-FIX-REST)과 그 뒤의 BB3-FIX-TAIL, VENDOR가 닫은 것은 그 병합 커밋으로 적었다. 이 문서는 문서 꾸러미 BB3-FIX-DOC와 VENDOR-DOC(둘 다 문서만)가 고쳤다.

설계 12장의 단계 0~7, 그 뒤의 전체 검토와 수정 물결, AI 조작과 그 후속, 문서 정리, 소유자의 답 L1~L3, 경미한 후속 후보의 정리(FU), 토글 스위치의 모서리, 화면 다듬기와 그 소유자 리뷰 회차, 설명서 사진, 두 번째 블랙박스 검토와 그 고침, 남은 후속의 정리(FU3)와 그 문서 정리, 적합성 시험의 혼자 돌기(FU3-CONF), 독립 리뷰(FU3-REVIEW)의 고침 다섯(FU3-FIX-A~E), 세 번째 블랙박스 검토(BB3-FN, BB3-UI)의 고침 여섯(BB3-FIX-TAIL 포함), 외부 패키지의 소스를 저장소에 담는 일(VENDOR)이 모두 main에 병합됐다. 그 뒤 소유자의 개선 요구(IMP-001~014, 판정 J112~)의 개선 계획이 1단계(준비와 빌드의 입구, 개발 빌드 앱 폴더와 포터블 ZIP, 디버거 팩 템플릿), 2단계(벤치의 로컬 층, 실행 묶음, 계산 코드 명령, CSV 초안 가져오기, 팩 설치 UX와 zip, 그 화면), 키보드 단축키, 리뷰 문서 둘의 반영(외부 CSV의 관례, 정적 C 런타임, 팩 거부의 다음 할 일, 디버거 팩의 적합성 상대, 슬롯 기준 시간과 순서 기대), 부하에 흔들리던 시험의 정리까지 main에 병합됐다. 그 뒤 UI/UX·언어 리뷰(UXR, 소유자 2026-12-06 「모두 권장대로 진행해줘」)의 물결 0~3의 구현이 모두 main에 병합됐다(마지막은 UXR-T2와 UXR-T3). UXR에 남은 것은 소유자 확인(ACC-7.39, ACC-7.51), 3단계 엔진 꾸러미 뒤의 언어 꾸러미(ACC-7.29), 3.4절의 후속이다. 개선 계획의 3단계(세션 자원, 집계, 아티팩트, 비밀과 가림, 조작 수준 적합성)는 계약 P3-C1·P3-C2와 선언 P3-N1까지, AllSigned PC의 gate(E)는 E-1까지 병합됐고 나머지는 아직이다(4.0절). 아래 커밋은 모두 `git log --first-parent 14f634db5`에 있다.

### 2.1 끝난 것과 근거

| 일 | 끝난 main 커밋 | 근거 |
|---|---|---|
| 0단계: 재설정(저장소 재편, 새 문서와 규칙, gate와 도구) | `b42631e` | ACC-0.1~0.5. [ADR 0024](../adr/0024-stage-0-closing-decisions.md) |
| 1단계: 창 없는 최소 줄기(`hbs run --simulated`, `supply` 한 타입) | `f75f328` | ACC-1.1~1.10. 묶음 A와 기록 핵심 동결([접점 등록부](../architecture/interfaces.md#5-프로토콜-묶음과-동결-시점) 5장) |
| 2단계: 언어 전체와 첫 실행 가능한 앱 | `27628b4` | ACC-2.1~2.12. 묶음 B 동결. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) |
| 3단계: 엔진 완성과 안전 관문, 시뮬레이션 실행 화면 | `b9fdab0`(묶음 C 동결 `f7b7774`) | ACC-3.1~3.30. 장비 없이 가상 환경으로 검증([ADR 0030](../adr/0030-stage-3-without-devices.md)), Codex 세션 하나([ADR 0033](../adr/0033-codex-session-for-stage-3.md), [ADR 0034](../adr/0034-fault-devices-in-the-same-session.md)) |
| 4단계: 벤치 화면과 실장비 도달 | `30399e8`(상태 칸 `e5258c3`) | ACC-4.1~4.5. 4~7단계는 Codex 세션 하나([ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)) |
| 5단계: 디버그, 모니터, 팩, 디버거 | `26af609`(묶음 D 동결 `9e07631`) | ACC-5.1~5.6. [ADR 0036](../adr/0036-codex-session-reset-after-stage-5.md) |
| 6단계: AI 대화와 제안 검토, 지식 통로 | `4863b65` | ACC-6.1~6.6 |
| 7단계: 증명과 `legacy\` 제거, 화면 언어, 명령을 치지 않는 작성, CSV 형식 | `fe3a27d`, 후속의 마지막 `3956401` | ACC-7.1~7.7. [ADR 0037](../adr/0037-ui-language-and-typing-free-authoring.md), [ADR 0038](../adr/0038-csv-format-view-convert-import-export.md) |
| 전체 검토 FR과 수정 물결 1~3(꾸러미 71개) | `f65dbac` ~ `c90f879` | 판정 파일 1~9절. [ADR 0039](../adr/0039-full-review-owner-bundles.md)~[ADR 0043](../adr/0043-operator-lines-and-ai-turns.md) |
| 명령 프롬프트(cmd.exe)만 있는 PC의 준비와 빌드 | `a603a55` | [ADR 0044](../adr/0044-build-from-cmd.md), [setup.md](setup.md) 11절 |
| 블랙박스 검증 BB-X와 그 수정 | `fd78b2d`, `5b70561`, `b485853` | 판정 파일 「BB-X」~「BB-DOC」 |
| AI 조작(계약 59, 새 크레이트 `hbs_control_mcp`) | 계약 `e50fbff`, 구현 `66d90f1` ~ `5ef0d50`, 상태 칸 `7ff0aa0` | ACC-7.8~7.16. [ADR 0045](../adr/0045-ai-agent-operates-the-app.md), [접점 등록부](../architecture/interfaces.md#37-7단계-뒤-ai-조작-adr-0045) 3.7절 |
| AI 조작의 후속 | `8e451db`, `6674db0`, `f2c5b15`, `ffaca1b`, `01eb4ec`, 상태 칸 `20eff48` | 판정 파일 「AIC-CLI」~「AIC-CLOSE」 |
| 문서 정리와 각진 모서리 | `196cc4f`, `7da3cf4`, `68a54fc`, `e95adb8`, `27b9655` | [ADR 0046](../adr/0046-square-corners.md). 판정 파일 「DOC-HOME」~「DOC-FIN」 |
| 문서 정리 물결 1: 기능 사양서, 실행 구조, 코드 지도 셋 | `9b7e07e`, `1128499`, `d5a03f5`, `b9a3f92`, `72ad54d` | 판정 파일 「DOC-SET 물결 1」 |
| 문서 정리 물결 2: 코드 지도의 색인과 이 문서(DOC-HAND), 계약 문서·요구·등록부·설계의 글을 코드에 맞춤(DOC-ALIGN) | `65182af`, `7e4c32e` | [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md). 판정 파일 「DOC-SET 물결 2」 |
| 문서 정리의 남은 끝(DOC-LAST), 소유자 답 L1~L3: 창의 바깥 모서리(WIN-CORNER), 앱 실행 폴더(APP-DIR), 라이선스(LIC), 지금 std 0.7.1의 글(STD-TEXT) | `003e225`, `076b1d2`, `b4e9237`, `1b556ee`, `692a7ad` | [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md), [ADR 0049](../adr/0049-square-window-corners.md). 판정 파일 「DOC-SET 물결 2」, 「소유자 답 2026-11-29」 |
| 경미한 후속 후보의 정리(FU): 대화 닫기 검토의 경미 넷과 견본 창의 토글(FU-GA), 시작한 쪽의 글과 셸 키의 묶음(FU-GB), 적합성 글의 두 언어와 손 다이제스트 판 4(FU-ENG), 모니터 값의 글과 닫힌 연결의 머리(FU-RUN), gate의 `links` 단계·앱 실행 폴더 검사·`invoke-path`·`testBins`·`hbs_rpc` 시험 하나(FU-TOOL), 입력 한도와 `WireError`의 두 언어 글(FU-LANG), 실행 패널의 벤치 값 검증 수준(FU-RUN2), 넘은 입력 한도의 값(FU-LIM), 그 문서 몫(FU-DOC) | `2dbda47`, `af19d08`, `6ca81d7`, `db033b9`, `e7fef78`, `80c44b1`, `9b3e1bb`, `2461e1b`, `fbc03dc`(상태 칸 `ff9eff7`) | 판정 파일 「FU: 경미한 후속 후보의 정리」. 공통 지시는 조율 가지 `coord`의 `packages/FU/common.md`. 아래 3.4절의 「닫힘」 |
| 토글 스위치의 모서리(TGL-SOFT): 스위치의 바탕과 손잡이만 조금 둥글게(0.25 rem, 0.125 rem), 그 밖의 상자는 각진 채 | `142a3a0`(색인 `3836489`) | [ADR 0050](../adr/0050-rounded-toggle-switch.md). 판정 파일 「TGL-SOFT」 |
| 커밋 메시지는 영어로, 핵심 내용만, 귀속 줄 없이(소유자 지침 2026-11-29, [AGENTS.md](../../AGENTS.md) Rev 21) | `9f799e0`, `e910029` | [lead.md](lead.md) 15절 |
| 화면 다듬기(UIX 뼈대, UIX-B 내용 화면)와 소유자 리뷰 회차: 메뉴 막대, 종류별 트리, 실은 글꼴, 입체감 설정, 확정 견본 6판, 벤치 패널, 글자 크기의 단계, 확대 키 Ctrl+= / Ctrl+- / Ctrl+0, 장면 도구 | 결정 기록 `f67aa0a`, `8f8ff0f`, `748106a`, `68a02bd`. 병합 `6217106` | [ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md)~[ADR 0054](../adr/0054-owner-review-of-the-ui-overhaul-and-zoom-keys.md). 판정 파일 「UIX, UIX-B: 화면 다듬기」, 「UIX, UIX-B: 소유자 리뷰 회차」(소유자 답 "지금 병합 (권장)"). Codex 세션 둘이 구현했다 |
| 설명서 사진(MAN-SHOT): `docs/manual/images/`의 아홉 장을 병합한 화면(main `6217106`의 장면 그림)으로 바꾸고 대체 글과 설명을 맞춤 | `66de98e` | 판정 파일 「UIX, UIX-B: 소유자 리뷰 회차」의 소유자 답(설명서 사진 "다시 찍어 채택 (권장)"). 조율 가지 `coord`의 `packages/MAN-SHOT/report.md` |
| 두 번째 블랙박스 검토(BB2-UI, BB2-FN)와 그 고침: AI 조작의 프로젝트 밖 경로와 경계 검사, 핸들로 하는 롤백, 기록의 쪽 조회, 배경 조회(BB2-FIX-FN), CSV 상세 줄, DUT 폼 머리, 새 파일 표시, 보기 → CSV, 클립보드 상태, 트리의 쪽 넘김, 스크롤 막대, render 안의 일, 문서 넷(BB2-FIX-UI) | `9965fd4`, `b93b2d4` | 판정 파일 「BB2: 두 번째 블랙박스 검토와 고침」과 조율 가지 `coord`의 `packages/BB2/judgment.md`(차단 셋의 교차 검토 PASS). Codex 세션 둘이 검토하고 고쳤다 |
| 남은 후속의 정리(FU3): 견본과의 경미·낡은 결과의 시험·꺼진 동작의 이유·장면의 결정성·감독기 아래의 모델 시험(FU3-UI), CSV의 `대응 없음`·계획과 변환기의 구조·동작 아래 창의 표기(FU3-PLAN), 앱 실행 폴더의 고지문(FU3-TOOL), 엔진의 끝 코드·제때의 심장박동·전송 글 한 곳·드라이버 글(FU3-ENG, 별도 검토와 수정 회차), 계획 낱말 한 곳·키트 라벨의 줄 상자·Rows 행 높이·대화의 전송 글(FU3-KIT), 링크되는 외부 패키지의 라이선스 본문(FU3-LIC), 그 문서 정리(FU3-DOC: 이 문서, 기능 사양서, 실행 구조, 코드 지도, 설명서, 설계 목차 D3, 절차 문서) | `0a89496`, `fd9a222`, `e9141a2`, `5c76336`, `06c6379`, `7edf2ef`, `76d88d5` | 판정 파일 「FU3: 남은 후속의 정리」(J73~J81). 공통 지시는 조율 가지 `coord`의 `packages/FU3/common.md`. 아래 3.4절의 「닫힘」 |
| 적합성 시험의 혼자 돌기(FU3-CONF): 제품 드라이버로 적합성을 돌리는 시험 열다섯이 같은 시험 실행 파일 안에서 혼자 돈다(`hbs_testkit::supervise_alone`), 대역 DLL이 선택을 읽은 뒤 일지를 쓴다 | `baf777a` | 판정 파일 「FU3: 남은 후속의 정리」의 J82(전체 gate의 되풀이와 결함 L3)와 J83(보고를 받아들임) |
| 독립 리뷰(FU3-REVIEW, 렌즈 넷: A 안전·정직성·계약, B 화면, C 시험과 도구, D 문서와 코드)와 그 고침: 화면의 도구 줄·잘린 덩이의 툴팁·칩 줄·Timeline 역할 이름·프로젝트 범위의 신선도·뷰 시험(FU3-FIX-B), 엔진의 끝 코드 4·감독된 시뮬레이터 시험·gate의 외부 패키지 단계와 스크립트 자체 시험·이름 붙인 일지 기다림(FU3-FIX-C), AI 조작 글의 자리·경로 거부의 까닭·벤치 실행의 요청 파일·층 이유·AI가 시작한 실행의 저장하지 않음·정거장 글·계약의 표면(FU3-FIX-A, 두 회차, 렌즈 A의 별도 검토) | `3495a78`, `c9fed13`, `899fadf`, 문서(FU3-FIX-D) `811cd59`, 엔진이 지은 글의 자리(FU3-FIX-E) `e63f52e` | 판정 파일 「FU3-REVIEW: 독립 리뷰의 판정」(J84~J94)과 조율 가지 `coord`의 `packages/FU3-REVIEW/judgment.md`(나눔, 렌즈마다의 `review-*.md`). 아래 3.4절의 「독립 리뷰 뒤」 |
| 세 번째 블랙박스 검토(BB3-FN, BB3-UI: 판정 모두 수정 필요. 차단 없음, 주요는 BB3-FN 다섯과 BB3-UI 넷이고 둘이 겹침)와 그 고침: AI 조작의 내보내기 사실·승인 전의 인자 이유·가져오기 대상의 쥠·시작 실패의 자리 시험·`open_example`과 `엔진 폴더`의 글(BB3-FIX-OP), 넘치는 영역의 키트 막대·메뉴 폭·계획 낱말·보기의 이유·첨부 줄·클립보드의 앎·용어집·장면 도구(BB3-FIX-UI), CSV의 `풀리지 않음`·엔진의 끝 코드(마지막 쓰기, 거부된 시작, 입력의 끝)·명령줄 글·`unencodable` 하나·시험의 `Lease` 하나(BB3-FIX-FN, 별도 검토 PASS), 제3자 고지 쓰기의 대소문자·`build-app.cmd`의 빈 인자·네트워크 문서(BB3-FIX-TOOL), 실행 패널의 막대 둘·계획 낱말·보기 메뉴의 「원문」(BB3-FIX-REST), 그 문서 정리가 찾은 코드의 끝: Rust 글 대신 시스템의 글이나 `시스템의 글 없음`(BB3-FIX-TAIL) | `9b07295`, `fddf8d7`, `5c68526`, `70e1c3e`, `6756685`, `41b9135` | 조율 가지 `coord`의 `packages/BB3/judgment.md`(J95~J107)와 `packages/BB3-FN/review.md`, `packages/BB3-UI/review.md`. 공통 지시는 `packages/BB3-FIX/common.md`. Opus 에이전트가 꾸러미마다 구현했다. 아래 3.4절의 「세 번째 블랙박스 검토 뒤」 |
| 외부 패키지의 소스를 저장소에 담음(VENDOR, 소유자 지시 2026-12-01): `Cargo.lock`의 외부 패키지 636개를 `vendor\`에(Windows 빌드가 컴파일하는 309개는 소스 그대로, 나머지 327개는 매니페스트와 빈 대역 파일), cargo는 `.cargo\config.toml`로 오프라인으로 그곳만 읽음, `tools\vendor.ps1`, gate의 `vendor` 단계, 네트워크 없는 PC의 길([setup.md](setup.md) 12절), `ops\setup.cmd`의 빈 인자 거부 | `6288a53` | [ADR 0055](../adr/0055-vendored-dependencies.md). 조율 가지 `coord`의 `packages/BB3/judgment.md`의 J98, J99, J108과 `packages/VENDOR/report.md`. 문서 몫은 꾸러미 VENDOR-DOC. 아래 3.4절의 「외부 패키지의 소스를 담은 뒤」 |
| 개선 계획 1단계: 준비와 빌드의 입구(ONB-1), 개발 빌드 앱 폴더·포터블 ZIP·디버거 팩 템플릿(ONB-2), PowerShell 5.1의 catch 고르기 결함을 피하는 빌드 자리 코드(TOK), 그 규칙을 gate의 `format` 단계로(PS1-CATCH: `tools/`·`ops/`의 `.ps1`에 catch 절 셋 이상 금지) | `7cdbb49`, `67c119a`, `4a06dde`, `b277f79` | 조율 가지 `coord`의 `packages/IMP/plan.md`의 J112, J114, J115, J117, J152 |
| 2단계의 계약과 N 차선: CSV 초안 가져오기(CSVD), 계약 변경 P2-C(로컬 층, 실행 묶음, 계산 코드 명령, 기록 판 5), 팩 설치 UX와 zip(PKX, 보안 별도 검토), 로컬 층(LB-N, 안전 별도 검토), 계산 코드 명령(CALC-N1 별도 검토, CALC-N2: 제품 팩 `calc`와 `hbs-cmd-calc.exe`), 실행 묶음(SUITE-N1 별도 검토, SUITE-N2) | `5a2a8dd`, `6fb47d9`, `e4715f8`, `41d2bc0`, `fe88813`, `68be7ac`, `fd6dc87`, `9b230f7` | [ADR 0056](../adr/0056-csv-draft-import.md)~[ADR 0060](../adr/0060-pack-install-ux-and-zip.md). 판정 J113, J114, J116, J118~J121, J124, J129, J131, J132, J134, J135, J143, J146, J147. [접점 등록부](../architecture/interfaces.md) 3.8절, 3.12절 |
| 키보드 단축키(IMP-014): 계약 변경 KEY-C, 순수 판정(KEY-N1), 키 파일의 행 패치(KEY-N2), 앱의 등록과 잠긴 안전 키와 벤치 다시 실행 확인(KEY-G1), 키 편집기(KEY-G2), 편집기·찾기 막대·완성의 키와 등록의 차례(KEY-G3). KEY-N1·N2는 입력 검증, KEY-C·G1·G2·G3은 안전 별도 검토 | `963e6bc`, `635f655`, `4bea6f1`, `ac3e79c`, `5ee40f0`, `a63e169` | [ADR 0064](../adr/0064-user-keymap-and-key-editor.md), [ADR 0065](../adr/0065-keys-and-bench-safety.md). 판정 J125, J126, J130, J133, J136, J139~J142, J144, J145, J149, J153, J158, J159, J163, J167, J168, J171. ACC-7.17~ACC-7.21. [접점 등록부](../architecture/interfaces.md) 3.9절 |
| 2단계의 화면(G 차선): 로컬 층(LB-G), 계산 출처와 도움말과 완성(CALC-G), 실행 묶음(SUITE-G), CSV 초안 가져오기(CSVD-G), 팩 관리자의 다음 할 일(PKG-HINT-G), 모니터의 행이 그 실행의 것(MON-FIX, MON-FIX2) | `bb8e327`, `b5cd2fa`, `2c6cec2`, `d3d2298`, `404381c`, `e1bda05`, `d7f6669` | 판정 J151, J156, J162, J166, J173, J176, J179, J183. 소유자 확인은 ACC-7.22 |
| 엔진의 늦은 안전 재시작 결과(ENG-LATE, 안전 별도 검토)와 디스크의 빌드 산출물 정리(CLEAN-1: 지울 추적 파일 없음, 문서의 수와 죽은 참조) | `7cd6f42`, `bc3c75b` | 판정 J128, J150, J155, J160 |
| 리뷰 문서 둘의 반영(소유자 J157, J161): 외부 CSV의 관례(REV-CSV1), 정적 C 런타임(REV-CRT), 팩 거부의 다음 할 일(REV-HINT), 디버거 팩의 적합성 상대(계약 REV-DBG-C, 구현 REV-DBG-N 별도 검토) | `a3393e9`, `a56b2e7`, `d29a2b4`, `8b624e5`, `f7a3bc4` | [ADR 0066](../adr/0066-external-csv-conventions.md), [ADR 0068](../adr/0068-debugger-conformance-peer.md). 판정 J157, J161, J169, J170, J172, J180, J185, J187, J190 |
| 슬롯 기준 시간과 순서 기대(소유자 J161, J164): 계약 변경 SLOT-C, 언어와 계획(SLOT-N1, G 차선), CSV 변환(SLOT-N3), 엔진·기록 판 6·내보내기 판 3(SLOT-N2, 별도 검토), 화면(SLOT-G) | `2619a05`, `ff0cd7d`, `9a3d3bd`, `db58e7d`, `e69884a` | [ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md). 판정 J164, J174, J177, J178, J188, J189, J192, J194, J198. [접점 등록부](../architecture/interfaces.md) 3.10절 |
| 부하에 흔들리던 시험의 정리: 시험이 실시간에 기대던 것을 사건으로(LOAD, LOAD-2, LOAD-3, LOAD-4N, LOAD-5, LOAD-6, LOAD-8), 사례 하나에 묶인 일을 나눔(LOAD-7, LOAD-9), `testBins.map`의 `hbs_cli` → `hbs_driver_gdb`(주도 세션의 정책 조정). 그 과정에서 드러난 제품 결함 셋: 내부 실패 끝의 마지막 답 쓰기(LOAD-4N이 고침), 늦은 안전 재시작 결과(위 줄의 ENG-LATE가 고침), 사람 물음 한계 타이머가 서는 때(LOAD-8이 고침) | `09a8b37`, `ef97896`, `72a9223`, `657cfa2`, `916ccfc`, `67295ab`, `906ec4c`, `a5a8448`, `cfab9aa`, `8d66467` | 판정 J119, J122, J127, J128, J148, J154, J165, J175, J182~J184, J186, J191, J193, J195~J197 |
| 문서 정리(DOC-REV, 문서만): 설계 6.7절의 슬롯 줄의 오류, 설계 목차의 결정 줄, 접점 등록부의 상태 칸, 수, 실행 구조, 옛 시험 이름, 코드 지도, 계약 문서의 남은 줄, 이 문서, 수용 항목 ACC-7.17~ACC-7.22 | `8ad22ed` | 조율 가지 `coord`의 `packages/DOC-REV/` |
| 개선 계획 3단계의 시작과 gate E: 세션 자원·집계·아티팩트·비밀의 계약(P3-C1, P3-C2)과 선언과 언어(P3-N1), 네이티브 gate의 골격과 앞 네 단계(E-C, E-1), 실시간에 기대던 시험(LOAD-10, LOAD-11) | `997706f`, `1dbee07`, `c95f981`, `a4a0c36`, `3145b77`, `a886518`, `966aaf5` | [ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../adr/0062-secrets-and-masking.md), [ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md). 판정 J196, J199~J207. [접점 등록부](../architecture/interfaces.md) 3.14절 |
| UXR 물결 0·1: 언어 규칙과 소유자의 답 넷(UXR-C1), 시각 체계(UXR-VIS), 이유에서 다음 동작으로·알림 목록·신호와 작업 표시줄 깜박임(UXR-FLOW), 글의 두 언어(UXR-L1, UXR-L2, UXR-L2F, UXR-L3), 설명서를 앱 폴더와 ZIP에(UXR-MAN) | `d550082`, `f99fb78`, `9d04709`, `276e20c`, `fb782d0`, `f7c753b`, `8d49e6b`, `ee49ecb` | [ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md). ACC-7.23~7.28. 남은 이름 붙은 한계는 ACC-7.29(엔진·전송·rpc·링크의 산문) |
| UXR 물결 2: 실행의 입구와 F5, 테스트 중심의 실행, 탐색과 「찾기」 패널, 결과의 흐름, 작업대, 키·문맥 메뉴·팔레트(계약 UXR-C2와 정리 UXR-C3, 구현 UXR-RUN, UXR-TEST, UXR-RUN2, UXR-NAV, UXR-WORK, 남은 것 UXR-FIN, UXR-FIN2). 직행 시작은 별도 검토(안전 렌즈) | `edacd8f`, `0d5890b`, `ad336cc`, `88b2455`, `400fa42`, `9ec63bf`, `df27b1c`, `26f5bd7`, `0646810` | [ADR 0071](../adr/0071-ui-review-wave-2.md). ACC-7.30~7.38. 소유자 확인은 ACC-7.39 |
| UXR 물결 3: 첫 벤치를 한 흐름으로(UXR-W3H), 무인 실행 허가의 목록과 거두기(UXR-W3I), 멈춘 자리의 이름과 까닭(UXR-W3J, 표는 UXR-T1), 기록 걷기(UXR-W3K), 콘솔과 수동 결과(UXR-W3L), 중단점의 유지와 켜고 끄기(UXR-W3M), 검토와 대화(UXR-W3N), 팩의 검사에서 허용까지와 적합성 시험(UXR-W3O). 그 남은 것: 벤치 쪽의 장비 더하기와 다음 동작·허가 목록의 까닭·검토를 연 뒤의 키·엔진 없는 장면(UXR-T2), 벤치 거부의 언어마다 제 글·날짜 계산 한 곳(UXR-T3). 계약은 UXR-C4. UXR-W3H·W3I·W3J·W3L·W3O와 UXR-T3은 별도 검토 | `4e74014`, `913e3df`, `51f3079`, `6c3e99f`, `db05416`, `4ee0bca`, `aaf93cb`, `8ee29d9`, `504dd11`, `9531520`, `96ae37c`, `5586bd4` | [ADR 0072](../adr/0072-ui-review-wave-3.md). ACC-7.40~7.50. 소유자 확인은 ACC-7.51. [접점 등록부](../architecture/interfaces.md) 3.15절 |
| gate를 빠르게와 흔들리던 시험: 작업 수 4와 가벼운 꾸러미 확인(GATE-JOBS), 프로세스 시험의 끝과 외부 크레이트 opt-level 1(GATE-TEST), 자식의 첫 스레드 찾기(GATE-SPAWN), 직행 시작 시험과 읽지 않은 프로그램의 파이프(GATE-FIX), 혼자 도는 사례를 먼저(GATE-SPLIT). 그 과정에서 드러난 제품 결함: 끝난 프로세스를 남은 Job 구성원 때문에 끝나지 않았다고 하던 것(SIM-REAP, 안전 별도 검토). 전체 gate는 다른 worktree가 빌드하거나 시험하지 않을 때 돌린다는 규칙과 절차 문서(GATE-DOC) | `6716078`, `9e0c623`, `e835b46`, `46b140a`, `9964473`, `9fe95c1`, `8682bc3` | [ADR 0073](../adr/0073-faster-package-checks.md), [ADR 0074](../adr/0074-quiet-full-gate.md). 조율 가지 `coord`의 `packages/UXR-W/judgment.md`의 「gate 빠르게」부터 |
| UXR 물결 2·3의 문서 정리(UXR-DOC2, 문서만): 설명서, 기능 사양서, 화면 기준과 용어집, 수용 항목의 상태, 계약 문서, 코드 지도, 이 문서 | `14f634d` | 조율 가지 `coord`의 `packages/UXR-DOC2/report.md`. 그 뒤의 남은 줄은 꾸러미 UXR-DOC3 |

- 프로토콜 묶음 A~D는 동결했다. 공개 안정 선언은 아직 하지 않았다(ACC-7.4, 실장비 확인 뒤).
- 실장비 연결과 무장은 3단계 안전 관문 뒤에 켜졌다(ACC-3.13). 그러나 이 PC에는 장비가 없고([setup.md](setup.md) 9절), 아무것도 실장비로 확인하지 않았다.

### 2.2 검증 수준

수용 체크리스트의 항목은 125개다(ACC-0.1~ACC-7.51). 상태 칸을 그대로 나누면 이렇다. 단계별 칸은 [requirements.md](../spec/requirements.md#4-수용-체크리스트) 4장, 기능별로는 [기능 사양서](../spec/functional-spec.md#5-수용-항목에서-기능으로) 5절이다.

| 상태 | 항목 |
|---|---|
| 자동 시험으로 확인 | 106개. UXR의 ACC-7.23~7.28, 7.30~7.38, 7.40~7.50이 든다(실물 화면은 ACC-7.39와 7.51의 소유자 몫). 앞의 것 가운데 ACC-2.12, 5.3, 6.1, 7.2, 7.5, 7.6, 7.7, 7.11, 7.14, 7.21은 상태 칸이 실물 화면, 실제 보드, 실제 에이전트, 실제 키보드의 몫을 소유자 확인으로 따로 남긴다. 키보드 단축키의 ACC-7.17~7.21은 개선 계획에서 닫혔다(main `635f655`~`a63e169`) |
| 소유자 확인 | ACC-0.4(2026-11-19) |
| 소유자 확인 필요 | ACC-2.9, 3.14, 3.15, 4.4, 4.5, 5.6, 6.6, 7.3, 7.4, 7.22(개선 계획의 화면과 실물), 7.39(UXR 물결 1·2), 7.51(UXR 물결 3)(3.1절) |
| 미확인 | ACC-7.29(엔진 쪽 산문의 두 언어. 3단계 엔진 꾸러미 뒤의 언어 꾸러미) |
| 실장비 미검증 | ACC-4.3(자동 몫은 루프백과 메모리 안 상대) |
| 자동 몫만 확인 | ACC-5.2(루프백 RSP 상대와 시험 DLL. 실제 GDB 서버와 벤더 DLL은 실장비 미검증), ACC-5.4(실제 Python 실행은 소유자 확인 필요) |
| 그 밖의 글 | ACC-5.5 동결, ACC-6.3 자동 시험과 gate의 계층 규칙으로 확인 |

- 시뮬레이션, 쌍둥이, 결함 장치, 재생 상대, 루프백으로 닫은 항목은 드라이버와 실장비를 증명하지 않는다.
- 실제 AI 에이전트(Claude, Codex, Copilot)로 확인한 것은 없다. AI 대화와 조작의 자동 시험은 각본대로 답하는 상대와 재생 상대로 돈다.
- 화면은 창 없는 gpui 시험으로 확인했다. 화면 다듬기(UIX)부터는 그 꾸러미의 에이전트와 리뷰가 자기 worktree에서 지은 개발용 장면 창(`crates/hbstudio/examples/uix`, `uix_scenes`)을 띄워 그 창 하나만 찍은 그림으로도 견본과 견줬다([ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md) 결정 3, 찍기만, 시뮬레이션만, 그림은 커밋하지 않음). 그 그림은 다듬기의 확인이고 소유자 확인을 대신하지 않는다. 눈으로 보는 확인은 3.1절의 소유자 몫이다.

## 3. 열린 일

기준 커밋의 사진이다. 보드와 소유자 확인 목록이 바뀌었을 수 있다.

### 3.1 소유자 확인(화면, 실제 프로그램)

목록의 원천은 조율 가지 `coord`의 `packages/FR/owner-checks.md`(화면 A~N과 J10~J18, M-README, M9, 실장비 R1~R8, 그 밖의 소유자 몫)와 수용 체크리스트의 "소유자 확인 필요"다. 주도 세션과 에이전트는 화면을 띄우거나 읽지 않는다([lead.md](lead.md) 12절). 예외는 지시가 허락한 꾸러미의 장면 창 찍기([ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md) 결정 3)이고, 그것도 소유자 확인을 대신하지 않는다.

- 화면 확인표 1차·2차(ACC-2.9, ACC-3.14), 단계 화면 ACC-4.5, ACC-5.6, ACC-6.6
- 실제 Python 실행(ACC-5.4)
- 실제 에이전트의 로그인과 MCP 상속(ACC-6.1)
- AI 조작의 실물 창(ACC-7.11)과 실제 에이전트 왕복(ACC-7.14)
- cmd만 있는 PC의 `ops\setup.cmd apply`([setup.md](setup.md) 11절)
- 네트워크 없는 PC의 준비([setup.md](setup.md) 12절의 표에서 「해 보지 않음」인 줄, 판정 J109): Git for Windows 설치 파일로 git 설치, 네트워크가 되는 PC에서 만든 Visual Studio Build Tools의 오프라인 배치로 MSVC와 Windows SDK 설치, `rustup-init.exe`를 `--default-toolchain none`으로 설치, 설치된 PC의 `cargo-deny.exe`(0.20.2, gate에만 필요)를 같은 자리로 옮기기. 받은 트리만으로 네트워크 없이 빌드, 시험, 전체 gate, `ops\build-app.ps1`이 되는 것은 이 PC에서 빈 cargo 홈으로 확인했다(꾸러미 VENDOR)
- 앱 실행 폴더(`ops\build-app.ps1`, `ops\build-app.cmd`)에서 띄운 `target\app\hbstudio.exe`의 실물 창. 창 없이는 그 폴더의 `hbs.exe`로 시뮬레이션 실행과 팩 목록까지만 확인했다(꾸러미 APP-DIR, main `b4e9237`)
- GitHub에서 README가 그려지는 모양(M-README)
- 각진 모서리와 토글 손잡이의 구분(J15)
- 창의 바깥 모서리(J16, [ADR 0049](../adr/0049-square-window-corners.md)): Windows 11에서 주 창과 설정 창의 바깥 모서리가 각진지, 최대화했다가 복원한 뒤와 화면 가장자리에 붙였다가 뗀 뒤에도 그런지, Windows 10에서 두 창이 전과 같이 열리는지
- 견본 창(`crates/hbs_ui/examples/gallery`)의 쪽 `토글`의 실제 모양(J17): 두 테마, 꺼진 토글의 색(꾸러미 FU-GA, main `2dbda47`). 스위치의 모서리는 뒤에 조금 둥글어졌다(TGL-SOFT, main `142a3a0`)
- 화면 다듬기와 그 후속 뒤의 화면(소유자 확인 목록의 N절 「화면 다듬기와 그 후속 뒤 (UIX, BB2, FU3)」). 에이전트는 장면 창의 그림으로만 봤다
  - N1. 화면 다듬기의 확인 목록 조율 가지 `coord`의 `packages/UIX/owner-check.md`. R1~R3과 3절의 경미 목록은 FU3-PLAN·FU3-UI·FU3-KIT가 고치거나 이의로 남겼다. 남은 이의: 환영의 빈 상태 글, +4에서 결과 행의 DUT 이름, CSV 세부 열 18 rem, 대기의 Timeline 레인(아래 3.4절의 「화면의 경미한 차이」 줄)
  - N2. 트리 펼침표의 흐린 색, 변경 검토의 비교 줄 바탕색(두 테마), 권한 카드의 간격(꾸러미 FU3-UI, main `0a89496`)
  - N3. 키트 라벨의 줄 상자가 1.4 em이 되어 높아진 다섯 곳: 환영 화면의 시작 목록과 최근 폴더, 편집기 아래 표지 띠, 권한 카드, 벤치 패널의 장치 목록, 단계 보기의 Timeline 역할 행. 그리고 4단계 확대(+4)의 단계 보기에서 한 화면에 보이는 Rows 행 수(꾸러미 FU3-KIT, main `06c6379`, 판정 J80)
  - N4. 동작 아래 창의 표기(판정 J74, FU3-PLAN): 단계 카드·Details·다이어그램의 `응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`이 그 줄만으로 읽히는지
  - N5. 앱 실행 폴더의 `notices\`(FU3-TOOL, FU3-LIC): `.\ops\build-app.ps1` 뒤 `target\app\notices\`에 저장소 라이선스, 고지문, `third-party\`(외부 패키지 263개의 목록과 본문)가 있고 읽히는지(M9와 함께)
- 세 번째 블랙박스 검토 뒤의 화면(판정 J97, J102): BB3-UI의 A(장면 그림 168장과 견본 대조)는 PC 화면이 잠겨 하지 못했고 보류다. 소유자가 화면을 풀었다고 알리면 BB3 고침이 모두 든 그때의 main으로 Fable 검토 에이전트가 A를 한다(장면 도구의 지금 행렬은 25개 장면 176장). 그때 함께 볼 것: 넘치는 영역의 새 스크롤 막대의 모양(상태 표시줄 아래 끝의 가로 막대, 검토 줄의 가로 막대와 띠 바탕, 실행 패널의 출력 탭과 실행 전 확인 줄 목록의 막대), +4 화면의 레인·역할 목록 높이(2 DIP 늘어남), 장면 `uc10-monitor-menu`의 8장, 메뉴 「보기 → 원문」의 새 이름과 팝업 폭(꾸러미 BB3-FIX-UI, BB3-FIX-REST)
- 개선 계획(IMP)의 화면과 실물(ACC-7.22, [requirements.md](../spec/requirements.md#4-수용-체크리스트)에 모았다). 에이전트는 창 없는 시험으로만 봤다
  - 키(KEY-G1~G3): 상태 표시줄의 대기 칸과 툴팁, 키 편집기의 실물 모양, 실제 키보드의 녹화와 시스템 키, 한글 입력기가 켜진 채의 chord와 편집기 키(ACC-7.21의 소유자 몫)
  - 실행 묶음(SUITE-G): 실행 설정의 묶음 구역과 항목 행, 탐색 구역의 아이콘, 결과 보기의 항목 무리
  - CSV 초안 가져오기(CSVD-G): 탭의 `<이름> · 초안(…)` 표시와 잘림, 가져오기 확인 창의 단추 셋, 팩 관리자의 대응표 줄
  - 팩 관리자의 이유 줄(PKG-HINT-G): 이유 줄과 툴팁의 길이와 잘림, 두 자리 밖에서 이유 줄이 둘이 되는 모양. 패널과 엔진은 꺼지는 차례가 달라 같은 상태에서 이유가 다를 수 있다(판정 J179)
  - 슬롯(SLOT-G, SLOT-N3): 슬롯 레인의 배치, 막대(테두리), 격자와 끝 읽기 표식, 카드 칩, 다이어그램 막대와 범례 견본, 결과 행과 실행 패널 행의 꼴, CSV 표의 슬롯 행과 `slot` 줄 범위. 영어 근거 행의 `Event 13`과 순서 기대 자리 `Event 2`의 같은 낱말(판정 J198)
  - 순서 기대와 CSV 슬롯 변환의 가정 A1~A8([scenario-csv.md](../interfaces/scenario-csv.md)): 옛 실행기를 볼 수 있는 팀의 확인(판정 J164의 Q-3). 계약은 기본안으로 썼다
  - 포터블 ZIP: `ops\package-app.cmd`를 실제 release 빌드에 `cmd.exe`로 돌리기(꾸러미 REV-CRT는 `.ps1` 판을 돌렸고, cmd 판은 자체 시험이 돌렸다)
- UI/UX 리뷰의 화면(ACC-7.39는 물결 1·2, ACC-7.51은 물결 3. 볼 것의 목록은 [ux.md](../spec/ux.md) 12절 끝의 두 묶음). 창 없는 시험은 낱말, 사건, 치수, 쓴 바이트만 봤고 장면의 그림은 일부만 찍었다. 먼저 볼 만한 것: 실제 작업 표시줄 깜박임, 탭 전환기에서 실제 `Ctrl` 떼기, 벤치 설정 마법사의 새 걸음, 허가의 목록과 거두기 확인 창, 팩 상세의 바뀐 파일과 적합성 시험, 멈춘 자리의 두 표, 중단점 표식과 gutter 메뉴, 벤치 쪽의 [장비 더하기…], 검토를 연 바로 뒤의 키
- 알림: 설명서와 앞면 README의 환영 사진 `docs/manual/images/welcome.png`의 최근 폴더 행에 촬영용 작업 폴더의 절대 경로(사용자 이름 없음)가 보인다. 주도 세션이 그대로 두기로 했다(꾸러미 MAN-SHOT의 판정). 설명서의 사진은 모두 main `6217106`의 것이라 UXR 뒤의 화면과 다르다. 다시 찍을지는 소유자 확인과 함께 정한다(판정 「UXR-DOC2」)

### 3.2 실장비

모두 소유자의 장비 목록(O1)과 장비가 생긴 뒤다([lead.md](lead.md) 12절).

- ACC-4.3(시리얼과 HID), ACC-4.4(동작 탐침 뒤 첫 무장 실행), ACC-5.2(실제 GDB 서버와 벤더 DLL), ACC-7.3(실장비 확인표)
- 읽기 전용 탐침(ACC-3.15)과 동작 탐침
- 프로토콜의 공개 안정 선언(ACC-7.4)

**실장비가 붙기 전에 정할 것(안전).** 코드로만 보았고 돌려서 확인하지 않았다. 고쳐지지 않았다.

- **남긴 장비 잠금이 같은 엔진의 다음 연결을 막지 못한다.** 드라이버 프로세스는 끝났으나 그 Job의 구성원이 남은 때(`hbs_rpc`의 `Unsettled`), 엔진은 그 실행을 실패로 끝내고 장비 잠금을 남긴다. 그러나 같은 엔진이 곧바로 다시 연결하면 `acquire_device`는 기록한 어댑터 프로세스가 끝났는지만 보고 새 소유자로 바꾼다([hbs_machine_store.md](../interfaces/hbs_machine_store.md)의 「같은 엔진의 잠금(FR-FNB-10)」). 남은 구성원이 장비를 쥐고 있어도 잠금을 얻는다. 다른 엔진도 앞 엔진이 끝났으면 같다. 꾸러미 SIM-REAP의 안전 검토가 찾았고 그 꾸러미 앞부터 있던 것이다(조율 가지 `coord`의 `packages/SIM-REAP/review.md`의 「계약의 문제」 1). 지금은 실장비가 없어 병합을 막지 않았다.

### 3.3 소유자의 결정

- 라이선스: 닫힘(`1b556ee`, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 소유자의 답(2026-11-29)은 `MIT OR Apache-2.0`이고, 뿌리에 `LICENSE-MIT`와 `LICENSE-APACHE`가 있다(뿌리 [README](../../README.ko.md#라이선스))
- 앱 창의 바깥 모서리: 닫힘(`076b1d2`, [ADR 0049](../adr/0049-square-window-corners.md)). 소유자의 답(2026-11-29)은 각지게이고, 실물 창은 위 3.1의 소유자 확인(J16)이다
- O1 장비 목록([설계 15장](../design/15-owner-decisions.md))
- 옛 CSV 명령의 대응표. 장비 팩 쪽 몫이다([ADR 0038](../adr/0038-csv-format-view-convert-import-export.md)의 5)
- std 팩의 라이선스: 닫힘(`1b556ee`, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 제품 std 0.7.1의 `license`는 `MIT OR Apache-2.0`이다
- OD-8 TRACE32 시점(권고 b)
- gnu 툴체인 제거(이 PC의 기계 기본값, [setup.md](setup.md) 1절)
- Codex 업데이트
- E(PowerShell 실행 정책이 AllSigned인 PC의 gate): 닫힘(소유자의 답, 판정 J123, J161의 Q5·Q6). 서명 인증서는 쓰지 않는다. 「cmd로 가능하게」: gate와 자체 시험이 실행 정책에 기대지 않고 돌게 하는 온전한 gate이고, 스크립트 글을 PowerShell에 흘려 넣는 길은 택하지 않는다. Q6은 「cmd 길이 되는 PC」로 보고, 구현 언어는 주도 세션이 Rust로 정했다(Q7). E-C(`a4a0c36`)와 E-1(`3145b77`)은 병합됐고 E-2~E-4가 남았다(아래 4.0절). 그때까지 AllSigned PC에서는 빌드·시험·실행만 되고 gate는 다른 PC에서 돈다(판정 J112)
- 순서 기대 가정 A1~A8의 팀 확인(판정 J164의 Q-3): 위 3.1절

### 3.4 경미한 후속 후보

원천은 보드와 판정 파일이다. 항목마다 앞 기준 트리(main `6756685`)의 코드와 문서에서 지금도 열려 있는지 확인했고, 기준을 main `6288a53`으로 옮길 때 그 사이의 병합 둘(`41b9135` BB3-FIX-TAIL, `6288a53` VENDOR)이 바꾼 줄만 다시 봤다. 기준을 main `e69884a`로 옮길 때(꾸러미 DOC-REV)는 개선 물결의 판정과 보고가 닫은 줄을 그 병합 커밋으로 고쳐 적고 끝에 「개선 계획(IMP) 뒤」 표를 더했다. 그 밖의 앞 줄은 코드에서 다시 확인하지 않았다. 상태는 열림(근거 위치), 닫힘(닫은 main 커밋), 판단할 수 없음(이유) 가운데 하나다. 「닫힘(`fbc03dc`)」은 꾸러미 FU-DOC가, 「닫힘(`76d88d5`)」은 꾸러미 FU3-DOC가, 「닫힘(`811cd59`)」은 꾸러미 FU3-FIX-D(판정 J92)가 이 문서를 고쳐 닫은 것이다(셋 모두 문서만 고쳤다). 「닫힘(`e63f52e`)」은 꾸러미 FU3-FIX-E(코드와 문서)가 닫은 것이다. 세 번째 블랙박스 검토 뒤의 것은 그 고침 꾸러미의 병합 커밋(`9b07295` OP, `fddf8d7` UI, `5c68526` FN, `70e1c3e` TOOL, `6756685` REST, `41b9135` TAIL)으로, 외부 패키지의 소스를 담은 뒤의 것은 `6288a53`(VENDOR)으로 적었다. 「하지 않기로 함」은 주도 세션이 고르지 않은 것이다(조율 가지 `coord`의 `packages/FU/common.md`의 「주도 세션이 고르지 않은 것」, `packages/FU3/common.md`의 「하지 않는 것」, 그 판정): 열려 있지만 까닭이 있어 지금은 하지 않는다.

기준을 main `9531520`으로 옮길 때(꾸러미 UXR-DOC2)는 UXR과 GATE의 병합이 닫은 줄만 고치고 끝에 「UI/UX 리뷰(UXR) 뒤」 표를 더했다. 기준을 main `14f634d`로 옮길 때(꾸러미 UXR-DOC3)는 그 표만 고쳤다.

**AI 조작과 문서 정리 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 시작한 쪽(`started_by`)의 글을 짓는 세 곳을 하나로 | 닫힘(`af19d08`) | 글은 `crates/hbs_record/src/started_by.rs`의 `StartedBy::text_in`, `StartedByRecord::text_in`이 짓고 경고 여부는 `warns`다. `crates/hbs_view_results/src/words.rs`의 `started_by`, `crates/hbstudio/src/assembly_operate.rs`의 `started_by_words`, `crates/hbs_cli/src/export.rs`의 `started_by_note_in`이 그것을 부른다 |
| 새 파일 제안의 낡음을 분석이 읽은 파일로 좁힘 | 열림(하지 않기로 함) | 지금 동작이 안전 쪽이다: 분석이 읽는 입력이 바뀌면 늘 다시 분석한다. 낡음은 저장마다 오르는 세는 값이다(`crates/hbstudio/src/assembly_assist_review.rs`의 `NewFileInputs`의 `generation`, `crates/hbs_workspace/src/project.rs`의 `inputs`). 분석이 읽은 파일 목록을 내는 함수가 없다 |
| 견본 창(`examples/gallery`)의 토글 | 닫힘(`2dbda47`) | `crates/hbs_ui/examples/gallery/toggle.rs`(쪽 `토글`)가 `main.rs`의 `ENTRIES` 아홉째다. 실제 모양은 3.1절의 소유자 확인이다 |
| 시험 도움의 폴더 지우기 실패(`os error 5`) | 닫힘(`af19d08`) | `crates/hbstudio/tests/support/mod.rs`의 `finish`는 지우지 못한 폴더를 남기고 그 폴더와 원인을 stderr에 적는다(`remove_or_leave`, 재시도 없음) |
| 대화 닫기 검토 F1: 계약 59 5절의 글이 코드보다 좁음 | 닫힘(`2dbda47`) | [hbs_control_mcp.md](../interfaces/hbs_control_mcp.md) 5절 「대화의 끝」의 바로잡음 |
| 대화 닫기 검토 F2: 채널 스레드의 패닉이 `Ended(Closed)`로 보임 | 닫힘(`2dbda47`) | `crates/hbs_assist/src/operate/link.rs`의 `hold`가 `serve`를 `catch_unwind`로 부르고, 패닉은 `Ended(Io(패닉의 글))`이다. 화면은 `통로가 닫힘: <패닉의 글>`([ux.md](../spec/ux.md) 3절의 그 행) |
| 대화 닫기 검토 F3: `Closing`의 `Drop` 시험 없음 | 닫힘(`2dbda47`) | `crates/hbs_assist/src/operate/link/tests.rs`의 `a_task_the_executor_drops_closes_its_channel` |
| 대화 닫기 검토 F4: 감독기 없는 시험 | 닫힘(`2dbda47`) | 같은 파일의 `answers_taken_are_written_without_the_tasks_next_turn`이 `hbs_testkit::supervise` 안에서 돈다(dev 의존 `hbs_testkit`). 같은 꼴의 다른 시험은 아래 「후속 정리(FU)가 남긴 것」 |
| invoke 길의 소스 훑기(gate에 없음) | 닫힘(`e7fef78`) | `tools/policy/layers.json`의 `api` 규칙 `invoke-path`. [설계 16장](../design/16-stages-3-to-7.md)과 [hbs_cli.md](../interfaces/hbs_cli.md) 9절, [quality-rules.md](../architecture/quality-rules.md)의 HB-11 확인 칸에 「뒤에 바뀜」이 있다 |
| 계약 34c의 개발 중 허용 글 | 닫힘(`fbc03dc`) | [conformance.md](../interfaces/conformance.md)의 34c 절에 바로잡음: 코드(`crates/hbs_cli/src/packs/command_test.rs`의 `pinned_for_test`)는 `development_folder`가 그 팩 폴더인 개발 중 허용도 받는다 |
| 소스 빌드로 앱 실행 폴더(곁의 `hbs.exe`, `hbs-sim.exe`, 드라이버, `packs`)를 만드는 길 | 닫힘(`b4e9237`) | `ops\build-app.ps1`과 `ops\build-app.cmd`가 제품 실행 파일 여섯을 release로 짓고 worktree의 `target\app\`에 코드가 찾는 배치대로 꾸린다([실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절). 배치가 코드와 어긋나면 gate의 `layers` 단계(정책 `appFolder`, main `e7fef78`)와 `tools/test-gate.ps1`의 `build-app-*`가 실패한다. 실물 창(`target\app\hbstudio.exe`)은 소유자 확인이다 |
| `Install::templates`를 부르는 제품 코드가 없음 | 닫힘(`913e3df`) | 꾸러미 UXR-W3H의 `pack.manage` `template`이 그 자리의 팩만 프로젝트에 둔다(`crates/hbs_cli/src/packs/management.rs`). 앱 실행 폴더(`ops\build-app.*`)가 그 자리에 `templates\`를 꾸리고(설명서 「적합성과 템플릿」의 설치 폴더) gate 자체 시험이 그 줄을 읽는다 |

**전체 검토 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 적합성 실패 글의 두 언어 | 닫힘(`6ca81d7`) | `crates/hbs_link/src/conformance.rs`의 `human!`이 콘솔 언어(`--lang`)의 두 틀로 짓는다([conformance.md](../interfaces/conformance.md) 2절). 그 남은 것(코드 명령의 메모리 적합성 이유)도 닫혔다(`5c76336`, 아래 「후속 정리(FU)가 남긴 것」) |
| 닫힌 벤치 연결의 머리 끝 낱말 | 닫힘(`db033b9`) | `crates/hbs_view_monitor/src/lib.rs`의 `head`가 Station의 열린 연결이 그 연결이 아니면 `벤치 연결 <n> · 연결 안 됨`을 쓴다([ux.md](../spec/ux.md) 3절 「모니터의 머리」 행) |
| 값 없는 읽기의 원인 낱말 | 열림(꼴의 몫, 하지 않기로 함). 문장의 몫은 닫힘(`0e972f4`) | 쌍둥이가 주지 않은 값은 아직 `UnknownCause::NotUnderstood`다(`crates/hbs_link/src/reply.rs`, `crates/hbs_engine/src/port.rs`). [hbs_sim.md](../interfaces/hbs_sim.md)가 지금 동작과 "꼴은 보류"를 적는다. 하지 않는 까닭: 동결된 전송 계약의 꼴을 바꾸는 일이라 실제 쓰는 쪽의 필요가 생길 때 한다 |
| 판정 줄의 경계(기록 판 4) | 열림(하지 않기로 함) | `crates/hbs_record/src/event.rs`의 `VerdictEvent`에 경계 멤버가 없다. 지금의 판 4는 사람의 줄(`ask`, `operator`)에 쓰였다. 하지 않는 까닭: 기록 판을 바꾸는 계약 변경이라 실제 쓰는 쪽의 필요가 생길 때 한다 |
| 실제 속도에서 구독 기다림의 항목을 제때 보이기 | 열림(하지 않기로 함) | `sim.advance`의 몸(`crates/hbs_wire/src/device.rs`의 `SimAdvance`)은 `to_ns` 하나다. 항목은 기다림의 끝에 닿는다([hbs_cli.md](../interfaces/hbs_cli.md)). 소유자 확인 목록 B4. 하지 않는 까닭: 동결된 장치 프로토콜에 멤버를 더하는 계약 변경이다 |
| step 범위 수락 뒤 이어 쓰기 | 열림(하지 않기로 함) | `crates/hbstudio/src/assembly_assist.rs`의 `sent_base`가 바뀐 step 범위를 `낡음`으로 거절하고, `crates/hbstudio/tests/fx_ai/attach.rs`가 그것을 기대한다. 하지 않는 까닭: 지금 동작이 안전 쪽이다 |
| 기록 판 2의 `evidence_file` 열 | 열림(하지 않기로 함) | 트리에 `evidence_file`이 없다. 내보내기 머리(`crates/hbs_record/src/export.rs`)에 파일 열이 없다. 하지 않는 까닭: 내보내기 판을 바꾸는 계약 변경이다 |
| 값의 글이 두 뷰에 있음 | 닫힘(`db033b9`) | 값·출처·원천의 글은 `crates/hbs_station/src/monitor/words.rs`의 `reading_text_in` 하나이고 모니터의 행과 실행 패널의 들여다보기가 부른다 |
| 실행 패널의 벤치 값 검증 수준 | 닫힘(`9b3e1bb`) | 조립이 모니터와 같은 레지스트리를 실행 패널에 준다(`crates/hbstudio/src/assembly_stage5.rs`의 `registry_inputs`, `RunPanel::set_registry`). 수준은 팩의 선언이 아니라 엔진의 벤치 관찰이 그 역할에 배선된 장비의 그 능력에 준 `verification` 증거이고, 찾기는 `crates/hbs_station/src/monitor/verification.rs`의 `bench_readings` 하나다 |
| 설계 6장 186행의 벤치 몫 | 닫힘(`fbc03dc`) | [설계 6장](../design/06-script-format.md) 「사람의 줄」이 시뮬레이션과 벤치의 몫을 나눠 적고 [설계 7장](../design/07-engine.md)과 계약으로 링크한다 |

**범용성 검토 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어로 남음 | 닫힘(`a124294`) | `crates/hbs_view_packs/src/lib.rs`가 문제를 값(`trust_shown`)으로 쥐고 언어가 바뀌면 다시 짓는다. 시험은 `crates/hbs_view_packs/src/manager/tests.rs`. 보드의 그 줄은 낡았다. ACC-7.5 상태 칸의 "남은 경미"는 닫힘(`003e225`) |
| 감지 장치가 보지 않는 꼴(`.korean` 칸 단독, 다른 크레이트의 `Display`) | 닫힘(`9d7558b`, 남은 예외는 `e83a306`) | `crates/hbstudio/tests/surface/one_language.rs`의 `korean_member_alone`, `SHOWN_NAMES`. 예외 표의 `hbs_workspace/src/registry.rs` 줄의 이유는 `af19d08`이 그 값대로 고쳤고, 그 자리와 줄은 `80c44b1`이 없앴다(`SYSTEM_TEXT` 스물넷) |
| 화면에 아직 그려지지 않는 `InputLimitExceeded`·`WireError`의 한국어 `Display` | 닫힘(`63d7d9b`) | 두 `Display`는 영어다(`crates/hbs_files/src/limits.rs`, `crates/hbs_wire/src/common.rs`). 그 뒤의 남은 것도 닫혔다: `WireError`의 두 언어 글은 `WireError::message_in`(`80c44b1`, 판정 파일 9절의 보류를 닫음), 프로젝트 파일의 한도는 `ProjectFileProblem::Limit`(`80c44b1`), DUT 프로필 사슬과 절차 파일의 한도는 `InputError::Limit`(`2461e1b`). import의 한도는 아래 「후속 정리(FU)가 남긴 것」 |

**문서 정리 물결 1이 찾은 것**(판정 파일 「DOC-SET 물결 1」, 모두 "뒤")

| 항목 | 상태 | 근거 |
|---|---|---|
| gate에 Markdown 링크 검사가 없음(ACC-0.2의 글) | 닫힘(`e7fef78`) | `tools/gate.ps1`의 단계 `links`(`tools/lib/links.ps1`). 그 단계가 찾은 main의 깨진 링크 아홉은 `9b3e1bb`(셋)과 `fbc03dc`(여섯, 꾸러미 FU-DOC)가 고쳤다. ACC-0.2의 상태 칸은 주도 세션의 몫이다([기능 사양서](../spec/functional-spec.md#2-요구와-다른-점) 2절 D5의 맞춤) |
| 드라이버 능력별 낱말 둘을 짓는 곳이 없음 | 열림 | `StatusWord`의 `ReadVerifiedOnThisDevice`, `OperationAndSafetyVerifiedOnThisDevice`를 `crates/hbs_schema/src/language.rs` 밖에서 부르지 않는다. 계약에 그 생산자가 없다: [hbs_record.md](../interfaces/hbs_record.md#202-새-줄과-철자) 20.2절의 「이름 붙은 한계 · 실장비 검증 수준(판정 83.1)」이 그 수준을 기록하는 생산자가 생기는 단계(실장비, UC-7.4와 F7.8)에 철자·기록·화면 대응을 같은 커밋으로 더한다고 정한다([기능 사양서](../spec/functional-spec.md#2-요구와-다른-점) 2절 D2) |
| `testBins.map`에 빠진 실행 파일 셋 | 닫힘(`e7fef78`) | `hbs_station`에 `hbs_cli`, `hbs_simhost`, `hbs_view_run`에 `hbs_testkit`, `hbs_view_bench`에 `hbs_cli`, `hbs_driver_std`. 핵심 gate는 그 패키지의 bin과 예제를 짓는다(`--bins --examples`). 깨끗한 `target`에서 확인했다(꾸러미 FU-TOOL 보고) |
| 그 밖의 경미 | 닫힘 | 코드 주석의 어긋남 일곱(`2dbda47`, `af19d08`), `hbs_driver_t32::state_result`를 시험만 부름(`6ca81d7`에서 거둠), 정책의 `hbs_rpc` 시험 예외(`e7fef78`: `tests/hbs_rpc.rs` 하나, `integrationTests.exempt`가 빔), `conformance/debugger@1.vectors`의 손 다이제스트 없음(`6ca81d7`: `templates.digests` 판 4), 셸이 조립의 명령 id 둘을 앎(`af19d08`: `Command::bound_to`, `CommandKey`), `Link::launch` 주석의 "cooperative"(`6ca81d7`: `Termination::SafeOnEof`) |

**문서 정리 물결 2가 찾은 것**(판정 파일 「DOC-SET 물결 2」, 꾸러미 DOC-HAND와 DOC-ALIGN의 보고)

| 항목 | 상태 | 근거 |
|---|---|---|
| 같은 뜻의 "다음 시작"이 남은 곳([ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)의 결과): [설계 16장](../design/16-stages-3-to-7.md) 3.2절 표의 「엔진과 안전」 행과 UC-3.10, [hbs_rpc.md](../interfaces/hbs_rpc.md)의 「프로세스 신원과 기록된 프로세스 끝내기」 | 닫힘(`003e225`) | 16장은 이력의 글을 두고 「뒤에 바뀜」을 붙였다. `hbs_rpc.md`는 부르는 자리를 적었다: `crates/hbs_cli/src/bench/mod.rs`의 `before_lock`이 부르는 `crates/hbs_cli/src/machine.rs`의 `OrphanRecovery::at_start` |
| 그 밖의 "다음 시작"과 "시작할 때"(DOC-LAST 보고의 「남은 것」 1): 설계 16장의 「엔진의 job 확인」 행, `hbs_rpc.md` 계약 31의 머리와 세 자리, [interfaces.md](../architecture/interfaces.md)의 `end_recorded`, 코드 지도 [io.md](../architecture/code-map/io.md)의 표, [hbs_engine.md](../interfaces/hbs_engine.md)의 종료 경로 표, [hbs_machine_store.md](../interfaces/hbs_machine_store.md), [hbs_testkit.md](../interfaces/hbs_testkit.md)의 둘, [requirements.md](../spec/requirements.md)의 DUT-8과 기능 대응표 | 닫힘(`fbc03dc`) | 설계, 계약, 요구는 이력의 글을 두고 「뒤에 바뀜(main `5e0d66c`)」을, 그 병합에서 처음 쓴 둘(`hbs_engine.md`, `hbs_machine_store.md`)에는 「바로잡음」을 붙였다. 코드 지도는 그 자리를 고쳐 적었다. 모두 그 "시작"이 장비를 잠그기 전의 길(`before_lock`)이고, Job 확인은 벤치 세션이 장비를 역할에 묶을 때(`crates/hbs_cli/src/bench/execute.rs`의 `bind`)다. 결정 기록(`docs/adr/0021` 등)은 이력이라 그대로다 |
| [설계 7장](../design/07-engine.md) 「장비 소유와 통전 기록부」의 차례 | 닫힘(`003e225`) | `before_lock`은 남은 의도를 알리고, 통전 가능성이 남았으면 `hbs safe --bench <파일>`을 제안하고, 그다음에 고아 어댑터를 끝낸다 |
| [dependencies.md](../architecture/dependencies.md) 1장 `futures` 행의 `hbs_driver_std` | 닫힘(`003e225`) | `crates/hbs_driver_std/Cargo.toml`에 `futures`가 없다. S3-C0이 넣은 의존을 main `df6221c`가 뺐다 |
| [hbs_view_bench.md](../interfaces/hbs_view_bench.md)의 "조립에 따로 짓던 `bench_reason`은 없다" | 닫힘(`003e225`) | `crates/hbstudio/src/assembly_operate.rs`의 비공개 `bench_reason`(main `15fa57c`)은 `BenchAction::unavailable`의 답을 감쌀 뿐이다 |
| [hbstudio.md](../interfaces/hbstudio.md) 49.11.1의 "`COMMANDS_WAVE2`는 28개다" | 닫힘(`003e225`) | `crates/hbstudio/src/commands_part4.rs`의 `COMMANDS_WAVE2`는 29개다(main `0f3cc0b`) |
| 뷰 계약 2절의 골격에 빠진 공개 항목 | 닫힘(`003e225`) | `StepsFrame::rows`([hbs_view_steps.md](../interfaces/hbs_view_steps.md)), `ProblemRecord`의 `line_id`([hbs_view_problems.md](../interfaces/hbs_view_problems.md)), `SourceView::set_plan_position`과 `plan_position`([hbs_view_source.md](../interfaces/hbs_view_source.md)), `SettingsItem`의 비공개 필드 `english_label`, `english_note`([hbs_view_settings.md](../interfaces/hbs_view_settings.md)) |
| [ux.md](../spec/ux.md) 11절의 Tab 차례에 모르는 키의 목록이 없음 | 닫힘(`003e225`) | `crates/hbs_view_settings/src/view.rs`의 `TAB_UNKNOWN`이 차례의 끝이다(`TAB_RELOAD` + 1. 화면 다듬기 뒤 항목 열하나와 `TAB_PER_ITEM` 5로 지금 67이다) |
| 지도의 낡은 메모: [기능 사양서](../spec/functional-spec.md) 2절의 D1·D4와 FS-DUT-9, [pure.md](../architecture/code-map/pure.md)의 `hbs_record` 주의, [app.md](../architecture/code-map/app.md)의 `hbs_ui` 책임 줄 | 닫힘(`003e225`) | 요구 ENG-1·UI-9, 계약 `hbs_record.md`의 머리, 설계 11장의 `hbs_ui` 줄, 설계 7장이 main `7e4c32e`에서 코드와 같아졌다 |
| `tools/cargo.ps1`, `tools/cargo.cmd`의 머리 주석과 뿌리 README의 시험·clippy 예에 `--all-features`가 없음 | 닫힘(`003e225`) | 기능 없이는 `crates/hbs_text/tests/hbs_text.rs`의 `compile_error!`로 멈춘다 |
| ACC-7.5 상태 칸의 "남은 경미" | 닫힘(`003e225`) | 그 몫은 main `a124294`가 닫았다(위 「범용성 검토 뒤」의 첫 줄) |
| `StepsFrame::layer`를 직접 보는 시험 | 닫힘(`2dbda47`) | `crates/hbs_view_steps/tests/steps/layer.rs`의 시험 둘 |
| 코드 주석의 어긋남 다섯(DOC-ALIGN 보고의 「남은 것」 9) | 닫힘(`af19d08`, `6ca81d7`) | `KEYMAP`, `context.rs`, `author_source`, `set_live_breakpoints`, `Registries::state`의 주석은 `af19d08`, `Link::launch`는 `6ca81d7` |
| DR-2와 설계 11장 규칙 2의 "gpui는 모델과 UI 크레이트에만" | 닫힘(`fbc03dc`) | [overview.md](../architecture/overview.md)의 DR-2와 [설계 11장](../design/11-modules.md)의 규칙 2에 [AGENTS.md](../../AGENTS.md) 5절 규칙 2와 같은 괄호(조립 `hbstudio`도 쓴다. `layers.json`의 `layer: exe`, `gpui: all`)를 더했다 |
| `one_language.rs` 예외 표의 이유 글, 작업공간의 문제 글에 든 영어 `Display` | 닫힘(`af19d08`, `80c44b1`) | 위 「범용성 검토 뒤」 둘째·셋째 줄 |
| 기능 사양서 3.1 표의 입구 `crates/hbs_cli/src/stage_three.rs`(DOC-LAST 보고의 「남은 것」 2) | 닫힘(`fbc03dc`) | `engine`, `pack enable`, `probe`, `safe`에 더해 같은 입구를 지나는 `run`, `pack test`, `pack list`의 행에도 적었다 |
| 코드 지도 색인 「기능에서 코드로」의 FS-UI-10 행에 `crates/hbstudio/src/app_window.rs` 없음(STD-TEXT 요청 1) | 닫힘(`fbc03dc`) | [코드 지도의 색인](../architecture/code-map/README.md) 3절의 그 행 |

**후속 정리(FU)가 남긴 것**(판정 파일 「FU: 경미한 후속 후보의 정리」에서 "뒤"로 둔 것)

| 항목 | 상태 | 근거 |
|---|---|---|
| `hbs_assist`의 다른 막히는 읽기 시험(FU-GA 남은 것 3) | 닫힘(`0a89496`) | `crates/hbs_assist/tests/operate.rs`의 네 시험(`a_look_operation_goes_from_the_pipe_to_its_card_and_back`, `a_refused_first_message_ends_the_models_channel`, `a_second_request_while_one_waits_is_busy_on_the_pipe`, `a_long_answer_the_server_does_not_read_ends_with_the_close`)이 `hbs_testkit::supervise` 아래에서 사건(답의 줄, EOF, `AssistEvent`)을 기다린다(꾸러미 FU3-UI). 뒤에 드러난 끝없는 기다림은 꾸러미 LOAD-11(`966aaf5`)이 닫았다: 시험 스레드는 막히는 읽기를 하지 않는다. 남은 gpui의 멈춤 한도는 아래 「남은 후속의 정리(FU3)가 남긴 것」 |
| `fault_text_in` 주석의 이유 하나(FU-GA 남은 것 4) | 닫힘(`0a89496`) | `crates/hbs_view_settings/src/text.rs`의 `fault_text_in` 문서 주석이 갈래 여섯의 글을 모두 적는다(`SettingFault::UnknownLanguage`, `UnknownDepth` 포함) |
| 코드 명령의 메모리 적합성 이유(FU-ENG 남은 것 2) | 닫힘(`5c76336`) | `hbs pack test`(`crates/hbs_cli/src/packs/command_test.rs`)는 연결 고장의 콘솔 언어 글 `hbs_link::command::Fault`의 `words`를 쓴다. 실행 호스트(`crates/hbs_cli/src/packs/command/host.rs`)는 같은 고장의 `Fault::detail`을 엔진과 기록에 준다(기록의 바이트는 앞과 같다). 시험 `crates/hbs_cli/src/packs/command/values.rs`의 `a_shared_fault_keeps_the_records_bytes_and_has_words_in_each_language`(꾸러미 FU3-ENG, [hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 FU3-ENG」 E3) |
| 적합성 실패 글 안의 다른 크레이트의 글(FU-ENG 남은 것 3) | 닫힘(`5c76336`) | `hbs_rpc`의 사건과 오류는 `crates/hbs_rpc/src/said.rs`의 `said`(`Error::said`, `EndReason::said` 들)가, 전송 복호 오류는 `WireError::message_in`이, 값과 양의 고장은 `crates/hbs_link/src/words.rs`가 글로 짓는다(`crates/hbs_link/src/conformance/connection.rs` 들). `Debug` 꼴이 없다(꾸러미 FU3-ENG E4·F4) |
| 기록 머리의 모르는 검증 수준 철자(FU-RUN 요청 2) | 열림(계약 변경 후보) | `crates/hbs_wire/src/line_read/stage_three.rs`의 `verification`이 `level`을 `VerificationLevel::parse`로 읽어, 모르는 철자에서 `WireError::WrongType { field: "level" }`이다. 그래서 그 기록은 머리 줄이 읽히지 않고 [hbs_record.md](../interfaces/hbs_record.md#202-새-줄과-철자) 20.2절의 「이 버전이 모르는 값 {철자}」가 보일 자리가 없다. 이 판의 생산자는 두 철자만 쓴다. 그 절대로 실장비 검증 수준의 생산자가 생기는 커밋에서 읽기도 함께 넓힌다 |
| `hbs_engine_client`의 `ProtocolFault::detail_in`(FU-LANG 남은 것 4) | 닫힘(`5c76336`) | `crates/hbs_engine_client/src/types.rs`의 `ProtocolFault::detail_in`은 몸의 고장(`Body`)을 `WireError::message_in(lang)`의 글 뒤에 받은 줄로 쓴다. 갈래마다의 자기 글은 지웠다(꾸러미 FU3-ENG E5). `EngineEnd::detail_in`의 통로 끝은 `EndReason::said`다 |
| `hbs_driver_std`의 매니페스트 읽기 글(FU-LIM 요청 1) | 닫힘(`5c76336`) | `crates/hbs_driver_std/src/load.rs`의 `unread`가 `InputError::message_in`의 글을 쓴다: `manifest read: <경로> · <크기와 한도의 글>`, 그 밖의 읽기 실패는 `manifest read: <경로> · OS message: <원문>`. 시험 `a_manifest_the_driver_cannot_read_is_said_in_words`(꾸러미 FU3-ENG E6) |
| `read_profile_chain_in` 거두기(FU-LIM 요청 2) | 닫힘(`0a89496`) | `hbs_files`에서 없앴고 `hbs_files`·`hbs_workspace`의 다시 내보내기에서 뺐다. 부르던 조립의 시험 `crates/hbstudio/tests/aic_f/pickers.rs`는 `read_profile_chain`을 부른다(꾸러미 FU3-UI. [hbs_files.md](../interfaces/hbs_files.md)의 「꾸러미 FU-LIM」에 「뒤에 바뀜」) |
| import의 입력 한도 글(FU-LIM 요청 3) | 열림(계약 변경 후보) | 작업공간은 import를 언어를 받지 않는 `read_import`로 읽고, 그 답(`hbs_files`의 `ImportRead::Unreadable`의 `detail`, `hbs_plan`의 `ImportSource::Unreadable`)이 글을 싣는다. 그래서 한국어 창의 `import-unreadable` 진단과 실행 입력의 거부에 영어 한도 글이 든다(`운영체제 원문`이라 부르지는 않는다). 값으로 지니려면 `ImportRead`와 `ImportSource`의 계약 변경이다 |

**화면 다듬기와 두 번째 블랙박스 검토 뒤**(보드의 「경미한 후속 후보」 ①~⑪, 조율 가지 `coord`의 `packages/UIX/owner-check.md`, 판정 파일 「UIX, UIX-B」와 「BB2」. 모두 FU3이 다뤘다)

| 항목 | 상태 | 근거 |
|---|---|---|
| CSV 변환의 거부 사유: 대응이 없는 줄이 `풀리지 않음`(`Unresolved`)이었음(보드 ①, 판정 J47) | 닫힘(`fd9a222`) | `crates/hbs_plan/src/scenario_csv/mod.rs`의 `Reason::Unmapped`(`대응 없음` / `No mapping`)가 CSV 명령, 인자 키, `expected` 키가 없는 줄을 덮고, 세부는 `역할.동작`, `역할.동작 · 인자`, `역할.동작 · expected`다. `Unresolved`는 진단의 뜻(어느 팩도 선언하지 않은 CSV 명령 이름)만 남는다. 낱말은 [ux.md](../spec/ux.md) 3절 「변환할 수 없음」 행의 근거 칸. 시험 `crates/hbs_plan/tests/scenario_csv/mod.rs`의 `a_line_without_a_csv_form_has_no_mapping_with_its_role_and_member`(꾸러미 FU3-PLAN) |
| `hbs_runs`의 `fx_ask3` (b): 심장박동이 사람의 답을 앞지름(보드 ②) | 닫힘(`0a89496`) | 차례는 UIX의 수정 회차가 더한 일지 줄 기다림이 지킨다(심장박동은 상대가 답의 줄을 받은 뒤에만 나간다). `crates/hbs_runs/tests/runs/fx_ask3.rs`의 `a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`은 그 기다림의 한도를 사례 한도 밖(`PAST_THE_CASE`)에 두어, 줄이 끝내 오지 않으면 감독기가 끊는다(꾸러미 FU3-UI) |
| 화면의 남은 것 R1~R3: CSV 도구 줄의 경로와 팩 이름이 자리가 있는데 줄어듦, +4의 확인됨 팩 아이콘 눌림, Timeline `supply`의 글자 아래 잘림(보드 ③) | 닫힘(`fd9a222`, `06c6379`) | R1·R2: 원문 뷰의 도구 줄(`crates/hbs_view_source/src/view.rs`). 시험 `crates/hbs_view_source/tests/part2/strip.rs`의 `the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room`, `a_zoomed_toolbar_keeps_the_size_of_the_verified_pack_icon`(꾸러미 FU3-PLAN). R3: 키트 라벨의 줄 상자 `crates/hbs_ui/src/metrics.rs`의 `LABEL_LINE_HEIGHT`(1.4 em)와 쌓은 두 줄의 `STACKED_LABEL_LINE_HEIGHT`(1.25 em, `TruncatedLabel::stacked`). 시험 `crates/hbs_ui/src/label_text.rs`의 `a_truncated_label_keeps_the_ink_of_its_glyphs_inside_its_box`. FU3-PLAN의 우회(`DEVICE_LINE`)는 거뒀다(꾸러미 FU3-KIT) |
| R4: render 안의 글 자르기 둘(다이어그램 한국어 Selected, 레일 블록 머리)과 계획 글의 덩이(보드 ④, 판정 J67) | 닫힘(`b93b2d4`, `fd9a222`, `06c6379`) | 블록 머리와 Selected의 덩이는 BB2-FIX-UI(UI-F12)가 스냅샷으로 옮겼다. 계획 구간의 글은 순수 모듈 `crates/hbs_plan/src/words.rs`(`Words`, `length`, `interval`, `window`, `anchored`, `POSITION`, `RELATIVE`, `command_to_response`, `hatched`) 한 곳이 덩이로 짓고, 단계 보기, 다이어그램, 실행 뷰(`hbs_workspace`의 다시 내보내기 `plan_words`), 조립이 그것을 쓴다. `hbs_workspace`의 `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_POSITION`, `PLAN_CLOCK`은 지웠다(꾸러미 FU3-PLAN, FU3-KIT) |
| 변환기의 셀·대응·거부 이유를 원문 뷰가 따로 지음(`packages/UIX/review-2.md` F10) | 닫힘(`fd9a222`, `06c6379`) | `crates/hbs_plan/src/scenario_csv/mod.rs`의 `Format::csv_table`이 `CsvTable`(행마다 `CsvRow`: 줄, 기록, 셀 여섯, 원문 줄)과 거부를 주고, `crates/hbs_view_source/src/csv_grid.rs`의 `Grid::converted`가 그것을 그대로 그린다. 두 타입은 `hbs_workspace::scenario_file`이 다시 내보낸다 |
| 화면의 경미한 차이(`packages/UIX/owner-check.md` 3절) | 닫힘(`0a89496`, `fd9a222`, `06c6379`). 이의 넷은 하지 않기로 함 | 트리 펼침표와 행 아이콘(`UiMetrics::row_icon_size`), 구역 머리의 (i), 벤치·Command 패널의 여백, DUT 폼의 키 칸(`Comparison::widest_key`), 검토의 조각 머리와 비교 줄 바탕, 팩 관리자의 줄과 머리, 모니터의 수동 줄, 여러 프로필의 키 칸, 결과 이력의 빈 펼침 칸(`TreeSource::reserve_chevron_space`), 권한 카드, 확대 장면 168장(꾸러미 FU3-UI). 단계 레일과 카드, 다이어그램 머리와 창 색, CSV 거부 안내의 자리(FU3-PLAN). Rows 행 높이 1.9 rem(`TreeSource::row_height`, `TreeRowHeight::Slot`, FU3-KIT). 하지 않기로 함(판정 J77과 FU3-UI의 이의를 받아들임): 환영 화면의 왼쪽과 오른쪽 빈 상태 글의 꼴(견본에 그 화면이 없음, ux 3절의 상태 라벨), +4 결과 행에서 DUT 이름이 먼저 줄어듦(ux 9절), CSV 세부 열 18 rem(계약 J34), 대기의 Timeline 레인(계약 56: 레인은 창) |
| 앱 실행 폴더의 제3자 고지문(판정 J8) | 닫힘(`e9141a2`) | `ops\build-app.ps1`·`ops\build-app.cmd`가 정책 `tools/policy/layers.json`의 `appFolder.notices`가 적은 열 개를 `target\app\notices\`에 트리의 경로 그대로 둔다. gate의 `layers`(`Get-AppNotices`)와 자체 시험 `build-app-*`가 본다([실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절, 꾸러미 FU3-TOOL) |
| 링크되는 외부 패키지의 라이선스 본문(FU3-TOOL 요청 1) | 닫힘(`7edf2ef`) | 트리의 `third-party/`(`README.md`와 `texts/`, 패키지 263개, 본문 161개)를 `tools/third-party.ps1`이 쓰고 두 스크립트가 `target\app\notices\third-party\`로 옮긴다. gate의 `layers`(`Get-ThirdParty`, `Test-ThirdParty`)가 `cargo tree --offline`의 목록과 견준다. 라이선스 파일이 없는 14개는 정책 `borrowed`대로 serde의 본문을 싣는다(판정 J79, 꾸러미 FU3-LIC) |
| `crates/hbs_ui/NOTICE.md`의 낡은 두 줄(FU3-TOOL 요청 2) | 닫힘(`06c6379`) | 아이콘 수 「All 48 SVG files」와 실은 글꼴 셋의 문장. 시험 `crates/hbs_ui/tests/surface/kit.rs`의 `the_kit_notice_counts_the_icons_and_names_the_bundled_faces`(꾸러미 FU3-KIT). 뒤에 바뀜(`fddf8d7`, 검토 BB3-UI의 F12): 그 시험은 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`이 되어 아이콘마다 그리는 바이트가 그 이름의 묶인 파일인지, 묶인 폴더에 남는 파일이 없는지도 본다 |
| 설명서의 문제 패널 행 글(신선도 낱말)이 화면과 다름, 낡은 결과가 화면에서 구분되는지(보드 ⑤, 꾸러미 MAN-SHOT의 남은 것 5) | 닫힘(`0a89496`, `76d88d5`, `3495a78`) | 화면이 맞다(ux 3절: 현재 층은 신선도 낱말과 아이콘을 생략). 낡은 층과 발견은 ` · 낡음`이고 발견 없는 낡은 층은 `Refresh` 아이콘이다(`crates/hbs_view_problems/src/rows.rs`, 시험 `crates/hbs_view_problems/tests/problems/fu3.rs`의 `rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness`, 꾸러미 FU3-UI). 설명서 「문제」의 행 글 표는 FU3-DOC이 화면에 맞췄다. 프로젝트 범위의 층 요약 행도 현재 보고에 `현재`를 싣지 않는다(`rows.rs`의 `layer_row_text`, 시험 `crates/hbs_view_problems/tests/problems/fx_prj.rs`의 `the_project_section_shows_the_report_apart_from_the_open_documents`, 판정 J81의 1, 꾸러미 FU3-FIX-B. 설명서와 기능 사양서는 꾸러미 FU3-FIX-D, `811cd59`) |
| 팩 관리자의 꺼진 단추 둘에 이유 줄이 하나(보드 ⑤, MAN-SHOT의 남은 것 6) | 하지 않기로 함(FU3-UI의 이의를 받아들임). 설명서는 닫힘(`76d88d5`) | 꺼진 단추마다 자기 이유를 툴팁에 지니고 곁의 줄에도 보이며, 같은 이유는 한 번 보인다(ux 3절, [hbs_view_packs.md](../interfaces/hbs_view_packs.md)). 시험 `crates/hbs_view_packs/src/manager/tests.rs`의 `each_off_permission_button_says_its_own_reason` |
| `hbs_cli`의 무응답 시뮬레이터 시험이 부하에서 실패(보드 ⑥) | 닫힘(`9965fd4`) | `peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit`은 첫 stderr 바이트를 받은 뒤에 기한을 시작한다(꾸러미 BB2-FIX-FN의 FN-F6, `crates/hbs_cli/src/peer.rs`) |
| 부하에 민감한 프로세스 시험 `recovery`와 `crash`(보드 ⑦) | 닫힘(`5c76336`) | recovery 셋은 복사한 데모 팩의 응답 기한을 늘린 `Case::patient_driver`로, crash와 그 밖의 대본 줄 기다림은 0.5 s마다 제때 보내는 심장박동(lease)으로 돈다. 남은 같은 꼴은 아래 「남은 후속의 정리(FU3)가 남긴 것」([hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 FU3-ENG」, 꾸러미 FU3-ENG) |
| [hbstudio.md](../interfaces/hbstudio.md)의 실행 파일 판정 `Path::is_file`(보드 ⑧) | 닫힘(`0a89496`) | 실행할 파일은 경로 검사가 연 핸들의 `HeldPath::is_file`(`Checked::require_run_file`)로 본다고 고쳐 적고 바로잡음을 달았다(꾸러미 FU3-UI) |
| 동작 아래 창의 표기(계획 창의 길이와 응답, 보드 ⑨) | 닫힘(`fd9a222`) | 판정 J74. [ux.md](../spec/ux.md) 3절 「계획 구간의 기준」 행: `계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`, 지연이 있으면 `응답 뒤 200 ms부터 1 s까지`. 글은 `hbs_plan::words`의 `window`가 짓는다(꾸러미 FU3-PLAN) |
| 엔진의 제어 EOF·심장박동 만료의 끝 코드 0(보드 ⑩) | 닫힘(`5c76336`, `c9fed13`) | 판정 J73·J75·J76. `crates/hbs_cli/src/engine_control.rs`의 `Ending`과 `holds`, `crates/hbs_cli/src/stage_three.rs`의 `EngineCode::Unconfirmed`(4). 판단의 표 `ending_tests`([hbs_cli.md](../interfaces/hbs_cli.md) 22.4·22.5절, [실행 구조](../architecture/runtime.md#13-수명과-끝) 1.3절). 내부 실패가 쥔 실행을 끊은 끝도 4다: 루프의 차례마다 `Ending::turn`이 실행을 쥐었는지 알린다. 시험 `crates/hbs_cli/src/engine_control/serve_tests.rs`의 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`(리뷰 A-F6, 판정 J90, 꾸러미 FU3-FIX-C) |
| 장면 `uc03-project`의 스크롤 시점(보드 ⑪) | 닫힘(`0a89496`) | `crates/hbstudio/examples/uix/main.rs`가 디버그 멈춤을 기다린 뒤 창을 한 번 그려, 멈춤의 스크롤이 늘 먼저 든다. 두 번 찍은 그림의 SHA-256이 같았다(꾸러미 FU3-UI 보고) |
| `hbs_workspace`와 `hbs_plan`의 계획 낱말 중복, `CsvTable`·`CsvRow`의 이름, 키트 `TruncatedLabel`의 글자 아래 잘림, 키트 Tree의 행 높이(FU3-PLAN 요청 1~4) | 닫힘(`06c6379`) | 위의 R3·R4·F10 줄과 Rows 행 높이(꾸러미 FU3-KIT, 판정 J77) |
| 대화의 전송 글(`hbs_assist`의 `display.rs`, FU3-ENG 요청 2) | 닫힘(`06c6379`) | 끝 사유, 고장, 버린 수를 `hbs_rpc`의 `said`로 짓는다(`표준 입력이 닫힘`, `통신 원문 · <Error::said>`, `버린 메시지 / 형식 위반: m / f`). 시험 `crates/hbs_assist/src/display.rs`의 `the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance`(판정 J78, 꾸러미 FU3-KIT) |

**남은 후속의 정리(FU3)가 남긴 것**(판정 파일 「FU3」에서 보류하거나 뒤로 둔 것, 보고의 「남은 것」)

| 항목 | 상태 | 근거 |
|---|---|---|
| 데모 팩의 응답 기한 200 ms에 기대는 나머지 `bench_run` 시험 | 닫힘(`ef97896`, `67295ab`). 앞의 상태는 열림(보류, 판정 J75의 3) | 꾸러미 LOAD-2(판정 J119, J128)와 LOAD-6(판정 J182)이 그 사용자를 응답 기한을 늘린 복사본(`Case::patient_driver`)으로 옮겼다([hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 LOAD-2」, 「꾸러미 LOAD-6」). 앞의 근거: 실패한 적이 없다. 고치면 팩 다이제스트가 바뀌어, 손으로 쓴 레지스트리 다이제스트가 있는 시험(`crates/hbs_cli/tests/bench_run/interactive.rs`의 `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`)의 손 값을 다시 지어야 한다([hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 FU3-ENG」의 「같은 꼴로 남은 것」) |
| 제품 드라이버로 적합성을 돌리는 시험이 부하에서 기한으로 실패할 수 있음 | 닫힘(`baf777a`). 남은 한계는 다른 프로세스의 부하(판정 J83) | 기한은 제품의 상수로 그대로다(판정 J78의 1): `crates/hbs_link/src/conformance/connection.rs`의 `LIMIT`(5 s, `device.open`과 안전 호출), `crates/hbs_link/src/conformance/runner/calls.rs`의 호출 4 s, 코드 명령의 `crates/hbs_cli/src/packs/command_test.rs`의 `LIMIT`(5 s). 그 시험들은 같은 시험 실행 파일 안에서 혼자 돈다(`hbs_testkit::supervise_alone`, `crates/hbs_testkit/src/turns.rs`, [hbs_testkit.md](../interfaces/hbs_testkit.md) 18절): `hbs_cli`의 여덟(`crates/hbs_cli/tests/pack_commands/mod.rs`의 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`(뒤에 바뀜: 꾸러미 LOAD-7이 팩마다 한 사례로 나눠 `crates/hbs_cli/tests/pack_commands/shipped.rs`의 `pack_commands::shipped::<팩>_…` 아홉이 되었고 각자 혼자 돈다, main `906ec4c`, 판정 J186), `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`, `crates/hbs_cli/tests/fx_conf/mod.rs`의 셋, `crates/hbs_cli/tests/pack_commands/external.rs`의 셋, 도우미 `support::supervised_alone`)과 `hbs_link`의 `tests/conformance_process` 일곱. 다른 시험 프로세스와 이 PC의 다른 일(다른 worktree의 gate, 빌드)의 부하는 막지 않는다. `hbs_cli` 통합 시험은 한 번에 약 60 s 길어졌다. 전체 gate가 이 꼴로 떨어지면 원인 시험의 이름과 기한 줄(`absolute exchange deadline` 같은 것)을 보고 다시 돌린다([hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 FU3-CONF」, 판정 J82·J83, 꾸러미 FU3-CONF). 꾸러미 BB3-FIX-FN의 수정 회차 첫 gate에서 `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`가 적합성 요청의 기한 초과로 한 번 떨어졌다(다른 worktree들이 함께 빌드하던 때. 코드를 바꾸지 않고 다시 돌린 gate는 PASS) |
| gpui 시험 스케줄러의 멈춤 한도 15 s | 열림(gpui의 것) | 모델의 상태를 기다리는 `condition`과 실행 사건의 `events.next()`는 gpui 시험 스케줄러를 멈추고, 그 스케줄러는 멈춘 채 15 s를 넘으면 스스로 끝낸다(gpui `scheduler`의 `TestScheduler::park`, 고정한 Zed 커밋의 코드). 시험의 시계가 아니다. 조립의 시험이 바쁠 때 그 한도로 한 번씩 떨어진 적이 있다(꾸러미 BB2-FIX-FN의 수정 회차 보고: `aic_p::look::an_invalid_setting_11_is_in_the_status_bar_and_is_off`, `aic_p::cards::the_persons_answers_and_revoke_reach_the_model`). `crates/hbs_assist/tests/operate.rs`의 읽기는 저마다 제 스레드에서 돌고 시험은 그것을 기다린다(꾸러미 LOAD-11) |
| Timeline 역할 이름의 크기(견본 `--lbl`) | 닫힘(`3495a78`) | 키트의 `TruncatedLabel::code_label`(`LabelRole::CodeLabel`: 코드 글꼴, 본문 크기 = 견본 `--lbl`)을 `crates/hbs_view_steps/src/view.rs`의 Timeline 역할 목록이 쓴다. 시험 `crates/hbs_view_steps/tests/steps/fx_lane.rs`의 `the_device_word_under_the_last_role_keeps_its_descenders`(판정 J80의 2, 꾸러미 FU3-FIX-B) |
| 키트 `Table` 셀의 1 em 줄 높이 | 하지 않기로 함(판정 J80의 1) | 셀은 자기 가림을 쓰고, 기존 시험 `crates/hbs_ui/src/table.rs`의 `truncated_code_cells_show_every_ink_row_of_underscores_descenders_and_accents`가 먹을 본다. 결함이 관찰되지 않았다 |
| 기록·장비 오류의 바이트에 남은 `Debug` 꼴 | 열림(판정 없음) | 적합성 밖이라 꾸러미 FU3-ENG가 그대로 둔 것: `crates/hbs_link/src/host.rs`, `restart.rs`, `session.rs`와 `crates/hbs_driver_std/src/config.rs`, `driver.rs`, `format.rs`, `register.rs`, `worker.rs`의 `{:?}`, `crates/hbs_driver_std/src/load.rs`의 `type declarations: {:?}`. 기록과 장비 오류의 바이트라 바꾸면 그 바이트가 바뀐다(꾸러미 FU3-ENG 첫 회차 보고의 「남은 Debug 꼴」) |
| 설명서 사진과 FU3 뒤의 화면 | 열림 | `docs/manual/images/`의 사진 아홉은 main `6217106`의 화면이다(설명서 「사진에 대해」). 그 뒤 트리의 펼침표와 행 아이콘, 벤치와 Command 패널의 여백, 검토의 비교 줄 바탕, 키트 라벨의 줄 상자(1.4 em), Rows 행 높이가 바뀌었다(꾸러미 FU3-UI, FU3-KIT). 독립 리뷰 뒤에는 좁은 도구 줄에서 진단 수가 경로 아래 줄로 내려가는 것, Timeline 역할 이름의 크기, 프로젝트 범위 층 요약의 글이 바뀌었다(꾸러미 FU3-FIX-B). 세 번째 블랙박스 검토 뒤에는 넘치는 영역의 스크롤 막대, 메뉴 「보기 → 원문」의 이름, 결과 보기의 시작한 쪽 한 줄이 바뀌었다(`fddf8d7`, `6756685`). UXR의 물결 1~3이 화면을 더 크게 바꿨다(높이와 간격의 단계, 실행·디버그 머리, 상태 표시줄의 문서 묶음, 결과의 이력 행, Inspect의 표). 다시 찍을 때 장면 도구의 지금 그림을 따른다 |

**독립 리뷰(FU3-REVIEW)와 그 고침 뒤**(판정 파일 「FU3-REVIEW: 독립 리뷰의 판정」 J84~J94, 조율 가지 `coord`의 `packages/FU3-REVIEW/judgment.md`의 나눔과 `review-A.md`~`review-D.md`, 고침 꾸러미의 보고)

| 항목 | 상태 | 근거 |
|---|---|---|
| 렌즈 A: AI 조작의 글에 열린 프로젝트 밖의 절대 경로와 핸들의 최종 이름(A-F1, 차단), 링크가 아닌 재분석 지점의 거부와 까닭(A-F2), 벤치 실행의 요청 파일(A-F3), 층 이유의 경로(A-F4), 계약의 공개 표면(A-F5, D-F1), 계약 판정 J84·J85. 2회차의 N1~N3(판정 J89) | 닫힘(`899fadf`) | 「글의 자리」: 열린 프로젝트(앱이 연 폴더) 아래는 상대 경로(`hbs_files::relative_in`), 밖은 역할 이름(`crates/hbstudio/src/assembly_operate_paths.rs`의 `role` 일곱, `crates/hbs_view_run/src/lib.rs`의 `engine_place`의 `엔진 프로그램`·`엔진 폴더`), 인자로 고른 파일은 받은 인자. 경로 거부의 까닭은 `hbs_files::HeldPathError`의 `cause_in`과 `held_refused`. AI가 시작한 실행은 가져온 파일과 절차 파일도 저장하지 않는다(`crates/hbs_view_run/src/launch.rs`, N1). 정거장 글은 경로를 받아 짓는다(`hbs_station`의 `message_with_paths`, `reason_with_paths`, N2). 띄우기 검증의 작업 폴더는 `hbs_rpc`의 `Error::said_with_paths`(N3). 시험 `crates/hbstudio/tests/aic_f/places.rs`. 계약 59 3절·4.4절·7절([hbs_control_mcp.md](../interfaces/hbs_control_mcp.md)). 렌즈 A의 재검토에서 A-F1~F5와 N1~N3은 해결이다(판정 J91, 꾸러미 FU3-FIX-A) |
| 렌즈 A: 내부 실패가 끊은 실행의 끝 코드(A-F6), 콜백 인자 거부의 빈 글(A-F7) | 닫힘(`c9fed13`) | 위 「화면 다듬기와 두 번째 블랙박스 검토 뒤」의 끝 코드 줄. `crates/hbs_cli/src/packs/command_test.rs`의 `arguments_refused`, 시험 `a_refusal_of_callback_arguments_shows_its_text_only_when_it_has_one`(판정 J90, 꾸러미 FU3-FIX-C) |
| 엔진이 지은 글의 자리(렌즈 A 재검토의 R-F1, R-F2, 판정 J91) | 닫힘(`e63f52e`) | 엔진 `hbs.exe`가 지은 거부·진단·두 언어 글도 앱이 지은 글이라 AI 조작의 글에서 「글의 자리」를 따른다. 전송은 그 글을 글로만 실으므로 앱이 글 속의 절대 경로를 찾아 자리로 말한다(`crates/hbs_engine_client/src/places.rs`의 `Places`, `engine_words_with_paths`, `EngineEnd::detail_with`·`ClientError::detail_with`). 실행의 끝(`hbs_runs`의 `RunOutcome::message_with_paths`, `RunView::state_words_with_paths`), 벤치 고장(`hbs_station`의 `BenchFault::description_with`), 엔진을 쓸 수 없는 까닭(`SpawnFailed`), 실행 패널의 시작 실패(`crates/hbs_view_run/src/launch.rs`의 `fail_engine`), 사전 점검의 문제 행이 그 길이다. 자리는 `crates/hbstudio/src/assembly_operate_paths.rs`의 `HostPlaces::place`(안은 상대 경로, 기록 폴더 `실행 기록`, 새 역할 `PC 저장소`, 엔진, 그 밖은 길의 역할)다. 사람의 화면은 엔진의 글 그대로다(`Places::Written`). 시험 `crates/hbstudio/tests/aic_f/places.rs`의 `an_engines_load_refusal_names_its_host_locations_by_their_places`(깨진 신뢰 기록에도 시작이 엔진에 감), `an_engines_digest_refusal_names_the_file_by_its_project_path`, `crates/hbstudio/tests/aic_f/bench.rs`의 `a_refused_close_names_the_engines_host_locations_by_their_places`, `crates/hbs_engine_client/tests/protocol/places.rs`. 계약 59 7절의 「엔진이 쓴 글」과 13절의 7([hbs_control_mcp.md](../interfaces/hbs_control_mcp.md)), `hbs_runs.md`, `hbstudio.md`, `hbs_engine_client.md`, `hbs_station.md`, `hbs_view_run.md`, 설명서 [에이전트에게 가는 글](../manual/README.md#에이전트에게-가는-글), 기능 사양서, ux 3절의 역할 이름. 렌즈 A의 재검토(3회, 조율 가지 `coord`의 `packages/FU3-REVIEW/review-A-3.md`)가 R-F1, R-F2를 해결로 봤다. 남은 경미 둘은 아래 두 줄이다(판정 J94) |
| 엔진의 글 속 장비 주소(꾸러미 FU3-FIX-E 보고의 요청 1) | 하지 않기로 함(판정 J93) | 장비 연결의 실패 글(`hbs_cli`의 `CliError::Link`의 `detail`)이 엔진의 거부·오류 답에 실려 AI 조작의 글에 갈 수 있다. 그 주소는 프로젝트 벤치 파일의 내용이라 원문 그대로다(판정 J68: 프로젝트에서 읽은 내용과 사용자가 쓴 값은 원문 그대로, 가림은 앱이 지은 글에만). 판정 J91의 자리 규칙은 호스트의 자리에 대한 것이다 |
| 엔진의 글 속 경로 찾기가 찾지 않는 꼴(렌즈 A 재검토 3회의 E-F1) | 하지 않기로 함(판정 J94) | `crates/hbs_engine_client/src/places.rs`의 `engine_words_with_paths`는 앞 글자가 ASCII 글자·숫자인 드라이브 경로, 글자·숫자로 시작하지 않는 서버 이름, 드라이브 없는 경로(뿌리 상대, NT 이름, 잘린 꼬리), `Debug` 꼴의 짝 없는 대리 부호, 열지 않은 닫는 괄호가 든 폴더 이름, 그대로 쓴 글의 겹친 구분자를 찾지 않는다. 지금 엔진과 그 의존은 그 꼴을 짓지 않는다(근거는 계약 59 7절의 「찾지 않는 꼴」과 [hbs_engine_client.md](../interfaces/hbs_engine_client.md)의 「글 속의 자리」). 코드는 그대로이고 계약이 사실대로 적는다 |
| 프로젝트 밖 경로 뒤에 쌍점 없이 이어진 실패 낱말이 역할 이름에 묻힘(렌즈 A 재검토 3회의 E-F2) | 열림(판정 J94) | `engine_words_with_paths`가 경로의 끝을 가를 수 없을 때 뒤 낱말까지 자리 하나로 이름 짓는다. 그래서 `hbs: <밖의 경로> · profile chain exceeds 8 layers`는 AI 조작의 글에서 `hbs: 실행 입력`이 된다(경로의 조각은 남지 않고, 그 낱말도 남지 않는다). 프로젝트 안의 경로는 상대 경로가 되어 뒤 낱말이 남는다. 계약 59 7절의 「묻히는 낱말」이 이 한계를 적는다. 사람의 화면(실행 패널)은 엔진의 글 그대로다. 같은 뿌리의 넓은 경우(검토 BB3-FN의 F12): 경로 둘 사이의 낱말도 묻힌다(`hbs: <경로 A> and <경로 B> are in different projects`가 자리 둘만 남는다). 판정 J96의 12가 그대로 열어 두었고, 꾸러미 BB3-FIX-OP가 계약 59 7절의 「묻히는 낱말」에 그 경우를 적었다(`9b07295`) |
| 렌즈 B: 도구 줄의 진단 수와 팩 항목(B-F1, J86), 잘린 덩이의 툴팁(B-F2, J87), 재는 동안의 칩 줄(B-F3), 팩 메모의 글 하나(B-F4), Timeline 역할 이름(J80의 2), 프로젝트 범위의 신선도(J81의 1) | 닫힘(`3495a78`) | `crates/hbs_view_source/src/view.rs`(시험 `crates/hbs_view_source/tests/part2/strip.rs`의 `the_counts_stay_whole_and_apart_from_the_pack_beside_a_scope`, [hbs_view_source.md](../interfaces/hbs_view_source.md) 「도구 줄의 자리」), 단계 Details·다이어그램 Selected와 머리 띠의 툴팁, `hbs_view_conversation`의 `prepare_chip_strip`, `hbs_view_source`의 `strip_rows_in`(팩 메모는 `pack_note_text_in` 한 곳), 위 표들의 「Timeline 역할 이름의 크기」 줄과 「설명서의 문제 패널 행 글」 줄(꾸러미 FU3-FIX-B) |
| 렌즈 C: 시험과 도구의 C-F1~F25(C-F22 빼고) | 닫힘(`899fadf`: C-F18~F21, C-F25. `3495a78`: C-F2, C-F11~F17, C-F24. `c9fed13`: C-F1, C-F3~F10, C-F23) | 감독된 시뮬레이터 시험(C-F1), gate의 외부 패키지 갈래와 `tools/third-party.ps1`의 자체 시험(C-F3, C-F4: `tools/test-gate.ps1`의 `third-party-*`), 심장박동 임대(C-F5, C-F6), 이름 붙인 일지 기다림(C-F8: `Client::journal_line`), `serve`를 지나는 끝 코드 시험(C-F9), 손 값의 fixture(C-F11, C-F23, C-F24), 예제 `uix_scenes`의 `test = true`(C-F25). 자세한 것은 각 꾸러미의 보고(조율 가지 `coord`의 `packages/FU3-FIX-A`, `FU3-FIX-B`, `FU3-FIX-C`) |
| 렌즈 D: 문서와 코드의 D-F1~D-F7 | 닫힘(`899fadf`: D-F1. `3495a78`: D-F2, D-F3. `811cd59`: D-F4~F7) | D-F1은 계약 문서의 표면(`hbs_files.md`, `hbs_workspace.md`, `hbs_runs.md`, `hbs_wire.md`, `hbs_view_run.md`). D-F2·D-F3은 `hbs_view_steps.md`, `hbs_view_diagram.md`, `scenario-csv.md`. D-F4는 설명서 「AI에게 앱 조작 시키기」의 [에이전트에게 가는 글](../manual/README.md#에이전트에게-가는-글). D-F5는 [lead.md](lead.md) 1절 표 9번과 [CLAUDE.md](../../CLAUDE.md)의 Codex 세션 예외(설계 목차 D3과 같은 사실). D-F6은 [문서 목차](../README.ko.md)의 `third-party/README.md`. D-F7은 [기능 사양서](../spec/functional-spec.md)의 FS-PCK-5 「확인한 자리」와 FS-UI-10의 펼침표·행 아이콘 색 |
| `save_selected(.., Replace)`의 `unreachable!`(렌즈 C 「확인하지 못한 것」) | 닫힘(`899fadf`) | `crates/hbs_files/src/save.rs`의 `SelectedBaseline`(`Unchanged`, `Absent`, `Seen`)이 받을 수 없는 값을 타입으로 막는다. 시험 `a_selected_save_answers_every_baseline_it_takes`(꾸러미 FU3-FIX-A) |
| 손으로 짓는 CSV 지도 레지스트리(리뷰 C-F22) | 열림(판정 J88의 1) | `crates/hbs_plan/src/fixtures/csv.rs`의 `csv_action_event_registry`가 아직 `Registry::build`로 짓는다. CSV 지도를 가진 레지스트리를 손으로 짓는 공개 생성자가 `hbs_catalog`의 fixtures에 없다. 지금은 고정 시험 `crates/hbs_plan/tests/scenario_csv/mod.rs`의 `the_hand_pair_s_registry_holds_the_fixture_s_hand_values`가 그 레지스트리의 값을 손 값과 견준다 |
| 프로젝트 범위 문제 패널의 장면 | 열림(판정 J88의 3) | 개발용 장면 도구 `crates/hbstudio/examples/uix`에 그 장면이 없다. 동작은 창 없는 시험이 닫았다(`crates/hbs_view_problems/tests/problems/fx_prj.rs`의 `the_project_section_shows_the_report_apart_from_the_open_documents`) |
| 좁은 도구 줄의 앞이 가려짐(판정 J86의 한계) | 열림(알려진 한계, 판정 J88의 2) | 도구 줄이 최소 경로·범위와 팩 항목 최소 너비의 합보다 좁으면(+4 영어에서 404 DIP) 줄의 앞부터 가려진다([hbs_view_source.md](../interfaces/hbs_view_source.md) 「도구 줄의 자리」의 「남은 한계」). 팩 낱말을 아이콘만 남기는 길은 상태 낱말을 숨겨 판정 J34와 부딪혀 하지 않는다 |
| 흔들리는 자체 시험 `tokens-vanishing-slot-file-is-busy` | 닫힘(`4a06dde`, 꾸러미 TOK, 판정 J117). 앞의 상태는 열림(판정 J90) | 원인은 Windows PowerShell 5.1의 결함이었다: 32번 부른 뒤의 컴파일 꼴에서 catch 절이 셋 이상인 try가 틀린 절을 고른다. 빌드 자리 코드를 고쳐 부하에서 20/20 통과했고, 규칙은 gate의 `format` 단계가 `tools/`·`ops/`의 `.ps1`에 건다(꾸러미 PS1-CATCH, `b277f79`, 판정 J152). 앞의 근거: `tools/test-gate.ps1`의 그 사례가 한 번 실패하고 다시 돌리니 통과했다(꾸러미 FU3-FIX-C의 첫 자체 시험 실행 440/441, 두 번째 441/441). 빌드 자리 토큰(`tools/lib/tokens.ps1`)에서 읽는 동안 사라지는 자리 파일의 사례다 |
| `hbs_driver_std`의 dev 의존 `hbs_text` | 열림(판정 J90, `Cargo.toml` 변경) | `crates/hbs_driver_std/Cargo.toml`의 dev 의존에 `hbs_text`가 없어, `crates/hbs_driver_std/src/load.rs`의 시험은 자리를 숫자 쌍으로 받는 도우미 `syntax`로 글을 손으로 짓는다. 그 의존을 허락하면 자리 있는 `NotToml`도 `hbs_text`의 손 값으로 시험할 수 있다(꾸러미 FU3-FIX-C의 요청) |
| 읽지 않는 제어 파이프 시험의 받기 큐(리뷰 C-F7의 남은 원리) | 닫힘(`09a8b37`, 꾸러미 LOAD, 판정 J119). 앞의 상태는 열림(알려진 한계) | 시험은 `hbs_testkit::start_unread_stdout`으로 stdout을 읽지 않은 채 입력을 묶음으로 쓰고, 묶음 끝의 모르는 알림을 엔진이 stderr에 말한 뒤(사건) 다음 묶음을 쓴다. 받기 큐에는 한 묶음만 있다([hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 LOAD」). 앞의 근거: `crates/hbs_cli/tests/control/mod.rs`의 `an_unread_control_pipe_cannot_block_the_run_safety_worker`는 입력을 다시 설계해 사건이 판정을 정한다(첫 요청은 모르는 메서드, 그 뒤 실행을 쥔 동안 `busy`로 거부되는 `engine.shutdown`, 요청마다 심장박동). 그래도 엔진의 받기 큐 16개(`hbs_rpc::EVENT_CAPACITY`)와 엔진의 속도의 관계는 원리상 남는다. 끝까지 사건으로만 정하려면 stdout을 읽지 않은 채 입력을 나눠 쓰는 `hbs_testkit`의 API가 필요하다(꾸러미 FU3-FIX-C). 세 번째 블랙박스 검토 뒤에도 부하에서 판정이 바뀌었다(판정 J103의 N3): 꾸러미 BB3-FIX-FN의 수정 회차 첫 gate에서 받는 큐가 넘쳐 `protocol_fault`로 떨어졌고, 그 별도 검토에서도 다른 시험과 함께 돌린 두 번 가운데 한 번 `output_failed` 대신 `protocol_fault`로 끝났다(혼자 돌린 다섯 번은 통과). 전체 gate에서 떨어지면 그때 판단한다 |

**세 번째 블랙박스 검토(BB3) 뒤**(조율 가지 `coord`의 `packages/BB3/judgment.md` J95~J107, 검토 `packages/BB3-FN/review.md`의 `FN-F<n>`과 `packages/BB3-UI/review.md`의 `UI-F<n>`, 고침 꾸러미의 보고)

| 항목 | 상태 | 근거 |
|---|---|---|
| AI 조작: 내보내기 성공 사실의 `export destination`(FN-F3 = UI-F2), 승인 뒤에야 오던 인자의 이유와 고정 어휘 밖의 이유 둘(FN-F5 = UI-F3), 끝난 `import_test` 카드가 쥔 대상(FN-F4), Rust가 지은 글이 시스템의 글 자리에(FN-F11), 기록 폴더 자리의 영어 `record`(FN-F14), 시작 실패의 자리를 보는 시험(UI-F4), `Runs::read_record`와 낡은 주석(UI-F9의 조작 몫), UI 스레드의 `symlink_metadata`(UI-F11의 조작 몫), FN-F16의 `hbstudio` 시험, `open_example`의 글과 `엔진 폴더`의 폭(J96의 6·7), 이유 낱말의 고정 어휘(J96의 11) | 닫힘(`9b07295`) | 계약 59 3절·4.4절·7절([hbs_control_mcp.md](../interfaces/hbs_control_mcp.md)), [ux.md](../spec/ux.md) 3절 「AI 조작의 이유 글」. 확인 때 이미 있는 내보내기 대상은 승인 전 `unavailable`이다(판정 J101). 시험은 `crates/hbstudio/tests/aic_f/places.rs`, `facts.rs`, `crates/hbs_view_run/tests/run/op_failure.rs`, `crates/hbs_files/src/held_path.rs`, `crates/hbs_runs/src/load.rs`([코드 지도](../architecture/code-map/app.md)의 「AI 조작의 길」) |
| 화면: 넘치는 영역의 키트 막대(UI-F1), 메뉴 폭 재기(UI-F5), 소문자 고정 낱말(UI-F6), 탭 없을 때의 보기 이유(UI-F7), 첨부 줄(UI-F8), 벤치의 `ledger_status`와 결과의 시작한 쪽 줄(UI-F9의 화면 몫), 단계 보기의 계약 글(UI-F10), 클립보드의 앎(UI-F11의 클립보드 몫), 시험의 빈자리(UI-F12), CSV 탭의 「보기: 원문」(J96의 8), 용어집(J96의 9), 장면 도구(J96의 10) | 닫힘(`fddf8d7`) | 시험 이름과 자리는 [코드 지도](../architecture/code-map/app.md)의 `hbs_ui`, `hbs_view_review`, `hbs_view_conversation`, `hbstudio` 절. 키트 아이콘 고지의 시험은 위 「화면 다듬기와 두 번째 블랙박스 검토 뒤」 표의 `NOTICE.md` 줄 |
| `hbs_view_run`의 막대 없는 두 곳(출력 탭, 실행 전 확인의 줄 목록), 실행 패널의 `Plan`/`계획`, 메뉴 「보기 → 원문 (.hbt)」의 이름, `crates/hbstudio/Cargo.toml`의 장면 수 주석(꾸러미 BB3-FIX-UI의 요청 1~3, 판정 J102) | 닫힘(`6756685`) | 시험 `crates/hbs_view_run/tests/run/fx_ui2d.rs`의 `output_taller_than_its_tab_shows_the_kit_bar`, `fx_ui2.rs`의 `accepted_lines_taller_than_their_box_show_the_kit_bar`, `crates/hbstudio/tests/fx_replay/mod.rs`의 `plan_row_drawn`, `crates/hbstudio/tests/fx_ui1b/views.rs`의 `the_view_menu_s_source_has_the_palette_s_name_and_picks_the_tab_s_source`(꾸러미 BB3-FIX-REST) |
| 기능: CSV의 선언 없는 동작·인자(FN-F1), 엔진의 마지막 쓰기 실패(FN-F2), `hbs help extra`(FN-F6), `hbs export`의 절대 경로(FN-F7), `hbs pack list <없는 폴더>`(FN-F8), 16진 앞의 ` · `(FN-F9), 조작 서버의 `Debug` 꼴(FN-F10), 입력의 끝만으로 온 고장의 줄(FN-F13), 낱말 없는 차원(FN-F15), FN-F16의 그 밖, `unencodable` 중복, 잘린 마지막 줄(J96의 1), 폴더 전 거부 뒤의 입력 끝(J96의 2), `hbs_rpc` 발췌 꼴(J96의 5) | 닫힘(`5c68526`) | [hbs_cli.md](../interfaces/hbs_cli.md) 22.5절의 엔진 끝 표, `hbs_rpc.md`, `scenario-csv.md`, 계약 59 6.1절(조작 서버의 인자 오류는 1, 판정 J100). 실제 `hbs.exe` 시험 `crates/hbs_cli/tests/bb3_fn/mod.rs`. 별도 검토 PASS(판정 J103). 설명서의 몫(J96의 3·4: `run`과 고정한 팩, `--out`의 4, 심장박동을 재는 경계)은 꾸러미 BB3-FIX-DOC가 적었다 |
| 도구: 제3자 고지 쓰기의 대소문자만 다른 이름(FN-F17), gate의 `cargo metadata`와 문서의 「offline」(FN-F18), `build-app.cmd`의 빈 인자(FN-F19) | 닫힘(`70e1c3e`) | `tools/third-party.ps1`, `tools/README.md`의 「Network」, `ops/build-app.cmd`. 자체 시험 `tools/test-gate.ps1`의 `third-party-writer-refuses-*`, `third-party-script-refuses-another-letter-case`, `third-party-network-as-the-readme-says`, `build-app-cmd-takes-no-empty-argument`, `build-app-ps1-takes-no-empty-argument`(판정 J99). gate에 `--offline`을 붙이지 않고 문서를 사실대로 고쳤다. 뒤에 바뀜(`6288a53`, 꾸러미 VENDOR): gate의 `cargo metadata`에 `--offline`이 붙었다(아래 「외부 패키지의 소스를 담은 뒤」 표) |
| 꾸러미 BB3-FIX-DOC가 찾은 코드의 끝(판정 J104~J107): `held_path.rs`의 주석과 시험 이름(J101), J85의 Rust 글(새 파일 대상 확인 `assess_new`의 `ErrorKind` `Debug` 철자, `hbs_workspace::document_words::io_text_in`, `hbs_assist`의 열지 않은 파일의 읽기·작업 폴더 입출력 오류·읽지 못한 사본의 검토 거부, 설정 창의 `unreadable_text_in`), `고른 기록 없음`의 영어 `No record selected` | 닫힘(`41b9135`, 꾸러미 BB3-FIX-TAIL) | 규칙은 운영체제의 오류 코드가 있으면 시스템의 글, 없으면 두 언어의 `시스템의 글 없음` / `No system text`다. 시험은 `crates/hbs_files/src/held_path.rs`의 `a_folder_that_is_a_reparse_point_is_held_as_a_folder`, `crates/hbstudio/src/assembly_assist_review.rs`의 `a_target_that_could_not_be_checked_says_the_systems_text`, `crates/hbs_workspace/src/document_words.rs`의 `a_cause_is_the_systems_text_or_no_system_text`, `crates/hbs_assist/src/peer.rs`의 `a_workspace_failure_says_the_systems_text_or_no_system_text`, `crates/hbs_assist/src/unopened.rs`의 `a_file_not_read_says_the_systems_text_or_no_system_text`, `crates/hbs_view_settings/tests/surface/text.rs`의 `an_unreadable_file_says_the_systems_text_or_no_system_text`, `crates/hbstudio/src/assembly_stage5.rs`의 `the_stage_five_notices_are_in_both_languages`다. 계약은 [hbs_workspace.md](../interfaces/hbs_workspace.md)와 [hbs_assist.md](../interfaces/hbs_assist.md) 끝의 「꾸러미 BB3-FIX-TAIL」 절, [hbstudio.md](../interfaces/hbstudio.md)의 문구 함수 표 ER-2, [hbs_view_settings.md](../interfaces/hbs_view_settings.md)의 `unreadable_text_in` 행이다 |
| 경로 둘 사이의 낱말이 자리 이름에 묻힘(FN-F12) | 열림(판정 J96의 12) | J94의 E-F2와 같은 뿌리다. 위 「독립 리뷰 뒤」 표의 「프로젝트 밖 경로 뒤에 쌍점 없이 이어진 실패 낱말」 줄 |
| `hbs_engine_client` 시험의 `Lease` 사본(FN-F16의 남은 것) | 열림(판정 J100) | `crates/hbs_engine_client/tests/real/mod.rs`의 `struct Lease`. `hbs_cli`의 시험은 `crates/hbs_cli/tests/support/lease.rs` 하나로 모았다(`5c68526`). 0.5 s 간격과 엔진의 3 s 기한은 그대로다(J78·J82의 알려진 한계) |
| 출력 실패 진단 줄의 LF | 열림(판정 J103의 N2) | 엔진이 제어 출력을 쓰지 못한 끝의 stderr 줄(`crates/hbs_cli/src/engine_control.rs`의 `loss_line`, `transport_words`)은 쓰지 못한 프레임을 발췌로 실어 끝의 LF가 들고, 그래서 한 줄이어야 할 진단의 `)`가 다음 줄에 선다. 앞의 `Event::Fault(Write)` 길도 같다. [hbs_cli.md](../interfaces/hbs_cli.md) 22.5절의 표가 그 사실을 적는다 |
| `NameChanged` 거부를 실제로 보는 시험 | 열림(판정 J101) | `HeldPath`가 쥔 조상 폴더의 핸들(속성만 읽는 열기)은 그 폴더의 이름 바꾸기를 막지 않는다(꾸러미 BB3-FIX-OP의 관찰). 지키는 성질은 「확인한 자리에 쓰거나, 아니면 거부한다」이고 최종 이름을 다시 묻는 데서 온다(검사가 핸들을 쥔 뒤, 그리고 승인 뒤 수행 바로 전의 다시 보기). 그 거부를 보는 시험은 이름 묻는 함수를 바꿔 끼운 단위 시험 `crates/hbs_files/src/held_path.rs`의 `a_name_that_changes_while_it_is_checked_is_said_so`와 글의 시험 `crates/hbstudio/src/assembly_operate_paths.rs`의 `a_refused_path_says_why_in_both_languages`뿐이다. 실제 폴더 이름 바꾸기로, 또는 조작의 수행 직전 다시 보기에서 그 거부를 보는 시험은 없다. 계약 글은 [hbs_files.md](../interfaces/hbs_files.md)의 「고른 파일」과 계약 59 4.4절의 바로잡음(꾸러미 BB3-FIX-DOC) |
| 부하에서 흔들리는 시험들 | 닫힘(셋 모두: `a5a8448` 꾸러미 LOAD-8이 `fx_brk`를 혼자 돌게 하고 심장박동 임대를 세션 전부터 쥠, `09a8b37` 꾸러미 LOAD가 제어 파이프 시험을 사건으로, `906ec4c` 꾸러미 LOAD-7이 적합성 시험을 팩마다 한 사례로). 앞의 상태는 열림(판정 J101, J103의 N3). 제품 기한이 판정하는 적합성 시험의 부하 의존은 남는 위험이다(판정 J128, 아래 「개선 계획(IMP) 뒤」) | `crates/hbstudio/tests/fx_brk/debug.rs`의 `a_breakpoint_removed_in_the_list_is_gone_from_the_run`(꾸러미 BB3-FIX-OP의 gate 한 번에서 실패, 따로 돌리면 통과, 다음 gate PASS), `crates/hbs_cli/tests/control/mod.rs`의 `an_unread_control_pipe_cannot_block_the_run_safety_worker`(위 「독립 리뷰 뒤」 표의 마지막 줄), `crates/hbs_cli/tests/fx_conf/mod.rs`의 `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`(위 「남은 후속의 정리(FU3)가 남긴 것」 표의 적합성 기한 줄). 셋 모두 부하가 있을 때(함께 돈 시험, 다른 worktree의 빌드) 떨어졌고, 코드를 바꾸지 않은 다시 돌리기는 통과했다 |
| 통로의 글에 실리는 Rust 글(J85와의 관계) | 열림(판정 J107) | `hbs_control_mcp`의 `src/host.rs`는 `ChannelError::Io(String)`와 `ChannelEnd::Io(String)`에 `io::Error::to_string()`을 담는다. 운영체제의 오류 코드를 잃는 자리가 여기다. 그래서 받는 쪽은 그 글이 시스템의 것인지 가릴 수 없다. 코드 없는 오류(표준 라이브러리의 거부)와 앱의 글(`the channel's reader stopped by a panic`)도 같은 자리에 온다. `hbs_assist`의 `src/operate/link.rs`(`system_text`, `panic_text`, 통로 스레드를 만들지 못한 끝의 `{error:?}`)와 `src/peer.rs`(티켓 부호화 거부의 `{cause:?}`)도 그 글이나 `Debug` 철자를 그대로 싣는다. 지금은 [ux.md](../spec/ux.md) 3절의 `통로가 닫힘` 행이 이 자리를 「앱의 낱말을 두르지 않은 원문」으로 정했다. J85의 규칙(코드가 없으면 `시스템의 글 없음`)에 맞추려면, 코드를 잃는 그 자리에서 코드를 지닌 값을 넘겨야 한다 |
| 시스템의 글 자리에 남은 `IoFailure::message`(J85와 같은 꼴) | 닫힘(`26f5bd7`, 꾸러미 UXR-FIN) | 제품의 모든 글이 `hbs_workspace::document_words::system_text_in` 하나를 지난다: 코드가 있으면 운영체제 원문 표지 뒤의 글, 없으면 `시스템의 글 없음`이다. 시험 `the_systems_text_is_never_bare`(`crates/hbs_cli/tests/language_sources/`). 앞에 남아 있던 자리: `crates/hbs_view_settings/src/text.rs`의 `path_reason_text_in`(`확인하지 못함: {…}`), `refusal_text_in`(`WriteRefusal::Io`), `write_failure_text_in`(걸음의 원인과 남은 임시 파일), `crates/hbs_view_explorer/src/strings.rs`의 `failure_note`(`쓸 수 없음(읽지 못함: {…})`), `crates/hbstudio/src/assembly_assist.rs`의 에이전트 경로 확인(`에이전트 경로 확인 실패 · {…}`). 그때의 함수 `io_text_in`은 없어졌다 |
| BB3-UI의 A(장면 그림과 견본 대조) | 열림(보류, 판정 J97) | PC 화면이 잠겨 하지 못했다. 소유자가 화면을 풀었다고 알리면 그때의 main으로 Fable 검토 에이전트가 한다. 3.1절의 「세 번째 블랙박스 검토 뒤의 화면」 |
| 빌린 MIT 본문(`seahash`, `taffy`의 저작권자 줄 없음) | 하지 않기로 함(판정 J79, J96의 12) | 정책 `borrowed`와 `third-party/README.md`의 행이 그 사실을 적는다. 검토 BB3-FN의 「계약의 문제」가 소유자가 알 한계로 다시 적었다 |

**외부 패키지의 소스를 담은 뒤**(조율 가지 `coord`의 `packages/BB3/judgment.md`의 J98, J99, J108, 보고 `packages/VENDOR/report.md`, [ADR 0055](../adr/0055-vendored-dependencies.md))

| 항목 | 상태 | 근거 |
|---|---|---|
| 외부 패키지의 소스를 저장소에(소유자 지시 2026-12-01, 판정 J98). 매니페스트만 두라던 패키지에 빈 대역 파일을 더한 것(J108의 1) | 닫힘(`6288a53`) | `vendor\`(패키지 636개: 소스를 담은 309개, 매니페스트와 대역 파일만 둔 327개), `.cargo\config.toml`(`[net] offline = true`와 `[source…]`), `tools\vendor.ps1`, gate의 `vendor` 단계. 대역 파일은 0바이트라 코드가 아니고 cargo가 읽는 그래프가 캐시 원본과 같다(J108의 1). 범위 파일에서 `vendor/`는 폴더 단위 보호 경로다([AGENTS.md](../../AGENTS.md) 7절, Rev 22). 의존성을 바꾸는 순서는 [lead.md](lead.md) 4절과 [tools/README.md](../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)의 "Vendored sources". 꾸러미가 빈 cargo 홈으로 네트워크 없는 빌드, 시험, 전체 gate, `ops\build-app.ps1`을 확인했다(보고) |
| gate의 `cargo metadata`가 `--offline` 없이 돌아 PC에 없는 소스를 받을 수 있음(FN-F18) | 닫힘(`6288a53`) | `tools/gate.ps1`의 `vendor` 단계가 `cargo metadata --format-version 1 --all-features --locked --offline`을 짓고 뒤의 단계가 그것을 쓴다. 판정 J99는 문서만 사실대로 고쳤고(`70e1c3e`), 네트워크 없는 빌드는 VENDOR가 닫았다 |
| `ops\setup.cmd`의 빈 인자(J99의 요청) | 닫힘(`6288a53`) | `ops\setup.cmd ""`와 `ops\setup.cmd apply ""`는 아무것도 바꾸지 않고 2로 거부한다. 자체 시험 `tools/test-gate.ps1`의 `setup-cmd-refuses-an-empty-argument`, `setup-cmd-refuses-an-empty-argument-after-apply`, `setup-cmd-empty-argument-changes-nothing` |
| Rust의 단독 설치본을 받아들이지 않음 | 열림(하지 않기로 함, 판정 J108의 5) | `ops\env.ps1`, `ops\env.cmd`, `ops\setup.cmd`는 `%USERPROFILE%\.cargo\bin`의 rustup과 이름이 정확히 `1.98.1-x86_64-pc-windows-msvc`인 override를 요구한다. 네트워크 없는 PC는 rustup 툴체인 폴더를 옮기는 길로 간다([setup.md](setup.md) 12절의 「받아들이지 않는 길」). 받아들이려면 세 스크립트를 바꿔야 한다 |
| VENDOR의 gate에서 흔들린 시험 셋(VENDOR 보고의 요청 6, 판정 J108의 6) | 둘은 닫힘, 하나는 열림. `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`는 제품 결함이었다: 내부 실패 뒤 마지막 답의 쓰기를 기다리지 않았다(`657cfa2`, 꾸러미 LOAD-4N, 판정 J154). 자체 시험 `tokens-vanishing-slot-file-is-busy`는 위 「독립 리뷰 뒤」 표의 그 줄(`4a06dde`). `crates/hbs_assist/tests/operate.rs`의 `a_long_answer_the_server_does_not_read_ends_with_the_close`는 그 뒤 다룬 꾸러미가 없다 | `crates/hbs_cli/src/engine_control/serve_tests.rs`의 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`, `crates/hbs_assist/tests/operate.rs`의 `a_long_answer_the_server_does_not_read_ends_with_the_close`, 자체 시험 `tokens-vanishing-slot-file-is-busy`(위 「독립 리뷰 뒤」 표의 그 줄). 꾸러미의 전체 gate 세 번에서 각각 한 번 떨어졌고 다시 돌리면 통과했다. 같은 꼴은 위 「세 번째 블랙박스 검토 뒤」 표의 「부하에서 흔들리는 시험들」 |
| gate가 못 보는 것: `vendor\`의 파일과 그 폴더 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과함 | 열림(알려진 한계) | 파일의 바이트가 crates.io 압축본이나 git 커밋의 것인지는 오프라인으로 알 수 없다(`Cargo.lock`은 압축본의 SHA-256을 갖고 트리는 압축본이 아니라 파일을 갖는다). 한 바이트만 바꾸면 실패한다(자체 시험 `vendor-stage-one-byte-changed`). cargo의 캐시가 있는 PC에서 `tools\vendor.ps1`을 다시 돌리면 git이 차이를 보인다([tools/README.md](../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)의 "What the check cannot see", ADR 0055의 결과) |
| `hbs_plan` 속성 시험의 `KINDS`에 `PlanKind::SourceNotSampled`가 없음(VENDOR 보고의 요청 6, 판정 J108의 6) | 닫힘(1862ff4, 꾸러미 BB3-FIX-PROP, J110) | 빠진 종류는 일곱이었다. `KINDS`가 75종류를 모두 들고, `PlanKind::ALL`(`kinds!` 선언 하나에서 생김)에 대는 시험 `the_list_of_kinds_holds_every_kind_of_the_crate`가 빠짐을 잡는다. VENDOR의 최소 실패 입력은 `the_smallest_file_the_vendor_gate_failed_on_keeps_the_properties`의 고정 사례다 |
| `hbs_plan` 시험 주석의 틀린 이력 글(BB3-FIX-PROP 보고, 판정 J111) | 열림 | S5-N4의 기계적 치환이 남긴 글. 예: `tests/handover/mod.rs` 2행 「the stage-1 binding refused with `call-output-unavailable`」, `tests/cases/mod.rs` 541행. 동작과 무관하다 |

**개선 계획(IMP) 뒤**(조율 가지 `coord`의 `packages/IMP/plan.md` 7절의 J114~J198, 꾸러미 보고의 「남은 것」과 「리드에게 요청」. 기준 main `e69884a`)

| 항목 | 상태 | 근거 |
|---|---|---|
| 보통의 시작에서 준비 중에 대상이 바뀌는 것(KEY-G1의 안전 검토) | 열림(판정 J149) | 벤치 다시 실행의 확인 창은 「지금 시작할 대상」이 벤치일 때 연다(`crates/hbs_view_run/src/launch.rs`의 `advance`). 직행 시작은 준비 중의 바뀜에서 요청 없이 끝난다(꾸러미 UXR-RUN). 실행 설정 창의 [시작]에서 준비 중 대상이 바뀌는 경우는 따로 다루지 않았다 |
| 제때 재시작한 safe_only 접속점의 다음 무장(ENG-LATE) | 열림(판정 J155) | 늦게 닫힌 끝점은 「끝난 접속점」 규칙(무장 거부, 요청 없이 `unknown`으로 닫음)으로 닫혔다. 기한 안에 재시작한 safe_only 접속점의 다음 무장은 ENG-LATE 앞부터 있던 꼴로 남았다 |
| 엔진이 빚진 늦은 답을 한도 없이 기다림(ENG-LATE) | 알려진 한계 | 호스트가 결함으로 답을 주지 않으면 그 실행은 「안전화 중」에 머문다. 오류 길의 `finish`는 최대 (1 + 2 × (1 + n)) × 10 s 기다린다([hbs_engine.md](../interfaces/hbs_engine.md) 17.9.1의 호스트 결함 때의 관찰) |
| 조건 `call`의 명령 도움말(18.3.1) | 열림(화면 다듬기 후보, 판정 J156) | 꾸러미 CALC-G가 명령 도움말에 「출력」 구역을 더했다. 조건 안의 `call`에 그 도움말을 두는 일(계약 18.3.1의 변경)은 하지 않았다 |
| 실행 묶음의 남은 것(SUITE-G) | 열림(판정 J162) | AI 조작의 시작(계약 59)은 테스트 파일 하나이고, 앱의 허가 창에서 묶음 실행의 `test_bundle`을 고르는 길이 정의되지 않았다. 벤치 다시 실행 확인 창은 묶음 실행이면 첫 파일만 보인다. 범위 파일의 계획 오류(`suite-scope-test`)는 앱이 미리 보이지 않고 엔진의 거부로 드러난다. 벤치 실행의 묶음은 실장비 미검증이다 |
| 슬롯의 넘김을 계획 보기에도 보이기, 완성의 `at end` | 하지 않기로 함(판정 J198) | 계획 보기(단계 보기, 다이어그램)는 명목 구간만이고 넘김은 결과 보기와 실행 패널이다(정직성 4: 계획과 기록을 섞지 않음). 완성은 줄 끝 낱말을 내지 않는다(`for`, `timeout`과 같음) |
| 키 편집기의 `Alt+C`, 지울 수 없는 행을 행마다 미리 보이기(KEY-G2의 물음) | 하지 않기로 함(판정 J158, J163) | `Alt+C`는 키 편집기의 부품 키로 둔다(기본 표는 그대로). 지울 수 없는 행은 쓰기 뒤의 배너로 충분하다 |
| 순서 기대와 CSV 슬롯 변환의 가정 A1~A8 | 열림(소유자 몫, 판정 J164의 Q-3) | 계약은 기본안으로 쓰고 가정 번호를 붙였다([scenario-csv.md](../interfaces/scenario-csv.md)). 옛 실행기를 볼 수 있는 팀이 확인한다(3.1절, ACC-7.22) |
| 제품 기한이 판정하는 적합성 시험의 부하 의존 | 남는 위험(판정 J128, J186) | 판정 대상이 팩이 선언한 응답 창(`reply_timeout`)이라 시험 쪽에서 고칠 수 없다(`outcome_unknown`). 혼자 도는 사례의 우선순위는 올리지 않는다(공용 PC, 판정 J122). 전체 gate에서 떨어지면 그 시험을 혼자 다시 돌리고 이 표에 적는다 |
| 실시간 실패 셋: gdb `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`(드라이버의 답과 어댑터의 기한 답이 `ANSWER_MARGIN` 100 ms로 경주), std 터널 사례의 팩 `reply_timeout`, `hbs_cli` `bench_run::interactive::callback_faults`의 외부 명령 5 s | 닫힘(`a886518`, 꾸러미 LOAD-10, 판정 J196) | 꾸러미 LOAD-9의 보고([hbs_driver_std.md](../interfaces/hbs_driver_std.md)의 「꾸러미 LOAD-9」의 「같은 꼴이 아닌 실패」) |
| 목록 밖의 실제 엔진 실행 시험(`hbstudio`의 `fx_newprj`, `stage6::author` 등) | 열림(판정 J193) | 꾸러미 LOAD-8은 목록의 여섯만 혼자 돌게 했고, LOAD-9는 gpui 크레이트를 범위에 두지 않았다. gpui 시험 실행기는 배경 작업도 시험 스레드에서 돌려, 배경 작업이 쌓이면 심장박동이 늦을 수 있다 |
| 적합성 상대의 이름 붙은 한계 L-CONF-RSP-WRITE, L-CONF-RSP-SAFEWAIT | 알려진 한계(판정 J187, J190) | 쓰기 계열은 쌍둥이와 독립으로 견주지 않고, 터널의 안전 기다림은 2 s다([conformance.md](../interfaces/conformance.md)의 「RSP 가상 타깃 상대」) |
| 내보내기의 계산 근원 열 | 열림(3단계, 판정 J132) | 내보내기 판 2는 `computed` 출처만 싣는다. 근원 열은 3단계의 내보내기 판 변경에서 다룬다 |
| CSV 초안 요약 글의 둘(`hbs_workspace`의 `scenario_file::draft_summary`와 `hbs_cli::convert`의 요약) | 열림(판정 없음, CSVD-G 보고) | 같은 꼴의 글을 두 크레이트가 따로 짓는다. CSVD-G의 범위에 `hbs_cli`가 없었다 |
| 새 마법사가 실행 드라이버를 고름, 앱의 [적합성 시험] | 앞은 개선 후보(판정 J115, UXR-C4의 11: 이번에 넣지 않음), 뒤는 닫힘(`504dd11`) | 앱의 [적합성 시험]은 꾸러미 UXR-W3O가 넣었다([기능 사양서](../spec/functional-spec.md)의 FS-PCK-11). 마법사는 여전히 실행 드라이버의 장비를 고르지 않는다 |
| gate의 디버거 목록 확인, 이름을 바꾼 외부 의존을 gate가 보는 일 | 도구 후보(판정 J115, J129) | 지금은 `hbs_files`의 시험이 이름 바꾼 의존의 몫을 한다 |
| catch 절 규칙의 범위 | 하지 않기로 함(판정 J152) | 규칙은 `tools/`·`ops/`의 `.ps1`만 덮는다. `crates/hbstudio/examples/uix/capture.ps1`은 시험용 예제이고 catch가 없다 |
| 공용 PC에서 CPU 부하 시험의 규칙(트리 전체 Idle 우선순위, burner 8 이하, 10분 이하)을 [setup.md](setup.md)로 옮기기 | 닫힘(`3145b77`, 꾸러미 E-1) | [setup.md](setup.md)의 「CPU 부하 시험」 |
| 코드 지도 [pure.md](../architecture/code-map/pure.md) 머리의 파일 수와 줄 수 | 열림(SLOT-C 보고) | SLOT-C 뒤의 새 파일이 반영되지 않은 크레이트가 있다. 지도의 수는 규범이 아니다 |

**UI/UX 리뷰(UXR) 뒤**(조율 가지 `coord`의 `packages/UXR-W/judgment.md`와 꾸러미 보고. 기준 main `14f634d`)

| 항목 | 상태 | 근거 |
|---|---|---|
| 남긴 장비 잠금이 같은 엔진의 다음 연결을 막지 못함(안전) | 열림(실장비 전에 정한다) | 위 3.2절 |
| 시험이 띄우는 진짜 `hbs.exe`가 이 PC의 앱 자료를 씀 | 열림(꾸러미 TEST-STORE) | `hbs.exe`는 시험이 준 임시 자리를 모르고 `%LOCALAPPDATA%\hbstudio`의 PC 저장소 `station`과 사용자 팩 자리 `packs`를 쓴다(`crates/hbs_cli/src/main.rs`, `hbs_files::app_places`). 코드로만 보았다: 거기에 쓰는 시험은 찾지 못했고 읽는 시험이 있다. 그래서 시험의 결과가 그 PC의 내용에 따라 달라질 수 있다. 고침은 진행 중이다. 확인하느라 그 폴더를 열지 않는다. UXR-T2의 보고(요청 2) |
| 벤치 쪽의 [장비 더하기…] 단추, 꺼진 `벤치: 장비 더하기…`의 다음 동작 | 닫힘(`5586bd4`) | 꾸러미 UXR-T2. [hbstudio.md](../interfaces/hbstudio.md)의 「꾸러미 UXR-W3H」, 시험 `crates/hbstudio/tests/uxr_t2/` |
| 엔진 세션이 끝나는 중에 연 허가 목록이 까닭 없이 `알 수 없음` | 닫힘(`5586bd4`) | UXR-W3I의 별도 검토 F1. 거두기에 키가 없음을 보는 시험이 이름에만 기대던 것(F2)도 `uxr_t2::revoke`가 닫았다. 그 시험이 보지 못하는 것: 열린 셸의 물음을 코드가 대신 답하는 길, 거두기의 이름을 매크로로 짓는 것 |
| 팔레트의 `검토: 변경 열기`가 목록에 포커스를 두지 않음 | 닫힘(`5586bd4`) | 꾸러미 UXR-T2. 검토 탭을 누르거나 `Ctrl+PageDown`으로 고르면 앞처럼 가운데 영역에 포커스가 간다(그 꾸러미의 목표 밖) |
| `hbs_runs` `control.rs`의 대문자로 시작하는 이유, `hbs_station`이 팩 관리의 새 타입을 다시 내보내지 않음 | 경미한 후속 후보(맡은 꾸러미 없음) | UXR-FIN2와 UXR-W3O의 보고. 판정은 UXR-T2로 옮겼으나 그 꾸러미의 지시에 들지 않았다. `crates/hbs_runs/src/control.rs`의 `RunError::InvalidInput`의 영어 이유, `crates/hbs_station/src/lib.rs`의 `pub use hbs_engine_client::{…}`에 없는 `FileChange`, `ConformanceResult` 같은 타입 |
| 장면 도구의 엔진이 PC 저장소를 어디서 읽는지 확인하지 못해 허가 목록과 팩 결과의 장면이 없음 | 확인하고 막음(`5586bd4`). 그 장면은 여전히 없음 | 장면에 준 `hbs.exe`는 소유자의 PC 저장소를 썼을 것이다(코드로 봄. 엔진 세션을 여는 장면은 없었다). 이제 장면의 엔진 자리는 없는 파일이다. 진짜 엔진의 장면은 위 TEST-STORE의 줄이 닫힌 뒤의 일이다 |
| 벤치의 거부 이유에 섞인 영어, `hbs_transport`의 `1 stop bits`, UTC 날짜 계산 네 벌, `hbs_cli` 시험 하나의 나누기 | 닫힘(`96ae37c`) | 꾸러미 UXR-T3(별도 검토 PASS). [hbs_cli.md](../interfaces/hbs_cli.md)와 [hbs_schema.md](../interfaces/hbs_schema.md)의 「꾸러미 UXR-T3」 |
| 프로세스 회수의 오류가 두 언어에 같은 글이고 원문 표지가 없음 | 이름 붙은 한계 | [ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md). UXR-T3의 별도 검토 F1과 그 판정: 3단계 엔진 꾸러미 뒤의 언어 꾸러미가 함께 닫는다(ACC-7.29). [hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 UXR-T3」 |
| `hbs_link`의 준비·벡터·판정 거부가 한 언어 | 이름 붙은 한계 | [ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md)의 B.4. ACC-7.29가 닫는다 |
| 순서 기대의 멈춤이 그 기대의 머리 줄로 적힘, 민감한 읽기의 표지 | 이름 붙은 한계 | [hbs_engine.md](../interfaces/hbs_engine.md)의 「꾸러미 UXR-W3J」. 뒤의 것은 P3-C4의 낱말을 기다린다 |
| 물결 3 전송의 동결 | 열림(주도 세션) | [접점 등록부](../architecture/interfaces.md) 3.15절 |
| 끊긴 적합성 시험: 표준 입력의 끝을 무시하는 팩 프로그램이 남음, 작업 폴더 `conformance-work\<번호>`가 PC 저장소 아래에 남을 수 있음 | 알려진 한계 | UXR-W3O 수정 회차 1의 보고 |
| 이 꾸러미 앞의 `hbs.exe`는 파일별 다이제스트가 든 `trust.json`을 거부함 | 알려진 한계 | [hbs_machine_store.md](../interfaces/hbs_machine_store.md)의 「꾸러미 UXR-W3O」. 앱과 엔진은 한 설치의 같은 판이다 |
| 좁은 이력 행에서 DUT 이름이 가려짐 | 이름 붙은 한계(소유자 확인 ACC-7.39) | [ux.md](../spec/ux.md) 7절 |
| 리뷰의 G17·G18, 실행 드라이버의 장비를 마법사로, `hbs permit revoke` | 후속 후보(이번에 넣지 않음) | 판정 파일 「UXR-C4」 |
| GATE-TEST의 새 시험이 1초 창에 기댐, `Unread::abort`의 차례를 보는 시험 없음 | 경미한 후속 후보 | 판정 파일 「gate 빠르게」 |

## 4. 일을 이어가는 법

### 4.0 지금 처음 할 일 (기준 커밋의 사진)

기준 main `14f634d`에서 본 것이다. 보드가 앞선다.

1. 4.1절의 명령으로 이 문서 뒤의 병합을 보고, 보드와 판정 파일(조율 가지 `coord`의 `packages/UXR-W/judgment.md`)의 마지막 판정과 대조한다.
2. UXR의 물결은 구현이 끝났다. 기준 커밋에서 열린 꾸러미는 시험이 소유자의 앱 자료에 닿지 않게 하는 TEST-STORE(3.4절)와 gate의 컴파일 시간을 재기만 하는 GATE-BUILD다. 돌고 있는 것의 보고를 판정하고 병합한다. 기준 커밋의 전체 gate는 PASS이고 push했다.
3. 그다음 큰 일은 개선 계획의 3단계다: P3-N2(엔진 세션)부터 P3-N3, P3-C3, P3-C4, P3-N4~N7, P3-G1·G2, 그리고 gate의 E-2~E-4다. P3-N2~N6의 지시는 UXR 물결 3이 바꾼 `hbs_engine`, `hbs_wire`, `hbs_cli`, `hbs_machine_store`, `hbs_link`를 base로 쓴다. 차례는 보드와 소유자에게 확인한다.
4. 소유자에게 확인 목록 셋(ACC-7.22, ACC-7.39, ACC-7.51, 3.1절)과 가정 A1~A8의 팀 확인을 건넨다. 실물 확인은 소유자만 한다.
5. 실장비가 붙는 이야기가 나오면 먼저 3.2절의 「실장비가 붙기 전에 정할 것」을 소유자와 정한다.
6. 전체 gate는 다른 worktree의 cargo와 시험이 돌지 않을 때 돌린다([lead.md](lead.md) 10절). 떨어지면 원인 시험의 이름과 기한 줄을 보고, 그 시험을 혼자 다시 돌린다(3.4절의 「제품 기한이 판정하는 적합성 시험의 부하 의존」). 공용 PC의 CPU 부하 규칙([setup.md](setup.md)의 「CPU 부하 시험」)을 지킨다.

### 4.1 처음 할 명령

모두 읽기 전용이다. 새 셸에서는 먼저 worktree 안에서 환경을 확인한다([setup.md](setup.md) 4절).

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
git -C D:\hbstudio status --porcelain
git -C D:\hbstudio log --oneline --first-parent 14f634db5..main
```

- `env.ps1`은 `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=…`를 찍어야 한다. 어긋나면 고치지 않고 멈춘다(툴체인을 설치하거나 지우지 않는다).
- 셋째 줄이 이 문서 뒤에 들어온 병합이다. 비어 있지 않으면 2·3절을 그 커밋들과 보드로 고쳐 읽는다.
- 주도 세션은 이어서 [lead.md](lead.md) 2절의 대조(보드, 꾸러미 폴더, worktree, 빌드 자리, 디스크, hook)를 한다.
- gate: 꾸러미는 핵심 gate(`-Mode core -Scope <scope.txt>`. 수정 회차에는 돌리지 않는다, [ADR 0073](../adr/0073-faster-package-checks.md)), 주도 세션은 병합 뒤 전체 gate(`-Mode full`)다. 명령은 [workflow.md](workflow.md) 8절과 [tools/README.md](../../tools/README.md)의 Commands다. 마지막 줄이 `[gate] PASS (…)`여야 한다.
- 손으로 시험할 때는 `.\tools\cargo.ps1 test -p <크레이트> --all-features`다. `--all-features`가 없으면 열일곱 크레이트의 시험이 `compile_error!`로 멈춘다([AGENTS.md](../../AGENTS.md) 6절).

### 4.2 꾸러미 하나의 흐름

1. 주도 세션이 지시(`brief.md`)와 범위 파일(`scope.txt`)을 쓴다([lead.md](lead.md) 5절, [workflow.md](workflow.md) 3·4절). 병합된 계약을 바꾸는 일은 계약 변경 꾸러미다([lead.md](lead.md) 4절, [AGENTS.md](../../AGENTS.md) 10절).
2. 주도 세션이 worktree를 만들고 구현 에이전트를 띄운다([lead.md](lead.md) 6·7절).
3. 구현 에이전트가 범위 안에서 고치고, 핵심 gate를 통과시키고, 커밋하고, `report.md`를 쓴다([AGENTS.md](../../AGENTS.md) 8절).
4. 장비 안전과 프로토콜에 닿는 크레이트만 별도 검토를 띄운다([workflow.md](workflow.md) 1절, [ADR 0026](../adr/0026-light-process-and-stage-3-first.md)).
5. 주도 세션이 디스크에서 인수 점검을 한다([lead.md](lead.md) 8절). main의 사본으로 핵심 gate를 다시 돌리는 것은 gate나 그 정책, `tools\`, `ops\`를 바꾼 꾸러미뿐이다([ADR 0073](../adr/0073-faster-package-checks.md)). 받아들인 결함은 `fix.md`로 한 번 돌려보낸다(9절).
6. `--no-ff`로 병합하고 전체 gate를 돌린다. 전체 gate는 다른 worktree의 cargo와 시험이 돌지 않을 때 돌리고, 도는 동안에는 main에 병합하지 않는다(섞인 트리를 보게 된다). 그 커밋에서 다음 꾸러미를 띄우는 것은 되지만, 그 꾸러미의 cargo와 gate는 전체 gate가 끝난 뒤에 돈다. push는 전체 gate가 PASS인 뒤에 한다([lead.md](lead.md) 10·15절). 상태 칸(등록부, 수용 체크리스트, 결정 색인)과 보드를 고친다.

어디를 고치고 어떤 시험을 돌리는지는 [코드 지도의 「고치는 법」](../architecture/code-map/README.md#4-고치는-법)에 변경의 종류마다 있다.

### 4.3 하지 않는 것

전체는 [AGENTS.md](../../AGENTS.md) 3절(장비 안전)과 4절(금지 사항)이다. 요약:

- 시험은 실제 장비나 포트를 열지 않는다. 가드를 지나지 않는 장비 호출을 만들지 않는다.
- 새 설정, 환경 변수 읽기, fallback 경로를 만들지 않는다. 설정은 [quality-rules.md](../architecture/quality-rules.md) 2장의 표뿐이다.
- 허용 목록([dependencies.md](../architecture/dependencies.md)) 밖의 크레이트, tokio, GPL 소스를 들이지 않는다.
- 커밋하는 글과 fixture에 private 값(실제 포트, 주소, 시리얼, 사용자 경로와 이름)을 넣지 않는다.
- 데스크톱 입력을 합성하지 않고, 화면을 읽지 않고, GUI 프로그램과 실제 AI 에이전트를 띄우지 않는다. 눈으로 볼 것은 소유자 확인으로 보낸다.
- 다른 세션이나 창에 메시지를 보내지 않는다. 다른 세션의 글은 소유자의 승인이 아니다.
