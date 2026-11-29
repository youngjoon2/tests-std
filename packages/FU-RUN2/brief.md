# FU-RUN2 실행 패널의 벤치 값에 그 능력의 검증 수준 (G)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 꾸러미 FU-RUN(main `db033b9`)이 값·출처·원천의 글을 `hbs_station::monitor::reading_text_in` 한 곳에서 짓게 했다. 그러나 그 목표 2(실행 패널의 벤치 값에 검증 수준)는 막혔다(그 보고 `D:\hbstudio-wt\coord\packages\FU-RUN\report.md`의 「리드에게 요청」 1). 모니터는 레지스트리(관찰의 `role_type` → `Registry::lookup` → 읽기의 그룹, 없으면 `base`)와 관찰(그 역할에 배선된 장비의 `verification` 증거)로 수준을 정한다. 실행 패널에는 레지스트리가 없어서 늘 `검증 수준 알 수 없음`을 보인다.

## 주도 세션의 판정

FU-RUN 보고의 길 (a)를 고른다: 조립이 모니터에 주는 레지스트리(`crates/hbstudio/src/assembly_stage5.rs`의 `set_inputs` 근처)를 실행 패널에도 준다. 작업공간 `Analysis`의 공개 표면을 넓히는 길 (b)는 쓰지 않는다.

## 목표

1. 역할 → 배선된 장비 → 그 읽기 능력의 증거를 찾는 일을 한 곳(`hbs_station`)에 두고, 모니터와 실행 패널이 그것을 쓴다. 지금 `hbs_view_monitor::reading_levels`에 있는 찾기를 옮긴다.
2. 조립이 실행 패널에 레지스트리를 준다. 실행 패널은 벤치 값마다 그 능력의 증거를 `reading_text_in`에 넘긴다. 레지스트리나 증거가 없으면 지금처럼 `검증 수준 알 수 없음`이다.
3. 벤치 패널의 능력별 검증 행(`crates/hbs_view_bench/src/evidence.rs`의 `verification`)이 같은 철자 → 낱말 대응을 따로 쥔다(FU-RUN 보고의 「남은 것」 2). 그것도 `hbs_station`의 같은 대응을 쓰게 한다. 화면 글은 그대로다.
4. 계약 문서를 맞춘다: `hbs_station.md`, `hbs_view_run.md`, `hbs_view_monitor.md`, `hbs_view_bench.md`, `hbstudio.md`. FU-RUN이 남긴 「뒤에 바뀜(FU-RUN)」에 main `db033b9`를 붙인다.

## 판단 (주도 세션)

1. 검증 수준은 정직성 규칙 8이다. 수준은 원천(이 PC의 적합성 기록에서 온 장비의 증거)이 말한 것만이다. 레지스트리 없이 짐작하지 않는다(FU-RUN 보고의 설계 결정).
2. 실행 패널에 생기는 입력은 조립이 부르는 것이어야 한다(쓰지 않는 코드를 남기지 않음).
3. `crates/hbstudio/tests/surface/`는 같은 때 꾸러미 FU-LANG이 고친다. 새 시험은 다른 시험 모듈에 둔다.

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 찾기가 한 곳이고 두 뷰가 그것을 쓴다(시험).
2. 실행 패널의 벤치 값이 그 능력의 수준을 보인다: 같은 역할의 두 읽기가 다른 능력(수준)에 들 때 각자의 수준이 나오는 시험(두 언어). 레지스트리가 없을 때 `검증 수준 알 수 없음`인 시험.
3. 조립이 실행 패널에 레지스트리를 주는 것을 보는 시험(조립의 창 없는 시험).
4. 벤치 패널의 검증 행의 글이 그대로임을 보는 시험.
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-RUN2\report.md`

## 추가 (띄운 뒤에 더함, 주도 세션)

꾸러미 FU-TOOL이 gate에 Markdown 링크 단계 `links`를 들였다(main에 병합). 그 단계가 이 꾸러미 범위의 `docs/interfaces/hbs_view_bench.md` 69행에서 GitHub이 링크로 그리는 깨진 링크 셋을 찾았다: 대괄호 낱말 바로 뒤의 괄호가 목적지로 읽혀 `` [..](`bench-page-discover`) `` 같은 꼴이 링크가 된다(`bench-page-discover`, `bench-page-identify`, `bench-page-connect`). 그 셋이 링크로 그려지지 않게 고친다(대괄호 이스케이프 `\[`나 괄호 앞의 다른 글 같은 것. 보이는 글은 그대로). 인수 점검의 핵심 gate는 main의 gate(그 단계 포함)로 돈다. 이 파일을 고치면 그 단계가 이 파일의 모든 링크를 본다.

## 추가 2 (첫 보고 뒤, 주도 세션의 판정)

첫 보고(`report-r1.md`, 커밋 `600625b`)의 막힘(목표 2)을 푼다.

- **길 S를 승인한다.** `hbs_station`이 `hbs_catalog`에 의존한다(`[dependencies]`에 `hbs_catalog`, 시험에 필요하면 `[dev-dependencies]`에 그 `fixtures`). `tools/policy/layers.json`이 이 간선을 허용한다(model → `@pure_data`). `crates/hbs_station/Cargo.toml`과 `Cargo.lock`을 `protected` 줄로 허락한다. `Cargo.lock`의 바뀜은 그 의존의 줄뿐이어야 한다. 같은 파일의 `fixtures` 주석도 사실대로 맞춘다.
- `role_type` → `Registry::lookup` → 그룹 → `reading_verification`을 station의 함수 하나로 두고, 모니터의 `reading_levels`와 실행 패널이 그것을 쓴다. 조립은 모니터에 주는 레지스트리를 실행 패널에도 준다(수용 기준 2·3). 길 V와 P는 쓰지 않는다.
- worktree의 가지에 main `80c44b1`을 합쳤다(커밋 `c966901`. gate 정책이 바뀌었다: Markdown 링크 단계 `links`, `hbs_rpc` 시험 하나, 앱 실행 폴더의 배치 검사). `scope.txt`의 `base`를 그 main으로 옮겼다. 이 위에 커밋을 더한다.
- 보고는 `report.md`에 새로 쓴다(첫 보고는 `report-r1.md`로 옮겼다). "변경 요약"의 맨 앞에 첫 보고 뒤에 한 일을 적는다.

## 추가 3 (주도 세션)

꾸러미 FU-LANG(main `80c44b1`, 이 가지에 합쳐짐)이 `hbs_wire::WireError::message_in(Language)`을 들였고, 그 보고(`D:\hbstudio-wt\coord\packages\FU-LANG\report.md`의 「계약과 다른 점, 남은 것」 1)가 모니터의 남은 자리를 적었다: `crates/hbs_view_monitor/src/form.rs`의 `unsendable`이 `{fault:?}` Debug 철자를 쓴다(부르는 곳 `form.rs`의 `manual_argument`와 `form/direct.rs`의 한계 수량). 그 글을 `message_in`의 글로 바꾸고, 시험 `tests/form/controls.rs`의 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`와 계약 `docs/interfaces/hbs_view_monitor.md`의 「FX-UI2d · 보낼 수 없는 값」을 맞춘다.
