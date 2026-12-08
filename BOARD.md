# BOARD
updated: 2026-12-08 | **UXR 물결 3 구현, gate 빠르게(소유자 「셋다 진행」)**| main@a0dbc657(P3-AGG까지, 전체 gate PASS 11.7분, push함) | 도는 것: P3-SES g1(세션을 시뮬레이션 테스트에서, Opus). 다음: 3단계의 시뮬레이터 호스트·엔진·기록 판 7, 소유자 확인(ACC-7.39, ACC-7.51), 작업 수(소유자 답)

## UXR 개선 (2026-12-06, 소유자 「모두 권장대로 진행해줘」)
공통 `packages/UXR-W/common.md`(소유자의 답 넷: 물결 0~3, F5=디버그 시작, 창이 가려졌을 때 작업 표시줄 깜박임, 처음 화면은 왼쪽만). 원천 `packages/UXR/review.md`.

| id | 내용 | 차선 | 상태 | 다음 |
|---|---|---|---|---|
| UXR-C1 | 계약(문서만): ADR 0070(소유자의 답, 언어 규칙: 제품 글은 두 언어·밖의 바이트만 원문 표지, 한 글 문 없앰), ux.md·용어집 금지 이형·문체·조사·꼴·수용 | n2, Fable | merged(main d5500822. 끝 e6150315, main 사본 핵심 gate PASS, 전체 gate PASS. 요청 열 판정 `packages/UXR-W/judgment.md`) | — |
| UXR-L1 | 화면 밖 N 크레이트의 글을 두 언어로(I1~I3, I6, I11, 드라이버·simhost·calc·명령줄), 한 글 문 0, 원문 표지 한 꼴 | g2, Opus | merged(main 276e20c8. 끝 51633108, 보고는 주도 세션이 옮김, main 사본 핵심 gate PASS) | — |
| UXR-VIS | 시각 체계(높이·아이콘·간격 단계, 시작선, chrome 코드 글), 빈 상태·구역·상태 줄 한 꼴, 포커스와 선택, 넘침, 처음 화면·환영, 문제 트리, 잔손질(L1~L28 중) | g1, Opus | merged(main f99fb782. 끝 eee343b0, 수정 회차 1(F1 더 보기의 꺼진 이유), main 사본 핵심 gate PASS, 전체 gate PASS. 그림은 못 찍음(화면 644×492), 소유자 확인) | — |
| UXR-FLOW | 이유→다음 동작, 알림 목록, 기다림·시간 신호와 작업 표시줄 깜박임, 환영의 언어 고르기·예제 뒤 세 걸음·도움말의 설명서, 문제 패널 프로젝트 행과 거르기(P2, P3, P6, P12) | g1, Opus | merged(main 9d047098. 끝 07757784, main 사본 핵심 gate PASS, 전체 gate PASS. 실제 깜박임·배치는 소유자 확인) | — |
| UXR-L2 | 화면 쪽 글: 남은 한 글 문, 원문 표지를 고정 어휘에, 전환 뒤 남는 글, 다시 친 어휘, 금지 이형, 문법·문체, 꼴, 화면 전수 시험(ACC-7.24~7.28) | g1, Opus | merged(main fb782d0a. 끝 42d1dabe + main 합치기 20decde6, main 사본 핵심 gate PASS. 병합 뒤 전체 gate FAIL: 범위 밖 hbs_driver_std 시험이 옛 표지 → UXR-L2F) | UXR-L3 |
| UXR-L2F | 옛 원문 표지를 기대하는 범위 밖 시험(hbs_driver_std 등) | n1, Opus | merged(main f7c753bd. 끝 8a7e6f21, 전체 gate PASS) | — |
| UXR-L3 | 언어의 남은 것: 원문 지적의 타입, io_text_in 운영체제 표지, hbs_assist, boot.messages 조사(계약 fixture), 다음 단계·고름/선택됨, 한 글 문 API 규칙 | g1, Opus | merged(main 8d49e6bd. 끝 789ebd61, 보고는 주도 세션이 옮김, 전체 gate PASS, 자체 시험 696 PASS. 남은 것은 UXR-L4) | — |
| UXR-C2 | 물결 2 계약(F5 디버그 시작, 테스트 중심, 탐색, 작업대, 결과, 키·팔레트, 도구 줄 사실을 상태 표시줄로, 9절 단계), ADR 0071 | n2, Fable | merged(main edacd8f1. 끝 0a3fdb28, ADR 0071, 전체 gate PASS) | UXR-RUN(A·D·G) → UXR-TEST(B·F) → UXR-NAV(C) → UXR-WORK(E), 사이에 UXR-L4 |
| UXR-RUN | 물결 2 구현 1: 실행 입구와 F5, 결과, 편집기 도구 줄(ADR 0071 묶음 A·D·G) | g2, Opus | merged(main ad336cc1. 수정 회차 1(더 보기의 꺼진 이유), 별도 검토 수정 필요(차단 2: 직행 시작 검토가 안 그려짐, 준비 중 대상 바뀜으로 벤치 요청) → 수정 회차 2 0891e450, 차이 읽음, 전체 gate PASS) | UXR-RUN2(G, D 나머지, 준비 중 낱말) |
| UXR-TEST | 물결 2 구현 2: 테스트 행의 판정·행과 표지의 실행·실패만 다시(B), 문맥 메뉴·팔레트 두 언어(F) | g1, Opus | merged(main 88b2455d. 끝 b20e938b, 보고는 주도 세션이 옮김, 전체 gate PASS) | — |
| UXR-RUN2 | 물결 2 구현 3: 도구 줄 사실을 상태 표시줄로(G), 판정 뜻·기대/관측·좁은 이력 행(D 나머지), 준비 중 낱말과 조작 fixture, 벤치 다시 실행 창의 줄, 낡음 아이콘, 표지 툴팁, 검증 수준 | g2, Opus | merged(main 400fa42e. 끝 08b88d21, 별도 검토 PASS(경미 둘은 UXR-FIN), 전체 gate PASS) | — |
| UXR-NAV | 물결 2 구현 4: 선언으로 가기·쓰는 곳·프로젝트 찾기와 「찾기」 패널·줄로 가기·위치 이력·안내선(C) | g1, Opus | merged(main 9ec63bfd. 끝 c36ffda5, 남은 둘(빠른 수정, 상태 표시줄 누르기)은 UXR-FIN, 전체 gate PASS) | — |
| UXR-WORK | 물결 2 구현 5: 패널 옮기기·영역 최대화, 탭 전환기·닫은 탭 다시 열기·다른 탭 닫기, 캐럿·스크롤·펼침·열 폭 복원, 창 활성 때 견줌, UI 상태 판(E) | g2, Opus | merged(main df27b1cb. 끝 12f81756, 남은 셋(탭 전환기 둘, 다른 탭 닫기)과 재진입 패닉은 UXR-FIN. 병합 뒤 전체 gate FAIL: 범위 밖 언어 원본 시험) | — |
| UXR-FIN | 언어 후속(지적 필드 닫기, 표지 없는 시스템 글, transport 표지, assist 통로 오류)과 물결 2 경미(실패만 다시 줄 시험, 표지 툴팁, 찾는 중 아이콘, 빠른 수정, 상태 표시줄 줄·열 누르기, 탭 전환기·다른 탭 닫기, 재진입 패닉). 먼저 main gate 실패 | g1, Opus | merged(main 26f5bd79. 끝 45097072, 남은 것은 UXR-FIN2, 전체 gate PASS, 자체 시험 696 PASS) | — |
| UXR-FIN2 | 물결 2 남은 코드: 재진입 패닉, 탭 전환기·다른 탭 닫기, 지적 필드 닫기, 남은 표지, 끊긴 줄 미평가 뜻, 찾기 글, 프로필 여럿 실패만 다시, 시험 없는 갈래, 용어집 독자 gate | g1, Opus | merged(main 06468106. 끝 7b22b438, 전체 gate PASS, 자체 시험 698 PASS) | 물결 3을 묶음 하나씩: W3K(merged db054166) → W3M(merged aaf93cbd) → W3N(merged 8ee29d91) → W3H(merged 913e3dfc, 별도 검토 수정 회차 1) → W3I(merged 51f3079a, 검토 PASS) → W3J(merged 6c3e99fc, 엔진 검토 수정 회차 2) → W3L(merged 4ee0bcaa, 별도 검토 수정 회차 1) → W3O(merged 504dd113, 안전 검토 수정 회차 1) → UXR-T1(merged 95315202) → T2·T3·DOC2(merged 14f634db) → DOC3(merged). 물결 3 끝, 소유자 확인만 남음(lead.md 8절 절차 바꿈 포함) |
| UXR-C3 | 물결 2 계약 정리(문서만): 직행 시작 규칙, 문서 묶음, 미평가 뜻, 한계·소유자 확인, 찾기 낱말, L3 줄, ACC 상태 | n2, Fable | merged(main 0d5890bb. 끝 204972fe) | UXR-FIN2(C3·FIN의 코드 몫), UXR-DOC2(물결 2 문서 정리) |
| UXR-C4 | 물결 3 계약(ADR 0072): 첫 벤치 한 흐름과 로컬 층, 멈춘 자리의 값·걷기와 원문·콘솔·수동 읽기·중단점 유지, 검토 조각·닫은 대화, 팩 검사→허용·앱 안 적합성 시험. 승인 단위와 허용 두 확인은 그대로 | n2, Fable | merged(main 4e740143. 끝 d6349d64, ADR 0072, 전체 gate 둘째에 PASS(첫째는 hbs_testkit 시간 시험 흔들림)) | 물결 3 구현 |

