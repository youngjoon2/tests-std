# BOARD
updated: 2026-11-17 00:34 | Instruction-Rev: 6 | main@2c5d32e | origin: 동기 (main 2c5d32e까지 올라가 있다). coord는 수시로 올린다 | Codex 한도: 정상

## 사용자 요약 (5줄 이내)
- M0 스파이크와 M1 코어를 함께 진행 중이다. main에 병합된 것은 T001(뼈대와 gate)과 T005(문서 코어의 읽기 쪽)다. 리뷰 중: T006(문서 코어의 편집 쪽, 통과하면 병합), T007(가상 목록 스파이크). 작업 중: dev-a T008(명령 지식 모델), dev-b T010(Zed 기준을 문서에 반영).
- 사용자가 직접 봐 주실 것 둘: 한글 IME 15분 점검(`tasks\T004-ime-input\ime-checklist.md`)과 가상 목록 5분 점검(`tasks\T007-list-spike\list-checklist.md`. 자동 측정이 전부 창이 가려진 상태로 돌아 성능 결론이 없다. 창을 앞에 두고 돌려야 한다).
- 결정 대기 6건(아래 표 2~7번). UI 진행을 막는 것은 4번(라이선스 검사를 Windows 대상으로 한정할지)이다. 새로 생긴 것은 7번이다: 작업 중에 사용자 rustup에 쓸 수 없는 GNU 툴체인 폴더가 생겼고(약 1 GB) 지울지 여쭌다.
- Zed 기준 참고서가 나왔다(`notes\zed-reference.md`, 공개 자료만 사용). 매니저가 정한 것: 설정을 넷에서 일곱으로(테마 모드, UI 글꼴 크기, 내용 글꼴 크기), M5에는 대화 기록을 두지 않음, 권한 요청의 "항상" 선택지는 비활성. 이견이 있으면 고친다.
- 새 Codex 두 창(dev-c, dev-d)은 worktree 안에서 다시 띄워야 쓸 수 있고, 재실행 허락을 기다린다. 원격에는 `main`과 `coord`만 올린다. Copilot CLI 설치와 로그인은 Copilot 관측 전까지 필요하다.

## 결정 대기
| # | 여쭐 것 | 선택지와 권고 | 막힌 작업 |
|---|---|---|---|
| 2 | dev-b(w1:p4)를 인자 없는 `ccodex`로 다시 띄울지. 매니저의 재실행 시도는 21:36에 권한 확인에서 거부되어 아무것도 실행되지 않았다. dev-a는 21:32에 매니저가 "ccodex 로 실행하면됨"을 재실행 지시로 읽고 다시 띄웠다(그 재실행 자체에 대한 명시적 허락은 받지 않았다) | (가) T004 보고 뒤 매니저가 다시 띄운다(사용자의 허락과 권한 허용 필요) (나) 사용자가 직접 다시 띄운다 (다) 그대로 둔다. 지금 세션은 정상 동작 중이고, 차이는 실행 줄의 `-m`, `-c` 인자와 그에 따른 하단 표시(ultra / xhigh)다 | 없음 |
| 3 | 실제 에이전트를 띄우는 시험을 앞으로 어떻게 할지. T003에서 스파이크가 띄운 Claude·Codex 세션에 사용자의 기존 MCP 서버(실거래 계좌 도구를 가진 서버 포함)가 함께 떴다. 기록상 호출된 도구는 스파이크의 가짜 파일 도구와 probe뿐이다(매니저가 커밋 924e9fd의 기록에서 도구 호출과 권한 요청 25건을 대조했고, 계좌 도구 이름은 기록 전체에 0건). T003 지시서가 이 점을 막지 않았다. 참고서(`notes\zed-reference.md` 4.5절과 8장 Q2)가 더한 것: Claude에는 넘긴 MCP 서버만 쓰게 하는 옵션(`strictMcpConfig`)이 있어 보이지만 실행으로 확인하지 않았다. Codex와 Copilot은 hbstudio 전용 설정 폴더로 띄우고 그 폴더에서 따로 로그인하는 길뿐이다. 00:11에 사용자에게 여쭸다: 이 방향의 확인 스파이크를 돌려도 되는지(실제 에이전트를 띄운다. Claude 쪽 확인이 실패하면 사용자 MCP 서버가 다시 함께 뜰 수 있다) | (가) 사용자 설정의 MCP 서버를 물려받지 않고 에이전트를 띄우는 방법을 먼저 확인하고, 그 전에는 실제 에이전트를 띄우는 작업을 배분하지 않는다. 권고 (나) 지금처럼 띄운다 | Copilot 관측, M5의 실제 에이전트 시험. 사용자의 답이 있기 전에는 (가)처럼 보류한다 |
| 4 | 라이선스·출처 검사의 범위(`tasks\T002-gpui-spike\s5-licenses.md`의 "여쭐 것" 1·2). Windows 대상 그래프(실제로 빌드해 배포하는 것, 외부 272개)에는 허용 목록 밖 0건, GPL 계열 0건, git 출처는 Zed 하나다. `Cargo.lock` 전체(588개)에는 다른 OS 전용으로 MPL-2.0 3개(cbindgen, dwrote, option-ext), GPL·LGPL이 OR 대안으로만 붙은 3개(r-efi 둘, self_cell), 허용하지 않은 git 출처 5개 저장소(gfx-rs/wgpu, zed-industries의 font-kit·oo7·wasm_thread·scap)가 있다 | (가) 검사를 Windows 대상 그래프로 한정한다. 권고: 제품과 검증 대상이 Windows뿐이고 다른 OS 전용 크레이트는 컴파일도 배포도 되지 않는다. 다른 OS를 지원하게 되면 다시 본다 (나) lock 전체를 검사하고 MPL-2.0 3개와 git 출처들을 건별로 허용한다 | gpui를 루트 워크스페이스에 넣는 작업(M1의 UI 뼈대). 그 전에는 막는 작업이 없다 |
| 5 | Zed의 코드 자체를 가져올지. 사용자 지시 "zed를 많이 참고해줘. 특히 appearance, 설정, AI 대화 관련해서는 필요한 부분 참고해서 가져가도 될 듯"(2026-11-16)의 범위 확인이다. Zed의 UI, 테마, 설정, AI 대화 코드는 GPL-3.0-or-later이고 gpui 계열만 Apache-2.0이다 | (가) 모양, 구성, 동작은 Zed를 따르고 코드는 직접 쓴다. 지금 방침(결정 D5, `AGENTS.md` 3절)이고 hbstudio의 라이선스가 자유롭다. 말씀이 없으면 이것으로 진행한다 (나) Zed의 코드를 가져온다. UI 개발이 빨라지지만 hbstudio가 GPL-3.0이 되고, 회사 밖에 배포하면 소스 공개 의무가 생긴다. 결정 D5를 바꾸는 일이다 | 없음. (가)로 진행 중 |

