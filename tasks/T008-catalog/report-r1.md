# T008 r1 보고
- Instruction-Rev: 6
- task: T008-catalog | round: 1 | status: done
- branch: task/T008-catalog | commit: eec2df2c93b9f2c5adc5ffdcecafaa500620da99 | gate: PASS

## 변경 요약

- `hbs_catalog`에 메모리 입력을 소유하는 불변 Catalog, 3개 버전 식별자, 필드별 제공·검증 상태와 HC 근거를 구현했다.
- 이름·alias 정확 조회를 없음/유일/모호로 구분하고 후보와 원래 철자를 보존한다. 부분 검색은 입력 순서로 모든 일치 위치를 Unicode scalar 단위로 반환한다.
- 원문 KB 본문·출처와 완독/부분/모름을 분리했다. 명령 분류·시간·키 값 타입·버전 호환성은 추론하지 않는다.
- 접점 설명 `docs/interfaces/hbs_catalog.md`, 테스트 전용 재사용 fixture, 공개 API 계약 테스트 11개, 생성 입력/긴 입력 테스트 2개, fixture 공개 경로 차단 doctest를 추가했다.
- 수정한 11개 경로는 전부 지시서 범위 안이다. 커밋 뒤 dev-a 작업 트리는 깨끗하다.

## 수용 기준별 근거

테스트 경로: `crates/hbs_catalog/tests/contract.rs`, `tests/properties.rs`. 아래 근거는 gate에서 모두 통과했다.

| 기준 | 근거 |
|---|---|
| 1 | `snapshot_owns_input_and_versions_without_inventing_compatibility`: 원본 입력을 바꿔도 스냅샷 불변. Catalog는 소유값과 공유 참조만 제공한다. 파일·프로세스·네트워크 사용 없음. |
| 2 | 같은 테스트에서 runner/catalog의 서로 다른 문자열, 미제공 KB 버전, HC-158 근거를 확인. 버전 일치 판정 API 없음. |
| 3 | `every_field_preserves_known_missing_and_unverified_separately`: alias·키·lifecycle 세 필드·effect·분류·KB 각각 세 상태와 값 보존 확인. UnverifiedBasis의 여러 HC ID 조회 확인. |
| 4 | 같은 테스트와 `no_semantic_inference_or_metadata_normalization`: 빈 키 목록과 미제공 키 구별. |
| 5 | `no_semantic_inference_or_metadata_normalization`: FakeRoleX, FakeFamily가, FakeEffect🧪X 원문 보존. |
| 6 | `lookup_preserves_original_name_alias_and_evidence`: Wait/wait/WAIT 및 WaitTime/waittime/wAiTtImE 6개, 원래 이름·alias·근거 확인. 문서 02 §1 L18·L29. |
| 7 | `collisions_return_every_record_without_choosing_a_winner`: 이름 대소문자 충돌과 alias→이름 충돌의 모든 후보, 한 명령 내 중복 일치, 없음 구별. |
| 8 | `ascii_policy_does_not_fold_non_ascii_or_normalize_unicode`: HC-188, Ä/ä·É/é 구별, 결합 문자 비정규화, 한글·BMP 밖 문자 보존. |
| 9 | `no_semantic_inference_or_metadata_normalization`: ExpectCanRx, SendCanMsgOnce, WaitForFake 분류는 NotProvided(의미 미확정). 문서 03 §3 L51, HC-154·HC-059. |
| 10 | 같은 테스트: FakeKeyZ/fakeKeyA/FakeKeyZ의 순서·철자·중복 보존. HC-159. |
| 11 | 공개 표면은 키 목록·원문 KB만 제공하며 값 타입·단위·조건부 입력 API가 없다. 접점 문서 1·2·5절에 금지 가정을 명시. |
| 12 | `kb_body_sources_and_completion_are_independent`: 한글·BMP 밖 문자·CRLF 본문의 바이트 일치, 원문 id·출처. HC-012·HC-161. |
| 13 | 같은 테스트: Complete/Partial/NotProvided 세 상태 및 완독 여부의 별도 미검증 상태. |
| 14 | `search_reports_all_overlaps_in_scalar_positions_and_input_order`: 한글·BMP 밖 alias에서 7..10, 9..12의 겹친 일치. 생성 입력 oracle도 모든 위치를 비교. |
| 15 | 같은 테스트: 입력 명령→이름→alias→시작 위치 순서, 반복 검색의 동일성, 빈 검색 질의는 빈 결과. 정확 조회의 명시적인 빈 이름은 별도 계약 테스트. |
| 16 | `docs/interfaces/hbs_catalog.md` 1~5절: 보장별 이번/다음 작업, 공개 표면, 설계 이유, 공급자 책임, HC 가정·미정, 호출자가 가정하면 안 되는 것. |
| 17 | `fixtures/catalog.rs`의 `snapshot()`을 contract integration test에서 직접 포함해 공개 API로 사용. 재사용 경로·방법은 접점 문서 6절. 미제공/미확정과 부분 KB 포함. |
| 18 | `empty_snapshot_has_no_fallback_and_empty_names_are_preserved`, `fixture_versions_are_explicitly_fake`, compile-fail doctest. src에 명령 데이터 없음. release rlib에서도 fixture 표시 문자열 7종 부재를 확인. |
| 19 | `arbitrary_unicode_matches_scalar_oracle`: seed 8008, 256회, 임의 scalar·제어 문자·한글·BMP 밖 입력과 양성 질의들을 독립 scalar-vector oracle로 비교. `long_unicode_and_control_inputs_are_not_truncated`: 100,006자 이름·긴 alias·긴 미일치 질의. |
| 20 | gate R1·의존 방향·라이선스·경로 PASS. `cargo tree --locked -p hbs_catalog -e normal` 출력은 hbs_catalog 자체뿐이다. |
| 21 | 아래 release 측정 원문과 방법. 시간 임계값 테스트는 없음. |

