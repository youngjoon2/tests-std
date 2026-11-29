# UIX-B 화면 다듬기의 내용 화면 (소유자 지시, 두 번째 Codex 세션, UIX와 나란히, 끝에 한 번 리뷰, G)

## 문제

꾸러미 UIX(화면 다듬기)를 Codex 세션 하나가 하고 있다. 소유자가 Codex 세션 하나를 더 열고 지시했다(2026-11-29, 말 그대로): "codex 세션 하나 더열었어. astra 6.2 ultra 세션이고, 두개의 codex 세션 사용해서 병렬로 진행할 수 있으면 진행해줘." 그래서 화면 다듬기를 둘로 나눈다. UIX는 화면의 뼈대(키트, 셸, 조립, 설정, 공통 문서)를, 이 꾸러미 UIX-B는 화면의 내용(뷰 크레이트)을 맡는다.

- UIX의 지시: `D:\hbstudio-wt\coord\packages\UIX\brief.md`(「추가 1」까지). 문제, 목표, 판단, 「GUI 실물 확인」, 수용 기준, 추측 금지는 그 지시와 같다. 이 지시가 다른 것만 적는다.
- 결정: `D:\hbstudio\docs\adr\0051-ui-overhaul-in-one-codex-session.md`, `0052-screen-design-menu-bar-tree-and-depth.md`, `0053-confirmed-screen-mock-depth-setting-and-defaults.md`. 이 꾸러미도 ADR 0051의 결정이 그대로 걸린다(구현은 Codex 세션, 끝에 한 번 리뷰, GUI 실물 확인은 찍기만).
- 본보기: 확정 견본 `D:\hbstudio-wt\coord\packages\UIX\ui-mock.html`(6판)과 입체감 견본 `button-depth.html`. 처음 설계안 `design.md`는 견본과 다르면 견본이 이긴다.

## 맡는 것 (UIX와 나눈 경계)

| 이 꾸러미(UIX-B) | UIX가 맡음(고치지 않는다) |
|---|---|
| 왼쪽 프로젝트 트리(UC-3, ADR 0053 결정 5): `hbs_view_explorer` | 키트 `hbs_ui`: 단추 네 가지와 입체감, 나뉜 고르기, 떠 있는 면, 구역 부품, 글꼴, 밀도, 줄임과 툴팁 |
| 편집기 쪽 보기와 그 띠, CSV 표 보기(결정 8): `hbs_view_source` | 셸 `hbs_shell`: 제목 표시줄과 메뉴 막대, 영역마다 패널 하나, 패널 머리, 상태 표시줄 아이콘, 탭 줄, 팔레트 |
| 슬롯 보기(결정 7): `hbs_view_steps` | 조립 `hbstudio`(장면 창 `crates/hbstudio/examples/uix/` 포함) |
| 다이어그램(결정 6): `hbs_view_diagram` | 설정: `hbs_view_settings`, `crates/hbs_workspace/src/settings.rs`와 설정 시험(`crates/hbs_workspace/tests/settings/`, `tests/settings_write/`) |
| Command 패널: `hbs_view_command` | 환영: `hbs_view_welcome` |
| 실행 설정, 실행·디버그: `hbs_view_run` | 모델 `hbs_station`, `hbs_runs`, `hbs_assist` |
| 결과, 모니터, 벤치, 팩 관리자: `hbs_view_results`, `hbs_view_monitor`, `hbs_view_bench`, `hbs_view_packs` | 공통 문서: `ux.md`, 설계 10장, `quality-rules.md`, 설명서, 기능 사양서, 코드 지도, README, 문서 목차 |
| AI 대화와 검토, 문제, DUT 보기: `hbs_view_conversation`, `hbs_view_review`, `hbs_view_problems`, `hbs_view_dut` | |
| 트리와 보기에 필요한 프로젝트 자료: `hbs_workspace`(설정 파일 `settings.rs`와 설정 시험은 빼고) | |
| 위 크레이트의 계약 문서(`docs/interfaces/hbs_view_*.md`, `hbs_workspace.md`의 설정 밖의 절) | |

- 경계를 넘어 고쳐야 하면(새 키트 부품, 셸의 자리, 조립의 연결, 새 장면) 고치지 말고 `status.md`의 「막힘」에 적고, 그 항목만 미루고 다음을 한다. 주도 세션이 UIX와 맞춘다.
- `Cargo.toml`과 `Cargo.lock`은 고치지 않는다(새 의존이 필요하면 「막힘」).

## 차례

1. **구조와 자료 먼저.** 지금의 키트로 각 뷰의 배치, 구역, 짧은 요약과 Details, 트리의 구역, 슬롯의 역할 줄, 다이어그램의 줄 맞춤, CSV 표를 짓는다. 단계마다 커밋한다(메시지 `UIX-B: <화면> <요약>`).
2. **키트가 들어오면 모양을 맞춘다.** UIX가 키트 단계(K)를 끝내면 주도 세션이 그 커밋을 이 가지에 합치고 알린다. 그 뒤 키트의 새 부품(단추 종류, 나뉜 고르기, 구역, 떠 있는 면)으로 뷰의 모양을 맞춘다. 뷰 안에서 따로 단추나 그림자를 짓지 않는다(ADR 0052 결정 5, 키트 한 곳).
3. **확인.** UIX의 V 단계가 만든 장면 창과 찍는 명령(이 가지의 출발점에 들어 있다)으로 화면을 찍어 견본과 견준다. 장면이 모자라면 「막힘」에 적는다(장면 창은 UIX의 파일이다).
4. **끝.** 보고를 쓰고 턴을 끝낸다. 공통 문서에 넣을 내용(화면마다 바뀐 것, 설명서의 자리, 바뀐 낱말과 키)은 보고의 「문서 몫」 절에 적는다. UIX가 그것으로 공통 문서를 고친다.

