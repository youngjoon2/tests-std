# DOC-ALIGN 보고
- rev: 18 | package: DOC-ALIGN | status: done
- branch: pkg/DOC-ALIGN | commit: 446674cfc0452c418c0e7fd952dab1f2761163b6 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 `D:\hbstudio-wt\coord\packages\DOC-ALIGN\report.md` 쓰기를 막았다. 보고 본문 전체가 여기 있다.)

## 변경 요약

목록의 항목(S1, S2, Q1, Q2, C1~C11)마다 글을 기준 트리(`base` 72ad54dc)의 코드에 맞췄다. 코드, 시험, 매니페스트는 고치지 않았다. 범위의 27개 파일을 고쳤다: 26개를 고치고, 새 파일 하나 `docs/adr/0047-containment-and-orphan-check-at-bench-binding.md`를 더했다.

- 설계 7장의 두 곳을 좁히고 ADR 0047을 썼다. 색인에 한 줄을 더했다.
- 설계 11장의 `hbs_ui` 줄을 키트의 부품 이름으로 고쳤다.
- 요구 ENG-1, UI-9를 고쳤다.
- 계약 문서 열아홉과 대장 둘을 고쳤다.

일은 다섯 손으로 나눴다.
- 이 에이전트: S1, S2, Q1, Q2, C1~C4, C11
- 이 에이전트의 fork 넷: C5·C6, C7과 C8의 앞 다섯, C8의 뒤 여섯, C9·C10

fork가 쓴 글은 이 에이전트가 diff로 모두 다시 읽었다. 시그니처와 사실은 표본을 골라 코드와 다시 견줬다. 그러다 틀린 것 하나를 고쳤다: `ReviewContext::roots`의 반환 타입.

**커밋 해시의 꼴.** "뒤에 바뀜"과 "바로잡음"에 쓴 해시는 모두 main의 first-parent 병합 커밋이다(예: 3단계 병합 `5e0d66c`).
- 기존 문서의 "main `01eb4ec`" 꼴을 따랐다.
- `git log -S`가 처음 주는 것은 꾸러미 가지 안의 커밋이다. 그것을 그 커밋을 들인 first-parent 병합으로 바꿨다.
- 쓴 해시 열둘이 모두 `git rev-list --first-parent 72ad54dc`에 있음을 확인했다.

## 수용 기준별 근거

### 1. 항목마다 고친 자리와 확인한 코드

"한 일" 칸의 낱말은 넷이다.
- **표면 고침**: 문서의 현재 표면을 말하는 자리를 지금 코드대로 고쳤다. 머리, 표면 표, 골격, 2절의 목록, 규범 절이 그런 자리다.
- **뒤에 바뀜**: 이력의 글을 두고 `뒤에 바뀜: …(main <해시>)`을 덧붙였다.
- **바로잡음**: 이력의 글을 두고 `바로잡음: …`을 덧붙였다. 그 글을 쓴 때에도 코드와 달랐던 곳이다(설계 결정 1).
- **새 절**: 그 파일의 다른 머리와 겹치지 않는 절을 더했다.

