# FU3-KIT 계획 낱말 한 곳, 변환 표의 이름, 키트의 글자 잘림과 행 높이 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 원천, 하지 않는 것, 보고, GUI 실물 확인이 거기 있다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/FU3-KIT`, base는 `scope.txt`의 `base`(물결 1의 FU3-UI, FU3-PLAN, FU3-TOOL이 든 main)다.
- **범위.** `scope.txt`다.
- **원천.** 물결 1 보고의 요청이다. `packages/FU3-PLAN/report.md` 「리드에게 요청」 1~4, `packages/FU3-TOOL/report.md` 「리드에게 요청」 2. 판정 J77.

## 문제와 목표

1. **K1 계획 낱말의 중복(FU3-PLAN 요청 1).**
   - 계획 구간의 글은 지금 두 곳에서 짓는다: `hbs_plan::words`(단계·다이어그램 뷰)와 `hbs_workspace`의 `plan_length_text_in`·`plan_interval_text_in`(실행 뷰, 조립).
   - 두 곳을 맞추는 지킴 시험이 있다.
   - 목표: 짓는 곳이 하나다. 모든 화면이 같은 글을 쓴다. 지킴 시험은 필요 없어지면 거둔다(`AGENTS.md` 10절).
2. **K2 변환 표의 이름(FU3-PLAN 요청 2).**
   - CSV 뷰는 변환기의 `CsvTable`·`CsvRow`를 이름 없이 추론으로만 쓴다. 그 크레이트는 `hbs_plan`에 제품 의존이 없다.
   - 목표: 뷰가 그 타입을 이름으로 쓸 수 있다. 계층 규칙(`AGENTS.md` 5절)을 지킨다.
3. **K3 키트 `TruncatedLabel`의 글자 아래 잘림(FU3-PLAN 요청 3, UIX R3의 근원).**
   - `hbs_ui`의 `label_text.rs`는 1em 줄 상자와 자기 내용 가림을 쓴다. 그래서 p, y, g 같은 글자의 아래 끝이 잘릴 수 있다.
   - FU3-PLAN은 단계 뷰에서 따로 된 줄 상자로 피했다.
   - 목표: 키트의 잘린 라벨이 UI 글꼴 크기마다(기본, 확대·축소) 글리프의 위와 아래 끝을 칸 안에 둔다. 말줄임과 툴팁은 그대로다.
   - 뷰에 남은 우회(`DEVICE_LINE` 같은 것)는 키트가 고쳐지면 거둔다.
   - 쓰는 곳 모두에서 줄의 높이나 행 높이가 바뀌는지 본다. 바뀌면 그 화면의 시험과 그림으로 보인다.
4. **K4 Rows의 행 높이(FU3-PLAN 요청 4, `owner-check.md` 3절).**
   - 단계 보기 Rows의 행 높이가 22 px다(견본 26.5). 행 높이는 키트 Tree에서 온다.
   - 목표: Rows가 견본의 높이다. 다른 트리의 행 높이는 바뀌지 않는다. 행은 높이가 고정이고 가상화된다(`AGENTS.md` 11절).
5. **K5 `crates/hbs_ui/NOTICE.md`의 낡은 두 줄(FU3-TOOL 요청 2).**
   - 22행 「All 45 SVG files」는 지금 48개다. 83행 「no font is bundled」는 글꼴 셋을 싣는 지금과 맞지 않는다.
   - 이 파일은 이제 앱 실행 폴더의 `notices\`에 실린다. 사실대로 고친다. 무엇이 실리는지는 코드에서 읽는다.
6. **K6 `hbs_assist`의 전송 글(FU3-ENG 수정 회차 요청 2).**
   - `crates/hbs_assist/src/display.rs`가 전송의 사건과 고장 글(`입력 닫힘`, `생략된 메시지 / 오류` 같은 것)을 자기 낱말로 짓는다.
   - 같은 사실의 글은 이제 `hbs_rpc`의 `said`(FU3-ENG, `crates/hbs_rpc/src/said.rs`)가 짓는다.
   - 목표: 대화의 통로 글도 그 한 곳을 쓴다. 두 언어다. 낱말이 갈리지 않는 것을 시험이 본다.
   - FU3-ENG가 main에 들어온 뒤의 base에서 한다(`scope.txt`의 base).

## 필독

- `D:\hbstudio-wt\g2\AGENTS.md` 전체.
- 계약: `docs/interfaces/hbs_ui.md`, `hbs_plan.md`(「계획의 낱말」, `csv_table`), `hbs_workspace.md`, `hbs_view_steps.md`, `hbs_view_source.md`, `hbs_view_run.md`, `hbstudio.md`.
- `docs/spec/ux.md` 3·9절, ADR 0053, 조율 가지의 `packages/UIX/ui-mock.html`(Rows).

## 수용 기준

1. 계획 구간의 글을 짓는 함수가 하나다. 실행 뷰, 조립, 단계, 다이어그램이 같은 글을 보인다. 두 언어 시험이 있다.
2. CSV 뷰가 변환 표의 타입을 이름으로 쓴다. gate의 `layers`가 통과한다.
3. 키트의 잘린 라벨에서 글리프의 아래 끝이 칸 안이다. 창 없는 시험이 기본과 확대(+4)에서 본다. 고치기 전에는 실패하고, 고친 뒤에는 통과한다. 뷰의 우회는 거둔다.
4. Rows의 행 높이가 견본(26.5 px, UI 14 기준)이다. 다른 트리의 행 높이는 그대로다. 둘을 보는 시험이 있다.
5. `NOTICE.md`의 두 줄이 코드의 사실과 같다.
6. `hbs_assist`의 통로 글이 `hbs_rpc`의 `said`를 쓴다. 대화의 글과 엔진·적합성의 글이 같은 사실에 같은 낱말인 것을 보는 시험이 있다.
7. 장면 도구로 단계 보기(Rows), 원문·CSV 도구 줄, 실행 패널을 찍어 보고에 붙인다.
8. 핵심 gate PASS(기본 설정).

## 추측 금지

- 견본에 없는 높이와 여백은 짓지 않는다.
- 다른 트리의 모양은 바꾸지 않는다. 바뀌어야 하면 고치지 말고 보고한다.

## GUI 실물 확인

공통 `common.md`의 같은 이름의 절대로 허락한다. 이 worktree는 `D:\hbstudio-wt\g2`다.

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-KIT <커밋> gate=PASS|FAIL`.
