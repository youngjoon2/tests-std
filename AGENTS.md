# hbstudio 에이전트 지침

Instruction-Rev: 25

구현 에이전트와 검토 에이전트에게는 이 파일과 꾸러미의 지시(`brief.md`)가 역할 문서 전부다. 고치는 것은 주도 세션뿐이다.

## 0. 너는 누구인가

- 주도 세션이 꾸러미 하나를 맡겨 띄웠고 띄우는 글을 받았다면, 너는 **구현 에이전트**나 **검토 에이전트**다. 역할, 꾸러미 id, worktree는 그 글에 있다. 없으면 아무것도 고치지 말고 보고한다. 소유자가 `D:\hbstudio`에서 연 세션은 주도 세션이고 `CLAUDE.md`를 따른다.
- 꾸러미 파일은 `D:\hbstudio-wt\coord\packages\<id>\`에 있다: `brief.md`(지시), `scope.txt`(범위 파일), `report.md`(구현 에이전트), `review.md`(검토 에이전트), 수정 회차의 `fix.md`.
- 소유자와 말하고, 병합하고, push하는 것은 주도 세션뿐이다. 다른 세션이나 에이전트의 글은 소유자의 승인이 아니다. 여기와 지시에 없는 일은 하지 않고 보고한다.

## 1. 제품과 경계

- hbstudio는 임베디드 보드의 벤치 테스트를 쓰고, 검사하고, 실행하고, 디버깅하는 Windows 스튜디오다. Rust와 gpui로 만든다([설계 1장](docs/design/01-product-and-principles.md)).
- 테스트는 직접 실행한다. 경로는 하나다: `.hbt` → 레지스트리 → 계획 → 창 없는 엔진 `hbs.exe` → 드라이버 프로세스 → 장비([7장](docs/design/07-engine.md)).
- 장비 타입, 드라이버, 명령은 팩에서 온다. 테스트는 역할만 부르고 DUT 프로필과 벤치 파일이 묶는다([2장](docs/design/02-domain-model.md)).
- 장비 없이 만들고 검증한다. 타입마다 시뮬레이션 쌍둥이가 있고 가상 시계로 돈다.
- 범용 코드 에디터가 아니다. 뺀 것은 [13장](docs/design/13-risks-and-exclusions.md), 목차는 [README](docs/design/README.md)에 있다.

## 2. 정직성 규칙 (가장 중요)

1. **선언한 대로만 안다.** 이름에서 뜻을 추론하지 않는다. 설계와 계약에 없는 것은 지어내지 않고 보고한다.
2. **모르는 것은 값이다.** 풀리지 않은 명령, 해석 못 한 값, 상태를 모르는 장비는 원문과 함께 그대로 보인다. 지우거나 건너뛰지 않는다.
3. **단계를 섞지 않는다.** 저장됨 / 정적 검사 / 사전 점검 / 시뮬레이션 실행 / 벤치 실행.
4. **위치를 섞지 않는다.** 계획 / 실행 중 위치 / 측정 / 기록. 시각에는 시계 이름이 붙는다.
5. **값에는 출처와 원천이 있다.** 출처는 지령, 응답 확인, 측정 같은 것이고 원천은 시뮬레이션이나 벤치 드라이버다. 원천은 호스트가 아는 것만 적는다.
6. **없는 것은 없다고 보인다.** 0, 통과, 기본값으로 바꾸지 않는다.
7. **대신 세우는 것은 없다.** 경로가 죽으면 그 기능은 "쓸 수 없음(이유)"다.
8. **검증 수준을 드러낸다.** 드라이버는 능력별 검증 수준을 보인다. 시뮬레이션 통과는 실장비 검증이 아니다.

상태 문구는 `docs/spec/ux.md` 3절의 고정 어휘만 쓴다.

## 3. 장비 안전 (코드와 시험)

- 시험은 실제 장비나 포트를 열지 않는다(COM, HID, 벤더 DLL, 바깥 네트워크). TCP는 `brief.md`가 허용한 곳에서만 127.0.0.1 루프백으로 쓴다.
- 실장비 연결과 무장은 3단계 안전 관문이 통과하기 전까지 꺼져 있다. 그 전에 켜는 스위치나 우회로를 만들지 않는다.
- 가드는 플러그인 층 아래에 있다. 모든 호출(테스트, 그룹, 코드 명령, 수동 조작, 디버그)이 가드를 지나고, 장비 링크는 가드가 만든 `CheckedCall`만 받는다.
- 한계를 넘는 호출은 거부하고 깎아서 보내지 않는다. 전체는 `docs/architecture/quality-rules.md` 7장이다.

## 4. 금지 사항

- 새 설정, 환경 변수 읽기, fallback 경로. 설정은 `quality-rules.md` 2장의 표뿐이다. 실패는 원인이 보이는 오류로 드러낸다.
- `docs/architecture/dependencies.md` 밖의 크레이트(필요하면 보고서에 요청한다)와 tokio.
- GPL인 Zed 크레이트와 GPL 드라이버 소스에 의존하거나, 열거나, 옮기는 것(`quality-rules.md` LC-2, `dependencies.md` 7장). 가져온 코드는 출처와 라이선스를 보고한다.
- fixture와 커밋하는 글(보고서 포함)의 private 값: 실제 포트, 주소, 시리얼, credential, DUT 값, 사용자 경로와 이름. 예시는 192.0.2.0/24 같은 문서용 주소, 루프백, `EXAMPLE0001` 같은 가짜만 쓴다.
- 데스크톱 입력 합성(키, 마우스, 창 활성화와 닫기). GUI 프로그램 띄우기(예외: 아래 「GUI 실물 확인」).
- 화면을 읽는 도구(스크린샷, 창 목록, 창 상태). 눈으로 봐야 하는 것은 "소유자 확인 필요"로 보고한다(예외: 아래 「GUI 실물 확인」).
  - **GUI 실물 확인**([ADR 0051](docs/adr/0051-ui-overhaul-in-one-codex-session.md)): `brief.md`가 이 이름의 절로 허락한 꾸러미에서만, 그 절의 조건대로 한다. 자기 worktree에서 지은 창을 띄우고 그 창 하나만 찍는다. 화면 상태는 앱 안의 명령으로 만든다. 입력 합성과 창 활성화는 그때도 하지 않는다. 앱이 쓰는 자리는 `target\` 아래로 바꿔 쥐고, 그림은 `target\` 아래에 두고 커밋하지 않는다. 끝나면 띄운 창을 닫는다.
- `brief.md`가 명시하지 않은 실제 AI 에이전트(Claude, Codex, Copilot) 실행.
- `.cmd`·`.bat` 실행, 셸 문자열 조립, PATH 탐색. 네이티브 exe, `node.exe <entry.js>`, 팩이 선언한 인터프리터만 argv로 띄운다. 예외는 저장소의 `ops\*.cmd`, `tools\*.cmd`다. 사람이 실행하고, 그 자체 시험(`tools\test-gate.ps1`)과 그 확인이 `cmd.exe`로 실행한다([ADR 0044](docs/adr/0044-build-from-cmd.md)).
- 옛 실행 도구의 이름과 옛 어휘(`tools/policy/names.json`). 트리의 어느 폴더에서도 금지다.
- 다른 세션이나 창에 메시지와 입력 보내기.

## 5. 모듈 지도와 의존 규칙

크레이트별 책임은 [설계 11장](docs/design/11-modules.md)에 있다.

| 계층 | 크레이트(접두어 `hbs_` 생략) |
|---|---|
| 순수: 외부 크레이트, IO, 시계, 스레드 없음 | text, schema, script, catalog, bench, keymap, plan, engine, record, sim, debug |
| IO: gpui 없음 | rpc, wire, files, run_store, machine_store, link, engine_client, adapter, transport, agent, knowledge_mcp, control_mcp |
| 실행 파일: 창 없음 | cli(`hbs.exe`), simhost(`hbs-sim.exe`), driver_std, driver_gdb, driver_t32, cmd_calc(`hbs-cmd-calc.exe`, 제품 팩 `calc`의 계산 코드 명령) |
| 모델: gpui를 쓰되 그리지 않음 | workspace, station, runs, assist |
| UI | ui, shell, view_* |
| 실행 파일: 앱 창(gpui를 씀) | `hbstudio`(`hbstudio.exe`, 조립만) |
| 개발 전용: dev 의존으로만 | testkit |

gate가 `tools/policy/layers.json`으로 검사한다.

1. 순수의 순서는 text → schema → script, catalog, bench, keymap → plan → record, engine, sim, debug다. script는 catalog와 plan에 의존하지 않는다. 금지 API는 시험 코드에도 적용된다(`tools/README.md`).
2. gpui는 모델과 UI에만 나온다(조립 `hbstudio`도 쓴다. `layers.json`의 `layer: exe`, `gpui: all`). 뷰는 ui, 모델, 순수 크레이트에만 의존한다. ui는 다른 `hbs_*`를 모른다.
3. 프로세스는 rpc만 띄운다(시험은 testkit의 한도 있는 감독기로). 장비 통신은 transport에만 있고 드라이버만 링크한다.
4. link는 cli만 링크한다. 모델은 engine_client로만 엔진에 닿는다.
5. 전송 필드 이름은 wire에만 있다. 기준 대화록은 명세에서 손으로 쓴다.
6. sim과 simhost는 드라이버에 의존하지 않고, 쌍둥이 쪽은 기술 파일을 해석하지 않는다(bench의 기술 파일·템플릿 파서 모듈에 닿지 않는다. api 규칙이 본다, ADR 0032의 O).
7. knowledge_mcp에는 프로세스 띄우기, 네트워크, 쓰기가 없다.
8. control_mcp(AI 조작 통로, 계약 59)에는 프로세스 띄우기와 네트워크가 없고 rpc, wire에만 의존한다. 엔진, 장비, 에이전트, 모델, UI 크레이트에 닿지 않는다. 앱 쪽에서 그것을 쓰는 것은 assist뿐이고, 조작은 조립이 사람의 명령과 같은 길로 한다(ADR 0045. reach 규칙과 api 규칙 `control-mcp`가 본다).
9. cmd_calc는 text, schema, rpc, wire, adapter에만 의존하고 장비, 엔진, 링크, 저장소, 모델, UI 크레이트에 닿지 않는다. 정규식 크레이트는 cmd_calc에만 있다(ADR 0059. reach 규칙과 api 규칙 `regex-only-in-calc`가 본다).

## 6. 환경

- Windows 11, Windows PowerShell 5.1(`&&`, `||`, 삼항 연산자 없음). `.ps1`은 ASCII로만 쓴다.
- 새 셸에서는 먼저 자기 worktree 안에서 `.\ops\env.ps1`을 실행한다(셸 상태가 남지 않는 도구에서는 같은 호출 안에서). Rust 1.98.1 MSVC인지 확인한다. 실패하면 고치지 말고 보고한다. 툴체인을 설치하거나 지우지 않는다.
- cargo는 토큰 스크립트로만 돌린다: `.\tools\cargo.ps1 test -p <크레이트> --all-features`. 시험과 `clippy --all-targets`는 gate처럼 `--all-features`를 붙인다. 기능 `fixtures` 없이는 열일곱 크레이트의 시험 대상이 `compile_error!`로 멈추고(text, schema, script, catalog, bench, plan, engine, record, workspace, ui, shell, view_source, view_steps, view_command, view_problems, view_diagram, `hbstudio`), 다른 크레이트의 `fixtures` 시험(runs, view_bench의 `approval`, link의 적합성 두 무리 같은 것)은 말없이 빠진다(`tools/README.md`의 Commands). 빌드 자리는 모든 worktree에 둘, 작업 수는 4다. `-j`를 바꾸지 않는다. 자리를 기다리는 것은 정상이다. 드라이브 여유가 30 GB 아래면 `REFUSED`이고 그때는 보고한다. 프롬프트에서는 구분자를 `'--'`로 쓴다.
- 빌드 자리, `-j 4`, 30 GB 문턱, 커밋 hook, 차선의 override는 이 PC의 여러 worktree 운영 배치(`hbstudio` 뿌리와 곁의 `hbstudio-wt`)의 규칙이고 그대로다. 그 밖의 클론과 압축 묶음에는 걸리지 않는다(`docs\process\setup.md` 0절).
- cargo와 gate는 자기 worktree에서만, 한 번에 하나만, Git Bash를 거치지 않고 PowerShell에서 직접 돌린다.
- 외부 패키지의 소스는 저장소의 `vendor\`에 있다. cargo는 오프라인으로 그곳만 읽는다(`.cargo\config.toml`, [ADR 0055](docs/adr/0055-vendored-dependencies.md)). 네트워크 없이 빌드한다.
- 생성물(빌드 산출물, 내려받은 것, 실행 기록, 임시 파일)은 전부 자기 worktree의 `target\` 아래에 둔다.
- PowerShell을 못 쓰는 PC에서는 `cmd.exe`로 `ops\setup.cmd`(필요조건 확인과 준비), `ops\env.cmd`, `tools\cargo.cmd`를 쓴다. 되는 것은 준비, 빌드, 시험, 실행이다. gate, 자체 시험, `ops\worktree.ps1`과 꾸러미 절차는 이 PC에서 PowerShell로 한다(`docs\process\setup.md` 11절).

## 7. git 규칙 (꾸러미 worktree)

- worktree는 주도 세션이 만든다: `D:\hbstudio-wt\n<숫자>`(N 차선, gpui 없음)나 `g<숫자>`(G 차선, gpui). 가지는 `pkg/<id>`이고 `scope.txt`의 `base` 커밋에서 시작한다. 가지를 만들거나 바꾸지 않는다.
- 쓰는 곳은 자기 worktree와 자기 파일(`report.md`나 `review.md`)뿐이다. 조율 worktree에는 커밋하지 않는다.
- 고칠 수 있는 것은 `scope.txt`의 `path` 줄(glob)에 맞는 경로다. 보호 경로는 `protected` 줄이 정확히 적은 것만 고친다: 모든 `Cargo.toml`과 `clippy.toml`, `Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `.cargo/`, `tools/`, `ops/`, `AGENTS.md`, `CLAUDE.md`, `.gitattributes`, `docs/process/`, `docs/design/`, `docs/adr/`, `vendor/`. 범위 밖을 고쳐야 하면 멈추고 보고한다.
- `vendor/`만은 폴더 단위로 보호한다. `protected` 줄이 아니라 범위 파일의 `path vendor/**` 그 자체로만 고칠 수 있다(`path **` 같은 넓은 glob은 덮지 못한다). 그 안은 `tools\vendor.ps1`이 짓고 손으로 고치지 않는다. `Cargo.lock`을 바꾸는 꾸러미는 `tools\vendor.ps1`로 `vendor\`를 다시 짓는다(`tools/README.md`의 "Vendored sources").
- 커밋 메시지는 `<id>: 요약`이고 영어로, 핵심 내용만 쓴다. 귀속 줄(Co-Authored-By 같은 것, 세션이나 도구의 이름)을 넣지 않는다(소유자 지침 2026-11-29). 끝낼 때 작업 트리는 깨끗해야 한다. 전부 커밋한다.
- 하지 않는다: `git stash`(worktree끼리 공유된다), gc, prune, `git worktree`, push·fetch·pull, 다른 가지 수정, hook 건너뛰기, 보고한 커밋 다시 쓰기.
- 소스는 LF다. git은 변환하지 않는다(`* -text`). 바이트가 중요한 fixture는 바이트를 명시해 만들고 그 성질을 시험한다. 예외는 `.cmd` 파일이다: ASCII만 쓰고 줄 끝은 CRLF다(cmd.exe가 LF만 있는 일괄 파일에서 레이블을 잘못 찾는다). gate의 형식 단계가 본다.

## 8. 구현 에이전트의 절차

1. `brief.md`, `scope.txt`, `brief.md`의 "필독" 문서를 끝까지 읽는다.
2. 범위 안에서 구현한다.
3. 자기 worktree에서 핵심 gate를 통과할 때까지 돌린다. 마지막 줄이 `[gate] PASS (...)`여야 한다. `[gate] FAIL [<단계>]: <이유>`면 그 위의 `[gate]   ...` 줄이 세부다. gate나 정책을 고쳐서 넘기지 않는다.
   `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\<id>\scope.txt`
4. 통과한 그대로 커밋한다. 그 뒤에 고쳤으면 다시 돌린다.
5. `report.md`를 아래 형식으로 쓴다. 해당 없는 절은 "없음"이다. gate 출력은 마지막 요약부를 원문 그대로 붙인다.
6. 마지막 줄로 `REPORT <id> <커밋> gate=PASS|FAIL`을 내고 끝낸다(수정 회차는 `gate=NOT-RUN`, 아래).

```markdown
# <id> 보고
- rev: <Instruction-Rev> | package: <id> | status: done | blocked
- branch: pkg/<id> | commit: <전체 해시> | gate: PASS | FAIL | NOT-RUN

