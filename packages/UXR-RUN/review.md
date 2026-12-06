# UXR-RUN 검토 (별도 검토: 안전 렌즈)
- reviewed_commit: 3fda2277485dc6043570f41dca72a66305729f08 | base: 8d49e6bd3ab5fb9747c700ad7e0779f96a40c9c9 | verdict: 수정 필요

## 수행한 검증
- `brief.md`(「별도 검토」 절), `scope.txt`, `report.md`, `fix.md`, `UXR-W/common.md`, ADR 0071(결정 1·4·6, 「결과」 표), `hbs_keymap.md` 5.2·5.3·6·12.5절, 요구 문서 ACC-7.30~7.32를 읽었다.
- `git diff 8d49e6bd3...3fda22774`(56파일)를 읽었다. 안전 초점에 닿는 곳은 바뀐 줄 밖까지 따라가 읽었다: `hbs_view_run/src/launch.rs`의 `start_direct`·`confirm`·`prepare`·`advance`·`answer_review`·`authorized_target`·`available`, `panel.rs`의 `start_block`과 `review::surface`의 두 호출, `settings.rs`의 검토 구독, `hbs_runs/src/reviewed_input.rs`의 `prompt`·`match_request`, `hbstudio`의 `assembly_direct.rs`, `assembly_stage5.rs`(`Walker`, `start_or_continue`), `assembly_register.rs`(`add_key_route`, 가용성의 차례), `assembly_selection.rs::choice_reason`, `assembly_operate.rs::bench_reason`, `hbs_shell`의 `command_key`·`key_binding`·`menu_command`·`shell_status.rs`의 더 보기.
- 새 시험 `uxr_run/{mod,keys,sim}.rs`와, 고친 `fx_replay`, `aic_f::breakpoints`, `key_g1`, 손 사본 `fixtures/keys.rs`를 계약 12.5절 표와 줄마다 견줬다.
- cargo와 gate는 돌리지 않았다(지시대로). 아래 실패 방식은 코드를 읽어 따라간 것이고 실행으로 확인하지 않았다.

## 수용 기준 대조
1. ACC(묶음 A·D·G): ACC-7.30은 `sim::ctrl_f5_runs_and_f5_debugs_the_file_without_the_settings`(키)와 거절 시험이 닫는다. 패널 머리 [실행]·[디버그]가 시뮬레이션에서 실제로 시작하는 경우는 시험이 없다(F5 참고). ACC-7.31은 아래 F1·F2 때문에 "그 창의 [시작] 전에는 엔진에 시작 요청이 가지 않는다"가 직행 시작의 모든 길에서 서지 않는다. ACC-7.32는 `the_debug_keys_open_no_replay_and_the_replay_command_does`와 고친 `fx_replay`가 닫는다. ACC-7.36은 일부, ACC-7.38은 키 부분만이다(묶음 G 전체와 D의 나머지는 `fix.md`가 UXR-RUN2로 넘겼다).
2. 안전 시험: 벤치 대상의 F5·Ctrl+F5·머리 입구가 설정 창을 열고 시작하지 않음, 하나뿐인 프로필을 고르지 않음, 활성 문서가 저장 안 됨일 때 저장하지 않음, 키 정책 여섯과 `자유`인 계속, 기본 묶음이 잠긴 키를 쓰지 않음은 시험이 있다(`a_direct_start_picks_no_profile…`, `keys::the_start_actions_follow_a_confirmation…`). 키 쪽은 확인했다: `COMMAND_KEY_POLICIES`와 손 사본이 12.5절(확인이 뒤따름 5, 자유 18)과 같고, F5의 동작이 `confirmation-follows`, `shell.debug.continue`가 `free`이며, `WAVE2_DEFAULTS` 스물셋 어느 것도 `ctrl-shift-f12`를 쓰지 않고, 카탈로그의 `DefaultLockedKey`가 그대로다. 남은 결함은 F1·F2·F3이다.
3. 디버그 키와 계획 재생: 충족. `Walker::NewReplay`가 없어졌고 디버그 키는 걸을 것이 없으면 `쓸 수 없음(…)`이다.
4. 정직성(도구 줄): 묶음 G가 넘어가 이 커밋에는 없다.
5. 짝·문체: 새 글은 두 언어 짝이다. 따로 결함 없음.
6. 시험마다 잡을 변이: 보고 원문(첫 회차)의 목록이라 했으나 줄인 보고에는 없어 대조하지 못했다(「확인하지 못한 것」).
7. gate: 보고는 PASS다. 다시 돌리지 않았다.

