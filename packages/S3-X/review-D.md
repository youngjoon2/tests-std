# S3-X-D 검토 (렌즈 D: G 차선, 앱의 모델·뷰·조립의 정직성과 Zed식 구조)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

## 수행한 검증
- worktree의 `AGENTS.md`, G 계획 G-17~G-27, 부록 0.3절과 4.2~4.11절, 판정 51~62절, `ux.md` 3절과 그 diff. 보고의 S3-CGa1, G1, CGb, G2, GW1, G5a, CGc, G3, CGd, GW2, G4, G5b 소절.
- 직접 읽은 diff: `hbs_view_run`(lib, launch, panel, settings), `hbs_view_results`(lib, words, record, view), `hbs_runs`(lib, control, load, result), `hbs_station`(lib, session), `hbs_workspace`(analysis의 run_inputs·form·document_event, run_inputs, registry의 apply_trust, folders, form, navigator, settings, ui_state), `hbstudio`(assembly, assembly_run, assembly_nav_line, assembly_register, assembly_tabs, assembly_finder, assembly_commands, assembly_window, assembly_quit, main, inputs, commands_part3·4), 시험 `hbstudio/tests/run/{real,close}.rs`, `support/engine.rs`, 계약 `hbs_view_run.md`, `hbs_view_results.md`, `hbs_runs.md`, `hbs_station.md`, `hbstudio.md`의 diff.
- 읽기 전용 보조 둘이 나머지를 줄 단위로 읽었다(`hbs_view_steps`, `hbs_view_command`, `hbs_workspace/src/form.rs` / `hbs_view_diagram`, `hbs_view_problems`, `hbs_view_source`·`hbs_view_settings`의 diff, `hbs_plan`의 투영·폼·설정 검사). 넣은 지적은 핵심 줄을 다시 열어 확인했다. 확인하지 못한 하나(PlaceNotRead)는 뺐다.
- 기계 확인: G 크레이트 열둘에 `NotInThisStage` 없음. G src에 `Command::new`, 스레드, sleep, `Instant::now` 없음(팔레트 `Command::new` 하나뿐). `hbs_machine_store` 사용은 `read::{product_root, TrustReader, pack_states, StoreRoot, StoreError}`뿐(판정 56). 시험의 신뢰 뿌리는 모두 스크래치 `StoreRoot::new(...)`. 엔진 요청의 대상은 `Target::Simulated` 고정이고 `RunRequest`에 대상 필드가 없다(G-22).
- cargo, gate, GUI, 화면 읽기 도구는 쓰지 않았다.

## 수용 기준 대조
- S3-G1: 1~3, 6, 8~10 충족(한 패치, 한 번 되돌리기, IME 조합 중 쓰기 없음, 깎지 않음). 4·5는 값으로는 있으나 그린 글을 보는 시험이 없고(F15) `제공 안 됨`의 뜻이 어긋난다(F21). 7은 첫 분석 전 상태만 시험하고 낡은 텍스트 사례는 없다(F17).
- S3-GW1: 1~4 충족. 판정 52의 세 갈래는 `Analysis::form`(analysis.rs 919~)에 있다.
- S3-G2: 1 부분 충족(F11, F15). 4는 시험이 상수를 본다(F12), 레인은 F14. 2, 3, 5, 6 충족.
- S3-G5a: 조립 시험(`tests/stage3/views.rs`, `edits.rs`)으로 1~10. 결함 없음.
- S3-GW2: 1~7 충족. 신뢰는 `read`로만, 실패하면 `Enabled`를 짐작하지 않는다(registry.rs 728~).
- S3-G3: 1~10 충족. `Exited`는 OS 종료 관찰에서만(판정 53.1). 심장박동은 `Ready` 세대의 타이머에만.
- S3-G4: 1·2·3·5·7 충족. 4는 F1, 6은 F3.
- S3-G5b: 1~4, 6~8 충족. 5는 모델에서만 확인하고 결과 패널은 앞 실행의 판정을 보인다(F19).