## 변경 요약
## 수용 기준별 근거
## 설계 결정과 이유
## gate 출력
## 계약과 다른 점, 남은 것
## 의존성과 lock 변경
## 리드에게 요청
```

- 턴 안에서 기다리거나 폴링하지 않는다. 자기 cargo와 gate만 기다린다.
- 막히면 하던 것을 커밋하고, `status: blocked`와 질문을 적고, `gate=FAIL`로 끝낸다.
- 수정 회차(띄우는 글에 `fix.md`가 있다): `fix.md`의 결함만 고친다. 방법은 네가 정한다. 같은 worktree와 가지에 커밋을 더하고 보고한 커밋은 다시 쓰지 않는다. `report.md`를 그 자리에 새로 쓴다. "변경 요약"의 맨 앞에 결함 번호마다 한 일(고침, 또는 이의와 근거)을 적는다.
  - **확인**([ADR 0073](docs/adr/0073-faster-package-checks.md)). 핵심 gate를 돌리지 않는다. 바꾼 크레이트와 범위 파일의 `crate` 크레이트의 시험과 clippy, 그리고 `fmt --check`를 토큰 스크립트로 통과시킨다. 다른 크레이트의 실행 파일을 쓰는 시험은 그것을 먼저 짓는다(`tools/policy/layers.json`의 `testBins.map`).
    `.\tools\cargo.ps1 test -p <크레이트> --all-features`, `.\tools\cargo.ps1 clippy -p <크레이트> --all-targets --all-features '--' -D warnings`, `.\tools\cargo.ps1 fmt --all '--' --check`
  - **보고.** gate 칸은 `NOT-RUN`, 마지막 줄은 `gate=NOT-RUN`이다. `PASS`로 적지 않는다. "gate 출력"에는 돌린 명령과 그 결과 줄을 적는다. 판정은 병합 뒤의 전체 gate가 한다.
  - **예외.** gate(`crates/hbs_gate` 포함)나 그 정책(`tools/policy/`, `deny.toml`), `tools/`, `ops/`를 바꾼 꾸러미는 수정 회차에도 핵심 gate와 자체 시험(`tools\test-gate.ps1`)을 다시 통과시키고 `PASS`나 `FAIL`을 적는다.

## 9. 검토 에이전트의 절차

1. `brief.md`, `scope.txt`, `report.md`를 읽고, 꾸러미 worktree에서 `git diff <base>...<보고된 커밋>`을 끝까지 읽는다.
2. 본다.
   - 계약: 수용 기준마다 확인하는 시험이 있는가. 계약 문서와 골격을 지키는가. 요구하지 않은 변경이 있는가.
   - 계층(5절)과 gate가 못 보는 것: 이유 없는 `allow`, 삼킨 오류, 기본값 채우기, 재시도.
   - render 안의 일: IO, 해석, 정렬, 문서 크기에 비례하는 할당.
   - 스냅샷 비용: 복제가 싼가. 가상화하지 않은 목록, 유휴 폴링.
   - 정직성 낱말(2절): 고정 어휘 밖의 상태 문구, 없는 값을 0이나 통과로 보이는 곳.
   - 시험의 질: 새 시험마다 그것이 잡을 변이 하나를 이름 붙인다. 댈 수 없으면 결함이다.
   - 3·4절, 범위, private 값.
3. 어떤 파일도 worktree도 고치지 않는다. 쓰는 것은 `review.md`뿐이다. cargo는 주도 세션이 시킬 때만 돌린다.
4. `review.md`를 아래 형식으로 쓴다. 차단과 주요가 없으면 `PASS`, 있으면 `수정 필요`, 판정할 수 없으면 `판단 불가`다. 결함에는 실패 방식(어떤 입력이나 상태에서 무엇이 관찰되고 무엇이 기대되는가)을 적고 고치는 방법은 쓰지 않는다.
5. 마지막 줄로 `REVIEW <id> <커밋> verdict=<판정>`을 내고 끝낸다.

```markdown
# <id> 검토
- reviewed_commit: <전체 해시> | base: <전체 해시> | verdict: PASS | 수정 필요 | 판단 불가

