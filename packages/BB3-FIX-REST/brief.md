# BB3-FIX-REST 남은 화면 몫 (구현 에이전트, G 차선)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다. GUI를 띄우지 않는다.
- **worktree.** 띄우는 글에 있다. base는 `scope.txt`의 `base`다. BB3-FIX-OP와 BB3-FIX-UI가 병합된 main이다.
- **원천.** 판정 J102(`D:\hbstudio-wt\coord\packages\BB3\judgment.md`)다. BB3-FIX-UI 보고(`packages/BB3-FIX-UI/report.md`)의 「리드에게 요청」 1~3에서 왔다.

## 고칠 것

1. **UI-F1의 같은 꼴(`hbs_view_run`).** 넘치면 키트의 막대가 넘친 방향에 보인다(`ux.md` 4절, J57). 대상은 둘이다:
   - Output 탭(`src/panel.rs`의 `run-output`)
   - 실행 전 확인의 줄 목록(`src/review.rs`의 `uniform_list`)

   BB3-FIX-UI가 다른 뷰에서 쓴 시험 꼴(넘치는 내용과 막대의 프레임)을 따른다.
2. **UI-F6의 같은 꼴.** `hbs_view_run/src/panel.rs`의 `lang.label("Plan", "계획")`을 계획 낱말 한 곳(`hbs_plan::words::POSITION`, 실행 보기는 `hbs_workspace::plan_words`로 닿는다)에서 짓는다.
3. **J102 메뉴 「보기 → 원문」.**
   - 메뉴 항목 이름은 팔레트 명령 `보기: 원문`과 같은 `원문` / `Source`다. `(.hbt)`를 붙이지 않는다.
   - 동작:
     - `.hbt` 탭에서는 `.hbt` 원문을 고른다.
     - TOML 탭(DUT·벤치 문서)에서는 TOML 원문을 고른다(FR-UXA-17, DUT 폼에서 돌아가는 길).
     - `.csv` 탭에서는 꺼진다(J96의 8, `이 탭에 해당 보기가 없음`).
   - 메뉴 이름을 시험이 두 언어로 본다.
   - `ux.md`와 `hbstudio.md`의 그 이름을 고친다. 설명서 몫은 「문서에 고칠 것」에 적는다.
4. **보호 경로의 낡은 주석.** `crates/hbstudio/Cargo.toml`의 `[[example]] uix_scenes` 주석의 장 수를 지금 행렬(기본 100, 확대·축소 76)로 고친다. 주석 밖은 바꾸지 않는다.

## 수용 기준

1. 1~3마다 고침과 창 없는 시험이 있다.
2. 사람이 보는 글이 바뀐 곳의 목록(전과 뒤)이 보고에 있다.
3. 핵심 gate PASS.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-REST <커밋> gate=PASS|FAIL`이다.