| 항목 | 고친 문서와 자리 | 확인한 코드의 자리 | 한 일 |
|---|---|---|---|
| S1 | `docs/design/07-engine.md` 「프로세스 모델」 14행과 「장비 소유와 통전 기록부」 106행. 새 ADR 0047. `docs/adr/README.md` 색인 | Job 확인: `crates/hbs_cli/src/bench/execute.rs`의 `bind` 690행 `hbs_rpc::containment()` → 연결마다 `JobCheck` → `SessionConnection::job` → 860행 `ArmingHeader::jobs`. 고아 처리: `bench/mod.rs`의 `before_lock` 112행, 그 안 169행 `OrphanRecovery::at_start`. 부르는 곳: `interactive.rs` 179행(`connect`), `mod.rs` 327행(`probe`), `recovery.rs` 357행(`recover`. `hbs safe`와 엔진의 `Command::Recover`), `execute.rs` 114행(`execute`). `engine_control.rs`의 `engine_at`과 `serve`에는 둘 다 없다. 두 자리는 main `5e0d66c`가 들였다 | 설계의 글을 좁혔다(판단 6). 두 곳이 ADR 0047을 링크한다 |
| S2 | `docs/design/11-modules.md` 35행 `hbs_ui` 줄 | `crates/hbs_ui/src`: `editor::DocumentEditor`, `Picker`, `Table`, `Tree`, `Toggle`, `Modal`, `Menu`, `ComboBox`, `debug_display::StripChart`. `code-map/app.md`의 「키트의 부품」 표와 견줬다 | 표면 고침. 키트에 없는 넷(단위 칸, 팝오버, 진행 표시, 폼 배치)을 뺐다. 메뉴와 콤보 상자를 더하고 부품 이름을 붙였다. 결정 기록은 쓰지 않았다(지시대로) |
| Q1 | `docs/spec/requirements.md` ENG-1(139행) | `crates/hbs_cli/src/main.rs`의 `help`(명령 열하나). `command.rs`의 `parse_args`. `command/stage_args.rs`의 `permit`은 `list`만 받는다 | 표면 고침. `export`, `engine`, `permit list`, `help`(`--help`)를 더했다 |
| Q2 | requirements UI-9(260행) | `crates/hbs_view_welcome/src/lib.rs`: `WelcomeAction::ALL`은 넷이다(`NewProject` 포함). 최근 폴더 목록(`RECENT_HEADING`)은 비어 있으면 그리지 않는다(146행) | 표면 고침 |
| C1 | `docs/interfaces/hbs_cli.md` 6.4절 첫 항목 | `crates/hbs_link/src/session.rs` 328행 `Link::launch` → 348행 `launch_endpoint`, 357행 `Termination::SafeOnEof`. `hbs_cli/src/session.rs` 588행이 그것을 부른다(cwd는 실행 폴더). 옛 `Cooperative`는 S1-15가 넣었고 main `5e0d66c`(S3-N4l)가 바꿨다 | 표면 고침과 뒤에 바뀜. 지금의 사실을 적고 `hbs_link.md` 2절로 링크했다. 1단계의 `Cooperative`는 하위 줄로 남겼다. `Link::launch`의 문서 주석 "cooperative termination"(323~327행)은 코드라서 고치지 않았다 |
| C2 | `docs/interfaces/hbs_record.md` 머리 5행 | `crates/hbs_record/Cargo.toml`: `hbs_script`는 일반 의존, `hbs_catalog`·`hbs_bench`는 선택 의존. `src/export.rs` 7행, `src/lines.rs` 11행이 `hbs_script::parse`를 쓴다 | 표면 고침 |
| C3 | `docs/interfaces/hbs_engine.md` 머리 5행 | `crates/hbs_engine/Cargo.toml`: `hbs_text`는 dev 의존뿐이다. `src`에는 0회, `tests`는 쓴다 | 표면 고침 |
| C4 | `docs/architecture/dependencies.md` 1장 `futures` 행과 "`block_on` 예외" | `crates/hbs_cli/Cargo.toml` 25행 `futures.workspace = true`(기능 없음). `block_on`: `engine_control.rs` 722행, `session.rs` 1103행, `bench/interactive.rs` 41·806행. `crates/hbs_link/Cargo.toml` 33행이 `executor`를 켠다 | 기능 통합의 사실을 적었다. 매니페스트는 그대로다 |
| C5-1 | `docs/interfaces/hbstudio.md` 49.3의 1 | `assembly.rs`의 `Assembly::start`: 키 묶음 여섯. 모델은 작업공간 여섯, `Registries`·`Analysis`, `Assist`, `Station`, `Runs`. 끝에 `MakeSafe` 처리기를 단다 | 표면 고침 |
| C5-2 | hbstudio.md 머리의 의존 | `crates/hbstudio/Cargo.toml`: 일반 `hbs_*` 스물다섯. dev에서 열두 크레이트의 `fixtures`를 켜고 `hbs_plan`은 켜지 않는다. 예제 `studio_measure` | 표면 고침 |
| C5-3 | hbstudio.md 머리의 "하지 않는 일"(하위 줄 셋) | `std::fs::symlink_metadata`: `assembly_assist_review.rs`의 `assess_new`, `assembly_operate.rs`의 `argument_state`, `assembly_operate_act.rs`. `Path::is_dir`·`is_file`: `assembly_operate.rs`. `std::fs::canonicalize`: `assembly_operate_paths.rs` | 표면 고침. 쓰는 자리와 이유를 적었다. `is_dir`과 `is_file`은 보고에 없었지만 트리에 있어 함께 적었다 |
| C5-4 | hbstudio.md 49.1의 둘째 표(조립 행, 새 행 둘, fixture 행). 49.16의 fixture 글과 새 굵은 글 "뒤에 더한 시험 모듈"(표 37줄) | `#[path]` 자식 열일곱과 손자 모듈. `src/fixtures/mod.rs`(part1~4, english). `tests/hbstudio.rs`의 `mod` 마흔셋과 각 `mod.rs`의 머리 주석 | 표면 고침. 파일마다 하는 일은 `code-map/app.md#hbstudio`로 링크했다 |
| C5-5 | hbstudio.md 49.2의 머리 글과 코드 블록 | `lib.rs`의 `pub use`. `inputs.rs`의 `with_engine`, `engine`, `conversation_places`, `ConversationPlaces`, `ConversationPlaceError`. `Models::station`·`runs`·`assist`. `Assembly`의 접근자 열여섯. `commands_part3.rs`, `commands_part4.rs`의 상수. `text.rs`의 `closed_save_failed_text_in`. `notices.rs`의 `Notice`(비공개 `translations`) | 표면 고침 |
| C5-6 | 없음 | `### 49.22 개요 패널`과 `## 49.22 벤치와 DUT 선택, 환영 쪽`이 그대로 있다 | 고치지 않음(판단 3) |
| C5-7 | hbstudio.md 「꾸러미 FX-UI1b (물결 2)」의 4, FX-WIZ2 줄 | `assembly_operate.rs` 652행의 비공개 `fn bench_reason`. `BenchAction::unavailable`의 답을 `Words`로 감쌀 뿐이다 | 뒤에 바뀜(main `15fa57c`, AIC-P) |
| C6-8 | `docs/interfaces/hbs_shell.md` 31행(표면 표), 251행(「접점 4.4의 보장과 대조」), 1186행, 1691행 | `keymap.rs` 66행 `KEYMAP: [..; 18]`, 83행 `ctrl-shift-f12`, 84행 `ctrl-shift-r`. 손 사본 시험 `tests/fixture/mod.rs`의 `the_keymap_equals_its_hand_written_copy` | 31·251행은 표면 고침. 1186·1691행(48.14와 55.8의 보장)은 뒤에 바뀜(main `a216431`, `4863b65`) |
| C6-9 | hbs_shell.md 표면 표 37·39행 | `document_tab.rs` 32행 `unsaved_confirm_message_in`, `window_close.rs` 33행 `close_window_message_in` | 표면 고침 |
| C6-10 | hbs_shell.md 머리의 첫 문단 | `crates/hbs_shell/Cargo.toml`: `serde`(derive), `serde_json`. 쓰는 곳은 `src/layout_text.rs`뿐이다 | 표면 고침 |
| C6-11 | hbs_shell.md 머리의 새 둘째 문단(머리 줄이 아니다) | `shell.rs` 86·88행 `REVIEW_COMMAND`, `SWITCH_FORMAT_COMMAND`. `shell_palette.rs`의 `bound_hint`. 조립 쪽은 `assembly_assist.rs`의 `REVIEW`, `assembly_test_file.rs`의 `SWITCH` | 사실을 적었다. 코드는 그대로다 |
| C7-12 | `docs/interfaces/hbs_ui.md` 「표면과 조합」 표, 그 아래 문단, 「7단계 · 두 언어의 고정 문구와 그린 글 (S7-LANG2)」의 코드 블록과 「창의 언어」 줄 | `crates/hbs_ui/src/appearance.rs`: `UiLanguage`(`labels`, `select`, `label`, 기본 `English`), `UiStyle::language`, `UiAppearance::set_language`, `ui_format!`. `lib.rs` 36행이 다시 내보낸다 | 표면 고침 |
| C7-13 | hbs_ui.md 「5단계 · 디버그 gutter와 모니터 띠」 | `src/debug_display.rs`의 `GutterMark` 여섯과 단위 시험. `Pending`(`…`), `Unavailable`(`×`)의 토큰은 `Token::Hint`다 | 뒤에 바뀜(main `26af609`) |
| C8-source | `docs/interfaces/hbs_view_source.md` 「2. 공개 표면 (행 c1)」의 코드 블록과 절 끝의 줄 셋 | `src/view.rs`(`AuthorLine`, `EventEmitter<AuthorLine>`, `share_selection`), `src/gutter.rs`(`toggle_current_breakpoint`, `breakpoint_rows`), `src/notice.rs`(`SourceNotice::Breakpoint`), 시험 `tests/surface/mod.rs` | 코드 블록은 표면 고침. 절 끝 셋은 뒤에 바뀜(main `4863b65`, `30399e8`, `f49d9bc`) |
| C8-explorer | `docs/interfaces/hbs_view_explorer.md` 「49.2 표면」의 시그니처 넷과 새 줄 「글의 언어」 | `src/strings.rs`, `src/rows.rs`: 첫 인자가 `lang: hbs_ui::UiLanguage`다 | 표면 고침. 언어 인자를 들인 병합 main `fe3a27d`를 적었다 |
| C8-steps | `docs/interfaces/hbs_view_steps.md` 「2. 표면과 소유」 | `src/view.rs` 74행의 `layer`, 425~442행 | 표면 고침 |
| C8-command | `docs/interfaces/hbs_view_command.md` 「2. 공개 표면」 | `src/view.rs`의 `CommandFrame::rows`·`layer`, `CommandTarget::Pending { document, line }`. 시험 `tests/form/state.rs` | 표면 고침 |
| C8-problems | `docs/interfaces/hbs_view_problems.md` 「2. 기록과 위치로 가기」 33행 | `src/rows.rs` 148~155행 `place`: 모든 줄을 ` / `로 잇는다 | 표면 고침 |
| C8-settings | `docs/interfaces/hbs_view_settings.md` 「49.2 표면」 코드 블록과 「49.3 창과 배치」의 4 | `src/view.rs`: `SettingsViewEvent::MakeSafe`, `set_bench_status`, `set_bench_status_style`, `set_safety_unavailable`, `set_safety_drawn`, `TAB_UNKNOWN = 60`. `src/frame.rs`: `SettingsFrame::metrics`. `src/items.rs`: `SettingsItem::name` | 표면 고침 |
| C8-welcome | `docs/interfaces/hbs_view_welcome.md` 「38.4 시작 동작」 첫 문단, FX-UI1b 절의 최근 폴더 항목 | `src/lib.rs`: `WelcomeAction::ALL`, `format!("{name} · {path}")`. 툴팁은 키트 `Button`의 기본, 곧 단추의 글이다 | 38.4는 표면 고침. 단추의 글과 툴팁은 바로잡음이다(그 코드를 들인 main `9d7558b`부터 그렇다). "단추 넷 아래"는 뒤에 바뀜(main `7f231b8`) |
| C8-bench | `docs/interfaces/hbs_view_bench.md` 「AI 조작: 벤치 실행 확인」의 코드 블록과 "시험(AIC-P)" 줄 | `src/run_confirm.rs`: `Option<BenchRunSelection>`, `BenchRunSelection { Test, Tag }`. 시험 `crates/hbstudio/tests/aic_p/bench.rs`의 `an_armed_bench_run_waits_for_the_persons_confirmation`, 대본 `bench-armed.script`, 손 기준 `fixtures/s10/control/bench-armed.operate` | 코드 블록은 표면 고침. 시험 줄은 뒤에 바뀜(main `15fa57c`). 창이 떠 있는 동안 무장이 풀리는 차례는 그 시험이 보지 않는다는 것도 적었다 |
| C8-dut | `docs/interfaces/hbs_view_dut.md` 「38.3 문서와 비교」 | `src/fields.rs`: `ProfileFields::limits`가 부르는 `role_rows` | 표면 고침 |
| C8-run | `docs/interfaces/hbs_view_run.md` FX-START의 "패널의 차례 줄"과 AI 조작 절의 코드 블록 | `src/panel.rs`의 `RunPanel::series_lines`. `RunPanelView`는 트리의 어느 때에도 없었다. `src/lib.rs`의 `OperationStep::Unavailable`, `OperationStart::bench` | 식별자는 그 자리에서 고쳤다(설계 결정 1). 코드 블록은 표면 고침 |
| C8-results | `docs/interfaces/hbs_view_results.md` 33행 | `tests/surface/mod.rs`는 서비스 셋만 본다. 낱말과 아이콘은 `tests/results/`의 `mod.rs`, `bb_fg.rs`, `fx_ui2c.rs`가 본다 | 표면 고침. 시험을 옮긴 병합 main `df6221c`를 적었다. 150행은 틀리지 않아 두었다 |
| C9-26 | `docs/interfaces/hbs_workspace.md` FX-UI1b 절의 **문서 정리** | `src/lib.rs` 165행 `standard_form(text: &hbs_text::TextDocument) -> Result<Vec<hbs_text::Patch>, FormatRefusal>` | 바로잡음(그 함수를 들인 main `9d7558b`부터 그렇다) |
| C9-27 | hbs_workspace.md 27.5의 3 | `context.rs`의 `set`. 부르는 곳: `hbs_view_run`의 `settings.rs`, `launch.rs`. `hbstudio`의 `assembly_selection.rs`, `assembly_welcome.rs`, `assembly.rs`(`leave_other_folder_choices`. 보고에 없던 자리) | 뒤에 바뀜(main `5e0d66c`, `a216431`) |
| C9-28 | hbs_workspace.md 27.9의 「보장」 | `setup_write.rs` 154~157행이 `emit(Changed)` 다음에 `cx.notify()`를 부른다. 이 크레이트에서 `notify(`는 그 한 곳뿐이다 | 뒤에 바뀜(main `a216431`). 새 소절로 링크했다 |
| C9-29 | hbs_workspace.md 끝의 새 절 `## 공개 표면의 나머지`와 소절 일곱 | `documents.rs`, `analysis.rs`, `author.rs`, `unresolved_lines.rs`, `setup_write.rs`, `registry.rs`의 `pub` 항목 | 새 절. 어느 문서에도 없던 것은 시그니처와 뜻을 적었다. 다른 계약에만 있던 열은 마지막 소절의 표가 그 계약의 절로 링크한다. `answer_line`은 그 이름으로 어느 계약에도 없어서 그렇다고 적었다 |
| C10-30 | `docs/interfaces/hbs_assist.md` 「AI 조작」 | `crates/hbs_assist/src/operate.rs` 40~48행. `hbs_wire::operate`에 `CapabilityLevel`, `Evidence`가 없다 | 코드 블록은 표면 고침. 그 아래에 뒤에 바뀜(main `45b9cc5`) |
| C10-31 | `docs/interfaces/hbs_station.md` 「전달과 시간」 | `hbs_view_run/src/launch.rs`의 `station_event`가 `Runs::start_with`와 `Runs::receive`를 부른다. `crates/hbstudio/src`에는 `receive` 호출이 없다 | 표면 고침. 규범 절이고, 글과 코드가 같은 병합으로 들어왔을 때부터 달랐다 |
| C10-32 | hbs_station.md 「생성과 관찰」 | `start_session`을 부르는 곳: `hbs_view_run/src/launch.rs`, `hbs_view_bench/src/setup.rs`, `hbs_view_packs/src/manager.rs`, `hbstudio/src/assembly_bench.rs`(`begin_inspect`, `discover`, `pump_recovery`) | 뒤에 바뀜(main `a216431`) |
| C11 | `docs/architecture/interfaces.md` 3.1절 계약 10 행의 "쓰는 쪽" 칸만 | `[dependencies]`에서 `hbs_rpc`를 쓰는 여덟: `hbs_adapter`, `hbs_agent`, `hbs_cli`, `hbs_control_mcp`, `hbs_engine_client`, `hbs_knowledge_mcp`, `hbs_link`, `hbs_simhost` | 표면 고침. 상태 칸은 그대로다 |

