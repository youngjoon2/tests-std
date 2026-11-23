# S3-X-D2 검토 (렌즈 D2: GUI 동작 검증, ux.md의 3단계 요구 대 창 없는 시험)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

## 수행한 검증
- 읽은 것: `AGENTS.md`(main과 같음), `docs/spec/ux.md`(이 커밋) 0~7.1·10·12절, 설계 16장 3.1~3.3절, `S3-CG/part-views.md` 4.1~4.11절, `S3-C/decisions.md` 51~62절, `S3-X/report.md`의 G 소절과 "G 차선 시험별 변이" 표, 계약 `hbs_view_run.md`·`hbs_view_steps.md`·`hbs_view_diagram.md`, `hbs_view_command.md`·`hbs_view_problems.md`의 해당 줄.
- 시험: `crates/hbs_view_{steps,command,problems,diagram,run,results}/tests/**` 전부, src 안의 시험(`steps/src/rows.rs`, `command/src/display.rs`, `results`의 `presentation.rs`와 `history_selection.rs`), `crates/hbstudio/tests/{stage3,run}/**`, `fixture/part3.rs`, `fixture/part4.rs`, `support/engine.rs`, `hbs_runs/tests/runs/replay.rs`의 정지 부분. `hbs_shell/tests/{keys3,subviews}`(base)는 이름만 대조.
- 시험이 보는 것과 화면이 그리는 것을 견주려고 제품 코드를 읽었다: 여섯 뷰의 `render`, 행 원천(`rows.rs`, `layout.rs`, `drawing.rs`, `record.rs`, `words.rs`), `hbs_view_run/src/{panel,settings,launch}.rs`, `hbstudio/src/{assembly_run,assembly_register,main}.rs`, 키트의 `StatusLabel`과 `TreeFrame`.
- cargo, gate, GUI, 화면 도구는 쓰지 않았다.

## 수용 기준 대조 (요약. "자료"는 frame의 열거나 bool을, "글"은 그린 문구를 단언했다는 뜻)
- 확인됨: 문제 패널의 행·Enter 이동, DUT를 바꾸면 `낡음`(자료), 낱말 상수, `step` 하나가 카드 하나, 판정 축 낱말(자료), 신선도 `낡음`·`찾는 중`(자료, 다이어그램 빼고), `쓸 수 없음(이유)` 글, 기록의 줄 `같음`/`옮겨짐`/`사라짐`(자료와 알림 글), 진단 축, 드라이버 검증 수준·출처·원천(글), 시각의 위치 낱말과 시계(단계 카드와 결과의 글), 없는 값을 0으로 그리지 않음(자료), 폼이 스키마에서 생성, 토큰 하나 편집과 미리보기, 범위·단위, 틀린 값의 진단, 풀리지 않은 명령의 원문, 중단 불가 동작의 창 글, `reparented`(자료), IME 조합(창 없는 조합 API), 다이어그램 접는 상자, 타임라인 표(자료), 반복을 펼치지 않음, 세 보기의 함께 강조, `저장하고 실행`, 마지막 실행 다시, 프레임(자료), F4·Ctrl-Shift-F5·Ctrl-Shift-M, 세션 밖 F5/F6/F11, 하위 보기 컨트롤, 포커스, 가상화(다이어그램 빼고), UC-3.1 실제 `hbs.exe`·`hbs-sim.exe`.
- 약함: 명령 패널이 Right 영역(F12), 시뮬레이션 라벨(자료만, F5; 이력 행에 원천 없음 C4), 채널 끝 상태 낱말(F5), 진단 수 0(그린 층 줄, F5), 고정 문구 `설정 안 함`·`제공 안 됨`·`벤더 고유`·`풀리지 않음`·`소속 바뀜`·`들여쓰기만 바뀜`·`준비 실패`·`정리 실패`·`엔진이 해제`·`선택 없음`(자료만, F5), 키보드만으로 편집(F6), 실행 설정 고르기(API로만, F8), 정지(F3), Shift-F5(F3), UC-3.4 DUT 고르기(F9), `미평가(이유)` 시험 없음.
- 없음: 모든 상태 라벨은 아이콘 + 문구(F1), 판정 낱말은 기록의 판정에만(F2).
- 눈으로만: 선 굵기·색·간격, 글리프, 실제 IME, 실제 창과 키.

