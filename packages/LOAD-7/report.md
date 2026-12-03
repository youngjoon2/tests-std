# LOAD-7 보고
- rev: 24 | package: LOAD-7 | status: done
- branch: pkg/LOAD-7 | commit: 7f4bf982004bcb0822d36478f29d5e8859ee7aaa | gate: PASS

## 변경 요약
- **원인은 코드가 아니라 한 사례에 몰린 일의 양이었다.** 옛 시험 `pack_commands::shipped_templates_and_demo_pass_…`는 아홉 팩을 사례 하나(한도 120 s) 안에서 하나씩 이어서 돌렸다. 아홉 팩은 템플릿 일곱, `asymmetric_hid`, 데모다. 사례의 시간은 아홉 팩의 합이라, 부하가 걸리면 그 합 전체가 함께 늘어 한도를 넘었다.
- **고침: 팩마다 사례를 하나씩 둔다.**
  - 옛 시험을 지우고 새 파일 `crates/hbs_cli/tests/pack_commands/shipped.rs`에 시험 아홉을 두었다. 이름은 `pack_commands::shipped::<팩>_passes_against_the_product_driver_and_independent_simulator`다.
  - 시험은 모두 공통 함수 `passes(test_name, source)`를 부르고, 저마다 `support::supervised_alone`으로 혼자 돈다.
  - 보는 성질은 같다. 결과가 `Passed`다. 모든 능력이 `자기 시뮬레이션과 일치`다. `실장비 검증`이 없다. 실패하면 떨어진 벡터의 줄이 나온다.
  - 팩 목록, 제품 드라이버 `hbs-driver-std.exe`, 독립 시뮬레이터 `hbs-sim.exe`도 같다.
  - 바꾸지 않은 것: 사례 한도 120 s, 제품의 기한과 상수, 시험 환경.
- **설치 자리에서 `hbs.exe` 복사를 뺐다.** `pack test`는 작업자 안에서 돌고 드라이버, 시뮬레이터, 제품 팩 자리만 쓴다. 사례가 아홉이 되어 늘어난 복사를 줄이려는 것이다. 이 꼴은 `external.rs`와 같다.
- **문서.**
  - `docs/interfaces/hbs_cli.md`에 「꾸러미 LOAD-7」 절을 새로 썼다. FU3-CONF 목록과 LOAD-2의 「적합성(그대로 둠)」에 「뒤에 바뀜」을 달았다.
  - `docs/interfaces/hbs_testkit.md` 18절의 「쓰는 곳」을 고쳤다. `pack_commands`의 혼자 도는 시험이 다섯에서 열셋이 되었다.

## 수용 기준별 근거
부하는 J122대로 걸었다. 부하 스크립트, burner, 시험 프로세스 트리를 모두 Idle로 띄웠고, burner는 8개 이하, 한 번은 10분 이하였다. 그동안 다른 worktree와 main 사본도 시험과 빌드를 돌렸다.

**옛 코드와 새 코드의 실패 수**

| 비교 | 조건 | 옛 코드 | 새 코드 |
|---|---|---|---|
| 같은 때 함께(가장 공정한 비교) | 옛 실행 파일과 새 실행 파일을 세 줄씩 동시에, burner 넷씩(합 8), 7분 | 7/12 실패, 모두 사례 한도(120.4~121.4 s). 통과한 다섯도 108~119 s | 0/81 사례(아홉 팩 × 9번). 가장 긴 사례 45.3 s(`hid_relay`, 설치 복사 포함) |
| 따로 돌림 | burner 8, 옛 시험 세 줄 | 0/21 (56~72 s) | — |
| 따로 돌림 | burner 8, 여섯 줄(`fx_conf`와 `bad_descriptors` 포함) | 0/18 (팩 아홉의 합 79~97 s) | 1/108 사례 실패(아래) |

- 같은 때 비교에서 옛 사례 안의 팩 하나는 52.4 s(`hex_relay`)까지 갔다.
- **새 코드의 실패 1건은 사례 한도가 아니라 제품 기한 꼴이다.**
  - 자리: `scpi_supply`의 `declared_base` step 3. 사례 시간은 21.9 s였다.
  - 꼴: `outcome_unknown`, `absolute exchange deadline; received_hex=`.
  - LOAD-2가 「시험 쪽에서 고칠 수 없음」으로 남긴 꼴이다. 팩의 `reply_timeout` 창이 원인이고, 이 창은 적합성이 판정하는 것의 일부다.
  - 사례를 나눠도 각 팩은 같은 교환을 같은 기한으로 한다. 그래서 이 꼴은 그대로 남는다.
