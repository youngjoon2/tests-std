# BOARD
updated: 2026-11-28 | main@ffaca1b(origin 같음, 전체 gate PASS) | **3단계 끝**(main b9fdab0). **4단계 끝**(main 30399e8, ACC-4.1·4.2 자동 시험으로 확인, 4.3 실장비 미검증, 4.4·4.5 소유자 확인 필요). **5단계 끝**(main 26af609, 묶음 D 동결, ACC-5.1·5.3 확인, 5.2 실장비 미검증, 5.4 실제 Python 소유자 확인 필요, 5.5 동결, 5.6 소유자 확인 필요). **6단계 끝**(main 4863b65, 수정 회차 끝 d793800, `-StageEnd` gate PASS, 판정 82~87. ACC-6.1~6.5 자동 시험으로 확인, 6.1의 실제 에이전트 로그인과 MCP 상속·6.6 화면은 소유자 확인 필요: 확인표 `packages\S47-X\check-6.md`). **7단계 끝**(main fe3a27d 병합, 수정 회차 끝 da58762, 판정 91·92, `-StageEnd` gate PASS, 시나리오 s1_boot와 `hbs export` 통과, release 측정 R1~R5 모두 목표 안). 후속 다섯 모두 병합(판정 93·94): 두 번째 Stop(디버그와 일반 실행, 디버그 띠의 꺼짐), 화면 언어 마감(ACC-7.5 자동 시험으로 확인). **지금(소유자 지시 2026-11-25, 판정 95·96): 전체 검토 FR 끝, 수정 물결 1 running.** 검토 일곱(Codex 26건, Claude 195건, 결과 `packages/FR-X/review.md`, `packages/FR-C/review-<렌즈>.md`), 같은 트리의 `-StageEnd` gate PASS. 판정은 `packages/FR/judgment.md`(계약 판단 D-1~D-18, 실장비 보류 넷, 소유자에게 묻는 제안 네 묶음), 공통 규칙 `packages/FR/fix-common.md`. 물결 1: FX-ENG1 merged(main f65dbac, D-1은 물결 2의 FX-STOP으로), FX-UI2 merged(a124294), FX-UI1 merged(f49d9bc), FX-PLAN merged(4a8258f), FX-D6 merged(7a4738e, push함), FX-CLI merged(63d7d9b), FX-MRG merged(d644c1e, push함). 물결 1 끝. 물결 2·3: FX-UI2b ~ FX-CONF, FX-DOC2(1ee682d), FX-START(b506229, 별도 검토), FX-AI2(0ede7cf), FX-ASK1(2e8d116, 별도 검토), FX-CREDIT(8914bce), FX-MEAS2(b29ffa5), FX-PAUSE(6ee97c4), FX-HALTCLK(d0b53a2), FX-SAFE2(ba225d8), FX-LIVE(7414fa5, 별도 검토, 수정 회차 1·2), FX-SAFE3(ae7a2dd), FX-DOC3(0e972f4, 문서 2차 2부), FX-ASK2(7e221ca, 별도 검토 PASS), FX-DOC4(a5e720f), FX-ASK3(c33f1b2), FX-DOC5(c90f879) 모두 merged. **수정 물결 끝(2026-11-26): 꾸러미 71개 모두 병합, main c90f879 전체 시험·전체 gate PASS, push.** **소유자 지시(2026-11-27, 말 그대로): "powershell 뿐만아니라 powershell을 못쓰고 cmd만 쓸수있는 환경에서도 빌드및 환경세팅 가능하도록 해줘."** → 꾸러미 ENV-CMD merged(main a603a55, 판정 파일의 「ENV-CMD」, ADR 0044, `AGENTS.md` Rev 17): `ops\setup.cmd`(확인, `apply`), `ops\env.cmd`, `tools\cargo.cmd`(PowerShell 쪽과 같은 두 빌드 자리), `.cmd`의 ASCII·CRLF gate 규칙. 핵심 gate·자체 시험 347건·전체 gate PASS. PowerShell 폴더를 뺀 PATH의 cmd.exe에서 앱·엔진·시뮬레이터·드라이버 셋의 release 빌드 7분 30초, 종료 0. gate·자체 시험·`worktree.ps1`은 PowerShell에 남는다. cmd만 있는 PC의 `setup.cmd apply`는 소유자 확인 몫(owner-checks 3절). n1 지움. 후속 후보: 소스 빌드로 앱 실행 폴더(곁의 `hbs.exe`, `hbs-sim.exe`, 드라이버, `packs`)를 만드는 길(두 셸). **소유자 요청(2026-11-27, 말 그대로): "codex 세션에 블랙박스 독립 검증 (기능검증) 및 리뷰 진행해줄래?"** → BB-X 끝(Codex w1:p2 `bb-x`, worktree n1 `pkg/BB-X` at a603a55, 지시 `packages/BB/brief.md`, 검토 `packages/BB-X/review.md`: 수정 필요, 지적 10, 명령줄 155회 실행). 판정은 판정 파일 「BB-X」(10건 모두 사실 확인, 받음. BB-X-2는 주요, BB-X-7은 경미로 조정). 수정: BB-FN merged(main fd78b2d), BB-FG merged(main 5b70561, 별도 검토 PASS 경미 셋). 둘 다 전체 시험·전체 gate PASS, push. BB-DOC merged(main b485853). **소유자 요구(2026-11-27): AI 에이전트가 앱의 주요 동작(환경 세팅, TC 수행 등)을 직접 조작.** 소유자의 답: 범위는 벤치 실행까지(무장 확인 창은 매번 사람), 승인은 바꾸거나 실행할 때만이고 설정으로 승인 없이 진행 가능, 파일 변경은 검토 유지. → 계약 꾸러미 AIC-C merged(main e50fbff, 별도 검토 수정 필요 → 수정 회차 1, 판정 파일 「AIC-C」): ADR 0045, 계약 59(새 크레이트 `hbs_control_mcp`, 동작 서른다섯), 설정 11, 손 기준 `fixtures/s10/control/`, `AGENTS.md` Rev 18. AI 벤치 실행마다 사람의 확인(무장 대화상자나 벤치 실행 확인), AI는 사람이 수락했거나 쓴 내용으로만 실행. 구현 계획 `packages/AIC-C/plan.md`(꾸러미 일곱, 물결 넷). 물결 1 merged: AIC-S(main 66d90f1, 설정 11), AIC-W(main 79b9e61, 코덱, 수정 회차 1로 계약의 빈 곳 넷을 닫음). 물결 2: AIC-V merged(main 70a41fb, 조작 카드와 낱말, 수정 회차 1로 기준을 79b9e61로 옮기고 조립의 팔 둘). AIC-M merged(main aea15b4, 조작 서버와 파이프, 별도 검토 PASS, 경미 셋). 물결 3: AIC-R merged(main 2330655, 별도 검토 PASS), AIC-M2 merged(de62094), AIC-R2 merged(08eb3ac). AIC-A merged(main 0bfa3cd, 수정 회차 1로 새 파일의 제안까지). AIC-P merged(main 15fa57c, 회차 넷: 막힘 둘을 다시 내보내기로 풂, 시험 채움, 별도 검토 수정 필요(주요 다섯, F3 안전: 시뮬레이션 조작이 확인 없는 벤치 실행이 되는 길) → 수정 회차, 주도 세션이 F3 차이를 읽음). AIC-F merged(main 45b9cc5, 수정 회차 둘: 사실 열둘 모두 사람 화면의 같은 값, 같은 길 시험, bench_connect·bench_discover의 끝 고침). AIC-DOC merged(main 5ef0d50, 설명서 새 장 「AI에게 앱 조작 시키기」). **AI 조작 끝(2026-11-28): 꾸러미 열둘 모두 병합, 계약 59 구현 병합, ACC-7.8~7.16 자동 시험으로 확인(7.11 실물 창·7.14 실제 에이전트 왕복은 소유자 확인 필요).** 소유자 확인: owner-checks J10~J13과 3절의 「AI 조작의 실제 에이전트 확인」. **소유자 답(2026-11-28, "남은 후속까지 진행"): AI 조작의 경미한 후속을 꾸러미로.** 물결 1 merged: AIC-CLI(main 8e451db, `hbs export`가 stderr에 시작한 쪽을 알림. `hbs show`라는 명령은 없어 `hbs export`로 읽음), AIC-STALE(6674db0, 새 파일 제안 행의 낡음과 다시 분석, 본 분석으로만 수락, `wire-fields.txt`의 `documents_outside`·`stops_at`), AIC-TGL(f2c5b15, 키트의 토글, 설정 11과 무장 대화상자의 승인 표시, 설정 11 줄의 낱말. 인수 gate에서 STALE의 정책 변경과 기준이 어긋나 주도 세션이 main을 합침). 작업공간 시험·전체 gate PASS, push. 물결 2: AIC-DOC2 merged(main ffaca1b, 설명서·`ux.md`·`hbs_ui` NOTICE), AIC-CLOSE running(g2, 채널을 가져가지 않는 닫기, 별도 검토). **소유자 요청(2026-11-28, 말 그대로): "추가적으로 문서 정리해주고 메인 화면에 슬 readme.md 작성해줘. 영어로 작성해두고 한국어도 전환가능하도록 해줘. 다른 깃허브 프로젝트 참고해서 예쁘고 센스있게 작성해줘"** → DOC-HOME merged(main 196cc4f, 뿌리 `README.md`·`README.ko.md`, `docs/README.md`·`docs/README.ko.md`, 설계 목차의 낡은 문장. 깨진 상대 링크는 없음을 주도 세션이 훑어 확인. 라이선스 파일 없음: 지어 쓰지 않음). 전체 gate PASS, push. 그 보고가 찾은 낡은 상태 문장은 DOC-TIDY running(n2). **소유자 지시(2026-11-28, 말 그대로): "카드나 박스 같은 곳에 둥근 모서리 디자인은 지양하면 좋겠어. ai 느낌이 많이 나고 올드해보려"** → UI-CORNER running(g1, 앱의 모든 상자의 모서리를 각지게, 토글의 손잡이도, ADR 0046, ux 9 [요구]). README 그림은 DOC-HOME이 이미 각지게 함. 소유자 확인 목록: `packages/FR/owner-checks.md`(화면 A~M, 실장비 R1~R8, 그 밖의 소유자 몫). 설명서 페이지(지금 계정): https://claude.ai/artifact/TMdo5Du78MgKcXbcqrW4HE(43장, main c33f1b2 기준 글, c90f879의 `docs/manual/README.md`). 전 계정의 판 5 페이지(AyRzHjaemdeTVMwX6ua6Ab)는 지금 계정의 목록에 없다. 후속 후보(경미, 판정 파일): 적합성 실패 글의 두 언어, 닫힌 벤치 연결의 머리 끝 낱말, 값 없는 읽기의 원인 낱말, 판정 줄의 경계(기록 판 4), 실제 속도에서 구독 기다림의 항목을 제때 보이기, step 범위 수락 뒤 이어 쓰기, 판 2의 `evidence_file` 열, 값의 글이 두 뷰에 있음, 실행 패널의 벤치 값 검증 수준, 설계 6장 186행의 벤치 몫. **범용성 검토 GEN 끝(판정 98·99)**: 47건, 판정 `packages/FR/judgment.md` 8절(D-19~D-28), 물결 2에 FX-GEN(멀티 프로필, 테스트용 프로필의 회귀 fixture). 소유자의 답(2026-11-26, "권장대로진행"): 운영자 확인 줄(GEN-R-21)과 AI 다음 요청이 앞 턴의 사본 위에서 일함(FX-UI2 요청 5)을 넣는다 → FX-ASK1·FX-ASK2·FX-AI2, ADR 0043. 물결 2(FX-ENG2, FX-UI1b, FX-UI2b, zip 문서 정리와 ADR)와 물결 3(설계에 있으나 없는 기능, 소유자가 "권장대로 진행"으로 받아들인 제안: 판정 97)은 그 뒤. 후속 후보(경미): 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어, 감지 장치가 보지 않는 꼴(`.korean` 칸 단독, 다른 크레이트 `Display`), 화면에 아직 안 그려지는 `InputLimitExceeded`·`WireError`의 한국어 `Display`. **소유자 지시(2026-11-24)**: (1) 영어·한국어 전환(기본 영어)과 명령을 치지 않는 작성 → ADR 0037, 판정 84. (2) TC 파일을 `.hbt`와 옛 CSV 형식으로 토글해서 보고, 두 형식을 가져오고·변환하고·내보낸다 → 네 물음에 모두 권장안으로 답함, ADR 0038, 판정 88(CSV는 보기·변환·입출력만, 옮길 수 없으면 이유와 함께 거부, 옛 명령은 팩의 대응표로만, 7단계에 넣음). 주도 세션 몫(7단계 병합 점검)은 모두 끝났다: `tools`의 legacy 예외 제거(판정 85.3, Instruction-Rev 16), release 측정, 원격 태그 `pre-pivot` 확인(origin c23938e), 상태 칸, 설명서. 사용자 설명서: main `docs/manual/README.md`(3956401, 7단계 끝 판 36장. 소유자 요청 2026-11-25 "가독성 개선, 자연스럽고 한국인들이 이해하기 쉽게 재작성"으로 합니다체로 다시 씀), 페이지 https://claude.ai/artifact/AyRzHjaemdeTVMwX6ua6Ab(판 5, 3956401). 남은 사진 16자리는 소유자의 원격 데스크톱 접속 뒤(순서표 `D:\hbstudio\target\lead\manual\shotlist.md`). 화면 확인표 1차·2차 페이지(3KMj4qc…, P7avoQS…)는 지금 계정의 목록에 없다(2026-11-24 읽기 실패). 남은 소유자 몫: 확인표 1차·2차, 화면 확인 ACC-4.5·5.6·6.6, 실제 Python(ACC-5.4), 실제 에이전트 로그인(ACC-6.1), O1 장비 목록, 옛 CSV 명령의 대응표(장비 팩 쪽, ADR 0038의 5), std 팩 라이선스, OD-8 TRACE32 시점(권고 b), gnu 툴체인 제거, Codex 업데이트(건너뜀)

