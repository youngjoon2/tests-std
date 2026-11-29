# FU-LANG 다른 크레이트의 한 언어 글이 화면에 닿는 두 길: 입력 한도의 글과 전송 오류의 글 (G)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다.

1. **입력 한도의 글(결함).** 꾸러미 FU-GB의 보고(`D:\hbstudio-wt\coord\packages\FU-GB\report.md`의 「계약과 다른 점, 남은 것」 2)가 따라간 길이다. `crates/hbs_workspace/src/registry.rs`의 `project_bytes`가 `hbs_files::InputLimitExceeded`를 `e.to_string()`(영어 `Display`)으로 글로 바꿔 `ProjectFileProblem::Input(InputError::Read { detail })`의 `detail`에 넣는다. 그 글은 `analysis.rs`의 층 이유를 지나 `InputError::message_in`에서 `"{경로} · 운영체제 원문: {detail}"`이 된다. 그래서 한국어 창에 영어 글이 나오고, 운영체제의 글이 아닌 것을 "운영체제 원문"이라 이름 짓는다. 닿는 화면은 문제 패널의 층 줄, 원문 보기의 띠와 알림, AI 조작 `get_diagnostics`의 층 줄이다. `InputLimitExceeded`에는 이미 `message_in(Language)`이 있다(`crates/hbs_files/src/input.rs`).
2. **전송 오류의 글(중복과 Debug 철자).** `hbs_wire::WireError`(`crates/hbs_wire/src/common.rs`)의 `Display`는 영어뿐이다. 그래서 쓰는 쪽이 따로 말한다: `crates/hbs_cli/src/text.rs`는 변형마다 두 언어로 짓고, `crates/hbs_runs/src/load.rs`와 `crates/hbs_view_monitor/src/form.rs`는 자기 언어의 머리 뒤에 `{fault:?}`(Debug 철자)를 붙인다. 판정 파일 9절이 이 일(`WireError`의 두 언어 글)을 보류해 두었다(꾸러미 FX-UI2d 요청 3).

## 목표

1. 입력 한도의 글이 창의 언어로 보이고, 운영체제의 글이 아닌 것을 "운영체제 원문"이라 부르지 않는다. 값(`InputLimitExceeded`)을 모델이 지니고 글은 보일 때 그 언어로 짓는 꼴이 하나의 길이다. 방법은 네가 정한다. 같은 꼴로 다른 크레이트의 한 언어 `Display`가 `detail`에 들어가는 자리가 이 길에 더 있으면 함께 고친다.
2. `WireError`가 자기 두 언어 글을 짓고(`hbs_cli`가 지금 쓰는 글이 기준이다. 영어 `Display`의 바이트는 그대로), `hbs_cli`와 `hbs_runs`가 그것을 쓴다. `hbs_runs`의 Debug 철자는 그 글로 바뀐다. `hbs_view_monitor`는 같은 때 꾸러미 FU-RUN이 고치고 있으므로 이 꾸러미의 범위 밖이다: 그 자리를 보고에 적는다(주도 세션이 뒤에 맞춘다).
3. 계약 문서를 맞춘다: `docs/interfaces/hbs_wire.md`(새 공개 표면), `hbs_workspace.md`, `hbs_runs.md`, `hbs_files.md`가 이 길을 적은 곳.

## 판단 (주도 세션)

1. `WireError`에 글 함수를 더하는 것은 전송 크레이트의 공개 표면을 넓히는 일이다. 전송 필드 이름, 바이트, 묶음의 메시지는 바꾸지 않는다(동결 묶음). 영어 `Display`는 그대로다(기록과 로그가 그 바이트를 쓸 수 있다).
2. 사람이 보는 글이 바뀌는 곳(1의 화면, 2의 `hbs_runs`)은 손으로 쓴 기대 글과 견주는 시험으로 본다. `crates/hbs_workspace/tests/adopt/mod.rs`의 `detail == expected.to_string()` 같은, 영어를 기대하던 시험은 새 꼴대로 고친다.
3. 조립 `crates/hbstudio`의 시험(`tests/surface/one_language.rs`의 예외 표)에서 이 길의 예외 줄이 필요 없어지면 그 줄을 거둔다.

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 한국어 창의 입력 한도 글이 한국어이고 "운영체제 원문"이라 부르지 않음을 보는 시험(문제 패널이나 층 이유의 길), 영어 창의 같은 시험.
2. `WireError`의 두 언어 글의 시험, `hbs_runs`의 기록 줄 오류 글이 두 언어로 Debug 철자 없이 나오는 시험.
3. `hbs_view_monitor`의 남은 자리를 보고에 적었다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-LANG\report.md`
