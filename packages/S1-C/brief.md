# S1-C 1단계 계약 (N 차선)
- package: S1-C | 단계: 1 | 물결: 계약(물결 앞) | 차선: N

## 문제

1단계(창 없는 최소 줄기, 설계 12장)의 구현 꾸러미들은 서로의 구현을 기다리지 않고 병렬로 돌아야 한다. 그러려면 크레이트 사이를 넘는 타입, 파일 형식, 기준 파일이 먼저 정해져 main에 있어야 한다. 지금 작업공간에는 `hbs_rpc`, `hbs_ui`, `hbs_shell`뿐이고 1단계의 크레이트 15개와 그 계약(13~21, 43, 44, 47)은 없다.

## 목표

- 1단계의 N 차선 계약이 main에 병합될 수 있는 모양으로 가지 `pkg/S1-C`에 있다: 계약마다 설명 문서, 컴파일되는 골격, 손으로 만든 fixture와 기준 파일.
- 이 뒤의 1단계 구현 꾸러미(계획 7.2절의 S1-1 ~ S1-15)는 자기 크레이트의 `src`와 `tests`만 고쳐서 끝낼 수 있다. 매니페스트, lock, 정책, fixture, 접점 문서를 고칠 일이 없다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-C\plan.md`: 계약 계획. 이 꾸러미의 규범이다. 0장(규약)과 5장(fixture 규칙), 6장(정책 변경)은 모든 단위가 읽는다. 단위마다 1~4장에서 자기 계약과 자기가 기대는 계약의 절을 읽는다.
- `D:\hbstudio-wt\coord\packages\S1-C\decisions.md`: 계획의 열린 결정에 대한 주도 세션의 답. 계획과 다르면 이 파일이 맞다.
- 설계: 계획이 인용하는 장과 절. 적어도 1장(원칙과 정직성 규칙), 자기 계약이 나온 장(3, 4, 6, 7, 14장 가운데).
- `docs\architecture\quality-rules.md`에서 계획이 인용하는 규칙 ID, `docs\architecture\dependencies.md`(대장), `tools\README.md`(금지 API, fixture가 지나야 하는 훑기).
- `hbs_rpc` 단위: `docs\interfaces\hbs_rpc.md`와 `docs\architecture\interfaces.md` 4.10절. `hbs_text` 단위: 설계 부록 A와 `legacy\crates\hbs_doc`(원료로만 읽는다. 의존하지 않는다). `hbs_testkit` 단위: `legacy\salvage\supervisor\`.

## 계약과 접점

- 계약 목록, 크레이트별 공개 표면, fixture와 기준 파일의 이름과 위치, 정책 변경은 `plan.md` 3~6장이 정한다. 시그니처는 계획대로 쓴다. 컴파일하려면 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 골격의 규칙은 계획 C-1이다: 본문이 필요한 곳은 그 크레이트의 오류나 진단 종류의 한 갈래 `NotInThisStage`로 답한다. "real"로 적힌 것은 이 꾸러미에서 동작하고 시험이 있다. 계약 47(`hbs_testkit`)과 계획이 "working at contract time"으로 적은 것은 동작하는 코드로 넣는다.
- fixture의 규칙은 계획 C-2와 5장이다: 손으로 만든 값이고, 해석기·복호기·계획기·가드·fold·코덱을 부르지 않는다. 기준 파일은 계획과 설계에서 손으로 쓴다. 다이제스트는 독립된 도구로 계산하고 명령을 보고서에 적는다.
- 일은 계획 7.1절의 순서로 한다: 뼈대(매니페스트, lock, 정책, 빈 크레이트) → 행 a → b → c → d → e → f → g. 한 행의 단위들은 겹치지 않는 경로를 쓴다. 행마다 커밋 하나다.
- 승인된 의존성 변경: 계획 6장의 것만. `proptest`, `sha2`, `toml_edit`(결정 OD-39), `serde`, `serde_json`, `futures`. 그 밖의 외부 크레이트는 없다.

## 범위 밖

- G 차선의 계약(45, 46)과 Zed 참고서의 절. 꾸러미 S1-CG다.
- 구현: 골격의 `NotInThisStage` 자리를 채우는 일은 물결 꾸러미가 한다.
- `tools\`의 gate 규칙 변경(fixture 경로 규칙, 전송 필드 훑기의 변경), `docs\design\`, `docs\architecture\`, `docs\adr\`, `docs\spec\`, `docs\process\`, `AGENTS.md`. 고칠 것이 보이면 보고서에 요청한다.
- 2단계 이후의 것: 계획이 "later contract"로 적은 모든 것.

## 수용 기준

1. 전체 gate가 이 가지에서 통과한다(`tools\gate.ps1 -Mode full`). 작업공간의 구성원은 18개다.
2. 계약 13~21, 43, 44, 47마다 `docs\interfaces\` 아래에 설명 문서가 있다. 문서는 보장하는 것, 호출자가 가정하면 안 되는 것, 설계의 어느 절에서 왔는지, 이 단계에 없는 것과 그것을 넓히는 계약을 적는다.
3. 계획 7.2절의 구현 꾸러미마다, 그 꾸러미의 수용을 확인할 fixture와 기준 파일이 이 가지에 있다: 계획 1.2절의 입력 파일과 기준 파일 전부, 1.4절의 사례마다 계획·포트 각본·기대 사건·기대 fold의 fixture, 5장 표의 파일 전부.
4. fixture 모듈은 `fixtures` 기능 뒤에 있고, 손으로 만든 값을 돌려준다. fixture가 든 데이터 파일마다 그 파일의 바이트 성질(줄 끝, BOM 유무, 계획이 적은 줄 수나 토큰 위치)을 확인하는 시험이 있다.
5. 같은 시나리오를 손으로 쓴 여러 모양이 서로 맞는다는 시험이 있다: 사건 fixture의 단계 참조가 계획 fixture의 노드를 가리킨다. 기록 기준 파일과 대화록 기준 파일이 인용하는 다이제스트가 `fixtures\s1\digests\`의 값과 같다.
6. `NotInThisStage`는 계획 4장이 적은 자리에만 있다. `.rs` 파일 밖에서 본문 없는 자리를 다른 식으로(빈 값, 기본값, `todo!`) 때운 곳이 없다.
7. `tools\policy\layers.json`, `tools\policy\wire-fields.txt`, 뿌리 `Cargo.toml`, `Cargo.lock`, 크레이트별 매니페스트와 `clippy.toml`의 변경이 계획 6장과 같다. 다른 곳은 보고서에 이유가 있다.
8. 이 가지를 기준으로 삼은 구현 꾸러미가 매니페스트, lock, 정책, `clippy.toml`을 고칠 필요가 없다는 것을 보인다: 크레이트마다 계획 6장의 의존(일반, dev, 기능 전달)이 매니페스트에 다 들어 있다.
9. 커밋하는 파일에 사용자 경로, 실제 주소·포트·시리얼, 옛 실행 도구의 이름과 옛 어휘가 없다(`scans` 단계 통과).

## 추측 금지

- 계획이 **[OD-n]**으로 표시한 것은 `decisions.md`가 답했다. 그 밖에 계획과 설계가 정하지 않은 것을 만나면 지어내지 않고 보고한다. 기준 파일의 한 바이트라도 근거 없이 정하지 않는다.
- 계획이 "Not verified"로 적은 것(`toml_edit`의 범위 정보, dev 전용 크레이트의 실행 파일이 `layers` 단계를 지나는지, gate의 인자 아래에서 cargo 기능의 동작)은 이 꾸러미에서 처음 확인된다. 계획과 다르게 나오면 우회하지 말고 보고한다.
- 정책 파일을 계획 6장보다 더 풀지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-C\report.md
- 이 꾸러미는 여러 에이전트가 행별로 나눠 한다. 행을 닫는 에이전트가 그 행의 핵심 gate 출력과 커밋을 `report.md`의 "변경 요약"에 행 이름과 함께 더한다. 마지막 행을 닫는 에이전트가 전체 gate 출력을 붙이고 `REPORT` 줄을 낸다.
- 검토 에이전트는 꾸러미 worktree에서 cargo와 gate를 돌려도 된다(주도 세션의 허락). 탐침 파일은 그 worktree의 `target\` 아래에만 만든다.
