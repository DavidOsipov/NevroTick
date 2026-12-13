"""Run the owned build-time metadata pipeline with an isolated Python interpreter."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
from typing import Literal, LiteralString, Never, TextIO
import sys

# `python -I path/to/__main__.py` deliberately omits the script directory from
# imports. Add only the fixed checkout containing this entry, never argv data.
if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).absolute().parents[2]))

from metadata.pipeline.contract import Metadata, MetadataError, load_metadata  # noqa: E402
from metadata.pipeline.generate import (  # noqa: E402
    PublicationUncertainError, check, field_counts, generate, inspect_msix,
)


class _Arguments(argparse.Namespace):
    """Typed destinations of this fixed command parser."""
    command: Literal["validate", "generate", "check", "inspect-msix"]
    root: Path
    source: Path | None
    stage: Literal["source", "release"]
    output: Path | None


def _write_line(stream: TextIO | None, message: str) -> bool:
    """Deliver one complete report or diagnostic. Never retry a partial write."""
    if stream is None:
        return False
    line: str = message + "\n"
    try:
        standard: bool = stream is sys.__stdout__ or stream is sys.__stderr__
        if standard:
            # A buffered tail can fail again at shutdown and replace the exit
            # status with 120, even if an explicit flush already caught the error.
            raw: bytes = line.encode("utf-8")
            return os.write(stream.fileno(), raw) == len(raw)
        # Respect redirected text streams supplied by in-process callers.
        if stream.write(line) != len(line):
            return False
        stream.flush()
        return True
    except Exception:
        # Redirected sinks can raise arbitrary exceptions on write or flush.
        # Preserve the command outcome, but let process interrupts propagate.
        return False


class _Parser(argparse.ArgumentParser):
    """Keep argument refusal independent of the diagnostic destination."""

    def error(self, message: str) -> Never:
        """Discard argparse's error text because it can include raw argument values."""
        self.reject("invalid arguments")

    def reject(self, reason: LiteralString) -> Never:
        """Attempt one code-owned diagnostic before exiting without running a command."""
        _write_line(sys.stderr, f"{self.format_usage()}{self.prog}: error: {reason}")
        raise SystemExit(2)


def main(arguments: list[str] | None = None) -> int:
    """Run one command and preserve its publication outcome if reporting fails."""
    parser: _Parser = _Parser(prog=Path(__file__).name, description=__doc__)
    parser.add_argument("command", choices=("validate", "generate", "check", "inspect-msix"))
    parser.add_argument("--root", type=Path, default=Path(__file__).absolute().parents[2])
    parser.add_argument("--source", type=Path)
    parser.add_argument("--stage", choices=("source", "release"), default="source")
    parser.add_argument("--output", type=Path)
    args: _Arguments = parser.parse_args(arguments, namespace=_Arguments())
    if (args.command == "validate") != (args.output is None):
        parser.reject("validate has no output; generate/check/inspect-msix require --output")
    report: dict[str, object]
    status: int = 0
    delivery_failure: int = 1
    try:
        if args.command == "validate":
            model: Metadata = load_metadata(args.root, args.source, stage=args.stage)
            report = {"status": "valid-" + args.stage, "component_count": len(model.components),
                      "pending_count": len(model.pending), **field_counts(model)}
        elif args.command == "generate":
            assert args.output is not None
            report = dict(generate(args.root, args.output, args.source, stage=args.stage))
            delivery_failure = 4  # Publication acknowledged, report lost.
        elif args.command == "inspect-msix":
            assert args.output is not None
            report = inspect_msix(args.root, args.output, args.source, stage=args.stage)
        else:
            assert args.output is not None
            report = dict(check(args.root, args.output, args.source, stage=args.stage))
    except PublicationUncertainError:
        # A complete rename is already visible. Report the distinct outcome
        # without deleting it, exposing raw errors or automatically retrying.
        report = {"schema_version": 1, "status": "publication-uncertain",
                  "durability": "unconfirmed", "action": "check-existing-output-before-retry"}
        status = delivery_failure = 3
    except (MetadataError, OSError, UnicodeError, RecursionError, ValueError):
        # Raw rejected values, source paths and platform errors may be private.
        # Detailed valid pending owners are part of metadata.json, not stderr.
        _write_line(sys.stderr, "Metadata error: metadata-input-or-output-invalid")
        return 1
    if _write_line(sys.stdout, json.dumps(report, sort_keys=True, allow_nan=False)):
        return status
    _write_line(sys.stderr, "Metadata error: report-delivery-unconfirmed")
    return delivery_failure


if __name__ == "__main__":
    raise SystemExit(main())