## 결함
F1 [주요] 상태 라벨이 아이콘 없이 그려진다. `St/src/view.rs:741-746`(badge가 `div().child(status)`), `St/src/rows.rs:90`(모든 행 `icon: None`, `풀리지 않음` 포함), `Cm/src/view.rs:576-582`, `Pr/src/view.rs:366-367`, `Dg/src/view.rs:555`, `Rn/src/panel.rs:283`(`STAGE`), `Rn/src/settings.rs:542-543`(`STAGE`, `BENCH_UNAVAILABLE`), `Rs/src/view.rs:465`. ux 3절 L405 "모든 상태 라벨은 아이콘 + 문구"(예외는 탭 띠 하나), 12절 L1214.
   실패 방식: `낡음`, `쓸 수 없음(…)`, `시뮬레이션 실행`, `쓸 수 없음(이 실행 화면은 시뮬레이션만 지원함)`이 글자만으로 보이고, 이 라벨들의 아이콘을 보는 시험이 하나도 없다.

F2 [주요] 계획 보기가 판정 낱말을 쓴다. `St/src/rows.rs:153-159`, `Dg/src/layout.rs:37-40`. ux 3절 L472(예외는 `hbs check`의 `[정적 검사] 건너뜀(…)` 하나), AGENTS 2절 3.
   실패 방식: 투영의 `test.skip`이 있는 테스트(고른 DUT가 `duts`에 없음)를 단계나 다이어그램으로 보면 `<제목> · 건너뜀(not_applicable)`로 단계 라벨 없이 보인다. 투영 `skip`을 다루는 시험이 없다.

F3 [주요] 정지 사슬을 시험하지 않는다. `Rn/src/panel.rs:181-193`(`RunPanel::stop`), `crates/hbstudio/src/assembly_run.rs:95-101`(RUN_STOP이면 `panel.stop`, 아니면 `rerun`). ux 7절 L883, 7.1절 L903, UC-3.2의 4.
   실패 방식: 조립이 RUN_STOP을 `rerun`으로 보내거나 `RunPanel::stop`이 `Runs::stop`을 부르지 않아도 모든 시험이 지난다. `RunPanel::stop`을 부르는 시험이 없고 `shift-f5`를 누르는 앱 시험도 없다(패널 시험은 `fixtures::publish`로 phase를 직접 넣는다).

F4 [주요] 다이어그램의 신선도를 시험하지 않는다. `Dg/src/view.rs:225-243, 508-526`. `Dg/tests/**`는 `state`도 `message`도 읽지 않는다. 설계 16장 3.2, ux 3절 신선도.
   실패 방식: 원문을 고친 뒤 다이어그램이 `낡음`이 되지 않고 옛 표지를 `현재`로 보이거나, 첫 분석 전에 `찾는 중` 대신 빈 사슬을 보여도 시험이 실패하지 않는다.

F5 [주요] 그린 고정 어휘를 시험이 단언하지 않는다(frame의 열거나 bool만 본다): `Cm/src/rows.rs:239`(`설정 안 함`), `Cm/src/rows.rs:113-138`(`제공 안 됨`, `벤더 고유`), `St/src/rows.rs:221-292`(`풀리지 않음`), `St/src/view.rs:770-773`(`소속 바뀜: n줄`, `들여쓰기만 바뀜: n줄`), `Pr/src/rows.rs:138-164`(층 줄), `Rs/src/record.rs:103`(`{단계} · {판정} · {제목}`), `Rs/src/words.rs:41-48`(끝 상태 낱말), `Rs/src/record.rs:320-347`(`준비 실패`, `정리 실패`, `엔진이 해제`), `Dg/src/drawing.rs:6-19`(`계획 · 상대 · 기준 · 길이`), `Rn/src/panel.rs:145-157`(프레임 글). ux 3절, 5절 L850·L853, AGENTS 12절, ux 12절 L1214.
   실패 방식: `rows.rs:239`를 `"미설정"`으로 바꾸거나, `record.rs:103`에서 `self.stage`를 빼거나, `layer_text`가 Unavailable 층을 `0`으로 그려도 모든 시험이 지난다. 결과 뷰의 `presentation.rs`처럼 행 글을 읽는 시험이 이 자리들에는 없다.

F6 [주요] 키보드만으로 하는 편집을 시험하지 않는다. `St/src/view.rs:748-769`(이동 단추), `Cm/tests/form/**`(값은 `set_field` API로), `hbs_view_steps.md` 6절 C11. ux 5절 L854.
   실패 방식: `위로 옮기기`·`아래로 옮기기`가 키로 닿지 않거나, 영역 키로 명령 패널에 갈 수 없거나, Tab이 칸을 옮기지 않아도 시험이 지난다.

