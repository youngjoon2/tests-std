# S47-X 병합 gate의 결함 (4단계 병합, main a216431 위)
- 관찰한 트리: main ef51e448(4단계 수정 회차 끝 f0f2c3d7과 그 앞의 5단계 커밋을 병합한 트리). 로그: `D:\hbstudio\target\lead\s4-merge-full-2.log`

주도 세션의 전체 gate가 tests 단계에서 실패했다. 같은 트리에서 그 시험만 따로 돌리면 지난다. 간헐이다. 재실행으로 넘기지 않는다(판정 75절의 5, 77절의 14와 같은 규칙).

## M1 [주요] `hbs_run_store` 기록 정리 시험의 간헐 실패
- 시험: `crates/hbs_run_store/tests/cleanup/mod.rs`의 `cleanup::only_the_confirmed_closed_folder_is_removed_and_input_and_neighbor_remain_byte_exact`(37행의 unwrap).
- 관찰: 전체 작업공간 시험 중에 `Err(Access { path: "<case>\기록 폴더\실행 결과 out\.hbs-removed\20261120T093000Z-00000001", detail: "파일 이름, 디렉터리 이름 또는 볼륨 레이블 구문이 잘못되었습니다. (os error -2147024773)" })`가 났다. 같은 트리에서 `.\tools\cargo.ps1 test -p hbs_run_store --test hbs_run_store -- cleanup`은 두 시험 모두 지난다.
- 기대: 기록 정리(선택한 실행 폴더만 지움)는 언제나 같은 결과를 낸다. 실패한다면 원인(이름 꼴, 핸들 기준 이름 바꾸기, 다른 시험과의 공유 자리, 시간 등)을 찾아 결정적으로 재현하는 시험과 함께 고친다. 제품 쪽 원인이면 데이터 손실 쪽 결함으로 다루고, 실패가 언제나 지우지 않는 쪽(fail-closed)인지 보고한다.

## 차례와 보고
하던 커밋을 끝낸 뒤 이것부터 한다. 커밋은 `S47-X: S5-RF M1: <요약>`. `report.md` 진행 표에 줄을 더하고, 고친 원인과 시험을 `report-5.md`(아직 없으면 진행 표의 그 줄)에 적는다.
