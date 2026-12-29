"""Pure additive role/listing controls; no Rust, compiler or analyzer is executed."""
from __future__ import annotations

import copy
from contextlib import ExitStack
import difflib
import hashlib
import importlib.util
import json
import operator
from pathlib import Path
import re
import tempfile
import time
import tomllib
from types import ModuleType, SimpleNamespace
from typing import Callable
import unittest
from unittest.mock import Mock, patch

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("phase_step_controls", ROOT / "scripts/verify-core-analysis.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
ROLE = MODULE._phase_step_role()
# Legacy raw/decoder controls opt in only through fixtures that prove actual
# captured automatic discovery and aggregate absence. Current admission uses ROLE.
LEGACY_ROLE = MODULE._phase_step_legacy_decoder_role()
OWNERS = MODULE.PHASE_STEP_SUBJECTS
HISTORICAL_PARENT_RESULT_SOURCE = Path(__file__).resolve().parent / "fixtures/phase-step/phase_plan.rs.txt"
HISTORICAL_PARENT_RESULT_SHA256 = "7604ff59b5d5247d7f884e797a97c279be9df6618034a1dedd081ca7bc466e8a"

# Exact bee06c3 pre-grouping manifest, retained only for legacy decoder inputs.
# These controls never retag an old source/campaign as grouped qualification.
LEGACY_CORE_TEST_MANIFEST: bytes = b"""[package]
name = "time-core"
version = "0.0.0"
publish = false
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
description = "Pure bounded synthetic NevroTick weighted regression kernel"

[dependencies]
garde = { version = "=0.23.0", default-features = false, features = ["derive"] }
time-domain = { version = "=0.0.0", path = "../time-domain" }

[lints]
workspace = true
"""
LEGACY_CORE_TEST_MANIFEST_SHA256: str = "8b51f9fdfb2b65c757a7ad9e9c592340e2873719db14a19fddeb6747b69bcea6"
AUTOMATIC_LIBRARY_RESULT_TEST: str = (
    "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::"
    "automatic_error_diagnostics_keep_closed_text_and_original_typed_sources"
)

# Exact historical source-only preimages for fixed diagnostic specimens. No
# fixture reader needs Git history, network access, a compiler or execution.
HISTORICAL_CAUSAL_INPUTS = {
    'step_counter-56465eee.rs.txt': '56465eeebd228784ab86179606209d1c092d14f6b580e7cb8ba345deb5368f24',
    'reference_input.rs.txt': 'eb69839d93f1dfd67b403758b880008f54f039de53b9e66de82438c8bb6f4b24',
    'rate_delivery.rs.txt': '340662c46849745ce967d783be296e0f1ab38d373883b29644fa9f164ea751d6',
    'adaptive.rs.txt': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
    'adaptive_horizon.rs.txt': '0e11036470d6c08a9e5de7e881829d587130c10109976b8c15678eb329cab81e',
    'adaptive_horizon-expanded.rs.txt': '40a2ef6e91b4fc546877f26d4db29e59d3712ea0689ed521a58671475b5370ab',
    'phase_plan_lifecycle-cbd92ed6.rs.txt': 'cbd92ed6b3d7cd03dc04689e503916fb6553a5cea0f1ceaa213d14145085c0f5',
    'automatic_correction-4b974d8e.rs.txt': '4b974d8e7ab18de42bb8041f3ae57e9581384831364feecd8d45b176eec8bcea',
    'tool-manifest.json.txt': '8a156a5573626d7aebb868f257436306c79c2ff64fa3ee3b9357482363ac007d',
}


def historical_causal_bytes(name: str) -> bytes:
    """Read one bounded, hash-checked inert historical preimage for synthetic tests."""
    path: Path = HISTORICAL_PARENT_RESULT_SOURCE.parent / name
    raw: bytes = MODULE.COMMON.read_analysis_bytes(path, maximum=256 * 1024)
    if hashlib.sha256(raw).hexdigest() != HISTORICAL_CAUSAL_INPUTS[name]:
        raise ValueError("Historical synthetic diagnostic preimage hash differs: " + name)
    return raw


# Exact retained-producer diagnostic literals. Current-source decoder controls
# below do not replay/adopt that historical execution or grant kill credit.
_PHASE_STEP_CAUSAL_SPECIMENS = {'608:9': {'mutant': {'name': 'crates/time-core/src/reference_input.rs:608:9: replace '
                              "FixtureReferenceInput<'_, '_, '_, '_>::emitted_round -> NonZeroU64 with "
                              '1.try_into().unwrap()',
                      'package': 'time-core',
                      'file': 'crates/time-core/src/reference_input.rs',
                      'function': {'function_name': "FixtureReferenceInput<'_, '_, '_, '_>::emitted_round",
                                   'return_type': '-> NonZeroU64',
                                   'span': {'start': {'line': 605, 'column': 5},
                                            'end': {'line': 609, 'column': 6}}},
                      'span': {'start': {'line': 608, 'column': 9}, 'end': {'line': 608, 'column': 27}},
                      'replacement': '1.try_into().unwrap()',
                      'genre': 'FnValue'},
           'diff': '--- crates/time-core/src/reference_input.rs\n'
                   "+++ replace FixtureReferenceInput<'_, '_, '_, '_>::emitted_round -> NonZeroU64 with "
                   '1.try_into().unwrap()\n'
                   '@@ -600,11 +600,11 @@\n'
                   '     #[must_use]\n'
                   "     pub const fn combined(&self) -> &FixtureChartCombinedEstimate<'_, '_, '_> {\n"
                   '         self.combined\n'
                   '     }\n'
                   ' \n'
                   '     /// Copy the original nonzero emitted round without creating further credit.\n'
                   '     #[must_use]\n'
                   '     pub const fn emitted_round(&self) -> NonZeroU64 {\n'
                   '-        self.emitted_round\n'
                   '+        1.try_into().unwrap() /* ~ changed by cargo-mutants ~ */\n'
                   '     }\n'
                   ' }\n',
           'records': [{'reason': 'compiler-message',
                        'package_id': 'path+file:///work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core#0.0.0',
                        'manifest_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/Cargo.toml',
                        'target': {'kind': ['lib'],
                                   'crate_types': ['lib'],
                                   'name': 'time_core',
                                   'src_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/src/lib.rs',
                                   'edition': '2024',
                                   'doc': True,
                                   'doctest': True,
                                   'test': True},
                        'message': {'rendered': 'error[E0658]: cannot call conditionally-const method `<u64 '
                                                'as TryInto<NonZero<u64>>>::try_into` in constant functions\n'
                                                '   --> crates/time-core/src/reference_input.rs:608:11\n'
                                                '    |\n'
                                                '608 |         1.try_into().unwrap() /* ~ changed by '
                                                'cargo-mutants ~ */\n'
                                                '    |           ^^^^^^^^^^\n'
                                                '    |\n'
                                                '    = note: calls in constant functions are limited to '
                                                'constant functions, tuple structs and tuple variants\n'
                                                '    = note: see issue #143874 '
                                                '<https://github.com/rust-lang/rust/issues/143874> for more '
                                                'information\n'
                                                '\n',
                                    '$message_type': 'diagnostic',
                                    'children': [{'children': [],
                                                  'code': None,
                                                  'level': 'note',
                                                  'message': 'calls in constant functions are limited to '
                                                             'constant functions, tuple structs and tuple '
                                                             'variants',
                                                  'rendered': None,
                                                  'spans': []},
                                                 {'children': [],
                                                  'code': None,
                                                  'level': 'note',
                                                  'message': 'see issue #143874 '
                                                             '<https://github.com/rust-lang/rust/issues/143874> '
                                                             'for more information',
                                                  'rendered': None,
                                                  'spans': []}],
                                    'level': 'error',
                                    'message': 'cannot call conditionally-const method `<u64 as '
                                               'TryInto<NonZero<u64>>>::try_into` in constant functions',
                                    'spans': [{'byte_end': 26827,
                                               'byte_start': 26817,
                                               'column_end': 21,
                                               'column_start': 11,
                                               'expansion': None,
                                               'file_name': 'crates/time-core/src/reference_input.rs',
                                               'is_primary': True,
                                               'label': None,
                                               'line_end': 608,
                                               'line_start': 608,
                                               'suggested_replacement': None,
                                               'suggestion_applicability': None,
                                               'text': [{'highlight_end': 21,
                                                         'highlight_start': 11,
                                                         'text': '        1.try_into().unwrap() /* ~ changed '
                                                                 'by cargo-mutants ~ */'}]}],
                                    'code': {'code': 'E0658',
                                             'explanation': 'An unstable feature was used.\n'
                                                            '\n'
                                                            'Erroneous code example:\n'
                                                            '\n'
                                                            '```compile_fail,E0658\n'
                                                            'use std::intrinsics; // error: use of unstable '
                                                            'library feature `core_intrinsics`\n'
                                                            '```\n'
                                                            '\n'
                                                            "If you're using a stable or a beta version of "
                                                            "rustc, you won't be able to use\n"
                                                            'any unstable features. In order to do so, '
                                                            'please switch to a nightly version of\n'
                                                            'rustc (by using [rustup]).\n'
                                                            '\n'
                                                            "If you're using a nightly version of rustc, "
                                                            'just add the corresponding feature\n'
                                                            'to be able to use it:\n'
                                                            '\n'
                                                            '```\n'
                                                            '#![feature(core_intrinsics)]\n'
                                                            '\n'
                                                            'use std::intrinsics; // ok!\n'
                                                            '```\n'
                                                            '\n'
                                                            '[rustup]: '
                                                            'https://rust-lang.github.io/rustup/concepts/channels.html\n'}}},
                       {'reason': 'compiler-message',
                        'package_id': 'path+file:///work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core#0.0.0',
                        'manifest_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/Cargo.toml',
                        'target': {'kind': ['lib'],
                                   'crate_types': ['lib'],
                                   'name': 'time_core',
                                   'src_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/src/lib.rs',
                                   'edition': '2024',
                                   'doc': True,
                                   'doctest': True,
                                   'test': True},
                        'message': {'rendered': 'error: `TryInto` is not yet stable as a const trait\n'
                                                '   --> crates/time-core/src/reference_input.rs:608:9\n'
                                                '    |\n'
                                                '608 |         1.try_into().unwrap() /* ~ changed by '
                                                'cargo-mutants ~ */\n'
                                                '    |         ^^^^^^^^^^^^\n'
                                                '\n',
                                    '$message_type': 'diagnostic',
                                    'children': [],
                                    'level': 'error',
                                    'message': '`TryInto` is not yet stable as a const trait',
                                    'spans': [{'byte_end': 26827,
                                               'byte_start': 26815,
                                               'column_end': 21,
                                               'column_start': 9,
                                               'expansion': None,
                                               'file_name': 'crates/time-core/src/reference_input.rs',
                                               'is_primary': True,
                                               'label': None,
                                               'line_end': 608,
                                               'line_start': 608,
                                               'suggested_replacement': None,
                                               'suggestion_applicability': None,
                                               'text': [{'highlight_end': 21,
                                                         'highlight_start': 9,
                                                         'text': '        1.try_into().unwrap() /* ~ changed '
                                                                 'by cargo-mutants ~ */'}]}],
                                    'code': None}},
                       {'reason': 'compiler-message',
                        'package_id': 'path+file:///work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core#0.0.0',
                        'manifest_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/Cargo.toml',
                        'target': {'kind': ['lib'],
                                   'crate_types': ['lib'],
                                   'name': 'time_core',
                                   'src_path': '/work/tmp/cargo-mutants-source-cBg5iy.tmp/crates/time-core/src/lib.rs',
                                   'edition': '2024',
                                   'doc': True,
                                   'doctest': True,
                                   'test': True},
                        'message': {'rendered': 'error[E0015]: cannot call non-const method '
                                                '`Result::<NonZero<u64>, TryFromIntError>::unwrap` in '
                                                'constant functions\n'
                                                '   --> crates/time-core/src/reference_input.rs:608:22\n'
                                                '    |\n'
                                                '608 |         1.try_into().unwrap() /* ~ changed by '
                                                'cargo-mutants ~ */\n'
                                                '    |                      ^^^^^^^^\n'
                                                '    |\n'
                                                '    = note: calls in constant functions are limited to '
                                                'constant functions, tuple structs and tuple variants\n'
                                                '\n',
                                    '$message_type': 'diagnostic',
                                    'children': [{'children': [],
                                                  'code': None,
                                                  'level': 'note',
                                                  'message': 'calls in constant functions are limited to '
                                                             'constant functions, tuple structs and tuple '
                                                             'variants',
                                                  'rendered': None,
                                                  'spans': []}],
                                    'level': 'error',
                                    'message': 'cannot call non-const method `Result::<NonZero<u64>, '
                                               'TryFromIntError>::unwrap` in constant functions',
                                    'spans': [{'byte_end': 26836,
                                               'byte_start': 26828,
                                               'column_end': 30,
                                               'column_start': 22,
                                               'expansion': None,
                                               'file_name': 'crates/time-core/src/reference_input.rs',
                                               'is_primary': True,
                                               'label': None,
                                               'line_end': 608,
                                               'line_start': 608,
                                               'suggested_replacement': None,
                                               'suggestion_applicability': None,
                                               'text': [{'highlight_end': 30,
                                                         'highlight_start': 22,
                                                         'text': '        1.try_into().unwrap() /* ~ changed '
                                                                 'by cargo-mutants ~ */'}]}],
                                    'code': {'code': 'E0015',
                                             'explanation': 'A non-`const` function was called in a `const` '
                                                            'context.\n'
                                                            '\n'
                                                            'Erroneous code example:\n'
                                                            '\n'
                                                            '```compile_fail,E0015\n'
                                                            'fn create_some() -> Option<u8> {\n'
                                                            '    Some(1)\n'
                                                            '}\n'
                                                            '\n'
                                                            '// error: cannot call non-const function '
                                                            '`create_some` in constants\n'
                                                            'const FOO: Option<u8> = create_some();\n'
                                                            '```\n'
                                                            '\n'
                                                            'All functions used in a `const` context '
                                                            '(constant or static expression) must\n'
                                                            'be marked `const`.\n'
                                                            '\n'
                                                            'To fix this error, you can declare '
                                                            '`create_some` as a constant function:\n'
                                                            '\n'
                                                            '```\n'
                                                            '// declared as a `const` function:\n'
                                                            'const fn create_some() -> Option<u8> {\n'
                                                            '    Some(1)\n'
                                                            '}\n'
                                                            '\n'
                                                            'const FOO: Option<u8> = create_some(); // no '
                                                            'error!\n'
                                                            '```\n'}}}]},
 '324:42': {'mutant': {'name': 'crates/time-core/src/reference_input.rs:324:42: replace != with == in '
                               'reference_chart_mapping',
                       'package': 'time-core',
                       'file': 'crates/time-core/src/reference_input.rs',
                       'function': {'function_name': 'reference_chart_mapping',
                                    'return_type': '-> Result<(), FixtureReferenceInputError>',
                                    'span': {'start': {'line': 315, 'column': 1},
                                             'end': {'line': 337, 'column': 2}}},
                       'span': {'start': {'line': 324, 'column': 42}, 'end': {'line': 324, 'column': 44}},
                       'replacement': '==',
                       'genre': 'BinaryOperator'},
            'diff': '--- crates/time-core/src/reference_input.rs\n'
                    '+++ replace != with == in reference_chart_mapping\n'
                    '@@ -316,17 +316,17 @@\n'
                    ' /// # Errors\n'
                    ' /// Mapping mismatch precedes complete domain/reference mismatch; no effects occur.\n'
                    ' fn reference_chart_mapping(\n'
                    '     predecessor: &FixtureAffineChart,\n'
                    '     frames: FixtureChartFrames,\n'
                    '     domain: FixtureChartDomain,\n'
                    ' ) -> Result<(), FixtureReferenceInputError> {\n'
                    '     let predecessor_frames = predecessor.frames();\n'
                    '-    if predecessor_frames.target_frame() != frames.source_frame()\n'
                    '+    if predecessor_frames.target_frame() == /* ~ changed by cargo-mutants ~ */ '
                    'frames.source_frame()\n'
                    '         || predecessor_frames.target_generation() != frames.source_generation()\n'
                    '     {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'
                    '             source: FixtureChartError::CompositionMappingMismatch,\n'
                    '         });\n'
                    '     }\n'
                    '     if predecessor.domain() != domain {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'},
 '325:51': {'mutant': {'name': 'crates/time-core/src/reference_input.rs:325:51: replace != with == in '
                               'reference_chart_mapping',
                       'package': 'time-core',
                       'file': 'crates/time-core/src/reference_input.rs',
                       'function': {'function_name': 'reference_chart_mapping',
                                    'return_type': '-> Result<(), FixtureReferenceInputError>',
                                    'span': {'start': {'line': 315, 'column': 1},
                                             'end': {'line': 337, 'column': 2}}},
                       'span': {'start': {'line': 325, 'column': 51}, 'end': {'line': 325, 'column': 53}},
                       'replacement': '==',
                       'genre': 'BinaryOperator'},
            'diff': '--- crates/time-core/src/reference_input.rs\n'
                    '+++ replace != with == in reference_chart_mapping\n'
                    '@@ -317,17 +317,17 @@\n'
                    ' /// Mapping mismatch precedes complete domain/reference mismatch; no effects occur.\n'
                    ' fn reference_chart_mapping(\n'
                    '     predecessor: &FixtureAffineChart,\n'
                    '     frames: FixtureChartFrames,\n'
                    '     domain: FixtureChartDomain,\n'
                    ' ) -> Result<(), FixtureReferenceInputError> {\n'
                    '     let predecessor_frames = predecessor.frames();\n'
                    '     if predecessor_frames.target_frame() != frames.source_frame()\n'
                    '-        || predecessor_frames.target_generation() != frames.source_generation()\n'
                    '+        || predecessor_frames.target_generation() == /* ~ changed by cargo-mutants ~ '
                    '*/ frames.source_generation()\n'
                    '     {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'
                    '             source: FixtureChartError::CompositionMappingMismatch,\n'
                    '         });\n'
                    '     }\n'
                    '     if predecessor.domain() != domain {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'
                    '             source: FixtureChartError::CompositionDomainMismatch,\n'},
 '331:29': {'mutant': {'name': 'crates/time-core/src/reference_input.rs:331:29: replace != with == in '
                               'reference_chart_mapping',
                       'package': 'time-core',
                       'file': 'crates/time-core/src/reference_input.rs',
                       'function': {'function_name': 'reference_chart_mapping',
                                    'return_type': '-> Result<(), FixtureReferenceInputError>',
                                    'span': {'start': {'line': 315, 'column': 1},
                                             'end': {'line': 337, 'column': 2}}},
                       'span': {'start': {'line': 331, 'column': 29}, 'end': {'line': 331, 'column': 31}},
                       'replacement': '==',
                       'genre': 'BinaryOperator'},
            'diff': '--- crates/time-core/src/reference_input.rs\n'
                    '+++ replace != with == in reference_chart_mapping\n'
                    '@@ -323,17 +323,17 @@\n'
                    '     let predecessor_frames = predecessor.frames();\n'
                    '     if predecessor_frames.target_frame() != frames.source_frame()\n'
                    '         || predecessor_frames.target_generation() != frames.source_generation()\n'
                    '     {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'
                    '             source: FixtureChartError::CompositionMappingMismatch,\n'
                    '         });\n'
                    '     }\n'
                    '-    if predecessor.domain() != domain {\n'
                    '+    if predecessor.domain() == /* ~ changed by cargo-mutants ~ */ domain {\n'
                    '         return Err(FixtureReferenceInputError::Chart {\n'
                    '             source: FixtureChartError::CompositionDomainMismatch,\n'
                    '         });\n'
                    '     }\n'
                    '     Ok(())\n'
                    ' }\n'
                    ' \n'
                    ' /// Mandatory Garde context used and consumed inside the exclusive receiver.\n'},
 'rate:464:9': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:464:9: replace '
                                   'FixtureRateSettlementCursor::next_ordinal -> Option<NonZeroU64> with '
                                   'Some(1.try_into().unwrap())',
                           'package': 'time-core',
                           'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                           'function': {'function_name': 'FixtureRateSettlementCursor::next_ordinal',
                                        'return_type': '-> Option<NonZeroU64>',
                                        'span': {'start': {'line': 461, 'column': 5},
                                                 'end': {'line': 468, 'column': 6}}},
                           'span': {'start': {'line': 464, 'column': 9}, 'end': {'line': 467, 'column': 10}},
                           'replacement': 'Some(1.try_into().unwrap())',
                           'genre': 'FnValue'},
                'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                        '+++ replace FixtureRateSettlementCursor::next_ordinal -> Option<NonZeroU64> with '
                        'Some(1.try_into().unwrap())\n'
                        '@@ -456,20 +456,17 @@\n'
                        '             CursorProgress::Unresolved => FixtureRateCursorStatus::Unresolved,\n'
                        '             CursorProgress::Exhausted => FixtureRateCursorStatus::Exhausted,\n'
                        '         }\n'
                        '     }\n'
                        ' \n'
                        '     /// Copy the sole admissible local identity, absent after either terminal '
                        'state.\n'
                        '     #[must_use]\n'
                        '     pub const fn next_ordinal(&self) -> Option<NonZeroU64> {\n'
                        '-        match self.progress {\n'
                        '-            CursorProgress::Pending(value) => Some(value),\n'
                        '-            _ => None,\n'
                        '-        }\n'
                        '+        Some(1.try_into().unwrap()) /* ~ changed by cargo-mutants ~ */\n'
                        '     }\n'
                        ' \n'
                        '     /// Return the last known active endpoint without inventing Unknown delivery.\n'
                        '     #[must_use]\n'
                        '     pub const fn last_active_end(&self) -> Option<ActiveAwakeNs> {\n'
                        '         self.last_active\n'
                        '     }\n'
                        ' \n',
                'records': [{'reason': 'compiler-message',
                             'package_id': 'path+file:///work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core#0.0.0',
                             'manifest_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/Cargo.toml',
                             'target': {'kind': ['lib'],
                                        'crate_types': ['lib'],
                                        'name': 'time_core',
                                        'src_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/src/lib.rs',
                                        'edition': '2024',
                                        'doc': True,
                                        'doctest': True,
                                        'test': True},
                             'message': {'rendered': 'error[E0658]: cannot call conditionally-const method '
                                                     '`<u64 as TryInto<NonZero<u64>>>::try_into` in constant '
                                                     'functions\n'
                                                     '   --> '
                                                     'crates/time-core/src/reference_input/rate_delivery.rs:464:16\n'
                                                     '    |\n'
                                                     '464 |         Some(1.try_into().unwrap()) /* ~ changed '
                                                     'by cargo-mutants ~ */\n'
                                                     '    |                ^^^^^^^^^^\n'
                                                     '    |\n'
                                                     '    = note: calls in constant functions are limited to '
                                                     'constant functions, tuple structs and tuple variants\n'
                                                     '    = note: see issue #143874 '
                                                     '<https://github.com/rust-lang/rust/issues/143874> for '
                                                     'more information\n'
                                                     '\n',
                                         '$message_type': 'diagnostic',
                                         'children': [{'children': [],
                                                       'code': None,
                                                       'level': 'note',
                                                       'message': 'calls in constant functions are limited '
                                                                  'to constant functions, tuple structs and '
                                                                  'tuple variants',
                                                       'rendered': None,
                                                       'spans': []},
                                                      {'children': [],
                                                       'code': None,
                                                       'level': 'note',
                                                       'message': 'see issue #143874 '
                                                                  '<https://github.com/rust-lang/rust/issues/143874> '
                                                                  'for more information',
                                                       'rendered': None,
                                                       'spans': []}],
                                         'level': 'error',
                                         'message': 'cannot call conditionally-const method `<u64 as '
                                                    'TryInto<NonZero<u64>>>::try_into` in constant functions',
                                         'spans': [{'byte_end': 18464,
                                                    'byte_start': 18454,
                                                    'column_end': 26,
                                                    'column_start': 16,
                                                    'expansion': None,
                                                    'file_name': 'crates/time-core/src/reference_input/rate_delivery.rs',
                                                    'is_primary': True,
                                                    'label': None,
                                                    'line_end': 464,
                                                    'line_start': 464,
                                                    'suggested_replacement': None,
                                                    'suggestion_applicability': None,
                                                    'text': [{'highlight_end': 26,
                                                              'highlight_start': 16,
                                                              'text': '        Some(1.try_into().unwrap()) '
                                                                      '/* ~ changed by cargo-mutants ~ '
                                                                      '*/'}]}],
                                         'code': {'code': 'E0658',
                                                  'explanation': 'An unstable feature was used.\n'
                                                                 '\n'
                                                                 'Erroneous code example:\n'
                                                                 '\n'
                                                                 '```compile_fail,E0658\n'
                                                                 'use std::intrinsics; // error: use of '
                                                                 'unstable library feature '
                                                                 '`core_intrinsics`\n'
                                                                 '```\n'
                                                                 '\n'
                                                                 "If you're using a stable or a beta version "
                                                                 "of rustc, you won't be able to use\n"
                                                                 'any unstable features. In order to do so, '
                                                                 'please switch to a nightly version of\n'
                                                                 'rustc (by using [rustup]).\n'
                                                                 '\n'
                                                                 "If you're using a nightly version of "
                                                                 'rustc, just add the corresponding feature\n'
                                                                 'to be able to use it:\n'
                                                                 '\n'
                                                                 '```\n'
                                                                 '#![feature(core_intrinsics)]\n'
                                                                 '\n'
                                                                 'use std::intrinsics; // ok!\n'
                                                                 '```\n'
                                                                 '\n'
                                                                 '[rustup]: '
                                                                 'https://rust-lang.github.io/rustup/concepts/channels.html\n'}}},
                            {'reason': 'compiler-message',
                             'package_id': 'path+file:///work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core#0.0.0',
                             'manifest_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/Cargo.toml',
                             'target': {'kind': ['lib'],
                                        'crate_types': ['lib'],
                                        'name': 'time_core',
                                        'src_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/src/lib.rs',
                                        'edition': '2024',
                                        'doc': True,
                                        'doctest': True,
                                        'test': True},
                             'message': {'rendered': 'error: `TryInto` is not yet stable as a const trait\n'
                                                     '   --> '
                                                     'crates/time-core/src/reference_input/rate_delivery.rs:464:14\n'
                                                     '    |\n'
                                                     '464 |         Some(1.try_into().unwrap()) /* ~ changed '
                                                     'by cargo-mutants ~ */\n'
                                                     '    |              ^^^^^^^^^^^^\n'
                                                     '\n',
                                         '$message_type': 'diagnostic',
                                         'children': [],
                                         'level': 'error',
                                         'message': '`TryInto` is not yet stable as a const trait',
                                         'spans': [{'byte_end': 18464,
                                                    'byte_start': 18452,
                                                    'column_end': 26,
                                                    'column_start': 14,
                                                    'expansion': None,
                                                    'file_name': 'crates/time-core/src/reference_input/rate_delivery.rs',
                                                    'is_primary': True,
                                                    'label': None,
                                                    'line_end': 464,
                                                    'line_start': 464,
                                                    'suggested_replacement': None,
                                                    'suggestion_applicability': None,
                                                    'text': [{'highlight_end': 26,
                                                              'highlight_start': 14,
                                                              'text': '        Some(1.try_into().unwrap()) '
                                                                      '/* ~ changed by cargo-mutants ~ '
                                                                      '*/'}]}],
                                         'code': None}},
                            {'reason': 'compiler-message',
                             'package_id': 'path+file:///work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core#0.0.0',
                             'manifest_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/Cargo.toml',
                             'target': {'kind': ['lib'],
                                        'crate_types': ['lib'],
                                        'name': 'time_core',
                                        'src_path': '/work/tmp/cargo-mutants-source-847ijm.tmp/crates/time-core/src/lib.rs',
                                        'edition': '2024',
                                        'doc': True,
                                        'doctest': True,
                                        'test': True},
                             'message': {'rendered': 'error[E0015]: cannot call non-const method '
                                                     '`Result::<NonZero<u64>, TryFromIntError>::unwrap` in '
                                                     'constant functions\n'
                                                     '   --> '
                                                     'crates/time-core/src/reference_input/rate_delivery.rs:464:27\n'
                                                     '    |\n'
                                                     '464 |         Some(1.try_into().unwrap()) /* ~ changed '
                                                     'by cargo-mutants ~ */\n'
                                                     '    |                           ^^^^^^^^\n'
                                                     '    |\n'
                                                     '    = note: calls in constant functions are limited to '
                                                     'constant functions, tuple structs and tuple variants\n'
                                                     '\n',
                                         '$message_type': 'diagnostic',
                                         'children': [{'children': [],
                                                       'code': None,
                                                       'level': 'note',
                                                       'message': 'calls in constant functions are limited '
                                                                  'to constant functions, tuple structs and '
                                                                  'tuple variants',
                                                       'rendered': None,
                                                       'spans': []}],
                                         'level': 'error',
                                         'message': 'cannot call non-const method `Result::<NonZero<u64>, '
                                                    'TryFromIntError>::unwrap` in constant functions',
                                         'spans': [{'byte_end': 18473,
                                                    'byte_start': 18465,
                                                    'column_end': 35,
                                                    'column_start': 27,
                                                    'expansion': None,
                                                    'file_name': 'crates/time-core/src/reference_input/rate_delivery.rs',
                                                    'is_primary': True,
                                                    'label': None,
                                                    'line_end': 464,
                                                    'line_start': 464,
                                                    'suggested_replacement': None,
                                                    'suggestion_applicability': None,
                                                    'text': [{'highlight_end': 35,
                                                              'highlight_start': 27,
                                                              'text': '        Some(1.try_into().unwrap()) '
                                                                      '/* ~ changed by cargo-mutants ~ '
                                                                      '*/'}]}],
                                         'code': {'code': 'E0015',
                                                  'explanation': 'A non-`const` function was called in a '
                                                                 '`const` context.\n'
                                                                 '\n'
                                                                 'Erroneous code example:\n'
                                                                 '\n'
                                                                 '```compile_fail,E0015\n'
                                                                 'fn create_some() -> Option<u8> {\n'
                                                                 '    Some(1)\n'
                                                                 '}\n'
                                                                 '\n'
                                                                 '// error: cannot call non-const function '
                                                                 '`create_some` in constants\n'
                                                                 'const FOO: Option<u8> = create_some();\n'
                                                                 '```\n'
                                                                 '\n'
                                                                 'All functions used in a `const` context '
                                                                 '(constant or static expression) must\n'
                                                                 'be marked `const`.\n'
                                                                 '\n'
                                                                 'To fix this error, you can declare '
                                                                 '`create_some` as a constant function:\n'
                                                                 '\n'
                                                                 '```\n'
                                                                 '// declared as a `const` function:\n'
                                                                 'const fn create_some() -> Option<u8> {\n'
                                                                 '    Some(1)\n'
                                                                 '}\n'
                                                                 '\n'
                                                                 'const FOO: Option<u8> = create_some(); // '
                                                                 'no error!\n'
                                                                 '```\n'}}}]},
 'rate:546:9': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:546:9: replace '
                                   'FixtureRateSettlementCompletion::replacement -> '
                                   'Result<Option<&FixtureAffineChart>, FixtureChartError> with Ok(None)',
                           'package': 'time-core',
                           'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                           'function': {'function_name': 'FixtureRateSettlementCompletion::replacement',
                                        'return_type': '-> Result<Option<&FixtureAffineChart>, '
                                                       'FixtureChartError>',
                                        'span': {'start': {'line': 542, 'column': 5},
                                                 'end': {'line': 551, 'column': 6}}},
                           'span': {'start': {'line': 546, 'column': 9}, 'end': {'line': 550, 'column': 10}},
                           'replacement': 'Ok(None)',
                           'genre': 'FnValue'},
                'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                        '+++ replace FixtureRateSettlementCompletion::replacement -> '
                        'Result<Option<&FixtureAffineChart>, FixtureChartError> with Ok(None)\n'
                        '@@ -538,21 +538,17 @@\n'
                        '     pub const fn kind(&self) -> FixtureRateSettlementKind {\n'
                        '         self.kind\n'
                        '     }\n'
                        ' \n'
                        '     /// Borrow the replacement, explicit absence or original bounded failure.\n'
                        '     /// # Errors\n'
                        '     /// Preserve post-admission integration/bound/composition failure; no retry.\n'
                        '     pub const fn replacement(&self) -> Result<Option<&FixtureAffineChart>, '
                        'FixtureChartError> {\n'
                        '-        match &self.replacement {\n'
                        '-            Ok(Some(chart)) => Ok(Some(chart)),\n'
                        '-            Ok(None) => Ok(None),\n'
                        '-            Err(error) => Err(*error),\n'
                        '-        }\n'
                        '+        Ok(None) /* ~ changed by cargo-mutants ~ */\n'
                        '     }\n'
                        ' \n'
                        '     /// Consume this result and transfer the same checked replacement or failure.\n'
                        '     /// # Errors\n'
                        '     /// Preserve the original admitted failure without restoring either owner.\n'
                        '     pub fn into_replacement(self) -> Result<Option<FixtureAffineChart>, '
                        'FixtureChartError> {\n'
                        '         self.replacement\n'
                        '     }\n',
                'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'body': 'Error: Invariant',
                                     'section_sha256': 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'}]},
 'rate:608:9': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:608:9: replace && '
                                   'with || in known_relationship',
                           'package': 'time-core',
                           'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                           'function': {'function_name': 'known_relationship',
                                        'return_type': '-> Result<(), FixtureRateDeliveryError>',
                                        'span': {'start': {'line': 588, 'column': 1},
                                                 'end': {'line': 618, 'column': 2}}},
                           'span': {'start': {'line': 608, 'column': 9}, 'end': {'line': 608, 'column': 11}},
                           'replacement': '||',
                           'genre': 'BinaryOperator'},
                'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                        '+++ replace && with || in known_relationship\n'
                        '@@ -600,17 +600,17 @@\n'
                        '     FixtureChartFrames::new(\n'
                        '         first.source_frame(),\n'
                        '         first.source_generation(),\n'
                        '         interval.frames.target_frame(),\n'
                        '         interval.frames.target_generation(),\n'
                        '     )\n'
                        '     .map_err(|source| FixtureRateDeliveryError::Chart { source })?;\n'
                        '     if let Some(last) = cursor.last_active\n'
                        '-        && interval.span.active.0 < last\n'
                        '+        || /* ~ changed by cargo-mutants ~ */ interval.span.active.0 < last\n'
                        '     {\n'
                        '         return Err(FixtureRateDeliveryError::ActiveOverlap);\n'
                        '     }\n'
                        '     if let Some(last) = cursor.last_monotonic\n'
                        '         && interval.span.effective.0 < last\n'
                        '     {\n'
                        '         return Err(FixtureRateDeliveryError::MonotonicOverlap);\n'
                        '     }\n',
                'records': [{'reason': 'compiler-message',
                             'package_id': 'path+file:///work/tmp/cargo-mutants-source-NWsXcH.tmp/crates/time-core#0.0.0',
                             'manifest_path': '/work/tmp/cargo-mutants-source-NWsXcH.tmp/crates/time-core/Cargo.toml',
                             'target': {'kind': ['lib'],
                                        'crate_types': ['lib'],
                                        'name': 'time_core',
                                        'src_path': '/work/tmp/cargo-mutants-source-NWsXcH.tmp/crates/time-core/src/lib.rs',
                                        'edition': '2024',
                                        'doc': True,
                                        'doctest': True,
                                        'test': True},
                             'message': {'rendered': 'error: `||` operators are not supported in let chain '
                                                     'conditions\n'
                                                     '   --> '
                                                     'crates/time-core/src/reference_input/rate_delivery.rs:608:9\n'
                                                     '    |\n'
                                                     '608 |         || /* ~ changed by cargo-mutants ~ */ '
                                                     'interval.span.active.0 < last\n'
                                                     '    |         ^^\n'
                                                     '\n',
                                         '$message_type': 'diagnostic',
                                         'children': [],
                                         'level': 'error',
                                         'message': '`||` operators are not supported in let chain '
                                                    'conditions',
                                         'spans': [{'byte_end': 24271,
                                                    'byte_start': 24269,
                                                    'column_end': 11,
                                                    'column_start': 9,
                                                    'expansion': None,
                                                    'file_name': 'crates/time-core/src/reference_input/rate_delivery.rs',
                                                    'is_primary': True,
                                                    'label': None,
                                                    'line_end': 608,
                                                    'line_start': 608,
                                                    'suggested_replacement': None,
                                                    'suggestion_applicability': None,
                                                    'text': [{'highlight_end': 11,
                                                              'highlight_start': 9,
                                                              'text': '        || /* ~ changed by '
                                                                      'cargo-mutants ~ */ '
                                                                      'interval.span.active.0 < last'}]}],
                                         'code': None}}]},
 'rate:613:9': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:613:9: replace && '
                                   'with || in known_relationship',
                           'package': 'time-core',
                           'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                           'function': {'function_name': 'known_relationship',
                                        'return_type': '-> Result<(), FixtureRateDeliveryError>',
                                        'span': {'start': {'line': 588, 'column': 1},
                                                 'end': {'line': 618, 'column': 2}}},
                           'span': {'start': {'line': 613, 'column': 9}, 'end': {'line': 613, 'column': 11}},
                           'replacement': '||',
                           'genre': 'BinaryOperator'},
                'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                        '+++ replace && with || in known_relationship\n'
                        '@@ -605,17 +605,17 @@\n'
                        '     )\n'
                        '     .map_err(|source| FixtureRateDeliveryError::Chart { source })?;\n'
                        '     if let Some(last) = cursor.last_active\n'
                        '         && interval.span.active.0 < last\n'
                        '     {\n'
                        '         return Err(FixtureRateDeliveryError::ActiveOverlap);\n'
                        '     }\n'
                        '     if let Some(last) = cursor.last_monotonic\n'
                        '-        && interval.span.effective.0 < last\n'
                        '+        || /* ~ changed by cargo-mutants ~ */ interval.span.effective.0 < last\n'
                        '     {\n'
                        '         return Err(FixtureRateDeliveryError::MonotonicOverlap);\n'
                        '     }\n'
                        '     Ok(())\n'
                        ' }\n'
                        ' \n'
                        ' /// Admit the whole live relationship and calculate checked nonwrapping progress.\n'
                        ' /// # Errors\n',
                'records': [{'reason': 'compiler-message',
                             'package_id': 'path+file:///work/tmp/cargo-mutants-source-a286Jz.tmp/crates/time-core#0.0.0',
                             'manifest_path': '/work/tmp/cargo-mutants-source-a286Jz.tmp/crates/time-core/Cargo.toml',
                             'target': {'kind': ['lib'],
                                        'crate_types': ['lib'],
                                        'name': 'time_core',
                                        'src_path': '/work/tmp/cargo-mutants-source-a286Jz.tmp/crates/time-core/src/lib.rs',
                                        'edition': '2024',
                                        'doc': True,
                                        'doctest': True,
                                        'test': True},
                             'message': {'rendered': 'error: `||` operators are not supported in let chain '
                                                     'conditions\n'
                                                     '   --> '
                                                     'crates/time-core/src/reference_input/rate_delivery.rs:613:9\n'
                                                     '    |\n'
                                                     '613 |         || /* ~ changed by cargo-mutants ~ */ '
                                                     'interval.span.effective.0 < last\n'
                                                     '    |         ^^\n'
                                                     '\n',
                                         '$message_type': 'diagnostic',
                                         'children': [],
                                         'level': 'error',
                                         'message': '`||` operators are not supported in let chain '
                                                    'conditions',
                                         'spans': [{'byte_end': 24431,
                                                    'byte_start': 24429,
                                                    'column_end': 11,
                                                    'column_start': 9,
                                                    'expansion': None,
                                                    'file_name': 'crates/time-core/src/reference_input/rate_delivery.rs',
                                                    'is_primary': True,
                                                    'label': None,
                                                    'line_end': 613,
                                                    'line_start': 613,
                                                    'suggested_replacement': None,
                                                    'suggestion_applicability': None,
                                                    'text': [{'highlight_end': 11,
                                                              'highlight_start': 9,
                                                              'text': '        || /* ~ changed by '
                                                                      'cargo-mutants ~ */ '
                                                                      'interval.span.effective.0 < last'}]}],
                                         'code': None}}]},
 'rate:800:40': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:800:40: replace '
                                    '!= with == in '
                                    "FixtureReferenceInputState<'_>::receive_baseline_settlement",
                            'package': 'time-core',
                            'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                            'function': {'function_name': "FixtureReferenceInputState<'_>::receive_baseline_settlement",
                                         'return_type': '-> Result<FixtureRateSettlementCompletion, '
                                                        'FixtureRateDeliveryError>',
                                         'span': {'start': {'line': 788, 'column': 5},
                                                  'end': {'line': 823, 'column': 6}}},
                            'span': {'start': {'line': 800, 'column': 40},
                                     'end': {'line': 800, 'column': 42}},
                            'replacement': '==',
                            'genre': 'BinaryOperator'},
                 'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                         '+++ replace != with == in '
                         "FixtureReferenceInputState<'_>::receive_baseline_settlement\n"
                         '@@ -792,17 +792,17 @@\n'
                         '     /// Reject the complete frame chain before existing current-state admission.\n'
                         '     fn receive_baseline_settlement(\n'
                         '         &mut self,\n'
                         '         cursor: &mut FixtureRateSettlementCursor,\n'
                         '         predecessor: &FixtureAffineChart,\n'
                         '         interval: FixtureSettledRateInterval,\n'
                         '         final_frames: FixtureChartFrames,\n'
                         '     ) -> Result<FixtureRateSettlementCompletion, FixtureRateDeliveryError> {\n'
                         '-        if final_frames.source_frame() != interval.frames.target_frame()\n'
                         '+        if final_frames.source_frame() == /* ~ changed by cargo-mutants ~ */ '
                         'interval.frames.target_frame()\n'
                         '             || final_frames.source_generation() != '
                         'interval.frames.target_generation()\n'
                         '         {\n'
                         '             return Err(FixtureRateDeliveryError::Chart {\n'
                         '                 source: FixtureChartError::CompositionMappingMismatch,\n'
                         '             });\n'
                         '         }\n'
                         '         let first = predecessor.frames();\n'
                         '         FixtureChartFrames::new(\n',
                 'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                      'body': 'Error: Custom { kind: Other, error: "numeric failure cannot '
                                              'undo a Known step" }',
                                      'section_sha256': 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'}]},
 'rate:801:49': {'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery.rs:801:49: replace '
                                    '!= with == in '
                                    "FixtureReferenceInputState<'_>::receive_baseline_settlement",
                            'package': 'time-core',
                            'file': 'crates/time-core/src/reference_input/rate_delivery.rs',
                            'function': {'function_name': "FixtureReferenceInputState<'_>::receive_baseline_settlement",
                                         'return_type': '-> Result<FixtureRateSettlementCompletion, '
                                                        'FixtureRateDeliveryError>',
                                         'span': {'start': {'line': 788, 'column': 5},
                                                  'end': {'line': 823, 'column': 6}}},
                            'span': {'start': {'line': 801, 'column': 49},
                                     'end': {'line': 801, 'column': 51}},
                            'replacement': '==',
                            'genre': 'BinaryOperator'},
                 'diff': '--- crates/time-core/src/reference_input/rate_delivery.rs\n'
                         '+++ replace != with == in '
                         "FixtureReferenceInputState<'_>::receive_baseline_settlement\n"
                         '@@ -793,17 +793,17 @@\n'
                         '     fn receive_baseline_settlement(\n'
                         '         &mut self,\n'
                         '         cursor: &mut FixtureRateSettlementCursor,\n'
                         '         predecessor: &FixtureAffineChart,\n'
                         '         interval: FixtureSettledRateInterval,\n'
                         '         final_frames: FixtureChartFrames,\n'
                         '     ) -> Result<FixtureRateSettlementCompletion, FixtureRateDeliveryError> {\n'
                         '         if final_frames.source_frame() != interval.frames.target_frame()\n'
                         '-            || final_frames.source_generation() != '
                         'interval.frames.target_generation()\n'
                         '+            || final_frames.source_generation() == /* ~ changed by cargo-mutants '
                         '~ */ interval.frames.target_generation()\n'
                         '         {\n'
                         '             return Err(FixtureRateDeliveryError::Chart {\n'
                         '                 source: FixtureChartError::CompositionMappingMismatch,\n'
                         '             });\n'
                         '         }\n'
                         '         let first = predecessor.frames();\n'
                         '         FixtureChartFrames::new(\n'
                         '             first.source_frame(),\n',
                 'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                      'body': 'Error: Custom { kind: Other, error: "numeric failure cannot '
                                              'undo a Known step" }',
                                      'section_sha256': 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'}]}}

def synthetic_policy():
    """Explicit synthetic metadata, never current-product or native-execution facts."""
    return {
        **copy.deepcopy(MODULE.PHASE_STEP_FIXED),
        "source_file_count": 1, "candidate_sha256": "a" * 64,
        "inputs_sha256": {}, "mutation_inventories": {}, "mutation_equivalences": [],
        "test_inventories": {"baseline": [], "coverage": []},
        "scope": "Synthetic pure Python role-admission fixture; no product qualification.",
    }


def reviewed_maps(count=100):
    """Synthetic whole-file descriptors; no real generated variants are claimed."""
    return {owner: {"count": count, "sha256": "b" * 64} for owner in OWNERS}


def capture_reviewed_test(root: Path, identity: dict[str, str], source: str, fixture: str) -> None:
    """Supply a hash-checked historical guard or Result owner only to its decoder."""
    raw: bytes = historical_causal_bytes(fixture)
    path: Path = root / source
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(raw)
    identity[source] = hashlib.sha256(raw).hexdigest()


def capture_current_core_source(root: Path) -> dict[str, str]:
    """Capture actual grouped layout bytes inside a temporary decoder fixture.

    The mocked product-admission tests retain their synthetic policy authority;
    this helper supplies no Rust execution or complete-product admission claim.
    """
    identity: dict[str, str] = {}
    paths: list[Path] = sorted((ROOT / "crates/time-core").rglob("*.rs"))
    paths.extend(ROOT / name for name in (
        "crates/time-core/Cargo.toml", "scripts/core-test-layout.py"))
    source: Path
    for source in paths:
        name: str = source.relative_to(ROOT).as_posix()
        path: Path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        raw: bytes = source.read_bytes()
        path.write_bytes(raw)
        identity[name] = hashlib.sha256(raw).hexdigest()
    return identity


def synthetic_rosters():
    """Construct minimum source-owned example names, not observed native identities."""
    native = sorted(MODULE._conditioned_required_test_names(ROLE) | {"synthetic_extra_ordinary_neighbor"})
    docs = []
    for filename, owner, negative, count in ROLE.required_doctests:
        docs.extend(f"{filename} - {owner} (line {line + 1})" + (" - compile fail" if negative else "")
                    for line in range(count))
    return {"baseline": sorted([*native, *docs]), "coverage": native}


def campaign_policy():
    """Synthetic complete prerequisites; no real campaign or passing result."""
    policy = synthetic_policy()
    policy.update(campaigns_admitted=True, mutation_inventories=reviewed_maps(),
                  test_inventories=synthetic_rosters(),
                  inputs_sha256={name: "c" * 64 for name in ROLE.bound_inputs})
    return policy


def arguments(lane, **changes):
    """Exact argument shape with a nonexistent output; execution is always mocked."""
    values = dict(subject="phase_step", lane=lane, tool_admission_profile="stable-core",
                  inventory_admission=None, cohort_plan=None, cohort_id=None, cohort_receipt=[],
                  vendor_dir=Path("/synthetic/vendor"), output_dir=Path("/synthetic/never-created"))
    return SimpleNamespace(**(values | changes))


def listing(names):
    """Literal native --list shape only; this is not a successful test transcript."""
    return "".join(name + ": test\n" for name in names) + f"\n{len(names)} tests, 0 benchmarks\n"


def literal_fixture(directory, data=None, *, filename="crates/time-core/src/lib.rs"):
    """Pinned literal-comment parser data, without any compiled Rust/source claim."""
    if data is None:
        data = (b"//! ```\n//! let healthy = 1;\n//! ```\n//!\n"
                b"/// ```compile_fail,E0451\n/// unavailable();\n/// ```\n")
    root = Path(directory)
    path = root / filename
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return root, {filename: hashlib.sha256(data).hexdigest()}


def bound_fixture(directory, *, pending=True):
    """Build an isolated fake source map for policy mechanics, never the checkout."""
    root = Path(directory)
    for name in ROLE.bound_inputs:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("// synthetic bound-input fixture; no executable Rust\n")
    captured_layout: dict[str, str] = capture_current_core_source(root)
    manifest = root / "policy/verification-manifest.toml"
    manifest.write_text("critical_files = " + json.dumps(list(OWNERS.values())) + "\nsecurity_modules = [\n"
                        + "".join('{ package = "time-core", files = [' + json.dumps(name) + "] },\n"
                                  for name in OWNERS.values()) + "]\n")
    policy = synthetic_policy()
    identity = {"synthetic_product_fixture": "c" * 64, **captured_layout}
    policy["source_file_count"] = len(identity)
    policy["candidate_sha256"] = MODULE.COMMON.canonical_sha256(identity)
    policy["inputs_sha256"] = {name: hashlib.sha256((root / name).read_bytes()).hexdigest()
                               for name in ROLE.bound_inputs}
    if not pending:
        policy["test_inventories"] = synthetic_rosters()
    path = root / MODULE.PHASE_STEP_POLICY
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(policy))
    return root, policy, identity


# Exact reduced failure sections/diffs from fourteen retained producer-reader
# refusals. Unit controls bind current reviewed test owners separately; their
# diagnostic literals are not current-candidate execution evidence.
_PHASE_STEP_PARENT_CAUSAL_SPECIMENS = {'899:50:==': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:899:50: replace < '
                       'with == in now_relationship',
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 179,
                                     'column': 23,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '899:50:<=': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:899:50: replace < '
                       'with <= in now_relationship',
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 179,
                                     'column': 23,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '909:53:==': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:909:53: replace < '
                       'with == in now_relationship',
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 179,
                                     'column': 23,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '909:53:<=': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:909:53: replace < '
                       'with <= in now_relationship',
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 179,
                                     'column': 23,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '1841:9:None': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1841:9: replace '
                         "FixturePhaseRetirement<'producer>::cursor -> Option<&FixtureRateSettlementCursor> "
                         'with None',
                 'guard_assertions': [],
                 'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1841:9: '
                                    "replace FixturePhaseRetirement<'producer>::cursor -> "
                                    'Option<&FixtureRateSettlementCursor> with None',
                            'package': 'time-core',
                            'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                            'function': {'function_name': "FixturePhaseRetirement<'producer>::cursor",
                                         'return_type': '-> Option<&FixtureRateSettlementCursor>',
                                         'span': {'start': {'line': 1838, 'column': 5},
                                                  'end': {'line': 1842, 'column': 6}}},
                            'span': {'start': {'line': 1841, 'column': 9},
                                     'end': {'line': 1841, 'column': 54}},
                            'replacement': 'None',
                            'genre': 'FnValue'},
                 'diff': '--- crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                         "+++ replace FixturePhaseRetirement<'producer>::cursor -> "
                         'Option<&FixtureRateSettlementCursor> with None\n'
                         '@@ -1833,17 +1833,17 @@\n'
                         '     /// Borrow the original typed known terminal event, including its delivered '
                         'span.\n'
                         '     #[must_use]\n'
                         '     pub const fn event(&self) -> &FixtureRateSettlement {\n'
                         '         &self.event\n'
                         '     }\n'
                         '     /// Borrow the real cursor only until the take-once transfer consumes it.\n'
                         '     #[must_use]\n'
                         '     pub fn cursor(&self) -> Option<&FixtureRateSettlementCursor> {\n'
                         '-        self.continuation.as_ref().map(|v| &v.cursor)\n'
                         '+        None /* ~ changed by cargo-mutants ~ */\n'
                         '     }\n'
                         '     /// Historical original source metadata survives a successful transfer.\n'
                         '     #[must_use]\n'
                         '     pub const fn provenance(&self) -> Option<&FixturePhaseProvenance> {\n'
                         '         self.provenance.as_ref()\n'
                         '     }\n'
                         '     /// Copy the historical accounted remainder, even if policy prohibits its '
                         'use.\n'
                         '     #[must_use]\n',
                 'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                      'body': 'Error: Custom { kind: Other, error: "lost committed cursor" }',
                                      'section_sha256': '96594ec657989e81b395b90c9891ce7c89f4d51312e6be72311f369a577b031a'}]},
 '1846:9:None': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1846:9: replace '
                         "FixturePhaseRetirement<'producer>::provenance -> Option<&FixturePhaseProvenance> "
                         'with None',
                 'guard_assertions': [],
                 'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1846:9: '
                                    "replace FixturePhaseRetirement<'producer>::provenance -> "
                                    'Option<&FixturePhaseProvenance> with None',
                            'package': 'time-core',
                            'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                            'function': {'function_name': "FixturePhaseRetirement<'producer>::provenance",
                                         'return_type': '-> Option<&FixturePhaseProvenance>',
                                         'span': {'start': {'line': 1843, 'column': 5},
                                                  'end': {'line': 1847, 'column': 6}}},
                            'span': {'start': {'line': 1846, 'column': 9},
                                     'end': {'line': 1846, 'column': 33}},
                            'replacement': 'None',
                            'genre': 'FnValue'},
                 'diff': '--- crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                         "+++ replace FixturePhaseRetirement<'producer>::provenance -> "
                         'Option<&FixturePhaseProvenance> with None\n'
                         '@@ -1838,17 +1838,17 @@\n'
                         '     /// Borrow the real cursor only until the take-once transfer consumes it.\n'
                         '     #[must_use]\n'
                         '     pub fn cursor(&self) -> Option<&FixtureRateSettlementCursor> {\n'
                         '         self.continuation.as_ref().map(|v| &v.cursor)\n'
                         '     }\n'
                         '     /// Historical original source metadata survives a successful transfer.\n'
                         '     #[must_use]\n'
                         '     pub const fn provenance(&self) -> Option<&FixturePhaseProvenance> {\n'
                         '-        self.provenance.as_ref()\n'
                         '+        None /* ~ changed by cargo-mutants ~ */\n'
                         '     }\n'
                         '     /// Copy the historical accounted remainder, even if policy prohibits its '
                         'use.\n'
                         '     #[must_use]\n'
                         '     pub fn remaining_phase_seconds(&self) -> Option<f64> {\n'
                         '         self.debt.as_ref().ok().map(PhaseDebt::point)\n'
                         '     }\n'
                         '     /// Copy the separately retained historical numerical bound.\n'
                         '     #[must_use]\n',
                 'result_sections': [{'test': 'step_diagnostics::matched_step_retirement_diagnostics_preserve_provenance_after_sole_transfer',
                                      'body': 'Error: Custom { kind: Other, error: "retirement lost its '
                                              'original source metadata" }',
                                      'section_sha256': 'b534431700ca0977625293205c1ecbb5c8e62f68b72e3d7316e97429df280cb9'}]},
 '1919:34:==': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1919:34: replace '
                        "!= with == in FixturePhaseRetirement<'producer>::admit_transfer",
                'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                      'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                      'line': 179,
                                      'column': 23,
                                      'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                 'phase owner refused")'}]},
 '2033:46:<': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:2033:46: replace > '
                       "with < in FixturePhaseRetirement<'producer>::resume_fresh",
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 179,
                                     'column': 23,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '2193:17:==': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:2193:17: replace '
                        '!= with == in ControllerRatioWitness::admits',
                'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                      'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                      'line': 124,
                                      'column': 5,
                                      'message': 'valid NoEffect fixture was refused: Some("fixture '
                                                 'baseline: clock map refused")'}]},
 '3111:47:<': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3111:47: replace >= '
                       "with < in FixturePhasePlanOwner<'producer, 'chart>::settle_baseline",
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 195,
                                     'column': 5,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'},
                                    {'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 158,
                                     'column': 18,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '3112:42:<': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3112:42: replace >= '
                       "with < in FixturePhasePlanOwner<'producer, 'chart>::settle_baseline",
               'guard_assertions': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 195,
                                     'column': 5,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'},
                                    {'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                     'source': 'crates/time-core/src/reference_input/rate_delivery/../../../tests/private/step_counter.rs',
                                     'line': 158,
                                     'column': 18,
                                     'message': 'valid NoEffect fixture was refused: Some("fixture step: '
                                                'phase owner refused")'}]},
 '3154:20:false': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3154:20: '
                           'replace match guard now.monotonic <= issued.map.valid_until with false in '
                           "FixturePhasePlanOwner<'producer, 'chart>::baseline_terminal_relation",
                   'guard_assertions': [],
                   'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3154:20: '
                                      'replace match guard now.monotonic <= issued.map.valid_until with '
                                      "false in FixturePhasePlanOwner<'producer, "
                                      "'chart>::baseline_terminal_relation",
                              'package': 'time-core',
                              'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                              'function': {'function_name': "FixturePhasePlanOwner<'producer, "
                                                            "'chart>::baseline_terminal_relation",
                                           'return_type': '-> Result<Option<ControllerClockRelation>, '
                                                          'FixtureBaselineError>',
                                           'span': {'start': {'line': 3133, 'column': 5},
                                                    'end': {'line': 3170, 'column': 6}}},
                              'span': {'start': {'line': 3154, 'column': 20},
                                       'end': {'line': 3154, 'column': 59}},
                              'replacement': 'false',
                              'genre': 'MatchArmGuard'},
                   'diff': '--- crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                           '+++ replace match guard now.monotonic <= issued.map.valid_until with false in '
                           "FixturePhasePlanOwner<'producer, 'chart>::baseline_terminal_relation\n"
                           '@@ -3146,17 +3146,17 @@\n'
                           '             {\n'
                           '                 Some(FixturePhaseNow::new(\n'
                           '                     receipt.delivery.context,\n'
                           '                     receipt.delivery.span.active.1,\n'
                           '                     receipt.delivery.span.effective.1,\n'
                           '                 ))\n'
                           '             }\n'
                           '             FixtureBaselineFeedback::ProvenNoEffect { .. }\n'
                           '-                if now.monotonic <= issued.map.valid_until =>\n'
                           '+                if false /* ~ changed by cargo-mutants ~ */ =>\n'
                           '             {\n'
                           '                 Some(now)\n'
                           '             }\n'
                           '             _ => None,\n'
                           '         };\n'
                           '         match (self.clock_relation, observed) {\n'
                           '             (Some(relation), Some(now)) => relation\n'
                           '                 .observe(\n',
                   'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                        'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                                'witness" }',
                                        'section_sha256': '511cb2fd26bf914f32c276a217c188c71b8311877595c37bce59449672fb7ab3'},
                                       {'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                        'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                                'witness" }',
                                        'section_sha256': '031e139e20f2c640cec290e4269073b027028481faa379836c75e9883d8cd486'}]},
 '3154:34:>': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3154:34: replace <= '
                       "with > in FixturePhasePlanOwner<'producer, 'chart>::baseline_terminal_relation",
               'guard_assertions': [],
               'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3154:34: '
                                  "replace <= with > in FixturePhasePlanOwner<'producer, "
                                  "'chart>::baseline_terminal_relation",
                          'package': 'time-core',
                          'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                          'function': {'function_name': "FixturePhasePlanOwner<'producer, "
                                                        "'chart>::baseline_terminal_relation",
                                       'return_type': '-> Result<Option<ControllerClockRelation>, '
                                                      'FixtureBaselineError>',
                                       'span': {'start': {'line': 3133, 'column': 5},
                                                'end': {'line': 3170, 'column': 6}}},
                          'span': {'start': {'line': 3154, 'column': 34},
                                   'end': {'line': 3154, 'column': 36}},
                          'replacement': '>',
                          'genre': 'BinaryOperator'},
               'diff': '--- crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                       "+++ replace <= with > in FixturePhasePlanOwner<'producer, "
                       "'chart>::baseline_terminal_relation\n"
                       '@@ -3146,17 +3146,17 @@\n'
                       '             {\n'
                       '                 Some(FixturePhaseNow::new(\n'
                       '                     receipt.delivery.context,\n'
                       '                     receipt.delivery.span.active.1,\n'
                       '                     receipt.delivery.span.effective.1,\n'
                       '                 ))\n'
                       '             }\n'
                       '             FixtureBaselineFeedback::ProvenNoEffect { .. }\n'
                       '-                if now.monotonic <= issued.map.valid_until =>\n'
                       '+                if now.monotonic > /* ~ changed by cargo-mutants ~ */ '
                       'issued.map.valid_until =>\n'
                       '             {\n'
                       '                 Some(now)\n'
                       '             }\n'
                       '             _ => None,\n'
                       '         };\n'
                       '         match (self.clock_relation, observed) {\n'
                       '             (Some(relation), Some(now)) => relation\n'
                       '                 .observe(\n',
               'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                    'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                            'witness" }',
                                    'section_sha256': '511cb2fd26bf914f32c276a217c188c71b8311877595c37bce59449672fb7ab3'},
                                   {'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                    'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                            'witness" }',
                                    'section_sha256': '031e139e20f2c640cec290e4269073b027028481faa379836c75e9883d8cd486'}]},
 '3161:13:': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3161:13: delete '
                      "match arm (Some(relation), Some(now)) in FixturePhasePlanOwner<'producer, "
                      "'chart>::baseline_terminal_relation",
              'guard_assertions': [],
              'mutant': {'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:3161:13: '
                                 'delete match arm (Some(relation), Some(now)) in '
                                 "FixturePhasePlanOwner<'producer, 'chart>::baseline_terminal_relation",
                         'package': 'time-core',
                         'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                         'function': {'function_name': "FixturePhasePlanOwner<'producer, "
                                                       "'chart>::baseline_terminal_relation",
                                      'return_type': '-> Result<Option<ControllerClockRelation>, '
                                                     'FixtureBaselineError>',
                                      'span': {'start': {'line': 3133, 'column': 5},
                                               'end': {'line': 3170, 'column': 6}}},
                         'span': {'start': {'line': 3161, 'column': 13}, 'end': {'line': 3167, 'column': 28}},
                         'replacement': '',
                         'genre': 'MatchArm'},
              'diff': '--- crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                      "+++ delete match arm (Some(relation), Some(now)) in FixturePhasePlanOwner<'producer, "
                      "'chart>::baseline_terminal_relation\n"
                      '@@ -3153,23 +3153,17 @@\n'
                      '             FixtureBaselineFeedback::ProvenNoEffect { .. }\n'
                      '                 if now.monotonic <= issued.map.valid_until =>\n'
                      '             {\n'
                      '                 Some(now)\n'
                      '             }\n'
                      '             _ => None,\n'
                      '         };\n'
                      '         match (self.clock_relation, observed) {\n'
                      '-            (Some(relation), Some(now)) => relation\n'
                      '-                .observe(\n'
                      '-                    now,\n'
                      '-                    issued.map.numbers.ratio(),\n'
                      '-                    issued.map.numbers.ratio_error(),\n'
                      '-                )\n'
                      '-                .map(Some),\n'
                      '+             /* ~ changed by cargo-mutants ~ */\n'
                      '             _ => Ok(self.clock_relation),\n'
                      '         }\n'
                      '     }\n'
                      ' \n'
                      '     /// Finish post-consumption arithmetic; no outer rejection or refund is '
                      'possible.\n'
                      '     fn finish_baseline(\n'
                      '         mut self,\n'
                      '         predecessor: &FixtureAffineChart,\n',
              'result_sections': [{'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts',
                                   'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                           'witness" }',
                                   'section_sha256': '511cb2fd26bf914f32c276a217c188c71b8311877595c37bce59449672fb7ab3'},
                                  {'test': 'reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map',
                                   'body': 'Error: Custom { kind: Other, error: "missing actual counter '
                                           'witness" }',
                                   'section_sha256': '031e139e20f2c640cec290e4269073b027028481faa379836c75e9883d8cd486'}]}}

class PhaseStepAnalysisControls(unittest.TestCase):
    def test_current_role_uses_literal_grouped_minimum_names_and_preserves_semantic_ids(self) -> None:
        self.assertEqual(ROLE.test_layout, "grouped")
        self.assertEqual(LEGACY_ROLE.test_layout, "legacy")
        expected: frozenset[str] = MODULE._conditioned_required_test_names(ROLE)
        self.assertEqual(MODULE._conditioned_required_test_names(LEGACY_ROLE), ROLE.required_tests)
        pairs: tuple[tuple[str, str], ...] = (
            ("raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
             "automatic_correction::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance"),
            ("matched_step_accounts_actual_effect_and_requires_fresh_evidence_for_both_signs",
             "phase_plan::matched_step_accounts_actual_effect_and_requires_fresh_evidence_for_both_signs"),
            ("step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
             "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue"),
        )
        for semantic, actual in pairs:
            with self.subTest(semantic=semantic):
                self.assertIn(semantic, ROLE.required_tests)
                self.assertIn(actual, expected)
                self.assertNotIn(semantic, expected)
        unit: str = (
            "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::"
            "exact_sum_comparison_keeps_low_bits_and_supported_boundaries"
        )
        self.assertIn(unit, ROLE.required_tests)
        self.assertIn(unit, expected)
        self.assertEqual(len(expected), len(ROLE.required_tests))
        with self.assertRaisesRegex(MODULE.Incomplete, "no admitted grouped test layout"):
            MODULE._conditioned_required_test_names(ROLE._replace(test_layout="policy-selected"))

    def test_clock_controls_are_required_in_both_rosters(self) -> None:
        names: tuple[str, ...] = (
            "automatic_correction::known_automatic_baseline_keeps_prediction_cause_across_map_expiry",
            "frequency_prior::baseline_publication_and_transfer_both_require_consistent_current_clocks",
            "frequency_prior::baseline_settlement_rechecks_the_longer_reference_after_issue_map_expiry",
            "frequency_prior::baseline_transfer_rechecks_each_original_operation_cutoff",
            "frequency_prior::baseline_transfer_requires_remaining_map_lifetime",
            "frequency_prior::baseline_transfer_retains_first_exact_clock_witness",
            "reference_input::rate_delivery::phase_plan::tests::baseline_no_effect_after_map_expiry_consumes_without_extrapolating_ratio",
            "reference_input::rate_delivery::phase_plan::tests::baseline_terminal_relation_retains_first_known_and_no_effect_observations",
            "reference_input::rate_delivery::phase_plan::tests::checked_controller_map_keeps_nonunit_ratio_and_inclusive_chart_end",
            "reference_input::rate_delivery::phase_plan::tests::controller_basis_captures_and_checks_every_geometry_component_bit",
            "reference_input::rate_delivery::phase_plan::tests::exact_clock_ratio_witness_distinguishes_full_u64_precision_neighbor",
            "reference_input::rate_delivery::phase_plan::tests::origin_only_maps_preserve_both_extrema_until_first_motion",
            "reference_input::rate_delivery::phase_plan::tests::private_clock_relation_rejects_each_order_fault_before_subtraction",
            "reference_input::rate_delivery::phase_plan::tests::private_controller_map_observe_rechecks_context_and_expiry",
            "reference_input::rate_delivery::phase_plan::tests::raw_controller_map_validation_rejects_each_relationship_with_healthy_restoration",
            "reference_input::rate_delivery::phase_plan::tests::rebound_map_requires_the_entire_issuing_horizon_inside_the_replacement",
        )
        for name in names:
            with self.subTest(control=name):
                policy: dict = campaign_policy()
                MODULE._conditioned_test_inventories(policy, ROLE)
                for roster in policy["test_inventories"].values():
                    self.assertIn(name, roster)
                    roster.remove(name)
                    roster.append("synthetic_substitute")
                    roster.sort()
                with self.assertRaisesRegex(MODULE.Incomplete, "omit selected ordinary/private controls"):
                    MODULE._conditioned_test_inventories(policy, ROLE)
        self.assertIn((OWNERS["phase_plan"], "reference_input::rate_delivery::phase_plan::FixturePhaseReferenceAdmission",
                       True, 1), ROLE.required_doctests)

    def test_current_policy_and_captured_layout_must_agree_before_session(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root, policy, identity = bound_fixture(directory, pending=False)
            self.assertEqual(MODULE._captured_core_test_layout(root, identity), "grouped")
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)), \
                    patch.object(MODULE.COMMON, "Session") as session:
                self.assertEqual(MODULE.read_phase_step_policy(root), policy)
                with self.assertRaisesRegex(MODULE.Incomplete, "source/test layout requires fresh role admission"):
                    MODULE._read_conditioned_policy(root, LEGACY_ROLE)
                session.assert_not_called()
            manifest: str = "crates/time-core/Cargo.toml"
            (root / manifest).write_bytes(LEGACY_CORE_TEST_MANIFEST)
            identity[manifest] = LEGACY_CORE_TEST_MANIFEST_SHA256
            aggregate: str = "crates/time-core/tests/integration.rs"
            (root / aggregate).unlink()
            del identity[aggregate]
            self.assertEqual(MODULE._captured_core_test_layout(root, identity), "legacy")
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)), \
                    patch.object(MODULE.COMMON, "Session") as session:
                with self.assertRaisesRegex(MODULE.Incomplete, "source/test layout requires fresh role admission"):
                    MODULE.read_phase_step_policy(root)
                session.assert_not_called()

    def test_exact_ten_owner_namespace_and_legacy_neighbors(self) -> None:
        self.assertEqual(tuple(OWNERS), (
            "phase_plan", "phase_numeric", "step", "rate_delivery", "reference_input",
            "adaptive_horizon", "frequency_numeric", "automatic_selector", "automatic_numeric", "clock_map"))
        self.assertEqual(ROLE.scope.subjects, MODULE.COMMON.PHASE_STEP_SUBJECTS)
        self.assertEqual(ROLE.scope.policy, "policy/phase-step-analysis.json")
        self.assertEqual(len(set(OWNERS.values())), 10)
        self.assertEqual(len(MODULE.PHASE_PLAN_SUBJECTS), 2)
        self.assertEqual(len(MODULE.FREQUENCY_PRIOR_SUBJECTS), 4)
        self.assertEqual(len(MODULE.BASELINE_FEEDBACK_SUBJECTS), 5)
        self.assertNotIn(OWNERS["step"], MODULE.PHASE_PLAN_SUBJECTS.values())
        self.assertNotIn(OWNERS["phase_numeric"], MODULE.BASELINE_FEEDBACK_SUBJECTS.values())

    def test_clock_map_is_a_separate_critical_and_security_owner(self) -> None:
        child: str = "crates/time-core/src/reference_input/rate_delivery/phase_plan/clock_map.rs"
        self.assertEqual(OWNERS["clock_map"], child)
        self.assertEqual(ROLE.bound_inputs.count(child), 1)
        for historical in (MODULE.PHASE_PLAN_SUBJECTS, MODULE.FREQUENCY_PRIOR_SUBJECTS,
                           MODULE.BASELINE_FEEDBACK_SUBJECTS):
            self.assertNotIn(child, historical.values())
        manifest = tomllib.loads((ROOT / "policy/verification-manifest.toml").read_text())
        for path in (OWNERS["phase_plan"], child):
            self.assertEqual(manifest["critical_files"].count(path), 1)
            self.assertEqual([(row["package"], row["name"]) for row in manifest["security_modules"]
                              for member in row["files"] if member == path],
                             [("time-core", "fixture-finite-phase-plan")])

    def test_catalogue_handoff_requires_its_own_move_refusal(self) -> None:
        """Exercise the current owner before campaign admission and reject an equal-size swap."""
        owner: str = "reference_input::rate_delivery::phase_plan::FixtureCatalogueHandoff"
        self.assertEqual(ROLE.required_doctests.count((OWNERS["phase_plan"], owner, True, 1)), 1)
        policy: dict = campaign_policy()
        MODULE._conditioned_test_inventories(policy, ROLE)
        docs: list[str] = policy["test_inventories"]["baseline"]
        matching: list[str] = [case for case in docs if f" - {owner} (line " in case]
        self.assertEqual(len(matching), 1)
        original: str = matching[0]
        for altered in (original.replace(owner, owner + "Other"), original.removesuffix(" - compile fail")):
            with self.subTest(altered=altered):
                policy["test_inventories"]["baseline"] = sorted(
                    altered if case == original else case for case in docs)
                with self.assertRaisesRegex(MODULE.Incomplete, "source-owned legal/privacy doctests"):
                    MODULE._conditioned_test_inventories(policy, ROLE)
        policy["test_inventories"]["baseline"] = docs
        MODULE._conditioned_test_inventories(policy, ROLE)

    def test_clock_map_doctests_reject_old_parent_locations_and_preserve_legacy_role(self) -> None:
        prefix: str = "reference_input::rate_delivery::phase_plan::"
        child: str = "crates/time-core/src/reference_input/rate_delivery/phase_plan/clock_map.rs"
        for item, count in (("FixtureControllerClockMap", 2), ("FixtureControllerClockMapInput", 1)):
            old = (OWNERS["phase_plan"], prefix + item, True, count)
            moved = (child, prefix + "clock_map::" + item, True, count)
            self.assertIn(old, MODULE.BASELINE_FEEDBACK_REQUIRED_DOCTESTS)
            self.assertNotIn(old, ROLE.required_doctests)
            self.assertEqual(ROLE.required_doctests.count(moved), 1)
            policy: dict = campaign_policy()
            MODULE._conditioned_test_inventories(policy, ROLE)
            docs: list[str] = policy["test_inventories"]["baseline"]
            for row in [name for name in docs if name.startswith(f"{child} - {moved[1]} (line ")]:
                with self.subTest(row=row):
                    replaced = row.replace(child, old[0]).replace(moved[1], old[1])
                    policy["test_inventories"]["baseline"] = sorted(replaced if name == row else name for name in docs)
                    with self.assertRaisesRegex(MODULE.Incomplete, "source-owned legal/privacy doctests"):
                        MODULE._conditioned_test_inventories(policy, ROLE)

    def test_automatic_owners_bind_the_actual_source_consumer_and_doctests(self) -> None:
        selector: str = "crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs"
        numeric: str = "crates/time-core/src/regression/chart/roundoff/automatic.rs"
        consumer: str = "crates/time-core/tests/automatic_correction.rs"
        self.assertEqual(OWNERS["automatic_selector"], selector)
        self.assertEqual(OWNERS["automatic_numeric"], numeric)
        for name in (selector, numeric, consumer):
            self.assertIn(name, ROLE.bound_inputs)
        for name in ("raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
                     "automatic_phase_receipt_stages_one_witness_across_both_clock_pairs",
                     "no_effect_retry_preserves_selected_reference_window_and_original_deadlines",
                     "unknown_phase_and_step_keep_historical_intent_and_terminal_cursor"):
            self.assertIn(name, ROLE.required_tests)
            self.assertIn("fn " + name + "(", (ROOT / consumer).read_text())
        owner: str = "reference_input::rate_delivery::phase_plan::automatic::FixtureAutomaticCorrectionProfile"
        self.assertIn((selector, owner, False, 1), ROLE.required_doctests)
        self.assertIn((selector, owner, True, 2), ROLE.required_doctests)
        self.assertIn((selector, "reference_input::rate_delivery::phase_plan::automatic::FixtureAutomaticProposal",
                       True, 1), ROLE.required_doctests)
        policy: dict = synthetic_policy()
        self.assertEqual(policy["validation_mechanism_limits"],
                         {"mechanisms": 9, "specimens_per_mechanism": 3, "test_executions": 27})
        for missing in ("automatic_selector", "automatic_numeric"):
            incomplete: dict = copy.deepcopy(policy)
            incomplete["critical_files"].remove(OWNERS[missing])
            with self.assertRaisesRegex(MODULE.Incomplete, "exact ten-file"):
                MODULE.COMMON.require_phase_step_role(ROLE.scope, incomplete)

    def test_complete_frequency_numeric_owner_requires_actual_clock_and_raw_controls(self):
        numeric = "crates/time-core/src/regression/chart/roundoff/frequency_prior.rs"
        self.assertEqual(OWNERS["frequency_numeric"], numeric)
        self.assertEqual(MODULE.BASELINE_FEEDBACK_SUBJECTS["numeric"], numeric)
        for name in (numeric, "crates/time-core/tests/frequency_prior.rs",
                     "crates/time-core/tests/private/frequency_prior_numeric.rs"):
            self.assertIn(name, ROLE.bound_inputs)
        names = {
            "active_ratio_span_signature_preserves_distinct_clock_duration_types",
            "active_ratio_span_checks_nonunit_zero_and_exact_integer_boundaries",
            "raw_active_ratio_validation_requires_supported_positive_enclosure",
            "raw_affine_effect_validation_checks_each_point_and_bound",
            "raw_baseline_change_validation_checks_both_achieved_points_and_ratio",
            "raw_baseline_map_validation_checks_each_coefficient_and_bound",
            "raw_baseline_request_validation_checks_fields_and_exact_clipping",
            "raw_rate_shift_validation_checks_point_and_error_independently",
        }
        prefix = "regression::chart::roundoff::frequency_prior::tests::"
        self.assertLessEqual({prefix + name for name in names}, ROLE.required_tests)
        source = (ROOT / "crates/time-core/tests/private/frequency_prior_numeric.rs").read_text()
        for name in names:
            with self.subTest(control=name):
                self.assertIn("fn " + name + "(", source)

    def test_previous_nine_owner_policy_and_scope_cannot_admit_changed_role(self):
        policy = synthetic_policy()
        policy["critical_files"] = policy["critical_files"][:-1]
        with self.assertRaises(MODULE.Incomplete):
            MODULE.COMMON.require_phase_step_role(ROLE.scope, policy)
        policy = synthetic_policy()
        old_scope = MODULE.COMMON.Scope("time-core", ROLE.scope.subjects[:-1], ROLE.scope.policy)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.COMMON.require_phase_step_role(old_scope, policy)

    def test_complete_adaptive_owner_has_moved_tests_doctests_and_private_input(self):
        adaptive = "crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs"
        self.assertEqual(OWNERS["adaptive_horizon"], adaptive)
        for name in (adaptive, "crates/time-core/tests/private/adaptive_horizon.rs"):
            self.assertIn(name, ROLE.bound_inputs)
        names = {
            "adaptive_duration_ceiling_preserves_fractional_nanoseconds_at_large_seconds",
            "adaptive_policy_uses_exact_selected_horizon_for_its_existing_rate_bound",
            "adaptive_neutral_debt_preserves_baseline_without_overflowing_area_division",
            "adaptive_clamps_keep_original_integer_limits_and_refuse_nonzero_underflow",
            "adaptive_near_minimum_quantizes_before_integer_clamping",
            "adaptive_small_debt_threshold_equality_and_adjacent_bits_are_distinct",
        }
        prefix = "reference_input::rate_delivery::phase_plan::adaptive::tests::"
        self.assertTrue({prefix + name for name in names}.issubset(ROLE.required_tests))
        old_prefix = "reference_input::rate_delivery::phase_plan::tests::"
        self.assertTrue({old_prefix + name for name in names}.isdisjoint(ROLE.required_tests))
        owner = "reference_input::rate_delivery::phase_plan::adaptive::FixtureAdaptiveHorizonProfile"
        self.assertIn((adaptive, owner, False, 1), ROLE.required_doctests)
        self.assertIn((adaptive, owner, True, 2), ROLE.required_doctests)
        self.assertNotIn(adaptive, MODULE.PHASE_PLAN_SUBJECTS.values())
        self.assertNotIn(adaptive, MODULE.FREQUENCY_PRIOR_SUBJECTS.values())
        self.assertNotIn(adaptive, MODULE.BASELINE_FEEDBACK_SUBJECTS.values())

    def test_new_step_controls_require_real_declarations_and_cannot_be_omitted(self):
        controls = {
            "step_contracts": (
                "matched_step_original_phase_cap_is_inclusive_at_request_and_retirement",
                "matched_step_limit_and_original_cap_remain_independent",
                "matched_step_aggregate_baseline_cap_is_inclusive_for_both_signs",
                "matched_step_bidirectional_permission_still_refuses_opposite_actual_sign",
                "matched_step_zero_full_and_overshoot_are_distinct_for_both_signs",
                "matched_step_each_original_clock_deadline_refuses_new_issuance",
            ),
            "step_qualification": ("matched_step_error_getters_retain_positive_bounded_numerical_evidence",),
            "step_counter": (
                "step_no_effect_latches_each_original_deadline_before_later_admission",
                "known_step_preserves_negative_zero_rate_in_actual_replacement_geometry",
                "known_step_frequency_history_remains_historical_after_fresh_owner_is_dropped",
            ),
        }
        policy = campaign_policy()
        MODULE._conditioned_test_inventories(policy, ROLE)
        count = 0
        for module, names in controls.items():
            source = (ROOT / f"crates/time-core/tests/private/{module}.rs").read_text()
            prefix = ("reference_input::rate_delivery::phase_plan::tests::step_counter::"
                if module == "step_counter" else module + "::")
            for name in names:
                count += 1
                identifier = prefix + name
                with self.subTest(identifier=identifier):
                    self.assertIn(identifier, ROLE.required_tests)
                    observed_identifier: str = (
                        identifier if module == "step_counter" else "phase_plan::" + identifier)
                    self.assertEqual(len(re.findall(r"(?m)^#\[test\]\s*fn " + re.escape(name) + r"\s*\(", source)), 1)
                    changed = copy.deepcopy(policy)
                    for roster in changed["test_inventories"].values():
                        roster.remove(observed_identifier)
                    with self.assertRaisesRegex(MODULE.Incomplete, "omit selected ordinary/private controls"):
                        MODULE._conditioned_test_inventories(changed, ROLE)
        self.assertEqual(count, 10)

    def test_artifact_equivalence_guard_uses_only_its_exact_role_validator(self):
        roles = (
            (ROLE, "phase_step_equivalences_valid"),
            (MODULE._baseline_feedback_role(), "baseline_feedback_equivalences_valid"),
            (MODULE._frequency_prior_role(), "frequency_prior_equivalences_valid"),
        )
        names = [name for _, name in roles]
        policy = {"mutation_equivalences": []}
        for role, selected in roles:
            for accepted in (False, True):
                with self.subTest(role=selected, accepted=accepted), ExitStack() as stack:
                    validators = {name: stack.enter_context(patch.object(MODULE.COMMON, name,
                        return_value=accepted if name == selected else False, create=True)) for name in names}
                    reached = stack.enter_context(patch.object(MODULE.PRODUCT, "inventory",
                        side_effect=RuntimeError("ordinary source admission reached")))
                    error, message = (RuntimeError, "ordinary source admission reached") if accepted else (
                        MODULE.Incomplete, "unreviewed equivalence scope")
                    with self.assertRaisesRegex(error, message):
                        MODULE.frequency_artifact_manifest(Path("/synthetic/work"), {}, policy,
                            "step", {}, {}, {}, role=role)
                    validators[selected].assert_called_once_with(policy)
                    for name in names:
                        if name != selected:
                            validators[name].assert_not_called()
                    self.assertEqual(reached.call_count, int(accepted))

    def test_fixed_limits_admit_exact_contracts_and_keep_campaigns_closed(self):
        policy = synthetic_policy()
        MODULE.COMMON.require_phase_step_role(ROLE.scope, policy)
        expected = {"coverage_minimum_line_percent": 90, "mutation_minimum_viable_killed_percent": 95,
                    "jobs": 6, "mutation_jobs": 10, "test_threads": 1, "coverage_test_threads": 1,
                    "maximum_mutants": 512, "maximum_listed_per_file": 512, "maximum_listed_total": 2048,
                    "mutation_process_limit": 512, "mutation_build_seconds": 90, "mutation_test_seconds": 60,
                    "mutation_wall_seconds": 1200, "contracts_admitted": True, "campaigns_admitted": False}
        for field, value in expected.items():
            self.assertEqual(policy[field], value)
            with self.subTest(field=field):
                changed = copy.deepcopy(policy)
                changed[field] = not value if type(value) is bool else value + 1
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.require_phase_step_role(ROLE.scope, changed)
        for field, value in (("maximum_mutants", True), ("critical_files", list(reversed(policy["critical_files"]))),
                             ("tool_admission_profile", "full"), ("mutation_equivalences", [{}]),
                             ("contracts_admitted", 1),
                             ("external_consumer_limits", {"legal_executions": 4.0, "negative_compilations": 39}),
                             ("external_consumer_limits", {"legal_executions": 4, "negative_compilations": 39.0}),
                             ("external_consumer_limits", {"legal_executions": True, "negative_compilations": 39})):
            with self.subTest(field=field):
                changed = copy.deepcopy(policy)
                changed[field] = value
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.require_phase_step_role(ROLE.scope, changed)

    def test_foreign_policy_scope_and_unknown_fields_fail_closed(self):
        policy = synthetic_policy()
        for scope in (MODULE.FREQUENCY_PRIOR_SCOPE, MODULE.BASELINE_FEEDBACK_SCOPE,
                      MODULE.COMMON.Scope("time-core", ROLE.scope.subjects, "policy/time-core-analysis.json"),
                      MODULE.COMMON.Scope("time-core", ROLE.scope.subjects[:-1], ROLE.scope.policy)):
            with self.subTest(scope=scope):
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.require_phase_step_role(scope, policy)
        policy["arbitrary_file_filter"] = "only-new-functions"
        with self.assertRaises(MODULE.Incomplete):
            MODULE.COMMON.require_phase_step_role(ROLE.scope, policy)

    def test_initial_pending_policy_rejects_before_product_or_session_admission(self):
        pending = synthetic_policy()
        pending.update(source_file_count=0, candidate_sha256=None)
        with patch.object(MODULE, "inventory_document", return_value=pending), patch.object(MODULE.PRODUCT, "admit_product") as product, patch.object(MODULE.COMMON, "Session") as session:
            with self.assertRaises(MODULE.Incomplete):
                MODULE.read_phase_step_policy(ROOT, allow_pending_rosters=True)
        product.assert_not_called()
        session.assert_not_called()

    def test_bound_inventory_can_discover_pending_rosters_but_baseline_cannot(self):
        with tempfile.TemporaryDirectory() as directory:
            root, policy, identity = bound_fixture(directory)
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)):
                self.assertEqual(MODULE.read_phase_step_policy(root, allow_pending_rosters=True), policy)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.read_phase_step_policy(root)
            changed = root / OWNERS["step"]
            changed.write_text("// changed after synthetic freeze\n")
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)):
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.read_phase_step_policy(root, allow_pending_rosters=True)

    def test_complete_rosters_allow_fresh_bound_noncampaign_stages(self):
        with tempfile.TemporaryDirectory() as directory:
            root, policy, identity = bound_fixture(directory, pending=False)
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)):
                self.assertEqual(MODULE.read_phase_step_policy(root), policy)
            changed = copy.deepcopy(policy)
            changed["test_inventories"]["coverage"].remove("synthetic_extra_ordinary_neighbor")
            with self.assertRaises(MODULE.Incomplete):
                MODULE._conditioned_test_inventories(changed, ROLE)

    def test_pending_roster_exception_never_changes_legacy_roles(self):
        with patch.object(MODULE, "inventory_document", return_value=synthetic_policy()):
            with self.assertRaises(MODULE.Incomplete):
                MODULE._read_conditioned_policy(ROOT, MODULE._phase_plan_role(), allow_pending_rosters=True)
        with self.assertRaises(MODULE.Incomplete):
            MODULE._read_conditioned_policy(ROOT, ROLE, allow_pending_rosters=1)

    def test_campaign_and_union_refuse_before_any_session(self):
        for lane in ("mutation", "all", "cohort-union"):
            with self.subTest(lane=lane), patch.object(MODULE, "read_phase_step_policy", return_value=synthetic_policy()) as read, patch.object(MODULE.COMMON, "Session") as session:
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.execute_phase_step(arguments(lane), {})
                if lane == "all": read.assert_not_called()
                session.assert_not_called()

    def test_direct_union_cannot_bypass_source_closed_admission_with_forged_policy(self):
        for admitted in (False, True, 1, "true", None):
            policy = synthetic_policy()
            policy["campaigns_admitted"] = admitted
            with self.subTest(admitted=admitted), patch.object(MODULE, "frequency_inventory_bindings") as inventories, patch.object(MODULE.COMMON, "_require_private_output") as output:
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.frequency_cohort_union(arguments("cohort-union"), {}, policy, ROLE)
            inventories.assert_not_called()
            output.assert_not_called()

    def test_true_campaign_flag_requires_all_complete_prerequisites(self):
        healthy = campaign_policy()
        MODULE.COMMON.require_phase_step_role(ROLE.scope, healthy)
        MODULE._phase_step_campaign_admission(healthy)
        variants = []
        for key, value in (("campaigns_admitted", 1), ("source_file_count", True),
                           ("candidate_sha256", "bad"), ("inputs_sha256", {}),
                           ("mutation_inventories", {}),
                           ("test_inventories", {"baseline": [], "coverage": []})):
            changed = copy.deepcopy(healthy)
            changed[key] = value
            variants.append(changed)
        for field, value in (("count", 513), ("count", True), ("sha256", "bad"), ("extra", 1)):
            changed = copy.deepcopy(healthy)
            changed["mutation_inventories"]["step"][field] = value
            variants.append(changed)
        missing = copy.deepcopy(healthy)
        missing["mutation_inventories"].pop("adaptive_horizon")
        variants.append(missing)
        wrong_roster = copy.deepcopy(healthy)
        wrong_roster["test_inventories"]["coverage"].remove("synthetic_extra_ordinary_neighbor")
        variants.append(wrong_roster)
        for policy in variants:
            with self.subTest(policy=policy), patch.object(MODULE.COMMON, "Session") as session:
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._phase_step_campaign_admission(policy)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.mutation_campaign_command(ROLE.scope, Path("/synthetic/tools"), "step", [],
                        expected_jobs=10, expected_message_format="json", policy=policy)
                session.assert_not_called()

    def test_current_source_binding_is_still_required_when_campaigns_are_admitted(self):
        with tempfile.TemporaryDirectory() as directory:
            root, policy, identity = bound_fixture(directory, pending=False)
            policy.update(campaigns_admitted=True, mutation_jobs=8, mutation_inventories=reviewed_maps())
            path = root / MODULE.PHASE_STEP_POLICY
            path.write_text(json.dumps(policy))
            with patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)):
                self.assertEqual(MODULE.read_phase_step_policy(root), policy)
                (root / "scripts/core-frequency-contracts.py").write_text("// drift\n")
                with self.assertRaisesRegex(MODULE.Incomplete, "bindings changed"):
                    MODULE.read_phase_step_policy(root)

    def test_mutation_requires_an_explicit_exact_whole_owner(self):
        for cohort in (None, "all", "step::new", "foreign", True):
            with self.subTest(cohort=cohort), patch.object(MODULE, "read_phase_step_policy", return_value=campaign_policy()), patch.object(MODULE.COMMON, "Session") as session:
                with self.assertRaisesRegex(MODULE.Incomplete, "explicit complete named-owner"):
                    MODULE.execute_phase_step(arguments("mutation", cohort_id=cohort), {})
                session.assert_not_called()

    def test_all_named_cohorts_use_the_existing_campaign_and_artifact_chain(self):
        policy = campaign_policy()
        policy["mutation_jobs"] = 8
        for owner, filename in OWNERS.items():
            with self.subTest(owner=owner), ExitStack() as stack:
                session = Mock(work=Path("/synthetic/work"), tools=Path("/synthetic/tools"))
                report = {}
                def run(*args):
                    report["mutation_enumeration"] = {owner: {"raw_output": "synthetic"}}
                stack.enter_context(patch.object(MODULE, "read_phase_step_policy", return_value=policy))
                stack.enter_context(patch.object(MODULE.COMMON, "Session", return_value=session))
                stack.enter_context(patch.object(MODULE.COMMON, "_require_private_output"))
                stack.enter_context(patch.object(MODULE.shutil, "disk_usage", return_value=SimpleNamespace(free=6 * 1024 ** 3)))
                stack.enter_context(patch.object(MODULE, "_frequency_captured"))
                def configure(*args): report["mutation_debug_configuration"] = {}
                stack.enter_context(patch.object(MODULE, "configure_phase_plan_mutation", side_effect=configure))
                campaign = stack.enter_context(patch.object(MODULE.COMMON, "run_analysis_lanes", side_effect=run))
                listing_parser = stack.enter_context(patch.object(MODULE.COMMON, "parse_mutation_listing", return_value=([], None)))
                stack.enter_context(patch.object(MODULE.COMMON, "mutation_inventory", return_value={}))
                artifacts = stack.enter_context(patch.object(MODULE, "frequency_artifact_manifest", return_value={"synthetic": True}))
                MODULE.execute_phase_step(arguments("mutation", cohort_id=owner), report)
                self.assertEqual(campaign.call_args.args[1], {owner: filename})
                self.assertEqual(campaign.call_args.args[-1], "mutation")
                self.assertEqual(artifacts.call_args.args[3], owner)
                listing_parser.assert_called_once_with("synthetic", expected_jobs=8)
                self.assertTrue(report["cohort_complete"])
                self.assertFalse(report["qualification_passed"])
                self.assertFalse(report["mutation_union_passed"])
                self.assertFalse(report["full_role_qualification"])
                session.finish.assert_called_once_with()

    def test_direct_union_rechecks_current_policy_before_receipts_or_output(self):
        policy = campaign_policy()
        changed = copy.deepcopy(policy)
        changed["candidate_sha256"] = "0" * 64
        with patch.object(MODULE, "read_phase_step_policy", return_value=changed), patch.object(MODULE.COMMON, "read_analysis_json") as receipts, patch.object(MODULE.COMMON, "_require_private_output") as output:
            with self.assertRaisesRegex(MODULE.Incomplete, "current complete source"):
                MODULE.frequency_cohort_union(arguments("cohort-union"), {}, policy, ROLE)
            receipts.assert_not_called()
            output.assert_not_called()

    def test_exact_contracts_dispatch_uses_one_current_callback_and_no_mutation(self):
        policy = synthetic_policy()
        self.assertEqual(policy["external_consumer_limits"], {"legal_executions": 4, "negative_compilations": 39})
        fake = Mock()
        report = {}
        with patch.object(MODULE, "read_phase_step_policy", return_value=policy), patch.object(MODULE.COMMON, "Session", return_value=fake) as session, patch.object(MODULE, "_frequency_captured") as captured, patch.object(MODULE, "_phase_step_contracts") as contracts, patch.object(MODULE, "configure_phase_plan_mutation") as mutation:
            MODULE.execute_phase_step(arguments("contracts"), report)
        session.assert_called_once()
        self.assertEqual(session.call_args.args[1].lane, "contracts")
        captured.assert_called_once_with(fake, policy, ROLE)
        contracts.assert_called_once_with(fake, policy, report)
        mutation.assert_not_called()
        fake.run.assert_not_called()
        fake.finish.assert_called_once_with()
        self.assertFalse(report["qualification_passed"])
        self.assertFalse(report["full_role_qualification"])

    def test_contract_callback_loads_only_the_captured_current_registry(self):
        session = SimpleNamespace(source=Path("/synthetic/captured"))
        policy, report, helper = synthetic_policy(), {}, Mock()
        helper.phase_step_contracts.side_effect = lambda *args: args[3]("registry-arguments")
        with patch.object(MODULE.COMMON, "load_module", return_value=helper) as load, \
                patch.object(MODULE.time, "monotonic", return_value=10), \
                patch.object(MODULE, "_external_contract_registry") as registry:
            MODULE._phase_step_contracts(session, policy, report)
            registry.assert_called_once_with("registry-arguments", deadline=310)
        load.assert_called_once_with("core_phase_step_contracts", session.source / "scripts/core-frequency-contracts.py")
        call = helper.phase_step_contracts.call_args.args
        self.assertEqual(call[:3], (session, policy, report))
        self.assertEqual(call[4], MODULE.phase_plan_contract_examples)
        helper.phase_step_validation_mechanisms.assert_called_once_with(session, policy, report, deadline=310)

    def test_failed_compiler_registry_never_starts_validation_mechanisms(self):
        helper = Mock()
        helper.phase_step_contracts.side_effect = ValueError("synthetic registry failure")
        with patch.object(MODULE.COMMON, "load_module", return_value=helper):
            with self.assertRaisesRegex(ValueError, "synthetic registry failure"):
                MODULE._phase_step_contracts(SimpleNamespace(source=Path("/synthetic")), synthetic_policy(), {})
        helper.phase_step_validation_mechanisms.assert_not_called()

    def test_shared_contract_deadline_cannot_extend_or_disable_budget(self):
        helper = MODULE.COMMON.load_module("phase_step_deadline_contracts", ROOT / "scripts/core-frequency-contracts.py")
        examples = {str(index): {"code": None if index < 3 else "E0451"} for index in range(35)}
        examples.update(dict(helper.automatic_examples()))
        markers = {str(index): "synthetic-marker" for index in range(3)}
        markers[helper.AUTOMATIC_LEGAL_NAME] = helper.AUTOMATIC_LEGAL_MARKER
        for deadline in (True, 0, 311, float("nan"), float("inf")):
            with self.subTest(deadline=deadline), patch.object(MODULE.time, "monotonic", return_value=10):
                session = Mock()
                with self.assertRaisesRegex(MODULE.Incomplete, "bounded shared deadline"):
                    MODULE._external_contract_registry(session, synthetic_policy(), {}, examples, markers,
                                                       "synthetic scope", deadline=deadline)
                session.run.assert_not_called()

    def test_contract_input_or_owner_drift_refuses_before_session(self):
        with tempfile.TemporaryDirectory() as directory:
            root, policy, identity = bound_fixture(directory, pending=False)
            missing = copy.deepcopy(policy)
            missing["inputs_sha256"].pop("scripts/core-frequency-contracts.py")
            changed = copy.deepcopy(policy)
            changed["inputs_sha256"]["scripts/tests/test_phase_step_contracts.py"] = "0" * 64
            reordered = copy.deepcopy(policy)
            reordered["critical_files"].reverse()
            wrong_bool = copy.deepcopy(policy)
            wrong_bool["contracts_admitted"] = 1
            for invalid in (missing, changed, reordered, wrong_bool):
                with self.subTest(invalid=invalid), patch.object(MODULE, "ROOT", root), patch.object(MODULE, "inventory_document", return_value=invalid), patch.object(MODULE.PRODUCT, "admit_product", return_value=({}, identity)), patch.object(MODULE.COMMON, "Session") as session:
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE.execute_phase_step(arguments("contracts"), {})
                session.assert_not_called()

    def test_effect_boundary_cannot_bypass_closed_campaign_with_complete_maps(self):
        policy = synthetic_policy()
        policy["mutation_inventories"] = reviewed_maps()
        with self.assertRaisesRegex(MODULE.Incomplete, "admission is closed"):
            MODULE.COMMON.mutation_campaign_command(ROLE.scope, Path("/synthetic/tools"), "step", [],
                                                    expected_jobs=10, expected_message_format="json", policy=policy)

    def test_inventory_admits_only_exact_stable_session_profile(self):
        policy = synthetic_policy()
        self.assertEqual(MODULE.COMMON.admission_profile(arguments("contracts"), ROLE.scope, policy), "stable-core")
        self.assertEqual(MODULE.COMMON.admission_profile(arguments("mutation"), ROLE.scope, policy), "stable-core")
        for lane, profile in (("inventory", "stable-core"), ("all", "stable-core"), ("contracts", "full")):
            with self.subTest(lane=lane, profile=profile):
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.admission_profile(arguments(lane, tool_admission_profile=profile), ROLE.scope, policy)

    def test_all_whole_inventories_required_and_caps_unchanged(self):
        policy = synthetic_policy()
        self.assertEqual(MODULE.frequency_inventory_bindings(policy, role=ROLE), {})
        with self.assertRaises(MODULE.Incomplete):
            MODULE.frequency_inventory_bindings(policy, required=True, role=ROLE)
        policy["mutation_inventories"] = reviewed_maps(120)
        MODULE.frequency_inventory_bindings(policy, required=True, role=ROLE)
        for owner, path in OWNERS.items():
            self.assertEqual(MODULE.frequency_selected_owners(policy, owner, role=ROLE), {owner: path})
        with self.assertRaises(MODULE.Incomplete):
            MODULE.frequency_selected_owners(policy, None, role=ROLE)
        for maps in (reviewed_maps(513), reviewed_maps(512), dict(list(reviewed_maps().items())[:-1])):
            with self.subTest(maps=maps):
                changed = copy.deepcopy(policy)
                changed["mutation_inventories"] = maps
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.frequency_inventory_bindings(changed, required=True, role=ROLE)

    def test_ten_owner_total_cap_admits_exact_2048_but_refuses_next_variant(self):
        policy = campaign_policy()
        self.assertEqual(len(OWNERS), 10)
        policy["mutation_inventories"] = reviewed_maps(200)
        policy["mutation_inventories"]["clock_map"]["count"] = 248
        self.assertEqual(sum(row["count"] for row in policy["mutation_inventories"].values()), 2048)
        MODULE._phase_step_campaign_admission(policy)
        MODULE.frequency_inventory_bindings(policy, required=True, role=ROLE)
        policy["mutation_inventories"]["clock_map"]["count"] += 1
        with self.assertRaisesRegex(MODULE.Incomplete, "ten reviewed inventories"):
            MODULE._phase_step_campaign_admission(policy)
        with self.assertRaisesRegex(MODULE.Incomplete, "exceeds 2048"):
            MODULE.frequency_inventory_bindings(policy, required=True, role=ROLE)

    def test_complete_file_and_union_limits_are_separate(self) -> None:
        policy: dict = campaign_policy()
        policy["mutation_inventories"] = reviewed_maps(1)
        child: dict = policy["mutation_inventories"]["clock_map"]
        child["count"] = 503
        self.assertEqual(MODULE.frequency_selected_owners(policy, None, role=ROLE), OWNERS)
        child["count"] = 504
        with self.assertRaisesRegex(MODULE.Incomplete, "union exceeds 512"):
            MODULE.frequency_selected_owners(policy, None, role=ROLE)
        child["count"] = 512
        MODULE._phase_step_campaign_admission(policy)
        self.assertEqual(MODULE.frequency_selected_owners(policy, "clock_map", role=ROLE),
                         {"clock_map": OWNERS["clock_map"]})
        child["count"] = 513
        with self.assertRaisesRegex(MODULE.Incomplete, "bounded counts"):
            MODULE.frequency_selected_owners(policy, "clock_map", role=ROLE)
        with self.assertRaisesRegex(MODULE.Incomplete, "ten reviewed inventories"):
            MODULE._phase_step_campaign_admission(policy)

    def test_listing_observes_names_not_successes(self):
        ordinary = ["z_case", "module::a_case"]
        self.assertEqual(MODULE.phase_step_listing_names(listing(ordinary) + "\n0 tests, 0 benchmarks\n", doctests=False), sorted(ordinary))
        docs = ["crates/time-core/src/lib.rs - Example (line 4)",
                "crates/time-core/src/lib.rs - Example (line 8) - compile fail"]
        self.assertEqual(MODULE.phase_step_listing_names(listing(docs), doctests=True), docs)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.phase_step_listing_names("running 1 test\ntest healthy ... ok\ntest result: ok. 1 passed\n", doctests=False)

    def test_root_module_doctest_and_compile_fail_are_valid_native_neighbors(self):
        root = "crates/time-core/src/lib.rs - (line 17)"
        failed = "crates/time-core/src/lib.rs - (line 31) - compile fail"
        self.assertEqual(MODULE.phase_step_listing_names(root + ": test\n\n1 test, 0 benchmarks\n", doctests=True), [root])
        self.assertEqual(MODULE.phase_step_listing_names(failed + ": test\n\n1 test, 0 benchmarks\n", doctests=True), [failed])
        self.assertEqual(MODULE.phase_step_listing_names(listing([root, failed]), doctests=True), [root, failed])

    def test_new_runtime_controls_and_contract_source_are_in_protected_scope(self) -> None:
        for name in ("scripts/core-frequency-contracts.py", "scripts/tests/test_phase_step_contracts.py",
                     "scripts/tests/test_phase_step_analysis.py", "scripts/tests/test_portable_analysis.py",
                     "scripts/core-test-layout.py", "scripts/tests/test_core_test_layout.py",
                     "crates/time-core/tests/integration.rs",
                     "crates/time-core/tests/private/step_qualification.rs",
                     "crates/time-core/src/reference_input/conditioned.rs",
                     "crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs",
                     "crates/time-core/src/combination/conditioned.rs",
                     "crates/time-core/tests/conditioned_fit.rs",
                     "crates/time-core/tests/conditioned_fit/reference.rs",
                     "crates/time-core/tests/private/step_diagnostics.rs"):
            self.assertIn(name, ROLE.bound_inputs)
            self.assertEqual(ROLE.bound_inputs.count(name), 1)
        self.assertEqual(len(ROLE.bound_inputs), 78)
        expected: set[str] = {
            "adaptive_step_fresh_reference_uses_original_accepted_interval",
            "adaptive_admitted_no_plan_preserves_accepted_stamp_across_fresh_rows",
            "step_qualification::matched_step_rate_overflow_retains_known_effect_beside_finite_neighbor",
            "step_qualification::matched_step_terminal_span_and_current_readings_preserve_pending_owner",
            "step_qualification::matched_step_lower_consumed_ordinal_rejects_beside_current_completion",
            "step_qualification::matched_step_neutral_reference_refuses_beside_sign_certain_neighbor",
            "step_diagnostics::matched_step_constructor_diagnostics_are_opaque_and_preserve_checked_receipts",
            "step_diagnostics::matched_step_request_diagnostics_keep_exact_refusals_and_pending_custody",
            "step_diagnostics::matched_step_neutral_diagnostic_has_no_delegated_cause",
            "step_diagnostics::matched_step_retirement_diagnostics_preserve_provenance_after_sole_transfer",
            "step_diagnostics::matched_step_terminal_diagnostics_do_not_conflate_no_effect_and_unknown",
            "reference_input::rate_delivery::phase_plan::adaptive::tests::adaptive_small_debt_threshold_equality_and_adjacent_bits_are_distinct",
            "reference_input::rate_delivery::phase_plan::adaptive::tests::adaptive_profile_and_leaf_failures_keep_bounded_redacted_diagnostics",
            "reference_input::rate_delivery::phase_plan::adaptive::tests::adaptive_arithmetic_failure_preserves_original_typed_source",
            "reference_input::rate_delivery::phase_plan::adaptive::tests::adaptive_private_numeric_boundaries_keep_healthy_neighbors",
            "reference_input::rate_delivery::phase_plan::adaptive::tests::adaptive_private_area_boundaries_keep_healthy_neighbors",
            "reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts",
        }
        self.assertLessEqual(expected, ROLE.required_tests)

    def test_listing_rejects_duplicate_missing_foreign_and_failure_neighbors(self):
        cases = [listing(["same", "same"]), "healthy: test\n", listing(["healthy"]).replace("1 tests", "2 tests"),
                 listing(["healthy"]) + "error: test failed\n", "healthy: benchmark\n1 tests, 1 benchmarks\n",
                 listing(["/foreign/path"]), listing(["crates/other/src/lib.rs - Example (line 4)"])]
        for text in cases:
            with self.subTest(text=text):
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.phase_step_listing_names(text, doctests=False)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.phase_step_listing_names(listing(["healthy"]), doctests=True)
        with self.assertRaises(MODULE.Incomplete):
            MODULE.phase_step_listing_names(listing(["crates/other/src/lib.rs - Example (line 4)"]), doctests=True)

    def test_inventory_uses_fixed_full_commands_and_grants_no_execution_pass(self):
        docs = ["crates/time-core/src/lib.rs - Example (line 4)"]
        report = {"qualification_passed": False}
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory, b"// synthetic parser fixture\n// header\n// header\n//! ```\n//! let healthy = 1;\n//! ```\n")
            session = SimpleNamespace(source=root, product_identity=identity,
                                      run=Mock(side_effect=[listing(["healthy"]), listing(docs)]))
            MODULE._phase_step_inventory(session, synthetic_policy(), report)
        common = ["cargo", "test", "--package", "time-core", "--frozen", "--jobs", "6"]
        self.assertEqual(session.run.call_args_list[0].args[:2], ("inventory-native", [*common, "--lib", "--tests", "--", "--list"]))
        self.assertEqual(session.run.call_args_list[1].args[:2], ("inventory-doctests", [*common, "--doc", "--", "--list"]))
        discovery = report["test_inventory_discovery"]
        self.assertEqual(discovery["inventories"], {"baseline": sorted(["healthy", *docs]), "coverage": ["healthy"]})
        self.assertEqual(discovery["native_tests_executed"], 0)
        self.assertFalse(report["qualification_passed"])
        self.assertNotIn("baseline_execution", report)
        classification = discovery["doctest_declaration_classification"]
        self.assertEqual(classification["native_tests_executed"], 0)
        self.assertEqual(classification["names"], docs)
        self.assertTrue(classification["declarations"][0]["declaration_only"])
        for lane, names in discovery["inventories"].items():
            self.assertEqual(discovery["bindings"][lane], {"count": len(names), "sha256": MODULE.COMMON.canonical_sha256(names)})

    def test_pinned_literal_declarations_classify_plain_list_names_without_execution(self):
        legal = "crates/time-core/src/lib.rs - (line 1)"
        negative = "crates/time-core/src/lib.rs - Example (line 5)"
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory)
            result = MODULE.phase_step_classify_doctests(root, identity, [legal, negative])
        self.assertEqual(result["names"], [legal, negative + " - compile fail"])
        self.assertEqual(result["product_identity_sha256"], MODULE.COMMON.canonical_sha256(identity))
        self.assertEqual(result["product_source_file_count"], 1)
        self.assertEqual(result["native_tests_executed"], 0)
        self.assertEqual([row["declaration"] for row in result["declarations"]], ["rust", "compile_fail"])
        self.assertEqual([row["opening_fence_line"] for row in result["declarations"]], [1, 5])
        self.assertEqual([row["closing_fence_line"] for row in result["declarations"]], [3, 7])
        self.assertEqual([row["comment_marker"] for row in result["declarations"]], ["//!", "///"])
        self.assertEqual([row["observed_name"] for row in result["declarations"]], [legal, negative])
        self.assertTrue(all(row["declaration_only"] for row in result["declarations"]))
        self.assertEqual(result["declarations"][1]["source_sha256"], identity["crates/time-core/src/lib.rs"])

    def test_legacy_decoder_role_cannot_reach_execution_policy_or_session(self) -> None:
        with patch.object(MODULE, "read_phase_step_policy", side_effect=MODULE.Incomplete(
                "current grouped dispatch reached policy")) as read, \
                patch.object(MODULE.COMMON, "Session") as session:
            with self.assertRaisesRegex(MODULE.Incomplete, "decoder role has no execution authority"):
                MODULE._execute_frequency_role(arguments("contracts"), {}, LEGACY_ROLE,
                    MODULE.read_phase_step_policy, MODULE._phase_step_contracts)
            read.assert_not_called()
            session.assert_not_called()
            with self.assertRaisesRegex(MODULE.Incomplete, "current grouped dispatch reached policy"):
                MODULE._execute_frequency_role(arguments("contracts"), {}, ROLE,
                    MODULE.read_phase_step_policy, MODULE._phase_step_contracts)
            read.assert_called_once_with(MODULE.ROOT, allow_pending_rosters=False)
            session.assert_not_called()

    def test_legacy_decoder_role_cannot_reach_union_admission_or_artifacts(self) -> None:
        with patch.object(MODULE, "_phase_step_campaign_admission", side_effect=MODULE.Incomplete(
                "legacy decoder reached campaign admission")) as admission, \
                patch.object(MODULE, "read_phase_step_policy") as read, \
                patch.object(MODULE.COMMON, "read_analysis_json") as artifacts:
            with self.assertRaisesRegex(MODULE.Incomplete, "decoder role has no execution authority"):
                MODULE.frequency_cohort_union(arguments("cohort-union"), {}, campaign_policy(), LEGACY_ROLE)
            admission.assert_not_called()
            read.assert_not_called()
            artifacts.assert_not_called()

    def test_literal_declaration_classification_rejects_foreign_hash_and_wrong_lines(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory)
            for name in ("crates/other/src/lib.rs - (line 1)",
                         "crates/time-core/src/foreign.rs - (line 1)",
                         "crates/time-core/src/../lib.rs - (line 1)",
                         "crates/time-core/src/lib.rs - (line 0)",
                         "crates/time-core/src/lib.rs - (line 2)",
                         "crates/time-core/src/lib.rs - (line 3)",
                         "crates/time-core/src/lib.rs - (line 999)"):
                with self.subTest(name=name), self.assertRaises(MODULE.Incomplete):
                    MODULE.phase_step_classify_doctests(root, identity, [name])
            (root / "crates/time-core/src/lib.rs").write_bytes(b"//! ```compile_fail\n//! changed();\n//! ```\n")
            with patch.object(MODULE, "_phase_step_literal_fences") as parser:
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.phase_step_classify_doctests(root, identity, ["crates/time-core/src/lib.rs - (line 1)"])
            parser.assert_not_called()

    def test_literal_declaration_classification_rejects_fence_and_suffix_mismatches(self):
        name = "crates/time-core/src/lib.rs - (line 1)"
        cases = [b"//! ```text\n//! not a Rust declaration\n//! ```\n",
                 b"//! ```compile_fail_extra\n//! unavailable();\n//! ```\n",
                 b"//! ```compile_fail,E0451\n//! unavailable();\n",
                 b"//! ```\nnot_a_doc_comment();\n//! ```\n",
                 b"//! ```\n//! healthy();\n/// ```\n"]
        for data in cases:
            with self.subTest(data=data), tempfile.TemporaryDirectory() as directory:
                root, identity = literal_fixture(directory, data)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.phase_step_classify_doctests(root, identity, [name])
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory)
            with self.assertRaises(MODULE.Incomplete):
                MODULE.phase_step_classify_doctests(root, identity, [name + " - compile fail"])
            negative = "crates/time-core/src/lib.rs - Example (line 5) - compile fail"
            self.assertEqual(MODULE.phase_step_classify_doctests(root, identity, [negative])["names"], [negative])

    def test_literal_declaration_classification_rejects_duplicate_sources_and_unbounded_reads(self):
        name = "crates/time-core/src/lib.rs - (line 1)"
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory)
            for names in ([name, name], [name, "crates/time-core/src/lib.rs - DifferentOwner (line 1)"]):
                with self.subTest(names=names), self.assertRaises(MODULE.Incomplete):
                    MODULE.phase_step_classify_doctests(root, identity, names)
            changed = copy.deepcopy(identity)
            changed["crates/time-core/src/lib.rs"] = "foreign hash"
            with self.assertRaises(MODULE.Incomplete):
                MODULE.phase_step_classify_doctests(root, changed, [name])
        with tempfile.TemporaryDirectory() as directory:
            root, identity = literal_fixture(directory, b"x" * (512 * 1024 + 1))
            with self.assertRaises(MODULE.Incomplete):
                MODULE.phase_step_classify_doctests(root, identity, [name])

    def test_inventory_dispatch_uses_sealed_session_and_pending_roster_exception_only(self):
        policy = synthetic_policy()
        fake = Mock()
        report = {}
        with patch.object(MODULE, "read_phase_step_policy", return_value=policy) as read, patch.object(MODULE.COMMON, "Session", return_value=fake) as session, patch.object(MODULE, "_frequency_captured") as captured, patch.object(MODULE, "_phase_step_inventory") as inventory:
            MODULE.execute_phase_step(arguments("inventory"), report)
        read.assert_called_once_with(ROOT, allow_pending_rosters=True)
        self.assertEqual(session.call_args.args[1].lane, "contracts")
        self.assertEqual(session.call_args.args[3], ROLE.scope)
        captured.assert_called_once_with(fake, policy, ROLE)
        inventory.assert_called_once_with(fake, policy, report)
        fake.finish.assert_called_once_with()
        self.assertFalse(report["qualification_passed"])

    def test_coverage_dispatch_selects_full_test_graph_and_every_complete_file(self):
        policy = synthetic_policy()
        fake = Mock(work=Path("/synthetic/work"), tools=Path("/synthetic/tools"))
        fake.run.return_value = "synthetic transcript checked by separate parser controls"
        report = {}
        with patch.object(MODULE, "read_phase_step_policy", return_value=policy), patch.object(MODULE.COMMON, "Session", return_value=fake), patch.object(MODULE, "_frequency_captured"), patch.object(MODULE, "_conditioned_test_execution", return_value={"synthetic": True}), patch.object(MODULE.COMMON, "read_analysis_json", return_value={}), patch.object(MODULE.COMMON, "coverage_counts", return_value={"synthetic": True}) as counts:
            MODULE.execute_phase_step(arguments("coverage"), report)
        command = fake.run.call_args.args[1]
        self.assertIn("--lib", command)
        self.assertIn("--tests", command)
        self.assertNotIn("--test", command)
        self.assertEqual(set(report["coverage"]), set(OWNERS))
        self.assertEqual([call.args[2] for call in counts.call_args_list],
                         ["/work/source/" + path for path in OWNERS.values()])
        self.assertFalse(report["qualification_passed"])
        fake.finish.assert_called_once_with()


class PhaseStepCampaignReaderControls(unittest.TestCase):
    def command(self, policy, tools=Path("/synthetic/leaf/tools")):
        """Independent literal GNU recipe, without launching its executable."""
        return [str(tools / "cargo-mutants"), "mutants", "--package", "time-core", "--file", OWNERS["step"],
            "--test-workspace", "false", "--cap-lints", "false", "--jobs", str(policy["mutation_jobs"]),
            "--jobserver", "true", "--jobserver-tasks", "0", "--cargo-arg=--message-format=json",
            "--baseline", "run", "--build-timeout", "90", "--timeout", "60", "--output", "/work/mutation/step"]

    def test_only_three_gnu_worker_profiles_admit_zero_additional_tokens(self):
        self.assertEqual(MODULE.PHASE_STEP_FIXED["mutation_jobs"], 10)
        self.assertEqual(MODULE.PHASE_STEP_FIXED["mutation_jobserver_tasks"], 0)
        for workers in (10, 8, 6):
            policy = campaign_policy()
            policy["mutation_jobs"] = workers
            with self.subTest(workers=workers):
                MODULE.COMMON.require_phase_step_role(ROLE.scope, policy)
                self.assertEqual(MODULE.COMMON.mutation_jobserver_tasks(ROLE.scope, policy, workers=workers), 0)
                MODULE.COMMON.mutation_campaign_command(ROLE.scope, Path("/synthetic/leaf/tools"), "step",
                    self.command(policy), expected_jobs=workers, expected_message_format="json", policy=policy)
        for field, values in (("mutation_jobs", (True, 0, 1, 7, 9, 11, 12, 8.0)),
                              ("mutation_jobserver_tasks", (False, True, 1, 6, 8, 10, 0.0, None))):
            for value in values:
                policy = campaign_policy()
                policy[field] = value
                with self.subTest(field=field, value=value), self.assertRaises(MODULE.Incomplete):
                    MODULE.COMMON.require_phase_step_role(ROLE.scope, policy)
        legacy = copy.deepcopy(MODULE.FREQUENCY_PRIOR_FIXED)
        self.assertEqual(MODULE.COMMON.mutation_jobserver_tasks(MODULE.FREQUENCY_PRIOR_SCOPE, legacy, workers=10), 10)
        legacy["mutation_jobserver_tasks"] = 0
        with self.assertRaises(MODULE.Incomplete):
            MODULE.COMMON.mutation_jobserver_tasks(MODULE.FREQUENCY_PRIOR_SCOPE, legacy, workers=10)
        policy = campaign_policy()
        for workers in (8, 6):
            with self.subTest(foreign_workers=workers), self.assertRaisesRegex(MODULE.Incomplete, "caller workers"):
                MODULE.COMMON.mutation_campaign_command(ROLE.scope, Path("/synthetic/leaf/tools"), "step",
                    self.command(policy), expected_jobs=workers, expected_message_format="json", policy=policy)

    def test_each_worker_profile_lists_the_complete_owner_with_zero_shared_tokens(self):
        for workers in (10, 8, 6):
            policy = campaign_policy()
            policy["mutation_jobs"] = workers
            item = {"name": "synthetic_step_fault", "file": OWNERS["step"], "package": "time-core"}
            calls = []
            def run(label, command, timeout):
                calls.append((label, command, timeout))
                return json.dumps([item])
            with self.subTest(workers=workers):
                report = {}
                result = MODULE.COMMON.enumerate_mutation_inventories(ROLE.scope, {"step": OWNERS["step"]},
                    policy, Path("/synthetic/leaf/tools"), run, report, deadline=time.monotonic() + 120,
                    maximum_per_file=512, maximum_total=512)
                self.assertEqual(set(result.inventories["step"]), {"synthetic_step_fault"})
                command = self.command(policy)
                self.assertEqual(calls[0][1], [*command[:command.index("--baseline")], "--list", "--json"])
                self.assertNotIn("--cargo-arg=--jobs=1", calls[0][1])
                self.assertEqual(MODULE.COMMON.parse_mutation_listing(json.dumps([item]),
                    expected_jobs=workers)[0], [item])

    def test_retained_campaign_envelope_binds_outer_workers_and_zero_tokens(self):
        work, stable = Path("/synthetic/leaf/work"), Path("/synthetic/stable")
        admitted = {"stable": stable, "readonly_roots": []}
        receipt = {"analysis_admission": {"readonly_roots": []}}
        for workers in (10, 8, 6):
            policy = campaign_policy()
            policy["mutation_jobs"] = workers
            command = self.command(policy)
            campaign = {"command": ["synthetic-envelope", *command], "exit_code": 2,
                        "failure": None, "output": "synthetic result; no mutation executed"}
            with self.subTest(workers=workers), patch.object(MODULE.COMMON.RUNTIME, "_directory"), \
                 patch.object(MODULE, "_frequency_config", return_value={"vendor": "/synthetic/vendor"}), \
                 patch.object(MODULE.COMMON.RUNTIME, "sandbox_command", side_effect=lambda *args, **kw: ["synthetic-envelope", *args[2]]) as sandbox:
                self.assertIs(MODULE.frequency_campaign_result(work, receipt, campaign, "step", ROLE,
                    policy, admitted, {}), campaign)
                self.assertEqual(sandbox.call_args.kwargs["build_jobs"], 1)
                self.assertEqual(sandbox.call_args.kwargs["environment"]["RUST_TEST_THREADS"], "1")
                for flag, foreign in (("--jobs", "6" if workers != 6 else "8"), ("--jobserver-tasks", str(workers))):
                    changed = copy.deepcopy(campaign)
                    index = changed["command"].index(flag) + 1
                    changed["command"][index] = foreign
                    with self.subTest(flag=flag), self.assertRaisesRegex(MODULE.Incomplete, "sandbox command differs"):
                        MODULE.frequency_campaign_result(work, receipt, changed, "step", ROLE, policy, admitted, {})

    def test_complete_ten_receipt_union_reuses_every_existing_leaf_check(self):
        policy = campaign_policy()
        policy["mutation_jobs"] = 8
        admitted = {"inventories": {"stable": "c" * 64}, "policy_sha256": "d" * 64}
        manifest = "tools/standalone/Cargo.toml"
        proof = "tasks/owned-equivalence.md"
        dependency_policy = {"cooldown_admission": {"resolution": {"manifests_sha256": {
            "Cargo.toml": "b" * 64, manifest: "b" * 64}}}}
        role_sources: tuple[str, ...] = (
            *MODULE.PRODUCT.STRICT.WINDOWS_RELEASE_ROLE_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_CNG_ROLE_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_SERVICE_LIBTEST_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_COMPILER_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_MSIX_INERT_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_IDENTITY_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_GUARDIAN_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_ENGINE_HELPER_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_ALLOCATION_ROLE_SOURCES,
            *MODULE.PRODUCT.STRICT.WINDOWS_EVENT_RESOURCE_ROLE_SOURCES,
        )
        identity = {name: "b" * 64 for name in (
            "Cargo.toml", ROLE.scope.policy, *ROLE.bound_inputs, manifest, proof, *role_sources)}
        baseline_count = len(policy["test_inventories"]["baseline"])
        result, baseline = {"gate_passed": True}, {"tests_executed": baseline_count}
        payloads = {owner: {"name": owner + "_fault", "file": filename, "package": "time-core", "diff": "synthetic"}
                    for owner, filename in OWNERS.items()}
        policy["mutation_inventories"] = {owner: {"count": 1, "sha256": MODULE.COMMON.canonical_sha256({
            item["name"]: {key: value for key, value in item.items() if key != "diff"}})}
            for owner, item in payloads.items()}
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            root, paths, documents = Path(directory), [], {}
            for owner in OWNERS:
                parent = root / owner
                parent.mkdir()
                path = parent / "verification.json"
                path.write_text("{}")
                paths.append(path)
                documents[str(path)] = dict(status="passed", selected_lane="mutation", cohort_complete=True,
                    cohort_id=owner, subjects={owner: OWNERS[owner]}, complete_subjects=OWNERS,
                    candidate_sha256=policy["candidate_sha256"], source_sha256=identity,
                    tool_admission_profile="stable-core", all_reviewed_inventory_bindings=policy["mutation_inventories"],
                    analysis_policy_sha256=admitted["policy_sha256"],
                    analysis_admission={"profile": "stable-core", "inventories": admitted["inventories"]},
                    analysis_admission_after={"profile": "stable-core", "inventories": admitted["inventories"], "unchanged": True},
                    owned_output=str(parent), work=str(parent / "work"), tools_sha256={"cargo-mutants": "b" * 64},
                    mutation_enumeration={owner: {"raw_output": json.dumps([payloads[owner]])}},
                    lanes=[{"lane": "mutation-campaign:" + owner, "command": ["synthetic"], "exit_code": 0}],
                    mutation={owner: {**result, "baseline_tests_executed": baseline_count}}, baseline_executions={owner: baseline},
                    phase_step_artifacts={owner: {"synthetic": owner}})
            def read(path):
                if path.name == "outcomes.json": return {"synthetic_outcomes": True}
                return documents[str(path)]
            def artifacts(*args, **kwargs):
                self.assertEqual(kwargs["role"], ROLE)
                return {"synthetic": args[3]}
            for target, name, options in (
                (MODULE, "read_phase_step_policy", {"return_value": policy}),
                (MODULE.PRODUCT, "admit_product", {"return_value": (dependency_policy, {"Cargo.toml": "b" * 64})}),
                (MODULE.COMMON, "admit_mutation_equivalences", {"return_value": [{
                    "mutant": {"file": OWNERS["step"]}, "proof": {"path": proof}}]}),
                (MODULE.PRODUCT, "sha256", {"return_value": "b" * 64}),
                (MODULE.COMMON.ANALYSIS, "admit", {"return_value": admitted}),
                (MODULE.COMMON, "read_analysis_json", {"side_effect": read}),
                (MODULE.COMMON, "require_unchanged", {}),
                (MODULE.COMMON, "tool_path", {"return_value": Path("/tools/cargo-mutants")}),
                (MODULE.COMMON, "_require_private_output", {})):
                stack.enter_context(patch.object(target, name, **options))
            envelopes = stack.enter_context(patch.object(MODULE, "frequency_campaign_result"))
            listings = stack.enter_context(patch.object(MODULE.COMMON, "parse_mutation_listing",
                wraps=MODULE.COMMON.parse_mutation_listing))
            counts = stack.enter_context(patch.object(MODULE.COMMON, "mutation_counts", return_value=result))
            baselines = stack.enter_context(patch.object(MODULE, "_conditioned_baseline", return_value=baseline))
            raw = stack.enter_context(patch.object(MODULE, "frequency_artifact_manifest", side_effect=artifacts))
            process = stack.enter_context(patch("subprocess.Popen"))
            args = arguments("cohort-union", cohort_receipt=paths, output_dir=root / "union")
            report = {}
            MODULE.frequency_cohort_union(args, report, policy, ROLE)
            self.assertEqual(set(report["mutation_cohort_union"]), set(OWNERS))
            self.assertTrue(report["mutation_union_passed"])
            self.assertFalse(report["full_role_qualification"])
            self.assertIn("ten-owner", report["scope"])
            for guard in (envelopes, counts, baselines, raw): self.assertEqual(guard.call_count, len(OWNERS))
            self.assertEqual([call.kwargs["expected_jobs"] for call in listings.call_args_list], [8] * len(OWNERS))
            for receipts in (paths[:-1], [*paths[:-1], paths[0]]):
                with self.subTest(receipts=receipts), self.assertRaises(MODULE.Incomplete):
                    MODULE.frequency_cohort_union(arguments("cohort-union", cohort_receipt=receipts, output_dir=root / "missing"), {}, policy, ROLE)
            child_path = str(root / "clock_map/verification.json")
            child = documents[child_path]
            substituted = {**payloads["clock_map"], "replacement": "changed"}
            for changes, error in (
                ({"cohort_complete": False}, "owner custody"),
                ({"status": "incomplete"}, "owner custody"),
                ({"baseline_executions": {}}, "baseline identities changed"),
                ({"cohort_id": "phase_plan", "subjects": {"phase_plan": OWNERS["phase_plan"]}}, "duplicates an owner"),
                ({"mutation_enumeration": {"clock_map": {"raw_output": json.dumps([substituted])}}},
                 "reviewed count or hash"),
            ):
                with self.subTest(changes=changes), patch.dict(documents, {child_path: {**child, **changes}}):
                    refused = arguments("cohort-union", cohort_receipt=paths, output_dir=root / "refused")
                    with self.assertRaisesRegex(MODULE.Incomplete, error):
                        MODULE.frequency_cohort_union(refused, {}, policy, ROLE)
                    self.assertFalse(refused.output_dir.exists())
            first = documents[str(paths[0])]
            for missing in (manifest, proof):
                first["source_sha256"] = {name: digest for name, digest in identity.items() if name != missing}
                with self.subTest(missing=missing), self.assertRaisesRegex(MODULE.Incomplete, "owner custody"):
                    MODULE.frequency_cohort_union(arguments("cohort-union", cohort_receipt=paths,
                        output_dir=root / "missing-capture"), {}, policy, ROLE)
            first["source_sha256"] = identity
            documents[str(paths[0])]["candidate_sha256"] = "0" * 64
            with self.assertRaises(MODULE.Incomplete):
                MODULE.frequency_cohort_union(arguments("cohort-union", cohort_receipt=paths, output_dir=root / "stale"), {}, policy, ROLE)
            process.assert_not_called()

    def test_debug_profile_accepts_only_the_exact_phase_step_scope(self):
        with tempfile.TemporaryDirectory() as directory:
            config = Path(directory) / "config.toml"
            before = '[source.crates-io]\nreplace-with = "reviewed"\n[source.reviewed]\ndirectory = "/synthetic/vendor"\n'
            config.write_text(before)
            session = SimpleNamespace(config=config, vendor=Path("/synthetic/vendor"),
                config_sha256=hashlib.sha256(before.encode()).hexdigest())
            def configure(text):
                config.write_text(text)
                session.config_sha256 = hashlib.sha256(text.encode()).hexdigest()
            session.configure = configure
            report = {}
            MODULE.configure_phase_plan_mutation(session, campaign_policy(), report, ROLE)
            self.assertEqual(tomllib.loads(config.read_text())["profile"],
                             {"dev": {"debug": 0}, "test": {"debug": 0}})
            self.assertFalse(report["mutation_debug_configuration"]["other_profile_settings_changed"])
            for wrong_scope in (MODULE.FREQUENCY_PRIOR_SCOPE,
                                MODULE.COMMON.Scope("time-core", ROLE.scope.subjects[:-1], ROLE.scope.policy)):
                wrong = MODULE.ConditionedAnalysisRole(ROLE.selector, ROLE.label, wrong_scope,
                    ROLE.fixed, ROLE.bound_inputs, ROLE.required_tests, ROLE.required_doctests, ROLE.coverage_tests)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE.configure_phase_plan_mutation(session, campaign_policy(), {}, wrong)

    def private_fixture(self, directory):
        """Capture actual legacy discovery for unchanged legacy decoder controls.

        Keep exact historical counter, parent and manifest bytes together.
        Historical payloads below are never renamed or promoted.
        Grouped controls use their separately captured current complete layout.
        """
        root = Path(directory)
        names = set(MODULE._PHASE_STEP_PRIVATE_TEST_BINDINGS)
        names.update(edge[0] for row in MODULE._PHASE_STEP_PRIVATE_TEST_BINDINGS.values() for edge in row[2])
        names.add("scripts/core-test-layout.py")
        identity = {}
        for name in names:
            raw = (ROOT / name).read_bytes()
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(raw)
            identity[name] = hashlib.sha256(raw).hexdigest()
        self.assertEqual(hashlib.sha256(LEGACY_CORE_TEST_MANIFEST).hexdigest(),
                         LEGACY_CORE_TEST_MANIFEST_SHA256)
        manifest: str = "crates/time-core/Cargo.toml"
        (root / manifest).write_bytes(LEGACY_CORE_TEST_MANIFEST)
        identity[manifest] = LEGACY_CORE_TEST_MANIFEST_SHA256
        capture_reviewed_test(root, identity, MODULE._PHASE_STEP_COUNTER_SOURCE[0],
                              "step_counter-56465eee.rs.txt")
        capture_reviewed_test(root, identity, MODULE._PHASE_STEP_COUNTER_GUARD_PARENT[0],
                              "phase_plan_lifecycle-cbd92ed6.rs.txt")
        self.assertEqual(MODULE._captured_core_test_layout(root, identity), "legacy")
        return root, identity

    def test_actual_private_chains_resolve_adjacent_tests_and_top_level_owner(self):
        cases = (
            ("step_contracts", "matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue", "--test phase_plan"),
            ("step_qualification", "matched_step_rate_overflow_retains_known_effect_beside_finite_neighbor", "--test phase_plan"),
            ("step_diagnostics", "matched_step_constructor_diagnostics_are_opaque_and_preserve_checked_receipts", "--test phase_plan"),
            ("step_counter", "known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map", "--lib"),
            ("adaptive_horizon", "adaptive_near_minimum_quantizes_before_integer_clamping", "--lib"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.private_fixture(directory)
            for module, name, expected in cases:
                source = f"crates/time-core/tests/private/{module}.rs"
                namespace = ("reference_input::rate_delivery::phase_plan::tests::step_counter" if module == "step_counter" else
                    "reference_input::rate_delivery::phase_plan::adaptive::tests" if module == "adaptive_horizon" else module)
                cause = {"source": source, "test": namespace + "::" + name}
                with self.subTest(module=module):
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE), expected)
            direct = {"source": MODULE._PHASE_STEP_TEST_ROOT,
                "test": "matched_step_accounts_actual_effect_and_requires_fresh_evidence_for_both_signs"}
            self.assertEqual(MODULE._frequency_failed_target(direct, root, identity, role=LEGACY_ROLE), "--test phase_plan")
            source = "crates/time-core/tests/private/step_diagnostics.rs"
            cause = {"source": source, "test": "step_diagnostics::matched_step_neutral_diagnostic_has_no_delegated_cause"}
            self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE), "--test phase_plan")

    def test_automatic_private_chains_reject_foreign_and_duplicate_ownership(self) -> None:
        cases: tuple[tuple[str, str, str, str, str], ...] = (
            ("automatic_numeric", "automatic_numeric", "tests",
             "regression::chart::roundoff::automatic::tests",
             "known_phase_and_step_predictions_match_independent_dyadic_oracles"),
            ("automatic_comparison", "automatic_selector", "comparison_tests",
             "reference_input::rate_delivery::phase_plan::automatic::comparison_tests",
             "exact_sum_comparison_keeps_low_bits_and_supported_boundaries"),
        )
        for child, owner, module, namespace, test in cases:
            source: str = f"crates/time-core/tests/private/{child}.rs"
            parent: str = OWNERS[owner]
            cause: dict = {"source": source, "test": namespace + "::" + test}
            for variant in ("healthy", "foreign_namespace", "duplicate_include", "foreign_root"):
                with self.subTest(child=child, variant=variant), tempfile.TemporaryDirectory() as directory:
                    root, identity = self.private_fixture(directory)
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE), "--lib")
                    if variant == "healthy":
                        continue
                    altered: dict = dict(cause)
                    if variant == "foreign_namespace":
                        altered["test"] = "foreign::" + test
                        expected: str = "foreign module namespace"
                    else:
                        changed: str = parent if variant == "duplicate_include" else OWNERS["phase_plan"]
                        path: Path = root / changed
                        path.write_text(path.read_text() +
                            f'\n#[path = "../../../../tests/private/{child}.rs"]\nmod another_owner;\n')
                        identity[changed] = hashlib.sha256(path.read_bytes()).hexdigest()
                        expected = "duplicated literal include" if variant == "duplicate_include" else "ambiguous reviewed-root"
                    with self.assertRaisesRegex(MODULE.Incomplete, expected):
                        MODULE._frequency_failed_target(altered, root, identity, role=LEGACY_ROLE)

    def test_actual_nested_step_counter_tests_keep_the_parent_helper_cause(self):
        """Actual reference-input 206/211/222 faults reach this checked parent helper."""
        tests = (
            "known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts",
            "known_step_fresh_recovery_retains_counter_witness_and_rejects_old_absolute_map",
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.private_fixture(directory)
            parent = MODULE._PHASE_STEP_LIFECYCLE
            child = "crates/time-core/tests/private/step_counter.rs"
            self.assertIn("fn prepared_private_baseline_receiver", (root / parent).read_text())
            self.assertIn("prepared_private_baseline_receiver(fixture, chart)?", (root / child).read_text())
            self.assertTrue((root / parent).read_text().splitlines()[1153].lstrip().startswith("assert!("))
            for name in tests:
                cause = {"source": parent, "line": 1154, "column": 5,
                    "test": "reference_input::rate_delivery::phase_plan::tests::step_counter::" + name}
                with self.subTest(name=name):
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE), "--lib")
                    self.assertEqual(MODULE._frequency_failed_target({**cause, "source": child},
                        root, identity, role=LEGACY_ROLE), "--lib")

    def test_actual_reference_input_readiness_uses_its_integration_include(self):
        """Actual caught reference-input faults use this existing independent test owner."""
        source = "crates/time-core/tests/private/reference_input_readiness.rs"
        parent = "crates/time-core/tests/chart_combination_lifecycle.rs"
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.private_fixture(directory)
            for name in (source, parent):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes((ROOT / name).read_bytes())
                identity[name] = hashlib.sha256(path.read_bytes()).hexdigest()
            for test in ("achieved_phase_dyadics_change_coordinates_and_preserve_rate",
                         "achieved_phase_context_and_scalar_rejections_preserve_ready_owner"):
                with self.subTest(test=test):
                    cause = {"source": source, "test": "reference_input_readiness::" + test}
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE),
                                     "--test chart_combination_lifecycle")

    def test_parent_helper_cannot_borrow_a_sibling_descendant_or_foreign_namespace(self):
        parent = MODULE._PHASE_STEP_LIFECYCLE
        child = "crates/time-core/tests/private/step_counter.rs"
        namespace = "reference_input::rate_delivery::phase_plan::tests"
        cases = (
            (parent, namespace + "::adaptive::tests::adaptive_near_minimum_quantizes_before_integer_clamping"),
            (child, namespace + "::actual_unknown_reception_latches_frequency_before_private_projection"),
            (parent, namespace + "::step_counter::foreign::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.private_fixture(directory)
            for source, test in cases:
                with self.subTest(test=test), self.assertRaisesRegex(MODULE.Incomplete, "foreign module"):
                    MODULE._frequency_failed_target({"source": source, "test": test}, root, identity, role=LEGACY_ROLE)

    def test_nested_helper_requires_the_child_test_declaration_and_both_source_hashes(self):
        parent = MODULE._PHASE_STEP_LIFECYCLE
        child = "crates/time-core/tests/private/step_counter.rs"
        name = "known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts"
        cause = {"source": parent, "test": "reference_input::rate_delivery::phase_plan::tests::step_counter::" + name}
        for variant in ("removed", "duplicate", "child_drift", "parent_drift", "include_duplicate"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.private_fixture(directory)
                changed = parent if variant in {"parent_drift", "include_duplicate"} else child
                path = root / changed
                original = path.read_text()
                if variant == "removed":
                    replacement = original.replace("#[test]\nfn " + name, "fn " + name)
                elif variant == "duplicate":
                    replacement = original + "\n#[test]\nfn " + name + "() {}\n"
                elif variant == "include_duplicate":
                    replacement = original + '\n#[path = "step_counter.rs"]\nmod duplicate;\n'
                else:
                    replacement = original + "\n// drift after source capture\n"
                self.assertNotEqual(original, replacement)
                path.write_text(replacement)
                if not variant.endswith("_drift"):
                    identity[changed] = hashlib.sha256(path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE)

    def test_reference_input_integration_owner_rejects_changed_and_duplicate_includes(self):
        source = "crates/time-core/tests/private/reference_input_readiness.rs"
        parent = "crates/time-core/tests/chart_combination_lifecycle.rs"
        cause = {"source": source, "test": "reference_input_readiness::achieved_phase_dyadics_change_coordinates_and_preserve_rate"}
        for variant in ("module", "duplicate", "source_drift"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.private_fixture(directory)
                path = root / (source if variant == "source_drift" else parent)
                text = path.read_text()
                if variant == "module":
                    path.write_text(text.replace("mod reference_input_readiness;", "mod foreign;"))
                elif variant == "duplicate":
                    path.write_text(text + '\n#[path = "private/reference_input_readiness.rs"]\nmod duplicate;\n')
                else:
                    path.write_text(text + "\n// changed after capture\n")
                if variant != "source_drift":
                    identity[parent] = hashlib.sha256(path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE)

    def causal_fixture(self, directory):
        """Bind synthetic raw diagnostics to exact historical preimages, not current Rust."""
        root, identity = self.private_fixture(directory)
        for name, historical in (
            ("crates/time-core/src/reference_input.rs", "reference_input.rs.txt"),
            ("crates/time-core/src/reference_input/rate_delivery.rs", "rate_delivery.rs.txt"),
            ("crates/time-core/src/lib.rs", None),
        ):
            raw = historical_causal_bytes(historical) if historical is not None else (ROOT / name).read_bytes()
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(raw)
            identity[name] = hashlib.sha256(raw).hexdigest()
        return root, identity

    def historical_parent_result_fixture(self, directory):
        """Bind the literal Result and diff rows to their original 9cbdc249 owner."""
        root, identity = self.causal_fixture(directory)
        source = MODULE.COMMON.read_analysis_bytes(
            HISTORICAL_PARENT_RESULT_SOURCE, maximum=256 * 1024)
        self.assertEqual(hashlib.sha256(source).hexdigest(), HISTORICAL_PARENT_RESULT_SHA256)
        owner = OWNERS["phase_plan"]
        (root / owner).write_bytes(source)
        identity[owner] = HISTORICAL_PARENT_RESULT_SHA256
        return root, identity

    def result_sections(self):
        return [{"test": "reference_input::rate_delivery::phase_plan::tests::step_counter::known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts",
                 "body": 'Error: Custom { kind: Other, error: "numeric failure cannot undo a Known step" }',
                 "section_sha256": "a" * 64}]

    def adaptive_auxiliary_fixture(self, directory, *, expanded=False):
        """Retain the exact historical or expanded adaptive test and mutant bytes."""
        root, identity = self.causal_fixture(directory)
        test_source = "crates/time-core/tests/private/adaptive_horizon.rs"
        test_path = root / test_source
        test_fixture = "adaptive_horizon-expanded.rs.txt" if expanded else "adaptive_horizon.rs.txt"
        tests = historical_causal_bytes(test_fixture)
        test_path.write_bytes(tests)
        identity[test_source] = HISTORICAL_CAUSAL_INPUTS[test_fixture]
        adaptive = OWNERS["adaptive_horizon"]
        (root / adaptive).write_bytes(historical_causal_bytes("adaptive.rs.txt"))
        identity[adaptive] = HISTORICAL_CAUSAL_INPUTS["adaptive.rs.txt"]
        filename = OWNERS["adaptive_horizon"]
        mutant = {"name": filename + ":279:35: replace / with * in adaptive_ceil_nanoseconds",
            "package": "time-core", "file": filename, "function": {
                "function_name": "adaptive_ceil_nanoseconds",
                "return_type": "-> Result<u64, FixturePhaseError>",
                "span": {"start": {"line": 251, "column": 1}, "end": {"line": 289, "column": 2}}},
            "span": {"start": {"line": 279, "column": 35}, "end": {"line": 279, "column": 36}},
            "replacement": "*", "genre": "BinaryOperator"}
        source = (root / filename).read_text()
        changed = source.replace("let whole = numerator / denominator;",
            "let whole = numerator * /* ~ changed by cargo-mutants ~ */ denominator;")
        diff = "".join(difflib.unified_diff(source.splitlines(keepends=True),
            changed.splitlines(keepends=True), fromfile=filename,
            tofile="replace / with * in adaptive_ceil_nanoseconds", n=8))
        self.assertEqual(MODULE.COMMON.canonical_sha256(mutant),
            "3d7b8cefa055743424d769a21990b58b68abf5b452c4835f84c2c20d42415582")
        self.assertEqual(hashlib.sha256(diff.encode()).hexdigest(),
            "b2f387332cd3d53f202d274f70cff7548d313ab712370dd4fed5964a333347cd")
        manifest = "policy/tool-manifest.json"
        path = root / manifest
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(historical_causal_bytes("tool-manifest.json.txt"))
        identity[manifest] = hashlib.sha256(path.read_bytes()).hexdigest()
        return root, identity, mutant, diff

    def adaptive_auxiliary_output(self, root, *, include_assertions=True, omit_auxiliary=False,
                                  expanded=False, omit_witness=False, include_auxiliary=True):
        """Join the selected overflow roster with independently owned assertions."""
        prefix = "reference_input::rate_delivery::phase_plan::adaptive::tests::"
        auxiliary = [prefix + name for name in (
            "adaptive_clamps_keep_original_integer_limits_and_refuse_nonzero_underflow",
            "adaptive_policy_uses_exact_selected_horizon_for_its_existing_rate_bound",
            "adaptive_private_numeric_boundaries_keep_healthy_neighbors",
            "adaptive_small_debt_threshold_equality_and_adjacent_bits_are_distinct")]
        if expanded:
            auxiliary.append(prefix + "adaptive_dyadic_horizon_obeys_exact_ceiling_and_clamp")
        bodies = {test: f"thread '{test}' panicked at {OWNERS['adaptive_horizon']}:279:25:\n"
            "attempt to multiply with overflow\n" for test in (auxiliary if include_auxiliary else ())}
        if omit_auxiliary:
            del bodies[auxiliary[-1]]
        if include_assertions:
            source = "crates/time-core/tests/private/adaptive_horizon.rs"
            lines = (root / source).read_text().splitlines()
            for name, statement in (
                ("adaptive_duration_ceiling_preserves_fractional_nanoseconds_at_large_seconds",
                 "product_ok(super::adaptive_ceil_nanoseconds(seconds))?"),
                ("adaptive_near_minimum_quantizes_before_integer_clamping",
                 "product_ok(area.horizon(policy, debt))?")):
                if omit_witness and name == "adaptive_duration_ceiling_preserves_fractional_nanoseconds_at_large_seconds":
                    continue
                start = next(i for i, line in enumerate(lines) if line.startswith("fn " + name + "("))
                line = next(i for i in range(start + 1, len(lines)) if statement in lines[i])
                column = lines[line].index("product_ok") + 1
                test = prefix + name
                bodies[test] = (f"thread '{test}' panicked at {source}:{line + 1}:{column}:\n"
                    'valid NoEffect fixture was refused: Some("fixture phase: adaptive horizon rejected")\n')
        names = sorted(bodies)
        text = "".join(f"test {test} ... FAILED\n" for test in names) + "\nfailures:\n\n"
        text += "".join(f"---- {test} stdout ----\n{bodies[test]}\n" for test in names)
        text += "failures:\n" + "".join(f"    {test}\n" for test in names)
        text += (f"\ntest result: FAILED. 0 passed; {len(names)} failed; 0 ignored; 0 measured; "
                 "0 filtered out; finished in 0.00s\n"
                 "error: test failed, to rerun pass `-p time-core --lib`\n")
        return text, {"test_inventories": {"baseline": names}}

    def test_actual_adaptive_overflow_frames_remain_zero_credit_beside_real_assertions(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.adaptive_auxiliary_fixture(directory)
            text, policy = self.adaptive_auxiliary_output(root)
            observations = []
            _, causes = MODULE._frequency_caught_text(text, root, identity, policy,
                mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=observations)
            self.assertEqual(len(causes), 2)
            self.assertTrue(all(cause["kind"] == "product_ok" for cause in causes))
            self.assertEqual(len(observations), 4)
            self.assertTrue(all(row["kind"] == "auxiliary_arithmetic_panic"
                and row["kill_credit"] == 0 and row["cargo_target"] == "--lib" for row in observations))

    def test_expanded_adaptive_overflows_require_exact_source_roster_and_witness(self):
        prefix = "reference_input::rate_delivery::phase_plan::adaptive::tests::"
        new_test = prefix + "adaptive_dyadic_horizon_obeys_exact_ceiling_and_clamp"
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.adaptive_auxiliary_fixture(directory, expanded=True)
            output, policy = self.adaptive_auxiliary_output(root, expanded=True)
            observations = []
            _, causes = MODULE._frequency_caught_text(output, root, identity, policy,
                mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=observations)
            self.assertEqual(len(observations), 5)
            self.assertEqual(sum(row["test"] == new_test for row in observations), 1)
            self.assertTrue(all(row["kill_credit"] == 0 for row in observations))
            self.assertEqual(len(causes), 2)
            self.assertNotIn(new_test, [cause["test"] for cause in causes])
            for options in ({"omit_auxiliary": True}, {"include_auxiliary": False}, {"omit_witness": True}):
                with self.subTest(options=options):
                    output, policy = self.adaptive_auxiliary_output(root, expanded=True, **options)
                    with self.assertRaisesRegex(MODULE.Incomplete, "roster or its exact separate direct assertion"):
                        MODULE._frequency_caught_text(output, root, identity, policy,
                            mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=[])
            test_source = "crates/time-core/tests/private/adaptive_horizon.rs"
            test_path = root / test_source
            test_path.write_bytes(test_path.read_bytes() + b"\n// foreign test bytes\n")
            identity[test_source] = hashlib.sha256(test_path.read_bytes()).hexdigest()
            output, policy = self.adaptive_auxiliary_output(root)
            with self.assertRaisesRegex(MODULE.Incomplete, "no exact reviewed source/test/mutation binding"):
                MODULE._frequency_caught_text(output, root, identity, policy,
                    mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=[])

    def test_adaptive_auxiliary_panics_require_complete_roster_and_independent_assertion(self):
        for assertions, omit, retained in ((False, False, True), (True, True, True), (True, False, False)):
            with self.subTest(assertions=assertions, omit=omit, retained=retained), tempfile.TemporaryDirectory() as directory:
                root, identity, mutant, diff = self.adaptive_auxiliary_fixture(directory)
                text, policy = self.adaptive_auxiliary_output(root,
                    include_assertions=assertions, omit_auxiliary=omit)
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_caught_text(text, root, identity, policy,
                        mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=[] if retained else None)

    def test_adaptive_auxiliary_frame_rejects_foreign_changed_or_infrastructure_causes(self):
        variants = ("role", "descriptor", "diff", "span", "source", "test_source", "compiler",
            "test", "location", "message", "prefix", "suffix", "duplicate", "include")
        for variant in variants:
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity, mutant, diff = self.adaptive_auxiliary_fixture(directory)
                test = ("reference_input::rate_delivery::phase_plan::adaptive::tests::"
                    "adaptive_clamps_keep_original_integer_limits_and_refuse_nonzero_underflow")
                body = f"thread '{test}' panicked at {OWNERS['adaptive_horizon']}:279:25:\nattempt to multiply with overflow\n"
                role = LEGACY_ROLE
                if variant == "role":
                    text, policy = self.adaptive_auxiliary_output(root)
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE._frequency_caught_text(text, root, identity, policy, mutant=mutant,
                            mutant_diff=diff, role=MODULE._baseline_feedback_role(), uncredited=[])
                    continue
                elif variant == "descriptor": mutant["name"] += " foreign"
                elif variant == "diff": diff += "\n"
                elif variant == "span": mutant["span"]["end"]["column"] += 1
                elif variant == "test": test = "foreign::" + test; body = body.replace("thread '", "thread 'foreign::")
                elif variant == "location": body = body.replace(":279:25:", ":279:26:")
                elif variant == "message": body = body.replace("multiply with overflow", "divide by zero")
                elif variant == "prefix": body = "failed to spawn\n" + body
                elif variant == "suffix": body += "Error: out of memory\n"
                elif variant == "duplicate": body += body
                elif variant in {"source", "test_source", "compiler"}:
                    name = {"source": OWNERS["adaptive_horizon"], "compiler": "policy/tool-manifest.json",
                        "test_source": "crates/time-core/tests/private/adaptive_horizon.rs"}[variant]
                    path = root / name
                    path.write_bytes(path.read_bytes() + b"\n// changed source\n")
                else:
                    path = root / OWNERS["adaptive_horizon"]
                    path.write_text(path.read_text() + '\n#[path = "../../../../tests/private/adaptive_horizon.rs"]\nmod duplicate;\n')
                    identity[OWNERS["adaptive_horizon"]] = hashlib.sha256(path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._baseline_feedback_auxiliary_panic(body, test, root, identity, mutant, diff, role)

    def test_actual_reference_mapping_result_sections_are_explicitly_zero_credit(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            for key in ("324:42", "325:51", "331:29"):
                case = _PHASE_STEP_CAUSAL_SPECIMENS[key]
                with self.subTest(key=key):
                    observations = MODULE._baseline_feedback_result_sections(self.result_sections(),
                        root, identity, case["mutant"], case["diff"], LEGACY_ROLE)
                    self.assertEqual(len(observations), 1)
                    self.assertEqual(observations[0]["kill_credit"], 0)
                    self.assertEqual(observations[0]["cargo_target"], "--lib")

    def test_actual_reference_round_const_trait_triplet_keeps_all_owned_diagnostics(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["608:9"]
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            causes = MODULE._frequency_compiler_errors(copy.deepcopy(case["records"]), root, identity,
                mutant=case["mutant"], mutant_diff=case["diff"], role=LEGACY_ROLE)
            self.assertEqual([cause["code"] for cause in causes], ["E0658", None, "E0015"])
            self.assertTrue(all(cause["primary"][0]["source"] == "crates/time-core/src/reference_input.rs"
                                and cause["primary"][0]["line"] == 608 for cause in causes))

    def test_phase_step_result_observations_reject_foreign_and_changed_causal_inputs(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["324:42"]
        for variant in ("unknown_mutant", "absent_fault", "diff", "body", "foreign_test", "extra_section", "empty", "nondict", "section_hash", "source", "include"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                mutant, diff = copy.deepcopy(case["mutant"]), case["diff"]
                sections = self.result_sections()
                if variant == "unknown_mutant":
                    mutant["name"] += " foreign descriptor"
                elif variant == "absent_fault":
                    mutant = diff = None
                elif variant == "diff":
                    diff += "\n"
                elif variant == "body":
                    sections[0]["body"] += "\nError: failed to spawn"
                elif variant == "foreign_test":
                    sections[0]["test"] = "foreign::" + sections[0]["test"]
                elif variant == "extra_section":
                    sections *= 2
                elif variant == "empty":
                    sections = []
                elif variant == "nondict":
                    sections = [None]
                elif variant == "section_hash":
                    sections[0]["section_sha256"] = "not a digest"
                else:
                    name = ("crates/time-core/tests/private/step_counter.rs" if variant == "source"
                            else MODULE._PHASE_STEP_LIFECYCLE)
                    path = root / name
                    path.write_text(path.read_text() + ("\n// source drift\n" if variant == "source"
                        else '\n#[path = "step_counter.rs"]\nmod duplicate;\n'))
                    identity[name] = hashlib.sha256(path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._baseline_feedback_result_sections(sections, root, identity, mutant, diff, LEGACY_ROLE)
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            with self.assertRaises(MODULE.Incomplete):
                MODULE._baseline_feedback_result_sections(self.result_sections(), root, identity,
                    case["mutant"], case["diff"], MODULE._frequency_prior_role())

    def test_result_error_without_a_separate_assertion_still_cannot_kill(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["324:42"]
        section = self.result_sections()[0]
        test, body = section["test"], section["body"]
        text = (f"test {test} ... FAILED\n\nfailures:\n\n---- {test} stdout ----\n{body}\n\n"
                f"failures:\n    {test}\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
                "error: test failed, to rerun pass `-p time-core --lib`\n")
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            policy = {"test_inventories": {"baseline": [test]}}
            with self.assertRaisesRegex(MODULE.Incomplete, "no separate owned semantic assertion"):
                MODULE._frequency_caught_text(text, root, identity, policy, mutant=case["mutant"],
                    mutant_diff=case["diff"], role=LEGACY_ROLE, uncredited=[])

    def test_phase_step_const_companion_refuses_unbalanced_foreign_or_changed_triplets(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["608:9"]
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            compiled = MODULE._frequency_mutation_source(root, identity, case["mutant"], case["diff"], role=LEGACY_ROLE)
            for variant in ("missing", "duplicate", "double_triplet", "message", "span", "target", "mutant", "diff", "compiled", "source", "role"):
                records, mutant = copy.deepcopy(case["records"]), copy.deepcopy(case["mutant"])
                changed, diff, bindings, role = compiled, case["diff"], dict(identity), LEGACY_ROLE
                if variant == "missing":
                    records.pop(0)
                elif variant == "duplicate":
                    records.append(copy.deepcopy(records[0]))
                elif variant == "double_triplet":
                    records *= 2
                elif variant == "message":
                    records[0]["message"]["message"] += " unrelated"
                elif variant == "span":
                    records[0]["message"]["spans"][0]["column_start"] += 1
                elif variant == "target":
                    for record in records:
                        record["target"]["test"] = False
                elif variant == "mutant":
                    mutant["name"] += " unknown"
                elif variant == "diff":
                    diff += "\n"
                elif variant == "compiled":
                    changed = (compiled[0], compiled[1] + b"\n")
                elif variant == "source":
                    bindings[compiled[0]] = "a" * 64
                elif variant == "role":
                    role = MODULE._baseline_feedback_role()
                uncoded = next(record for record in records if record["message"]["code"] is None)
                with self.subTest(variant=variant):
                    try:
                        admitted = MODULE._phase_step_compiler_cause(records, uncoded,
                            mutant, diff, changed, root, bindings, role)
                    except MODULE.Incomplete:
                        admitted = False
                    self.assertFalse(admitted)
            for variant in ("duplicate", "message"):
                records = copy.deepcopy(case["records"])
                if variant == "duplicate":
                    records += copy.deepcopy(records)
                else:
                    records[1]["message"]["message"] = "arbitrary uncoded error"
                with self.subTest(receiver=variant), self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_compiler_errors(records, root, identity, mutant=case["mutant"],
                        mutant_diff=case["diff"], role=LEGACY_ROLE)

    def test_actual_rate_delivery_compiler_family_neighbors_remain_unviable_only(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            for key, expected in (("rate:464:9", ["E0658", None, "E0015"]),
                                  ("rate:608:9", [None]), ("rate:613:9", [None])):
                case = _PHASE_STEP_CAUSAL_SPECIMENS[key]
                with self.subTest(key=key):
                    causes = MODULE._frequency_compiler_errors(copy.deepcopy(case["records"]), root, identity,
                        mutant=case["mutant"], mutant_diff=case["diff"], role=LEGACY_ROLE)
                    self.assertEqual([cause["code"] for cause in causes], expected)

    def test_actual_rate_delivery_result_neighbors_are_explicitly_zero_credit(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            for key in ("rate:546:9", "rate:800:40", "rate:801:49"):
                case = _PHASE_STEP_CAUSAL_SPECIMENS[key]
                with self.subTest(key=key):
                    observed = MODULE._baseline_feedback_result_sections(case["result_sections"],
                        root, identity, case["mutant"], case["diff"], LEGACY_ROLE)
                    self.assertEqual([value["kill_credit"] for value in observed], [0])
                    self.assertEqual([value["cargo_target"] for value in observed], ["--lib"])

    def test_actual_nine_parent_imported_guard_rows_keep_their_real_assertion_owner(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.causal_fixture(directory)
            observed = 0
            for key, case in _PHASE_STEP_PARENT_CAUSAL_SPECIMENS.items():
                if not case["guard_assertions"]:
                    continue
                observed += 1
                with self.subTest(key=key):
                    for witness in case["guard_assertions"]:
                        witness = self.current_counter_witness(root, witness)
                        cause = MODULE._frequency_assertion(root, identity, witness["source"],
                            witness["line"], witness["column"], witness["message"],
                            test=witness["test"], role=LEGACY_ROLE)
                        self.assertEqual(cause["kind"], "product_ok")
                        cause["test"] = witness["test"]
                        self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=LEGACY_ROLE), "--lib")
            self.assertEqual(observed, 9)

    def current_counter_witness(self, root, witness):
        """Locate the same retained call statement in current source for a decoder unit control.

        The original literal keeps its historical coordinates. This copied input
        is explicitly synthetic after test edits; no raw receipt is reclassified.
        """
        anchors = {
            124: "    product_ok(controller_map_rule(owner.chart(), &healthy))?;",
            158: "    let issued = product_ok(owner.issue_step(",
            179: "    let mut current = product_ok(retired.resume_fresh(controller_clock_point(2, 8)?))?;",
            195: "    product_ok(owner.issue_step(",
        }
        source = (root / MODULE._PHASE_STEP_COUNTER_SOURCE[0]).read_text()
        matches = list(re.finditer(r"(?m)^" + re.escape(anchors[witness["line"]]) + r"$", source))
        if len(matches) != 1:
            name = witness["test"].rsplit("::", 1)[-1]
            declaration = list(re.finditer(r"(?m)^fn " + re.escape(name) + r"\s*\(", source))
            self.assertEqual(len(declaration), 1)
            first = declaration[0].start()
            last = source.index("\n}", first)
            matches = [match for match in matches if first <= match.start() < last]
        self.assertEqual(len(matches), 1)
        return {**witness, "line": source[:matches[0].start()].count("\n") + 1}

    def test_actual_five_parent_result_rows_remain_zero_credit_with_exact_targets(self):
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.historical_parent_result_fixture(directory)
            observed = sections = 0
            for key, case in _PHASE_STEP_PARENT_CAUSAL_SPECIMENS.items():
                if "result_sections" not in case:
                    continue
                observed += 1
                sections += len(case["result_sections"])
                with self.subTest(key=key):
                    output = MODULE._baseline_feedback_result_sections(case["result_sections"],
                        root, identity, case["mutant"], case["diff"], LEGACY_ROLE)
                    self.assertEqual(len(output), len(case["result_sections"]))
                    self.assertEqual([row["kill_credit"] for row in output], [0] * len(output))
                    target = "--test phase_plan" if key.startswith("1846:") else "--lib"
                    self.assertEqual([row["cargo_target"] for row in output], [target] * len(output))
            self.assertEqual((observed, sections), (5, 8))

    def test_grouped_counter_guard_requires_current_parent_child_and_role(self) -> None:
        """A legacy preimage with a recomputed hash cannot qualify a grouped assertion."""
        witness = _PHASE_STEP_PARENT_CAUSAL_SPECIMENS["899:50:=="]["guard_assertions"][0]
        for variant in ("current", "parent", "child", "role"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                identity = capture_current_core_source(root)
                if variant == "parent":
                    capture_reviewed_test(root, identity, MODULE._PHASE_STEP_COUNTER_GUARD_PARENT[0],
                                          "phase_plan_lifecycle-cbd92ed6.rs.txt")
                elif variant == "child":
                    capture_reviewed_test(root, identity, MODULE._PHASE_STEP_COUNTER_SOURCE[0],
                                          "step_counter-56465eee.rs.txt")
                case = self.current_counter_witness(root, witness)
                args = (root, identity, case["source"], case["line"], case["column"], case["message"])
                if variant == "current":
                    cause = MODULE._frequency_assertion(*args, test=case["test"], role=ROLE)
                    self.assertEqual(cause["kind"], "product_ok")
                    cause["test"] = case["test"]
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--lib")
                    sibling: str = (
                        "reference_input::rate_delivery::phase_plan::tests::step_counter::"
                        "known_step_arithmetic_failure_commits_final_cursor_target_and_actual_facts"
                    )
                    with self.assertRaisesRegex(MODULE.Incomplete, "outside the reported test body"):
                        MODULE._frequency_assertion(*args, test=sibling, role=ROLE)
                    self.assertEqual(MODULE._frequency_assertion(
                        *args, test=case["test"], role=ROLE)["kind"], "product_ok")
                    result = MODULE._phase_step_result_registry(root, identity)
                    counters = {name: entry for name, entry in result.items() if "::step_counter::" in name}
                    self.assertEqual(len(counters), 2)
                    for name, (binding, diagnostics) in counters.items():
                        self.assertEqual(binding, (cause["source"], identity[cause["source"]]))
                        self.assertEqual(diagnostics, MODULE._PHASE_STEP_RESULT_TESTS[name][1])
                else:
                    with self.assertRaisesRegex(MODULE.Incomplete, "imported guard (parent|child|layout)"):
                        MODULE._frequency_assertion(*args, test=case["test"],
                            role=LEGACY_ROLE if variant == "role" else ROLE)

    def test_imported_guard_refuses_changed_sources_and_foreign_owners(self):
        witness = _PHASE_STEP_PARENT_CAUSAL_SPECIMENS["899:50:=="]["guard_assertions"][0]
        for variant in ("missing_import", "alias", "parent_drift", "parent_identity", "child_identity",
                        "foreign_test", "foreign_role", "message", "sibling"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                case, role = self.current_counter_witness(root, witness), LEGACY_ROLE
                child = MODULE._PHASE_STEP_COUNTER_SOURCE[0]
                parent = MODULE._PHASE_STEP_COUNTER_GUARD_PARENT[0]
                if variant in {"missing_import", "alias"}:
                    path = root / child
                    replacement = "producer," if variant == "missing_import" else "producer, product_ok as other_guard,"
                    path.write_text(path.read_text().replace("producer, product_ok,", replacement, 1))
                    identity[child] = hashlib.sha256(path.read_bytes()).hexdigest()
                elif variant == "parent_drift":
                    path = root / parent
                    path.write_text(path.read_text() + "\n// changed helper owner\n")
                    identity[parent] = hashlib.sha256(path.read_bytes()).hexdigest()
                elif variant == "parent_identity":
                    identity[parent] = "a" * 64
                elif variant == "child_identity":
                    identity[child] = "a" * 64
                elif variant == "foreign_test":
                    case["test"] = "reference_input::rate_delivery::phase_plan::tests::private_controller_map_observe_rechecks_context_and_expiry"
                elif variant == "foreign_role":
                    role = MODULE._frequency_prior_role()
                elif variant == "message":
                    case["message"] = "a foreign construction error"
                else:
                    sibling = "crates/time-core/tests/private/step_diagnostics.rs"
                    self.assertEqual(MODULE._phase_step_tracked_guard_source(root, identity, sibling,
                        (root / sibling).read_text(), case["test"], role), (root / sibling).read_text())
                    continue
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_assertion(root, identity, case["source"], case["line"],
                        case["column"], case["message"], test=case["test"], role=role)

    def test_imported_guard_shape_checks_survive_isolated_test_only_pin_changes(self):
        """Reach the actual structural guards independently of their immutable source pins."""
        witness = _PHASE_STEP_PARENT_CAUSAL_SPECIMENS["899:50:=="]["guard_assertions"][0]
        for variant in ("missing_import", "alias", "wrong_helper", "nontrack", "changed_prefix", "duplicate_helper"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                case = self.current_counter_witness(root, witness)
                child = MODULE._PHASE_STEP_COUNTER_SOURCE[0]
                parent = MODULE._PHASE_STEP_COUNTER_GUARD_PARENT[0]
                name = child if variant in {"missing_import", "alias"} else parent
                path = root / name
                source = path.read_text()
                if variant == "missing_import":
                    source = source.replace("producer, product_ok,", "producer,", 1)
                elif variant == "alias":
                    source = source.replace("producer, product_ok,", "producer, product_ok as other_guard,", 1)
                elif variant == "wrong_helper":
                    source = source.replace("fn product_ok<", "fn unrelated_guard<", 1)
                elif variant == "nontrack":
                    source = source.replace("#[track_caller]\nfn product_ok", "\nfn product_ok", 1)
                elif variant == "changed_prefix":
                    source = source.replace("valid NoEffect fixture was refused:", "foreign guard was refused:", 1)
                else:
                    source += "\n#[track_caller]\nfn product_ok(value: Result<(), ()>) {}\n"
                path.write_text(source)
                identity[name] = hashlib.sha256(path.read_bytes()).hexdigest()
                constant = "_PHASE_STEP_COUNTER_SOURCE" if name == child else "_PHASE_STEP_COUNTER_GUARD_PARENT"
                with patch.object(MODULE, constant, (name, identity[name])), self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_assertion(root, identity, case["source"], case["line"],
                        case["column"], case["message"], test=case["test"], role=LEGACY_ROLE)

    def test_parent_result_pairs_refuse_changed_body_source_test_and_duplicate_neighbors(self):
        for key in ("1841:9:None", "1846:9:None", "3154:20:false"):
            case = _PHASE_STEP_PARENT_CAUSAL_SPECIMENS[key]
            for variant in ("body", "infrastructure", "sibling", "duplicate", "source", "foreign_role"):
                with self.subTest(key=key, variant=variant), tempfile.TemporaryDirectory() as directory:
                    root, identity = self.historical_parent_result_fixture(directory)
                    sections, role = copy.deepcopy(case["result_sections"]), LEGACY_ROLE
                    if variant == "body":
                        sections[0]["body"] += " changed"
                    elif variant == "infrastructure":
                        sections[0]["body"] += "\nError: failed to spawn"
                    elif variant == "sibling":
                        sections[0]["test"] = "step_diagnostics::matched_step_neutral_diagnostic_has_no_delegated_cause"
                    elif variant == "duplicate":
                        sections.append(copy.deepcopy(sections[0]))
                    elif variant == "source":
                        name = ("crates/time-core/tests/private/step_diagnostics.rs" if key.startswith("1846:")
                            else MODULE._PHASE_STEP_COUNTER_SOURCE[0])
                        path = root / name
                        path.write_text(path.read_text() + "\n// changed Result branch\n")
                        identity[name] = hashlib.sha256(path.read_bytes()).hexdigest()
                    else:
                        role = MODULE._frequency_prior_role()
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE._baseline_feedback_result_sections(sections, root, identity,
                            case["mutant"], case["diff"], role)

    def test_new_parent_result_pairs_without_a_real_assertion_cannot_kill(self):
        for key, case in _PHASE_STEP_PARENT_CAUSAL_SPECIMENS.items():
            if "result_sections" not in case:
                continue
            sections = case["result_sections"]
            names = [row["test"] for row in sections]
            text = "".join(f"test {name} ... FAILED\n" for name in names) + "\nfailures:\n\n"
            text += "".join(f"---- {row['test']} stdout ----\n{row['body']}\n\n" for row in sections)
            text += "failures:\n" + "".join(f"    {name}\n" for name in names)
            text += f"\ntest result: FAILED. 0 passed; {len(names)} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
            text += "error: test failed, to rerun pass `-p time-core --lib`\n"
            with self.subTest(key=key), tempfile.TemporaryDirectory() as directory:
                root, identity = self.historical_parent_result_fixture(directory)
                with self.assertRaisesRegex(MODULE.Incomplete, "no separate owned semantic assertion"):
                    MODULE._frequency_caught_text(text, root, identity, {"test_inventories": {"baseline": names}},
                        mutant=case["mutant"], mutant_diff=case["diff"], role=LEGACY_ROLE, uncredited=[])

    def integration_guard_fixture(self, directory, module, function):
        """Locate the real call in its current declared test, independent of line movement."""
        root, identity = self.causal_fixture(directory)
        name = f"crates/time-core/tests/private/{module}.rs"
        source = (root / name).read_text()
        declarations = list(re.finditer(r"(?m)^fn " + function + r"\s*\(", source))
        self.assertEqual(len(declarations), 1)
        start = declarations[0].start()
        end = source.index("\n}", start)
        token = re.search(r"\bproduct_ok\s*\(", source[start:end])
        self.assertIsNotNone(token)
        before = source[:start + token.start()]
        witness = {"source": name, "line": before.count("\n") + 1,
            "column": len(before.rsplit("\n", 1)[-1]) + 1, "test": module + "::" + function,
            "message": "the independently specified valid phase-plan trajectory must succeed; bounded refusal: Some(\"fixture step: direction refused\")"}
        return root, identity, witness

    def test_actual_four_step_mutant_guard_refusals_have_their_real_integration_parent(self):
        cases = (
            ("66:44:<", "step_contracts", "matched_step_known_actual_violations_remain_owned_historical_facts"),
            ("259:18:>=", "step_contracts", "matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue"),
            ("786:47:<", "step_qualification", "matched_step_lower_consumed_ordinal_rejects_beside_current_completion"),
            ("787:42:<", "step_qualification", "matched_step_lower_consumed_ordinal_rejects_beside_current_completion"),
        )
        for key, module, function in cases:
            with self.subTest(actual_mutant=key), tempfile.TemporaryDirectory() as directory:
                root, identity, witness = self.integration_guard_fixture(directory, module, function)
                with patch.object(MODULE, "_PHASE_STEP_INTEGRATION_GUARD_CHILDREN", frozenset()), \
                     self.assertRaisesRegex(MODULE.Incomplete, "unique fixed success assertion"):
                    MODULE._frequency_assertion(root, identity, witness["source"], witness["line"],
                        witness["column"], witness["message"], test=witness["test"], role=LEGACY_ROLE)
                cause = MODULE._frequency_assertion(root, identity, witness["source"], witness["line"],
                    witness["column"], witness["message"], test=witness["test"], role=LEGACY_ROLE)
                self.assertEqual((cause["source"], cause["kind"]), (witness["source"], "product_ok"))
                self.assertEqual(MODULE._frequency_failed_target({**cause, "test": witness["test"]},
                    root, identity, role=LEGACY_ROLE), "--test phase_plan")

    def test_integration_parent_guard_rejects_foreign_duplicate_and_changed_owners(self):
        for module in ("step_contracts", "step_qualification"):
            function = ("matched_step_known_actual_violations_remain_owned_historical_facts" if module == "step_contracts"
                else "matched_step_lower_consumed_ordinal_rejects_beside_current_completion")
            for variant in ("missing_import", "alias", "duplicate_import", "parent_drift", "parent_identity",
                            "wrong_helper", "nontrack", "wrong_guard", "wrong_prefix", "duplicate_helper",
                            "foreign_test", "foreign_role", "duplicate_include", "wrong_include"):
                with self.subTest(module=module, variant=variant), tempfile.TemporaryDirectory() as directory:
                    root, identity, witness = self.integration_guard_fixture(directory, module, function)
                    role, child, parent = LEGACY_ROLE, root / witness["source"], root / MODULE._PHASE_STEP_TEST_ROOT
                    if variant in {"missing_import", "alias", "duplicate_import"}:
                        replacement = {"missing_import": "", "alias": "product_ok as another_guard,",
                            "duplicate_import": "product_ok, product_ok,"}[variant]
                        child.write_text(child.read_text().replace("product_ok,", replacement, 1))
                        identity[witness["source"]] = hashlib.sha256(child.read_bytes()).hexdigest()
                    elif variant == "parent_identity":
                        identity[MODULE._PHASE_STEP_TEST_ROOT] = "a" * 64
                    elif variant == "foreign_test":
                        witness["test"] = "step_diagnostics::matched_step_constructor_diagnostics_are_opaque_and_preserve_checked_receipts"
                    elif variant == "foreign_role":
                        role = MODULE._frequency_prior_role()
                    else:
                        text = parent.read_text()
                        if variant == "parent_drift":
                            text += "\n// unadmitted parent byte drift\n"
                        elif variant == "wrong_helper":
                            text = text.replace("fn product_ok<", "fn unrelated_guard<", 1)
                        elif variant == "nontrack":
                            text = text.replace("#[track_caller]\nfn product_ok", "\nfn product_ok", 1)
                        elif variant == "wrong_guard":
                            text = text.replace("value.is_ok(),", "value.is_err(),", 1)
                        elif variant == "wrong_prefix":
                            text = text.replace("the independently specified valid phase-plan trajectory", "foreign trajectory", 1)
                        elif variant == "duplicate_helper":
                            text += "\n#[track_caller]\nfn product_ok(value: Result<(), ()>) {}\n"
                        elif variant == "duplicate_include":
                            text += f'\n#[path = "private/{module}.rs"]\nmod foreign_duplicate;\n'
                        else:
                            text = text.replace(f"mod {module};", "mod foreign_module;", 1)
                        parent.write_text(text)
                        if variant != "parent_drift":
                            identity[MODULE._PHASE_STEP_TEST_ROOT] = hashlib.sha256(parent.read_bytes()).hexdigest()
                    with self.assertRaises(MODULE.Incomplete):
                        MODULE._frequency_assertion(root, identity, witness["source"], witness["line"],
                            witness["column"], witness["message"], test=witness["test"], role=role)

    def source_diff(self, mutant, before, after):
        """Build an independent whole-file diff retaining the descriptor's literal headers."""
        return "".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True),
            fromfile=mutant["file"], tofile=mutant["name"].split(": ", 1)[1], n=5))

    def test_structural_families_reject_a_second_edit_outside_the_descriptor_span(self):
        for key in ("rate:464:9", "rate:608:9", "rate:546:9"):
            case = _PHASE_STEP_CAUSAL_SPECIMENS[key]
            with self.subTest(key=key), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                filename, changed = MODULE._frequency_mutation_source(root, identity,
                    case["mutant"], case["diff"], role=LEGACY_ROLE)
                pristine = (root / filename).read_text()
                # The extra edit is otherwise a valid, source-bound unified diff.
                foreign = changed.decode() + "\n// unlisted second edit\n"
                diff = self.source_diff(case["mutant"], pristine, foreign)
                with self.assertRaisesRegex(MODULE.Incomplete, "sole exact descriptor-span"):
                    MODULE._frequency_mutation_source(root, identity, case["mutant"], diff, role=LEGACY_ROLE)

    def test_compiler_families_use_relocated_utf8_source_coordinates(self):
        prefix = "// independent UTF-8 relocation: \u03c0\n"
        for key, expected in (("608:9", ["E0658", None, "E0015"]),
                              ("rate:464:9", ["E0658", None, "E0015"]), ("rate:608:9", [None])):
            case = copy.deepcopy(_PHASE_STEP_CAUSAL_SPECIMENS[key])
            with self.subTest(key=key), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                filename, changed = MODULE._frequency_mutation_source(root, identity,
                    case["mutant"], case["diff"], role=LEGACY_ROLE)
                path = root / filename
                pristine = prefix + path.read_text()
                path.write_text(pristine)
                identity[filename] = hashlib.sha256(path.read_bytes()).hexdigest()
                mutant = case["mutant"]
                for span in (mutant["span"], mutant["function"]["span"]):
                    for point in span.values():
                        point["line"] += 1
                tail = mutant["name"].split(": ", 1)[1]
                start = mutant["span"]["start"]
                mutant["name"] = f"{filename}:{start['line']}:{start['column']}: {tail}"
                for record in case["records"]:
                    for span in record["message"]["spans"]:
                        span["line_start"] += 1
                        span["line_end"] += 1
                        span["byte_start"] += len(prefix.encode())
                        span["byte_end"] += len(prefix.encode())
                diff = self.source_diff(mutant, pristine, prefix + changed.decode())
                causes = MODULE._frequency_compiler_errors(case["records"], root, identity,
                    mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE)
                self.assertEqual([cause["code"] for cause in causes], expected)

    def test_const_family_requires_its_actual_function_and_closed_payload(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["rate:464:9"]
        for variant in ("function_name", "function_span", "return_type", "untyped_return", "nonconst",
                        "foreign_genre", "payload", "foreign_source", "foreign_package"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                mutant, diff = copy.deepcopy(case["mutant"]), case["diff"]
                records = copy.deepcopy(case["records"])
                if variant == "function_name":
                    mutant["function"]["function_name"] = "foreign::other_function"
                elif variant == "function_span":
                    mutant["function"]["span"]["start"]["line"] = 468
                elif variant == "return_type":
                    mutant["function"]["return_type"] = "-> NonZeroU64"
                elif variant == "untyped_return":
                    mutant["function"]["return_type"] = None
                elif variant == "nonconst":
                    path = root / mutant["file"]
                    source = MODULE._frequency_mutation_source(root, identity, mutant, diff, role=LEGACY_ROLE)[1].decode()
                    before = path.read_text().replace("pub const fn next_ordinal", "pub       fn next_ordinal")
                    path.write_text(before)
                    identity[mutant["file"]] = hashlib.sha256(path.read_bytes()).hexdigest()
                    diff = self.source_diff(mutant, before,
                        source.replace("pub const fn next_ordinal", "pub       fn next_ordinal"))
                elif variant == "foreign_genre":
                    mutant["genre"] = "BinaryOperator"
                elif variant == "payload":
                    mutant["replacement"] = "Some(2.try_into().unwrap())"
                elif variant == "foreign_source":
                    mutant["file"] = "crates/time-core/src/lib.rs"
                else:
                    mutant["package"] = "foreign-package"
                try:
                    compiled = MODULE._frequency_mutation_source(root, identity, mutant, diff, role=LEGACY_ROLE)
                    uncoded = next(row for row in records if row["message"]["code"] is None)
                    admitted = MODULE._phase_step_compiler_cause(records, uncoded, mutant, diff,
                        compiled, root, identity, LEGACY_ROLE)
                except MODULE.Incomplete:
                    admitted = False
                self.assertFalse(admitted)

    def test_let_chain_family_refuses_foreign_unbalanced_or_changed_compiler_facts(self):
        case = _PHASE_STEP_CAUSAL_SPECIMENS["rate:608:9"]
        for variant in ("duplicate", "extra_coded", "message", "span", "highlight", "producer",
                        "manifest", "target", "genre", "operator", "function", "role"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity = self.causal_fixture(directory)
                mutant, records = copy.deepcopy(case["mutant"]), copy.deepcopy(case["records"])
                role = LEGACY_ROLE
                if variant == "duplicate":
                    records += copy.deepcopy(records)
                elif variant == "extra_coded":
                    extra = copy.deepcopy(records[0])
                    extra["message"]["code"] = {"code": "E0015", "explanation": None}
                    records.append(extra)
                elif variant == "message":
                    records[0]["message"]["message"] += " foreign failure"
                elif variant == "span":
                    records[0]["message"]["spans"][0]["byte_start"] += 1
                elif variant == "highlight":
                    records[0]["message"]["spans"][0]["text"][0]["text"] += " foreign"
                elif variant == "producer":
                    extra = copy.deepcopy(records[0])
                    extra["package_id"] += "foreign"
                    records.append(extra)
                elif variant == "manifest":
                    records[0]["manifest_path"] = "/foreign/Cargo.toml"
                    # A lone foreign producer is rejected by the outer Cargo reader.
                elif variant == "target":
                    records[0]["target"]["test"] = False
                elif variant == "genre":
                    mutant["genre"] = "FnValue"
                elif variant == "operator":
                    mutant["replacement"] = "&&"
                elif variant == "function":
                    mutant["function"]["function_name"] = "other_function"
                else:
                    role = MODULE._frequency_prior_role()
                try:
                    MODULE._frequency_compiler_errors(records, root, identity, mutant=mutant,
                        mutant_diff=case["diff"], role=role)
                except MODULE.Incomplete:
                    pass
                else:
                    self.fail("Changed let-chain compiler facts were admitted: " + variant)

    def test_changed_wrong_duplicate_and_foreign_private_includes_refuse(self):
        source = "crates/time-core/tests/private/step_contracts.rs"
        good = {"source": source, "test": "step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue"}
        variants = (
            ('mod step_contracts;', 'mod wrong_owner;'),
            ('private/step_contracts.rs', 'private/wrong_step_contracts.rs'),
            ('mod step_contracts;', 'mod step_contracts;\n#[path = "private/step_contracts.rs"]\nmod second_owner;'),
        )
        for old, new in variants:
            with self.subTest(new=new), tempfile.TemporaryDirectory() as directory:
                root, identity = self.private_fixture(directory)
                path = root / MODULE._PHASE_STEP_TEST_ROOT
                path.write_text(path.read_text().replace(old, new))
                # Even newly hash-bound malformed module declarations are refused.
                identity[MODULE._PHASE_STEP_TEST_ROOT] = hashlib.sha256(path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_failed_target(good, root, identity, role=LEGACY_ROLE)
        with tempfile.TemporaryDirectory() as directory:
            root, identity = self.private_fixture(directory)
            for test in ("step_diagnostics::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
                         "step_contracts::nonexistent_neighbor", "step_contracts::outer_owner", None):
                with self.subTest(test=test), self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_failed_target({**good, "test": test}, root, identity, role=LEGACY_ROLE)
            (root / MODULE._PHASE_STEP_TEST_ROOT).write_text("// drift after freeze\n")
            with self.assertRaisesRegex(MODULE.Incomplete, "source changed"):
                MODULE._frequency_failed_target(good, root, identity, role=LEGACY_ROLE)


# Frozen actual automatic-numeric descriptor/diff; admission fixtures execute no Rust.
_AUTOMATIC_ABS_MUTANT: dict = {'file': 'crates/time-core/src/regression/chart/roundoff/automatic.rs',
 'function': {'function_name': 'subtract',
              'return_type': '-> Result<AutomaticPhysicalPrediction, FixtureChartError>',
              'span': {'end': {'column': 2, 'line': 372}, 'start': {'column': 1, 'line': 362}}},
 'genre': 'UnaryOperator',
 'name': 'crates/time-core/src/regression/chart/roundoff/automatic.rs:370:73: delete - in subtract',
 'package': 'time-core',
 'replacement': '',
 'span': {'end': {'column': 74, 'line': 370}, 'start': {'column': 73, 'line': 370}}}
_AUTOMATIC_ABS_DIFF: str = ('--- crates/time-core/src/regression/chart/roundoff/automatic.rs\n'
 '+++ delete - in subtract\n'
 '@@ -362,15 +362,15 @@\n'
 ' /// Separately rounded subtraction; its bound uses exact right-operand negation.\n'
 ' /// # Errors\n'
 ' /// Preserve primitive, outward-bound or transformed-output failure atomically.\n'
 ' fn subtract(\n'
 '     left: AutomaticPhysicalPrediction,\n'
 '     right: AutomaticPhysicalPrediction,\n'
 ' ) -> Result<AutomaticPhysicalPrediction, FixtureChartError> {\n'
 '     let point: f64 = value_arithmetic(left.point, right.point, '
 'FixtureChartStep::TrackingPhase)?;\n'
 '-    let error: f64 = coefficient_addition_error(left.point, left.error, -right.point, '
 'right.error)?;\n'
 '+    let error: f64 = coefficient_addition_error(left.point, left.error,  /* ~ changed by '
 'cargo-mutants ~ */right.point, right.error)?;\n'
 '     AutomaticPhysicalPrediction::new(point, error)\n'
 ' }\n'
 ' \n'
 ' #[cfg(test)]\n'
 ' #[path = "../../../../tests/private/automatic_numeric.rs"]\n'
 ' mod tests;\n')


# Unvalidated literal actual MissedMutant descriptors/renderings, independent of review facts.
_AUTOMATIC_SELECTOR_SPECIMENS: dict[str, dict] = {'AUTOMATIC-PROFILE-NORMAL-POSITIVE': {'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                  'function': {'function_name': 'profile_valid',
                                                               'return_type': '-> bool',
                                                               'span': {'end': {'column': 2, 'line': 114},
                                                                        'start': {'column': 1, 'line': 109}}},
                                                  'genre': 'BinaryOperator',
                                                  'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:113:47: '
                                                          'replace > with >= in profile_valid',
                                                  'package': 'time-core',
                                                  'replacement': '>=',
                                                  'span': {'end': {'column': 48, 'line': 113},
                                                           'start': {'column': 47, 'line': 113}}},
                                       'diff': '--- '
                                               'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                               '+++ replace > with >= in profile_valid\n'
                                               '@@ -105,17 +105,17 @@\n'
                                               '         None\n'
                                               '     }\n'
                                               ' }\n'
                                               ' \n'
                                               ' /// Check the whole immutable profile at the parent profile '
                                               'boundary.\n'
                                               ' pub(super) fn profile_valid(value: '
                                               '&FixtureAutomaticCorrectionProfile) -> bool {\n'
                                               '     threshold_issue(value.threshold).is_none()\n'
                                               '         && value.limits.maximum_abs_seconds().is_normal()\n'
                                               '-        && value.limits.maximum_abs_seconds() > 0.0\n'
                                               '+        && value.limits.maximum_abs_seconds() >= /* ~ '
                                               'changed by cargo-mutants ~ */ 0.0\n'
                                               ' }\n'
                                               ' \n'
                                               ' #[derive(Validate)]\n'
                                               ' /// Mandatory whole-profile admission; Step limits retain '
                                               'their checked owner.\n'
                                               ' struct RawProfile {\n'
                                               '     #[garde(custom(|value: '
                                               '&FixtureAutomaticCorrectionProfile, (): &()| {\n'
                                               '         if profile_valid(value) { Ok(()) }\n'
                                               '         else { Err(garde::Error::new("invalid automatic '
                                               'correction profile")) }\n'},
 'AUTOMATIC-SOURCE-CONTEXT-IDENTITY': {'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                  'function': {'function_name': 'SourceLine::predict',
                                                               'return_type': '-> '
                                                                              'Result<AutomaticPrediction, '
                                                                              'FixtureAutomaticError>',
                                                               'span': {'end': {'column': 6, 'line': 414},
                                                                        'start': {'column': 5, 'line': 373}}},
                                                  'genre': 'BinaryOperator',
                                                  'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:383:13: '
                                                          'replace || with && in SourceLine::predict',
                                                  'package': 'time-core',
                                                  'replacement': '&&',
                                                  'span': {'end': {'column': 15, 'line': 383},
                                                           'start': {'column': 13, 'line': 383}}},
                                       'diff': '--- '
                                               'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                               '+++ replace || with && in SourceLine::predict\n'
                                               '@@ -375,17 +375,17 @@\n'
                                               '     /// Refuse original-source mismatch, expired domains or '
                                               'numerical support.\n'
                                               '     fn predict(\n'
                                               '         &self,\n'
                                               '         map: FixtureControllerClockMap,\n'
                                               '         at: MonotonicNs,\n'
                                               '     ) -> Result<AutomaticPrediction, FixtureAutomaticError> '
                                               '{\n'
                                               '         let original: FixtureChartFrames = '
                                               'self.basis.frames;\n'
                                               '         if self.context.frame() != original.source_frame()\n'
                                               '-            || self.context.generation() != '
                                               'original.source_generation()\n'
                                               '+            && /* ~ changed by cargo-mutants ~ */ '
                                               'self.context.generation() != original.source_generation()\n'
                                               '             || original.source_frame() != '
                                               'map.basis.frames.source_frame()\n'
                                               '             || original.source_generation() != '
                                               'map.basis.frames.source_generation()\n'
                                               '             || at < self.basis.domain.start()\n'
                                               '             || at > self.basis.domain.end()\n'
                                               '             || at < map.reference.monotonic\n'
                                               '             || at > map.valid_until\n'
                                               '         {\n'
                                               '             return '
                                               'Err(FixtureAutomaticError::CurrentPhysicalUnavailable);\n'},
 'AUTOMATIC-SIGNIFICAND-HIDDEN-BIT': {'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                 'function': {'function_name': 'binary_parts',
                                                              'return_type': '-> Option<(u64, i32)>',
                                                              'span': {'end': {'column': 2, 'line': 1311},
                                                                       'start': {'column': 1, 'line': 1301}}},
                                                 'genre': 'BinaryOperator',
                                                 'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:1310:42: '
                                                         'replace | with ^ in binary_parts',
                                                 'package': 'time-core',
                                                 'replacement': '^',
                                                 'span': {'end': {'column': 43, 'line': 1310},
                                                          'start': {'column': 42, 'line': 1310}}},
                                      'diff': '--- '
                                              'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                              '+++ replace | with ^ in binary_parts\n'
                                              '@@ -1302,17 +1302,17 @@\n'
                                              ' fn binary_parts(value: f64) -> Option<(u64, i32)> {\n'
                                              '     if !value.is_normal() || value <= 0.0 {\n'
                                              '         return None;\n'
                                              '     }\n'
                                              '     let bits: u64 = value.to_bits();\n'
                                              '     let exponent: i32 = i32::try_from((bits >> 52) & 0x7ff)\n'
                                              '         .ok()?\n'
                                              '         .checked_sub(1075)?;\n'
                                              '-    Some(((bits & 0x000f_ffff_ffff_ffff) | (1_u64 << 52), '
                                              'exponent))\n'
                                              '+    Some(((bits & 0x000f_ffff_ffff_ffff) ^ /* ~ changed by '
                                              'cargo-mutants ~ */ (1_u64 << 52), exponent))\n'
                                              ' }\n'
                                              ' \n'
                                              ' impl AutomaticState {\n'
                                              '     /// Consume one genuine eligible event, preserving '
                                              'last-update eligibility.\n'
                                              '     /// # Errors\n'
                                              '     /// Reject stale credit first; threshold refusal retains '
                                              'the consumed debit.\n'
                                              '     fn admit_reference(\n'
                                              '         &mut self,\n'}}


def equivalence_source_bytes(name: str) -> bytes:
    """Read the exact Phase/Step preimages for the four- and 22-review fixtures.

    Both setups verify each retained source against its review hash before
    admission. Other inputs keep their existing checkout or fixture owners.
    """
    # The four-review owner independently supplies its earlier regression root.
    fixtures: Path = ROOT / "scripts/tests/fixtures"
    phase: Path = fixtures / "phase-step-equivalences"
    retained: dict[str, Path] = {
        "crates/time-core/src/regression.rs": phase / "regression-79a86b00.rs.txt",
        "crates/time-core/src/regression/projection.rs": phase / "projection-cb5af00a.rs.txt",
        "crates/time-core/src/regression/chart/roundoff/frequency_prior.rs":
            phase / "roundoff-frequency_prior-9bef563f.rs.txt",
        "crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs":
            fixtures / "baseline-feedback/crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs.txt",
        "crates/time-core/src/reference_input/rate_delivery.rs": phase / "rate_delivery-517a9d3d.rs.txt",
        "crates/time-core/src/reference_input/rate_delivery/phase_plan.rs": phase / "phase_plan-06e86faf.rs.txt",
        "crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs": phase / "automatic-541bab83.rs.txt",
        "crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs": phase / "step-48121db9.rs.txt",
    }
    path: Path = retained.get(name, ROOT / name)
    return MODULE.COMMON.read_analysis_bytes(path, maximum=256 * 1024)


def assert_live_input_refused(
    case: AutomaticEquivalenceAdmissionTests | CurrentNineEquivalenceAdmissionTests,
    name: str,
    cause: str,
) -> None:
    """Rebind the candidate around one live input, then restore and re-admit the reviewed bytes."""
    target: Path = case.root / name
    retained: bytes = target.read_bytes()
    live: bytes = case.common.read_analysis_bytes(ROOT / name, maximum=256 * 1024)
    case.assertNotEqual(retained, live)
    case.assertEqual(case.admit(case.policy), case.policy["mutation_equivalences"])
    try:
        target.write_bytes(live)
        changed: dict = copy.deepcopy(case.policy)
        candidate: str = case.common.canonical_sha256(case.identity())
        case.assertNotEqual(candidate, case.policy["candidate_sha256"])
        changed["candidate_sha256"] = candidate
        entry: dict
        for entry in changed["mutation_equivalences"]:
            entry["candidate_sha256"] = candidate
        case.assertTrue(case.common.phase_step_equivalences_valid(changed))
        with case.assertRaisesRegex(case.common.Incomplete, cause):
            case.admit(changed)
    finally:
        target.write_bytes(retained)
    case.assertEqual(case.admit(case.policy), case.policy["mutation_equivalences"])


class AutomaticEquivalenceAdmissionTests(unittest.TestCase):
    """Retained four-review custody through real readers, without a Rust campaign."""

    def setUp(self) -> None:
        self.temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root: Path = Path(self.temporary.name)
        self.common: ModuleType = MODULE.COMMON
        # These raw fixture dictionaries remain unvalidated until the actual readers run.
        self.specimens: dict[str, dict] = {
            "AUTOMATIC-SUBTRACTION-BOUND-ABS-SIGN": {
                "mutant": copy.deepcopy(_AUTOMATIC_ABS_MUTANT), "diff": _AUTOMATIC_ABS_DIFF},
            **copy.deepcopy(_AUTOMATIC_SELECTOR_SPECIMENS),
        }
        self.assertEqual(set(self.specimens), {
            "AUTOMATIC-SUBTRACTION-BOUND-ABS-SIGN", "AUTOMATIC-PROFILE-NORMAL-POSITIVE",
            "AUTOMATIC-SOURCE-CONTEXT-IDENTITY", "AUTOMATIC-SIGNIFICAND-HIDDEN-BIT"})
        self.assertEqual(set(self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS), set(self.specimens))
        self.review_names: set[str] = set()
        self.product_only_names: set[str] = set()
        identifier: str
        specimen: dict
        for identifier, specimen in self.specimens.items():
            facts: MODULE.COMMON.PhaseStepEquivalenceReview = self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS[identifier]
            self.review_names.update({specimen["mutant"]["file"], *facts["dependencies"]})
            self.product_only_names.update(facts.get("product_dependencies", {}))
        self.review_names.update(self.product_only_names)
        self.product_names: set[str] = {*dict(OWNERS).values(), *self.review_names}
        name: str
        for name in self.product_names:
            path: Path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if name == "crates/time-core/src/regression.rs":
                source: Path = ROOT / "scripts/tests/fixtures/phase-step-equivalences/regression-fdc2fce3.rs.txt"
                path.write_bytes(source.read_bytes())
            else:
                path.write_bytes(equivalence_source_bytes(name))
        self.proof: Path = self.root / self.common.PHASE_STEP_EQUIVALENCE_PROOF
        self.proof.parent.mkdir(parents=True, exist_ok=True)
        self.proof.write_text("".join("#### " + identifier + "\nSynthetic proof-byte custody control.\n"
                                      for identifier in self.specimens))
        identity: dict[str, str] = self.identity()
        digest: str
        for identifier, specimen in self.specimens.items():
            facts = self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS[identifier]
            self.assertEqual(identity[specimen["mutant"]["file"]], facts["source_sha256"])
            self.assertEqual(self.common.canonical_sha256(specimen["mutant"]), facts["descriptor_sha256"])
            self.assertEqual(hashlib.sha256(specimen["diff"].encode()).hexdigest(), facts["diff_sha256"])
            for name, digest in {**facts["dependencies"], **facts.get("product_dependencies", {})}.items():
                self.assertEqual(identity[name], digest)
        candidate: str = self.common.canonical_sha256(identity)
        proof_sha: str = hashlib.sha256(self.proof.read_bytes()).hexdigest()
        self.policy: dict = synthetic_policy()
        self.policy.update(candidate_sha256=candidate, source_file_count=len(identity), inputs_sha256={
            **{name: digest for name, digest in identity.items() if name not in self.product_only_names},
            self.common.PHASE_STEP_EQUIVALENCE_PROOF: proof_sha})
        self.policy["mutation_equivalences"] = []
        for identifier, specimen in self.specimens.items():
            facts = self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS[identifier]
            self.policy["mutation_equivalences"].append({
                "id": identifier, "candidate_sha256": candidate,
                "source_sha256": facts["source_sha256"], "mutant": copy.deepcopy(specimen["mutant"]),
                "requirement": self.common.PHASE_STEP_EQUIVALENCE_REQUIREMENT,
                "rationale": facts["rationale"], "proof": {
                    "path": self.common.PHASE_STEP_EQUIVALENCE_PROOF, "sha256": proof_sha,
                    "section": identifier, "reviewer": "/root/phase_step_numeric_generation_review",
                    "verdict": "independently-justified-equivalent"}})
        self.inventories: dict[str, dict[str, dict]] = {"automatic_numeric": {}, "automatic_selector": {}}
        owner: str
        for identifier, specimen in self.specimens.items():
            owner = "automatic_numeric" if identifier == "AUTOMATIC-SUBTRACTION-BOUND-ABS-SIGN" else "automatic_selector"
            self.inventories[owner][specimen["mutant"]["name"]] = {
                **copy.deepcopy(specimen["mutant"]), "diff": specimen["diff"]}
        self.policy["mutation_inventories"] = reviewed_maps(count=1)
        inventory: dict[str, dict]
        for owner, inventory in self.inventories.items():
            self.policy["mutation_inventories"][owner] = {
                "count": len(inventory), "sha256": self.common.canonical_sha256({
                    name: {key: value for key, value in item.items() if key != "diff"}
                    for name, item in inventory.items()})}

    def identity(self) -> dict[str, str]:
        return {name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
                for name in self.product_names}

    def admit(self, unvalidated_policy: dict) -> list[dict]:
        with patch.object(self.common.PRODUCT, "admit_product", return_value=({}, self.identity())):
            return self.common.admit_mutation_equivalences(self.root, ROLE.scope, unvalidated_policy)

    def test_complete_four_review_family_passes_actual_role_inventory_and_source_readers(self) -> None:
        self.assertTrue(self.common.phase_step_equivalences_valid(self.policy))
        self.common.require_phase_step_role(ROLE.scope, self.policy)
        self.assertEqual(self.admit(self.policy), self.policy["mutation_equivalences"])
        self.assertEqual(self.common.admit_reviewed_mutation_inventories(
            ROLE.scope, self.policy, self.inventories), {
                owner: self.policy["mutation_inventories"][owner] for owner in self.inventories})
        self.assertTrue(set(dict(OWNERS).values()) <= set(self.identity()))
        self.assertEqual(self.product_only_names, {
            "crates/time-core/src/combination/lifecycle/chart.rs",
            "crates/time-core/src/regression/normalization.rs",
            "crates/time-core/src/chart_batch.rs",
            "crates/time-core/src/chart_enclosure.rs",
            "crates/time-core/src/regression/projection.rs"})
        self.assertTrue(self.product_only_names.isdisjoint(self.policy["inputs_sha256"]))

    def test_current_review_rejects_foreign_source_descriptor_candidate_reviewer_and_proof(self) -> None:
        edits: list[Callable[[dict], None]] = [
            lambda e: e.update(source_sha256="a" * 64),
            lambda e: e.update(candidate_sha256="a" * 64),
            lambda e: e["mutant"].update(replacement="unreviewed"),
            lambda e: e["mutant"]["span"]["start"].update(column=1),
            lambda e: e["proof"].update(reviewer="/root/numeric_survivor_review"),
            lambda e: e["proof"].update(path="tasks/foreign.md"),
            lambda e: e["proof"].update(sha256="a" * 64),
            lambda e: e.update(rationale="Policy-approved exclusion"),
            lambda e: e.update(requirement="unreviewed"),
        ]
        index: int
        edit: Callable[[dict], None]
        for index in range(4):
            for edit in edits:
                unvalidated_policy: dict = copy.deepcopy(self.policy)
                edit(unvalidated_policy["mutation_equivalences"][index])
                with self.subTest(index=index, edit=edit):
                    self.assertFalse(self.common.phase_step_equivalences_valid(unvalidated_policy))
                    with self.assertRaises(self.common.Incomplete):
                        self.admit(unvalidated_policy)
                    with self.assertRaises(self.common.Incomplete):
                        self.common.admit_reviewed_mutation_inventories(
                            ROLE.scope, unvalidated_policy, self.inventories)

    def test_current_review_rejects_all_proper_subsets_duplicate_mixed_and_arbitrary_catalogues(self) -> None:
        malformed: object
        for malformed in (None, True, {}, (), "unreviewed"):
            with self.subTest(malformed=malformed):
                self.assertIsNone(self.common._phase_step_equivalence_catalog(malformed))
        historical: str = next(iter(self.common.PHASE_STEP_EQUIVALENCE_IDS))
        current: list[dict] = self.policy["mutation_equivalences"]
        # Every nonempty proper subset includes the former singleton and all three-entry omissions.
        rejected: list[list[dict]] = [
            [entry for index, entry in enumerate(current) if mask & (1 << index)]
            for mask in range(1, 15)]
        rejected.extend((current + current, current + [{"id": historical}], [{"id": historical}],
                         [{**current[0], "id": "AUTOMATIC-UNREVIEWED"}, *current[1:]],
                         [current[0], current[0], *current[2:]]))
        entries: list[dict]
        for entries in rejected:
            unvalidated_policy: dict = {**self.policy, "mutation_equivalences": copy.deepcopy(entries)}
            with self.subTest(ids=[entry["id"] for entry in entries]):
                self.assertFalse(self.common.phase_step_equivalences_valid(unvalidated_policy))
                with self.assertRaises(self.common.Incomplete):
                    self.admit(unvalidated_policy)
                with self.assertRaises(self.common.Incomplete):
                    self.common.admit_reviewed_mutation_inventories(
                        ROLE.scope, unvalidated_policy, self.inventories)

    def test_each_rendered_diff_tamper_is_rejected_with_unchanged_descriptor_binding(self) -> None:
        owner: str
        inventory: dict[str, dict]
        name: str
        for owner, inventory in self.inventories.items():
            for name in inventory:
                unvalidated_inventories: dict[str, dict[str, dict]] = copy.deepcopy(self.inventories)
                unvalidated_inventories[owner][name]["diff"] += "\nforeign rendering\n"
                with self.subTest(name=name), self.assertRaisesRegex(
                        self.common.Incomplete, "exact rendered inventory diff"):
                    self.common.admit_reviewed_mutation_inventories(
                        ROLE.scope, self.policy, unvalidated_inventories)

    def test_live_projection_cannot_inherit_retained_equivalences(self) -> None:
        assert_live_input_refused(self, "crates/time-core/src/regression/projection.rs",
                                  "dependency differs from its current product bytes")

    def test_changed_source_or_dependency_cannot_be_approved_by_rebinding_candidate(self) -> None:
        name: str
        for name in sorted(self.review_names):
            path: Path = self.root / name
            original: bytes = path.read_bytes()
            try:
                path.write_bytes(original + b"\n// changed reviewed input\n")
                unvalidated_policy: dict = copy.deepcopy(self.policy)
                candidate: str = self.common.canonical_sha256(self.identity())
                unvalidated_policy["candidate_sha256"] = candidate
                entry: dict
                for entry in unvalidated_policy["mutation_equivalences"]:
                    entry["candidate_sha256"] = candidate
                expected_cause: str = ("source or complete candidate differs"
                    if name in {_AUTOMATIC_ABS_MUTANT["file"],
                                _AUTOMATIC_SELECTOR_SPECIMENS["AUTOMATIC-PROFILE-NORMAL-POSITIVE"]["mutant"]["file"]}
                    else "dependency differs from its current product bytes")
                with self.subTest(name=name):
                    self.assertTrue(self.common.phase_step_equivalences_valid(unvalidated_policy))
                    with self.assertRaisesRegex(self.common.Incomplete, expected_cause):
                        self.admit(unvalidated_policy)
            finally:
                path.write_bytes(original)

    def test_rebound_dependency_pin_cannot_override_code_owned_source_contract(self) -> None:
        identifier: str
        for identifier in self.specimens:
            facts: MODULE.COMMON.PhaseStepEquivalenceReview = self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS[identifier]
            name: str
            for name in facts["dependencies"]:
                unvalidated_policy: dict = copy.deepcopy(self.policy)
                unvalidated_policy["inputs_sha256"][name] = "a" * 64
                with self.subTest(identifier=identifier, name=name):
                    self.assertFalse(self.common.phase_step_equivalences_valid(unvalidated_policy))
                    with self.assertRaisesRegex(self.common.Incomplete, "closed current-source reviews"):
                        self.admit(unvalidated_policy)

    def test_changed_proof_bytes_and_each_missing_or_duplicate_section_are_rejected(self) -> None:
        original: bytes = self.proof.read_bytes()
        self.proof.write_bytes(original + b"changed after review\n")
        with self.assertRaisesRegex(self.common.Incomplete, "review bytes or unique exact section"):
            self.admit(self.policy)
        identifier: str
        for identifier in self.specimens:
            heading: str = "#### " + identifier + "\n"
            text: str
            for text in (original.decode().replace(heading, "#### OTHER\n"),
                         original.decode() + heading):
                self.proof.write_text(text)
                unvalidated_policy: dict = copy.deepcopy(self.policy)
                digest: str = hashlib.sha256(self.proof.read_bytes()).hexdigest()
                unvalidated_policy["inputs_sha256"][self.common.PHASE_STEP_EQUIVALENCE_PROOF] = digest
                entry: dict
                for entry in unvalidated_policy["mutation_equivalences"]:
                    entry["proof"]["sha256"] = digest
                with self.subTest(identifier=identifier, text=text):
                    self.assertTrue(self.common.phase_step_equivalences_valid(unvalidated_policy))
                    with self.assertRaisesRegex(self.common.Incomplete, "review bytes or unique exact section"):
                        self.admit(unvalidated_policy)


# Fixed bodies transcribed from the seven 9904712 selector raw logs. These are
# decoder inputs only. The retained test source supplies no campaign credit.
AUTOMATIC_RECORDED_RESULT_BODIES: dict[str, tuple[str, ...]] = {
    "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::automatic_error_diagnostics_keep_closed_text_and_original_typed_sources":
        ('Error: "configuration retains its original numerical cause"',),
    "raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance": (
        'Error: Custom { kind: Other, error: "accepted intent error missing" }',
        "Error: automatic correction: phase guard"),
    "automatic_phase_receipt_checks_both_clock_pairs_before_consuming": (
        'Error: Custom { kind: Other, error: "inconsistent start consumed an automatic receipt" }',
        "Error: automatic correction: phase guard"),
    "automatic_phase_receipt_stages_one_witness_across_both_clock_pairs": (
        'Error: Custom { kind: Other, error: "changing-ratio automatic span was consumed" }',
        "Error: automatic correction: phase guard"),
    "current_physical_zero_and_uncertainty_overlap_issue_no_command": (
        "Error: automatic correction: ambiguous threshold", "Error: automatic correction: phase guard"),
    **{name: ("Error: automatic correction: phase guard",) for name in (
        "below_threshold_update_spends_window_and_only_fresh_updates_advance_it",
        "new_reference_physical_intent_uses_original_source_line_not_fused_frequency_prior",
        "automatic_phase_cap_applies_to_requested_physical_intent_not_chart_debt",
        "delayed_issue_refuses_shrink_zero_and_opposition_without_retargeting_intent",
        "known_map_failure_survives_retirement_residual_owner_and_next_unknown",
        "known_phase_baseline_failures_retain_exact_automatic_diagnostic_after_consumption",
        "known_phase_full_and_partial_delivery_keep_three_distinct_quantities",
        "known_phase_overflow_retains_original_aggregate_delivery_intent_cause",
        "known_residual_uses_remaining_intent_and_original_reference_deadlines",
        "no_effect_retry_preserves_selected_reference_window_and_original_deadlines",
        "opposite_chart_debt_and_physical_intent_allow_known_partial_continuation",
        "unknown_phase_and_step_keep_historical_intent_and_terminal_cursor",
    )},
}


class AutomaticResultRegistryControls(unittest.TestCase):
    """Exact reviewed test owners, without reclassifying any historical campaign."""

    def fixture(self, directory: str) -> tuple[Path, dict[str, str], dict[str, object], str]:
        root: Path
        identity: dict[str, str]
        root, identity = PhaseStepCampaignReaderControls.private_fixture(self, directory)
        capture_reviewed_test(root, identity, "crates/time-core/tests/automatic_correction.rs",
                              "automatic_correction-4b974d8e.rs.txt")
        # This is the actual recorded selector 563:9 replacement. Reconstruct
        # only the diff against unmodified current product bytes, never test text.
        owner: str = OWNERS["automatic_selector"]
        source: str = (root / owner).read_text()
        original: str = "        self.intent.map(|value| value.1)"
        self.assertEqual(source.count(original), 1)
        offset: int = source.index(original)
        line: int = source[:offset].count("\n") + 1
        column: int = 9
        mutant: dict[str, object] = {"name": f"{owner}:{line}:{column}: replace FixtureAutomaticStatus::intent_error -> Option<f64> with None",
            "package": "time-core", "file": owner, "replacement": "None", "genre": "FnValue",
            "function": {"function_name": "FixtureAutomaticStatus::intent_error", "return_type": "-> Option<f64>",
                "span": {"start": {"line": line - 1, "column": 5}, "end": {"line": line + 1, "column": 6}}},
            "span": {"start": {"line": line, "column": column},
                "end": {"line": line, "column": len(original) + 1}}}
        changed: str = source.replace(original, "        None /* ~ changed by cargo-mutants ~ */", 1)
        diff: str = "".join(difflib.unified_diff(source.splitlines(keepends=True), changed.splitlines(keepends=True),
            fromfile=owner, tofile=mutant["name"].split(": ", 1)[1]))
        return root, identity, mutant, diff

    def sections(self, name: str, body: str) -> list[dict[str, str]]:
        section: str = f"---- {name} stdout ----\n{body}\n\n"
        return [{"test": name, "body": body, "section_sha256": hashlib.sha256(section.encode()).hexdigest()}]

    def transcript(self, rows: list[tuple[str, str]], target: str) -> str:
        text: str = "".join(f"test {name} ... FAILED\n" for name, _ in rows) + "\nfailures:\n\n"
        text += "".join(f"---- {name} stdout ----\n{body}\n\n" for name, body in rows)
        text += "failures:\n" + "".join(f"    {name}\n" for name, _ in rows)
        return (text + f"\ntest result: FAILED. 0 passed; {len(rows)} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
                + f"error: test failed, to rerun pass `-p time-core {target}`\n")

    def test_rebinding_current_automatic_test_cannot_admit_a_historical_result(self) -> None:
        """Require the actual consumer to refuse changed test bytes even after outer rehash."""
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.fixture(directory)
            source: str = "crates/time-core/tests/automatic_correction.rs"
            name: str = "automatic_phase_receipt_stages_one_witness_across_both_clock_pairs"
            sections = self.sections(name, AUTOMATIC_RECORDED_RESULT_BODIES[name][0])
            rows = MODULE._baseline_feedback_result_sections(
                sections, root, identity, mutant, diff, LEGACY_ROLE)
            self.assertEqual([row["kill_credit"] for row in rows], [0])
            current: bytes = (ROOT / source).read_bytes()
            self.assertNotEqual(current, (root / source).read_bytes())
            (root / source).write_bytes(current)
            identity[source] = hashlib.sha256(current).hexdigest()
            with self.assertRaisesRegex(MODULE.Incomplete, "Result test source differs"):
                MODULE._baseline_feedback_result_sections(
                    sections, root, identity, mutant, diff, LEGACY_ROLE)

    def test_all_21_recorded_automatic_result_pairs_are_exactly_zero_credit(self) -> None:
        directory: str
        name: str
        bodies: tuple[str, ...]
        body: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            mutant: dict[str, object]
            diff: str
            root, identity, mutant, diff = self.fixture(directory)
            count: int = 0
            for name, bodies in AUTOMATIC_RECORDED_RESULT_BODIES.items():
                for body in bodies:
                    with self.subTest(name=name, body=body):
                        rows: list[dict[str, object]] = MODULE._baseline_feedback_result_sections(
                            self.sections(name, body), root, identity, mutant, diff, LEGACY_ROLE)
                        self.assertEqual([row["kill_credit"] for row in rows], [0])
                        self.assertEqual([row["cargo_target"] for row in rows],
                            ["--lib" if name == AUTOMATIC_LIBRARY_RESULT_TEST else "--test automatic_correction"])
                        self.assertIn("inconclusive", rows[0]["reason"])
                        count += 1
            self.assertEqual((len(AUTOMATIC_RECORDED_RESULT_BODIES), count), (17, 21))

    def test_adaptive_declared_result_paths_supply_zero_credit_and_no_result_only_kill(self) -> None:
        declarations: dict[str, tuple[str, ...]] = {
            "automatic_adaptive_horizon_keeps_original_permission_and_request_duration_distinct": (
                "Error: automatic correction: phase guard",
                'Error: Custom { kind: Other, error: "adaptive automatic Phase missing" }'),
            "automatic_adaptive_rate_cap_preserves_timing_and_accounts_only_actual_delivery": (
                "Error: automatic correction: phase guard",
                'Error: Custom { kind: Other, error: "capped automatic Phase missing" }'),
            "automatic_adaptive_known_residual_recomputes_horizon_from_actual_delivery": (
                "Error: automatic correction: phase guard",
                'Error: Custom { kind: Other, error: "initial adaptive Phase missing" }',
                'Error: Custom { kind: Other, error: "residual adaptive Phase missing" }'),
        }
        directory: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            mutant: dict[str, object]
            diff: str
            root, identity, mutant, diff = self.fixture(directory)
            name: str
            bodies: tuple[str, ...]
            body: str
            for name, bodies in declarations.items():
                for body in bodies:
                    with self.subTest(name=name, body=body):
                        rows: list[dict[str, object]] = MODULE._baseline_feedback_result_sections(
                            self.sections(name, body), root, identity, mutant, diff, LEGACY_ROLE)
                        self.assertEqual([row["kill_credit"] for row in rows], [0])
                        self.assertEqual([row["cargo_target"] for row in rows], ["--test automatic_correction"])
                        policy: dict[str, object] = {"test_inventories": {"baseline": [name]}}
                        with self.assertRaisesRegex(MODULE.Incomplete, "no separate owned semantic assertion"):
                            MODULE._frequency_caught_text(
                                self.transcript([(name, body)], "--test automatic_correction"),
                                root, identity, policy, mutant=mutant, mutant_diff=diff,
                                role=LEGACY_ROLE, uncredited=[])
                        with self.assertRaisesRegex(MODULE.Incomplete, "unknown, duplicate or changed"):
                            MODULE._baseline_feedback_result_sections(
                                self.sections(name, body + " changed"), root, identity, mutant, diff, LEGACY_ROLE)

    def test_recorded_mixed_assertion_and_result_requires_separate_real_assertion(self) -> None:
        directory: str
        causes: list[dict[str, object]]
        variant: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            mutant: dict[str, object]
            diff: str
            root, identity, mutant, diff = self.fixture(directory)
            source_name: str = "crates/time-core/tests/automatic_correction.rs"
            source: str = (root / source_name).read_text()
            assertion: re.Match[str] | None = re.search(
                r"assert!\(\s*intent_error[.]is_some_and", source)
            self.assertIsNotNone(assertion)
            offset: int = assertion.start()
            line: int = source[:offset].count("\n") + 1
            column: int = len(source[:offset].rsplit("\n", 1)[-1]) + 1
            # Both this test/helper assertion and Result body occurred together
            # in the actual 563:9 log. Coordinates follow current source bytes;
            # this decoder control supplies no fresh Cargo execution evidence.
            assertion_test: str = "known_map_failure_survives_retirement_residual_owner_and_next_unknown"
            result_test: str = "raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance"
            rows: list[tuple[str, str]] = [(assertion_test,
                f"thread '{assertion_test}' panicked at {source_name}:{line}:{column}:\n"
                "assertion failed: intent_error.is_some_and(|error: f64|\n"
                "        error > 0.0 && error < 1.0 / 1_048_576.0)"),
                (result_test, AUTOMATIC_RECORDED_RESULT_BODIES[result_test][0])]
            policy: dict[str, object] = {"test_inventories": {"baseline": [name for name, _ in rows]}}
            observed: list[dict[str, object]] = []
            _, causes = MODULE._frequency_caught_text(self.transcript(rows, "--test automatic_correction"),
                root, identity, policy, mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=observed)
            self.assertEqual([row["test"] for row in causes], [assertion_test])
            self.assertEqual([row["kill_credit"] for row in observed], [0])
            for variant in ("missing_failure", "foreign_target", "duplicate", "outside_error"):
                text: str = self.transcript(rows, "--test automatic_correction")
                if variant == "missing_failure":
                    text = text.replace(f"test {result_test} ... FAILED\n", "", 1)
                elif variant == "foreign_target":
                    text = text.replace("-p time-core --test automatic_correction", "-p time-core --lib")
                elif variant == "duplicate":
                    text = self.transcript(rows + [rows[1]], "--test automatic_correction")
                else:
                    text += "Error: foreign runner failure\n"
                with self.subTest(variant=variant), self.assertRaises(MODULE.Incomplete):
                    MODULE._frequency_caught_text(text, root, identity, policy,
                        mutant=mutant, mutant_diff=diff, role=LEGACY_ROLE, uncredited=[])

    def test_both_recorded_result_only_logs_still_have_no_semantic_kill(self) -> None:
        directory: str
        names: tuple[str, ...]
        private: str = AUTOMATIC_LIBRARY_RESULT_TEST
        rosters: tuple[tuple[str, ...], ...] = ((private,), (
            "below_threshold_update_spends_window_and_only_fresh_updates_advance_it",
            "current_physical_zero_and_uncertainty_overlap_issue_no_command",
            "new_reference_physical_intent_uses_original_source_line_not_fused_frequency_prior"))
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            mutant: dict[str, object]
            diff: str
            root, identity, mutant, diff = self.fixture(directory)
            for names in rosters:
                rows: list[tuple[str, str]] = [(name, AUTOMATIC_RECORDED_RESULT_BODIES[name][-1]) for name in names]
                target: str = "--lib" if names == (AUTOMATIC_LIBRARY_RESULT_TEST,) else "--test automatic_correction"
                with self.subTest(names=names), self.assertRaisesRegex(MODULE.Incomplete, "no separate owned semantic assertion"):
                    MODULE._frequency_caught_text(self.transcript(rows, target), root, identity,
                        {"test_inventories": {"baseline": list(names)}}, mutant=mutant,
                        mutant_diff=diff, role=LEGACY_ROLE, uncredited=[])

    def test_result_registry_refuses_changed_neighbors_and_restores_healthy(self) -> None:
        directory: str
        variant: str
        name: str = "raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance"
        body: str = AUTOMATIC_RECORDED_RESULT_BODIES[name][0]
        for variant in ("body", "unknown_test", "namespace", "duplicate", "source", "identity", "role", "no_fault", "manifest", "autotests", "target_override", "duplicate_test"):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root: Path
                identity: dict[str, str]
                mutant: dict[str, object]
                diff: str
                root, identity, mutant, diff = self.fixture(directory)
                sections: list[dict[str, str]] = self.sections(name, body)
                role: object = LEGACY_ROLE
                changed_mutant: dict[str, object] | None = mutant
                changed_diff: str | None = diff
                original_identity: dict[str, str] = dict(identity)
                changed_path: Path | None = None
                original_bytes: bytes = b""
                if variant == "body":
                    sections[0]["body"] += " changed"
                elif variant == "unknown_test":
                    sections[0]["test"] = "unreviewed_automatic_test"
                elif variant == "namespace":
                    sections[0]["test"] = "foreign::" + name
                elif variant == "duplicate":
                    sections += copy.deepcopy(sections)
                elif variant == "identity":
                    identity["crates/time-core/tests/automatic_correction.rs"] = "f" * 64
                elif variant == "role":
                    role = MODULE._frequency_prior_role()
                elif variant == "no_fault":
                    changed_mutant, changed_diff = None, None
                else:
                    filename: str = "crates/time-core/Cargo.toml" if variant in {"manifest", "autotests", "target_override"} else "crates/time-core/tests/automatic_correction.rs"
                    changed_path = root / filename
                    original_bytes = changed_path.read_bytes()
                    text: str = original_bytes.decode()
                    if variant == "autotests":
                        text = text.replace('[package]\n', '[package]\nautotests = false\n', 1)
                    elif variant == "target_override":
                        text += '\n[[test]]\nname = "automatic_correction"\npath = "tests/foreign.rs"\n'
                    elif variant == "duplicate_test":
                        text += f"\n#[test]\nfn {name}() {{}}\n"
                    else:
                        text += "\n# changed manifest\n" if variant == "manifest" else "\n// changed source\n"
                    changed_path.write_text(text)
                    if variant in {"source", "autotests", "target_override", "duplicate_test"}:
                        identity[filename] = hashlib.sha256(changed_path.read_bytes()).hexdigest()
                with self.assertRaises(MODULE.Incomplete):
                    MODULE._baseline_feedback_result_sections(sections, root, identity,
                        changed_mutant, changed_diff, role)
                if changed_path is not None:
                    changed_path.write_bytes(original_bytes)
                rows: list[dict[str, object]] = MODULE._baseline_feedback_result_sections(self.sections(name, body),
                    root, original_identity, mutant, diff, LEGACY_ROLE)
                self.assertEqual(rows[0]["kill_credit"], 0)

    def test_strengthened_automatic_assertions_keep_their_real_test_and_target(self) -> None:
        directory: str
        filename: str
        anchor: str
        test: str
        sibling: str
        target: str
        wrong: str
        cases: tuple[tuple[str, str, str, str, str], ...] = (
            ("crates/time-core/tests/private/automatic_comparison.rs", "fn assert_original_automatic_error_source(",
             "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::automatic_error_diagnostics_keep_closed_text_and_original_typed_sources",
             "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::retained_source_prediction_checks_each_independent_map_identity", "--lib"),
            ("crates/time-core/tests/automatic_correction.rs", "let second_admission: FixtureAutomaticReferenceAdmission =",
             "below_threshold_update_spends_window_and_only_fresh_updates_advance_it",
             "current_physical_zero_and_uncertainty_overlap_issue_no_command", "--test automatic_correction"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            mutant: dict[str, object]
            diff: str
            root, identity, mutant, diff = self.fixture(directory)
            for filename, anchor, test, sibling, target in cases:
                source: str = (root / filename).read_text()
                offset: int = source.index("assert_eq!(", source.index(anchor))
                line: int = source[:offset].count("\n") + 1
                column: int = len(source[:offset].rsplit("\n", 1)[-1]) + 1
                with self.subTest(source=filename):
                    cause: dict[str, object] = MODULE._frequency_assertion(root, identity, filename, line, column,
                        "assertion `left == right` failed", test=test, role=LEGACY_ROLE)
                    self.assertEqual(MODULE._frequency_failed_target({"test": test, **cause}, root, identity, role=LEGACY_ROLE), target)
                    for wrong in (sibling, "foreign::" + test, "not_a_declared_test"):
                        with self.subTest(wrong=wrong), self.assertRaises(MODULE.Incomplete):
                            MODULE._frequency_assertion(root, identity, filename, line, column,
                                "assertion `left == right` failed", test=wrong, role=LEGACY_ROLE)


class GroupedPhaseStepReaderControls(unittest.TestCase):
    """Synthetic grouped decoder inputs; no historical run or kill is credited."""

    def fixture(self, directory: str) -> tuple[Path, dict[str, str], dict[str, object], str]:
        root: Path
        identity: dict[str, str]
        mutant: dict[str, object]
        diff: str
        root, identity, mutant, diff = AutomaticResultRegistryControls.fixture(self, directory)
        # Literal expected names below are independent of production formatting.
        identity.update(capture_current_core_source(root))
        capture_reviewed_test(root, identity, "crates/time-core/tests/automatic_correction.rs",
                              "automatic_correction-4b974d8e.rs.txt")
        self.assertEqual(MODULE._captured_core_test_layout(root, identity), "grouped")
        return root, identity, mutant, diff

    def sections(self, name: str, body: str) -> list[dict[str, str]]:
        return AutomaticResultRegistryControls.sections(self, name, body)

    def transcript(self, rows: list[tuple[str, str]], target: str = "--test integration") -> str:
        return AutomaticResultRegistryControls.transcript(self, rows, target)

    def failure_rows(self, root: Path) -> list[tuple[str, str]]:
        """Locate actual assertions; supply explicitly synthetic grouped failures."""
        direct_source: str = "crates/time-core/tests/automatic_correction.rs"
        direct_test: str = (
            "automatic_correction::known_map_failure_survives_retirement_residual_owner_and_next_unknown"
        )
        source: str = (root / direct_source).read_text()
        assertion: re.Match[str] | None = re.search(r"assert!\(\s*intent_error[.]is_some_and", source)
        self.assertIsNotNone(assertion)
        assert assertion is not None
        before: str = source[:assertion.start()]
        line: int = before.count("\n") + 1
        column: int = len(before.rsplit("\n", 1)[-1]) + 1
        direct_body: str = (
            f"thread '{direct_test}' panicked at {direct_source}:{line}:{column}:\n"
            "assertion failed: intent_error.is_some_and(|error: f64|\n"
            "        error > 0.0 && error < 1.0 / 1_048_576.0)"
        )
        private_source: str = "crates/time-core/tests/private/step_contracts.rs"
        private_test: str = (
            "phase_plan::step_contracts::matched_step_known_actual_violations_remain_owned_historical_facts"
        )
        source = (root / private_source).read_text()
        declaration: re.Match[str] | None = re.search(
            r"(?m)^fn matched_step_known_actual_violations_remain_owned_historical_facts\s*\(", source)
        self.assertIsNotNone(declaration)
        assert declaration is not None
        end: int = source.index("\n}", declaration.start())
        call: re.Match[str] | None = re.search(r"\bproduct_ok\s*\(", source[declaration.start():end])
        self.assertIsNotNone(call)
        assert call is not None
        before = source[:declaration.start() + call.start()]
        line = before.count("\n") + 1
        column = len(before.rsplit("\n", 1)[-1]) + 1
        private_body: str = (
            f"thread '{private_test}' panicked at {private_source}:{line}:{column}:\n"
            "the independently specified valid phase-plan trajectory must succeed; "
            'bounded refusal: Some("fixture step: direction refused")'
        )
        return [
            (direct_test, direct_body),
            (private_test, private_body),
            ("automatic_correction::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
             'Error: Custom { kind: Other, error: "accepted intent error missing" }'),
        ]

    def test_grouped_missing_or_changed_capture_never_falls_back_to_legacy(self) -> None:
        for variant, expected in (
                ("manifest_binding", "lacks a captured source digest"),
                ("helper_binding", "lacks a captured source digest"),
                ("aggregate_binding", "manifest or closed harness is not admitted"),
                ("aggregate_file", "manifest or closed harness is not admitted"),
                ("helper_bytes", "actual loaded helper binding"),
                ("legacy_with_aggregate", "Legacy Core test layout captures a grouped aggregate")):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as directory:
                root, identity, _mutant, _diff = self.fixture(directory)
                if variant == "manifest_binding":
                    del identity["crates/time-core/Cargo.toml"]
                elif variant == "helper_binding":
                    del identity["scripts/core-test-layout.py"]
                elif variant == "aggregate_binding":
                    del identity["crates/time-core/tests/integration.rs"]
                elif variant == "aggregate_file":
                    (root / "crates/time-core/tests/integration.rs").unlink()
                elif variant == "helper_bytes":
                    path: Path = root / "scripts/core-test-layout.py"
                    path.write_bytes(path.read_bytes() + b"\n# changed captured helper\n")
                    identity["scripts/core-test-layout.py"] = hashlib.sha256(path.read_bytes()).hexdigest()
                else:
                    (root / "crates/time-core/Cargo.toml").write_bytes(LEGACY_CORE_TEST_MANIFEST)
                    identity["crates/time-core/Cargo.toml"] = LEGACY_CORE_TEST_MANIFEST_SHA256
                with self.assertRaisesRegex(MODULE.Incomplete, expected):
                    MODULE._captured_core_test_layout(root, identity)

    def test_grouped_direct_private_and_library_cases_keep_distinct_source_owners(self) -> None:
        cases: tuple[tuple[str, str, str], ...] = (
            ("crates/time-core/tests/automatic_correction.rs",
             "automatic_correction::known_map_failure_survives_retirement_residual_owner_and_next_unknown",
             "--test integration"),
            ("crates/time-core/tests/private/step_contracts.rs",
             "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
             "--test integration"),
            ("crates/time-core/tests/private/reference_input_readiness.rs",
             "chart_combination_lifecycle::reference_input_readiness::achieved_phase_dyadics_change_coordinates_and_preserve_rate",
             "--test integration"),
            ("crates/time-core/tests/private/automatic_comparison.rs",
             "reference_input::rate_delivery::phase_plan::automatic::comparison_tests::exact_sum_comparison_keeps_low_bits_and_supported_boundaries",
             "--lib"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            for source, name, target in cases:
                with self.subTest(name=name):
                    self.assertEqual(MODULE._frequency_failed_target(
                        {"source": source, "test": name}, root, identity, role=ROLE), target)

    def test_grouped_private_cases_refuse_valid_but_wrong_root_or_source(self) -> None:
        source: str = "crates/time-core/tests/private/step_contracts.rs"
        name: str = (
            "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue"
        )
        cases: tuple[tuple[str, str, str], ...] = (
            (source,
             "chart_combination_lifecycle::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
             "test and actual source ancestry disagree"),
            (source, "step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
             "test and actual source ancestry disagree"),
            ("crates/time-core/tests/private/step_qualification.rs", name, "test and actual source ancestry disagree"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            self.assertEqual(MODULE._frequency_failed_target(
                {"source": source, "test": name}, root, identity, role=ROLE), "--test integration")
            for wrong_source, wrong_name, expected in cases:
                with self.subTest(source=wrong_source, name=wrong_name), self.assertRaisesRegex(
                        MODULE.Incomplete, expected):
                    MODULE._frequency_failed_target(
                        {"source": wrong_source, "test": wrong_name}, root, identity, role=ROLE)

    def test_grouped_conditioned_reference_requires_its_original_parent(self) -> None:
        """Only the complete conditioned-fit ancestry can name this integration case."""
        parent: str = "crates/time-core/tests/conditioned_fit.rs"
        child: str = "crates/time-core/tests/conditioned_fit/reference.rs"
        name: str = "conditioned_fit::reference::guards_earned_renewal"
        cause: dict[str, str] = {"source": child, "test": name}
        directory: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path = Path(directory)
            identity: dict[str, str] = capture_current_core_source(root)
            case: MODULE._GroupedCoreTestCase | None = MODULE._grouped_core_test_case(cause, root, identity)
            self.assertIsNotNone(case)
            assert case is not None
            self.assertEqual(case.current_target, "--test integration")
            self.assertEqual(case.source_chain, (parent, child))
            self.assertEqual(case.declaration_source, child)
            with self.assertRaisesRegex(MODULE.Incomplete, "test and actual source ancestry disagree"):
                MODULE._grouped_core_test_case(
                    {"source": child, "test": "phase_plan::reference::guards_earned_renewal"}, root, identity)
            with self.assertRaisesRegex(MODULE.Incomplete, "test and actual source ancestry disagree"):
                MODULE._grouped_core_test_case(
                    {"source": "crates/time-core/tests/phase_plan.rs", "test": name}, root, identity)
            self.assertEqual(MODULE._grouped_core_test_case(cause, root, identity), case)

            # A nested assertion must retain its recorded child and test name
            # through target resolution, including the actual Cargo footer.
            nested: str = "conditioned_fit::reference::phase::consumes_once_without_delivery"
            source: str = (root / child).read_text()
            site: str = "assert_eq!(owner.cursor().next_ordinal(), Some(label(18)?));"
            # The same cursor assertion is legal in other transitions.
            # Derive the witness from this test's body in the captured child.
            signature: str = "    fn consumes_once_without_delivery() -> TestResult {\n"
            self.assertEqual(source.count(signature), 1)
            offset: int = source.index(signature) + len(signature)
            body: str = source[offset:source.index("\n    }", offset)]
            self.assertEqual(body.count(site), 1)
            before: str = source[:offset + body.index(site)]
            line: int = before.count("\n") + 1
            column: int = len(before.rsplit("\n", 1)[-1]) + 1

            def read(failed: str, target: str) -> list[dict[str, object]]:
                """Parse a synthetic panic against the real captured child and its roster."""
                body: str = (
                    f"thread '{failed}' panicked at {child}:{line}:{column}:\n"
                    "assertion `left == right` failed"
                )
                return MODULE._frequency_caught_text(
                    self.transcript([(failed, body)], target), root, identity,
                    {"test_inventories": {"baseline": [failed]}}, role=ROLE,
                )[1]

            observed: list[dict[str, object]] = read(nested, "--test integration")
            self.assertEqual(len(observed), 1)
            self.assertEqual((observed[0]["source"], observed[0]["test"], observed[0]["line"],
                              observed[0]["column"]), (child, nested, line, column))
            with self.assertRaisesRegex(MODULE.Incomplete, "test and actual source ancestry disagree"):
                read("phase_plan::reference::phase::consumes_once_without_delivery", "--test integration")
            with self.assertRaisesRegex(MODULE.Incomplete, "footer differs"):
                read(nested, "--test conditioned_fit")
            with self.assertRaisesRegex(MODULE.Incomplete, "outside the reported test body"):
                read("conditioned_fit::reference::phase::restricts_issue_to_close", "--test integration")
            with self.assertRaisesRegex(MODULE.Incomplete, "unreviewed helper"):
                MODULE._frequency_failed_target(
                    {"source": parent, "test": nested}, root, identity, role=ROLE)
            self.assertEqual(read(nested, "--test integration"), observed)

    def test_grouped_private_ancestry_cannot_be_reparented_after_rebinding(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            source: str = "crates/time-core/tests/phase_plan.rs"
            path: Path = root / source
            original: bytes = path.read_bytes()
            path.write_text(original.decode().replace("mod step_contracts;", "mod foreign_contracts;", 1))
            identity[source] = hashlib.sha256(path.read_bytes()).hexdigest()
            cause: dict[str, str] = {"source": "crates/time-core/tests/private/step_contracts.rs",
                "test": "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue"}
            with self.assertRaisesRegex(MODULE.Incomplete, "missing, foreign or duplicate literal ancestry"):
                MODULE._frequency_failed_target(cause, root, identity, role=ROLE)
            path.write_bytes(original)
            identity[source] = hashlib.sha256(original).hexdigest()
            self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")

    def test_grouped_private_ancestry_refuses_function_and_block_edges_after_rebinding(self) -> None:
        source: str = "crates/time-core/tests/phase_plan.rs"
        declaration: bytes = b'#[path = "private/step_contracts.rs"]\nmod step_contracts;'
        cause: dict[str, str] = {
            "source": "crates/time-core/tests/private/step_contracts.rs",
            "test": "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
        }
        contexts: tuple[tuple[str, bytes], ...] = (
            ("function", b"fn fixture_local_module() {\n" + declaration + b"\n}"),
            ("ordinary_block", b"const _: () = {\n" + declaration + b"\n};"),
        )
        directory: str
        with tempfile.TemporaryDirectory() as directory:
            root: Path
            identity: dict[str, str]
            _mutant: dict[str, object]
            _diff: str
            root, identity, _mutant, _diff = self.fixture(directory)
            path: Path = root / source
            original: bytes = path.read_bytes()
            self.assertEqual(original.count(declaration), 1)
            self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")
            context: str
            nested: bytes
            for context, nested in contexts:
                with self.subTest(context=context):
                    changed: bytes = original.replace(declaration, nested, 1)
                    path.write_bytes(changed)
                    # Rebind the changed source so refusal must reach declaration ancestry.
                    identity[source] = hashlib.sha256(changed).hexdigest()
                    with self.assertRaisesRegex(
                            MODULE.Incomplete, "external module has an unreviewed inline parent"):
                        MODULE._frequency_failed_target(cause, root, identity, role=ROLE)
            path.write_bytes(original)
            identity[source] = hashlib.sha256(original).hexdigest()
            self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")

    def test_grouped_macro_delimiters_cannot_supply_external_module_ownership(self) -> None:
        source: str = "crates/time-core/tests/phase_plan.rs"
        declaration: bytes = b'#[path = "private/step_contracts.rs"]\nmod step_contracts;'
        cause: dict[str, str] = {
            "source": "crates/time-core/tests/private/step_contracts.rs",
            "test": "phase_plan::step_contracts::matched_step_known_actual_violations_remain_owned_historical_facts",
        }
        ordinary: bytes = (
            b"\nmacro_rules! ordinary_fixture { ($value:expr) => { $value }; }\n"
            b"const _: i32 = ordinary_fixture!(1);\n"
            b"const _: i32 = ordinary_fixture![1];\n"
            b"const _: i32 = ordinary_fixture!{1};\n"
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.fixture(directory)
            path: Path = root / source
            original: bytes = path.read_bytes()
            self.assertEqual(original.count(declaration), 1)
            private_row: tuple[str, str] = self.failure_rows(root)[1]
            transcript: str = self.transcript([private_row])
            policy: dict[str, object] = {"test_inventories": {"baseline": [private_row[0]]}}

            def receive() -> None:
                self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE),
                                 "--test integration")
                _outside, causes = MODULE._frequency_caught_text(
                    transcript, root, identity, policy, mutant=mutant,
                    mutant_diff=diff, role=ROLE, uncredited=[])
                self.assertEqual([(item["test"], item["source"]) for item in causes],
                                 [(private_row[0], cause["source"])])

            receive()
            healthy: bytes = original + ordinary
            path.write_bytes(healthy)
            identity[source] = hashlib.sha256(healthy).hexdigest()
            receive()
            for opening, closing in ((b"(", b")"), (b"[", b"]"), (b"{", b"}")):
                with self.subTest(delimiter=opening):
                    changed: bytes = healthy.replace(
                        declaration,
                        b"macro_rules! discard_fixture { ($($tokens:tt)*) => {}; }\n"
                        + b"discard_fixture!" + opening + declaration + closing + b";", 1)
                    path.write_bytes(changed)
                    # A rebound digest forces the source declaration reader to decide.
                    identity[source] = hashlib.sha256(changed).hexdigest()
                    with self.subTest(receiver="failed_target"), self.assertRaisesRegex(
                            MODULE.Incomplete, "module.*context|external module.*parent"):
                        MODULE._frequency_failed_target(cause, root, identity, role=ROLE)
                    with self.subTest(receiver="caught_text"), self.assertRaisesRegex(
                            MODULE.Incomplete, "module.*context|external module.*parent"):
                        MODULE._frequency_caught_text(
                            transcript, root, identity, policy, mutant=mutant,
                            mutant_diff=diff, role=ROLE, uncredited=[])
            path.write_bytes(original)
            identity[source] = hashlib.sha256(original).hexdigest()
            receive()

    def test_grouped_macro_delimiters_cannot_supply_test_declarations(self) -> None:
        source: str = "crates/time-core/tests/retained_runs.rs"
        function: str = "maximum_combined_window_and_prefix_boundary"
        marker: bytes = ("#[test]\nfn " + function).encode()
        cause: dict[str, str] = {"source": source, "test": "retained_runs::" + function}
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            path: Path = root / source
            original: bytes = path.read_bytes()
            self.assertEqual(original.count(marker), 1)

            def receive() -> None:
                self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE),
                                 "--test integration")
                text: str = path.read_text()
                start: int = text.index(marker.decode())
                assert_at: int = text.index("assert_eq!(", start)
                before: str = text[:assert_at]
                line: int = before.count("\n") + 1
                column: int = len(before.rsplit("\n", 1)[-1]) + 1
                body: str = (f"thread '{cause['test']}' panicked at {source}:{line}:{column}:\n"
                             "assertion `left == right` failed")
                transcript: str = self.transcript([(cause["test"], body)])
                policy: dict[str, object] = {"test_inventories": {"baseline": [cause["test"]]}}
                _outside, causes = MODULE._frequency_caught_text(
                    transcript, root, identity, policy, role=ROLE, uncredited=[])
                self.assertEqual([(item["test"], item["source"]) for item in causes],
                                 [(cause["test"], source)])

            receive()
            for opening, closing in ((b"(", b")"), (b"[", b"]"), (b"{", b"}")):
                with self.subTest(delimiter=opening):
                    prefix, item = original.split(marker, 1)
                    changed: bytes = (
                        prefix + b"macro_rules! discard_fixture { ($($tokens:tt)*) => {}; }\n"
                        + b"discard_fixture!" + opening + marker + item.rstrip() + closing + b";\n")
                    path.write_bytes(changed)
                    identity[source] = hashlib.sha256(changed).hexdigest()
                    with self.subTest(receiver="failed_target"), self.assertRaisesRegex(
                            MODULE.Incomplete, "test.*context"):
                        MODULE._frequency_failed_target(cause, root, identity, role=ROLE)
                    text: str = changed.decode()
                    start: int = text.index(marker.decode())
                    assert_at: int = text.index("assert_eq!(", start)
                    before: str = text[:assert_at]
                    line: int = before.count("\n") + 1
                    column: int = len(before.rsplit("\n", 1)[-1]) + 1
                    body: str = (f"thread '{cause['test']}' panicked at {source}:{line}:{column}:\n"
                                 "assertion `left == right` failed")
                    transcript: str = self.transcript([(cause["test"], body)])
                    policy: dict[str, object] = {"test_inventories": {"baseline": [cause["test"]]}}
                    with self.subTest(receiver="caught_text"), self.assertRaisesRegex(
                            MODULE.Incomplete, "test.*context"):
                        MODULE._frequency_caught_text(
                            transcript, root, identity, policy, role=ROLE, uncredited=[])
            path.write_bytes(original)
            identity[source] = hashlib.sha256(original).hexdigest()
            receive()

    def test_grouped_parse_cache_still_checks_capture_and_rebound_source(self) -> None:
        source: str = "crates/time-core/tests/phase_plan.rs"
        cause: dict[str, str] = {
            "source": "crates/time-core/tests/private/step_contracts.rs",
            "test": "phase_plan::step_contracts::matched_step_raw_limits_and_receipts_reject_bypasses_before_valid_issue",
        }
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            path: Path = root / source
            original: bytes = path.read_bytes()
            MODULE._grouped_core_test_items.cache_clear()
            try:
                with patch.object(MODULE, "_grouped_core_test_tokens", wraps=MODULE._grouped_core_test_tokens) as tokens, \
                        patch.object(MODULE, "_captured_core_test_bytes", wraps=MODULE._captured_core_test_bytes) as capture:
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")
                    parsed: int = tokens.call_count
                    checked: int = capture.call_count
                    self.assertGreater(parsed, 0)
                    declarations, _edges = MODULE._grouped_core_test_items(original.decode())
                    with self.assertRaises(TypeError):
                        operator.setitem(declarations, "unreviewed_test", 1)
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")
                    self.assertEqual(tokens.call_count, parsed)
                    self.assertGreater(capture.call_count, checked)

                    changed: bytes = original + b"\n// rebound cache control\n"
                    path.write_bytes(changed)
                    with self.assertRaisesRegex(MODULE.Incomplete, "captured source bytes changed"):
                        MODULE._frequency_failed_target(cause, root, identity, role=ROLE)
                    self.assertEqual(tokens.call_count, parsed)

                    identity[source] = hashlib.sha256(changed).hexdigest()
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")
                    self.assertEqual(tokens.call_count, parsed + 1)
                    path.write_bytes(original)
                    identity[source] = hashlib.sha256(original).hexdigest()
                    self.assertEqual(MODULE._frequency_failed_target(cause, root, identity, role=ROLE), "--test integration")
            finally:
                MODULE._grouped_core_test_items.cache_clear()

    def test_grouped_public_private_and_library_results_are_exact_and_zero_credit(self) -> None:
        cases: tuple[tuple[str, str, str], ...] = (
            ("automatic_correction::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
             'Error: Custom { kind: Other, error: "accepted intent error missing" }', "--test integration"),
            ("automatic_correction::automatic_adaptive_horizon_keeps_original_permission_and_request_duration_distinct",
             "Error: automatic correction: phase guard", "--test integration"),
            ("phase_plan::step_diagnostics::matched_step_retirement_diagnostics_preserve_provenance_after_sole_transfer",
             'Error: Custom { kind: Other, error: "retirement lost its original source metadata" }',
             "--test integration"),
            ("reference_input::rate_delivery::phase_plan::automatic::comparison_tests::automatic_error_diagnostics_keep_closed_text_and_original_typed_sources",
             'Error: "configuration retains its original numerical cause"', "--lib"),
        )
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.fixture(directory)
            for name, body, target in cases:
                with self.subTest(name=name):
                    rows: list[dict[str, object]] = MODULE._baseline_feedback_result_sections(
                        self.sections(name, body), root, identity, mutant, diff, ROLE)
                    self.assertEqual([(row["test"], row["kill_credit"], row["cargo_target"]) for row in rows],
                                     [(name, 0, target)])
                    for changed_sections in (self.sections(name, body + " changed"),
                                             self.sections(name, body) * 2):
                        with self.assertRaisesRegex(MODULE.Incomplete, "unknown, duplicate or changed test/body"):
                            MODULE._baseline_feedback_result_sections(
                                changed_sections, root, identity, mutant, diff, ROLE)
            source: str = "crates/time-core/tests/automatic_correction.rs"
            for wrong, expected in (
                    ("raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
                     "lacks its complete actual qualified namespace"),
                    ("phase_plan::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
                     "test and actual source ancestry disagree"),
                    ("automatic_correction::foreign::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
                     "test and actual source ancestry disagree")):
                with self.subTest(name=wrong), self.assertRaisesRegex(MODULE.Incomplete, expected):
                    MODULE._phase_step_result_target(root, identity, source, wrong, ROLE)

    def test_grouped_cross_module_failures_keep_every_cause_and_one_zero_credit_result(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.fixture(directory)
            rows: list[tuple[str, str]] = self.failure_rows(root)
            policy: dict[str, object] = {"test_inventories": {"baseline": sorted(name for name, _ in rows)}}
            observed: list[dict[str, object]] = []
            _outside, causes = MODULE._frequency_caught_text(self.transcript(rows), root, identity,
                policy, mutant=mutant, mutant_diff=diff, role=ROLE, uncredited=observed)
            self.assertEqual([(row["test"], row["source"]) for row in causes], [
                ("automatic_correction::known_map_failure_survives_retirement_residual_owner_and_next_unknown",
                 "crates/time-core/tests/automatic_correction.rs"),
                ("phase_plan::step_contracts::matched_step_known_actual_violations_remain_owned_historical_facts",
                 "crates/time-core/tests/private/step_contracts.rs"),
            ])
            self.assertEqual([(row["test"], row["kill_credit"], row["cargo_target"]) for row in observed], [
                ("automatic_correction::raw_profile_validation_and_explicit_window_neighbors_reach_real_issuance",
                 0, "--test integration"),
            ])
            result: list[tuple[str, str]] = [rows[2]]
            with self.assertRaisesRegex(MODULE.Incomplete, "no separate owned semantic assertion"):
                MODULE._frequency_caught_text(self.transcript(result), root, identity,
                    {"test_inventories": {"baseline": [result[0][0]]}}, mutant=mutant,
                    mutant_diff=diff, role=ROLE, uncredited=[])

    def test_grouped_cross_module_failures_refuse_partial_foreign_and_duplicate_output(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root, identity, mutant, diff = self.fixture(directory)
            rows: list[tuple[str, str]] = self.failure_rows(root)
            healthy: str = self.transcript(rows)
            missing: str = healthy.replace(f"---- {rows[1][0]} stdout ----\n{rows[1][1]}\n\n", "", 1)
            cases: tuple[tuple[str, str, str], ...] = (
                ("missing_section", missing, "complete owned failed-test blocks"),
                ("duplicate", self.transcript(rows + [rows[1]]), "complete owned failed-test blocks"),
                ("legacy_target", self.transcript(rows, "--test phase_plan"), "footer differs from its owned failed target"),
                ("foreign_error", healthy + "Error: foreign runner failure\n", "outside panic/error"),
            )
            policy: dict[str, object] = {"test_inventories": {"baseline": sorted(name for name, _ in rows)}}
            for variant, text, expected in cases:
                with self.subTest(variant=variant), self.assertRaisesRegex(MODULE.Incomplete, expected):
                    MODULE._frequency_caught_text(text, root, identity, policy, mutant=mutant,
                        mutant_diff=diff, role=ROLE, uncredited=[])

    def compiler_record(self, root: Path) -> dict[str, object]:
        """Supply a coded synthetic diagnostic at actual unchanged source bytes."""
        source: str = "crates/time-core/tests/automatic_correction.rs"
        text: str = (root / source).read_text()
        offset: int = text.index("let second_admission: FixtureAutomaticReferenceAdmission =")
        before: str = text[:offset]
        line: int = before.count("\n") + 1
        column: int = len(before.rsplit("\n", 1)[-1]) + 1
        contents: str = text.splitlines()[line - 1]
        start: int = len(before.encode())
        workspace: str = "/work/tmp/cargo-mutants-source-a1B2c3.tmp"
        return {"reason": "compiler-message", "package_id": workspace.replace("/work/", "path+file:///work/", 1) + "/crates/time-core#0.0.0",
            "manifest_path": workspace + "/crates/time-core/Cargo.toml",
            "target": {"kind": ["test"], "name": "integration", "edition": "2024", "test": True,
                "src_path": workspace + "/crates/time-core/tests/integration.rs"},
            "message": {"level": "error", "message": "mismatched types", "children": [],
                "code": {"code": "E0308", "explanation": None}, "spans": [{
                    "file_name": source, "is_primary": True, "line_start": line, "line_end": line,
                    "column_start": column, "column_end": column + 3, "byte_start": start,
                    "byte_end": start + 3, "text": [{"text": contents,
                        "highlight_start": column, "highlight_end": column + 3}]}]}}

    def test_grouped_cargo_json_keeps_aggregate_target_and_original_owned_span(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root, identity, _mutant, _diff = self.fixture(directory)
            record: dict[str, object] = self.compiler_record(root)
            causes: list[dict[str, object]] = MODULE._frequency_compiler_errors(
                [record], root, identity, role=ROLE)
            self.assertEqual(causes[0]["cargo_targets"], ['test "integration"'])
            self.assertEqual(causes[0]["primary"][0]["source"], "crates/time-core/tests/automatic_correction.rs")
            for variant, expected in (
                    ("old_target", "target is outside the actual package"),
                    ("old_source", "target is outside the actual package"),
                    ("legacy_target_pair", "target is outside the actual package"),
                    ("foreign_package", "unowned package"),
                    ("span", "span bytes/text differ")):
                altered: dict[str, object] = copy.deepcopy(record)
                if variant == "old_target":
                    altered["target"]["name"] = "automatic_correction"
                elif variant == "old_source":
                    altered["target"]["src_path"] = altered["target"]["src_path"].replace("integration.rs", "automatic_correction.rs")
                elif variant == "legacy_target_pair":
                    altered["target"]["name"] = "automatic_correction"
                    altered["target"]["src_path"] = altered["target"]["src_path"].replace("integration.rs", "automatic_correction.rs")
                elif variant == "foreign_package":
                    altered["package_id"] = altered["package_id"].replace("/time-core#", "/foreign-core#")
                else:
                    altered["message"]["spans"][0]["byte_start"] += 1
                with self.subTest(variant=variant), self.assertRaisesRegex(MODULE.Incomplete, expected):
                    MODULE._frequency_compiler_errors([altered], root, identity, role=ROLE)


if __name__ == "__main__":
    unittest.main()


# Frozen current descriptor/diff specimens; no executed mutation outcome is implied.
_CURRENT_NINE_EXPECTED_IDS: frozenset[str] = frozenset({
    'AUTOMATIC-PROFILE-NORMAL-POSITIVE',
    'AUTOMATIC-SIGNIFICAND-HIDDEN-BIT',
    'AUTOMATIC-SOURCE-CONTEXT-IDENTITY',
    'AUTOMATIC-SUBTRACTION-BOUND-ABS-SIGN',
    'PHASE-STEP-ADAPTIVE-DISJOINT-MANTISSA',
    'PHASE-STEP-ADAPTIVE-NORMAL-POSITIVE',
    'PHASE-STEP-ADAPTIVE-UNREACHABLE-CEILING',
    'PHASE-STEP-ANCHOR-ABS-SIGN',
    'PHASE-STEP-CLOCK-ORDER-RECHECK',
    'PHASE-STEP-DURATION-MIN-EQUALITY',
    'PHASE-STEP-INTERVAL-ZERO-PRODUCT',
    'PHASE-STEP-ISSUED-NEGATIVE-DIRECTION',
    'PHASE-STEP-ISSUED-NEGATIVE-OVERSHOOT',
    'PHASE-STEP-ISSUED-POSITIVE-DIRECTION',
    'PHASE-STEP-ISSUED-POSITIVE-OVERSHOOT',
    'PHASE-STEP-NEGATIVE-CLAMP-EQUALITY',
    'PHASE-STEP-POSITIVE-CLAMP-EQUALITY',
    'PHASE-STEP-PROFILE-NORMAL-POSITIVE',
    'PHASE-STEP-RATIO-DISJOINT-MANTISSA',
    'PHASE-STEP-RATIO-OUTWARD-REFUSAL',
    'PHASE-STEP-SETTLED-BOUND-ABS-SIGN',
    'PHASE-STEP-STEPPED-BOUND-ABS-SIGN',
})
_RETAINED_PHASE_STEP_CATALOGUE_SHA256: str = '5ae0ed89fb121e1ef722ac003f9f7507ac4fa8c56f36b0bff47aab7deb7e115d'
_RETAINED_AUTOMATIC_CATALOGUE_SHA256: str = '9f24ea865e9ce95fe988aa74b236f2233fd34de3ccea9bf1d0ef6fb5c36e340a'
_CURRENT_NINE_EQUIVALENCE_SPECIMENS: dict[str, dict] = {'AUTOMATIC-PROFILE-NORMAL-POSITIVE': {'review': {'source_sha256': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                  'descriptor_sha256': 'fe03be2feb9feb21930faf099ca37f7df3d811942837bc43fbdcdb0743cf36b2',
                                                  'diff_sha256': '78264f1787ed5460912f6c8c87b4096303b2760e6f7c3dd503975a8c6ea59ea4',
                                                  'rationale': 'The raw profile may contain any threshold, '
                                                               'but its immutable private FixtureStepLimits '
                                                               'is already checked by its sole constructor: '
                                                               'mandatory Garde and limits_rule require a '
                                                               'strictly positive normal maximum. Its '
                                                               'copying getter therefore makes both >0 and '
                                                               '>=0 true. Threshold rejection, normality, '
                                                               'evaluation order, outputs, errors and '
                                                               'effects are unchanged over the profile '
                                                               'boundary domain. Zero additional kills.',
                                                  'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694'}},
                                       'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                  'function': {'function_name': 'profile_valid',
                                                               'return_type': '-> bool',
                                                               'span': {'end': {'column': 2, 'line': 114},
                                                                        'start': {'column': 1, 'line': 109}}},
                                                  'genre': 'BinaryOperator',
                                                  'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:113:47: '
                                                          'replace > with >= in profile_valid',
                                                  'package': 'time-core',
                                                  'replacement': '>=',
                                                  'span': {'end': {'column': 48, 'line': 113},
                                                           'start': {'column': 47, 'line': 113}}},
                                       'diff': '--- '
                                               'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                               '+++ replace > with >= in profile_valid\n'
                                               '@@ -105,17 +105,17 @@\n'
                                               '         None\n'
                                               '     }\n'
                                               ' }\n'
                                               ' \n'
                                               ' /// Check the whole immutable profile at the parent profile '
                                               'boundary.\n'
                                               ' pub(super) fn profile_valid(value: '
                                               '&FixtureAutomaticCorrectionProfile) -> bool {\n'
                                               '     threshold_issue(value.threshold).is_none()\n'
                                               '         && value.limits.maximum_abs_seconds().is_normal()\n'
                                               '-        && value.limits.maximum_abs_seconds() > 0.0\n'
                                               '+        && value.limits.maximum_abs_seconds() >= /* ~ '
                                               'changed by cargo-mutants ~ */ 0.0\n'
                                               ' }\n'
                                               ' \n'
                                               ' #[derive(Validate)]\n'
                                               ' /// Mandatory whole-profile admission; Step limits retain '
                                               'their checked owner.\n'
                                               ' struct RawProfile {\n'
                                               '     #[garde(custom(|value: '
                                               '&FixtureAutomaticCorrectionProfile, (): &()| {\n'
                                               '         if profile_valid(value) { Ok(()) }\n'
                                               '         else { Err(garde::Error::new("invalid automatic '
                                               'correction profile")) }\n'},
 'AUTOMATIC-SIGNIFICAND-HIDDEN-BIT': {'review': {'source_sha256': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                 'descriptor_sha256': '3ff8f23c673a156581d77aed7517e33d7b91e1534e57ecee5961af111a5f510c',
                                                 'diff_sha256': '58328b2bcd57707cf566d554022e9d75689b0ee0ddd5f767b8aaccfa15987467',
                                                 'rationale': 'The fraction mask retains only bits 0 through '
                                                              '51, while 1_u64<<52 sets only bit 52. Their '
                                                              'disjoint operands give identical u64 results '
                                                              'under OR and XOR for every bit pattern '
                                                              'reaching the expression. No overflow or '
                                                              'rounding is introduced; raw-input refusal, '
                                                              'checked exponent, outputs, errors and effects '
                                                              'are unchanged. Zero additional kills.',
                                                 'dependencies': {}},
                                      'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                 'function': {'function_name': 'binary_parts',
                                                              'return_type': '-> Option<(u64, i32)>',
                                                              'span': {'end': {'column': 2, 'line': 1311},
                                                                       'start': {'column': 1, 'line': 1301}}},
                                                 'genre': 'BinaryOperator',
                                                 'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:1310:42: '
                                                         'replace | with ^ in binary_parts',
                                                 'package': 'time-core',
                                                 'replacement': '^',
                                                 'span': {'end': {'column': 43, 'line': 1310},
                                                          'start': {'column': 42, 'line': 1310}}},
                                      'diff': '--- '
                                              'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                              '+++ replace | with ^ in binary_parts\n'
                                              '@@ -1302,17 +1302,17 @@\n'
                                              ' fn binary_parts(value: f64) -> Option<(u64, i32)> {\n'
                                              '     if !value.is_normal() || value <= 0.0 {\n'
                                              '         return None;\n'
                                              '     }\n'
                                              '     let bits: u64 = value.to_bits();\n'
                                              '     let exponent: i32 = i32::try_from((bits >> 52) & 0x7ff)\n'
                                              '         .ok()?\n'
                                              '         .checked_sub(1075)?;\n'
                                              '-    Some(((bits & 0x000f_ffff_ffff_ffff) | (1_u64 << 52), '
                                              'exponent))\n'
                                              '+    Some(((bits & 0x000f_ffff_ffff_ffff) ^ /* ~ changed by '
                                              'cargo-mutants ~ */ (1_u64 << 52), exponent))\n'
                                              ' }\n'
                                              ' \n'
                                              ' impl AutomaticState {\n'
                                              '     /// Consume one genuine eligible event, preserving '
                                              'last-update eligibility.\n'
                                              '     /// # Errors\n'
                                              '     /// Reject stale credit first; threshold refusal retains '
                                              'the consumed debit.\n'
                                              '     fn admit_reference(\n'
                                              '         &mut self,\n'},
 'AUTOMATIC-SOURCE-CONTEXT-IDENTITY': {'review': {'source_sha256': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                  'descriptor_sha256': '475309490d8cd718817b007b324debad17ce26ad27aa64623b5f8de3a052a5c0',
                                                  'diff_sha256': '5e1bf87ca4a0293a3c1708f774addf2b89090a71acc8b30a6a287d74d6df61a7',
                                                  'rationale': 'SourceLine has private immutable fields and '
                                                               'its sole construction copies the actual '
                                                               'combined estimate source context and '
                                                               'ControllerBasis from its chart. Mandatory '
                                                               'complete_chart_outcome checks both source '
                                                               'frame and generation before estimate '
                                                               'publication; history_error also enforces the '
                                                               'source projection mapping. Thus both leading '
                                                               'context mismatch operands are false for '
                                                               'every admitted SourceLine, and || and && '
                                                               'agree. The pure total getters add no '
                                                               'short-circuit effects; remaining map/domain '
                                                               'guards, numerical work, refusals and '
                                                               'lifecycle behavior are unchanged. Zero '
                                                               'additional kills.',
                                                  'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                   'crates/time-core/src/regression/chart.rs': '0fc742078c64188420acd27e1d52682201e35650d1b8d76e4b150b68660e7332'},
                                                  'product_dependencies': {'crates/time-core/src/combination/lifecycle/chart.rs': 'b2195651f756deed769f2b8183ae57c5fd622e38fd558060c49a44e2084b2ec7',
                                                                           'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3',
                                                                           'crates/time-core/src/chart_batch.rs': 'b25ac73756f94bd2be9692130d8dee201bd8c2b0a9c0adf63c7eba929740c79c',
                                                                           'crates/time-core/src/chart_enclosure.rs': '6785e1caa3274d9f2561735ad611128f1ceded20c739337dd8f70de4e863c0c2',
                                                                           'crates/time-core/src/regression/projection.rs': 'cb5af00a9dfb731b5d2b95fd2cd69f6e08b856097948e5b1c3719a6ee9b23dc5'}},
                                       'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs',
                                                  'function': {'function_name': 'SourceLine::predict',
                                                               'return_type': '-> '
                                                                              'Result<AutomaticPrediction, '
                                                                              'FixtureAutomaticError>',
                                                               'span': {'end': {'column': 6, 'line': 414},
                                                                        'start': {'column': 5, 'line': 373}}},
                                                  'genre': 'BinaryOperator',
                                                  'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs:383:13: '
                                                          'replace || with && in SourceLine::predict',
                                                  'package': 'time-core',
                                                  'replacement': '&&',
                                                  'span': {'end': {'column': 15, 'line': 383},
                                                           'start': {'column': 13, 'line': 383}}},
                                       'diff': '--- '
                                               'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs\n'
                                               '+++ replace || with && in SourceLine::predict\n'
                                               '@@ -375,17 +375,17 @@\n'
                                               '     /// Refuse original-source mismatch, expired domains or '
                                               'numerical support.\n'
                                               '     fn predict(\n'
                                               '         &self,\n'
                                               '         map: FixtureControllerClockMap,\n'
                                               '         at: MonotonicNs,\n'
                                               '     ) -> Result<AutomaticPrediction, FixtureAutomaticError> '
                                               '{\n'
                                               '         let original: FixtureChartFrames = '
                                               'self.basis.frames;\n'
                                               '         if self.context.frame() != original.source_frame()\n'
                                               '-            || self.context.generation() != '
                                               'original.source_generation()\n'
                                               '+            && /* ~ changed by cargo-mutants ~ */ '
                                               'self.context.generation() != original.source_generation()\n'
                                               '             || original.source_frame() != '
                                               'map.basis.frames.source_frame()\n'
                                               '             || original.source_generation() != '
                                               'map.basis.frames.source_generation()\n'
                                               '             || at < self.basis.domain.start()\n'
                                               '             || at > self.basis.domain.end()\n'
                                               '             || at < map.reference.monotonic\n'
                                               '             || at > map.valid_until\n'
                                               '         {\n'
                                               '             return '
                                               'Err(FixtureAutomaticError::CurrentPhysicalUnavailable);\n'},
 'AUTOMATIC-SUBTRACTION-BOUND-ABS-SIGN': {'review': {'source_sha256': '377030d4bc68970e3c6090d604504bd4e75a9b6f5b30bfa5178a671b08253ecf',
                                                     'descriptor_sha256': 'effbb7d63c39e2f19d3774b3013ac9b3190558a66a4af0f8433627f1b93436de',
                                                     'diff_sha256': 'c98c164be84967e59ac458f61eb46573bc2614347ba245c2e5544ff0b37d5c6a',
                                                     'rationale': 'Only the right point passed to '
                                                                  'coefficient_addition_error loses its '
                                                                  'unary negation. That helper observes this '
                                                                  'operand solely through abs, so every '
                                                                  'admitted finite binary64 value, including '
                                                                  'both signed zeros and normal endpoints, '
                                                                  'supplies identical magnitude bits. Point '
                                                                  'subtraction, inherited errors, outward '
                                                                  'operations, first failure and checked '
                                                                  'output are unchanged; there are no state '
                                                                  'or lifecycle effects. This independently '
                                                                  'reviewed equivalence grants zero '
                                                                  'additional kills.',
                                                     'dependencies': {'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                                      'crates/time-core/src/regression/chart.rs': '0fc742078c64188420acd27e1d52682201e35650d1b8d76e4b150b68660e7332',
                                                                      'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d'}},
                                          'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/automatic.rs',
                                                     'function': {'function_name': 'subtract',
                                                                  'return_type': '-> '
                                                                                 'Result<AutomaticPhysicalPrediction, '
                                                                                 'FixtureChartError>',
                                                                  'span': {'end': {'column': 2, 'line': 372},
                                                                           'start': {'column': 1,
                                                                                     'line': 362}}},
                                                     'genre': 'UnaryOperator',
                                                     'name': 'crates/time-core/src/regression/chart/roundoff/automatic.rs:370:73: '
                                                             'delete - in subtract',
                                                     'package': 'time-core',
                                                     'replacement': '',
                                                     'span': {'end': {'column': 74, 'line': 370},
                                                              'start': {'column': 73, 'line': 370}}},
                                          'diff': '--- '
                                                  'crates/time-core/src/regression/chart/roundoff/automatic.rs\n'
                                                  '+++ delete - in subtract\n'
                                                  '@@ -362,15 +362,15 @@\n'
                                                  ' /// Separately rounded subtraction; its bound uses exact '
                                                  'right-operand negation.\n'
                                                  ' /// # Errors\n'
                                                  ' /// Preserve primitive, outward-bound or '
                                                  'transformed-output failure atomically.\n'
                                                  ' fn subtract(\n'
                                                  '     left: AutomaticPhysicalPrediction,\n'
                                                  '     right: AutomaticPhysicalPrediction,\n'
                                                  ' ) -> Result<AutomaticPhysicalPrediction, '
                                                  'FixtureChartError> {\n'
                                                  '     let point: f64 = value_arithmetic(left.point, '
                                                  'right.point, FixtureChartStep::TrackingPhase)?;\n'
                                                  '-    let error: f64 = '
                                                  'coefficient_addition_error(left.point, left.error, '
                                                  '-right.point, right.error)?;\n'
                                                  '+    let error: f64 = '
                                                  'coefficient_addition_error(left.point, left.error,  /* ~ '
                                                  'changed by cargo-mutants ~ */right.point, right.error)?;\n'
                                                  '     AutomaticPhysicalPrediction::new(point, error)\n'
                                                  ' }\n'
                                                  ' \n'
                                                  ' #[cfg(test)]\n'
                                                  ' #[path = '
                                                  '"../../../../tests/private/automatic_numeric.rs"]\n'
                                                  ' mod tests;\n'},
 'PHASE-STEP-ADAPTIVE-DISJOINT-MANTISSA': {'review': {'source_sha256': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
                                                      'descriptor_sha256': '2132c58e9497679f4d3fca0cfdbc9b38f3cdd5435b64e5025115dd147d79e02d',
                                                      'diff_sha256': 'a243b91fcb97db38fa229832698b71c7095bf764427cee69f0524c3653c99d91',
                                                      'rationale': 'The fraction mask retains bits 0 through '
                                                                   '51; the implicit bit occupies only bit '
                                                                   '52. Disjoint operands have the same OR '
                                                                   'and XOR result for every bit pattern. '
                                                                   'The identical significand feeds the same '
                                                                   'checked exact ceiling, errors and '
                                                                   'outputs. No kill credit.',
                                                      'dependencies': {'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                       'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                       'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'}},
                                           'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs',
                                                      'function': {'function_name': 'adaptive_ceil_nanoseconds',
                                                                   'return_type': '-> Result<u64, '
                                                                                  'FixturePhaseError>',
                                                                   'span': {'end': {'column': 2, 'line': 289},
                                                                            'start': {'column': 1,
                                                                                      'line': 251}}},
                                                      'genre': 'BinaryOperator',
                                                      'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs:263:49: '
                                                              'replace | with ^ in adaptive_ceil_nanoseconds',
                                                      'package': 'time-core',
                                                      'replacement': '^',
                                                      'span': {'end': {'column': 50, 'line': 263},
                                                               'start': {'column': 49, 'line': 263}}},
                                           'diff': '--- '
                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs\n'
                                                   '+++ replace | with ^ in adaptive_ceil_nanoseconds\n'
                                                   '@@ -255,17 +255,17 @@\n'
                                                   ' /// # Errors\n'
                                                   ' /// Reject unsupported seconds, checked integer '
                                                   'overflow or a ceiling above 2^53.\n'
                                                   ' fn adaptive_ceil_nanoseconds(seconds: f64) -> '
                                                   'Result<u64, FixturePhaseError> {\n'
                                                   '     let failure = || '
                                                   'adaptive_error(FixtureAdaptiveHorizonError::DurationConversion);\n'
                                                   '     if !seconds.is_normal() || seconds <= 0.0 {\n'
                                                   '         return Err(failure());\n'
                                                   '     }\n'
                                                   '     let bits = seconds.to_bits();\n'
                                                   '-    let mantissa = (bits & ((1_u64 << 52) - 1)) | '
                                                   '(1_u64 << 52);\n'
                                                   '+    let mantissa = (bits & ((1_u64 << 52) - 1)) ^ /* ~ '
                                                   'changed by cargo-mutants ~ */ (1_u64 << 52);\n'
                                                   '     let exponent = i32::try_from((bits >> 52) & '
                                                   '0x7ff).map_err(|_| failure())? - 1023 - 52;\n'
                                                   '     let numerator = u128::from(mantissa)\n'
                                                   '         .checked_mul(1_000_000_000)\n'
                                                   '         .ok_or_else(failure)?;\n'
                                                   '     let ceiling = if exponent >= 0 {\n'
                                                   '         let shift = u32::try_from(exponent).map_err(|_| '
                                                   'failure())?;\n'
                                                   '         let factor = '
                                                   '1_u128.checked_shl(shift).ok_or_else(failure)?;\n'
                                                   '         '
                                                   'numerator.checked_mul(factor).ok_or_else(failure)?\n'},
 'PHASE-STEP-ADAPTIVE-NORMAL-POSITIVE': {'review': {'source_sha256': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
                                                    'descriptor_sha256': 'f10ebc3cf37f017059af6bd88559bcfe238f3a1dffeaa91ace78213a906b7e76',
                                                    'diff_sha256': '58b683c17c812e023c29f8aedeca1471874da3ded39381d05f22f3b93209dd1b',
                                                    'rationale': 'Unchanged is_normal short-circuits before '
                                                                 'the changed >0 versus >=0 comparison. It '
                                                                 'excludes signed zeros, subnormals, '
                                                                 'infinities and NaNs; positive normals '
                                                                 'satisfy both comparisons and negative '
                                                                 'normals neither. Whole-profile acceptance, '
                                                                 'errors and effects are identical over raw '
                                                                 'fields. No kill credit.',
                                                    'dependencies': {'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                     'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                     'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'}},
                                         'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs',
                                                    'function': {'function_name': 'adaptive_profile_valid',
                                                                 'return_type': '-> bool',
                                                                 'span': {'end': {'column': 2, 'line': 101},
                                                                          'start': {'column': 1,
                                                                                    'line': 92}}},
                                                    'genre': 'BinaryOperator',
                                                    'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs:95:40: '
                                                            'replace > with >= in adaptive_profile_valid',
                                                    'package': 'time-core',
                                                    'replacement': '>=',
                                                    'span': {'end': {'column': 41, 'line': 95},
                                                             'start': {'column': 40, 'line': 95}}},
                                         'diff': '--- '
                                                 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs\n'
                                                 '+++ replace > with >= in adaptive_profile_valid\n'
                                                 '@@ -87,17 +87,17 @@\n'
                                                 '     maximum: ActiveAwakeDurationNs,\n'
                                                 '     /// Finite nonnegative comparison threshold; small '
                                                 'debt is not silently zeroed.\n'
                                                 '     small_debt_threshold: f64,\n'
                                                 ' }\n'
                                                 ' \n'
                                                 ' /// Check the complete immutable profile without reading '
                                                 'clocks or changing inputs.\n'
                                                 ' pub(super) fn adaptive_profile_valid(value: '
                                                 '&FixtureAdaptiveHorizonProfile) -> bool {\n'
                                                 '     value.correction_time_ratio.is_normal()\n'
                                                 '-        && value.correction_time_ratio > 0.0\n'
                                                 '+        && value.correction_time_ratio >= /* ~ changed by '
                                                 'cargo-mutants ~ */ 0.0\n'
                                                 '         && value.minimum.nanoseconds() > 0\n'
                                                 '         && value.minimum.nanoseconds() <= '
                                                 'value.maximum.nanoseconds()\n'
                                                 '         && value.maximum.nanoseconds() <= '
                                                 'ADAPTIVE_MAX_NANOSECONDS\n'
                                                 '         && value.small_debt_threshold.is_finite()\n'
                                                 '         && value.small_debt_threshold >= 0.0\n'
                                                 ' }\n'
                                                 ' \n'
                                                 ' #[derive(Validate)]\n'},
 'PHASE-STEP-ADAPTIVE-UNREACHABLE-CEILING': {'review': {'source_sha256': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
                                                        'descriptor_sha256': '9321330df6f6e0408784bdcac473b384032d38308936c2897c27e64a853752ab',
                                                        'diff_sha256': '733f67c20d871bec3449887a9db532f96cb2242e1cccbc8fe44326b68c111a9a',
                                                        'rationale': 'Changing ceiling>2^53 to >=2^53 '
                                                                     'differs only at exact integer ceiling '
                                                                     '2^53, which no positive binary64 '
                                                                     'seconds input reaches. Consecutive '
                                                                     'seconds encodings 0x41612e0be826d694 '
                                                                     'and 0x41612e0be826d695 have exact '
                                                                     'scaled values 2^53-341223/262144 and '
                                                                     '2^53+588233/1048576; they straddle the '
                                                                     'entire candidate interval. '
                                                                     'Outputs/errors/effects agree. No kill '
                                                                     'credit.',
                                                        'dependencies': {'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                         'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                         'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'}},
                                             'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs',
                                                        'function': {'function_name': 'adaptive_ceil_nanoseconds',
                                                                     'return_type': '-> Result<u64, '
                                                                                    'FixturePhaseError>',
                                                                     'span': {'end': {'column': 2,
                                                                                      'line': 289},
                                                                              'start': {'column': 1,
                                                                                        'line': 251}}},
                                                        'genre': 'BinaryOperator',
                                                        'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs:285:32: '
                                                                'replace > with >= in '
                                                                'adaptive_ceil_nanoseconds',
                                                        'package': 'time-core',
                                                        'replacement': '>=',
                                                        'span': {'end': {'column': 33, 'line': 285},
                                                                 'start': {'column': 32, 'line': 285}}},
                                             'diff': '--- '
                                                     'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs\n'
                                                     '+++ replace > with >= in adaptive_ceil_nanoseconds\n'
                                                     '@@ -277,17 +277,17 @@\n'
                                                     '         } else {\n'
                                                     '             let denominator = '
                                                     '1_u128.checked_shl(shift).ok_or_else(failure)?;\n'
                                                     '             let whole = numerator / denominator;\n'
                                                     '             whole\n'
                                                     '                 .checked_add(u128::from(numerator % '
                                                     'denominator != 0))\n'
                                                     '                 .ok_or_else(failure)?\n'
                                                     '         }\n'
                                                     '     };\n'
                                                     '-    if ceiling == 0 || ceiling > '
                                                     'u128::from(ADAPTIVE_MAX_NANOSECONDS) {\n'
                                                     '+    if ceiling == 0 || ceiling >= /* ~ changed by '
                                                     'cargo-mutants ~ */ '
                                                     'u128::from(ADAPTIVE_MAX_NANOSECONDS) {\n'
                                                     '         return Err(failure());\n'
                                                     '     }\n'
                                                     '     u64::try_from(ceiling).map_err(|_| failure())\n'
                                                     ' }\n'
                                                     ' \n'
                                                     ' /// Construct an exact same-domain duration from a '
                                                     'checked numerical nanosecond count.\n'
                                                     ' /// # Errors\n'
                                                     ' /// Reject zero, unsupported magnitude or '
                                                     'typed-duration construction failure.\n'},
 'PHASE-STEP-ANCHOR-ABS-SIGN': {'review': {'source_sha256': '9bef563fe624d0b43eb8a546a59b1567a40264a36d52c433e35e3117829528f8',
                                           'descriptor_sha256': '634b2295f78ea61d46e336309fd366e8c04bd3bf2e2ecf0f16a5683798ab153e',
                                           'diff_sha256': 'f9da51f1b88bf9967da7d8564972a0791053760d75382a80b56477d11a26d8c5',
                                           'rationale': 'Only the coefficient-bound operand loses unary '
                                                        'negation. The current coefficient_addition_error '
                                                        'immediately takes right.abs(); abs(-x) and abs(x) '
                                                        'have identical bits for every admitted finite x, '
                                                        'including both signed zeros. Earlier effect '
                                                        'admission, actual phase subtraction, zero-effect '
                                                        'shortcut and every later checked bound/output '
                                                        'remain identical. No kill credit.',
                                           'dependencies': {'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                            'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                            'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                            'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                            'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                           'product_dependencies': {'crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs': '81810b88c2e856e8bcd861a53b775deee2d479f7ed494281659ed70dffd536c7'}},
                                'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs',
                                           'function': {'function_name': 'FrequencyAnchor::rebase',
                                                        'return_type': '-> Result<Self, '
                                                                       'FixtureFrequencyNumericError>',
                                                        'span': {'end': {'column': 6, 'line': 987},
                                                                 'start': {'column': 5, 'line': 960}}},
                                           'genre': 'UnaryOperator',
                                           'name': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs:980:64: '
                                                   'delete - in FrequencyAnchor::rebase',
                                           'package': 'time-core',
                                           'replacement': '',
                                           'span': {'end': {'column': 65, 'line': 980},
                                                    'start': {'column': 64, 'line': 980}}},
                                'diff': '--- '
                                        'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs\n'
                                        '+++ delete - in FrequencyAnchor::rebase\n'
                                        '@@ -972,17 +972,17 @@\n'
                                        '             self.phase,\n'
                                        '             effect.phase,\n'
                                        '             ArithmeticOperation::Subtract,\n'
                                        '             FixtureFrequencyNumericStep::AnchorRebase,\n'
                                        '         )?;\n'
                                        '         let error = if effect.phase == 0.0 && effect.error == 0.0 '
                                        '{\n'
                                        '             self.error\n'
                                        '         } else {\n'
                                        '-            coefficient_addition_error(self.phase, self.error, '
                                        '-effect.phase, effect.error)\n'
                                        '+            coefficient_addition_error(self.phase, self.error,  /* '
                                        '~ changed by cargo-mutants ~ */effect.phase, effect.error)\n'
                                        '                 .map_err(|source| '
                                        'FixtureFrequencyNumericError::Bound {\n'
                                        '                     step: '
                                        'FixtureFrequencyNumericStep::AnchorRebase,\n'
                                        '                     source,\n'
                                        '                 })?\n'
                                        '         };\n'
                                        '         Self { phase, error }.admit()\n'
                                        '     }\n'
                                        ' \n'},
 'PHASE-STEP-CLOCK-ORDER-RECHECK': {'review': {'source_sha256': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                               'descriptor_sha256': '77dba4668b71285076e7004e4ff2d5a74e935d9b86f31c84a79bf32024966352',
                                               'diff_sha256': 'a45f4de616991577894aa4ea7587eaa5886a0df62a4995fec0ae34a3db880a47',
                                               'rationale': 'The exact second || changes C||A||B to '
                                                            'C||(A&&B): C is context mismatch, A/B the '
                                                            'backwards-clock predicates. Context mismatch '
                                                            'and both-backwards still reject immediately. A '
                                                            'single backwards clock rejects via checked '
                                                            'duration_since with the same Map error before '
                                                            'numerical checks or witness mutation. '
                                                            'Neither-backwards paths agree. Checked '
                                                            'subtraction is pure and total; allocation, '
                                                            'panic, Drop, state and custody effects do not '
                                                            'differ. Extra bounded local arithmetic changes '
                                                            'no existing worst-case work bound; no timing '
                                                            'equality or kill is claimed.',
                                               'dependencies': {'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                'crates/time-core/src/reference_input/rate_delivery.rs': '517a9d3d91af14eabb02efc1f6621a246447fe8df2b232b6e8e23d746281c407'},
                                               'product_dependencies': {'crates/time-domain/src/lib.rs': 'a379547c310733684b138579e6e5d5e3705251292c2d03e56d26edc23e23efcf'}},
                                    'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                                               'function': {'function_name': 'ControllerClockRelation::observe',
                                                            'return_type': '-> Result<Self, '
                                                                           'FixtureBaselineError>',
                                                            'span': {'end': {'column': 6, 'line': 2413},
                                                                     'start': {'column': 5, 'line': 2377}}},
                                               'genre': 'BinaryOperator',
                                               'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:2388:13: '
                                                       'replace || with && in '
                                                       'ControllerClockRelation::observe',
                                               'package': 'time-core',
                                               'replacement': '&&',
                                               'span': {'end': {'column': 15, 'line': 2388},
                                                        'start': {'column': 13, 'line': 2388}}},
                                    'diff': '--- '
                                            'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                                            '+++ replace || with && in ControllerClockRelation::observe\n'
                                            '@@ -2380,17 +2380,17 @@\n'
                                            '     fn observe(\n'
                                            '         mut self,\n'
                                            '         now: FixturePhaseNow,\n'
                                            '         ratio: f64,\n'
                                            '         error: f64,\n'
                                            '     ) -> Result<Self, FixtureBaselineError> {\n'
                                            '         if now.context != self.reference.context\n'
                                            '             || now.active < self.reference.active\n'
                                            '-            || now.monotonic < self.reference.monotonic\n'
                                            '+            && /* ~ changed by cargo-mutants ~ */ '
                                            'now.monotonic < self.reference.monotonic\n'
                                            '         {\n'
                                            '             return Err(FixtureBaselineError::Map);\n'
                                            '         }\n'
                                            '         let active = now\n'
                                            '             .active\n'
                                            '             .duration_since(self.reference.active)\n'
                                            '             .map_err(|_| FixtureBaselineError::Map)?;\n'
                                            '         let mono = now\n'},
 'PHASE-STEP-DURATION-MIN-EQUALITY': {'review': {'source_sha256': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                 'descriptor_sha256': '3e549db6cddbf9f4a2aad9916d289b42652bbdc85c779b8bef46cf18080711f1',
                                                 'diff_sha256': '03df83e5ed40191199c793f6e7d6ef4b6db89ea1de7f903cec44690ae34641fa',
                                                 'rationale': 'The comparison changes branch only when '
                                                              'nanosecond counts are equal. '
                                                              'ActiveAwakeDurationNs is Copy with one '
                                                              'private u64 field, so either branch yields '
                                                              'the identical complete typed representation. '
                                                              'Requested duration/deadline, checked-add '
                                                              'errors, pending state and later effects '
                                                              'agree. The separate correction_horizon used '
                                                              'for rate arithmetic is unchanged. Zero '
                                                              'additional kills.',
                                                 'dependencies': {'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51'}},
                                      'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                                                 'function': {'function_name': "FixturePhasePlanOwner<'producer, "
                                                                               "'chart>::prepare_phase",
                                                              'return_type': '-> Result<(), '
                                                                             'FixturePhaseError>',
                                                              'span': {'end': {'column': 6, 'line': 1544},
                                                                       'start': {'column': 5, 'line': 1465}}},
                                                 'genre': 'BinaryOperator',
                                                 'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:1515:49: '
                                                         'replace < with <= in '
                                                         "FixturePhasePlanOwner<'producer, "
                                                         "'chart>::prepare_phase",
                                                 'package': 'time-core',
                                                 'replacement': '<=',
                                                 'span': {'end': {'column': 50, 'line': 1515},
                                                          'start': {'column': 49, 'line': 1515}}},
                                      'diff': '--- '
                                              'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                                              "+++ replace < with <= in FixturePhasePlanOwner<'producer, "
                                              "'chart>::prepare_phase\n"
                                              '@@ -1507,17 +1507,17 @@\n'
                                              '         }\n'
                                              '         let correction_horizon: ActiveAwakeDurationNs =\n'
                                              '             match (self.profile.adaptive, '
                                              'obligation.adaptive_area) {\n'
                                              '                 (Some(profile), Some(area)) => '
                                              'area.horizon(profile, requested_debt)?,\n'
                                              '                 (None, None) => remaining,\n'
                                              '                 _ => return '
                                              'Err(FixturePhaseError::ValidationInvariant),\n'
                                              '             };\n'
                                              '         let requested_active_duration: ActiveAwakeDurationNs '
                                              '=\n'
                                              '-            if correction_horizon.nanoseconds() < '
                                              'remaining.nanoseconds() {\n'
                                              '+            if correction_horizon.nanoseconds() <= /* ~ '
                                              'changed by cargo-mutants ~ */ remaining.nanoseconds() {\n'
                                              '                 correction_horizon\n'
                                              '             } else {\n'
                                              '                 remaining\n'
                                              '             };\n'
                                              '         let requested_active_deadline: ActiveAwakeNs = now\n'
                                              '             .active\n'
                                              '             .checked_add(requested_active_duration)\n'
                                              '             .map_err(|_| '
                                              'FixturePhaseError::ClockOverflow)?;\n'},
 'PHASE-STEP-INTERVAL-ZERO-PRODUCT': {'review': {'source_sha256': '9bef563fe624d0b43eb8a546a59b1567a40264a36d52c433e35e3117829528f8',
                                                 'descriptor_sha256': '6106e65c018c06850ad7b2e57d45ccb4caab74f15a792e8d0020e57b2bd5120a',
                                                 'diff_sha256': '90f0a559dc37f069799729ce3c413645631dd0dcf5590fa498dd6912489cf270',
                                                 'rationale': 'For both whole-zero operands the same ZERO '
                                                              'shortcut executes; for neither the same loop '
                                                              'executes. With exactly one whole-zero operand '
                                                              'every endpoint pair meets the unchanged inner '
                                                              'zero OR and returns literal +0 bounds, so '
                                                              'reduction produces canonical ZERO without '
                                                              'products/outward failures. Extra work is '
                                                              'bounded to four pure pairs. No kill credit.',
                                                 'dependencies': {'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                                 'product_dependencies': {'crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs': '81810b88c2e856e8bcd861a53b775deee2d479f7ed494281659ed70dffd536c7'}},
                                      'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs',
                                                 'function': {'function_name': 'Interval::multiply',
                                                              'return_type': '-> Result<Self, '
                                                                             'FixtureFrequencyNumericError>',
                                                              'span': {'end': {'column': 6, 'line': 1576},
                                                                       'start': {'column': 5, 'line': 1543}}},
                                                 'genre': 'BinaryOperator',
                                                 'name': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs:1551:27: '
                                                         'replace || with && in Interval::multiply',
                                                 'package': 'time-core',
                                                 'replacement': '&&',
                                                 'span': {'end': {'column': 29, 'line': 1551},
                                                          'start': {'column': 27, 'line': 1551}}},
                                      'diff': '--- '
                                              'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs\n'
                                              '+++ replace || with && in Interval::multiply\n'
                                              '@@ -1543,17 +1543,17 @@\n'
                                              '     /// Multiply four endpoint pairs in fixed scalar work; '
                                              'exact zero stays zero.\n'
                                              '     /// # Errors\n'
                                              '     /// Refuse nonfinite products or unrepresentable outward '
                                              'endpoints.\n'
                                              '     fn multiply(\n'
                                              '         self,\n'
                                              '         other: Self,\n'
                                              '         step: FixtureFrequencyNumericStep,\n'
                                              '     ) -> Result<Self, FixtureFrequencyNumericError> {\n'
                                              '-        if self.is_zero() || other.is_zero() {\n'
                                              '+        if self.is_zero() && /* ~ changed by cargo-mutants ~ '
                                              '*/ other.is_zero() {\n'
                                              '             return Ok(Self::ZERO);\n'
                                              '         }\n'
                                              '         let pairs = [\n'
                                              '             (self.low, other.low),\n'
                                              '             (self.low, other.high),\n'
                                              '             (self.high, other.low),\n'
                                              '             (self.high, other.high),\n'
                                              '         ];\n'},
 'PHASE-STEP-ISSUED-NEGATIVE-DIRECTION': {'review': {'source_sha256': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                     'descriptor_sha256': 'ef2fda9d22a46aaed2b1376c319274738af013bd622516db4bfe54aaf2a5ff4d',
                                                     'diff_sha256': '883b355aaf9ec7d4818f6c67f179b9b933a10947f291ccdf806b10c179cd1481',
                                                     'rationale': 'Mandatory shared request admission '
                                                                  'requires abs(requested)>error>=0 for '
                                                                  'Chart and Intent construction, excluding '
                                                                  'both signed zeros. Requested <0 and <=0 '
                                                                  'therefore agree for every admitted '
                                                                  'StepIssued. Actual achieved-step '
                                                                  'predicates, earlier refusal priority and '
                                                                  'every later recorded effect remain '
                                                                  'unchanged. This approval covers only the '
                                                                  'requested-debt operand. Zero additional '
                                                                  'kills.',
                                                     'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                      'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                                      'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                      'crates/time-core/src/regression/chart/roundoff/phase_plan.rs': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa'}},
                                          'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs',
                                                     'function': {'function_name': 'operation_refusal',
                                                                  'return_type': '-> '
                                                                                 'Option<FixtureStepError>',
                                                                  'span': {'end': {'column': 2, 'line': 755},
                                                                           'start': {'column': 1,
                                                                                     'line': 709}}},
                                                     'genre': 'BinaryOperator',
                                                     'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs:731:38: '
                                                             'replace < with <= in operation_refusal',
                                                     'package': 'time-core',
                                                     'replacement': '<=',
                                                     'span': {'end': {'column': 39, 'line': 731},
                                                              'start': {'column': 38, 'line': 731}}},
                                          'diff': '--- '
                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs\n'
                                                  '+++ replace < with <= in operation_refusal\n'
                                                  '@@ -723,17 +723,17 @@\n'
                                                  '     }\n'
                                                  '     if receipt.achieved.abs() > issued.limits.maximum\n'
                                                  '         || receipt.achieved.abs() > '
                                                  'owner.profile.phase_cap\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Magnitude);\n'
                                                  '     }\n'
                                                  '     if '
                                                  '!issued.limits.directions.permits(receipt.achieved)\n'
                                                  '         || (issued.requested.point() > 0.0 && '
                                                  'receipt.achieved < 0.0)\n'
                                                  '-        || (issued.requested.point() < 0.0 && '
                                                  'receipt.achieved > 0.0)\n'
                                                  '+        || (issued.requested.point() <= /* ~ changed by '
                                                  'cargo-mutants ~ */ 0.0 && receipt.achieved > 0.0)\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Direction);\n'
                                                  '     }\n'
                                                  '     if let Ok(next) = debt {\n'
                                                  '         if (issued.requested.point() > 0.0 && '
                                                  'next.point() < 0.0)\n'
                                                  '             || (issued.requested.point() < 0.0 && '
                                                  'next.point() > 0.0)\n'
                                                  '         {\n'
                                                  '             return '
                                                  'Some(phase_error(FixturePhaseError::DeliveredOvershoot));\n'},
 'PHASE-STEP-ISSUED-NEGATIVE-OVERSHOOT': {'review': {'source_sha256': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                     'descriptor_sha256': '56ff81b0519eebce56df304952508d9cd3693282a57bf1a661942cae2c95840f',
                                                     'diff_sha256': '9624cd4051f10b459c53b71f1acbc509114fdf84b438696b5d75335a8422509b',
                                                     'rationale': 'Mandatory shared request admission '
                                                                  'excludes both signed-zero requested debts '
                                                                  'for Chart and Intent roles. Requested <0 '
                                                                  'and <=0 agree for every admitted '
                                                                  'StepIssued, independently of supplied Ok '
                                                                  'next-debt sign or Err debt result. Actual '
                                                                  'next-debt comparison, '
                                                                  'envelope/authority/deadline checks and '
                                                                  'all recorded effects remain unchanged. '
                                                                  'Zero additional kills.',
                                                     'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                      'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                                      'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                      'crates/time-core/src/regression/chart/roundoff/phase_plan.rs': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa'}},
                                          'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs',
                                                     'function': {'function_name': 'operation_refusal',
                                                                  'return_type': '-> '
                                                                                 'Option<FixtureStepError>',
                                                                  'span': {'end': {'column': 2, 'line': 755},
                                                                           'start': {'column': 1,
                                                                                     'line': 709}}},
                                                     'genre': 'BinaryOperator',
                                                     'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs:737:42: '
                                                             'replace < with <= in operation_refusal',
                                                     'package': 'time-core',
                                                     'replacement': '<=',
                                                     'span': {'end': {'column': 43, 'line': 737},
                                                              'start': {'column': 42, 'line': 737}}},
                                          'diff': '--- '
                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs\n'
                                                  '+++ replace < with <= in operation_refusal\n'
                                                  '@@ -729,17 +729,17 @@\n'
                                                  '     if '
                                                  '!issued.limits.directions.permits(receipt.achieved)\n'
                                                  '         || (issued.requested.point() > 0.0 && '
                                                  'receipt.achieved < 0.0)\n'
                                                  '         || (issued.requested.point() < 0.0 && '
                                                  'receipt.achieved > 0.0)\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Direction);\n'
                                                  '     }\n'
                                                  '     if let Ok(next) = debt {\n'
                                                  '         if (issued.requested.point() > 0.0 && '
                                                  'next.point() < 0.0)\n'
                                                  '-            || (issued.requested.point() < 0.0 && '
                                                  'next.point() > 0.0)\n'
                                                  '+            || (issued.requested.point() <= /* ~ changed '
                                                  'by cargo-mutants ~ */ 0.0 && next.point() > 0.0)\n'
                                                  '         {\n'
                                                  '             return '
                                                  'Some(phase_error(FixturePhaseError::DeliveredOvershoot));\n'
                                                  '         }\n'
                                                  '         if next.point().abs() > owner.profile.phase_cap '
                                                  '{\n'
                                                  '             return '
                                                  'Some(phase_error(FixturePhaseError::PhaseEnvelope));\n'
                                                  '         }\n'
                                                  '     }\n'
                                                  '     if let Some(reason) = owner.authority {\n'},
 'PHASE-STEP-ISSUED-POSITIVE-DIRECTION': {'review': {'source_sha256': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                     'descriptor_sha256': '86932744c3181cd0b61e6db350ebc8153afab283db3c3a1865c8522399d747d9',
                                                     'diff_sha256': 'f71af9e551a216296fd593af97b4b00182e7c4c9c6a4ab28908f083346351c19',
                                                     'rationale': 'Mandatory shared prepare_step '
                                                                  'construction requires '
                                                                  'abs(requested)>error>=0 in both manual '
                                                                  'Chart and automatic Intent roles. Neither '
                                                                  'signed zero is admitted to immutable '
                                                                  'issued debt, so requested >0 and >=0 '
                                                                  'agree over operation_refusal full '
                                                                  'admitted domain. Actual achieved-step '
                                                                  'predicates, short-circuit order, refusal '
                                                                  'priority and all '
                                                                  'historical/cursor/chart/frequency/retirement '
                                                                  'effects are unchanged. Zero additional '
                                                                  'kills.',
                                                     'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                      'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                                      'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                      'crates/time-core/src/regression/chart/roundoff/phase_plan.rs': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa'}},
                                          'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs',
                                                     'function': {'function_name': 'operation_refusal',
                                                                  'return_type': '-> '
                                                                                 'Option<FixtureStepError>',
                                                                  'span': {'end': {'column': 2, 'line': 755},
                                                                           'start': {'column': 1,
                                                                                     'line': 709}}},
                                                     'genre': 'BinaryOperator',
                                                     'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs:730:38: '
                                                             'replace > with >= in operation_refusal',
                                                     'package': 'time-core',
                                                     'replacement': '>=',
                                                     'span': {'end': {'column': 39, 'line': 730},
                                                              'start': {'column': 38, 'line': 730}}},
                                          'diff': '--- '
                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs\n'
                                                  '+++ replace > with >= in operation_refusal\n'
                                                  '@@ -722,17 +722,17 @@\n'
                                                  '         return '
                                                  'Some(phase_error(FixturePhaseError::DeliveredOutOfEnvelope));\n'
                                                  '     }\n'
                                                  '     if receipt.achieved.abs() > issued.limits.maximum\n'
                                                  '         || receipt.achieved.abs() > '
                                                  'owner.profile.phase_cap\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Magnitude);\n'
                                                  '     }\n'
                                                  '     if '
                                                  '!issued.limits.directions.permits(receipt.achieved)\n'
                                                  '-        || (issued.requested.point() > 0.0 && '
                                                  'receipt.achieved < 0.0)\n'
                                                  '+        || (issued.requested.point() >= /* ~ changed by '
                                                  'cargo-mutants ~ */ 0.0 && receipt.achieved < 0.0)\n'
                                                  '         || (issued.requested.point() < 0.0 && '
                                                  'receipt.achieved > 0.0)\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Direction);\n'
                                                  '     }\n'
                                                  '     if let Ok(next) = debt {\n'
                                                  '         if (issued.requested.point() > 0.0 && '
                                                  'next.point() < 0.0)\n'
                                                  '             || (issued.requested.point() < 0.0 && '
                                                  'next.point() > 0.0)\n'
                                                  '         {\n'},
 'PHASE-STEP-ISSUED-POSITIVE-OVERSHOOT': {'review': {'source_sha256': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                     'descriptor_sha256': '328c4ba5ed13f87ad15471ea38deb58df41f3ff594f4eefa4a76978182df0b4d',
                                                     'diff_sha256': '0db3df2c4b83df71bd3d89123dc1d9684383ed529efb7aba17382d961348ea62',
                                                     'rationale': 'Shared mandatory issuance excludes both '
                                                                  'signed-zero requested debts in manual '
                                                                  'Chart and automatic Intent roles. '
                                                                  'Requested >0 and >=0 therefore agree in '
                                                                  'every Ok(next-debt) branch; Err debt '
                                                                  'behavior is identical. No association '
                                                                  'between supplied next debt and request is '
                                                                  'assumed. Actual next-debt predicate, '
                                                                  'refusal priority and '
                                                                  'historical/cursor/chart/frequency/retirement '
                                                                  'effects remain unchanged. Zero additional '
                                                                  'kills.',
                                                     'dependencies': {'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                      'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                                      'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                      'crates/time-core/src/regression/chart/roundoff/phase_plan.rs': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa'}},
                                          'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs',
                                                     'function': {'function_name': 'operation_refusal',
                                                                  'return_type': '-> '
                                                                                 'Option<FixtureStepError>',
                                                                  'span': {'end': {'column': 2, 'line': 755},
                                                                           'start': {'column': 1,
                                                                                     'line': 709}}},
                                                     'genre': 'BinaryOperator',
                                                     'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs:736:38: '
                                                             'replace > with >= in operation_refusal',
                                                     'package': 'time-core',
                                                     'replacement': '>=',
                                                     'span': {'end': {'column': 39, 'line': 736},
                                                              'start': {'column': 38, 'line': 736}}},
                                          'diff': '--- '
                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs\n'
                                                  '+++ replace > with >= in operation_refusal\n'
                                                  '@@ -728,17 +728,17 @@\n'
                                                  '     }\n'
                                                  '     if '
                                                  '!issued.limits.directions.permits(receipt.achieved)\n'
                                                  '         || (issued.requested.point() > 0.0 && '
                                                  'receipt.achieved < 0.0)\n'
                                                  '         || (issued.requested.point() < 0.0 && '
                                                  'receipt.achieved > 0.0)\n'
                                                  '     {\n'
                                                  '         return Some(FixtureStepError::Direction);\n'
                                                  '     }\n'
                                                  '     if let Ok(next) = debt {\n'
                                                  '-        if (issued.requested.point() > 0.0 && '
                                                  'next.point() < 0.0)\n'
                                                  '+        if (issued.requested.point() >= /* ~ changed by '
                                                  'cargo-mutants ~ */ 0.0 && next.point() < 0.0)\n'
                                                  '             || (issued.requested.point() < 0.0 && '
                                                  'next.point() > 0.0)\n'
                                                  '         {\n'
                                                  '             return '
                                                  'Some(phase_error(FixturePhaseError::DeliveredOvershoot));\n'
                                                  '         }\n'
                                                  '         if next.point().abs() > owner.profile.phase_cap '
                                                  '{\n'
                                                  '             return '
                                                  'Some(phase_error(FixturePhaseError::PhaseEnvelope));\n'
                                                  '         }\n'
                                                  '     }\n'},
 'PHASE-STEP-NEGATIVE-CLAMP-EQUALITY': {'review': {'source_sha256': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa',
                                                   'descriptor_sha256': 'b35d35a1699ad4159b786de410c93451d18fde02a432598e54e5302b0bb3341d',
                                                   'diff_sha256': '9022bbe01bc699651bb0cebbaf4371fe16a27283020e331a15c2cccaee087727',
                                                   'rationale': 'The sole changed case is quotient exactly '
                                                                'equal to negative transient cap. Positive '
                                                                'finite normal cap admission makes its '
                                                                'negation finite, nonzero and uniquely '
                                                                'encoded; quotient then has identical '
                                                                'negative-cap bits. Selecting bound or '
                                                                'quotient yields identical subsequent '
                                                                'requests, bounds, errors and effects. No '
                                                                'kill credit.',
                                                   'dependencies': {'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                    'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                                    'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                                   'product_dependencies': {'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3'}},
                                        'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs',
                                                   'function': {'function_name': 'PhaseDebt::proposal',
                                                                'return_type': '-> Result<PhaseRates, '
                                                                               'FixturePhaseNumericError>',
                                                                'span': {'end': {'column': 6, 'line': 574},
                                                                         'start': {'column': 5,
                                                                                   'line': 492}}},
                                                   'genre': 'BinaryOperator',
                                                   'name': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs:542:28: '
                                                           'replace < with <= in PhaseDebt::proposal',
                                                   'package': 'time-core',
                                                   'replacement': '<=',
                                                   'span': {'end': {'column': 29, 'line': 542},
                                                            'start': {'column': 28, 'line': 542}}},
                                        'diff': '--- '
                                                'crates/time-core/src/regression/chart/roundoff/phase_plan.rs\n'
                                                '+++ replace < with <= in PhaseDebt::proposal\n'
                                                '@@ -534,17 +534,17 @@\n'
                                                '         let quotient = point(\n'
                                                '             self.point,\n'
                                                '             seconds,\n'
                                                '             ArithmeticOperation::Divide,\n'
                                                '             FixturePhaseNumericStep::TransientDivide,\n'
                                                '         )?;\n'
                                                '         let transient = if quotient > inputs.transient_cap '
                                                '{\n'
                                                '             inputs.transient_cap\n'
                                                '-        } else if quotient < -inputs.transient_cap {\n'
                                                '+        } else if quotient <= /* ~ changed by '
                                                'cargo-mutants ~ */ -inputs.transient_cap {\n'
                                                '             -inputs.transient_cap\n'
                                                '         } else {\n'
                                                '             quotient\n'
                                                '         };\n'
                                                '         let aggregate = point(\n'
                                                '             inputs.baseline,\n'
                                                '             transient,\n'
                                                '             ArithmeticOperation::Add,\n'},
 'PHASE-STEP-POSITIVE-CLAMP-EQUALITY': {'review': {'source_sha256': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa',
                                                   'descriptor_sha256': '3ebd35ff816bacbc5278918f914421734ed5760dfe3129b09b82056171d66c82',
                                                   'diff_sha256': 'b4316387f62aa48bcad8dbbfefa544ebf5c48a111cfb7d5593de82fddc8a1b77',
                                                   'rationale': 'The sole changed case is quotient exactly '
                                                                'equal to the positive normal transient cap. '
                                                                'A positive finite nonzero binary64 has one '
                                                                'encoding per value, so selecting the cap '
                                                                'instead of the equal quotient returns '
                                                                'identical bits. Negative-branch order, '
                                                                'aggregate/error arithmetic, output '
                                                                'admission and effects agree. No kill '
                                                                'credit.',
                                                   'dependencies': {'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                    'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                                    'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs': 'e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                                   'product_dependencies': {'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3'}},
                                        'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs',
                                                   'function': {'function_name': 'PhaseDebt::proposal',
                                                                'return_type': '-> Result<PhaseRates, '
                                                                               'FixturePhaseNumericError>',
                                                                'span': {'end': {'column': 6, 'line': 574},
                                                                         'start': {'column': 5,
                                                                                   'line': 492}}},
                                                   'genre': 'BinaryOperator',
                                                   'name': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs:540:37: '
                                                           'replace > with >= in PhaseDebt::proposal',
                                                   'package': 'time-core',
                                                   'replacement': '>=',
                                                   'span': {'end': {'column': 38, 'line': 540},
                                                            'start': {'column': 37, 'line': 540}}},
                                        'diff': '--- '
                                                'crates/time-core/src/regression/chart/roundoff/phase_plan.rs\n'
                                                '+++ replace > with >= in PhaseDebt::proposal\n'
                                                '@@ -532,17 +532,17 @@\n'
                                                '         let (seconds, time_error) =\n'
                                                '             duration_seconds(inputs.remaining, '
                                                'FixturePhaseNumericStep::RemainingSeconds)?;\n'
                                                '         let quotient = point(\n'
                                                '             self.point,\n'
                                                '             seconds,\n'
                                                '             ArithmeticOperation::Divide,\n'
                                                '             FixturePhaseNumericStep::TransientDivide,\n'
                                                '         )?;\n'
                                                '-        let transient = if quotient > inputs.transient_cap '
                                                '{\n'
                                                '+        let transient = if quotient >= /* ~ changed by '
                                                'cargo-mutants ~ */ inputs.transient_cap {\n'
                                                '             inputs.transient_cap\n'
                                                '         } else if quotient < -inputs.transient_cap {\n'
                                                '             -inputs.transient_cap\n'
                                                '         } else {\n'
                                                '             quotient\n'
                                                '         };\n'
                                                '         let aggregate = point(\n'
                                                '             inputs.baseline,\n'},
 'PHASE-STEP-PROFILE-NORMAL-POSITIVE': {'review': {'source_sha256': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                   'descriptor_sha256': '001ff9e7e5bea76162d13522c23313a02c3b3e65997b53e43e5bb612500f5050',
                                                   'diff_sha256': 'c5b0725093fc29c7768717d03cd1451b348915b549b3318562d1f953a44d2a49',
                                                   'rationale': 'Only the normal-cap predicate changes from '
                                                                '>0 to >=0. The unchanged preceding '
                                                                'is_normal rejects both signed zeros, '
                                                                'subnormals, infinities and every NaN. '
                                                                'Positive and negative normals therefore '
                                                                'have identical predicates. Array '
                                                                'iteration/short-circuit order, later '
                                                                'adaptive/automatic callbacks, complete '
                                                                'profile admission, errors and effects agree '
                                                                'for every raw f64 cap input. Zero '
                                                                'additional kills.',
                                                   'dependencies': {}},
                                        'mutant': {'file': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs',
                                                   'function': {'function_name': 'profile_valid',
                                                                'return_type': '-> bool',
                                                                'span': {'end': {'column': 2, 'line': 245},
                                                                         'start': {'column': 1,
                                                                                   'line': 232}}},
                                                   'genre': 'BinaryOperator',
                                                   'name': 'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs:239:42: '
                                                           'replace > with >= in profile_valid',
                                                   'package': 'time-core',
                                                   'replacement': '>=',
                                                   'span': {'end': {'column': 43, 'line': 239},
                                                            'start': {'column': 42, 'line': 239}}},
                                        'diff': '--- '
                                                'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs\n'
                                                '+++ replace > with >= in profile_valid\n'
                                                '@@ -231,17 +231,17 @@\n'
                                                ' \n'
                                                ' /// Check the explicit positive finite profile without '
                                                'mutation.\n'
                                                ' fn profile_valid(value: &FixturePhaseProfile) -> bool {\n'
                                                '     value.active_horizon.nanoseconds() > 0\n'
                                                '         && value.active_horizon.nanoseconds() <= (1_u64 << '
                                                '53)\n'
                                                '         && value.monotonic_horizon.nanoseconds() > 0\n'
                                                '         && [value.phase_cap, value.transient_cap, '
                                                'value.aggregate_cap]\n'
                                                '             .iter()\n'
                                                '-            .all(|v| v.is_normal() && *v > 0.0)\n'
                                                '+            .all(|v| v.is_normal() && *v >= /* ~ changed '
                                                'by cargo-mutants ~ */ 0.0)\n'
                                                '         && '
                                                'value.adaptive.as_ref().is_none_or(adaptive_profile_valid)\n'
                                                '         && value\n'
                                                '             .automatic\n'
                                                '             .as_ref()\n'
                                                '             .is_none_or(automatic::profile_valid)\n'
                                                ' }\n'
                                                ' \n'
                                                ' #[derive(Validate)]\n'},
 'PHASE-STEP-RATIO-DISJOINT-MANTISSA': {'review': {'source_sha256': '9bef563fe624d0b43eb8a546a59b1567a40264a36d52c433e35e3117829528f8',
                                                   'descriptor_sha256': 'd24adef8c140cfd9028206826b5de03b233d89f25b4ed14226ce1b8656254eb1',
                                                   'diff_sha256': '495bc95d223b820a34419970964795ad46778dcf0ef5a2f1214afd2687be5f50',
                                                   'rationale': 'Hidden bit52 and the masked low52fraction '
                                                                'bits are disjoint, so OR and XOR yield '
                                                                'identical significands. The signed-zero '
                                                                'shortcut, checked product, exponent, later '
                                                                'exact comparisons, errors and effects are '
                                                                'unchanged. No kill credit.',
                                                   'dependencies': {'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                    'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                    'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                                   'product_dependencies': {'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3'}},
                                        'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs',
                                                   'function': {'function_name': 'ClockSpanTerm::scaled',
                                                                'return_type': '-> Result<Self, '
                                                                               'FixtureFrequencyNumericError>',
                                                                'span': {'end': {'column': 6, 'line': 2157},
                                                                         'start': {'column': 5,
                                                                                   'line': 2138}}},
                                                   'genre': 'BinaryOperator',
                                                   'name': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs:2148:27: '
                                                           'replace | with ^ in ClockSpanTerm::scaled',
                                                   'package': 'time-core',
                                                   'replacement': '^',
                                                   'span': {'end': {'column': 28, 'line': 2148},
                                                            'start': {'column': 27, 'line': 2148}}},
                                        'diff': '--- '
                                                'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs\n'
                                                '+++ replace | with ^ in ClockSpanTerm::scaled\n'
                                                '@@ -2140,17 +2140,17 @@\n'
                                                '     /// Refuse integer overflow. An admitted span yields '
                                                'at most 106 bits.\n'
                                                '     fn scaled(coefficient: f64, span: u64) -> Result<Self, '
                                                'FixtureFrequencyNumericError> {\n'
                                                '         let bits: u64 = coefficient.to_bits();\n'
                                                '         let field: u16 = u16::try_from((bits >> 52) & '
                                                '0x7ff)\n'
                                                '             .map_err(|_| '
                                                'FixtureFrequencyNumericError::ValidationInvariant)?;\n'
                                                '         let significand: u64 = if coefficient == 0.0 {\n'
                                                '             0\n'
                                                '         } else {\n'
                                                '-            (1_u64 << 52) | (bits & ((1_u64 << 52) - 1))\n'
                                                '+            (1_u64 << 52) ^ /* ~ changed by cargo-mutants '
                                                '~ */ (bits & ((1_u64 << 52) - 1))\n'
                                                '         };\n'
                                                '         let product: u128 = u128::from(significand)\n'
                                                '             .checked_mul(u128::from(span))\n'
                                                '             '
                                                '.ok_or(FixtureFrequencyNumericError::ValidationInvariant)?;\n'
                                                '         Ok(Self {\n'
                                                '             significand: product,\n'
                                                '             exponent: i64::from(field) - 1075,\n'
                                                '         })\n'},
 'PHASE-STEP-RATIO-OUTWARD-REFUSAL': {'review': {'source_sha256': '9bef563fe624d0b43eb8a546a59b1567a40264a36d52c433e35e3117829528f8',
                                                 'descriptor_sha256': 'b4f47463371ca09ec15c0749bc83074f75f46255c03b2ed7c2a7ca0956be2630',
                                                 'diff_sha256': '1d545d627739b93ea4957178d4712acc933673e916126a62dbbce5143793e731',
                                                 'rationale': 'The weakened outer refusal cannot accept a '
                                                              'bad span: unchanged exact endpoint '
                                                              'inequalities reject every observation outside '
                                                              'the conservative outward range with the same '
                                                              'ActiveRatioMismatch. Exact terms are at '
                                                              'most106bits; nearby alignment needs at '
                                                              'most107bits, so extra exact work cannot '
                                                              'introduce a new error. Signed-zero/zero-span, '
                                                              'raw admission, representability, outputs and '
                                                              'effects agree. No kill credit.',
                                                 'dependencies': {'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                  'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                  'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'},
                                                 'product_dependencies': {'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3'}},
                                      'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs',
                                                 'function': {'function_name': 'check_active_ratio_span',
                                                              'return_type': '-> Result<(), '
                                                                             'FixtureFrequencyNumericError>',
                                                              'span': {'end': {'column': 2, 'line': 2262},
                                                                       'start': {'column': 1, 'line': 2220}}},
                                                 'genre': 'BinaryOperator',
                                                 'name': 'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs:2247:27: '
                                                         'replace || with && in check_active_ratio_span',
                                                 'package': 'time-core',
                                                 'replacement': '&&',
                                                 'span': {'end': {'column': 29, 'line': 2247},
                                                          'start': {'column': 27, 'line': 2247}}},
                                      'diff': '--- '
                                              'crates/time-core/src/regression/chart/roundoff/frequency_prior.rs\n'
                                              '+++ replace || with && in check_active_ratio_span\n'
                                              '@@ -2239,17 +2239,17 @@\n'
                                              '     let active: f64 = integer_to_f64(active_ns, '
                                              'NormalizationComponent::Time)\n'
                                              '         .map_err(|source| '
                                              'FixtureFrequencyNumericError::Duration { source })?;\n'
                                              '     let mono: f64 = integer_to_f64(mono_ns, '
                                              'NormalizationComponent::Time)\n'
                                              '         .map_err(|source| '
                                              'FixtureFrequencyNumericError::Duration { source })?;\n'
                                              '     // Preserve the existing representability check and '
                                              'cheap outer refusal.\n'
                                              '     let step: FixtureFrequencyNumericStep = '
                                              'FixtureFrequencyNumericStep::ActiveRatioSpan;\n'
                                              '     let range: Interval =\n'
                                              '         Interval::around(ratio, error, '
                                              'step)?.multiply(Interval::point(mono), step)?;\n'
                                              '-    if active < range.low || active > range.high {\n'
                                              '+    if active < range.low && /* ~ changed by cargo-mutants ~ '
                                              '*/ active > range.high {\n'
                                              '         return '
                                              'Err(FixtureFrequencyNumericError::ActiveRatioMismatch);\n'
                                              '     }\n'
                                              '     // Test both exact endpoints without rounding a quotient '
                                              'or aligning\n'
                                              '     // terms that can be more than a thousand binary places '
                                              'apart.\n'
                                              '     let observed: ClockSpanTerm = ClockSpanTerm {\n'
                                              '         significand: u128::from(active_ns),\n'
                                              '         exponent: 0,\n'
                                              '     };\n'},
 'PHASE-STEP-SETTLED-BOUND-ABS-SIGN': {'review': {'source_sha256': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa',
                                                  'descriptor_sha256': '379bb7b89dfeaa6c1fb8c453666ea0e38a122921aed042d041b29c3c62983ab7',
                                                  'diff_sha256': '648f83827ac43af39c81384d82eb81bf43381453c5f7580f529752f127b5888a',
                                                  'rationale': 'The mutation changes only the sign of total '
                                                               'passed to the addition-error bound. Current '
                                                               'parent coefficient_addition_error first '
                                                               'takes its magnitude, so bound operands and '
                                                               'bits are identical. Actual RN aggregate/base '
                                                               'products, debt subtraction/addition, ordered '
                                                               'failures and final checked debt are '
                                                               'untouched, including manual chart and '
                                                               'automatic intent callers. No kill credit.',
                                                  'dependencies': {'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                                   'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                   'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694'},
                                                  'product_dependencies': {'crates/time-core/src/regression/normalization.rs': 'c1d23a6add923bb588bd6b9949f8151d3e7bd22b6c15f3c2123cb5056327ecc3'}},
                                       'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs',
                                                  'function': {'function_name': 'PhaseDebt::settled',
                                                               'return_type': '-> Result<Self, '
                                                                              'FixturePhaseNumericError>',
                                                               'span': {'end': {'column': 6, 'line': 460},
                                                                        'start': {'column': 5, 'line': 392}}},
                                                  'genre': 'UnaryOperator',
                                                  'name': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs:448:13: '
                                                          'delete - in PhaseDebt::settled',
                                                  'package': 'time-core',
                                                  'replacement': '',
                                                  'span': {'end': {'column': 14, 'line': 448},
                                                           'start': {'column': 13, 'line': 448}}},
                                       'diff': '--- '
                                               'crates/time-core/src/regression/chart/roundoff/phase_plan.rs\n'
                                               '+++ delete - in PhaseDebt::settled\n'
                                               '@@ -440,17 +440,17 @@\n'
                                               '             ArithmeticOperation::Add,\n'
                                               '             FixturePhaseNumericStep::DebtAdd,\n'
                                               '         )?;\n'
                                               '         let total_error = delivery_error(inputs.aggregate, '
                                               'seconds, time_error)?;\n'
                                               '         let base_error = delivery_error(inputs.baseline, '
                                               'seconds, time_error)?;\n'
                                               '         let reduced_error = addition_error(\n'
                                               '             self.point,\n'
                                               '             self.error,\n'
                                               '-            -total,\n'
                                               '+             /* ~ changed by cargo-mutants ~ */total,\n'
                                               '             total_error,\n'
                                               '             FixturePhaseNumericStep::DebtBound,\n'
                                               '         )?;\n'
                                               '         let error = addition_error(\n'
                                               '             reduced,\n'
                                               '             reduced_error,\n'
                                               '             base,\n'
                                               '             base_error,\n'},
 'PHASE-STEP-STEPPED-BOUND-ABS-SIGN': {'review': {'source_sha256': '74ec64ca5a5a285bc8f7d09ea91b163d5b85899891d3839f5ea0be0b20c502fa',
                                                  'descriptor_sha256': 'dfa1c50fefc6dd4142450da79f8ff811cb6a0aacef86008fcff8b4d574109086',
                                                  'diff_sha256': 'ac303c1213ac818a23b82e860bfb79f740cf77978cd5c7a765b6f18955ec102b',
                                                  'rationale': 'Only unary sign in the bound-helper operand '
                                                               'changes. The actual step subtraction and '
                                                               'admission remain unchanged; current '
                                                               'coefficient_addition_error immediately takes '
                                                               'abs, so both signs give identical bounds, '
                                                               'errors and checked debt bits over the full '
                                                               'method domain. Manual and automatic intent '
                                                               'callers agree. No kill credit.',
                                                  'dependencies': {'crates/time-core/src/regression/chart/roundoff.rs': 'ed13456f7b0573cc54c55a12fcc17ebafdb65cb0ea976a93c5de5890ad79d3cc',
                                                                   'crates/time-core/src/regression.rs': '79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d',
                                                                   'crates/time-domain/src/clock.rs': 'beca67da84fc7a4717dd6f35325ec1308d4a7e5b6c2ad30dfc65392f94bbde51',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan.rs': '06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan/step.rs': '48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694',
                                                                   'crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs': '541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf'}},
                                       'mutant': {'file': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs',
                                                  'function': {'function_name': 'PhaseDebt::stepped',
                                                               'return_type': '-> Result<Self, '
                                                                              'FixturePhaseNumericError>',
                                                               'span': {'end': {'column': 6, 'line': 490},
                                                                        'start': {'column': 5, 'line': 462}}},
                                                  'genre': 'UnaryOperator',
                                                  'name': 'crates/time-core/src/regression/chart/roundoff/phase_plan.rs:485:13: '
                                                          'delete - in PhaseDebt::stepped',
                                                  'package': 'time-core',
                                                  'replacement': '',
                                                  'span': {'end': {'column': 14, 'line': 485},
                                                           'start': {'column': 13, 'line': 485}}},
                                       'diff': '--- '
                                               'crates/time-core/src/regression/chart/roundoff/phase_plan.rs\n'
                                               '+++ delete - in PhaseDebt::stepped\n'
                                               '@@ -477,17 +477,17 @@\n'
                                               '             self.point,\n'
                                               '             raw.value,\n'
                                               '             ArithmeticOperation::Subtract,\n'
                                               '             FixturePhaseNumericStep::StepSubtract,\n'
                                               '         )?;\n'
                                               '         let error = addition_error(\n'
                                               '             self.point,\n'
                                               '             self.error,\n'
                                               '-            -raw.value,\n'
                                               '+             /* ~ changed by cargo-mutants ~ */raw.value,\n'
                                               '             0.0,\n'
                                               '             FixturePhaseNumericStep::DebtBound,\n'
                                               '         )?;\n'
                                               '         Self::new(result, error)\n'
                                               '     }\n'
                                               ' \n'
                                               '     /// Request a capped transient over exact remaining '
                                               'active nanoseconds.\n'
                                               '     ///\n'}}


class CurrentNineEquivalenceAdmissionTests(unittest.TestCase):
    """Exact source/proof/diff admission; synthetic receipts give no campaign credit."""

    def setUp(self) -> None:
        temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root: Path = Path(temporary.name)
        self.common: ModuleType = MODULE.COMMON
        self.specimens: dict[str, dict] = copy.deepcopy(_CURRENT_NINE_EQUIVALENCE_SPECIMENS)
        self.assertEqual(set(self.specimens), _CURRENT_NINE_EXPECTED_IDS)
        self.reviews: dict[str, dict] = {identifier: item["review"]
                                        for identifier, item in self.specimens.items()}
        self.product_names: set[str] = set(dict(OWNERS).values())
        self.product_only_names: set[str] = set()
        self.review_names: set[str] = set()
        identifier: str
        item: dict
        for identifier, item in self.specimens.items():
            review: dict = item["review"]
            self.review_names.update({item["mutant"]["file"], *review["dependencies"]})
            self.product_only_names.update(review.get("product_dependencies", {}))
        self.review_names.update(self.product_only_names)
        self.product_names.update(self.review_names)
        name: str
        for name in self.product_names:
            path: Path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(equivalence_source_bytes(name))
        self.proof: Path = self.root / self.common.PHASE_STEP_EQUIVALENCE_PROOF
        self.proof.parent.mkdir(parents=True, exist_ok=True)
        self.proof.write_text("".join("#### " + identifier + "\nSynthetic current proof custody.\n"
                                      for identifier in self.specimens))
        identity: dict[str, str] = self.identity()
        candidate: str = self.common.canonical_sha256(identity)
        proof_sha: str = hashlib.sha256(self.proof.read_bytes()).hexdigest()
        self.policy: dict = synthetic_policy()
        self.policy.update(candidate_sha256=candidate, source_file_count=len(identity), inputs_sha256={
            **{name: digest for name, digest in identity.items() if name not in self.product_only_names},
            self.common.PHASE_STEP_EQUIVALENCE_PROOF: proof_sha})
        self.policy["mutation_equivalences"] = []
        self.inventories: dict[str, dict[str, dict]] = {}
        for identifier, item in self.specimens.items():
            review = item["review"]
            self.assertEqual(identity[item["mutant"]["file"]], review["source_sha256"])
            self.assertEqual(self.common.canonical_sha256(item["mutant"]), review["descriptor_sha256"])
            self.assertEqual(hashlib.sha256(item["diff"].encode()).hexdigest(), review["diff_sha256"])
            digest: str
            for name, digest in {**review["dependencies"], **review.get("product_dependencies", {})}.items():
                self.assertEqual(identity[name], digest)
            self.policy["mutation_equivalences"].append({
                "id": identifier, "candidate_sha256": candidate, "source_sha256": review["source_sha256"],
                "mutant": copy.deepcopy(item["mutant"]),
                "requirement": self.common.PHASE_STEP_EQUIVALENCE_REQUIREMENT,
                "rationale": review["rationale"], "proof": {
                    "path": self.common.PHASE_STEP_EQUIVALENCE_PROOF, "sha256": proof_sha,
                    "section": identifier, "reviewer": "/root/current_nine_equivalence_adjudication",
                    "verdict": "independently-justified-equivalent"}})
            owner: str = next(owner for owner, filename in OWNERS.items() if filename == item["mutant"]["file"])
            self.inventories.setdefault(owner, {})[item["mutant"]["name"]] = {
                **copy.deepcopy(item["mutant"]), "diff": item["diff"]}
        self.policy["mutation_inventories"] = reviewed_maps(count=1)
        inventory: dict[str, dict]
        for owner, inventory in self.inventories.items():
            self.policy["mutation_inventories"][owner] = {
                "count": len(inventory), "sha256": self.common.canonical_sha256({
                    name: {key: value for key, value in item.items() if key != "diff"}
                    for name, item in inventory.items()})}

    def identity(self) -> dict[str, str]:
        return {name: hashlib.sha256((self.root / name).read_bytes()).hexdigest()
                for name in self.product_names}

    def admit(self, unvalidated_policy: dict) -> list[dict]:
        with patch.object(self.common.PRODUCT, "admit_product", return_value=({}, self.identity())):
            return self.common.admit_mutation_equivalences(self.root, ROLE.scope, unvalidated_policy)

    def test_complete_current_family_passes_role_source_and_inventory_readers(self) -> None:
        self.assertTrue(self.common.phase_step_equivalences_valid(self.policy))
        self.common.require_phase_step_role(ROLE.scope, self.policy)
        self.assertEqual(self.admit(self.policy), self.policy["mutation_equivalences"])
        self.assertEqual(self.common.admit_reviewed_mutation_inventories(
            ROLE.scope, self.policy, self.inventories), {
                owner: self.policy["mutation_inventories"][owner] for owner in self.inventories})

    def test_current_family_reaches_real_receiving_guards_before_product_admission(self) -> None:
        policy_path: Path = self.root / ROLE.scope.policy
        policy_path.parent.mkdir(parents=True, exist_ok=True)
        for valid in (False, True):
            policy: dict = copy.deepcopy(self.policy)
            if not valid:
                policy["mutation_equivalences"].pop()
            policy_path.write_text(json.dumps(policy))
            with self.subTest(valid=valid, receiver="conditioned-policy"), patch.object(
                    MODULE.PRODUCT, "admit_product", side_effect=RuntimeError("product admission reached")) as reached:
                expected: type[Exception] = RuntimeError if valid else self.common.Incomplete
                cause: str = "product admission reached" if valid else "exact ten-file stable role"
                with self.assertRaisesRegex(expected, cause):
                    MODULE._read_conditioned_policy(self.root, ROLE)
                self.assertEqual(reached.call_count, int(valid))
            with self.subTest(valid=valid, receiver="artifact"), patch.object(
                    MODULE.PRODUCT, "inventory", side_effect=RuntimeError("artifact source admission reached")) as reached:
                cause = "artifact source admission reached" if valid else "unreviewed equivalence scope"
                with self.assertRaisesRegex(expected, cause):
                    MODULE.frequency_artifact_manifest(self.root, {}, policy, "step", {}, {}, {}, role=ROLE)
                self.assertEqual(reached.call_count, int(valid))

    def test_empty_and_retained_catalogues_keep_their_existing_identity(self) -> None:
        empty: dict = {**self.policy, "mutation_equivalences": []}
        self.assertTrue(self.common.phase_step_equivalences_valid(empty))
        self.assertEqual(self.admit(empty), [])
        for identifiers, reviews, reviewer in (
                (self.common.PHASE_STEP_EQUIVALENCE_IDS, self.common.PHASE_STEP_EQUIVALENCE_REVIEWS,
                 self.common.PHASE_STEP_EQUIVALENCE_REVIEWERS),
                (self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_IDS, self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS,
                 self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWER)):
            with self.subTest(reviewer=reviewer):
                self.assertEqual(self.common._phase_step_equivalence_catalog(
                    [{"id": identifier} for identifier in identifiers]), (reviews, reviewer))
        self.assertEqual(self.common.canonical_sha256(self.common.PHASE_STEP_EQUIVALENCE_REVIEWS),
                         _RETAINED_PHASE_STEP_CATALOGUE_SHA256)
        self.assertEqual(self.common.canonical_sha256(self.common.PHASE_STEP_AUTOMATIC_EQUIVALENCE_REVIEWS),
                         _RETAINED_AUTOMATIC_CATALOGUE_SHA256)

    def test_each_missing_duplicate_foreign_and_historical_mixed_entry_refuses(self) -> None:
        entries: list[dict] = self.policy["mutation_equivalences"]
        for index in range(len(entries)):
            for replacement in (None, entries[(index + 1) % len(entries)],
                                {**entries[index], "id": "UNREVIEWED-CURRENT-ENTRY"}):
                changed: dict = copy.deepcopy(self.policy)
                if replacement is None:
                    changed["mutation_equivalences"].pop(index)
                else:
                    changed["mutation_equivalences"][index] = copy.deepcopy(replacement)
                with self.subTest(index=index, replacement=replacement):
                    self.assertFalse(self.common.phase_step_equivalences_valid(changed))
                    with self.assertRaisesRegex(self.common.Incomplete, "closed current-source reviews"):
                        self.admit(changed)
        for index, entry in enumerate(entries):
            if entry["id"] not in self.common.PHASE_STEP_EQUIVALENCE_IDS:
                continue
            legacy: dict = copy.deepcopy(self.policy)
            legacy["mutation_equivalences"][index]["rationale"] = (
                self.common.PHASE_STEP_EQUIVALENCE_REVIEWS[entry["id"]]["rationale"])
            legacy["mutation_equivalences"][index]["proof"]["reviewer"] = (
                self.common.PHASE_STEP_EQUIVALENCE_REVIEWERS)
            with self.subTest(historical_id=entry["id"]):
                self.assertFalse(self.common.phase_step_equivalences_valid(legacy))

    def test_each_identity_rationale_reviewer_and_proof_binding_refuses(self) -> None:
        edits: list[Callable[[dict], None]] = [
            lambda e: e.update(source_sha256="a" * 64),
            lambda e: e.update(candidate_sha256="a" * 64),
            lambda e: e["mutant"].update(replacement="unreviewed"),
            lambda e: e["mutant"]["span"]["start"].update(column=1),
            lambda e: e.update(rationale="Unreviewed policy assertion"),
            lambda e: e.update(requirement="Unreviewed requirement"),
            lambda e: e["proof"].update(reviewer="/root/numeric_survivor_review"),
            lambda e: e["proof"].update(sha256="a" * 64),
            lambda e: e["proof"].update(path="tasks/foreign.md"),
            lambda e: e["proof"].update(section="UNREVIEWED-PROOF-SECTION"),
            lambda e: e["proof"].update(verdict="policy-asserted-equivalent"),
        ]
        for index in range(len(self.specimens)):
            for edit in edits:
                changed: dict = copy.deepcopy(self.policy)
                edit(changed["mutation_equivalences"][index])
                with self.subTest(index=index, edit=edit):
                    self.assertFalse(self.common.phase_step_equivalences_valid(changed))
                    with self.assertRaisesRegex(self.common.Incomplete, "closed current-source reviews"):
                        self.admit(changed)

    def test_each_diff_and_rebound_dependency_pin_refuses(self) -> None:
        for owner, inventory in self.inventories.items():
            for name in inventory:
                changed: dict = copy.deepcopy(self.inventories)
                changed[owner][name]["diff"] += "\nforeign rendering\n"
                with self.subTest(name=name), self.assertRaisesRegex(
                        self.common.Incomplete, "exact rendered inventory diff"):
                    self.common.admit_reviewed_mutation_inventories(ROLE.scope, self.policy, changed)
        for identifier, facts in self.reviews.items():
            for name in facts["dependencies"]:
                changed = copy.deepcopy(self.policy)
                changed["inputs_sha256"][name] = "a" * 64
                with self.subTest(identifier=identifier, dependency=name):
                    self.assertFalse(self.common.phase_step_equivalences_valid(changed))
                    with self.assertRaisesRegex(self.common.Incomplete, "closed current-source reviews"):
                        self.admit(changed)

    def test_live_regression_cannot_inherit_retained_equivalences(self) -> None:
        """Changing only the candidate labels cannot transfer the old dependency review."""
        name: str
        for name in ("crates/time-core/src/regression.rs",
                     "crates/time-core/src/regression/projection.rs",
                     "crates/time-core/src/reference_input/rate_delivery.rs",
                     "crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs"):
            with self.subTest(dependency=name):
                assert_live_input_refused(self, name, "dependency differs from its current product bytes")
        assert_live_input_refused(self, "crates/time-core/src/regression/chart/roundoff/frequency_prior.rs",
                                  "source or complete candidate differs")

    def test_changed_product_source_or_dependency_cannot_be_rebound_into_approval(self) -> None:
        subjects: set[str] = {item["mutant"]["file"] for item in self.specimens.values()}
        historical_root: str = "crates/time-domain/src/lib.rs"
        historical_fixture: Path = ROOT / "scripts/tests/fixtures/phase-step-equivalences" / (historical_root + ".txt")
        regression_root: str = "crates/time-core/src/regression.rs"
        historical_regression: bytes = (
            ROOT / "scripts/tests/fixtures/phase-step-equivalences/regression-fdc2fce3.rs.txt").read_bytes()
        self.assertEqual(hashlib.sha256(historical_regression).hexdigest(),
                         "fdc2fce3b2f5c98238c5be80a0d0a7f43cc02f678c69581857e4f310c75cc56d")
        historical_dependencies: dict[str, bytes] = {
            historical_root: historical_fixture.read_bytes(),
            regression_root: historical_regression,
        }
        for name in sorted(self.review_names):
            path: Path = self.root / name
            original: bytes = path.read_bytes()
            try:
                replacement: bytes = historical_dependencies.get(
                    name, original + b"\n// changed current review input\n")
                self.assertNotEqual(replacement, original)
                path.write_bytes(replacement)
                changed: dict = copy.deepcopy(self.policy)
                candidate: str = self.common.canonical_sha256(self.identity())
                changed["candidate_sha256"] = candidate
                for entry in changed["mutation_equivalences"]:
                    entry["candidate_sha256"] = candidate
                cause: str = ("dependency differs from its current product bytes"
                              if any(name in {**facts["dependencies"], **facts.get("product_dependencies", {})}
                                     for facts in self.reviews.values())
                              else "source or complete candidate differs")
                with self.subTest(name=name, subject=name in subjects):
                    self.assertTrue(self.common.phase_step_equivalences_valid(changed))
                    with self.assertRaisesRegex(self.common.Incomplete, cause):
                        self.admit(changed)
            finally:
                path.write_bytes(original)

    def test_changed_proof_and_each_absent_duplicate_section_refuse(self) -> None:
        original: bytes = self.proof.read_bytes()
        self.proof.write_bytes(original + b"changed after review\n")
        with self.assertRaisesRegex(self.common.Incomplete, "review bytes or unique exact section"):
            self.admit(self.policy)
        for identifier in self.specimens:
            heading: str = "#### " + identifier + "\n"
            for text in (original.decode().replace(heading, "#### OTHER\n"), original.decode() + heading):
                self.proof.write_text(text)
                changed: dict = copy.deepcopy(self.policy)
                digest: str = hashlib.sha256(self.proof.read_bytes()).hexdigest()
                changed["inputs_sha256"][self.common.PHASE_STEP_EQUIVALENCE_PROOF] = digest
                for entry in changed["mutation_equivalences"]:
                    entry["proof"]["sha256"] = digest
                with self.subTest(identifier=identifier):
                    self.assertTrue(self.common.phase_step_equivalences_valid(changed))
                    with self.assertRaisesRegex(self.common.Incomplete, "review bytes or unique exact section"):
                        self.admit(changed)
