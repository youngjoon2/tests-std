# T078 r1 보고
- Instruction-Rev: 12
- task: T078-classification-contract | round: 1 | status: done
- branch: task/T078-classification-contract | commit: cf661db2e19e0ac387303c5b3373705e171fbe18 | gate: PASS

## 변경 요약

- P11 capability를 확인한 스냅샷 생성에서만 명령의 분류·대기 성격·역할·증거 종류를 읽는다. 제공 값은 HC-226과 해당 키의 HC-227~HC-230을 포함한 미검증 근거를 가진다.
- `KnowledgeSnapshot::new`를 `Result<Self, Error>`로 바꾸고 기존 생성자를 대체했다. 형태 오류가 있으면 원소 위치·발췌와 catalog 조회 당시 진단을 반환한다. T074 공급의 호출 한 곳에서 catalog 불러오기 실패로 연결한다.
- 대역 `classified` 시나리오, 수기로 작성한 가짜 명령 아홉 개와 데이터 행 17개의 견본 CSV, 독립 계약 시험을 추가했다.
- 접점 7의 12절, 대역 README의 행별 표와 사용자 점검 절차, 클라이언트 fixture 설명을 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `capability_absence_ignores_even_malformed_semantics_and_does_not_infer`, 기존 대역 `normal_snapshot_exposes_unverified_values_absence_and_alias_collisions`. 정상 대역의 네 필드 모두 미제공을 단정한다. 형태 오류 표의 모든 바이트도 capability 없이 성공하는지 대조한다. |
| 2 | `known_values_map_independently_with_route_and_p11_evidence`, `classified_snapshot_supplies_only_fake_p11_semantics_and_other_queries_stay_normal`. 네 내부 값·미검증 상태·HC-226/해당 키 근거, `KnowledgeSnapshot::new` → `catalog()` 경로를 검증한다. |
| 3 | `unsupported_capability_preserves_raw_value_without_capabilities_error` (schema 2·1.0·1e0·문자열·누락·null·겹친/escape schema 포함), `unknown_case_empty_and_unicode_values_are_preserved_without_normalization`, `missing_undetermined_empty_roles_and_empty_timeout_remain_distinct`. |
| 4 | `every_malformed_field_rejects_whole_snapshot_with_element_and_original_diagnostics`의 25개 형태 오류 사례. stdout의 512바이트 접두사 밖 두 번째 원소를 사용해 index·원소 발췌·stderr·exit를 단정한다. 모델 `classification_shape_failure_is_catalog_failure_and_clears_supplied_knowledge`는 기존 공급 지식이 있던 재조회에서 Failed/catalog, 원문 진단, 지식 제거와 재전송 없음을 검증한다. |
| 5 | 실제 복사한 대역을 공개 Request로 실행하는 `classified_snapshot_supplies_only_fake_p11_semantics_and_other_queries_stay_normal`. capability와 대역 표시, 아홉 명령의 네 필드, KB 셋의 정상 유지 확인. |
| 6 | `crates/hbs_hilbench_double/README.md`의 P11 표는 CSV 물리적 줄 3~35를 한 행씩 대응한다. 각 행 앞에 문서 03 절·줄 주석이 있다. 계획 계산은 이 패키지에서 시험하지 않았다. |
| 7 | gate의 의존·구조 검사. 대역 일반 응답은 수기 `fixtures/classified.json`을 사용하고 클라이언트 타입·코드·fixture를 참조하지 않는다. |
| 8 | `docs/interfaces/hbs_hilbench.md` 12절. capability, 키별 이동, 생성자/읽기 표면, 오류, 미검증, 기존 설치본의 결과 유지, 가정 금지를 설명한다. 앞 작업의 1~11절은 그대로 두었다. |
| 9 | 아래 사용자 점검 순서. K와 조립 2차 병합 후에 실행한다. |
| 10 | 아래 gate 최종 PASS. 커밋된 모든 변경은 수정 가능 경로 안이며 매니페스트·lock 변경 없음. |

## 설계 결정과 이유

