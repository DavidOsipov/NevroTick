"""Hostile metadata and private-output controls for protected identifier codegen.

These execute Python only. Generated Rust/Slint are inert review artifacts; no
locale approval, Cargo, window, OS service or clock effect is involved.
"""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
SPEC = importlib.util.spec_from_file_location('ui_text_codegen_under_test', SCRIPTS / 'ui_text_codegen.py')
GEN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GEN)
FIXTURES = SCRIPTS / 'tests/fixtures'


def recovery_steps(source: str) -> list[str]:
    """Observe active RecoveryCopy step bindings in source order."""
    from check_ui_text_coverage import inert_source

    return re.findall(
        r'SecondaryText\s*\{\s*text:\s*RecoveryCopy\.([a-z-]+-step)\s*;',
        inert_source(source),
    )


class CodeGeneration(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)
        self.repo = self.work / 'repo'
        self.repo.mkdir()
        self.raw = GEN._read_regular(FIXTURES / 'ui-text-codegen-contract.json', GEN.MAX_CONTRACT_BYTES)
        self.template = GEN._read_regular(SCRIPTS / 'ui-text-templates/projection-header.rs.in', GEN.MAX_TEMPLATE_BYTES)
        self.pin = hashlib.sha256(self.raw).hexdigest()
        for relative, value in [(GEN.CONTRACT_PATH, self.raw), (GEN.TEMPLATE_PATH, self.template)]:
            target = self.repo / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(value)
        self.baseline = self.repo / GEN.CONTRACT_PATH.parent / 'text-contract-v1-baseline.json'
        self.baseline.write_bytes(b'Inert baseline sentinel; never decoded or changed by codegen.')
        self.approvals = self.repo / GEN.CONTRACT_PATH.parent / 'approvals.rs'
        self.approvals.write_bytes(b'Inert approval ledger sentinel; no grant can be written here.')

    def candidate(self, change):
        data = GEN.protected_json.read(self.raw)
        change(data)
        raw = (json.dumps(data, ensure_ascii=False, indent=2) + '\n').encode('utf-8')
        return raw, hashlib.sha256(raw).hexdigest()

    def emit(self, raw=None, pin=None):
        return GEN._emit_files(self.raw if raw is None else raw, self.pin if pin is None else pin, self.template)

    def test_exact_output_matches_independent_pinned_legacy_oracle(self):
        oracle = GEN.protected_json.read(GEN._read_regular(FIXTURES / 'ui-text-codegen-output-sha256.json', 65536))
        self.assertEqual(oracle['contract_fixture_sha256'], self.pin)
        files = self.emit()
        self.assertEqual({name: hashlib.sha256(value).hexdigest() for name, value in files.items()}, oracle['files'])
        self.assertEqual(len(files), 16)
        self.assertLess(sum(map(len, files.values())), GEN.MAX_OUTPUT_BYTES)
        self.assertIn(b'texts: [string]', files['localization-copy.slint'])
        self.assertNotIn(b'UiFixtureCopy', files['localization-copy.slint'])
        slots=GEN.protected_json.read(files['output-slot-map.json'])
        self.assertEqual(slots['static_count'],394)
        self.assertEqual(slots['output_count'],423)
        self.assertEqual(len(slots['feedback']),29)

    def test_native_v2_fixture_preserves_v1_and_shallow_output_contract(self):
        raw = GEN._read_regular(FIXTURES / 'ui-text-codegen-contract-v2.json', GEN.MAX_CONTRACT_BYTES)
        pin = hashlib.sha256(raw).hexdigest()
        self.assertEqual(pin, 'b04017b539b23afbecc0c27ae9216bb301c34396bf8a4a9efcab8251fe10a13e')
        previous = GEN.protected_json.read(self.raw)
        current = GEN.protected_json.read(raw)
        self.assertEqual((current['catalog_schema_version'], current['text_contract_version'], current['gui_build_version']), (2, 2, 2))
        self.assertEqual(current['bounds'], previous['bounds'])
        self.assertEqual(len(current['messages']), 596)
        self.assertEqual(sum(row['active'] for row in current['messages']), 509)
        self.assertEqual([(row['key'], row['ordinal']) for row in current['messages'][:585]], [(row['key'], row['ordinal']) for row in previous['messages']])
        retired = next(row for row in current['messages'] if row['key'] == 'ui.shell.no-notification-submission')
        self.assertFalse(retired['active'])
        files = GEN._emit_files(raw, pin, self.template)
        oracle = GEN.protected_json.read(GEN._read_regular(FIXTURES / 'ui-text-codegen-output-v2-sha256.json', 65536))
        self.assertEqual({name: hashlib.sha256(value).hexdigest() for name, value in files.items()}, oracle)
        slots = GEN.protected_json.read(files['output-slot-map.json'])
        self.assertEqual((slots['static_count'], slots['output_count'], len(slots['feedback'])), (397, 426, 29))
        self.assertIn(b'texts: [string]', files['localization-copy.slint'])
        self.assertNotIn(b'UiFixtureCopy', files['localization-copy.slint'])
        self.assertNotIn('no-notification-submission', slots['fields']['shell'])

    def test_reconciliation_v7_extends_exact_v2_registry_and_keeps_existing_slots(self) -> None:
        root: Path = SCRIPTS.parent
        raw: bytes = GEN._read_regular(root / GEN.CONTRACT_PATH, GEN.MAX_CONTRACT_BYTES)
        current: dict[str, object] = GEN.protected_json.read(raw)
        historical: dict[str, object] = GEN.protected_json.read(GEN._read_regular(
            FIXTURES / 'ui-text-codegen-contract-v2.json', GEN.MAX_CONTRACT_BYTES))
        english: dict[str, object] = GEN.protected_json.read(GEN._read_regular(
            root / 'crates/nevrotick-ui/locales/en.json', 131072))
        self.assertEqual((current['catalog_schema_version'], current['text_contract_version']), (2, 7))
        self.assertEqual((english['text_contract_version'], english['catalog_revision']), (7, 7))
        self.assertEqual(current['bounds'], {**historical['bounds'], 'MAX_MAP': 546})
        expected_revised: dict[str, tuple[str, ...]] = {
            'ui.recovery.description': ('broker correction', 'precise NTS'),
            'ui.recovery.no-effect': ('Signed Roughtime evidence alone', 'confirmed broker correction', 'strict NTS'),
            'ui.recovery.nts-step': ('4.', 'strict NTS'),
            'ui.recovery.agreement-step': ('5.', 'fresh NTS agreement', 'Roughtime'),
            'ui.recovery.authority-step': ('3.', 'broker correction', 'confirm its effect'),
            'ui.status.headline.date-recovery': ('Checking', 'approximate-time'),
            'ui.status.detail.date-recovery': ('Signed Roughtime evidence alone', 'confirmed broker correction', 'strict NTS'),
        }
        original: list[dict[str, object]] = historical['messages']
        current_original: list[dict[str, object]] = current['messages'][:596]
        self.assertEqual(len(current_original), len(original))
        revised: set[str] = set()
        row: dict[str, object]
        old: dict[str, object]
        identity: str
        required: str
        for row, old in zip(current_original, original, strict=True):
            self.assertEqual(row['key'], old['key'])
            key: str = row['key']
            if row == old:
                continue
            revised.add(key)
            self.assertIn(key, expected_revised)
            for identity in ('ordinal', 'kind', 'group', 'active', 'symbol', 'sources', 'slint'):
                self.assertEqual(row[identity], old[identity])
            self.assertEqual(row['meaning_revision'], old['meaning_revision'] + 1)
            self.assertNotEqual(row['meaning_context'], old['meaning_context'])
            for required in expected_revised[key]:
                self.assertIn(required, row['reference']['text'])
            self.assertEqual(english['messages'][key], {'args': {}, **row['reference']})
        self.assertEqual(revised, set(expected_revised))
        expected: tuple[str, ...] = ('check', 'checking', 'offer', 'from', 'target', 'channel', 'size',
                    'confirm', 'decline', 'download', 'verify', 'install', 'complete', 'cancel', 'cancel-check', 'cancelled',
                    'scenario', 'scenario-available', 'scenario-no-update', 'scenario-offline',
                    'scenario-metadata-expired', 'scenario-time-unavailable', 'scenario-identity-unknown',
                    'scenario-externally-managed', 'no-update', 'offline', 'metadata-expired',
                    'time-unavailable', 'identity-unknown', 'externally-managed')
        ids: list[str] = ['ui.update.' + field for field in expected]
        added: list[dict[str, object]] = current['messages'][596:626]
        self.assertEqual([row['key'] for row in added], ids)
        self.assertEqual([row['ordinal'] for row in added], list(range(597, 627)))
        self.assertEqual([row['key'] for row in added if row['group'] == 'UpdateOffer'], ids[2:9] + ids[13:16] + ids[24:])
        self.assertEqual({row['key'] for row in current['messages'] if row['active']},
                         set(english['messages']))
        row: dict[str, object]
        for row in added:
            self.assertEqual(english['messages'][row['key']], {'args': {}, **row['reference']})

        reconciliation: tuple[str, ...] = (
            'scenario-unknown-installed', 'scenario-unknown-no-effect',
            'outcome-unknown', 'reconcile', 'reconciling', 'installed', 'no-effect',
        )
        appended: list[dict[str, object]] = current['messages'][626:]
        self.assertEqual([row['key'] for row in appended],
                         ['ui.update.' + field for field in reconciliation])
        self.assertEqual([row['ordinal'] for row in appended], list(range(627, 634)))
        self.assertTrue(all(row['group'] == 'UpdateOffer' and row['active'] for row in appended))
        for row in appended:
            self.assertEqual(english['messages'][row['key']], {'args': {}, **row['reference']})

        files: dict[str, bytes] = GEN._emit_files(raw, hashlib.sha256(raw).hexdigest(), self.template)
        slots: dict[str, object] = GEN.protected_json.read(files['output-slot-map.json'])
        self.assertEqual((slots['static_count'], slots['output_count']), (434, 463))
        self.assertEqual([slots['fields']['fixture']['update-' + field]['indices'] for field in expected],
                         [[index] for index in range(110, 140)])
        self.assertEqual([slots['fields']['fixture']['update-' + field]['indices'] for field in reconciliation],
                         [[index] for index in range(427, 434)])
        fingerprint: str = hashlib.sha256(files['contract-fingerprint-input.bin']).hexdigest()
        self.assertEqual(english['source_fingerprint'], fingerprint)

    def test_recovery_page_orders_conditional_broker_step_before_strict_nts(self) -> None:
        source: str = GEN._read_regular(
            SCRIPTS.parent / 'crates/nevrotick-ui/ui/recovery.slint',
            GEN.MAX_OUTPUT_FILE_BYTES,
        ).decode('utf-8')
        steps: list[str] = recovery_steps(source)
        self.assertEqual(steps, [
            'retained-step', 'date-step', 'authority-step', 'nts-step', 'agreement-step',
        ])

    def test_recovery_order_observer_ignores_commented_expected_sequence(self) -> None:
        active: str = (
            'SecondaryText { text: RecoveryCopy.retained-step; }\n'
            'SecondaryText { text: RecoveryCopy.date-step; }\n'
            'SecondaryText { text: RecoveryCopy.authority-step; }\n'
            'SecondaryText { text: RecoveryCopy.nts-step; }\n'
            'SecondaryText { text: RecoveryCopy.agreement-step; }\n'
        )
        expected: list[str] = [
            'retained-step', 'date-step', 'authority-step', 'nts-step', 'agreement-step',
        ]
        self.assertEqual(recovery_steps(active), expected)
        commented: str
        for commented in ('/*\n' + active + '*/\n',
                          ''.join('// ' + line + '\n' for line in active.splitlines())):
            with self.subTest(commented=commented):
                self.assertEqual(recovery_steps(commented), [])
                wrong_order: str = (
                    commented
                    + 'SecondaryText { text: RecoveryCopy.nts-step; }\n'
                    + 'SecondaryText { text: RecoveryCopy.authority-step; }\n'
                )
                self.assertEqual(recovery_steps(wrong_order), ['nts-step', 'authority-step'])

    def test_effective_feedback_bindings_follow_generated_slots(self) -> None:
        from check_ui_text_coverage import inert_source

        root: Path = SCRIPTS.parent
        raw: bytes = GEN._read_regular(root / GEN.CONTRACT_PATH, GEN.MAX_CONTRACT_BYTES)
        files: dict[str, bytes] = GEN._emit_files(raw, hashlib.sha256(raw).hexdigest(), self.template)
        feedback: dict[str, int] = GEN.protected_json.read(files['output-slot-map.json'])['feedback']
        app: Path = root / 'crates/nevrotick-ui/ui/app.slint'
        source: str = inert_source(GEN._read_regular(app, 128 * 1024).decode('utf-8'))
        bindings: list[tuple[str, str, str]] = re.findall(
            r'\bout property\s+<string>\s+([a-z-]+)\s*:\s*'
            r'LocalizationCopy\.value\.catalog-ready\s*\?\s*'
            r'LocalizationCopy\.value\.texts\[(\d+)\]\s*:\s*root\.([a-z-]+)\s*;',
            source,
        )
        expected: list[tuple[str, str, str]] = sorted(
            (name, str(index), f'fixture-{name}') for name, index in feedback.items()
        )
        self.assertEqual(sorted(bindings), expected)

    def test_integrated_fixture_copy_keeps_default_english_fallbacks(self) -> None:
        root: Path = SCRIPTS.parent
        raw: bytes = GEN._read_regular(root / GEN.CONTRACT_PATH, GEN.MAX_CONTRACT_BYTES)
        files: dict[str, bytes] = GEN._emit_files(raw, hashlib.sha256(raw).hexdigest(), self.template)
        fields: dict[str, dict[str, object]] = GEN.protected_json.read(files['output-slot-map.json'])['fields']
        namespace: str
        properties: dict[str, object]
        for namespace, properties in fields.items():
            source: str = GEN._read_regular(
                root / 'crates/nevrotick-ui/ui' / (namespace + '-copy.slint'),
                GEN.MAX_OUTPUT_FILE_BYTES,
            ).decode('utf-8')
            property_name: str
            for property_name in properties:
                with self.subTest(namespace=namespace, property=property_name):
                    self.assertRegex(
                        source,
                        r'out property\s+<[^>]+>\s+' + re.escape(property_name)
                        + r':\s*LocalizationCopy\.value\.catalog-ready\s*\?[^\n]+ : [^\n]+;',
                    )

    def test_generate_uses_new_private_output_and_preserves_repo_baseline_and_ledger(self):
        before = {str(path.relative_to(self.repo)): hashlib.sha256(path.read_bytes()).hexdigest()
                  for path in self.repo.rglob('*') if path.is_file()}
        first = GEN.generate(self.repo, self.pin, self.work)
        second = GEN.generate(self.repo, self.pin, self.work)
        self.assertNotEqual(first, second)
        self.assertFalse(first.is_relative_to(self.repo))
        self.assertEqual(stat.S_IMODE(first.stat().st_mode), 0o700)
        self.assertEqual({path.name: path.read_bytes() for path in first.iterdir()}, self.emit())
        self.assertTrue(all(stat.S_IMODE(path.stat().st_mode) == 0o600 for path in first.iterdir()))
        self.assertEqual(before, {str(path.relative_to(self.repo)): hashlib.sha256(path.read_bytes()).hexdigest()
                                 for path in self.repo.rglob('*') if path.is_file()})

    def test_wrong_identity_rejects_before_metadata_decode_or_output(self):
        with patch.object(GEN.protected_json, 'read', side_effect=AssertionError('wrong bytes cannot be decoded')):
            with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, '0' * 64, self.work)
        self.assertEqual(list(self.work.glob('nevrotick-ui-text-*')), [])

    def test_original_byte_bound_precedes_open_and_decode(self):
        (self.repo / GEN.CONTRACT_PATH).write_bytes(b' ' * (GEN.MAX_CONTRACT_BYTES + 1))
        with patch.object(GEN.os, 'open', side_effect=AssertionError('oversized file cannot be opened')):
            with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, self.pin, self.work)
        self.assertEqual(list(self.work.glob('nevrotick-ui-text-*')), [])

    def test_source_and_template_symlinks_are_denied(self):
        for relative in (GEN.CONTRACT_PATH, GEN.TEMPLATE_PATH):
            with self.subTest(relative=relative):
                target = self.repo / relative
                original = target.read_bytes()
                outside = self.work / ('outside-' + target.name)
                outside.write_bytes(original)
                target.unlink()
                target.symlink_to(outside)
                with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, self.pin, self.work)
                target.unlink()
                target.write_bytes(original)

    @unittest.skipUnless(hasattr(os, 'mkfifo'), 'POSIX file replacement control')
    def test_file_replacement_with_fifo_rejects_without_waiting_for_writer(self):
        """A real open must reject a raced FIFO before waiting on its writer."""
        self.assertEqual(GEN._read_regular(self.repo / GEN.CONTRACT_PATH,
                                           GEN.MAX_CONTRACT_BYTES), self.raw)
        program = '''
import os
from pathlib import Path
import sys
from unittest.mock import patch
sys.path.insert(0, sys.argv[1])
import ui_text_codegen as gen
root = Path(sys.argv[2])
target = root / gen.CONTRACT_PATH
real_open = os.open
def replace_then_open(path, flags, *args, **kwargs):
    if Path(path) == target:
        target.unlink()
        os.mkfifo(target)
    return real_open(path, flags, *args, **kwargs)
with patch.object(gen.os, 'open', side_effect=replace_then_open):
    try:
        gen.generate(root, sys.argv[3], root.parent)
    except gen.Invalid:
        raise SystemExit(0)
raise SystemExit('Replacement was accepted')
'''
        try:
            result = subprocess.run([sys.executable, '-B', '-c', program,
                                     str(SCRIPTS), str(self.repo), self.pin],
                                    capture_output=True, timeout=3, check=False)
        except subprocess.TimeoutExpired:
            self.fail('Generator waited for a FIFO writer after input replacement')
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertEqual(list(self.work.glob('nevrotick-ui-text-*')), [])

    def test_template_identity_output_parent_and_aggregate_bounds_reject(self):
        with self.assertRaises(GEN.Invalid): GEN._emit_files(self.raw, self.pin, self.template + b'// substituted')
        with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, self.pin, self.repo)
        link = self.work / 'output-alias'
        link.symlink_to(self.work, target_is_directory=True)
        with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, self.pin, link)
        with patch.object(GEN, 'MAX_OUTPUT_BYTES', 32):
            with self.assertRaises(GEN.Invalid): GEN.generate(self.repo, self.pin, self.work)
        self.assertEqual(list(self.work.glob('nevrotick-ui-text-*')), [])

    def test_utf8_bom_duplicates_and_emoji_are_denied(self):
        malformed = [b'\xef\xbb\xbf' + self.raw, b'\xff' + self.raw,
                     self.raw.replace(b'"schema_version": 1,', b'"schema_version": 1, "\\u0073chema_version": 1,', 1)]
        emoji, _ = self.candidate(lambda data: data['messages'][0]['reference'].__setitem__('text', '\U0001f600'))
        malformed.append(emoji)
        for raw in malformed:
            with self.subTest(prefix=raw[:8]):
                with self.assertRaises(GEN.Invalid): self.emit(raw, hashlib.sha256(raw).hexdigest())

    def test_closed_schema_numeric_types_and_identifier_grammar_are_not_asserts(self):
        changes = [
            lambda data: data.__setitem__('schema_version', True),
            lambda data: data.__setitem__('gui_build_version', True),
            lambda data: data.__setitem__('text_contract_version', True),
            lambda data: data.__setitem__('catalog_schema_version', 1),
            lambda data: data['bounds'].__setitem__('MAX_MAP', 768),
            lambda data: data.__setitem__('unexpected_plugin', 'inert'),
            lambda data: data['messages'][0].__setitem__('symbol', 'BAD; panic!("metadata"); //'),
            lambda data: data['messages'][0].__setitem__('key', 'ui.bad";type.injection'),
        ]
        for change in changes:
            raw, pin = self.candidate(change)
            with self.subTest(change=change):
                with self.assertRaises(GEN.Invalid): self.emit(raw, pin)

    def test_reference_english_is_inert_and_never_emitted_into_source(self):
        sentinel = 'REFERENCE_CONTENT_SENTINEL"; panic!("payload"); //'
        raw, pin = self.candidate(lambda data: next(row for row in data['messages'] if row['active'] and row['kind'] == 'Text')['reference'].__setitem__('text', sentinel))
        files = self.emit(raw, pin)
        for name, value in files.items():
            if name.endswith(('.rs', '.slint')): self.assertNotIn(b'REFERENCE_CONTENT_SENTINEL', value)
        self.assertIn(b'REFERENCE_CONTENT_SENTINEL', files['contract-fingerprint-input.bin'])
        self.assertNotEqual(self.emit()['contract.rs'], files['contract.rs'])

    def test_binding_collisions_and_action_slot_swaps_reject(self):
        data = GEN.protected_json.read(self.raw)
        scalar = next(row for row in data['messages'] if row['active'] and row['slint'] is not None and row['slint']['slot'] is None)
        duplicate = copy.deepcopy(scalar)
        duplicate.update(key='ui.generator.duplicate', symbol='GENERATOR_DUPLICATE', ordinal=len(data['messages']) + 1)
        data['messages'].append(duplicate)
        raw = (json.dumps(data, indent=2) + '\n').encode()
        with self.assertRaises(GEN.Invalid): self.emit(raw, hashlib.sha256(raw).hexdigest())
        def swap(candidate):
            for row in candidate['messages']:
                if row['active'] and row['slint'] is not None and row['slint']['global'] == 'SourceCopy' and row['slint']['property'] == 'protocols':
                    row['slint']['slot'] = 1 - row['slint']['slot']
        raw, pin = self.candidate(swap)
        with self.assertRaises(GEN.Invalid): self.emit(raw, pin)
        slots = {row['slint']['slot'] for row in GEN.protected_json.read(self.raw)['messages']
                 if row['active'] and row['slint'] is not None and row['slint']['global'] == 'PreferencesCopy' and row['slint']['property'] == 'interval-options'}
        self.assertEqual(slots, {0, 4})
        self.assertTrue(self.emit())

    def test_optimized_python_still_rejects_code_emission_grammar_fault(self):
        raw, _ = self.candidate(lambda data: data['messages'][0].__setitem__('symbol', 'BAD; panic!("metadata"); //'))
        path = self.work / 'invalid-protected-metadata.json'
        path.write_bytes(raw)
        template = self.repo / GEN.TEMPLATE_PATH
        code = '''from pathlib import Path
import hashlib,sys
sys.path.insert(0,sys.argv[1])
import ui_text_codegen as generator
raw=Path(sys.argv[2]).read_bytes()
try: generator._emit_files(raw,hashlib.sha256(raw).hexdigest(),Path(sys.argv[3]).read_bytes())
except generator.Invalid: print('rejected')
else: raise SystemExit('fault accepted under optimized Python')
'''
        result = subprocess.run([sys.executable, '-O', '-B', '-c', code, str(SCRIPTS), str(path), str(template)], capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), 'rejected')

    def test_cli_prepares_only_an_unapproved_review_candidate(self):
        result = subprocess.run([sys.executable, '-B', str(SCRIPTS / 'generate-ui-text.py'), '--root', str(self.repo), '--expected-contract-sha256', self.pin, '--output-parent', str(self.work)], capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        answer = GEN.protected_json.read(result.stdout.encode())
        self.assertEqual(answer['status'], 'unapproved-review-candidate')
        self.assertTrue(Path(answer['output']).is_dir())


if __name__ == '__main__':
    unittest.main()
