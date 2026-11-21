# S2-R 2단계 단계 전체 검토
- reviewed_commit: 1b1b651476855814a31bc20d4e252f6344329e30 | base: f75f32895bbd151d5b90317dafc528022efb9a60(1단계 끝) | 방식: 렌즈 일곱(정직성, 장비 안전, 구조, 시험의 질, 끝에서 끝, 사적 값과 라이선스, UI), 차단·주요 지적마다 반박 검증 둘 | ADR 0026
- 남은 결함: 차단 0, 주요 10, 경미 16. 렌즈가 낸 원래 등급으로 셌다. 합친 것은 높은 쪽 등급으로 셌다.
  - 검증이 낮춘 쪽으로 세면 주요 5, 경미 21이다.
  - 검증이 모두 주요인 것 다섯: honesty-2, safety-1, tests-1, e2e-1, ui-4.
  - 검증 하나 이상이 경미나 아님으로 낮춘 것 넷: honesty-1, honesty-3, ui-2, ui-3.
  - 검증 둘이 모두 주요 아래로 본 것 하나: arch-1(아님, 경미).
- 표기: `[원래 등급 | 검증 첫째·둘째]`. 합친 지적은 지적마다 적었다. 경미는 검증 없이 렌즈의 글 그대로다.
- 합친 것(같은 결함을 다른 렌즈가 올림):
  - honesty-1 ← e2e-2
  - honesty-2 ← e2e-3
  - honesty-3 ← arch-2, ui-1
  - safety-3 ← tests-3, e2e-7
  - arch-4 ← e2e-6, ui-6
  - tests-1 ← ui-7
  - ui-3 ← arch-3
- 이 문서가 다루지 않는 것: 결정 기록(S2-C 1~52절, S2-CG 1~32절)이 이미 정했거나 넘긴 것(3단계, 단계 끝 손질), S2-END inventory 1절과 5절에 있는 것.

## 묶은 쪽이 따로 확인한 것 (읽기만)
- `fixtures/s2/example/tests/s1_boot.hbt`(22행)와 설계 14장의 `boot.hbt`(31행)는 다른 파일이다. 프로세스 시험 `tests/streams/mod.rs`:104가 돌리는 것은 `s1_boot.hbt`다. e2e-8을 받친다.
- `S2-C/part-proto.md`:466("stdout gains nothing from this part …")은 3.6절(단위 29f, `hbs_cli`의 엔진 호스트) 안에 있다. 파일 setup 실패 S3(149행), 범위 끝 해제 H2(157행), `never` E7(111행)은 다른 단위의 글이다. S3는 "the fold gives each 오류 ("파일 준비 실패", D6.7)"이라고 적는다. honesty-1의 첫째 검증이 이 줄을 근거로 들었으므로 적어 둔다.
- 1b1b651 뒤 main에 S2-T와 S2-GD가 병합되었다(16파일). 아래 결함 자리의 코드 파일과 겹치는 것은 없다. `docs/interfaces/hbs_workspace.md`의 변경은 S2-GD의 낡은 글 손질이다. S2-D3는 병합되지 않았다.
- cargo, gate, 프로그램은 돌리지 않았다.

## 렌즈: honesty

### 주요

honesty-1 (+e2e-2) [주요 | honesty-1 검증 아님·주요, e2e-2 검증 주요·경미 | 검증이 낮춘 쪽: 경미]
- 위치:
  - `crates/hbs_cli/src/output.rs`:78-113(`test_line`, `lines`)
  - 접는 쪽 `crates/hbs_record/src/fold.rs`:81-91(`FileResult`), 471(`file_setup_failed`), 517·525-526·875-881(파일 범위의 `cleanup_failed`), 942-965(`exit_code`)
  - 계약 `docs/interfaces/hbs_cli.md`:239(6.2절), 310-330(7.1절, 2단계에 넓히지 않음)
- 어긴 것:
  - `hbs_cli.md` 6.2절 "정리 실패는 판정도 종료 코드도 바꾸지 않는다(OD-14). 결과 줄에 보인다(7.1절)".
  - quality-rules ER-3: 준비 실패, 실패, 정리 실패, 중단은 다르게 보인다.
  - 설계 `06-script-format.md` 182-183행: 파일 setup이 실패하면 그 파일의 테스트는 "파일 준비 실패"다.
  - `ux.md` 3절의 고정 문구 `파일 준비 실패`, `정리 실패`. AGENTS 2절 6.
- 실패 방식:
  - 결과 줄은 테스트마다 `setup_failed`와 `cleanup_failed`만 본다. fold가 내는 `RunResult::files`(FileResult의 `setup_failed`, `cleanup_failed`, `engine_released`)와 `TestResult::file_setup_failed`는 읽지 않는다. `hbs_cli/src` 전체에 그것을 읽는 곳이 없다.
  - (b) 파일 `teardown`의 줄(예: `main.off`)이 `done`이 아니게 끝나거나 그 안의 `expect`가 거짓인 시뮬레이션 실행이 있다고 하자.
    - fold는 `files[..].cleanup_failed`만 세우고, `exit_code`는 그 깃발을 보지 않는다.
    - stdout은 `[시뮬레이션 실행] 통과: <제목>` 줄들과 `기록:` 줄뿐이고 종료 코드는 0이다. 그래서 깨끗한 실행과 구별되지 않는다.
    - 테스트 범위의 정리 실패는 `, 정리 실패`로 보이지만 파일 범위의 것은 어디에도 없다.
  - (a) 파일 `setup`의 동작이 `done`이 아니게 끝난 실행: 그 파일의 테스트는 `오류: <제목>`(종료 2)으로 나온다. `파일 준비 실패`가 없어 본문 오류와 같은 줄이다.
  - 시험은 기대 stdout을 같은 투영(`tests/scenarios/mod.rs`:243-281 `lines_of`)으로 짓는다. 그래서 이 누락을 잡지 못한다.
  - 기대: 2단계에서 결과를 보이는 표면은 결과 줄 하나뿐이다. 거기에 파일 범위의 정리 실패와 파일 준비 실패가 고정 낱말로 보인다.
- 검증:
  - honesty-1 검증 1 (real=false, 아님):
    - 코드 길은 적힌 대로다. 그러나 `output.rs`는 7.1절을 그대로 따르고, 7.1절은 2단계에 일부러 바꾸지 않았다.
    - 계획 부록 C(`part-proto.md`:466)가 stdout에 더하는 것을 막았고, decisions.md가 다르게 정하지 않은 곳에서는 계획이 선다.
    - `hbs_cli.md`:546은 다시 낸 기준의 stdout을 "위 표 그대로"로 둔다.
    - 결정 41절의 2는 FileResult를 말한다. 결과를 어떻게 보일지는 3단계 결과 계약(inventory 5절)의 일이다.
    - (b)는 정직성 틈으로 남지만, 정한 범위에서 나온 결과다. 3단계 결과 계약의 물음이다.
    - 지적의 (c)는 틀렸다. fold의 `LineResult`(fold.rs:28-32)에는 `notes`가 없다.
    - 묶은 쪽의 덧붙임: 466행은 단위 29f의 글이다(위 "묶은 쪽이 따로 확인한 것").
  - honesty-1 검증 2 (real=true, 주요): 주요는 (b) 하나로 선다.
    - (c)는 사실과 다르다. notes는 기록의 판정 줄에 있고, `stimulus-unconfirmed` 경고는 결정 39절의 3이 정한 진단으로 stderr 7.3절 줄에 나온다.
    - (d)는 리드가 정했다. 10절 표가 `a_peer_faults`의 줄을 고정하고, 그 보유는 stderr의 `left-held` 경고로 보인다.
    - (a)만이면 경미다. 판정이 오류이고 종료 코드가 2이기 때문이다.
    - (b)는 6.2절 239행과 ER-3을 어긴다. 자리는 2단계에 넓히지 않은 7.1절이다.
  - e2e-2 검증 1 (real=true, 주요):
    - 코드 길이 적힌 대로이고, 결정과 inventory에 없다.
    - `part-proto.md`:466은 프로토콜 부분(step, 반복)의 stdout을 말한다.
    - 결정 41절의 2와 inventory 5절은 FileResult가 판정 줄과 호출을 실을지만 3단계로 옮겼다. stdout에 깃발을 보일지는 정하지 않았다.
    - 계약이 6.2절, 설계 6.7절, ER-3과 스스로 어긋난다. 그래서 주요다.
  - e2e-2 검증 2 (real=true, 경미):
    - 구현은 7.1절을 정확히 따른다. 계약의 빈칸이다.
    - 파일 setup 실패는 오류와 종료 2로 보이므로 숨지 않는다.
    - done으로 끝난 엔진의 해제는 실패가 아니다.
    - 정말 안 보이는 것은 파일 범위의 정리 실패 하나다. 그것도 run.jsonl에 남고, 기준 시나리오는 그 길에 닿지 않는다.
    - 남는 것은 6.2절 239행의 1단계 문장이 2단계에 거짓이 된 것이다.
- 갈린 것:
  - 검증 넷 가운데 셋이 (b)를 결함으로 본다(주요 둘, 경미 하나). 하나는 계획이 정한 범위로 본다.
  - (a)는 경미로만 받쳐진다. (c)와 (d)는 뺐다("뺀 것").

honesty-2 (+e2e-3) [주요 | honesty-2 검증 주요·주요, e2e-3 검증 주요·주요]
- 위치:
  - `crates/hbs_workspace/src/derived.rs`:49-57(`closure`: `path.to_str()?`), 71-80(`files_of`가 문서 하나만), 350-388(레지스트리 층이 그래도 `LayerState::Done`)
  - `crates/hbs_workspace/src/completion.rs`:126-127
  - 진단을 내는 곳 `crates/hbs_plan/src/expand.rs`:179-188(대상 `None` → `ImportMissing`), `crates/hbs_plan/src/kind.rs`:372
  - 계약 `docs/interfaces/hbs_workspace.md`:1588, 1597
- 어긴 것:
  - AGENTS 2절 1(지어내지 않는다), 2(모르는 것은 원문이나 이유와 함께), 7(경로가 죽으면 "쓸 수 없음(이유)").
  - `ux.md` 4.8절의 진단 띠: 돈 층의 발견은 사실로 보인다.
  - S2-CG 결정 32절의 4가 이 검토로 넘긴 항목이다("now a false `import-missing`").
- 실패 방식:
  - 입력: 유니코드가 아닌 조각(짝 없는 서로게이트)이 든 폴더 아래의 `.hbt`가 디스크에 있고 글인 파일을 `import 'lib/common.hbt'`로 들인다.
    - 파일 이름이 유니코드면 `kind_of`가 Test로 보고 분석한다.
    - 탐색은 그런 이름을 U+FFFD로 보이고, 그 문서를 열 수 있다.
  - `closure`가 `None`이라 import를 읽지 않고, 계획 입력은 문서 하나다.
  - 계획은 모든 `import` 줄에 `import-missing`("들여올 파일이 없거나 글이 아니다", 심각도 error)을 낸다.
  - 레지스트리 층은 `Done`이다. 그래서 띠와 밑줄이 이것을 사실인 `문제`로 보인다.
  - 들여온 그룹을 부르는 줄도 풀리지 않는다. 완성도 문서 자신의 그룹만 내놓는다.
  - 명령줄은 같은 경로를 `경로가 유니코드가 아니다`로 거부한다(`hbs_cli/src/text.rs`:64, `loader.rs`:390-400).
  - 계약 자신도 1588행에서 "이것은 파일이 없다는 사실과 다른 발견이다"라고 적는다.
  - 기대: 파일이 없다고 말하지 않는다. import를 읽지 못한 까닭이 그 층이나 그 줄에 이유와 함께 보인다.
- 검증:
  - honesty-2 검증 1 (real=true, 주요): (1)~(7)의 코드 길을 확인했다. 32절의 4가 이 검토로 넘겼다. inventory는 S2-CG 1~31절만 근거로 하므로 이 항목이 없다.
  - honesty-2 검증 2 (real=true, 주요):
    - 닿는 길이다. `hbs_files` kind.rs:43은 파일 이름만 보고, project.rs:365-369는 그런 이름을 보이며, documents.rs:113의 `open`에는 거절이 없다.
    - 차단은 아니다. 진단이 보이고, 실행은 명령줄이 거부한다.
    - 지적이 든 `ux.md` 3절의 "돌지 않은 층은 0 대신" 구절은 이 경우에 맞지 않는다. 여기서 보이는 것은 0이 아니라 거짓 발견이다.
  - e2e-3 검증 1 (real=true, 주요): 같은 길을 확인했다. 32절의 1이 받아들인 것은 읽기 1~14이고, 물은 것 6은 아니다. CHK-5는 근거로 약하다.
  - e2e-3 검증 2 (real=true, 주요):
    - fail-closed다. error 심각도라 계획이 실행할 수 없게 되므로 거짓 통과는 없다.
    - 데이터 손실도 장비 안전 문제도 없다.
    - CHK-5는 근거가 되지 않는다. 명령줄은 A0에서 거부하므로 견줄 진단이 없다. 등급은 정직성 규칙으로 선다.

honesty-3 (+arch-2, ui-1) [주요 | honesty-3 검증 주요·경미, arch-2 검증 주요·주요, ui-1 검증 주요·경미 | 검증이 낮춘 쪽: 경미]
- 위치:
  - `crates/hbs_view_settings/src/view.rs`:504-509(검색 칸), 543-547(항목의 글 칸. 주석 "a failed paint is drawn by the kit in the field itself"), 584-587(테마 모드 콤보 상자)
  - 키트 `crates/hbs_ui/src/text_input.rs`:575-588(`paste`), 251-260(`applied`). `paint_error`가 쓰이는 곳은 78, 168, 792-800이 전부다.
  - 계약 `docs/interfaces/hbs_view_settings.md`:374(49.15의 16), 89(`SettingsViewEvent`)
- 어긴 것:
  - quality-rules ER-4: 오류를 삼키지 않는다.
  - `hbs_ui.md` 277의 호출자 의무: 구독으로 오류를 표시하거나 Result로 처리한다.
  - AGENTS 2절 6.
  - 같은 키트 사건을 다른 표면은 알림으로 넘긴다. 탐색은 `FilterRejected`/`RenderFailed`(`hbs_view_explorer/src/view.rs`:437-443), 파일 찾기와 팔레트는 `QueryRejected`/`RenderFailed`(shell_finder.rs:380-383, shell_palette.rs:333-336)이고, 조립이 이를 Warning/Error로 보인다(assembly_window.rs:159-171).
  - S2-CG 결정 25절의 4가 이 검토로 넘긴 항목이다.
