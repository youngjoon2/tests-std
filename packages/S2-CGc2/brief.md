# S2-CGc2 2단계 계약(G 차선): 계약 28 뷰 몫 2부와 49 2부 (원문 뷰의 분석 연결과 개요, 조립 2부의 표면)
- package: S2-CGc2 | 단계: 2 | 물결: 계약(G) | 차선: G

## 문제

원문 뷰 1부(S2-G2)와 조립 1부(S2-G7)가 병합되었고, 작업공간 2부의 표면(행 b, S2-CGb3)이 병합되었다. G 물결 3의 원문 뷰 2부(S2-G9)와 조립 2부(S2-G10)는 행 c2의 표면에 기댄다: `SourceServices::with_analysis`, 네 표, `OutlineView`, `scenario` fixture, `AppInputs::with_pack_places`, `Models`의 접근자, `COMMANDS_PART2`. 이 꾸러미가 그 계약 행이다. 매니페스트와 lock은 고치지 않는다(c1이 다 했다).

## 목표

- 계획 5절과 7절이 행 c2에 준 표면이 설명 문서, 컴파일되는 골격, fixture, 문서의 사례 목록과 함께 이 가지에 있다(계획 5절의 `// row c2`, 7절의 `// row c2`, 8절 표의 `scenario`와 `expected_commands_part2()`).
- S2-G9와 S2-G10이 계획 10.2절의 범위만 고쳐서 끝낼 수 있다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md`: 0절(G-1~G-16), 5절(특히 5.x의 row c2 표면과 2부 사례), 7절(조립 2부: 명령, 개요 패널, 레지스트리와 분석의 연결), 8절, 10.1~10.2절, 11절의 OD-40. 부록 `S2-CG\part-g.md`의 계약 28·49 부분.
- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 전체(특히 8절의 "To S2-CGc2", 15절, 17절, 26절).
- 병합된 계약과 본문: `docs\interfaces\hbs_view_source.md`, `hbstudio.md`, `hbs_workspace.md`(행 b), `hbs_ui.md` 28절, 설계 5장, 6.9절, 6.10절.
- `D:\hbstudio-wt\coord\packages\S2-G2\report.md`, `S2-G7\report.md`, `S2-CGb3\report.md`.

## 계약과 접점

- 표면, 동작, fixture, 사례 목록은 계획 5절, 7절과 부록이 정한다. 이름은 계약을 쓰는 네가 정한다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다. 1부의 시험은 그대로 통과해야 한다(G-13, G-16).
- **넘어온 것**(결정 8절의 "To S2-CGc2", 15절, 17절, 26절): `surface/facts.rs`의 `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX`; `expected_commands_part2()`는 자기 fixture 파일에; S2-G2 뒤에 남은 1부 골격 시험은 `hbs_view_source/tests/part2/`로; `src/fixtures/scenario.rs`와 그 `pub mod` 줄; `SourceNotice::CompletionUnavailable`과 `FixRefused`; `hbs_view_source.md` 3.3절 2의 문장을 리비전 차례의 읽기로(결정 15절); 조합의 사례 자리(결정 15절); `hbs_view_source.md` 132행(결정 17절); `crates/hbstudio/tests/support/`의 낡은 주석과 `AppHarness`의 `allow(dead_code)`(결정 26절).
- `scenario_cases()`의 기대 라벨은 계약 25의 완성 표에서 참조로 얻고 베끼지 않는다(OD-3, 계획 5절의 표).
- 단계 표지를 보는 시험은 S2-G9와 S2-G10의 시험 폴더(`hbs_view_source/tests/part2/**`, `hbstudio/tests/scenario/**`)에만 둔다(결정 9절).
- 프로세스를 띄우지 않는다. 창 없는 시험(`TestAppContext`)으로만 시험한다. 데스크톱 입력 합성, GUI 띄우기, 화면을 읽는 도구를 쓰지 않는다(AGENTS 4절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. N 차선의 자료 파일(`fixtures\s2\`)은 scratch에 복사해 쓰고 고치지 않는다.

## 범위 밖

- 본문(S2-G9, S2-G10, S2-G11), 작업공간과 키트의 표면. N 차선 크레이트.

## 수용 기준

1. 골격이 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, real인 함수와 fixture마다 시험이 있다.
2. `hbs_view_source.md`와 `hbstudio.md`가 행 c2의 표면, 보장, 호출자가 가정하면 안 되는 것, 호출자의 의무, 2부의 사례 목록, 출처를 적고, 위 "넘어온 것"이 문서와 표면에 있다.
3. S2-G9와 S2-G10이 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.
4. 1부의 시험이 고치지 않은 채(또는 보고서가 적은 자리만 고친 채) 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계획, 결정, 설계, `ux.md`가 정하지 않은 규칙, 상한, 보이는 낱말, 키를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CGc2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.
