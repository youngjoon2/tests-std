# E-C AllSigned PC의 gate: Rust 네이티브 gate의 계약과 비계 (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/E-C`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n1`이다.**
- **설계의 원천.** `packages\DRAFT\DRAFT-REV.md` 8절 전체(설계안 A: Rust 네이티브 gate `hbs_gate`/`hbs-gate.exe`, 단계별 이전, 중간 상태의 `INCOMPLETE`, catch 절 규칙, 자체 시험의 이전)와 판정 J123·J161. 소유자 답: Q5 온전한 핵심 gate(E-1~E-4 전부), Q6은 「cmd 길이 되는 PC」(그 PC에서 cargo가 지은 서명 없는 exe가 돈다는 전제, AppLocker·WDAC가 막는 PC는 대상 아님), Q7은 주도 세션이 Rust로 정함.
- **이 꾸러미가 하는 일(계약 변경 + 비계).**
  - **ADR 0069.** 사내 PC의 gate 진입점: Rust 네이티브 gate, 단계별 이전과 한 단계 한 구현(중복 없음), 중간 상태의 정직성(`[gate] INCOMPLETE (not run here: …)`과 0이 아닌 끝 코드, `PASS`를 내지 않음), PowerShell 파서가 필요한 catch 절 확인의 처리, 남는 `.ps1`(worktree, vendor, third-party, 자리, hook), 다른 길(C# 5, 그대로, 싼 단계만)과 버린 까닭. `docs/adr/README.md` 색인.
  - **문서.** `tools/README.md`(단계 표에 각 단계의 구현 자리, 새 진입점 `tools\gate.cmd`, 도구 계층), `docs/architecture/dependencies.md`(도구 계층의 `serde_json`, `toml_edit`, `sha2` 사용처), `docs/process/setup.md` 11절(사내 PC에서 되는 것의 표, 이전 동안의 상태), 설계 11장(모듈 지도에 도구 계층 `hbs_gate`), `AGENTS.md`에 손대지 않는다(E-4가 진입점을 바꿀 때 주도 세션이 한다).
  - **비계.** 새 크레이트 `hbs_gate`(바이너리 `hbs-gate.exe`, 다른 `hbs_*`에 의존하지 않음, 앱 폴더에 실리지 않음)를 작업 공간과 `Cargo.lock`, `tools/policy/layers.json`의 새 계층 「도구」(프로세스를 argv로 띄우는 것을 이 계층에만 정책으로 허락: api 규칙)에 들인다. 본문은 인자·범위 파일 읽기와 「옮긴 단계 없음」의 `INCOMPLETE` 줄까지. 진입점 `tools\gate.cmd`(ASCII, CRLF): `ops\env.cmd`, `tools\cargo.cmd build -p hbs_gate --locked`, `hbs-gate.exe`에 인자 그대로. 외부 의존을 새로 받으면 `tools\vendor.ps1`, `tools\third-party.ps1` 차례(`lead.md` 4절, 네트워크는 쓰지 않는다: 이미 `vendor\`에 있는 패키지만 쓴다. 없으면 멈추고 보고).
- **수용 기준.**
  1. `tools\gate.cmd -Mode core -Scope <범위 파일>`이 `cmd.exe`에서 돌아 `[gate] INCOMPLETE (not run here: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)`와 0이 아닌 끝 코드로 끝난다(gate 자체 시험이 cmd.exe로 확인). 인자와 범위 파일의 잘못은 원인이 보이는 오류다.
  2. `hbs_gate` 크레이트가 계층 정책과 api 규칙을 지키고 시험이 있다.
  3. 지금의 `gate.ps1`의 동작과 끝 줄은 그대로다(기존 자체 시험 통과).
  4. 핵심 gate PASS, gate를 바꾸므로 `tools\test-gate.ps1`도 PASS.
- **보고.** `AGENTS.md` 8절 형식. 「리드에게 요청」에 E-1~E-4의 범위와 수용 기준 초안(DRAFT-REV 8절 표 기준)을 적는다. 마지막 줄은 `REPORT E-C <커밋> gate=PASS|FAIL`. gate는 끝날 때까지 기다린 뒤 보고한다.