F7 [주요] 화면 글에 Debug 글과 영어 낱말, 그리고 그것을 굳히는 시험. `Rn/src/launch.rs:311`(`저장 실패 · {error:?}`), `:29`(`RunInputsReason::Layer(r) => format!("{r:?}")`, `쓸 수 없음(NoDutProfile)` 꼴), `:169, :211, :289, :379-392`, `Rn/src/panel.rs:110-112`, `Dg/src/drawing.rs:44`(`줄 {:?}`, LineId의 Debug), `Cm/src/rows.rs:200-201`(`필수: true/false`). 시험 `Rn/tests/run/mod.rs:236-243`이 message에 `ChangedOnDisk`가 들어 있음을 단언한다. ux 0절 L11, ux 1절 "알림의 글", ux 3절 L467.

F8 [경미] 실행 설정의 고르기와 확인을 키나 포인터로 시험하지 않는다. `Rn/src/settings.rs:460-490`(`tree_event`), `:514-536`(단추). `hbs_view_run.md`, 부록 4.9의 2.
   실패 방식: `tree_event`가 Activated를 무시하거나 확인 단추의 `on_activate`가 confirm을 부르지 않아도 지난다. 꺼진 고르기의 이유 글도 단언하지 않는다.

F9 [경미] DUT 고르기 시험이 엉뚱한 층을 본다. `App/stage3/views.rs:174-182`. 부록 4.5의 4.
   실패 방식: 원문 진단 띠가 `DUT 프로필과 벤치: 쓸 수 없음(…)`에 머물러도 모델의 Bench가 Done이고 원문 뷰의 Registry 신선도가 Current면 지난다.

F10 [경미] 다이어그램 가상화 시험이 행이 적은 입력만 쓴다. `Dg/tests/diagram/mod.rs:113, 206`. AGENTS 11절.

F11 [경미] 같은 뜻을 뷰마다 다른 낱말로: `St/src/rows.rs`(`모름(장비 동작)`, `기준 동작 시작`, `기준 대기 시작`, `기준 call 끝`, `기준 조건 성립`, `200 ms`) 대 `Dg/src/drawing.rs:9-11`, `layout.rs:107`, `timeline.rs:42-46`(`길이 모름(동작)`, `단계 시작`, `호출 끝`, `조건이 성립한 때`, `… ns`). ux 3절 L415, L462. `단계`는 단계 축 낱말과 겹친다.

F12 [경미] 명령 패널의 자리를 단언하지 않는다. `crates/hbstudio/src/assembly_register.rs:276`. ux 1절 L40.

## 계약의 문제
- C1. 결과 머리(`record.rs:218-226`)와 이력 행(`view.rs:297-304`)은 `{started_utc} UTC`를 위치 낱말 없이 보인다. 벽시계(UTC)의 이름과 위치가 3절에 없다.
- C2. `제공 안 됨`은 "팩이 적지 않은 선택 메타데이터"인데 뷰들은 기록과 계획의 빈자리(`값 제공 안 됨`, `시계 제공 안 됨`, `현재 회차: 제공 안 됨`, `원문 위치: 제공 안 됨`, `드라이버 제공 안 됨`)에도 쓰고 `presentation.rs`가 그것을 단언한다. 낱말의 범위를 정해야 한다.
- C3. 실행 상태 낱말(`시작 중`, `실행 중`, `정지 요청됨`, `끝남`, `정지 완료`, `진행 중인 실행 없음`, `세션 시작 중`)이 3절 고정 어휘에 없다.
- C4. `hbs_runs::RunEntry`의 `EntryState::Recorded`에는 complete와 exit만 있어 이력 행이 원천도 단계도 보일 수 없다.
- C5. ux 6절 L873 "행에는 반복 값과 회차(`37/1000`)"에 단계 표시가 없다(3단계는 계획만 그리므로 회차가 없다, ADR 0032 R).
- C6. "실행 중에는 고르기가 꺼진다"를 3단계 팔레트 `작업공간: DUT 프로필 고르기`에도 적용하는지.
- C7. 파생 뷰 계약은 층 셋을 DerivedState 하나로 접어서 DUT 층만 돌지 않아도 단계, 다이어그램, 명령 보기 전체에 `쓸 수 없음(DUT 프로필을 고르지 않음)`이 붙는다(카드와 폼은 동작하는데).
- C8. 명령 패널은 받지 않은 입력 칸에도 `쓸 수 없음(단위가 없는 양)`을 쓴다(가용성 낱말을 입력 거절에).
- C9. "두 번째 Stop은 정리를 건너뛰고 안전 순서로"에 단계 표시가 없다(3단계 패널은 첫 정지 뒤 단추를 끈다).
- C10. 결과의 줄 링크는 기록의 파일이 열려 있지 않으면 `찾는 중`으로 남고 시험이 그것을 단언한다.

