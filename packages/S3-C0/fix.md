# S3-C0 둘째 행: 걸음 2가 필요한 매니페스트 몫
- reviewed_commit: 21108c1b7b57c6c993c7d1353822a123cc79541c | base: b1900ccaa95510b8e3559306bef7637da701c7f5 | 검토: 아직 없음(이 행 뒤에 별도 검토가 이 꾸러미 전체를 본다)

이것은 검토의 결함이 아니다. 걸음 2의 지시서를 쓰면서 나온 매니페스트 몫이고(`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 8절의 3), 이 꾸러미 뒤로 매니페스트와 `tools/policy/layers.json`을 고칠 행이 없어서(ADR 0032 A) 같은 가지에 둘째 행으로 더한다.

**이 회차의 자리.** `D:\hbstudio-wt\g1`의 가지 `pkg/S3-C0`에 커밋을 더한다. 범위 파일은 `D:\hbstudio-wt\coord\packages\S3-C0\scope.txt` 그대로다.

## 더할 것

1. **`hbs_files` → `hbs_plan`의 일반 간선.** S3-CX의 import 매핑 함수가 `hbs_plan::ImportSource`를 이름으로 부른다(계층 정책은 `@pure_data`로 허용한다). `crates/hbs_files/Cargo.toml`은 범위에 없다: 범위 파일에 `protected crates/hbs_files/Cargo.toml`을 더한다(주도 세션이 더했다).
2. **`hbs_workspace`의 `fixtures` 기능이 `hbs_plan/fixtures`를 켠다.** S3-CGa1이 S3-C4p의 손 값(`hbs_plan::fixtures`)을 쓴다. `hbs_workspace`가 `hbs_plan`을 이미 의존하면 기능 줄만, 아니면 간선과 함께.
3. **`hbs_workspace`의 `fixtures` 기능이 `hbs_machine_store/fixtures`를 켠다.** S3-GW2의 `hbs_workspace` `src/fixtures/`가 저장의 fixture를 이름으로 부를 수 있게(이 행의 보고 요청 5). `machine-store-app` 규칙은 그대로 둔다(좁히는 것은 주도 세션의 정책 조정이다).
4. **`testBins`에 `hbs_simhost: [hbs_testkit]`.** S3-C1 d나 S3-F1의 `hbs_simhost` 시험이 `hbs-peer.exe`를 띄울 수 있게(부록 `part-engine.md` 2절, 이 행의 보고 요청 4).

## 하지 않을 것

- 위 넷 밖의 매니페스트, 정책 변경. 새 외부 크레이트.
- toolchain을 설치하거나 지우는 일(AGENTS 6절). `target\` 아래 사본을 `-Tree`로 검사하는 탐침은 다시 쓰지 않는다.

## 보고

- `report.md`의 머리(commit, gate)를 이 행의 커밋과 gate로 고치고 "변경 요약"의 맨 앞에 `### 둘째 행(판정 8절의 3)`을 넣는다: 넷마다 한 일과 `Cargo.lock`의 바뀜. 앞의 소절은 지우지 않는다. 핵심 gate와 `-Mode full` gate를 모두 통과시킨다.