- 실패 방식:
  - 터미널에서 복사해 끝에 줄바꿈이 붙은 경로를 설정 창의 `claude_path` 글 칸에 붙여 넣는다.
  - 키트는 `InputError::Multiline`("줄바꿈은 넣을 수 없음")으로 거절하고, 버퍼를 그대로 둔 채 `TextInputEvent::Rejected`를 낸다.
  - 뷰는 그 갈래를 `=> {}`로 버린다. `SettingsViewEvent`에는 `CloseRequested`와 `OpenFileRequested`뿐이라 조립에 닿을 길도 없다.
  - 칸은 그대로이고, 알림, 줄의 메모, 상태 표시줄 어디에도 까닭이 없다. 검색 칸과 콤보 상자의 거절도 같다.
  - `RenderFailed`도 버린다. 뷰 주석과 49.15의 16은 "키트가 칸에 스스로 그린다"고 하지만, 키트는 `paint_error`를 같은 사건이 두 번 나가지 않게 막는 데만 쓰고 그리지는 않는다.
  - 기대: 거절과 그리기 실패가 그 까닭(키트의 글)과 함께 보인다.
- 검증:
  - honesty-3 검증 1 (real=true, 주요):
    - 반박하지 못했다. 49.15의 16은 틈을 적었고, 25절의 4와 26절이 이 검토로 넘겼다. inventory에서는 2절이다.
    - 고정된 계약에 알림 사건이 없으니 계약의 문제이기도 하다.
    - 맞는 규칙은 ER-4다. FB-3과 `ux.md` 3은 느슨하다.
  - honesty-3 검증 2 (real=true, 경미):
    - 뷰는 계약에 적힌 그대로 한다(49.15의 16, 49.2). 그래서 구현의 주요 결함이라기보다 계약의 문제다.
    - 값 쪽의 정직성은 깨지지 않는다. 거절된 편집은 칸을 그대로 두고 아무것도 쓰지 않는다.
    - 뷰가 부르는 set_value의 거절과 꺼진 컨트롤의 이유는 이미 보인다.
    - 같은 틈의 전례(S1-G2 팔레트 검색 칸)가 후속 후보로 다루어졌다.
  - arch-2 검증 1 (real=true, 주요):
    - 버리는 자리는 셋뿐이다(grep). 조립 assembly_window.rs:351-352는 두 사건만 받는다.
    - 받아들인 읽기 16의 전제("키트가 칸에 스스로 그린다")가 거짓이라는 것은 새 사실이다.
  - arch-2 검증 2 (real=true, 주요):
    - 여러 줄 붙여 넣기로 닿는 ER-4 삼킴이고, `hbs_ui.md` 277의 호출자 의무를 어긴다.
    - 25절의 4가 닫지 않고 이 검토로 넘겼으므로 S1-R 판정의 전례는 맞지 않는다.
    - 다만 `TooLarge`는 이 칸들에서 닿지 않는다(text_input.rs:150의 `InputBuffer::default`, input_buffer.rs:43·51의 `max_bytes` None). `RenderFailed`는 거의 닿지 않는다. FB-3과 AGENTS 2절 7은 맞지 않는다.
  - ui-1 검증 1 (real=true, 주요): 사건이 버려지는 것, 거짓 전제, 붙여 넣기 길을 확인했다. "칸이 비어 보인다"는 과장일 수 있다.
  - ui-1 검증 2 (real=true, 경미):
    - 코드는 계약대로다. `ux.md` 54가 알림의 출처로 든 목록에 설정 창이 없다.
    - 사용자가 닿는 경우는 여러 줄 붙여 넣기 하나다. 숨은 상태도 거짓 표시도 없다.
    - `RenderFailed`는 환경 실패에서만 난다. 그때는 gpui 자신도 같은 창의 다른 글 실패를 log_err로 버린다.
- 갈린 것: 검증 여섯 가운데 넷이 주요, 둘이 경미다. 경미로 본 쪽의 까닭은 "계약대로 한 것이고, 틈은 계약에 있다"이다.

### 본 것
- 문서:
  - worktree의 AGENTS.md 전부, `docs/architecture/quality-rules.md` 전부, `docs/spec/ux.md` 3절 전부
  - coord의 S2-C/decisions.md 1~52절, S2-CG/decisions.md 1~32절, S2-END/inventory.md 전부
  - 계약: `hbs_cli.md` 6.2, 7.1~7.4, 8.1, 10, 20.4~20.9의 일부(사전 점검 거절 줄, 레지스트리 문제 표), `hbs_record.md` 7절과 14절의 읽기 33~53, `hbs_engine.md` 16.23~16.24와 964행, `hbs_catalog.md` 24절과 timing·outputs 행, `hbs_files.md`의 이미지 규칙과 발견 읽기 3, `hbs_view_settings.md` 49.15의 16
  - 설계 03장 9~10행과 06-script-format 174~186행, requirements HBT-13
- N 차선 코드(1b1b651, 읽기만):
  - hbs_cli: output.rs, check.rs, session.rs(중단 길, safing_order, safe_order), load_text.rs(레지스트리 문제 글), text.rs, why.rs, reply.rs(observed), run.rs(머리, refused 자리), loader.rs의 일부
  - hbs_record fold.rs(Weighing, given_by, 깃발, exit_code). hbs_wire line_read.rs의 leave
  - hbs_engine: judge.rs(check, end_state, unconfirmed), stream.rs(at_end, judged), walk.rs의 weak_origin과 default 자리, value.rs(Slots), fit.rs(open_roles), run.rs의 끝 상태, engine.rs의 roles_to_open, guard.rs의 그룹 검사
  - hbs_plan: preflight.rs(1~420행), action.rs(C1의 unconfirmed, pair), expand.rs(import 대상), input.rs, kind.rs의 메시지
  - hbs_catalog: model.rs, twin.rs, build.rs, group.rs, declared.rs
  - hbs_files: load.rs, discover.rs, image.rs, input.rs(profile_name_of)
  - hbs_sim run.rs(read, holds), hbs_simhost text.rs와 session.rs의 일부, hbs_bench project.rs와 bench.rs
  - N 차선 src 전체에서 `unwrap_or`·`Default`·`ok()`·`let _`와 고정 어휘 밖의 상태 낱말을 훑었다.
- G 차선 코드:
  - hbs_view_source strip.rs와 outline·language의 글
  - hbs_view_settings view.rs의 키트 사건 처리와 text.rs
  - hbs_view_explorer strings.rs와 사건 전달
  - hbstudio text.rs와 assembly_tabs.rs·assembly_window.rs의 알림
  - hbs_shell finder·palette의 거절 전달
  - hbs_workspace derived.rs·beside.rs·completion.rs
  - hbs_ui input_buffer.rs·text_input.rs의 붙여 넣기
- inventory 2절 가운데 이 렌즈의 것:
  - S2-N6 넘김의 틈: timing, outputs, typical은 `hbs_engine.md` 964행이 엔진의 일이 아니라고 적었다. 쌍둥이 멤버는 hbs_sim setup이 다 읽는다.
  - `ValueType::Unit` 쌍둥이 거부: `Engine::new`의 Unsupported로 정직하게 거부한다.
  - kind.rs의 이름 없는 `WindowNotAttached` 갈래: arch-8.
  - `hbs_record` 14절의 읽기 41~53.
  - 키트 수준 실패의 길: honesty-3.

### 보지 못한 것
- cargo, gate, 프로그램은 돌리지 않았다(지시).
- 끝까지 읽지 못한 N 차선 코드:
  - hbs_engine: walk.rs(4337행)의 대부분, guard.rs·judge.rs의 나머지
  - hbs_plan: bind.rs·observe.rs·complete.rs·expand.rs·value.rs의 대부분
  - hbs_wire: line_write.rs·device.rs·bodies.rs
  - hbs_simhost: session.rs·stream.rs·serve.rs의 대부분
  - hbs_sim: setup.rs·world.rs
  - hbs_bench: dut_file.rs·manifest.rs·layer.rs·wiring.rs·decode_profile.rs
  - hbs_files: patch.rs, codec
  - hbs_run_store 전체, hbs_script(edit, form, standard)
  - hbs_cli: link.rs·intake.rs·loader.rs·loader_cases.rs의 대부분
- 끝까지 읽지 못한 G 차선 코드: hbs_workspace의 analysis·settings·ui_state·documents·project·registry, hbs_ui 편집기, hbs_shell, hbstudio 조립의 대부분.
- 시험 코드, fixture, 기준 기록과 대화록의 바이트는 대조하지 않았다.
- inventory 2절 가운데 이 렌즈 밖으로 둔 것: 저장 구현 합치기, 링크 규칙 시험, picker·RenderFailed 시험, 키트 가드, 테마 모드 시험, hbstudio.toml 크기 한도, 형제 속성 시험, 중단 길 credit 거절 뒤의 갈래와 unanswered 셈의 시험.
- 화면은 보지 않았다(소유자 확인 몫).

## 렌즈: safety

### 주요

safety-1 [주요 | 검증 주요·주요]
- 위치:
  - `crates/hbs_engine/src/guard.rs`:491-559(`regions`. 이미지 갈래는 518-551, 구간 반복은 543)
  - 같은 빈 통과: `crates/hbs_plan/src/preflight.rs`:576-583(`image_fact`의 `segments.iter().all`)
  - 원인 쪽: `crates/hbs_files/src/image.rs`:77-79(0바이트만 `Empty`), 418-450(끝 레코드만 있는 HEX는 빈 구간 목록으로 Ok)
- 어긴 것: `docs/interfaces/hbs_engine.md` 16.11의 5(650행) "영역이 없는 역할의 그런 동작도 거부다", quality-rules HB-21(디버거의 쓰기와 굽기는 영역으로 검사), AGENTS 3절(가드).
- 실패 방식:
  - 입력:
    - DUT 프로필의 `debugger@1` 역할에 `flash_regions`가 없다. 기본값은 빈 목록이다(dut_file.rs:396).
    - `[identify]` 조건이 있다.
    - `[image] app`이 끝 레코드만 있는 Intel HEX(`:00000001FF`)이거나, 파일 크기가 0보다 큰 PT_LOAD가 없는 ELF를 가리킨다.
    - 줄은 `probe.load image=$dut.image.app`이다.
  - 관찰:
    - `image_segments`가 빈 구간 목록으로 Ok를 주고, 사실은 `Present { segments: [] }`이 된다.
    - 사전 점검은 `all`이 공허하게 참이라 지나간다.
    - 가드 `regions`는 돌 구간이 없어 `outside`가 빈 채 Ok를 준다.
    - 신원 읽기 뒤에 `destructive`·`uninterruptible`인 `device.invoke load`가 쌍둥이로 나간다.
  - 기대: 영역이 없는 역할의 `destructive` 이미지 동작은 거부된다(호출 없음, 거부 줄). 아무것도 보내지 않는다.
  - `tests/stage_two/guard.rs`의 영역 시험은 모두 영역이 있는 `probe`만 쓴다. 그래서 이 갈래를 잡는 시험이 없다.
- 검증:
  - 검증 1 (real=true, 주요):
    - 길 (1)~(7)을 확인했다(guard.rs:263, 469-470, 310, 543, 553-554, loader.rs:1242-1246, dut_file.rs:396).
    - 사전 점검은 자기 계약(`hbs_plan.md`:686 "구간이 … 다 들지 않으면")을 글자대로 따른다. 그래서 어긋난 곳은 가드다.
    - 결정에도 inventory에도 빈 구간이나 영역 없음의 경우가 없다. 5절 L-13 (2)는 벤치 대상을 위한 일반 재검토다.
    - 시뮬레이션 대상뿐이라 차단은 아니다.
  - 검증 2 (real=true, 주요):
    - std 팩 `debugger.type.toml` 164-168과 쌍둥이 204·222-223으로 2단계에서 돈다.
    - 주소 인수나 구간이 하나 이상인 이미지는 보통의 포함 검사가 이미 거부한다. 그래서 그 문장이 무엇을 더하는 경우는 빈 구간 이미지뿐이고, 코드가 바로 그 경우를 통과시킨다.
    - 구간이 0인 이미지는 영역 밖에 쓸 바이트가 없고 대상이 쌍둥이뿐이다. 그래서 차단이 아니다. S2-N14 F1(다른 타입 인수가 영역 검사를 건너뜀)보다 좁다.

### 경미

safety-2 [경미]
- 위치:
  - `crates/hbs_engine/src/guard.rs`:811-865(`identity`: 조건이 없으면 861-864에서 `Verified`), 257-267(`allowed`: `dut.identify`가 비지 않으면 destructive 통과)
  - `crates/hbs_engine/src/fit.rs`:128-147: 계획의 줄에 destructive 동작이 있을 때만 `identify`를 묶는다.
  - `crates/hbs_engine/src/walk.rs`:3663-3705(`identify`가 `cx.fitted.identify`를 씀), 4303(해제의 `admit`), 4277(해제 중 `Progress::Mismatch`를 버림)
- 어긴 것: `hbs_engine.md` 16.11의 7(destructive 호출 바로 앞에 `[identify]` 조건마다 읽고, 불일치면 실행을 멈추고 끝 안전화), HB-21(destructive 동작은 보드 신원 확인 뒤에만).
- 실패 방식:
  - 입력:
    - 안전 동작(해당 위치에서)의 효과 등급이 `destructive`인 팩 타입이 있다. 복호기는 안전 동작의 등급을 막지 않는다.
    - 줄은 그 타입의 쌍 동작을 부른다.
    - 프로필에 `[identify]`가 있다.
    - 계획의 줄에는 destructive 동작이 없다.
  - 관찰:
    - 맞춤이 신원 조건을 묶지 않아 `fitted.identify`가 빈다.
    - 범위 끝 해제가 안전 동작을 `admit`하면 `identify = true` → `Next::Identify`가 된다. 읽기 없이 `guard::identity(&[], &[])` = `Verified`이고 `run.identified = true`다.
    - 그래서 신원 읽기 하나 없이 destructive 호출이 나간다.
    - 해제 중 신원 불일치가 나도 `Progress::Mismatch => {}`라 실행이 이어진다.
  - 기대: 프로필이 조건을 선언했는데 읽은 조건이 없으면 확인이 아니다(fail-closed). 불일치는 실행을 멈춘다.
  - std 팩에는 그런 타입이 없어 지금은 닿지 않는다. inventory 5절의 안전 동사 효과 검사가 들어서면 이 입력은 막힌다. 그러나 가드가 빈 조건 목록을 확인으로 읽는 것은 그와 따로 선 fail-open이다.

