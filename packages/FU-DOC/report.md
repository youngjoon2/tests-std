# FU-DOC 보고
- rev: 19 | package: FU-DOC | status: done
- branch: pkg/FU-DOC | commit: 49072bdd1d5a29105d62341cbc3f43034eeb4735 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더의 `report.md` 쓰기를 막았다("Subagents should return findings as text"). 보고 본문 전체를 여기에 둔다. worktree는 `D:\hbstudio-wt\n2`, 가지 `pkg/FU-DOC`.)

## 변경 요약

커밋 하나(`49072bd`)에 파일 38개(문서 37과 `crates/hbs_ui/NOTICE.md`)를 고쳤다. 코드와 시험은 고치지 않았다. 새 파일은 없다. 기준은 `scope.txt`의 base `2461e1bd`이고 커밋 뒤 작업 트리는 깨끗하다. 절 제목은 하나도 바꾸지 않았다.

1. **깨진 링크 여섯(목표 1).** 대괄호 낱말 앞에 `\`를 붙였다(FU-RUN2가 `hbs_view_bench.md`에 쓴 꼴). GitHub은 `\[`를 글자 `[`로 그리므로 보이는 글은 같고 링크가 아니다.
   - `docs/interfaces/hbs_control_mcp.md` 141행: `\[허용](`허용됨`)`, `\[거부](`거부됨(사람)`)`. 가운데 `[이 대화에서 늘 허용](`늘 허용(이 대화)`: …)`는 목적지 뒤가 제목 꼴이 아니어서 처음부터 링크가 아니라 그대로 두었다.
   - `docs/interfaces/hbs_shell.md` 1609행과 1882행(gate는 1608·1881로 셌다): `\[출발점](OD-12 (a))`.
   - `docs/spec/zed-reference.md` 2267행과 2330행: `\[W](`Z:docs/src/…`)`.
2. **보고들이 넘긴 문서 몫(목표 2).** 아래 표 A.
3. **ADR 0047대로의 "다음 시작"과 "시작할 때"(목표 3).** 아래 표 B. 설계·계약·요구는 이력의 글을 두고 「뒤에 바뀜」이나 「바로잡음」을 덧붙였다. 결정 기록(`docs/adr/`)은 고치지 않았다.
4. **그 밖의 열린 문서 후보(목표 4).** 아래 표 C.
5. **「뒤에 바뀜(꾸러미 X)」의 커밋(목표 5).** 아래 표 D.
6. **이어받기 안내(목표 6).** `docs/process/handover.md`. 아래 「수용 기준별 근거」 3.

## 수용 기준별 근거

### 1. 깨진 링크 여섯과 전체 gate의 `links` 단계

- 고치기 전: 스크립트 `<세션 scratchpad>\FU-DOC\links-check.ps1`(gate의 `tools\lib\links.ps1`을 dot-source해 `Test-MarkdownLinks -All`을 트리의 파일 목록으로 부른다)이 base 트리에서 여섯을 보였다: `docs=140 links=4019 anchors=2032 external=78 errors=6`.
- 고친 뒤 같은 스크립트: `docs=140 links=4044 anchors=2038 external=78 errors=0`.
- 전체 gate(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full -Tree D:\hbstudio-wt\n2`, 보고한 커밋의 트리)의 `links` 단계 줄. 실패 없이 다음 단계로 넘어갔다:

```text
[gate] START links
[gate] Links: every one of 140 Markdown file(s); 4044 relative link(s) checked, 2038 with an anchor; 78 external link(s) not followed (no network)
[gate] START layers
```

  전체 gate의 나머지 단계는 지시의 판단 4대로 보지 않았다. `START layers`(빌드 자리를 쥐기 전, `cargo metadata`)에서 멈췄다. 멈춘 뒤 남은 cargo 프로세스와 빌드 자리는 없었다(남은 cargo는 모두 다른 저장소의 것이다). 로그는 worktree의 `target\fu-doc\full-1.log`.

### 2. 목표 2~5의 항목마다 고친 자리와 확인한 코드

행 번호는 base 트리의 것이다. 코드는 모두 기준 트리(`2461e1bd`)에서 다시 읽었다.

**표 A. 보고들이 넘긴 문서 몫(목표 2)**

| # | 넘긴 것 | 고친 자리 | 확인한 코드 | 한 일 |
|---|---|---|---|---|
| A1 | FU-GA: ux.md 3절 「통로가 닫힘」 행 | `docs/spec/ux.md` 497행 | `crates/hbs_assist/src/operate/link.rs`: `hold`가 `serve`를 `catch_unwind`로 부르고 패닉은 `Report::Stopped` → `ChannelEnd::Io(패닉의 글)`. 스레드를 만들지 못한 끝은 그 전부터 `Io(format!("{error:?}"))`. `crates/hbs_control_mcp/src/host.rs`의 `shut`: 읽는 스레드의 패닉은 `ChannelError::Io("the channel's reader stopped by a panic")`이고 `link.rs`가 `CloseFailed`를 `Io(system_text)`로 넘김. 화면은 `crates/hbs_view_conversation/src/operations.rs` 410행 | 「뒤에 바뀜(FU-GA, main `2dbda47`)」: 패닉의 글. 「바로잡음」: 그 전부터 OS의 글만이 아니었던 두 경우 |
| A2 | FU-GA: 코드 지도의 `hbs_assist` | `docs/architecture/code-map/app.md`의 `hbs_assist` 절: 의존 줄의 「시험만」, 단위 시험 줄, 「시험은 프로세스를 띄우지 않는다」 | `crates/hbs_assist/Cargo.toml`의 dev `hbs_testkit`. `src/operate/link/tests.rs`의 `LIMITS`(60 s / 10 s), `answers_taken_are_written_without_the_tasks_next_turn`의 `supervise`, 새 시험 `a_task_the_executor_drops_closes_its_channel`, `a_panic_of_the_channels_thread_is_the_channels_end_with_its_text`. `crates/hbs_testkit/src/supervisor.rs`의 `supervise`가 같은 시험 실행 파일을 그 시험 하나로 다시 띄움 | 사실대로 고침 |
| A3 | FU-GA: `crates/hbs_ui/NOTICE.md`의 견본 목록 | 85행 | `crates/hbs_ui/examples/gallery/toggle.rs` 머리의 출처 줄(`test_context.rs`, Apache-2.0) | 목록에 `toggle`을 더함 |
| A4 | FU-GA: `hbs_ui.md`의 「견본」 두 곳 | `docs/interfaces/hbs_ui.md` 46.21의 「견본」(여섯 쪽), 28.14의 「견본」 | `examples/gallery/main.rs`의 `ENTRIES`(아홉, 마지막이 `toggle`), `toggle.rs`의 시험 둘 | 둘 다 「뒤에 바뀜(FU-GA, main `2dbda47`)」 |
| A5 | FU-GA: 코드 지도 색인 287행 | `docs/architecture/code-map/README.md` 4.4의 「예」 | 같음 | "그때 고치지 않았다(열린 후속 후보)"를 그 쪽을 더한 커밋으로 고침 |
| A6 | FU-GB: `app.md`의 셸 키와 명령 id(587, 621~622, 627행) | `app.md`의 `hbs_shell` 절: `registry.rs`, `command.rs`, `shell_palette.rs` 행, 키 표 두 줄, 「주의」의 `command_key` 줄과 "셸 소스에 조립의 명령 id" 줄, 시험 목록의 `tests/fu_gb/` | `crates/hbs_shell/src/shell.rs` 1370·1408행(두 키가 `bound_key`), `shell_palette.rs`의 `bound_key`(206행)와 `bound_hint`(558행: 묶음 먼저, 그다음 셸이 정한 id), `command.rs`의 `CommandKey`와 `bound_to`, `registry.rs`의 `DuplicateKey`, `tests/fu_gb/mod.rs`의 시험 다섯 | 사실대로 고침. 1682~1684행 조립 키 표는 맞아서 묶음만 덧붙임 |
| A7 | FU-GB: 색인 267·275행 | `README.md` 4.2(267행) | 위와 `crates/hbstudio/src/assembly_register.rs`의 `shell_key` | 267행을 고침. 275행(4.3)은 `SYSTEM_TEXT`라는 이름만 적고 지금도 맞아 그대로 |
| A8 | FU-GB: 크레이트 항목의 `started_by` 글 | `docs/architecture/code-map/pure.md`의 `hbs_record` `started_by.rs` 행, `app.md`의 `hbs_view_results` `words.rs` 행, `hbstudio`의 `assembly_operate.rs` 행 | `crates/hbs_record/src/started_by.rs`의 `text_in`·`warns`, `crates/hbs_view_results/src/words.rs` 507행, `crates/hbstudio/src/assembly_operate.rs` 208행 `started_by_words`, `crates/hbs_cli/src/export.rs` 177행 `started_by_note_in` | 고침. `io.md`의 `hbs_cli`에는 `started_by_words`를 적은 자리가 없어 고칠 것이 없다 |
| A9 | FU-GB: `hbstudio`의 셸 키, `tests/fu_gb`, `remove_or_leave` | `app.md`의 `hbstudio` 절: `assembly_register.rs` 행과 대표, 시험 칸(모듈 수), `support`, 시험 무리의 「후속 정리」 줄, 「키」 줄, 키맵 표 두 줄 | `assembly_register.rs` 837행 `shell_key`, `tests/hbstudio.rs`의 `mod` 마흔여섯(`fu_gb`, `fu_run2`), `tests/` 아래 `.rs` 141개, `tests/support/mod.rs` 230·243행 | 고침. 수는 「main `2461e1b`에서는」으로 덧붙임 |
| A10 | FU-GB: overview의 셸 문장 | `docs/architecture/overview.md` 3절 보충 | 위와 같음 | 등록한 쪽의 명령 id도 모른다는 문장을 더함 |
| A11 | FU-ENG: `io.md`의 `state_result`(969, 975행) | `io.md`의 `hbs_driver_t32` 절 `lib.rs` 행과 「입구」 | `crates/hbs_driver_t32/src/lib.rs`(공개 함수 없음, `impl From<i32> for DebuggerState`), `tests/states.rs`의 첫 시험, `crates/hbs_transport/src/t32.rs` 194행 `state`와 `status` | 고침 |
| A12 | FU-ENG: `io.md` 1063행(판 3), 1094행(여섯) | `io.md`의 templates 절과 conformance 절 | `fixtures/s4/transport/templates.digests`: 첫 줄 `hbs-conformance-digests 4`, `file|` 28줄, `pack|` 8줄. `conformance/`의 파일 일곱 | 고침 |
| A13 | FU-ENG: 설계 16장 752행 | `docs/design/16-stages-3-to-7.md` 「템플릿(미검증) 묶음」 행 | 위와 같음 | 「뒤에 바뀜(FU-ENG, main `6ca81d7`)」 |
| A14 | FU-RUN: ux.md 3절 「모니터의 머리」 행 | `ux.md` 553행 | `crates/hbs_view_monitor/src/lib.rs` 467~487행 `head`(Station의 열린 연결이 `<n>`이 아니면 `StatusWord::Disconnected`, `Severity::Info`) | 「뒤에 바뀜(FU-RUN, main `db033b9`)」 |
| A15 | FU-RUN: 코드 지도 | `app.md`의 `hbs_station`(모듈 표의 `monitor/words.rs`, 입구), `hbs_view_monitor`(`lib.rs`, `series.rs`, `form.rs` 행과 시험), `hbs_view_run`(`inspection.rs`) | `crates/hbs_station/src/monitor/words.rs`(`reading_text_in`, `verification_level_in`), `crates/hbs_view_monitor/src/series.rs` 110행, `crates/hbs_view_run/src/inspection.rs` 456행 | 고침 |
| A16 | FU-RUN: 설명서 2560행 근처 | `docs/manual/README.md` 2560행과 「지금 판의 한계」 6934행. 같은 문서의 낡은 글 셋도: 2604행(모니터의 머리), 2652행과 6456행(보낼 수 없는 값의 괄호) | `inspection.rs`의 `bench_levels`(실행의 연결의 관찰과 레지스트리), `crates/hbs_view_monitor/src/form.rs` 472행 `unsendable`(창의 언어의 고장 글), `crates/hbs_wire/src/common.rs`의 `message_in`(`쓸 수 없는 값: …`) | 고침. 수준은 팩의 선언이 아니라 이 PC의 적합성 기록이 정한다는 FU-RUN의 사실을 적음 |
| A17 | FU-RUN: 기능 사양서 2절 D2의 근거 | `docs/spec/functional-spec.md` D2 | `hbs_record.md` 20.2절 「이름 붙은 한계 · 실장비 검증 수준(판정 83.1)」. 두 낱말을 부르는 곳이 `crates/hbs_schema/src/language.rs` 밖에 없음. 두 철자의 낱말은 `hbs_station::monitor::verification_level_in` | 근거를 더함. D2의 다른 점은 그대로 남는다 |
| A18 | FU-TOOL: `hbs_rpc.md`의 시험 경로와 MCP 상대 이름(65, 161, 194, 348, 415, 581, 721행) | 그 자리들 | `crates/hbs_rpc/tests/hbs_rpc.rs`(모듈 `contract`, `mcp`, `support`, `transport`), `tests/mcp/mod.rs` 40행 `--exact mcp::peer::entry`, `tests/support/mod.rs` 34행 `support::peer::entry`, `tests/transport/mod.rs`의 `supervised("transport::…")` | 「뒤에 바뀜(FU-TOOL, main `e7fef78`)」. 65행의 것이 이 문서의 옛 경로를 모두 덮는다(348행의 `tests/transport.rs`도) |
| A19 | FU-TOOL: `io.md`의 시험 대상(158, 203, 206행) | `io.md` 공통 절과 `hbs_rpc` 절 | 위와 `tools/policy/layers.json`의 `integrationTests`(`exempt: []`), `src/rpc.rs` 1471행이 `tests/eof_observation`을 `#[path]`로 넣음 | 고침 |
| A20 | FU-TOOL: `app.md`의 testBins와 시험 대상(280, 1264행) | `app.md`의 `hbs_station` 시험 실행 파일 줄, `hbs_view_run` 시험 줄, `hbs_view_bench`의 `live.rs` 줄 | `layers.json` 413~416행(`hbs_station`: `hbs_cli`, `hbs_simhost`, `hbs_testkit`. `hbs_view_run`: `hbs_testkit`. `hbs_view_bench`: `hbs_cli`, `hbs_driver_std`), `crates/hbs_station/tests/probes/mod.rs` 79행 | 고침 |
| A21 | FU-TOOL: `runtime.md` 427행 | 6.3절 「어긋남의 확인」 | `layers.json`의 `appFolder`, `tools/README.md` 단계 표(`layers`가 app folder를 본다) | 「뒤에 바뀜(FU-TOOL, main `e7fef78`)」 |
| A22 | FU-TOOL: 기능 사양서 246행 | FS-PCK-7 「검증」 | `crates/hbs_rpc/tests/contract/mod.rs` | 고침 |
| A23 | FU-TOOL: invoke 길의 훑기가 gate에 있다는 「뒤에 바뀜」 | 설계 16장 464행(주도 세션의 도구 일 3), `docs/interfaces/hbs_cli.md` 9절 658행 | `layers.json` 386~396행 `invoke-path`(`except`, `testsFolder: skip`, `paths`, `idents`) | 둘 다 「뒤에 바뀜(FU-TOOL, main `e7fef78`)」 |
| A24 | FU-LANG: `hbstudio.md` 1227행과 1126행 | 「꾸러미 FU-GB」의 예외 표 줄, 「한 언어 장치의 남은 자리」의 `hbs_runs` 줄. 같은 목록의 `hbs_view_monitor` 줄도 | `crates/hbstudio/tests/surface/one_language.rs` 963행 `SYSTEM_TEXT: [..; 24]`와 그 머리 주석, `crates/hbs_runs/src/load.rs`의 `store_reason`, `form.rs`의 `unsendable` | 「뒤에 바뀜(FU-LANG, main `80c44b1`)」. 모니터 줄은 「뒤에 바뀜(FU-RUN2, main `9b3e1bb`)」 |
| A25 | FU-LANG: `io.md`의 `hbs_wire` | `common.rs` 행 | `crates/hbs_wire/src/common.rs` 96~120행 `message_in` | 고침 |
| A26 | FU-RUN2: `app.md`의 `registry_inputs`, `hbs_station`의 의존과 새 모듈, 실행 패널의 새 입력, 모니터의 찾기 | `app.md`의 `hbs_station`(의존, 모듈 표의 `monitor/verification.rs`, 입구, 시험), `hbs_view_monitor`(자리와 자료, `lib.rs` 행), `hbs_view_run`(의존, 입구, 시험), `hbs_view_bench`(`evidence.rs`), `hbstudio`(`assembly_stage5.rs`) | `crates/hbs_station/Cargo.toml`(`hbs_catalog`), `src/monitor.rs` 10~13행, `src/monitor/verification.rs`, `crates/hbs_view_monitor/src/lib.rs` 416~424행, `crates/hbs_view_run/src/panel.rs` 278행 `set_registry`, `inspection.rs` 35~51행, `tests/run/mod.rs`의 `fu_run2`(`fixtures` 기능), `crates/hbstudio/src/assembly_stage5.rs` 709행 `registry_inputs` | 고침 |
| A27 | FU-LIM: 그 보고의 같은 절 | 보고는 고칠 곳이 없다고 적었다. `io.md`의 `hbs_files` `input.rs`, `limits.rs` 행에 넘은 한도의 값을 적었다 | `crates/hbs_files/src/input.rs` 25행 `InputError`(`Limit`), `limits.rs` 96행 `InputLimitExceeded`, 139행 `check_input_limits` | 고침 |
| A28 | (함께 낡은 것) gate의 링크 검사와 적합성 글의 언어 | `docs/architecture/quality-rules.md` NM-2, 기능 사양서 2절 D5, `io.md`의 `hbs_link` 「주의」 | `tools/gate.ps1` 1875행의 `links` 단계, `crates/hbs_link/src/conformance.rs` 25행 `human!` | NM-2는 「뒤에 바뀜」, D5는 그 절의 꼴대로 「맞춤(main `e7fef78`)」 |

코드 지도 셋(`pure.md`, `io.md`, `app.md`)과 색인의 머리에 "후속 정리 꾸러미가 바꾼 자리는 main `2461e1b`의 코드로 맞췄고 그 자리마다 꾸러미와 main 커밋을 적었다. 개수는 다시 세지 않았다"를 더했다(지도의 개수가 그 기준 커밋의 것이라는 약속을 깨지 않으려고).

**표 B. ADR 0047대로의 "다음 시작"과 "시작할 때"(목표 3)**

글이 언제 들어왔는지 `git log --first-parent -S`로 보고 꼴을 골랐다. 코드가 장비를 잠그기 전으로 들인 병합은 main `5e0d66c`(2026-11-23)이고, 벤치 연결의 길은 main `a216431`이다(DOC-LAST 보고와 같다).

| 자리 | 그 글이 들어온 커밋 | 확인한 코드 | 한 일 |
|---|---|---|---|
| 설계 16장 139행 「엔진의 job 확인」 | `7154982`(11-22) | `crates/hbs_cli/src/bench/execute.rs` 690행 `hbs_rpc::containment()`(`bind`, 620행). 다른 제품 호출은 없다 | 「뒤에 바뀜(main `5e0d66c`, ADR 0047 결정 1)」 |
| `hbs_rpc.md` 429행(계약 31 머리) | `ed33cd2`(11-22) | 위와 `crates/hbs_cli/src/bench/mod.rs` 111행 `before_lock`, 그것을 부르는 넷(`execute.rs` 114행, `interactive.rs` 179행, `mod.rs` 326행, `recovery.rs` 357행), `machine.rs` 433행 `at_start` | 「뒤에 바뀜」 |
| `hbs_rpc.md` 431, 492, 572행 | `ed33cd2` | 같음 | 「뒤에 바뀜」 |
| `docs/architecture/interfaces.md` 267행 | `b0ba878`(11-22) | 같음 | 「뒤에 바뀜」 |
| 코드 지도 `io.md` 46행 | DOC-MAP2 | 같음 | 지도라 그 칸에 사실을 적음 |
| `hbs_engine.md` 1381행 | `5e0d66c` | 같음 | 「바로잡음」(그 병합에서 처음 쓴 글) |
| `hbs_machine_store.md` 94행 | `5e0d66c` | 같음 | 「바로잡음」 |
| `hbs_testkit.md` 369, 431행 | `ed33cd2` | 같음 | 「뒤에 바뀜」 |
| `requirements.md` 111행 DUT-8, 312행 | `82daa60`(11-19) | 같음과 ADR 0047의 결과(장비를 잠그지 않는 세션은 앱이 통전 기록부를 따로 읽음) | 「뒤에 바뀜」. 상태 칸은 고치지 않았다 |

**표 C. 그 밖의 열린 문서 후보(목표 4)**

| 후보 | 고친 자리 | 확인한 코드 | 한 일 |
|---|---|---|---|
| 기능 사양서 3.1 표의 입구 `stage_three.rs` | `engine`, `pack enable`, `probe`, `safe` 행. 같은 입구를 지나는 `run`, `pack test`, `pack list` 행도 | `crates/hbs_cli/src/main.rs` 295·335·394·399·411·417·423행이 부르는 `crates/hbs_cli/src/stage_three.rs`의 `engine_stdio`·`engine_at`(152·171행), `run_console`(182행), `pack_test`(239행), `pack_enable`(249행), `pack_list`(260행), `probe`(270행), `safe`(310행) | 「입구 `stage_three.rs`(함수)」를 칸 앞에 더함 |
| 색인 「기능에서 코드로」 FS-UI-10 행 | `README.md` 3절의 그 행 | `crates/hbstudio/src/app_window.rs`(`open`) | 크레이트와 파일을 더함 |
| `conformance.md` 34c의 개발 중 허용 | 「5단계 계약 34c」 절 둘째 문단 | `crates/hbs_cli/src/packs/command_test.rs` 89~140행 `pinned_for_test`(`development_folder` 갈래, `max_by_key`, 다이제스트 대조), `packs/testing.rs` 177행. 그 갈래와 계약 글이 같은 병합 `30399e8`에서 들어옴 | 「바로잡음」 |
| DR-2와 설계 11장 규칙 2 | `overview.md` DR-2, `docs/design/11-modules.md` 규칙 2 | `tools/policy/layers.json` 67행 `hbstudio`(`layer: exe`, `gpui: all`), `AGENTS.md` 5절 규칙 2의 괄호 | 같은 괄호를 더함 |
| 설계 6장 186행 근처의 한계 문장 | 6.6절 「사람의 줄」 | 설계 7장 「사람의 줄을 기다림과 무인 실행」의 시뮬레이션·벤치 두 줄, `hbs_runs.md`의 FX-ASK3 절 | 그 문장이 시뮬레이션의 몫이라는 것과 벤치의 몫을 더하고 7장과 계약으로 링크. 그 글이 처음부터 틀렸는지(FX-ASK2 때 벤치의 한계를 누가 쟀는지)는 확인하지 못해 「뒤에 바뀜」도 「바로잡음」도 붙이지 않았다 |

**표 D. 「뒤에 바뀜(꾸러미 X)」의 커밋(목표 5)**

찾는 법: `692a7ad` 뒤에 바뀐 문서에서 「뒤에 바뀜」·「바로잡음」이 든 줄마다 `git blame -l`로 쓴 커밋을 보고, 그 커밋이 든 FU 병합(`<병합>^1..<병합>^2`)과 짝지었다(`<세션 scratchpad>\FU-DOC\blame.sh`). 꾸러미 id만 있거나 커밋 없이 「뒤에 바뀜:」만 적은 자리에 그 병합 커밋을 넣었다.

| 파일 | 자리 | 넣은 커밋 |
|---|---|---|
| `docs/architecture/quality-rules.md` | HB-11 확인 칸(FU-TOOL) | `e7fef78` |
| `docs/interfaces/conformance.md` | 2절(FU-ENG), 6절 「판 4, 아래」 | `6ca81d7` |
| `docs/interfaces/hbs_assist.md` | 「통로의 답」(FU-GA) | `2dbda47` |
| `docs/interfaces/hbs_cli.md` | 8.2절 표, 19절, 19.8 표, 20.4, FX-CLI 「사람용 글의 언어」(FU-LIM 다섯), 22.6과 22.6.1(FU-ENG 셋) | `2461e1b`, `6ca81d7` |
| `docs/interfaces/hbs_files.md` | 35절과 「채택」(FU-LIM 둘) | `2461e1b` |
| `docs/interfaces/hbs_link.md` | FU-ENG 셋 | `6ca81d7` |
| `docs/interfaces/hbs_runs.md` | FX-UI2d의 「기록 줄이 아닌 줄의 이유」(FU-LANG) | `80c44b1` |
| `docs/interfaces/hbs_shell.md` | 머리 글, Ctrl+Shift+R 줄, 팔레트 줄의 키(FU-GB 셋) | `af19d08` |
| `docs/interfaces/hbs_view_conversation.md` | 「머리 아래 줄」(FU-GA) | `2dbda47` |
| `docs/interfaces/hbs_view_monitor.md` | 「FX-UI2d · 보낼 수 없는 값」(FU-RUN2) | `9b3e1bb` |
| `docs/interfaces/hbs_view_results.md` | 낱말 줄(FU-GB) | `af19d08` |
| `docs/interfaces/hbs_view_run.md` | 「바로잡음(FU-RUN)」, 「뒤에 바뀜(FU-RUN2)」 | `db033b9`, `9b3e1bb` |
| `docs/interfaces/hbs_wire.md` | 「FR 수정 FX-CLI」의 `Display` 단락(FU-LANG) | `80c44b1` |
| `docs/interfaces/hbs_workspace.md` | 27.30의 3과 27.40.1의 5(FU-LANG 둘), 27.40의 4·층 이유·AIC-F·「꾸러미 FU-LANG」의 남은 것(FU-LIM 넷) | `80c44b1`, `2461e1b` |
| `docs/interfaces/hbstudio.md` | 시험 모듈 표의 개수, 「멈춘 자리의 들여다보기」(FU-RUN2 둘) | `9b3e1bb` |

`hbs_view_monitor.md` 72·77행과 `hbs_view_run.md` 58행에는 이미 `db033b9`가 있었다. 꾸러미 id도 커밋도 없는 「바로잡음:」 셋(`hbs_control_mcp.md` 5절, `hbs_files.md` 35절, `hbstudio.md` 「한 언어 장치의 남은 자리」)은 공통 규칙 4가 「바로잡음」에 커밋을 요구하지 않아 그대로 두었다. 범위 밖이라 고치지 않은 것은 「계약과 다른 점, 남은 것」 1이다.

이 꾸러미가 더한 글의 커밋(`003e225`, `076b1d2`, `0e972f4`, `1b556ee`, `20eff48`, `2461e1b`, `2dbda47`, `30399e8`, `5e0d66c`, `63d7d9b`, `692a7ad`, `6ca81d7`, `72ad54d`, `7e4c32e`, `80c44b1`, `9b3e1bb`, `9d7558b`, `a216431`, `af19d08`, `b4e9237`, `db033b9`, `e7fef78`, `e83a306`, `f2c5b15`과 전체 해시 둘)는 모두 `git rev-list --first-parent HEAD`에 있다(더한 줄에서 뽑아 스크립트로 견줌).

### 3. 이어받기 안내(목표 6)

`docs/process/handover.md`:

- **기준.** 머리를 main `2461e1b`(전체 해시)로, 2절 첫 줄과 `git log --first-parent 2461e1bd`, 4.1의 명령을 `2461e1bd..main`으로 올렸다. 2절의 제목 `## 2. 지금 상태 (main `7e4c32e`)`은 절 제목이라 그대로 두고, 그 절 첫 줄에 제목의 커밋이 앞 기준임을 적었다.
- **2.1의 표.** 줄 둘을 더했다: 후속 정리(FU) 여덟 꾸러미와 그 병합 커밋, 그리고 표에 빠져 있던 DOC-LAST와 소유자 답 L1~L3의 병합(`003e225`, `076b1d2`, `b4e9237`, `1b556ee`, `692a7ad`. 3.3절은 이미 그 커밋을 적었다).
- **3.1.** 견본 창 쪽 `토글`의 실제 모양을 더했다(FU-GA 보고의 「소유자 확인 필요」. 조율 가지의 소유자 확인 목록에 아직 줄이 없다는 것도 적음).
- **3.4.** 항목마다 기준 트리의 코드에서 상태를 다시 확인했다.
  - 닫힘과 그 main 커밋: 시작한 쪽의 글(`af19d08`), 견본 창의 토글(`2dbda47`), 시험 도움의 폴더 지우기(`af19d08`), 대화 닫기 F1~F4(`2dbda47`), invoke 길의 훑기(`e7fef78`), 적합성 실패 글의 두 언어(`6ca81d7`), 닫힌 벤치 연결의 머리(`db033b9`), 값의 글이 두 뷰에(`db033b9`), 실행 패널의 벤치 값 검증 수준(`9b3e1bb`. 근거의 "모니터는 팩의 검증 수준을 보인다"를 FU-RUN의 사실로 고침), gate의 링크 검사(`e7fef78`), testBins 셋(`e7fef78`), 그 밖의 경미 여섯(`2dbda47`, `af19d08`, `6ca81d7`, `e7fef78`), `StepsFrame::layer` 시험(`2dbda47`), 주석 다섯(`af19d08`, `6ca81d7`), 예외 표와 `InputLimitExceeded`·`WireError`의 남은 것(`af19d08`, `80c44b1`, `2461e1b`).
  - 이 꾸러미가 닫은 것은 「닫힘(꾸러미 FU-DOC)」으로 적었다: 계약 34c의 개발 중 허용, 설계 6장의 벤치 몫, 나머지 "다음 시작"(새 줄), DR-2와 11장 규칙 2, 기능 사양서의 `stage_three.rs`(새 줄), 색인의 FS-UI-10(새 줄).
  - 하지 않기로 한 것은 「열림(하지 않기로 함)」과 까닭으로 적었다: 계약 변경 후보 넷(판정 줄의 경계, `evidence_file` 열, 구독 기다림의 장치 프로토콜 멤버, 값 없는 읽기의 원인 꼴: 동결된 묶음과 파일 판을 바꾸는 일), 안전 쪽 둘(새 파일 제안의 낡음, step 범위 수락 뒤 이어 쓰기: 지금 동작이 안전 쪽), `Install::templates`(앱 실행 폴더가 꾸리고 gate 자체 시험이 그 줄을 읽음).
  - 아직 열림: 드라이버 능력별 낱말 둘(근거에 계약 `hbs_record.md` 20.2절이 생산자가 생길 때로 미룬다는 FU-RUN의 사실을 더함).
  - 새 표 「후속 정리(FU)가 남긴 것」: 판정 파일 「FU」 절에서 "뒤"로 둔 아홉. `hbs_assist`의 다른 막히는 읽기 시험, `fault_text_in` 주석의 이유, 코드 명령의 메모리 적합성 이유, 적합성 글 안의 다른 크레이트의 글, 기록 머리의 모르는 검증 수준 철자(계약 변경 후보), `ProtocolFault::detail_in`, `hbs_driver_std`의 매니페스트 읽기 글, `read_profile_chain_in`, import의 한도 글(계약 변경 후보). 근거마다 코드의 자리를 확인해 적었다(`crates/hbs_assist/tests/operate.rs`, `crates/hbs_view_settings/src/text.rs` 74행, `crates/hbs_cli/src/packs/command_test.rs` 82행, `crates/hbs_wire/src/line_read/stage_three.rs`, `crates/hbs_engine_client/src/types.rs`, `crates/hbs_driver_std/src/load.rs` 94행, `crates/hbs_files/src/chain.rs` 134행과 그 두 호출자, `crates/hbs_files/src/import.rs`).
  - 3.4절 머리의 「닫힘(`003e225`)은 DOC-LAST」 설명은 「닫힘(꾸러미 FU-DOC)」과 「하지 않기로 함」의 설명으로 바꿨다(표의 「닫힘(`003e225`)」 칸은 그대로).

### 4. 절 제목

- 방법: 스크립트 `<세션 scratchpad>\FU-DOC\headings.py`(`python -I`)가 바뀐 Markdown 38개마다 `git show 2461e1bd:<파일>`과 작업 트리의 ATX 머리(`#`~`######`, 펜스 코드 안은 뺌)를 차례대로 견준다.
- 결과: 38개 모두 같다(`files 38 with changed headings 0`).

### 5. 핵심 gate

PASS. 아래 「gate 출력」. 시험 결과 줄 48개가 모두 `ok`다.

### 링크(공통 규칙 6)

위 1의 스크립트(gate의 검사기 그대로)가 모든 Markdown 파일의 모든 상대 링크와 앵커를 본다: 깨진 것 0. 핵심 gate의 `links` 단계도 바뀐 문서 38개의 모든 링크와 다른 문서 48개의 바뀐 경로로 가는 링크를 보았다(깨진 것 0). 새로 넣은 링크와 앵커(`hbs_record.md#202-새-줄과-철자`, `tools/README.md#markdown-links-links-stage-liblinksps1`, `../adr/0047-…`, `../adr/0049-…` 같은 것)도 그 검사에 든다.

## 설계 결정과 이유

1. **링크의 꼴은 `\[`다.** FU-RUN2가 같은 결함에 쓴 꼴이고 보이는 글이 그대로다. 괄호 앞에 다른 글을 넣는 꼴은 보이는 글이 바뀐다.
2. **「뒤에 바뀜」과 「바로잡음」은 그 글이 들어온 커밋으로 골랐다**(표 B, C). 코드보다 먼저 쓴 글은 「뒤에 바뀜」, 같은 병합에서 처음부터 코드와 달랐던 글은 「바로잡음」이다. 확인하지 못한 하나(설계 6장)에는 어느 것도 붙이지 않고 사실만 더했다.
3. **코드 지도는 제자리에서 고쳤다.** 규범이 아니라 지도라 낡은 칸을 사실로 바꾸고, 바꾼 칸마다 꾸러미와 main 커밋을 적었다. 파일·줄 수는 다시 세지 않았고, 그 사실을 세 지도와 색인의 머리에 적었다.
4. **지시가 적은 것보다 넓힌 곳.** 같은 사실이 바로 옆에서 낡아 있던 자리는 함께 고쳤다: 설명서의 모니터 머리와 보낼 수 없는 값(A16), `quality-rules.md` NM-2와 기능 사양서 D5(A28), 기능 사양서 3.1의 `run`·`pack test`·`pack list` 행(표 C), `app.md`의 `hbs_view_bench`·`hbs_view_steps`·`hbs_ui`의 FU 몫, `io.md`의 `hbs_link`·`hbs_files` 행.
5. **이어받기 안내의 상태 꼴.** 주도 세션이 고르지 않은 것은 「열림(하지 않기로 함)」이다. 닫히지 않았으니 「닫힘」이 아니고, 그냥 「열림」이면 다음 사람이 다시 꾸러미로 만들 수 있어서다.

## gate 출력

`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\FU-DOC\scope.txt`. 커밋 직전의 작업 트리에서 돌렸고 그 내용 그대로 커밋했다. 로그는 worktree의 `target\fu-doc\core-1.log`.

```text
[gate] START links
[gate] Links: 86 of 140 Markdown file(s): every link of the 38 changed, and the links to a changed path in 48 other(s); 3334 relative link(s) checked, 1999 with an anchor; 38 external link(s) not followed (no network)
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 847 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them; product packs [std]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3332 files (3320 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 866 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_ui]; crate entries []; readers of changed files [hbs_catalog (docs/design/06-script-format.md), hbs_plan (docs/design/06-script-format.md), hbs_schema (docs/spec/ux.md), hbs_script (docs/design/06-script-format.md), hbs_shell (docs/spec/ux.md, docs/spec/zed-reference.md), hbs_ui (docs/spec/ux.md, docs/spec/zed-reference.md), hbs_view_conversation (docs/interfaces/hbs_assist.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/spec/ux.md, docs/spec/zed-reference.md), hbs_view_source (docs/design/06-script-format.md, docs/spec/ux.md), hbs_workspace (docs/architecture/quality-rules.md, docs/interfaces/hbs_ui.md, docs/spec/ux.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 38 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2788 file(s) from 77 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 488 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **범위 밖이라 고치지 않은 「꾸러미 id」 자리(목표 5).**
   - `docs/process/workflow.md` 29행: 「뒤에 바뀜(꾸러미 FU-TOOL)」에 커밋(`e7fef78`)이 없다. 보호 경로이고 이 범위의 `protected` 줄에 없다.
   - `fixtures/README.md` 276행(「판 4는 FU-ENG가」)과 622행(「뒤에 바뀜: 판 4(FU-ENG)」): 커밋 `6ca81d7`이 없다. 범위 밖이다.
   - `tools/README.md`의 FU-TOOL 자리(338, 1144, 1223, 1231, 1241, 1246행)는 「뒤에 바뀜」 꼴이 아니고 보호 경로다.
   - 코드 주석의 꾸러미 id(`crates/` 아래)는 문서가 아니고 범위 밖이다.
2. **요구의 ACC-0.2 상태 칸**은 지시의 판단 3대로 고치지 않았다. 기능 사양서 D5와 이어받기 안내가 그것이 주도 세션의 몫임을 적는다.
3. **이어받기 안내의 「닫힘(꾸러미 FU-DOC)」**에 병합 뒤 main 커밋을 적어야 한다. `grep -n "꾸러미 FU-DOC" docs/process/handover.md`는 아홉 줄을 보인다: 2절 첫 줄, 3.4절 머리의 설명, 표의 「닫힘(꾸러미 FU-DOC)」 여섯, 링크 줄의 「꾸러미 FU-DOC(여섯)」.
4. **설계 6장의 새 글**은 이력의 꼴을 붙이지 않았다(설계 결정 2).
5. **소유자 확인 목록.** 견본 창 쪽 `토글`의 실제 모양(FU-GA)은 조율 가지 `coord`의 `packages/FR/owner-checks.md`에 줄이 없다. 이어받기 안내 3.1에만 적었다.
6. **전체 gate**는 `links` 단계 줄까지만 보았다(지시의 판단 4).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 병합 뒤 이어받기 안내의 「닫힘(꾸러미 FU-DOC)」에 main 커밋을 적어 주기 바란다(위 3).
2. 범위 밖의 「꾸러미 id」 자리(위 1: `docs/process/workflow.md` 29행, `fixtures/README.md` 276·622행)에 커밋을 넣을지 정해 주기 바란다.
3. ACC-0.2의 상태 칸(gate의 `links` 단계, main `e7fef78`)과 소유자 확인 목록의 토글 쪽 줄을 맞춰 주기 바란다.
4. 이 본문을 `D:\hbstudio-wt\coord\packages\FU-DOC\report.md`에 옮겨 주기 바란다(실행 환경이 하위 에이전트의 보고 파일 쓰기를 거절했다).

REPORT FU-DOC 49072bdd1d5a29105d62341cbc3f43034eeb4735 gate=PASS
