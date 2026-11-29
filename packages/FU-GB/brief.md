# FU-GB 조립 쪽 정리: 시작한 쪽의 글을 한 곳에서, 셸이 조립의 명령 id를 모르게, 시험 도움의 폴더 지우기, 주석들 (G)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 이어받기 안내 3.4절의 다음 항목이다.

1. **시작한 쪽(`started_by`)의 글을 짓는 곳이 셋이다.** `crates/hbs_view_results/src/words.rs`의 `started_by`, `crates/hbstudio/src/assembly_operate.rs`의 `started_by_row`, `crates/hbs_cli/src/export.rs`의 `started_by_words`가 같은 짝짓기를 따로 한다. `crates/hbs_record/src/started_by.rs`에는 철자 함수만 있다.
2. **셸이 조립의 명령 id를 안다.** `crates/hbs_shell/src/shell.rs`에 `REVIEW_COMMAND = "hbstudio.panel.review"`, `SWITCH_FORMAT_COMMAND = "hbstudio.test.switch-format"`이 글자로 있고 `shell_palette.rs`의 `bound_hint`가 그것을 쓴다. `docs/architecture/overview.md`는 "`hbs_shell`은 특정 패널이나 도메인 타입을 모른다"고 적는다.
3. **시험 도움의 폴더 지우기.** `crates/hbstudio/tests/support/mod.rs`의 `finish`가 `fs::remove_dir_all` 한 번이 실패하면 곧 패닉한다. 2026-11-28에 `os error 5`로 시험 하나가 실패하고 다시 돌리니 통과한 일이 있다(꾸러미 AIC-DOC2의 인수 gate).
4. **어긋난 주석.** `crates/hbs_shell/src/keymap.rs`의 `KEYMAP` 주석(열여섯까지 센다, 표는 열여덟 줄), `crates/hbs_shell/src/shell_window.rs`의 `set_context_choices` 위 주석(`set_connected_bench`를 설명), `crates/hbs_shell/src/fixtures/layout_text.rs` 머리 주석(조립의 시험이 읽는다지만 `layout_text_v1`을 부르는 곳이 없다), `crates/hbs_workspace/src/context.rs`의 머리 주석, `crates/hbs_workspace/src/analysis.rs`의 `author_source`와 `crates/hbs_workspace/src/documents.rs`의 `set_live_breakpoints`의 주석, `crates/hbs_workspace/src/registry.rs`의 머리 주석(`load_registry`라 쓰지만 호출은 `load_registry_with_drivers`)과 `Registries::state` 위 주석, `crates/hbs_station/Cargo.toml`의 `fixtures` 주석, `crates/hbstudio/src/status.rs`의 `refusal_text` 가리킴(이름은 `refusal_text_in`). 각 자리의 사실은 꾸러미 DOC-MAP3과 DOC-ALIGN의 보고(`D:\hbstudio-wt\coord\packages\DOC-MAP3\report.md`의 C, `DOC-ALIGN\report.md`의 「남은 것」 9)에 있다.
5. **언어 하나 시험의 예외 표.** `crates/hbstudio/tests/surface/one_language.rs`의 예외 표에서 `hbs_workspace/src/registry.rs`의 `e.to_string()` 줄의 이유가 "the operating system's I/O error"인데 그 자리의 값은 `hbs_files::InputLimitExceeded`다(꾸러미 DOC-HAND 보고의 요청 5).

## 목표

1. 시작한 쪽의 글을 한 곳에서 짓고 셋이 그것을 쓴다. 그 자리는 세 크레이트가 모두 닿을 수 있는 크레이트여야 한다(계층 규칙, `AGENTS.md` 5절). 두 언어의 글과 모르는 철자(`이 버전이 모르는 값 {원문}`)의 다룸이 지금과 같다. 화면과 명령줄의 바이트가 바뀌지 않는 것을 시험으로 본다.
2. 셸이 조립의 명령 id를 글자로 갖지 않게 한다. 셸이 그 명령을 특별히 다뤄야 하는 까닭(키 힌트, 팔레트)을 코드에서 읽고, 그 정보를 조립이 셸에 주는 꼴로 바꾼다. 셸의 공개 표면이 바뀌면 `docs/interfaces/hbs_shell.md`를 맞춘다.
3. 시험 도움의 폴더 지우기가 한 번의 실패로 시험을 깨지 않게 한다. sleep과 시간 재시도는 쓰지 않는다(`AGENTS.md` 12절). 지우지 못한 폴더는 `target\` 아래의 시험 자리이므로, 남겨 두고 그 사실을 시험 출력에 적는 것도 받는다. 무엇을 택했는지와 이유를 적는다.
4. 주석을 코드대로 고친다.
5. 예외 표의 이유를 그 자리의 값대로 고친다. 그 영어 `Display`가 작업공간의 문제 글을 지나 화면까지 닿는지 따라가 보고 보고에 적는다(고치는 것은 이 꾸러미의 몫이 아니다. 판정 파일 9절의 `WireError` 보류와 함께 본다).

## 판단 (주도 세션)

1. 1·2는 동작을 바꾸지 않는 구조 정리다. 사람이 보는 글, 키, 팔레트의 바이트가 그대로다.
2. `crates/hbs_station/Cargo.toml`은 `protected` 줄로 허락한다(주석만).

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 시작한 쪽의 글을 짓는 곳이 하나이고, 세 길(결과 보기, 조립의 AI 조작 카드, `hbs export`의 알림 줄)의 글이 전과 같음을 보는 시험이 있다.
2. `hbs_shell`의 `src`에 `hbstudio.`로 시작하는 글자가 없다(확인 방법을 적는다). 키 힌트와 팔레트의 시험이 통과한다.
3. 폴더 지우기의 새 동작을 보는 시험이나 근거가 있다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-GB\report.md`

## 범위의 덧말 (주도 세션)

같은 물결의 다른 꾸러미와 범위가 겹치지 않게 나눴다. 시험 하네스 파일(`crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbstudio/tests/hbstudio.rs` 같은 것)은 범위에 든 꾸러미만 고친다. 범위 밖의 파일을 고쳐야 하면 멈추고 보고한다(뒤의 문서 꾸러미 FU-DOC가 문서 몫을 모은다).
