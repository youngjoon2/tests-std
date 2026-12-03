# SLOT-N3 CSV 변환의 슬롯 꼴, 순서 기대, 끝 읽기, 부재 기대 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/SLOT-N3`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.**
- **계약.** SLOT-C가 병합한 `docs\interfaces\scenario-csv.md`의 새 절(W와 실패 뒤, 4.1·4.2 표, 대응표 판 4 `observe = "absent"`, 가정 A1~A8, 손 기준), ADR 0067, 손 fixture `fixtures\s13\slot\csv\`(짝 다섯과 `.std.csv`, `wait_over_window`, 거꾸로의 거부, `draft/timing`, `restated/**`). SLOT-C 보고의 「SLOT-N3 수용 기준 초안」(`packages\SLOT-C\report.md`). 판정 J164(R-05 설계안 A는 이 꾸러미), J174(G 차선: s7 기준을 읽는 G 시험), J178. REV-CSV1(대응표 판 3 `[roles]`, 다른 팩 타입)이 이미 main에 있다.
- **이 꾸러미가 하는 일.** `hbs_plan::scenario_csv`(앞·거꾸로·초안·다시 변환), `hbs_catalog`의 대응표 판 4, `hbs convert` 글, 그리고 새 출력(모든 테스트의 `on fail continue`, 슬롯 꼴) 때문에 바뀌는 G 시험(`hbstudio/tests/test_formats`, `fx_ui1/files.rs`, `fx_ui1b`, `hbs_view_source/tests/part2/csv_grid.rs`). s7의 얼린 기준은 바꾸지 않고 새 규칙의 기대는 `s13/slot/csv/restated/`를 쓴다(계약대로).
- **수용 기준.** SLOT-C 보고의 SLOT-N3 초안 1~7.
  - 6(시뮬레이션 `통과: 1`과 지연 모델의 실패)은 엔진의 슬롯 실행(SLOT-N2, 진행 중)이 main에 들어와야 돈다. SLOT-N2가 병합되기 전에 보고하게 되면 6을 「SLOT-N2 뒤」로 적고 나머지로 보고한다. 주도 세션이 SLOT-N2 병합 뒤 main을 합쳐 6을 닫게 한다.
  - 기존 시험이 통과하고 계약 문서, 설명서(CSV 절), 기능 사양서, 코드 지도를 고친다. 핵심 gate PASS.
- **추측 금지.** 계약과 손 fixture가 어긋나면 멈추고 보고한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT SLOT-N3 <커밋> gate=PASS|FAIL`.
