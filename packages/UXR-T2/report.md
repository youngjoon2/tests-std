# UXR-T2 보고
- rev: 25 | package: UXR-T2 | status: done
- branch: pkg/UXR-T2 | commit: ea62803713a870b63a65449df4917f7d38413d94 | gate: PASS

## 변경 요약
- **목표 1(장비 더하기의 입구).** 벤치 쪽에 [장비 더하기…]를 더했다. 이 쪽의 파일이 상태 표시줄이 고른 벤치일 때만 켜지고, 누르면 `벤치: 장비 더하기…`와 같은 길로 더하는 갈래의 마법사가 열린다.
  - 꺼진 이유와 다음 동작: 벤치를 고르지 않음 → [벤치 파일 고르기…], DUT 프로필을 고르지 않음 → [DUT 프로필 고르기…], 다른 벤치의 쪽 → `쓸 수 없음(고른 벤치가 아님 · 고른 벤치 {이름})`과 [벤치 파일 고르기…]. 벤치 연결·실행 중과 레지스트리 없음은 고르기로 풀리지 않아 다음 동작이 없다.
  - 명령이 키·메뉴에서 거부될 때의 알림에도 같은 다음 동작이 붙는다.
  - 그림으로 봄(아래 「GUI 실물 확인」).
- **목표 2(허가 목록의 까닭, W3I F1).** 읽기를 청하지 못한 까닭이 목록 안에 `쓸 수 없음(이유)` 줄로 보인다: `엔진 세션 닫는 중`(`Ending`), `제어 통로 끝남: {원인}`(`ControlEnded`), `엔진 세션이 끝남: {원인}`(준비 앞에 끝남). 세션을 기다리는 동안 머리는 `세션 시작 중`(있는 상태 낱말)이다. 그림으로 봄.
- **목표 3(거두기의 시험, W3I F2).** `tests/uxr_t2/revoke.rs`: 거두기가 거쳐야 하는 이름 다섯(`permits_answer`, `request_permits`, `manage_permit`, `PermitManage`, `revoke_permit`)이 모든 크레이트의 `src`에서 적힌 자리를 지금의 파일과 함수로 못박는다. 명령의 이름과 상관없다.
- **목표 4(검토의 포커스).** `검토: 변경 열기`(팔레트, `Ctrl+Shift+R`)와 대화 패널의 검토 열기가 검토 목록에 포커스를 둔다. 제안이 없으면 패널 자체, 개별 확인이 열려 있으면 그 [취소]다. 겹침 층이 떠 있거나 영역이 그려지지 않으면 포커스를 옮기지 않는다.
- **목표 5(장면 도구의 PC 저장소).** 확인 결과 worktree의 `target\` 아래가 **아니었다**.
  - 장면은 진짜 `target\debug\hbs.exe`를 엔진 자리로 주었다. `hbs.exe engine`은 앱이 준 자리를 모르고 `SHGetKnownFolderPath`의 LocalAppData 아래 `hbstudio\station`을 PC 저장소로 쓴다(`crates/hbs_cli/src/main.rs`의 `product_root`, `hbs_files::app_places`). 코드로 본 바로는 지금 장면 가운데 엔진 세션을 여는 것이 없다(`simulation.rs`는 손으로 만든 상태다). 그러나 막는 것도 없었다.
  - 고침: 장면의 엔진 자리를 그 장면 폴더의 없는 파일로 바꿨다. 엔진을 청하는 장면은 `엔진 파일이 없음`을 보일 뿐 소유자의 저장소에 닿지 않는다. `capture.ps1`은 `hbs.exe`와 `hbs-sim.exe`를 짓지 않는다.
  - 소유자의 저장소를 읽거나 쓰며 확인하지 않았다.

## 수용 기준별 근거
1. `the_bench_pages_add_device_adds_to_the_chosen_bench_only`(앱), `the_refused_add_command_offers_the_missing_choice`(앱), `the_page_asks_to_add_a_device_only_while_it_can`(뷰). 잡을 변이: 다른 벤치의 쪽에서 더함, 다음 동작 없는 꺼진 단추, 다음 동작이 골라 버림, 바뀜을 모르는 쪽, 다음 동작이 말없이 아무것도 안 함.
2. `a_permit_list_that_was_not_read_says_why`(앱: 세 상태의 열기와 [새로 고침], 세션을 대신 열지 않음), `a_read_that_could_not_be_asked_for_says_why`(뷰: 그려진 줄, 언어 전환, 다음 읽기가 끝냄). 잡을 변이: 아무것도 안 보임, 빈 목록으로 보임, 지난 까닭이 남음.
3. `a_permit_is_revoked_only_by_the_answer_of_the_question`, `a_name_is_found_with_the_function_around_it`. 잡을 변이: 다른 이름의 거두기 명령, 확인 없이 거두는 자리.
4. `the_review_opened_from_the_palette_hears_its_keys`(열자마자 `Shift+Alt+Z`가 물음을 엶, 여는 것은 답하지 않음, 팔레트가 떠 있으면 포커스 그대로, 보이지 않는 검토는 제안이 와도 포커스를 안 가져감). `uxr_w3n`의 시험은 손으로 주던 포커스를 뺐다. 잡을 변이: 포커스가 영역에 남음, 층이나 앞의 문서에서 빼앗음.
5. 새 글은 모두 두 언어의 짝이다. 새 상태 낱말은 없다. 장면: `a_scene_has_no_engine_to_start_and_its_places_are_its_own`. 잡을 변이: 지은 `hbs.exe`를 장면의 엔진으로 줌.
6. 핵심 gate PASS.

**실제로 돌린 변이 넷**(모두 실패를 확인하고 되돌림): 검토 포커스를 뺌, 쪽의 벤치 비교를 뺌, `hbstudio.bench.withdraw_grant`라는 이름으로 확인 없이 거둠, 세션이 끝난 까닭을 뺌. 나머지 변이는 이름만 붙였고 돌리지 않았다.

**GUI 실물 확인.** 장면 둘을 임시로 바꿔(커밋 안 함, 되돌림) 한국어 One Dark로 찍었다: 고르지 않은 벤치의 쪽(꺼진 [장비 더하기…]와 [벤치 파일 고르기…]), 허가 목록의 까닭 줄. `uc09-bench`도 찍었지만 그림을 열어 보지 않았다. 켜진 단추, 검토의 포커스, 영어와 밝은 테마는 찍지 않았다.

## 설계 결정과 이유
- **쪽은 고르기를 모른다.** 조립이 `BenchEditor::set_add_device`로 알려 준다(쪽이 생길 때와 `refresh_choices`마다). 실행과 문맥은 조립에만 있고 render에서 계산하지 않으려는 것이다. 누름은 조립이 다시 판단한다.
- **`NextAction::PickBenchFile`과 `PickDutProfile`은 명령을 거친다.** 열린 폴더가 없거나 실행 중이면 앞에는 말없이 아무 일도 없었다. 이제 이유를 알린다.
- **끝나는 중인 세션을 기다리거나 대신 열지 않는다.** 「스스로 다시 읽지 않는다」를 지킨다. 끝난 뒤의 [새로 고침]이 새 세션을 연다.
- **`request_permits`의 꼴은 그대로다**(계약 `hbs_station.md`). 그래서 목표 3은 타입이 아니라 원문을 읽는 시험이다.

## gate 출력
커밋 앞에 같은 내용의 작업 트리에서 돌렸다.
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 목표 3의 시험이 보지 않는 것: 열린 셸의 물음을 코드가 대신 답하는 길(셸의 확인 창 엔티티를 직접 답하게 함)과, 다섯 이름을 거치지 않고 이름을 짓는 매크로.
- 검토 탭을 `Ctrl+PageDown`이나 탭 누름으로 고르면 포커스는 앞처럼 가운데 영역이다(`hbs_shell.md` 46.4). 이번 목표가 아니어서 그대로 두었다.
- 장면 도구는 이제 실제 시뮬레이션 실행을 찍을 수 없다. 지금 그런 장면은 없다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/interfaces/hbstudio.md`
  - 「꾸러미 UXR-W3H」의 「이름 붙은 한계」: 없어졌다(쪽의 단추와 다음 동작이 있다).
  - 「꾸러미 UXR-W3I」의 「열기」: "세션이 먼저 끝나면 청하지 않는다"에 "까닭을 목록 안에 보인다"를 더한다. 「시험」에 `uxr_t2::revoke`.
  - 「꾸러미 UXR-FLOW」의 「다음 동작」: `PickBenchFile`을 더하고, DUT·벤치 고르기가 명령을 거쳐 거부를 알린다고 적는다. 메뉴의 거부에도 다음 동작이 붙는다. 「UXR-RUN」의 「키의 알림」: `장비 더하기…`의 이유에도 붙는다.
  - 「꾸러미 UXR-W3N」: 검토를 열면 목록에 포커스가 간다. 시험 목록의 설명.
  - 장면 도구의 절: 엔진 자리는 없는 파일이고 `capture.ps1`은 엔진을 짓지 않는다.
