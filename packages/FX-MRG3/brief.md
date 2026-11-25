# FX-MRG3 시작 거부의 두 언어 글과 hbs_runs

## 문제

FX-CLI3(main `82224a8`)이 전송 `hbs_wire::control::NotStarted`에 두 언어 글 `words`(전송 키 `reason {en, ko}`)를 더했다(묶음 C의 더하기, `packages/FX-CLI3/report.md`).

1. **컴파일.** `crates/hbs_runs/src/fixtures/mod.rs`(200행 부근)의 구조체 리터럴 `NotStarted { target, reason, message }`에 새 필드가 없다. 그래서 `fixtures` 기능으로 짓는 빌드(`hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbstudio` 시험)가 컴파일되지 않는다. 지금 main의 전체 gate가 깨진다.
2. **화면 언어.** `hbs_runs`(`src/lib.rs` 215행 부근)는 시작 거부의 끝에 「엔진 원문 · {message}」를 붙인다. `message`는 한국어 고정이라 영어 창에서도 한국어가 보인다. 기대는 둘이다:
   - `words`가 있으면 창 언어의 글을 보인다.
   - 없으면(`digest_mismatch`, `busy`) 종류와 자료로 지은 자기 글만 보인다. 영어 창에 한국어 `message`를 붙이지 않는다.
3. **계약.** `docs/interfaces/hbs_runs.md`(113행 부근)의 "`list_runs`는 … 자신의 시험만 쓴다"는 함수가 지워져 낡았다.

## 목표

위 셋이 고쳐진다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FX-CLI3\report.md`(요청 1·3)
- `docs/interfaces/hbs_wire.md`의 「FR 수정 FX-CLI3」 절, `hbs_runs.md`, `hbs_engine_client.md`

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-UI2d가 `hbs_runs`와 실행 쪽 뷰를 고치고 있다. 이 꾸러미는 위 세 자리만 고친다. 고친 줄이 적을수록 병합이 쉽다.

## 수용 기준

1. 전체 gate의 그 빌드가 컴파일된다. 이 꾸러미의 `crate` 줄로 핵심 gate가 `hbs_runs`, `hbs_view_run`, `hbstudio`를 짓고 돈다.
2. 시작 거부의 글이 영어 창과 한국어 창에서 각각 그 언어인지 보는 시험이 있다. `words`가 있는 거부와 없는 거부를 둘 다 본다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MRG3\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.