## 확인하지 못한 것
- 시험 실행, `hbs_shell`의 3단계 시험(이름만), `hbs_station`·`hbs_runs` 모델 시험(보고서의 변이 표에 기댐), `hbs_workspace`의 GW1·GW2 시험·`hbs_view_source/tests/highlight`·`hbs_view_settings/tests/fonts` 본문, 키트 Tree가 label과 detail을 그대로 그린다는 가정, 색·글리프·배치·실제 IME·창·키.

## 소유자 확인 필요(화면 확인표 2차 후보)
0. 준비: release 빌드(`hbstudio`, `hbs_cli`(hbs.exe), `hbs_simhost`(hbs-sim.exe)), 저장소의 `packs\`를 실행 파일 옆 `packs\`로, `fixtures\s2\example`을 `target\` 아래 새 폴더로 복사, `hbstudio.exe`를 띄워 `폴더 열기`로 그 복사본을 연다. 보여야 할 것: 원문 진단 띠에 `std: 제품 자리(확인됨)`. 앱은 엔진과 제품 팩을 실행 파일 옆에서 찾는다(`hbs_workspace::app_places`). 정확한 명령은 주도 세션이 정한다.
1. 하위 보기 띠: `tests\boot.hbt`에서 `원문`, `단계`, `다이어그램`(누르기, Tab+Enter/Space, 팔레트). TOML 탭은 단추가 `원문` 하나이고 `보기: 단계`는 `쓸 수 없음(이 탭에 해당 보기가 없음)`. 스크롤 보존. (ux 10절 L1144)
2. DUT를 고르기 전: 단계·다이어그램·명령 패널 머리의 상태 라벨에 아이콘과 문구(지금은 F1). 보기 전체가 `쓸 수 없음(DUT 프로필을 고르지 않음)`인 것이 맞는지(C7). (ux 3절 L405)
3. DUT 고르기: 팔레트 `작업공간: DUT 프로필 고르기` → `ecu_a.dut.toml`. 원문 진단 띠의 `DUT 프로필과 벤치`가 수로 바뀌고 문제 패널의 그 층 줄이 `낡음`을 거쳐 현재. (UC-3.4)
4. 단계 카드: boot.hbt와 `tests\s3_cycle.hbt`. setup, teardown, 테스트와 step 카드의 차례, 창 행의 시작 표식·구간·길이 칩, `계획 · 상대 · 기준 …`, 모르는 길이는 `모름(…)`, `for each`와 `call power_cycle`은 접힌 상자. (ux 5절 L846·L852, 6절 L873, 3절 L473)
5. 카드 옮기기: `tests\move.hbt`(`test Sweep` / `  repeat 2` / `    wait 1 s` / `  # remains` / `    step Check` / `      wait 2 s` / `  wait 3 s`)에서 `step Check`를 Tab으로 `아래로 옮기기` → Enter. `소속 바뀜: 1줄`, `들여쓰기만 바뀜: 2줄`, Ctrl-Z 한 번에 원래대로. (ux 5절 L853)
6. 인자 폼: DUT ecu_a, s3_cycle.hbt 18줄 `main.set …`의 `voltage`에 `13 V`(Enter 전 `미리보기: 13 V`, 원문 그대로 → Enter 뒤 그 토큰만), `13`(칸에 남고 `단위가 없는 양`), `17 V`(써지고 한계 초과 진단). boot.hbt 10줄 `probe.load`의 안 적은 선택 인자는 `설정 안 함`. 칸의 영어 낱말(`필수: true`, F7). (ux 5절 L847~L850)
7. 한글 IME: 명령 패널 칸에서 조합 중에는 원문 그대로, 확정 뒤 Enter에서 한 번 바뀜. (ux 5절 L854)
8. 키보드만으로: 카드에서 `Ctrl+Alt+Right`로 명령 패널, Tab으로 칸, Enter, `Ctrl+Alt+Left`로 돌아와 이동 단추. (ux 5절 L854, F6)
9. 문제 패널: `Ctrl-Shift-M`, boot.hbt 끝에 `test` 한 줄 → Ctrl-Z, 행에서 Enter. 아래에 `문제` 패널, 머리 `열린 문서`, 파일 묶음과 층 줄 셋, 행의 `문제`/`경고`/`힌트`/`풀리지 않음`과 아이콘, Enter로 원문의 그 자리. (ux 2.1, 3절 L491)
10. 다이어그램: s3_cycle.hbt와 boot.hbt. 곧은 사슬, 접는 상자, 눈금·막대·`always` 띠·`never` 빗금·`for` 유지 표식(boot.hbt 25줄)·`start bus.log as trace`~`stop trace` 레인, `계획 · 상대 · …`, 캐럿 줄의 함께 강조. 단계 카드와 낱말이 다른지(F7, F11), 레인 글의 `줄 LineId(…)`. (ux 6절 L858~L875)
11. 실행 설정 화면: boot.hbt 끝에 `# bench note`를 붙여 저장하지 않고 `F4`. 모달의 `시뮬레이션 실행`, `쓸 수 없음(이 실행 화면은 시뮬레이션만 지원함)`, 고르기 줄(파일, 테스트 둘, 태그, 커서 위치의 테스트 또는 `쓸 수 없음(커서가 테스트 밖에 있음)`), 확인 단추 `저장하고 실행` → `저장 중`, `찾는 중`, `세션 시작 중`. 모달 동안 탭 키와 영역 키는 아무 일도 하지 않음. (ux 7절 L881)
12. 실행 패널과 결과: 저장 안 된 표시가 사라짐, `실행` 패널의 `시뮬레이션 실행`, DUT 경로, `실행 중`→`끝남`, 프레임 줄, 도구 막대의 `시작`·`정지`·`마지막 실행 다시`와 꺼진 단추의 `· 쓸 수 없음(이유)`. `결과` 패널의 머리 줄, 두 테스트의 `시뮬레이션 실행 · 통과`, 증거 줄, 역할별 검증 수준(`이 장비에서` 낱말이 없을 것), 채널 끝 상태(`확인됨` 등). (ux 2.1, 3절 L472~L475, UC-3.1, UC-3.6)
13. 결과에서 줄로: `Boot banner and current` 행에서 Enter → 원문, 17줄, `17 · 같음`. 맨 앞에 `# run note`를 넣고 다시 → `옮겨짐`, 18줄. 그 테스트 줄을 지움 → `사라짐` 알림만. (UC-3.6)
14. 다시 실행과 이력: `Ctrl-Shift-F5`, 이력에 두 줄. 이력 줄에 원천이나 단계 라벨이 없는 것과 시각에 `UTC`만 붙은 것(C1, C4).
15. 디스크에서 바뀐 입력: (가) 메모장으로 boot.hbt를 고쳐 저장 뒤 `F4`, `실행` → 엔진의 다이제스트 거절, 결과에 판정 없음. (나) 앱에서 고쳐 저장 안 한 상태에서 메모장으로도 바꾸고 `저장하고 실행` → 한국어 원인 글이어야 한다(지금은 `저장 실패 · ChangedOnDisk…`, F7).
16. 정지: 실행 중 `Shift-F5`나 `정지` → `정지 요청됨`을 거쳐 `정지 완료`. 가상 시간이라 누를 틈이 없으면 "확인 불가". (ux 7절 L883)
17. 키: 실제 Windows에서 `F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`, 실행이 없을 때 `F5`, `F6`, `F11`(아무 일도 하지 않음). (ux 7.1)
18. 실행 중 창 닫기: 창이 곧 닫히고 다음 시작의 이력과 결과에 그 실행이 `중단`. 잡기 어려우면 "확인 불가".
19. 상태 라벨 아이콘: `낡음`, `쓸 수 없음(…)`, `시뮬레이션 실행`, `풀리지 않음`, `결과 불명`, `기록 미완`마다 아이콘과 문구. (ux 3절 L405)
20. 2단계에서 바뀐 것: 탐색에 포커스를 두고 팔레트 `편집기: 완성 보이기` → 원문 편집기로 포커스와 완성 메뉴. 카드를 고르면 원문 뷰가 그 줄로 가지만 포커스는 가져가지 않음. (ux 12절 L1252)
21. 글꼴: `Ctrl+,`, UI 글꼴 크기 21 → 주 창과 설정 창이 함께.
22. 응답성: 실행하는 동안 편집과 패널 바꾸기에 끊김이 없음.
23. 계획의 건너뜀: `duts ecu_b`만 적은 테스트 파일을 DUT ecu_a로 단계·다이어그램에서 보면 기록의 판정과 구별되는 표시(지금은 `건너뜀(not_applicable)`, F2).

REVIEW S3-X-D2 049ca48 verdict=수정 필요
