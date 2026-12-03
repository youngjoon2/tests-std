# REV-HINT 보고
- rev: 24 | package: REV-HINT | status: done
- branch: pkg/REV-HINT | commit: c21e64353af3d381c6331c8d6d5bfcf64c52bbdf | gate: PASS

## 변경 요약
- 새 모듈 `crates/hbs_cli/src/packs/next_step.rs`를 더했다. 다음 할 일 글은 여기 한 곳에서 나온다. 꼴은 `<이유> · 다음 할 일: <할 일>` / `<reason> · Next step: <step>`이다. 이유의 낱말, 끝 코드, 거부 조건은 그대로다.
  - 경로는 코드가 실제로 쓰는 자리만 찍는다.
    - 사용자 자리: `Install::user_packs()`의 `<id>\<판>`. `hbs.exe`에서는 이 PC의 실제 경로다.
    - 프로젝트 자리: 폴더가 든 프로젝트(명령줄)나 고른 프로젝트(`pack.manage`)의 `project_pack_place(..)\<id>`.
    - 프로젝트를 모르면 꼴로 적는다: `<project folder>\.hbstudio\packs\<id>` / `<프로젝트 폴더>\.hbstudio\packs\<id>`. 이 꼴은 따옴표로 감싸지 않는다.
  - 명령은 실제로 있는 것만 쓴다: `pack digest`, `pack install … --expect`, `pack enable`, `pack dev`, `pack test`.
  - 팩이 인터프리터를 선언하면 허용 명령에 `--interpreter <인터프리터 python의 절대 경로>`를 붙인다. 이름은 매니페스트에서 읽는다.
  - 빈칸이 든 경로는 큰따옴표로 감싼다.
- 이 모듈을 부르는 곳:
  - `trust.rs`: `place`에 verb 인자를 더했다. `enable_inner`의 개발 중 거부와 인터프리터 거부도 여기서 글을 받는다.
  - `command_test.rs`: `pinned_for_test`의 허용 기록 없음.
  - `management.rs`: 엔진 `pack.manage`의 자리 필요, 확인 id, 개발 중, 인터프리터, 같은 판 다시 설치.
- `hbs_files`: `Files::install_to`가 `Result<PathBuf, InstallRefusal>`를 돌려준다.
  - `InstallRefusal`은 `Installed { folder }`와 `Other(String)` 둘이다.
  - 글(`Display`)은 앞과 같다(`conflicts with an installed version of the pack`).
- 문서: `hbs_cli.md`에 새 절 「꾸러미 REV-HINT」(다룬 거부 표, 다루지 않은 거부와 까닭, 팩 관리자의 몫)을 넣었다. `hbs_files.md`(InstallRefusal), 설명서의 「명령줄로 팩 다루기」와 팩 확인 절, 기능 사양서 FS-PCK-3·5·8, `code-map/io.md`도 고쳤다.

## 수용 기준별 근거
1. **리뷰의 두 경우.** 실제 `hbs.exe`의 stderr를 두 언어로 본다: `tests/pack_commands/hint.rs`의 `a_code_driver_template_s_refusals_name_the_place_and_the_permission`.
   - 프로젝트 안(팩 자리 아님)에 둔 `python_relay` 사본에 `pack test`: 종료 2. 사용자 자리의 `<id>\1.0.0`과 그 프로젝트의 팩 자리, 각각의 `enable --interpreter` 명령이 나온다.
   - 프로젝트 팩 자리로 옮긴 사본에 `pack test`: 종료 2. `hbs pack enable … --interpreter …`, 다시 `hbs pack test`, 프로젝트 팩이므로 `hbs pack dev`가 나온다.
   - 프로젝트 팩 자리는 사례 폴더 안이다. 사용자 자리는 이 PC의 자리이고, 비교할 때 그 경로를 `%LOCALAPPDATA%\hbstudio\packs`로 가려 이 PC의 경로를 찍지 않는다.
   - 사본의 `adapter.py`에 한 줄을 더해 다이제스트를 바꿨다. 이 PC에 같은 템플릿의 허용 기록이 있어도 맞지 않는다.
