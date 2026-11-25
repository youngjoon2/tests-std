# FX-MRG3 수정 회차 1
- reviewed_commit: ea6a8444a564e14d9cbab3880bd4cfee5b891a62 | base: 82224a890f48a94a0d6e7a7153fa67812bee1874

첫 보고는 `report-r1.md`로 옮겼다.

## 판정

- 설계 결정은 받아들인다: `words`가 없을 때 한국어 창은 지금처럼 `message`를 붙인다. 엔진이 쓴 한국어 글이고, 한국어 창에서는 창의 언어이기 때문이다(보고의 요청 3은 닫는다).
- 범위에 `crates/hbs_view_run/tests/run/mod.rs`를 더했다(`scope.txt`의 마지막 줄).

## 결함

F1 [주요] `crates/hbs_view_run/tests/run/mod.rs`의 `run::refusal_engine_end_and_control_error_render_their_own_cause_and_icon`(146행)
   영어 창의 기대 글이 고치려는 결함을 박아 두었다. 그 기대에는 한국어 `message`가 들어 있다.
   실패 방식: `ea6a8444`에서 핵심 gate의 시험 단계가 실패한다. 기대는 이 꾸러미의 동작대로 영어 창에 한국어 `message`가 붙지 않는 것이다.

## 범위의 주의

같은 때 FX-UI2d(g2)가 `hbs_view_run`을 고치고 있다. 이 파일에서는 그 기대 줄만 바꾼다.
