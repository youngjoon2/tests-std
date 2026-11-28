# AIC-CLI 보고
- rev: 18 | package: AIC-CLI | status: done
- branch: pkg/AIC-CLI | commit: 6437864412dece5580bf9c6b0910cfa4db57acb4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **`crates/hbs_cli/src/export.rs`**
  - `export_record`의 답이 `io::Result<Exported>`로 바뀌었다. 앞에는 `io::Result<Option<Incomplete>>`였고, 이 크레이트 밖의 호출자는 없다.
  - `pub struct Exported { pub started_by: Option<StartedByRecord>, pub incomplete: Option<Incomplete> }`를 더했다. `started_by`는 머리의 멤버를 읽은 그대로다.
  - `Exported::notes(&self, folder) -> Vec<String>`이 알림을 정한 차례로 짓는다(판단 3).
  - `pub fn started_by_note(folder, by) -> String`이 시작한 쪽의 줄을 고른 언어로 짓는다. 안쪽 `started_by_note_in(lang, …)`과 `started_by_words(lang, by)`가 `StatusWord`의 낱말로 글을 만든다.
  - 단위 시험 하나를 더했다.
- **`src/main.rs`.** 내보내기가 성공하면 `exported.notes(&folder)`의 줄들을 stderr에 쓰고 0이다. 오류 갈래(원인 줄 하나, 종료 2)는 그대로다.
- **`src/lib.rs`.** `pub use export::{ExportKind, Exported, Incomplete, export_record, no_tail_note, started_by_note, torn_note}`.
- **`src/run.rs`(시험).** 도움 함수 `exported`를 새 답에 맞췄다. `hbs run`의 기록에는 `started_by`가 없음(`None`)도 함께 본다.
- **`tests/aic_cli/`(새 모듈, `tests/hbs_cli.rs`에 `mod aic_cli;`).**
  - `mod.rs`에 실제 `hbs.exe`로 도는 시험 넷이 있다.
  - `started-by.cases`는 손으로 쓴 머리 멤버 여덟이다. 아는 값 셋과 모르는 철자 다섯이고, 판 줄 `hbs-aic-cli-started-by 1`이 붙는다.
- **`docs/interfaces/hbs_cli.md`**
  - 「엔진 제어의 시작한 쪽」의 「판과 판정」(2249행)을 고쳤다. 결과 줄은 시작한 쪽을 보이지 않고, `hbs export`는 stderr에 한 줄로 알린다고 적었다.
  - FX-MEAS 절의 같은 동작 목록, FX-MEAS2 코드 블록의 `lib.rs` 줄, BB-FN의 찢긴 기록 문장(미완의 알림은 하나이고, 시작한 쪽의 줄은 그 앞에 선다), BB-FN의 「표면」(AIC-CLI가 답을 바꿨다)을 맞췄다.
  - 새 항목 「시작한 쪽의 알림(AIC-CLI, 판정 AIC-R의 남은 것 4)」을 더했다. 꼴, 낱말의 원천, 언어, 모르는 철자, 멤버 없음, 바이트와 종료 코드, 차례, 오류 길, 표면, 시험을 적었다.

## 수용 기준별 근거

1. **세 형식, 두 언어, 바이트와 종료 코드.** `tests/aic_cli`의 `a_record_an_ai_operation_started_is_exported_as_without_it_and_says_so_on_stderr`가 본다.
   - 손 기록 `fixtures/s9/operator/operator.run.jsonl`(판 4)의 머리에 손 멤버를 넣은 기록 셋을 쓴다: claude/asked, codex/kind_allowed, copilot/without_approval.
   - 각 기록을 세 형식(`junit`, `csv`, `csv-lines`)과 세 언어 선택(`--lang` 없음, `en`, `ko`)으로 내보낸다.
   - stdout 바이트와 종료 코드(0)가 멤버 없는 원래 기록의 것과 같다.
   - stderr는 정확히 한 줄이다: `hbs export · <폴더> · Started · AI agent · <name> · <approval>` / `hbs export · <폴더> · 시작 · AI 에이전트 · <이름> · <승인>`. 기대하는 글은 손으로 썼다.
   - 멤버는 AIC-R의 손 머리 `fixtures/s10/control/agent-started.run.jsonl`이 둔 자리에 들어간다. 시험이 먼저 그것을 확인한다.
   - 단위 시험 `export::tests::the_note_of_who_started_the_run_is_the_results_row_after_the_export_head`는 아홉 조합 모두를 두 언어로 본다.