safety-3 (+tests-3, e2e-7) [경미]
- 위치:
  - `crates/hbs_cli/src/session.rs`:383-393(`Host::abort`의 credit 거절 갈래: `closing_lost` 줄과 `going = false`)
  - `session.rs`:226-231(`Host::settled`가 `Phase::Aborting`에서 credit 거절을 `Answer::Lost`로 끝냄)
  - `session.rs`:350-352(`Host::finish`의 `if unanswered > 0 { say(..) }`)
  - `crates/hbs_cli/src/link.rs`:615(`Ended::unanswered`)
  - 가까운 시험:
    - session.rs:1634 `a_credit_refused_on_an_ended_connection_is_the_end_s_reason`: `Link::credit`만 부르고 `abort`를 거치지 않는다.
    - link.rs:2151 `an_answer_refused_while_the_connection_is_alive_is_counted`: `served`의 수만 본다.
    - `tests/streams/aborted.rs`: credit이 쓰인 뒤 연결이 끝나는 경우만 본다.
    - budget의 시험: `Drive::stream`의 거절만 본다.
- 어긴 것: `hbs_cli.md` 21.3 "중단 길"의 4(`device.credit`이 쓰기 전에 거절되면 끝내기 줄을 쓰고, 요청을 더 보내지 않고, 연 채널마다 `알 수 없음`), 21.9의 6, 8.5의 세는 줄. AGENTS 12절, TS-1. S2-C 결정 51절 끝 문단이 이 검토로 넘겼다.
- 실패 방식:
  - 변이 (1): abort의 credit 거절 갈래에서 `going = false`나 그 say를 지운다.
  - 변이 (2): `settled`의 `return Answer::Lost(why)`를 계속 기다리기로 바꾼다.
  - 변이 (3): `finish`의 unanswered 줄을 지우거나, `link.finish`가 unanswered를 0으로 넘긴다.
  - 어느 변이에서도 hbs_cli의 시험이 모두 지난다.
    - (1)(2)에서는 거절된 credit 뒤에도 끝난 연결에 `device.safe`·`device.close`를 쓰려 하고, 끝내기 줄이 빠지거나 두 번 나온다.
    - (3)에서는 살아 있는 연결에서 보내지 못한 `unsupported` 답의 수가 err에서 조용히 사라진다(결정 51절의 C12 "잃지 않는다").
  - 앞 갈래는 사건으로 닿을 수 있다. session.rs:1634와 같은 준비(연결의 끝 신호를 기다림)를 한 뒤 credit을 지닌 `Stop`으로 `abort`를 부르면 된다. 단위 시험 `the_safing_of_an_aborted_run_follows_the_stored_safe_plan`과 같은 짜임이다.
  - 기대: 그 갈래마다 줄과 일지를 단언하는 시험. 안전화 요청 없음, 연 채널마다 `알 수 없음` 줄, 세션 끝의 센 줄.

### 본 것
- 규칙 문서: AGENTS.md 전체(D:\hbstudio와 같음 확인), `quality-rules.md` 7장(HB), `ux.md` 3절
- coord 문서: S2-C decisions.md 1~52절 전체, S2-END inventory.md 전체, S2-CG decisions.md(안전 관련 grep)
- hbs_engine/src:
  - 전체: guard.rs, run.rs, fit.rs, engine.rs, port.rs, call.rs, target.rs, lib.rs
  - 일부: value.rs(resolve), judge.rs(end_state, unconfirmed)
  - walk.rs: 파일 걷기·시험 걷기(690-1160), 구독·장벽·read_call(1500-2020), leave_all·part_step(2290-2450), begin(2856-3190), 동작·신원·take_holding·answered·subscribed·marked·streamed·release_step(3560-4337)
- hbs_cli/src:
  - session.rs 전체(중단 길, Drive, 시험 모듈)
  - link.rs 1-880: 교환, invoke만 CheckedCall, safe, credit, launch Cooperative, finish
  - run.rs 전체, reply.rs(opened, stored, safe_done), command.rs(3단계 옵션 거부), text.rs(안전화 글), output.rs(끝 상태 낱말)
- 그 밖의 코드:
  - hbs_simhost/src: session.rs 전체(safe_plan, device.safe 항목마다·되돌리지 않음, rating 거부), serve.rs, main.rs, start.rs의 파일 접근
  - hbs_sim world.rs의 invoke: 거부와 정격 거부가 transact 앞
  - hbs_files image.rs(구간 추출, 빈 HEX), hbs_plan preflight.rs의 image_fact와 action.rs의 unconfirmed(C1), hbs_bench wiring.rs의 intersect
  - packs/std types: supply·relay·debugger 전체, console·can·raw의 안전 선언
- 시험:
  - hbs_engine tests/stage_two/guard.rs: 도우미, 영역·정격·allow_unguarded·다른 타입 인자
  - hbs_cli tests/streams: aborted.rs·safe_order.rs의 머리, lost.rs의 시험 목록
  - hbs_simhost tests/twins의 안전 항목 넘침 시험
- 계약 글: `hbs_engine.md` 16.10~16.12, 16.17~16.19, 16.23, 16.24, 16.31, `hbs_cli.md` 6.1 행 14와 21.3 중단 길, `hbs_sim.md` 23, `hbs_files.md` 이미지, `hbs_bench.md` min_origin, `hbs_plan.md` 686
- 훑기:
  - crates 전체에 TCP/UDP/COM/HID/벤더 DLL이 없다.
  - 시험 밖에서 환경 변수를 읽는 곳이 없다(hbs_rpc mcp 시험 하나).
  - G 크레이트는 프로세스를 띄우지 않는다. link.rs 밖에 장비 요청이 없다.
  - Cleared는 guard.rs에서만 지어진다.
  - RunTarget은 Simulated뿐이고, `--bench`/`--arm`은 거부된다.

### 보지 못한 것
- 읽지 못한 코드:
  - hbs_engine: walk.rs의 판정·창·멈춤 논리 나머지(1-690, 1160-1500, 2020-2290, 2450-2840), stream.rs, judge.rs의 end_state 밖
  - hbs_cli: intake.rs(받는 분류와 검사 1~5), loader.rs, run_inputs.rs, link.rs 880 이후의 표 시험
  - hbs_simhost stream.rs와 start.rs 본문, hbs_sim setup.rs·run.rs·condition.rs·expr.rs
  - hbs_rpc의 2단계 변경(차선, 긴급 차선, 받는 큐 상한 HB-18), hbs_wire, hbs_catalog의 안전 동작 복호
  - hbs_engine 시험의 나머지 모듈(scopes, streams, scenarios, slots, declarations, properties)
- cargo, gate, 시험과 변이는 돌리지 않았다.
- 시뮬레이터 EOF에서 안전 계획을 돌리지 않는 것은 `hbs_sim.md` 23에 적힌 한계로 보았다.

## 렌즈: arch

### 주요

arch-1 [주요 | 검증 아님·경미 | 검증이 낮춘 쪽: 경미(둘 다 주요 아래)]
- 위치: `crates/hbs_cli/src/intake.rs`:41-43(`const ITEMS = "items"`), 276-293(`unknown_fields` 경로를 `items.`/`items.<n>.`로 가름), 415-470(`raw_items`: `object_fields(params)`에서 `"items"` 멤버를 꺼내고 `elements()`로 JSON 배열을 손으로 나눔)
- 어긴 것:
  - AGENTS 5절 규칙 5와 설계 11장 규칙 5: 전송 필드 이름은 hbs_wire에만 있다.
  - AGENTS 10절: 중복 구현.
  - `hbs_cli.md` 21.9의 2가 이것을 "주도 세션에 요청"으로 적었고, S2-N16b 보고 449줄이 "묶음 B 동결 전에 볼 후보"라고 했다.
  - 그러나 결정 51절과 inventory 4절(묶음 B 동결의 이름 붙인 한계 1~3) 어디에도 답이 없다.
- 실패 방식:
  - 묶음 B의 `device.event`에서 항목 배열의 멤버 이름이 바뀐다고 하자(계약 29b의 판 변경).
  - hbs_wire의 `device::Event` 복호는 새 이름을 따르지만, `raw_items`는 여전히 `"items"`를 찾는다.
  - 그러면 `texts.len() != event.value.items.len()`이 되어, 잘 읽힌 메시지도 전부 `Taken::Lost(NotUnderstood)`가 되고 포트를 잃는다.
  - 모르는 멤버 경로를 메시지 수준과 항목 수준으로 가르는 규칙(`items.` 접두)도 hbs_cli에 따로 박혀 있다.
  - gate의 wire-keys 훑기는 맨 낱말 `"items"`를 막지 않는다.
  - 기대: 받은 항목의 원문을 hbs_wire의 복호 결과가 함께 준다. 전송 필드 이름과 JSON 배열 나누기는 hbs_wire 밖에 없다.
- 검증:
  - 검증 1 (real=false, 아님):
    - 지금의 계약으로는 두 읽기가 갈라지는 입력이 없다. 둘 다 중복 키를 거부하고 항목 32개 상한이 같다.
    - "멤버가 더해지면"은 틀렸다. `raw_items`는 `"items"`만 찾는다.
    - 이름을 바꾸려면 계약 변경이 필요하다. `hbs_cli.md` 21.3의 5(계약 29f)가 `items.` 접두 규칙을 계약 문장으로 적었고, 동결 뒤에는 OD-9로 바뀔 수 없다.
    - 이름이 바뀌면 intake 단위 시험(intake.rs:678-723, 750-780, 816-887)이 실패하므로 조용하지도 않다.
    - hbs_wire의 배열 도우미는 `pub(crate)`이고 hbs_cli에는 serde_json이 없다. 재사용할 공개 구현이 없다.
    - 맞는 것은 요청 2에 답이 없다는 것 하나다. 이것은 동결 때 리드가 답할 계약 문제다.
  - 검증 2 (real=true, 경미):
    - 사실은 맞다. 그러나 코드는 고정된 자기 계약(21.3의 5, `hbs_wire.md` 5의 경로 꼴)을 따르고, 21.9의 2가 그것을 공개적으로 적었다.
    - 이 커밋에서 실패 길에 닿지 않는다. 길이가 어긋나도 원문과 함께 `not_understood`로 보이고, 있는 시험이 곧바로 실패한다.
    - 남는 것은 설계 11장 규칙 5와 "29b에 원문 항목 표면이 없음"의 충돌이다. 묶음 B 동결 전에 답할 경미한 계약 문제다.
- 갈린 것: 둘 다 주요 아래다. 하나는 결함 아님(계약의 문제), 하나는 경미다. "계약의 문제" 14와 같은 자리다.

### 경미

arch-4 (+e2e-6, ui-6) [경미]
- 위치:
  - `crates/hbs_files/src/input.rs`:43-69(`read_input`, `read_exact` = `fs::read`, 상한 없음)
  - 이 함수를 쓰는 곳: import.rs:88(`read_import`), load.rs:265(매니페스트가 나열한 타입·단위·그룹 파일. `MANIFEST_BYTES_MAX`는 `pack.toml`에만 걸림), chain.rs:85(프로필 사슬), `hbs_cli/src/loader.rs`:405·433·615·654(테스트 파일, 절차 파일 등. 적재 A1, A2, A4~A7), `hbs_workspace` beside.rs(문서 옆 파일)
  - `crates/hbs_workspace/src/registry.rs`:503-516(`read_project_file`의 `fs::read`), 417-427(`find_project`가 연 폴더에서 드라이브 뿌리까지 위로 찾음)
- 어긴 것:
  - quality-rules RS-5, RS-9, ST-3, AGENTS 11절: 상한은 코드 상수다.
  - 같은 제품의 다른 입력에는 한도가 있다. 매니페스트 `MANIFEST_BYTES_MAX`(1 MiB), 문서 `DOCUMENT_MAX_BYTES`(2 MiB)와 `LINE_MAX_BYTES`(64 KiB, ER-6), 설정과 UI 상태 파일 1 MiB.
  - S2-CG 결정 27절의 5가 "다른 입력 한도와 함께" 이 검토로 넘겼다.
- 실패 방식:
  - (1) 3 MiB인 `.hbt`나 한 줄이 100 KiB인 `.hbt`가 있다고 하자.
    - 편집기는 `TooLarge`/`LineTooLong`으로 열지 않는다.
    - 그런데 `hbs check`는 그 파일의 진단을 내고, `hbs run`은 돌린다.
    - 열린 문서가 그 파일을 `import`하면 작업공간의 분석이 그것을 통째로 읽는다.
  - (2) 프로젝트 폴더나 그 조상에 수 GB의 `hbstudio.toml`이 있다고 하자. 프로필의 `extends` 파일, import 파일, 팩 매니페스트가 나열한 파일이 그만큼 커도 같다.
    - 백그라운드 분석(그리고 `hbs check`, `hbs run`)이 그 파일을 통째로 메모리에 올리고, `from_utf8_lossy`로 한 벌 더 복사한다.
    - 원인이 보이는 거절 대신 메모리를 크게 쓴다. 할당이 실패하면 프로세스가 끝나고, 편집기의 저장 안 된 문서도 함께 잃는다.
  - 기대: 옆에서 읽는 입력마다 코드 상수인 상한이 있고, 넘으면 크기와 한도를 든 오류나 문제로 보인다. 편집기와 명령줄이 같은 규칙을 따른다.

arch-5 [경미]
- 위치: `crates/hbs_cli/src/save.rs`:57-105(`save`, `holds`, `discard`), `crates/hbs_workspace/src/disk.rs`:204-231(`write_replacing`), 301-308(`discard`)
- 어긴 것: AGENTS 10절(중복 구현을 남기지 않는다). inventory 2절의 첫 항목(S2-C 결정 21절, 22절: 닫는 결정 없음)이다.
- 실패 방식:
  - 두 크레이트가 데이터 손실에 닿는 같은 걸음을 줄마다 같게 따로 구현한다.
    - 임시 파일 이름 꼴 `.hbs-save-<pid>-<n>.tmp`
    - `create_new` 배타 생성
    - `write_all` 뒤 `sync_all`
    - `rename` 교체
    - 실패 때 `remove_file`과 남은 파일 보고
  - 다른 것은 비교 단계의 기준뿐이다.
  - Windows의 교체 의미(잠긴 대상, 읽기 전용 속성)나 ER-7의 둘째 원인을 한쪽에서만 고친다고 하자. 그러면 `hbs fmt`와 편집기 저장이 같은 파일 상태에서 다르게 끝난다. 한쪽은 반쯤 쓴 상태를 남기지 않고, 다른 쪽은 남길 수 있다.
  - 두 구현을 함께 견주는 시험은 없다.
  - 기대: 공유 IO 크레이트(hbs_files)에 구현이 하나 있다.