보고의 사실이 트리와 달라서 고치지 않은 항목은 없다.

### 2. 절 제목

- **방법.** 스크립트 `<세션 scratchpad>\DOC-ALIGN\check.py`가 바뀐 파일마다 기준(`git show 72ad54dc:<파일>`)과 작업 트리의 `#`~`####` 머리 목록을 견준다. 코드 울타리 안의 줄은 뺀다. 기준의 목록이 새 목록의 부분열이면 통과다. fork 넷도 자기 파일의 `^#` 줄을 기준과 diff했다.
- **결과.**
  - 27개 파일 모두 잃거나 바뀐 머리가 0이다.
  - 더한 머리는 `hbs_workspace.md`의 여덟이다: `## 공개 표면의 나머지`와 그 아래 `###` 일곱. 파일 안의 다른 머리와 겹치지 않는다.
  - `hbstudio.md`의 49.22 둘은 그대로다.

### 3. 링크와 식별자

**링크.**
- 방법: 같은 스크립트가 바뀐 파일의 모든 상대 링크를 본다. 코드 울타리와 backtick 안의 것은 뺀다. 파일이 있는지 보고, 앵커는 GitHub 규칙으로 대상 파일의 머리에서 지은 값과 견준다.
- 결과: 틀린 링크는 더한 줄에 0, 기존 줄에도 0이다.
- 「…」로 부른 절 이름과 번호는 `sections.py`로 뽑아 머리와 견줬다. 같은 파일에 없다고 나온 것은 모두 다른 문서의 절이다. 하나는 짧게 불렀다: 「4단계 안전 제어」는 `hbs_shell.md`의 `## 4단계 안전 제어 (46·48 확장)`이다.

