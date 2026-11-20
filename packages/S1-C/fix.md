# S1-C 수정 전달 (2부)
- package: S1-C | reviewed_commit: 72794df9dd2b16a70d980c1c7a7b59c66d5f9f57

검토는 `review.md`에 있다(검토 에이전트 둘, A와 B). 수정 회차 뒤에는 재검토가 없다(ADR 0026). 주도 세션이 차이를 읽고 전체 gate를 돌린 뒤 병합한다. 결정 9절에서 수정 회차로 넘긴 것(62, 63, 68, 72, 73)도 여기서 한다.

## 고칠 결함

결함의 글(위치, 어긴 요구, 실패 방식)은 `review.md`에 있는 그대로다. 아래는 번호와 주도 세션의 판정, 그리고 결함마다 정한 것이다.

**주요**

- **A-F1** `crates/hbs_plan/tests/kind/mod.rs`가 main에서 이미 없어진 `hbs_script::ScriptKind::NotInThisStage`를 부른다. 받아들임. 그 단언을 지우고 `NotSupportedYet` 철자를 견주는 단언만 남긴다(S1-4가 `hbs_bench`에서 한 것과 같다). 이 가지에 main을 병합한 뒤 범위 안의 크레이트 어디에도 상류의 골격 갈래를 부르는 곳이 없음을 확인한다.
- **A-F2** 실행 중 거부에서 음의 값과 견줄 수 없는 값이 `limit_refused`로 쓰이고, 어기지 않은 최대를 이름으로 든다. 받아들임. 정한 것: 거부의 기록은 값이 실제로 어긴 것을 보인다. `refusal` 항목에 어긴 규칙을 가르는 멤버를 둔다(넘음, 음의 값, 견줄 수 없음). 음의 값과 견줄 수 없음에서는 그 규칙에 맞는 것만 적고, 어기지 않은 한계의 `bound`를 들지 않는다. 정적 쪽의 `limit-negative`와 같은 구분이다. 기록 핵심(`hbs_record.md` 4.2절), 엔진 문서(6.1, 6.2, 15절), 기록의 variants 줄, 그리고 그것을 나르는 코덱 문서(`hbs_wire.md`)가 같은 꼴을 말한다. 멤버 이름은 계획 3.10절의 낱말 짓는 법을 따른다.
- **B-F1** 포트를 잃은 기록의 자세한 것이 실제 끝 이유와 상관없이 `stdout_closed`다. 받아들임. 정한 것: `fault port_lost`의 자세한 것은 실제로 일어난 끝 이유다. `hbs_record.md` 5.4절에 낱말의 목록을 하나 둔다: `hbs_rpc::EndReason`의 갈래마다 하나(`stdout_closed`, 쓰기·읽기 실패, 형식 위반이나 넘침 같은 고장)와 호스트가 정하는 넷(`deadline`, `not_understood`, `transport`, `unencodable`). `hbs_cli.md`(6.5, 8.5, 11.1, 11.2절)는 그 목록을 가리키고 다른 낱말을 쓰지 않는다. 쓰기 전에 거절된 요청의 자세한 것도 그 순간의 실제 끝 이유다.

**경미(모두 받아들인다)**

