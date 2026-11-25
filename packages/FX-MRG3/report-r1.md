# FX-MRG3 보고
- rev: 16 | package: FX-MRG3 | status: blocked
- branch: pkg/FX-MRG3 | commit: ea6a8444a564e14d9cbab3880bd4cfee5b891a62 | gate: FAIL

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

막힌 곳은 하나다. 범위 밖 시험 `crates/hbs_view_run/tests/run/mod.rs`의 `run::refusal_engine_end_and_control_error_render_their_own_cause_and_icon`이 고치려는 결함을 박아 두었다. 영어 창의 기대 글에 한국어 `message`가 들어 있다(146행). 그 한 줄 밖에는 모두 통과한다.

가지에는 커밋이 둘 있다.

| 커밋 | 내용 | 핵심 gate |
|---|---|---|
| `cf6d21301091ac11fb031945c49f585de373ab91` | 지시의 1(컴파일)과 3(계약) | PASS |
| `ea6a8444a564e14d9cbab3880bd4cfee5b891a62` | 위에 더해 2(화면 언어), 그 시험과 계약 절 | FAIL(위 시험 하나) |

## 변경 요약

| 지시 | 한 일 | 시험 | 변이(고치기 전에 실패하는 것) |
|---|---|---|---|
| 1. 컴파일 | 고침(`cf6d2130`). `src/fixtures/mod.rs`의 `unsuccessful_ends`에 있는 `NotStarted` 리터럴에 `words: None,`을 더했다. | 핵심 gate가 `fixtures` 기능으로 `hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbstudio`를 짓고 돌린다(PASS, 아래). | 고치기 전에는 그 네 크레이트의 시험 빌드가 컴파일되지 않는다. |
| 2. 화면 언어 | 고침(`ea6a8444`). 범위 밖 시험 하나 때문에 gate는 FAIL이다(아래 "리드에게 요청" 1).<br>`RunOutcome::message_in(lang)`의 `EndCause::Refused`에서:<br>- `words`가 있으면 엔진 글은 창의 언어의 `words`다.<br>- 없으면 영어 창은 종류와 자료로 지은 자기 글뿐이다.<br>- 한국어 창은 지금처럼 ` · 엔진 원문 · <message>`다(설계 결정 참고). | `tests/runs/refusal_words.rs`의 `a_refused_start_reads_in_the_window_language_with_and_without_the_engines_words`. 여섯 거부를 영어 창과 한국어 창에서 글자 그대로 대조한다.<br>- `words` 있음: `usage`, `load`, 그리고 `words`의 한국어와 `message`가 다른 손 값<br>- `words` 없음: `digest_mismatch`, `busy`, 앞 판 엔진의 `usage`<br>영어 창의 글에는 한글이 없고 `message`가 들어 있지 않음도 본다. | base의 `lib.rs`로 돌리면 첫 사례에서 실패했다. 영어 창이 `Engine text · hbs: 엔진 제어: …`를 보였다. 사례마다 잡는 것:<br>- 영어 창이 `message`를 붙임: `words` 없는 셋<br>- `words`를 무시하고 `message`를 씀: `words` 있는 셋. 그중 셋째는 한국어 창에서도 잡힌다.<br>- 한국어 창이 `message`를 버림: `words` 없는 셋의 한국어<br>- 두 언어가 뒤바뀜: 모든 사례 |
| 3. 계약 | 고침(`cf6d2130`). `docs/interfaces/hbs_runs.md` FX-UI2c 절의 「엄격한 읽기의 남은 쓰임」에서 `list_runs`를 뺐다. 그 자리에 "쓰는 곳이 없어 FX-CLI3이 지웠다(`hbs_run_store.md`)"를 적었다. | 문서만 바꿨다. | 없음 |

계약 문서(`ea6a8444`): `hbs_runs.md`의 「요청과 모델 사건」 아래에 하위 절 「FX-MRG3 · 시작 거부의 글 (FX-CLI3)」을 더했다. 거부를 다루는 문단 곁이고 파일 끝이 아니다.

## 수용 기준별 근거

