# DOC-HOME 보고
- rev: 18 | package: DOC-HOME | status: done
- branch: pkg/DOC-HOME | commit: b7dd246a1f0910286b26c51985e4979b8dc0417f | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **추가 지시(둥근 모서리) 반영.** 로고 `docs/assets/hbstudio-logo.svg`에서 바꾼 것:
  - 사각형의 `rx`를 지웠다.
  - 선 끝은 `butt`, 꺾임은 `miter`로 바꿨다.
  - 이 내용은 커밋 `b7dd246`이다. 첫 커밋 `76a011c` 위에 더했다.
  - 다른 꾸밈은 처음부터 각진 꼴이었다. Mermaid 노드는 모두 `["…"]` 사각 노드다. 배지는 모두 `style=flat-square`다. 손으로 그린 상자나 카드는 없다. `rx=`, `ry=`, `border-radius`, 둥근 Mermaid 노드가 남지 않은 것을 grep으로 확인했다.
- **`README.md`(영어)와 `README.ko.md`(한국어).**
  - 두 파일 모두 1행이 서로를 가리키는 언어 전환 줄이다.
  - 절의 차례가 같다:
    1. 가운데 머리(로고, 이름, 한 줄 소개, 배지 여섯, 절 바로가기)
    2. 소개
    3. "시뮬레이션 통과는 실장비 검증이 아님" 알림
    4. 설명서 사진 둘
    5. 기능
    6. 동작 방식(Mermaid와 다섯 줄)
    7. 첫 테스트
    8. 명령줄
    9. 상태(수용 체크리스트에서 옮긴 표)
    10. 시작하기
    11. 문서
    12. 저장소 구성
    13. 개발 방식
    14. 라이선스
    15. 감사의 말
  - 두 파일 모두 309줄이다. 표, 코드 블록, 행 차례가 같다.
- **`docs/README.md`(영어)와 `docs/README.ko.md`(한국어).**
  - 1행이 언어 전환 줄이다.
  - 읽는 사람 넷(사용자, 테스트 작성자, 기여자, 에이전트)마다 시작할 곳과 그다음을 적었다.
  - 폴더 일곱의 표를 두고, 폴더마다 절을 두었다. 절에는 읽는 사람, 든 것, 시작할 곳을 적었고, 문서가 스스로 적은 경우에만 고치는 사람을 적었다.
  - `docs/` 밖의 안내 파일 표를 두었다.
- **`docs/assets/hbstudio-logo.svg`.** 손으로 쓴 로고다. 각진 사각형 위에 체크 표시로 끝나는 펄스가 있다. 색은 이 꾸러미가 고른 값이고 테마 값을 옮기지 않았다.
- **`docs/design/README.md` 59행 끝 문장.** "지금은 계약이 병합 대상이고 구현은 꾸러미 AIC-C의 계획이 한다."를 지금 사실로 바꿨다:
  - 계약(AIC-C, main `e50fbff`)과 구현(main `5ef0d50`)이 병합됐다.
  - 구현 꾸러미 목록은 접점 등록부 3.7절의 계약 59 행에 있다.
  - ACC-7.8~7.16은 자동 시험으로 확인이고, 실제 에이전트와의 왕복과 실물 창은 소유자 확인 필요다. 수용 체크리스트로 가는 링크를 달았다.
  - 그 밖의 줄은 건드리지 않았다.

## 수용 기준별 근거

1. **뿌리 README 둘.**
   - 두 파일 모두 1행이 서로를 가리키는 전환 줄이다.
   - 절의 차례, 표의 행, 코드 블록이 같다.
   - 한쪽에만 있던 사실 하나는 다른 쪽에도 넣어 맞췄다. `hbs.exe --lang ko help`가 같은 12줄을 한국어로 쓴다는 문장이다.
2. **docs 목차가 폴더 일곱을 모두 다룬다.**
   - 다루는 폴더: `manual/`, `design/`, `adr/`, `spec/`, `architecture/`, `interfaces/`, `process/`. 각각 표의 행과 절로 있다.
   - `assets/`는 한 줄로 따로 적었다.