추가: `shared_fixture_rejects_private_looking_values`가 fixture 소스의 COM 번호·IPv4·사용자 경로 형태를 거부한다(FX-5). 거부 동작은 명백한 가짜 probe로 확인한다.

### release 성능 측정

명령: `cargo run --release --locked -p hbs_catalog --example measure_catalog`.
Rust 1.98.1 MSVC release, 메모리에서 가짜 명령 2,000개와 alias 2,000개를 구성한다. 명령 이름은 FakeCommand0000~1999, alias에는 가짜 접두사·한글·BMP 밖 문자를 쓴다. 생성과 warmup은 제외하고 질의 비교·결과 할당·해제는 포함한다. `Instant`와 `black_box`를 쓰며 각 workload 5회 묶음이다. 선택 검색은 번갈아 이름/alias에서 각 10개 명령을 반환하고 전체 검색은 2,000개 명령·4,000개 이름을 반환한다.

| workload | 반복/묶음 | 관측 μs/질의 범위 |
|---|---:|---:|
| 이름 정확 조회 hit | 100,000 | 0.189~0.212 |
| 이름 정확 조회 miss | 100,000 | 0.036~0.041 |
| 부분 검색, 후보 10개 | 2,000 | 100.395~113.540 |
| 부분 검색, 후보 2,000개 | 200 | 406.384~784.308 |

이 가짜 크기에서는 1ms 미만이지만 일반 성능 보장이 아니다. 문자열 길이·중복 일치·반환량에 따라 비용이 커지므로 모델/UI는 실제 자료와 PF-3을 기준으로 실행 위치를 정해야 한다.

```text
commands=2000 aliases=2000; construction and warmup excluded; query result allocation/drop included
lookup_name_hit sample=1 iterations=100000 total_ms=19.745 us_per_query=0.197
lookup_name_hit sample=2 iterations=100000 total_ms=21.190 us_per_query=0.212
lookup_name_hit sample=3 iterations=100000 total_ms=19.589 us_per_query=0.196
lookup_name_hit sample=4 iterations=100000 total_ms=18.988 us_per_query=0.190
lookup_name_hit sample=5 iterations=100000 total_ms=18.942 us_per_query=0.189
lookup_name_miss sample=1 iterations=100000 total_ms=4.093 us_per_query=0.041
lookup_name_miss sample=2 iterations=100000 total_ms=3.643 us_per_query=0.036
lookup_name_miss sample=3 iterations=100000 total_ms=3.734 us_per_query=0.037
lookup_name_miss sample=4 iterations=100000 total_ms=3.707 us_per_query=0.037
lookup_name_miss sample=5 iterations=100000 total_ms=4.003 us_per_query=0.040
search_selective sample=1 iterations=2000 total_ms=219.440 us_per_query=109.720
search_selective sample=2 iterations=2000 total_ms=227.080 us_per_query=113.540
search_selective sample=3 iterations=2000 total_ms=208.676 us_per_query=104.338
search_selective sample=4 iterations=2000 total_ms=206.709 us_per_query=103.355
search_selective sample=5 iterations=2000 total_ms=200.790 us_per_query=100.395
search_all sample=1 iterations=200 total_ms=156.862 us_per_query=784.308
search_all sample=2 iterations=200 total_ms=154.998 us_per_query=774.992
search_all sample=3 iterations=200 total_ms=144.575 us_per_query=722.875
search_all sample=4 iterations=200 total_ms=108.527 us_per_query=542.634
search_all sample=5 iterations=200 total_ms=81.277 us_per_query=406.384
```

