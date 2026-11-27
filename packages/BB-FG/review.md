# BB-FG 검토
- reviewed_commit: 13bbb096a31f6db2f1abb8481ea348d846891234 | base: a603a55fd4df162b2ea5e4a10bb3bb412704f61c | verdict: PASS

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`(Rev 17), `brief.md`, `scope.txt`, `report.md`, `packages/BB-X/review.md`의 BB-X-2·4·5·6·7·9, `packages/FR/judgment.md`의 「FX-SAFE」「FX-SAFE2」「FX-SAFE3」「BB-X」「BB-FN」「BB-FG」 절, `packages/FR/fix-common.md`.
- `git diff a603a55f...13bbb096` 32개 파일 전부(크레이트 7개의 코드와 시험, 계약 문서 7개). 가지에는 커밋 하나(13bbb096)뿐이고 worktree HEAD가 그 커밋이다.
- 범위: 바뀐 경로가 모두 `scope.txt`의 `path` 줄 안에 있다. 보호 경로, `Cargo.toml`, `Cargo.lock`은 바뀌지 않았다. 지시가 고치지 말라고 한 `hbs_files`, `hbs_cli`, `hbs_record`, `hbs_run_store`, 설명서는 바뀌지 않았다.
- 차이 밖에서 본 것:
  - 트리 전체에서 `note_ledger`, `begin_ledger_read`, `note_ledger_read`를 부르는 곳을 찾았다. 제품 코드에서는 조립과 벤치 패널만 부르고, 다른 꾸러미 범위의 크레이트는 부르지 않는다.
  - 패널이 Station 사건을 받아 `self.ledger`를 Station의 값으로 맞추는지 봤다(`hbs_view_bench/src/lib.rs` 331·452행).
  - 엔진 세대가 바뀌어도 `ledger`가 이어지는지 봤다(`hbs_station/src/bench.rs` 166행).
  - 상태 표시줄의 `set_safety_offered`가 Station 스냅샷에서 오는지 봤다(`assembly.rs` 719행).
  - `hbs_files::rename_handle_no_replace`의 계약(DELETE 접근, 덮지 않음, 절대 경로)을 봤다.
  - `RowChanges::lines`와 `ReviewRow::before/after`의 타입을 봤다. 둘 다 `Arc`나 `SharedString`이라 render의 복제가 싸다.
  - 단계 보기에서 `built`와 `frame.cards`가 같은 곳에서 오는지 봤다(`view.rs` 522행).
  - 결과 화면 내보내기의 다른 진입점이 없는지 봤다(`export_record`를 부르는 앱 코드는 `hbs_view_results`뿐).
  - fixture `fixtures/s9/safe/energize.json`의 내용이 시험이 기대하는 채널(desk3, psu1, output, 1 main, 2 aux)과 맞는지 봤다.
- main(fd78b2da, BB-FN 병합)과 비교했다. BB-FN이 바꾼 14개 파일 가운데 BB-FG가 바꾼 파일은 없다.
- 이 차이에서 새로 생긴 `unwrap`, `expect`, `allow`, `let _ =`, 기본값 채우기를 찾았다. 시험 밖에서는 `export.rs`의 `unwrap_or_default()` 하나(바로 위 247행의 가드 때문에 닿지 않음)와 `made.rs`의 `aside`(경로가 늘 `root.join(이름)`이라 닿지 않음)뿐이다.
- private 값: 새 시험의 경로는 모두 testkit의 scratch 폴더이고, 이름은 기존 fixture의 desk3·psu1, `C:\EXAMPLE\peer.exe`, `EXAMPLE` 글뿐이다. 보고에도 사용자 경로가 없다.
- 장비 안전(3절): 실장비, 포트, TCP, GUI를 여는 것이 없다. 통전 기록부의 뜻(무엇이 남은 채널인가)은 바뀌지 않았고, 읽기의 차례만 바뀌었다.
- cargo, gate, 시험, 변이는 돌리지 않았다(지시대로). gate PASS와 변이 실행 결과는 보고의 주장이다.

## 수용 기준 대조

| 기준 | 판단 | 근거 |
|---|---|---|
| 1. 지적마다 재현 시험, 잡는 변이 | 충족 | 아래 지적별 행. 보고가 변이마다 실행했는지를 밝혔다 |
| 2. BB-X-4: 끝나는 차례를 바꿔 가며, 시작과 패널의 읽기가 섞인 경우 | 충족 | 아래 참고 |
| 3. BB-X-5·9: 다른 작성자의 파일을 남김, 이미 있던 빈 폴더에서 지우지 못한 부분 파일을 알림 | 충족 | 아래 참고 |
| 4. BB-X-6·7: render의 일이 줄 수·카드 수에 비례하지 않음을 창 없는 시험으로 | BB-X-6 충족, BB-X-7 일부 | 아래 참고, F2 |
| 5. 핵심 gate PASS | 보고의 출력 | 다시 돌리지 않았다 |

**기준 2(BB-X-4)의 근거.**
- `hbs_station` `ledger_order`: 짝 여섯과 끝 차례 둘을 돌린다. 받지 않은 읽기는 `false`이고 사건이 없다.
- 패널 시험 둘: 패널의 진짜 읽기를 옛 쪽과 새 쪽에 각각 둔다.
- `hbstudio` 시험 둘: 진짜 시작·패널의 읽기와 Station의 공개 표면으로 만든 읽기를 섞고, 두 차례를 본다.
- 진짜 시작 읽기와 진짜 패널 읽기의 차례끼리를 내용이 다르게 바꿔 보지는 않는다. 보고가 그 한계와 까닭을 밝혔다.
- 그래도 차례를 정하는 곳은 Station 하나다. 그리고 `hbstudio` 시험 1은 어느 읽기든 번호 없이 주거나 번호를 끝에서 받으면 실패한다(단, F3).

**기준 3(BB-X-5·9)의 근거.**
- `another_writers_file_is_not_removed*`: 만드는 동안 다른 작성자의 바꾸기·지우기·덮어쓰기가 거부되고, 그 작성자의 파일이 바이트 그대로 남는다. 없던 폴더와 있던 빈 폴더 둘 다다.
- `a_made_file_left_in_a_folder_that_was_there_is_named`: 있던 빈 폴더에서 `남은 파일 {경로}: {원인}`을 두 언어로 알리고, 다시 만들기는 `폴더가 비어 있지 않음`으로 거부된다.
- 이 두 BB-X-9 시험은 비켜 둘 이름을 막아 둔다. 그래서 핸들을 닫은 뒤 원래 이름으로 지우는 변이도 잡는다. 그 변이에서는 파일이 지워져 `남은 파일`이 나오지 않는다.

**기준 4의 근거.**
- BB-X-6: 비교 1200줄 가운데 그린 바뀐 줄이 20 이하다. 스크롤하면 마지막 줄에 닿는다. 보고는 모든 줄을 그리는 변이에서 1200이 나와 실패했다고 적었다.
- BB-X-7: F2.

**지시의 판단 대조.**
- 판단 1(BB-X-4): 충족.
  - 번호는 배경 읽기를 띄우기 전에 받는다(`assembly_bench.rs` 262행, `hbs_view_bench/src/lib.rs` 621행).
  - Station은 `read.0 <= ledger_held`인 읽기를 받지 않는다. 실패한 읽기도 같은 규칙을 따른다.
  - 패널의 행과 줄, 연결 없는 [안전 상태로]의 가용성, 상태 표시줄은 모두 `BenchSnapshot::ledger` 한 값에서 온다.
- 판단 2(BB-X-5): 충족.
  - 만든 파일을 `FILE_SHARE_READ`로 열어 두어 다른 작성자가 그 이름을 바꿀 수 없다.
  - 되돌리기는 핸들로 `<이름>.hbs-rollback`으로 비켜 두고 지운다. 비켜 둘 이름이 막혔으면 그 파일은 남고 알린다.
  - 남는 틈(닫은 뒤 지우기 전, 비켜 둔 이름)은 보고와 계약 글에 있다. 판정이 이미 후속 후보로 정했다.
- 판단 3(BB-X-9): 충족. `made::failure`를 예제와 새 프로젝트가 같이 쓴다.
- 판단 4: 충족.
  - 상세의 글과 차례, 색은 같다. `uniform_list`는 초점을 받지 않는다.
  - 단계 보기 띠의 글은 같고, `painted_text`로 감쌌을 뿐이다.
- 판단 5: 충족.
  - ` · 기록 미완`과 찢긴 줄의 행은 기록의 행이 쓰는 함수와 같은 것을 쓴다(`RECORD_INCOMPLETE`, `words::torn_line`). 아이콘은 Warning이다.
  - 새 상태 낱말은 없다. 줄 단위 CSV는 손 기준 `RAILS_LINES`와 같은 바이트다.
- 공개 표면: 더하기만 했다(`LedgerTicket`, `begin_ledger_read`, `note_ledger_read`). `note_ledger`는 서명이 같고 뜻만 좁혀졌으며, 범위 밖에서 부르는 곳이 없다.

## 결함

F1 [경미] `docs/interfaces/hbs_station.md` 「기록부의 읽기(수정 회차 1의 F2)」의 첫 문장, `hbs_view_bench.md` 「한 읽기」의 "Station에 준다(`Station::note_ledger`)", `hbstudio.md` 「읽기」의 "(`hbs_view_bench::ledger::reading`, `Station::note_ledger`)". 계약의 일관성.
   실패 방식: 세 문서의 윗 항목은 그대로 남아, 모든 읽기를 `note_ledger`로 준다고 적는다. 바로 아래에 더한 「읽기의 차례」는 배경 읽기가 `note_ledger_read`로 주고 `note_ledger`는 곧바로 끝나는 읽기뿐이라고 적는다. 윗 항목대로 배경 읽기를 `note_ledger`로 주는 새 읽는 곳을 만들면, 그 읽기는 끝날 때 시작한 모든 읽기보다 늦은 읽기로 세어진다. 늦게 끝난 옛 읽기가 다시 더 최근 읽기를 덮는다(BB-X-4의 실패 방식 그대로). 기대는 윗 항목과 아랫 항목이 같은 규칙을 말하는 것이다.
   같은 꼴의 작은 어긋남이 둘 더 있다. `hbs_workspace.md` 시험 목록은 "예제는 `example`의 `#[cfg(test)]` 두 시험이다"라고 적지만 지금은 넷이다. `hbs_view_review.md`의 새 항목은 다루는 절(FX-UI2b) 안에 있지만 그 절이 파일의 마지막이라 파일 끝 줄이다(보고는 "파일 끝에 붙이지 않았다"고 적었다).