arch-6 [경미]
- 위치:
  - `crates/hbs_workspace/src/documents.rs`:282-287(주석 "it differs from the temporary file of a save of another service"), settings.rs:715-721, ui_state.rs:270-276
  - 세 카운터는 모두 1에서 시작한다(documents.rs:89, settings.rs:465, ui_state.rs:170).
  - 같은 폴더에 두 쓰기가 생기는 길: `crates/hbstudio/src/assembly_commands.rs`:243-253(`settings.toml`을 문서로 연다)
- 어긴 것: AGENTS 2절 1(선언한 대로만 안다. 주석이 보장하지 않는 것을 보장한다고 말한다). 세 서비스가 같은 이름 공간을 독립 카운터로 나눠 쓰는 숨은 결합이다.
- 실패 방식:
  - 사용자가 "설정 파일 열기"로 `Roaming\hbstudio\settings.toml`을 문서 탭으로 열고 저장한다. Documents가 `.hbs-save-<pid>-1.tmp`를 만든다.
  - 그 쓰기가 끝나기 전에 설정 창에서 값을 바꾼다.
  - Settings 서비스가 같은 폴더에 같은 이름 `.hbs-save-<pid>-1.tmp`를 `create_new`로 만들려다 실패한다. 그 쓰기는 "파일이 이미 있음"이라는 시스템 글과 함께 저장하지 못함이 된다.
  - 앞선 실패가 같은 이름의 임시 파일을 남겼을 때도, 다른 서비스의 같은 번호 저장이 실패한다.
  - 기대: 주석대로 서비스마다 이름이 달라, 한 프로세스 안의 두 쓰기가 서로의 임시 파일과 겹치지 않는다.

arch-7 [경미]
- 위치:
  - import 매핑: `crates/hbs_cli/src/loader.rs`:1111-1131과 `crates/hbs_workspace/src/beside.rs`:174-189. beside.rs의 주석은 "hbs_cli.md 20.4 A7: the mapping of the command line"을 옮겨 적었다고 밝힌다.
  - DUT 프로필 사슬 복호: `loader.rs`:1184-1229와 `crates/hbs_workspace/src/derived.rs`:156-208
- 어긴 것: AGENTS 10절(중복 구현). S2-CG 결정 32절의 2가 3단계로 넘긴 것은 팩 그룹 파일 고르기의 차이뿐이고, 이 두 매핑은 넘긴 목록에 없다.
- 실패 방식:
  - 두 걸음이 두 크레이트에 따로 쓰여 있다. `ImportRead`를 `ImportSource`로 바꾸는 일, 그리고 사슬 파일마다 이름·TOML·`decode_dut_layer`·`resolve_profile`을 거치는 일이다.
  - 둘은 이미 다르다. 사슬의 한 층이 복호되지 않으면, CLI는 그 층에서 멈춰 뒤 층의 진단을 보이지 않는다(`return Err(Stop::new(..))`). 작업공간은 모든 층을 복호해 층마다 진단을 보인다.
  - 그래서 같은 저장된 파일에서 `hbs check`와 편집기의 진단 목록이 다르다.
  - 한쪽 매핑만 바뀌어도(예: `NotText`에 자리와 발췌를 싣는 일) 두 표면이 말없이 갈라진다.
  - 두 경로를 같은 입력으로 견주는 시험은 없다. hbs_workspace는 hbs_cli에 닿을 수 없다.
  - 기대: 계획 입력을 짓는 걸음이 한 곳(N 차선 함수)에 있다.

arch-8 [경미]
- 위치: `crates/hbs_script/src/kind.rs`:189-194(`message()`의 `ScriptKind::WindowNotAttached` 갈래)
- 어긴 것: AGENTS 10절(쓰지 않는 코드를 남기지 않는다). inventory 2절의 항목이다(S2-C 결정 43절).
- 실패 방식:
  - 해석기는 `window-not-attached`를 언제나 `window_not_attached(range, above)`로 만든다. 그 글에는 윗줄의 머리가 이름으로 들어 있다(`boot.messages`가 기준이다).
  - `diagnostic(ScriptKind::WindowNotAttached, ..)`를 부르는 제품 경로는 없다. 그래도 `message()`에는 이름 없는 두 번째 글이 살아 있고, 그 글은 기준 글과 다르다.
  - 나중에 누가 그 함수로 이 종류를 만들면 기준과 다른 진단 글이 나온다. 이 갈래의 글을 보는 시험이 없어서, 그 차이를 잡을 것이 없다.
  - 기대: 한 종류에는 기준 글 하나뿐이고, 닿을 수 없는 두 번째 글이 없다.

(arch-2는 honesty-3에, arch-3은 ui-3에 합쳤다.)

### 본 것
- 문서:
  - AGENTS.md 전체, `quality-rules.md` 전체, `ux.md` 3절
  - tools/policy의 layers.json, wire-fields.txt, wire-keys.txt
  - S2-C decisions 1~52절, S2-CG decisions 1~32절 전체, S2-END inventory 전체
  - `git diff --stat f75f328..1b1b651`의 제품 소스 목록
- 매니페스트: hbs_view_explorer, hbs_view_settings, hbs_view_source, hbstudio, hbs_workspace, hbs_shell, hbs_ui, hbs_files, hbs_cli, hbs_simhost, hbs_run_store, hbs_rpc
- 훑기:
  - 이유 없는 `allow`/`expect`를 전수로 훑었다(여러 줄 reason 포함). 모두 이유가 있다.
  - 순수 크레이트의 부동소수, sync, HashMap, include_str!, env!: HashMap은 찾기에만 쓰여 출력 차례에 닿지 않는다.
  - UI/뷰/조립 크레이트의 fs, env, thread, 시계, 프로세스: 깨끗하다.
  - 제품 코드의 env 읽기, sleep, timer, 폴링
  - dead_code와 NotInThisStage/NotSupportedYet 잔여: 허용 목록 안이다.
  - 기본값 관용구: 제품 src에서 대부분 도달 불가로 주석되어 있다.
- 깊게 읽은 것(N 차선):
  - hbs_cli: intake.rs(받기, 원문 항목), limits.rs, save.rs, session.rs 480-590, loader.rs 1095-1240, link.rs의 버퍼 자리
  - hbs_simhost: serve.rs 전체, session.rs의 한도
  - hbs_engine stream.rs 머리(상수 메모리)
  - hbs_files: input.rs, import.rs, load.rs, discover.rs의 한도, places.rs(FFI)
  - hbs_script kind.rs의 message()와 시험
  - hbs_wire device.rs의 값 복호(Place 갈래는 계약으로 정해짐)
  - hbs_plan limits.rs와 build.rs의 Found
- 깊게 읽은 것(G 차선):
  - hbs_workspace: disk.rs 전체, beside.rs 전체, analysis.rs 840-1091(백그라운드 일정), registry.rs 320-548, derived.rs 1-210과 445-480, documents/settings/ui_state의 임시 파일 이름
  - hbs_view_source: view.rs 1-330과 860-1060, language.rs 전체, strip.rs 전체, outline.rs 전체
  - hbs_view_explorer view.rs 전체, hbs_view_settings view.rs 495-595와 940-1049
  - hbs_ui: text_input.rs의 그리기 경로와 paint_error, editor/element.rs의 2단계 차이, decorations.rs 머리, menu_view의 가상화
  - hbs_shell: shell.rs의 render, shell_finder의 백그라운드
  - hbstudio: items.rs의 render, assembly_register의 개요 등록, assembly_commands의 설정 파일 열기
- 계약 글: `hbs_ui.md` 46.18과 호출자의 의무, `hbs_view_source.md` 9.7, `hbs_cli.md` 21.9, `hbs_view_settings.md` 49.15의 16

### 보지 못한 것
- cargo, gate, 프로그램, `ITERATIONS=40` 점검은 돌리지 않았다. 그래서 성능 주장(ui-3에 합친 arch-3)은 측정이 아니다. 코드와 키트의 기존 측정(28.13, 결정 8절)에서 미루어 본 것이다.
- 깊게 읽지 못한 것:
  - hbs_engine: walk.rs(4337줄), run.rs, guard.rs 본문
  - hbs_plan: complete.rs, bind.rs, observe.rs, preflight.rs
  - hbs_sim 전체
  - hbs_wire: line_read.rs, line_write.rs, bodies.rs
  - hbs_rpc: rpc.rs와 server.rs의 2단계 변경(Flow 차선)
  - hbs_record fold.rs, hbs_catalog members.rs·forms.rs
  - hbs_ui: editor/held.rs의 find 비용, tree.rs 본문
  - hbs_workspace: settings.rs, ui_state.rs, project.rs, index.rs 본문
  - hbs_shell layout_text
  - 모든 시험 파일의 변이 품질
- inventory 2절 가운데 이 렌즈 밖이라 보지 않은 것:
  - decode_type 새 멤버, S2-N6 읽기 스물, 읽기 표들
  - ValueType::Unit 쌍둥이 거부, 형제 속성 시험, junction 시험, picker와 RenderFailed 시험, 키트 수준 메뉴 가드, 테마 모드 시험 수단
  - 중단 길 분기와 unanswered 세는 수, decode_bench 이름과 비유니코드 경로의 import

## 렌즈: tests

### 주요

tests-1 (+ui-7) [주요 | tests-1 검증 주요·주요. ui-7은 경미(검증 없음)]
- 위치:
  - `crates/hbstudio/src/assembly_register.rs`:73-94(`Look::of`의 테마 모드 대응), 143(`UiAppearance::new(look.mode, ..)`)
  - `crates/hbstudio/src/assembly_window.rs`:270-290(`settings_event`의 `appearance.set_mode`), 328
  - 시험 `crates/hbstudio/tests/start/settings.rs`:121-166(글꼴 크기만 봄)
- 어긴 것: quality-rules 2장 설정 6(테마 모드, 적용 "즉시")과 ST-6(확인 칸 gate(시험)), TS-1, TS-9, AGENTS 12절. inventory 2절의 "테마 모드를 시험할 방법"(S2-CG 결정 26절)이다.
- 실패 방식:
  - 모양 설정 셋 가운데 테마 모드만, 창에 닿는지 보는 시험이 없다.
  - 다음 변이 가운데 어느 것을 해도 hbstudio의 모든 시험이 통과한다.
    - `Look::of`에서 `ThemeModeSetting::Light`와 `Dark`의 대응을 맞바꾼다.
    - `settings_event`의 `appearance.set_mode(look.mode, cx)`를 지운다.
    - 창을 만들 때 `look.mode` 대신 `ThemeMode::System`을 준다.
  - 그 변이에서는 `settings.toml`의 `theme_mode = "dark"`나 설정 창에서 바꾼 값이 창에 반영되지 않는다.
  - 글꼴 크기는 `title_height`와 `editor().font_size`로 시작과 변경을 모두 본다.
  - 테마 모드는 관찰할 곳이 없다. `main_appearance`와 `settings_appearance`는 사적 필드(assembly.rs:183, 191)이고, 셸·편집기 기록(`Layout`, `ShellFrame`, `EditorFrame`)에도 모드가 없다.
  - 기대: 그런 변이에서 실패하는 시험.
- 검증:
  - 검증 1 (real=true, 주요):
    - crates/hbstudio/src에는 단위 시험이 없다. tests에서 theme가 나오는 곳 셋(surface/facts.rs:38, start/status.rs:78, surface/status.rs)은 모두 창의 모양을 보지 않는다.
    - `hbstudio.md` 49.17(403행)은 이것을 소유자 확인표로 보냈고, 결정 26절이 이 검토로 넘겼다. 닫은 결정은 없다.
  - 검증 2 (real=true, 주요):
    - 키트의 set_mode와 resolve는 hbs_ui 안에서 시험되었다. 덮이지 않은 것은 조립의 대응과 배선이다.
    - `ux.md` 12와 inventory 3절에는 "테마 모드가 창에 닿음"이 없다. 그래서 단계 끝에 빈 확인을 대신할 것도 없다.
    - 고치려면 계약 변경이 필요하지만, 그렇다고 등급이 낮아지지는 않는다.

### 경미

tests-2 [경미]
- 위치: `crates/hbs_shell/src/shell_finder.rs`:412-423(`reset_finder`의 composing 조건). 시험 `crates/hbs_shell/tests/finder/mod.rs`에는 조합 사례가 없다.
- 어긴 것: `hbs_shell.md` 48.19 "S2-G4의 읽기" 1(검색 칸이 조합 중이면 picker를 바꾸지 않는다)에 그것을 보는 시험이 없다. AGENTS 9절 시험의 질, WU-6. S2-CG 결정 16절이 이 검토로 넘겼다.
- 실패 방식:
  - `if !finder.pending || composing || ...`에서 `|| composing`을 지운다고 하자.
  - 그러면 찾기 목록이 다시 pending이 되는 동안 검색 칸에서 한글을 조합 중일 때, picker가 새 것으로 바뀐다. 새 칸은 `value()`만 받으므로 조합 중인 음절이 사라지고 포커스가 옮겨진다.
  - 그래도 hbs_shell의 시험은 모두 통과한다.
  - 같은 하네스로 picker 검색 칸에서 한글을 조합하는 시험이 이미 있으므로(`tests/palette/mod.rs`:534 `hangul_composition_in_the_query_blocks_the_palette_keys`), 사건으로 만들 수 있는 사례다.
  - 기대: 조합 중 pending이 된 목록에서 picker가 바뀌지 않음을 보고, 위 변이에서 실패하는 시험. ui-5는 같은 조건의 다른 결함(조합이 값을 바꾸지 않고 끝날 때)이다.

