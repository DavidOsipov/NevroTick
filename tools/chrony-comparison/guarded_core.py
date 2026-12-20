# SPDX-License-Identifier: GPL-2.0-only
"""Direct C132 history composition for a disposable offline Engine test build.

The caller must admit the unchanged product first, then separately validate
the one development edge, staged sources, test roster and actual outcomes.
These transformations neither read observations nor establish product authority.
"""

from decimal import Decimal
import json
import math
import tomllib
from typing import NoReturn


# The original Cargo admission uses the same 8 MiB output ceiling.
MAX_METADATA_BYTES: int = 8 * 1024 * 1024
MAX_METADATA_DEPTH: int = 64


def require(condition: bool, reason: str) -> None:
    """Refuse changed source or graph without printing untrusted data."""
    if not condition:
        raise ValueError(reason)


def replace_once(text: str, before: str, after: str) -> str:
    """Require one exact source location and reject repeated instrumentation."""
    require(before != after and text.count(before) == 1 and after not in text,
            "guarded composition source site")
    return text.replace(before, after)


def fixture(source: str) -> str:
    """Make the controlled Core consumer a private child of the original gate owner."""
    require("guarded_core" not in source and "fn with_current_publication<R>(" in source,
            "guarded composition fixture")
    # The disposable consumer replaces the sole caller of the wrapper.
    # Retain the shared gate itself, without leaving unused production-shaped
    # fixture methods in this variant.
    start: str = "impl<T> PreparedSeries<T> {\n"
    end: str = "    /// Apply one bounded, synchronous controlled-history effect"
    require(source.count(start) == 1 and source.count(end) == 1,
            "guarded composition publication wrapper")
    prefix: str
    separator: str
    body: str
    prefix, separator, body = source.partition(start)
    wrapper: str
    marker: str
    rest: str
    wrapper, marker, rest = body.partition(end)
    require(wrapper.count("fn publish(") == 1
            and wrapper.count("self.with_current_publication(") == 1,
            "guarded composition publication wrapper ownership")
    source = prefix + separator + marker + rest
    return source + """
/// Direct conditioned-history observation for the isolated development composition.
#[path = "guarded_core.rs"]
pub(in crate::nts_ke_experiment) mod guarded_core;
"""


def receiving(source: str) -> str:
    """Expose the experiment only inside the original protected Engine module."""
    return replace_once(
        source,
        "#[cfg(test)]\nmod fixture;",
        """#[cfg(test)]
mod fixture;
#[cfg(test)]
pub(super) use fixture::guarded_core::{CoreCommit, CoreDraft, ProjectionCase};""",
    )


def worker(source: str) -> str:
    """Stage the real third Core append before the original late action.

    Every actual serial history preparation that reaches Trial::close now has
    to enter the direct Core draft. Keep unchanged original report/charge checks.
    The previous early scheduled Resume remains in the canonical source.
    """
    require("CoreDraft" not in source, "guarded composition worker")
    prefix: str
    marker: str
    body: str
    prefix, marker, body = source.partition("mod history_worker {")
    require(bool(marker) and marker not in body, "guarded composition worker owner")
    body = "\n    use crate::nts_ke_experiment::receiving::{CoreCommit, CoreDraft, ProjectionCase};" + body
    body = replace_once(
        body, """            match self.action {
                Closing::Undeclared =>""",
        """            let projection_case: ProjectionCase = if facts.case == Case::NewestAdvertised {
                ProjectionCase::AdvertisedNewest
            } else if self.action == Closing::ReceiveLimit || facts.case == Case::Advertised {
                ProjectionCase::AdvertisedMiddle
            } else {
                ProjectionCase::Baseline
            };
            let mut core: CoreDraft = CoreDraft::new(&prepared, &self.context, projection_case)?;
            let pending: CoreCommit<'_> = core.prepare()?;
            match self.action {
                Closing::Resume => self.power.deliver(
                    crate::nts_ke_experiment::power_target::PowerEvent::AutomaticResume,
                )?,
                Closing::Undeclared =>""",
    )
    body = replace_once(
        body, """            if action == Closing::Resume {
                power.schedule_receiving_resume()?;
            }
""", "            // The direct composition delivers Resume after Core preparation.\n")
    body = replace_once(
        body,
        """            let result: Result<(), PublicationRefusal> = prepared.publish(
                &self.context,
                active,
""",
        """            let result: Result<(), PublicationRefusal> = pending.publish(
                prepared,
                &self.context,
                active,
""",
    )
    body = replace_once(
        body,
        """                    (at, precision)
                },
                published,
            );
            Ok(ClosingAttempt::Taken(result))
""",
        """                    (at, precision)
                },
                || {
                    assert!(self.power.receiving_gate_is_held(), "C132 Core commit lost original power gate");
                    facts.gates(self.power, self.mapping);
                },
                published,
            )?;
            core.inspect(result, published.as_ref(), occupied, facts.case.mapping_revision()?)?;
            Ok(ClosingAttempt::Taken(result))
""",
    )
    body = replace_once(
        body, "let case: Case = if action == Closing::AcceptanceLate {",
        """let case: Case = if action == Closing::ReceiveLimit {
                Case::Advertised
            } else if action == Closing::AcceptanceLate {""",
    )
    return prefix + marker + body


