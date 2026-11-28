# DOC-ALIGN 계약 문서와 요구의 글을 병합된 코드에 맞춤 (계약 문서 변경, 글만, N, 물결 2)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`를 본다. 물결 1의 다섯 꾸러미가 지도를 쓰려고 코드와 규범 문서를 견주다가, 계약 문서와 요구의 글이 병합된 코드보다 뒤처진 곳을 찾았다(아래 목록. 근거는 각 꾸러미의 `report.md`의 "리드에게 요청"). 코드는 모두 병합됐고 gate와 인수 점검, 일부는 별도 검토를 지났다. 이어받는 사람이 계약을 읽고 코드에 없는 것을 찾거나 코드에 있는 것을 모르게 된다.

## 목표

아래 "주도 세션의 판정" 목록의 항목마다 그 문서의 글을 기준 트리의 코드에 맞춘다. 이 꾸러미는 계약 문서를 바꾸는 꾸러미다(AGENTS.md 10절). 바꾸는 것은 목록이 적은 것뿐이다.

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다. 기준은 `scope.txt`의 `base`다.
2. **코드가 맞다.** 목록의 항목은 코드를 고치지 않고 글을 코드에 맞춘다. 고치기 전에 그 항목의 코드 사실을 기준 트리에서 다시 확인한다. 보고의 사실이 기준 트리와 다르면 고치지 않고 보고한다.
3. **머리(절 제목)를 바꾸지 않는다.** 다른 문서가 절 앵커로 링크한다. 절을 새로 더하는 것은 된다. 절 번호가 겹치는 곳(`hbstudio.md`의 49.22 둘)도 번호를 바꾸지 않는다(코드 주석이 인용한다).
4. **이력의 글은 남긴다.** 꾸러미마다의 절("꾸러미 X:" 같은 것)이 그때의 사실로 적은 글은 지우지 않는다. 지금과 다르면 그 자리에 "뒤에 바뀜: …(main 커밋)" 꼴로 덧붙이거나, 문서의 현재 표면을 말하는 절(표면 표, 2절의 목록 같은 것)을 지금 코드대로 고친다. 어느 것을 했는지 항목마다 보고한다.
5. **공개 표면의 목록을 고칠 때**는 코드의 `pub` 항목 이름과 시그니처를 그대로 쓴다. 쓰임과 뜻은 코드의 문서 주석과 시험에서 온다. 지어내지 않는다.
6. **설계 7장의 한 곳은 설계의 변경이다.** 새 결정 기록 `docs/adr/0047-containment-and-orphan-check-at-bench-binding.md`를 쓰고 `docs/adr/README.md`의 색인에 한 줄을 더한다. 결정자는 주도 세션, 날짜는 2026-11-28이다. 내용: 설계의 글, 코드의 사실(아래 항목 S1), 결정(글을 코드대로 좁힌다. 이유: 엔진 프로세스는 실행마다 새로 뜨고 장비를 묶는 것은 벤치 세션이므로, 격리 확인과 고아 처리를 장비를 묶을 때 하는 것이 그 목적에 맞다), 결과.

## 주도 세션의 판정 (고칠 것)

번호 옆 괄호는 찾은 꾸러미와 그 보고의 항목 번호다.

**설계와 결정 기록**

- S1 (DOC-RUN 2) `docs/design/07-engine.md` 「프로세스 모델」과 「장비 소유와 통전 기록부」의 "엔진은 시작할 때 … job … 확인", "비정상 종료 뒤의 다음 시작은 … 고아 어댑터를 끝낸 뒤": 코드는 `hbs_cli`의 `bench/execute.rs` `bind`(장비를 묶을 때, `hbs_rpc::containment()`)와 `bench/mod.rs` `before_lock`(`OrphanRecovery::at_start`)에서 한다. 판단 6대로 ADR 0047과 함께 글을 좁힌다.
- S2 (DOC-MAP3 14) `docs/design/11-modules.md`의 `hbs_ui` 줄 "단위 칸, 팝오버, 진행 표시, 폼 배치": 키트에 그 이름의 부품이 없다. 지금 키트의 부품 이름으로 고친다(`docs/architecture/code-map/app.md`의 「키트의 부품」 표와 견준다). 설계의 책임 줄을 사실에 맞추는 것이라 결정 기록은 쓰지 않고, 보고에 적는다.

**요구**