3. **상대 링크.**
   - 방법: `target\doc-home\check-links.ps1`을 썼다. 커밋하지 않은 도구다.
     - 코드 울타리 밖의 `](…)`, `src="…"`, `href="…"`를 뽑는다.
     - http, https, mailto 링크는 뺀다.
     - 나머지는 그 파일의 폴더에서 푼다. 대상이 git 색인의 파일이나 폴더여야 하고, 저장소 밖으로 나가면 실패다.
     - `.md` 대상의 `#앵커`는 그 파일의 제목에서 만든 GitHub slug와 대조한다.
   - 도구 자체 확인: 시험 파일을 넣어 돌렸다. 없는 파일, 없는 앵커, 저장소 밖 경로는 FAIL로 나왔다. 있는 앵커와 있는 폴더는 ok로 나왔다.
   - 결과: 다섯 파일(README 둘, docs README 둘, 고친 design/README)의 링크 334개, 실패 0이다. 마지막 커밋 내용으로 다시 돌렸다.
   - 바깥 링크(shields.io, zed, lucide)는 보지 않았다.
4. **근거.** 아래 대조표.
5. **design/README의 낡은 문장.** 고쳤다. 범위 밖에서 찾은 것은 아래 목록이다.
6. **핵심 gate PASS.** 아래 출력.

### 대조표(README 문장 → 근거)

- **소개와 경로.**
  - 한 줄 소개: 설계 1장, AGENTS 1절.
  - 경로는 하나이고 제품 밖은 테스트를 해석하지 않는다: 설계 0장 결론, PRD-1.
  - 앱, 명령줄, CI가 같은 엔진을 쓴다: overview.md 1장, 설계 7장 8행.
- **실장비 알림.** setup.md 9절, ACC-4.3, ACC-4.4, ACC-5.2, 설명서 "사진에 대해"의 주의.
- **사진 설명.** 설명서 "사진에 대해".
- **기능.**
  - 텍스트가 원천: 설계 1장 원칙 1, PRD-4, ACC-1.1.
  - 역할, 프로필, 벤치, 실행당 프로필 하나, 보드 계열: 설계 1장 원칙 2, 0장, ADR 0040, 설계 README의 D-28, 설명서 "DUT 프로필과 상속"과 "멀티 프로필로 보드 계열 짜기".
  - 팩과 std의 다섯 타입과 raw: 설계 0장과 1장 원칙 3, TYP-1, `packs/std/pack.toml`, ACC-2.2, ACC-2.6, ACC-3.9.
  - 쌍둥이와 가상 시계, 장비 없이 도는 환영 예제: TYP-4, 설계 7장 112행, 16장 60행, ACC-4.2.
  - 거부하고 깎지 않음, 무장, 안전 계획, 비상 정지가 아님: 설계 0장, 1장 원칙 6, ACC-3.1~3.30.
  - Ctrl+Shift+F12: 설명서의 주의 문단, ACC-4.1.
  - 판정 낱말: 설명서 "결과 줄".
  - 모르는 것과 없는 것: 설계 1장 정직성, AGENTS 2절.
  - 기록과 내보내기: 설명서 "hbs export"와 "실행 기록 내보내기", ACC-7.2.
  - 디버거: 설계 8장, 설명서 "디버그", ACC-3.12, ACC-5.1.
  - 편집기: D5, 설계 10장, 설명서 "원문 편집기", "단계와 다이어그램", "명령을 치지 않고 쓰기", "문제 패널", "명령 팔레트", "CSV 형식으로 보기와 변환", ADR 0038, ADR 0042, ACC-2.7, ACC-3.11, ACC-7.6, ACC-7.7.
  - 벤치 도구: 설명서 "벤치 설정 마법사", "벤치 패널", "벤치 연결 확인과 무장", "모니터와 수동 조작", "팩 관리자", O3.
  - AI: 설계 9장, 설계 README의 AI 조작 문단, ADR 0045, 설명서 "AI 도우미 준비", ACC-6.1~6.5, ACC-7.8~7.16.
  - 화면 언어: 설명서 "처음 띄우기와 화면 언어"와 "명령줄의 언어", ADR 0037, ACC-7.5.
- **동작 방식.**
  - 그림: overview.md 1장의 그림과 줄, 용어집 "접속점".
  - 앱은 장비에 닿지 않고 stdio로 엔진을 부리며, 시뮬레이션 실행은 `hbs run --simulated`와 같은 뜻: overview.md 1장, 설계 16장 148행, 설계 7장 8행.
  - 팩의 타입도 시뮬레이션: 설계 7장 112행.
  - 검증 수준 넷, 이 판은 앞의 둘만, `--require verified`는 늘 거절: 설계 1장, 설명서 "hbs run" 표, 설명서 "지금 판의 한계".
  - MCP 둘과 파이프, 조작은 새 경로가 아님: 설계 README, overview.md 1장 마지막 줄, ux.md 1101행, 설명서 "에이전트 경로 적기".
  - 크레이트 51개: Cargo.toml의 members, overview.md 2장.
