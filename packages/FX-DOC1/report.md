# FX-DOC1 보고
- rev: 16 | package: FX-DOC1 | status: done
- branch: pkg/FX-DOC1 | commit: 63f66b7257e0abb2178e285a9ba5ac42a0768466 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

base `db916bb9`(지시의 "지금 main") 위의 문서만 고쳤다. 코드, 시험, fixture, `docs/interfaces/`는 고치지 않았다. 설명서는 하위 에이전트 여섯이 나눠 맡았다: 기존 장의 흐름 둘(M1a 앞쪽, M1b 뒤쪽), 새 장 초안 넷(C1 DUT 프로필, C2 팩·타입·모델, C3 명령줄, C4 판정). 초안은 이 에이전트가 읽고 설명서에 넣었다. 설계, ADR, 명세는 이 에이전트가 직접 고쳤다.

| 파일 | 바뀐 것 |
|---|---|
| `docs/manual/README.md` | 판 줄과 목차. 기존 장 서른여섯의 흐름을 지금 main에 맞춤. 새 장 일곱: 판정 읽는 법, DUT 프로필과 상속, 멀티 프로필로 보드 계열 짜기, 프로젝트 팩, 타입 파일과 쌍둥이, 시뮬레이션 모델, 명령줄과 종료 코드. 목차에 「보드와 팩」, 「명령줄」 무리를 더함 |
| `docs/adr/0039-full-review-owner-bundles.md` | 새 ADR. 판정 97의 소유자 답 |
| `docs/adr/0040-multi-profile-genericity.md` | 새 ADR. 소유자 범용성 정의(판정 98.5)와 D-19~D-28 |
| `docs/adr/0041-host-only-code-commands-in-simulation.md` | 새 ADR. D-8, S5-OD-3을 닫음 |
| `docs/adr/README.md` | 색인에 0039~0041 |
| `docs/design/README.md` | 확정된 결정 목록 끝에 세 ADR을 가리키는 줄 |
| `docs/design/04-packs.md`, `10-ui.md`, `16-stages-3-to-7.md` | zip을 폴더 설치로, OD-7.1, S5-OD-3, S5-OD-13, S5-OD-10의 모니터 |
| `docs/design/06-script-format.md` | 6.7의 적용 범위(D-19~D-21, D-23, D-28), 6.7의 약한 근거(D-3), 6.8의 절차(D-22) |
| `docs/spec/ux.md` | 2.1의 팩 관리자(zip)와 결과(내보내기), 3절 「라벨의 아이콘」 표에 실행 쪽 상태 여덟 행, 10절 |
| `docs/spec/requirements.md` | PCK-10(zip), DUT-3(D-28), CHK-6(D-19·D-21·D-23), EXE-6(진입점 둘) |
| `docs/spec/glossary.md` | 실행 프로필, 목록 프로필, 절차 파일, 프로필 축의 실행, 프로젝트 팩, 타입 파일. 팩 행에 폴더 설치 |
| `docs/spec/scenario-and-export.md` | CI 절에 PowerShell 5.1의 UTF-16 함정과 결과 화면의 내보내기 |
| `docs/architecture/quality-rules.md` | ST-2와 새 「PC 단위 상태(ST-2)」 표(수락 기록 `reviewed-run-inputs.txt`), HB-23을 ADR 0041의 읽기로 |

## 수용 기준별 근거

### 1. "고칠 것"마다 고친 자리

**설명서의 흐름** (모두 `docs/manual/README.md`)

- 결과 이력: 실행 아닌 폴더, 찢긴 기록의 미완 (FX-UI2c)
  - 결과 보기 > 실행 이력: 「기록 · 쓸 수 없음({폴더}: {이유})」 행. 남은 실행은 열고 지울 수 있다. 그 폴더는 지우지 않는다. 기록 폴더가 없으면 빈 이력(FX-UI2).
  - 결과 보기 > 기록 행 > 끝까지 쓰이지 않은 기록(새 절): `기록 미완`과 「찢긴 마지막 줄 · …」.
