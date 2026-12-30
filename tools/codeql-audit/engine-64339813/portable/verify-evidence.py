#!/usr/bin/env python3
"""Read-only, standard-library verification of the exported historical evidence."""
import ast
import hashlib
import json
import re
from pathlib import Path, PurePosixPath
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'originals/analysis'

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def load(path):
    return json.loads(path.read_text())

def canonical(rows):
    return sorted(json.dumps(row, sort_keys=True) for row in rows)

def relative_original(directory):
    prefix = '/workspace/.nevrotick-cloud/engine-64339813/'
    assert directory.startswith(prefix)
    relative = PurePosixPath(directory[len(prefix):])
    assert '..' not in relative.parts
    return BASE / relative

def main():
    manifest = ROOT / 'SHA256SUMS'
    expected_files = set()
    for line in manifest.read_text().splitlines():
        expected, name = line.split('  ', 1)
        relative = PurePosixPath(name)
        assert not relative.is_absolute() and '..' not in relative.parts and '\\' not in name
        assert re.fullmatch('[0-9a-f]{64}', expected) and name not in expected_files
        path = ROOT / relative
        assert path.is_file() and not path.is_symlink(), name
        assert digest(path) == expected, 'Checksum mismatch: ' + name
        expected_files.add(name)
    actual_files = {str(p.relative_to(ROOT)) for p in ROOT.rglob('*') if p.is_file()}
    assert actual_files == expected_files | {'SHA256SUMS'}, 'Missing or unmanifested files'
    assert not any(p.is_symlink() for p in ROOT.rglob('*')), 'External/symbolic link'
    for record in load(ROOT / 'identity/preserved-files.json')['files']:
        assert digest(ROOT / record['path']) == record['sha256']
    print('All file checksums and original-copy identities match.')

    tables = 0
    bqrs_files = sorted((BASE / 'results').rglob('*.bqrs'))
    assert len(bqrs_files) == 17, 'Unexpected raw BQRS inventory'
    for bqrs in bqrs_files:
        assert bqrs.with_suffix('.info.json').is_file() and bqrs.with_suffix('.decode.json').is_file()
    for info_path in sorted((BASE / 'results').rglob('*.info.json')):
        decode_path = info_path.with_name(info_path.name.replace('.info.json', '.decode.json'))
        assert decode_path.exists(), 'Missing full decode for ' + str(info_path)
        info, decoded = load(info_path), load(decode_path)
        for table in info['result-sets']:
            assert table['name'] in decoded
            assert len(decoded[table['name']]['tuples']) == table['rows']
        tables += 1
    assert tables == 17, ('Unexpected decoded BQRS inventory', tables)
    oracle = load(BASE / 'expect/modeled-reference-controls.json')
    controls = load(BASE / 'results/modeled-reference-verification.json')
    assert [c['rows'] for c in controls['controls']] == [6, 3, 3, 0, 3]
    for control in controls['controls']:
        rows = load(relative_original(control['directory']) / 'query.decode.json')['#select']['tuples']
        assert canonical(rows) == canonical(oracle['variants'][control['query']])
        assert (canonical(rows) == canonical(oracle['healthy'])) == (control['query'] == 'ModeledReferenceBoth')
        assert not any(row[1] == 'denominator' for row in rows)
    original_zero = load(BASE / 'results/custom.hxqJXNTV/oracle-comparison.json')
    assert original_zero['actual'] == [] and len(original_zero['expected']) == 2
    old_hash = (BASE / 'continuation-query-inputs.unbound.sha256').read_text().splitlines()[0].split()[0]
    assert digest(BASE / 'queries/controls/ReferencePrimitiveModel.unbound.qll.txt') == old_hash
    assert not (BASE / 'results/custom.quDuCWp8/query.bqrs').exists()
    print('17 decoded BQRS tablesets and modeled controls reconcile; failed positives/failures remain retained.')

    path_folder = BASE / 'results/custom.S8fX25O2'
    path_receipt = load(path_folder / 'path-verification.json')
    assert path_receipt['bqrs_counts'] == {'edges': 30, 'nodes': 27, 'subpaths': 2, '#select': 2}
    run, = load(path_folder / 'paths.sarif')['runs']
    assert len(run['results']) == 2
    displayed = 0
    for result in run['results']:
        index = int(re.search('parameter ([01]) ', result['message']['text']).group(1))
        flows = [flow for code in result['codeFlows'] for flow in code['threadFlows']]
        assert len(flows) == 2
        for flow in flows:
            lines = [item['location']['physicalLocation']['region']['startLine'] for item in flow['locations']]
            assert lines[0] == 516 + index and lines[-1] == 526 and 504 in lines
            assert 522 in lines or 524 in lines
            displayed += 1
    assert displayed == 4
    print('Two SARIF observations/four bounded displayed routes reconcile.')

    groups = load(ROOT / 'derived/exact-test-identities.json')['groups']
    replay = load(ROOT / 'derived/export-replay/replay-receipt.json')
    assert replay['status'] == 'passed' and replay['execution_kind'] == 'NEW_EXPORT_REPLAY_NOT_ORIGINAL_PASS'
    assert digest(ROOT / 'derived/export-replay/executed-runner.py') == replay['runner_sha256']
    seen = set()
    for group, expected in groups.items():
        receipt = load_original_log(ROOT / expected['original_receipt'])
        assert receipt['passed'] == expected['cases']
        assert receipt['junit_sha256'] == expected['original_junit_sha256']
        runner = ast.parse((BASE / expected['runner']).read_text())
        assignment = next(n for n in runner.body if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == 'CASES' for t in n.targets))
        assert list(ast.literal_eval(assignment.value)) == expected['cases']
        path = ROOT / 'derived/export-replay' / (group + '.junit.xml')
        assert digest(path) == replay['groups'][group]['junit_sha256']
        xml = ET.fromstring(path.read_bytes())
        assert xml.tag == 'testsuites' and xml.get('name') == 'nevrotick'
        cases = xml.findall('.//testcase')
        passed, identities, owners = set(), set(), set()
        for suite in xml:
            owner = suite.get('name')
            assert suite.tag == 'testsuite' and isinstance(owner, str) and owner not in owners
            assert owner == 'nevrotick-engine' or (owner.startswith('nevrotick-engine::') and len(owner) > len('nevrotick-engine::'))
            owners.add(owner)
            for case in suite:
                identity = (owner, case.get('name'))
                assert case.tag == 'testcase' and case.get('classname') == owner and identity[1]
                assert identity not in identities, 'Duplicate JUnit identity'
                identities.add(identity)
                if identity[1] in expected['cases']:
                    assert owner == 'nevrotick-engine', 'Selected identity belongs to wrong binary'
                    assert not list(case), 'Selected JUnit case failed/skipped'
                    passed.add(identity[1])
                else:
                    assert [child.tag for child in case] == ['skipped'], 'Unexpected unselected result'
        for node in (xml, *xml):
            totals = {'tests':len(node.findall('.//testcase')), 'skipped':len(node.findall('.//skipped')), 'errors':0, 'failures':0}
            for field, value in totals.items():
                assert node.get(field) == str(value), 'Contradictory JUnit ' + field
        assert passed == set(expected['cases'])
        assert len(cases) == 356 and len(cases) - len(passed) == replay['groups'][group]['filtered_in_junit']
        assert not xml.findall('.//failure') and not xml.findall('.//error')
        assert not seen.intersection(passed)
        seen.update(passed)
    assert len(seen) == 30
    source_inputs = load(ROOT / 'identity/source-inputs.json')['source_sha256']
    assert len(source_inputs) == 883
    assert replay['source_inputs'] == source_inputs, 'Replay candidate does not match historical input map'
    print('30 historical identities, three NEW replay JUnit reports, and recorded 883-input source maps reconcile.')
    print('Product source bytes are not bundled or revalidated by this offline check.')
    print('PASS. Original JUnit XML is unavailable; replay reports are explicitly new evidence.')

def load_original_log(path):
    rows = [json.loads(line) for line in path.read_text().splitlines() if line.startswith('{')]
    assert rows[-1]['status'] == 'passed'
    return rows[-1]

if __name__ == '__main__':
    main()