## 결함
F1 [주요] `crates/hbs_view_results/src/record.rs:468-473`, `view.rs:435-438`. 계약 58("찾는 도중의 결과와 한도 초과, 닫힌 문서, 바뀐 판을 구별한다"), `ux.md` 3의 `찾는 중`.
   실패 방식: 기록의 입력 파일이 열려 있지 않거나 닫히면 모든 행의 줄 링크가 `LinkState::Searching`("찾는 중")으로 남는다(묻는 것이 없는데). 열린 별칭 경로도 Enter 전에는 같다. 시험 `tests/results/mod.rs:162`, `:431`이 이 값을 굳힌다. 기대: 닫힌 문서와 열지 않은 문서가 비교 중과 다른 상태로 보인다.

F2 [주요] `crates/hbs_view_results/src/view.rs:279-305`, `crates/hbs_runs/src/lib.rs:75-84`, `load.rs:176-187`. G-18(실행, 결과, 이력의 모든 값이 대상과 원천을 지닌다).
   실패 방식: 이력 행은 `<UTC> UTC · <폴더> · 종료 코드 N`이고 단계 라벨과 원천이 없다. `RunEntry`·`EntryState`에 대상이 없어 `hbs run --out <프로젝트>\.hbstudio\runs`로 남긴 벤치 기록과 시뮬레이션 기록이 같은 꼴로 보인다. `load.rs`가 이미 `fold_run`으로 머리를 읽는다.

F3 [주요] `crates/hbs_view_run/src/panel.rs:72,164,283`, `settings.rs:300-301,542-543`, 시험 `tests/surface/mod.rs:17,27-31`, `tests/run/mod.rs:56,180-185`. G-18("라벨을 그리는 자리마다 그것을 보는 시험"), G4 수용 6, G-22.
   실패 방식: 시험은 생성자가 상수 `STAGE`, `BENCH_UNAVAILABLE`로 채우는 `frame().stage`, `.target`, `.bench`를 단언한다. `render`의 `.child(STAGE)`나 `.child(BENCH_UNAVAILABLE)`를 지워도 모든 시험이 지난다.

F4 [주요] 상태 라벨에 아이콘이 없거나 하나뿐. `ux.md` 3 [요구] "모든 상태 라벨은 아이콘 + 문구"(키트에 `StatusLabel`이 있다).
   - 아이콘 없음: `hbs_view_steps/src/view.rs:741-746`(머리), `:770-773`(`소속 바뀜`, `들여쓰기만 바뀜`), `hbs_view_command/src/view.rs:576-582`, `hbs_view_diagram/src/view.rs:555`, `hbs_view_problems/src/view.rs:367`.
   - 모두 `Info` 하나: `hbs_view_problems/src/rows.rs:176`(층 행의 `쓸 수 없음`, `낡음`, `찾는 중`). `결과 불명` 밖은 `Info`: `hbs_view_run/src/panel.rs:273-277`(거부, 엔진 종료, 제어 오류).
   실패 방식: `낡음`, `쓸 수 없음(…)`, `소속 바뀜`이 글만으로 그려지고 색이나 아이콘으로는 실행 중과 거부를 가를 수 없다. 새 낱말의 아이콘이 `ux.md` "라벨의 아이콘" 표에 없다.

F5 [주요] `crates/hbs_view_command/src/view.rs:210-235`(`expect_form`, `Updated` → `request_current`). 판정 52.1(앞의 폼으로 채우지 않는다).
   실패 방식: `voltage=12V`를 `13 V`로 적용하면 새 요청이 받아들여져 `frame.state=Searching`, 머리 `찾는 중`, 새 `frame.key`인데 `fields`, `rows`, `help`, `answer`는 옛 답(`12V`, 옛 범위)으로 남아 그려진다. 기대: 옛 칸을 걷거나 `낡음`으로 보인다.

