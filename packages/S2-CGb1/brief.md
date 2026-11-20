# S2-CGb1 2단계 계약(G 차선): 계약 27 행 a (`hbs_workspace` 1부의 표면)
- package: S2-CGb1 | 단계: 2 | 물결: 계약(G) | 차선: G

## 문제

2단계의 첫 실행 가능한 앱은 작업공간 서비스(`hbs_workspace`)의 넓힌 표면에 기댄다: 문서의 추가 동작, 프로젝트 폴더 훑기, 문맥, 이동, 설정 읽기, UI 상태. 계약 27은 세 행(a, a2, b)으로 나뉘어 들어오고(`D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 10.1절), 이 꾸러미는 그 첫 행(행 a)이다. 이 꾸러미가 병합되어야 S2-CGc1과 물결 1의 S2-G3이 시작한다.

## 목표

- 계획 4절이 행 a에 준 표면(4.7절의 "S2-G3 (part 1, row a)" 목록)이 설명 문서, 컴파일되는 골격, 행 a의 fixture(4.5절 표의 `project.rs`, `settings.rs` 행 a), 문서의 사례 목록과 함께 이 가지에 있다.
- 뒤의 꾸러미(S2-G3, 그리고 그 뒤의 S2-CGb2, S2-CGb3)는 계획 10.2절의 범위만 고쳐서 끝낼 수 있다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md`: 0절(G-1~G-16), 1~3절, 4절 전체, 8절, 9절(매니페스트와 확인할 것 2, 5, 6, 9, 10), 10.1~10.2절, 11절. 부록 `S2-CG\part-g.md`의 계약 27 부분.
- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 전체. 특히 1~2절(OD 답), 8절(`version`과 정책), 9절(꾸러미 id, **단계 표지를 보는 시험의 자리**: 계획 4.6절의 문장을 대신한다).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md`(N 차선의 답. 두 차선이 만나는 곳은 그것을 따른다).
- 지금의 `docs\interfaces\hbs_workspace.md`(계약 45)와 `hbs_files.md`, `crates\hbs_workspace`의 소스와 시험, `crates\hbs_files`의 공개 표면.
- `docs\architecture\quality-rules.md` 2장(설정 표)과 PF·ST·RS 규칙, `docs\spec\ux.md`(1, 2.1~2.1.3, 3, 11절), 설계 11장의 `hbs_workspace` 행.
- 참고: S2-CGa가 같은 방식으로 한 결과(`docs\interfaces\hbs_shell.md` 48절, 특히 48.10 배치의 글과 48.17 확인할 것 9).

## 계약과 접점

- 표면, 동작, 상한, fixture, 사례 목록은 계획 4절과 부록이 정한다. 이름은 계약을 쓰는 네가 정한다(4.2절 머리). 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 계약 45는 넓힌다. 바뀌는 기존 시험은 계획이 나열한 것(G-13)뿐이다. 그 밖의 기존 시험은 그대로 통과한다.
- 행 a2와 b가 뒤에 같은 크레이트를 넓힌다. 이 행이 쓴 시험과 fixture는 그 뒤에도 참이어야 한다(4.7절, G-16).
- 매니페스트: `crates\hbs_workspace\Cargo.toml`(보호)에 행 a의 의존(`hbs_files`, `serde`, `serde_json`)만 더한다(계획 9절). `Cargo.lock`은 계획 9절의 방법(`update` 없이)으로 바뀌고, `hbs_workspace` 항목 밖이 바뀌면 멈추고 보고한다.
- 확인할 것 2(백그라운드 executor의 `std::fs` 일이 `run_until_parked`에서 도는가), 5(저장 단계의 실패와 임시 파일 지우기의 실패를 서비스에 이음매 없이 만들 수 있는가), 6(관리자 권한과 `.cmd` 없이 scratch 아래에 링크 항목을 만들 수 있는가), 9(UI 상태의 글: `deny_unknown_fields`가 겹친 멤버와 모르는 멤버를 거절), 10(1단계 `hbs_files::parse_toml` 트리가 뿌리 키의 값과 바이트 범위를 주고 겹친 키를 거절하는가)을 이 행의 탐침 시험으로 답한다. 계획이 정한 대안이 있는 것(5, 6)은 그 대안을 따르고 보고서에 적는다. 대안이 없는 것이 맞지 않으면 멈추고 보고한다.
- UI 상태의 글에 `version` 같은 wire 키 이름이 들어가면 S2-CG 결정 8절대로 한다(정책은 고치지 않는다).
- 시험이 디스크를 쓰면 자기 worktree의 `target\` 아래 scratch에서만 쓴다. fixture에 실제 경로, 사용자 이름, 이 PC의 폴더를 넣지 않는다(4.4절 마지막 줄, AGENTS 4절).

## 범위 밖

- 행 a2와 b의 표면(파일 종류, 테스트 색인, `unsaved`, 설정 쓰기, 줄 옮기기, 앱 자리, 레지스트리, 분석, 완성). 뷰와 `hbstudio`(S2-CGc1). `hbs_files`와 N 차선의 크레이트. 고칠 것이 보이면 보고서에 요청한다.
- `ux.md`, 참고서, 설계, 결정 기록.

## 수용 기준

1. 골격이 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, real인 함수와 상수마다 시험이 있고(계획 4.6절. `SETTING_KEYS`는 `quality-rules.md` 2장의 표를 `include_str!`로 읽어 견준다), fixture마다 그 성질을 확인하는 시험이 있다.
2. 확인할 것 2, 5, 6, 9, 10이 답해졌고 그 근거 시험과 결과가 문서와 보고서에 있다.
3. `hbs_workspace.md`가 행 a의 표면, 보장, 호출자가 가정하면 안 되는 것(4.4절), 호출자의 의무, 4.5절의 행 a 사례 목록(프로젝트 훑기, 문서, 설정 읽기, UI 상태), 출처를 적는다.
4. S2-G3이 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다. 단계 표지를 보는 시험은 S2-G3의 시험 폴더에만 있다(결정 9절).
5. 계약 45의 기존 시험이 G-13이 나열한 곳 말고는 고치지 않은 채 통과한다.
6. 핵심 gate가 통과한다. 주도 세션이 병합 뒤 전체 gate를 돌린다.

## 추측 금지

- 계획, 결정, `quality-rules.md`, `ux.md`가 정하지 않은 상한, 기본값, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CGb1\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.
