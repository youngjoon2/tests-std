# LB-G 로컬 벤치 층의 화면 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/LB-G`.
- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. 이 PC는 공용이다(J122, `ONB\common.md` 끝).
- **설계와 계약.** ADR 0057, `packages\DRAFT\DRAFT-2.md` 1절(1.6 LB-G), 계약에서 `LB-G`라고 적힌 곳 전부(`hbs_station.md`, `hbs_view_bench.md`, `hbs_workspace.md` 등). LB-N(main에 병합됨)의 보고와 검토 `packages\LB-N\report-1.md`, `review.md`.
- **이 꾸러미가 하는 일.**
  - **앱이 로컬 층을 읽어 엔진에 보낸다.** 지금 station은 `bench_local: None`을 보내 로컬 층이 있는 벤치를 엔진이 `bench_local_mismatch`로 거부한다. 공용 층만으로 진행하는 길은 만들지 않는다.
  - **값마다의 층 표시.** 벤치 패널의 장비 행과 툴팁, 무장 대화상자에서 주소·신원·설정이 어느 층(`벤치 로컬 층` / 공용)에서 왔는지 보인다. 주소 없음은 `쓸 수 없음(주소 없음)`.
  - **벤치 문서 탭의 「이 PC」 구역.** 로컬 층을 따로 편집한다(계약대로). 로컬 층 파일이 깨졌으면 원인과 함께 보이고 그대로 둔다.
  - **새 프로젝트 마법사.** `.gitignore`의 `*.bench.local.toml` 줄(LB-N이 템플릿에 넣었다. 마법사가 따로 쓰는 길이 있으면 맞춘다).
- **수용 기준.** DRAFT-2 1.6의 LB-G와 계약의 시험 절을 창 없는 시험으로 본다. 실제 포트는 열지 않는다. 눈으로 볼 것은 「소유자 확인 필요」로 보고한다. 핵심 gate PASS.
- **별도 검토 없음.** 엔진과 안전 경로는 LB-N이 검토받았다. 이 꾸러미가 엔진·잠금·지문 쪽을 바꿔야 하면 멈추고 보고한다.
- **보고.** 마지막 줄은 `REPORT LB-G <커밋> gate=PASS|FAIL`.