F6 [주요] `crates/hbs_view_diagram/src/view.rs:230-233`, `251-291`, `crates/hbs_view_problems/src/view.rs:219-257,294-301`. G-20, 낡은 내용을 현재로 보인다.
   실패 방식: `wait 1 s`를 `wait 5 s`로 고친 분석이 오면 곧바로 `state=Current`, 새 키, 머리 `현재`인데 사슬과 타임라인은 배경 `Layout::build`가 끝날 때까지 `1000000000 ns`의 옛 행이다(frame도 키 B에 사슬 A). 문제 패널도 준비가 끝날 때까지 옛 행이 옛 신선도(`현재`)를 지닌다.

F7 [주요] `crates/hbs_view_command/src/view.rs:149`, `crates/hbs_view_steps/src/view.rs:150`. `ux.md` 3(같은 뜻에 다른 낱말, `찾는 중`은 "없음"으로 보이지 않는다).
   실패 방식: 명령 패널은 줄을 고른 상태에서 `AnalysisPending`, 폼 오류, 층 `쓸 수 없음`이면 행 수 0이 되어 `선택 없음`이 보인다(선택이 있는데). 단계 보기는 첫 분석 전 머리가 `찾는 중`인데 몸통은 `표시할 단계 없음`이다.

F8 [주요] `crates/hbs_view_command/src/state.rs:34-52`. 계약 `hbs_view_command.md` 5("이유 글은 `hbs_view_source.md` 9.9절과 같다").
   실패 방식: 절차 파일을 읽지 못하면(`DutProfileNotLoaded(Procedures(_))`) 명령 패널은 `쓸 수 없음(DUT 프로필을 읽지 못함 · …)`인데 9.9와 단계 보기(`hbs_view_steps/src/state.rs:40-59`)는 `DUT 절차 파일을 읽지 못함`이다. `ProfileNotLoaded`도 `프로필을 읽지 못함 · {name} · …`로 9.9와 다르다. 같은 분석에서 두 패널이 다른 원인을 댄다.

F9 [주요] `crates/hbs_view_diagram/src/layout.rs:94-183`. AGENTS 2절 2·6.
   실패 방식: 사슬은 투영 노드만 도는데 `hbs_plan/src/action.rs:133-135`는 풀리지 않은 동작에 노드를 만들지 않고, DUT 없이 묶은 계획의 `$dut.*` 값 줄도 노드가 없다. 그래서 `main.boost voltage=12V`(동사 없음)나 DUT를 고르지 않은 `main.set voltage=$dut.rail.vbat.nominal …` 줄이 행도 `풀리지 않음`도 없이 다이어그램에서 사라진다(단계 보기 `rows.rs:172`는 원문으로 보인다).

F10 [주요] `crates/hbs_view_diagram/src/layout.rs:38`, `crates/hbs_view_steps/src/rows.rs:157`. `ux.md` 3(판정 낱말은 기록의 판정에만 단계 라벨과 함께, 예외는 `hbs check` 하나).
   실패 방식: 계획에서 건너뛴 테스트의 상자와 카드가 `<제목> · 건너뜀(not_applicable)`이다. 단계 라벨이 없고 이유는 기계 철자다.

F11 [주요] `crates/hbs_view_problems/src/rows.rs:75`. S3-G2 수용 1("DUT 프로필과 벤치 층의 행과 수가 `낡음`이 되고").
   실패 방식: `LayerRecord::Unavailable`에는 신선도가 없다. 예제를 DUT 없이 열면 `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)`이고, `ecu_a`를 고르면 새 분석이 올 때까지 그 행이 `낡음` 없이 "고르지 않음"을 말한다. 머리의 `낡음`은 첫 준비 뒤 지워진다(`view.rs:242`). 시험 `tests/problems/mod.rs:162-190`은 층을 `Done`으로 바꾼 손 분석을 넣어 이 상태를 보지 않는다.

F12 [주요] `crates/hbs_view_diagram/src/timeline.rs:59-64`, 시험 `tests/diagram/mod.rs:107-112`, `tests/surface/tables.rs:117-146`. 판정 51.4.
   실패 방식: `PlanInterval::position()`과 `clock()`은 상수 `const fn`이라 `("계획","상대")` 단언은 실패할 수 없다. 실제로 그리는 `drawing::interval_text`(`drawing.rs:6-19`)를 보는 시험이 없어 `상대`를 `가상`으로 바꾸거나 기준점을 빼도 지난다.

