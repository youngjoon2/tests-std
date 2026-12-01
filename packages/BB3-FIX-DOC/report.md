# BB3-FIX-DOC 보고
- rev: 21 | package: BB3-FIX-DOC | status: done
- branch: pkg/BB3-FIX-DOC | commit: f598dd0bd78db3ca0f028d36e249632cfd458da6 | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 에이전트는 `target\bb3fix\report.md`를 쓰지 못했다(하네스가 거절).

## 변경 요약
- 문서 12개 파일만 고쳤고 코드는 고치지 않았다.
- 문서가 말하는 함수·상수·시험·파일 이름은 base 트리에서 이름으로 찾아 확인했다.
- 원천 항목마다 고친 파일과 절은 아래 표다. 「설명서」는 `docs/manual/README.md`, FS-*는 기능 사양서의 항목이다.

| 원천 | 항목 | 고친 곳 |
|---|---|---|
| OP | 내보내기 성공 사실은 받은 인자 그대로 | 설명서 「무엇을 시킬 수 있나」 두 행, 「에이전트에게 가는 글」, 「실행 기록 내보내기」. FS-AST-9 |
| OP | `엔진 폴더`의 폭, `실행 입력`·`벤치 입력` | 설명서 「엔진이 쓴 글」. FS-AST-9. `runtime.md` 4.11 |
| OP | 넓어진 `경로에 상위 폴더가 없음`과 새 낱말 넷 | 설명서의 까닭 표, 프로젝트가 바뀌는 경우, 「AI 조작을 쓸 수 없을 때」, 영어 표. FS-AST-9 |
| OP | 이미 있는 대상: 확인 때 있으면 승인 전, 뒤에 생기면 수행하지 못함 | 설명서 두 표. FS-AST-14 |
| OP | 인자의 이유는 승인 전, `open_example`의 상대 꼴 | 설명서. FS-AST-9 |
| OP | 가져오기 대상을 놓음 | FS-AST-14. `app.md` 「AI 조작의 길」 |
| OP | 코드 지도 | `app.md`: `hbs_runs`(`read_record` 지움, `RunResults::read_from`), `hbs_view_run`(`engine_place`의 `other`, `RUN_INPUT`), `hbstudio` operate 다섯 행과 「AI 조작의 길」. `io.md`: `held_path.rs` |
| UI | 「보기: 원문」 가용성, `열린 문서 탭 없음` | 설명서 「문서 탭과 보기」, 「단계와 다이어그램」, CSV 장, 팔레트 표, 「자주 보는 꺼진 이유」. FS-EDT-5 |
| UI | 붙여넣기 가용성과 앱이 아는 클립보드 | 설명서 「문맥 메뉴」, 「지금 판의 한계」. FS-EDT-1, 4.2절 |
| UI | 영어 계획 낱말 | 설명서 영어 표. FS-EDT-6·8 |
| UI | 시작한 쪽의 한 줄 | 설명서 「기록의 문맥 줄」. FS-EXE-8 |
| UI | 막대의 자리 목록 | 설명서 「목록과 트리 다루기」, 「지금 판의 한계」. FS-UI-10 |
| UI | 시험 이름, 장면 도구(25장면 176장) | `app.md`, 이어받기 안내 |
| UI | 키트와 뷰의 코드 지도 | `app.md` `hbs_ui`(`clipboard.rs`, `surface.rs`, `menu.rs`, `scrollbar.rs`), `hbs_view_review`, `hbs_view_conversation` |
| FN | 「hbs engine」: 잘린 줄, 폴더 전 거부, 마지막 답, 심장박동 경계, 16진 | 설명서 「hbs engine」. FS-ENG-13 |
| FN | 종료 코드 표 | 설명서 두 표. 기능 사양서 3.1, FS-EXE-1 |
| FN | 고정 팩과 `hbs run` | 설명서 「프로젝트 팩」, 「hbs run」. FS-EXE-1 |
| FN | `help extra`, export 경로, `pack list` | 설명서 해당 절. FS-ENG-1, FS-EXE-4, FS-PCK-10 |
| FN | CSV 변환의 `풀리지 않음` | 설명서 세 절. FS-EDT-14 |
| FN | 조작 서버 인자 오류 | 설명서 「에이전트 경로 적기」. FS-AST-8 |
| FN | 코드 지도 | `io.md`(`said.rs`, `hbs_link`, `hbs_control_mcp`, `hbs_testkit`, `hbs_cli`의 바뀐 함수와 시험), `pure.md`(`declared`) |
| TOOL·J99 | 대소문자 거부, 빈 인자, 네트워크 | FS-QLT-2, 코드 지도 색인, `runtime.md` 6.3 |
| REST | 메뉴 `원문`/`Source`, 막대 둘, 코드 지도 | 설명서 「메뉴 막대」, 영어 메뉴 표, 「목록과 트리 다루기」. FS-EDT-5, FS-UI-10. `app.md` |
| J101 | 조상 핸들은 이름 바꾸기를 막지 않는다 | `hbs_files.md`, `hbs_control_mcp.md` 4.4(「바로잡음」), `io.md`, `runtime.md` 4.11, FS-AST-9, 4.2절, 설명서 |
| J101 | `NameChanged` 시험 | 있는 것: `held_path.rs`의 `a_name_that_changes_while_it_is_checked_is_said_so`(단위), `assembly_operate_paths.rs`의 `a_refused_path_says_why_in_both_languages`(글). 실제 폴더 이름 바꾸기나 수행 직전 다시 보기에서 보는 시험은 없다. 이어받기 안내의 열린 줄로 적었다 |
| J102의 4 | 용어집 | `glossary.md` 3장, 축 「AI 조작의 이유」에 여섯 행 |
| J103 N1 | `hbs_cli.md` 22.5 | 아래 「설계 결정과 이유」 |
| 이어받기 | 기준과 열린 줄 | `handover.md` 기준 `6756685`. BB3 표: 닫힘 다섯, 열림 여섯, 하지 않기로 함 하나. 3.1에 BB3-UI A 보류 |

