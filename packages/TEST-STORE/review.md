# TEST-STORE 검토
- reviewed_commit: 2b14bbe88e4ad6def05f180321c2b7a5f9cc5928 | base: 14f634db5bab0cf5cda8cb9fc3a2d78de790e57a | verdict: PASS

차단과 주요는 없다. 경미 둘이다.

## 수행한 검증

`git diff 14f634db5...2b14bbe88`을 끝까지 읽었다(40개 파일). 범위 밖이나 보호 경로의 변경은 없고 작업 트리는 깨끗하다. cargo와 gate는 돌리지 않았다. 소유자의 앱 자료 폴더는 열거나 목록을 보지 않았다.

**소유자의 자리에 닿는 길.** 작업공간에서 known folder를 묻는 자리, 진짜 `hbs.exe`를 쓰는 시험, 환경을 비우는 자리를 모두 찾아 따라갔다.

| 길 | 본 것 |
|---|---|
| `hbs_testkit`의 띄우기 함수들 | 작업자 밖에서 panic하고 환경을 비우지 않는다. 자식은 작업자의 `USERPROFILE`을 받는다 |
| `hbs_cli`의 `hbs_rpc` 띄우기 | 엔진을 띄우는 것은 모두 `support::environment()`다. 남은 빈 환경 둘(`gate/crash.rs`, `gate/orphans.rs`)은 `hbs-adapter-rig.exe`와 재생 상대다 |
| `hbs_cli`의 라이브러리 시험과 `approval_session` | 저장소의 뿌리를 시험이 준다. 제품 자리를 스스로 묻는 `hbs_cli::engine`을 부르는 시험은 없다 |
| `hbs_engine_client::launch` | 환경을 물려준다(`InheritAndOverride`). 진짜 엔진을 놓는 `install_example`은 작업자 밖에서 panic한다 |
| `hbstudio` 시험 | 진짜 `hbs.exe`는 `support/engine.rs`로만 놓인다. 감독 없이 그 설치를 쓰는 시험 가운데 의심되는 것(`lang/sweep`, `key_g2`, `fx_ui3/palette`, `uxr_test`, `uxr_w3k`)을 보았고, 엔진을 띄우는 것은 찾지 못했다 |
| `hbs_station`, `hbs_runs`, `hbs_view_run` | 띄우는 것은 재생 상대다. `hbs_station`의 시험 하나가 진짜 `hbs.exe`를 복사하지만 띄우지 않는다 |
| 드라이버, 시뮬레이터, 코드 명령, MCP 실행 파일 | 앱 자료 폴더를 묻는 코드가 없다 |
| `tools\test-gate.ps1`, `ops\package-app` | 대역이거나 `hbs.exe help`다. `help`는 자리를 묻기 전에 끝난다 |

남은 것은 보고가 든 두 시험이다(「계약의 문제」 1).

**제품에 시험의 길이 열렸는가.** 아니다. 제품 소스(`crates/*/src`)의 변경은 개발 전용 `hbs_testkit`뿐이다. 새 환경 변수 읽기(`USERPROFILE`)도 그 안에만 있다.

**시험이 보던 것이 줄었는가.** 줄지 않았다. 뺀 것은 이 PC의 팩 자리와 허가가 비어 있다는 사전·사후 확인뿐이다. `pack_commands/hint.rs`는 경로를 가리던 비교가 원문 비교가 되어 더 엄해졌다.

**새 시험마다 잡는 변이**

| 시험 | 변이 |
|---|---|
| `app_data::the_real_hbs_has_its_store_and_its_packs_under_target` | 감독기가 사용자 폴더를 주지 않음, 제품의 저장소나 팩 자리 이름이 바뀜 |
| `app_data::only_the_support_module_writes_out_the_environment_of_an_hbs` | 시험 파일이 다시 `ExplicitOnly`로 엔진을 띄움(한계는 F2) |
| `bench_session::the_engine_reads_the_pc_store_under_target` | `support::environment()`가 빈 환경을 줌 |
| `real::the_launched_engine_reads_the_pc_store_under_target` | `launch`가 환경을 물려주지 않음 |
| `an_unsupervised_test_gets_the_replay_peer_for_an_engine` | `engine_programs`가 늘 진짜 엔진을 줌 |
| `user::tests::a_worker_and_what_it_starts_...` | `run_case`에서 `.env(VARIABLE, user)`를 뺌 |
| `user::tests::a_worker_whose_app_data_is_not_its_own_runs_no_test` | `enter_worker`에서 `user::check`를 뺌 |
| `user::tests::another_folder_than_the_workers_own_is_refused` | `judge`의 같음을 `starts_with`로 바꿈, 문구에 받은 경로를 넣음 |
| `user::tests::outside_a_worker_there_is_no_user_folder` | `user_folder`의 작업자 확인을 뺌 |

## 수용 기준 대조

