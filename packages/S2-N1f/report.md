# S2-N1f 보고
- rev: 14 | package: S2-N1f | status: done
- branch: pkg/S2-N1f | commit: 0b4631082d7fab0956d4cffa34bbcec8a5b34f40 | gate: PASS

## 변경 요약

### 본문

- **커밋**: `0b4631082d7fab0956d4cffa34bbcec8a5b34f40`(base `e0bfce4`에서 하나).
  - 바꾼 파일은 둘이다: `crates/hbs_schema/tests/tolerance/mod.rs`, `docs/interfaces/hbs_schema.md`(14.2절에 한 줄).
  - 제품 코드(`src/`)는 바꾸지 않았다.
- **원인**
  - 입력 `0.00000000000 kHz +- 1701411834604692318 GHz`에서 `bounds`는 정확한 두 끝 `-+1701411834604692318000000.00000000000 kHz`(scale 11)를 준다.
  - 시험은 그 거리를 허용 오차와 `compare`로 견줬다. `compare`는 두 쪽을 `to_base`로 바꿔 견주고, 바꾼 수의 scale은 끝의 scale 11 이상이어야 한다(4.4절).
  - 그 scale에서 mantissa는 1701411834604692318 × 10^20이다. `i128::MAX`(170141183460469231731687303715884105727)보다 크므로 `Number(Overflow)`다. 정당한 넘침이다.
- **한 일**
  - 속성 시험의 본문을 함수 `the_distance_to_each_end_is_the_tolerance`로 옮겼다. 속성 시험과 고정 사례가 같은 함수를 부른다. 함수는 넷을 본다.
    1. 두 끝은 중심의 단위다.
    2. 중심의 단위에서 본 거리(`high - center`, `center - low`. 수의 `checked_sub`)가 `tolerance.convert(중심의 단위)`와 `cmp_value`로 같다(4.7절 규칙 1과 5). 두 끝이 범위에 들면 이 거리도 범위에 든다. `bounds`가 `Ok`인데 이 `convert`가 오류이면 실패다.
    3. 기준 단위의 견줌: `compare`가 `Ok`이면 `Equal`이어야 한다. `Err(Number(Overflow))`는 허용 오차의 `to_base`를 끝의 scale로 옮긴 것(0과 `checked_add`)도 `Overflow`일 때만 받는다. 그 밖의 오류는 실패다.
    4. 허용 오차가 0이면 두 끝이 같다. 0이 아니면 부호를 바꾼 허용 오차는 `ToleranceBelowZero`다. 전과 같다.
  - 고정 사례 `an_absolute_tolerance_whose_distance_in_the_base_unit_leaves_the_range`를 더했다. 입력은 브리프의 것 그대로다. 그 입력에서 시험이 보는 것:
    - `bounds`는 kHz의 두 끝 ±170141183460469231800000000000000000(scale 11)을 준다.
    - kHz로 바꾼 허용 오차는 `1701411834604692318000000 kHz`이고, 허용 오차의 `to_base`는 `1701411834604692318000000000`이다.
    - 중심이 0이므로 양쪽의 거리는 모두 위 끝과 같다.
    - 위 끝과 허용 오차의 `compare`는 `Err(Number(Overflow))`다. 옛 시험은 여기서 실패했다.
    - 공통 함수는 통과한다. 중심의 단위에서 거리는 허용 오차와 같고, 넘침은 정당하다고 판정된다.
  - 계약 14.2절에 한 줄을 더했다. 거리는 중심의 단위에서 본다는 것, 기준 단위의 `compare`는 넘칠 수 있다는 것, 시험이 받는 넘침은 무엇인지, 그리고 고정 사례다.
- **계약과 맞는지**: 맞는다. 그래서 멈추지 않았다.
  - 4.4절에서 `compare`의 오류에는 "`to_base`의 오류"가 든다. `to_base`의 scale은 "v의 scale 이상"이다.
  - 3.4절에서 `Overflow`는 그 scale에서 결과의 mantissa가 `i128`에 들어가지 않는다는 뜻이다.
  - 4.7절은 끝을 다른 단위의 양과 견주는 일이 성공한다고 약속하지 않는다.
- **계획과 달라진 곳**: 없다. 생성기(`moderate`, `above_zero_or_zero`, `units_that_meet`)는 넓은 그대로 두었다. 그래서 넘침의 갈래가 무작위 입력에서 계속 나온다.
- **주도 세션에 넘길 요청**: 아래 "리드에게 요청"의 하나다.

## 수용 기준별 근거

1. **고정 사례와 넘침**
   - 고정 사례가 통과한다.
   - 속성 시험 `tolerance::an_absolute_tolerance_is_the_distance_to_each_end`를 `PROPTEST_CASES=200000`으로 돌렸다. 통과했다(9.6초).
   - 같은 설정으로 base의 옛 시험을 돌렸다. 1518번째 사례에서 같은 `Err(Number(Overflow))`로 실패했다. 줄인 입력은 `0 (scale 12) kHz +- 1701411834604692318 GHz`다. 그러니 이 분포에서 넘침의 갈래가 실제로 나오고, 새 시험은 그 입력에서 실패하지 않는다.
