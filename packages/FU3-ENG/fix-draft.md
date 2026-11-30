# FU3-ENG 수정 회차 초안 (주도 세션, 검토가 끝나면 fix.md로)

- reviewed_commit: d12dd140d5b0ae7144d378148334dad600fb5665

## 주도 세션의 인수 gate에서 나온 것

- **L1 [주요] 응답 신호를 보내지 않고 실행을 기다리는 시험이 부하에서 제어 상실로 끝난다.**
  - 관찰: main 사본 핵심 gate(로그 `D:\hbstudio\target\lead\fu3-eng-d12dd140-core.log`)에서 `fx_stop::a_debug_stop_of_the_real_simulator_records_the_stop_and_the_unrun_test_and_exports_them`가 실패했다(`crates/hbs_cli/tests/fx_stop/mod.rs:388`, 엔진의 끝 코드가 0이 아님).
  - 그 실행의 기록에 `{"k":"control_lost","reason":"heartbeat_expired",…}`가 있다(남은 자리 `D:\hbstudio-wt\n1\target\testkit\case-24704-262`).
  - 시험은 디버그 실행이 끝나기를 기다리는 동안 응답 신호를 보내지 않는다. 실행이 3초 임대보다 길어지면 엔진이 제어 상실로 끝낸다.
  - 기대: 시험이 재려는 사건(사람의 정지)이 실행의 끝을 정하고, 부하가 판정을 바꾸지 않는다.
  - J73 전에는 이 끝도 0이라 끝 코드로는 드러나지 않았다. 같은 꼴(실행이나 열린 벤치를 기다리며 응답 신호를 보내지 않고, 끝 코드나 기록의 끝을 단언하는 시험)이 이 크레이트들에 더 있는지 찾아 이름을 적고 같이 고친다.
