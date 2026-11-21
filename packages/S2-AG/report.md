# S2-AG 보고
- rev: 14 | package: S2-AG | status: done
- branch: pkg/S2-AG | commit: c514971edc1ef1dd7a6f4bd506fffc4e0525e81c | gate: PASS

## 변경 요약

### 본문

- 커밋: `c514971edc1ef1dd7a6f4bd506fffc4e0525e81c` (base `d53d22f` 위의 커밋 하나). 작업 트리는 깨끗하다.
- 한 일: `D:\hbstudio-wt\g2\crates\hbstudio\tests\start\status.rs`에 조립(`AppHarness`) 위의 시험 셋을 더했다. 관찰 지점은 `h.status().document`(`Assembly::status`, 49.7)다.
  1. `the_document_item_shows_the_active_tabs_document_and_follows_a_change_of_tab`
     - 저장 안 된 A(`README.md`)와 깨끗한 B(`boot.hbt`)를 연다.
     - B가 활성이면 항목의 문서 몫이 비어 있다.
     - 셸의 `ctrl-pageup`으로 A가 활성이 되면 `[Unsaved]`이고, 글은 `저장 안 됨`이다.
     - `ctrl-pagedown`으로 B가 활성이 되면 다시 빈다.
     - 편집이 A에 그대로 남았는지도 본다(탭의 표시와 디스크의 바이트).
  2. `closing_the_active_tab_shows_the_tab_that_becomes_active_and_no_tab_shows_nothing`
     - 저장 안 된 활성 탭 A를 `ctrl-w`와 `저장 안 함`으로 닫으면, 깨끗한 B가 활성이 되고 빈다.
     - B를 저장 안 됨으로 만들고 깨끗한 C(`power cycle.hbt`)를 열었다 닫으면, B가 활성이 되고 `[Unsaved]`다.
     - 마지막 탭 B를 물음을 거쳐 닫으면 활성 탭이 없고 빈다.
  3. `the_last_tab_closed_while_its_save_runs_empties_the_item_at_once`
     - 마지막 탭을 `ctrl-s` 직후 `ctrl-w`와 `저장 안 함`으로 닫는다.
     - 그 자리에서 빈다. 문서는 저장이 끝난 뒤에 닫힌다.
     - 정착한 뒤에도 비어 있다.
  - 도움 함수 `document_kinds`를 `save.rs`에서 `start/mod.rs`로 옮겼다. 두 모듈이 같이 쓰려고 옮겼고, 모듈 문서의 `status` 줄도 고쳤다.
  - 조립 코드(`src/`)는 바꾸지 않았다. 조립은 49.7의 1대로 움직였다: 활성 문서 탭의 스냅샷을 보이고, 활성 문서 탭이 없으면 빈다.
- 계획과 달라진 곳과 이유:
  - 셋째 시험은 brief의 목록에 없다. `tab_closed`의 새로 고침을 지우는 변이(M4)를 brief의 장면들은 잡지 못한다. 그 장면들에서는 다른 두 길도 항목을 새로 고치기 때문이다: 닫힌 문서의 `DocumentEvent::Closed`와 새 활성 탭의 `TabEvent::Activated`. 탭 닫기의 새로 고침만이 항목을 비우는 장면은 하나다. 저장이 도는 동안 마지막 탭을 닫으면 문서는 저장 뒤에 닫히고, 다른 탭도 활성이 되지 않는다. 그 장면을 시험으로 더했다.
  - `docs/interfaces/hbstudio.md`는 범위에 있지만 고치지 않았다. 조립이 계약과 다르게 움직이지 않았고, 이 꾸러미는 계약 변경 꾸러미가 아니기 때문이다(AGENTS.md 10절). 대신 아래에 요청으로 적었다.
- 주도 세션에 넘길 요청: "리드에게 요청" 절에 있다.

## 수용 기준별 근거