F13 [주요] `crates/hbs_view_diagram/tests/diagram/`, `tests/surface/`. G-20과 계약 57 1절.
   실패 방식: `frame.state`나 `message`를 단언하는 시험이 없어 `state.rs`가 늘 `Current`를 내도 지난다(F6이 잡히지 않은 까닭).

F14 [주요] `crates/hbs_view_diagram/tests/diagram/mod.rs:183-193`. AGENTS 12, 계약 57 3절("두 stop 위치를 확인한다").
   실패 방식: 겹치는 레인 시험은 손 투영에 넣은 `Lane::Stopped(source)`를 다시 읽을 뿐이다. 뷰가 계산하는 레인과 사슬 위치의 대응(`layout.rs:266-302`의 `ends`, `partition_point`, `lane_span`)은 frame에 없고 시험되지 않는다.

F15 [주요] 그린 행 글을 보는 시험이 없다(S3-G1 수용 4·5·7, S3-G2 수용 1, AGENTS 12).
   - 단계: `StepsFrame`은 행 글을 내지 않는다. `rows.rs:441-503`의 `계획 · 상대 · 기준 …`, `모름(…)`, `풀리지 않음`, `반복 값 …`을 통합 시험이 보지 않는다. `rows.rs:221/284/292`의 `풀리지 않음`을 빼거나 `rows.rs:443`에 `Known(Nanos(0))`를 넣어도 지난다.
   - 명령: `rows.rs`(`설정 안 함`, `제공 안 됨`, `벤더 고유`, `풀리지 않음`, `미리보기:`)에 시험이 없다. `rows.rs:137-139`의 `벤더 고유`를 빼거나 `:239`를 빈 글로 바꿔도 지난다.
   - 문제 패널: `TreeFrame.rows`를 읽는 시험이 없다. `쓸 수 없음` 층을 `문제 0`으로 그리거나 `낡음`을 `현재`로 바꿔도 지난다.

F16 [주요] `crates/hbs_view_command/tests/form/state.rs:8-54`. AGENTS 12(주석은 "request alone"을 잡는다고 말한다).
   실패 방식: latest(요청 2) 뒤에 first(요청 1)를 넣고 `expected`를 그 frame으로 잡는데 latest의 내용인지 단언하지 않는다. 요청 번호를 무시하는 뷰에서는 first가 이기고 그것이 `expected`가 되어 지난다. 판(revision) 차원은 바꿔 보지 않는다.

F17 [주요] `crates/hbs_view_steps/tests/steps/selection.rs:8-85`. 계약 56 C8(낡은 텍스트 사례), S3-G1 수용 7.
   실패 방식: 이동 거절은 분석이 없을 때만 시험한다. `view.rs:714-715`(`Changed`에서 `Stale`로)를 지워도 지난다. 주석은 "four stale key dimensions"인데 `0..3`, 셋만 돈다.

F18 [주요] `crates/hbs_view_command/tests/form/editing.rs:140-149`(검사는 `src/editing.rs:95-102`). AGENTS 12.
   실패 방식: `"1 other=2"`와 `"1 # comment"`를 `Int` 칸에만 넣어 타입 읽기가 같은 이유로 거절하므로, 한 토큰 검사(`args.len()==1`, 범위)를 지워도 지난다. 그 검사만이 주입을 막는 참조나 Raw 칸(`$dut.x other=2`)의 사례가 없다.

F19 [경미] `crates/hbstudio/src/assembly_run.rs:125-139`. S3-G5b 수용 5.
   실패 방식: 기록 없이 끝난 실행(`Refused`, `OutcomeUnknown`, `ClientError`)에서 결과 뷰가 갱신되지 않아 앞 실행의 `시뮬레이션 실행 · 통과` 행이 그대로 보인다(머리의 옛 폴더와 시각으로 구분은 된다). 시험은 `outcome.results.is_err()`와 패널 상태만 본다.

