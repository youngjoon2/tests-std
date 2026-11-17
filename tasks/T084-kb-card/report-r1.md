# T084 r1 보고
- Instruction-Rev: 13
- task: T084-kb-card | round: 1 | status: done
- branch: task/T084-kb-card | commit: e9e0e6e5a9b6caf8088b74128538aea96e01f3db | gate: PASS

## 변경 요약

- KnowledgeSupply에 명시적 명령 카드 요청과 관찰 상태를 추가했다. 기존 세 공급 조회의 순서·해석·공개 서명은 유지했다.
- Unique의 원래 명령 이름으로 조회하며 본문·출처·coverage·이어 읽기 원문·요청/응답 ID·오류 종류/관측값을 그대로 전달한다.
- 공급과 카드는 하나의 실행 자리를 공유한다. 진행 중 조회는 끝까지 수행하고 대기 선택은 마지막 하나만 유지한다.
- 지식 Arc별 결과 재사용, 8건의 고정 보관 한도, 지식 변경 시 낡음과 폐기된 대기 요청의 사용 불가를 제공한다.
- 프로세스 없는 공유 fixture, 카드 시험 15개, 접점 2의 13.6절을 추가했다. 기존 지식 공급 시험 파일은 수정하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | gate paths: 허용된 6개 파일. KnowledgeQuery::ALL 및 기존 query 서명/공급 시험은 그대로. 접점 문서에서 13.6절을 제거한 바이트가 기준 커밋 문서와 같음을 확인 |
| 2 | explicit_card_preserves_body_sources_mismatched_id_and_evidence: Querying→Received, 요청 source/지식 Arc/대역, body·sources·coverage 및 HC-162·HC-203 단정 |
| 3 | each_continuation_keeps_exact_token_partial_and_never_reads_more: next_offset/next_part 각각 Partial, 소수 표기·공백·escape 원문, ID/출처 미제공, 시간 경과·재선택 뒤 추가 호출 없음 |
| 4 | explicit_card_preserves_body_sources_mismatched_id_and_evidence: 요청 cmd:FakeA와 응답 cmd:ExpectCanRx를 모두 보존 |
| 5 | unavailable_inputs_never_query_and_alias_uses_catalog_name: 지식 없음/Missing/Ambiguous는 호출 없음과 이유. alias도 id는 원래 명령 이름 |
| 6 | envelope_failure_keeps_kind_raw_observations_and_is_cached, execution_failure_preserves_missing_and_non_utf8_observations: Envelope/Execution 구별, 오류 원문·stdout/stderr·종료 미관측·비 UTF-8 보존 |
| 7 | reload_marks_old_result_stale_and_requires_explicit_new_request, bounded_cache_refuses_new_names_without_evicting_or_retrying: 같은 Arc/명령은 성공·실패 모두 재사용, 새 Arc는 명시 요청 전 호출 없음, 한도 초과는 명시 거절 |
| 8 | active_query_finishes_only_latest_waiter_runs_and_both_results_are_reused, returning_to_active_request_cancels_waiter_without_sending_duplicate: A/B/C 선택에서 A/C만 조회하고 A도 보관. 진행 중 A 재선택은 재전송 없음 |
| 9 | supply_waits_for_card_then_runs_three_queries_without_interleaving: 카드 뒤 공급 3개가 순서대로 수행되며 각 단계에서 카드 요청은 이유 있는 거절. fixture의 공통 장벽은 모든 동시 호출을 즉시 실패시킴 |
| 10 | 최종 gate 통과. 시험 수·시간은 아래 기록. 커밋의 6개 파일은 crates/hbs_project/** 및 docs/interfaces/hbs_project.md뿐 |

추가 경계 시험: path_aba_during_card_keeps_old_source_stale_and_never_rebinds_waiter,
latest_resolution_wins_and_missing_selection_discards_queued_request,
invalidated_resolution_and_waiter_do_not_remain_querying,
dropping_supply_finishes_issued_card_without_starting_waiter_or_reload,
supply_only_backend_explicitly_fails_cards_without_process_fallback.

검증 수·시간:

- 최종 카드 시험: `cargo test -p hbs_project knowledge::cards_tests -j 2 --locked`.
  15 passed / 0 failed / 0 ignored, 시험 본체 0.04초, 빌드 포함 명령 10.7365888초.
- 최종 gate의 hbs_project: 150 passed / 0 failed / 0 ignored, 시험 본체 2.22초.
- 최종 gate 전체: 261.9823905초. 로그의 test result 108개 합계는
  976 passed / 0 failed / 0 ignored(문서 시험 포함)이다.
- 새 시험은 프로세스·네트워크·sleep·실제 창을 사용하지 않는다.
  전체 gate의 기존 대역/프로세스 시험은 gate가 지정한 범위 그대로 수행했다.

## 설계 결정과 이유

1. 형제 서비스 대신 KnowledgeSupply에 추가했다. 기존 backend 인스턴스·공급 상태와 같은 실행 자리를 사용해 두 프로세스가 겹치지 않도록 한다. 공급의 세 조회를 쪼개거나 ALL에 카드를 넣지 않았다.
2. 공급은 카드가 끝난 뒤 우선 실행한다. 공급 중에는 새 카드 요청을 NoKnowledge/KnowledgeReloading으로 거절한다. 기존 지식에 묶인 대기 요청을 새 지식에 자동 재결합하지 않는다.
3. catalog.lookup과 실제 조회·해석은 백그라운드다. 캐시/진행 요청 비교는 LoadedKnowledge Arc 정체와 그 안의 command_index를 사용한다. 결과에는 정식 이름도 보존한다. 포그라운드에서 긴 catalog 문자열을 순회하지 않는다.
4. 캐시는 지식 한 세대당 8건이고 실패도 포함한다. 무제한 누적과 축출 뒤 재전송을 피하려고 한도 초과를 명시적 사용 불가로 둔다. reload/경로·프로젝트 변경 때 묶음을 폐기하며, 현재 선택한 낡은 결과 하나는 표시를 위해 남길 수 있다. 소비자가 따로 보관한 Arc의 수명은 소비자 책임이다.
5. 같은 경로의 reload 시작부터 카드 결과를 stale로 표시한다. 앞 공급 지식 자체를 유지하는 기존 동작과 카드 결과의 낡음을 분리했다. 발행한 카드는 끝까지 기다리며, 폐기된 해석/대기 요청은 KnowledgeChanged 사용 불가다.
6. 기존 backend 구현을 깨지 않도록 card 메서드는 기본값으로 BackendUnsupported를 반환한다. 실제 backend는 명시적으로 구현하며 주입 backend가 미구현일 때 설치본 실행으로 대체하지 않는다. 공유 fixture는 CardQuery::decode를 써서 UI의 IO 의존성 추가가 필요 없다.
7. 폐기되는 결과와 캐시 및 공급자 해제 시 카드 묶음은 백그라운드에서 해제한다. 타임아웃·kill·재시도·폴링은 추가하지 않았다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6caef04734464e84bbe998adc758cc0d.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2 추가 제안: KnowledgeSupply::request_card/card_snapshot,
CardSnapshot/State/Unavailable/Selection/Request/Result/Reply/Failure,
KnowledgeBackend::card, CardQuery/QueryError/QueryErrorKind/Continuation 재노출.
설명은 docs/interfaces/hbs_project.md 13.6절이다. 기존 13.1~13.5 및 다른 절은 그대로다.
상대 트랙용 fixture는 crates/hbs_project/fixtures/cards.rs다. 공급/카드의 공통 응답 장벽,
가짜 catalog·완료·부분·오류 바이트를 제공하며 실제 프로세스 없이 소비자 시험에 포함할 수 있다.

## 지시서와 다른 점, 남은 것

없음. 화면(M2-D), KB search/이어 읽기/본문 구조 해석/프로필은 범위 밖이다.
실제 외관과 입력 조작 확인이 필요한 후속 화면 작업은 사용자 확인 필요다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

외부 의존성·매니페스트·lock 변경 없음. 외부 코드를 가져오지 않았다.
기존 저장소의 공개 접점과 fixture 패턴을 사용했다.

## "연동 미검증"으로 둔 가정

HC-162의 명령 이름→id 일반화, HC-203의 응답 형태·coverage/continuation,
접점 7이 부여하는 모든 조회 근거는 연동 미검증 그대로다.
HC-011·HC-012·HC-161에 따라 부분 본문/출처 식별자를 보존하며 source를 로컬 파일로 열지 않는다.
Complete는 이어 읽기 키가 없다는 뜻일 뿐 실제 명령 설명의 완전성을 확인한 것이 아니다.
실제 hilbench·장비·네트워크를 찾거나 사용하지 않았다. 새 가정 등록 제안 없음.

## 매니저에게 요청

없음. 추가 접점과 fixture의 리뷰·병합 후 M2-D에서 사용할 수 있다.

## 사용자 지시

> [dev-a] T084 r1: D:\hbstudio-wt\coord\tasks\T084-kb-card\brief.md를 읽고 수행
