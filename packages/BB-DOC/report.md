# BB-DOC 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 17 | package: BB-DOC | status: done
- branch: pkg/BB-DOC | commit: 78918f5ac2c143e7cdba27cc24f0fb641e3299a2 | gate: PASS

## 변경 요약

글만 고쳤다. 동작, 계약의 뜻, 기준 바이트는 바꾸지 않았다. 바뀐 파일은 둘이다: `docs/manual/README.md`, `docs/interfaces/hbs_view_review.md`. worktree는 깨끗하고 커밋은 하나다.

### 고친 자리 대조표 (행 번호는 커밋 78918f5a 기준)

| 지시 | 설명서·계약의 자리 | 고친 것 |
|---|---|---|
| 판 줄 | 3행, 80행 | main `c33f1b2`(2026-11-26)를 `5b70561`(2026-11-27, BB-FN·BB-FG 병합 뒤)로 |
| 1 남은 파일·남은 폴더 | 「빠른 시작 > 예제 열기」 177행 | 지우는 것은 앱이 만든 파일이다. 지우지 못하면 「남은 파일」·「남은 폴더」가 붙는다(환영 탭으로 이음) |
| 1 | 「환영 탭」의 「예제는 통째로…」 497~500행 | 다 쓰지 못한 파일도 지운다. 만드는 동안 파일을 쥐어 다른 프로그램은 읽기만 한다. 다른 프로그램의 파일은 지우지 않아 폴더가 남는다. 꼴은 「{경로} · {시스템의 글} · 남은 파일 {경로}: {원인} · 남은 폴더 {경로}: {원인}」. 곁의 이름 `{파일 이름}.hbs-rollback` |
| 1, 5 | 「새 프로젝트 > 닫기와 실패」 577~579행 | 옛 꼴 「· 남은 폴더 {경로 · 원인}」(BB-FG 검토 「계약의 문제」가 든 575행)을 지우고, 예제와 같은 꼴 「 · 남은 파일 {경로}: {원인}」, 「 · 남은 폴더 {경로}: {원인}」로 적었다. 원래 있던 빈 폴더에 파일이 남으면 다시 만들기가 「폴더가 비어 있지 않음 · {경로}」로 거부된다 |
| 1 | 「문제 해결 > 예제 폴더를 만들지 못할 때」 5123행 | 남은 파일·남은 폴더 문단, `.hbs-rollback` 경로의 뜻 |
| 1, 5 | 「화면 글 대조표 > 환영 탭의 글」 5569~5570행, 5586행 | 옛 행 「{원인} · 남은 폴더 {경로}: {원인}」(BB-FG 검토가 든 5528행 근처 표)을 두 행으로 나눴다: 「 · 남은 파일 {경로}: {원인}」 / `· Remaining file {path}: {cause}`, 「 · 남은 폴더 {경로}: {원인}」 / `· Remaining folder {path}: {cause}`. 본문이 새로 부르는 「폴더가 비어 있지 않음 · {경로}」와 같은 자리의 거부 둘도 짝으로 더했다 |
| 2 기록 미완 | 「결과 보기 > 실행 기록 내보내기」 2030행 | 「내보냄 · {형식} · {경로}」 뒤의 「 · 기록 미완」. 찢긴 기록이면 「 · 찢긴 마지막 줄 · {경로} · {n}행 · {바이트 수}바이트 · {바이트}」가 더 붙는다. 경고 아이콘, 세 형식 같음, 바이트 그대로. 줄 단위 CSV의 미완은 이 줄로 본다. `hbs export`의 stderr로 이음 |
| 2 | 「결과 보기 > 끝까지 쓰이지 않은 기록」 1919~1924행 | 꼬리 줄만 없는 기록(찢긴 줄 행 없음)을 더하고 내보냄 줄로 이음 |
| 2 | 「문제 해결 > 기록이 기록 미완으로 열릴 때」 5286행 | 꼬리 줄만 없는 기록에는 찢긴 줄 행이 없다 |
| 2 | 「화면 글 대조표 > 결과」 6011행 | 「 · 기록 미완」, 「 · 기록 미완 · 찢긴 마지막 줄 · …」 / `· Incomplete record`, `· Incomplete record · Torn last line · {path} · line {n} · {count} bytes · {bytes}` |
| 3 hbs export | 「hbs export」 4471~4472행, 4477행 | 찢긴 기록에는 알림이 하나다. 앱에서 같은 기록을 내보내면 「내보냄 · … · 기록 미완」(영어 `Exported · … · Incomplete record`)이 보인다. 줄 단위 CSV 항목에 앱의 줄을 이음 |
| 3 hbs engine | 「hbs engine」 4565~4566행 | EOF와 심장박동 만료로 끝나면 지금 판은 0이고, 이 코드는 아직 정하지 않았다(계약 `hbs_cli.md` 22.5의 표, 판정 「BB-FN」 요청 1). 앱의 「끝남 · 제어 상실 · {이유}」와 이유 철자 넷, 이유별 엔진 종료 코드(`output_failed`·`protocol_fault`는 2, `eof`·`heartbeat_expired`는 0) |
| 3 | 「종료 코드」 표의 `engine` 행 4414행 | 0 칸에 「지금 판은 제어 입력의 끝과 심장박동 만료도 0」, 2 칸에 제어 오류의 세 갈래 |
| 3 | 「실행 상태의 흐름」 1741행, 「용어 풀이 > 제어 상실」 5399행 | {이유}에 `protocol_fault`(받을 수 없는 제어 줄)를 더했다. 앞에는 셋만 있어서, `hbs engine`이 2로 끝나는 갈래가 앱 쪽 글에 없었다 |
| 4 저장 곁 파일 | 「원문 편집기 > 저장과 디스크의 변경」 822~836행 | 새 문단 「저장 중에 끝난 프로세스가 남기는 파일」. `.hbs-save-{프로세스 번호}-{번호}.tmp`(새 바이트)와 `.old`(옛 바이트), 끝난 때 다섯 줄의 표(계약 `hbs_files.md` 「프로세스가 끝나도」의 표 그대로), 이름에 대상이 없음, 앱이 알리지도 지우지도 않음, 같은 이름의 뒤 저장은 덮지 않고 실패함, 전원 꺼짐과 OS 멈춤은 확인하지 않음 |
| 4 | 「문제 해결 > 저장과 설정 파일」 5143~5146행 | 새 항목 「폴더에 `.hbs-save-….tmp`나 `.hbs-save-….old` 파일이 보일 때」 |
| 4 | 「지금 판의 한계 > 화면과 동작」 6446행 | 앱이 곁 파일을 찾아 알리거나 지우지 않는다(판정 「BB-FN」 요청 2, 후속 후보) |
| 5 F1 항목 자리 | `docs/interfaces/hbs_view_review.md` FX-UI2b 절 17~21행 | 절의 「시험:」 문장을 문단 끝에서 BB-FG 항목 뒤로 옮겼다. BB-FG 항목은 FX-UI2b 절 안의 하위 항목으로 남고 파일 끝 줄이 아니다. 차례는 문단, 항목, 절의 시험 줄이고 `hbs_files.md` 「FR 수정 FX-CLI」 절과 같은 꼴이다. 옮긴 시험 줄에 그 시험이 보는 것(목록 행과 상세의 줄 비교)을 괄호로 적고, 보이는 줄만 짓는 것은 위 항목의 시험이 본다고 적었다 |