## 설계 결정과 이유

1. 공개 입력 DTO와 private Catalog 소유 저장소를 나눴다. 호출자가 간단히 값을 구성하고 스냅샷은 변경할 수 없다. 새 지식은 새 Catalog로 만든다.
2. `Knowledge<T>`의 존재 여부와 `Evidence`를 분리해 제공된 빈 값·미제공·미검증이 섞이지 않는다. 미검증 근거는 적어도 HC ID 하나를 요구한다. Known/Confirmed는 공급자의 명시적 확인 주장으로, 모듈이 검증 상태를 자동 승격하지 않는다.
3. 이름·alias는 원문과 비교용 ASCII 문자열을 분리한다. 정확 조회는 BTreeMap, 부분 검색은 scalar 경계 순회로 결정적이다. 후보와 각 이름의 근거, HC-188 비교 근거를 결과에 함께 제공한다.
4. lifecycle/effect는 opaque 문자열이다. 분류는 전달된 내부 의미와 Other 원문만 담는다. 데이터가 없으면 의미는 미확정이며 접두사에서 추론하지 않는다.
5. KB 원문과 완독 상태는 별도다. 이어 읽기 토큰·JSON·파일 경로는 이 모듈에 넣지 않았다. 단위·형식·Action/Expect 조합을 본문에서 추출하지 않는다.
6. fixture는 라이브러리 모듈/feature에 넣지 않고 `#![cfg(test)]` 소스를 소비 테스트가 포함하게 했다. release 제품에 내장 목록을 배포하지 않으면서 다른 작업이 같은 fixture를 재사용한다.

## gate 출력

최종 실행은 위 커밋과 같은 staged 내용에서 수행했고 exit 0이다. 마지막 출력 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d1229ea7683440229dab45edf369a361.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 발생하고 해결한 실패 부분 원문:

```text
error: a `Vec` of `Range` that is only one element
  --> crates\hbs_catalog\tests\properties.rs:64:58
   |
64 |                 exact.push((index, source, name.clone(), vec![0..chars.len()]));
   |                                                          ^^^^^^^^^^^^^^^^^^^^
error: could not compile `hbs_catalog` (test "properties") due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

단일 Range의 목록임을 `std::iter::once(...).collect()`로 명확히 했다. lint 억제 없음.

```text
error: linking with `link.exe` failed: exit code: 1104
  = note: LINK : fatal error LNK1104: 'D:\hbstudio-wt\dev-a\target\debug\examples\measure.exe' 파일을 열 수 없습니다.
error: could not compile `hbs_doc` (example "measure") due to 1 previous error
[gate] FAIL [tests]: cargo failed (exit 101)
```

두 crate의 example `measure` 출력명 충돌이었다. 자기 example만 `measure_catalog.rs`로 변경해 해결했다. 기존 hbs_doc이나 tools는 수정하지 않았다.

## 접점

- 제안: 접점 5 명령 지식, 설명 문서 `docs/interfaces/hbs_catalog.md`.
- 공개 핵심: `Catalog`, `Versions`, `Command`, `Knowledge<T>`, `KnowledgeStatus`, `Evidence`, `UnverifiedBasis`, `ContractId`, `Lifecycle`, `CommandKind`, `KbCard`, `Coverage`, `Lookup`, `CommandMatch`, `NameMatch`, `NameSource`, `MatchLocation`.
- 입력: 이미 해석된 메모리 값. 출력: 불변 명령·버전 참조, 정확 조회 Missing/Unique/Ambiguous, 모든 부분 일치와 scalar 위치.
- fixture: `crates/hbs_catalog/fixtures/catalog.rs`의 `snapshot()`. 다른 crate의 integration test에서는 `#[path = "../../hbs_catalog/fixtures/catalog.rs"] mod catalog_fixture;`로 포함한다. 제품 모듈에서는 제공되지 않는다.
- 확정된 다른 접점 변경 없음. 후속 hbs_hilbench 공급 규약·JSON 경계·HC 전달 책임은 접점 문서 4절에 정리했다.