def core(source: str) -> str:
    """Add a passive observation of the actual private committed timing owner.

    In the selected artificial-date fixture the raw projection may refuse.
    Observe the stored time and all contributor fields independently of that
    outcome without changing Core preparation, commit or projection.
    """
    return replace_once(
        source,
        """        pub const fn history(&self) -> &ConditionedHistory {
            &self.history
        }
""", """        pub const fn history(&self) -> &ConditionedHistory {
            &self.history
        }

        /// Inspect actual stored private contributor timing for the disposable composition.
        #[must_use]
        pub fn development_observation(
            &self,
        ) -> Option<(MonotonicNs, &[FixtureContributor], FixtureProjectionTerms)> {
            self.times.as_ref().map(|times: &InputTimes| {
                (times.admitted, &times.stamps[..times.len], times.terms)
            })
        }
""",
    )


def manifest(source: str) -> str:
    """Add only the existing local Core as a temporary Engine dev dependency."""
    before: dict[str, object] = tomllib.loads(source)
    require("dev-dependencies" not in before, "guarded composition dev graph")
    after: str = replace_once(
        source,
        '[target.\'cfg(windows)\'.dependencies]',
        """[dev-dependencies]
time-core = { version = "=0.0.0", path = "../time-core" }

[target.'cfg(windows)'.dependencies]""",
    )
    before["dev-dependencies"] = {"time-core": {"version": "=0.0.0", "path": "../time-core"}}
    require(tomllib.loads(after) == before, "guarded composition manifest delta")
    return after


def lockfile(source: str) -> str:
    """Pair the sole development edge with the already locked local Core identity."""
    before: dict[str, object] = tomllib.loads(source)
    prefix: str
    marker: str
    body: str
    prefix, marker, body = source.partition('\nname = "nevrotick-engine"\n')
    require(bool(marker) and marker not in body, "guarded composition lock owner")
    engine: str
    next_owner: str
    rest: str
    engine, next_owner, rest = body.partition("\n[[package]]")
    require(bool(next_owner) and '"time-core' not in engine, "guarded composition lock block")
    effective: str = prefix + marker + replace_once(
        engine, ' "time-domain",\n', ' "time-core 0.0.0",\n "time-domain",\n',
    ) + next_owner + rest
    packages: list[dict[str, object]] = before["package"]
    selected: list[dict[str, object]] = [
        p for p in packages if p.get("name") == "nevrotick-engine" and p.get("version") == "0.0.0"
    ]
    require(len(selected) == 1 and "source" not in selected[0], "guarded composition lock identity")
    dependencies: list[str] = selected[0]["dependencies"]
    dependencies.insert(dependencies.index("time-domain"), "time-core 0.0.0")
    require(tomllib.loads(effective) == before, "guarded composition lock delta")
    return effective


def _decode_metadata(output: str) -> dict[str, object]:
    """Decode one bounded UTF-8 Cargo object without duplicate or nonfinite values."""
    require(type(output) is str and len(output) <= MAX_METADATA_BYTES,
            "guarded composition metadata size")
    try:
        require(len(output.encode("utf-8")) <= MAX_METADATA_BYTES,
                "guarded composition metadata size")
    except UnicodeError:
        raise ValueError("guarded composition metadata encoding") from None

    # Bound nesting before constructing Python containers. Delimiters inside
    # strings, including escaped quotes, are part of the string value.
    depth: int = 0
    quoted: bool = False
    escaped: bool = False
    for character in output:
        if quoted:
            if escaped:
                escaped = False
            elif character == "\\":
                escaped = True
            elif character == '"':
                quoted = False
        elif character == '"':
            quoted = True
        elif character in "[{":
            depth += 1
            require(depth <= MAX_METADATA_DEPTH, "guarded composition metadata depth")
        elif character in "]}":
            depth -= 1
            require(depth >= 0, "guarded composition metadata depth")

    def unique(pairs: list[tuple[str, object]]) -> dict[str, object]:
        fields: dict[str, object] = {}
        for key, value in pairs:
            require(key not in fields, "guarded composition duplicate metadata field")
            fields[key] = value
        return fields

    def invalid(_token: str) -> NoReturn:
        raise ValueError("guarded composition nonfinite metadata number")

    def number(token: str, *, floating: bool) -> int | Decimal:
        require(len(token) <= 128, "guarded composition metadata number size")
        if not floating:
            return int(token)
        value: Decimal = Decimal(token)
        require(math.isfinite(value), "guarded composition nonfinite metadata number")
        return value

    try:
        result: object = json.loads(output, object_pairs_hook=unique, parse_constant=invalid,
                                    parse_int=lambda token: number(token, floating=False),
                                    parse_float=lambda token: number(token, floating=True))
    except (ValueError, ArithmeticError, RecursionError):
        raise ValueError("guarded composition invalid metadata JSON") from None
    if type(result) is not dict:
        raise ValueError("guarded composition metadata object")
    return result