## 수용 기준별 근거

1. **위 1~5마다 고친 자리가 대조표에 있다.** 위 표에 있다. 5의 `hbs_station.md`, `hbs_view_bench.md`, `hbstudio.md`, `hbs_workspace.md` 몫은 지시대로 고치지 않았다(AIC-C의 몫).
2. **설명서의 화면 글이 코드의 글과 같다.** 대조한 표본(코드는 base 5b705619의 파일)이다.
   - 남은 파일·남은 폴더
     - `crates/hbs_workspace/src/made.rs` 127~128행 `" · Remaining file {}: {}"` / `" · 남은 파일 {}: {}"`, 136~137행 `" · Remaining folder {}: {}"` / `" · 남은 폴더 {}: {}"`.
     - 원인은 `io_text_in`이 낸다. 시스템의 글이고, 비었으면 `System error {code}` / `시스템 오류 {code}`다.
     - 시험 `example::tests::a_made_file_that_cannot_be_removed_is_named_with_the_first_cause`는 두 언어의 글이 `{b} · EXAMPLE disk full · 남은 파일 {b}: `로 시작하고 ` · 남은 폴더 {root}: `를 담는지 본다. 설명서의 「{경로} · {시스템의 글} · 남은 파일 {경로}: {원인} · 남은 폴더 {경로}: {원인}」과 차례가 같다.
   - 첫 원인
     - 예제: `example.rs`의 `format!("{} · {error}", path.display())`.
     - 새 프로젝트: `place.rs`의 `system(&path, &failure)` = `"{} · {}"`(경로, 시스템의 글).
     - 둘 다 「{경로} · {시스템의 글}」이다.
   - 새 프로젝트의 실패 줄: `crates/hbs_view_dut/src/new_project.rs` 1093~1094행 `"Save failed · {}"` / `"저장 실패 · {}"`.
   - 비켜 둘 이름
     - `made.rs` 34행 `ASIDE_END = ".hbs-rollback"`.
     - `remove_held`는 옮기지 못하면 원래 경로를, 지우지 못하면 비켜 둔 경로를 `Left`로 준다. 설명서의 「옮긴 뒤 지우지 못했으면 그 이름, 옮기지 못했으면 원래 이름」과 같다.
   - 자리 거부
     - `place.rs` 115~116행 `"Folder not found · {}"` / `"폴더 없음 · {}"`, 132~133행 `"The folder is not empty · {}"` / `"폴더가 비어 있지 않음 · {}"`, 143행 `"Not a folder · {}"` / `"폴더가 아님 · {}"`.
     - 시험 `a_made_file_left_in_a_folder_that_was_there_is_named`는 다시 만들기의 거부를 `폴더가 비어 있지 않음 · {root}`로 본다.
   - 내보냄 줄
     - `crates/hbs_view_results/src/view/export.rs` 266~267행 `"Exported · {} · {}{incomplete}"` / `"내보냄 · {} · {}{incomplete}"`.
     - `incomplete_words`는 `" · "`와 `Incomplete record` / `기록 미완`(`RECORD_INCOMPLETE`)을 붙인다. 찢긴 기록이면 그 뒤에 `" · "`와 `words::torn_line`을 붙인다(`words.rs` 718~719행 `"Torn last line · {} · line {} · {} bytes · {bytes}"` / `"찢긴 마지막 줄 · {} · {}행 · {}바이트 · {bytes}"`).
     - 아이콘은 `Icon::Warning`이고, 붙는 글이 비면 `Icon::Info`다(259·261행).
     - 시험 `results::bb_fg::the_export_of_a_record_that_did_not_end_says_so`의 기대 ` · 기록 미완 · 찢긴 마지막 줄 · {경로} · 32행 · 7바이트 · …`, ` · Incomplete record · Torn last line · {경로} · line 32 · 7 bytes · …`가 설명서·대조표의 꼴과 같다.
   - `hbs export`의 알림: `crates/hbs_cli/src/export.rs` 133~134행(`torn_note`)과 146~147행(`no_tail_note`)의 글이 설명서 「hbs export」의 네 줄과 글자 그대로 같다. BB-FN이 적은 줄이고 이번에 바꾸지 않았다.
   - 엔진 종료 코드: `crates/hbs_cli/src/engine_control.rs` 421~423행 `errs`는 `OutputFailed | ProtocolFault`만 `Errored`(2)로 센다. `eof`, `heartbeat_expired`는 `Closed`(0)다. 설명서 「hbs engine」의 이유별 코드와 같다.
   - 앱의 제어 상실 줄
     - `crates/hbs_runs/src/lib.rs` 346~350행 `"{} · {} · {}"`(끝남, 제어 상실, `reason.as_str()`).
     - 철자는 `crates/hbs_record/src/stage_three.rs` 244~245행의 `eof`, `heartbeat_expired`, `output_failed`, `protocol_fault`다.
     - 시험 `runs::state_words`가 `끝남 · 제어 상실 · heartbeat_expired` / `Finished · Control lost · heartbeat_expired`를 본다.
   - 저장 곁 파일
     - 이름: `crates/hbs_files/src/save.rs` 105행 `.hbs-save-{pid}-{number}.tmp`, 319행 `target.temporary.with_extension("old")`(= `.hbs-save-<pid>-<n>.old`).
     - 남는 것의 표는 계약 `docs/interfaces/hbs_files.md` 1154~1160행의 표를 사람의 말로 옮긴 것이다.
     - 견주는 저장(`Unchanged`, `Seen`)을 쓰는 곳은 넷이다: 문서 저장(`hbs_workspace/src/documents.rs`), 설정(`settings.rs`), 내보낸 파일의 바꾸기(`hbs_run_store/src/export_file.rs`), `hbs fmt`(`hbs_cli/src/fmt.rs`).
   - 앱이나 `hbs.exe`를 실제로 띄워 글을 보지는 않았다. 코드의 글과 그 글을 단언하는 시험을 읽어 맞췄다.