- **A-F3** `limit_runtime`과 `unbound_runtime`은 결정 9절 52대로 (a)로 정해졌다고 두 문서(`hbs_engine.md` 11절과 15절 13, `hbs_plan.md` 13절 14)에 적는다.
- **A-F4** `teardown`의 동작이 `done`으로 끝나지 않으면 그 창의 판정 줄은 미평가이고 이유는 `earlier_error`다. `hbs_engine.md` 5.5절에 적는다.
- **A-F5, B-F2** 1단계는 역할마다 채널이 정확히 하나다. 호스트(`hbs_cli.md` 11.2절 `device.open` 행)가 채널이 하나가 아닌 답을 `fault open_failed`(종료 2)로 받는다. 엔진 문서와 같은 문장을 쓴다.
- **A-F6** 가드는 선언이 기술하지 않는 호출을 지나보내지 않는다. `Engine::new`가 계획의 호출마다 인자 이름을 그 동작의 선언에 대 보고, 선언에 없는 인자나 빠진 필수 인자가 있는 계획을 거부한다(오류 갈래는 문서에 정한다). 골격의 자리와 문서를 고친다.
- **B-F3** 종료 코드는 기록의 fold다. 결과 줄을 stdout에 쓰지 못해도 코드는 fold의 것이고, 쓰지 못한 사실은 stderr에 적는다. `hbs_cli.md` 6.2절과 13절을 맞추고 `CliError::exit_code`의 골격을 그에 맞춘다.
- **B-F4** `SkipReason::FeatureMissing`의 낱말은 `필요한 기능 없음`이다(결정 9절 73). `hbs_cli.md` 7.2절, 18절 6, `tests/scenarios/`의 기대를 고친다. 낱말을 정의하는 곳(`hbs_record`나 `hbs_schema`의 철자표)도 같게 한다.
- **B-F5** link 모듈만 장비 호출을 보낸다는 시험이 link.rs 밖의 둘째 길(`Invoke` 구조체를 짓는 것, `request_in`·`request`로 `device.invoke`를 보내는 것, 그 메서드 글)을 잡게 한다.
- **B-F6** `hbs_simhost`의 시험이 묶음 A의 멤버 이름을 글자로 쓰지 않는다. 대화록은 `hbs_wire`의 타입과 코덱(골격이면 그 표면)으로 읽는다. 전송 필드 이름은 `hbs_wire` 안에만 있다(DR-5).
- **B-F7** 두 문서의 낱말을 맞춘다: 모르는 오류 응답의 `text`는 "받은 `result`나 `error` 멤버의 JSON 글"이다. 포트를 잃은 자세한 것은 B-F1의 목록 하나다.
- **B-F8** 세계의 `Ok(Unsupported)`는 오류 `unsupported`로 옮긴다(21.1절의 규칙). H7의 문장을 그에 맞게 고친다.
- **B-F9** 유니코드가 아닌 경로는 `parse_args`가 사용법 오류로 거부하고 그 인자를 이름으로 든다. 기록의 경로는 늘 받은 그대로의 글이다.
- **B-F10** 잡을 변이를 댈 수 없는 시험(`a_run_record_keeps_its_events_and_the_bytes_of_a_torn_line`, `usage_errors_name_the_argument_or_the_option`, `host_limits_are`)은 계약의 무엇을 지키는지 보이는 시험으로 바꾸거나 지운다.

## 계약의 문제에 대한 결정

- **A의 1(단위의 같음).** `value_unreadable`은 차원이 다를 때다. 같은 차원의 다른 단위(`12000 mV`)는 선언의 단위로 바꿔서 견준다. `hbs_engine.md` 6.2절에 적는다.
- **A의 2(미평가 줄의 `samples` 0).** 계획이 정한 꼴대로 둔다. `samples`는 그 줄이 판정에 쓴 표본의 수이고, 미평가 줄은 판정하지 않았으므로 0이다. `hbs_record.md`에 그 뜻을 한 문장으로 적는다.
- **A의 4(끝 안전화 중 포트를 잃음).** 끝 상태표가 먼저다: `device.safe`의 답이 `commanded` 참으로 온 뒤 확인 읽기에서 포트를 잃으면 그 채널은 지령됨(확인 불가)이다. 아직 안전화를 보내지 못한 채널은 알 수 없음이다. `hbs_engine.md` 15절 11을 고친다.
- **A의 5, B의 1(fail_teardown).** 그대로 둔다. 활성화의 취소는 `hbs_sim`의 표 시험이 고정한다.
- **B의 2(below_min이 stdout에 없음).** 1단계에서는 기록에만 있다. 그대로 둔다.
- **B의 4(시작과 핸드셰이크의 한도).** `connect_device`와 `initialize`의 응답은 `HostLimits::PRODUCT`의 `sim_reply`(10 s)로 기다린다. 지나면 `fault launch_failed`, 자세한 것은 `deadline`이다. `hbs_cli.md` 5절과 11.2절에 적는다.
- **B의 5(`--out`을 절대 경로로 못 바꿈).** 사용법 오류이고 종료 2다(실행 폴더도 기록도 없다). `hbs_cli.md` 6.1절을 고친다.

## 결정 9절에서 넘어온 것

- **62** `fixtures/README.md`에 모르는 멤버가 든 variants 줄의 예외를 적는다.
- **63** `hbs_record.md`의 가리킴 문장을 고친다(저장 부분은 `hbs_run_store.md`).
- **68** `hbs_wire`에 시뮬레이터 쪽 값 변환 두 함수를 더한다(골격과 문서). `hbs_sim.md` 21.1절과 27절의 물음이 그것을 가리키게 한다.
- **72** `hbs_plan.md` 2절의 문장을 고친다: 진단의 `message`는 낸 크레이트의 것이고, `hbs_cli.md`는 줄의 꼴과 명령줄 자신의 오류 글만 가진다.
- **73** 위 B-F4.

## 기각하거나 보류한 것과 이유

- 없음.

## 범위

`scope.txt`는 바꾸지 않았다. 이 가지에는 먼저 main을 병합한다(첫 행이 한다).