| 기준 | 판정 |
|---|---|
| 1. 표, 남은 것과 까닭 | 충족. "쓴 시험 없음"은 벤치 사전 점검, 팩 거부, 저장소 열기(`open_writer`는 읽기만 한다)를 골라 보았고 맞다. 표 전체를 다시 만들지는 않았다 |
| 2. target 아래임을 보는 시험, 변이에서 실패 | 충족. 명령줄, `hbs_rpc` 엔진, 앱의 `launch` 세 길에 하나씩 있다 |
| 3. 제품의 자리 계산 | 충족. 제품 코드가 그대로이고, 보고가 든 시험이 있다 |
| 4. 시간 | 충족. 앞뒤의 조건이 다르다고 적었고 변경의 몫을 따로 쟀다 |
| 5. 핵심 gate | 보고의 PASS를 읽었다. 다시 돌리지 않았다 |

## 결함

F1 [경미] `crates/hbs_cli/tests/support/mod.rs:135`(`environment`), `crates/hbs_testkit/src/user.rs:21-26`. 시험 엔진의 환경에서 `SystemRoot`가 빠졌고, 코드와 보고에 그 말이 없다(`hbs_rpc.md` 판정 37).
   실패 방식: `hbs_rpc`는 `ExplicitOnly`의 쌍이 비어 있을 때만 `SystemRoot`를 더한다(`crates/hbs_rpc/src/process.rs:146`). 전에는 쌍이 비어 시험 엔진이 `SystemRoot`를 받았다. 이제 쌍이 하나 있어 `USERPROFILE`만 받는다. `VARIABLE`의 주석은 `SystemRoot`와 함께 준 환경에서 확인했다고 적어 실제와 다르다. 제품의 엔진은 앱의 환경을 물려받는다. 엔진이 Winsock처럼 `SystemRoot`가 필요한 것을 쓰게 되면 제품은 되는데 이 시험들만 오류 10106 같은 것으로 실패한다. 기대는 전과 같은 환경에 사용자 폴더만 더한 것이다. 지금 실패하는 시험은 없다.

F2 [경미] `crates/hbs_cli/tests/app_data/mod.rs:108`, `crates/hbs_station/tests/probes/mod.rs:78`. 목표 3(다시 그렇게 되면 드러난다)에 빈 곳이 있다.
   실패 방식: 아래의 새 시험은 소유자의 저장소를 읽으면서 통과하고, 아무것도 실패하지 않는다. 기대는 드러나는 것이다.
   - `hbs_cli`의 감독되지 않은 시험이 `Environment::InheritAndOverride`로 진짜 `hbs.exe`를 띄운다. 원문 검사는 `ExplicitOnly`와 `env_clear`만 찾는다.
   - `gate/crash.rs`에 빈 환경의 엔진 띄우기를 더한다. 파일째 예외인데, 이 파일에는 진짜 엔진을 띄우는 시험이 이미 있다.
   - `hbs_station`이나 `hbstudio`의 감독되지 않은 시험이 빌드 폴더의 `hbs.exe`를 직접 복사해 `launch`로 띄운다. `in_worker` 확인은 `hbstudio`의 `support/engine.rs`와 `hbs_engine_client`의 `install_example`에만 있다.

## 계약의 문제

1. 목표 1("읽거나 쓰지 않는다")은 이 꾸러미의 범위로 다 채울 수 없다. `hbs_files`의 `asking_for_the_places_creates_no_folder`와 `hbs_workspace`의 `asking_for_the_places_creates_nothing`이 소유자의 `hbstudio` 폴더가 있는지를 본다. 폴더 안은 열지 않는다. 두 크레이트가 범위 밖이라 보고한 것이 맞다. 주도 세션이 정할 일이다.
2. `docs/interfaces/safety-gate.md`의 「남는 기계 의존(OD-39)」은 이제 사실과 다르다. 범위 밖이고 보고의 요청 1에 있다.

## 확인하지 못한 것

- **다른 PC.** Windows가 `USERPROFILE`에서 앱 자료 폴더를 만드는 것은 문서에 없고, 확인한 것은 이 PC의 빌드 26200뿐이다. 들머리의 확인은 모든 크레이트의 감독된 시험에 걸린다. 그래서 로컬 앱 자료 폴더를 다른 곳으로 돌린 PC에서는 `hbs.exe`와 상관없는 시험까지 모두 멈춘다. 조용히 틀리지는 않는다.
- **돌리지 않은 크레이트.** 바뀐 감독기는 그것을 쓰는 모든 크레이트에 걸리는데, 보고는 `view_*`의 나머지와 `hbs_workspace`를 돌리지 않았다. 병합 뒤의 전체 gate가 본다.
- 보고의 변이 결과와 시간은 다시 재지 않았다.

REVIEW TEST-STORE 2b14bbe88e4ad6def05f180321c2b7a5f9cc5928 verdict=PASS