**식별자.**
- 더한 줄의 backtick 조각 963개를 보았다.
  - 경로꼴은 저장소 뿌리, 문서 폴더, `crates/*/`와 `crates/*/src/`를 기준으로 있는지 보았다.
  - 그 밖의 것은 낱말로 쪼개 `crates/`, `tools/`, `fixtures/`, `conformance/`, `packs/`, `templates/`, `ops/`와 뿌리 `Cargo.toml`의 낱말 집합에서 찾았다.
- 걸린 52개는 모두 확인했다.
  - 커밋 해시: first-parent에 있다.
  - `ctrl-shift-f12`: `keymap.rs` 83행에 있다.
  - `pre-pivot`와 기존 행의 glob.
  - 앞 경로에 상대적인 파일 이름: `Test-Path`로 모두 있음을 확인했다.
  - 문서 이름 `ux.md`, `brief.md`, `fix.md`.
  - 화면 낱말 `잘못된 UTF-8 바이트 위치`: `crates/hbs_workspace/src/analysis.rs` 1843행에 있다.
- 고친 것 하나: `ReviewContext::roots`의 반환은 `Result<ReviewRoots, ReviewIssue>`다. 별칭 `ReviewRoots`는 비공개 모듈에 있어 크레이트 밖에서는 이름으로 쓸 수 없다. 그래서 별칭의 뜻을 주석으로 적었다.
- 옛 어휘: `names.json`의 낱말로 훑어 0건이다. gate의 `scans`와 `format`도 통과했다.

