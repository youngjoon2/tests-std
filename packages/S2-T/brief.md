# S2-T 2단계 끝의 gate 변경 (계획 L-7): `NotSupportedYet`의 단계 끝 허용 목록, 데모 팩 이름의 검사
- package: S2-T | 단계: 2 | 차선: N(도구)

## 문제

계획의 후속 L-7(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 11절)은 2단계 끝에 gate가 기계적으로 볼 것 둘을 남겼다. 지금 gate에는 둘 다 없다.

1. **`NotSupportedYet`의 단계 끝 허용 목록**(S1-C 결정의 OD-45, 계획 0절의 C-7): 2단계 뒤 `NotSupportedYet`은 `hbs_plan`(코드 명령)과 `hbs_cli`(3단계의 명령과 선택)에만 남는다. 다른 크레이트의 `.rs`에 나오면 `-Mode full -StageEnd`가 실패해야 한다.
2. **데모 팩의 증명 규칙**(`docs\interfaces\demo-pack.md` 5절): `crates/*/src/` 아래에서 `src/fixtures/` 밖의 어떤 파일도, `packs/` 아래의 어떤 파일도 데모 팩의 id(`demo`), 타입(`demo.fan`), 단위(`rpm`, 차원 `demo.rotation`), 명령(`demo.spin_up`)을 적지 않는다. 시험과 fixture는 적어도 된다. 5절이 적은 검색(`grep -rn -E "\bdemo\b|spin_up|\brpm\b|demo\.rotation|demo\.fan" ...`)과 같은 것을 gate가 언제나(단계 끝만이 아니라) 본다. S2-CX 뒤 std 팩은 `packs/std/`에 있다(`fixtures/s2/packs/std/`는 없어진다. 둘 다 있으면 둘 다 본다).

## 목표

- gate의 scans 단계(또는 맞는 단계)가 위 둘을 보고, 어긋나면 파일과 줄과 까닭을 적고 실패한다. 규칙을 `tools/README.md`의 Scans 절과 `tools/policy/`의 맞는 파일에 적는다.
- `#[cfg(test)]` 모듈 안의 글은 시험이므로 허용한다(5절: "시험과 fixture는 적어도 된다"). 그 경계를 gate가 어떻게 가르는지 README에 적는다.
- 지금의 main에 위반이 있으면 고친다: 5절이 든 `crates/hbs_schema/src/unit.rs` 30줄의 문서 주석(팩 id `demo`를 적는다)은 이 팩의 이름이 아닌 예로 바꾼다(그 주석만). 그 밖의 위반이 나오면 고치지 않고 파일과 줄을 보고한다.

## 필독

- `tools\README.md` 전체(특히 Scans, 단계 끝, gate의 자기 시험), `tools\gate.ps1`의 scans 단계, `tools\policy\names.json`.
- `docs\interfaces\demo-pack.md` 5절, `S2-C\plan.md` 0절의 C-7, 11절의 L-7.

## 계약과 접점

- 고칠 수 있는 곳: `tools/**`(보호 경로, 이 꾸러미에 허락됨), `crates/hbs_schema/src/unit.rs`(그 문서 주석만). `.ps1`은 ASCII로만 쓴다(AGENTS 6절).
- 같은 main에서 S2-CX(std 팩을 `packs/std/`로 옮김)가 다른 worktree에서 돈다. 이 꾸러미는 `packs/`, `fixtures/`, `hbs_files`, `hbs_catalog`를 고치지 않는다. 검사는 두 자리를 모두 견딘다.
- gate의 자기 시험이 있으면 새 규칙마다 실패하는 사례와 통과하는 사례를 둔다(`tools/README.md`의 방식).
- 단계 끝 검사(`-StageEnd`)에 지금 걸리는 `NotInThisStage` 낱말(주석과 시험의 상수)은 이 꾸러미의 일이 아니다(단계 끝 손질의 몫). 이 꾸러미의 `-Mode full -StageEnd` 확인은 그 낱말을 뺀 결과로 보고한다.

## 수용 기준

1. 위 둘마다 gate가 실패하는 사례와 통과하는 사례(자기 시험 또는 손으로 만든 임시 트리)가 있다.
2. 지금의 main 트리에서 새 검사가 통과한다(위 주석을 고친 뒤). `NotSupportedYet` 허용 목록은 `hbs_plan`, `hbs_cli` 밖에서 나오는 것이 없는지 보고한다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-T\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