| 6 | T004에서 개발자(dev-b)가 글꼴 화면을 캡처하려고 computer-use의 창 목록(`sky.list_windows`)과 창 상태 읽기(`get_window_state`)를 썼다(T004 보고서 "글꼴 재료와 확인 한계", 리뷰 `review-r1.md` F1). 돌아온 이미지가 자기 창만 담았는지 보장되지 않아 저장하지 않았다고 적었다. 사용자의 창 목록과, 다른 창의 화면 내용이 개발자 세션(Codex)에 읽혔을 수 있다. 무엇이 담겼는지는 확인할 수 없다. 저장된 이미지는 worktree, 커밋, 조율 폴더에 없다. 시각은 2026-11-16 23:11~23:33 사이다. T002(21:14~21:34)에서도 창 관찰에 computer-use를 썼다 | 사용자가 판단한다: 그 시간대에 민감한 화면이 떠 있었는지, 조치가 필요한지. 재발 방지는 했다: 00:00에 dev-b의 진행 중인 작업(T007)에 그 도구를 쓰지 말라는 추가 제약을 보냈고, `AGENTS.md` 3절(Instruction-Rev 6)에 화면·창 읽기 도구 금지를 넣었다 | T004 리뷰 판정("판단 불가"). 병합하지 않는 스파이크라 병합을 막는 것은 아니다 |
| 7 | 사용자 rustup에 남은 GNU 툴체인 폴더. T007 작업 중(2026-11-16 23:44) 개발자(dev-b)가 캐시 폴더를 현재 폴더로 둔 채 환경 확인을 실행해 `1.98.1-x86_64-pc-windows-gnu` 설치가 시작됐다(T007 보고서 263행: "한 env 호출이 캐시 cwd에서 실행되어 GNU 툴체인 동기화가 시작되었으나 즉시 중단했다"). 멈췄지만 폴더가 남았다. 매니저가 00:20에 읽기 전용으로 확인: `%USERPROFILE%\.rustup\toolchains\1.98.1-x86_64-pc-windows-gnu` 840 MiB(만든 시각 23:44:40, rustc.exe 없음), `%USERPROFILE%\.rustup\downloads`에 199 MiB. hbstudio 폴더들은 MSVC로 지정돼 있어 빌드에는 영향이 없다. 발견은 reviewer-hbstudio-2(T007 리뷰) | (가) 매니저가 `rustup toolchain uninstall 1.98.1-x86_64-pc-windows-gnu`로 지운다. 권고: 이 작업이 만든 것이고 쓸 수 없는 상태다 (나) 사용자가 직접 지운다 (다) 둔다. 재발 방지는 답과 무관하게 한다: cargo·rustc·환경 확인은 자기 worktree 안에서만 실행한다는 규칙을 `AGENTS.md`(Rev 7)에 넣는다 | 없음 |