- 기록 안의 권한 카드, 변경 요약 막대와 [변경 검토 열기], 위치 없는 편집 권한의 자동 거절 (FX-UI2c)
  - AI와 대화하기 > 대화 화면과 단추: 변경 요약 막대와 **[변경 검토 열기]**. 컨트롤 줄의 [변경 검토]는 지움.
  - AI와 대화하기 > 권한 카드: 기록 안의 자리, 제목·종류·대상·도구 호출, 「권한 거절(사본 폴더 안의 위치 없음)」.
  - 변경 검토 > 검토 열기.
- 정지한 실행 (FX-UI2d)
  - 결과의 정지 행과 돌지 않은 테스트: 결과 보기 > 기록 행 > 정지한 실행의 결과(새 절).
  - 실행 패널의 끝 사실: 실행하기 > 실행이 끝난 뒤(새 절).
  - 팔레트의 결과 명령: 명령 팔레트 > 명령 목록의 「결과」 묶음(열넷: FX-UI2d 일곱, FX-RES 일곱). 대조표 > 명령 팔레트의 글.
- 대화 기록과 팩 목록의 Ctrl+C (FX-UI2d)
  - AI와 대화하기 > 대화 기록 읽기: 고른 행과 Ctrl+C(메시지 전체나 카드 전체).
  - 팩 관리자 > 팩 목록. 화면 둘러보기 > 목록과 트리 다루기. 단축키 > 대화와 검토, 그 밖의 화면.
- 결과 흐름 (FX-RES)
  - 판정 요약과 [결과 보기]: 실행하기 > 실행이 끝난 뒤. 빠른 시작 > 판정 확인하기.
  - 실패만 보기, 다음·이전 실패: 결과 보기 > 단추 표, 실패만 보기(새 절).
  - 결과 화면의 내보내기: 결과 보기 > 실행 기록 내보내기를 결과 패널 먼저로 다시 씀. 형식은 내보내기 판 2(CSV 19열, `dut`·`dut_digest`·`dut_model`, 근거 열 넷, 경로, 정지와 미완의 행).
  - PowerShell 5.1의 UTF-16 함정: 명령줄과 종료 코드 > PowerShell에서 받을 때. `docs/spec/scenario-and-export.md`에도 적음.
  - 처음으로·한 걸음 뒤로: 결과 보기 > 기록 걷기(단추 여덟의 표와 꺼진 이유).
  - 여러 기록 지우기: 결과 보기 > 기록 삭제 > 여러 기록 지우기. 지금 main대로 연 기록은 빠진다.
- 영어 화면의 엔진 글(FX-MRG3 요청 1, 옛 143·1341·3453행)
  - 처음 띄우기와 화면 언어 > 번역하지 않는 글.
  - 실행하기 > 실행 상태의 흐름.
  - 지금 판의 한계 > 섞여 보이는 언어.
- `hbs help`의 `permit` (FX-CLI3): 명령줄과 종료 코드 > 명령과 도움말(12줄 원문).
- 멀티 프로필 (FX-GEN, FX-GEN-W)
  - 목록 프로필의 절차와 역할 검사: 멀티 프로필로 보드 계열 짜기 > 검사가 프로필마다 보는 것. 원문 편집기 > 진단 띠. 문제 패널.
  - 지운 프로필의 경고: 멀티 프로필로 보드 계열 짜기 > 보드 더하기와 빼기. 벤치 파일에 남은 이름의 앱 경고도 여기에 있다.
  - 절차 파일의 `import`와 층 합침: DUT 프로필과 상속 > 상속(extends)의 표. 멀티 프로필 > 공통과 차이를 두는 곳. 지금의 한계에 `hbs run`의 멈춤을 적음.
  - 팩 단위: 타입 파일과 쌍둥이 > 단위.
  - 음수 한계: DUT 프로필과 상속 > 한계에 묶기. 명령 패널 > 인자 폼. 인자 폼은 아직 음수를 거절한다(아래 "계약과 다른 점").
  - 기능 힌트: DUT 프로필과 상속 > 상속(extends)의 「물려받은 기능이 빠질 때」.
- 판정의 뜻 (FX-ENG2): 판정 읽는 법
  - 노드 오류: 판정 읽는 법 > 노드 오류. 결과 보기 > 원인 행.
  - 벤치·연습의 창과 `wait until` 시간 초과: 판정 읽는 법 > 시뮬레이션과 벤치의 시각. 벤치 폴링 간격의 한계를 상자로 적음.
  - 약한 표본: 판정 읽는 법 > 약한 표본. 사건 줄은 지금 판의 동작을 적음.
  - 시간에 걸쳐 읽지 못하는 원천의 거부: 판정 읽는 법 > 계획이 거부하는 꼴(`source-not-sampled`, `order-on-word`, `window-reversed`).
  - 바이트 `contains`와 주소 비교: 판정 읽는 법 > 엔진이 판정하는 비교.
