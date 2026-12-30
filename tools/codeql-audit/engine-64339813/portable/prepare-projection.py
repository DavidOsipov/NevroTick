#!/usr/bin/env python3
"""Materialize the recorded Rust source projection from its exact Git candidate.

Only a fresh owned destination is written. Git blobs and their recorded SHA-256
values must agree before publication. The original projection config is retained;
the generated copy changes its two sysroot fields. No compiler/CodeQL job runs.
Missing blobs, changed hashes, an existing destination or missing rust-src
fail without changing the repository or historical evidence.
"""
import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path, PurePosixPath

CANDIDATE = '64339813387ae7d52816ba06100612142d1b786e'

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--sysroot', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    repo, sysroot = args.repo.resolve(strict=True), args.sysroot.resolve(strict=True)
    if not (sysroot / 'lib/rustlib/src/rust/library/core/src/lib.rs').is_file():
        raise ValueError('Matching rust-src is required')
    output = args.output.resolve()
    if output.exists():
        raise ValueError('Output must be a new owned directory')
    sources = []
    for line in (root / 'identity/projection-files.sha256').read_text().splitlines():
        expected, name = line.split('  ', 1)
        relative = PurePosixPath(name)
        if relative.is_absolute() or '..' in relative.parts or not name.endswith('.rs'):
            raise ValueError('Invalid recorded source path')
        data = subprocess.check_output(['git', '-C', str(repo), 'show', CANDIDATE + ':' + name], timeout=30)
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError('Recorded Git source hash mismatch: ' + name)
        sources.append((relative, data))
    spec = json.loads((root / 'originals/projection/source/rust-project.json').read_text())
    spec['sysroot'] = str(sysroot)
    spec['sysroot_src'] = str(sysroot / 'lib/rustlib/src/rust/library')
    output.mkdir(parents=True, exist_ok=False)
    for relative, data in sources:
        target = output / 'source' / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    (output / 'source/rust-project.json').write_text(json.dumps(spec, indent=2) + '\n')
    shutil.copytree(root / 'originals/analysis/queries', output / 'queries')
    print('Prepared', len(sources), 'bound source files at', output)
    print('This is a relocated reproduction input, not the historical database.')

if __name__ == '__main__':
    main()
