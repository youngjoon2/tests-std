# P3-C2 main 합치기 보고
- package: P3-C2 | status: done | branch: pkg/P3-C2
- commit: 8c04b3cc8361438ab2140f4d79dee07c49690c5f | gate: PASS
- 커밋: 합치기 cb0b670a3660d279b543bbb36687027c36c60a41(부모 fea645f3a, 3145b770f), 시험 맞춤 8c04b3cc8361438ab2140f4d79dee07c49690c5f

## 글 충돌과 푼 방법
- `docs/interfaces/hbs_cli.md` 하나. 두 쪽 모두 파일 끝에 절을 더했다(P3-C2: 「P3-C2 · 호스트의 세션, 아티팩트, 비밀, 표 파일, 팩 프로세스」 53줄, main: 「UXR-L1 · 두 언어의 글」 10줄).
- 두 절을 글자 하나 바꾸지 않고 모두 남겼다. 차례는 UXR-L1 다음 P3-C2다. UXR-L1 절이 "위 표와 절의 글은 이 꾸러미에서 맞췄다"고 말하므로 P3-C2 절이 그 위에 오면 그 말이 틀린다. 결과의 앞부분은 main의 파일과 바이트로 같고, 그 뒤가 P3-C2 절 그대로다(둘 다 비교로 확인).
- P3-C2 절에 UXR-L1이 바꾼 것(`CliError`의 `String`→`LocalizedText`, 원문 표지, 금지 이형)에 닿는 글은 없다. "해시한 글"(다이제스트를 센 글을 말하는 동사)은 용어집 7장의 금지 꼴(다이제스트를 해시라 부르는 명사)이 아니라 두었다.
- 다른 글 충돌은 없다. `docs/design/README.md`는 git이 스스로 합쳤다.

## 합친 뒤 드러난 뜻의 충돌(처음에는 범위 밖 시험)
main의 P3-N1(커밋 acdfda416, 75cae73d7 들)이 P3-C1 손 기준 `fixtures/s15/session/syntax/{plan-refused,session}.hbt`의 옛 꼴을 읽는 시험을 넣었다. 그 시험은 그 손 기준의 결함을 일부러 차이로 적어 두었다("reported to the lead"). P3-C2 수정 회차 1의 J207(fea645f3a)이 바로 그 결함을 손 기준에서 고쳤다. 그래서 합친 뒤 그 시험이 떨어진다. 고칠 자리는 `crates/hbs_plan/tests/`와 `crates/hbs_script/tests/`이고 범위 파일의 `path`에 없다. 고치지 않았다.

1. `hbs_plan` `tests/session_plan/mod.rs`
   - `the_binding_findings_of_the_session_forms_are_the_hand_table`: 시험이 `plan-refused.diag`에 `5:20 warning binding capture-lines-exceeded` 한 줄을 더해 기대한다(옛 손 기준에서 `log`의 캡처가 34행의 `wait 20 min`을 넘어 붙들렸다). J207 뒤 제품의 결과는 그 줄이 없는 `plan-refused.diag` 그대로다.
   - `the_session_file_has_the_stage_refusal_only`: 시험은 `7:3 role-unknown`, `23:9 window-from-send`, `53:3 call-has-errors`를 기대한다. J207 뒤 결과는 `54:3 error binding call-has-errors 1436..1482` 하나다(그룹의 역할 매개변수와 지연 있는 창으로 앞 둘이 없어지고 줄이 하나 밀렸다). 같은 시험의 `not-in-this-stage` 줄 목록도 한 줄 밀릴 것이다(앞의 단언에서 멈춰 확인 못 함).
2. `hbs_script` `tests/session_forms/mod.rs`(gate는 `hbs_plan`에서 멈춰 돌리지 않았다. `--no-fail-fast`로 따로 돌려 찾았다)
   - `the_nodes_of_the_session_file_are_the_contracts`, `the_tokens_and_the_outline_know_the_update_line`, `the_insertion_rules_and_the_arguments_take_the_update_line`, `a_secret_reference_is_its_own_reference`: `session.hbt`의 줄 번호와 노드 id를 손으로 박았다. J207이 그룹에 `Param` 줄 하나를 더해 7행부터 한 줄씩 밀렸다.
- 그 밖에 gate가 고른 크레이트(`hbs_bench`, `hbs_engine`, `hbs_link`, `hbs_record`, `hbs_run_store`, `hbs_wire`, `hbs_view_settings`, `hbs_workspace`)의 시험은 통과했다.

## 리드에게 요청
- 범위에 두 시험 경로를 더하는 판정을 받아 처리했다(아래). 더 요청할 것은 없다.

## 판정 뒤 한 일(시험 맞춤, 커밋 8c04b3cc8)
제품 코드는 고치지 않았다. 고친 것은 범위에 더해진 두 시험 파일뿐이다.
- `crates/hbs_plan/tests/session_plan/mod.rs`
  - `the_binding_findings_of_the_session_forms_are_the_hand_table`: `5:20 capture-lines-exceeded`를 더하던 줄과 그 주석을 지웠다. 이제 기대값은 `plan-refused.diag` 그대로다.
  - `the_session_file_has_the_stage_refusal_only`: `role-unknown`, `window-from-send`와 옛 주석을 지웠다. 남은 것은 `54:3 error binding call-has-errors 1436..1482` 하나다. 이것은 옛 결함 때문이 아니다. 그룹이 이제 역할 인자로 묶이므로, 펼친 줄 `port.unlock key=$key`(8행, 비밀을 넘김)가 단계 거부(`not-in-this-stage`)를 받는다. 그 거부가 계획을 막으므로 부름 줄에 `call-has-errors`가 선다(`expand.rs`의 규칙). 주석에 그렇게 적었다. 단계 거부 줄 목록은 7행부터 한 줄씩 밀렸고 8행이 더해졌다(`8, 12, 15, …, 56`).
- `crates/hbs_script/tests/session_forms/mod.rs`: 노드 표에 `(6, 4, "Param")`을 더하고 7행부터 줄 번호와 부모 줄을 한 줄씩 밀었다. update 줄, 손잡이 읽기, 토큰, 삽입 규칙, `AddArgument`의 줄 id도 밀었다. `a_secret_reference_is_its_own_reference`는 첫 인자가 아니라 이름이 `key`인 인자의 값을 본다. 부름의 첫 인자가 이제 `port=bus`이기 때문이다.

## gate 출력(마지막 요약)
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2759 file(s) from 41 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 734 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

REPORT P3-C2 8c04b3cc8361438ab2140f4d79dee07c49690c5f gate=PASS