- GEN-V-10(`call`에 붙인 창은 call이 끝난 뒤부터): 판정 읽는 법 > 창은 붙은 줄에서 센다 > call에 붙인 창.
- 새 장 (GEN-R-9)
  - DUT 프로필과 상속: 키, 한계에 묶기, 상속 표, 프로필 고르기와 결과에 남는 이름.
  - 멀티 프로필로 보드 계열 짜기: 범용성의 뜻(소유자 정의), 예제 짜임(`fixtures/s8/multi_profile`), 공통과 차이, 검사, 더하기와 빼기, 지금의 길, 지금의 한계.
  - 프로젝트 팩: 자리, 허용, `pack.toml`, 이름공간, 그룹 명령, 코드 명령, 확인하는 법, 한계.
  - 타입 파일과 쌍둥이: 선언, 단위, 쌍둥이, 시뮬레이션할 수 있는지, 한계.
  - 시뮬레이션 모델: 가리키는 법, 꼴, 잘못을 찾는 곳, 한계.
  - 명령줄과 종료 코드: 명령과 도움말, 사용법 오류, 언어, `run`의 선택지·결과 줄·표준 오류, `check`와 `plan`, 종료 코드, `export`, `permit list`, 벤치를 여는 명령, `engine`, PowerShell. 옛 「실행 기록 내보내기」의 명령줄 몫은 여기로 옮겼다.
- 그 밖에 각 보고의 설명서 요청(FX-UI1 요청 3, FX-UI2 요청 3, FX-UI2b 요청 3, FX-UI1b의 변경)은 해당 장에 반영했다. 장마다의 자리는 아래 "설계 결정과 이유"의 하위 에이전트 몫에 있다.

**설계와 명세**

- 팩 zip 설치는 넣지 않는다(판정 97)
  - 설계 4장 「신뢰와 안전」의 zip 줄.
  - 설계 10장 표의 팩 관리자 행.
  - 설계 16장
    - 5.2 기능 표의 팩 관리자 행.
    - UC-5.8의 시작·흐름 1·확인 방법.
    - 5.4 물결의 S5-G5 행.
    - 5.6 수단 표.
    - 5.7 소유자 몫의 ELF·zip 행.
    - 5.8 S5-OD-13(닫힘).
    - 5.9 재분석 지점 위험 행.
    - 9장 표 13행.
  - `ux.md` 2.1 팩 관리자 행.
  - 요구 PCK-10.
  - 용어집의 팩 행.
- 설계 16장 OD-7.1(진입점은 명령줄과 결과 화면 둘 다)
  - 7.8 OD-7.1(닫힘).
  - UC-7.1 흐름 3. UC-7.2 흐름 1. 7.4 물결의 S7-CXG 행.
  - 함께 고친 곳: 요구 EXE-6, `ux.md` 2.1의 결과 행, 설계 10장의 결과 행.
- 설계 6.7절의 "프로필 축" 문장을 D-28로
  - 6.7 「적용 범위」를 하위 목록으로 다시 씀: D-19·D-7·D-23의 목록 프로필 검사, D-20, D-21, D-28.
  - 6.8 절차 줄(D-22).
  - 6.7 약한 근거에 D-3 한 문장. 아래 "설계 결정"을 본다.
  - 설명서에는 지금의 한계를 적었다: 멀티 프로필 > 지금의 한계, 여러 보드를 돌리는 지금의 길, 지금 판의 한계 > 화면과 동작.
  - 함께 고친 곳: 요구 DUT-3·CHK-6, 용어집.
- 설계 16장 5.8의 S5-OD-3을 D-8로 닫음
  - S5-OD-3 행(닫힘). 5.9의 "HB-23과 SIM-5가 부딪힌다" 행.
  - `quality-rules.md` HB-23. ADR 0041.
  - 설명서에는 적지 않았다: 프로젝트 팩 > 코드 명령은 base의 동작(`host_only`도 `cannot-simulate`)을 적는다.