- **원천 밖에서 함께 고친 낡은 글.**
  - `runtime.md` 4.11: `role` 일곱 → 여덟
  - `app.md`의 `hbs_view_welcome` 시험
  - 부분 재촬영 글
  - 디스크 접근 줄
  - 코드 지도와 기능 사양서 머리의 기준 `6756685e`

## 수용 기준별 근거
1. **목록 대조.** 원천 항목마다 위 표에 있다. 고치지 않은 항목은 없다.
2. **이름.** 새로 적은 이름은 모두 base 트리에 있다. 행 번호는 쓰지 않았다.
3. **gate.** 핵심 gate PASS(links 포함).

## 설계 결정과 이유
- **J101.** 계약의 앞 글은 「바로잡음」으로 남겼다. 거기에 지키는 성질과 그 출처를 적었다. 출처는 `open`의 두 번째 물음, 그리고 승인 뒤 `begin_check`의 다시 검사다.
- **J103 N1.** 표를 코드대로 적었다. 지금 코드는 `Ended(Fault(e))`를 고장의 종류로 가른다.
  - `Read`·`UnterminatedLine`은 eof다.
  - `Write`는 output_failed다.
  - 그 밖은 protocol_fault다.
  - 읽는 스레드가 멈춘 끝(`Worker`)은 2다.
- **용어집.** 이유 낱말은 메시지라서 상태 낱말이 아니라고 적었다.

## gate 출력
```
[gate] Links: 36 of 146 Markdown file(s): every link of the 12 changed, and the links to a changed path in 24 other(s); 2928 relative link(s) checked, 1980 with an anchor; 0 external link(s) not followed (no network)
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **계약 문서.** J101·J103이 맡긴 글만 고쳤다.
- **세지 않은 것.** 코드 지도와 기능 사양서의 파일·줄 개수는 다시 세지 않았다.
- **소유자 확인 필요(3.1에 적음).**
  - 새 막대의 모양
  - +4 화면의 레인과 역할 높이
  - `uc10-monitor-menu`의 8장
  - 메뉴 「원문」과 그 팝업 폭

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
없음.

## 리드에게 요청
1. **`held_path.rs`의 주석 둘(범위 밖, J101).** 모듈 주석 「the directory handles keeping its final name stable」과 `holds_a_folder`의 「holds the names below it」이다. J101이 바로잡은 주장을 그대로 한다.
2. **J85 꼴이 남은 곳.** `assembly_assist_review.rs`의 `assess_new`가 이유를 `format!("{} · {:?}", file.target, found.kind())`로 짓는다. 그래서 Rust `ErrorKind`의 `Debug` 꼴이 「경로를 확인하지 못함」 세부에 실린다(관찰이고, 재현은 안 함).
3. **`고른 기록 없음`의 영어가 세 꼴이다.**
   - `No record selected`: `assembly_operate_act.rs`
   - `no record selected`: `assembly_register.rs`, `assembly_stage5.rs`
   - `No record chosen`: `StageFailure::NoRecord`

   용어집에는 `No record selected`로 적었다.
4. **VENDOR 몫 문서.** 더할 것은 찾지 못했다.

REPORT BB3-FIX-DOC f598dd0bd78db3ca0f028d36e249632cfd458da6 gate=PASS
