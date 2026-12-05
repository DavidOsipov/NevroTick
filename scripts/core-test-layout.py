"""Closed Core integration layout; source ownership, not execution authority.

GPL-2.0-only, David Osipov with AI assistance, 5 December 2026.
Callers retain the complete immutable/bookended source capture and actual
assertion/declaration ownership. Layout admission proves neither execution nor
reuse of historical qualification.
"""
from __future__ import annotations

from collections.abc import Mapping
import hashlib
import os
from pathlib import Path
import stat
import tomllib


class CoreTestLayoutError(RuntimeError):
    """A fixed source layout is missing, changed or unsupported."""


INTEGRATION_TARGET: str = "integration"
INTEGRATION_SOURCE: str = "crates/time-core/tests/integration.rs"
MANIFEST_SOURCE: str = "crates/time-core/Cargo.toml"
MODULE_NAMES: tuple[str, ...] = (
    "adaptive_history", "automatic_correction", "chart", "chart_combination_edges",
    "chart_combination_lifecycle", "combination_lifecycle", "conditioned_fit",
    "conditioned_window", "frequency_prior", "history", "normalization", "phase_plan",
    "principal", "projected_batch", "projection", "projection_enclosure", "rate_delivery",
    "regression", "residuals", "retained_runs", "runs", "selection", "window_variance",
)
_ROOT_SOURCES: tuple[str, ...] = tuple(f"crates/time-core/tests/{name}.rs" for name in MODULE_NAMES)
_HEADER: str = (
    "//! Complete integration-test target preserving each existing source as a module.\n"
    "//!\n"
    "//! The literal module roster retains all existing assertions and source paths.\n"
    "//! Qualified test names bind each case to its original integration root.\n\n"
    "#![forbid(unsafe_code)]\n\n"
)
_HARNESS: bytes = (_HEADER + "\n\n".join(
    f"/// Existing `{name}` integration cases with unchanged source and assertions.\n"
    f'#[path = "{name}.rs"]\nmod {name};' for name in MODULE_NAMES
) + "\n").encode("utf-8")


def module_for_source(relative_source: str) -> str | None:
    """Resolve only a literal root; private leaves require their actual ancestry."""
    if type(relative_source) is not str:
        return None
    for module, source in zip(MODULE_NAMES, _ROOT_SOURCES, strict=True):
        if source == relative_source:
            return module
    return None


def _identity(value: os.stat_result) -> tuple[int, int, int, int, int, int]:
    return (value.st_dev, value.st_ino, value.st_mode, value.st_size,
            value.st_mtime_ns, value.st_ctime_ns)


def _read_source(root: Path, relative: str, maximum: int,
                 identity: Mapping[str, str] | None) -> bytes:
    """Bound a fixed regular leaf before allocation; retain first failure on close."""
    path: Path = root / relative
    flags: int = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    descriptor: int = os.open(path, flags)
    primary: BaseException | None = None
    try:
        before: os.stat_result = os.fstat(descriptor)
        if not stat.S_ISREG(before.st_mode) or not 0 < before.st_size <= maximum:
            raise CoreTestLayoutError("Core test-layout source is not a bounded regular file.")
        data: bytes = b""
        while len(data) <= maximum:
            chunk: bytes = os.read(descriptor, min(64 * 1024, maximum + 1 - len(data)))
            if not chunk:
                break
            data += chunk
        after: os.stat_result = os.fstat(descriptor)
        current: os.stat_result = path.lstat()
        if (len(data) != before.st_size or len(data) > maximum
                or _identity(before) != _identity(after)
                or _identity(after) != _identity(current)):
            raise CoreTestLayoutError("Core test-layout source changed during its read.")
        if identity is not None:
            expected: str | None = identity.get(relative)
            if type(expected) is not str or hashlib.sha256(data).hexdigest() != expected:
                raise CoreTestLayoutError("Core test-layout source lacks its exact captured binding.")
        return data
    except BaseException as error:
        primary = error
        raise
    finally:
        try:
            os.close(descriptor)
        except OSError as error:
            if primary is None:
                raise CoreTestLayoutError("Core test-layout source close failed.") from error
            primary.add_note("Core test-layout source close also failed.")


def require_grouped_layout(root: Path, *, identity: Mapping[str, str] | None = None) -> None:
    """Require the exact aggregate, manifest and root roster in this source capture.

    Product admission supplies complete captured bytes. Causal readers separately
    check the actual assertion/declaration and all private include ancestors.
    This layout check cannot lend a test its source or prove execution.
    """
    try:
        raw: bytes = _read_source(root, MANIFEST_SOURCE, 64 * 1024, identity)
        manifest: dict[str, object] = tomllib.loads(raw.decode("utf-8"))
        package: object = manifest.get("package")
        targets: object = manifest.get("test")
        if (type(package) is not dict or package.get("name") != "time-core"
                or package.get("autotests") is not False
                or any(key in manifest for key in ("lib", "bin", "bench", "example"))
                or type(targets) is not list or len(targets) != 1
                or type(targets[0]) is not dict
                or targets[0] != {"name": INTEGRATION_TARGET, "path": "tests/integration.rs"}):
            raise CoreTestLayoutError("Core test-layout manifest has an unsupported target declaration.")
        harness: bytes = _read_source(root, INTEGRATION_SOURCE, 16 * 1024, identity)
        if harness != _HARNESS:
            raise CoreTestLayoutError("Core test-layout aggregate differs from the closed literal module roster.")
        expected_roots: set[str] = {f"{name}.rs" for name in MODULE_NAMES} | {"integration.rs"}
        observed_roots: set[str] = set()
        count: int = 0
        with os.scandir(root / "crates/time-core/tests") as entries:
            for entry in entries:
                count += 1
                if count > 128:
                    raise CoreTestLayoutError("Core test-layout root directory exceeds its entry budget.")
                if entry.name.endswith(".rs"):
                    if not entry.is_file(follow_symlinks=False):
                        raise CoreTestLayoutError("Core test-layout root is not a regular source file.")
                    observed_roots.add(entry.name)
        if observed_roots != expected_roots:
            raise CoreTestLayoutError("Core test-layout root source roster is missing or foreign.")
        if identity is not None and not set(_ROOT_SOURCES) <= identity.keys():
            raise CoreTestLayoutError("Core test-layout roots lack complete captured source bindings.")
    except (OSError, UnicodeError, tomllib.TOMLDecodeError) as error:
        raise CoreTestLayoutError("Core test-layout source could not be admitted.") from error