- Q1 (DOC-SPEC D1) `docs/spec/requirements.md` ENG-1의 명령줄 목록에 코드가 받는 `export`, `engine`, `permit`, `help`를 더한다(`crates/hbs_cli/src/main.rs`의 `help`, `command.rs`의 `parse_args`).
- Q2 (DOC-SPEC D4) UI-9의 환영 쪽 항목 수를 `WelcomeAction::ALL`(넷, 새 프로젝트 포함)과 최근 폴더 목록대로 고친다.

**계약 문서**

- C1 (DOC-RUN 1) `docs/interfaces/hbs_cli.md` 6.4절 첫 항목의 시뮬레이터 `termination: Termination::Cooperative`: 코드는 `hbs_link` `src/session.rs`의 `launch_endpoint`가 `Termination::SafeOnEof`다(`hbs_link.md` 2절, 설계 7장과 같다). 글을 고친다. 같은 파일 `Link::launch`의 문서 주석 "cooperative termination"은 코드라서 고치지 않고 보고에 남긴다.
- C2 (DOC-MAP1 R2) `docs/interfaces/hbs_record.md` 머리의 의존: `hbs_script`는 일반 의존이다(`src/export.rs`, `src/lines.rs`가 `hbs_script::parse`를 쓴다). 선택 의존은 `hbs_catalog`, `hbs_bench`뿐이다.
- C3 (DOC-MAP1 R3) `docs/interfaces/hbs_engine.md` 머리의 의존: `hbs_text`는 dev 의존뿐이다.
- C4 (DOC-RUN 4) `docs/architecture/dependencies.md` 1장 `futures` 행과 "`block_on` 예외": `hbs_cli`는 매니페스트에 `executor`를 켜지 않고 `block_on`을 부른다(`engine_control.rs`, `session.rs`). 기능 통합으로 `hbs_link`의 것이 들어온다는 사실을 글에 적는다. 매니페스트는 고치지 않는다.
- C5 (DOC-MAP3 1~7) `docs/interfaces/hbstudio.md`: 49.3의 1(키 묶음 여섯, 모델 엔티티), 머리의 의존, 머리의 "파일을 직접 읽거나 쓰지 않는다"(`std::fs::symlink_metadata`와 `canonicalize`를 쓰는 자리와 이유), 49.1과 49.16의 소스 자리와 시험 모듈, 49.2의 공개 표면(빠진 `pub` 항목, `Notice`의 비공개 필드), FX-WIZ2 절의 `bench_reason`(지금 `assembly_operate.rs`에 AI 조작용으로 있고 `BenchAction::unavailable`을 감쌀 뿐).
- C6 (DOC-MAP3 8~10) `docs/interfaces/hbs_shell.md`: 키의 수(`KEYMAP` 18줄, `ctrl-shift-f12`, `ctrl-shift-r`), 표면 표의 `unsaved_confirm_message_in`·`close_window_message_in`, 머리의 의존(`serde`, `serde_json`, `layout_text.rs`). 셸이 조립의 명령 id 두 글자(`hbstudio.panel.review`, `hbstudio.test.switch-format`)를 안다는 사실을 적는다(DOC-MAP3 11. 코드는 고치지 않는다).
- C7 (DOC-MAP3 12, 13) `docs/interfaces/hbs_ui.md`: `UiStyle`의 `language`, `UiAppearance`의 언어와 `set_language`, `UiLanguage`와 그 함수, `ui_format!`. 여백 표시 `GutterMark` 여섯(`Pending`, `Unavailable`).
- C8 (DOC-MAP3 15~25) 뷰 계약: `hbs_view_source.md`(`EventEmitter<AuthorLine>`, `SourceNotice::Breakpoint`, `toggle_current_breakpoint`, `breakpoint_rows`, `share_selection`), `hbs_view_explorer.md`(네 함수의 `UiLanguage` 인자), `hbs_view_steps.md`(`StepsFrame::layer`), `hbs_view_command.md`(`rows`, `layer`, `CommandTarget::Pending`), `hbs_view_problems.md`(`ProblemRecord`의 `place`), `hbs_view_settings.md`(49.2 골격에 빠진 것, Tab 차례의 모르는 키 목록 `TAB_UNKNOWN`), `hbs_view_welcome.md`(최근 폴더 단추의 글과 툴팁, 단추 넷), `hbs_view_bench.md`(`BenchRunSelection`, 무장된 세션의 재생 시험 `an_armed_bench_run_waits_for_the_persons_confirmation`이 이제 있다는 것), `hbs_view_dut.md`(역할 행), `hbs_view_run.md`(`RunPanel::series_lines`, 216~217행 코드 블록의 `OperationStep::Unavailable`과 `OperationStart::bench`), `hbs_view_results.md`(33행의 시험 위치).
- C9 (DOC-MAP3 26~29) `docs/interfaces/hbs_workspace.md`: `standard_form`의 시그니처, 27.5의 3(문맥을 고르는 화면이 지금은 있다, 부르는 자리), 27.9(`SetupWrite`의 `cx.notify`), 문서에 없는 공개 표면(보고 29의 목록. 다른 크레이트의 계약에만 있는 것은 그 계약으로 링크).
- C10 (DOC-MAP3 30~32) `docs/interfaces/hbs_assist.md`(다시 내보내는 사실 타입에 `CapabilityLevel`, `Evidence`가 없음), `docs/interfaces/hbs_station.md`(「전달과 시간」: 전달하는 것은 `hbs_view_run`의 `Launch`, 「생성과 관찰」: `start_session`을 부르는 자리가 실행 패널 밖에도 있음).
- C11 (DOC-MAP2 5) `docs/architecture/interfaces.md` 3.1절 계약 10 행의 "쓰는 쪽": 코드에서 `hbs_rpc`를 일반 의존으로 쓰는 크레이트(`hbs_control_mcp`, `hbs_link`, `hbs_engine_client`, `hbs_simhost`, `hbs_cli` 등, 뿌리 `Cargo.toml`과 각 `Cargo.toml`에서 확인)대로 고친다. 그 칸의 글만 고치고 상태 칸은 바꾸지 않는다.