2. **같은 꼴의 다른 거부.**

   | 거부 | 어디서 | 다음 할 일 | 시험 |
   |---|---|---|---|
   | 두 자리 밖 폴더 | `pack enable`·`dev`·`test` (`trust::place`) | 사용자 자리 설치 + `enable`, 또는 프로젝트 자리로 복사 + `enable`. `dev`는 프로젝트 쪽만 | 프로세스 시험, `enable_and_dev_refusals_name_the_next_step`, next_step 단위 시험 |
   | 허용 기록 없음 | `pack test` | `enable` 뒤 다시 `test`, 프로젝트 팩이면 `dev` | 프로세스 시험 |
   | 사용자 자리 팩에 개발 중 | `pack dev`, `pack.manage develop` | 그대로 `enable`, 또는 프로젝트 자리로 복사 + `dev` | 위 두 시험, management 시험 |
   | 인터프리터 선언과 경로가 맞지 않음 | `pack enable`·`dev`, `pack.manage` | 맞는 명령(`--interpreter` 넣기 또는 빼기) | 같은 시험들 |
   | 자리 필요 | `pack.manage enable`·`develop` | 첫 줄과 같은 글 | `refusals_a_person_can_fix_name_the_next_step` |
   | 확인 id 다름 | `pack.manage` | `팩 id를 그대로 입력: <id>` | 같음 |
   | 같은 판 다시 설치 | `pack install`, `pack.manage install` | 설치된 폴더 + `enable`, 또는 pack.toml의 version을 올려 설치 | 같음 |

   - 다루지 않은 거부와 까닭은 `hbs_cli.md`에 적었다:
     - 제품 팩, `사용자 팩 자리 없음`, 다이제스트 불일치와 기대 다이제스트 없음(고정 어휘), 아카이브의 다른 작업.
     - 거둘 것이 없는 disable, `pack enable`의 확인 줄(종료 1, 앞 줄이 이미 id를 보인다).
     - 확인하는 동안 바뀜류(다시 하는 것뿐이다), 레지스트리의 선택 모호, 정적 검사와 `test_peer` 없음.
3. **끝 코드와 이유 낱말.** 바꾸지 않았다. 기존 시험이 모두 통과한다: gate의 hbs_cli·hbs_files·hbs_bench 전체, 그리고 따로 돌린 pack_commands 15개.
4. **문서와 gate.** 계약, 설명서, 기능 사양서, 코드 지도를 고쳤다. 핵심 gate PASS.

## 설계 결정과 이유
- **다음 할 일을 이유 글(detail) 안에 붙였다.** 엔진의 `pack.manage` 거부는 detail만 화면으로 간다. 그래서 별도의 stderr 줄로 내면 팩 관리자의 「팩 작업 실패 · …」에 닿지 않는다. detail 안에 두면 명령줄과 화면이 같은 원천을 쓴다.
- **원천은 hbs_cli의 `next_step.rs`에 두었다.** 명령줄의 거부와 엔진 `pack.manage`의 거부가 모두 hbs_cli에 있기 때문이다. hbs_files에는 경로를 값으로 넘기는 `InstallRefusal`만 더했다. 글을 문자열로 맞춰 갈래를 가르지 않으려는 것이다.
- **엔진 쪽 글에도 명령줄 명령을 적었다.** 실제로 있는 명령이고, 화면 사용자도 그대로 쓸 수 있다.
- **disable과 제품 팩에는 다음 할 일을 붙이지 않았다.** 고칠 것이 없는 거부라서 이유만 둔다.

## gate 출력
```
[gate] START tests
...
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **팩 관리자의 몫(gpui, 범위 밖이라 고치지 않았다).** `hbs_view_packs/src/manager.rs`는 엔진에 보내기 전에 스스로 막고, 그 꺼진 단추의 이유는 자기 글이다:
  - `사용자 또는 프로젝트 팩 자리 필요`, `현재 프로젝트의 팩만 개발 중으로 지정할 수 있음`, `인터프리터 선언과 명시한 경로가 일치해야 함`, `표시한 팩 id 입력 필요`.
  - 이 글들에는 다음 할 일이 없다. 엔진이 거부할 때만 새 글이 보인다.
  - 같은 안내를 화면에도 붙이려면 G 차선 꾸러미가 필요하다. 뷰는 hbs_cli와 hbs_files(IO)에 의존할 수 없다. 그래서 글을 순수 크레이트로 옮기거나 같은 글을 화면 쪽에 둬야 한다.
- **프로세스 시험의 기계 의존.** 실제 `hbs.exe`의 `pack test`는 이 PC의 PC 저장소를 읽는다(쓰지 않는다). 이 PC의 사용자 팩 자리가 비어 있어야 한다는 기존 전제(`support::assert_user_place_holds_nothing`)도 그대로 따른다.
- **절차 위반 하나(리드가 알아야 한다).** 첫 `cargo check`를 PowerShell 도구의 기본 폴더 `D:\hbstudio`에서 띄웠다.
  - `D:\hbstudio\target`에 빌드 산출물이 약 3분 동안 쓰였다. 알아채고 곧바로 멈췄다.
  - 소스는 건드리지 않았고, `git -C D:\hbstudio status`는 깨끗했다.
  - 그 뒤의 cargo와 gate는 모두 `Set-Location D:\hbstudio-wt\n1` 뒤에 n1에서만 돌렸다.

## 의존성과 lock 변경
없음

## 리드에게 요청
- 팩 관리자의 꺼진 단추 이유에도 같은 안내를 붙일지 정해 주시면 좋겠다. 붙이려면 G 차선 꾸러미가 필요하다(위 「남은 것」).

REPORT REV-HINT c21e64353af3d381c6331c8d6d5bfcf64c52bbdf gate=PASS