| LOAD-11 | hbs_assist `tests/operate.rs` 네 시험 중 하나가 다섯 번에 한 번쯤 끝없이 기다림(혼자는 0.05 s). 원인과 결정적 시험 | g2, Opus | merged(main 966aaf50. 별도 검토 수정 필요(F1 같은 꼴 link 시험, F2 닫기 규칙 시험) → 수정 회차 1 88d6b6f6, 차이 읽음, main 사본 핵심 gate PASS, 전체 gate PASS. 낡은 서술: code-map/app.md 405·407, handover.md 232·272) | 문서 정리 |
| UXR-MAN | 설명서를 앱 폴더 `manual\`에 싣기(build-app, 포터블 ZIP, gate 배치 정책) | n1, Opus | merged(main ee49ecb2. 끝 ff3df6b9, 보고는 주도 세션이 옮김, 전체 gate PASS, 자체 시험 692 PASS) | — |

- 뒤 차례: 물결 1 나머지(다음 동작·알림 목록·환영 언어 고르기, 언어 꾸러미 둘) → 물결 2(UXR-C2: F5·실행 입구, 탐색, 탭 동작, 패널 옮기기, 파일 다시 보기, 이력 행, 도구 줄 진단 수, 보조 글 크기, 키 표 → P1, P7, P9, P11, P15) → 물결 3(P8, P10, P3 깜박임, P13, P14). 엔진·rpc·링크 산문의 짝은 3단계 엔진 꾸러미 뒤.
- P3-C2, E-1의 병합 대기는 그대로(아래 「멈춘 지점」). UXR과 범위가 겹치지 않는다.

## 멈춘 지점 (2026-12-03 밤, 소유자 지시 「적당히하고 커밋 푸시해」)
- main: P3-N1까지 병합(c95f9812). 전체 gate PASS 뒤 push.
- 병합 대기(커밋됨, worktree 깨끗함, 다음에 첫 일):
  1. ~~P3-C2~~ 병합됨(main 1dbee07e, 2026-12-06: main 합치기 cb0b670a, J207 시험 기대값 8c04b3cc, `packages/P3-C2/merge.md`). 옛 글: 별도 검토(J206) 뒤 수정 회차 1과 J207 fixture 고침 끝, 자기 gate PASS. 주도 세션이 차이를 읽고 → main 사본 핵심 gate → 병합 → 전체 gate.
  2. ~~E-1~~ 병합됨(main 3145b770, 2026-12-06, `packages/E-1/acceptance.md`). 옛 글: 별도 검토(J204) 뒤 수정 회차 1 커밋까지 끝, 자기 gate·자체 시험은 멈춤으로 결과 없음. 핵심 gate와 `tools	est-gate.ps1`을 다시 돌리고 차이를 읽어 병합(gate를 바꾸므로 병합 뒤 전체 gate와 자체 시험).
- 그 뒤 차례: P3-N2(엔진 세션, 별도 검토; J207의 시험 예외 줄 삭제, 단계 거부 통합 시험), P3-N3(코덱·기록 판 7; `wire-keys.txt`의 흔한 낱말과 `outcome`·`reason`은 이 꾸러미에서), P3-C3(조작 상대 적합성, ADR 0063), P3-C4(제어 통로·비밀 저장소·ux 낱말), P3-N4~N7, P3-G1·G2, E-2~E-4(E-4에서 ADR 0069 끝 코드 표와 AGENTS.md 계층 표·Instruction-Rev), 3단계 끝 검토.
- 수용 기준 초안: P3-C1 보고와 P3-C2 보고(두 회차)의 「리드에게 요청」.
- 소유자 몫: ACC-7.22(화면·키보드·한글 입력기 확인), 순서 기대 가정 A1~A8의 팀 확인, 실장비 확인.

## 일시 정지 (2026-12-02 밤, 소유자 지시) → 2026-12-03 다시 시작. 1·2는 했다. 아래 「남은 일 전체」가 차례다
- 멈춘 것: 구현 에이전트 넷(REV-CSV1 n4, REV-CRT n5, KEY-G3 g1, MON-FIX g2)과 main 전체 gate 둘째 실행. 남은 빌드·gate 프로세스와 빌드 자리 파일은 없다.
- 네 worktree에는 커밋하지 않은 작업이 그대로 있다(지우지 않는다). 모두 base 5ee40f06.
- 다시 시작할 때:
  1. main 전체 gate를 조용할 때(에이전트 빌드와 겹치지 않게) 먼저 돌린다. PASS면 `git push origin main`, coord도 push.
  2. 네 에이전트를 같은 worktree에서 다시 띄운다(띄우는 글에 「worktree에 앞 회차의 커밋하지 않은 작업이 있다. 읽고 이어서 한다」). MON-FIX는 변이 시험(되돌려 실패하는지 보기) 중에 멈췄으므로, 다시 띄우는 글에 「변이로 바꾼 코드가 남아 있지 않은지 먼저 확인」을 넣는다.
  3. 네 꾸러미의 인수: main 사본 핵심 gate, 보고 옮기기, 병합. KEY-G3은 Fable 안전 검토(잠긴 키), REV-CRT는 gate를 바꾸므로 병합 뒤 전체 gate와 자체 시험.
- 남은 일 전체(차례대로):
  - 슬롯 시간(J164, `packages/DRAFT/DRAFT-REV2.md`): SLOT-C(계약, REV-CSV1 병합 뒤) → SLOT-N1(문법·계획) → SLOT-N2(엔진·기록 판 6, 별도 검토)·SLOT-N3(CSV 변환, R-05 설계안 A 포함, 대응표 판 4 `absent`) → SLOT-G(화면). 넘김은 경고와 로그(소유자 답).
  - REV-HINT(R-11, n1, REV-CSV1 뒤), CSVD-G(CSV 초안 가져오기 화면, 팩 관리자의 공급자 표시 포함).
  - REV-DBG-C → REV-DBG-N(RSP 가상 타깃 적합성 상대, 별도 검토). TRACE32는 관찰만(J161).
  - LOAD-5: 부하에 흔들리는 시험(`peer`, `bench::rehearsal`, `fx_brk/debug` 등과 J165의 `hbs_cli` 다섯).
  - 문서 정리: `interfaces.md` 상태 칸, 영어 README·`docs/README.md`의 수, `runtime.md`(LB-G 「이 PC」), `hbs_sim.md` 30.6, 이어받기 안내의 열린 줄(J155·J156·J162).
  - E(J161, 온전한 gate, Rust): E-C → E-1~E-4, 2단계 화면 꾸러미 뒤 하나씩.
  - 3단계: P3-C1부터(R-08 세션 자원, R-09 가림, DRAFT-3).
  - 소유자 몫으로 남은 것: 순서 기대의 가정 A1~A8 확인(원 실행기를 볼 수 있는 팀), BB3-UI의 A(화면이 풀릴 때), 화면·실장비 확인.
  - 모두 끝나면 휴대폰 배너 알림(소유자 지시 2026-12-01).

**지금.** 단계 0~7, 전체 검토와 수정 물결, cmd 준비, 블랙박스 검증, AI 조작과 그 후속, 문서 정리가 모두 main에 들어갔다. 그 뒤 소유자 요청의 DOC-SET(문서 여덟), 소유자 답 L1~L3의 꾸러미 넷, 그리고 소유자 지시 "계정 전환했으니 계속 진행"(2026-11-29)으로 경미한 후속 후보를 정리한 FU 열(아래)이 들어갔다. 이어받는 사람은 main의 `docs/process/handover.md`(이어받기 안내, 기준 `2461e1b`)부터 읽는다. 남은 것은 소유자 확인, 실장비, 소유자의 결정, 하지 않기로 한 계약 변경 후보와 경미한 후속 후보다(이어받기 안내 3절). 새 꾸러미는 소유자의 방향을 받은 뒤에 띄운다.

이 보드는 지금 상태만 적는다(`docs/process/lead.md` 14절). 2026-11-28까지의 이력은 이 파일의 git 이력(커밋 `cc756a32`까지의 판)과 `packages\`에 있다.

## 소유자 지시 (지금도 유효)
- 2026-12-08: 「과정자체가 문제인거같아」, 「시험, gate 작업, 검사, 비효율적인 반복 이런 과정들이 문제인거같은데」 → 기능 하나의 확인은 **push 전 전체 gate 한 번**이다. 꾸러미의 핵심 gate 없음(만드는 동안 고친 것에 닿는 시험만). 자체 시험은 gate 코드를 고칠 때만. gate와 시험을 고치는 꾸러미를 더 만들지 않는다. 새 시험은 사람이 쓰는 동작을 보는 것 몇 개. 안전 검토는 벤치에서 켜기 전에 기능 전체를 한 번. 앞의 절차 문서(ADR 0073·0074, `lead.md` 8~10절, `AGENTS.md` 8절)와 다르면 이 줄이 앞선다. 기능이 끝나면 보이고 멈춘다.
- 2026-12-08: 「이런게 내가말한 프로세스야. 리뷰를 반복하는 작업. 다른것도 점검해줘」 → 점검해 주도 세션이 정할 수 있는 것은 바로 바꿈: (1) 별도 검토는 ADR 0026의 크레이트에서 **제품 동작**이 바뀐 꾸러미에만 한 번. 시험, 도구, 글, 문서에는 붙이지 않는다. (2) 검토의 경미한 지적으로 새 꾸러미를 만들지 않는다. 차단과 주요만 고친다. (3) 지시에 변이, 앞뒤 대조표, 시간 재기를 요구하지 않는다(속도 꾸러미의 시간 재기는 한 번). 보고는 짧게. (4) 문서만 고치는 꾸러미와 계약만 쓰는 꾸러미를 따로 내지 않는다. 설명서와 사양서는 큰 묶음이 끝날 때 한 번. (5) gate 개선은 GATE-SLIM에서 멈춘다. (6) 소유자에게는 push, 막힘, 결정이 있을 때만 알린다. 소유자에게 물은 것: 꾸러미의 핵심 gate를 빼고 전체 gate 한 번으로, 자체 시험은 gate 코드가 바뀔 때만.
- 2026-12-08: 도는 작업 가운데 P3-C2A(세션 정지의 안전 계약)와 GATE-SLIM의 변이 시험을 가리켜 「1,4는 너무 과한거같아」 → 둘 다 지금 있는 것으로 짧게 끝낸다. 앞으로 지시에 변이를 돌리라고 적지 않는다. 계약의 빈자리는 따로 계약 꾸러미(ADR, 손 사례, 검토)를 내지 않고 구현 꾸러미의 지시에 짧은 규칙으로 적는다.
- 2026-12-07: 「gate 너무 오래걸려」, 「프로세스 개선이 필요할듯」 → 주도 세션: 전체 gate와 다음 꾸러미를 겹쳐 돌리기로 했다가 거둠(시험이 느려지고 흔들림이 늘었다): 전체 gate는 다른 worktree의 시험이 돌지 않을 때만, push는 PASS 뒤. 제안 셋에 소유자 「셋다 진행」: (1) 수정 회차의 핵심 gate 생략(바꾼 크레이트 시험·clippy, 병합 뒤 전체 gate. 지금부터) (2) cargo 작업 수 2→4와 절차 문서·ADR 0073(GATE-JOBS, merged main 6716078c) (3) 느리고 흔들리는 시험(진단 GATE-DIAG 끝, 고침 GATE-TEST merged 9e0c6239, GATE-SPAWN merged e835b468, GATE-FIX merged 46b140a5, SIM-REAP merged 9fe95c17, 시험 나누기 GATE-SPLIT merged 99644739).
- 2026-12-07: 개발 프로세스가 긴 까닭을 묻고 권장 셋에 「1,2,3 진행」 → (1) gate 정책을 바꾸지 않은 꾸러미는 main 사본 핵심 gate를 빼고 병합한 뒤 전체 gate 한 번으로 판정한다(전체 gate PASS 전에는 push하지 않는다. 실패하면 그 꾸러미에 고침). gate·정책·tools·ops를 바꾼 꾸러미는 지금처럼 main 사본 핵심 gate와 자체 시험. (2) 화면 크레이트를 고치는 꾸러미의 범위 파일에 `crate hbs_cli`(언어 원본 시험)를 늘 넣는다. (3) 꾸러미를 한 번에 끝나는 크기로 작게 자른다(물결 3은 묶음 하나씩). `lead.md` 8절의 글은 물결 끝의 문서 정리 꾸러미가 고친다(이 지시가 앞선다).
- 2026-12-06: UXR 리뷰를 본 뒤 "모두 권장대로 진행해줘" → 물결 0~1부터 차례로, F5는 디버그 시작, OS 알림은 작업 표시줄 깜박임(소리·설정 없음), 처음 화면은 오른쪽·아래 닫힘. ADR 0070(UXR-C1이 씀).
- 2026-12-06: "전체적으로 ui/ux, 사용성, ui/ux align 배치정리, 전체적으로 zed나 vscode와 비교해서 개선할점이 무엇이있을지 리뷰해서 정리", 이어서 "언어(영어,한국어) 설정 기능에 대해서 리뷰도 필요해. 언어 설정에 따라 전체적인 텍스트가 적절한 언어로 빠짐없이 설정이되는지" → 읽기 전용 리뷰 넷(Fable: 배치·정렬, 사용성, 기능 격차, 언어). 정리 `packages/UXR/review.md`(묶음 P1~P16, 언어 Q1~Q6, 물결 제안), 원문 `packages/UXR/A~D`. 꾸러미는 소유자의 방향을 받은 뒤.
- 2026-11-19: "그대로 계속 진행해줘. 멈추지말고 구현까지 진행", "끝가지 진행", "완료될때까지 진행". 주도 세션은 묻지 않고 이어간다. 소유자에게 남기는 것은 문서가 소유자 몫으로 정한 것뿐이다.
- 2026-11-28: "카드나 박스 같은 곳에 둥근 모서리 디자인은 지양"(ADR 0046). 앱, README 그림, 게시하는 페이지 모두. 토글 스위치는 예외(아래 2026-11-29).
- 2026-11-28: AI 조작의 남은 후속까지 진행(끝남).
- 2026-11-29: "계정 전환했으니 계속 진행". 경미한 후속 후보의 정리 FU로 했다(끝남).
- 2026-11-29: "토글모양은 모서리가 둥글어도 될거같아". 미리보기 페이지(https://claude.ai/artifact/9cCHVUn3HunGBEJTVS5jn6, 코드의 값으로 그린 그림)의 세 안(각짐, 알약(권장), 조금 둥글게) 가운데 「"조금 둥글게"가 제일 나은듯」: 스위치의 바탕 0.25 rem, 손잡이 0.125 rem. 꾸러미 TGL-SOFT, ADR 0050.
- 2026-11-29: "한가지 지침사항 추가할게. 커밋 메시지는 영어로 진행해줘." 이어서 "by claude 같은거 넣지 말고 그냥 핵심내용들만 넣어줘." → 영어, 핵심 내용만, 귀속 줄 없음. AGENTS.md Rev 21, lead.md 15절. 주도 세션과 두 Codex 세션 모두. 그 전의 커밋은 그대로.
- 2026-11-29: "codex 세션 하나 더열었어. astra 6.2 ultra 세션이고, 두개의 codex 세션 사용해서 병렬로 진행할 수 있으면 진행해줘." → UIX를 뼈대(UIX, w1:p2)와 내용 화면(UIX-B, w1:p8)으로 나눔.
- 2026-11-30: "기능 및 UI/UX 요구사항서를 코덱스에 넘겨서 블랙박스 검증 및 리뷰진행해줘" → 꾸러미 BB2-UI(화면과 UX, w1:p2)와 BB2-FN(기능, w1:p8). 공통 packages/BB2/common.md. 기준 main 66de98ec. 두 세션의 주간 한도 91%(2026-12-07 재설정).
- 2026-12-02: "제안한대로 진행" → 부하로 gate가 흔들리는 동안 새 꾸러미를 띄우지 않는다. LOAD를 병합한 뒤 조용한 상태에서 차례로: P2-C 병합 → PKX main 합침과 Fable 보안 검토 → main 전체 gate와 push.
- 2026-12-02: 소유자가 준 개선 문서 둘(기능·유즈케이스 개선 명세 IMP-001~013, 플랫폼 확장성 리뷰) "두 문서 확인해서 개선 계획 세워줘" → 계획 `packages/IMP/plan.md`, 결정 A~E 대기.
- 2026-12-01: "되도록 최대한 로컬 레포에 서드파티로 포함해서 깃에 올리면 좋겠어. 사용자는 github 사용하지 못할 수 있어" → 꾸러미 VENDOR(J98), BB3 고침 물결 병합 뒤 n5.
- 2026-12-01: "fable5.2를 통해서 기능,uiux 독립 검증 및 리뷰 진행" → 꾸러미 BB3(BB3-FN g2, BB3-UI g1), 검토 에이전트는 Fable 5.2. 공통 `packages/BB3/common.md`. 기준 main e63f52ee.
- 2026-12-01: "코덱스사용할때 astra 6.2 ultra로 사용" → Codex 세션에 맡길 때는 astra 6.2 ultra(창의 표시 GPT-6.2-Astra ultra)다. 지금 w1:p2, w1:p8이 그 모델이다. FU3는 Opus 에이전트로 했다(두 세션의 주간 한도).
- 2026-12-01: "모두 완료되면 휴대폰 배너 알람 보내줄래?" → 전부 끝나면(FU3-FIX-D 병합, 전체 gate PASS, push) 알림을 보낸다.
- 2026-12-01: "남은 것 모두 진행, 그리고 문서정리해주고, 독립 리뷰 진행해줘" → 꾸러미 FU3(물결 1 넷, 물결 2 FU3-DOC), 그 뒤 독립 리뷰. 공통 `packages/FU3/common.md`. 구현은 주도 세션이 띄운 Opus 에이전트다(두 Codex 세션은 주간 한도가 거의 참). 「하지 않기로 함」인 계약 변경 후보와 소유자 몫(눈, 실장비, 실제 AI)은 그대로 둔다.
- 2026-11-30: 소유자 리뷰(UIX 52a9d8d로 지은 앱): 처음 켤 때 왼쪽 Bench Configuration의 단추 늘어놓음, Run history만 큰 글자(글자 크기 일관성), Ctrl+= / Ctrl+- 확대·축소(Zed, VS Code처럼), 이어서 "UI/UX가 제안해준 것과 다른부분들이 있어보이는데 확인후 꼼꼼하게 개선해줘". ADR 0054(main 748106a, 68a02bd). 견본과 화면별 대조 189줄, 두 Codex 세션이 나눠 고침.
- 2026-11-29: 소유자가 앱을 띄워 보고 "GUI가 너무 허접한데? 이게 완성된거야?". 지적 넷(메뉴 막대, 왼쪽 프로젝트 트리, Zed다운 모양, 단추의 입체감)과 "codex에 맡겨서 개선". 설계안 승인 "좋아 개선안을 codex로 넘겨서 통째로 넘겨서 진행해줘. 모두 완료되면 한번에 리뷰진행. 직접 GUI를 실행해보면서 의도대로 구현되었는지 테스트할 수 있어야해", "사용 언어는 영어를 기본으로 진행해줘.", "codex 는 현재 herdr에 띄워져있는 astra 6.2 ultra 세션으로 진행", GUI 권한의 답 "찍기만 (권장)". ADR 0051, 0052. 꾸러미 UIX. 리뷰용 앱은 main `target\app\`(ff9eff7 판, 토글 변경 전).

## 소유자의 답을 기다리는 것
| # | 무엇 | 권장 | 상태 |
|---|---|---|---|
| L1 | 저장소 라이선스 | MIT OR Apache-2.0 | 답(2026-11-29) "MIT OR Apache-2.0(권장)". 닫힘: LIC main 1b556ee, ADR 0048. 제품 std 0.7.1도 같은 라이선스 |
| L2 | 앱 창의 바깥 모서리(Windows 11이 둥글게 그림) | 각지게 | 답(2026-11-29) "각지게(권장)". 닫힘: WIN-CORNER main 076b1d2, ADR 0049. 실물은 소유자 확인 J16 |
| L3 | 소스 빌드에서 앱 실행 폴더를 만드는 길 | 두 셸의 스크립트 하나 | 답(2026-11-29) "제안해준대로 만들어줘". 닫힘: APP-DIR main b4e9237(`ops\build-app.ps1`, `ops\build-app.cmd`, 출력 `target\app\`). 실물 창은 소유자 확인 M9 |
| U1 | UIX 화면 다듬기의 확인과 병합(packages/UIX/owner-check.md): 지금 판을 병합할지, R1~R4를 먼저 고칠지. 설명서 사진 후보 아홉 장의 채택 | 병합하고 R1~R4는 후속 | 답(2026-11-30) "지금 병합 (권장)", 설명서 사진 "다시 찍어 채택 (권장)". 닫힘: main 62171066(전체 gate PASS). 사진은 MAN-SHOT main 66de98ec(사진 아홉 장, 대체 글, 앞면과 색인의 사진 문장, 설명서의 판 6217106) |
| O1 | 장비 목록(모델과 연결 방식) | 다섯 타입 | 타입은 기본 다섯. 목록은 아직 없음(ADR 0030) |
| 그 밖 | 옛 CSV 명령의 대응표(ADR 0038의 5), OD-8 TRACE32 시점(권고 b), 한글 글꼴(지금은 IBM Plex Sans KR 둘과 D2Coding을 싣는다, `crates/hbs_ui/NOTICE.md`), gnu 툴체인 제거, Codex 업데이트 | 설계 15장 | 소유자 몫 |

## 소유자 확인 (사람의 눈, 실제 프로그램, 실장비)
- 목록: `packages/FR/owner-checks.md`(화면 A~M, J10~J18, M-README, M9, 실장비 R1~R8, 그 밖의 소유자 몫). 수용 체크리스트의 "소유자 확인 필요" 항목과 같다(main `docs/spec/requirements.md` 4장).
- 이번에 더함: GitHub에서 새 문서의 표와 Mermaid 그림이 그려지는 모양(M-README와 같은 확인).
- 설명서 사진은 MAN-SHOT(main 66de98ec)이 바꿨다. FU3 뒤 화면과의 어긋남과 더할 사진 자리는 `packages/FR/owner-checks.md` J15·3절.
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
| 7 뒤 | 전체 검토 FR과 수정 물결(71), cmd 준비, BB-X, AI 조작(계약 59)과 후속, 문서 정리, 각진 모서리, DOC-SET, L1~L3, FU, TGL-SOFT | c90f879, a603a55, b485853, 5ef0d50, 01eb4ec, 68a54fc, ea7c27f, 692a7ad, ff9eff7, 142a3a0 |

## 꾸러미 묶음: DOC-SET (끝)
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

## 경미한 후속 후보 정리 FU (끝, 2026-11-29)
공통 `packages/FU/common.md`, 판정 `packages/FR/judgment.md`의 「FU」 절.

| id | 내용 | main |
|---|---|---|
| FU-GA | 대화 닫기 검토의 경미 넷, 견본 창의 토글, 단계 보기의 층 시험 | 2dbda47 |
| FU-GB | 시작한 쪽의 글을 한 곳에서, 셸이 조립의 명령 id를 모르게, 시험 도움의 폴더 지우기 | af19d08 |
| FU-ENG | 적합성 실패 글의 두 언어, `state_result` 거둠, `templates.digests` 판 4 | 6ca81d7 |
| FU-RUN | 값의 글을 `hbs_station` 한 곳에서, 닫힌 벤치 연결의 모니터 머리 | db033b9 |
| FU-TOOL | gate의 새 단계 `links`, 앱 실행 폴더의 배치를 gate에서, `invoke-path` 규칙, testBins, `hbs_rpc` 시험 하나 | e7fef78 |
| FU-LANG | 프로젝트 파일의 입력 한도 글을 창의 언어로, `WireError::message_in` | 80c44b1 |
| FU-RUN2 | 실행 패널의 벤치 값에 그 능력의 검증 수준(`hbs_station` → `hbs_catalog`) | 9b3e1bb |
| FU-LIM | 한도 있는 읽기가 넘은 한도를 값으로(`InputError::Limit`) | 2461e1b |
| FU-DOC | 문서 몫 모두, 깨진 링크 여섯, 이어받기 안내 | fbc03dc, 상태 칸 ff9eff7 |

## 화면 다듬기 UIX (Codex 세션 하나, 끝에 한 번 리뷰)
ADR 0051(누가, 어떻게, GUI 실물 확인은 찍기만), ADR 0052(화면 설계), ADR 0053(확정 견본: 입체감 설정, 기본 One Dark·은은한 그림자·UI 14, 정보 구역, Details, 테스트 스크립트 중심 트리, 슬롯·다이어그램·CSV 보기). 지시 `packages/UIX/brief.md`(「추가 1」), 확정 견본 `packages/UIX/ui-mock.html`(6판, 페이지 https://claude.ai/artifact/9EbXhkGu1UP9P3X5uyV7VU)과 `button-depth.html`, 처음 설계안 `packages/UIX/design.md`(페이지 https://claude.ai/artifact/59xw44kvffbeKy7WfLbfq9), 진행 `packages/UIX/status.md`(Codex가 고침).

| id | 내용 | 차선 | 상태 | 다음 |
|---|---|---|---|---|
| UIX | 뼈대, 수정 회차(52a9d8d, main 사본 핵심 gate PASS), 소유자 리뷰 회차(ADR 0054, `packages/UIX/owner-review.md`, `fix-2.md`): 키트·셸·설정 창·환영·메뉴·확대 키·장면·문서 67c0e5c~048ba4a | g1, Codex w1:p2 | merged(main 62171066, 전체 gate PASS, 소유자 답 "지금 병합". fix-6 끝 33110858: 자기 worktree gate PASS(2,769), main 사본 핵심 gate PASS, 앱 다시 지음. G1~G8 고쳐짐(`final-3.md`), 남은 것 R1~R4와 경미 목록 `owner-check.md`. 앞: fix-6 G1~G8, 판정 J65~J67 `owner-review-5.md`. fix-5 끝 474e40c9는 자기 worktree gate PASS(2,765)와 main 사본 핵심 gate PASS, 확인에서 F 17 고쳐짐·2 일부, 소유자의 세 지적 풀림, 새 주요 셋(코드 글꼴 칸의 글자 아래 잘림, 도구 줄 진단 수 붙음, 블록 머리 굵기). 앞: fix-5 마지막 고침 F1~F19, 판정 J56~J64 `owner-review-4.md`. fix-4 끝 2b559804는 자기 worktree gate PASS(시험 2,760)와 main 사본 핵심 gate PASS. 네 번째 대조에서 앞의 고칠 줄 77 가운데 고쳐짐 61·일부 15·그대로 1·나빠짐 0, 새 차이 44(겹침을 뺀 주요 8: +4 배치 여섯, CSV 거부 Original 열, 권한 카드). fix-3 끝 46e83e37은 main 사본 핵심 gate PASS(첫 실행은 `hbs_runs` fx_ask3 (b)의 보낸 순서 경합으로 실패, 다시 PASS). 세 번째 대조에서 앞의 고칠 줄 129 가운데 고쳐짐 94·일부 34·그대로 1·나빠짐 0, 새 차이 39(주요 5), 판정 J45~J55 `owner-review-3.md`) | 끝 보고 → 주도 세션이 견본과 화면별 다시 대조 → main 사본 핵심 gate → 앱 다시 짓기 → 소유자 확인 → 병합 |
| UIX-B | 내용 화면. 소유자 리뷰 몫(`packages/UIX-B/fix-2.md`) 9e61006e | g2, Codex w1:p8 | merged(UIX에 08850106으로 합친 뒤 main 62171066. fix-6 끝 7cb5c6f2) | 끝나면 UIX가 합치고 마무리 |

## 두 번째 블랙박스 검토 BB2 (끝, 2026-11-30)
소유자 요청 "기능 및 UI/UX 요구사항서를 코덱스에 넘겨서 블랙박스 검증 및 리뷰진행해줘". 공통 `packages/BB2/common.md`, 판정 `packages/BB2/judgment.md`, 기록 `packages/FR/judgment.md`의 「BB2」.

| id | 내용 | 차선 | 상태 | main |
|---|---|---|---|---|
| BB2-UI | 화면과 UX의 블랙박스 40건(맞음 31, 어긋남 2, 확인 못함 7)과 검토, 결함 F1~F13 | g1, Codex w1:p2 | 끝(수정 필요) | — |
| BB2-FN | 기능의 블랙박스 240건(맞음 210, 어긋남 5, 확인 못함 25)과 검토, 결함 F1~F6(차단 2) | g2, Codex w1:p8 | 끝(수정 필요) | — |
| BB2-FIX-FN | FN-F1~F6, UI-F8(차단 셋: 프로젝트 밖 경로, 롤백, 경계 검사), 계약 59의 두 줄. 수정 회차 둘(J68~J72), 교차 검토 PASS f9b1ff17 | g2, Codex w1:p8 | merged | 9965fd4b |
| BB2-FIX-UI | UI-F1~F7, F9~F13, 문서 넷(FS-DUT-10과 설계 10장 표, FS-DUT-6과 설명서, UX §2.1.2, 설명서 CSV). 끝 1ea95dff(자기 gate PASS 3,197, main 사본 핵심 gate PASS) | g1, Codex w1:p2 | merged | b93b2d44(전체 gate PASS 6,663) |

## 남은 후속의 정리 FU3 (2026-12-01)
소유자 요청 "남은 것 모두 진행, 그리고 문서정리해주고, 독립 리뷰 진행해줘". 공통 `packages/FU3/common.md`, 판정 `packages/FR/judgment.md`의 「FU3」. 기준 main b93b2d44.

| id | 내용 | 차선 | 상태 | 다음 |
|---|---|---|---|---|
| FU3-PLAN | J47 CSV 대응 없음의 사유(`Unmapped`), J67·review-2 F10 계획·변환의 구조를 뷰에(`hbs_plan::words`, `csv_table`), 동작 아래 창의 표기(J74), R1~R3, 단계·다이어그램·CSV 거부 화면의 경미 | g1, Opus | merged(main fd9a222e. 끝 569927ec, 자기 gate PASS, main 사본 핵심 gate는 첫 실행에서 `hbs_cli` 팩 적합성 시험의 기한으로 FAIL(FU3-ENG L2로 넘김), 다시 PASS. 이의 셋과 요청 넷은 J77) | 물결 끝의 전체 gate |
| FU3-UI | 견본과의 경미(트리·패널·검토·팩·아래 패널·권한 카드·확대 장면), 낡은 결과의 구분, 꺼진 동작마다 이유, 장면 결정성, fx_ask3·operate 시험의 사건 촉발, 작은 글과 `read_profile_chain_in` 거두기, `hbstudio.md`의 `Path::is_file` | g2, Opus | merged(main 0a894965. 끝 90f307f1, 자기 gate PASS 2,404, main 사본 핵심 gate PASS. 이의 셋 받아들임: 환영의 빈 상태, +4의 DUT 이름, 팩 관리자의 같은 이유 한 줄) | 물결 끝의 전체 gate |
| FU3-ENG | 엔진 끝 코드(J73, J75, J76), 부하에 민감한 `hbs_cli` 시험의 심장박동, 전송 글 한 곳(`hbs_rpc` `said`), 콘솔 언어의 적합성 이유, 드라이버 글 | n1, Opus | merged(main 5c763369. 별도 검토 수정 필요 → 수정 회차 f83ffd86(L1, L2, F1~F8) → main 합치기 277ca785, main 사본 핵심 gate PASS. 물결 1의 전체 gate PASS 6,709) | — |
| FU3-TOOL | 앱 실행 폴더의 제3자 고지문(UIX J8), gate 자체 시험이 봄 | n4, Opus | merged(main e9141a23. 끝 ff74534b, main 사본 핵심 gate와 자체 시험 408 PASS) | FU3-ENG는 이 main을 합쳐 base를 옮긴다(gate 정책이 바뀜) |
| FU3-KIT | 계획 낱말 한 곳(`hbs_plan::words`), `CsvTable`·`CsvRow`의 이름, 키트 라벨 줄 상자 1.4 em(글자 아래 잘림), Rows 1.9 rem·Timeline 역할 행 2.4 rem, `hbs_ui/NOTICE.md`, 대화 통로 글(`said`)(J80) | g2, Opus | merged(main 06c63792. 끝 ce116ec9, main 사본 핵심 gate PASS) | — |
| FU3-LIC | 링크되는 외부 패키지 263개의 라이선스 본문(묶은 본문 161)을 `third-party/`와 앱 실행 폴더 `notices\third-party\`에, 어긋나면 gate 실패, 다시 짓는 `tools\third-party.ps1`(J79) | 물결 2, n4, Opus | merged(main 7edf2ef9. 끝 f2fc1733, main 사본 핵심 gate와 자체 시험 435 PASS. 물결 2의 전체 gate PASS 6,715) | — |
| FU3-DOC | 문서 정리: 물결 1·2 보고의 문서 몫, 이어받기 안내(기준 7edf2ef), 기능 사양서·실행 구조·코드 지도·설명서·설계 목차 D3·절차 문서(J79, J81) | g1, Opus | merged(main 76d88d55. 그 판의 전체 gate가 두 번 적합성 기한 시험으로 FAIL → FU3-CONF 뒤 PASS) | — |
| FU3-CONF | 제품 드라이버로 적합성을 돌리는 시험 열다섯이 같은 시험 바이너리 안에서 혼자 돈다(`hbs_testkit::supervise_alone`), 대역 DLL의 경합(J82, J83). 시험만 | n1, Opus | merged(main baf777ae, 전체 gate PASS 6,722) | — |
| FU3-REVIEW | 독립 리뷰: main 66de98ec 이후 전체. 렌즈 넷 모두 수정 필요(A 차단 1·주요 2·경미 4, B 주요 2·경미 2, C 주요 2·경미 23, D 주요 1·경미 6). 판정 `packages/FU3-REVIEW/judgment.md`(J84~J87) | — | 끝 | 고침 넷 |
| FU3-FIX-A | AI 조작 글의 자리(A-F1, J84), 경로 거부의 까닭(J85), 벤치 실행 파일 이름, 진단의 층 이유, 계약 표면, AI 실행은 대신 저장하지 않음(J89 N1), 정거장 글의 자리(N2), 작업 폴더(N3) | g1, Opus | merged(main 899fadf5. 끝 12780d2a, 렌즈 A 재검토: 앞 결함 해결, 새 R-F1·R-F2는 FU3-FIX-E로) | — |
| FU3-FIX-E | 엔진이 쓴 글의 자리(J91): 적재 거부 글의 호스트 경로(R-F2 차단), 다이제스트 불일치 글의 최종 이름(R-F1), 계약 59 §7(J94 E-F1의 찾는 꼴, E-F2의 묻히는 낱말), 문서 몫 | g1, Opus | merged(main e63f52ee. 코드 7b591a3e는 렌즈 A 재검토 PASS, 문서 38407a63, main 합치기 78581155. 전체 gate PASS 6,774) | — |
| FU3-FIX-B | 도구 줄 겹침(J86), 잘린 덩이 툴팁(J87), 첨부 줄, 팩 글 한 곳, Timeline 역할 크기(J80), 프로젝트 범위 신선도(J81), 뷰 시험 C-F2·F11~F17·F22·F24, 뷰 계약 D-F2·F3 | g2, Opus | merged(main 3495a78a. 끝 c4ce15c7, main 사본 핵심 gate PASS, J88) | 물결 끝의 전체 gate |
| FU3-FIX-C | 끝 코드 글(A-F6), 빈 글 채움(A-F7), 감독기 밖 시험(C-F1), gate third-party 배선과 스크립트 시험(C-F3·F4), 심장박동·기다림·끝 코드 시험(C-F5~F10), fixture(C-F23) | n1, Opus | merged(main c9fed135. 끝 e5fe4473, main 사본 핵심 gate PASS, 자체 시험 441 PASS, J90) | 물결 끝의 전체 gate |
| FU3-FIX-D | 문서: 설명서 AI 줄(D-F4), lead.md·CLAUDE.md의 Codex 예외(D-F5), 목차(D-F6), 기능 사양서(D-F7), ux.md 새 고정 글, 이어받기 안내(기준 커밋, 76d88d55, 새 열린 줄), TS-11, 고침 넷의 문서 몫 | g2, Opus | merged(main 811cd59f. 끝 d108d867, main 사본 핵심 gate PASS, J92) | — |

## 개선 계획 IMP (2026-12-02)
소유자가 준 문서 둘(기능·유즈케이스 개선 명세 IMP-001~013, 플랫폼 확장성 리뷰). 계획 `packages/IMP/plan.md`, 소유자 결정 J112(A 코드 명령 먼저, B CSV 초안 모드, C 포터블 ZIP, D 1단계 바로·2·3단계 설계 초안 먼저). E(서명 인증서)는 답을 기다린다. 설계 초안의 결정 J113(zip 설치 넣음, 계산 계약 넓힘+정규식, 세션 update, 나머지 권장안).

| id | 내용 | 차선 | 상태 | 다음 |
|---|---|---|---|---|
| ONB-1 | 준비와 빌드의 진입: git 없는 트리, MSVC 자동 선택, 운영 배치와 일반 빌드의 분리(훅, `jobs`), 실행 정책 진단(IMP-001·002·012·010) | n1, Opus | merged(main 7cdbb496. 끝 12016f89, 새 gate의 전체 모드 PASS, 훅 다시 설치) | — |
| ONB-2 | 개발 빌드 앱 폴더, 포터블 ZIP, 디버거 팩과 화면 안내(IMP-003·013) | g1, Opus | merged(main 67c119a1. 끝 730ff7b9, 수정 회차 둘, 자체 시험 590 PASS, J115) | — |
| DRAFT-2 | 설계 초안: 로컬 벤치 층, 배치, 팩 UX, CSV 초안 가져오기, 계산 코드 명령 | Fable | 끝(`packages/DRAFT/DRAFT-2.md`), 소유자 결정 J113 | — |
| DRAFT-3 | 설계 초안: 세션 자원·아티팩트·가림, 비-바이트 적합성, 디버거 확장 | Fable | 끝(`packages/DRAFT/DRAFT-3.md`), 소유자 결정 J113 | 2단계 뒤 P3-C1 |
| CSVD | CSV 초안 가져오기(`unconverted`, 다시 변환, 대응표 판 2), ADR 0056, 계약과 N 구현 | n5, Opus | merged(main 5a2a8dd1. 끝 b72007f6, 수정 회차 1, main 사본 핵심 gate PASS, J114) | CSVD-G |
| P2-C | 2단계 계약 변경: 로컬 벤치 층, 실행 묶음, 계산 코드 명령, 기록 판 5, ADR 0057~0059 | n4, Opus | merged(main 6fb47d9a. 끝 161358c1, 수정 회차 셋, J116) | LB-N, CALC-N1·N2, SUITE-N1·N2 |
| TOK | 흔들리는 빌드 자리 자체 시험 `tokens-vanishing-slot-file-is-busy`의 원인과 결정적 고침 | n1, Opus | 보고(01e6b263, 자체 시험 554 PASS, J117: PowerShell 5.1 컴파일 꼴의 catch 고르기 결함) → merged(main 4a06dde4) | PS1-CATCH(모든 .ps1에 규칙) |
| LOAD | 부하에서 흔들리는 hbs_cli 시험 셋(제어 파이프, 경쟁 연결, 디버그 수동 읽기)의 원인과 결정적 고침 | n1, Opus | merged(main 09a8b37b. 끝 25eee54e, J119) | LOAD-2, LOAD-3 |
| DRAFT-KEY | 키보드 단축키(키 조합, Zed 같은 사용성, 사용자 키 설정) 설계 초안(IMP-014, J125) | Fable, 읽기만 | 끝(DRAFT-KEY.md), 소유자 결정 J126 | KEY-C → KEY-N1·N2 → KEY-G1·G2·G3 |
| KEY-C | 키보드 단축키의 계약 변경(ADR 0064·0065, 동작 id·키 정책 표, hbs_keymap 골격, 손 fixture) | g1, Opus | merged(main 963e6bc4. 끝 6413a547, 안전 검토 J133·J136·J137) | KEY-N1·N2 |
| CALC-N2 | hbs_cmd_calc 프로그램, 제품 팩 calc, 정규식 의존과 vendor(ADR 0059) | n5, Opus | merged(main 68be7acc. 끝 bf9c9662, J138. tools를 바꾼 꾸러미라 병합 뒤 전체 gate로 확인) | CALC-G |
| SUITE-N1 | 실행 묶음: 복호·계획·엔진·기록(ADR 0058) | n4, Opus | merged(main fd6dc872. 끝 b2212cbc, 검토 J143·J146) | SUITE-N2 |
| KEY-N1 | hbs_keymap 구현: 키 문법, 파일 풀기, 유효 표, 충돌, 정책 | n1, Opus | merged(main 635f655f. 끝 937c8160, 검토 PASS J144) | KEY-G1 |
| KEY-N2 | hbs_files 행 패치(키 파일) | g2, Opus | merged(main 4bea6f1a. 끝 abb70b98, 검토 PASS J144·J145) | KEY-G2 |
| KEY-G1 | 키 등록, 적용 함수, chord, 대기 표시, 키 표시, 벤치 다시 실행 확인 | g1, Opus | merged(main ac3e79c9. 끝 5777c196, 안전 검토 J149·J153) | KEY-G2, KEY-G3 |
| SUITE-N2 | 실행 묶음의 명령줄과 여러 기록의 내보내기 | n4, Opus | merged(main 9b230f7c. 끝 8b8d4235, J147) | SUITE-G |
| LB-G | 로컬 벤치 층의 화면(앱이 로컬 층을 보냄, 값마다의 층, 이 PC 구역) | g2, Opus | merged(끝 4bd5eddf, J151) | — |
| ENG-LATE | 늦은 안전 전용 재시작 결과(J128) | n1, Opus | merged(끝 2a3b174d, 안전 검토 J150·J155) | — |
| PS1-CATCH | tools·ops 스크립트의 catch 절 셋 이상 금지(J117) | n4, Opus | merged(main b277f79a. 끝 7cb77a94, J152) | — |
| LOAD-4N | hbs_cli의 흔들리는 시험 둘(J148) | n5, Opus | merged(끝 fd3d70bd, J154) | LOAD-5 |
| CALC-G | 계산 코드 명령의 화면: 출처 칸, 도움말 카드, 완성 | g2, Opus | merged(main b5cd2fac. 끝 0b9b3d3b, J156) | — |
| KEY-G2 | 설정 창의 키 편집기(목록, 찾기, 녹화, 쓰기) | g1, Opus | merged(main 5ee40f06. 끝 3bf25401, 안전 검토 수정 회차 1, J159·J163) | — |
| KEY-G3 | 편집기·찾기 막대·완성의 키를 유효 표로(J126의 2) | g1, Opus | merged(main a63e1691. 끝 ca469ce8, 안전 검토 수정 회차 1, J168·J171) | — |
| MON-FIX | 모니터가 다음 실행으로 넘어갈 때 옛 값(J127) | g2, Opus | merged(main e1bda05c. 끝 9895a1c7, J166) | MON-FIX2(조립 RunFacts, 실행 패널 들여다보기) |
| CSVD-G | CSV 초안 가져오기 화면, 다시 변환, 탭 표시, 팩 관리자의 대응표 줄, Timeout 머리 알림 | g2, Opus | merged(main d3d22983. 끝 c118e437, J173) | — |
| MON-FIX2 | 같은 엔진 세션의 같은 실행 id 다음 실행(조립 RunFacts, 실행 패널 들여다보기) | g1, Opus | merged(main d7f66696. 끝 4d6b150e, J176) | — |
| PKG-HINT-G | 팩 관리자의 꺼진 단추 이유에 다음 할 일(R-11, J172) | g1, Opus | 보고(4e65bf5e, J179) → 시험 하나가 120 s 한도 → 수정 회차 1에서 이의(부하, 같은 조건 A/B 같음) 받아들임(J183) | merged(main 404381cd. 끝 4e65bf5e, J179·J183) | — |
| SLOT-N3 | CSV 변환의 슬롯 꼴·순서 기대·끝 읽기·부재 기대, 대응표 판 4 | g1, Opus | merged(main 9a3d3bd9. 끝 1319d37b, J188) | 기준 6은 SLOT-N2 뒤(SLOT-G) |
| LOAD-8 | hbstudio 화면 시험의 부하 경합(J184), 사람 물음 타이머 결함 | g1, Opus | merged(main a5a8448a. 끝 cc3304ac, J193) | — |
| LOAD-9 | N 크레이트의 사례 한도가 짧은 프로세스 시험(J191) | n5, Opus | merged(끝 88654679, J196) | LOAD-10 |
| LOAD-10 | 남은 실시간 실패 셋(gdb 잘린 답, std 터널 기한, cli 콜백) | n4, Opus | merged(main a886518e. 끝 59e63584, J199) | cli 팩 프로세스 시작은 3단계 |
| SUITE-G | 실행 묶음의 화면: 탐색기, 실행 설정, 결과의 항목 묶음 | g2, Opus | merged(main 2c6cec2d. 끝 93b0c890, J162) | — |
| CLEAN-1 | 저장소의 레거시·불필요 파일 정리(소유자 요청) | n4, Opus | merged(main bc3c75bb, J160) | — |
| REV-CSV1 | 외부 CSV: Timeout 별칭, 0번·0x 번호, 채널 이름 표 `[roles]`(대응표 판 3), 다른 팩의 타입에 매핑, ADR 0066(R-01·02·03·07, J161·J164) | n4, Opus | merged(main a3393e99. 끝 195ef2df, J169) | — |
| SLOT-C | 슬롯 기준 시간·순서 기대·끝 읽기의 계약 변경, ADR 0067(J164) | n4, Opus | merged(main 2619a051. 끝 9a921904, J174) | — |
| SLOT-N1 | 슬롯·순서 기대·끝 읽기의 문법과 계획, 키워드 33, SLOT-N2 전 실행 거부 | g2, Opus | merged(main ff0cd7d9. 끝 58763e0e, 회차 2, J177·J178) | — |
| SLOT-N2 | 엔진의 슬롯 실행, 기록 판 6, 내보내기, StatusWord, 거부 없앰 | g2, Opus | merged(main db58e7d8. 끝 33a1ee31, 별도 검토 회차 3, J189·J192·J194·J195) | — |
| SLOT-G | 슬롯의 화면, SLOT-N3 기준 6, 계약 fixture 줄 번호 | g1, Opus | merged(main e69884a4. 끝 fa5405d1, J198) | — |
| E-C | 사내 AllSigned PC의 Rust 네이티브 gate 계약과 비계, ADR 0069 | n1, Opus | merged(main a4a0c36c. 끝 5cf286f7, J200) | — |
| E-1 | 네이티브 gate로 inputs·toolchain·paths·format(+J122 setup.md) | n1, Opus | merged(main 3145b770. 끝 05357a60, 자기 gate PASS, 자체 시험 677 PASS, 병합 뒤 전체 gate PASS. ADR 0069 끝 코드 표의 넘김 4는 E-4) | E-2 |
| P3-C1 | 3단계 계약 1: 세션 자원·집계·아티팩트 선언, secret, update·h.state, ADR 0061·0062 | n4, Opus | merged(main 997706f6. 끝 3ba155ca, J202) | — |
| P3-C2 | 3단계 계약 2: 묶음 E, basis, 아티팩트, 기록 판 7, 엔진의 세션 몫 | n5, Opus | merged(main 1dbee07e. 끝 8c04b3cc, main 사본 핵심 gate PASS, 전체 gate PASS. P3-N1 시험의 예외 줄은 이 꾸러미가 지움) | P3-N2·N3·N4·N6 |
| P3-N1 | 3단계 구현 1: 선언과 언어(schema·catalog·script·plan·workspace), 단계 거부 | g1, Opus | merged(main c95f9812. 끝 4903592c, J207) | — |
| DOC-REV | 문서 정리(J151~J198의 문서 몫, 설계 6.7, 이어받기 안내, 소유자 확인 목록) | n5, Opus | merged(main 8ad22ed8. 끝 3057e235, J201) | — |
| REV-CRT | 배포본 VC++ 런타임: 정적 CRT(R-12) | n5, Opus | merged(main a56b2e76. 끝 9d37eb62, J170) | 문서 둘(문서 정리) |
| REV-HINT | 팩 설치·허용 오류의 다음 할 일 안내(R-11) | n1, Opus | merged(main d29a2b4e. 끝 c21e6435, J172) | PKG-HINT-G(팩 관리자 단추 이유) |
| LOAD-5 | hbs_cli의 부하에 흔들리는 시험(peer, bench rehearsal 셋, J165의 다섯) | n5, Opus | merged(main 916ccfcf. 끝 87aed1e0, J175) | — |
| LOAD-6 | hbs_cli의 같은 꼴로 남은 실시간 시험(J175) | n5, Opus | merged(main 67295abc. 끝 fe6ae5e0, J182) | — |
| LOAD-7 | 팩 적합성 통합 시험의 부하 민감성(J183) | n5, Opus | merged(끝 7f4bf982, J186) | — |
| REV-DBG-C | 디버거 팩 적합성 상대의 계약(RSP 가상 타깃, TRACE32 관찰만), ADR 0068(R-10, J161) | n4, Opus | merged(main 8b624e56. 끝 fda6c839, J180) | — |
| REV-DBG-N | RSP 가상 타깃 상대, gdb 터널과 잃은 대응 뒤 disconnect, pack test | n4, Opus | merged(끝 5ae06318, 별도 검토 수정 회차 1, J187·J190) | — |
| DRAFT-REV2 | 슬롯 시간(`slot W`, 격자)과 순서 기대(`then`), 끝 읽기, F-1·F-3(`DRAFT/DRAFT-REV2.md`). 소유자 답: 넘김은 경고와 로그, 격자 지킴(J164) | Fable | 끝 | SLOT-C → SLOT-N1 → SLOT-N2·N3 → SLOT-G |
| DRAFT-REV | R-03~07, R-10, E 설계 초안(`DRAFT/DRAFT-REV.md`). 소유자 답 J161: WindowTime은 반드시 지킴(근사 안 버림), 순서 기대 추가, TRACE32는 관찰만, E는 온전한 gate(Rust) | Fable | 끝 | REV-DBG-C, E-C |
| LB-N | 로컬 벤치 층 구현(ADR 0057) | n4, Opus | merged(main 41d2bc09. 끝 6460c538, 안전 검토 J131·J135) | LB-G |
| CALC-N1 | 계산 코드 명령의 계약 넓힘: 선언·계획·엔진·전송·기록(ADR 0059) | n5, Opus | merged(main fe888138. 끝 c4227260, J132·J134) | CALC-N2 |
| LOAD-2 | 데모 팩 200 ms 계열 hbs_cli 시험 여덟(J75-3) | n1, Opus | merged(main ef978961, J128. gate 둘째에 PASS) | ENG-LATE |
| LOAD-3 | 부하에서 떨어지는 hbstudio 시험(심장박동 임대와 gpui 시험 시계, J78·J82) | g1, Opus | merged(main 72a92231, J127) | MON-FIX, LOAD-4 |
| PKX | 팩 설치 UX와 zip 설치(다이제스트 필수), ADR 0060, 보안 별도 검토 | g2, Opus | merged(main e4715f8c. 끝 8f2556db, 보안 검토 PASS, J121·J129) | — |
## 세 번째 블랙박스 검토 BB3 (Fable 5.2, 2026-12-01)
소유자 요청 "fable5.2를 통해서 기능,uiux 독립 검증 및 리뷰 진행". 공통 `packages/BB3/common.md`, 판정 `packages/BB3/judgment.md`(J95~J97), 고침 공통 `packages/BB3-FIX/common.md`. 기준 main e63f52ee.

| id | 내용 | 차선 | 상태 | 다음 |
|---|---|---|---|---|
| BB3-FN | 기능 블랙박스(실행 약 330회)와 리뷰. 차단 0·주요 5·경미 14 | g2, Fable | 끝(수정 필요) | 고침 |
| BB3-UI | 화면 리뷰(B) 주요 4·경미 8. 장면 그림(A)은 화면 잠김으로 못 함 | g1, Fable | B 끝(수정 필요), A 보류(J97) | 소유자가 화면을 풀면 그때 main으로 A |
| BB3-FIX-OP | AI 조작과 글의 자리: FN-F3=UI-F2, FN-F4, FN-F5=UI-F3, UI-F4, FN-F11·F14·F16, UI-F9·F11의 조작 몫, J96의 6·7·12 | g2, Opus | merged(main 9b07295a. 끝 517d6b61, main 사본 핵심 gate PASS, J101) | — |
| BB3-FIX-UI | 화면: UI-F1, F5~F12, J96의 8·9·10 | g1, Opus | merged(main fddf8d78. 끝 712fd84f, main 사본 핵심 gate PASS, J102) | — |
| BB3-FIX-FN | 기능: FN-F1·F2·F6~F10·F13·F15·F16, 중복, J96의 1~5 | n1, Opus | 보고(25b22d63) → 수정 회차 1 df284be9(N1, 자기 gate PASS, J100) → 별도 검토 PASS(Fable, J103) → merged(main 5c68526e, main 사본 핵심 gate PASS) | — |
| BB3-FIX-TOOL | 도구: FN-F17~F19 | n4, Opus | merged(main 70e1c3ed. main 사본 핵심 gate와 자체 시험 448 PASS, J99) | — |
| VENDOR | 외부 패키지 소스를 `vendor/`에(Windows 빌드에 쓰이는 것만 코드, 나머지는 매니페스트만), cargo는 오프라인, gate가 지킴, 툴체인 오프라인 설치의 문서(J98) | n5, Opus | merged(main 6288a539. 끝 46da8423, 새 gate의 전체 모드 PASS 6,825와 자체 시험 488 PASS, J108) | — |
| BB3-FIX-REST | `hbs_view_run`의 막대 둘과 계획 낱말, 메뉴 「보기 → 원문」의 이름(J102), 예제 주석 | g1, Opus | merged(main 6756685e. 끝 ac884ae5, main 사본 핵심 gate PASS) | — |
| BB3-FIX-PROP | `hbs_plan` 속성 시험의 `KINDS`에 빠진 `SourceNotSampled`(J108) | n1, Opus | merged(main 1862ff40. 끝 3248df45, 수정 회차 1, main 사본 핵심 gate PASS, J110) | — |
| VENDOR-DOC | `AGENTS.md`(보호 `vendor/`, 오프라인 빌드, Rev 22), `lead.md` 4절, ACC-7.1과 설계, 코드 지도·기능 사양서·설명서·실행 구조·이어받기 안내(J108) | g2, Opus | merged(main 81ad2942. 끝 323aa750, 수정 회차 1, main 사본 핵심 gate PASS, J109·J111) | — |
| BB3-FIX-DOC | 설명서·기능 사양서·코드 지도·실행 구조·이어받기 안내·용어집(다섯 보고의 「문서에 고칠 것」, J101·J102·J103) | g2, Opus | merged(main b374e838. 끝 f598dd0b, main 사본 핵심 gate PASS, J104) | — |
| BB3-FIX-TAIL | `held_path.rs` 주석(J101), 검토의 `ErrorKind` 글(J85), `No record selected` 한 꼴(J104) | g1, Opus | merged(main 41b91350. 끝 d2860e0a, 수정 회차 셋, main 사본 핵심 gate PASS, J105~J107) | — |
## 소유자 결정 2026-11-29: 토글 스위치의 모서리
판정 `packages/FR/judgment.md`의 「TGL-SOFT」.

| id | 내용 | 차선 | 상태 | main |
|---|---|---|---|---|
| TGL-SOFT | 토글 스위치(토글과 트리 행)의 바탕과 손잡이만 조금 둥글게(0.25 rem, 0.125 rem), 그 밖은 각진 채, ADR 0050, 문서 | g1 | merged | 142a3a0, 색인 3836489 |

## 경미한 후속 후보
원천: main `docs/process/handover.md` 3.4절(항목마다 열림·닫힘·하지 않기로 함과 근거, main `2461e1b`의 사진)과 판정 파일의 「FU」 절. 하지 않기로 한 계약 변경 후보 넷(판정 줄의 경계, 기록 판 2의 `evidence_file` 열, 구독 기다림의 장치 프로토콜 멤버, 값 없는 읽기의 원인 꼴)과 안전 쪽 둘(새 파일 제안의 낡음 범위, step 범위 수락 뒤 이어 쓰기)은 그 절에 까닭과 함께 있다.
- UIX 회차에서 생긴 것(2026-11-30, 아직 꾸러미 없음): ① CSV 변환의 거부 사유 `Unresolved`가 "이 동작에 맞는 CSV 명령이 선언되지 않음"까지 덮는다(`hbs_plan` `scenario_csv/values.rs`의 `reverse_map`, 판정 J47). 진단 축의 고정 낱말과 뜻이 갈린다. ② `hbs_runs` 시험 `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`이 바쁠 때 심장박동(따로 나가는 알림)이 앞서 보낸 사람의 답(보통 줄)을 앞질러 대본과 순서가 어긋난다. main 사본 gate에서 한 번 실패하고 다시 돌려 통과했다. ③ 화면의 남은 것: `packages/UIX/owner-check.md`의 R1(기본 크기 CSV 도구 줄의 경로·팩 이름이 자리가 있는데 줄어듦), R2(+4 팩 아이콘 눌림), R3(Timeline `supply` 꼬리 1 px), R4(render 안의 글 자르기 둘)와 3절의 경미 목록(결과 이력의 빈 펼침 칸 G7②는 키트 Tree 선택지가 필요). ④ J67: 계획 글의 덩이를 `hbs_plan`이 구조로 주기. ⑤ MAN-SHOT이 넘긴 것: 설명서 문제 패널 행 글의 표(신선도 낱말 `현재`·`낡음`)와 화면(그 낱말 없음)이 다르다. 낡은 결과가 화면에서 여전히 구분되는지(정직성 3)를 코드로 확인. 팩 관리자의 꺼진 단추 둘에 이유 줄이 하나(경미). ⑥ `hbs_cli` 시험 `peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit`가 부하에서 한 번 실패했다(받은 stderr 0. main 66de98ec 전체 gate, 다시 돌려 PASS). BB2-FIX-FN(FN-F6)이 이 시험을 사건 촉발로 바꿨다.
- BB2에서 생긴 것(2026-11-30, 아직 꾸러미 없음): ⑦ 부하에 민감한 프로세스 시험: main 9965fd4b 전체 gate에서 `hbs_cli`의 `bench_run::interactive::recovery::a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel`(Timeout)과 `gate::crash::ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`(대본 줄 없음)이 다른 gate와 겹쳐 돌 때 실패했다. 다음 판 b93b2d44 전체 gate는 PASS. ②⑥과 같은 무리(실시간 기한). ⑧ `docs/interfaces/hbstudio.md`가 실행 파일 판정을 `Path::is_file`로 적는데 코드는 열린 핸들의 `HeldPath::is_file`이다(BB2-FIX-FN 검토의 후속). ⑨ 계획 창의 길이와 응답(UX §3의 덧붙임): 고정 어휘의 뜻이 걸려 소유자 확인으로. ⑩ 엔진의 EOF·heartbeat 만료가 종료 코드 0: 후속 후보. ⑪ 장면 도구의 `uc03-project` 그림은 중단점 줄로 내리는 스크롤이 찍는 순간에 따라 다르다(첫 가시 줄 1 또는 7).

## 세션
- 주도 세션: w1:p1 (D:\hbstudio). 구현과 검토는 이 세션이 띄우는 Opus 5.5 에이전트.
- Codex w1:p2, Codex w1:p8: 맡은 것 없음(그 worktree g1·g2는 FU3의 Opus 에이전트가 쓴다). 두 세션의 주간 한도는 약 91%(2026-12-07 재설정). 대기 중인 세션 w1:p3, w1:p4, w1:p9.

## 운영 메모
- D: 여유 약 570 GB(2026-11-29). cargo는 `tools\cargo.ps1`과 gate로만(빌드 자리 둘, 작업 수 2). gate에 Markdown 링크 단계 `links`가 있다(FU-TOOL): 문서 꾸러미는 따로 링크를 검사하지 않아도 된다. 손으로 돌리는 시험과 clippy에는 `--all-features`(`AGENTS.md` 6절).
- worktree: g1(pkg/FU3-PLAN), g2(pkg/FU3-UI), n1(pkg/FU3-ENG), n4(pkg/FU3-TOOL). 모두 Opus 에이전트가 쓴다. n5(pkg/GEN-X)는 옛 검토 worktree이고 깨끗하다. 하위 에이전트는 보고를 자기 worktree의 `target\fu3\report.md`에 쓰고, 주도 세션이 꾸러미 폴더로 옮긴다. n1(pkg/BB-X), n4(pkg/GEN-V), n5(pkg/GEN-X)는 Codex 때의 검토 worktree이고 깨끗함(target 각 0.5~0.6 GB). 지우는 것은 소유자에게 묻고 한다.
- 하위 에이전트는 조율 폴더에 보고를 쓰지 못한다. 마지막 메시지의 보고 본문을 주도 세션이 `report.md`로 옮긴다. 옮기기 전에 사용자 경로를 가린다.
- gate 정책이 바뀐 뒤 그 전 base의 꾸러미 트리는 인수 gate에서 낡은 정책으로 걸린다(FU-LANG, FU-RUN2): main을 그 가지에 합치고 범위의 base를 옮긴다.
- 띄우는 글에 넣는다: .NET 파일 함수(`[IO.File]` 등)에는 절대 경로만(하위 에이전트의 프로세스는 `D:\hbstudio`에서 시작하고, PowerShell의 `Set-Location`은 .NET의 현재 폴더를 바꾸지 않는다. FU3에서 세 번 main 작업 트리에 썼다가 되돌렸다, J90). 파일은 절대 경로로, 자기 worktree 밖(특히 `D:\hbstudio`)을 고치지 않음(APP-DIR의 변이 시험이 상대 경로로 main 트리의 한 줄을 1분쯤 바꿨다가 되돌린 일, 판정 파일), `.cmd`는 Git Bash로 고치지 않음.
- 전체 gate와 작업공간 시험의 출력은 `D:\hbstudio\target\lead\`에 남긴다.
- 소유자 리뷰용 앱: `D:\hbstudio\target\app\`(`ops\build-app.ps1`, main ff9eff7에서 빌드). 소유자가 `hbstudio.exe`를 쓰는 동안 다시 빌드하지 않는다(도는 exe는 덮어쓰지 못한다). 다시 빌드하기 전에 그 폴더의 프로세스가 없는지 본다.
- 설명서 페이지(지금 계정): https://claude.ai/artifact/TMdo5Du78MgKcXbcqrW4HE(main c33f1b2 기준 글). 화면 확인표 1차·2차 페이지와 전 계정의 설명서 판 5 페이지는 지금 계정의 목록에 없다.
- `%LOCALAPPDATA%\hbstudio\packs`는 비어 있어야 프로세스 시험이 선다. 단계 끝에 읽기로 본다.
- 데스크톱 입력 합성과 화면 읽기 도구를 쓰지 않는다. 커밋하는 글에 사용자 경로와 실제 장비 값을 넣지 않는다.