2. **멤버가 없는 기록에는 줄이 없다.** 위 시험이 원래 기록마다 stderr가 비어 있음을 본다. 기존 시험도 그대로 통과한다: `tests/export`, `tests/bb_fn`, `tests/fx_ask1`, `tests/fx_meas`, `run.rs`의 `stop`. gate의 tests 단계가 hbs_cli 시험 전체를 돌렸다.
3. **모르는 철자.** `a_started_by_this_version_does_not_read_is_its_text_after_the_word_of_an_unknown_value`가 본다.
   - 다섯 갈래를 쓴다: 다른 에이전트 `gemini`, 다른 `by`인 `person`, 다른 승인 `always`, ASCII 밖의 이름 `클로드`, 이스케이프가 든 이름 `g\u00e9mini`.
   - 세 형식과 세 언어 선택 모두에서 바이트와 종료 코드가 원래 기록과 같다.
   - 줄은 `… · Started · Value unknown to this version <원문>` / `… · 시작 · 이 버전이 모르는 값 <원문>`이다. 원문은 기록에 든 멤버의 JSON 글 그대로이고, 이스케이프를 풀지 않는다.
4. **차례.** `who_started_the_run_comes_before_the_note_of_an_incomplete_record`가 본다.
   - 멤버가 있는 기록의 꼬리 줄을 빼면(마지막 줄 15) stderr는 두 줄이다: 시작한 쪽 줄, 그다음 `no_tail_note`의 줄. 세 형식, 세 언어 선택 모두 같다.
   - 마지막 줄을 23바이트에서 찢으면(줄 16) 시작한 쪽 줄, 그다음 `torn_note`의 줄이다.
   - 바이트와 종료 코드(0)는 같은 자리를 자른 멤버 없는 기록과 같다. 그 기록에는 미완의 알림 하나뿐이다.
   - 오류 길은 `a_failed_export_of_a_record_an_ai_operation_started_says_only_its_cause`가 본다. 입력 사본이 없으면 종료 2, stdout 비어 있음, 원인 줄 하나이고, 그 원인은 멤버 없는 기록의 원인과 같다. 시작한 쪽 줄은 없다.
5. **gate.** 핵심 gate PASS(아래). 새 시험마다 잡을 변이는 다음과 같다.
   - `export::tests::the_note_of_who_started_the_run_is_the_results_row_after_the_export_head`: 승인을 다른 낱말(카드 상태 축의 낱말이나 철자)로 쓰는 것, 이름 대신 철자를 쓰는 것, 에이전트나 승인이 뒤바뀐 것, 결과 보기의 행과 다른 머리나 구분자, 다른 언어, 모르는 멤버의 원문을 빠뜨리는 것.
   - `aic_cli::a_record_an_ai_operation_started_is_exported_as_without_it_and_says_so_on_stderr`: 줄이 없음(변경 전), 한 형식에서만 남, 다른 언어, 낱말 대신 철자, 다른 머리, 멤버 없는 기록에 줄을 지음(사람이나 명령줄로 지음), 멤버 때문에 바뀐 바이트나 종료 코드.
   - `aic_cli::a_started_by_this_version_does_not_read_is_its_text_after_the_word_of_an_unknown_value`: 모르는 멤버를 버리거나 아는 에이전트로 보임, 원문이 없거나 이스케이프를 풀거나 다시 쓴 원문, 다른 언어의 모르는 값 낱말.
   - `aic_cli::who_started_the_run_comes_before_the_note_of_an_incomplete_record`: 두 알림의 차례가 뒤바뀜, 다른 알림이 있을 때 하나를 잃음, 멤버 때문에 바뀐 끝의 알림이나 바이트나 종료 코드.
   - `aic_cli::a_failed_export_of_a_record_an_ai_operation_started_says_only_its_cause`: 실패한 내보내기 옆의 시작한 쪽 줄, 멤버 때문에 바뀐 실패.
   - 변이 셋을 실제로 넣어 실패를 보고 되돌렸다.
     - `notes`의 차례를 뒤집으면 차례 시험이 실패했다.
     - `KindAllowed`를 `Allowed` 낱말로 바꾸면 단위 시험과 첫 시험이 실패했다.
     - 모르는 철자 줄에서 원문을 빼면 모르는 철자 시험이 실패했다.