F2 [경미] `crates/hbs_view_steps/tests/steps/bb_fg.rs` `the_chosen_card_is_named_by_the_index_of_this_files_cards`. 수용 기준 4의 BB-X-7 몫("render가 하는 일이 … 카드 수에 비례하지 않음을 창 없는 시험으로 본다").
   실패 방식: 이 시험은 옛 훑기를 다른 파일의 같은 줄 식별자 카드 때문에 생기는 정확성 결함으로 잡는다. 그런데 render 안에서 `built.cards`를 이 파일로 걸러 처음부터 훑는 변이(`find(|c| c.source.file == file && c.source.line == line)`)를 넣으면 `카드: Mine`이 그려지고 시험은 통과한다. 카드 수에 비례하는 일이 render에 돌아와도 잡는 시험이 없다. 보고가 함께 든 `large_projection_and_repeat_are_virtualized`는 그린 행 수를 본다. 이 찾기는 보지 않는다. 기대는 기준 4의 문장대로 카드 수와 render의 일의 관계를 보는 확인이다. 할당 없는 비교라서 창 없는 관찰 수단이 없을 수 있다. BB-X-7은 판정이 경미로 낮춘 지적이다. 받아들일지는 주도 세션이 정한다.

F3 [경미] `crates/hbstudio/tests/bb_fg/ledger.rs` `the_start_and_panel_reads_that_end_after_a_later_read_leave_its_channels`. 시험의 질(시험이 잡는 변이가 스케줄러에 기댐).
   실패 방식: 시험은 주 창이 열릴 때까지 `executor().tick()`을 돌린 뒤 늦은 읽기를 준다. 그런데 그때 시작의 읽기와 패널의 첫 읽기가 아직 끝나지 않았다는 전제는 단언하지 않는다. gpui 시험 스케줄러는 `tick`마다 실행할 일을 씨앗에 따라 고르고, 배경 일도 고른다. 그래서 다른 씨앗에서 시작의 읽기가 이 고리 안에서 끝나면 결과가 달라진다. "조립이 번호 없이 줌" 변이를 넣어도 그 결과가 늦은 읽기보다 먼저 들어가 덮이고 시험은 통과한다. 보고는 기본 씨앗에서 그 변이가 실패하는 것을 봤다고 적었다. 기대는 전제가 무너지면 시험이 실패하거나 그 사실을 드러내는 것이다.

