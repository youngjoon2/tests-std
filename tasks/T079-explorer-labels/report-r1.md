# T079 r1 보고
- Instruction-Rev: 12
- task: T079-explorer-labels | round: 1 | status: done
- branch: task/T079-explorer-labels | commit: 037962eb757d974be33ea59e93c83f3e70301b86 | gate: PASS

## 변경 요약

- 위치 요청의 TC·Sequence·Command에서 Rust Debug 포맷을 없앴다. 원문 따옴표·역슬래시·공백은 그대로 표시하고, Command가 없으면 기존의 `명령 없음`을 표시한다.
- 미확정 사유는 `Column::name()`의 실제 컬럼명과 기존 한국어 사유 표를 사용한다. 예: `TC#: 둘레 공백`.
- 요청 값과 미확정 행의 원문 발췌에서 줄바꿈·제어 문자를 보이는 표식으로 나타낸다. 표시 규칙을 패키지 README에 기록했다.
- 변경 파일은 `crates/hbs_view_explorer/README.md`, `src/navigation.rs`, `src/tests.rs` 세 개다.

## 수용 기준별 근거

1. **Debug 포맷 제거와 회귀 검출**
   - `navigation_shows_all_outcomes_and_requires_an_explicit_ambiguous_choice`: 전체 요청 `TC  1 · Sequence 1 · 명령 없음`과 사유 `TC#: 둘레 공백`을 손으로 쓴 기대 문자열로 비교한다. 기존 정상·모호·슬롯·없음·낡음 동작 검증도 유지했다.
   - `navigation_request_preserves_literals_and_marks_line_breaks_and_controls`: 요청 전체의 출력 문자열을 손으로 쓴 기대값으로 비교한다.
   - `navigation_incomplete_labels_keep_original_quotes_and_visible_controls`: 실제 조회의 부분 관찰 상태, 사유와 원문을 포함한 행 전체 문자열, 이동 대상 없음, 문서 원문 보존을 확인한다.
   - `cargo test --locked -j 2 -p hbs_view_explorer --lib navigation_`: 3 passed, 0 failed.
   - `navigation.rs`만 기준 커밋의 구현으로 잠시 되돌린 같은 명령: 0 passed, 3 failed, exit 101. Debug 따옴표·escape 및 `Tc` 표기로 전체 문자열 비교가 실패했다. `finally`에서 수정 구현의 바이트를 복원한 뒤 최종 gate를 수행했다. 기록: `target/t079-r1-mutation.log`.
2. **특수 원문 값 검증**
   - 요청에는 큰따옴표·작은따옴표·역슬래시·앞뒤 공백·한글, LF·CRLF·단독 CR·탭·NUL·ESC·DEL·NEL(U+0085)·Unicode 줄/문단 구분자를 넣었다. 빈 TC·Sequence와 Command 없음도 확인한다.
   - 미확정 행은 CSV 원문 인용부호(겹따옴표 포함), 역슬래시, 탭과 NUL을 넣고 표시 문자열과 문서 원문을 각각 확인한다.
3. **gate와 경로**
   - 지정된 brief로 수정하지 않은 `tools/gate.ps1`을 실행했다. 결과 PASS.
   - 기준 커밋은 지시서의 `93c83413f65ad598046ba4ca2642bcd0c77fd823`이다. 커밋된 변경은 허용 경로의 세 파일뿐이다. `git diff --check`와 수정 Rust 파일의 CR 바이트 없음(LF)을 확인했다.

## 설계 결정과 이유

- 실제 컬럼명은 모델이 제공하는 `Column::name()`을 재사용한다. 뷰에 중복 이름 표를 만들지 않고, hilbench 컬럼명은 원문대로 보인다는 UX 기준을 따른다. 사유의 한국어 표는 그대로다.
- 제어 문자 처리는 뷰 내부의 표시 함수 하나에 모았다. LF는 `〈줄바꿈 LF〉`, CR은 `〈캐리지 리턴 CR〉`, 탭은 `〈탭〉`, 다른 C0/C1 제어 문자는 `〈제어 문자 U+XXXX〉`다. CRLF는 CR과 LF를 각각 표시해 두 문자를 구분한다.
- `char::is_control()`에 포함되지 않는 U+2028/U+2029도 각각 `〈줄 구분 U+2028〉`/`〈문단 구분 U+2029〉`로 표시한다. 인용부호나 역슬래시를 감싸거나 escape하지 않는다.
- 조회 입력·문서를 수정하지 않으며 표시용 문자열만 만든다. 기존 원문 발췌의 120자 한도는 원문에 적용한 뒤 표식을 만든다. 선택, 결과 판정, revision 신선도 및 다른 화면 동작은 바꾸지 않았다.

## gate 출력

명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T079-explorer-labels\brief.md`.
기록: `target/t079-r1-gate.log`. 최종 요약부는 아래와 같다. gate 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-4db4b997d2d642d090a90469173d1d68.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 접점 변경과 신규 fixture 없음. 뷰 내부 표시만 변경했다.

## 지시서와 다른 점, 남은 것

지시서와 다른 점 없음. 실제 창은 띄우거나 읽지 않았다. 표시 표식의 실제 글리프·DPI·좁은 창 모양은 사용자 확인 필요이며, 창 없는 시험을 실제 화면 확인으로 간주하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·Cargo.lock 변경 없음. 외부 코드 도입 없음.

## "연동 미검증"으로 둔 가정

새 가정 없음. hilbench의 해석이나 동작을 추가하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T079 r1: D:\hbstudio-wt\coord\tasks\T079-explorer-labels\brief.md를 읽고 수행
