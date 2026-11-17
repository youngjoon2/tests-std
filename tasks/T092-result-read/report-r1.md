# T092 r1 보고
- Instruction-Rev: 13
- task: T092-result-read | round: 1 | status: done
- branch: task/T092-result-read | commit: 5989bd76fd42117966c12dbb3103bacabf5729b8 | gate: PASS

## 변경 요약

- 호출자가 준 RESULT 바이트를 읽는 ResultFile::parse와 공개 DTO를 추가했다. 헤더 판정, 인용을 푼 아홉 셀, 물리 줄 번호·원문 범위, 깨진 줄·행 아닌 줄, 형태 오류와 완전함을 보장할 수 없는 이유를 준다.
- RESULT의 이름·순서·컬럼 연결은 hbs_hilbench::wire에만 있다. 값은 문자열 그대로이며 번호·Params·Details·판정·시간을 해석하지 않는다.
- hbs_doc에 형식 독립 CsvText 읽기를 추가하고 기존 Document의 물리 줄 처리를 같은 스캐너로 옮겼다. 기존 Document 시험의 기대값과 SUMMARY 구현은 바꾸지 않았다.
- 손으로 쓴 RESULT fixture 10개, 바이트·형태·속성 시험과 접점 1 §11·접점 7 §15를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 허용 경로의 22개 파일만 변경. manifest/lock 각각 hbs_doc 의존 한 줄. 기존 Document·SUMMARY 시험 기대값 변경 없음. 전체 gate 결과는 아래에 기록 |
| 2 | exact_and_fully_quoted_headers_work_without_input_header_semantics, invalid_headers_report_exact_differing_positions_and_never_bind_rows, missing_header_invalid_utf8_and_header_only_have_explicit_limits. Params·순서·대소문자·모르는 첫 이름·누락·추가와 비 UTF-8 각각 검사 |
| 3 | documented_example_is_only_nine_text_cells_with_source_positions는 문서 05 §6 L83~84의 아홉 글자·정확한 셀 범위를 검증. quoting_unicode_whitespace_dash_empty_and_large_number_are_opaque, repeated_commands_remain_separate_in_file_order로 공백·인용·Unicode·큰 수·반복 행 보존 확인 |
| 4 | broken_rows_and_non_rows_are_retained_with_reasons, open_quote_and_unresolved_tail_never_recover_as_new_rows. 인용 시작 자리·닫는 인용 뒤 글자·셀 수 부족/초과·열린 인용 이후 #/빈 줄/데이터 모양 줄을 확인. 원문 분할 속성 시험은 별도 |
| 5 | 예시에서 늘 두 이유만, 헤더만일 때 NoRows, 깨진 줄·열린 인용·행 아닌 줄의 개별 이유를 위 시험에서 검증. 비 UTF-8은 행 수를 알 수 없어 NoRows를 붙이지 않음 |
| 6 | every_result_and_shape_error_exposes_only_unverified_contracts. ContractId 목록과 DocumentedUnverified/AssumedUnverified만 제공. 오류마다 같은 근거. 인코딩은 별도 Utf8OnlyUnverifiedProposal |
| 7 | fixtures/README.md에 RESULT 10개를 각각 기재. fixture_byte_properties_are_intentional이 BOM·CRLF·혼합·끝 줄바꿈을 검사. 예시 외에는 명백한 Fake 값만 사용 |
| 8 | RESULT는 CsvText::parse와 공개 줄·셀·문제만 소비한다. hbs_doc::csv::physical_lines 및 기존 cells가 단일 스캐너/토큰화다. 기존 Document 시험 전체와 새 csv_text 시험 통과 |
| 9 | T091 보고서의 문자열 겹침 검사와 이름 조회 검사 블록을 그대로 실행. 전체 출력 아래. 기존 8개 겹침 그대로, 새 겹침 0개, hilbench 이름 조회 0개 |
| 10 | 접점 7 §15 추가와 §11.4의 해석기 안내 한 문장 변경, 접점 1 §11 추가. 기준 버전과 비교하여 나머지 절이 그대로임을 검사 |
| 11 | 시험 수·시간과 gate 시간 아래. 커밋 파일은 허용 22개 경로뿐 |