1. **목표 2의 변이 둘과 덧붙인 변이 둘.** 변이를 하나씩 넣고 `start::status`의 시험 여섯을 돌린 뒤 되돌렸다. 되돌린 뒤에는 `start::status`의 여섯과 `hbstudio`의 시험 109가 모두 통과했다. 줄 번호는 커밋한 `status.rs` 기준이다.

   | 변이 | 바꾼 곳 | 실패한 시험(줄: 관찰 / 기대) |
   |---|---|---|
   | M1a 활성 탭 대신 처음 연 문서 | `assembly.rs`의 `refresh_document_status`: `self.active_document(cx)` → `self.models.documents.read(cx).ids().first().copied()` | 1 (65: `[Unsaved]` / `[]`), 2 (110: `[]` / `[Unsaved]`), 3 (178: `[Unsaved, Saving]` / `[]`) |
   | M1b 활성 탭 대신 마지막에 연 문서 | 같은 곳, `.ids().last().copied()` | 1 (69: `[]` / `[Unsaved]`), 3 (178) |
   | M1c 활성 탭 대신 저장 안 된 열린 문서 | 같은 곳, `ids()`에서 `dirty`인 첫 문서 | 1 (65), 2 (129: `[Unsaved]` / `[]`), 3 (178) |
   | M2 탭이 바뀔 때 새로 고치지 않음 | `assembly_tabs.rs`의 `tab_event`, `TabEvent::Activated` 갈래에서 `refresh_document_status`를 지움 | 1 (69: `[]` / `[Unsaved]`) |
   | M3(덧) 활성 문서 탭이 없으면 줄을 그대로 둠 | `refresh_document_status`에 `let Some(active) = self.active_document(cx) else { return };` | 2 (141: `[Unsaved]` / `[]`), 3 (178) |
   | M4(덧) 탭이 닫힐 때 새로 고치지 않음 | `assembly_tabs.rs`의 `tab_closed`에서 `refresh_document_status`를 지움 | 3 (178: `[Unsaved, Saving]` / `[]`)만 |

   - M1(brief의 "열린 문서 아무것이나")은 세 가지로 넣었다. 시험 1은 A와 B 양쪽에서 단언하므로 어느 문서를 고르든 한쪽에서 틀린다.
   - 변이 도구는 `D:\hbstudio-wt\g2\target\s2ag\mutants.ps1`이고 커밋하지 않았다.
   - 첫 되돌림은 옛 파일 시각을 그대로 남겼다. 그래서 cargo가 M4로 빌드한 결과를 다시 썼고, 그때 시험 3이 M4에서 실패하는 것을 처음 보았다. 도구가 되돌린 파일을 새 시각으로 쓰게 고친 뒤 여섯 변이를 모두 다시 돌렸고, 위 표는 그 결과다.
2. **핵심 gate가 통과한다.** "gate 출력" 절에 있다.

## 설계 결정과 이유

- 관찰 지점은 `Assembly::status`다. 49.7이 이것을 "세 항목이 지금 쥔 것"으로 정한다. 그려진 항목(아이콘과 라벨)은 G5의 몫이라 보지 않는다.
- 탭은 셸의 키 `ctrl-pageup`, `ctrl-pagedown`으로 바꾼다. 문서 사건 없이 `TabEvent::Activated`만 나는 길이기 때문이다. `open_document`로 다시 활성으로 만들면 `Opened` 문서 사건의 새로 고침이 M2를 가린다.
- 항목을 보기 전에 활성 탭의 제목을 먼저 단언한다. 전제를 시험 안에서 세우기 위해서다.
- 시험 3은 `close.rs`처럼 정착하지 않는 키(`press`, `draw_now`)로 저장이 도는 사이를 본다. 정착한 뒤에는 문서가 닫혔는지와 바이트가 써졌는지도 본다.
- 시험 2의 마지막 탭은 저장 안 됨인 채로 닫는다. 닫기 전에 줄이 있어야 닫은 뒤에 빈 것이 관찰이 되기 때문이다(M3).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 701 file(s) from 19 dep-info file(s); none under legacy/, every .rs file scanned; 318 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 없음. 조립은 49.7의 1대로 움직였다.
- 남은 것: G5(그려진 상태 항목의 아이콘과 라벨)는 이 꾸러미의 몫이 아니다. 관찰 수단이 없는 것도 그대로다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `S2-END\acc2-check.md`의 G6을 이 세 시험으로 닫을지 판정해 주십시오. ACC-2.12 행에 더할 이름은 다음 셋입니다.
   - `hbstudio::start::status::the_document_item_shows_the_active_tabs_document_and_follows_a_change_of_tab`
   - `hbstudio::start::status::closing_the_active_tab_shows_the_tab_that_becomes_active_and_no_tab_shows_nothing`
   - `hbstudio::start::status::the_last_tab_closed_while_its_save_runs_empties_the_item_at_once`
2. `docs/interfaces/hbstudio.md` 49.16의 사례 목록 "상태 항목"에 다음을 적을지 판단해 주십시오: 문서 항목이 활성 탭을 따른다(탭 바꾸기, 활성 탭 닫기, 탭이 모두 닫힘, 저장 중에 닫힌 마지막 탭). 이 꾸러미는 계약 문서를 고치지 않았습니다.

바뀐 파일:
- `D:\hbstudio-wt\g2\crates\hbstudio\tests\start\status.rs`
- `D:\hbstudio-wt\g2\crates\hbstudio\tests\start\mod.rs`
- `D:\hbstudio-wt\g2\crates\hbstudio\tests\start\save.rs`