- **기제(일시 계측, 커밋하지 않음).** 사례 한도를 20 s로 줄이고 옛 시험과 새 시험 아홉을 함께 돌렸다.
  - 옛 시험은 `the case limit passed before the worker exited`(20.01 s)로 떨어졌다.
  - 새 아홉은 모두 통과했다(팩 하나 2.5~6.2 s).
  - 120 s 한도로 환산하면: 옛 사례는 쉬는 PC보다 약 3.3배 느려지면 한도에 닿는다. 새 사례는 가장 긴 팩도 약 16배까지 여유가 있다.
- **각 시험이 잡는 변이.** 그 팩이 제품 드라이버나 독립 시뮬레이터와 벡터 하나라도 어긋나는 것(템플릿, 드라이버, 쌍둥이 가운데 하나만 바뀐 경우)과, 능력이 `선언됨`에 머무는 것.
- **핵심 gate: PASS.** `hbs_cli` 통합 시험 512개가 252.78 s에 끝났다. 새 아홉도 포함된다.

## 설계 결정과 이유
- **팩마다 나누는 길을 골랐다.**
  - 한도를 늘리지 않고도 사례 하나가 맡는 일이 아홉 분의 일로 준다.
  - 「PC 단위로 혼자 돌리기」는 다른 worktree의 빌드와 다른 시험 프로세스를 막지 못한다. 차례 장치를 프로세스 밖으로 넓혀야 하는 일이기도 하다.
- **혼자 도는 사례의 우선순위를 올리는 길은 하지 않았다.** 기한 꼴에는 그 길이 도움이 될 수 있다. 그러나 공용 PC에서 다른 일보다 앞서게 되어 J122의 취지와 부딪히고, 시험 환경을 바꾸는 것이다(J78).
- **같은 꼴인 시험 넷은 그대로 두었다.**
  - 대상: `bad_descriptors_and_wrong_twins_…`, `fx_conf`의 셋.
  - 세션 하나의 최대 시간: 옛 코드로 여섯 줄 18번 돌릴 때 14.2 s, 11.1 s. 새 코드와 함께 12번 돌릴 때 36.0 s, 20.3 s.
  - 그래서 사례 하나는 두세 세션을 합쳐도 대략 30~60 s로, 한도에 여유가 있다. 모두 통과했다.

## gate 출력
```
[gate] Compiled sources: 1536 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 581 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
test result: ok. 512 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 252.78s
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
- 첫 두 gate는 떨어졌고, 고친 뒤 PASS였다.
  - `FAIL [toolchain]`: 그 셸에서 `env.ps1`을 먼저 돌리지 않았다.
  - `FAIL [format]`: `shipped.rs`가 rustfmt 형식이 아니었다. rustfmt로 고쳤다.

## 계약과 다른 점, 남은 것
- **계약 표면은 바뀌지 않았다.** 시험 이름만 바뀌었다(하나가 아홉이 됨).
- **남은 것: 제품 기한 꼴.** 위의 1/108이 그것이다. 시험 쪽에서 창을 넓히면 적합성이 판정하는 것이 바뀐다.
- **비용.**
  - 혼자 도는 사례가 하나에서 아홉이 되어, 사례마다 작업자를 띄우고 설치 자리를 만든다.
  - 쉬는 PC에서 아홉의 합은 약 45 s다. 옛 한 사례는 약 36~38 s였다.
  - 이 45 s는 `hbs.exe` 복사를 빼기 전에 잰 것이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 팩마다 나눈 것을 받아 달라. 남은 제품 기한 꼴을 어떻게 다룰지도 정해 달라. 예: 혼자 도는 사례의 우선순위를 올릴지 소유자에게 물을지.
2. 범위 밖 문서를 고쳐 달라: `docs/process/handover.md` 252행에 옛 시험 이름이 있다. 코드 지도(`code-map/io.md`)는 폴더 단위로 적혀 있어 고칠 것이 없다.

REPORT LOAD-7 7f4bf982004bcb0822d36478f29d5e8859ee7aaa gate=PASS