- 전체 시험: 1,137개 통과, 실패 0개, ignored 0개. 시험 실행기가 보고한 시간 합계 167.03초(각 harness의 반올림된 값 합계이며 빌드 제외).
- 신규 시험: RESULT 11개(0.12초), 형식 독립 CSV 3개(0.03초). 기존 SUMMARY decode 8개(0.31초)를 포함한 회귀 시험도 통과.
- gate: 1회 실행, PASS. Stopwatch 출력: GATE_EXIT=0 GATE_SECONDS=386.4938006.
- 모든 cargo 빌드·시험은 gate 내부에서 -j 2로 하나씩 실행했다. gate 이후 코드 변경 없이 커밋했고 작업 트리는 깨끗하다.

```text
     Running tests\csv_text.rs (target\debug\deps\csv_text-a1eeca2b48b5294b.exe)

running 3 tests
test independent_csv_has_no_header_number_params_or_dash_interpretation ... ok
test shared_physical_recovery_preserves_issues_and_ambiguous_continuations ... ok
test arbitrary_small_utf8_partitions_and_matches_document_physical_reading ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\result_read.rs (target\debug\deps\result_read-b64c76ce6bdcfc97.exe)

running 11 tests
test documented_example_is_only_nine_text_cells_with_source_positions ... ok
test repeated_commands_remain_separate_in_file_order ... ok
test fixture_byte_properties_are_intentional ... ok
test broken_rows_and_non_rows_are_retained_with_reasons ... ok
test exact_and_fully_quoted_headers_work_without_input_header_semantics ... ok
test quoting_unicode_whitespace_dash_empty_and_large_number_are_opaque ... ok
test missing_header_invalid_utf8_and_header_only_have_explicit_limits ... ok
test open_quote_and_unresolved_tail_never_recover_as_new_rows ... ok
test invalid_headers_report_exact_differing_positions_and_never_bind_rows ... ok
test every_result_and_shape_error_exposes_only_unverified_contracts ... ok
test small_generated_bytes_utf8_and_fixture_neighborhoods_partition_losslessly ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running tests\summary_decode.rs (target\debug\deps\summary_decode-5c481223b415848d.exe)

running 8 tests
test summary_fixtures_are_utf8_lf_without_bom ... ok
test file_existence_never_provides_contents_or_measured_time ... ok
test read_objects_reject_decoded_duplicate_keys_with_path_key_and_raw_evidence ... ok
test summary_facts_preserve_spelling_units_and_prior_job_without_a_verdict ... ok
test summary_rejections_carriers_and_tool_failures_remain_distinct ... ok
test every_missing_or_incomplete_fact_has_its_own_reason ... ok
test every_known_type_and_null_error_rejects_the_whole_summary ... ok
test small_arbitrary_bytes_and_summary_mutations_are_deterministic_and_unverified ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
```

## 설계 결정과 이유