## 계약의 문제

- **판단 1의 문장과 구현의 규칙.**
  - 판단은 "늘 가장 늦게 시작한 읽기의 결과를 따른다"이다. 구현은 "받은 읽기 가운데 가장 늦게 시작한 읽기"다.
  - 그래서 가장 늦게 시작한 읽기가 아직 끝나지 않았을 때 그보다 앞서 시작한 읽기가 끝나면, 그 결과가 잠시 보인다.
  - 보고의 이유는 받아들일 만하다. 패널의 다시 읽기가 앞 작업을 버리거나 창이 닫히면 끝나지 않는 읽기가 생기고, 그것을 기다리면 그 사이 끝난 읽기를 모두 버리게 된다.
  - 가장 늦게 시작한 읽기가 끝나면 그 뒤로는 그 결과가 남는다. 판단의 뜻에 맞는다고 본다.
  - 주도 세션이 이 해석을 확인하기를 권한다.
- **설명서(범위 밖, 문서 꾸러미 BB-DOC 몫).**
  - `docs/manual/README.md` 575행이 새 프로젝트의 지우기 실패를 옛 꼴 「· 남은 폴더 {경로 · 원인}」으로 적는다. 이 꾸러미가 꼴을 `남은 폴더 {경로}: {원인}`으로 바꿨으므로 지금은 틀린 글이다.
  - 보고의 요청 2는 새 글(`남은 파일`, ` · 기록 미완`)만 든다. 바뀐 남은 폴더 꼴은 "계약과 다른 점"에만 있다. BB-DOC가 575행과 5528행 근처의 표도 함께 보아야 한다.