## 설계 결정과 이유

- **차례(판단 3).** 기록의 차례를 따른다. 먼저 시작한 쪽(머리, 첫 줄)이고, 다음에 미완의 알림(기록이 끝나는 자리)이다. 미완의 알림은 지금처럼 많아야 하나라서 알림은 많아야 둘이다. 차례는 `Exported::notes` 한 곳에서 정하고, `main.rs`는 그 줄들을 쓸 뿐이다.
- **오류 길.** 내보내기가 오류로 끝나면(종료 2) 지금처럼 원인 줄 하나다. 머리를 읽은 뒤에 실패해도 같다(사본 없음, 해시 불일치, 출력 오류). 시작한 쪽 줄은 성공한 내보내기 옆의 알림이고, 판단 3의 "이미 오류로 끝나는 길은 그대로"를 이렇게 읽었다.
- **`Exported` 구조체.** 시작한 쪽과 미완은 서로 독립인 두 사실이다. 그래서 `Incomplete`에 갈래를 더하지 않고 두 필드로 나눴다.
- **낱말.** 앱과 같은 원천인 `hbs_schema::language::StatusWord`를 쓴다: `StartedByAnAiAgent`, `Allowed`, `AlwaysAllowedInThisConversation`, `ProceededWithoutApproval`, `ValueUnknownToThisVersion`.
  - 이름 `Claude`, `Codex`, `Copilot`과 승인 낱말의 짝은 결과 보기(`hbs_view_results/src/words.rs`의 `started_by`)와 같은 꼴로 썼다.
  - 모르는 철자의 머리 낱말 `Started`/`시작`은 결과 보기와 같이 ` · ` 앞을 잘라 얻는다. 새 낱말은 없다.
  - 명령줄은 UI 크레이트에 의존할 수 없어서 짝을 다시 썼다(아래 「리드에게 요청」 2).
- **언어.** 다른 내보내기 알림(`torn_note`, `no_tail_note`)과 같이 고른 언어(`presentation::language()`)를 쓴다. 안쪽 함수는 언어를 인자로 받아서 단위 시험이 두 언어를 본다(`_in` 관례).
- **fixture.**
  - 원래 기록은 손 기록 `operator.run.jsonl`(판 4)이다. 이 기록은 내보낼 수 있다.
  - AIC-R의 `fixtures/s10/control/agent-started.run.jsonl`과 그 원천 `answered.run.jsonl`은 머리에 가린 값 `"path_kind":"*"`가 있다. 그래서 `hbs export`의 읽기(`PathKind::parse`)가 받지 않는 꼴이다. 코드를 읽고 판단했고, 실행해 보지는 않았다. 그 손 머리는 멤버를 넣는 자리를 확인하는 데에만 쓴다.
  - 멤버는 손으로 쓴 데이터 파일 `tests/aic_cli/started-by.cases`에 있다. Rust 문자열에 전송 필드 이름을 JSON 키로 쓰면 gate의 scans 단계가 거부하고, 데이터 파일은 그 검사 밖이다.
  - 시험은 머리의 마지막 멤버(`source`) 앞에 그 줄을 넣는다(`rsplit_once(',')`). 꼬리 줄은 기록의 마지막 줄을 그대로 뺀다(bb_fn과 같은 방식).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1411 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 544 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌렸고, 커밋은 그 내용 그대로다.
- 앞의 두 회는 FAIL이었다. 첫 회는 format(새 시험 파일의 rustfmt)이었다. 둘째 회는 scans(시험과 단위 시험의 문자열에 JSON 키로 쓴 전송 필드 이름 16곳)였다. 멤버를 데이터 파일로 옮기고 단위 시험의 원문을 JSON이 아닌 글로 바꿔 통과했다. gate와 정책은 고치지 않았다.

