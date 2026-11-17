# T050 r2 결정 전달
- task: T050-agent-isolation | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰는 없었다)
- rebase: 없음. 브랜치 `task/T050-agent-isolation`의 r1 커밋(d4659825427c1f4feb92d1e277a79ac427c4f87d)에 이어서 커밋한다. 기준은 지시서 그대로다.

r1은 구현과 실제 실행 전에 멈추고 물었다. 지시서가 독립 워크스페이스를 요구하면서 그 매니페스트·lock·`.cargo` 설정을 보호 경로로 허용하지 않았다. 멈추고 물은 것이 맞다. 지시서의 빠짐이다(T003 지시서에는 있었다). 실제 에이전트를 한 번도 띄우지 않은 것도 확인했다.

## 매니저 결정

1. **이번에 허용하는 보호 경로를 더한다.** 지시서의 "이번에 허용하는 보호 경로"는 "없음" 대신 아래 "범위"의 셋이다. 셋 다 지시서의 수정 가능 경로(`spikes/agent-isolation/**`) 안이다.
2. **`.cargo/config.toml`에는 산출물의 자리만 둔다.** 다른 빌드 설정(rustflags, 대상, 툴체인, 레지스트리, 별칭 등)을 두지 않는다. 환경 변수(`CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`)는 여전히 설정하지 않는다(`AGENTS.md` 5절).
3. **루트 워크스페이스와 제품의 매니페스트·lock은 그대로다.** 루트의 `Cargo.toml`, `Cargo.lock`, `.cargo\`를 바꾸지 않는다.
4. **나머지는 지시서 그대로다.** 매니저 결정 1~8, 안전 조건 전부, 실행 횟수의 상한(에이전트마다 3번. r1에서 쓴 횟수는 0), 수용 기준 1~8, 범위와 제약이 모두 그대로다. 실행 전에 예상 프로세스의 경로·인자 규칙을 코드와 보고서에 먼저 적는다는 r1 보고서의 계획도 그대로 따른다.

## 기각하거나 보류한 것과 이유

- 리뷰가 없었으므로 기각한 결함은 없다.

## 범위

지시서(`D:\hbstudio-wt\coord\tasks\T050-agent-isolation\brief.md`) 전체와 위의 결정이다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

### 이번에 허용하는 보호 경로
- spikes/agent-isolation/Cargo.toml (스파이크의 독립 워크스페이스 매니페스트)
- spikes/agent-isolation/Cargo.lock (그 워크스페이스의 lock)
- spikes/agent-isolation/.cargo/config.toml (빌드 산출물을 자기 worktree 루트의 `target\` 아래에 두는 설정만)

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T050-agent-isolation\report-r2.md (형식: docs\process\workflow.md 5.2. 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호)
- 검증과 보고서에 적을 것은 지시서의 "보고" 그대로다.
- 창의 마지막 줄: `REPORT T050 r2 <커밋> gate=PASS|FAIL` (스파이크라 gate가 없으므로 지시서의 검증 명령과 수용 기준 1~8의 결과로 적는다)