F20 [경미] `ux.md` 3 고정 어휘: `record.rs:339`(`파일 정리 실패`, 어휘는 `정리 실패`), `words.rs:128`(증거 하한을 모르면 `모름`, 여기는 `알 수 없음`), `words.rs:11`(모르는 `RefusalStage`를 `이 버전이 모르는 값` 없이 원래 철자로), `record.rs:285`(`무장 거부 · {arm:?}` Debug 글).

F21 [경미] `제공 안 됨`을 "팩이 적지 않은 선택 메타데이터"가 아닌 뜻으로 쓴다: `hbs_view_command/src/rows.rs:121-122`(스트림 효과), `133-135`(명령 줄 아님이나 풀리지 않음의 도움말), `155`(이름 없는 인자), `166-167`(양이 아닌 타입의 단위), `display.rs:82`(묶음 없는 한계), `hbs_view_steps/src/rows.rs:389-393,509-517`, `hbs_view_diagram/src/layout.rs:92`(`원문 위치: 제공 안 됨 · 파일 1`, 위치는 계획이 주었으니 사실도 아니다), `hbs_workspace/src/form.rs:203-258`(그룹 정의 해석 실패를 `help: None`으로 삼켜 `제공 안 됨`과 똑같이 보인다).

F22 [경미] `crates/hbs_view_run/src/settings.rs:110-123`, `:384-385`. `찾는 중`의 뜻.
   실패 방식: 활성 탭이 TOML이거나 문서가 없으면 `테스트: 쓸 수 없음(찾는 중)`, `태그: 쓸 수 없음(찾는 중)`이 영영 남는다. `파일`의 이유는 현재 분석이 있는 TOML에도 `열린 테스트 문서의 현재 분석이 없음`이다. 문서 사건마다 확인 단추가 `쓸 수 없음(찾는 중)`으로 바뀐다.

F23 [경미] 알려진 값의 Rust Debug 글을 사용자 글로 쓴다: `hbs_view_run/src/launch.rs:29,169,211,289,311,379,381,390`, `panel.rs:110-112`(시험 `tests/run/mod.rs:241-243`이 `ChangedOnDisk`를 굳힘), `hbs_view_command/src/view.rs:264`, `interaction.rs:47,196,254`, `editing.rs:78,88`, `hbs_view_steps/src/state.rs:24`, `view.rs:549`, `move_card.rs:18,65`, `hbs_view_diagram/src/state.rs:24`, `drawing.rs:44`(`줄 LineId(12)`). `hbs_view_command/src/view.rs:475-477`은 알려진 `UnknownDocument`와 `StaleBase`를 `이 버전이 모르는 값 …`으로 보인다.

F24 [경미] `crates/hbs_station/src/session.rs:58`, `crates/hbs_view_run/src/panel.rs:121-122`, `crates/hbstudio/src/assembly_register.rs:419`.
   실패 방식: 한 번 띄우기에 실패하면 `snapshot.engine`이 `Err`로 남아 시작, 다시 실행, 명령이 앱 세션 끝까지 그 옛 이유로 꺼진다. 첫 `F4` 때 엔진이 없다가 나중에 생겨도 `쓸 수 없음(엔진 파일이 없음: …)`이 계속 보인다.

F25 [경미] `crates/hbs_view_command/src/editing.rs:19-23`. 계약 4.2(쓰이지 않았으면 `설정 안 함`).
   실패 방식: 안 적은 선택 인자에 초안을 넣고 적용하기 전이면 `written == None`인데 `state == Set`이 되어 `설정 안 함`이 사라진다. 초안을 어떻게 볼지는 주도 세션이 판정한다.

F26 [경미] `hbs_view_steps/src/view.rs:561-566,741-746`, `hbs_view_command/src/view.rs:411-416,576-582`. `ux.md` 3 [출발점] "그 밖의 라벨은 항상 표시한다".
   실패 방식: `낡음` 상태에서 이동이나 적용이 거절되면 머리 칸 하나가 알림으로 바뀌어 다음 상태 사건까지 `낡음`이 보이지 않는다.