### 4. ADR 0047

- 파일이 있고, 꼴은 `docs/adr/README.md`의 「쓰는 법」을 따랐다: 머리 표(승인, 2026-11-28, 주도 세션, 출처), 맥락, 결정, 근거, 결과, 대체하는 기록.
- 근거는 지시의 판단 6과 2만 썼다. 고르지 않은 안의 그 밖의 이유는 "기록에 없다"로 적었다.
- 색인 표에 0047 줄이 있다.
- 설계 7장의 14행과 106행이 이 기록을 링크한다.

### 5. 핵심 gate

PASS. 최종 트리에서 다시 돌렸고, 통과한 그대로 커밋했다.

## 설계 결정과 이유

1. **이력의 글이 처음부터 틀렸던 곳.** 판단 4가 정한 꼴은 "뒤에 바뀜"과 "현재 표면을 고침" 둘이다. 그런데 이력 절의 글이 그것을 쓴 병합 때에도 코드와 달랐던 곳이 있다. 거기에 "뒤에 바뀜"을 쓰면 사실이 아니게 된다.
   - 꾸러미 절은 원래 글을 두고 `바로잡음: …`을 덧붙였다(welcome, workspace).
   - 트리의 어느 때에도 없던 식별자 `RunPanelView`는 그 자리에서 고쳤다. 남기면 수용 기준 3을 어긴다.
   - 규범 절인 station 「전달과 시간」은 그 자리에서 고쳤다.