## 결함
F1 [차단] `crates/hbs_view_run/src/launch.rs` `Launch::start_direct`(396행)와 `Launch::confirm`(659행). 숨은 상태: 직행 시작의 실행 전 확인(계약 36의 수락한 줄 검토)이 아무 데도 그려지지 않는다. `hbs_view_run.md`의 새 절이 적은 "실행 전 확인은 열린 설정 창이 없으므로 패널에 뜬다(되풀이 실행과 같다)"를 어긴다.
   실패 방식: `start_direct`가 `review_for_rerun = true`를 두고 `confirm`을 부르는데, `confirm`이 그것을 `self.operation.is_some()`(사람의 직행 시작에서는 거짓)으로 덮는다. 그래서 수락한 변경 기록에 이 실행의 입력과 맞는 줄이 있거나, 기록을 아직 읽는 중이거나 읽지 못했을 때(`reviewed_input.rs`: 대상과 상관없이 검토를 띄우고, 읽지 못한 기록에서는 늘 띄운다) 시뮬레이션 대상에서 Ctrl+F5나 F5를 누르면 `Launch`가 `WorkStep::Review`에서 멈춘다. 패널의 `review::surface(true, …)`는 `review_for_rerun`이 거짓이라 `None`이고 `RevealReview`도 나가지 않는다. 그 검토를 그릴 실행 설정 창은 열려 있지 않다. 더구나 `start_block`이 `launch.work.is_some()`로 `다른 실행이 진행 중임`을 내므로 F4, 머리 입구, F5가 모두 그 이유로 꺼진다. 진행 중인 실행이 없는데 그렇게 보이고, 사람이 그 검토에 답하거나 그것을 취소할 길이 화면에 없다. 기대: 직행 시작의 검토는 패널에 뜬다(되풀이 실행과 AI 조작의 시작처럼). 이 경우를 보는 시험이 없다.

F2 [차단] `crates/hbs_view_run/src/launch.rs` `advance`(1174~1240행) 대 `start_direct`(375행). 장비 안전(ADR 0065의 결정 6, 계약 `hbs_keymap.md` 5.2절의 「직행 시작도 같다」, ACC-7.31): 직행 시작이 벤치 대상을 거절하는 것은 들어올 때 한 번뿐이다. 엔진에 요청을 보내기 바로 전에는 대상을 다시 읽고 직행 시작인지 보지 않는다.
   실패 방식: 시뮬레이션 대상의 직행 시작은 시작 요청 전에 비동기로 기다리는 자리가 있다. 디버그 실행의 중단점 풀이(`resolving`), 분석이 아직 지금 입력이 아닐 때(`WorkStep::Analysis`), 실행 전 확인(`WorkStep::Review`, F1을 고치면 패널에 떠서 사람이 답할 때까지 머문다)이다. 그동안 `start_block`이 막는 것은 시작 입구뿐이다. 대상 고르기(`choice_reason`: 현재 실행이 끝나지 않았을 때만 막음)와 벤치 연결·무장(`bench_reason`: 벤치 상태만 봄)은 막히지 않는다. 사람이 대상을 벤치로 바꾸고 벤치를 연결하고 무장한 뒤 그 확인에 답하거나 분석이 끝나면, `advance`가 `authorized_target`로 `RunTarget::Bench`를 얻는다. `extras.rerun`이 거짓이므로 벤치 다시 실행 확인도 지나치고 `start_now`로 벤치 시작 요청을 보낸다. 이 실행의 선택을 채운 실행 설정 창도, 그 창의 [시작]도 없다. 기대: 직행 시작으로 시작한 준비는 요청 바로 전에 대상이 벤치이면 엔진에 아무것도 보내지 않는다. 비교: 되풀이 실행은 같은 자리에서 J149로 다시 묻고, AI 조작은 `wrong_target`으로 거절한다. 이 경우를 보는 시험이 없다. 지금 시험의 벤치 경우는 처음부터 벤치를 고른 상태만 본다.