1. 기존 Document 공개 표면을 먼저 검토했다. 셀과 위치는 얻을 수 있지만 잘못된 RESULT가 여섯 컬럼 입력 CSV 모양이면 Document가 번호·Params·슬롯을 추가로 해석한다. BTreeMap 슬롯 색인 등 입력 전용 작업까지 수행하면 이 작업의 선형 비용 계약을 보장하기 어렵다. 그래서 허용된 접점 1 추가를 선택했다.
2. 물리 줄 스캐너를 csv 모듈의 iterator로 옮겨 Document와 CsvText가 함께 사용한다. Document는 각 줄의 CSV 진단을 받은 뒤 기존 헤더·행 해석을 수행한다. 기존 진단 순서·복구 정책·줄 번호·행 ID 정책을 유지한다. csv::cells의 인용 토큰화는 바꾸지 않았다.
3. ResultFile.parts의 BOM·물리 줄·해독하지 못한 바이트 범위는 입력 전체의 순서 있는 분할이다. 비 UTF-8은 입력 전체를 Undecoded로 남기며 줄 번호나 인코딩을 추정하지 않는다. source와 파생 보관량 및 해석 시간은 입력에 선형이다.
4. 첫 비어 있지 않고 주석/공백 모양이 아닌 후보를 헤더로 검사한다. 틀린 헤더 뒤에서 대체 헤더를 찾지 않는다. 헤더 오류의 위치별 expected/actual과 원문 범위를 유지한다. 헤더 또는 행 경계가 틀리면 values()는 None이다.
5. ResultValues는 전부 빌린 문자열이다. TC#/Sequence의 수치 변환, Details/Parameters 분해, WindowTime 의미 해석, Result/ReasonCode의 값 집합을 만들지 않았다. 반복 행과 파일 순서는 보존하되 입력 행과 잇지 않는다.
6. 줄바꿈·인용 복구는 입력과 같다. 열린 인용 이후의 줄은 다시 토큰화하지 않고, 단독 CR/혼합 줄바꿈은 셀 경계를 유지하면서 미확정 사유를 남긴다. 주석처럼 보이는 줄은 수용된 주석이라고 주장하지 않는다.
7. parse의 Ok는 바이트 자료를 보존한 해석 컨테이너를 뜻하며 정상 형식·PASS가 아니다. 사용자 입력 오류는 shape_errors와 줄별 problems에 남긴다. 반환 Err(InvalidContractId)는 내부 고정 근거 ID 정의 오류만 나타낸다. 문서에 이를 명시했다.
8. ContractId/상태 목록은 Arc로 공유한다. 인코딩 정책은 등록된 TC 전용 HC-186을 RESULT 근거로 잘못 붙이지 않고 별도 제안 enum으로 드러낸다. 가정 대장 변경은 매니저의 몫으로 남겼다.

## gate 출력

PowerShell에서 ops/env.ps1을 먼저 실행한 뒤 지정된 gate를 직접 실행했다. 원출력의 마지막 요약부다. 실패한 gate는 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6525cb23ce24463d97902578834ac5fc.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

### 규칙 3의 두 확인과 재현 명령

T091 report-r1.md의 기계적 확인 블록을 그대로 실행했다. 이 블록이 문자열 겹침과 hilbench 원문 이름 조회 후보를 함께 검사한다. 검사 스크립트·출력은 작업 트리 target 아래에만 두었고 저장소에는 추가하지 않았다.