1. **그 빌드가 컴파일된다.** `cf6d2130`의 핵심 gate가 `crate` 줄의 네 크레이트를 고르고 clippy(모든 대상)와 시험을 통과했다. `ea6a8444`도 clippy와 컴파일은 통과한다. 시험 단계에서 위 시험 하나만 실패한다.
2. **두 창의 언어를 보는 시험.** `runs::refusal_words::a_refused_start_reads_in_the_window_language_with_and_without_the_engines_words`가 `words`가 있는 거부 셋과 없는 거부 셋을 두 언어로 본다. 모델 수준의 시험이다. 화면은 `crate::model_language(창의 언어)`로 이 함수를 부른다(`hbs_view_run/src/panel.rs` 417행).
3. **핵심 gate PASS.** `cf6d2130`은 PASS다. `ea6a8444`는 FAIL이다(범위 밖 시험).
   - 그 밖의 시험은 `--no-fail-fast`로 따로 돌렸다: `hbs_runs` 24개, `hbs_view_results`, `hbstudio` 228개, `studio_measure` 모두 통과했다.
   - `hbs_view_run`은 21개 가운데 위 하나만 실패한다.

## 설계 결정과 이유

- **`words`가 없을 때 한국어 창은 `message`를 붙인다.** 지시의 "자기 글만"을 영어 창의 규칙으로 읽었다. 이유는 셋이다.
  - `message`는 엔진이 쓴 한국어 글이다(`hbs_wire.md` 25.2절). 한국어 창에서는 그것이 창의 언어의 글이다.
  - 범위 밖의 두 시험이 한국어 창에서 이 글을 박아 두었다. `hbs_view_run/tests/run/mod.rs` 572행(다이제스트 거부)과 `hbstudio/tests/run/real.rs` 405·412행(실행 패널과 결과 보기의 글)이다.
  - 그래서 한국어 창의 글은 모든 거부에서 바이트가 그대로다. 엔진이 `words`의 한국어를 `message`와 같게 쓰기 때문이다.

  한국어 창에서도 빼야 한다면 한 줄을 고치면 된다. 그때는 위 두 시험도 바꿔야 한다(요청 3).
- **`words`의 라벨은 기존 `Engine text` / `엔진 원문`이다.** 엔진이 쓴 글이라는 뜻이 같고, 한국어 창의 바이트가 그대로 남는다. 새 화면 라벨과 새 상태 낱말은 없다.
- **모르는 종류(`Unrecognized`)도 같은 규칙이다.** `words`가 있으면 그 언어의 글이다. 없으면 영어 창은 `Value unknown to this version <kind>`뿐이다. 받은 철자 `kind`는 지금처럼 보인다.
- **언어 고르기는 `match lang { Language::English => …, Language::Korean => … }` 꼴이다.** 처음에는 `(words, lang)` 짝에 대어 맞췄다. 그 꼴은 `hbstudio`의 한 언어 검출기(S7-LANG4의 둘째 규칙, `surface::one_language`)가 "한국어를 고정으로 고름"으로 잡았다(`Language::Korean)`). 지금 꼴은 그 규칙의 패턴이고 두 검출 시험이 통과한다.
- **손 값의 `words`는 `None`이다.** `hbs_runs`의 제품 코드(`src/fixtures` 포함)는 `ErrorReason`을 이름으로 부를 수 없다. `hbs_engine_client`가 그 타입을 다시 내보내지 않고, `hbs_wire`는 이 크레이트의 dev 의존뿐이다. 그 손 값은 `words`가 없는 거부, 곧 앞 판 엔진의 `usage`로 남는다. `words`가 있는 값은 dev 의존 `hbs_wire::control::ErrorReason`으로 시험에서 손으로 짓는다.
- **시험의 손 값.** FX-CLI3의 손 줄에서 가져왔다.
  - `crates/hbs_cli/tests/control/start_refusals.lines`의 `usage`, `crates/hbs_engine_client/tests/replay/words.lines`의 `load`
  - 엔진의 `busy` 글(`hbs: 실행 중인 테스트가 있다`)
  - `fixtures/s3/control/c_digest.transcript`의 다이제스트 거부

  `words`의 한국어와 `message`가 다른 사례 하나는 어느 칸을 골랐는지 보이려고 지은 값이다. 주석에 그렇게 적었다.