3. **핵심 gate PASS.** 아래.

## 설계 결정과 이유

- **설명서의 꼴.** 다른 꼬리 글(「 · 되살림」 같은 것)처럼 앞에 공백을 둔 낫표로 적었다. 대조표도 꼬리 행 둘로 나눴다. 첫 원인은 시스템의 글이라 두 언어에서 같으므로 표에 넣지 않았다.
- **앱 쪽 글에 `protocol_fault`를 더함.** 지시 3(명령줄과 앱의 글이 함께 읽히는지)을 보다가 찾았다. 엔진이 2로 끝나는 주된 갈래가 앱의 「끝남 · 제어 상실 · {이유}」 이유 목록에 없었다. 앱은 기록의 철자를 그대로(`as_str`) 보이므로 동작은 같고 글만 맞췄다.
- **EOF와 심장박동의 0.** 계약이 정하지 않았고, 판정은 지금 0으로 두었다. 그래서 설명서에는 「지금 판은 0, 아직 정하지 않음」으로 적었다. 실행은 제어 상실로 중단된다는 것(계약 22.5절 첫 표)도 함께 적어, 0이 성공으로 읽히지 않게 했다.
- **저장 곁 파일의 안내.** 계약 표의 다섯 자리를 그대로 옮기고, 사람이 할 일(이름 바꾸기, 지우기)만 더했다. 계약의 시험은 프로세스 종료만 보므로, 전원 꺼짐과 OS 멈춤은 「아직 확인하지 않았습니다」로 적었다.
- **`hbs_view_review.md`.** 절을 통째로 옮기지 않고 절 안에서 시험 줄만 옮겼다. 절의 차례가 그대로이고 변경이 가장 작다. 다른 계약 문서의 「문단, 하위 항목, 시험 줄」 꼴과 같다.

