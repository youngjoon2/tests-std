# T072 r1 보고
- Instruction-Rev: 11
- task: T072-script-format | round: 1 | status: done
- branch: task/T072-script-format | commit: e8173b11b07418fff09eb24a01561e4ea0147c1a | gate: PASS

## 변경 요약

- 새 순수 모듈 `hbs_script`: UTF-8 저작 원천 무손실 해석/직렬화, 문자열만 옮기는 CSV 생성, 물리 줄 양방향 대응표와 WindowTime 출처.
- 접점 명세 `docs/interfaces/hbs_script.md`: 어휘, 인용, raw, 오류 회복, 생성, 가져오기 규칙, 산출물 변경 감지, 파일 이름, 시간 의미의 가정.
- workspace member 한 줄, gate 순수 계층/허용 의존 표, hbs_script lock 항목만 추가. 다른 패키지는 변경하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `cargo tree --locked -p hbs_script -e normal --depth 1` 아래 출력. 일반 의존 hbs_doc 하나 |
| 2 | 아래 gate 변경 줄과 hbs_catalog/hbs_plan 임시 의존 실패 출력. test-gate 통과 |
| 3 | `src`를 읽고 `std::fs/process/net/env`, 스레드·프로세스 생성·소켓 호출 검색: 없음. 경로 함수는 Path의 어휘 연산만 한다 |
| 4 | `arbitrary_utf8_is_lossless_and_safe`, `lossless_fixture_has_explicit_byte_properties`: 임의 UTF-8, BOM, CRLF/LF/CR 혼합, 끝 EOL 없음, 탭, 한글·BMP 밖 문자·깨진 줄 |
| 5 | `invalid_utf8_exposes_exact_valid_prefix`: 잘못된 바이트/잘린 UTF-8의 valid_up_to와 error_len |
| 6 | `all_invalid_lines_remain_and_block_generation_together`, `lexical_errors_have_character_columns_not_byte_or_utf16_columns`, `malformed_lexemes_and_parent_recovery_are_explicit`: 요구한 여섯 오류, 원문, scalar 열, UTF-8 오프셋, 잘못된 부모 회복 |
| 7 | `example_bytes_cells_and_both_map_directions`: 손으로 쓴 예시 CSV 바이트와 hbs_doc의 셀. 300/300/300/100 |
| 8 | `per_row_windows_match_reference_csv`: 손으로 쓴 기준 CSV 바이트·여섯 셀. 100/300/1000/100 |
| 9 | `literal_cells_and_absent_vs_explicit_empty_window`: 부재와 @""와 slot window "" 구별, 빈 셀을 0으로 바꾸지 않음 |
| 10 | 위 시험 및 `quote_syntax_preserves_all_special_characters`: 01, -, 문서 02 §2 command 인용, 빈 Params, 한글·파이프·쉼표·따옴표·둘레 공백 |
| 11 | `arbitrary_cells_roundtrip_or_travel_verbatim_as_raw`, `single_line_cells_always_decode_without_loss`: 임의 여섯 셀. 제한인 CR/LF와 빈 Command는 raw. `unsupported_multiline_and_empty_command_rows_travel_as_raw`도 확인 |
| 12 | `arbitrary_utf8_is_lossless_and_safe`, `arbitrary_cells_roundtrip_or_travel_verbatim_as_raw`: 같은 문서 두 번 생성의 바이트/대응표 또는 오류 동일 |
| 13 | `all_invalid_lines_remain_and_block_generation_together`: 모든 진단만 반환, 부분 CSV 없음 |
| 14 | `raw_preserves_bad_csv_bytes_and_has_a_distinct_map_entry`, `raw_arbitrary_utf8_and_maps_preserve_each_physical_line`: 손상 CSV와 raw 바이트·CRLF·끝 EOL 없음 보존. hbs_doc이 손상 행으로 읽음 |
| 15 | `repeated_and_descending_blocks_keep_file_order_and_command_independence`: 반복 tc/slot, 내림차순과 파일 순서 |
| 16 | 위 시험과 두 예시 시험. Wait/waitTIME/Unknown/Fake에 같은 생성 규칙. 제품 생성 코드는 명령 이름을 비교하지 않음 |
| 17 | `example_bytes_cells_and_both_map_directions`, `blanks_comments_and_bom_only_source_have_defined_output`, raw 시험: 헤더·행·주석·빈 줄·raw와 양방향 위치 |
| 18 | 예시/행별 창/빈 창 시험: Row/Slot(정확한 slot 줄)/Empty. 명시적인 빈 값도 출처 유지 |
| 19 | 접점 문서 1~8절 및 `output_name_is_a_lexical_sibling_path` |
| 20 | 문서 3·7절, `INTEGRATION_ASSUMPTIONS`, `INTEGRATION_STATUS`, 아래 가정 제안 |
| 21 | 아래 시험 수·시간과 출처 항목 |
| 22 | gate PASS, test-gate PASS, 최종 변경 경로 13개 모두 허용 범위 |