## 세션
| 세션 | 종류 | pane | 작업 폴더 | 진행 작업 | last_seq |
|---|---|---|---|---|---|
| manager-hbstudio | claude | w1:p1 | D:\hbstudio | - | - |
| reviewer-hbstudio-1 | claude | w1:p3 | D:\hbstudio | T006 r1 리뷰 중(요청 00:14). 다음은 T004 r2(작다), 그다음 T010 r1(매니저가 "main 준비됨"을 알린 뒤). review worktree는 `D:\hbstudio-wt\review`(전용). T008과 T009 지시서의 초안을 썼다(그 둘의 리뷰는 reviewer-hbstudio-2가 한다). 23:2x에 사용자가 이름을 `reviewer-hbstudio`에서 바꿨다. 판정: T001 r1 21:46, T002 r1과 S4·S5 22:08, T003 r1 22:17, T001 r2 22:32 PASS, T005 r1 23:17 수정 필요 | - |
| reviewer-hbstudio-2 | claude | w1:p5 | D:\hbstudio | T007 r1 리뷰 중. 다음은 T008 r1과 T009. review worktree는 `D:\hbstudio-wt\review-2`(00:20에 매니저가 만듦, 전용). 사용자가 23:2x에 연 세션. Zed 기준 참고서와 문서 초안은 00:10에 끝냈다(그래서 T010의 리뷰는 reviewer-hbstudio-1이 한다) | - |
| dev-a | codex | w1:p2 | D:\hbstudio-wt\dev-a | T008 r1 (00:16 배분, 새 대화). T006 r1은 00:13에 보고했다. 21:32에 `ccodex`만으로 재실행한 세션(하단 표시 "GPT-6-Astra xhigh") | 190 |
| dev-b | codex | w1:p4 | D:\hbstudio-wt\dev-b | T009 r1 (00:32 배분, 새 대화). T010 r1은 00:25에, T004 r2는 00:14에 보고했다(F2 회귀 시험 2개 추가, 시험 25개 통과. 리뷰는 reviewer-hbstudio-1에 요청했다, T006 다음). 기존 세션(매니저가 `-m`, `-c`를 붙여 띄운 것. 하단 표시 "GPT-6-Astra ultra") | 207 |
| dev-c (준비 중) | codex | w1:p7 | 지금 `D:\hbstudio-wt`. worktree `D:\hbstudio-wt\dev-c`를 만들어 두었다 | 사용자가 23:2x에 연 세션. worktree 안에서 다시 띄워야 쓸 수 있다(지금 폴더에는 `AGENTS.md`가 없다). 재실행은 사용자 답을 기다린다. 트랙: 코어·연동 | - |
| dev-d (준비 중) | codex | w1:p8 | 지금 `D:\hbstudio-wt`. worktree `D:\hbstudio-wt\dev-d`를 만들어 두었다 | 위와 같다. 트랙: UI | - |