tests-4 [경미]
- 위치: `crates/hbs_schema/tests/tolerance/mod.rs`:496(`the_ends_are_ordered_around_the_centre_in_its_unit`의 `Err(_) => {}`), 361-363(`the_distance_to_each_end_is_the_tolerance`의 `let Ok(..) else { return Ok(()) }`)
- 어긴 것: AGENTS 9절 시험의 질(약한 단언), TS-1.
- 실패 방식:
  - 차례 속성의 `Err(_) => {}` 갈래는 단위가 맞는 짝에 대한 다른 거절(`Number(Overflow)`, 차원 불일치 같은 것)을 원인과 상관없이 모두 받는다.
  - 형제 `the_distance_to_each_end_is_the_tolerance`도 `bounds`가 `Err`이면 `Ok`를 돌려준다.
  - `moderate()`의 i64 가수와 scale 12까지, kHz·GHz 같은 큰 인자에서는 기준 단위로 옮길 때 Overflow가 실제로 난다(S2-N1f의 사례). 그래서 정상 범위의 짝을 잘못 거절하는 `bounds`가 두 속성을 다 지나고, 고정 사례가 이름 짓는 단위에서만 잡힌다.
  - 기대: 셋(ToleranceBelowZero, RatioOfTemperature, 그리고 원인이 선 Overflow) 밖의 거절은 그 원인이 설 때만 받는 단언.

tests-5 [경미]
- 위치: `crates/hbs_cli/tests/streams/aborted.rs`:320-323, `crates/hbs_cli/tests/streams/lost.rs`:240-243(`sim_reply` 1500 ms)
- 어긴 것: quality-rules TS-14(멈춤에 대해 넉넉한 기한의 연기 시험 하나씩만 둔다. 걸린 시간으로 단언하지 않는다).
- 실패 방식:
  - 이 두 프로세스 시험의 `sim_reply` 1.5 s는 멈춤을 만드는 걸린 교환에만 걸리지 않는다.
    - 바로 전에 새 폴더에 복사한 재생 상대의 띄우기(`Link::launch`가 `sim_reply`까지 기다림)에도 걸린다.
    - 그 앞의 모든 교환(initialize, 역할 열기, subscribe, invoke)에도 걸린다.
  - 1단계의 멈춤 시험(`tests/scenarios/peer.rs`의 2 s와 3 s)은 "띄우기와 인사가 그 안에 넉넉히 든다"는 근거를 적었다. 이 둘은 더 짧은 한도로 2단계에 멈춤 시험을 둘 더한다.
  - 부하가 큰 PC(빌드 자리 둘, 새로 복사한 exe의 첫 실행 검사)에서 띄우기나 앞선 답이 1.5 s를 넘으면, `launch_failed`나 엉뚱한 포트 잃음 같은 다른 까닭으로 실패한다.
  - 기대: 시험하는 멈춤만 한도에 닿고, 그 밖의 걸음은 기한에 기대지 않는다.

(tests-3은 safety-3에 합쳤다.)

### 본 것
- 문서: n4의 AGENTS.md 전부, `quality-rules.md` 전부, `ux.md` 3절, S2-C decisions 1~52절 전부, S2-CG decisions 1~32절 전부, S2-END inventory 전부
- `git diff f75f328..1b1b651`의 시험 파일 목록(새 338, 바뀐 143)과 폴더별 분포
- 2단계 시험 파일 전체에 대한 훑기:
  - `#[ignore]`, sleep, `Instant::now`/`SystemTime`, ITERATIONS/seed/iterations, 환경 변수, 재생성 표지
  - is_ok/is_err/`Err(_)` 단언, assert_ne/prop_assert_ne, 이른 `return Ok(())`
  - 정렬·집합 견줌, 자기 자신과의 견줌, proptest 사례 수, allow 속성
  - 프로세스 시험의 supervised 호출 수, 짧은 Duration 한도, G 시험의 루프와 스레드, Scratch의 finish
- 깊이 읽은 곳(N 차선):
  - hbs_schema/tests/tolerance(속성과 고정 사례), hbs_bench/tests/properties의 사슬 속성, hbs_wire/tests/generated 머리
  - hbs_cli/src: session.rs의 finish·abort와 시험 모듈(tests, aborted, budget), link.rs의 credit·refused·refusal과 served 시험, peer.rs
  - hbs_cli/tests: streams/aborted.rs·lost.rs의 멈춤 시험, scenarios/peer.rs의 한도와 simulator_arguments, scenarios/real.rs의 2단계 diff, fmt/files.rs의 만 줄 시험, check/calls.rs 머리
  - `hbs_cli.md` 21.3 중단 길과 8.5 표 행
  - hbs_rpc/tests/transport/device.rs의 2단계 diff
  - hbs_engine/tests/stage_two: guard.rs(영역, arg_unfit), properties.rs 머리
  - hbs_simhost/tests: bundle_b 머리, premises의 2단계 diff, reissues 머리. hbs_wire/tests/reissues 머리, hbs_wire의 mask_header와 MASKED_HEADER_FIELDS
  - hbs_sim/tests: hand_built 거절 시험, properties의 run_checked, twin_forms의 Unit 거절
  - hbs_files/tests: locality 머리와 holds, product_place 시험
  - hbs_plan/tests/skeleton, hbs_bench/tests/skeleton, hbs_files/tests/skeleton 머리, hbs_record/tests/verdicts 일부
- 깊이 읽은 곳(G 차선):
  - hbs_shell: src/shell_finder.rs의 reset_finder와 `hbs_shell.md` 48.19 S2-G4 읽기, tests/fixture/contract48.rs 목록
  - hbstudio: src/assembly_register.rs의 Look, assembly_window.rs의 settings_event, tests/start/settings.rs의 글꼴 시험, tests/scenario/window.rs
  - hbs_view_source: src/view.rs의 complete, tests/part2/completion.rs와 strip.rs, examples/measure/tests.rs
  - hbs_ui 편집기의 on_blur
  - hbs_workspace: tests/derived/layers.rs·beside.rs 일부, tests/documents/open.rs의 iterations 시험, 링크 규칙 시험 자리(scan.rs)
- 기준과 도구: fixtures/README.md 규칙 1~8과 덧붙임, `hbs_plan.md`의 .plan 기준 출처 문장, fixtures/s2 기준 파일의 판 줄(.plan, .diag, .messages), hbs_testkit supervisor의 "시험 없음" 실패

### 보지 못한 것
- 2단계 시험 약 11만 4천 줄의 대부분은 훑기로만 보았다. 단언마다 그 "잡는 변이" 주장이 참인지 대조하지 않은 곳:
  - hbs_plan(scenarios 14파일, checks, binding properties)
  - hbs_script(s2_*, properties/trees), hbs_catalog, hbs_bench
  - hbs_record(part_b, stage_two_*), hbs_wire(stage_two_transcripts 7파일)
  - hbs_engine stage_two의 scopes·slots·streams·runs·scenarios
  - hbs_simhost의 twins·streams·session
  - hbs_workspace(surface 27, derived 7, documents2, settings_write, ui_state)
  - hbs_view_settings·hbs_view_explorer·hbs_view_source part1·part2의 나머지
  - hbstudio start 13파일과 scenario
- 기준 파일이 시험 대상이 낸 것을 옮기지 않았는지는 문서의 진술과 판 줄만 보았다.
- cargo, gate, 변이 도구, `ITERATIONS=40` 실행은 하지 않았다.
- 다른 렌즈의 inventory 2절 항목은 판단하지 않았다. S2-CG 결정 32절의 4와 16절의 finder·팔레트 `ShellNotice::RenderFailed`는 보지 않았다.

## 렌즈: e2e

### 주요

e2e-1 [주요 | 검증 주요·주요]
- 위치:
  - `crates/hbs_engine/src/fit.rs`:137-145, 452-530(`bind_identity`)
  - `crates/hbs_cli/src/session.rs`:574-578, `crates/hbs_cli/src/text.rs`:267-270
  - 계약 `docs/interfaces/hbs_engine.md`:658(16.11 "조건의 묶음"), `docs/interfaces/hbs_cli.md` 8.4(ContextMismatch 행과 끝 글머리 465행)
  - hbs_plan(결합, 정적 검사, 사전 점검)에는 `[identify]` 조건을 레지스트리에 묶는 검사가 없다. preflight.rs:337-347은 쌍둥이 항목만 본다.
- 어긴 것: AGENTS 2절 1(선언한 대로만 안다), 3(단계를 섞지 않는다), `hbs_cli.md` 8.4가 "내부 결함"에 준 뜻(계획기가 지은 계획이 선언과 어긋남).
- 실패 방식:
  - 입력: 예제 프로필 ecu_a의 `[identify]`를 매개변수 철자가 틀린 `probe.read32 adr=0x1FFF0000 == 0xEC0A0001`이나 사건 읽기 조건으로 바꾸고 `s2_flash.hbt`를 쓴다.
  - 정적 검사와 계획: `hbs check`와 `hbs plan`은 진단 없이 종료 0이다.
  - 실행: `hbs run`은 `hbs-sim.exe`를 띄워 initialize까지 한 뒤, roles_to_open의 맞춤에서 `ContextMismatch(probe)`로 멈춘다.
    - stderr는 `hbs: 내부 결함: 계획의 역할 probe이 선언과 맞지 않는다`와 `기록이 미완이다`다.
    - 기록은 머리 한 줄이고, 종료 코드는 4다.
  - 조건이 계획이 묶지 않은 역할을 읽으면(예: `uses` 없는 uart의 레벨 읽기 `state`) 계획에 없는 역할을 "계획의 역할"이라 부른다.
  - 기대: 사용자의 프로필 잘못이 `[identify]` 조건의 자리와 함께 정적 검사나 사전 점검의 거절(종료 2, refused 줄, 자식 없음)로 보이고, "내부 결함"이라 하지 않는다.
- 검증:
  - 검증 1 (real=true, 주요):
    - hbs_bench는 왼쪽이 읽기인지와 역할이 프로필에 있는지만 본다(dut_file.rs:619-631, layer.rs:319-330). 읽기 23(`hbs_bench.md`:994)이 나머지를 계약 25로 넘겼지만, 계약 25는 하지 않았다.
    - 맞춤이 실패하는 세 경우(매개변수 없음, 사건 읽기, 계획 밖 역할)를 확인했다.
    - 결정 47절의 F6(파생 읽기의 ContextMismatch와 "internal fault" 글을 주요로 받음)과 49절의 1이 같은 꼴의 전례다.
    - 결정과 inventory에 이 항목은 없다.
  - 검증 2 (real=true, 주요):
    - 길이 닿는다. console 타입에는 레벨 읽기 `state`가 있고, s2_flash는 uart를 `uses`하지 않는다.
    - 장비를 열기 전에 멈추므로 차단은 아니다.
    - 코드는 16.11 "조건의 묶음"을 글자대로 따른다. 그래서 계약의 틈이다. 그러나 거짓 글이라는 점에서, 전례와 일관되게 주요다.
    - CHK-3는 근거로 약하다. `[identify]` 조건은 계획의 줄이 아니다.

### 경미

e2e-4 [경미]
- 위치: `crates/hbs_plan/src/preflight.rs`:337-347, 361. `docs/interfaces/hbs_plan.md`:685(6.2 첫 글머리). `docs/interfaces/hbs_engine.md`:964(16.29 표의 "그 밖" 행), 652·658(16.11의 7과 조건의 묶음)
- 어긴 것: 계약 문서끼리 한 규칙을 말해야 한다.
  - `hbs_plan.md` 6.2는 "엔진이 그 역할에 스스로 부르는 멤버"로 `confirmed_by` 읽기와 `[identify]`의 읽기를 든다.
  - `hbs_engine.md`는 `confirmed_by`를 "엔진의 일이 아니다"로 적고, `[identify]` 읽기는 destructive 호출이 있을 때만 한다고 적는다.
- 실패 방식:
  - 쌍둥이에 `state` 읽기 항목이 없는 타입에서 `confirmed_by = "state"`인 동작(`debugger.connect` 같은 것)만 쓰는 시뮬레이션 실행이 있다고 하자. 그 실행은 `cannot-simulate '<역할>.state'`로 거부되고 종료 2다. 그러나 엔진은 그 읽기를 부르지 않는다.
  - destructive 호출이 없는 계획도, 프로필 `[identify]`가 읽는 멤버의 쌍둥이 항목이 없으면 거부된다.
  - 기대: 사전 점검이 엔진이 실제로 부르는 멤버만 요구하거나, 두 문서가 같은 까닭을 적는다.

e2e-5 [경미]
- 위치: `crates/hbs_workspace/src/derived.rs`:473(`decode_bench(tree, None)`). `docs/interfaces/hbs_cli.md`:988(20.4 "TOML 복호기에 주는 이름"), 1299(20.17의 4). `docs/interfaces/hbs_workspace.md`:1578(27.40 읽기 6), 1594
- 어긴 것: S2-CG 결정 27절의 7(벤치 파일에도 파일 이름의 이름을 준다), `hbs_workspace.md` 27.32의 2(명령줄 적재기가 주는 이름을 준다), `hbs_cli.md` 20.4. S2-CG 결정 32절의 4가 이 검토로 넘겼다.
- 실패 방식:
  - 예제 프로젝트의 `benches/desk3.bench.toml`에서 `name`을 `"desk4"`로 바꾸면, 편집기의 레지스트리 층은 `name-mismatch`를 내지 않고 그 층의 문제 0을 보인다.
  - 계약 50의 글(20.4)은 그 이름을 준다고 적는다. 그러나 2단계 명령줄은 벤치 파일을 복호하지 않으므로, 그 규칙을 따르는 코드가 없다.
  - 기대: 두 계약이 같은 답을 낸다. 이름을 주거나, 2단계에는 주지 않는다는 한계를 양쪽에 적는다.

e2e-8 [경미]
- 위치: `fixtures/s2/example/tests/boot.hbt`. `crates/hbs_plan/src/fixtures/stage2.rs`:1404(`runnable_ex_boot_ecu_a`. 이것을 읽는 엔진·시뮬레이터·명령줄 시험이 없다). `docs/design/14-example.md`:315. `docs/interfaces/hbs_sim.md`:734
- 어긴 것: 설계 14장 2(`hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated`는 종료 0), S2-C 결정 23절의 9(그 실행이 0으로 끝나도록 `debugger@1`에 reset 항목을 더한 계약 변경 S2-C4).
- 실패 방식:
  - `boot.hbt`는 `hbs plan`(ex_boot_ecu_a/b)과 `hbs check`로만 시험된다.
  - 엔진(쌍둥이 포트), hbs_simhost 대화록, `hbs.exe`와 실제 `hbs-sim.exe` 어느 쪽으로도 돌리지 않는다. 프로세스 시험이 돌리는 것은 다른 파일 `s1_boot.hbt`다(묶은 쪽이 확인함).
  - 그래서 다음이 설계가 말한 종료 0을 내는지 보는 것이 없다.
    - 파일 setup 안의 destructive `probe.load` 앞 신원 읽기(경로 file/setup)
    - `probe.reset mode=halt`의 쌍둥이 규칙
    - 창 안의 `uart.line`과 `main.current for 200 ms`
    - 둘째 테스트의 `wait until`
  - 기대: 설계 14장의 시뮬레이션 실행을 끝에서 끝으로 돌리는 시험.