F27 [경미] `crates/hbs_view_steps/src/view.rs:542-543`(`clear` `:422-438`, `finish` `:311-338`, `Closed` `:718-726`은 지우지 않음).
   실패 방식: 이동한 뒤 되돌리거나, 새 분석이 오거나, 문서를 닫아도 `소속 바뀜: N줄`, `들여쓰기만 바뀜: N줄`이 남는다.

F28 [경미] `crates/hbs_view_diagram/src/view.rs:326-345`, 시험 `tests/diagram/mod.rs:250-257`.
   실패 방식: 남의 선택이 상자 없는 줄에 오면 `frame.highlighted=None`인데 Tree 선택이 남아 앞 상자가 강조된 채 그려진다. 시험은 모델 값만 본다.

F29 [경미] `crates/hbs_view_problems/src/rows.rs:199`, `view.rs:131-143`.
   실패 방식: 행 id에 준비 세대가 들어 있어 키를 칠 때마다 Tree 선택이 사건 없이 풀린다. 생성자는 문서 스냅샷과 발행된 분석을 판 대조 없이 짝지어, 분석이 편집보다 늦으면 줄과 칸을 새 글로 세고, 오프셋이 끝을 넘으면 패널 전체가 `쓸 수 없음(분석 위치를 읽지 못함)`이 된다.

F30 [경미] `crates/hbstudio/src/assembly_finder.rs:320`.
   실패 방식: DUT 찾기를 연 뒤 프로젝트 스캔 세대가 바뀌면 확정이 알림 없이 버려진다.

F31 [경미] 기타: `hbs_view_command/src/editing.rs:105`(선언 타입이 없는 Raw 칸을 `선언된 타입의 값이 아님`으로 거절), `view.rs:432-438`(답이 오기 전부터 `target`이 `Command{resolved:false}`라 대기와 `풀리지 않음`을 가를 수 없음), `hbs_view_steps/src/view.rs:200-209`(`visible`이 마지막 paint의 인덱스를 지금 source로 바꿈), `hbs_view_diagram/src/drawing.rs:95-103`(레인 막대 글에 `계획`도 기준점도 없음), `hbs_view_source/tests/highlight/mod.rs:6-24`(Navigator 사건만 보고 뷰를 보지 않으며 계약 12절의 사례가 없음), 판정 52의 뷰 동작을 직접 보는 시험 없음(코드 경로 `view.rs:466-480,506-512`는 맞고 폴링 없음).

## 계약의 문제
- 시각의 시계 이름: `ux.md` 3은 모든 시각에 위치 낱말과 시계 이름을 요구하는데, 계약 58은 기록 머리와 이력에 `UTC 시작 시각`을 싣고 구현도 `<시각> UTC`다. 벽시계·UTC의 시계 이름이 고정 어휘에 없다.
- 이력의 대상: 계약 36의 `RunEntry`, `EntryState`에 대상과 원천이 없어 G-18을 지킬 수 없다(F2).
- 행 글이 계약 표면에 없다: `StepsFrame`, `CommandFrame`, 다이어그램 frame이 그린 행 글을 싣지 않아 수용 4·5와 판정 51.4의 낱말을 시험할 길이 없다(F12, F15의 뿌리).
- DUT를 고르지 않은 흔한 경우: 계약 56과 57은 투영을 그리면서 머리에 `쓸 수 없음(DUT 프로필을 고르지 않음)`을 보이는 조합과, 묶지 않은 계획에서 빠지는 `$dut` 줄의 표시를 정하지 않는다(F9).
- 노드 없는 줄: 계약 57은 투영에 노드가 없는 줄을 다이어그램에 어떻게 보이는지 정하지 않는다(F9).
- 기준점 낱말: 계약 57 2절 "대기의 기준은 그 단계 시작"과 구현의 `단계 시작`. UI의 `단계`는 step 블록이라, `step First / wait 1 s / wait 2 s`의 둘째 대기가 "단계 시작부터 2 s"로 읽히지만 실제로는 앞 대기가 끝난 뒤부터 2 s다. 판정 51.3을 지키려면 낱말을 정해야 한다.
- 견줄 수 없는 값: `hbs_plan` 18.6의 5는 견줄 수 없는 값(`280 K`와 `0 degC..30 degC`)을 `OutOfRange`("범위 밖")로 내보낸다(`settings.rs:254-263`). 거부는 안전 쪽이지만 이유가 사실이 아니다.