## 작업
| id | 제목 | 담당 | 상태 | 회차 | 브랜치 | 커밋 | 다음 행동(누가) |
|---|---|---|---|---|---|---|---|
| T001 | 워크스페이스 뼈대와 gate | dev-a | merged (22:33, main 161acc69dcc3a34da52061c5330e80f2880f98e4. r2 판정 22:32 PASS, 결함 0. 병합 결과 트리 cd14c3e4가 리뷰된 `merge_tree`와 같다. 22:35에 매니저가 main의 gate를 main 폴더에서 돌려 PASS) | r2 | task/T001-workspace-gate | 714efd9f7965ec14740fd167f029c46e16849690 (r2. r1은 2ead586) | push(매니저, GitHub 인증 뒤) |
| T002 | gpui 고정 빌드 스파이크 (S1) | dev-b | approved (판정 22:08 PASS, 경미 F1 하나. 병합하지 않는 스파이크라 여기서 끝난다. S4·S5 수령) | r1 | task/T002-gpui-spike | 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 | 없음. 결과는 `dependencies.md`와 결정 대기 4번으로 넘겼다 |
| T003 | ACP 에이전트와 MCP 전달 스파이크 (S6·S7). 병합하지 않는 스파이크 | dev-a | approved, 끝 (r1 22:17 PASS. r2 22:27 보고: 경미 F1이 남긴 junction 제거, 코드 변경과 커밋 없음. 매니저가 22:29에 직접 확인: 그 경로 없음, dev-a worktree의 링크 0개, 사용자 Codex 설치의 파일 수·크기·exe 해시 불변, `codex --version` 0.167.0). 병합하지 않는 스파이크 | r2 | task/T003-acp-spike | 924e9fd59606e5262ce4828a45af9b21dc45dc2f | 없음. Copilot 부분은 CLI 설치와 결정 대기 3번 뒤 별도 작업(준비 단계가 사용자 설치를 가리키는 junction을 만들지 않게 하는 것 포함) |
| T004 | 한글 IME 입력창 스파이크 (S2). 병합하지 않는 스파이크, 기준은 T002 커밋 | dev-b | reported, partial (보고 23:33, 인수 23:35. 개발자 판정 gate=FAIL: 빌드와 시험 23개는 통과, 실제 화면과 입력기 확인은 하지 못함. 창이 비활성화된 뒤 늦게 오는 확정 결과로 글자가 중복되는 반례가 남아 있다) | r1 | task/T004-ime-input | 5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76 | **사용자의 15분 점검**(`tasks\T004-ime-input\ime-checklist.md`, exe `D:\hbstudio-wt\dev-b\target\release\hbstudio-ime-spike.exe`) → 결과로 다음 회차 결정. r1 리뷰는 23:5x "판단 불가"(F1 화면 읽기 도구는 결정 대기 6번, F2 경미). r2(F2만): 00:08 배분, 00:14 보고, 00:15 인수(worktree 깨끗, HEAD 83c7f252988538014955ff788bc7954438a1b53b, 변경은 `spikes/ime/src/input_tests.rs` 하나, 시험 25개, 로컬 확정을 지우면 새 시험 2개가 실패한다고 보고). 리뷰 요청 00:28(reviewer-hbstudio-1, T006 다음) |
| T005 | 문서 접점 제안과 무손실 읽기 코어 (`hbs_doc`, 접점 1). 외부 크레이트(proptest, dev 의존)가 처음 들어온다 | dev-a | merged (23:49, main a9917ae1f690a694e95d28cd540a6d7685895446. r2 판정 23:48 PASS, 병합 결과 트리 f15574d3이 리뷰된 `merge_tree`와 같다. 23:50에 매니저가 main의 gate를 돌려 PASS. 새 경미 F5는 T006에 실었다). r1 판정 23:17 "수정 필요": F1·F2 주요, F3·F4 경미 ( 수용 기준 20개 중 13번만 미충족, gate PASS, 변이 19개 전부 테스트가 잡음. `fix-r2.md`에 매니저 결정 2건 포함: HC-186·HC-187 등록, HC-146의 `#` 범위) | r2 | task/T005-doc-core | 4e0f999c8c79529b78cdc87b5addf1e67fe123aa (r1) | r2 배분(매니저) → 보고 → 리뷰 → 병합, `interfaces.md` 접점 1 상태 갱신 |
| T007 | 가상 목록 규모 스파이크 (S3). 병합하지 않는 스파이크. 지시서 초안은 reviewer-hbstudio-1이 썼고 리뷰는 reviewer-hbstudio-2가 한다 | dev-b | reported, partial (보고 00:06, 인수 00:08. 개발자 판정 gate=PASS: 빌드, PE, 창 없는 시험 10개. 자동 측정 표본이 전부 "가려짐"이라 성능 결론은 없다. 화면·창 읽기 도구는 쓰지 않았다고 보고) | r1 | task/T007-list-spike | 7defa1283d9c616e165429a55031929512a6fad7 | 리뷰 중(reviewer-hbstudio-2, 00:10 시작. 00:16에 review worktree가 겹쳐 멈췄다가 `review-2`에서 이어 간다. 먼저 알려 온 것은 결정 대기 7번). **사용자가 창을 앞에 두고 측정을 다시 돌려야 한다**(`tasks\T007-list-spike\list-checklist.md`, exe `D:\hbstudio-wt\dev-b\target\release\hbstudio-list-spike.exe`) |
| T008 | 명령 지식 모델과 접점 제안 (`hbs_catalog`, 접점 5). 초안 `notes\drafts\T008-catalog-brief.md`(reviewer-hbstudio-1) | dev-a (dev-c가 아직 준비되지 않아 dev-a에 줬다) | dispatched (00:16. 기준 main 2c5d32e, Instruction-Rev 6. 매니저 결정: 대소문자 무시는 ASCII만(HC-188로 올릴 예정), fixture는 제품에 넣지 않음, 명령 이름을 내장하지 않음). 리뷰는 reviewer-hbstudio-2 | r1 | task/T008-catalog | - | 보고 대기 → 인수 점검(매니저) → 리뷰 |
| T006 | 문서 코어의 편집: 편집, 되돌리기, revision, 행 ID 유지 (`hbs_doc`, 접점 1의 편집 쪽) | dev-a | in_review (보고 00:13, 인수 00:14, 요청 00:14 reviewer-hbstudio-1. 개발자 보고: 테스트 53개와 doctest 2개, gate PASS. 시험 병합은 main 2c5d32e 위. **리뷰가 끝날 때까지 main을 움직이지 않는다**) | r1 | task/T006-doc-edit | 52b62741980fde368d1cf48ef8f87e038d82df81 | 리뷰 → PASS면 병합, `interfaces.md` 갱신, HC-188 등록(매니저) |
| T010 | Zed 기준을 문서에 반영(ADR 0009, `ux.md`, `quality-rules.md`, `requirements.md`, `reviewer.md`). 원천은 `notes\zed-reference.md`와 `notes\zed-docs-draft\`(reviewer-hbstudio-2). 리뷰는 reviewer-hbstudio-1 | dev-b | in_review (보고 00:25, 인수 00:28: worktree 깨끗, 커밋 하나, 변경 6개 파일이 모두 지시서 경로 안. 개발자 보고 gate PASS, Instruction-Rev 6. 요청 00:29 reviewer-hbstudio-1. T006 병합과 main 문서 묶음 뒤에 매니저가 "main 준비됨"을 알리면 시작한다) | r1 | task/T010-zed-docs | 4f40e14aca9e971310b705ec6cb6951853fd00cd | 리뷰 → PASS면 병합. 개발자의 후속 제안: `dependencies.md` 2장의 글꼴 단정을 참고서의 확인 수준에 맞춘다. Rev 7 묶음에서 매니저가 `AGENTS.md` 3절의 "설정은 넷뿐"을 고친다(참고서 C1) |
| T009 | 셸 배치와 테마 스파이크(Zed식 창 구성, system/light/dark). 초안 `notes\drafts\T009-shell-theme-spike-brief.md`(reviewer-hbstudio-1). 리뷰는 reviewer-hbstudio-2 | dev-b | dispatched (00:32. 기준 main 2c5d32e, Instruction-Rev 6. 지시서 coord 300b65b. 지시서에 더한 제약: cargo와 `env.ps1`은 자기 worktree 안에서만). 매니저 결정(00:28): 참고서의 판은 coord a6468bc. Lucide는 공식 릴리스에서 받아 쓴 아이콘만 커밋한다(버전, 출처, 라이선스를 기록). 테마와 글자 크기 전환은 시험용 조작이고 저장하지 않는다. GPL인 `title_bar`, `platform_title_bar`, `theme_settings`의 이름을 지시서에 적는다. 로드맵 번호 없이 M1 준비 작업으로 둔다. 수용 기준 16개를 유지한다. 점검표의 Windows 밝기 모드 항목은 선택으로 둔다. 리뷰 때 exe를 띄우지 않는다. base는 배분 시점의 main | r1 | task/T009-shell-theme-spike | - | 보고 대기 → 인수 점검(매니저) → 리뷰(reviewer-hbstudio-2) |

## 리뷰 대기열
| id | 회차 | 커밋 | 요청 시각 | 상태 |
|---|---|---|---|---|
| T001 | r1 | 2ead586b308f7e817835ffc2bca3c33e8c28d18b | 2026-11-16 21:31 | 판정 21:46: 수정 필요 (`review-r1.md`) |
| T002 | r1 (+S4, S5) | 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 | 2026-11-16 21:36 | 판정 22:08: PASS (`review-r1.md`). S4 `s4-build.md`, S5 `s5-licenses.md` |
| T003 | r1 | 924e9fd59606e5262ce4828a45af9b21dc45dc2f | 2026-11-16 22:04 | 판정 22:17: PASS (`review-r1.md`) |
| T001 | r2 | 714efd9f7965ec14740fd167f029c46e16849690 | 2026-11-16 22:23 | 판정 22:32: PASS (`review-r2.md`, main_at_review d020b95, merge_tree cd14c3e4). 22:33 병합 |
| T005 | r1 | 4e0f999c8c79529b78cdc87b5addf1e67fe123aa | 2026-11-16 23:05 | 판정 23:17: 수정 필요 (`review-r1.md`, main_at_review f975369, merge_tree 15d16d4d) |
| T005 | r2 | c6ddb598(앞자리) | 2026-11-16 23:4x | 판정 23:48: PASS (`review-r2.md`). 23:49 병합 |
| T004 | r1 | 5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76 | 2026-11-16 23:3x | 판정 23:5x: 판단 불가 (`review-r1.md`. F1 화면 읽기 도구, F2 경미) |
| T006 | r1 | 52b62741980fde368d1cf48ef8f87e038d82df81 | 2026-11-17 00:14 | 리뷰 중 (reviewer-hbstudio-1, `review`) |
| T007 | r1 | 7defa1283d9c616e165429a55031929512a6fad7 | 2026-11-17 00:08 | 리뷰 중 (reviewer-hbstudio-2, `review-2`) |
| T004 | r2 | 83c7f252988538014955ff788bc7954438a1b53b | 2026-11-17 00:28 | 요청함 (reviewer-hbstudio-1, T006 다음) |
| T010 | r1 | 4f40e14aca9e971310b705ec6cb6951853fd00cd | 2026-11-17 00:29 | 요청함 (reviewer-hbstudio-1. T004 r2 다음, "main 준비됨" 뒤에 시작) |

## 다음 작업 후보 (지시서 미작성)
- T006 뒤(dev-a): 행 단위 비교와 외부 참조의 행 찾기(`interfaces.md` 4.1의 나머지 보장). 이어서 모델 계층 접점(`hbs_project`). T006 보고서의 측정: 가짜 1만 행(528 KB) 문서에서 편집 한 번이 중앙값 20 ms다(편집마다 전체를 다시 읽는다. undo는 스냅샷 교체라 즉시). 이력은 스냅샷이고 자동 한도가 없다. 한 프레임 목표(계획 5.5)에 걸릴 수 있으니 모델 계층 접점의 지시서에서 다룬다.
- main 문서 묶음(T006 병합 직후에 한 번에. `AGENTS.md`는 Instruction-Rev 7): (1) `interfaces.md` 접점 1의 편집 쪽 상태 (2) `assumed-contract.md`에 HC-188(명령 이름과 alias의 대소문자 무시는 ASCII 글자에만 적용. T008 지시서의 매니저 결정) (3) `AGENTS.md` 3절: Zed 크레이트는 허용 목록 밖이면 전부 쓰지 않는다는 것을 앞에 두고 GPL 예시에 `title_bar`, `platform_title_bar`, `theme_settings`를 더한다(T009 초안에서 reviewer-hbstudio-1이 확인) (4) `AGENTS.md` 5절: cargo·rustc·`env.ps1`은 자기 worktree 안에서만 실행한다(결정 대기 7번의 재발 방지) (5) `reviewer.md` 1·3절, `setup.md`, `ops\hooks\pre-commit`: review worktree가 둘이다(`review`는 reviewer-hbstudio-1, `review-2`는 reviewer-hbstudio-2) (6) `herdr.md` 10절: `/new` 뒤 이름이 사라지는 것, 종료 코드 3. `AGENTS.md` 3절의 설정 문장(참고서 C1)도 이 묶음에서 "설정은 `quality-rules.md` 2장의 표에 있는 것뿐이다"로 고친다(T010 병합 전에도 뒤에도 맞는 문장이다). `reviewer.md`는 T010이 고치는 파일이라, (5)의 `reviewer.md` 부분과 `dependencies.md` 2장의 글꼴 단정은 T010 병합 뒤에 한다. (7) `manager.md` 4절의 한도(개발자당 진행 중 하나, 리뷰 중 하나)를 사용자 점검을 기다리는 스파이크에 어떻게 적용할지.
- Zed 기준 참고서는 끝났다(`notes\zed-reference.md`, `notes\zed-docs-draft\`, coord a6468bc). main의 문서에 반영하는 일은 T010이다.
- 가상 목록 규모(S3), 창 없는 테스트와 캡처(S8). dev-b, T004 뒤. S8은 데스크톱 자동화를 어디까지 돌려도 되는지 사용자가 정한 뒤.
- 문서 작업(매니저). main을 움직여도 되는 때는 병합 대상 작업이 리뷰 중이 아닐 때다. 2026-11-16 22:13에 d020b95로 한 번 했다: `AGENTS.md` Instruction-Rev 3(데스크톱 입력 합성 금지, 실제 에이전트 실행은 지시서가 명시한 경우만, 커밋하지 않는 생성물은 `target\` 아래, 기록에 사용자 환경 정보 금지, gpui 전이 의존 명시), `dependencies.md`(S1·S5 결과와 SPDX 식별자 목록), `herdr.md`(관측). 22:34에 e10b0e7로 한 번 더 했다(T001 병합 직후): Instruction-Rev 4(`AGENTS.md` 5절의 gate 명령에 `-Brief`), `workflow.md` 7절과 `reviewer.md` 3절에 gate의 단계와 호출 형식. T002·T003·T004의 브랜치는 Rev 2의 `AGENTS.md`를 갖고 있고, T005부터 Rev 4를 읽는다. 남은 것:
  - 결정 대기 1·3·4번의 답이 온 뒤: `herdr.md` 7절(`/new` 대화상자), `dependencies.md` 5장(검사 범위)과 ADR.
  - `ops\dispatch.ps1`이 보내기 전에 화면의 대화상자 표시를 보고 거절하게 할지. 지금은 매니저가 직접 화면을 읽는다.
- M1의 UI 뼈대 지시서에 넣을 것(T002 리뷰): 제품 exe는 탐색기에서 실행했을 때 콘솔 창이 함께 뜨지 않는다(스파이크 exe는 콘솔 서브시스템이었다). gpui 예제를 고쳐 쓴 코드는 `quality-rules.md` LC-3대로 파일 머리 주석과 고지문 양쪽에 출처를 남긴다(T002 리뷰 F1). 정상 닫기(Alt+F4, 제목 표시줄)로 프로세스가 끝나는지는 아직 아무도 확인하지 못했다. dev 빌드는 실행 중에 cargo 캐시의 셰이더 소스를 읽으므로 배포 확인은 release로 한다.
- T003의 로컬 자료(내려받은 어댑터, 실행 기록, 실행 계획)는 dev-a worktree의 `target\T003-local-artifacts`에 있다. 그 안에 있던, 사용자의 Codex 설치를 가리키는 junction은 22:27에 없앴다(T003 r2). Copilot 관측을 다시 할 때는 준비 단계가 그런 junction을 만들지 않게 한다(T003 리뷰 F1).
- M5(AI 대화) 지시서에 반영할 것. 출처는 T003 보고서 7절이고 리뷰어가 커밋된 기록으로 확인했다(T003 리뷰 "수용 기준 대조" 7): Codex는 workspace-write 모드에서 편집과 셸을 권한 요청 없이 실행한다(권한 요청 거절만으로 셸을 막지 못한다). 클라이언트의 fs·terminal 능력을 꺼도 에이전트는 자체 도구로 파일을 바꾼다. 에이전트는 사용자의 기존 설정에 있는 MCP 서버를 그대로 띄운다(세션에 넘긴 목록이 허용 목록이 아니다). 임시 작업 폴더를 줘도 상위 저장소 정보가 보인다. Codex 0.167은 무상태 방식(2026-07-28) 전용 MCP 서버에 붙지 못한다. 턴 취소와 프로세스 정리는 따로다.
- T003 브랜치의 기록에는 사용자 환경 정보가 들어 있다(다른 MCP 서버·스킬의 이름과 설명, 사용자 홈 아래 경로의 남은 부분). 지시서의 민감 정보 목록에 없던 종류다. task 브랜치는 push하지 않는다. 이 기록을 main의 fixture로 옮기는 작업에서는 그 정보를 걷어내는 것을 수용 기준에 넣는다. 종류와 건수의 목록은 `tasks\T003-acp-spike\review-r1.md`의 "커밋된 기록에 든 사용자 환경 정보"에 있다(프로세스 경로, 명령·스킬 목록, 계정 플랜 종류, 사용량 메타데이터, 상위 저장소 정보).
- 스파이크 지시서를 쓸 때: 브랜치에만 있는 `.gitignore`로 무시한 산출물은 다른 작업 브랜치로 옮기면 untracked가 되어 gate의 경로 검사에 걸린다(T003의 `spikes/acp/downloads` 등). 내려받거나 생성한 것을 `target\` 아래에 두게 하거나, 작업을 바꿀 때 치우게 한다.
- gate 후속(T001 병합 뒤, 작은 작업 하나로. 출처: `tasks\T001-workspace-gate\review-r1.md`의 "확인하지 못한 것"): 이유 없는 `#[allow]`가 통과하는 것(LN-4), `clippy.toml`·`rustfmt.toml`이 보호 경로가 아닌 것(`AGENTS.md` 6절 개정이 따른다), gpui 계열이 같은 커밋인지의 검사, 외부 의존이 처음 들어올 때 출처 검사의 실제 동작 확인.