- `ux.md` 3절 「라벨의 아이콘」 (FX-UI2b의 「고른 아이콘」)
  - 행 여덟을 더함: 벤치 패널·모니터의 상태 줄, 채널 행, 유휴 카운트다운과 통전 기록부, 디버그 띠, 팩, 대화. FX-UI2d·FX-RES가 고른 결과 보기의 정지 행, 실행 패널의 끝 사실과 판정 요약도 넣었다. 모두 코드(`hbs_station::Severity`, `hbs_view_*`)로 확인했다.
  - 3절의 안내 문장과 10절 표의 행도 고침.
- `quality-rules.md`의 PC 상태 표에 수락 기록 파일
  - ST-2에 수락 기록을 더함.
  - 새 표 「PC 단위 상태(ST-2)」: 자리는 로컬 앱 데이터 `hbstudio\reviewed-run-inputs.txt`(`crates/hbstudio/src/assembly_run.rs`), 뜻, fail closed, 계약.

**ADR 셋**

- 0039, 0040, 0041은 `docs/adr/README.md`의 "쓰는 법"(머리 표, 맥락, 결정, 근거, 결과, 대체하는 기록)을 따랐다. 색인 표에 셋을 더했다.
- 근거 칸은 판정과 검토 파일에 적힌 사실만 썼다. 판정에 이유가 없는 곳은 그렇다고 적었다. 예: 0039의 OS 알림, 0040의 "판정 99는 판단마다 이유 칸을 따로 두지 않았다", 0041의 "판정은 고르지 않은 안을 적지 않았다".

**설계 목차**

- `docs/design/README.md`: 「확정된 소유자 결정」 끝에 「7단계 뒤의 전체 검토와 범용성 검토에서 정한 것」 세 줄을 더함. 각 줄이 ADR 0039, 0040, 0041을 가리킨다.

### 2. 핵심 gate PASS

아래 "gate 출력". 커밋 `63f66b72`의 작업 트리와 같은 상태에서 돌렸다.

### 그 밖의 확인

- 링크: 고친 문서 열넷의 상대 링크와 앵커를 GitHub 꼴 slug로 검사했다. 문제 0개다(`target\fxdoc1\linkcheck.py`). NM-2.
- private 값: 더한 줄에서 사용자 경로, 사용자 이름, COM 포트, 문서용(192.0.2.x)이 아닌 IPv4를 찾았다. 없다. 예시는 `D:\example`, `EXAMPLE0001`과 저장소 fixture의 가짜 값이다.
- 줄 끝은 LF, CR은 0개다. 옛 어휘는 gate의 이름 훑기가 통과했다.

## 설계 결정과 이유

- **나눠 맡김.** 설명서가 3,500줄이고 보고가 스물이라, 기존 장은 둘로 나누고 새 장은 넷으로 나눠 하위 에이전트에게 맡겼다. 같은 지침 파일(`target\fxdoc1\agent-common.md`)로 고정 어휘, 코드로 확인, "지금 main에 없는 것" 목록, 새 장 앵커를 맞췄다.
  - 새 장은 초안 파일로 받아 이 에이전트가 읽고 넣었다.
  - `hbs export`의 형식 설명이 두 장에 겹쳐서, 명령줄 장은 결과 보기의 「실행 기록 내보내기」로 링크하게 줄였다. JUnit classname 규칙(`hbs.id`, `hbs.run`)은 그 절로 옮겼다.
- **새 장의 자리.**
  - 판정 읽는 법은 결과 보기 뒤.
  - DUT·멀티 프로필·팩·타입·모델은 팩 관리자 뒤의 새 무리 「보드와 팩」.
  - 명령줄은 AI 도우미 뒤의 새 무리 「명령줄」.
- **설계 6.7의 약한 근거.** 지시의 목록에는 없지만, C4가 설계 6.7과 D-3이 어긋나 보인다고 보고했다. 판단 D-3의 문장을 6.7에 한 문장으로 더했다. 범위의 보호 경로이고, 판단을 설계에 담는 지시의 목표 2에 맞는다.
- **HB-23.** ADR 0041 결정 4로 "팩 프로세스"를 장비 드라이버 프로세스로 좁혔다.
  - D-8과 FX-ENG3 지시의 판단 1에서 따라 나온 읽기다. 코드 명령이 호스트 인터프리터로 돌면 팩 프로세스가 뜬다.
  - 설계 7장 102행의 같은 문장은 범위 밖이라 그대로 두었다(요청 3).