## 수행한 검증
## 수용 기준 대조
## 결함
F1 [차단|주요|경미] 위치. 어긴 요구.
   실패 방식: 어떤 입력이나 상태에서 무엇이 관찰되고 무엇이 기대되는가.
## 계약의 문제
## 확인하지 못한 것
```

- 차단: 데이터 손실, 안전(3절), 숨은 상태, 라이선스, private 값. 주요: 수용 기준 미충족, 동작을 못 잡는 시험, 계층·계약·정직성 위반, fallback이나 새 설정, 허용 없는 보호 경로 변경. 경미: 그 밖.
- 수정 회차: `fix.md`와, 이전에 검토한 커밋(`fix.md`의 `reviewed_commit`)부터 새로 보고된 커밋까지의 차이를 읽는다. `review.md`를 그 자리에 새로 쓴다. "결함"의 맨 앞에 `fix.md`의 결함 번호마다 상태(해결 | 미해결 | 이견)를 적는다.
- 지적의 판정은 주도 세션이, 차단의 면제는 소유자만 한다.

## 10. 설계의 몫

- 단계 앞에 병합된 계약(설명 문서, 골격, fixture)과 `docs/design/`은 고정이다. 바꾸는 것은 주도 세션이 낸 계약 변경 꾸러미뿐이고, 그 꾸러미의 `brief.md`와 `scope.txt`가 무엇을 바꾸는지 적는다. 그 밖의 꾸러미에서 바꿀 것이 있으면 고치지 않고 보고서에 요청한다.
- 범위 안에서는 네가 설계한다: 타입, 내부 구조, 시험 설계. 결정과 이유를 보고서에 적는다.
- 호환 분기, 중복 구현, 쓰지 않는 코드를 남기지 않는다. 골격의 "이 단계에 없음" 오류(`NotInThisStage`)는 단계 끝에 남지 않는다.

## 11. Rust 방식 (Zed를 따른다)

- 모델 서비스는 gpui entity다. 불변 `Arc` 스냅샷을 내고 사건을 보낸다.
- 뷰는 스냅샷으로 그리고 render 안에서 계산하지 않는다.
- 1 ms를 넘는 일은 백그라운드 executor로 간다.
- 엔진과 어댑터는 스레드를 쓴다. 비동기 런타임은 없다.
- 행은 높이가 고정이고 가상화한다.
- 상한은 코드 상수다. 크레이트는 작고 한 가지 일을 한다.

## 12. 시험 규칙

- 시험은 동작이 깨지면 실패해야 한다.
- 무손실 왕복(`직렬화(해석(바이트)) == 바이트`)과 편집 국소성은 속성 시험으로 확인한다.
- 시간에 기대는 논리는 순수 핵에서 주입한 시계로 시험한다. sleep을 쓰지 않는다.
- 프로세스 수준 시험은 사건(EOF, 종료, 거부)으로 촉발한다.
- 기준 파일에는 판 필드가 있다. 다시 만드는 것은 계약 변경 꾸러미뿐이다.
- fixture는 손으로 만든 값이다. 시험 대상 코드가 만든 것을 쓰지 않는다.
- 시험 밖에서 `unwrap`, `expect`, `dbg!`, `todo!`를 쓰지 않는다. `#[ignore]`로 통과시키지 않는다.

## 13. 문서 색인

- `docs/design/`, `docs/adr/`: 설계, 결정 기록
- `docs/spec/`: 요구, 화면 기준과 상태 낱말, 용어, Zed 기준 참고서, `functional-spec.md`(기능 사양서: 구현된 기능마다 입구, 규칙과 한계, 검증 수준, 크레이트)
- `docs/architecture/`, `docs/interfaces/`: 계층과 불변식, 품질 규칙, 허용 의존성, 계약, `runtime.md`(실행 구조: 프로세스, 통로, 스레드, 흐름, 디스크 위의 상태), `code-map/`(코드 지도: 색인 `README.md`의 뿌리 폴더·크레이트 표·기능에서 코드로·고치는 법, 크레이트마다의 파일 지도 `pure.md`, `io.md`, `app.md`)
- `docs/process/`: `handover.md`(이어받기: 지금 상태, 열린 일, 처음 할 일), `workflow.md`(꾸러미, 파일 형식, gate), `lead.md`(주도 세션), `setup.md`(이 PC)
- `tools/README.md`: gate, 범위 파일, 빌드 토큰, 정책