2. **변이**: 변이마다 `src/`에 잠시 넣고 `tolerance::an_absolute`의 두 시험을 돌린 뒤 되돌렸다. 백업은 `D:\hbstudio-wt\n1\target\s2-n1f\`에 있다. 커밋에는 `src/`의 변경이 없다.
   - **M1** 거리가 허용 오차와 다름(단위를 바꾸지 않음): `convert(..)?.value` → `tolerance.value`.
     - 두 시험 모두 실패한다.
     - 속성 시험: `0 uV +- 1 mV`에서 중심 단위의 검사가 `Less`.
     - 고정 사례: `bounds`의 끝.
   - **M2** 거리가 허용 오차와 다름(기준 단위의 수를 씀): `tolerance.to_base()?`.
     - 두 시험 모두 실패한다.
     - 속성 시험: `0 kV +- 1 uV`에서 `Greater`.
     - 고정 사례: `bounds`가 `Overflow`.
   - **M3** 위 끝만 두 배 거리: `checked_add(&amount)` → `checked_add(&(amount + amount))`.
     - 두 시험 모두 실패한다.
     - 속성 시험: `Greater`.
     - 고정 사례: 끝.
   - **M4** 음수를 크기로 받음: `ToleranceBelowZero` 검사를 지우고 음의 t의 부호를 바꿈.
     - 두 시험 모두 실패한다. 부호를 바꾼 허용 오차에 `Ok`가 나온다.
   - **M5** 넘침의 갈래가 아무 넘침이나 삼키는지: `src/unit.rs`의 `compare`가 언제나 `Err(Number(Overflow))`를 냄.
     - 속성 시험은 `0 uV`/`0 uV`에서 "an overflow the base number does not have"로 실패한다.
     - 고정 사례는 통과한다. 그 입력의 넘침은 정당하다.
3. **핵심 gate**: PASS(아래). `hbs_schema` 통합 시험은 205개 통과, 0개 실패다. 고정 사례만큼 하나 늘었다.

## 설계 결정과 이유

- **거리는 중심의 단위에서 본다.** 4.7절이 t를 "중심의 단위로 `convert`한 허용 오차"로, 두 끝을 "중심 ∓ t"로 정하기 때문이다. 두 끝이 `i128`에 들면 그 차이도 들므로, 이 검사에는 정당한 넘침이 없다.
- **기준 단위의 `compare`도 남겼다.** `convert`와 다른 길(`to_base`)로 같은 규칙을 본다. 그래서 `bounds`와 시험이 같은 `convert`의 잘못을 나눠 가지는 경우에도, 넘침이 없는 입력에서는 그 잘못이 잡힌다.
- **넘침을 받는 조건은 원인을 값으로 확인한다.**
  - 허용 오차의 `to_base`를 끝의 scale로 옮겨, 그것이 `Overflow`인지 본다.
  - 이 값은 거리를 기준 단위로 본 수와 같은 수이고 같은 scale이다(max(끝의 scale, 정확한 가장 작은 scale)). 그래서 이 확인은 `compare`의 넘침이 정당한지를 판정한다.
  - 받는 오류는 `Overflow`뿐이다. `Inexact`와 `TooPrecise`는 이 생성기에서 나올 수 없으므로 실패로 둔다.
- **생성기는 좁히지 않았다.** 좁히면 넘침을 피할 뿐, 넘칠 때 무엇이 맞는지는 보지 못한다.
- **고정 사례는 `Result<(), TestCaseError>`를 돌려주는 `#[test]`다.** `prop_assert_eq!`를 쓰는 공통 함수를 그대로 부르기 위해서다. 그 입력의 중간값(끝, kHz로 바꾼 허용 오차, `to_base`)은 손으로 쓴 값으로 단언한다.

## gate 출력

```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

요약부 앞의 줄:

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N1f\scope.txt base=e0bfce4e937ccb17bd62bc4fb9f1c3c5e80ccb03; 2 changed path(s)
[gate] Paths: 2 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_schema]; crate entries []; readers of changed files []; unresolved readers []
```

gate는 커밋하기 전의 작업 트리에서 돌렸고, 그 트리를 그대로 커밋했다. 작업 트리는 깨끗하다. 전체 로그는 `D:\hbstudio-wt\n1\target\s2-n1f\gate.log`에 있다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점**: 없다.
- **관찰**(범위 안이지만 브리프의 목표 밖이라 고치지 않았다)
  - 같은 파일의 `the_ends_are_ordered_around_the_centre_in_its_unit`은 순서를 `prop_assert_ne!(low.compare(&center), Ok(Greater))`로 본다.
  - 큰 끝과 큰 `factor`로 `compare`가 넘치면, `Err`는 `Ok(Greater)`와 다르므로 단언이 통과한다. 그런 입력에서는 `low <= center <= high`를 실제로 보지 않는다.
  - 대칭(`below == above`)은 수의 `cmp_value`로 보므로 그대로 확인된다.
  - 실패하는 시험은 아니라서 gate를 막지 않는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 위 관찰을 정해 달라: `the_ends_are_ordered_around_the_centre_in_its_unit`의 순서 검사를 넘침이 없는 길로도 볼지다. 두 끝은 중심과 같은 단위이므로 수의 `cmp_value`로 볼 수 있다.