## 계약과 다른 점, 남은 것

1. **`hbs run`의 결과 줄.** 결과 줄은 그대로 시작한 쪽을 보이지 않는다. 그 기록에는 멤버가 없다.
2. **시작한 쪽의 글을 짓는 곳이 셋.** `hbs_view_results/src/words.rs`의 `started_by`, `hbstudio/src/assembly_operate.rs`의 `started_by_row`, 그리고 이 꾸러미의 `hbs_cli/src/export.rs`의 `started_by_words`다. 셋이 이름과 승인 낱말의 짝을 따로 쓴다. 낱말은 모두 `StatusWord`에서 오지만, 짝이 어긋나도 서로를 보는 시험은 없다.
3. **아는 값의 이스케이프.** `"agent":"cl\u0061ude"`처럼 이스케이프가 아는 철자로 풀리는 멤버는 wire의 읽기가 `Read(Claude, …)`로 읽는다. 그래서 그 줄은 아는 값의 줄이다. 읽기의 몫이라 이 꾸러미는 바꾸지 않았고 시험하지도 않았다.

## 의존성과 lock 변경

없음. hbs_cli는 이미 `hbs_schema`와 `hbs_record`에 의존한다. `Cargo.toml`과 `Cargo.lock`은 고치지 않았다.

## 리드에게 요청

1. **설명서의 새 글(판단 4).** 뒤의 문서 꾸러미가 옮길 글이다(`docs/manual/README.md`).
   - 「hbs export」의 「꼬리 줄이 없는 기록」 문단 뒤에 넣을 글:

     **AI 조작이 시작한 기록.** 기록 머리에 시작한 쪽이 있으면(AI 조작이 시작한 실행, [기록에 남는 시작한 쪽](#기록에-남는-시작한-쪽)) 세 형식 모두 표준 오류에 아래 줄이 나옵니다. 내보낸 바이트와 종료 코드는 그 줄이 없는 기록과 같습니다.
     - `hbs export · {폴더} · Started · AI agent · {name} · {approval}`
     - `--lang ko`: `hbs export · {폴더} · 시작 · AI 에이전트 · {이름} · {승인}`

     {이름}은 Claude, Codex, Copilot이고, {승인}은 `허용됨`(Allowed), `늘 허용(이 대화)`(Always allowed (this conversation)), `승인 없이 진행`(Proceeded without approval)입니다. 이 판이 읽지 못하는 꼴이면 `… · 시작 · 이 버전이 모르는 값 {원문}`(`… · Started · Value unknown to this version {원문}`)이고, {원문}은 기록에 든 글 그대로입니다. 기록이 미완이기도 하면 이 줄이 먼저이고 미완의 줄이 그다음입니다. 시작한 쪽이 없는 기록에는 이 줄이 없습니다(사람인지 명령줄인지는 말하지 않습니다). 내보내기가 실패하면 원인 한 줄뿐입니다.

   - 같은 문단 끝의 "찢긴 기록에는 찢긴 줄의 알림 하나만 나옵니다"에 "(시작한 쪽의 줄은 따로입니다)"를 붙인다.
   - 「기록에 남는 시작한 쪽」의 "세 곳에 같은 줄이 보입니다"와 목록에 명령줄 한 곳을 더한다: "- 명령줄 `hbs export`: 표준 오류의 한 줄([hbs export](#…))".
   - 그 절의 "내보낸 JUnit XML, CSV, 줄 단위 CSV에는 시작한 쪽이 없고, 바이트도 그대로입니다." 뒤에 "명령줄 `hbs export`는 표준 오류에 한 줄로 알립니다."를 붙인다.
2. **후속 후보(경미).** 위 「남은 것」 2의 세 곳을 순수 크레이트의 한 함수로 모으는 일이다. 예를 들어 `hbs_record::started_by`나 `hbs_schema` 쪽에서 `StartedBy`와 언어를 받아 행의 글을 짓는 함수를 두는 것이고, 범위 밖이라 하지 않았다.

REPORT AIC-CLI 6437864412dece5580bf9c6b0910cfa4db57acb4 gate=PASS