```powershell
. .\ops\env.ps1
@'
from pathlib import Path
import collections
import json
import re

# Lex comments/strings before punctuation so braces inside JSON cannot end a module.
lex = re.compile(r'//[^\n]*|/\*|(?:br|cr|r)(?P<h>\#*)"[\s\S]*?"(?P=h)|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"|(?:b)?\'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^\'\\\n])\'|[A-Za-z_][A-Za-z_0-9]*|[^\s]')

def tokens(source):
    result, pos = [], 0
    while (m := lex.search(source, pos)):
        value, pos = m.group(), m.end()
        if value == '/*':
            depth = 1
            while depth:
                end = re.search(r'/\*|\*/', source[pos:])
                assert end, 'unterminated block comment'
                depth += 1 if end.group() == '/*' else -1
                pos += end.end()
            continue
        if not value.startswith('//'):
            result.append((value, m.start(), pos))
    return result

def close(ts, i):
    pairs, stack = {'(': ')', '[': ']', '{': '}'}, []
    for j in range(i, len(ts)):
        v = ts[j][0]
        if v in pairs:
            stack.append(pairs[v])
        elif v in pairs.values():
            assert stack and stack.pop() == v
            if not stack:
                return j + 1
    raise AssertionError('unclosed delimiter')

def production(ts):
    kept, i = [], 0
    while i < len(ts):
        v = ts[i][0]
        end = close(ts, i + 1) if v == '#' and ts[i + 1][0] == '[' else i
        attr = [t[0] for t in ts[i:end]]
        test = 'cfg' in attr and 'test' in attr
        test |= v == 'mod' and ts[i + 1][0] == 'tests'
        if not test:
            kept.append(ts[i]); i += 1; continue
        i = max(i, end)
        while i < len(ts):
            v = ts[i][0]
            if v in ('(', '['):
                i = close(ts, i); continue
            if v == '{':
                i = close(ts, i); break
            i += 1
            if v in (';', ','):
                break
    return kept

def literal(v):
    raw = re.fullmatch(r'r(\#*)"([\s\S]*)"\1', v)
    if raw:
        return raw[2]
    if not v.startswith('"'):
        return None
    v = re.sub(r'\\\r?\n\s*', '', v)
    v = re.sub(r'\\u\{([0-9a-fA-F_]+)\}', lambda m: chr(int(m[1].replace('_', ''), 16)), v)
    v = re.sub(r'\\x([0-9a-fA-F]{2})', lambda m: chr(int(m[1], 16)), v)
    return json.loads(v.replace(r'\0', r'\u0000').replace(r"\'", "'"))

wire = {literal(t[0]) for t in tokens(Path('crates/hbs_hilbench/src/wire.rs').read_text(encoding='utf-8'))}
wire.discard(None)
overlaps, lookups, fields = collections.defaultdict(list), [], []
dynamic = collections.defaultdict(list)
files = 0
for path in sorted(Path('crates/hbs_project/src').rglob('*.rs')):
    if 'tests' in path.parts or path.stem == 'tests' or path.stem.endswith('_tests'):
        continue
    files += 1
    source = path.read_text(encoding='utf-8')
    ts = production(tokens(source))
    def location(i):
        return f'{path.as_posix()}:{source.count(chr(10), 0, ts[i][1]) + 1}'
    for i, (v, start, end) in enumerate(ts):
        s = literal(v)
        if s is not None and s in wire:
            overlaps[s].append(location(i))
        before = [t[0] for t in ts[max(0, i - 3):i]]
        index = len(before) >= 2 and before[-1] == '[' and (re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', before[-2]) or before[-2] in (')', ']'))
        if s is not None and (index or
                (len(before) == 3 and before[0] == '.' and before[2] == '(' and
                 before[1] in ('get', 'get_mut', 'contains_key', 'remove', 'entry', 'pointer'))):
            lookups.append((location(i), ' '.join(before + [v])))
        if v == 'fields' and before[-1:] == ['.']:
            fields.append((location(i), ' '.join(t[0] for t in ts[i:i + 6])))
        if v in ('get', 'get_mut', 'contains_key', 'remove', 'entry', 'pointer') and before[-1:] == ['.'] and ts[i + 1][0] == '(' and literal(ts[i + 2][0]) is None:
            dynamic[path.as_posix()].append(str(source.count(chr(10), 0, start) + 1))

print(f'PRODUCTION_FILES {files}')
print(f'OVERLAPPING_LITERALS {len(overlaps)}')
for value, locations in sorted(overlaps.items()):
    print(json.dumps(value, ensure_ascii=False) + ' => ' + ', '.join(locations))
print(f'NAMED_LOOKUP_CANDIDATES {len(lookups)}')
for location, code in lookups:
    print(location + ' ' + code)
print(f'FIELDS_ACCESS_CANDIDATES {len(fields)}')
for location, code in fields:
    print(location + ' ' + code)
print('DYNAMIC_LOOKUP_OR_ACCESSOR_SITES')
for path, lines in sorted(dynamic.items()):
    print(path + ':' + ','.join(lines))
# These are the reviewed Studio state decoder and settings document, not IO maps.
assert all('/run/codec.rs:' in location for location, code in lookups), lookups
assert all('/settings/document.rs:' in location or
           ('/run/debug_bridge.rs:' in location and code.startswith('fields . iter ( )'))
           for location, code in fields), fields
print('HILBENCH_NAMED_LOOKUPS 0 (all candidates classified above)')
'@ | python -
```

이번 브랜치의 전체 출력:

