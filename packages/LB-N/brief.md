# LB-N 로컬 벤치 층의 구현 (구현 에이전트, n4)

- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. worktree는 `D:\hbstudio-wt\n4`, 가지는 `pkg/LB-N`.
  - 이 PC는 공용이다. CPU 부하 시험은 `D:\hbstudio-wt\coord\packages\ONB\common.md` 끝의 J122대로만 돌린다: Idle 우선순위, burner 8 이하, 10분 이하.
- **설계와 계약은 정해져 있다(P2-C가 병합함).**
  - ADR 0057 `docs\adr\0057-local-bench-layer.md`
  - 설계 초안 `packages\DRAFT\DRAFT-2.md` 1절
  - 계약 문서에서 `LB-N`이라고 적힌 곳 전부: `hbs_bench.md`, `hbs_files.md`, `hbs_cli.md`, `hbs_record.md`, `hbs_station.md`, `hbs_wire.md`, `hbs_schema.md`
  - 손 fixture `fixtures\s11\bench_layers\`, `fixtures\s11\record5\`
  - P2-C 보고 `packages\P2-C\report-1.md`(「남은 것」)
- **이 꾸러미는 N 구현이다.** 계약대로 동작을 만들고, 골격을 지운다.
  - **골격 지우기.** 로컬 층 몫의 `NotInThisStage`를 모두 지운다: `hbs_files::bench_layers`, `hbs_bench`의 `local.rs`. `BenchKind::NotInThisStage`는 `suite.rs`(SUITE-N1의 몫)가 아직 쓰므로 그 변형은 남긴다.
  - **닿는 곳.**
    - 로컬 층 복호와 두 층 합치기, 값마다 층: `hbs_bench`
    - 짝 파일 읽기: `hbs_files`. 없으면 「없음」이고, 읽지 못하면 오류다.
    - 벤치 명령의 stderr 첫머리 줄과 사전 점검의 `쓸 수 없음(주소 없음)`: `hbs_cli`
    - 기록 머리의 층과 `inputs`: `hbs_record`
    - 새 프로젝트 템플릿의 `.gitignore`에 `*.bench.local.toml` 줄
  - **기록 판.** `RECORD_VERSION`을 5로 올리고 판 4도 읽는다. 다른 꾸러미가 먼저 올려 병합했으면 그대로 둔다.
  - **화면 몫은 LB-G다.** 이 꾸러미에서는 하지 않는다: 출처 표시, 「이 PC」 구역, 마법사.
- **수용 기준.**
  1. DRAFT-2 1.6절 LB-N의 수용 1~5.
     - 로컬 층의 허용 밖 키는 줄·칸이 붙은 진단으로 거부한다.
     - 두 층 모두 주소가 없으면 `쓸 수 없음(주소 없음)`이고 포트를 열지 않는다.
     - 로컬 층의 `expect`가 바뀌면 지문이 바뀐다. `address`만 바뀌면 지문은 같고 잠금 키가 바뀐다.
     - 기록 머리가 장비마다 층을 적고, `inputs`에 두 파일의 바이트가 따로 있다.
     - 로컬 파일을 읽지 못하면 오류다. 공용 층만으로 진행하지 않는다.
  2. `fixtures\s11\bench_layers\`의 손 사례(`layered.cases`, `refused\*`의 기대 진단, `control.lines`)와 `fixtures\s11\record5\`를 시험이 그대로 읽어 맞춘다. 손 바이트는 바꾸지 않는다. 계약과 코드가 맞지 않으면 계약을 고치지 말고 보고한다.
  3. 실제 포트나 장비를 열지 않는다. 시험은 연습 세션이나 메모리 상대로 한다.
  4. 바뀐 동작의 문서를 고친다: 설명서, 기능 사양서, 코드 지도, 계약 문서의 상태 표시.
  5. 핵심 gate PASS.
- **별도 검토.** 병합 전에 Fable 5.2 검토 에이전트가 안전 렌즈로 따로 본다: 주소 결합, 잠금 키, 지문, 「층이 없을 때 다른 것으로 세우지 않음」. 보고에 그 검토가 볼 곳(함수, 차례)을 적는다.
- **보고.** 마지막 줄은 `REPORT LB-N <커밋> gate=PASS|FAIL`.