# GATE-FIX 흔들린 시험 둘의 원인과 고침, 앞 검토의 경미 (G 차선, Opus, 별도 검토)

## 문제

소유자의 「gate 너무 오래걸려」, 「셋다 진행」(2026-12-07)의 셋째 몫이다. main 9e0c6239의 전체 gate가 다른 worktree의 시험과 겹쳐 돌 때 서로 다른 시험 하나씩으로 두 번 실패했고, 조용할 때 통과했다.

- **A.** `hbstudio` `uxr_fin2::engine::a_direct_start_whose_bench_or_inputs_moved_ends_with_no_request`: `tests\uxr_fin2\engine.rs:300`에서 둘째 시작이 `Unavailable("엔진 세션이 열려 있음")`으로 거부된다. 혼자 여덟 번 돌려 한 번 실패했다. 로그 `D:\hbstudio\target\lead\gate-test-full.txt`(읽기만). 이 시험이 보는 것은 장비 안전의 규칙(준비 중에 바뀐 직행 시작은 시작 요청 없이 끝난다)이다.
- **B.** `hbs_cli` `fx_start::a_wait_paused_at_real_speed_is_waited_whole_after_it`: `tests\fx_start\mod.rs:698`에서 끝 코드가 2이고 엔진은 `simulator did not exit within 5000 ms. Termination withheld`라고 말한다. 시험의 주석은 부하가 이 시험을 실패시키지 않는다고 적는다. 원인을 모른다. 로그 `D:\hbstudio\target\lead\gate-test-full2.txt`(읽기만).

## 목표

1. A와 B의 원인을 근거와 함께 밝히고, 시험 쪽이면 원인에서 고친다. 같은 꼴이 있는 이웃 시험(`uxr_fin2`, `uxr_run`, `fx_start`)도 본다.
2. 앞 검토의 경미한 결함을 고친다(실패 방식은 각 `review.md`에 있다): `packages\GATE-SPAWN\review.md`의 F1(`hbs_rpc.md`와 `start_suspended` 주석의 「그때도 Job 등록 뒤다」가 사실과 다름)과 F2(시험 주석), `packages\GATE-TEST\review.md`의 F1(새 시험이 실제 1초 창에 기댐)과 F2(`Unread::abort`의 차례를 보는 시험이 없음).

## 필독

`AGENTS.md` 2·3·4·8·12절, `packages\GATE-DIAG\report.md`의 3절, `docs/spec/ux.md` 7절의 「준비 중의 바뀜」, `docs/interfaces/hbs_cli.md`의 시뮬레이터 종료와 끝 코드, `docs/interfaces/hbs_testkit.md` 14절.

## 범위 밖

- 제품의 동작과 제품의 값(5초, 3초 임대 같은 것). 제품 쪽 결함이 나오면 고치지 않고 보고한다. 특히 B에서 시뮬레이터가 끝나지 않는 것이 제품의 결함이면 그 근거를 적는다.
- 시험을 빼거나, 재시도하거나, 한도를 늘리거나, 단언을 느슨하게 해서 넘기는 것.
- 시험의 격리와 나눔(진단의 S2, S4~S7). UXR-W3O가 같은 크레이트의 다른 파일을 고치는 중이다.

## 수용 기준

1. A: 앞 세션이 늦게 끝나도 시험이 실패하지 않고, 안전 규칙을 깨는 변이(바뀐 벤치 연결의 확인을 뺌, 바뀐 입력의 확인을 뺌)는 여전히 실패한다. 시간의 우연에 기대지 않고 보인다.
2. B: 원인과 근거(재현의 조건과 횟수, 또는 코드의 경로)가 보고에 있다. 시험 쪽이면 A와 같은 식으로 고친다. 확인하지 못했으면 그렇게 적고 무엇까지 배제했는지 적는다.
3. 목표 2의 네 결함이 고쳐지고, 시험으로 볼 수 있는 것은 되살아나면 실패하는 시험이 있다.
4. 시험의 수가 줄지 않고 `#[ignore]`가 늘지 않는다.
5. 핵심 gate PASS.

## 별도 검토의 초점

고친 시험이 안전 규칙의 위반과 진짜 고장을 여전히 잡는가.

## 보고

본문을 worktree의 `target\gate\report.md`에 쓰고(앞 꾸러미의 파일은 덮는다. 조율 폴더에는 쓰지 않는다. 쓰지 못하면 마지막 메시지만) 마지막 메시지에도 낸다. 형식은 `AGENTS.md` 8절이다. 마지막 줄 `REPORT GATE-FIX <커밋> gate=PASS|FAIL`.