```text
PRODUCTION_FILES 37
OVERLAPPING_LITERALS 8
"1" => crates/hbs_project/src/settings/document.rs:234, crates/hbs_project/src/windows.rs:150
"evidence" => crates/hbs_project/src/run/codec.rs:489
"input" => crates/hbs_project/src/run/codec.rs:75, crates/hbs_project/src/run/codec.rs:155, crates/hbs_project/src/run/codec.rs:207, crates/hbs_project/src/run/codec.rs:210
"path" => crates/hbs_project/src/run/codec.rs:70, crates/hbs_project/src/run/codec.rs:88, crates/hbs_project/src/run/codec.rs:172, crates/hbs_project/src/run/codec.rs:176, crates/hbs_project/src/run/codec.rs:191, crates/hbs_project/src/run/codec.rs:192, crates/hbs_project/src/windows.rs:84, crates/hbs_project/src/windows.rs:92, crates/hbs_project/src/windows.rs:96, crates/hbs_project/src/windows.rs:119
"phase" => crates/hbs_project/src/run/codec.rs:66, crates/hbs_project/src/run/codec.rs:153, crates/hbs_project/src/run/codec.rs:229
"run" => crates/hbs_project/src/run/codec.rs:168
"state" => crates/hbs_project/src/run/codec.rs:119
"text" => crates/hbs_project/src/run/codec.rs:71, crates/hbs_project/src/run/codec.rs:88, crates/hbs_project/src/run/codec.rs:172, crates/hbs_project/src/run/codec.rs:180, crates/hbs_project/src/run/codec.rs:191, crates/hbs_project/src/run/codec.rs:196
NAMED_LOOKUP_CANDIDATES 6
crates/hbs_project/src/run/codec.rs:85 . get_mut ( "source"
crates/hbs_project/src/run/codec.rs:133 . get ( "runs"
crates/hbs_project/src/run/codec.rs:189 . get ( "authoring"
crates/hbs_project/src/run/codec.rs:266 . get ( "observed"
crates/hbs_project/src/run/codec.rs:270 . contains_key ( "observed"
crates/hbs_project/src/run/codec.rs:326 . get ( "debug_start"
FIELDS_ACCESS_CANDIDATES 8
crates/hbs_project/src/run/debug_bridge.rs:104 fields . iter ( ) .
crates/hbs_project/src/settings/document.rs:76 fields { let raw = &
crates/hbs_project/src/settings/document.rs:100 fields . iter ( ) .
crates/hbs_project/src/settings/document.rs:103 fields [ i ] . value
crates/hbs_project/src/settings/document.rs:105 fields [ i ] ; let
crates/hbs_project/src/settings/document.rs:106 fields . get ( i +
crates/hbs_project/src/settings/document.rs:109 fields [ i - 1 ]
crates/hbs_project/src/settings/document.rs:116 fields . last ( ) {
DYNAMIC_LOOKUP_OR_ACCESSOR_SITES
crates/hbs_project/src/authoring.rs:220,243,244
crates/hbs_project/src/authoring/locations.rs:46,111,115
crates/hbs_project/src/authoring/slot_edits.rs:80,127,128,201,480,586,641,710,761,776,782,876
crates/hbs_project/src/authoring/warnings.rs:91,97
crates/hbs_project/src/knowledge/cards.rs:239,362,364
crates/hbs_project/src/run/authoring.rs:131
crates/hbs_project/src/run/codec.rs:426,439,453
crates/hbs_project/src/run/events.rs:257
crates/hbs_project/src/run/mod.rs:751,895
crates/hbs_project/src/run/store.rs:466,473
crates/hbs_project/src/settings.rs:219
crates/hbs_project/src/settings/document.rs:43,106,267,276,292,316,328,336,339,356
crates/hbs_project/src/slots.rs:350,351
HILBENCH_NAMED_LOOKUPS 0 (all candidates classified above)
```

겹침은 T091과 같은 8개이며 추가된 RESULT 글자로 생긴 새 겹침은 0개다. hbs_project는 변경하지 않았다. 출력의 위치 판정도 같다.

| 겹침 | 위치와 판정 |
|---|---|
| input·path·phase·text | 출력의 run/codec.rs 위치: Studio 실행 상태 저장 형식의 키. hilbench 응답 키가 아님 |
| state·run·evidence | run/codec.rs:119·168·489: Studio 저장 데이터 검사의 오류 문맥 이름. wire 필드 검색이 아님 |
| path | windows.rs:84·92·96·119: 로컬 파일 경로 검사 작업명 |
| 1 | settings/document.rs:234 및 windows.rs:150: Windows 예약 장치 이름 숫자 접미사 목록 |