## GUI 실물 확인

UIX 지시의 같은 절과 같다. 이 꾸러미의 worktree는 `D:\hbstudio-wt\g2`이고, 그림은 `D:\hbstudio-wt\g2\target\uix\shots\` 아래에 둔다.

## 범위

`D:\hbstudio-wt\coord\packages\UIX-B\scope.txt`의 경로다.

## 수용 기준

1. 맡은 화면(UC-3, UC-4의 편집기 쪽과 보기 띠·CSV, UC-5, UC-6~UC-12, Command 패널)이 확정 견본대로다. 보고의 표에 화면마다: 구현한 것, 견본과 다른 점과 까닭, 그 화면을 보는 창 없는 시험, 찍은 그림의 파일 이름(영어·한국어 × One Dark·One Light).
2. 창 없는 시험이 새 구조를 본다: 트리의 세 구역과 그 항목, 슬롯 보기의 카드·Timeline·Rows·Details, 다이어그램의 줄 맞춤과 Selected, CSV 표의 열과 슬롯 띠와 거부 목록, 구역 머리, Details의 내용. 새 시험마다 잡을 변이를 보고에 적는다.
3. 잘림이 없다: 기본 글자 크기(UI 14)에서 영어와 한국어로 맡은 화면의 단추, 머리, 칩의 글이 잘리지 않음을 시험이 본다.
4. 지금 있는 명령, 키, 상태 낱말, 꺼진 이유, 정직성(출처, 원천, 계획과 실행의 구분, 「알 수 없음」)이 그대로다.
5. 끝에 핵심 gate PASS.

## 진행 기록과 보고

- 진행 기록: `D:\hbstudio-wt\coord\packages\UIX-B\status.md`(단계, 커밋, 한 것, 「막힘」, 다음).
- 끝 보고: `D:\hbstudio-wt\coord\packages\UIX-B\report.md`(`AGENTS.md` 8절의 꼴, 「문서 몫」 절을 더한다). 마지막 줄 `REPORT UIX-B <커밋> gate=PASS|FAIL`.
- 커밋 메시지는 영어로, 핵심 내용만 쓰고 귀속 줄(Co-Authored-By 같은 것)을 넣지 않는다(소유자 지침 2026-11-29).

## 추가 1 (설정의 파일, 주도 세션)

UIX가 설정 12를 넣으며 `crates/hbs_workspace/src/fixtures/settings.rs`, `crates/hbs_workspace/tests/surface/contract27/settings.rs`를 고친다. 이 둘은 고치지 않는다. `crates/hbs_workspace/src/lib.rs`와 `crates/hbs_workspace/tests/fixture/contract27.rs`는 두 꾸러미가 함께 쓰는 파일이다. 고칠 때는 필요한 줄만 고치고(모듈 선언이나 다시 내보내기 한 줄 같은 것), 파일 전체의 정리나 차례 바꾸기는 하지 않는다. `docs/interfaces/hbs_workspace.md`의 설정 절도 UIX가 고친다.

## 추가 2 (키트 합치기와 막힘의 답, 주도 세션)

1. **키트가 들어왔다.** UIX가 K 단계를 끝냈다(커밋 `ba45f7535aa3cb90cabfab565c0a041be97daf6b`, 쓰는 법은 그 커밋의 `docs/interfaces/hbs_ui.md`). 하던 것을 커밋한 뒤 네 가지에 `git merge --no-ff ba45f7535aa3cb90cabfab565c0a041be97daf6b`로 합친다(메시지 영어, 귀속 줄 없이). 충돌이 나면 `git merge --abort` 하고 `status.md`의 「막힘」에 적는다. 손으로 풀지 않는다. 합친 뒤 키트의 새 부품으로 모양을 맞춘다.
2. **막힘 셋은 UIX로 넘겼다**(UIX 지시의 「추가 4」): 장면(CSV 표, 거부 목록, DUT 폼, 새 트리의 프로젝트 장면), 형식 띠의 나뉜 고르기, 고른 프로필의 연결. 고른 프로필을 받는 탐색기의 자리는 네가 정하고 `hbs_view_explorer.md`에 적는다. 조립이 그것을 부른다. 그동안 나머지 화면을 이어 간다.

## 추가 3 (범위의 base, 주도 세션)

- `scope.txt`의 `base`를 키트 커밋 `ba45f7535aa3cb90cabfab565c0a041be97daf6b`로 옮겼다. 이제 핵심 gate가 네 변경만 본다.
- 주도 세션이 네 커밋 `2a5e28a0`을 UIX 가지에 합쳤다. UIX가 `bind_context`로 고른 프로필을 연결하고, 슬롯·다이어그램·팩 장면에서 하나를 골라 찍히게 한다(네 장면 요청).
- 끝나면 보고를 쓰고 턴을 끝낸다. 보고의 「문서 몫」을 UIX가 공통 문서에 넣는다.