- **설계 6.9의 `ecu_b` 예시는 고치지 않았다.** D-27의 `[var]` 합침은 아직 main에 없다(FX-GEN2). 그 예시는 오류 말뭉치 `fixtures/s2/errors/cycle.hbt`가 내는 글이라, fixture가 바뀌기 전에 고치면 설계와 말뭉치가 어긋난다(요청 2).
- **하위 에이전트 몫**(설명서의 자리)
  - M1a: 이 설명서에 대해 ~ 문제 패널, 명령 팔레트, 설정 창, 단축키, 대조표의 앞쪽 하위 절. FX-UI1·UI1b·UI2(조립 알림)·GEN-W·MRG3(143행)·UI2d·RES(팔레트).
  - M1b: 실행하기 ~ 변경 검토, 상태 낱말, 문제 해결, 용어 풀이, 대조표의 뒤쪽 하위 절, 지금 판의 한계. FX-UI2·UI2b·UI2c·UI2d·RES·MRG3·CLI·CLI2·STOP·MRG2·ENG1.
  - C1~C4: 새 장.

## gate 출력

```
[gate] Selection: owners of changed files []; crate entries [hbstudio]; readers of changed files [hbs_catalog (docs/design/06-script-format.md), hbs_plan (docs/design/06-script-format.md), hbs_schema (docs/spec/ux.md), hbs_script (docs/design/06-script-format.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/spec/ux.md), hbs_workspace (docs/architecture/quality-rules.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2495 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 417 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그: `D:\hbstudio-wt\g2\target\fxdoc1\gate1.log`.

## 계약과 다른 점, 남은 것

### main이 base 뒤로 움직였다(2차의 몫)

- 이 커밋은 `main 1903d2fb`와 `git merge-tree`로 충돌 없이 합쳐진다(트리 `c4b53b19`).
- 그 사이 FX-ENG3(`8665f0c1`)과 FX-ENG4(`1903d2fb`)가 병합되었다. 지시대로 base의 동작을 적었으므로, 아래 문장은 병합한 main에서 낡는다. 2차가 고칠 몫이다.
  - 프로젝트 팩 > 코드 명령과 지금의 한계: 시뮬레이션이 `host_only`도 `cannot-simulate`로 거절한다는 문장(FX-ENG3, D-8).
  - 시뮬레이션 모델 > 잘못을 찾는 곳과 지금의 한계: 모델의 쌍둥이 이름을 사전 점검이 보지 않는다는 문장(FX-ENG3).
  - 판정 읽는 법 > 약한 표본: 사건 줄은 약한 맞는 항목 하나로 판정 불가가 된다는 문장(FX-ENG4).
  - 판정 읽는 법 > 사람의 정지: 정지가 아닌 끝에는 돌지 않은 테스트의 행이 없다는 문장(FX-ENG4).
  - 결과 보기 > 정지한 실행의 결과의 마지막 줄. 지금 판의 한계 > 「정지가 아닌 끝」.
  - 명령줄과 종료 코드의 결과 줄 표(`not_run`의 새 이유).
  - ADR 0041과 HB-23의 "구현은 FX-ENG3(하는 중)". ADR 0040 결과의 "하는 중" 목록.

### 범위 밖이라 고치지 않은 것(계약 문서, 지시: `docs/interfaces/`는 고치지 않는다)

- `docs/interfaces/hbstudio.md`. 판정 9절의 문서 꾸러미 행과 보고의 요청이다.
  - FX-UI2 요청 2(수락 기록 파일의 자리, `RevealReview`, 안전 상태로·남은 통전·남은 제안의 알림, 사본 이름, 테스트 묶음 제안).
  - FX-UI2b 요청 3(`LoopRounds`, 첨부 후보의 가린 필드).
  - FX-UI2d가 남긴 FX-UI1b 절의 낡은 문장(「기록 삭제와 기록 걷기는 넣지 않았다」, `LEFT_TO_OTHERS`). 이것은 FX-UI2e의 몫이기도 하다.
  - 지금 그 문서에 이 낱말들이 없다.
- 하위 에이전트가 찾은 계약과 코드의 어긋남(설명서는 코드대로 적었다)
  - `hbs_cli.md`의 낡은 앞 절: 8.1 `Missing { <command> }`의 옛 명령 목록, 8.5, 3.1~3.3의 옛 `run` 사용법과 `NotSupportedYet`, 20.3의 `check` 선택지, 「기록 내보내기 (계약 50)」의 "내보내기 판 1".
  - `hbs_cli.md` 20.6: `plan`의 종료가 20.5절의 4(고정 팩 문제 포함)를 따른다고 적었다. 코드(`check.rs`의 `plan()`)는 `pinned_pack_problems`를 세지 않는다. 고정 팩만 깨진 경우 `check` 1, `plan` 0이다. 시험이 없다.
  - `hbs_cli.md` 22.6절: 1810행은 코드 어댑터 팩을 `CodePackUnsupported`로 거부한다고 하고, 1891행과 코드는 허용된 코드 명령을 시험한다.
  - `hbs_record.md` 「내보내기 판 2」: `dut` 등을 "clock 다음 속성"이라 적었다. 손 기준에서는 `<properties>` 안의 `<property>` 요소다.
  - `hbs_workspace.md` 27.32: 「2단계에는 고르는 화면이 없으므로 앱에서는 늘 이것이다」(`NoDutProfile`)가 낡았다.
  - `hbs_catalog.md` 16.7: 모호한 단위의 글이 「서로 다른 뜻으로」라고 한다. 그런데 `SymbolTaken`은 뜻이 같은 겹친 선언과 한 팩 안의 중복에도 생긴다.
- 코드와 명세의 어긋남(결함 후보. 설명서는 지금 동작을 적고 한계로 밝혔다)
  - 인자 폼의 음수: `hbs_view_command/src/editing.rs`의 `out_of_range`가 한계에 묶인 음수를 `min`과 상관없이 거절한다. 계획(`hbs_plan/src/action.rs`)과 가드는 D-25로 받는다. D-14("구조 편집과 같은 이유")가 음수에서 갈린다.
  - 목록 프로필의 값 진단(FR-FNA-13): `limit-exceeded`, `range-exceeded` 같은 글에 프로필 이름이 없다. 데이터에만 있다.
    - `hbs_cli/src/diagnostic.rs`의 주석은 "글이 프로필을 말한다"고 한다. 이 전제는 `dut-value-missing`에만 맞는다.
    - 앱의 뷰도 `DiagnosticData::Profile`을 그리지 않는다.
  - `hbs_cli/src/output.rs`의 채널 끝 상태 영어 `Commanded (unconfirmed)`가 ux 3절의 고정 어휘 `Commanded (unverifiable)`와 다르다.
  - 구조 편집은 `개발 중` 팩의 코드 명령을 끈다(`hbs_workspace/src/form/author.rs`). 벤치 사전 점검과 `packs::command::selected`는 `개발 중`을 받는다. 판단이 필요해 보인다.
  - 결과 보기와 명령줄은 사전 점검 거부를 철자(`cannot-simulate`)로 보인다. ux 3절의 `시뮬레이션할 수 없음`, `DUT 모델 없음` 낱말은 그 자리에 나오지 않는다. 앱 결과 화면에서 `StatusWord::NoDutModel`을 쓰는 곳도 찾지 못했다.
  - FX-UI2 보고는 벤치 패널의 [안전 상태로]도 보낼 수 없으면 알림을 낸다고 적었다. 코드는 그 단추를 `can_request_safety()`로 끈다(`hbs_view_bench/src/lib.rs`). 알림은 상태 표시줄 단추와 Ctrl+Shift+F12에서만 난다.
- 설계에서 범위 밖이라 고치지 않은 곳
  - 설계 7장 102행: "시뮬레이션 세션은 팩 프로세스를 띄우지 않는다". ADR 0041 결정 4의 읽기와 맞춰야 한다.
  - 설계 14장 207행: "적은 표는 통째로 바뀐다". D-27과 함께 바뀐다.
  - 설계 3장 34행: 팩 단위 예 `Pa`. D-24로 제품 단위가 되었다.

### 확인하지 못한 것("아직 확인하지 않았습니다"로 적거나 쓰지 않음)

- 실제 Windows 한국어 IME에서 조합 중 Ctrl+S·Ctrl+Shift+F12의 모습. 원문 편집기 포커스에서 Ctrl+Alt+V.
- D-22 멈춤이 앱 실행에서 보이는 글. 모델 쌍둥이 이름 결함(`handshake_failed`)이 앱에 보이는 모습.
- 팩 목록 Ctrl+C가 복사하는 글의 정확한 꼴. 「통전 기록부 · 쓸 수 없음({이유})」의 이유 글. zip 경로를 넣었을 때의 글.
- 벤치의 폴링 공백이 실장비에서 얼마나 생기는지.
- PowerShell 5.1 `>`의 UTF-16 재작성은 Windows의 동작이라 코드로 확인할 수 없다. 옛 설명서의 문장을 옮겼다.
- 한계의 「OS 알림 없음」은 판정 97의 "OS 알림(미룸)"을 실행 끝의 Windows 알림으로 읽고 썼다.

### 소유자 확인 필요

- 사진과 글이 어긋나는 곳. 글은 코드대로 고쳤고 사진 설명에 차이를 적었다.
  - `images/example-source.png`, `images/explorer.png`: 예제 파일이 넷. 지금은 `.gitignore`까지 다섯.
  - `images/welcome.png`: 최근 폴더 목록과 단추의 꺼진 모양이 없다.
  - `images/run-panel.png`: 첫 줄이 지금은 「대상 · …」이다.
  - `images/results.png`: 단추 줄과 이력 행의 문맥이 없다.
  - `images/pack-manager.png`: 꺼진 단추마다의 이유가 없다.
  - `images/bench.png`: 상태 아이콘, 허가 줄, 채널 행 아이콘이 없다. 설명은 고치지 않았다.
  - 모든 사진: 꺼진 단추와 메뉴의 모양이 그려지기 전의 화면이다.
- 새 장에는 사진이 없다.

## 의존성과 lock 변경

없음. `Cargo.toml`, `Cargo.lock`, 정책 파일, `fixtures/`, 코드, 시험은 그대로다.

## 리드에게 요청

1. **2차 문서 꾸러미.** 위 "main이 base 뒤로 움직였다"의 문장들을 FX-ENG3·FX-ENG4 병합 뒤의 main에 맞춘다. 남은 꾸러미(FX-AUTH, FX-GEN2, FX-BENCH, FX-GEN-W2, FX-UI2e)가 병합되면 설명서의 「지금 판의 한계」와 새 장들의 「지금의 한계」를 함께 고친다. 이 꾸러미가 쓴 지침 파일 `target\fxdoc1\agent-common.md`의 "지금 main에 없는 것" 목록이 그 차례표가 된다.
2. **설계 6.9의 `ecu_b` 예시와 14장 207행.** FX-GEN2가 D-27의 `[var]` 합침과 오류 말뭉치를 바꾼 뒤, 같은 계약 변경이나 문서 꾸러미에서 고친다.
3. **설계 7장 102행과 3장 34행.** 이번 범위의 보호 경로에 없다. ADR 0041 결정 4와 D-24에 맞추는 한 줄씩이다.
4. **ADR 0041 결정 4(HB-23의 읽기) 확인.** 판단 D-8과 FX-ENG3 지시의 판단 1에서 이끈 읽기다. 다르면 HB-23과 ADR 0041의 문장을 고친다.
5. **`docs/interfaces/hbstudio.md`.** 판정 9절이 문서 꾸러미에 준 몫(FX-UI2 요청 2, FX-UI2b 요청 3)이다. 이 지시가 계약 문서를 고치지 말라고 해서 하지 않았다. 다음 G 꾸러미나 계약 변경 꾸러미에 넣어 달라.
6. **결함 후보 판정.** 위 "코드와 명세의 어긋남" 여섯 가지.
   - 인자 폼의 음수(D-14와 D-25).
   - 목록 프로필 값 진단의 프로필 이름.
   - 끝 상태의 영어 `Commanded (unconfirmed)`.
   - `개발 중` 코드 명령.
   - 사전 점검 거부 행의 상태 낱말.
   - `hbs plan`의 종료 코드.

REPORT FX-DOC1 63f66b7257e0abb2178e285a9ba5ac42a0768466 gate=PASS
