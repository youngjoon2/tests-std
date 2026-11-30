# FU3-ENG 수정 회차 (주도 세션)

- reviewed_commit: d12dd140d5b0ae7144d378148334dad600fb5665
- **읽을 것.** 같은 폴더의 `review.md`(별도 검토, 수정 필요)를 읽는다. 아래 판정의 결함만 고친다. 방법은 네가 정한다.
- **범위.** `scope.txt`에 `crates/hbs_rpc/**`와 `docs/interfaces/hbs_rpc.md`를 더했다(F4 때문이다). 그 밖은 그대로다.

## 판정

| 번호 | 판정 | 고침의 목표 |
|---|---|---|
| L1 | 받아들임. 주요. 주도 세션의 인수 gate에서 나왔다 | 아래 「L1」 |
| F1 | 받아들임. 주요 | 끝 코드가 관찰한 사건으로 정해진다. 같은 구조의 다른 사례처럼, 판정 전에 엔진이 그 세션을 스스로 닫았는지를 사건으로 본다 |
| F2 | 받아들임 | 내부 실패의 길에서도 끊긴 실행의 4가 먼저다. 끝 코드는 한 판단(J73의 표)을 지난다 |
| F3 | 받아들임 | 실행이나 열린 벤치를 기다리는 시험이 부하로 임대를 잃지 않는다. 진행 사건이 이어져도 심장박동이 제때 간다. 목록의 셋과 L1을 포함해, 같은 꼴을 찾아 이름을 적고 고친다 |
| F4 | 받아들임 | `hbs_rpc`의 오류와 끝 사유의 사람 글을 한 곳에서 짓는다. `hbs_engine_client`와 `hbs_link`(그리고 `hbs_cli`의 콘솔)가 그것을 쓴다. 같은 사실의 낱말이 갈리지 않는다. 두 언어다 |
| F5 | 받아들임 | 사람이 읽는 꼴이되 원문의 사실(발견의 종류 철자, 바이트 자리, 두 차원, 수의 오류)이 남는다 |
| F6 | 받아들임 | 바꾼 글과 기록 바이트를 시험이 고정한다. 실행 호스트의 `Fault::detail` 바이트는 base와 같다는 것을 자리마다 본다. 적합성 쪽은 대표 사례로 그 글의 꼴(`Debug` 꼴 없음, 사실이 남음)을 본다 |
| F7 | 받아들임 | 계약 글이 코드의 사실과 같다(22.5절 머리 문장, 앱이 엔진 세션을 끝내는 길) |
| F8 | 받아들임(일부) | 네 계약 문서의 끝 줄바꿈을 되살린다. 보고의 「recovery 넷」을 바로잡는다. `hbs_files.md`의 FU-LIM 줄은 이 꾸러미 범위 밖이다. 보고의 「문서에 고칠 것」에 적는다(FU3-DOC가 고친다) |

### L1 응답 신호 없이 실행을 기다리는 시험

- 주도 세션의 main 사본 핵심 gate(기본 설정)에서 `fx_stop::a_debug_stop_of_the_real_simulator_records_the_stop_and_the_unrun_test_and_exports_them`가 실패했다(`crates/hbs_cli/tests/fx_stop/mod.rs:388`, 엔진의 끝 코드가 0이 아님).
- 그 실행의 기록에 `{"k":"control_lost","reason":"heartbeat_expired",…}`가 있다.
- 시험은 디버그 실행이 끝나기를 기다리는 동안 응답 신호를 보내지 않는다. 실행이 3초 임대보다 길어지면 엔진이 제어 상실로 끝낸다.
- 기대: 시험이 재려는 사건(사람의 정지)이 실행의 끝을 정하고, 부하가 판정을 바꾸지 않는다.

### L2 팩 적합성 시험의 기한(주도 세션의 FU3-PLAN 인수 gate에서 나옴)

- 주도 세션의 main 사본 핵심 gate(FU3-PLAN 트리, `crate hbs_cli`로 돈 시험)에서 `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`가 실패했다(`crates/hbs_cli/tests/pack_commands/mod.rs:163`). 같은 PC에서 다른 빌드와 시험이 함께 돌았다.
- 관찰: `templates/slcan_can`의 `can@1 base declared_base step 3: conformance_failed (… "outcome_unknown" … "normal open: bus state unconfirmed; absolute exchange deadline" …)`.
- 기대: 부하가 판정을 바꾸지 않는다(`AGENTS.md` 12절). 제품 기한과 상수는 바꾸지 않는다. 시험 쪽에서 사건으로 정할 수 없으면 그 까닭을 보고에 적는다.
- 같은 꼴(적합성 연결의 기한 `LIMIT`에 기대는 시험)도 이름을 적는다.
## 계약의 문제에 대한 판정 (J75, J76)

- 열린 벤치 연결을 "쥔 것"으로 친 경계: 받아들인다(J75). 계약의 「FU3-ENG가 정함」을 「주도 세션 판정 J75」로 고친다.
- 유휴 열린 벤치의 미확인 끝은 2다(J75).
- J76: `output_failed`·`protocol_fault`로 끊긴 실행의 접힌 코드가 4면 엔진의 끝 코드는 4다. 「4는 다른 코드보다 먼저」(설계 7장)다. 계약 표에 이것을 그 두 줄의 뜻으로 분명히 적는다.

## 끝

- 같은 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.
- 핵심 gate를 기본 설정으로 돌린다. 시험 환경을 바꾸지 않는다.
- `report.md`를 새로 쓴다. 「변경 요약」 맨 앞에 위 번호마다 한 일과 커밋을 적는다. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-ENG <커밋> gate=PASS|FAIL`이다.
