# TEST-STORE 보고 (주도 세션이 마지막 메시지를 옮김)
- rev: 25 | package: TEST-STORE | status: done
- branch: pkg/TEST-STORE | commit: 2b14bbe88e4ad6def05f180321c2b7a5f9cc5928 | gate: PASS

## 변경 요약
**소유자의 자리에 쓰는 시험은 찾지 못했다(코드로만 봄). 읽는 시험은 많았다.** 이제 시험이 띄우는 `hbs.exe`는 `target\testkit\` 아래의 빈 자리를 쓴다. 제품 코드는 바꾸지 않았다.

- **감독기(`hbs_testkit`).** 작업자마다 폴더 `target\testkit\user-…`를 만들어 `USERPROFILE`로 준다. Windows가 그 값에서 앱 자료 폴더를 만든다. 변수, 근거, 확인한 판(Windows 11 빌드 26200)은 `crates/hbs_testkit/src/user.rs`의 `VARIABLE` 한 곳에 있다(ST-7).
- **들머리의 확인.** 작업자는 시험 본문 앞에서 로컬 앱 자료 폴더의 경로를 Windows에 묻는다. 자기 것이 아니면 아무것도 띄우지 않고 panic한다.
- **`hbs_cli` 시험.** 빈 환경으로 띄운 `hbs.exe`는 소유자의 자리로 간다. 그런 자리를 모두 `support::environment()`로 바꿨다.
- **`hbstudio` 시험.** 진짜 `hbs.exe`는 감독된 작업자에만 놓는다. 그 밖에는 대본 없는 재생 상대다.

## 수용 기준별 근거
**1. 표.** 자리를 스스로 정하는 실행 파일은 `hbs.exe`와 `hbstudio.exe`다. `hbstudio.exe`를 띄우는 시험은 없다.

| `hbs.exe`의 명령 | 앞에 소유자의 자리에서 읽은 것 | 앞에 쓴 것 | 시험 | 지금 |
|---|---|---|---|---|
| `fmt`, `export`, `help`, 사용법 오류 | 없음(자리를 묻기 전에 끝남) | 없음 | `fmt`, `export`, `binary` 등 | 같음 |
| `run --simulated`, `check`, `plan`, `convert` | 사용자 팩 자리, `trust.json` | 없음 | `streams`, `scenarios`, `check`, `fx_*`, `suites` 등 | target 아래 |
| `run --bench`, `probe`, `safe` | 시험의 것은 모두 저장소를 열기 전에 거부됨 | 없음 | `suites::command_line`, `lang_ko` | target 아래 |
| `pack` 명령들 | 사용자 팩 자리, 저장소 파일 | 없음. 거부나 id·다이제스트 불일치로 끝난다(`enable`은 확인 줄 하나 차이로 쓰는 길이었다) | `ahead`, `pack_commands`, `fx_cli`, `lang_ko` | target 아래 |
| `permit list` | `permits.json` | 없음 | `fx_cli2::permits` | target 아래 |
| `engine` | 사용자 팩 자리, `trust.json` | 없음 | `control`, `fx_start` 등, `hbs_engine_client::real`, `hbstudio`의 실제 엔진 시험 | target 아래 |

저장소에 쓰는 엔진 시험(`bench_run`, 팩의 라이브러리 시험, `approval_session`)은 앞부터 스크래치 뿌리를 쓴다.

남은 것은 범위 밖의 두 시험이다. 제품의 자리 계산을 보는 시험이고 폴더 안은 열지 않는다.
- `hbs_files`의 `asking_for_the_places_creates_no_folder`와 `hbs_workspace`의 `asking_for_the_places_creates_nothing`.
- 소유자의 로밍·로컬 `hbstudio` 폴더가 **있는지**를 호출 앞뒤로 견준다. 시험 도중에 앱이 그 폴더를 처음 만들면 결과가 달라질 수 있다.

**2. target 아래임을 보는 시험.**
- `app_data::the_real_hbs_has_its_store_and_its_packs_under_target`: 시험이 둔 허가와 팩을 제품 `hbs.exe`가 읽는다.
- `fx_cli2::bench_session::the_engine_reads_the_pc_store_under_target`: `hbs_rpc`로 띄운 엔진.
- `hbs_engine_client`의 `real::the_launched_engine_reads_the_pc_store_under_target`: 앱이 엔진을 띄우는 길.
- 되돌아감을 잡는 것: `app_data::only_the_support_module_writes_out_the_environment_of_an_hbs`, `support::engine::an_unsupervised_test_gets_the_replay_peer_for_an_engine`, `hbs_testkit`의 `user::tests`.

실제로 돌린 변이(모두 실패를 확인하고 되돌림):

| 변이 | 결과 |
|---|---|
| Windows가 `USERPROFILE`을 따르지 않는 상태(변수 이름을 바꿈) | `hbs_testkit` 라이브러리 시험 18개, `hbs_cli` 2개, `hbs_engine_client` 1개가 실패. 뒤의 셋은 `no test entered`로 들머리에서 멈췄고, 확인한 사례 폴더 하나에는 작업자의 출력 파일 둘뿐이었다 |
| 감독기가 사용자 폴더를 주지 않음 | `hbs_cli` 2개가 들머리에서 멈춤 |
| `support::environment()`를 빈 환경으로 | 엔진을 띄우기 전의 확인에서 실패 |
| 앱의 `launch`가 다른 자리를 줌(다른 target 폴더) | `hbs_engine_client`의 시험이 실패 |
| 제품의 저장소 이름을 바꿈 | `hbs_cli` 2개가 실패 |
| 감독되지 않은 앱 시험에 진짜 엔진을 놓음 | 위의 시험이 실패 |

앱의 `launch`가 환경을 비우는 변이는 돌리지 않았다. 소유자의 저장소를 실제로 읽기 때문이다.

**3. 제품의 자리 계산.** 바뀌지 않았다. 있던 시험은 `hbs_files`의 `the_folders_are_hbstudio_under_each_known_folder`와 `the_app_folders_are_hbstudio_in_the_roaming_and_the_local_known_folder`, `hbs_machine_store`의 `product_root_uses_only_the_given_local_folder_and_preserves_unavailability`다.

**4. 시간.** 앞은 main의 전체 gate(같은 base), 뒤는 이 worktree의 값들이다. 뒤를 재는 동안 다른 cargo가 돈 때가 있어 조건이 같지 않다.

| 통합 시험 | 앞 | 뒤 |
|---|---|---|
| `hbs_cli`(555 → 558개) | 131 s | 141, 152, 157 s |
| `hbstudio`(518 → 519개) | 37 s | 51, 60, 47, 50 s |

이 변경의 몫만 가르려고, `hbs.exe`를 띄우지 않는 시험을 사용자 폴더를 주는 것과 안 주는 것으로 번갈아 돌렸다.
- `hbs_cli` 131개: 줌 56.05, 55.76 s. 안 줌 55.88, 56.11, 55.99 s.
- `hbstudio` 18개, 여섯 번 평균: 줌 1.57 s, 안 줌 1.47 s(값들이 겹침).

변경의 몫은 거의 없고, 위 표의 차이는 부하로 본다.

**5. 핵심 gate PASS.** gate가 고르지 않은 `hbs_testkit`의 다른 사용자 가운데 IO·실행 파일·모델 크레이트 열여덟(`hbs_rpc`, `hbs_link`, `hbs_simhost`, `hbs_runs` 등)과 `hbs_view_run`도 따로 돌려 통과했다. 나머지 `view_*`와 `hbs_workspace`는 돌리지 않았다.

## 설계 결정과 이유
- **시험용 엔진을 따로 짓지 않았다.** 제품 `hbs.exe`를 보는 시험이 줄고, 오래된 시험용 실행 파일로 도는 길이 생긴다.
- **로컬 폴더만 확인한다.** 회사 PC는 로밍을 정책으로 옮길 수 있고, 시험이 띄우는 것 가운데 로밍을 여는 것은 없다.
- **`gate/crash.rs`와 `gate/orphans.rs`의 빈 환경은 남겼다.** 어댑터 장치와 재생 상대만 띄운다. 원문 검사가 두 파일의 이름을 든다.

## gate 출력
커밋과 같은 내용의 작업 트리에서 커밋 바로 앞에 돌렸다.
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- "이 PC의 팩 자리와 허가가 비어 있다"는 사전 확인은 뺐다. 새 자리는 늘 비어 시작한다.

## 의존성과 lock 변경
없음. `hbs_testkit`이 `shell32`와 `ole32`의 함수를 하나씩 선언한다.

## 리드에게 요청
1. 운영 규칙 "사용자 팩 자리가 비어 있어야 프로세스 시험이 선다"를 없애도 된다. `docs/interfaces/safety-gate.md`의 「남는 기계 의존(OD-39)」도 고칠 글이다.
2. 범위 밖의 두 `tests/places`를 감독 아래로 옮기면, 알려진 남은 것은 없다.
3. 코드 지도에 `crates/hbs_cli/tests/app_data/`와 `crates/hbs_testkit/src/user.rs`를 더한다.

REPORT TEST-STORE 2b14bbe88e4ad6def05f180321c2b7a5f9cc5928 gate=PASS