## 지시서와 다른 점, 남은 것

- 기능 범위 변경 없음. 필독 목록은 AGENTS Instruction-Rev 5를 적었지만 지정된 기준 커밋의 실제 파일과 brief 머리는 Rev 6이므로 Rev 6으로 작업했다. 화면/창 읽기나 데스크톱 입력 도구는 사용하지 않았다.
- 실제 hilbench 조회/JSON 해석/KB 이어 읽기/목적 검색/Expect 추출/버전 호환 판정은 지시서의 범위 밖이며 구현하지 않았다.
- release 라이브러리 빌드와 일반 의존 tree를 추가 확인했다. 제품 공개 표면의 fixture 부재는 doctest, 바이너리 부재는 src 모듈 분리와 release rlib의 7개 fixture 식별 문자열 검색으로 확인했다.
- 실제 API·HW 결과로 확인된 기능은 없다. 제공되는 가정 근거는 계속 연동 미검증이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 dev 의존 `proptest = =1.12.0`, `default-features = false`, `features = ["std"]`만 추가했다. 라이선스 MIT OR Apache-2.0, gate 확인.
- Cargo.lock 변경은 hbs_catalog 항목에 proptest 의존 3줄을 추가한 것뿐이다. 새 패키지·버전 변경 없음. 일반 의존 0개.
- 외부 소스 코드를 가져오지 않았다. GPUI/Zed 소스를 열거나 사용하지 않았다.

## "연동 미검증"으로 둔 가정

| HC | 내용·이유 | 미정·틀렸을 때 영향 |
|---|---|---|
| HC-154 | 외부에서 명령 분류를 받을 통로. 실행 계획 소비에 필요. | 필드·매핑 미정. 공급되지 않으면 분류 미확정. |
| HC-158 | 실행기·catalog·KB 버전 각각 입력. 식별을 위해 필요. | 위치·호환 의미 미정. 누락은 제공 안 됨. |
| HC-159 | 명령·alias·키·lifecycle·effect를 전달. 조회와 소비자의 후보 표시를 위해 필요. | wire 타입·role/effect 집합 미정. raw 문자열 보존, 해석 계층이 읽지 못하면 오류/미제공. |
| HC-161 | 본문과 완독/부분 관찰을 전달. 일부를 전체로 오인하지 않기 위해 필요. | continuation 인자·본문 형식 미정. 완독 모름과 일부로 남김. |
| HC-157·160·162 | 이 모듈이 직접 해석·일반화하지 않는다. 외부 공급자가 썼다면 Evidence에 전달할 수 있다. | capability 지원 추정·CLI/MCP 동등화·KB id 합성 없음. |
| HC-188 (등록 제안) | 매니저 결정: 명령 이름·alias의 ASCII A~Z만 대소문자를 무시하고 그 밖의 scalar는 그대로 비교한다. Unicode 동등성 근거가 없어서 비교 범위를 명시해야 한다. | 실제 Unicode 비교·정규화 규칙 미정. 다르면 비ASCII 조회의 Missing/모호 후보·검색 범위를 바꾸어야 한다. 코드는 결과와 Catalog::matching_evidence에 HC-188을 노출한다. |

HC-188 외에 새 hilbench 동작 가정은 추가하지 않았다. 검색 순서·빈 질의 처리·문자 위치 단위는 Studio 접점 정책이며 hilbench 동작을 주장하지 않는다.

## 매니저에게 요청

- 접점 5 제안의 리뷰·병합 후 등록부 상태를 확정해 달라.
- 지시서의 결정대로 HC-188을 가정 대장에 등록해 달라. 위 표에 내용·이유·미정·영향을 적었다.
- 새 의존성이나 범위 밖 수정 요청 없음.

## 사용자 지시

> [dev-a] T008 r1: D:\hbstudio-wt\coord\tasks\T008-catalog\brief.md를 읽고 수행

