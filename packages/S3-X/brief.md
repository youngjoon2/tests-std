# S3-X 3단계의 나머지 구현 (Codex 세션 하나, ADR 0033)
- package: S3-X | 단계: 3 | 차선: G(gpui worktree `D:\hbstudio-wt\g1`, 가지 `pkg/S3-X`) | 구현: Codex 세션 하나(소유자 지시, ADR 0033)

## 문제

3단계(엔진 완성과 안전 관문, 시뮬레이션 실행 화면)의 계약 계획 두 개가 수락되었고 앞 꾸러미가 병합되었다(S3-D0, S3-Z1, S3-C0, S3-CB, S3-N8, S3-CGa 행 a0, S3-C4, S3-N8t, S3-GS, S3-CS, S3-C4p, S3-C1 1부). 남은 꾸러미 전부를 이 세션 하나가 차례로 구현한다. 소유자가 그렇게 정했다(`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 24절, ADR 0033).

## 목표

- 3단계의 수용을 자동 시험으로 닫는다: 설계 12장 3단계 행, 설계 16장 3절, `docs/spec/requirements.md` 4장의 ACC-3.x. 사람의 눈, 실장비, 소유자의 몫은 빼고 "소유자 확인 필요"로 보고한다.
- 꾸러미마다 그 지시서(있으면)나 계획의 행과 수용(없으면)을 지킨다.
- 끝에 작업공간 어디에도 `NotInThisStage`가 없다. `NotSupportedYet`은 `tools/policy/names.json`의 `stageEndCrates` 안에만 있다. `-StageEnd` gate가 지날 수 있는 트리다(그 gate는 주도 세션이 돌린다).

## 필독 (처음에 끝까지)

1. 루트의 `AGENTS.md` 전부. 이 지시가 따로 적지 않은 것은 모두 그대로다.
2. 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 1~24절. **계획과 다르면 판정이 맞다.** 24절이 이 꾸러미의 결정과 걸음 3 물음의 답이다.
3. N 계획 `S3-C\plan.md`와 부록 `S3-C\part-engine.md`, `part-proto.md`, `part-adapter.md`. G 계획 `S3-CG\plan.md`와 부록 `S3-CG\part-views.md`. `S3-C\step0.md`. 꾸러미의 표는 N 7.2~7.4절, G 7.1~7.3절이다.
4. 설계 `docs/design/README.md`, 16장(3단계 전부), 12장의 3단계, 7장, 3장, 4장. ADR 0030, 0032, 0033.
5. 병합된 앞 꾸러미의 보고와 검토(`packages\<id>\report.md`, `review*.md`): S3-C0, S3-CB, S3-CS, S3-C4, S3-C4p, S3-CGa, S3-GS, S3-N8t, S3-C1. 그들이 남긴 "남은 것"과 "리드에게 요청"의 답은 판정에 있다.
6. 써 둔 지시서: `S3-C1`(2부 행 g), `S3-C2a`, `S3-CX`, `S3-N1`, `S3-N7`, `S3-N9p`, `S3-CGa1`, `S3-G1`, `S3-C1b`, `S3-C2f`, `S3-C3a`, `S3-CGb`(각 `packages\<id>\brief.md`). 그 꾸러미의 지시로 쓴다. 그 안의 base, 병합 단위, 행의 홀로 병합, 별도 검토, 보고 자리, 띄우는 글에 대한 문장은 이 지시가 대신한다.

## 차례

계획의 걸음 차례(N 7.3절, G 7.3절의 표)대로 한다. 앞 꾸러미가 계약을 쓰고 뒤 꾸러미가 그 위에서 본문을 쓴다. 같은 세션이므로 "base에 있어야 하는 것"은 "이 가지에 먼저 커밋되어 있어야 하는 것"으로 읽는다.

**A(첫 실행).** S3-F1(결함 장치)이 없어도 되는 꾸러미 전부. 대략 이 차례다(계획의 표가 맞다):
- 걸음 2의 나머지: S3-C2a, S3-N1, S3-N7, S3-N9p, S3-CGa1(행 a1), S3-G1, S3-CX, S3-C1 2부(행 g).
- 걸음 3: S3-C1b(e, h), S3-C2f(a4, r2), S3-C3a(b, c, d), 그 물결 S3-N2, S3-N3, S3-N4w, S3-N4r, S3-N5a, S3-N5d, S3-N4c, S3-N5b, S3-N9r(조건부), S3-N9d.
- 걸음 4: S3-C2b, S3-N4l, S3-N4e. 걸음 5: S3-C3b, S3-N6c.
- G: S3-CGb(b1, b2), S3-G2, S3-GW1, S3-G5a, S3-CGc(c1, c2), S3-G4, S3-CGd(d1, d2), S3-GW2.
- 계획의 표에서 S3-F1을 앞에 두는 꾸러미(S3-N5c, S3-N6, S3-GATE, S3-ON, OD-40 (a)인 S3-G3, 그 뒤의 S3-G5b)는 **A에서 하지 않는다.**
- A의 끝에서 멈추고 보고한다(아래 "보고"). 주도 세션이 S3-F1을 다른 에이전트에게 맡겨 받은 뒤 B를 알린다.

**B(둘째 실행, 주도 세션이 알린다).** 주도 세션이 준 S3-F1의 커밋을 이 가지에 `git merge --no-ff <커밋>`으로 한 번 합치고(충돌하면 `git merge --abort` 하고 멈추고 보고한다), 나머지 꾸러미(S3-N5c, S3-G3, S3-N6, S3-G5b, S3-GATE, S3-ON)를 한다.

## 지키는 것

- **S3-F1의 경로.** S3-F1(관문의 결함 장치와 쌍둥이의 결함 모드)은 엔진을 구현한 쪽과 다른 에이전트가 계약 글만 받고 만든다(lead.md 3절, 설계 12장). 이 세션은 S3-F1을 하지 않고, 그 범위의 몫(`hbs_testkit`의 결함 지시 처리, `hbs_sim`과 `hbs_simhost`의 결함 모드 본문, N 계획 7.4절 S3-F1 행)을 쓰지 않는다. S3-N4w를 커밋한 뒤로는 `crates/hbs_testkit/**`, `crates/hbs_sim/**`, `crates/hbs_simhost/**`를 고치지 않는다(그때 S3-F1이 그 커밋에서 시작한다). 고쳐야 하면 그 몫을 멈추고 보고하고 다른 몫을 계속한다.
- **꺼진 것.** 안전 관문(S3-GATE)이 지나기 전에는 실장비 연결과 무장이 꺼져 있고, 켜는 스위치나 우회로를 만들지 않는다(AGENTS 3절). 시험은 실제 장비, COM, HID, 벤더 DLL, 바깥 네트워크를 열지 않는다. TCP는 그 꾸러미의 지시와 계획이 허용한 곳에서만 `127.0.0.1` 루프백이다.
- **보호 경로.** 매니페스트(`Cargo.toml` 전부), `Cargo.lock`, `clippy.toml`, `deny.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `.cargo/`, `tools/`, `ops/`, `AGENTS.md`, `CLAUDE.md`, `.gitattributes`, `docs/process/`, `docs/design/`, `docs/adr/`, `legacy/`를 고치지 않는다(ADR 0032 A, T-13). 필요하면 그 몫을 멈추고 보고하고 다른 몫을 계속한다.
- **설계와 계약.** 설계(`docs/design/`)는 고치지 않는다. 고쳐야 할 곳은 보고한다. 병합된 계약 문서(`docs/interfaces/`)는 그 꾸러미의 계약 행이 고치고, 물결 꾸러미는 판정 15절의 1의 셋(거짓이 된 표지·단계 문장, 계약이 자리를 남긴 곳의 읽기, 시험 목록)만 고친다. 계약의 규칙을 바꿔야 하면 작은 계약 변경으로 하고 문서와 기준 파일을 함께 고치고 보고에 적는다(판정 24절의 5). `docs/spec/ux.md`는 계획이 그것을 고치게 한 행에서만 고친다.
- **정직성(AGENTS 2절).** 설계와 계약에 없는 것을 지어내지 않는다. 읽기가 둘로 갈리면 판정의 답을 찾고, 없으면 계획의 권고를 따르고(판정 1절의 1), 그것도 없으면 지어내지 않고 그 몫을 멈추고 보고하고 다른 몫을 계속한다.
- **시험(AGENTS 12절).** 새 시험마다 잡는 변이를 보고서가 이름 짓는다. 기준과 fixture는 손으로 쓴 값이다. 시험 대상 코덱이 뱉은 것을 기준으로 삼지 않는다.

## 커밋과 gate

- 가지 `pkg/S3-X`에 꾸러미(계약 꾸러미는 행)마다 커밋 하나다. 메시지 첫 줄은 `S3-X: <꾸러미 id>[ <행>]: <요약>`이다(예: `S3-X: S3-C2a a2: ...`). 세션의 귀속 줄은 끝에 둔다.
- 커밋 앞마다 자기 worktree에서 핵심 gate를 지나게 한다(AGENTS 8절 3~4):
  `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S3-X\scope.txt`
  마지막 줄이 `[gate] PASS (...)`여야 한다. 일하는 동안에는 `.\tools\cargo.ps1 test -p <크레이트>`와 `clippy`로 좁게 확인하고, gate는 커밋 앞에 돌린다. gate나 정책을 고쳐서 넘기지 않는다.
- cargo와 gate는 `tools\cargo.ps1`과 `tools\gate.ps1`로만, PowerShell에서 직접 돈다(AGENTS 6절). 빌드 자리를 기다리는 것은 정상이다. 다른 에이전트가 자리 하나를 쓸 수 있다.
- git 규칙은 AGENTS 7절 그대로다(stash, push, fetch, pull, 다른 가지 수정 없음). 예외는 B의 첫머리에 주도 세션이 준 커밋을 합치는 `git merge` 한 번뿐이다.

## 보고

- 파일: `D:\hbstudio-wt\coord\packages\S3-X\report.md`. 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- **진행 줄.** 꾸러미(행)를 커밋할 때마다 보고서 끝의 "진행" 표에 한 줄을 더한다: 꾸러미 id와 행, 커밋 해시, gate 결과, 수용 기준의 닫힘(번호), 남긴 것. 이 줄이 주도 세션이 진행을 읽는 곳이다.
- **A의 끝, B의 끝.** AGENTS 8절의 형식으로 보고서 전체를 쓴다. "수용 기준별 근거"는 꾸러미마다 소절이다. 더 적을 것: 꾸러미마다 정한 이름·철자·읽기와 그 이유, 계획과 달라진 곳, 멈춘 몫과 이유, 이름 붙은 한계, 소유자 확인 필요 목록, 설계를 고쳐야 할 곳, 묶음 C의 멤버 가운데 프로세스를 지나지 못한 것(ADR 0032의 I), `NotInThisStage`와 `NotSupportedYet`의 남은 자리. 마지막 줄은 A면 `REPORT S3-X A <커밋> gate=PASS|FAIL`, B면 `REPORT S3-X B <커밋> gate=PASS|FAIL`이다.
- 끝나면 주도 세션이 단계 전체 검토를 돌리고(안전·프로토콜 크레이트의 렌즈 포함), 받아들인 결함을 `fix.md`로 한 번 돌려보낸다.