**지금.** 소유자가 절차를 가볍게 하고 3단계까지 먼저 완성하기로 정했다(ADR 0026). 1단계가 끝났다(f75f328). **2단계가 끝났다**(2026-11-22, main 27628b4): 언어 전체, `hbs fmt`·`check`·`plan`·`run --simulated`, 시뮬레이터와 묶음 B, 첫 실행 가능한 앱(폴더 열기, 탐색, 문서 탭과 편집·저장, 언어 도움과 진단, 개요, 파일 찾기, 설정 창, 세션 복원). 단계 전체 검토(S2-R)와 수정, `-StageEnd` gate, release 실행(`s1_boot`, 설계 14장 `boot.hbt`가 종료 0), 묶음 B 동결(S2-BF, 한계 열은 `hbs_wire.md` 14.1), ACC-2.x(2.9만 소유자). 소유자 화면 확인표 1차는 페이지로 냈다(https://claude.ai/artifact/3KMj4qcXkBAooecBMVmqsV, 답은 그 페이지에 남고 주도 세션이 읽는다). 소유자 요청의 3~7단계 문서는 설계 16장이다. 다음은 3단계 계약 계획(ADR 0030: 장비 없이 가상 환경으로 검증).

**소유자 지시(2026-11-19 밤, 말 그대로).** "그대로 계속 진행해줘. 멈추지말고 구현까지 진행", "끝가지 진행", "완료될때까지 진행". 주도 세션은 묻지 않고 단계를 이어간다. 소유자에게 남기는 것은 문서가 소유자 몫으로 정한 것뿐이다.

**소유자 요청(2026-11-21, 말 그대로).** "2단계 완료 후에 3단계부터 완료까지 기능,유즈케이스 , 구현 계획을 문서로 정리해줘". 2단계를 닫은 뒤 3~7단계의 기능, 사용 사례, 구현 계획을 한 문서로 쓴다(설계 12장, 2단계 끝 목록의 "3단계로 넘기는 것", ADR 0030의 장비 없는 검증을 입력으로). 3단계 계약 계획의 앞에 둔다.

구현이 따르는 설계는 main의 `docs\design\`이다. 절차는 `docs\process\lead.md`다. 옛 보드는 `notes\BOARD-pre-pivot.md`, 옛 작업 기록은 `tasks\`다.

## 확정된 결정
- D1 이름은 hbstudio와 `hbs_` 유지. 옛 실행 도구의 이름은 제품, 코드, 문서에서 없앤다.
- D2 스크립트 형식은 들여쓰기 DSL `.hbt`(설계 6장). 옛 CSV 호환은 요구가 아니다.
- D3 주도 세션 하나가 구현한다: 설계와 판단은 Fable 5.2, 구현과 검토는 Opus 5.5 에이전트. 빌드 자리는 둘, 검증은 전부 자동.
- D4 옛 설계의 작업은 닫았다. 태그 `pre-pivot`(c23938e), `pre-pivot-T122`, `pre-pivot-T123`, `pre-pivot-T124`.
- D5 화면과 Rust는 Zed를 따른다.

## 사용자에게 여쭌 것
| # | 무엇 | 권장 | 답 |
|---|---|---|---|
| O1 | 가진 장비의 모델과 연결 방식(전원 장치, 릴레이 모듈, 디버거, CAN) | 다섯 타입(supply, relay, debugger, console, can) | 타입은 기본 다섯으로 간다. 지금 실장비가 없다(2026-11-21, 소유자의 말 그대로: "3단계까지 진행하는데 당장 실장비는없어서 구현후에 최대한 가상환경으로 검증진행"). 3단계는 장비 없이 가상 환경으로 검증하고, 장비 목록과 읽기 전용 탐침은 4단계 전으로 옮겼다(ADR 0030) |
| O8 | 옛 작업 폴더의 빌드 산출물 삭제 | `pre-pivot` 태그 뒤 삭제 | 답 받음(2026-11-19 저녁). 소유자의 말 그대로: "앞으로 계획에 필요한거아니면 없애도돼". 옛 worktree 다섯 곳의 `target`만 지웠다. D: 여유 118 → 632 GB |
| O2~O7, O9 | 설계 15장 | 권장값 | 답이 없으면 권장값으로 간다 |

## 단계
| 단계 | 내용 | 상태 |
|---|---|---|
| 0 | 재설정: 저장소 재편, 새 문서와 규칙, gate와 도구 | 끝(2026-11-19, main b42631e. ACC-0.1~0.5 닫힘) |
| 1 | 창 없는 최소 줄기(`hbs run --simulated`, supply 한 타입) | 끝(2026-11-21, f75f328). ACC-1.1~1.10 자동 시험으로 확인, 묶음 A 동결 |
| 2 | 언어 전체와 첫 실행 가능한 앱 | 끝(2026-11-22, main 27628b4). 묶음 B 동결. 확인표 1차는 소유자 몫 |
| 3 | 엔진 완성과 안전 관문, 시뮬레이션 실행 화면 | 끝(2026-11-23, main b9fdab0). 묶음 C 동결 기록과 코드 정리는 S47-X의 첫 몫. 확인표 2차와 읽기 전용 탐침은 소유자 몫 |
| 4 | 벤치 화면과 실장비 도달 | 끝(2026-11-24, main 30399e8). S47-X |
| 5 | 디버그, 모니터, 팩, 디버거 | 끝(2026-11-24, main 26af609). 묶음 D 동결. S47-X |
| 6 | AI | 끝(2026-11-24, main 4863b65). S47-X |
| 7 | 증명과 `legacy\` 제거, 화면 언어 마감, 타이핑 없는 작성 끝, CSV 형식(ADR 0038) | 끝(2026-11-25, main fe3a27d, 판정 91·92). 후속 다섯 병합(판정 93·94), 마지막 main 3956401 |
| 7 뒤 | 전체 검토와 검증 FR(판정 95, 끝), 수정 물결 1~3(판정 96) | 물결 1 running |

## 1단계 꾸러미 (끝)

1단계는 2026-11-21에 끝났다(main `f75f328`): 계약 21개(13~21, 43~47 등)와 크레이트 19개, 단계 끝 gate(`-StageEnd`)와 실제 시뮬레이터 시나리오 통과, 묶음 A와 기록 핵심 동결, ACC-1.1~1.10 자동 시험으로 확인. 단계 전체 검토(S1-R)의 결함은 S1-F3, S1-G5로 고쳤다. 꾸러미마다의 기록은 `packages\S1-*`, 결정은 `S1-C\decisions.md` 1~21절, `S1-CG\decisions.md` 1~12절, `S1-R\decisions.md`.

## 2단계 꾸러미

| id | 내용 | 차선, worktree | 상태 | 다음 |
|---|---|---|---|---|
| S2-C, S2-CG | 2단계 계약 계획(N 152 KB, G 213 KB)과 주도 세션의 결정 | - | 계획 확정, 결정 1~5절 | ADR 0028 |
| S2-D1, S2-Z1 | 2단계 앞 문서 꾸러미(ADR 0028 승인), Zed 참고서의 2단계 절 여섯 | N(문서) | merged(f6e7580, a2540ec) | S2-D2(Zed와 다른 곳을 `ux.md`에, S2-CGa 뒤) |
| S2-C1 | N 계약 1부: 계약 14·13 넓힘, 29a, 22와 말뭉치, 비계와 넘김 | N | merged(cda3a85, 검토 수정 필요 → 수정 회차 bd973a6) | 판정은 `S2-C\decisions.md` 9~13절 |
| S2-CGa | G 계약: 계약 28의 키트 몫과 48(셸). 확인할 것 4, 7, 8, 9 | G | merged(559800d) | 요청의 판정은 `S2-CG\decisions.md` 8절 |
| S2-CGa2 | 키트 계약 변경: 트리의 행 원천(OD-46 (b)), 구문 색 토큰 여섯과 값 행, 단계 표지의 고정 풀기 | G | merged(2b5456e) | 판정은 `S2-CG\decisions.md` 10절 |
| S2-G1 | G 물결 1: 편집기의 장식, 완성·빠른 수정 메뉴, 진단 동작, 탭 다시 누름 | G | merged(5013299) | 판정은 `S2-CG\decisions.md` 12절 |
| S2-G1b | 키트 계약 변경: 조합을 확정한 글의 완성 묻기, 28절 문서 정리 | G | merged(4775697) | 판정은 `S2-CG\decisions.md` 17절 |
| S2-D2 | 문서: `ux.md`의 Zed와 다른 점과 [출발점], 화면 확인표 1차의 목록, `interfaces.md` 4.4·4.10, 설정 키의 이름, 설계 10장 | G | merged(150922b) | 판정은 `S2-CG\decisions.md` 18절 |
| S2-CGb2 | 계약 27 행 a2: `hbs_workspace` 1부 b의 표면, 줄 길이 한도(ADR 0029 승인) | G | merged(06b58c9) | 판정은 `S2-CG\decisions.md` 21절. 다음은 S2-G3b(S2-N8 뒤, 지시 써 둠) |
| S2-GM | 측정 예: 큰 문서의 타자와 넘기기 | G | merged(08480de) | 판정은 `S2-CG\decisions.md` 19절. GD-15·21은 릴리스 측정 뒤 |
| S2-G3 | G 물결 1: `hbs_workspace` 1부의 본문 | G | merged(ac50251) | 판정은 `S2-CG\decisions.md` 14절. 다음은 S2-CGb2(S2-C2 병합 뒤) |
| S2-G4 | G 물결 2: `hbs_shell` 파일 찾기, 창 닫기, 물음 | G | merged(4cc3f38) | 판정은 `S2-CG\decisions.md` 16절 |
| S2-CGb1 | 계약 27 행 a: `hbs_workspace` 1부의 표면, 확인할 것 2, 5, 6, 9, 10 | G | merged(cb1d856) | 판정은 `S2-CG\decisions.md` 11절. 다음은 S2-G3(지시 써 둠, g1이 비면) |
| S2-CGc1 | G 계약: 네 크레이트를 들임(`hbs_view_source` 1부, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio` 1부), 확인할 것 1, 3(OD-17 (a)) | G | merged(4452822) | 판정은 `S2-CG\decisions.md` 13절 |
| S2-G2 | G 물결 1: `hbs_view_source` 1부(원문 뷰의 본문, 바이트 시험) | G | merged(1614c26) | 판정은 `S2-CG\decisions.md` 15절 |
| S2-C2 | N 계약 2부: 행 d1~g(계약 23, 24, 29b·c, 26, 30). 타입 다섯 | N | merged(e667866, 별도 검토 수정 필요 → 수정 회차 33dbc98, main과 합친 트리에서) | 판정은 `S2-C\decisions.md` 23~26절 |
| S2-C2f | 수정: S2-C2 병합 뒤 `hbs_workspace`의 `TomlError::Syntax` 패턴 | G | merged(c21bde4), 전체 gate PASS | 판정은 `S2-C\decisions.md` 26절 |
| S2-C3 | N 계약 3부: 행 h1~j3(계약 25 전체, 29c~f, 기준 기록과 대화록) | N | merged(c5db1cd: 합친 트리 S2-C3m과 검토 수정 회차 r1~r3, 전체 gate PASS). wire-keys 스물(1220610) | 판정은 `S2-C\decisions.md` 29, 31, 34, 38~40절 |
| S2-N6, S2-N7 | 물결 2a: `hbs_catalog`, `hbs_bench` | N | merged(4fd511a, 281bbf5) | 판정은 `S2-C\decisions.md` 27, 28절 |
| S2-C4 | 계약 변경: 조각과 적재 문제의 파일 바이트, `debugger@1`의 `reset`, 앱 자리, 범위 패치의 규칙, `group_command`의 문서와 `Param`, 열거 낱말 우선 | N | merged(42c3c4e, 첫 실행 gate FAIL → 범위 넓힘 → 마무리 f0574a8) | 판정은 `S2-C\decisions.md` 30절 |
| S2-N8 | 물결 2b: `hbs_files`(사슬, 발견과 적재, 범위 패치, 이미지, import) | N | merged(c6f5515) | 판정은 `S2-C\decisions.md` 32절 |
| S2-G3b | G 물결 2: `hbs_workspace` 1부 b의 본문과 계약 변경 | G | merged(e02660d, 실행 넷: 측정 예의 1 MiB 줄과 FolderError 칸 때문에 범위를 두 번 넓힘) | 판정은 `S2-CG\decisions.md` 21, 22절 |
| S2-N9a | 물결 3a: `hbs_plan` 1부(결합) | N | merged(5127aaf) | 판정은 `S2-C\decisions.md` 35절. 그다음 S2-N9b(3b 뒤) |
| S2-N9b, S2-N11, S2-N12 | 물결 3b: `hbs_plan` 2부, `hbs_record` 접기, `hbs_wire` 묶음 B와 기록 B부 | N | merged(41d55e6, a40f4be, 5fb4090: S2-N12는 별도 검토와 main과 합친 수정 회차) | 판정은 `S2-C\decisions.md` 41~45절 |
| S2-N14, S2-CGb3 | 물결 4: `hbs_engine`(행 셋, 별도 검토, 수정 회차). G 계약 27 행 b | N, G | merged(7def0f3: 차단 F1 고침, 수정 회차 pkg/S2-N14m), S2-CGb3 merged(e0bfce4) | 판정은 `S2-C\decisions.md` 47, 49절 |
| S2-N16a, S2-N9c | 물결 4: `hbs_cli` 적재기와 `check`·`plan`. 후속: 사건 읽기의 `always` 정적 거부 | N | merged(94d86c4, 7bfcc7d) | 판정은 `S2-C\decisions.md` 49, 50절 |
| S2-N16b, S2-G11 | 물결 5: `hbs run`과 스트림(행 셋, 별도 검토, 수정 회차). G 물결 4: `hbs_workspace` 3부 | N, G | merged(f4f5eae, 8ad5922) | 판정은 `S2-C\decisions.md` 51절, `S2-CG\decisions.md` 32절 |
| S2-CX, S2-T | 전환: std 팩을 `packs/std`로(별도 검토 PASS). gate 변경 L-7 | N | merged(1b1b651, df7c2fc) | 판정은 `S2-C\decisions.md` 52, 53절 |
| S3-D0, S3-Z1, S3-C0, S3-CB, S3-N8, S3-CGa, S3-C4, S3-N8t, S3-GS, S3-CS | 3단계 0걸음, 걸음 1, 걸음 2의 앞: 문서, Zed 참고서, 비계(별도 검토 PASS), hbs_bench 규칙(별도 검토 PASS), unreachable!, 셸 계약(a0), 순수 모델 계약(t, d), 줄 비교 본문, 셸 본문, std 개정(0.3.0, 사용자 팩 자리, 재발행) | N, G g1·g2 | merged: S3-D0, S3-Z1, S3-C0(25df6b5), S3-CB(cb70307), S3-N8(3a26238), S3-CGa a0(877cc8d), S3-C4(dd35e93), S3-N8t(a3878cf), S3-GS(b2f3c86). S3-CS(9f8b5dc, 수정 회차, 판정 20·21절), S3-C4p(420037c), S3-C1 1부(ed33cd2, 별도 검토 수정 필요 → 수정 회차, 판정 27절). 그 뒤 전부 S3-X(Codex) | 계획 `S3-C\plan.md`, `S3-CG\plan.md`, 판정 `S3-C\decisions.md` 1~27절. 3단계 끝 목록: S3-D(문서 손질), 화면 확인표 2차의 [출발점], S3-R 렌즈 |
| S2-R, S2-D3, S2-GD, S2-RF-G, S2-RF-N, S2-N3f, S2-UX, S2-AN, S2-AG, S2-BF | 단계 전체 검토와 그 수정, 단계 끝 손질, ACC 시험 틈, 묶음 B 동결 | N, G | 모두 merged(마지막 S2-BF a3503a5). 단계 끝 gate 27628b4 | 판정 `S2-R\decisions.md`, `S2-C\decisions.md` 54~57절, `S2-CG\decisions.md` 33~36절 |
| S2-N1f, S2-N13, S2-CGc2, S2-G8 | 수정: `hbs_schema` 속성 시험. 물결 4 `hbs_run_store`. G 계약 행 c2. G 물결 3 `hbs_workspace` 2부 | N, G | merged: S2-N1f(8072add), S2-G8(4adfffc), S2-N13(d33de66). S2-CGc2(62dd804) | 판정은 `S2-C\decisions.md` 45, 46절, `S2-CG\decisions.md` 28, 29절 |
| S2-G9, S2-G10 | G 물결 3: `hbs_view_source` 2부, `hbstudio` 조립 2부 | G | merged(c2b6662, c56bf87) | 판정은 `S2-CG\decisions.md` 30, 31절. 그다음 S2-G11(S2-N16a 뒤) |
| S2-N15, S2-N15f | 물결 4: `hbs_simhost`(행 둘, 별도 검토 PASS). 후속: 사건 꺼내기, `device.safe`의 넘침, 경미 여섯 | N n1 | S2-N15 merged(adb6b5e). S2-N15f merged(7779a3b) | 판정은 `S2-C\decisions.md` 48절 |
| S2-N10 | 물결 3a: `hbs_sim`(계약 24의 쌍둥이 해석기와 모델 효과) | N | merged(1e94772) | 판정은 `S2-C\decisions.md` 33절. 그다음 S2-N14, S2-N15(3b 뒤) |
| S2-G5, S2-G6 | G 물결 2: 탐색 화면, 설정 창 | G | merged(1e8491f, a1b3841) | 판정은 `S2-CG\decisions.md` 23, 25절 |
| S2-G7 | G 물결 2(마지막): `hbstudio` 조립 1부, 첫 실행 가능한 앱 | G | merged(0acdb2d) | 판정은 `S2-CG\decisions.md` 26절. 다음 G는 S2-CGb3(S2-C3과 S2-N9b 뒤) |
| S2-N4a | 물결 1a: `hbs_script` 1부(문법 전체의 해석, 표지 없앰) | N | merged(54acab9) | 판정은 `S2-C\decisions.md` 16절 |
| S2-N4b | 물결 1b: `hbs_script` 2부(소유, 편집, 빠른 수정, 표준 표기) | N | merged(037a3bb) | 판정은 `S2-C\decisions.md` 19절 |
| S2-N5 | 물결 1c: `hbs fmt` | N | merged(2aa0684, 검토 수정 회차 포함) | 판정은 `S2-C\decisions.md` 21, 22절 |
| S2-N1 | 물결 1a: `hbs_schema`(단위 표, 온도, `with_units`, `bounds`) | N | merged(61b3063, 수정 회차 포함) | 판정은 `S2-C\decisions.md` 14, 15절 |
| S2-N3 | 물결 1a: `hbs_text` 줄 옮기기 | N | merged(a43b296, 문서 수정 회차 포함) | 판정은 `S2-C\decisions.md` 17절 |
| S2-N2 | 물결 1a: `hbs_rpc` 29a 본문 | N | merged(0781548, 검토 PASS, 경미 셋은 후속) | 판정은 `S2-C\decisions.md` 18절 |

