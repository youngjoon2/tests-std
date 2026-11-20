# S1-CGb 1단계 계약 45 (G 차선): 문서 서비스 hbs_workspace
- package: S1-CGb | 단계: 1 | 물결: 계약(물결 앞) | 차선: G

## 문제

1단계 G 차선의 구현 꾸러미 S1-G3(문서 서비스)과 2단계의 뷰는 문서를 열고, 고치고, 되돌리고, 저장하고, 닫는 서비스 하나에 기댄다. 그 서비스의 크레이트 `hbs_workspace`가 아직 작업공간에 없다. 계약 45가 먼저 main에 있어야 S1-G3이 자기 소스와 시험만 고쳐서 끝낼 수 있다.

## 목표

- 계약 45가 병합될 수 있는 모양으로 가지 `pkg/S1-CGb`에 있다: 새 크레이트 `hbs_workspace`(작업공간에 들인다), 설명 문서 `docs\interfaces\hbs_workspace.md`, 컴파일되는 골격, 손으로 만든 fixture, 창 없는 시험의 틀.
- 그 뒤의 꾸러미 S1-G3은 계획 6.2절의 범위(`crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/documents/**`)만 고쳐서 끝낼 수 있다. 매니페스트, lock, fixture, 시험 틀, 접점 문서를 고칠 일이 없다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-CG\plan.md`: G 차선의 계약 계획. 이 꾸러미의 규범이다. 0장(규약 G-1~G-7), 1장에서 문서 서비스에 걸린 칸, 2.2~2.3절, 3.7절(이 계약의 표면과 동작), 4.1절의 `hbs_workspace::fixtures` 행, 4.3절의 `hbs_workspace` 시험 틀, 5장(매니페스트 행과 확인할 문장 6, 7), 6.1절의 S1-CGb, 6.2절의 S1-G3.
- `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md` 전체. 계획과 다르면 이 파일이 맞다. 특히 1절(GD-11, GD-13, GD-14, GD-15의 답), 2절 1·2, 4절 5(`TooLarge`의 바이트 사례).
- `docs\interfaces\hbs_text.md`(계약 13. `TextBuffer::apply_merged`가 있다. 계획 3.7절 끝 문단의 "골격에 없다"는 지금은 맞지 않는다)와 `crates\hbs_text`의 공개 표면과 `hbs_text::fixtures`.
- `tools\README.md`의 "Adding a crate"(크레이트를 들이는 순서)와 "Forbidden APIs"의 fixture 경로 규칙, `tools\policy\layers.json`의 `hbs_workspace` 항목.
- `docs\spec\ux.md` 4절(저장의 규칙), `docs\spec\requirements.md`의 ER-6~ER-8, WU-4, WU-10, `docs\architecture\quality-rules.md`의 TS-3, TS-8, TS-12, RS-1, 설계 10장의 문서 부분.
- `crates\hbs_ui`와 `crates\hbs_shell`의 `tests\` 틀(창 없는 gpui 시험을 어떻게 쓰는지), `crates\hbs_testkit`의 `scratch_dir`.
- `AGENTS.md` 11절과 12절.

## 계약과 접점

- 공개 표면(타입, 시그니처, 상수, 사건)과 동작은 계획 3.7절이 정한다. 시그니처는 계획대로 쓴다. 컴파일하려면 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 골격의 규칙은 계획 G 규약이다: 본문이 필요한 곳(계획이 `S`로 적은 함수)은 그 오류의 `NotInThisStage` 갈래로 답한다. 계획이 "real"로 적은 것(`ids`, `snapshot`, 값 타입)은 동작하고 시험이 있다.
- 크레이트를 들이는 일은 이 꾸러미가 한다: 뿌리 `Cargo.toml`(멤버와 작업공간 의존), 새 `crates\hbs_workspace\Cargo.toml`, `Cargo.lock`의 패키지 항목. lock은 계획 5장의 방법으로 바꾸고 `update`를 하지 않는다. 다른 패키지 항목이 바뀌면 멈추고 보고한다. `tools\policy\layers.json`은 바꾸지 않는다(이미 항목이 있다). 바꿔야 한다고 보이면 멈추고 보고한다.
- fixture를 부르는 코드는 `tests\` 아래와 `src\fixtures\` 안에만 둔다. 통합 시험 대상은 `tests\hbs_workspace.rs` 하나다.
- 바이트가 중요한 fixture는 fixture 코드의 바이트 리터럴이고 저장소에 특수 바이트 파일을 더하지 않는다. 각 fixture의 바이트 성질을 시험한다(TS-8). 시험이 쓰는 파일은 `hbs_testkit::scratch_dir`의 폴더 안에만 만든다.
- 새 외부 크레이트는 없다.

## 범위 밖

- 구현: `NotInThisStage` 자리를 채우는 일은 S1-G3이 한다.
- 계약 27의 것: 파생된 스크립트·계획·검사, 레지스트리, 선택, 작업공간 상태, 설정, 폴더 훑기, 이름 없는 새 문서, 다른 이름으로 저장, 다시 읽기, 파일 감시.
- `hbs_ui`, `hbs_shell`과 그 문서, `hbs_text`와 그 문서, 설계, 결정 기록, `ux.md`. 고칠 것이 보이면 보고서에 요청한다.

## 수용 기준

1. 핵심 gate가 이 가지에서 통과한다. 새 멤버가 든 작업공간에서 전체 gate가 통과한다(주도 세션이 병합 때 다시 돌린다).
2. `hbs_workspace`가 작업공간의 멤버이고, 기본 기능 빌드와 `fixtures` 기능 빌드가 모두 된다. `Cargo.lock`에서 바뀐 것은 `hbs_workspace`의 패키지 항목뿐이다.
3. `docs\interfaces\hbs_workspace.md`가 계약 45를 담는다: 보장하는 것(열기, 한 파일 한 문서, 편집과 합치기, 되돌리기, 바뀐 것의 알림, 저장 안 됨, 저장의 세 걸음과 실패, 닫기, 숨은 저장 없음, 스냅샷, 사건 순서, 전경의 비용), 호출자가 가정하면 안 되는 것, 호출자의 의무, 이 단계에 없는 것과 그것을 넓히는 계약, 출처(설계, `ux.md`, 요구의 id).
4. 계획 4.1절의 `hbs_workspace::fixtures`가 있고 fixture마다 그 성질의 시험이 있다. `TooLarge`의 바이트 사례가 있다(결정 4절 5).
5. 계획 4.3절의 시험 틀이 있다: `support`(빈 폴더, 사건 기록기, 저장을 기다림 없이 실패시키는 두 도우미), `surface`(real 함수마다 시험), `fixture`, `documents`(S 함수마다 골격 시험. S1-G3이 이 폴더의 시험을 동작의 시험으로 바꾼다).
6. 계획 5장의 확인할 문장 6(시험 플랫폼이 `run_until_parked`에서 배경 실행기의 `std::fs` 닫힘을 돌리는가)과 7(`std::fs::canonicalize`가 철자 둘과 대소문자 둘에 한 경로를 주는가)을 이 PC에서 확인하고 보고한다. 하나라도 맞지 않으면 멈추고 보고한다.
7. `NotInThisStage`는 계획 3.7절이 적은 자리에만 있다.
8. 이 가지를 기준으로 삼은 S1-G3이 계획 6.2절의 범위 밖을 고칠 필요가 없다는 것을 보인다.
9. 커밋하는 파일에 사용자 경로, 실제 주소, 옛 실행 도구의 이름과 옛 어휘가 없다. GPL인 Zed 크레이트의 소스에서 온 것이 없다.

## 추측 금지

- 계획, 결정, `ux.md`, 요구가 정하지 않은 동작을 만나면 지어내지 않고 보고한다.
- 하드 링크는 1단계에서 시험하지 않는다(계획 3.7절). 시험을 위해 권한이 필요한 일을 하지 않는다.
- 시험은 실제 장비나 포트, 사용자 폴더를 열지 않는다. 창을 띄우지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-CGb\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --all-features --all-targets -p hbs_workspace`(링크 없음)로 확인하고, 끝에 시험 빌드와 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.