1. capabilities를 모르는 catalog 조회는 HC-199의 기본 필드만 해석한다. 원소 JSON과 작은 조회 진단을 내부 보관하고 스냅샷 생성에서 P11을 검증한다. capability가 없거나 지원 schema가 아니면 P11 값을 읽지 않는다.
2. `CatalogReply.commands` 공개 필드를 `commands() -> &[Command]` 읽기 전용 메서드로 대체했다. 지연 해석용 원소 원문과 명령 목록이 외부 수정으로 어긋날 수 없게 했다. 기존 호출부를 모두 옮겼고 호환 생성자·중복 구현은 남기지 않았다.
3. 원문 보관량은 응답 길이에 비례한다. 기존 캡처 상한을 유지하고 스냅샷 생성 후 원문은 해제한다. 오류는 해당 원소와 원래 stdout/stderr 발췌·종료 관측값을 보존하며 부분 성공을 반환하지 않는다.
4. 모르는 글자는 Other, undetermined와 키 없음은 미제공, 빈 역할 목록은 제공된 빈 목록이다. complete는 boolean 형태만 확인하고 전달하거나 계산하지 않는다. timeout_param은 conditional일 때만 읽고 빈 문자열·Unicode·공백을 보존한다.
5. 네 필드는 독립적으로 옮긴다. 이름·alias·Params 키·lifecycle·effect·KB 또는 다른 의미 필드에서 보완하지 않는다. 기존 이름/메타데이터의 catalog 근거와 네 의미 필드의 P11 근거를 구분한다.

## gate 출력

실행 명령은 `.\ops\env.ps1`로 환경 확인 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T078-classification-contract\brief.md`다. cargo 병렬 실행은 없었고 gate 밖 직접 cargo 검증은 하지 않았다. 첫 실행의 새 시험 서식 오류는 수정했다.

### 첫 실행 실패 출력

```text
[gate] START inputs
> git merge-base --is-ancestor ba6351cc809b921c05d0010b41dc5afcdf865e8e HEAD
> git merge-base --is-ancestor ba6351cc809b921c05d0010b41dc5afcdf865e8e HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T078-classification-contract\brief.md; change-base=ba6351cc809b921c05d0010b41dc5afcdf865e8e
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-a
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
Diff in \\?\D:\hbstudio-wt\dev-a\crates\hbs_project\src\knowledge\tests.rs:146:
     t.success(false);
     assert!(t.snapshot().loaded.is_some());
     t.reload().unwrap();
-    t.queries.respond(include_bytes!("../../../hbs_hilbench/fixtures/classification-capabilities.json"));
+    t.queries.respond(include_bytes!(
+        "../../../hbs_hilbench/fixtures/classification-capabilities.json"
+    ));
     t.cx.run_until_parked();
-    t.queries.respond(include_bytes!("../../../hbs_hilbench/fixtures/classification-invalid.json"));
+    t.queries.respond(include_bytes!(
+        "../../../hbs_hilbench/fixtures/classification-invalid.json"
+    ));
     t.cx.run_until_parked();
     // The base catalog query succeeds; P11 validation waits for snapshot creation.
-    assert_eq!(t.queries.calls().last().unwrap().1, KnowledgeQuery::KbStatus);
+    assert_eq!(
+        t.queries.calls().last().unwrap().1,
+        KnowledgeQuery::KbStatus
+    );
     t.queries.succeed(false);
     t.cx.run_until_parked();
     let snapshot = t.snapshot();
Diff in \\?\D:\hbstudio-wt\dev-a\crates\hbs_project\src\knowledge\tests.rs:160:
     let failure = snapshot.failure.unwrap();
     assert_eq!(failure.query, KnowledgeQuery::Catalog);
     let error = failure.error.as_ref().unwrap();
-    let hbs_hilbench::ErrorKind::Shape { path, problem, excerpt } = &error.kind else { panic!() };
+    let hbs_hilbench::ErrorKind::Shape {
+        path,
+        problem,
+        excerpt,
+    } = &error.kind
+    else {
+        panic!()
+    };
     assert_eq!(path, "$.commands[1].wait.timeout_param");
     assert_eq!(*problem, hbs_hilbench::ShapeProblem::Null);
-    assert!(std::str::from_utf8(&excerpt.bytes).unwrap().contains("FakeInvalid"));
+    assert!(
+        std::str::from_utf8(&excerpt.bytes)
+            .unwrap()
+            .contains("FakeInvalid")
+    );
     assert!(failure.description.contains("FakeInvalid"));
     assert!(failure.description.contains("FAKE diagnostic stderr"));
     assert!(error.diagnostics.stdout.is_some());
