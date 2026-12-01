# BB3-FIX-TAIL 보고 (수정 회차 1)
- rev: 21 | package: BB3-FIX-TAIL | status: done
- branch: pkg/BB3-FIX-TAIL | commit: 66523e805037186a832765cac91fa94842052719 | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`, 회차 지시는 `fix-1.md`.

## 변경 요약
- **N1.** 시험 이름 `a_folder_that_is_a_reparse_point_holds_the_names_below_it` → `a_folder_that_is_a_reparse_point_is_held_as_a_folder`. 본문은 그대로. `hbs_files.md`와 `io.md`의 목록도 새 이름.
- **N2.** `hbs_workspace::document_words::io_text_in`: 운영체제 코드가 있으면 그 시스템의 글(빈 글이면 `시스템 오류 {code}`), 없으면 `시스템의 글 없음` / `No system text`. 새 시험 `document_words::system_text::a_cause_is_the_systems_text_or_no_system_text`(두 언어, 옛 논리에서 실패 확인). `tests/surface/text.rs` 두 시험을 맞춤. 코드 없는 오류를 시스템 원인으로 쓰던 시험 셋은 실제 OS 코드(112, 5)로 바꿈.
- **N3.** 설명서(표기 읽는 법, AI가 제안한 새 파일의 두 꼴, 변경 검토 글 표, 까닭 표), `app.md`, `io.md`, 용어집 `시스템의 글 없음`, 기능 사양서 FS-UI-8, `hbstudio.md` ER-2, `hbs_workspace.md`(새 절).
- 요청 3(두 꼴)은 판정대로 그대로.

## 사람이 보는 글이 바뀐 곳(N2)
`io_text_in`을 쓰는 모든 글에서 코드 없는 실패의 원인 자리가 영어 글(또는 `ErrorKind` 철자)에서 `시스템의 글 없음` / `No system text`로 바뀐다. 실제로 나는 자리: 파일이 아닌 선택으로 저장(`invalid input parameter`), 임시 파일 번호 다 씀, 이름 바꿀 자리가 절대 경로 아님·NUL, 화면 상태 파일을 옮길 이름 없음(`entity already exists`), NUL 경로, 글도 코드도 없는 `IoFailure`. 코드가 있는 실패는 그대로.

## 설계 결정과 이유
- 고정 글은 함수 안에 두고 공개 표면을 늘리지 않았다. `paths::system_text`와는 받는 타입이 달라 합치지 않았다.

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```n
## 계약과 다른 점, 남은 것
- `hbs_assist/src/unopened.rs` 44행이 `IoFailure::message`를 그대로 싣는다(같은 J85 꼴, 범위 밖).
- `hbs_files`의 Windows 밖 `Unsupported`는 이제 `시스템의 글 없음`.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
없음(직접 고침).

## 리드에게 요청
1. `hbs_assist/src/unopened.rs`의 `IoFailure::message` 직접 사용을 J85에 맞출지.

REPORT BB3-FIX-TAIL 66523e805037186a832765cac91fa94842052719 gate=PASS