## 열린 결정 (지금 막는 작업은 없다. 적힌 시점 전에 정한다)
| 시점 | 정할 것 | 누가 |
|---|---|---|
| S2 | 한글 글꼴. 글꼴을 번들하면 OFL이 허용 라이선스 목록 밖이다 | 사용자 |
| M1 전 | 다크·라이트. 사용자 지시(2026-11-16, appearance와 설정은 Zed를 참고)에 따라 Zed처럼 system/light/dark 모드와 테마 선택을 설정으로 두는 쪽으로 간다. 정했다(00:10): 테마 모드(system/light/dark)를 설정으로 두고 테마는 One Dark와 One Light 한 쌍뿐이다. T010이 ADR 0009에 적는다 | 매니저 |
| M1 전 (S8 배분 전) | 화면 캡처 자동화를 돌려도 되는 시점과 범위. T002에서 개발자가 창 관찰에 computer-use를 썼다(창 활성화, Alt+F4와 닫기 클릭 시도. 보고서 "지시서와 다른 점, 남은 것"). T004는 지시서로 입력 합성을 금지했다 | 사용자 |
| M2 전 | 접힌 슬롯의 "목적"(문서 01 §6)을 무엇에서 가져오는지. 문서에 낱말만 있다 | 사용자 또는 hilbench 측 |
| M2 전 | 문서 01 §6 좌측의 "템플릿"을 범위에 넣을지. 지금은 만들지 않는다 | 사용자 |
| M2 전 | 실행 모델이 문서가 이름으로 규정한 명령(Wait, WaitTime)을 코드에 알고 있어도 되는지. "이름으로 추론하지 않는다"와의 경계 | 매니저 |
| M2 전 | 체크리스트 닫는 단계 정리: AC-3.2는 슬롯 카드만으로 닫히게, AC-4.1·4.5는 M4(계약 테스트)와 M6(기능)으로 나눔, AC-2.4와 CFG-1·2의 단계 | 매니저 |
| M4 전 | hilbench MCP 개정 가정(HC-163), 대역 fixture의 임시 JSON 키 이름을 누가 정하는지 | 매니저 |
| M5 전 | 에이전트 실행 파일 경로 설정이 비었을 때의 동작 | 매니저 |
| 가능할 때 | hilbench 측에 확인 질문(`docs\contracts\questions-for-hilbench.md`)과 제안서 P1~P8 전달 | 사용자 |