- **첫 테스트.**
  - 환영 탭이 예제 파일을 쓴다: 설명서 "빠른 시작", `crates/hbs_workspace/src/example.rs`.
  - 예제 세 파일은 `templates/welcome/`에서 바이트 그대로 옮겼다.
  - 줄마다의 뜻 표: 설명서 "예제 안에 든 것".
  - F4와 실행: 설명서 "테스트 돌리기".
  - 명령 두 줄의 꼴: `hbs.exe help`의 사용법(설명서, `crates/hbs_cli/src/main.rs`).
  - 동작 근거는 `crates/hbs_cli/tests/fx_eng3/mod.rs`다. 실제 hbs.exe와 hbs-sim.exe로 templates/welcome을 돌려 check가 0, run이 0이고 출력에 "Passed: Welcome banner"가 있다. 그 시험은 테스트 하나를 더한 파일과 `--test`를 쓴다. README의 두 줄 그대로는 돌리지 않았다.
  - 결과 줄은 설명서 "결과 줄" 표 1, 4, 13행의 "꼴"로만 보였다. 실제 출력을 옮긴 것이 아니다.
  - 큰 예제: 설계 14장, `fixtures/README.md`, `fixtures/s8/multi_profile/tests/all_boards.hbt`.
- **명령줄.**
  - 명령 표: 설명서 "명령과 도움말", "hbs check와 hbs plan", "벤치를 여는 명령".
  - 종료 코드와 "0은 모두 통과가 아님": 설명서 "종료 코드".
  - 실제 장비 경고: 설명서의 "주의: 아래 명령은 실제 장비를 엽니다".
  - 도움말 12줄: 설명서 4557~4570행이 main.rs와 같고, hbs_cli.md FX-CLI3 절에도 있다.
  - `--lang ko help`: 설명서 4572행.
- **상태 표.** 요구 4장이다. 모든 ACC가 한 행 이상에 들고, ACC-3.13만 두 행에 든다.
- **시작하기.**
  - 필요한 것: setup.md 11절과 4절, `rust-toolchain.toml`.
  - 준비: setup.md 11절 1·4·5, tools/README "cmd.exe entries". clone은 계정 없는 `<repository-url>`이다. 폴더 이름 hbstudio는 hook이 요구한다(setup.md 5절).
  - 빌드와 시험: setup.md 6절과 11절 6, tools/README "Commands". `--all-features`는 fixtures/README에서 왔다.
  - 빌드 자리, 30 GB, `'--'`: setup.md 4·6절, tools/README "Build tokens".
  - gate: setup.md 11절, tools/README, AGENTS 8절.
  - 설치 프로그램이 없고 실행 파일이 자리로 서로를 찾는다: `crates/hbs_cli/src/install.rs`, `crates/hbs_files/src/places.rs`, `crates/hbstudio/src/main.rs`, `crates/hbstudio/src/inputs.rs` 86~87행, 설명서, `crates/hbs_cli/tests/support/mod.rs`의 install, `crates/hbstudio/tests/support/engine.rs`.
- **문서는 대부분 한국어.** `docs/*.md` 모두에 한글이 있다.
- **저장소 구성.** Cargo.toml, `packs/std/pack.toml`, `templates/`, `conformance/`, fixtures/README, tools/README.
- **개발 방식.** 설계 README "설계가 바뀌는 방식", interfaces.md 1장, AGENTS 7·8절, workflow.md.
- **라이선스.** `LICENSE` 파일이 없다. 지시 판단 5.
- **감사의 말.** `crates/hbs_ui/NOTICE.md`, `crates/hbs_shell/NOTICE.md`, D5, zed-reference.md.
- **docs README의 폴더 설명.** 각 문서의 머리 문단과 절 제목, AGENTS 0·7·10절, CLAUDE.md에서 왔다.

## 설계 결정과 이유

- **예제는 `templates/welcome`.** 영어로 쓰였고, 환영 탭이 실제로 쓰는 파일이며, 실제 hbs.exe 시험이 있다. `boot.hbt`는 주석과 about 줄이 한국어라 큰 예제는 링크로만 가리켰다.
- **결과 줄은 꼴로만 보였다.** hbs.exe를 돌리지 않았으므로 출력을 짓지 않았다.
- **사진은 `welcome.png`와 `example-source.png`.**
  - 둘 다 열어 봤다.
  - `example-source.png`의 문제 패널에는 잘린 경로 `D:\hbstudio\target\lead\manual\demo\hbstu…`가 보인다. 저장소의 빌드 폴더이고 사용자 이름이나 사용자 프로필 폴더가 아니다. 같은 뿌리를 AGENTS와 setup.md가 이미 적는다.
  - 설명서 사진은 추가 지시가 말하듯 둥근 모서리를 바꾸기 전의 화면이다.