e2e-9 [경미]
- 위치: `docs/interfaces/hbs_engine.md`:956, 959. `docs/interfaces/hbs_files.md`:623. `crates/hbs_files/src/digests.rs`:60(`run_input_digest`)
- 어긴 것: 계약 문서가 코드와 이웃 계약과 같은 것을 말해야 한다(`hbs_cli.md` 11.3, 20.19의 13). AGENTS 10절(쓰지 않는 코드를 남기지 않는다).
- 실패 방식:
  - `hbs_engine.md` 16.29 표는 "C7 동안 제품 길의 열기는 그룹(정격)을 비운다"를 지금의 동작처럼 적는다. 그러나 S2-N16b 뒤에는 `reply::opened`가 둘을 채운다.
  - `hbs_files.md` 29는 S2-N16b가 `run_input_digest`를 없앤다고 적는다. 그러나 함수는 제품 코드에 남았고, hbs_files 자기 시험만 그것을 부른다.
  - 기대: 문서가 지금의 동작을 말하고, 쓰지 않는 제품 함수가 없다.

(e2e-2는 honesty-1에, e2e-3은 honesty-2에, e2e-6은 arch-4에, e2e-7은 safety-3에 합쳤다.)

### 본 것
- 규칙 문서: AGENTS.md 전체(n4 = D:\hbstudio 사본과 같음), `quality-rules.md`의 해당 규칙(ER-6, ST-3, RS-5 등), `ux.md` 3절 전체, `requirements.md`의 ACC-2.1~2.12 행과 관련 요구 행
- coord 문서: S2-C decisions 1~52절 전체, S2-CG decisions 1~9, 21, 27~32절, S2-END inventory 전체
- 계약 문서:
  - `hbs_cli.md` 3~8절, 20절(20.1~20.19), 21.3~21.11
  - `hbs_plan.md` 5~7절, 15절의 68~73
  - `hbs_engine.md` 3절 머리, 10절, 16.2, 16.11 일부, 16.18, 16.20~16.24, 16.29 표
  - `hbs_record.md` 4.5, 6~7절, 14절의 41~53, 16.5
  - `hbs_sim.md` 18~20절, `hbs_files.md` 29절 머리, `hbs_workspace.md`의 27.32·27.40 관련 줄, ADR 0028 일부
- 설계: 6.7, 12장 2단계, 14장 예제
- 기준 파일:
  - fixtures/README.md, fixtures/s2의 목록
  - s2_flash(.hbt, .plan, .transcript, .run.jsonl), s3_cycle(.hbt, .plan), pair(.plan, 두 .hbt, 머리), demo_fan(.hbt, 팩 명령, .plan, 매니페스트)
  - ecu_a/ecu_b 프로필, ecu_a.sim.toml, desk3 벤치, acme.relay8 팩, boot.hbt
  - 여덟 기준 기록의 줄 수·역할·입력 종류·끝 상태를 스크립트로 요약해 문서 16.5 표와 대조했다.
- 코드:
  - hbs_cli: run.rs(흐름), session.rs(roles_to_open, abort, finish), link.rs(served, unanswered, 그 단위 시험), output.rs, text.rs(엔진 오류 글)
  - hbs_cli 시험: tests/streams/mod.rs, tests/scenarios/real.rs, tests/check/acceptance.rs, tests/headers/refusals.rs 일부, tests/results 일부
  - hbs_engine: src/fit.rs(fit, bind_identity), tests/stage_two의 선택·건너뜀 시험
  - hbs_plan: src/preflight.rs(쌍둥이 항목 요구), expand.rs(import 진단)
  - hbs_catalog/src/model.rs(계약 24 멤버), packs/std/types의 timing·confirmed_by 선언
  - hbs_files/src/input.rs, digests.rs. hbs_workspace/src/derived.rs, beside.rs
  - 계약 24 새 멤버의 소비자를 grep으로 훑었다.

### 보지 못한 것
- cargo, gate, 프로그램을 돌리지 않았고, 다이제스트를 다시 셈하지 않았다.
- 대화록과 기록의 바이트를 줄마다 계약 표와 대조한 것은 s2_flash 하나다. 나머지는 줄 수, 머리, 끝 상태만 보았다.
- grep으로 닿는 곳만 본 계약: `hbs_wire.md`, `hbs_catalog.md`, `hbs_bench.md`, `hbs_run_store.md`, `hbs_rpc.md`, `hbs_script.md`
- 줄마다 코드와 대조하지 않은 읽기 표: `hbs_sim.md` H36~H41, `hbs_record.md` 19.3, `hbs_engine.md` 16.25~16.33
- 읽지 않은 코드: hbs_sim 세계와 쌍둥이 규칙의 본문, hbs_engine의 판정(judge, walk, stream), hbs_wire 코덱, hbs_simhost 본문
- G 차선과 ACC-2.7, 2.10, 2.11, 2.12의 시험은 보지 않았다.
- 계약 24 멤버의 "조용히 버림" 점검은 소비자 grep과 16.29 표 대조까지다. 새 쌍둥이 꼴(tables, later, put)은 본문까지 따라가지 않았다.
- ValueType::Unit 쌍둥이 인수 거부의 hbs_sim 코드와 저장 구현 둘의 통합은 보지 않았다.

## 렌즈: private

### 경미

private-1 [경미]
- 위치: `crates/hbs_files/tests/places/mod.rs`:40(`assert_ne!(roaming, local);`). 같은 파일 1~5행의 모듈 주석은 "no path of this PC is written into a value or a message here (AGENTS 4)"라고 적는다. S2-C4(6ccb9a2)가 썼다.
- 어긴 것: AGENTS 4절(커밋하는 글, 보고서 포함에 사용자 경로와 이름을 넣지 않는다), quality-rules FX-1, 이 파일 머리 주석의 약속. 같은 일을 하는 `hbs_workspace/tests/places/mod.rs`는 실제 경로를 보는 단언마다 고정 메시지를 쓴다(그 파일 5~7행).
- 실패 방식:
  - 이 시험은 이 PC의 실제 known folder를 읽는다(`app_places(..).folders`).
  - 로밍 known folder와 로컬 known folder가 같은 폴더로 풀리는 PC라면(정책으로 둘이 한 자리로 돌려진 경우 등) `assert_ne!`가 실패한다.
  - 그러면 panic 글에 `left`/`right`로 두 실제 경로(`C:\Users\<사용자 이름>\...\hbstudio`)가 그대로 찍힌다.
  - 이 글은 cargo와 gate의 출력에 남고, 에이전트가 report.md에 붙이는 gate 출력에도 들어갈 수 있다.
  - 기대: 실제 경로를 보는 단언은 경로를 찍지 않는 고정 메시지로 실패한다.

### 본 것
- 규칙 문서:
  - D:\hbstudio-wt\n4(HEAD 1b1b651 확인)의 AGENTS.md 전부(main 사본과 같음)
  - `quality-rules.md` 전부(특히 ST, FB, FX-1~7, LC-1~6, NM-1·3)
  - `dependencies.md` 전부와 그 2단계 diff, tools/policy/names.json, `ux.md` 3절
- coord 문서: S2-END inventory 전부(1·2·4·5절). S2-C와 S2-CG decisions는 private, 라이선스, NOTICE, ledger, windows, 글꼴, known folder 주제로 grep해 해당 문단을 읽었다.
- diff 훑기: `git diff --stat f75f328..1b1b651` 전체(1156파일)를 보고, 바뀐 파일 1155개를 패턴으로 훑었다.
  - 문서용 범위 밖 IPv4: 버전 문자열만 나왔다.
  - COM과 tty 포트, USB VID:PID와 시리얼: 전부 FFFF와 EXAMPLE000x다.
  - 이메일과 URL: Zed, Lucide, 공개 문서 링크만 나왔다.
  - 드라이브 경로: 지어낸 값이거나 문서화된 D:\hbstudio-wt 자리다.
  - 사용자 프로필 경로, 계정 이름, credential 낱말: 없다.
- 바이너리 변경 둘(`fixtures/s2/example/build/ecu_{a,b}/app.elf`)은 손으로 만든 100바이트 ELF다.
- 의존성:
  - Cargo.lock과 매니페스트 diff에 새 외부 패키지가 없다.
  - serde/serde_json은 hbs_shell과 hbs_workspace(ledger에 있음), proptest는 hbs_files dev, windows는 hbs_files 대상 의존(S2-CG 결정이 허용)이다.
  - deny.toml, tools, ops, legacy는 2단계에 바뀌지 않았다(tools/policy의 wire 목록 둘만).
- 출처와 라이선스:
  - `crates/hbs_ui/NOTICE.md` 전부와 그 diff, `crates/hbs_shell/NOTICE.md`
  - 2단계에 새로 생긴 G 차선 파일 가운데 gpui 요소 API를 쓰는 파일의 머리 출처 줄
  - GPL Zed 크레이트 식별자 훑기: 1단계부터 있던 EditorElement 이름 하나만 나왔다.
  - S2-CGa2는 MIT인 one.json에서 syntax 색 여섯을 가져왔고, NOTICE에 적었다.
- names.json의 모든 항목과 변형 철자를 legacy 밖에서 찾았다. 없다.
- fixtures/s2의 프로필·벤치·팩·모델·hbstudio.toml, 기록과 대화록 머리(경로는 `*`로 가려짐), digests, fixtures/README.md diff, packs/std/pack.toml, ADR 0028~0030, docs/process/workflow.md diff, hbs_files와 hbs_workspace의 places 구현과 시험, hbs_view_source measure 예의 출력과 쓰는 자리

### 보지 못한 것
- 22만 줄이 넘는 diff를 줄마다 읽지는 않았다. 렌즈에 닿는 곳만 패턴 훑기와 표본 읽기로 보았다.
- docs/interfaces의 새 계약 문서(약 1.4만 줄)는 private 값 패턴으로만 훑었다.
- gate(scans, dependencies/cargo-deny)는 돌리지 않았다. 그래서 Windows 그래프의 라이선스는 lock diff에 새 외부 패키지가 없다는 것으로만 판단했다.
- NOTICE의 주장(theme 토큰 111개, SVG SHA-256)은 파일과 대조하지 않았다.
- Zed upstream 소스는 정책상 열 수 없어, 고쳐 쓴 코드와 원본을 견주지 않았다.
- 결정 파일 두 개는 주제 grep으로만 읽었다. coord의 report.md와 review.md는 보지 않았다.
- 시험이 실행 중에 찍는 출력은 돌려 보지 않았다.

## 렌즈: ui

### 주요

ui-2 [주요 | 검증 주요·경미 | 검증이 낮춘 쪽: 경미]
- 위치:
  - `crates/hbs_view_source/src/view.rs`:879-882(요청 때만 포커스를 봄), 912-970(`completions`가 포커스를 보지 않고 `set_menu`를 부름)
  - `crates/hbs_ui/src/editor/mod.rs`:1381-1414(`set_menu`는 포커스 없는 편집기에도 메뉴를 놓음), 1009-1017과 1439-1444(blur는 있는 메뉴만 닫음)
  - 시험 `crates/hbs_view_source/tests/part2/completion.rs`:133-153
- 어긴 것: S2-CG 결정 17절 (c) "the owner answers a completion request only while the editor has focus", `hbs_view_source.md` 9.5의 1 "포커스 없는 편집기에 메뉴가 뜨지 않게 한다", TS-1(그 시험이 이 갈래를 잡지 못한다). inventory 2절의 "키트 수준 가드" 항목이다.
- 실패 방식:
  - 편집기에 포커스가 있을 때 글자를 치면 `CompletionRequested { typed: true }`가 나간다. 뷰는 `Analysis::complete`를 부르고 `asked`를 기억한다.
  - 목록은 언제나 백그라운드에서 만들어져 사건으로 온다(analysis.rs:1075-1090).
  - 그 전에 사용자가 `ctrl-p`를 누르거나 탐색이나 개요를 누르면 편집기가 blur된다. 키트는 열린 메뉴만 닫는데, 아직 메뉴가 없으므로 사건도 내지 않는다. 뷰는 `asked`를 지우지 않는다.
  - 늦게 온 `AnalysisEvent::Completions`는 요청, 판, 레지스트리 세대, 위젯 세대 검사만 지나면 `set_menu(..., Some(menu))`가 된다.
  - 그래서 포커스 없는 편집기 위에 완성 메뉴가 뜬다. 키는 다른 곳으로 가고, 메뉴는 다음 선택 변경까지 남는다.
  - 있는 시험 `an_unfocused_editor_gets_no_menu_for_a_typed_request`는 요청 때 이미 포커스가 없는 경우만 본다. "요청, 포커스 이동, 답"의 차례는 아무 시험도 보지 않는다.
  - 기대: 포커스 없는 편집기에는 메뉴가 뜨지 않는다.
- 검증:
  - 검증 1 (real=true, 주요):
    - 답과 요청 사이에는 언제나 틈이 있다. blur는 `asked`를 지우지 않고, 세대도 바꾸지 않는다.
    - `menu_view::menu`(menu_view.rs:29-41)도 포커스를 보지 않는다.
    - 결정 30절은 이 경쟁을 다루지 않았다. 키트 수준 가드는 inventory 2절에 있다.
    - 9.5의 1은 검사를 요청 때로 정하고, 9.5의 2에는 포커스 조건이 없다. 그래서 코드는 계약의 글자대로 하지만, 계약이 적은 목적과 결정 17절 (c)는 지키지 못한다.
  - 검증 2 (real=true, 경미):
    - 실패는 실제로 일어난다. 그러나 계약 위반이 아니다. 9.5의 1과 2를 글자대로 따르고, 28.6의 "포커스 잃음"은 blur 사건 때 닫으라는 규칙이며 mod.rs:1015가 지킨다.
    - 결정 17절은 일반 보장을 "candidate for the stage-wide review"로 따로 남겼다.
    - 시험은 자기가 이름 붙인 변이를 잡는다. 계약이 정하지 않은 동작에 시험이 없는 것은 TS-1이 아니다.
    - 영향은 작다. 메뉴는 보이고, 밖을 누르면 닫힌다.