## 설계 결정과 이유

- 0/2/4칸 들여쓰기. 숫자도 문자열이고 동일 블록을 반복할 수 있다. 원문 순서를 보존하기 위해 정렬·재그룹화를 하지 않는다.
- 큰따옴표 전체 값 인용과 `\"`, `\\`, `\t`, `\r`, `\n`. 일반 bare Params 안의 큰따옴표/역슬래시는 그대로라 문서 02 §2의 글자를 새 Params 문법 없이 옮긴다. 파이프·@ 접두부·앞뒤 공백은 전체 인용으로 모호함 없이 표현한다.
- 일반 셀의 CR/LF, 빈 Command만 raw가 필요하다. 나머지 모든 Unicode scalar 문자열은 표현한다. raw는 물리 줄 하나와 정확한 EOL을 인용한 payload다. 여러 줄 셀은 여러 raw로 보존한다. 단독 CR과 다음 LF가 합쳐지거나 끝 EOL 없는 raw 뒤에 다른 출력이 있으면 진단하며, 바이트를 고치지 않는다.
- 원문은 String 하나이고 구조와 진단은 파생이다. 줄마다 첫 문법 오류를 남기고 다음 물리 줄에서 계속하며 raw 경계 진단을 추가한다. 실패한 부모를 앞 블록으로 대체하지 않는다. 오류가 하나라도 있으면 생성하지 않는다.
- 생성은 UTF-8/BOM 없음/LF, canonical 헤더 첫 줄. 쉼표·따옴표 셀과 주석처럼 보일 수 있는 첫 셀만 CSV 인용하고 따옴표는 두 번 적는다. 주석과 빈 줄은 생성하며 헤더 뒤에 둔다. raw는 EOL까지 그대로다.
- 대응표는 물리 줄과 바이트 범위다. 원천 머리말은 출력이 없고, 구조 행에는 부모 줄과 WindowTime의 Row/Slot/Empty 출처를 둔다. raw의 의미나 창 출처를 추정하지 않는다.
- 생성 CSV 외부 변경은 직전 저장 원천에서 결정적으로 재생성한 전체 바이트와 디스크 CSV를 비교한다(F3 구현). 편집 중 원천을 비교 기준으로 쓰지 않는다. CSV에 해시·표시 주석을 더하지 않아 헤더 앞 주석에 대한 가정이 필요 없다. 파일 부재·IO 오류·기준 원천 오류·충돌은 일치로 처리하지 않는다.

## gate 출력

첫 제품 gate: PASS, 166.048초. 전체 809개 시험, harness가 보고한 소요 합 91.65초(컴파일·하네스 시작·도구 시간은 이 합에 포함하지 않음).

새 모듈: 계약 시험 15개 0.00초, 속성 시험 4개 0.31초, doc-test 1개 0.03초. 속성 시험은 각 256회, 고정 seed 0x7201, 총 1,024 사례. 표시 시간이 0.00초인 것은 하네스의 두 자리 반올림이다. 큰 입력·sleep·실제 hilbench·장비는 사용하지 않았다.

```text

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-b6b7bcf3b7494f299da62e5aad9bba64.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

test-gate 마지막 baseline의 정상 gate 출력:

```text

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-bf8925ac8f194d8095fcafc154188aac.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

### gate 모듈 표 변경

```powershell
$pure = @('hbs_doc', 'hbs_catalog', 'hbs_plan', 'hbs_debug', 'hbs_script')
# $allowed 내부에 추가:
hbs_script = @('hbs_doc')
```

기존 순수 모듈의 명시적 허용 목록에 hbs_script를 추가하지 않았다. 기존 IO/모델/뷰의 `$pure` 기반 허용 목록에는 계층 방향대로 들어간다. hbs_ui/hbs_shell의 기존 도메인 의존 금지는 유지된다.

### 금지 의존 주입

각각 새 모듈 매니페스트에 일반 의존 하나를 임시 추가하고 offline Cargo tree로 lock을 맞춘 뒤 전체 gate를 실행했다. 두 경우 모두 dependencies 단계의 의존 방향 오류로 거절되는 것을 확인하고 manifest/lock의 원래 바이트를 finally로 복구했다.

```text
[probe] PASS hbs_catalog; exit=1; seconds=112.285
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] FAIL [dependencies]: Dependency direction: hbs_script -> hbs_catalog is not allowed (overview section 5).
```

```text
[probe] PASS hbs_plan; exit=1; seconds=110.127
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] FAIL [dependencies]: Dependency direction: hbs_script -> hbs_plan is not allowed (overview section 5).
```

### test-gate 회귀