- **배지.** shields.io의 flat-square 배지로 사실만 적었다. 로고를 쓰지 않았고, CI, 릴리스, 다운로드 수 배지는 없다.
- **로고.** 직접 고른 색만 썼다. 추가 지시에 따라 모든 모서리가 각지다.
- **Mermaid.** overview.md 1장을 옮겼고, 노드는 모두 사각이다.
- **시작하기.** 배치를 짓는 스크립트가 저장소에 없어서 절차를 짓지 않았다. 실행 파일이 서로를 찾는 사실만 적었다.
- **상태 표.** 상태 값 넷을 요구 4장에서 그대로 썼다.
- **한국어 문체.** 설명서와 같은 합니다체다.

## gate 출력

마지막 실행(커밋 b7dd246의 내용):

```text
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\DOC-HOME\scope.txt base=f2c5b157482df14c7550eef9f81076fae5c2e7a7; 6 changed path(s)
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 842 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3298 files (3286 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 바뀐 파일이 .rs가 아니어서 gate는 `hbs_bench`를 골라 clippy와 시험을 돌렸고, 모두 통과했다.
- gate를 돌린 뒤 고친 것은 없다.
- 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

**계약과 다른 점.** 없다.

**확인하지 못한 것(소유자 확인 필요).** GitHub이 그린 모습을 보지 못했다: Mermaid, 알림, 가운데 머리, 배지, 사진 너비, 밝은·어두운 테마의 로고.

**설명서 앵커.** 다른 꾸러미가 설명서를 동시에 고친다. 장 제목이 바뀌면 네 파일의 앵커가 깨진다. 병합 뒤에 다시 확인하기를 권한다.

**범위 밖에서 찾은 낡은 문장(고치지 않음).**

1. `docs/adr/README.md` 5행: "0001~0015는 `legacy\docs\adr\`로 옮겨졌고". `legacy\`는 7단계에 지웠다(ACC-7.1). 원천은 태그 `pre-pivot`이다.
2. `docs/spec/requirements.md` 3장 "그 밖" 행이 "CSV 가져오기"를 뺀 것으로 적는다. 설계 13장 27행과 ADR 0038은 그것을 들였다. 같은 표의 "실행" 행에는 ADR 0045의 덧붙임도 없다.
3. `docs/architecture/quality-rules.md` 머리가 "DR-1~DR-7"이라고 적는다. overview는 DR-1~DR-8이다.
4. 기한이나 잠정 표현이 지난 문장:
   - `docs/design/README.md` 27행: "4~7단계는 잠정이다". 4~7단계는 끝났다.
   - 같은 파일 46행의 O1: "4단계 꾸러미를 자르기 전까지 받는다". 기한이 지났다.
   - 같은 O1 문장이 설계 0장 7행, 요구 0장, setup.md 9절에도 있다.
   - 이 꾸러미는 목표 3의 문장만 허락받아서 고치지 않았다.
5. 설명서 "지금 판의 한계": "AI가 제안한 새 파일 … 낡았다고 보이지 않습니다". main `6674db0`(AIC-STALE) 뒤로는 맞지 않는다.
6. 설명서 3599행: "템플릿 팩 여덟". `templates/`에는 드라이버 템플릿 폴더가 아홉 있다. python_relay를 세지 않는 것인지는 확인하지 못했다.
7. `docs/architecture/interfaces.md` 3.7절 계약 59 행의 구현 목록은 AIC-DOC(`5ef0d50`)까지다. 그 뒤 main에 AIC-CLI, AIC-STALE, AIC-TGL이 병합됐다. 이들이 그 행에 들어가야 하는지는 판단하지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `example-source.png`(저장소 빌드 경로가 보임)를 써도 되는지 판단해 주세요. 안 되면 두 README에서 `<img>` 줄을 하나씩 빼면 됩니다.
2. GitHub에서의 모습을 소유자 확인 지점에 넣어 주세요.
3. 범위 밖 목록 1~7을 처리해 주세요.
4. 소스에서 앱을 띄우는 배치(실행 파일들과 `packs\`)를 짓는 절차나 스크립트가 저장소에 없습니다. README는 사실만 적었습니다. 필요하면 그 몫을 정해 주세요.

REPORT DOC-HOME b7dd246a1f0910286b26c51985e4979b8dc0417f gate=PASS