**고치지 않는 것(후속 후보로 보드에 남김):** 코드 주석의 어긋남(DOC-MAP3 C), 정책의 `testBins`(DOC-MAP3 34), 셸이 조립의 명령 id를 아는 코드 자체, 드라이버 검증 낱말의 둘이 쓰이지 않는 것(DOC-SPEC D2), 수용 항목 ACC-0.2의 링크 검사(DOC-SPEC D5), 소스 빌드의 실행 폴더와 `Install::templates`(DOC-RUN 3, DOC-MAP2 1), 시험만 부르는 `hbs_driver_t32::state_result`(DOC-MAP2 2), 정책의 `hbs_rpc` 시험 예외(DOC-MAP2 3), `debugger@1.vectors`의 손 다이제스트(DOC-MAP2 4), `AGENTS.md`·`overview.md`·`tools/`·`docs/process/`의 글(꾸러미 DOC-HAND가 고친다).

**지도 문서의 메모.** 물결 1의 지도(`docs/architecture/code-map/*.md`, `runtime.md`, `docs/spec/functional-spec.md`)가 이 목록의 다름을 "계약과 다름" 같은 글로 적은 곳이 있으면 고치지 말고(같은 때 DOC-HAND가 그 파일들을 고친다) 파일과 줄을 보고에 적는다.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- 물결 1의 보고: `D:\hbstudio-wt\coord\packages\DOC-RUN\report.md`, `DOC-MAP1\report.md`, `DOC-MAP2\report.md`, `DOC-MAP3\report.md`, `DOC-SPEC\report.md`의 "리드에게 요청"
- 목록이 가리키는 문서와 코드, `docs/adr/README.md`(결정 기록의 꼴)
- `docs/architecture/code-map/`의 지도(코드의 자리를 찾을 때)

## 범위

`scope.txt`의 경로다. `docs/design/07-engine.md`, `docs/design/11-modules.md`, `docs/adr/README.md`, 새 결정 기록은 `protected` 줄로 이 꾸러미에 허락한다(S1, S2의 몫만). `AGENTS.md`, `docs/architecture/overview.md`, `tools/`, `docs/process/`, 물결 1의 지도 다섯은 같은 때 꾸러미 DOC-HAND가 고친다.

## 수용 기준

1. 목록의 항목마다 고친 문서와 자리, 확인한 코드의 자리를 보고의 표에 적었다. 고치지 않은 항목은 이유가 있다(판단 2).
2. 절 제목이 바뀌지 않았다. 확인 방법(기준과 견준 `##`~`####` 머리의 목록)과 결과를 보고에 적는다.
3. 고친 문서의 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 고친 글의 식별자가 기준 트리에 있다(공통 판단 2).
4. ADR 0047이 있고 색인에 한 줄이 있으며, 설계 7장의 두 곳이 그것을 가리킨다.
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-ALIGN\report.md`
