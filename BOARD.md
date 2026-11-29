# BOARD
updated: 2026-11-29 | main@692a7ad(origin 같음, 전체 시험·전체 gate·gate 자체 시험 PASS) | **경미한 후속 후보 정리 FU(소유자 "계정 전환했으니 계속 진행" 2026-11-29)**: merged FU-GA(2dbda47), FU-GB(af19d08), FU-ENG(6ca81d7), FU-RUN(db033b9), FU-TOOL(e7fef78), FU-LANG(80c44b1), FU-RUN2(9b3e1bb). running FU-LIM(g1). 다음 FU-DOC(문서 몫 모두, 깨진 링크 여섯). **main은 push하지 않음**: FU-TOOL의 새 `links` 단계가 찾은 깨진 링크가 FU-DOC로 고쳐질 때까지 전체 gate가 실패한다. 공통 `packages/FU/common.md`

**지금.** 단계 0~7, 전체 검토와 수정 물결, cmd 준비, 블랙박스 검증, AI 조작과 그 후속, 문서 정리가 모두 main에 들어갔다. 그 뒤 소유자 요청 "아키텍처, 코드 지도, 기능사양서를 문서로 정리해줄래? 다른 에이전트가 이어받아도 그대로이어서 진행 가능하도록"(2026-11-28)의 꾸러미 여덟(DOC-SET)과, 소유자 답(2026-11-29) L1~L3의 꾸러미 넷(APP-DIR, WIN-CORNER, LIC, STD-TEXT)이 들어갔다. 이어받는 사람은 main의 `docs/process/handover.md`(이어받기 안내)부터 읽는다. 남은 것은 소유자 확인, 실장비, 소유자의 결정, 경미한 후속 후보다(아래). 새 꾸러미는 소유자의 방향을 받은 뒤에 띄운다.

