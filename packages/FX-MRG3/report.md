# FX-MRG3 보고
- rev: 16 | package: FX-MRG3 | status: done
- branch: pkg/FX-MRG3 | commit: 954021f1d55dcab1931c216868031c2957933701 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **F1: 고침.** `crates/hbs_view_run/tests/run/mod.rs` 146행의 영어 창 기대만 바꿨다.
  - 앞: `"status:circle-alert.svg:Engine detail · 선택이 없음 · Engine text · 엔진이 시작 요청을 거부함 · 선택이 없음"`
  - 뒤: `"status:circle-alert.svg:Engine detail · 선택이 없음"`
  - 손 값 `fixtures::unsuccessful_ends()[0]`은 `words`가 없는 `usage` 거부다. 그래서 영어 창은 자기 글뿐이고 한국어 `message`가 붙지 않는다.
  - 한국어 창의 기대(154행)를 포함해 그 파일의 다른 줄은 손대지 않았다(fix.md의 범위 주의).
  - 그 시험은 이제 이 꾸러미의 동작을 그리는 화면을 본다. 영어 창에 `message`가 다시 붙으면 실패한다(`debug_bounds`가 그 글의 칸을 찾지 못한다).

가지의 커밋(앞 회차부터):

| 커밋 | 내용 |
|---|---|
| `cf6d2130` | 지시의 1: `src/fixtures/mod.rs`의 `NotStarted` 리터럴에 `words: None,`<br>지시의 3: `hbs_runs.md`의 `list_runs` 줄 |
| `ea6a8444` | 지시의 2: `RunOutcome::message_in`의 거부 글<br>- `words`가 있으면 창 언어의 `words`<br>- 없으면 영어 창은 자기 글뿐, 한국어 창은 지금처럼 `message`<br>시험 `tests/runs/refusal_words.rs`, 계약 하위 절 「FX-MRG3 · 시작 거부의 글 (FX-CLI3)」 |
| `954021f1` | F1: 위 시험의 기대 줄 하나 |

## 수용 기준별 근거

1. **그 빌드가 컴파일된다.** 핵심 gate가 `crate` 줄의 `hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbstudio`를 `fixtures` 기능으로 짓고 clippy(모든 대상)와 시험을 통과했다(아래).
2. **두 창의 언어를 보는 시험.**
   - `hbs_runs`의 `runs::refusal_words::a_refused_start_reads_in_the_window_language_with_and_without_the_engines_words`가 여섯 거부를 영어 창과 한국어 창에서 글자 그대로 본다.
     - `words` 있음: `usage`, `load`, 그리고 `words`와 `message`가 다른 손 값
     - `words` 없음: `digest_mismatch`, `busy`, 앞 판 엔진의 `usage`
   - 화면 수준에서는 `hbs_view_run`의 `run::refusal_engine_end_and_control_error_render_their_own_cause_and_icon`이 같은 규칙을 본다. `words` 없는 거부가 영어 창과 한국어 창에서 각각 그 언어로 그려진다.
   - 변이: base의 `lib.rs`로 돌리면 앞의 시험이 첫 사례에서 실패한다(앞 회차에 확인).
3. **핵심 gate PASS**(아래). 시험 수는 이렇다.
   - `hbs_runs` 24
   - `hbs_view_run` 21 + 단위 2
   - `hbs_view_results` 21 + 6
   - `hbstudio` 228 + 단위 8
   - `studio_measure` 1

## 설계 결정과 이유

- 앞 회차의 결정은 그대로다. 판정이 받아들였다: `words`가 없을 때 한국어 창은 `message`를 붙인다.
- F1은 기대 줄만 바꿨다. 같은 때 FX-UI2d가 `hbs_view_run`을 고치므로 그 파일의 차이는 한 줄이다.
- `git merge-tree --write-tree main 954021f1`은 충돌 없이 끝났다(지금 main `71bb9f76`).

## gate 출력

```text
[gate] Selection: owners of changed files [hbs_runs, hbs_view_run]; crate entries [hbs_runs, hbs_view_run, hbs_view_results, hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1463 file(s) from 53 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 380 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **설명서가 낡았다(범위 밖, 앞 회차의 요청 2).** `docs/manual/README.md` 143행과 3453행은 「엔진 원문 · {…}」 뒤의 글이 영어 화면에서도 한국어일 수 있다고 적는다. 1341행의 표도 영어 화면에 엔진 글이 늘 붙는다고 읽힌다. 이제 영어 화면에는 엔진의 영어 글(`words`)만 붙거나 아무것도 붙지 않는다.
- 소유자 확인 필요: 없음.

## 의존성과 lock 변경

- `Cargo.toml`, `Cargo.lock`, 정책 파일, 루트 `fixtures/`는 바꾸지 않았다.
- 공개 표면도 바꾸지 않았다.

## 리드에게 요청

1. **설명서.** `docs/manual/README.md` 143·1341·3453행을 위 동작에 맞춘다(문서 꾸러미). 앞 회차의 요청 2와 같다.
2. **(선택) `ErrorReason`의 재수출.** `hbs_engine_client`가 `hbs_wire::control::ErrorReason`을 다시 내보내면 `hbs_runs`의 손 값도 `words`가 있는 거부를 지을 수 있다. 그러면 화면 시험이 영어 엔진 글도 볼 수 있다. 앞 회차의 요청 4와 같다.

REPORT FX-MRG3 954021f1d55dcab1931c216868031c2957933701 gate=PASS
