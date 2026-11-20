# S2-G1b 키트 계약 변경: 조합을 확정한 글의 완성 묻기, 계약 28 키트 몫의 문서 정리
- package: S2-G1b | 단계: 2 | 물결: 계약 변경(G) | 차선: G

## 문제

1. 계약 28.6은 `Typing` 또는 `Composition` 요청이 스칼라 하나를 넣으면 `CompletionRequested { typed: true }`를 보낸다고 정한다(`docs\spec\ux.md` 4.8절의 "받아들여진 입력"). S2-G1은 1단계 시험 `crates\hbs_ui\tests\editor\ime.rs`의 `composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one`이 확정 뒤의 사건을 정확히 `[SelectionChanged]`로 단언해서, 확정한 조합에서는 묻지 않게 두었다(`D:\hbstudio-wt\coord\packages\S2-G1\report.md`의 "계획과 달라진 곳" 1). 그래서 한글을 조합해 친 글자는 완성을 저절로 묻지 않는다. 주도 세션은 계약대로 가기로 정했다(`S2-CG\decisions.md` 12절).
2. S2-G1이 정한 것(사건의 세대, 편집 기억의 단위, 빈 표시의 규칙 등)이 `docs\interfaces\hbs_ui.md` 28절에 없고, 28.1, 28.8, 28.16에는 이제 없는 단계 표지의 기록이 남아 있다.

## 목표

- 조합을 확정해 스칼라 하나를 넣은 요청이 `Typing`과 같이 완성을 묻는다(28.6). 1단계 IME 시험은 이 계약에 맞게 넓혀지고, 조합 중의 단계에는 여전히 요청도 선택 사건도 없다는 것을 계속 본다.
- `hbs_ui.md` 28절이 지금의 코드를 적는다.

## 필독

- `docs\interfaces\hbs_ui.md` 28절 전체와 46절의 IME 부분, `docs\spec\ux.md` 4.8절.
- `D:\hbstudio-wt\coord\packages\S2-G1\report.md`(특히 "계획과 달라진 곳" 1~11과 요청 1, 2), `S2-CGa2\report.md`의 요청 3, `S2-CG\decisions.md` 9, 10, 12절.
- `crates\hbs_ui\src\editor\**`, `crates\hbs_ui\tests\editor\ime.rs`, `tests\completion\**`, `tests\surface\contract28.rs`.

## 계약과 접점

- 바뀌는 1단계 시험은 `tests\editor\ime.rs`의 그 시험 하나다. 다른 1단계 시험은 그대로 통과한다. 그 시험이 단언하던 것 가운데 계약 28.6과 부딪히지 않는 것(조합 중 단계의 무사건, 확정이 선택 사건 하나를 냄)은 남긴다.
- 확정이 묻는 것을 `tests\completion`의 시험이 본다(조합 중에는 묻지 않음, 확정에 묻기, 트리거 집합 밖의 글자는 묻지 않음).
- 문서: 28.1의 `NotInThisStage` 줄, 28.8 표의 그 줄, 28.16을 지운다. S2-G1의 "계획과 달라진 곳" 2~9를 28.4~28.6에 적는다. `tests\surface\contract28.rs`의 머리 주석을 지금에 맞춘다.

## 범위 밖

- 셸, 뷰, `ux.md`(소유자 확인표의 [출발점] 목록은 문서 꾸러미 S2-D2가 받는다). 매니페스트, lock, 정책.

## 수용 기준

1. 조합을 확정해 트리거 집합의 스칼라 하나를 넣으면 `CompletionRequested { typed: true }`가 나오고, 조합 중의 단계에는 나오지 않는다는 것을 시험이 확인한다.
2. 바뀐 1단계 시험은 `ime.rs`의 그 하나뿐이고 보고서가 그 이유를 적는다. 그 밖의 시험은 고치지 않은 채 통과한다(`hbs_shell` 포함).
3. `hbs_ui.md` 28절이 단계 표지를 적지 않고 S2-G1이 정한 것을 적는다.
4. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G1b\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