- 갈린 것: 하나는 계약 목적의 위반으로 주요, 하나는 계약의 틈으로 경미다. "계약의 문제" 18과 같은 자리다.

ui-3 (+arch-3) [주요 | ui-3 검증 주요·경미. arch-3은 경미(검증 없음) | 검증이 낮춘 쪽: 경미]
- 위치:
  - `crates/hbs_view_source/src/outline.rs`:482-503(`show`), 164-190(`OutlineSource::new`: 행마다 `format!`한 id와 `parents` 표), 489-495(줄 표 `HashMap`), 90-102(`outline_rows`: 제목마다 `to_string`)
  - 분석의 `Updated` 때마다 전경의 `analysis_event`(415-417)와 `follow`에서 불린다.
- 어긴 것: `hbs_view_source.md` 9.7의 4 "원천은 분석이 올 때 짓고(작다. 문서 크기에 비례하지 않는 일만 전경에서)"와 9.10의 보장, PF-3(1 ms를 넘는 일은 백그라운드), AGENTS 11절, `hbs_ui.md` 46.18 호출자의 의무(많은 행은 행과 두 표를 백그라운드에서 만들고, 앞 원천의 손잡이는 백그라운드에서 놓는다). 같은 꼴의 탐색 뷰는 S2-CG 결정 8절과 10절(OD-46 (b))에 따라 이 일을 백그라운드로 옮겼다.
- 실패 방식:
  - 개요 항목은 `test`, `step`, `setup`, `teardown`, `group` 줄마다 하나이고, TOML은 표마다 하나다.
  - 항목 수는 `hbs_script::outline`에 상한이 없어 문서 크기에 비례한다. `DOCUMENT_MAX_BYTES`(2 MiB) 안에서 수만 개가 될 수 있다.
  - 문서를 고칠 때마다 분석이 발행되면(디바운스 없음), 개요 패널은 전경에서 다음을 한다.
    - 항목마다 제목을 `String`으로 복제한다.
    - 식별 `format!("{prefix}{index}")`를 만든다.
    - 부모 표를 짓고, 줄 표 HashMap을 채운다.
    - 앞 `OutlineSource`(행마다 SharedString 할당)를 `Rc`라서 전경에서 놓는다.
  - 셸이 시작할 때 모든 패널을 지으므로(shell.rs:226-231), 이 일은 패널이 보이지 않을 때도 일어난다.
  - 그런 문서에서는 타자 한 번 뒤 분석이 올 때마다 전경이 수 ms 이상 멈출 것으로 본다. 5만 행 원천의 해제만 2.5~4.9 ms다(`hbs_ui.md` 46.18의 측정).
  - 기대: 문서 크기에 비례하는 일은 전경에 없고, 앞 원천은 전경에서 풀리지 않는다.
- 검증:
  - ui-3 검증 1 (real=true, 주요):
    - 길을 끝까지 따라갔다. `Tree::set_source`(tree.rs:311)가 마지막 Rc를 놓는다. 패널은 셸 시작 때 지어진다. `MAX_DEPTH`는 깊이만 막는다.
    - 탐색(view.rs:291, 306, 500)과 원문 뷰의 장식(view.rs:773)은 백그라운드에서 한다.
    - 결정 30절이 받아들인 9.14 읽기 9는 "언제 짓는가"이지 "전경에서 항목 수에 비례하는 비용으로"가 아니다.
    - 계약의 "작다"는 결정이 아니라 거짓 전제다. outline.rs:482-483의 주석도 그렇다.
  - ui-3 검증 2 (real=true, 경미):
    - 메커니즘은 맞다. 그러나 구체 계약 9.7의 4가 이 구현을 시킨다.
    - 46.18의 의무는 "많은 행(탐색 화면의 5만 행)"이라는 조건이 붙어 있다. 실제 .hbt와 TOML 개요는 수십~수백 항목이다.
    - 지적이 든 "약 20 ms"는 키트 트리의 일괄 검사(set_rows)였다. 원천 설계가 그것을 없앴으므로 같은 일이 아니다.
    - 병적인 파일에서만 닿는 성능 문제이고, 계약의 문제다.
- 갈린 것: 하나는 주요(계약 9.7의 4·9.10과 PF-3 위반), 하나는 경미(계약대로 한 것이고 전제가 틀린 계약의 문제)다. "계약의 문제" 13과 같은 자리다.

ui-4 [주요 | 검증 주요·주요]
- 위치: `crates/hbstudio/src/assembly_tabs.rs`:333-350(`save_failed`의 `close_after_save` 갈래), 440-468(`tab_closed`, `close_document`의 `CloseError::Saving`)
- 어긴 것: quality-rules ER-7(저장이 실패하면 원인을 보인다), ER-4(오류를 삼키지 않는다), `hbstudio.md` 49.5의 3(SaveFailed의 원인은 스냅샷에 남아 문서 항목이 보인다).
- 실패 방식:
  - 저장이 도는 동안 문서는 아직 `저장 안 됨`이다(documents.rs:297-301은 `saving`만 세움).
  - 사용자가 `ctrl-s` 뒤 바로 `ctrl-w`를 누르고, 확인에서 `저장 안 함`을 고른다. 탭은 곧 지워지고 문서는 `close_after_save`에 들어간다(49.19의 읽기 8).
  - 그 저장이 실패한다고 하자(다른 프로그램이 파일을 잠금, 디스크가 참, 또는 ChangedOnDisk).
    - `save_failed`는 `tab_of`가 None이라 `report`를 건너뛴다. `mark_dirty`도 탭이 없어 돌아간다.
    - 문서를 닫고, `ChangedOnDisk` 물음 앞에서 돌아간다.
  - 알림이 없다. 원인이 실린 스냅샷도 사라지고, 문서 상태 항목(status.rs:162-164)은 활성 탭만 본다.
  - 사용자는 자기 `ctrl-s`가 실패했고 그 내용이 디스크에 없다는 것을 알 길이 없다.
  - `tests/start/close.rs`:139-185는 저장 중 닫기의 성공 길만 본다.
  - 기대: 실패한 저장은 원인과 함께 알림으로 보인다.
- 검증:
  - 검증 1 (real=true, 주요):
    - 길을 확인했다. crates/hbstudio/src에 다른 `SaveFailed` 처리는 없다.
    - 결정 26절이 받아들인 읽기 8은 "언제 닫는가"만 정한다. 그 저장이 실패할 때 무엇을 보이는지는 결정도 계약도 말하지 않는다.
    - inventory의 "저장 실패의 둘째 원인"은 다른 일이고, 닫혔다.
    - 끝낼 때의 경우는 49.6의 2.2와 읽기 12가 허용하므로 결함으로 보기 어렵다.
  - 검증 2 (real=true, 주요):
    - `Documents::save_with`가 `background_spawn`으로 쓰므로 닿는 길이다. 창은 좁지만 실재한다.
    - `저장 안 함`의 동의와 원자적 쓰기 때문에 데이터 손실은 아니다. 남는 것은 명시적 `ctrl-s` 요청의 실패를 삼키는 것이다.
    - 끝낼 때의 절반은 49.6 2.1~2.4와 읽기 12대로이므로 뺀다.
- 갈린 것: 없다. 끝낼 때의 절반은 둘 다 뺐다("뺀 것").

### 경미

ui-5 [경미]
- 위치: `crates/hbs_shell/src/shell_finder.rs`:401-421(`reset_finder`가 조합 중이면 아무것도 하지 않음), 291-305(`answer_finder`는 pending이면 답하지 않음)
- 어긴 것: `hbs_shell.md` 48.4의 2(목록이 pending이면 `찾는 중`), AGENTS 2절 4와 6(낡은 것을 현재처럼 보이지 않는다).
- 실패 방식:
  - 파일 찾기가 앞 세대의 행을 보이고 있다. 사용자가 검색 칸에서 한글을 조합하는 동안 다시 훑기가 시작된다(예: 새 문서의 첫 `Saved`가 훑기를 부름).
  - `set_finder_items(pending: true)`가 picker 교체를 뒤로 미룬다. 미룬 `reset_finder`는 조합 중이라 그냥 돌아간다.
  - 주석은 "조합의 확정이 질의를 바꾸니 그때 `찾는 중`이 된다"고 한다. 그러나 조합이 값을 바꾸지 않고 끝나면(IME에서 Esc로 조합 취소, 조합한 음절을 지움) `QueryChanged`가 오지 않는다.
  - 그러면 새 목록이 올 때까지 앞 세대의 행이 `찾는 중` 없이, 고를 수 있는 행으로 남는다.
  - 기대: 목록이 pending인 동안은 `찾는 중`이다. tests-2는 같은 조건에 시험이 없다는 결함이다.

(ui-1은 honesty-3에, ui-6은 arch-4에, ui-7은 tests-1에 합쳤다.)

### 본 것
- 문서:
  - worktree의 AGENTS.md 전체, `quality-rules.md` 전체, `ux.md` 3절과 11절
  - S2-END inventory 전체, S2-CG decisions 1~32절 전체, S2-C decisions(한도와 입력 관련 낱말로 훑음)
  - 계약: `hbs_ui.md` 46.18(트리 원천과 호출자의 의무), TextInput과 Picker 사건 표, `hbs_view_source.md` 9.4·9.5·9.7, `hbs_view_settings.md` 49.15의 16, `hbstudio.md` 49.5·49.6·49.19의 읽기 1~18과 2부 알림 수준 줄
- 2단계 G 차선 코드:
  - hbstudio: text.rs, notices.rs, status.rs, items.rs, lib.rs, main.rs, inputs.rs, commands.rs, commands_part2.rs, assembly_window.rs, assembly_finder.rs, assembly_commands.rs, assembly_tabs.rs, assembly_quit.rs, assembly_register.rs의 Look과 WindowParts, assembly.rs의 in_main_window
  - hbs_view_source: lib.rs, view.rs 전체, strip.rs, tables.rs, notice.rs, language.rs, outline.rs 전체, host.rs
  - hbs_view_explorer: view.rs 전체, strings.rs, rows.rs의 행 짓기와 거르기
  - hbs_view_settings: view.rs의 사건 처리·send/ask/answered·place·prepare·render·status, text.rs와 prepare.rs 전체
  - hbs_shell: shell_finder.rs 비시험부 전체, shell_palette.rs(목록, offer, command_key, shell_command), shell_window.rs, shell_prompt.rs, notice.rs, command.rs의 OneLine, keymap.rs와 shell.rs의 차이
  - hbs_ui: text_input.rs의 사건과 그리기 실패 처리, editor/mod.rs의 set_menu·blur·메뉴 키·history 처리, menu_view.rs 머리, decorations.rs 머리, held.rs의 step, tree.rs의 TreeError 글, appearance.rs, NOTICE.md 차이, 예제와 시험의 allow 이유
  - hbs_workspace: analysis.rs의 서비스 본문(590~1091), schedule.rs, project.rs의 서비스 본문, registry.rs의 build와 read_project_file, scan.rs의 list와 링크 규칙 시험, index.rs의 IndexTable, documents.rs의 save_with/reload/close, settings.rs와 disk.rs의 compare
- 그 밖:
  - hbs_text의 Exhausted(u64), hbs_files의 read_input과 MANIFEST_BYTES_MAX
  - 시험은 hbs_view_source/tests/part2/completion.rs의 포커스 시험과, hbstudio 시험의 글꼴과 테마 모드 grep만 보았다.
  - G 크레이트 전체에서 allow, dead_code, 삼킨 Result(`let _`, `.ok()`, `=> {}`)를 grep으로 훑었다.

### 보지 못한 것
- cargo, gate, 프로그램은 돌리지 않았다. 실패 방식은 코드를 읽고 추론한 것이다.
- 깊이 읽지 않은 코드:
  - hbs_ui: tree.rs 본문, editor/element.rs의 그리기 경로 전체, editor/completion.rs, layout.rs, strip.rs 본문, theme.rs, tabs.rs의 차이, fixtures, 갤러리 예제 본문
  - hbs_shell: layout_text.rs, shell_tabs.rs의 대부분, finder.rs, fixtures
  - hbs_workspace: settings.rs의 대부분, ui_state.rs, derived.rs, beside.rs, completion.rs, text_layer.rs(toml_outline 말고), navigator.rs, context.rs, folders.rs, version.rs, disk.rs의 열기와 쓰기, fixtures
  - hbs_view_settings: frame.rs, items.rs, keymap.rs. hbs_view_explorer: source.rs
  - hbs_view_source: find.rs, source.rs, services.rs, examples/measure
  - hbstudio: assembly.rs 본문과 시작 차례, assembly_register.rs의 등록 대부분
- G 크레이트의 시험 파일은 두 곳만 보았다.
- 쓰지 않는 공개 항목은 컴파일러 없이 확인하지 못했다.
- 판단하지 못한 것: TOML 개요에서 깊이가 뛰는 행이 나올 수 있는지, 그때 `OutlineEvent::Refused`가 분석마다 되풀이되는지.
- 실제 창의 모습은 소유자 확인 몫이다.

## 계약의 문제

결정 쪽:
1. **7.1절이 넓혀지지 않았다** (honesty-1).
   - `hbs_cli.md` 7.1절은 1단계 표 그대로다. 계약 29c가 RunResult·TestResult에 더한 멤버를 결과 줄이 어떻게 보이는지 적지 않았다.
   - 그런데 같은 계약 6.2절은 "정리 실패는 결과 줄에 보인다"고 약속한다. 설계 6.7절과 계획 S3(`part-proto.md`:149)는 "파일 준비 실패"를 말한다.
   - 3단계 결과 계약(결정 41절의 2)은 FileResult가 판정 줄을 지닐지의 일이고, 이 표시와는 다르다.
2. **모르는 갈래의 글이 한 꼴을 따르지 않는다** (honesty).
   - `ux.md` 3절의 한 꼴은 `이 버전이 모르는 값 {철자}`(FB-2: 원문 값을 함께 보인다)다.
   - `hbs_cli.md` 1152행 `hbs: 이 판이 모르는 레지스트리 문제가 있다`와 367행 ` (이 판이 모르는 데이터)`는 철자를 싣지 않고 "이 판이"라고 쓴다.
   - 이 빌드에서는 닿지 않는 갈래다.