이름 조회 후보 6개는 Studio 상태 codec의 source/runs/authoring/observed/debug_start이고, fields 접근은 설정 원문의 위치 벡터와 debug_bridge의 이름을 보존하는 iter다. hbs_hilbench의 원문 키 조회는 0개다. 동적 후보는 기존 문서·카드 캐시·실행 기록·설정 접근이며 이번에 추가되거나 이동한 곳이 없다.

## 접점

- 접점 7 추가 제안: docs/interfaces/hbs_hilbench.md §15, ResultFile·ResultPart·ResultLine·ResultValues·ResultShapeError·ResultEvidence·ResultLimitation.
- 접점 1 추가 제안: docs/interfaces/hbs_doc.md §11, CsvText·CsvLine·CsvLineKind·CsvCell·CsvIssue.
- 상대 트랙 공용 fixture: crates/hbs_hilbench/fixtures/result-*.csv 10개. 개별 의미·바이트 성질은 같은 폴더 README의 T092 표에 있다.
- 확정된 기존 Document·SUMMARY 공개 표면은 변경하지 않았다. 제안의 확정은 리뷰·병합 이후다.

## 지시서와 다른 점, 남은 것

- 범위 이탈 없음. 결정 2에서 허용한 형식 독립 CSV 읽기 접점을 선택했다.
- RESULT 수신 도구·파일 IO·경로와 job 연결·입력 행 대응·화면·TIMING/증거 내용은 구현하지 않았다. SUMMARY의 ResultRows는 계속 NoRetrievalToolAssumed다.
- 실제 hilbench/HW와 화면 확인은 수행하지 않았다. 이 작업의 창 없는 수용 기준에는 사용자 입력이나 화면 확인이 필요하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- crates/hbs_hilbench/Cargo.toml에 승인된 hbs_doc.workspace = true 한 줄을 추가했다. Cargo.lock의 hbs_hilbench 의존 목록에 hbs_doc 한 항목만 추가했다.
- 외부 크레이트·설정·환경 변수·fallback을 추가하지 않았다. 다른 저장소 코드를 열거나 가져오지 않았다. 공통 스캐너는 이 저장소의 기존 Document 코드 이동이다.

## "연동 미검증"으로 둔 가정

- 문서 명시 HC-113·116·121·124~128도 DocumentedUnverified다. CSV·RESULT 형식 HC-146·175·225는 AssumedUnverified다. Confirmed로 올린 항목이 없다.
- HC-225에 추가할 문장 제안: “Studio는 호출자가 준 RESULT 파일 바이트를 UTF-8로만 읽고 맨 앞 BOM을 그대로 보존한다. 비 UTF-8은 변환하지 않고 원본 바이트와 오류 위치를 가진 형태 오류로 남긴다. 이는 Studio의 무손실 읽기 정책이며 실제 hilbench RESULT의 인코딩은 미확정이다. TC 파일의 HC-186을 RESULT의 인코딩 사실로 확대하지 않는다.”
- 위 문장은 T092 결정 2의 구현 정책을 대장에 기록하자는 제안이다. 등록 전임을 ResultEncodingPolicy::Utf8OnlyUnverifiedProposal로 결과와 형태 오류에 표시했다. 가정 대장은 수정하지 않았다.

## 매니저에게 요청

- 위 UTF-8 정책 문장을 HC-225에 추가하는 문서 결정을 요청한다. 후속 작업이 근거를 표시할 때 별도 제안 상태도 함께 취급해야 한다.
- 접점 1 §11과 접점 7 §15의 추가 제안을 리뷰·병합으로 확정해 달라. 새 외부 의존성이나 범위 밖 코드 변경 요청은 없다.

## 사용자 지시

> [dev-a] T092 r1: D:\hbstudio-wt\coord\tasks\T092-result-read\brief.md를 읽고 수행