후속 후보(2단계 입력, 결정 파일에 있음): 계약 50이 정할 것(abort의 안전화 차례, 명령줄 메시지의 한 줄 꼴, `sim.advance` 오류 답의 기록 낱말), 기록 길이의 상한(계약 25나 50), 안전 동사의 효과 검사(3단계 관문 앞), 계획이 DUT 역할의 `needs`를 봄(계약 25), 낱말 필드의 순서 비교 정적 검사(계약 25), 이미 활성인 탭을 누를 때 포커스(계약 48의 키트 변경), 팔레트 검색 칸의 거절을 보일 자리(2단계 조립), 저장 실패의 둘째 원인(계약 27, 결정됨: `leftover`), 코드만 근거인 동작의 시험(다음에 그 크레이트를 고치는 꾸러미). **3단계 안전 관문 목록에 더할 것**: 안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원)을 범위 끝과 실행 끝에 내리는 규칙(S2-C 결정 25, 34절). 원격 측정이 안전 연결의 받는 큐를 넘치게 하지 못한다는 보장 B8(`hbs_rpc`의 손실 허용 여유와 stderr 규칙까지, S2-C 결정 39절의 5). **3단계로 미룬 것**: 기록을 통째로 읽는 fold와 기록 길이(arch-3, 결정 34절의 11).