- `docs/interfaces/hbs_view_bench.md` 38.3: 쪽의 [장비 더하기…], `set_add_device`, `AddDeviceRefusal`, `BenchPageChoice`, `BenchEditorEvent::{AddDevice, Choose}`. 「꾸러미 UXR-W3I」: `PermitRead`, `set_read`, `unread()`, `permit_header_in`의 셋째 인자, 머리의 `세션 시작 중`.
- `docs/interfaces/hbs_view_review.md` 「꾸러미 UXR-W3N」: `ReviewPanel::take_focus`.
- `docs/spec/ux.md` 2.3절: 다른 벤치의 쪽에서 꺼지는 이유, 허가 목록의 까닭 줄. 8.2절: 열면 검토의 키가 곧바로 듣는다.
- `docs/spec/functional-spec.md`, `docs/spec/glossary.md`: 새 글 `고른 벤치가 아님`, `벤치 파일 고르기…`, `엔진 세션 닫는 중`, `제어 통로 끝남: …`.
- `docs/architecture/code-map/app.md`: 새 시험 폴더 `crates/hbstudio/tests/uxr_t2/`.

## 리드에게 요청
1. 새 글의 판정: `고른 벤치가 아님 · 고른 벤치 {이름}`, `엔진 세션 닫는 중`(있는 `에이전트 세션 닫는 중`의 꼴).
2. **앱 시험의 진짜 엔진도 소유자의 PC 저장소를 쓴다.** `crates/hbstudio/tests/support/engine.rs`는 앱에 scratch 저장소를 주지만 복사한 `hbs.exe`는 위와 같은 까닭으로 LocalAppData의 저장소를 쓴다(시뮬레이션 실행은 신뢰 기록을 읽는다). 코드로만 보았다. 시험과 장면이 진짜 엔진을 쓰려면 `hbs_cli`에 저장소 자리를 받는 시험용 실행 파일이 필요하다(`crates/hbs_cli/examples/approval_session.rs`가 `engine_at`으로 이미 그 꼴이다). 범위 밖이라 고치지 않았다.