## 확인하지 못한 것
- 시험과 gate의 실제 통과(cargo 안 돌림).
- 사건 차례에 기댄 동작: `Launch`는 문서의 `Saved` 처리를 `Project`·`Analysis`가 먼저 구독했다는 차례에 기댄다(`hbs_view_run/src/launch.rs:291-301`). 반대 차례면 `run_inputs`가 `Unsaved`를 돌려 `쓸 수 없음(저장 안 됨 · …)`으로 실패한다. 지금 생성 차례로는 문제가 없다고 읽었지만 시험으로 고정되어 있지 않다.
- 레지스트리 문제 글(`팩 자리 user: 쓸 수 없음(읽지 않음)`)을 내보내는 길을 찾지 못했다(GW2 뒤 사용자 자리가 늘 주어지면 생기지 않을 수 있어 결함으로 올리지 않음).
- `hbs_workspace/src/form.rs`의 그룹 역할 찾기가 `CommandOrigin::ProjectFile` 고정. 팩 그룹 파일의 줄에서 어떻게 되는지.
- 다이어그램의 접힌 집합 `Arc::make_mut` 복제(최대 65,536)가 전경에서 1 ms를 넘는지.
- 키트 `TextInput`이 조합 중 Enter로 `Confirmed`를 내는지.
- 다른 G 시험(`hbstudio/tests/stage3`, `hbs_workspace/tests/*`)의 단언은 표본만.

## 소유자 확인 필요(화면)
- 실행 설정 화면: `시뮬레이션 실행` 아래 `쓸 수 없음(이 실행 화면은 시뮬레이션만 지원함)`이 "벤치" 낱말 없이 맨 글로만 보인다(꺼진 컨트롤인지, 무엇이 꺼졌는지 읽히는지). 확인 단추가 문서 사건마다 `쓸 수 없음(찾는 중)`으로 깜박이는지.
- 실행 패널: 상태 줄 아이콘이 `결과 불명` 밖에는 모두 `Info`. 거부와 엔진 종료가 실행 중과 구별되는지. 도구 막대의 `· 쓸 수 없음(…)` 글의 길이.
- 결과와 이력: 증거 행의 `기록 · 창 0..50000000 ns · 가상` 같은 ns 맨 수의 읽기 쉬움. 파일 단위 실패 행이 경로 대신 `sha256:…`를 앞에 단다(`record.rs:344`). 이력 `종료 코드 N`의 숫자만 있는 꼴. 테스트 아래 범위 행과 검사 행의 차례.
- 단계 카드와 명령 패널: 아이콘 없는 머리(F4). `찾는 중` 머리 아래 `선택 없음`과 `표시할 단계 없음`(F7). 폼 행의 영어 낱말(`필수: true/false`, `int`, `bool`, `text`). `D ━ T` 레인과 칩의 모양. 분석이 바뀔 때 트리 source를 갈아 끼우며(`view.rs:333-335,634-637`) 스크롤이 보존되는지.
- 다이어그램: 사슬 Tree와 타임라인 VirtualList가 행 수가 다른 두 목록으로 나란히 그려질 때 상자와 표지가 같은 줄에 맞는지. 표지 모양, 레인 막대 자리.
- 문제 패널: 층 행이 모두 `Info` 아이콘. 키 입력마다 선택이 풀리는지(F29).
- 실제 Windows의 `F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`과 한글 IME. 실행 중 창 닫기의 응답성.

REVIEW S3-X-D 049ca48 verdict=수정 필요