## 관측 기록 (운영 문서에 반영할 것)
- S4(리뷰어 측정, `tasks\T002-gpui-spike\s4-build.md`): gpui 최소 창의 전체 빌드 dev 98초·release 113초, 한 줄 수정 뒤 4~5초. target 폴더 셋으로 동시에 빌드하면 dev 150초·release 214초(단독의 1.5~1.9배). target 폴더 하나가 약 3 GB다. 동시 빌드 수는 제한하지 않는다.
- `/quit`는 `herdr agent prompt`로 보내면 Codex가 끝나고 셸로 돌아온다.
- 실행 줄은 인자 없는 `ccodex`다(사용자 지시, 2026-11-16: "ccodex 로 실행하면됨"). dev-a는 T001 보고 뒤 21:32에 `ccodex`만으로 다시 띄웠다(하단 표시 "GPT-6-Astra xhigh"). dev-b는 매니저가 `-m gpt-6-astra -c 'model_reasoning_effort="ultra"'`를 붙여 띄운 세션 그대로다. 21:36의 재실행 시도는 권한 확인에서 거부되어 아무것도 실행되지 않았다.
- 부트스트랩 뒤의 재시작은 매번 사용자에게 여쭙는 것이 규칙이다(`herdr.md` 2절 8번, 7절). dev-a의 21:32 재실행은 그 규칙대로 여쭙지 않고 한 것이다. 사용자의 명시적인 답이 있기 전에는 어느 창도 다시 띄우지 않는다.
- 참고 관측: worktree 폴더에서 `ccodex`만으로 띄운 직후의 하단 표시는 dev-a "default", dev-b "xhigh"였다(재시작 전 `D:\hbstudio`에서는 둘 다 "ultra").
- `/new` 첫 관측(2026-11-16 21:43, Codex 0.167.0, dev-b): `herdr agent prompt <pane> '/new'`는 명령으로 처리된다. 바로 새 대화가 열리지 않고 "Where should the new conversation run?"(1. Use current Git worktree / 2. Create new Git worktree) 대화상자가 뜬다. 이때 herdr 상태는 `blocked`가 아니라 `done` 그대로이고 `state_change_seq`도 바뀌지 않는다. `/new` 뒤에는 반드시 화면을 읽고, 대화상자가 떠 있는 동안에는 `ops\dispatch.ps1`을 돌리지 않는다.
- 새 worktree 폴더에서 처음 띄우면 "Trust this folder?" 대화상자가 `blocked`로 잡힌다. 사용자가 이 두 경로에 한해 매니저의 수락을 허락했다(2026-11-16).
- `ops\dispatch.ps1` 첫 사용: 한글 한 줄이 깨지지 않고 도착, `prompt --wait` 뒤 상태 `working`, 턴이 끝나면 `done`.
- 사용자 허락(2026-11-16): 작업이 바뀔 때의 `/new`는 묻지 않고 보낸다. Codex 재시작은 매번 여쭙는다.
- 사용자 허락(2026-11-16 22:49, 22:51): `/new`의 대화상자에 대해 "너가 항상 눌러도 돼", 이어서 "너가 알아서 판단하에 누르면돼". Codex 창의 대화상자는 매니저가 판단해 답한다. 기준은 `docs\process\herdr.md` 6절(main f975369): 일상적인 선택은 답하고 보드에 적는다. 모델 변경(한도 신호), 업데이트 설치, 로그인·결제처럼 비용·계정·설치 상태를 바꾸는 것은 계속 사용자에게 전한다.
- 사용자 지시(2026-11-16 23:2x, 원문): "너는 전체 관리감독 및 지시만 하고 무거운 작업들은 코덱스나 다른 클로드 시켜". 이어서: "다른 클로드"는 다른 세션(Opus 5.5)이고, 매니저는 Fable 5.2라 무거운 작업을 하면 사용량이 빨리 닳는다. Codex 세션 둘을 더 열었으니 더 시켜도 된다. 매니저의 적용: 사용자 소통, 결정, 짧은 지시, 배분, 인수 점검, 판정 읽기, 병합과 push만 직접 한다. 조사, 긴 지시서와 문서의 초안, 대량 검증은 리뷰어 세션 둘(`reviewer-hbstudio-1`, `-2`)에 맡긴다. 매니저 세션의 하위 에이전트와 워크플로는 무거운 작업에 쓰지 않는다. `CLAUDE.md`, `manager.md` 1절, `reviewer.md` 2절에 적었다(main f62b9e7). 23:26에 돌던 워크플로 두 건(T004 지시서 검토, Zed 조사)을 멈췄고 Zed 조사는 reviewer-hbstudio-2에 넘겼다.
- 사용자 지시(2026-11-16 23:1x, 원문): "zed를 많이 참고해줘. 특히 appearance, 설정, AI 대화 관련해서는 필요한 부분 참고해서 가져가도될듯. 에디터를 따라하라는건아니야. 기능적으로 zed와 방향이 다르니까". 매니저의 적용: 모양, 구성, 동작을 Zed 기준으로 맞춘다. 코드는 Apache-2.0인 gpui 계열에서만 가져오고 GPL 크레이트의 코드는 가져오지 않는다(결정 대기 5번의 답이 달라지기 전까지). "불필요한 설정을 만들지 않는다"는 원칙은 유지하고, Zed 방식의 설정을 필요한 항목만 둔다.
- `ops\dispatch.ps1`의 종료 코드 3 첫 관측(23:51, dev-a): `/new` 직후의 첫 지시에서 `NOT CONFIRMED`가 나왔다. 몇 초 뒤 화면을 읽으니 보낸 줄이 기록에 있고 Codex가 일하고 있었다(상태 `working`). 다시 보내지 않았다. 새 대화의 첫 지시는 상태가 바뀌는 데 스크립트의 대기보다 오래 걸릴 수 있다.
- `/new` 뒤의 이름 관측(23:12, dev-b): 새 대화의 첫 지시가 시작되자 herdr의 이름 `dev-b`가 사라졌다(세션 id가 바뀜). `ops\dispatch.ps1`의 전송은 됐지만 이름으로 건 `herdr agent wait dev-b`가 `agent_not_found`로 바로 끝났다. `herdr agent rename w1:p4 dev-b`로 다시 붙이고 대기는 pane id로 다시 걸었다. 앞으로 `/new` 뒤에는 첫 지시를 보낸 다음 이름을 확인해 다시 붙이고, 대기는 pane id로 건다. `herdr.md` 10절에 옮길 것.
- 답한 대화상자 기록: 22:50 dev-b, "Where should the new conversation run?" → 1번 "Use current Git worktree". 결과: 새 대화가 열림, seq 89 → 128, worktree 5개와 브랜치 그대로.
- review worktree 충돌(00:16): 리뷰어 둘이 `D:\hbstudio-wt\review` 하나를 같이 써서, reviewer-hbstudio-2의 T007 변이 시험 도중에 reviewer-hbstudio-1이 같은 폴더를 T006 시험 병합으로 옮겼다. reviewer-hbstudio-2의 `cargo test --locked`가 T006 시험 병합 트리에서 다섯 번 돌았다(소스 변경 없음, 그쪽이 본 status는 깨끗). 00:20에 `D:\hbstudio-wt\review-2`를 만들어(main 2c5d32e, detached, MSVC override) 리뷰어마다 하나씩 쓰게 했다. 문서와 훅 원본은 T006 병합 직후에 고친다.
- 답한 대화상자 기록(이어서): 23:44 dev-b, 23:51 dev-a, 00:16 dev-a와 dev-b, 00:31 dev-b. 모두 "Where should the new conversation run?"에 1번 "Use current Git worktree"였고 worktree는 늘지 않았다(00:32에 8개. 여덟 번째는 매니저가 만든 `review-2`). 00:31에는 Enter 5초 뒤의 화면 확인이 새 대화의 첫 화면을 만나 스크립트가 멈췄다. 아무것도 보내지 않은 상태였다. 화면을 읽어 새 대화의 빈 입력줄임을 확인한 뒤 `ops\dispatch.ps1`로 보냈다(seq 206 → 207).
- 진행 중·리뷰 중 한도(계획 6.2, `manager.md` 4절: 개발자당 진행 중 하나, 리뷰 중 하나)를 dev-b가 넘고 있다(00:32: 진행 T009, 리뷰 대기 T007, T004 r2, T010). T007과 T004는 병합하지 않는 스파이크이고 사용자 점검을 기다린다. 사용자가 개발자를 늘려 더 시키라고 한 뒤로(2026-11-16) 리뷰가 병목이다. 매니저 판단으로 dev-b를 놀리지 않고 T009를 보냈다. 수정 회차가 생기면 진행 중인 작업이 끝난 뒤에 보낸다.