- **고친 줄을 줄였다.** 같은 때 FX-UI2d가 `hbs_runs`를 고치므로 그렇게 했다. 제품 코드는 `message_in`의 거부 갈래 끝만 바꿨다. 시험은 새 파일 하나에 `tests/runs/mod.rs`의 `mod` 한 줄을 더했다. `git merge-tree --write-tree main ea6a8444`는 충돌 없이 끝났다(지금 main `71bb9f76`).

## gate 출력

`ea6a8444`(보고한 커밋):

```text
[gate] Selection: owners of changed files [hbs_runs]; crate entries [hbs_runs, hbs_view_run, hbs_view_results, hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1463 file(s) from 53 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 380 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
test run::refusal_engine_end_and_control_error_render_their_own_cause_and_icon ... FAILED
thread 'run::refusal_engine_end_and_control_error_render_their_own_cause_and_icon' (48340) panicked at crates\hbs_view_run\tests\run\mod.rs:170:13:
status:circle-alert.svg:Engine detail · 선택이 없음 · Engine text · 엔진이 시작 요청을 거부함 · 선택이 없음
test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
error: test failed, to rerun pass `-p hbs_view_run --test hbs_view_run`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

`cf6d2130`(지시의 1과 3):

```text
[gate] Selection: owners of changed files [hbs_runs]; crate entries [hbs_runs, hbs_view_run, hbs_view_results, hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1462 file(s) from 53 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 380 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **범위 밖 시험이 결함을 박아 두었다.** `hbs_view_run/tests/run/mod.rs` 146행은 영어 창에서 `Engine detail · 선택이 없음 · Engine text · 엔진이 시작 요청을 거부함 · 선택이 없음`을 기대한다. 이 꾸러미의 동작에서 그 칸은 `Engine detail · 선택이 없음`이다(손 값은 `words` 없음). 한국어 창의 기대(154행)는 그대로 맞다.
- **설명서가 낡았다(범위 밖).** `docs/manual/README.md` 143행과 3453행은 「엔진 원문 · {…}」 뒤의 글이 영어 화면에서도 한국어일 수 있다고 적는다. 1341행의 표도 영어 화면에 엔진 글이 늘 붙는다고 읽힌다. 이제 영어 화면에는 엔진의 영어 글만 붙거나 아무것도 붙지 않는다.
- 소유자 확인 필요: 없음. 시험이 모델의 글을 글자 그대로 본다. 화면은 그 글을 그대로 그린다(위 view 시험의 꼴).

## 의존성과 lock 변경

- `Cargo.toml`, `Cargo.lock`, 정책 파일, 루트 `fixtures/`는 바꾸지 않았다.
- 공개 표면도 바꾸지 않았다. 달라진 것은 `RunOutcome::message_in`의 거부 글이다.

## 리드에게 요청

1. **범위 밖 시험 한 줄(막힌 곳).** `crates/hbs_view_run/tests/run/mod.rs` 146행의 영어 기대를 `"status:circle-alert.svg:Engine detail · 선택이 없음"`로 바꿔야 `ea6a8444`의 핵심 gate가 통과한다. 다른 시험은 모두 통과한다(`--no-fail-fast`로 확인). 고를 길은 둘이다.
   - `fix.md`로 이 꾸러미의 범위에 그 파일을 더한다.
   - 또는 먼저 `cf6d2130`만 병합해 main의 전체 gate 컴파일을 살리고(gate PASS), 2는 `hbs_view_run`을 범위에 둔 FX-UI2d에 넘긴다.
2. **설명서.** `docs/manual/README.md` 143·1341·3453행을 위 동작에 맞춘다(문서 꾸러미).
3. **확인 하나.** `words`가 없을 때 한국어 창에서도 `message`를 빼기를 원하면 알려 달라. 그때는 범위에 다음 두 시험도 들어가야 한다: `hbs_view_run/tests/run/mod.rs` 572행, `hbstudio/tests/run/real.rs` 405·412행.
4. **(선택) `ErrorReason`의 재수출.** `hbs_engine_client`가 `hbs_wire::control::ErrorReason`을 다시 내보내면 `hbs_runs`의 손 값(`src/fixtures`)도 `words`가 있는 거부를 지을 수 있다. 그러면 화면 시험이 영어 엔진 글을 볼 수 있다.

REPORT FX-MRG3 ea6a8444a564e14d9cbab3880bd4cfee5b891a62 gate=FAIL