```text
test-gate exit=0 seconds=3,107.927
[test-gate] PASS missing-brief (exit=1)
[test-gate] PASS invalid-tree (exit=1)
[test-gate] PASS empty-protected-section (exit=1)
[test-gate] PASS gnu-host (exit=1)
[test-gate] PASS outside-path (exit=1)
[test-gate] PASS protected-path (exit=1)
[test-gate] PASS pure-external (exit=1)
[test-gate] PASS forbidden-license (exit=1)
[test-gate] PASS private-forbidden-license (exit=1)
[test-gate] PASS private-unlicensed (exit=1)
[test-gate] PASS private-allowed-license (exit=0)
[test-gate] PASS private-transitive-license (exit=1)
[test-gate] PASS production-unwrap (exit=1)
[test-gate] PASS crlf-source (exit=1)
[test-gate] PASS test-unwrap (exit=0)
[test-gate] PASS target-license-normal-unconditional (exit=1)
[test-gate] PASS target-license-normal-windows (exit=1)
[test-gate] PASS target-license-normal-macos (exit=0)
[test-gate] PASS target-license-build-unconditional (exit=1)
[test-gate] PASS target-license-build-windows (exit=1)
[test-gate] PASS target-license-build-macos (exit=0)
[test-gate] PASS target-license-dev-unconditional (exit=1)
[test-gate] PASS target-license-dev-windows (exit=1)
[test-gate] PASS target-license-dev-macos (exit=0)
[test-gate] PASS windows-forbidden-git-source (exit=1)
[test-gate] PASS baseline (exit=0)
[test-gate] PASS all 26 cases; original source and lock bytes restored
```

## 접점

- 새 접점 제안: `docs/interfaces/hbs_script.md`.
- 공개 코드: `crates/hbs_script/src/lib.rs`, `model.rs`, `generate.rs`; `quote_value`와 파일 이름 함수 포함.
- F2/F3 공유 fixture: `crates/hbs_script/src/fixtures.rs`의 SLOT_WINDOW, ROW_WINDOWS, RAW, ERRORS, LOSSLESS.
- hbs_doc 읽기 접점과 다른 패키지를 변경하지 않았다. 셀 이름은 hbs_doc에서 받으며 생성 후 셀 동일성은 hbs_doc으로 확인했다.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. 편집/undo/revision/행 ID/CSV 가져오기 구현은 F2, IO/저장/변경 감지/계획/검사/Wait 경고는 F3, 화면은 F4, AI는 F5에 남긴다. 가져오기와 외부 변경 감지는 명세만 작성했다.
- 원천의 헤더 앞 주석은 생성 CSV에서 canonical 헤더 바로 뒤에 온다. 데이터 행과의 전후 관계와 주석 순서를 보존한다. 생성 꼴을 결정하도록 위임된 범위이며 연동상의 헤더 앞 주석 가정을 피하기 위한 선택이다.
- 실제 hilbench로 CSV 인용/줄바꿈 해석을 확인하지 않았다. UI 작업은 없으므로 창 실행·읽기·입력 합성을 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

```text
hbs_script v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_script)
└── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_doc)
```

- 일반 의존 hbs_doc(워크스페이스), dev proptest =1.12.0, 기본 기능 없이 std만. 새 외부 패키지 없음.
- Cargo.lock은 hbs_script 0.1.0과 hbs_doc/proptest 의존 항목 8줄만 추가했다. Windows normal/build/dev 라이선스·출처 gate 통과.
- 외부에서 가져온 코드 없음. 저장소의 공개 계약과 승인된 문서를 기준으로 직접 작성했다.

## "연동 미검증"으로 둔 가정

- 기존 HC-146에 **hbs_script의 생성 CSV 인용·LF 출력도 적용 대상**으로 적을 것을 제안한다. 공개 `INTEGRATION_ASSUMPTIONS=["HC-146"]`와 `INTEGRATION_STATUS="연동 미검증"`, 생성 결과의 가정 목록으로 드러낸다. 문서 02 §2 L36의 예시는 인용의 일부만 보여 준다. hbs_doc에서 셀이 같다는 것과 hilbench가 같게 읽는다는 것을 구분한다.
- raw의 여러 줄 인용·혼합 EOL·단독 CR은 해석하지 않으며 HC-146의 미확정 범위다. 원문 바이트 보존을 hilbench 수용으로 표시하지 않는다.
- 슬롯 창 참고 표는 HC-151/152/153/154를 근거별로 표시했다. 코드가 시간 의미를 계산하지 않는다. 헤더 앞 주석 가정은 사용하지 않는다.

## 매니저에게 요청

- 새 접점의 리뷰·병합 후 접점 목록과 모듈 지도에 반영 요청(지시서상 매니저 담당).
- HC-146의 적용 대상에 생성 측 hbs_script를 추가 요청. 새로운 의존성·범위 확대 요청은 없다.

## 사용자 지시

> [dev-a] T072 r1: D:\hbstudio-wt\coord\tasks\T072-script-format\brief.md를 읽고 수행