3. **진단의 수에 판정 낱말을 쓴다** (honesty). `hbs_cli.md` 8.2절 `Decode`(418행)와 19.8절(866행)의 `(오류 진단 <n>개, 위에 적었다)`는 심각도 error의 진단 수에 판정 낱말 `오류`를 쓴다. `ux.md` 3절(ADR 0028, OD-40)은 진단 축 낱말을 `문제`로 둔다.
4. **빈 선택에 까닭을 말하는 줄이 없다** (honesty).
   - `hbs_cli.md` 20.7절 9행: 선택(`--test`, `--tag`)이 아무 테스트도 고르지 않은 `hbs run`은 종료 3인데, 그 까닭을 말하는 줄이 없다.
   - 그래서 제목을 잘못 쓴 `--test`가 조용히 "돈 테스트 없음"이 된다(정직성 규칙 6).
   - 계획에 테스트가 없을 때는 8.5절의 "테스트가 없다" 줄이 있는 것과 다르다.
5. **알 수 없는 형식의 이미지를 원시 이진으로 읽는다** (honesty).
   - `hbs_files.md` 22절(부록 B 규칙): ELF도 Intel HEX도 아닌 내용은 `base`가 있으면 모두 원시 이진 파일로 읽는다.
   - 그래서 S-record 같은 형식이 거부되지 않고 구간 하나가 된다. 설계 7장 "읽지 못하는 형식은 거부한다", HB-21과 어긋날 수 있다.
   - 3단계에서 굽기의 영역 검사가 이 구간을 믿기 전에 다시 볼 것.
6. **링크한 팩 폴더가 아무 줄도 남기지 않는다** (honesty, 판정을 다시 볼 것).
   - `hbs_files.md` 31절의 읽기 3(결정 32절이 받아들임): 팩 자리의 심볼릭 링크와 junction은 문제 없이 건너뛴다.
   - 따라가지 않는 것은 맞다. 그러나 링크한 팩 폴더가 있다는 사실이 레지스트리 문제 줄로도 남지 않는다. 그래서 사용자는 타입을 못 찾는다는 진단만 본다(정직성 규칙 2.2. 탐색은 링크를 `링크`로 보인다).
7. **쓰기 너비를 검사하지 않는다** (safety).
   - `hbs_engine.md` 16.11의 5, 16.17, 16.18: `write16/32/64`는 주어진 주소 하나만 영역에 댄다. 그래서 `write64 addr=<영역의 끝 주소>`는 7바이트를 영역 밖에 쓰는데도 지난다(HB-21).
   - 16.18은 이것을 "너비를 선언하는 계약(아직 없다)"으로만 적었다. 맡을 단계가 없고 inventory 5절의 안전 관문 목록에도 없다.
   - 관문 항목으로 이름 붙일 것.
8. **정격 하한의 출처가 없다** (safety).
   - `hbs_bench.md` 21절 754행, `hbs_engine.md` 16.11의 4: 최대에는 `max_from`이 있는데 최소에는 없다.
   - 레일 min 11 V에 정격 min 12 V이면, 11.5 V의 하한 미만 노트는 `limit: rail.vbat.min, bound: 12 V`로 적힌다. 정격이 정한 한계를 프로필 경로로 부르는 것이다(정직성 2절 5).
   - 묶음에 min이 없는 종류(`current`, `min_origin: None`)에서는 정격의 하한 아래 값이 거부도 노트도 없이 지난다(guard.rs:909-920).
   - std 팩에는 정격 min이 없어 지금은 닿지 않는다.
9. **`clear_trip`에 사전 조건이 없다** (safety). `supply@1`의 `clear_trip`(energize, 쌍둥이에서 `output = on`)에는 `requires_fresh`가 없다. 그래서 `on`이 요구하는 설정값 되읽기(HB-15) 없이 출력을 다시 켠다. 결정 25절의 F10은 이 동작을 쌍에만 넣었다.
10. **중단 길과 끝 안전화가 OD-64 역할에 다른 말을 한다** (safety).
    - 안전 계획에 항목이 없는 역할(디버거 `leave`)에도 중단 길은 `device.safe`를 보내고 "끝 상태 … 알 수 없음"을 쓴다(`hbs_cli.md` 6.1 행 14, 21.3).
    - 끝 안전화(`hbs_engine.md` 16.12)는 그런 역할에 어느 끝 상태도 주장하지 않는다.
    - 계약 50에는 OD-64 역할의 줄이 없다.
11. **credit이 거절되면 연결이 살아 있어도 안전화를 하지 않는다** (tests, e2e).
    - 중단 길 4: `device.credit`이 쓰기 전에 거절되면 어떤 까닭이든 `device.safe`를 하나도 보내지 않는다.
    - `refusal()`은 Closed가 아닌 거절(Flow 차선이 차서 QueueFull, 연결은 살아 있음)도 `Why::Transport`로 바꾼다. 그래서 urgent 차선에 제 자리가 있는데도 안전화를 건너뛴다.
    - 2단계 시뮬레이터에서는 V4로 근거가 있다. 그러나 HB-16, HB-18에 비추면 3단계 어댑터로 옮기기 전에 "연결이 끝남"과 "연결은 살아 있는데 차선이 참"을 계약이 나눌 일이다.
    - inventory 5절의 B8은 원격 측정의 넘침만 든다. 안전 관문 목록 후보다.
    - session.rs:1634의 시험 주석은 "Flow 차선이 찬 것은 사건으로 만들 수 없다"고 하지만 hbs_rpc 시험은 그것을 사건으로 만든다. 재생 상대의 "읽지 않고 붙잡기" 같은 수단을 testkit 계약이 줄지도 정할 일이다.
12. **49.15의 16이 거짓 전제 위에 서 있다** (honesty-3).
    - `hbs_view_settings.md` 49.15의 16(결정 25절이 받아들임)은 "`RenderFailed`는 키트가 칸에 스스로 그린다"는 전제에 서 있다. 그러나 키트 코드도 `hbs_ui.md` 274도 그렇게 하지 않는다.
    - `SettingsViewEvent`에 알림 갈래가 없어, 설정 창의 키트 실패에는 계약상 보일 길이 없다.
    - 결정 25절의 4("키트 수준 실패가 알림에 닿을 길")는 단계 끝에도 답이 없다.
13. **개요 원천이 "작다"는 전제가 틀렸다** (ui-3).
    - `hbs_view_source.md` 9.7의 4는 개요의 원천이 "작다"고 적는다. 그러나 항목 수는 문서 크기를 따라 자라고 상한도 없다.
    - 그 문장이 `hbs_ui.md` 46.18의 호출자 의무를 비켜 가게 한다. 백그라운드 짓기와 해제도, 항목 수의 코드 상수 한도도 계약에 없다.
14. **원문 항목 표면 요청에 답이 없다** (arch-1).
    - `hbs_cli.md` 21.9의 2(원문 항목의 글을 주는 표면이 계약 29b에 없음, 주도 세션에 요청)에 답한 결정이 없다.
    - inventory 4절은 묶음 B 동결의 이름 붙인 한계를 셋만 적고 이 항목을 빠뜨렸다.
    - 동결 전에 답하지 않으면 설계 11장 규칙 5와 어긋난 표면이 동결된 묶음에 남는다.
15. **입력 크기 한도가 계약마다 따로다** (arch-4).
    - 매니페스트, 문서, 설정, UI 상태 파일에는 한도가 있다. import, 사슬, 절차, 팩이 나열한 파일, hbstudio.toml, CLI의 테스트 파일에는 없다.
    - 결정 27절의 5가 이 검토로 넘겼으나, 어느 계약(27, 23, 50)이 정할지 정해지지 않았다.
16. **테마 모드를 관찰할 수단이 없다** (tests-1). 키트(`UiAppearance`)와 셸의 기록에 모드가 없고, 조립도 appearance를 내보이지 않는다. 결정 26절이 계약 변경이라 했지만 그 결정이 아직 없다.
17. **조합이 검색어를 바꾸지 않고 끝나는 경우가 없다** (ui-5, tests-2).
    - `hbs_shell.md` 48.19 S2-G4 읽기 1은 "조합이 확정되어 검색어가 바뀌면 찾는 중이 된다"고만 적었다.
    - 조합이 검색어를 바꾸지 않고 끝나는 경우(취소, 같은 글로 확정)를 적지 않았다.
18. **9.5에 답할 때의 포커스 조건이 없다** (ui-2).
    - `hbs_view_source.md` 9.5: 1은 목적을 "포커스 없는 편집기에 메뉴가 뜨지 않게 한다"로 적는다. 그러나 2(목록을 쓰는 조건)에는 포커스 조건이 없다.
    - 명시적 요청은 "포커스와 상관없이 답한다". 그래서 요청 뒤 포커스가 옮겨진 경우와, 다른 영역에서 팔레트로 `편집기: 완성 보이기`·`빠른 수정`을 돌린 경우 모두 포커스 없는 편집기에 메뉴가 선다.
    - 키트 수준 가드나 답할 때의 포커스 조건이 계약에 있어야 한다(결정 17절이 후보로 남김).
19. **탭이 없는 문서의 저장 실패가 보일 자리가 없다** (ui-4).
    - `hbstudio.md` 49.19의 읽기 8(쓰는 중에 닫힌 탭은 저장 뒤 문서를 닫는다)과 49.5의 3(실패는 스냅샷에 남아 문서 항목이 보인다)이 겹친다.
    - 끝내는 차례(49.6의 2.1)도 `저장 안 함` 뒤 도는 저장이 실패한 경우에 무엇을 보일지 정하지 않는다.
20. **설계 14장의 실행이 확인표에 묶이지 않았다** (e2e-8). `requirements.md`의 ACC-2.1~2.12 확인표 칸은 L-10의 일이다. 다만 설계 14장 `boot.hbt`의 시뮬레이션 실행은 어느 ACC 행에도 시험으로 묶이지 않았다.
21. **의존성 대장의 windows 행이 낡았다** (private).
    - `dependencies.md` 1장 windows 행의 "상태" 칸은 사용처로 `hbs_rpc`만 적는다. 그러나 S2-C4 뒤로 `crates/hbs_files/Cargo.toml`에 Windows 대상의 일반 의존 `windows =0.62.2`(Win32_System_Com, Win32_UI_Shell)가 있다.
    - S2-CG 결정은 기능 규칙 문단을 근거로 ledger를 고치지 않았다. 그러나 그 문단은 "도입됨" 상태 칸이 아니다. 1장 머리의 "매니페스트가 이 대장과 다르면 결함이다"로 읽으면 상태 칸이 낡았다.
22. **커밋 메타데이터의 범위가 적혀 있지 않다** (private). FX-1과 AGENTS 4절은 "저장소에 넣지 않는다"를 파일에 대해서만 말한다. 모든 커밋의 author 메타데이터에는 소유자 계정의 이름과 이메일이 실린다. 이것이 규칙 밖인지(원격 push 때 소유자가 정할 일인지)는 어느 문서도 적지 않는다.
23. **FX-5의 주소 검사가 기계로 지켜지지 않는다** (private).
    - FX-5는 COM 포트와 IP를 거부하는 검사를 두라고 한다. 그러나 gate의 private 값 검사가 보는 것은 사용자 프로필 경로와 AppData 경로뿐이다.
    - 그래서 fixtures/README 덧붙임 3의 주소 규칙은 검토로만 지켜진다. 이번 훑기에서 어긋난 것은 없었다.

## 뺀 것
- 검증 둘이 모두 real=false인 지적은 없다.
- 지적 안에서 검증이 반박해 뺀 부분:
  - honesty-1 (c) "자극 미확인이 결과 줄에 없음": fold의 결과에는 `notes`가 없다(fold.rs:28-33의 `LineResult`는 step과 verdict뿐). notes는 기록의 판정 줄에 있고, `stimulus-unconfirmed` 경고가 stderr 7.3 줄로 나온다(결정 39절의 3). honesty-1 검증 둘.
  - honesty-1·e2e-2 (d) "엔진이 해제가 결과 줄에 없음": `hbs_cli.md` 10절 표가 `a_peer_faults`의 줄을 고정하고, 보유는 stderr `left-held` 경고로 보인다. done으로 끝난 엔진의 해제는 실패가 아니고 기록과 fold가 든다. honesty-1 검증 2, e2e-2 검증 2.
  - honesty-3·arch-2의 `TooLarge` 갈래: 이 칸들의 버퍼에는 크기 한도가 없어(`InputBuffer::default`, text_input.rs:150, input_buffer.rs:43·51) 닿지 않는다. arch-2 검증 2.
  - ui-2의 명시적 요청: 다른 영역에서 팔레트로 돌린 완성 요청의 메뉴는 `hbs_view_source.md` 9.5의 1("포커스와 상관없이 답한다")이 허용한다. ui-2 검증 둘. 계약의 문제 18에 남김.
  - ui-4의 끝낼 때: `저장 안 함` 뒤 도는 저장이 실패해도 끝내는 것은 `hbstudio.md` 49.6의 2.1~2.4와 S2-G7 읽기 12대로다. ui-4 검증 둘. 계약의 문제 19에 남김.
  - arch-1의 "멤버가 더해지면 갈라진다": `raw_items`는 `"items"` 키만 찾으므로, 멤버를 더해도 찾기도 원소 수도 바뀌지 않는다. arch-1 검증 1.
- 결함은 남지만 검증이 맞지 않는다고 본 근거:
  - honesty-2·e2e-3의 CHK-5: 명령줄은 A0에서 거부하므로 견줄 진단이 없다.
  - honesty-2의 `ux.md` 3 "돌지 않은 층은 0 대신" 구절: 보이는 것이 0이 아니라 거짓 발견이다.
  - e2e-1의 CHK-3: `[identify]` 조건은 계획의 줄이 아니다.
  - honesty-3·arch-2의 FB-3과 AGENTS 2절 7: 꺼진 조작과 죽은 경로의 규칙이다.
  - ui-2의 `hbs_ui.md` 28.6 위반: 28.6은 blur 때 닫으라는 규칙이고 지켜진다.
  - ui-3의 "탐색의 약 20 ms" 비교: 키트 트리의 일괄 검사였고, 원천을 짓는 일이 아니다.

REVIEW S2-R 1b1b651476855814a31bc20d4e252f6344329e30 blocker=0 major=10 minor=16