## 실측
- 빈 상태에서 작업공간 전체(크레이트 셋) clippy 1분 41초, 시험 빌드 1분 26초, `target` 5.1 GB. 그 뒤의 전체 gate는 1분 안쪽(2026-11-19, 작업 수 2).

## 세션
- 주도 세션: w1:p1 (D:\hbstudio).
- Codex w1:p2는 S47-X를 한다(2026-11-23에 3단계 세션을 닫고 새로 띄웠다, 소유자 지시 "맡기기전에 초기화 수행"). 5단계를 마치면 다시 초기화한다(소유자 지시 2026-11-24, ADR 0036). 진행은 `packages\S47-X\report.md`의 진행 표, 단계마다 `plan-<단계>.md`, `report-<단계>.md`. Codex w1:p4와 리뷰어 둘(w1:p3, w1:p9)은 대기. 업데이트 안내(0.167 → 0.171)는 건너뛰었다(설치는 소유자 몫).

## 운영 메모
- 2026-11-21: 수정 회차의 행 r3이 주간 사용 한도로 끊겼다. 소유자가 계정을 바꾼 뒤 같은 실행을 이어 돌린다(r1, r2는 캐시). 끊긴 시도가 남긴 커밋 안 된 문서 두 줄은 맞아서 r3이 이어 쓴다.
- 2026-11-20 01시쯤 Fable 사용 한도에 걸렸다(17시에 풀림). 소유자가 세션 모델을 Opus 5.5로 바꿨다. 그동안 설계 판단도 이 세션(Opus)이 하고, 모델을 지정하지 않은 에이전트도 Opus로 돈다.
- cargo는 `tools\cargo.ps1`과 gate로만 돌린다(빌드 자리 둘, 작업 수 2). D: 여유 562 GB, 여유 commit 메모리 40 GiB(2026-11-22). G worktree: g1(S47-X, Codex), g2(비었음, 주도 세션의 단계 끝 `-StageEnd` 확인용). N worktree 없음. 피벗 전 worktree 일곱은 지웠다.
- 이 PC의 `%LOCALAPPDATA%\hbstudio\packs`: S3-CS 뒤 `hbs.exe`가 읽는다. 비어 있어야 프로세스 시험이 선다(판정 19절의 5). 단계 끝에 읽기로 본다.
- 2026-11-21: S2-G3 병합 뒤 전체 gate가 tests에서 한 번 실패했고(다른 gate와 동시에 돌던 때), 같은 트리의 작업공간 시험과 다시 돌린 전체 gate는 통과했다. 실패한 시험은 남기지 못했다. 그 뒤로 전체 gate의 출력은 `D:\hbstudio\target\lead\`에 파일로 남긴다.
- 하위 에이전트가 조율 폴더에 보고서를 쓰지 못하는 때가 있다(실행 환경이 막는다). 그때는 에이전트의 마지막 메시지에 든 보고 본문을 주도 세션이 그대로 `report.md`로 저장한다.
- 데스크톱 입력 합성과 화면 읽기 도구를 쓰지 않는다. 커밋하는 글에 사용자 경로와 실제 장비 값을 넣지 않는다.
