# S3-C0 셋째 행: windows 기능의 빈 곳과 검토의 경미
- reviewed_commit: c0d17f201fb10d5f1bc59859ffabfbe4e629c10e | base: b1900ccaa95510b8e3559306bef7637da701c7f5 | 검토: `review.md`(PASS, 경미 다섯, 계약의 문제 K1~K6)

주도 세션의 판정이다(`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 11절). 이 꾸러미 뒤로 매니페스트와 `tools/policy`를 고칠 행이 없어서(ADR 0032 A, T-13) 같은 가지에 셋째 행으로 고친다. 고치는 방법은 네가 정한다. 재검토는 없다.

**이 회차의 자리.** `D:\hbstudio-wt\g1`의 가지 `pkg/S3-C0`에 커밋을 더한다. 범위 파일은 그대로다.

## 고칠 것

1. **K1, K2, F1: `windows` 기능.** 3단계에 계획된 Win32 부름이 컴파일되도록, 크레이트마다 필요한 기능을 빠짐없이 켠다. 계획된 부름의 목록은 두 계획과 부록(`S3-C\plan.md`, `part-engine.md`, `part-proto.md`, `part-adapter.md`)에서 읽는다: `hbs_transport`(시리얼 열기와 설정, 시간 제한, 제어선 읽기, 읽기와 쓰기. TCP는 `std::net`. DLL 적재는 3단계에 없다: ADR 0032 D, OD-77), `hbs_cli`(콘솔 제어 처리기, 무장 중 절전 막기, 절전 알림 등록), `hbs_adapter`(단조 카운터). 기능이 그 부름을 여는지는 windows-0.62.2 원본의 `#[cfg(feature = ...)]` 줄로 확인한다(이 PC의 cargo 레지스트리 사본을 읽는다. 바깥 네트워크를 쓰지 않는다). 보고서에 부름마다 그 기능과 원본의 줄을 표로 적는다. 시리얼의 길이 계약 32c에서 갈릴 수 있으면(K2) 두 길이 모두 컴파일되는 기능 집합을 켜고 그 사실을 적는다. 매니페스트 주석과 `docs/architecture/dependencies.md`의 줄(18행, F1)을 사실대로 고친다.
2. **K1의 확인 수단.** g1의 gate는 gpui 쪽 기능 통일 때문에 빠진 기능을 보지 못한다. 기능 통일이 없는 빌드로 확인한다: 같은 worktree에서 `.\tools\cargo.ps1 check -p hbs_transport --locked`와 `-p hbs_cli`, `-p hbs_adapter`를 따로 돌린다(골격이 비어 있어 이것만으로는 부름을 보지 않는다. 그래서 1의 원본 cfg 대조가 근거다). 결과를 보고한다.
3. **F2:** `tools/README.md:323-325`의 규칙 좁힘 글을 Step 0 3.7절의 사실(지금 정책이 표현할 수 있는 꼴)대로 고친다.
4. **F3:** 보고서 수용 7의 글을 "worktree 안에서는 확인 못 함. 사본 탐침의 결과는 참고이고 그 방식은 다시 쓰지 않는다"로 고친다(판정 6절의 2).
5. **F4:** 수용 8의 근거를 `testBins` 세 항목이 각각 작동하는지 가르는 근거로 바꾸거나, 가를 수 없다고 적는다.
6. **F5와 앞 행 요청 9:** 새 매니페스트 열 곳의 `[features]` 주석이 드는 `tools/README.md`의 절 이름을 바른 이름("The `fixtures` feature in the manifests")으로 고친다. base의 기존 넷은 이 꾸러미의 범위 밖이면 그대로 두고 보고한다.
7. **K4:** `dependencies.md:26`의 `hbs_machine_store`와 `windows`의 글을 판정 6절 2(쓰지 않는다)대로 고친다.
8. **K6:** `tools/policy/layers.json`의 `testBins.about` 글을 `hbs_adapter`의 자기 항목(N OD-44 (a))을 포함하도록 고친다.

## 하지 않을 것

- 위 밖의 매니페스트, 정책 변경. 새 외부 크레이트. toolchain 설치나 삭제. 사본을 `-Tree`로 검사하는 탐침.

## 보고

- `report.md`의 머리(commit, gate)를 이 행의 커밋과 gate로 고치고 "변경 요약"의 맨 앞에 `### 셋째 행(판정 11절)`을 넣는다: 결함과 K마다 한 일. 앞의 소절은 지우지 않는다. 핵심 gate와 `-Mode full` gate를 모두 통과시킨다.