[gate] FAIL [format]: cargo failed (exit 1)
```

### 최종 실행 마지막 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_project

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_script

running 1 test
test crates\hbs_script\src\lib.rs - (line 4) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

all doctests ran in 0.87s; merged doctests compilation took 0.41s
   Doc-tests hbs_shell

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_ui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_diagram

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_explorer

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_knowledge

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_settings

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_source

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-001ffea28135414f8420f4b0d5ff0d06.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 7: `KnowledgeSnapshot::new(...) -> Result<Self, Error>`, `CatalogReply::commands() -> &[Command]`, capability가 허용할 때 생성 결과 `catalog()`의 네 의미 필드. 문서 12절에 기재했다.
- 모델 접점/공급 상태의 공개 표면은 그대로다. 기존 `KnowledgeFailure`에 catalog 오류를 잇는 한 곳만 바꿨다.
- 클라이언트 공용 응답: `crates/hbs_hilbench/fixtures/classification-capabilities.json`, `classification-invalid.json`. 대역 전용 자료: `crates/hbs_hilbench_double/fixtures/classified.json`, `classified.csv`.

## 지시서와 다른 점, 남은 것

범위·의존성·wire 계약 변경 없음. 화면은 열거나 읽지 않았고 데스크톱 입력도 합성하지 않았다. 실제 hilbench·장비·실제 AI 에이전트를 찾거나 실행하지 않았다.

사용자 점검 필요: **K와 조립 2차가 병합된 뒤** 다음 순서로 확인한다.

1. 빌드된 `target/debug/hbs_hilbench_double.exe`를 자기 target 아래 `hbs_hilbench_double-classified.exe`로 복사한다.
2. 앱의 설정 1(힐벤치 실행 파일 경로)에 그 사본의 절대 경로를 넣는다. 대역 전용 설정이나 인자를 추가하지 않는다.
3. `crates/hbs_hilbench_double/fixtures/classified.csv`를 연다. 명령 지식 공급이 완료되고 대역 classified·연동 미검증이 표시되는지 본다.
4. 슬롯 화면에서 TC 1의 Sequence 1=공유 300ms, 2=Expect-only 300ms, 3=최소 5ms, 4=추가 공유 대기 없음, 5=직접 50/cycle 100, 6=직접 100/cycle 0, 7=직접 WindowTime 25, 8=조건 상한 200과 cycle 75 및 실제 충족 시점 미확인을 구분하는지 본다. 이는 문서 03 §1·§3에서 정한 가짜 계획 기대값이며 실측 검증이 아니다.
5. 다이어그램에서 FakeReceive는 수신 구간, FakeCapture는 상태 확보 지점, FakeStored는 저장 결과 연결로 보이는지 본다(문서 03 §2 L36·§4 L55~L59). FakeStart/FakeStop의 구체 자원 연결, FakeUnclassified의 분류는 미확정으로 남아야 한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 허용된 기존 의존성과 접점만 사용했다. 외부 코드 복사, 툴체인 설치·삭제, 새 환경 변수·설정·fallback·실제 연동 실행 없음.

## "연동 미검증"으로 둔 가정

P11과 HC-226~HC-230, catalog 기본 조회 HC-196~HC-199·HC-204 및 기존 근거를 미검증으로 유지한다. 대역 통과는 실제 설치본의 계약 수용이나 명령별 분류를 증명하지 않는다. HC-151~HC-153의 계획 가정, HC-213·HC-214의 조건 대기 공급/값 의미, 역할 완전함과 명령별 예외의 한계도 남는다. 새 가정 행 제안은 없다.

## 매니저에게 요청

접점 7의 생성자 반환형과 CatalogReply 읽기 표면 변경을 검토·병합해 주기 바란다. 사용자 시각 점검은 K와 조립 2차 병합 뒤 위 절차로 진행한다. 추가 의존성·범위 확대 요청이나 차단 사항 없음.

## 사용자 지시

> [dev-a] T078 r1: D:\hbstudio-wt\coord\tasks\T078-classification-contract\brief.md를 읽고 수행