## 확인하지 못한 것

- cargo, gate, 시험, 보고가 적은 변이 실행. 돌리지 않았다.
- Windows 공유 모드의 동작. 코드와 문서를 읽고 맞다고 판단했다. 그 동작은 다음과 같다.
  - `FILE_SHARE_READ`로 연 파일에는 다른 작성자의 덮는 이름 바꾸기, 지우기, 쓰기가 거부된다.
  - 같은 핸들의 `FileRenameInfo`는 대상이 폴더일 때 덮지 않고 실패한다.
  - 보고의 시험 결과는 그 동작이 맞다는 주장이다.
- 진짜 시작 읽기와 진짜 패널 읽기가 서로 다른 내용을 읽고 서로 다른 차례로 끝나는 경우. 보고가 밝힌 한계이고 시험으로 보이지 않는다. 번호가 바닥나는 갈래(2^64)는 시험이 없다. 지금은 닿지 않는다.
- 화면(소유자 확인 필요):
  - 변경 검토 상세의 192 px 목록이 240 px 상세 안에서 겹친 스크롤로 보이는 모양.
  - 단계 보기 띠의 `카드: …`.
  - 결과 화면 내보내기 줄의 Warning 아이콘과 긴 찢긴 줄 글.
  - 시작할 때 기록부 알림과 물음이 한 번씩 뜨는지.
- main(fd78b2da)과 합친 트리는 짓지 않았다. 겹치는 파일은 없다.

REVIEW BB-FG 13bbb096a31f6db2f1abb8481ea348d846891234 verdict=PASS
