# FU3-FIX-D 보고
- rev: 21 | package: FU3-FIX-D | status: done
- branch: pkg/FU3-FIX-D | commit: d108d86738862261ae0316dadaf28879b2c73193 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고의 요지다(항목과 근거는 그대로). 코드는 고치지 않았다(문서 13개 파일).

## 변경 요약
- **R1 리뷰 D의 남은 넷.**
  - D-F4: 설명서 「AI에게 앱 조작 시키기」에 새 절 「에이전트에게 가는 글」. 내용은 넷이다:
    - 「글의 자리」(J84, 역할 이름 아홉, 인자로 고른 파일은 받은 인자)
    - 엔진이 지은 글도 앱의 글(J91)
    - 가림은 앱이 지은 글에만(J68)
    - 경로 거부의 까닭(J85)
    무조건이던 줄을 그 절을 가리키게 바꾸고, 관련 표를 맞췄다.
  - D-F5: `docs/process/lead.md` 1절 표 9번과 `CLAUDE.md`의 Codex 세션 예외가 설계 목차 D3와 같은 사실(UIX-B, BB2·BB2-FIX의 두 Codex 세션)을 든다.
  - D-F6: `docs/README.md`, `docs/README.ko.md`의 「`docs/` 밖」 표에 `third-party/README.md`.
  - D-F7: FS-PCK-5의 「확인한 자리」가 설명서 「프로젝트 팩」의 「지금의 한계」(기한 5 s·4 s·5 s, 사용자의 `hbs pack test`에도 걸림)를 가리킨다. FS-UI-10: 흐린 색은 펼침표뿐, 행 아이콘은 `row_icon_color`(없으면 `icon`).
- **R2 고침 꾸러미의 문서 몫.**
  - FU3-FIX-A(1·2회차): FS-AST-9(글의 자리, 경로 거부, 벤치 요청 파일, AI 실행은 저장하지 않음). 설명서 AI 절. `ux.md` 3절 「AI 조작의 이유 글」(경로 거부의 까닭 넷, 역할 이름 아홉, `저장 안 된 편집 {자리}`). 코드 지도 io.md·app.md. `runtime.md` 4.8·4.11.
  - FU3-FIX-B: 설명서의 프로젝트 범위 층 요약과 편집기 도구 줄(J86 두 줄 규칙, 404 DIP 한계). 기능 사양서 문제 패널·FS-UI-10·단계·다이어그램. 코드 지도 app.md. `ux.md` 4.8(J86, J88의 2)·6(J87).
    - 프로젝트 범위 층 행에는 툴팁이 없어(`project_rows.rs`의 `row_tooltip`은 발견 행만) 보고의 「툴팁 전문」은 옮기지 않았다.
    - `strip_rows_in`은 `hbs_view_source/src/strip.rs`에 있어 그 행에 적었다.
  - FU3-FIX-C: 설명서 「hbs engine」의 4와 2의 경계(`Ending::turn`). 기능 사양서 engine 행·FS-ENG-13. `runtime.md` 74행. 코드 지도 io.md(`serve_tests.rs`, 심장박동, `journal_line`·`JOURNAL_WAIT`, 받기 큐 16), README 174행.
  - FU3-CONF: 이어받기 안내 3.4절 적합성 줄 닫힘(`baf777a`, 남은 한계는 다른 프로세스의 부하 J83, +60 s). 코드 지도 io.md(`hbs_link`의 J78 문장, `turns.rs`, `supervise_alone`, `t32_standin.rs`), README 245행. FS-PCK-5의 검증(혼자 도는 시험 열다섯). 코드 지도의 파일 수·줄 수는 지도 머리의 규칙대로 다시 세지 않았다.
- **R3 이어받기 안내.**
  - 머리 기준 커밋 `899fadf`, 2절·3.4절 머리와 4.1절의 범위.
  - 2.1절: FU3-DOC(`76d88d5`), FU3-CONF(`baf777a`), 독립 리뷰와 고침 셋(`3495a78`, `c9fed13`, `899fadf`)의 행.
  - 3.1절: 소유자 확인 N1~N5.
  - 3.4절:
    - 「닫힘(꾸러미 FU3-DOC)」 두 줄에 `76d88d5`(J81의 2)
    - 문제 패널 행 글 줄에 `3495a78`
    - 적합성 기한 닫힘(`baf777a`), Timeline 역할 이름 닫힘(`3495a78`), 엔진 끝 코드 줄에 `c9fed13`
    - 새 표 「독립 리뷰(FU3-REVIEW)와 그 고침 뒤」:
      - 렌즈마다 닫힌 지적
      - 열린 줄: C-F22, 프로젝트 범위 장면, J86 404 DIP, `tokens-vanishing-slot-file-is-busy`, `hbs_text` dev 의존, C-F7
      - J91의 R-F1·R-F2는 「열림(FU3-FIX-E가 고치는 중)」
- **R4** `quality-rules.md` TS-11에 `supervise_alone`(계약 47의 18절, FU3-CONF, J83).

## 수용 기준별 근거
1. 항목마다 원천과 한 일이 위에 있다. 보고의 말을 옮기지 않은 셋(층 행 툴팁, 코드 지도 개수, `strip_rows_in`의 크레이트)은 그 항목에 까닭이 있다.
2. 코드 이름 확인: 이 꾸러미가 더한 줄의 백틱 안 코드 꼴 낱말을 `git grep -F -w`로 찾았다.
   - 고친 열 파일: 146개, 없는 것 0.
   - 코드 지도 셋: 481개, 없는 것 둘(`DEVICE_LINE`, `monitor_inputs`). 둘 다 「거뒀다」로 적은 지난 이름이다.
   - 시험 이름과 고정 글은 하나씩 코드와 견줬다.
3. 핵심 gate PASS(`links`: 3124 relative link(s) checked).

## gate 출력
```
[gate] Links: 32 of 146 Markdown file(s): every link of the 13 changed, and the links to a changed path in 19 other(s); 3124 relative link(s) checked, 1959 with an anchor; 2 external link(s) not followed (no network)
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 계약 문서 셋이 아직 엔진이 쓴 글을 그대로 둔다고 적는다(`hbs_control_mcp.md` 290행, `hbs_runs.md` 64행, `hbstudio.md` 1184행). 이 꾸러미의 범위 밖이고 FU3-FIX-E가 고친다.
- FU3-FIX-B의 화면 변화 셋(좁은 도구 줄의 두 줄 모양, 잘린 덩이의 툴팁, Timeline 역할 이름의 크기)은 소유자 확인 N절에 없다.

## 의존성과 lock 변경
없음

## 리드에게 요청
1. 이어받기 안내 3.4절의 J91 줄을 FU3-FIX-E 병합 때 「닫힘(병합 커밋)」으로.
2. 소유자 확인 N절에 FU3-FIX-B의 화면 변화 셋을 더할지.
3. 「닫힘(꾸러미 FU3-FIX-D)」 자리에 병합 커밋을.
4. `hbstudio.md` 1184행도 FU3-FIX-E가 고치는지 확인.

REPORT FU3-FIX-D d108d86738862261ae0316dadaf28879b2c73193 gate=PASS