2. **해시.** main의 first-parent 병합을 쓴다("변경 요약"을 본다).
3. **S2.** 우리말 이름 뒤 괄호에 키트의 타입 이름을 붙였다. 그래야 코드에서 확인할 수 있다.
4. **S1.** 106행의 차례("고아 어댑터를 끝낸 뒤 '안전 상태로'를 제안한다")는 고치지 않았다. 지시의 범위가 "시작"의 때뿐이기 때문이다. 아래 "남은 것" 3을 본다.
5. **C9-29.** 기존 머리를 건드리지 않으려고 파일 끝의 새 절 하나에 모았다.

## gate 출력

```text
   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

목록 밖이라 고치지 않은 것이다.

1. **같은 "다음 시작"의 글이 남은 곳.** ADR 0047의 결과에 적었다.
   - `docs/design/16-stages-3-to-7.md` 146행과 307~314행(UC-3.10)
   - `docs/interfaces/hbs_rpc.md` 518행
2. **`dependencies.md`의 `futures` 행.** `hbs_driver_std`를 `executor`를 켠 일반 의존으로 적는다. 그런데 `crates/hbs_driver_std/Cargo.toml`에는 `futures`가 없다.
3. **설계 7장 106행의 차례.** 코드의 `before_lock`은 남은 의도를 알리고, `hbs safe --bench <파일>`을 제안하고, 그다음에 `OrphanRecovery::at_start`를 돈다. 글은 고아를 끝낸 뒤 제안한다고 적는다.
4. **`hbs_view_bench.md` 14행.** "조립에 따로 짓던 `bench_reason`은 없다"는 C5-7과 같은 낡은 글이다. C8의 bench 항목에는 없다.
5. **`hbstudio.md` 49.11.1.** "`COMMANDS_WAVE2`는 28개다"라고 적는다. 코드는 29개다. FX-AUTH 병합 `0f3cc0b`가 하나를 더했다.
6. **뷰 계약의 2절 골격에 없는 공개 항목.**
   - `StepsFrame::rows`
   - `ProblemRecord`의 `line_id`
   - `SourceView::set_plan_position`과 `plan_position`(FX-UI1b 절에만 있다)
   - `SettingsItem`의 비공개 필드 `english_label`, `english_note`
7. **`ux.md` 11절의 Tab 차례.** 모르는 키 목록의 자리가 없다. 범위 밖이다.
8. **`StepsFrame::layer`를 직접 보는 시험.** 찾지 못했다. 그 뜻은 코드에서만 적었다.
9. **코드 주석의 어긋남.** 코드라서 고치지 않았다.
   - `hbs_link/src/session.rs` 323~327행의 "cooperative termination"
   - `hbs_shell/src/keymap.rs`의 `KEYMAP` 주석(열여섯까지만 센다)
   - `hbs_workspace/src/context.rs`의 머리 주석
   - `Analysis::author_source`와 `Documents::set_live_breakpoints`의 주석
   - `Registries::state` 위의 주석

**지도 문서의 메모.** 고치지 않았다(DOC-HAND의 몫).
- `docs/spec/functional-spec.md` 1414행(D1)과 1417행(D4): 이 꾸러미로 낡았다.
- `docs/spec/functional-spec.md` 403행: 설계 7장의 옛 글을 옮겼다.
- `docs/architecture/code-map/pure.md` 629행: `hbs_record`의 다름을 적은 메모다. C2로 낡았다.
- `docs/architecture/code-map/app.md` 406행: 11장의 옛 `hbs_ui` 줄을 옮겼다.
- `docs/architecture/code-map/app.md` 203행: `SetupWrite` 예외의 글은 지금 계약과 맞는다. 고칠 것이 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. "남은 것" 1~7을 후속 후보로 둘지 정해 달라. 2와 5는 한 줄씩 고치면 된다.
2. 새 꼴 "바로잡음:"(설계 결정 1)을 받을지 정해 달라. 받지 않으면 welcome과 workspace의 두 곳을 다시 쓴다.

REPORT DOC-ALIGN 446674cfc0452c418c0e7fd952dab1f2761163b6 gate=PASS
