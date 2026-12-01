# BB3-UI 검토
- reviewed_commit: e63f52eea2dec2fee5c80bcfa70f404e3369680e | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

> 주도 세션이 옮김: Fable 5.2 검토 에이전트의 마지막 메시지 본문이다.

**먼저 알릴 것: A(블랙박스)는 이 커밋에서 하지 못했다.**
- 이 PC의 화면 세션이 끊겨 있었다. 데스크톱이 640×480이고 잠금 화면 프로세스가 떠 있었다.
- 장면 도구가 `Capture requires a 1400×860 viewport, got 644×492`로 끝났다. 세 번 시도했고 모두 같았다: 13시 무렵 전체, 단일 장면, 14시 무렵 화면 크기 재확인.
- 판정 `수정 필요`는 B(코드 리뷰)의 주요 넷에서 나온다.

## A. 블랙박스 검증

- 이 커밋의 그림은 한 장도 없다. 아래 표의 판정은 모두 「확인 못함(화면 잠김)」이다.
- 「참고 관찰」은 `D:\hbstudio-wt\g2\target\uix\shots\`에 남아 있던 그림 16장을 읽은 것이다. 그 그림은 검토 커밋의 것이 아니다.
  - 136장은 `baf777ae`(FU3-REVIEW 렌즈 B의 촬영)다.
  - 32장은 FU3-FIX-B가 커밋하기 전에 찍은 작업 트리의 것이다.
  - 판정의 근거로 쓰지 않았다.

| # | 근거(문서와 절) | 기대 | 한 것(입력, 명령) | 관찰 | 판정 |
|---|---|---|---|---|---|
| A1 | brief A-1 | 기본 96장과 확대·축소 72장을 찍는다 | `capture.ps1` 기본 인자(빌드는 8.5 s에 끝남) | 첫 장면에서 뷰포트 크기 거부, exit 1. 남은 `uix_scenes` 프로세스 0 | 확인 못함 |
| A2 | brief A-1 | 같은 장면을 두 번 찍으면 같은 그림 | 하지 못함 | 없음 | 확인 못함 |
| A3 | J86, `hbs_view_source.md` 「도구 줄의 자리」 | +4 영어 CSV 도구 줄에서 진단 수와 팩 항목이 겹치지 않고 수가 온전하다 | 참고: `uc04-csv-table-en-{dark,light}-zoom+4` | 진단 수 `1`·`0`이 경로 아래 줄에 있고 팩 항목과 겹치지 않는다 | 확인 못함 |
| A4 | J87, `ux.md` 3절 「계획 구간의 기준」 | 잘린 덩이의 줄은 온전한 글이 툴팁에 있다 | 참고: `uc05-steps-en-dark-zoom+4` | Details의 Plan 줄의 마지막이 `Unknown (device act…`로 줄었다. 툴팁은 그림으로 볼 수 없다 | 확인 못함(입력) |
| A5 | J74, `ux.md` 3절 | 동작 아래 창의 표기 | 참고: `uc05-steps-ko-light`, `uc05-diagram-ko-dark`, `-en-light-zoom+4` | 세 자리 모두 그 글이다. Timeline 머리는 영어에서 `relative · 3 s`(소문자, F6) | 확인 못함 |
| A6 | J47, `ux.md` 3절 「변환할 수 없음」 | 22줄의 이유 `대응 없음`, 세부 `probe.reset` | 참고: `uc04-csv-refused-ko-light` | 그대로 보인다 | 확인 못함 |
| A7 | BB2 F1 | CSV 상세에 CSV 행 번호와 `.hbt` 줄 | 참고: `uc04-csv-table-en-*-zoom+4` | `CSV row 2`, `line 4` | 확인 못함 |
| A8 | J81의 1, `ux.md` 3절 | 문제 패널 현재 층에 `· 현재`가 없다 | 참고: `uc04-problems-ko-dark-zoom+4`(열린 문서 범위) | `텍스트 · 0` 등 | 확인 못함. 프로젝트 범위는 장면이 없다 |
| A9 | `ux.md` 3·7절, 정직성 2 | 읽지 못한 값은 `알 수 없음`, 출처·원천·시계가 따로 보인다 | 참고: `uc07-debug-ko-dark-zoom+4`, `uc10-monitor-ko-dark-zoom+4` | `probe.state`의 값·출처가 `알 수 없음`, 원천 `시뮬레이션`, 가상 시계 | 확인 못함 |
| A10 | `ux.md` 3절, ADR 0054 | 결과·벤치·실행 설정·대화·검토·팩의 상태 낱말과 꺼진 이유 | 참고: 각 장면 +4 한 장씩 | 고정 어휘 밖의 낱말과 겹침은 보지 못했다 | 확인 못함 |
| A11 | brief A-2·3 | 두 테마·두 언어 전부, 견본 대조, 각진 모서리, 글자 아래 끝 | 하지 못함 | 없음 | 확인 못함 |
| A12 | brief A-5 | 키보드·포인터·툴팁·IME | 장면으로 볼 수 없다 | 없음 | 확인 못함, 입력 |

## 수행한 검증
- **읽은 문서.**
  - 지침과 지시: `AGENTS.md`, 지시와 공통
  - 앞의 검토: BB2-UI 검토, FU3-REVIEW 렌즈 B 검토와 판정
  - 판정: FR 판정의 UIX·BB2·FU3·FU3-REVIEW 절(J68~J94)
  - 화면 기준과 계약: `ux.md` 3절 전체, `hbs_view_source.md` 「도구 줄의 자리」, `hbs_view_diagram.md`·`hbs_view_steps.md`의 창 표기, 계약 59 §7의 자리 이름
  - 읽지 않은 것: `ux.md`의 나머지 절, 설계 10장, ADR 본문, 견본
- **B의 차이.** 화면 몫 127개 파일(+8,685 −2,014)을 네 조각으로 나눠 하위 에이전트 넷(같은 모델, 읽기 전용)이 끝까지 읽었다. 그 지적 가운데 아래 결함의 위치는 HEAD 코드에서 직접 다시 확인했다. 직접 확인하지 않은 것은 결함마다 적었다.
- **돌리지 않은 것.** cargo 시험과 gate. 장면 도구의 빌드만 돌았다.
- **쓴 곳.** `D:\hbstudio-wt\g1\target\bb3\`의 로그 둘과 차이 통계뿐이다.

## 수용 기준 대조
코드로 본 앞의 지적 상태다(그림으로는 확인하지 못했다).

| 앞의 지적 | 상태 | 근거 |
|---|---|---|
| BB2 F1 CSV 상세 행 번호 | 해결 | `hbs_view_source/src/test_format.rs:584` |
| BB2 F2 DUT 머리 「현재 프로필」 | 해결 | `hbs_view_dut/src/lib.rs:697` |
| BB2 F3 새 파일 행의 첫 표시 | 해결 | `hbs_view_review/src/lib.rs:337` |
| BB2 F4 보기 → CSV | 해결 | `assembly_test_file.rs:47`. 남은 것은 F7 |
| BB2 F5 클립보드 명령의 꺼짐 | 해결 | `assembly_register.rs:1272`. 비용은 F11 |
| BB2 F6 트리 Page Up·Down | 해결 | `hbs_ui/src/tree.rs:756` |
| BB2 F7 넘침의 막대 | **일부** | 지목된 여섯 곳은 고쳐졌다. 같은 꼴이 남았다(F1) |
| BB2 F9 메뉴 폭을 render에서 잼 | 해결(비용은 F5) | `hbs_ui/src/menu.rs:656` |
| BB2 F10·F11·F12·F13 | 해결 | 결과의 한 곳만 읽을 때 다시 자른다(F9) |
| B-F1 도구 줄 겹침(J86) | 코드로 해결 | `hbs_view_source/src/view.rs:481` 무조건 줄 바꿈 |
| B-F2 잘린 덩이의 툴팁(J87) | 코드로 해결 | 단계 `view.rs:1630`, 다이어그램 `view.rs:1004`, `1204` |
| B-F3 첨부 줄이 사라짐 | 다시 재는 경우는 해결 | 첫 첨부와 제거는 F8 |
| B-F4 팩 글 두 곳 | 해결 | `strip.rs:314` |
| J80의 2, J81의 1 | 해결 | 단계 `view.rs:1738`, `project_rows.rs:261` |

## 결함

**F1 [주요] 넘치는 영역에 공통 막대가 없는 곳이 남았다(BB2-UI F7의 남은 몫).** 어긴 요구: J57, `ux.md` 4절 「내용이 넘치면 언제나 보인다」.
- 검토 상세: `crates/hbs_view_review/src/lib.rs:193`(차이 줄 목록), `:577`, `:616`. 그 크레이트의 막대는 파일 목록의 `:371` 하나뿐이다.
  - 실패 방식: 고른 조각의 바뀐 줄이 상세 높이보다 많으면 목록이 손잡이 없이 스크롤된다. 줄은 `whitespace_nowrap`(`:211`)이라 상세보다 넓은 줄은 가로 막대 없이 잘린다. 기대: 넘친 방향에 막대.
- 벤치 패널: `crates/hbs_view_bench/src/lib.rs:949` `overflow_y_scroll`. 그 파일에 `Scrollbar`도 `track_scroll`도 없다. 이 범위가 고친 자리다.
  - 실패 방식: 도크가 낮거나 +4이거나 카운트다운·허가 줄이 붙어 패널이 넘치면 손잡이 없이 스크롤된다.
- 같은 꼴로, 이 범위가 건드리지 않은 곳(하위 에이전트 보고, 직접 확인 안 함): `hbs_view_bench/src/setup.rs:1656`, `hbs_view_monitor/src/lib.rs:581`.

**F2 [주요] 내보내기 조작의 성공 사실이 받은 인자를 싣지 않고, 선언에 없는 영어 글을 쓴다.** `crates/hbstudio/src/assembly_operate_act.rs:13-22`(`export_location`), 쓰는 곳 `:547`, `:689`. 어긴 요구: 계약 59 §7(`hbs_control_mcp.md:289` 「받은 인자로 고른 파일은 받은 인자 그대로」), `ux.md` 3절 「글의 자리의 역할 이름」, UI-14.
- 실패 방식: `export_test`·`export_record`가 절대 경로 대상으로 성공한 경우다.
  - 열린 폴더 밖이면 사실의 자리가 글자 그대로 `export destination`이다. 역할 이름 목록에 없고 한국어 짝도 없다.
  - 열린 폴더 안이면 받은 인자가 아니라 상대 경로다.
  - 같은 조작의 실패 글은 받은 인자를 그대로 싣는다.
- 이 함수에 닿는 시험이 없다. 그 글은 저장소에서 이 한 줄에만 있다.

**F3 [주요] 조작 카드의 이유 둘이 문서 어디에도 없다.** 어긴 요구: `ux.md` 3절 「AI 조작의 이유 글」[요구], 「경로를 확인하지 못한 까닭」(네 짝만 선언).
- `crates/hbstudio/src/assembly_operate_paths.rs:46-48`: `Parent folder missing` / `상위 폴더 없음`. `경로를 확인하지 못함 {경로}: 상위 폴더 없음`으로 보인다.
- `crates/hbstudio/src/assembly_operate.rs:468-471`: `The open project changed` / `열린 프로젝트가 바뀜`. 이것은 시험도 없다.
- 실패 방식: 사람과 에이전트가 문서에 없는 이유를 본다. 두 짝의 뜻은 서로 맞는다.

**F4 [주요] 실행 시작 실패의 「글의 자리」 배선(J91)을 지키는 시험이 없다.** `crates/hbs_view_run/src/launch.rs:455-466`(`fail_engine`)과 그것을 부르는 세 곳(세션 시작 실패, `SessionEnd::Unavailable`, 대기 중 `ControlEnded`·`ClientError`). 어긴 요구: `AGENTS.md` 9절(동작을 못 잡는 시험), 계약 59 §7.
- 실패 방식: `fail_engine`이 조작의 글에 화면의 글을 그대로 넘기도록 바뀌면 호스트의 절대 경로가 에이전트에게 간다. 그것을 떨어뜨릴 시험이 없다. 새 시험은 낱말 함수만 본다.
- 확인 수준: 시험 폴더를 낱말로 찾았다(`Engine folder`, `엔진 폴더`, `Run input` 등). 전부 읽지는 않았다. 앞 회차에서 차단이던 무리(R-F2)의 이웃이라 주요로 적는다.

**F5 [경미] 메뉴 폭 재기가 포그라운드에서 모든 항목에 비례한다.** `crates/hbs_ui/src/menu.rs:168-205`, 부르는 곳 `:479`. `AGENTS.md` 11절. 메뉴를 열 때 이유나 키가 하나라도 바뀌면 모든 항목과 하위 항목을 다시 잰다(항목마다 `shape_line` 최대 둘, 호출마다 새 `WindowTextSystem`). 항목 수에 상한이 없다. 1 ms를 넘는지는 재지 않았다.

**F6 [경미] 고정 낱말을 소문자로 직접 쓴 곳.** `ux.md` 3절(`Relative`, `Unknown`), `hbs_plan.md` 「계획의 낱말」(한 곳에서 짓는다).
- `crates/hbs_view_steps/src/view.rs:1446`: Timeline 머리가 영어에서 `relative · 3 s`다. `:1438`과 `hbs_view_diagram/src/view.rs:979`의 `Plan`/`계획`도 직접 쓴 글이다.
- `crates/hbs_view_steps/src/rows.rs:923`: 횟수가 슬롯인 `repeat`가 영어에서 `Repeat unknown (slot 3)`이다. 같은 파일 `:949`는 `Unknown (slot …)`이다.

**F7 [경미] 탭이 없을 때 「보기 → CSV」의 이유가 이웃 항목과 다르다.** `crates/hbstudio/src/assembly_register.rs:1089-1098`. 문서 탭이 없으면 `이 탭에 해당 보기가 없음`이고, 같은 상태의 원문·단계·다이어그램은 `열린 문서 탭 없음`이다(`:1231`).

**F8 [경미] 대화 첨부 줄이 첨부와 잠깐 어긋난다(B-F3의 남은 몫).** `crates/hbs_view_conversation/src/chip_strip.rs:194-231`, `lib.rs:1167`. 첫 첨부는 배경의 폭 재기가 끝날 때까지 줄이 없고, 여럿 가운데 하나를 떼면 다시 잴 때까지 뗀 칩이 남는다. 정직성 6. 하위 에이전트 보고, 직접 확인 안 함.

**F9 [경미] 남은 코드와 낡은 글.** `AGENTS.md` 10절.
- `hbs_view_bench/src/lib.rs:213, 321, 693, 826`: `ledger_status`를 매번 짓지만 읽는 곳은 `debug_selector` 하나다.
- `Runs::read_record`(`hbs_runs/src/load.rs:601`)는 제품에서 부르는 곳이 없다. `hbstudio.md:1172, 1174`와 `assembly_operate_act.rs:564`의 주석은 아직 그 이름을 든다(직접 확인 안 함).
- 주석이 다른 함수 위에 남았다: `assembly_operate_act.rs:12`, `assembly_operate_paths.rs:45`.
- `hbs_view_results/src/words.rs:648`: 지은 글을 `split_once(" · ")`로 다시 자르고 없으면 빈 키로 채운다(직접 확인 안 함).

**F10 [경미] 단계 보기의 새 화면 동작에 계약 글이 없다.** `hbs_view_steps/src/slots.rs:414-424`(기한 있는 `wait until`만인 카드의 점선 상자), `:67-116`(역할 행의 표지 줄임). `hbs_view_steps.md` 「마무리」에 없다. `:414`의 조건은 이웃(`:425`)과 달리 파일이 같은지 보지 않는다.

**F11 [경미] 포그라운드의 OS 호출.** 붙여넣기 가용성이 메뉴·팔레트를 열 때와 탭을 바꿀 때마다 UI 스레드에서 클립보드 전체를 읽는다(`assembly_register.rs:1286` → `hbs_ui/src/editor/context_menu.rs:108`). `assembly_operate_act.rs:577`의 `symlink_metadata`도 UI 스레드다. 재지 않았다. 직접 확인하지 않았다.

**F12 [경미] 시험의 빈자리.** `hbs_view_packs/src/problems.rs:299`는 영어만, `fx_auth/context_menu.rs:259`도 영어만 본다. `hbs_ui/tests/surface/kit.rs:623`은 `NOTICE.md`의 문장을 보는 것이 대부분이다. 새 시험 가운데 잡는 변이를 댈 수 없는 것은 없었다.

## 계약의 문제
- **용어집.** `ux.md` 3절은 낱말의 뜻이 `glossary.md`에 있다고 한다. 그런데 `대응 없음`, `변환할 수 없음`, `PC 저장소`, `통전 가능성 남음`, `제어 상실`이 용어집에 없다.
- **CSV 탭의 「보기 → 원문(.hbt)」.** CSV 파일 탭에서 이 항목은 0번 보기(원본 CSV)를 고른다. 그 탭에서 무엇을 해야 하는지 정한 줄을 찾지 못했다.
- **`엔진 폴더`의 폭.** 계약 59 §7은 `엔진 폴더`를 띄우는 폴더로 좁게 정한다. `hbs_view_run/src/lib.rs:246`의 `engine_place`는 엔진 파일도 프로젝트도 아닌 모든 경로를 그 이름으로 부른다.
- **CSV 상세의 한국어 꼴.** 코드와 `hbs_view_source.md:816`은 `CSV n행`, 영어는 `CSV row n`이다(알림).
- **장면 도구.**
  - `shots\`를 비우지 않아 갤러리에 옛 그림이 섞인다.
  - 모니터 장면은 `monitor-menu\`에 8장을 더 쓰는데, 96+72에도 갤러리에도 없다.
  - 환영 장면은 worktree의 절대 경로를 최근 폴더로 그린다.

## 확인하지 못한 것
- **A 전체.** 이 커밋의 장면 그림, 두 번 찍기, 견본 대조, 두 테마·두 언어·확대·축소의 눈 확인. 화면 세션이 돌아오면 `capture.ps1` 기본 인자 한 번으로 다시 할 수 있다.
- **입력이 필요한 것.** 툴팁(J87의 온전한 글 포함), 키보드·포인터·IME, 스크롤 끝, 메뉴와 팔레트의 실제 꺼짐.
- **시간.** F5·F11의 실제 비용, 프레임 시간.
- **시험.** 새 시험이 통과하는지 돌리지 않았다.
- **소유자 몫.** J80의 높이 다섯 곳, +4 Rows 행 수, N1~N6.

REVIEW BB3-UI e63f52eea2dec2fee5c80bcfa70f404e3369680e verdict=수정 필요