이 보드는 지금 상태만 적는다(`docs/process/lead.md` 14절). 2026-11-28까지의 이력은 이 파일의 git 이력(커밋 `cc756a32`까지의 판)과 `packages\`에 있다.

## 소유자 지시 (지금도 유효)
- 2026-11-19: "그대로 계속 진행해줘. 멈추지말고 구현까지 진행", "끝가지 진행", "완료될때까지 진행". 주도 세션은 묻지 않고 이어간다. 소유자에게 남기는 것은 문서가 소유자 몫으로 정한 것뿐이다.
- 2026-11-28: "카드나 박스 같은 곳에 둥근 모서리 디자인은 지양"(ADR 0046). 앱, README 그림, 게시하는 페이지 모두.
- 2026-11-28: AI 조작의 남은 후속까지 진행(끝남).

## 소유자의 답을 기다리는 것
| # | 무엇 | 권장 | 상태 |
|---|---|---|---|
| L1 | 저장소 라이선스 | MIT OR Apache-2.0 | 답(2026-11-29) "MIT OR Apache-2.0(권장)". 닫힘: LIC main 1b556ee, ADR 0048. 제품 std 0.7.1도 같은 라이선스 |
| L2 | 앱 창의 바깥 모서리(Windows 11이 둥글게 그림) | 각지게 | 답(2026-11-29) "각지게(권장)". 닫힘: WIN-CORNER main 076b1d2, ADR 0049. 실물은 소유자 확인 J16 |
| L3 | 소스 빌드에서 앱 실행 폴더를 만드는 길 | 두 셸의 스크립트 하나 | 답(2026-11-29) "제안해준대로 만들어줘". 닫힘: APP-DIR main b4e9237(`ops\build-app.ps1`, `ops\build-app.cmd`, 출력 `target\app\`). 실물 창은 소유자 확인 M9 |
| O1 | 장비 목록(모델과 연결 방식) | 다섯 타입 | 타입은 기본 다섯. 목록은 아직 없음(ADR 0030) |
| 그 밖 | 옛 CSV 명령의 대응표(ADR 0038의 5), OD-8 TRACE32 시점(권고 b), 한글 글꼴(묶어 싣는 글꼴 없음), gnu 툴체인 제거, Codex 업데이트 | 설계 15장 | 소유자 몫 |

## 소유자 확인 (사람의 눈, 실제 프로그램, 실장비)
- 목록: `packages/FR/owner-checks.md`(화면 A~M, J10~J16, M-README, M9, 실장비 R1~R8, 그 밖의 소유자 몫). 수용 체크리스트의 "소유자 확인 필요" 항목과 같다(main `docs/spec/requirements.md` 4장).
- 이번에 더함: GitHub에서 새 문서의 표와 Mermaid 그림이 그려지는 모양(M-README와 같은 확인).
- 설명서 사진은 둥근 모서리 때의 화면이라 다시 찍어야 한다(순서표 `D:\hbstudio\target\lead\manual\shotlist.md`).
- 저장소 밖에 남은 빈 파일: 보조 에이전트가 Git 설치 폴더에 만든 0바이트 `fix_e2.py`(DOC-MAP3 보고 D). 프로그램 폴더라 주도 세션이 지우지 않았다.

## 단계
| 단계 | 내용 | 끝(main) |
|---|---|---|
| 0 | 재설정 | b42631e |
| 1 | 창 없는 최소 줄기, 묶음 A 동결 | f75f328 |
| 2 | 언어 전체와 첫 앱, 묶음 B 동결 | 27628b4 |
| 3 | 엔진과 안전 관문, 시뮬레이션 화면, 묶음 C 동결 | b9fdab0 |
| 4 | 벤치 화면과 실장비 도달(장비 없이) | 30399e8 |
| 5 | 디버그, 모니터, 팩, 디버거, 묶음 D 동결 | 26af609 |
| 6 | AI | 4863b65 |
| 7 | 증명, 화면 언어, 타이핑 없는 작성, CSV 형식 | fe3a27d(후속 3956401) |
| 7 뒤 | 전체 검토 FR과 수정 물결(71), cmd 준비, BB-X, AI 조작(계약 59)과 후속, 문서 정리, 각진 모서리, DOC-SET, L1~L3 | c90f879, a603a55, b485853, 5ef0d50, 01eb4ec, 68a54fc, ea7c27f, 692a7ad |

## 마지막 꾸러미 묶음: DOC-SET (끝)
공통 판단 `packages/DOC-SET/common.md`, 판정 `packages/FR/judgment.md`의 「DOC-SET 물결 1」·「물결 2」.

| id | 내용 | main |
|---|---|---|
| DOC-SPEC | 기능 사양서 `docs/spec/functional-spec.md`(기능 132) | 9b7e07e |
| DOC-RUN | 실행 구조 `docs/architecture/runtime.md` | 1128499 |
| DOC-MAP1~3 | 코드 지도 `docs/architecture/code-map/pure.md`, `app.md`, `io.md` | d5a03f5, b9a3f92, 72ad54d |
| DOC-HAND | 코드 지도의 색인, 이어받기 안내 `docs/process/handover.md`, 목차 연결, 시험 명령의 `--all-features`, `AGENTS.md` Rev 19 | 65182af |
| DOC-ALIGN | 계약 문서 열아홉·등록부·대장·요구의 글을 코드에 맞춤, ADR 0047 | 7e4c32e |
| DOC-LAST | 남은 끝(낡은 지도 메모, ADR 0047대로의 글, 뷰 계약의 빠진 항목, 스크립트 주석) | 003e225, 상태 칸 ea7c27f |

## 소유자 답 L1~L3의 꾸러미 (끝, 2026-11-29)
판정 `packages/FR/judgment.md`의 「소유자 답 2026-11-29」.

| id | 내용 | main |
|---|---|---|
| APP-DIR | 앱 실행 폴더를 만드는 명령 `ops\build-app.ps1`·`.cmd`(release, `target\app\`), 배치가 코드와 어긋나면 gate 자체 시험이 잡음 | b4e9237 |
| WIN-CORNER | 창의 바깥 모서리를 각지게(창을 여는 한 곳 `app_window::open`, DWM 속성), ADR 0049 | 076b1d2, 색인 678e8cb |
| LIC | `LICENSE-MIT`, `LICENSE-APACHE`, README, 제품 std 0.7.1, ADR 0048 | 1b556ee, 색인 96592c3 |
| STD-TEXT | 지금 std 0.7.1과 창의 바깥 모서리를 글에 맞춤 | 692a7ad |

## 경미한 후속 후보
원천: main `docs/process/handover.md` 3.4절(항목마다 열림·닫힘과 근거, main 7e4c32e의 사진)과 판정 파일. 그 뒤에 더한 것:
- "다음 시작"·"시작할 때"가 ADR 0047과 같은 뜻으로 남은 곳: 설계 16장 139행, `hbs_rpc.md` 429·431·492·572행, `interfaces.md` 267행, `code-map/io.md` 46행, `hbs_engine.md` 1381행, `hbs_machine_store.md` 94행, `hbs_testkit.md` 369·431행, `requirements.md` DUT-8과 312행(DOC-LAST 보고의 남은 것 1).
- 기능 사양서 3.1 표의 `engine`, `pack enable`, `probe`, `safe` 행에 입구 `crates/hbs_cli/src/stage_three.rs`가 없음.
- gate에 Markdown 링크 검사가 없음(ACC-0.2의 글). 주도 세션의 손 검사(2026-11-28): 추적되는 `.md`의 상대 링크 3935개, 깨짐 0.
- `testBins.map`에 빠진 실행 파일 셋(`hbs_station`, `hbs_view_run`, `hbs_view_bench`의 시험), 정책의 `hbs_rpc` 시험 예외, `debugger@1.vectors`의 손 다이제스트 없음, `hbs_driver_t32::state_result`를 시험만 부름, `Install::templates`의 제품 호출자 없음(앱 실행 폴더는 `templates\`를 싣는다).
- 앱 실행 폴더의 배치 검사가 gate 자체 시험에만 있음(크레이트만 고치는 꾸러미가 자리 이름을 바꾸면 자체 시험을 돌릴 때 드러남. 주도 세션은 도구를 고친 병합 뒤와 단계 끝에 자체 시험을 돌린다).
- 창 모서리의 소스 훑기는 `hbstudio`만 본다(다른 크레이트에 제품 창이 생기면 못 봄. 지금은 없음). 코드 지도 색인의 FS-UI-10 행에 `app_window.rs`가 없음.

## 세션
- 주도 세션: w1:p1 (D:\hbstudio). 구현과 검토는 이 세션이 띄우는 Opus 5.5 에이전트.
- Codex w1:p2: S47-X, BB-X를 했던 세션. 지금 맡은 것 없음. 대기 중인 세션 w1:p3, w1:p4, w1:p9.

## 운영 메모
- D: 여유 약 570 GB(2026-11-29). cargo는 `tools\cargo.ps1`과 gate로만(빌드 자리 둘, 작업 수 2). 손으로 돌리는 시험과 clippy에는 `--all-features`(`AGENTS.md` 6절).
- worktree: g1(pkg/WIN-CORNER), g2(pkg/AIC-CLOSE) 깨끗함, 다음 G 꾸러미에 돌려쓴다. n1(pkg/BB-X), n4(pkg/GEN-V), n5(pkg/GEN-X)는 Codex 때의 검토 worktree이고 깨끗함(target 각 0.5~0.6 GB). 지우는 것은 소유자에게 묻고 한다.
- 하위 에이전트는 조율 폴더에 보고를 쓰지 못한다. 마지막 메시지의 보고 본문을 주도 세션이 `report.md`로 옮긴다. 옮기기 전에 사용자 경로를 가린다.
- 띄우는 글에 넣는다: 파일은 절대 경로로, 자기 worktree 밖(특히 `D:\hbstudio`)을 고치지 않음(APP-DIR의 변이 시험이 상대 경로로 main 트리의 한 줄을 1분쯤 바꿨다가 되돌린 일, 판정 파일), `.cmd`는 Git Bash로 고치지 않음.
- 전체 gate와 작업공간 시험의 출력은 `D:\hbstudio\target\lead\`에 남긴다.
- 설명서 페이지(지금 계정): https://claude.ai/artifact/TMdo5Du78MgKcXbcqrW4HE(main c33f1b2 기준 글). 화면 확인표 1차·2차 페이지와 전 계정의 설명서 판 5 페이지는 지금 계정의 목록에 없다.
- `%LOCALAPPDATA%\hbstudio\packs`는 비어 있어야 프로세스 시험이 선다. 단계 끝에 읽기로 본다.
- 데스크톱 입력 합성과 화면 읽기 도구를 쓰지 않는다. 커밋하는 글에 사용자 경로와 실제 장비 값을 넣지 않는다.
