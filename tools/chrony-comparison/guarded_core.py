# SPDX-License-Identifier: GPL-2.0-only
"""Direct C132 history composition for a disposable offline Engine test build.

The caller must admit the unchanged product first, then separately validate
the one development edge, staged sources, test roster and actual outcomes.
These transformations neither read observations nor establish product authority.
"""

import json
import tomllib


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
pub(super) use fixture::guarded_core::{CoreCommit, CoreDraft};""",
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
    body = "\n    use crate::nts_ke_experiment::receiving::{CoreCommit, CoreDraft};" + body
    body = replace_once(
        body, """            match self.action {
                Closing::Undeclared =>""",
        """            let mut core: CoreDraft = CoreDraft::new(&prepared, &self.context)?;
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
            core.inspect(result, published.as_ref(), occupied)?;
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


def metadata(original: str, extended: str) -> None:
    """Reconcile actual Cargo metadata after removing precisely the local development edge.

    The caller must first admit the original metadata and selected feature row.
    Both observations run in the same mount chart and with unchanged registry
    and target inputs. Compare all remaining fields, including all resolved
    packages, dependency roles, features, scripts and local identities.
    """
    base: dict[str, object] = json.loads(original)
    candidate: dict[str, object] = json.loads(extended)
    packages: list[dict[str, object]] = candidate["packages"]
    engines: list[dict[str, object]] = [
        p for p in packages if p.get("name") == "nevrotick-engine" and p.get("version") == "0.0.0"
    ]
    cores: list[dict[str, object]] = [
        p for p in packages if p.get("name") == "time-core" and p.get("version") == "0.0.0"
    ]
    require(len(engines) == len(cores) == 1 and engines[0]["source"] is None
            and cores[0]["source"] is None, "guarded composition metadata owners")
    engine: dict[str, object] = engines[0]
    core: dict[str, object] = cores[0]
    added: list[dict[str, object]] = [d for d in engine["dependencies"] if d["name"] == "time-core"]
    require(added == [{
        "name": "time-core", "source": None, "req": "=0.0.0", "kind": "dev",
        "rename": None, "optional": False, "uses_default_features": True,
        "features": [], "target": None, "registry": None,
        "path": "/work/fixture/crates/time-core",
    }], "guarded composition metadata dev edge")
    engine["dependencies"].remove(added[0])
    nodes: list[dict[str, object]] = candidate["resolve"]["nodes"]
    owners: list[dict[str, object]] = [node for node in nodes if node["id"] == engine["id"]]
    require(len(owners) == 1, "guarded composition resolve owner")
    owner: dict[str, object] = owners[0]
    require(owner["dependencies"].count(core["id"]) == 1, "guarded composition resolved dependency")
    actual: list[dict[str, object]] = [d for d in owner["deps"] if d["pkg"] == core["id"]]
    require(actual == [{"name": "time_core", "pkg": core["id"],
                        "dep_kinds": [{"kind": "dev", "target": None}]}],
            "guarded composition resolved edge")
    owner["dependencies"].remove(core["id"])
    owner["deps"].remove(actual[0])
    require(candidate == base, "guarded composition metadata other change")