F3 [주요] `crates/hbs_view_run/src/launch.rs` 985행의 `extras.direct` 갈래. 수용 기준 2("저장 안 된 입력에서 저장하지 않음")의 둘째 방어를 시험이 잡지 못한다.
   실패 방식: `judge`가 저장 안 됨을 보는 것은 활성 문서의 `dirty`와, 그때 분석이 낸 `RunInputsReason::Unsaved`뿐이다. import한 그룹 파일을 고친 직후라 분석이 아직 그것을 반영하지 않았으면 `judge`를 지나 `start_direct`로 간다. 그 뒤 `advance`가 `Unsaved(paths)`를 만나면 저장하지 않고 거절하는 것은 이 갈래 하나다. 이 갈래를 지우는 변이에서는 다음 `false =>` 갈래가 그 파일들을 말없이 저장하고 실행한다. 그래도 `uxr_run`의 어느 시험도 실패하지 않는다: 저장 안 됨 시험은 활성 문서만 고치므로 `judge`의 `dirty`가 먼저 설정 창을 연다. `Launch::start_direct`의 벤치 거절(둘째 방어)도 같은 까닭으로 시험이 닿지 않는다. 기대: 키가 몰래 저장하지 않음을 막는 갈래가 지워지면 실패하는 시험이 있다.

F4 [경미] `crates/hbs_view_run/src/end_facts.rs` 136~147행. `ended_unclean`이 `summary`의 문서 주석과 그 함수 사이에 끼었다.
   실패 방식: `summary`의 주석("The verdicts of a finished run's tests counted…")이 `ended_unclean`의 주석 앞부분이 되고, `summary`는 주석이 없어진다. 기대: 주석마다 제 함수에 붙는다.

F5 [경미] `crates/hbstudio/tests/uxr_run/mod.rs`. ACC-7.30의 "패널 머리의 [디버그]·[실행]이 … 실행을 시작하고(디버그 플래그가 맞다)"를 닫는 시험이 없다. ACC-7.31의 "그 창의 [시작]이 지금과 같은 이유로 꺼져 있다"도 시험이 `ConfirmState::Unavailable(_)`만 보아 이유를 견주지 않는다.
   실패 방식: 시뮬레이션에서 머리 입구의 `StartEntry { debug }`가 디버그를 반대로 넘기는 변이(`assembly_window.rs`의 `id` 고르기)를 어느 시험도 잡지 않는다. `sim.rs`는 키만 누르고, 거절·벤치 시험은 설정 창의 디버그 선택만 본다. 벤치 창의 [시작]이 다른 이유로 꺼지는 변이도 잡히지 않는다.

F6 [경미] `crates/hbs_shell/src/shell_status.rs`의 더 보기 명령 줄과 `shell_palette.rs::menu_command`.
   실패 방식: `disabled_in(en, ko)`가 오류(빈 이유)를 내면 `.unwrap_or(entry)`로 그 항목이 이유 없이 켜진 채 그려진다. 지금의 `OneLine`으로는 닿기 어렵지만 기본값 채우기다. `menu_command`의 `Err(_) => {}`는 `UnknownCommand`·`Unavailable` 밖의 거부를 말없이 삼킨다. 같은 자리의 `command_key`는 그것을 결함으로 드러낸다(`panic!`). 기대: 꺼진 이유를 지을 수 없으면 켜진 항목으로 바꾸지 않고, 삼키는 거부가 없다.

## 계약의 문제
- 직행 시작이 준비하는 동안 대상, 연결, 무장을 바꿀 수 있는지 계약이 적지 않았다. `ux.md` 7절 「직행 시작」과 `hbs_keymap.md` 5.2절은 들어올 때의 대상만 말한다. 되풀이 실행에는 J149가 있다. 직행 시작에 같은 규칙(요청 직전의 대상이 벤치이면 사람의 창, 또는 거절)을 명시할지는 주도 세션이 정할 일이다(F2).

## 확인하지 못한 것
- cargo와 gate를 돌리지 않았다. F1·F2는 코드를 읽어 따라간 실패 방식이다. 특히 F2에서 대기 중에 대상 바꾸기, 벤치 연결, 무장을 실제로 끝까지 할 수 있는지는 가용성 판단(`choice_reason`, `bench_reason`)을 읽어서만 확인했다. 모달이나 다른 층이 그것을 막는지는 실행으로 보지 않았다.
- 보고 원문(첫 회차)에 있다는 "새 시험마다 잡는 변이" 목록은 꾸러미 폴더의 줄인 보고에 없어 시험과 대조하지 못했다.
- 아직 등록되지 않은 스무 명령의 키(`ctrl-tab`, `ctrl-g`, `ctrl-t`, `f12` 등)가 `Shell` 문맥에 묶여, 전에 그 키를 받던 부품의 동작을 가리는지는 보지 않았다(안전 초점 밖).
- GUI 실물 확인: 보고에 그림이 없고 그 까닭(창을 얻지 못함 등)이 줄인 보고에 적혀 있지 않다. 머리 단추 아이콘은 소유자 확인이다.

REVIEW UXR-RUN 3fda2277485dc6043570f41dca72a66305729f08 verdict=수정 필요