def _same_json(left: object, right: object) -> bool:
    """Compare decoded objects recursively, preserving numeric and boolean types."""
    if type(left) is not type(right):
        return False
    if isinstance(left, dict) and isinstance(right, dict):
        return left.keys() == right.keys() and all(_same_json(value, right[key]) for key, value in left.items())
    if isinstance(left, list) and isinstance(right, list):
        return len(left) == len(right) and all(_same_json(a, b) for a, b in zip(left, right))
    return left == right


def _metadata_object(value: object) -> dict[str, object]:
    """Admit one decoded Cargo object before accessing its fields."""
    if type(value) is not dict:
        raise ValueError("guarded composition metadata graph shape")
    return value


def _metadata_records(value: object) -> list[dict[str, object]]:
    """Admit a Cargo array of objects before selecting or removing records."""
    if type(value) is not list or any(type(row) is not dict for row in value):
        raise ValueError("guarded composition metadata graph shape")
    return value


def _metadata_ids(value: object) -> list[str]:
    """Admit the dependency identity array before counting or removing an ID."""
    if type(value) is not list or any(type(item) is not str for item in value):
        raise ValueError("guarded composition metadata graph shape")
    return value


def metadata(original: str, extended: str) -> None:
    """Reconcile actual Cargo metadata after removing precisely the local development edge.

    The caller must first admit the original metadata and selected feature row.
    Both observations run in the same mount chart and with unchanged registry
    and target inputs. Compare all remaining fields, including all resolved
    packages, dependency roles, features, scripts and local identities.
    """
    base: dict[str, object] = _decode_metadata(original)
    candidate: dict[str, object] = _decode_metadata(extended)
    packages: list[dict[str, object]] = _metadata_records(candidate.get("packages"))
    engines: list[dict[str, object]] = [
        row for row in packages if row.get("name") == "nevrotick-engine" and row.get("version") == "0.0.0"
    ]
    cores: list[dict[str, object]] = [
        row for row in packages if row.get("name") == "time-core" and row.get("version") == "0.0.0"
    ]
    require(len(engines) == len(cores) == 1, "guarded composition metadata owners")
    engine: dict[str, object] = engines[0]
    core: dict[str, object] = cores[0]
    engine_id: object = engine.get("id")
    core_id: object = core.get("id")
    if ("source" not in engine or engine["source"] is not None
            or "source" not in core or core["source"] is not None
            or type(engine_id) is not str or type(core_id) is not str or engine_id == core_id):
        raise ValueError("guarded composition metadata owners")
    dependencies: list[dict[str, object]] = _metadata_records(engine.get("dependencies"))
    added: list[dict[str, object]] = [row for row in dependencies if row.get("name") == "time-core"]
    require(_same_json(added, [{
        "name": "time-core", "source": None, "req": "=0.0.0", "kind": "dev",
        "rename": None, "optional": False, "uses_default_features": True,
        "features": [], "target": None, "registry": None,
        "path": "/work/fixture/crates/time-core",
    }]), "guarded composition metadata dev edge")
    dependencies.remove(added[0])
    resolve: dict[str, object] = _metadata_object(candidate.get("resolve"))
    nodes: list[dict[str, object]] = _metadata_records(resolve.get("nodes"))
    owners: list[dict[str, object]] = [node for node in nodes if node.get("id") == engine_id]
    require(len(owners) == 1, "guarded composition resolve owner")
    owner: dict[str, object] = owners[0]
    resolved: list[str] = _metadata_ids(owner.get("dependencies"))
    require(resolved.count(core_id) == 1, "guarded composition resolved dependency")
    records: list[dict[str, object]] = _metadata_records(owner.get("deps"))
    actual: list[dict[str, object]] = [row for row in records if row.get("pkg") == core_id]
    require(_same_json(actual, [{"name": "time_core", "pkg": core_id,
                                 "dep_kinds": [{"kind": "dev", "target": None}]}]),
            "guarded composition resolved edge")
    resolved.remove(core_id)
    records.remove(actual[0])
    require(_same_json(candidate, base), "guarded composition metadata other change")