## gate 출력

```
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

첫 시도는 gate가 돌지 않았다. 출력을 없는 `target\` 폴더의 파일로 보내려다 리다이렉트가 실패했기 때문이다. 그다음 리다이렉트 없이 돌린 것이 위의 PASS이고, 커밋한 트리는 그 gate가 본 트리다.

## 계약과 다른 점, 남은 것

- 계약의 뜻은 바꾸지 않았다. `hbs_view_review.md`는 줄의 자리만 바꾸고, 옮긴 시험 줄에 그 시험이 보는 것을 괄호로 적었다.
- 범위 밖이라 그대로 둔 것: BB-FG 검토 F1의 `hbs_station.md`, `hbs_view_bench.md`, `hbstudio.md`, `hbs_workspace.md`(지시대로 AIC-C의 몫). `hbs_workspace.md` 시험 목록의 「`example`의 `#[cfg(test)]` 두 시험」(지금은 넷)도 그 몫이다.
- 설명서에 아직 없는 것: BB-FG의 라벨 `통전 기록부 읽기 번호를 모두 사용함` / `ledger read numbers exhausted`(Station의 실패 이유)가 대조표에 없다. 이 꾸러미의 다섯에 들지 않고 닿지 않는 갈래(2^64)라 넣지 않았다. 새 상태 낱말은 없다.
- 소유자 확인 필요: 없음(화면 변경 없음).
- `%LOCALAPPDATA%\hbstudio`, 다른 worktree(g2 포함), 조율 worktree에는 쓰지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`통전 기록부 읽기 번호를 모두 사용함`을 대조표에 넣을지.** BB-FG의 새 라벨이다. 닿지 않는 갈래라 이번에는 넣지 않았다.

REPORT BB-DOC 78918f5ac2c143e7cdba27cc24f0fb641e3299a2 gate=PASS
