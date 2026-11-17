# T073 r1 리뷰
- task: T073-close-unsaved | round: 1 | reviewed_commit: e478d4a5fe6fb73e5439788ca4f188b8a33699e8
- main_at_review: 80549f9078fc041ad1989613822e9aa4a821c735 | merge_tree: 0955b7574b6f6ae954ca0ec33c470afa62c09b2f
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`) | 리뷰 깊이: 전체

## 수행한 검증

### 시작 조건과 시험 병합

- dev-b가 유휴가 된 뒤 확인했다: 보고서 `status: done`, 보고한 커밋이 dev-b worktree의 HEAD와 같다, 작업 트리가 깨끗하다. `START T073 r1`을 보냈다.
- 기준은 cd15706이고 main은 80549f9로 앞서 있다. main에 detached로 서서 e478d4a를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 0955b7574b6f6ae954ca0ec33c470afa62c09b2f다.
- **바뀐 경로.** 다섯이고 모두 수정 가능 경로 안이다.
  - `crates/hbstudio/src/main.rs`
  - `crates/hbstudio/src/close.rs`(새)
  - `crates/hbstudio/src/close/tests.rs`(새)
  - `crates/hbs_view_source/src/view.rs`
  - `crates/hbs_view_source/src/tests.rs`
  - 매니페스트와 lock은 그대로다.

### gate

- 시작 전 여유 commit은 11.7 GiB였다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(`-Tree` 리뷰 worktree, `-ChangeBase` 80549f9). PASS다.
- 시험 결과 줄의 합은 862 passed, 0 failed, 0 ignored다. FAILED는 0이다.
- 판정 직전에도 main은 80549f9 그대로였다.

### 두 번째 맥락

- 시험은 `target\` 아래에 가짜 CSV를 쓰고, 읽기 전용 속성을 켜고, 바깥에서 고치고, 지운다.
- 그래서 Git Bash에서 띄운 PowerShell(이 맥락에서는 SeBackupPrivilege·SeRestorePrivilege가 켜져 있다)로 `cargo test --locked -j 4 -p hbstudio -p hbs_view_source`를 한 번 더 돌렸다. 19 + 17 + 3이 모두 통과했다.
- gate 맥락(PowerShell 도구)에서는 두 권한이 꺼져 있다. 읽기 전용 실패 시험은 두 맥락에서 같은 결과다.

### 읽은 것

- **두 길이 한 판단을 거친다.**
  - 창의 닫기 요청은 `on_window_should_close` → `CloseGuard::request`다.
  - 앱 메뉴 "종료"도 같은 `request`를 부르고, 참일 때만 `remove_window`한다. `cx.quit()`를 직접 부르지 않는다. 마지막 창이 닫히면 기존 `on_window_closed`가 종료를 한 번 요청한다.
- **미저장의 범위**(결정 2)
  - 프로젝트의 `documents()` 전부의 `dirty`·`saving`을 본다. 보이지 않는 문서도 든다.
  - 원문 뷰의 새 조회 `uncommitted_documents()`도 합친다. 보이는 문서의 줄 편집(숨긴 것 포함)과, 확정을 보냈으나 결과가 아직 없는 문서다.
  - 줄 편집은 늘 보이는 문서의 것이다. 보이는 문서가 바뀌면 원문 뷰가 기존대로 그 입력을 버린다. 보낸 확정은 `pending_edits`가 결과가 올 때까지 원래 문서로 쥔다.
- **포그라운드.** 닫기 콜백 안의 일은 메모리 읽기뿐이다(`snapshot()`, `disk_observation()`). 저장은 기존 `DocumentCommand::Save` 요청이다. 타이머와 되풀이 확인이 없다.
- **저장 완료의 관찰**
  - 모델은 완료마다 `DocumentEvent`를 낸 뒤 응답을 보낸다(`hbs_project/src/service.rs` 377행).
  - 가드는 `Saved`를 이 사건으로 받는다. 요청이 거절되거나 채널이 닫혀 사건이 없는 경우는 응답 future의 오류로 받는다. 그래서 기다림이 끝나지 않는 갈래를 찾지 못했다.
- **대화**
  - 보통은 `Ok("저장하고 닫기")`, `저장하지 않고 닫기`, `Cancel("취소")`의 순서다.
  - 줄 편집이 있으면 `Cancel("취소")`, `저장하지 않고 닫기` 둘이다. 버리기가 기본이 되지 않는다.
  - 답이 없거나 답의 번호가 단추 밖이면 취소다.
- **표시 한도.** `DOCUMENT_LIMIT = 8`에 근거 주석이 있다(ST-3). 같은 파일 이름이 둘 이상이면 경로 전체를 보인다.

### 변이

`cargo test --locked -j 4 --no-fail-fast -p hbs_view_source -p hbstudio`로 하나씩 돌렸다(PowerShell, 시작 전 여유 commit 10.6 GiB). 끝날 때마다 원래 바이트로 되돌렸다. 시험이 실패한 변이가 남긴 `target\t073-close-*` 폴더 35개는 변이를 돌린 시간(20:21~20:29)에 만들어진 것만 지웠다. 끝난 뒤 worktree는 깨끗하다.

| # | 변이 | 결과 |
|---|---|---|
| M1 | 보이는 문서만 미저장으로 셈 | 잡힘(1개) |
| M2 | 답 없음을 "저장하지 않고 닫기"로 | 잡힘(1개) |
| M3 | 저장 실패나 새 미저장이 있어도 닫음 | 잡힘(2개) |
| M4 | 버리기가 진행 중인 저장을 기다리지 않음 | 잡힘(2개) |
| M5 | 묻는 동안 두 번째 대화를 엶 | 잡힘(2개) |
| M6 | 메뉴 "종료"가 `cx.quit()`를 바로 부름 | 잡힘(1개) |
| M7 | 확정하지 않은 줄 편집을 무시 | 잡힘(2개) |
| M8 | 줄 편집이 있어도 "저장하고 닫기" 단추를 둠 | **살아남음(F2)** |
| M9 | 저장 뒤의 새 미저장을 무시 | 잡힘(1개) |
| M10 | 보낸 확정의 응답 대기를 조회에서 뺌 | 잡힘(1개) |
| M11 | 응답 대기를 지우지 않음 | 잡힘(7개) |
| M12a | 묻는 동안 끝난 저장의 실패를 버림 | **살아남음(F1)** |
| M12b | 기다리는 동안 끝난 저장의 실패를 버림 | 잡힘(2개) |
| M13 | 숨긴 줄 편집을 조회에서 뺌 | 잡힘(1개) |
| M14 | 진행 중인 저장을 한 번 더 보냄 | 잡힘(1개) |
| M15 | 창의 닫기 요청을 늘 허락 | 잡힘(9개) |
| M16 | 본문에 "저장 중"을 보이지 않음 | 잡힘(1개) |
| M17 | 본문에 마지막 저장 실패를 보이지 않음 | 잡힘(1개) |
| M18 | 취소 뒤 가드가 닫힘 상태에 머묾 | 잡힘(2개) |
| M19 | 버리기를 고르면 묻는 동안 모은 결과를 버림 | **살아남음(F1)** |
| M20 | 결과 대화 중에 끝난 저장을 무시 | 살아남음(관찰 1) |
| M21 | 결과 대화에 답이 없어도 닫음 | 살아남음(관찰 1) |

**F1의 확인.** 리뷰 worktree에만 시험 하나를 임시로 더해 돌리고 지웠다. 그 시험은 다음 순서다.
1. 문서를 고친다. 파일을 바깥에서 고친다. 저장을 보낸다. 저장 중이 될 때까지 실행기를 한 단계씩 돌린다.
2. 닫기를 요청한다.
3. 대화가 떠 있는 채로 실행기를 끝까지 돌린다. 저장이 바깥 변경으로 끝나고, 가드는 아직 묻는 중이다.
4. "저장하지 않고 닫기"를 고른다.
5. 창이 닫히지 않고 본문에 "바깥 변경"이 있어야 한다. "확인" 뒤에 닫혀야 한다.

| 경우 | 결과 |
|---|---|
| 지금 코드 | 통과(40개 모두 ok) |
| M12a와 함께 | 그 시험만 실패 |
| M19와 함께 | 그 시험만 실패 |

지금 코드는 맞다. 그 동작을 지키는 시험이 없다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로 다섯, 매니페스트·lock 그대로. gate의 경로 단계 PASS |
| 2 미저장 없음 | 확인됨 | 대화 없이 닫히고 종료 요청 1회(`empty_and_clean_…`) |
| 3 대화와 단추 | 확인됨 | 파일 이름, 세 단추의 순서, Cancel 종류(실제 prompt 입력을 기록하는 시험). M15 잡힘 |
| 4 세 답 | 확인됨 | 취소·버리기·저장 뒤의 바이트와 파일 수 |
| 5 보이지 않는 문서 | 확인됨 | M1 잡힘 |
| 6 답 없음 | 확인됨 | 받는 쪽을 닫는 시험. M2·M18 잡힘 |
| 7 두 번째 대화 없음 | 확인됨 | M5 잡힘 |
| 8 앱 메뉴 | 확인됨 | 시험 플랫폼의 셸 메뉴로 "종료". M6 잡힘 |
| 9 읽기 전용 실패 | 확인됨 | 원인 `ReadOnly`, 미저장 유지, 바이트 그대로. 두 맥락에서 통과. M3·M17 잡힘 |
| 10 바깥 변경 | 확인됨 | 바깥 바이트 그대로, "바깥 변경" 표시 |
| 11 저장 중 | 확인됨 | 답이 저장 완료보다 앞섰음을 시험이 단정한다. M4·M16 잡힘. 저장이 묻는 동안 끝나는 경우의 실패 표시는 F1 |
| 12 저장 중 새 편집 | 확인됨 | 편집이 저장 완료보다 앞섰음을 receipt로 단정한다. M9 잡힘 |
| 13 확정 전 줄 편집 | 부분 | 안내 문구, 취소 뒤 입력 유지, 버리기는 아무것도 쓰지 않음(M7 잡힘). 한글 조합은 원문 뷰 조회 시험이 덮는다(M13 잡힘). **"저장하고 닫기" 단추가 없다는 것은 시험이 잡지 못한다(F2)** |
| 14 사용자 점검표 | 확인됨 | 실행 방법, 가짜 CSV, 다섯 길, 키보드, 한글·영어 제목, 읽기 전용, 프로세스, OS 종료 "확인 못 함" |
| 15 표면과 흐름 | 확인됨 | `uncommitted_documents()`, 상태 표 |
| 16 시험·시간·gate | 확인됨 | 보고서에 수와 시간. 시험 병합의 gate PASS(862) |

## 결함

F1 [주요] `crates/hbstudio/src/close/tests.rs`(`discard_reports_inflight_failure_before_closing_on_acknowledgement`)와 그 밖의 닫기 시험. 어긴 요구: 매니저 결정 5 "저장하지 않고 닫기 … 끝난 결과는 버리지 않고, 실패했으면 그 사실을 보인 뒤 닫는다", ER-4(실패를 숨기지 않는다), TS-1(동작이 깨지면 시험이 실패한다).
   실패 방식: 닫기를 요청할 때 진행 중이던 저장이, 확인 대화가 떠 있는 동안 실패로 끝난 뒤 "저장하지 않고 닫기"를 고르는 경우다. 저장은 짧고 대화는 사람이 읽는 동안 떠 있으므로, 저장 중에 닫기를 요청한 경우에는 이 순서가 흔하다. 기대는 실패한 파일과 원인을 보인 뒤 닫는 것이고, 지금 코드는 그렇게 한다(임시 시험으로 확인). 그런데 묻는 동안 끝난 실패를 버리거나(M12a), 버리기를 고를 때 묻는 동안 모은 결과를 버려도(M19), 창은 실패를 보이지 않고 닫히고 gate의 시험이 모두 통과한다. 지금 있는 시험은 저장이 끝나기 전에 답하는 순서만 만들기 때문이다. 사용자는 "저장 중"을 보고 버리기를 고른 뒤, 그 저장이 실패한 줄 모르게 된다.

F2 [경미] 같은 시험 파일. 어긴 요구: 수용 기준 13 "'저장하고 닫기' 단추가 없다".
   실패 방식: 단추 목록을 만드는 함수의 결과는 단위 시험이 본다. 그러나 줄 편집이 있을 때 실제 대화에 그 목록이 쓰이는지는 어느 시험도 보지 않는다. 닫기 요청이 줄 편집과 상관없이 보통 단추 셋을 쓰게 바꿔도(M8) 모든 시험이 통과한다. 그때 사용자는 줄 편집 중에 "저장하고 닫기"를 보게 된다. 그것을 고르면 가드가 안내를 보이고 아무것도 쓰지 않으므로 데이터는 지켜진다. 그래도 기준이 정한 화면은 깨진다.

## 관찰(결함 아님)

1. **M20·M21이 살아남았다.**
   - M20: 결과 대화는 진행 중인 저장이 없을 때만 열리고, 그 대화는 모달이다. 그동안 새 저장이 시작될 길을 찾지 못했다. 사실상 닿지 않는 갈래다.
   - M21: 결과 대화에 답이 없으면 닫지 않는 것은 보고서가 밝힌 설계다. 지시서는 이 경우를 정하지 않는다. 시험은 없다.
2. **저장 중에 또 고친 문서.** Ctrl+S로 저장이 시작된 뒤 또 고치고 닫기 → "저장하고 닫기"를 고르는 경우다.
   - 결정 5대로 진행 중인 저장은 기다리기만 하고 다시 보내지 않는다.
   - 저장이 끝나도 그 문서는 미저장이므로 창이 닫히지 않는다. 본문은 "새 미저장 편집이 있습니다"다. 그 편집은 닫기 요청 전부터 있던 것이다.
   - 데이터는 안전하다. 사용자가 다시 닫으면 저장된다. 문구가 정확하지는 않다.
3. **점검표의 실행 파일**은 dev-b worktree의 `target\release`다. 보고서가 적었듯이 뒤의 빌드로 바뀔 수 있다.

## 이전 결함의 상태

1회차라 없다.

## 지시서의 문제

없다.

## 확인하지 못한 것과 이유

- **실제 Windows에서만 볼 수 있는 것**: TaskDialog의 Tab·방향키·Enter·Esc, Enter의 기본 단추, native 닫기 다섯 길, 한국어 가독성과 실제 IME, 닫은 뒤 프로세스 회수. 실제 창을 띄우지 않았다(`AGENTS.md` 3절). 보고서의 사용자 점검표 몫이다.
- **OS 종료·로그오프**: 지시서대로 범위 밖이다.
- **dispatcher의 seed를 바꾼 반복**은 하지 않았다. 순서에 기대는 시험들은 그 순서가 실제로 일어났음을 스스로 단정한다("answer must precede save completion", "the edit must precede save completion"). 그래서 순서가 다르면 조용히 통과하지 않고 실패한다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 17 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

시험 결과 줄의 합: 862 passed, 0 failed, 0 ignored.
