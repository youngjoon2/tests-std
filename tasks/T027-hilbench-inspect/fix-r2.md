# T027 r2 수정 전달
- task: T027-hilbench-inspect | round: 2 | based_on: report-r1.md (status: blocked)
- rebase: 필요 없음. 브랜치 `task/T027-hilbench-inspect`의 r1 커밋(581168096436694d9ade93b160089c7c0fcf8f4a) 위에 이어서 한다.

r1은 리뷰로 가지 않았다. 보고서의 막힘(수용 기준 12의 시험에 필요한 의존이 허용 범위 밖)을 아래 결정으로 푼다. 지시서의 빈틈이었고, 멈추고 보고한 것이 맞다. r1의 `serde` 정리는 그대로 둔다.

## 반드시 고칠 결함

없음(리뷰 전이다).

## 매니저 결정

1. **`futures`의 의존을 승인한다.** `docs\architecture\dependencies.md` 1장이 허용한 크레이트다. `hbs_rpc`가 같은 판과 구성으로 쓰고 있어 lock에 새 외부 패키지가 생기지 않는다.
   - 시험용: `crates/hbs_hilbench/Cargo.toml`의 dev 의존에 `futures = { version = "=0.3.31", default-features = false, features = ["std", "async-await", "executor"] }`를 더해도 된다(`hbs_rpc`의 dev 의존과 같다).
   - 제품 코드가 사건 스트림을 직접 다뤄야 하면(예: 이 모듈이 안에서 구동하는 설계) 일반 의존에 `futures = { version = "=0.3.31", default-features = false, features = ["std", "async-await"] }`를 더해도 된다(`hbs_rpc`의 일반 의존과 같다). 필요하지 않으면 더하지 않는다.
   - `Cargo.lock`은 `hbs_hilbench` 항목의 그 연결만 바뀐다. 새 외부 패키지나 판의 변경이 생기면 멈추고 보고한다.
   - 제품에 비동기 실행기를 더하지 않는다. 실행은 호출자의 실행기가 한다(`docs\interfaces\hbs_rpc.md`: "테스트만 futures executor를 쓴다").
2. 사건 구동을 이 모듈 안에서 할지 호출자에게 넘길지는 지시서대로 네가 정한다(지시서의 매니저 결정 6, 수용 기준 12).
3. 접점 10에 호출자가 `futures`에 기대지 않고 사건을 받는 표면을 더하는 안(보고서의 둘째 안)은 이 작업에서 하지 않는다. 필요하다고 판단하면 보고서의 "매니저에게 요청"에 남긴다.

## 기각하거나 보류한 것과 이유

- 없음.

## 범위

- 지시서(`D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md`)의 전부다. r1에서 하지 못한 수용 기준 1~16을 한다.
- 수정 가능 경로와 그 밖의 제약은 지시서와 같다. 보호 경로 `crates/hbs_hilbench/Cargo.toml`과 `Cargo.lock`의 허용에 결정 1의 것을 더한다. 지시서 "승인된 의존성 변경"의 "새 의존은 없다"는 결정 1로 바뀐다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\report-r2.md (형식은 지시서의 "보고"와 같다. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md`
- 창의 마지막 줄: `REPORT T027 r2 <커밋> gate=PASS|FAIL`
