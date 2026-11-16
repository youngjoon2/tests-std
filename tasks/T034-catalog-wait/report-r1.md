# T034 r1 보고
- Instruction-Rev: 9
- task: T034-catalog-wait | round: 1 | status: done
- branch: task/T034-catalog-wait | commit: 32a89d707fc57ed9a7c830f6bfd62c8f8f3e640d | gate: PASS

## 변경 요약

- 접점 5에 `Command.wait_behavior: Knowledge<WaitBehavior>`를 추가했다. 직접 대기, 최대 대기 Params 키를 가진 조건 대기, 모르는 원문을 받는다.
- 공급하지 않은 대기 성격은 `NotProvided`다. 기존 분류·역할·증거·조회·검색 동작과 공급 경로를 변경하지 않았다.
- 새 계약 시험 6개와 T035에서 포함할 테스트 전용 fixture를 추가하고 접점 설명 문서에 HC-213·HC-214 및 현재 실연결의 한계를 명시했다.

## 수용 기준별 근거

1. **미제공 유지와 기존 경로 호환:** `suggestive_names_and_metadata_never_supply_wait_behavior`, `existing_fixtures_leave_wait_behavior_not_provided`. 기존 fixture와 시험의 기대값을 변경하지 않았다. `hbs_hilbench/src/wire.rs`의 `command_inner`는 `Command::new` 이후 기존 원문 항목만 대입하므로 새 필드는 미제공으로 남는다. 해당 공급 코드는 읽기 전용으로 확인했고, gate에서 기존 공급 경로 시험도 통과했다.
2. **값·상태·근거 유지:** `wait_variants_preserve_status_and_evidence_in_name_alias_lookup_and_search`. 세 갈래 각각의 확인됨, 단일 미검증 ID, 순서·중복이 있는 여러 ID를 이름·alias 정확 조회와 검색에서 확인한다. 미제공의 값·근거 없음은 기준 1 시험으로 확인한다.
3. **원문 보존:** `timeout_keys_and_unknown_wait_text_remain_byte_exact_without_key_validation`. 빈 문자열, 대소문자, 공백, 한글, BMP 밖 문자, 개행·제어 문자·결합 문자가 포함된 키와 모르는 갈래를 바이트로 비교한다. 허용 키 미제공·빈 목록·불일치·일치 입력 모두 보존한다.
4. **추론 금지:** `suggestive_names_and_metadata_never_supply_wait_behavior`에서 `WaitForCanSleep`, `Wait`, `WaitTime`, `WaitForFake`, `timeout` 및 lifecycle·effect·분류·KB 본문을 공급해도 대기 성격이 미제공이다. `supplied_wait_behavior_and_classification_never_repair_each_other`는 분류 미제공/Action/Expect/Wait/Other와 각 대기 갈래의 조합을 보존함을 확인한다.
5. **접점 문서:** `docs/interfaces/hbs_catalog.md` 2.3절에 갈래별 문서 근거·독립성·원문 보존·공급 예를 추가했다. 4·5절에 현재 응답의 정보 부재, HC-213·HC-214의 경계, 키 존재와 행 값·필수 여부를 동일시하면 안 되는 점을 명시했다.
6. **의존과 검증:** 일반 의존성 추가 없음. Cargo.toml과 Cargo.lock 변경 없음. gate의 도구 체인·형식·clippy·전체 시험·의존 방향·라이선스·경로 검사 PASS.

## 설계 결정과 이유

- 기존 `Knowledge`와 `Evidence`를 재사용했다. 새 상태 표현이나 승격 규칙 없이 값·상태·최소 한 개의 미검증 근거 보장을 그대로 적용한다.
- `WaitBehavior::Direct / Conditional { timeout_param: String } / Other(String)`로 통로만 추가했다. HC-213의 명령별 의미·키 공급과 HC-214의 행 값 해석을 구분한다.
- `CommandKind`를 바꾸지 않았다. 분류와 대기 성격이 맞지 않는 입력도 보존하고 판단은 T035에 남긴다.
- 키 이름은 빈 문자열도 입력 그대로 받는다. `allowed_params` 포함 여부를 검사하거나 보정하는 API를 추가하지 않았다. 호출자는 기존 목록과 그 상태·근거를 별도로 조회할 수 있다.
- 검색 결과가 기존 `Command`의 공유 참조이므로 검색 구현 변경 없이 새 항목을 동일하게 조회한다.
- fixture를 별도 `#![cfg(test)]` 소스로 두고 제품 모듈에서 포함하지 않았다. 제품 소스에 명령 이름을 내장하지 않았다.

## gate 출력

명령: `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T034-catalog-wait\brief.md`. 종료 코드 0. 실패 부분 없음. 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-258f79ed8bf648f9a535c003b3c5e3e2.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 제안: 기존 접점 5에 `WaitBehavior` 공개 타입과 `Command.wait_behavior` 필드 추가. `Command::new`의 시그니처와 기존 공개 타입·메서드는 그대로다.
- 기본값: `Knowledge::NotProvided`. 별도 setter, wire 형식, 시간 계산 API는 없다.
- 상대 작업용 fixture: `crates/hbs_catalog/fixtures/waits.rs`의 `snapshot()`. 알려진 직접 대기, 미제공, 여러 근거가 있는 조건 대기, 모르는 원문, 분류·허용 키 불일치의 가짜 명령 다섯 개다.
- `shared_wait_fixture_covers_states_variants_and_conflicting_inputs`가 fixture의 값과 이름·alias 조회 및 검색을 검증한다.
- 기존 소비자 소스와 시험을 수정하지 않았다. 이번 추가의 확정은 리뷰·병합 후다.

## 지시서와 다른 점, 남은 것

- 지시서와 다른 점 없음.
- T035의 계산과 hilbench 공급 매핑은 범위 밖이다. 현재 실제 연결의 대기 성격은 항상 미제공이며 조건 대기의 최대 시간은 미확정으로 남는다.
- 실제 hilbench·장비·AI 실행기를 구동하지 않았고 데스크톱 입력·창 열거·화면 읽기를 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 의존성과 lock 변경 없음. `hbs_catalog`의 일반 의존성은 0개다.
- 외부 코드 반입 없음. 기존 저장소의 `Knowledge`·fixture 패턴을 사용했다.

## "연동 미검증"으로 둔 가정

- HC-213: 대기 성격과 최대 대기 Params 키를 명령별로 기계 판독할 수 있다는 공급 가정. 현재 HC-196~HC-204 응답에 정보가 없어 실제로 채울 수 없다. 응답 필드·값 집합·목록 완전성·timeout 필수 범위·cycle 기여·timeout 도달 동작은 미정이다(Q-54).
- HC-214: 최대 대기 값의 양의 ASCII 정수 ms 해석 가정. 이 작업은 적용하지 않으며 T035 책임임을 문서와 타입 주석에 구분했다.
- 새 가정 행 제안 없음. 지시서가 지정한 기존 HC-213·HC-214를 처음부터 사용했다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T034 r1: D:\hbstudio-wt\coord\tasks\T034-catalog-wait\brief.md를 읽고 수행
