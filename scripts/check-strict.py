#!/usr/bin/env python3
"""Qualify strict Rust policy using isolated, dependency-free control workspaces.

The default checks configuration and tool admission only. --fixtures proves the
configured guards on fixed fixtures; it does not qualify application code.
--workspace checks adoption by real workspace members without executing builds.
--preview-contract checks the selected UI preview admission source without Cargo.
--fixtures with both explicit tool paths uses the hosted product tool admission.
"""

from __future__ import annotations

import argparse
import ast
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
import tomllib
from typing import NamedTuple
from xml.etree import ElementTree as ET


SPEC = importlib.util.spec_from_file_location(
    "check_environment", Path(__file__).with_name("check-environment.py")
)
ENV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ENV)
ROOT = Path(__file__).resolve().parents[1]
PURE_CLIPPY_FILES = (
    "crates/time-domain/clippy.toml",
    "crates/ntp-exchange/clippy.toml",
    "crates/time-core/clippy.toml",
)

COMMON_CLIPPY = {
    "check-private-items": True, "allow-unwrap-in-tests": False,
    "allow-expect-in-tests": False, "allow-panic-in-tests": False,
    "allow-dbg-in-tests": False,
}
PURE_API_REASON = "Pure libraries receive explicit inputs; delegate ambient state and effects to the owning adapter."
PURE_METHOD_PATHS = (
    "std::time::SystemTime::now",
    "std::time::Instant::now",
    "std::time::Instant::elapsed",
    "std::time::SystemTime::elapsed",
    "std::env::var",
    "std::env::var_os",
    "std::env::vars",
    "std::env::vars_os",
    "std::env::args",
    "std::env::args_os",
    "std::env::current_dir",
    "std::env::current_exe",
    "std::env::temp_dir",
    "std::env::set_current_dir",
    "std::fs::read",
    "std::fs::read_to_string",
    "std::fs::write",
    "std::fs::read_dir",
    "std::fs::create_dir",
    "std::fs::create_dir_all",
    "std::fs::remove_dir",
    "std::fs::remove_dir_all",
    "std::fs::remove_file",
    "std::fs::rename",
    "std::fs::copy",
    "std::fs::hard_link",
    "std::fs::metadata",
    "std::fs::symlink_metadata",
    "std::fs::canonicalize",
    "std::fs::set_permissions",
    "std::fs::read_link",
    "std::fs::exists",
    "std::fs::File::open",
    "std::fs::File::create",
    "std::fs::File::create_new",
    "std::fs::OpenOptions::new",
    "std::fs::DirBuilder::new",
    "std::net::TcpStream::connect",
    "std::net::TcpStream::connect_timeout",
    "std::net::TcpListener::bind",
    "std::net::UdpSocket::bind",
    "std::process::Command::new",
    "std::process::Command::spawn",
    "std::process::Command::output",
    "std::process::Command::status",
    "std::thread::spawn",
    "std::thread::scope",
    "std::thread::sleep",
    "std::thread::park",
    "std::thread::park_timeout",
    "std::thread::yield_now",
    "std::thread::current",
    "std::thread::available_parallelism",
)
PURE_TYPE_PATHS = (
    "std::fs::File",
    "std::fs::OpenOptions",
    "std::fs::DirBuilder",
    "std::fs::ReadDir",
    "std::fs::DirEntry",
    "std::net::TcpStream",
    "std::net::TcpListener",
    "std::net::UdpSocket",
    "std::process::Command",
    "std::process::Child",
    "std::thread::Builder",
    "std::thread::JoinHandle",
    "std::thread::ScopedJoinHandle",
)
PURE_MACRO_PATHS = (
    "std::print",
    "std::println",
    "std::eprint",
    "std::eprintln",
    "std::env",
    "std::option_env",
)

PURE_CLIPPY = {
    **COMMON_CLIPPY,
    **{key: [{"path": path, "reason": PURE_API_REASON} for path in paths]
       for key, paths in (("disallowed-methods", PURE_METHOD_PATHS),
                          ("disallowed-types", PURE_TYPE_PATHS),
                          ("disallowed-macros", PURE_MACRO_PATHS))},
}
# Source inputs remain separate from configuration parsed as TOML.
WINDOWS_RELEASE_ROLE_SOURCES: dict[str, int] = {
    "crates/nevrotick-ui/Cargo.toml": 64 * 1024,
    "crates/nevrotick-ui/src/main.rs": 512 * 1024,
    "crates/nevrotick-engine/Cargo.toml": 64 * 1024,
    "crates/nevrotick-engine/src/bin/nevrotick-observe.rs": 512 * 1024,
}
WINDOWS_CNG_ROLE_SOURCES: dict[str, int] = {
    "tools/crypto-cng-lifecycle/Cargo.toml": 64 * 1024,
    "tools/crypto-cng-lifecycle/src/main.rs": 512 * 1024,
    "tools/crypto-cng-lifecycle/src/bin/init-probe.rs": 512 * 1024,
    "tools/crypto-cng-lifecycle/src/bin/nts-ke-probe.rs": 512 * 1024,
    "tools/crypto-cng-lifecycle/src/bin/nts-ke-peer.rs": 512 * 1024,
    "tools/windows-sandbox/cng-lab-launch.ps1": 64 * 1024,
}
WINDOWS_SERVICE_LIBTEST_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/Cargo.toml": 64 * 1024,
    "tools/windows-service-fixture/src/lib.rs": 512 * 1024,
    "scripts/cross-link-service-fixture.py": 128 * 1024,
}
WINDOWS_PRESTART_COMPILER_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/Cargo.toml": 64 * 1024,
    "tools/windows-service-fixture/src/bin/prestart_compiler_owner.rs": 128 * 1024,
}
WINDOWS_MSIX_INERT_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/msix/inert.c": 16 * 1024,
    "tools/windows-service-fixture/msix/baseline_native_cpuid.h": 16 * 1024,
    "tools/windows-service-fixture/msix/inert_admission.h": 16 * 1024,
    "tools/windows-service-fixture/msix/inert_v3.c": 16 * 1024,
    "tools/windows-service-fixture/msix/AppxManifest.xml": 64 * 1024,
    "tools/windows-service-fixture/msix/prepare_payload.py": 128 * 1024,
    "tools/windows-service-fixture/msix/check_package.py": 128 * 1024,
    "tools/windows-service-fixture/msix/build_inert.py": 64 * 1024,
}
WINDOWS_PRESTART_IDENTITY_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/msix/prestart_observer_child.cs": 128 * 1024,
    "tools/windows-service-fixture/msix/observe_installed_identity.ps1": 16 * 1024,
    "tools/windows-service-fixture/msix/installed_identity.psm1": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_image_path.cs": 16 * 1024,
}
WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/msix/prestart_deployment_owner.py": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_owner.ps1.in": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_mapped_deployment.py": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_activation.py": 16 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_session.psm1": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_child.psm1": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_helper_build.py": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_actor_token.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_observer_child.cs": 128 * 1024,
    "tools/windows-service-fixture/msix/prestart_archive_facts.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_scm_window.cs": 64 * 1024,
}
WINDOWS_PRESTART_GUARDIAN_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/msix/prestart_actor_token.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_archive_facts.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_observer_child.cs": 128 * 1024,
    "tools/windows-service-fixture/msix/prestart_scm_window.cs": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_job.cs": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_guardian.ps1": 16 * 1024,
}
WINDOWS_PRESTART_GUARDIAN_SCRIPT_SHA256: str = "eec2f92476d52ba925a598cc5d7e6b7e48f06dde9a7da371dfc13e891aba1853"
WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES: dict[str, int] = {
    **WINDOWS_PRESTART_GUARDIAN_SOURCES,
    "tools/windows-service-fixture/msix/prestart_deployment_watchdog.cs": 16 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_relay.psm1": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_deployment_activation.psm1": 32 * 1024,
    "tools/windows-service-fixture/msix/test_prestart_mapped_deployment.ps1": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_watchdog_build.py": 32 * 1024,
}
WINDOWS_PRESTART_WATCHDOG_RELAY_CODE_PINS: dict[str, str] = {
    "prestart_deployment_watchdog.cs": "51fb7521965a51f9a47caef99fefc83c1a854f6d41136326143cc7fbf9cfdc95",
    "prestart_deployment_relay.psm1": "57ca2a6eefd753d97850b0185c417332dbc22584acbb1ca0c37eae1b2714fdf5",
    "prestart_deployment_activation.psm1": "dded1c5d9aa30b151f4d6b10c3786c58af43dd544caac4bb085b1027d2048999",
    "test_prestart_mapped_deployment.ps1": "a26536fb60a3e9429091b719ce37e83b6b6154938b47ff53e31f76766aee07ea",
    "prestart_watchdog_build.py": "56a7d771d4385236c87b05dc01267734dc7082d9c88b861b1f1286952111e8da",
}
WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES: dict[str, int] = {
    "tools/windows-service-fixture/msix/test_prestart_observer.ps1": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_child.psm1": 64 * 1024,
    "tools/windows-service-fixture/msix/prestart_actor_token.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_observer_child.cs": 128 * 1024,
    "tools/windows-service-fixture/msix/prestart_archive_facts.cs": 32 * 1024,
    "tools/windows-service-fixture/msix/prestart_scm_window.cs": 64 * 1024,
}
WINDOWS_PRESTART_OBSERVER_FIXTURE_PINS: dict[str, str] = {
    "test_prestart_observer.ps1": "c5e243dc0ddd7501779b0c6bed1150155e7a5b1f21632340e82569bf3405d66a",
    "prestart_child.psm1": "69de289a6f9e80c9674771e57ad63a00b7ac6e3d76da111fb6b44751b4afe7d9",
}
CNG_LAB_LAUNCH_SHA256: str = "6bd32f8874abeba767b7b5cb00b229b1bdf7dff351dabc264ba76cd80c0db602"
WINDOWS_ENGINE_HELPER_SOURCES: dict[str, int] = {
    "scripts/verify-engine-native.py": 256 * 1024,
    "tools/windows-service-fixture/msix/prestart_actor_token.cs": 32 * 1024,
    "tools/windows-sandbox/gated-console-launcher.rs": 64 * 1024,
    "tools/windows-sandbox/cpu-os-v3-admission.rs": 64 * 1024,
    "crates/nevrotick-engine/Cargo.toml": 64 * 1024,
    "crates/nevrotick-engine/src/lib.rs": 512 * 1024,
    "tools/windows-sandbox/engine-facade-consumer.rs": 128 * 1024,
}
WINDOWS_ALLOCATION_ROLE_SOURCES: dict[str, int] = {
    "policy/time-domain-windows-allocation-observer.rs": 64 * 1024,
    "scripts/verify-time-domain-windows-allocation.py": 128 * 1024,
}
WINDOWS_EVENT_RESOURCE_ROLE_SOURCES: dict[str, int] = {
    "metadata/build_event_resource.py": 64 * 1024,
    "metadata/event_resource_pe.py": 64 * 1024,
    "metadata/product.toml": 256 * 1024,
    "tools/windows-service-fixture/msix/prepare_payload.py": 64 * 1024,
    "tools/windows-service-fixture/msix/check_package.py": 64 * 1024,
}
CONFIG_FILES = (
    "policy/rust-workspace.toml", "rustfmt.toml", "clippy.toml", "deny.toml",
    ".config/nextest.toml", ".cargo/audit.toml", ".cargo/mutants.toml",
    "policy/verification-manifest.toml", *PURE_CLIPPY_FILES,
)

SOURCE = '''//! A dependency-free policy control for the toolchain.
/// Advance a tick without wrapping.
///
/// ```
/// assert_eq!(nevrotick_policy_control::next_tick(41), Some(42));
/// ```
#[must_use]
pub const fn next_tick(tick: u64) -> Option<u64> {
    tick.checked_add(1)
}

/// Behavioral controls for the checked successor boundary.
#[cfg(test)]
mod tests {
    use super::next_tick;

    /// Check the ordinary case.
    ///
    /// # Panics
    /// Panics if the observed tick differs from the expected value.
    #[test]
    fn ordinary_tick() {
        assert_eq!(next_tick(41), Some(42));
    }

    /// Check the overflow boundary.
    ///
    /// # Panics
    /// Panics if overflow is accepted.
    #[test]
    fn overflow_is_rejected() {
        assert_eq!(next_tick(u64::MAX), None);
    }
}
'''


def with_control(addition: str) -> str:
    marker = "/// Behavioral controls for the checked successor boundary."
    return SOURCE.replace(marker, addition + "\n" + marker, 1)


def clone_policy_controls() -> tuple[str, tuple[tuple[str, str, str], ...]]:
    """Return healthy ownership code and independently selected clone rejections.

    These fixture strings do not detect product defects. The configured Clippy
    runner must compile the healthy neighbor and reject each negative with the
    named diagnostic before reporting a qualified control.
    """
    healthy = '''
/// Copy an ordinary scalar without an unnecessary trait call.
#[must_use]
pub const fn copy_tick(value: u64) -> u64 {
    value
}

/// Produce two owned values when the contract requires both outputs.
#[must_use]
pub fn two_owned<T: Clone>(value: T) -> (T, T) {
    (value.clone(), value)
}
'''
    original = "pub const fn copy_tick(value: u64) -> u64 {\n    value\n}"
    if healthy.count(original) != 1:
        raise ENV.Incomplete("Clone control must select exactly one scalar body.")
    negatives = tuple(
        (label, healthy.replace(original,
         "pub fn copy_tick(value: u64) -> u64 {\n    " + expression + "\n}", 1),
         "clippy::clone_on_copy")
        for label, expression in (
            ("clone-on-copy-method-negative", "value.clone()"),
            ("clone-on-copy-ufcs-negative", "Clone::clone(&value)"),
        )
    )
    return healthy, negatives



def future_policy_controls() -> tuple[str, tuple[tuple[str, str, str], ...]]:
    """Distinguish deliberate unpolled cancellation from implicit future loss.

    This std-only compiler fixture establishes no task settlement or effect
    completion. In particular, dropping a spawned task handle has other semantics.
    """
    healthy = '''
/// Transfer the future to its next owner rather than silently discard it.
#[must_use]
pub fn forward_future<F: Future>(future: F) -> F {
    future
}

/// Deliberately cancel an unpolled future whose cleanup contract permits Drop.
pub fn cancel_unpolled_future<F: Future>(future: F) {
    drop(future);
}
'''
    original = "drop(future);"
    if healthy.count(original) != 1:
        raise ENV.Incomplete("Future control must select exactly one disposal.")
    negative = healthy.replace(original, "let _ = future;", 1)
    return healthy, (("future-implicit-discard-negative", negative,
                      "clippy::let_underscore_future"),)


class WindowsReleaseRole(NamedTuple):
    """Checked source binding for one selected executable, not runtime qualification."""

    role: str
    artifact: str
    package: str
    cargo_manifest: str
    entry_source: str
    cargo_target: str
    required_features: tuple[str, ...]
    subsystem: str
    source_state: str
    activation_owner: str
    entry_scope: str
    preentry_owner: str
    runtime_policy: str


class WindowsAllocationObserverRole(NamedTuple):
    """Closed direct-rustc diagnostic attribution, never a Cargo binary role."""

    role: str
    image_pattern: str
    symbols_pattern: str
    entry_source: str
    producer: str
    receiver: str
    library_owner: str
    target: str
    profiles: tuple[str, ...]
    subsystem: str
    source_state: str
    activation_owner: str
    entry_scope: str
    preentry_owner: str
    runtime_policy: str


class WindowsAllocationManagedRole(NamedTuple):
    """Generated source attribution, not an emitted-image or CLR policy claim."""

    role: str
    artifact: str
    source_owner: str
    producer: str
    receiver: str
    execution_host: str
    source_state: str
    entry_scope: str
    runtime_policy: str


class WindowsEngineDiagnosticRole(NamedTuple):
    """One direct-rustc Engine test helper, without product or native credit."""

    role: str
    artifact: str
    image_class: str
    entry_source: str
    producer: str
    exporter: str
    receiver: str
    target: str
    profile: str
    target_cpu: str
    subsystem: str
    source_state: str
    activation_owner: str
    entry_scope: str
    preentry_owner: str
    runtime_policy: str


class WindowsEngineSelectedRole(NamedTuple):
    """Source-only image or managed-observer input in the Engine native lane."""

    role: str
    artifact: str
    image_class: str
    source_owner: str
    producer: str
    receiver: str
    target_cpu: str
    feature_profiles: tuple[str, ...]
    module_build_inputs_to_reconcile: tuple[str, ...]
    source_state: str
    activation_owner: str
    observed_evidence: str
    required_evidence: str


class WindowsServiceLibtestRole(NamedTuple):
    """Source-only Cargo libtest attribution, separate from both SCM fixture hosts."""

    role: str
    artifact_pattern: str
    image_class: str
    package: str
    cargo_manifest: str
    entry_source: str
    producer: str
    receiver: str
    target: str
    profile: str
    features: tuple[str, ...]
    dependency_scope: str
    module_build_inputs_to_reconcile: tuple[str, ...]
    source_state: str
    activation_owner: str
    preentry_owner: str
    observed_evidence: str
    required_evidence: str


class WindowsMsixInertRole(NamedTuple):
    """The ScmFixture application's current C and package source, not its built PE."""

    role: str
    artifact: str
    image_class: str
    target: str
    entry_source: str
    entry_symbol: str
    baseline_inputs: tuple[str, ...]
    v3_source: str
    v3_symbol: str
    intended_baseline_cpu: str
    intended_v3_cpu: str
    build_recipe_source: str
    build_recipe_state: str
    manifest_source: str
    payload_producer: str
    package_consumer: str
    source_state: str
    activation_owner: str
    observed_evidence: str
    required_evidence: str


class WindowsPrestartIdentityRole(NamedTuple):
    """Selected source chain of the pre-start identity child, not its loaded images."""

    role: str
    host_image: str
    host_owner: str
    launch_source: str
    entry_script: str
    imported_module: str
    helper_artifact: str
    intended_helper_source: str
    source_state: str
    build_recipe_state: str
    observed_evidence: str
    required_evidence: str


class WindowsPrestartDeploymentOwnerRole(NamedTuple):
    """Candidate authoring/host sources with only a test-composed path."""

    role: str
    image_class: str
    intended_entry_name: str
    renderer_source: str
    template_source: str
    mapped_attempt_source: str
    activation_publisher_source: str
    declared_session_module: str
    session_module_source: str
    child_module_source: str
    helper_recipe_source: str
    helper_actor_source: str
    helper_observer_source: str
    helper_archive_source: str
    helper_scm_source: str
    helper_build_state: str
    guest_activation_state: str
    downstream_module_state: str
    source_state: str
    observed_evidence: str
    required_evidence: str


class WindowsPrestartGuardianRole(NamedTuple):
    """Test-composed guardian Add-Type source route, not an emitted CLR image."""

    role: str
    image_class: str
    host_image: str
    guardian_script_source: str
    actor_source: str
    archive_source: str
    observer_source: str
    scm_source: str
    job_source: str
    assembly_state: str
    launch_state: str
    source_state: str
    observed_evidence: str
    required_evidence: str


class WindowsPrestartWatchdogRelayRole(NamedTuple):
    """Test-composed source chain, not an emitted watchdog or loaded module."""

    role: str
    artifact: str
    image_class: str
    intended_csharp_sources: tuple[str, ...]
    watchdog_source: str
    watchdog_recipe_source: str
    guardian_source: str
    relay_module_source: str
    activation_module_source: str
    relay_entry_producer_source: str
    managed_host: str
    build_state: str
    launch_state: str
    source_state: str
    observed_evidence: str
    required_evidence: str


class WindowsPrestartObserverFixtureRole(NamedTuple):
    """Fixture-generated C# observer source route, not an admitted emitted EXE."""

    role: str
    artifact: str
    image_class: str
    producer_source: str
    launcher_host_sources: tuple[str, ...]
    consumer_module_source: str
    launcher_source: str
    compiler_flags: tuple[str, ...]
    compiler_references: tuple[str, ...]
    compiler_state: str
    host_state: str
    launch_state: str
    source_state: str
    observed_evidence: str
    required_evidence: str


class WindowsEventResourceRole(NamedTuple):
    """One optional lab resource image, without an executable-policy claim."""

    role: str
    artifact: str
    image_class: str
    target: str
    producer: str
    reader: str
    payload_consumer: str
    package_consumer: str
    selection: str
    source_state: str
    activation_owner: str
    entry_scope: str
    runtime_policy: str


WINDOWS_ALLOCATION_HOST_ROLE: dict[str, str] = {
    "role": "time-domain-allocation-powershell-host",
    "artifact": "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
    "producer": "os-installed-WindowsPowerShell",
    "receiver": "scripts/verify-time-domain-windows-allocation.py::native",
    "source_state": "os-owned-native-hash-only",
    "runtime_policy": "pending-host-and-CLR-qualification",
}


def allocation_managed_source_bytes(source: bytes) -> tuple[bytes, bytes]:
    """Extract the one literal PowerShell script and its one Add-Type C# input."""
    if type(source) is not bytes or not 0 < len(source) <= WINDOWS_ALLOCATION_ROLE_SOURCES[
            "scripts/verify-time-domain-windows-allocation.py"]:
        raise ENV.Incomplete("Allocation managed producer source is not bounded bytes.")
    try:
        tree: ast.Module = ast.parse(source.decode("utf-8"))
    except (UnicodeError, SyntaxError) as error:
        raise ENV.Incomplete("Allocation managed producer source is invalid Python.") from error
    definitions: list[ast.Assign] = [node for node in tree.body if isinstance(node, ast.Assign)
                                     and any(isinstance(target, ast.Name) and target.id == "NATIVE_SUPERVISOR"
                                             for target in node.targets)]
    if (len(definitions) != 1 or len(definitions[0].targets) != 1
            or not isinstance(definitions[0].targets[0], ast.Name)
            or not isinstance(definitions[0].value, ast.Constant)
            or type(definitions[0].value.value) is not str):
        raise ENV.Incomplete("Allocation supervisor must have one literal source definition.")
    supervisor: str = definitions[0].value.value
    native_functions: list[ast.FunctionDef] = [node for node in tree.body
                                               if isinstance(node, ast.FunctionDef) and node.name == "native"]
    if len(native_functions) != 1:
        raise ENV.Incomplete("Allocation managed producer has no unique native receiving owner.")
    host_assignments: list[ast.Assign] = [node for node in ast.walk(native_functions[0])
                                          if isinstance(node, ast.Assign)
                                          and len(node.targets) == 1
                                          and isinstance(node.targets[0], ast.Name)
                                          and node.targets[0].id == "powershell"]
    host_expression: ast.expr = ast.parse(
        'Path("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe")', mode="eval").body
    launches: list[ast.Call] = [node for node in ast.walk(native_functions[0])
                                if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                                and isinstance(node.func.value, ast.Name) and node.func.value.id == "ENV"
                                and node.func.attr == "run"]
    launch_expression: ast.expr = ast.parse(
        '[str(powershell), "-NoLogo", "-NoProfile", "-NonInteractive", "-File", '
        'windows_path(supervisor), "-RequestPath", windows_path(request)]', mode="eval").body
    if (len(host_assignments) != 1 or ast.dump(host_assignments[0].value) != ast.dump(host_expression)
            or len(launches) != 1 or len(launches[0].args) != 1
            or ast.dump(launches[0].args[0]) != ast.dump(launch_expression)):
        raise ENV.Incomplete("Allocation native owner does not launch the checked OS host and supervisor.")
    supervisor_assignments: list[ast.Assign] = [node for node in ast.walk(native_functions[0])
                                                if isinstance(node, ast.Assign)
                                                and len(node.targets) == 1
                                                and isinstance(node.targets[0], ast.Name)
                                                and node.targets[0].id == "supervisor"]
    supervisor_expression: ast.expr = ast.parse('directory / "native-supervisor.ps1"', mode="eval").body
    if (len(supervisor_assignments) != 1
            or ast.dump(supervisor_assignments[0].value) != ast.dump(supervisor_expression)):
        raise ENV.Incomplete("Allocation native owner does not stage the checked supervisor artifact.")
    writes: list[ast.Call] = [node for node in ast.walk(native_functions[0]) if isinstance(node, ast.Call)
                              and isinstance(node.func, ast.Attribute) and node.func.attr == "write_text"
                              and isinstance(node.func.value, ast.Name) and node.func.value.id == "supervisor"]
    if (len(writes) != 1 or len(writes[0].args) != 1 or not isinstance(writes[0].args[0], ast.Name)
            or writes[0].args[0].id != "NATIVE_SUPERVISOR"
            or len(writes[0].keywords) != 1 or writes[0].keywords[0].arg != "encoding"
            or not isinstance(writes[0].keywords[0].value, ast.Constant)
            or writes[0].keywords[0].value.value != "utf-8"):
        raise ENV.Incomplete("Allocation native owner does not write the checked literal supervisor.")
    opening: str = "\n    Add-Type -OutputAssembly $adapterPath -OutputType Library -TypeDefinition @'\n"
    closing: str = "\n'@\n    $report.adapter_sha256"
    load: str = "\n    Add-Type -Path $adapterPath\n"
    if (supervisor.count(opening) != 1 or supervisor.count(closing) != 1
            or supervisor.count(load) != 1
            or supervisor.count("Add-Type ") != 2
            or supervisor.count("$adapterPath = Join-Path $destination 'native-supervisor-adapter.dll'") != 1
            or supervisor.count("@'") != 1 or supervisor.count("'@") != 1
            or '@"' in supervisor or '"@' in supervisor
            or "<#" in supervisor or "#>" in supervisor):
        raise ENV.Incomplete("Allocation Add-Type source or generated adapter relationship changed.")
    start: int = supervisor.index(opening) + len(opening)
    end: int = supervisor.index(closing)
    if (not start < end < supervisor.index(load)
            or not supervisor[start:end].startswith("using System;\n")
            or "public static class NevroTickAllocationSupervisor" not in supervisor[start:end]):
        raise ENV.Incomplete("Allocation Add-Type source does not precede its checked load.")
    return supervisor.encode("utf-8"), supervisor[start:end].encode("utf-8")


def windows_allocation_managed_roles(root: Path, inventory: dict | None = None, *,
                                     source_snapshot: dict[str, bytes] | None = None
                                     ) -> tuple[WindowsAllocationManagedRole, WindowsAllocationManagedRole]:
    """Admit distinct generated supervisor and Add-Type source roles."""
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_ALLOCATION_ROLE_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_ALLOCATION_ROLE_SOURCES):
        raise ENV.Incomplete("Allocation managed source snapshot differs from its fixed roster.")
    source: bytes = source_snapshot["scripts/verify-time-domain-windows-allocation.py"]
    allocation_managed_source_bytes(source)
    if inventory is None:
        payload: bytes = _windows_role_source_bytes(
            root, "policy/verification-manifest.toml", maximum=512 * 1024)
        try:
            inventory = tomllib.loads(payload.decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Allocation managed role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Allocation managed role inventory must be a table.")
    runner: str = "scripts/verify-time-domain-windows-allocation.py"
    host: str = "os-owned-WindowsPowerShell-native-hash-only"
    expected: tuple[WindowsAllocationManagedRole, WindowsAllocationManagedRole] = (
        WindowsAllocationManagedRole(
            "time-domain-allocation-supervisor", "native-supervisor.ps1", runner + "::NATIVE_SUPERVISOR",
            runner + "::native", "WindowsPowerShell::-File", host, "generated-fixture",
            "literal-powershell-source-only", "pending-managed-host-native-qualification"),
        WindowsAllocationManagedRole(
            "time-domain-allocation-adapter", "native-supervisor-adapter.dll",
            runner + "::NATIVE_SUPERVISOR::Add-Type-TypeDefinition",
            "NATIVE_SUPERVISOR::Add-Type-OutputAssembly", "NATIVE_SUPERVISOR::Add-Type-Path",
            host, "generated-fixture", "literal-csharp-source-only",
            "pending-emitted-dll-and-clr-qualification"),
    )
    section: object = inventory.get("windows_allocation_managed_roles")
    wanted: dict[str, object] = {"schema_version": 1,
                                 "scope": "generated-allocation-managed-source-binding",
                                 "host": WINDOWS_ALLOCATION_HOST_ROLE,
                                 "roles": [dict(role._asdict()) for role in expected]}
    if (type(section) is not dict
            or type(section.get("schema_version")) is not int
            or section != wanted):
        raise ENV.Incomplete("Allocation managed roles differ from their closed source binding.")
    return expected


def windows_event_resource_role(root: Path, inventory: dict | None = None, *,
                                source_snapshot: dict[str, bytes] | None = None
                                ) -> WindowsEventResourceRole:
    """Bind the optional no-code fixture's checked sources and selected routes."""
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_EVENT_RESOURCE_ROLE_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_EVENT_RESOURCE_ROLE_SOURCES):
        raise ENV.Incomplete("Event resource role source roster differs from its fixed inputs.")
    for name, maximum in WINDOWS_EVENT_RESOURCE_ROLE_SOURCES.items():
        payload: object = source_snapshot[name]
        if type(payload) is not bytes or not 0 < len(payload) <= maximum:
            raise ENV.Incomplete("Event resource role source is not bounded immutable bytes.")

    def module(name: str) -> ast.Module:
        try:
            return ast.parse(source_snapshot[name].decode("utf-8"))
        except (UnicodeError, SyntaxError) as error:
            raise ENV.Incomplete("Event resource role source is invalid Python.") from error

    def function(tree: ast.Module, name: str) -> ast.FunctionDef:
        matches: list[ast.FunctionDef] = [node for node in tree.body
                                          if isinstance(node, ast.FunctionDef) and node.name == name]
        if len(matches) != 1:
            raise ENV.Incomplete("Event resource role source owner is missing or duplicated.")
        return matches[0]

    def constant(tree: ast.Module, name: str) -> object:
        matches: list[ast.expr] = [node.value for node in tree.body
                                   if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
                                   and node.target.id == name and node.value is not None]
        matches += [node.value for node in tree.body if isinstance(node, ast.Assign)
                    and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name)
                    and node.targets[0].id == name]
        if len(matches) != 1:
            raise ENV.Incomplete("Event resource role source constant is missing or duplicated.")
        try:
            return ast.literal_eval(matches[0])
        except (ValueError, TypeError, RecursionError) as error:
            raise ENV.Incomplete("Event resource role source constant is not literal.") from error

    def call_count(owner: ast.FunctionDef, name: str) -> int:
        return sum(isinstance(node, ast.Call) and isinstance(node.func, ast.Name)
                   and node.func.id == name for node in ast.walk(owner))

    def imports(tree: ast.Module, name: str) -> int:
        return sum(isinstance(node, ast.ImportFrom) and node.module == "metadata.event_resource_pe"
                   and any(item.name == name and item.asname is None for item in node.names)
                   for node in tree.body)

    builder: ast.Module = module("metadata/build_event_resource.py")
    reader: ast.Module = module("metadata/event_resource_pe.py")
    payload_owner: ast.Module = module("tools/windows-service-fixture/msix/prepare_payload.py")
    package_owner: ast.Module = module("tools/windows-service-fixture/msix/check_package.py")
    flags: tuple[str, ...] = ("-flavor", "link", "/dll", "/noentry", "/machine:x64",
                              "/nodefaultlib", "/manifest:no", "/noimplib", "/timestamp:0",
                              "/threads:1", "/WX")
    if (constant(builder, "TARGET") != "x86_64-pc-windows-msvc"
            or constant(builder, "LINK_FLAGS") != flags
            or constant(builder, "MANIFEST") != "authoring/service-events.man"
            or constant(payload_owner, "EVENT_RESOURCE_FILE") != "nevrotick-test-events.dll"
            or constant(package_owner, "EVENT_RESOURCE") != "nevrotick-test-events.dll"):
        raise ENV.Incomplete("Event resource role target, no-code link or filename changed.")
    build: ast.FunctionDef = function(builder, "build_event_resource")
    link: ast.FunctionDef = function(builder, "_link")
    resource_reader: ast.FunctionDef = function(reader, "read_resource_dll")
    function(reader, "_pe_resource_section")
    payload_reader: ast.FunctionDef = function(payload_owner, "event_resource_image")
    payload_main: ast.FunctionDef = function(payload_owner, "main")
    package_main: ast.FunctionDef = function(package_owner, "main")
    link_argv: ast.stmt = ast.parse(
        'argv = [str(linker), *LINK_FLAGS, "/out:" + name, "service-events.res"]').body[0]
    reader_entry: ast.stmt = ast.parse('section = _pe_resource_section(data)').body[0]
    staged_image: ast.stmt = ast.parse(
        '_write_payload(staging, provider.package_resource_file, image)').body[0]
    checked_payload: ast.expr = ast.parse(
        'verify_event_resources(provider, read_resource_dll(image))', mode="eval").body
    if (call_count(build, "_link") != 1 or call_count(build, "read_resource_dll") != 1
            or call_count(build, "_write_payload") != 2
            or imports(builder, "read_resource_dll") != 1
            or imports(payload_owner, "read_resource_dll") != 1
            or not any(ast.dump(node) == ast.dump(link_argv) for node in ast.walk(link))
            or sum(isinstance(node, ast.Name) and node.id == "argv" and isinstance(node.ctx, ast.Store)
                   for node in ast.walk(link)) != 1
            or any(isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                   and isinstance(node.func.value, ast.Name) and node.func.value.id == "argv"
                   and node.func.attr in {"append", "extend", "insert", "remove", "clear", "pop"}
                   for node in ast.walk(link))
            or not any(ast.dump(node) == ast.dump(staged_image) for node in ast.walk(build))
            or call_count(resource_reader, "_pe_resource_section") != 1
            or len(resource_reader.body) < 2
            or not isinstance(resource_reader.body[0], ast.Expr)
            or not isinstance(resource_reader.body[0].value, ast.Constant)
            or type(resource_reader.body[0].value.value) is not str
            or ast.dump(resource_reader.body[1]) != ast.dump(reader_entry)
            or call_count(payload_reader, "read_resource_dll") != 1
            or not any(ast.dump(node) == ast.dump(checked_payload) for node in ast.walk(payload_reader))):
        raise ENV.Incomplete("Event resource role producer or no-code reader relationship changed.")
    selected_payload: ast.stmt = ast.parse(
        'payload[EVENT_RESOURCE_FILE] = event_resource_image(*event_inputs, event_source)').body[0]
    selected_package: ast.expr = ast.parse(
        'BASE_PAYLOAD | {EVENT_RESOURCE} if args.include_event_resource else BASE_PAYLOAD', mode="eval").body
    base_payload: list[ast.expr] = [node.value for node in package_owner.body
                                    if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
                                    and node.target.id == "BASE_PAYLOAD" and node.value is not None]
    event_assignments: list[ast.Assign] = [node for node in ast.walk(payload_main)
                                           if isinstance(node, ast.Assign)
                                           and any(isinstance(target, ast.Subscript)
                                                   and isinstance(target.value, ast.Name)
                                                   and target.value.id == "payload"
                                                   and isinstance(target.slice, ast.Name)
                                                   and target.slice.id == "EVENT_RESOURCE_FILE"
                                                   for target in node.targets)]
    selected_options: list[ast.Call] = [node for node in ast.walk(package_main)
                                        if isinstance(node, ast.Call)
                                        and isinstance(node.func, ast.Attribute)
                                        and node.func.attr == "add_argument"
                                        and node.args and isinstance(node.args[0], ast.Constant)
                                        and node.args[0].value == "--include-event-resource"]
    parse_calls: list[ast.Call] = [node for node in ast.walk(package_main)
                                   if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                                   and isinstance(node.func.value, ast.Name) and node.func.value.id == "cli"
                                   and node.func.attr == "parse_args"]
    if (not any(isinstance(node, ast.If)
                and ast.dump(node.test) == ast.dump(ast.parse('event_inputs is not None', mode="eval").body)
                and any(ast.dump(statement) == ast.dump(selected_payload) for statement in node.body)
                for node in ast.walk(payload_main))
            or len(event_assignments) != 1
            or len(base_payload) != 1
            or any(isinstance(node, ast.Name) and node.id == "EVENT_RESOURCE"
                   or isinstance(node, ast.Constant) and node.value == "nevrotick-test-events.dll"
                   for node in ast.walk(base_payload[0]))
            or not any(isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
                       and node.target.id == "payload_names" and node.value is not None
                       and ast.dump(node.value) == ast.dump(selected_package)
                       for node in ast.walk(package_main))
            or len(selected_options) != 1 or len(selected_options[0].args) != 1
            or {keyword.arg for keyword in selected_options[0].keywords} != {"action", "help"}
            or not any(keyword.arg == "action" and isinstance(keyword.value, ast.Constant)
                       and keyword.value.value == "store_true"
                       for keyword in selected_options[0].keywords)
            or len(parse_calls) != 1 or parse_calls[0].args or parse_calls[0].keywords
            or sum(isinstance(node, ast.Attribute) and node.attr == "include_event_resource"
                   for node in ast.walk(package_main)) != 1
            or any(isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                   and node.func.attr == "set_defaults" for node in ast.walk(package_main))):
        raise ENV.Incomplete("Event resource role optional payload or package route changed.")
    try:
        product: dict = tomllib.loads(source_snapshot["metadata/product.toml"].decode("utf-8"))
    except (UnicodeError, ValueError) as error:
        raise ENV.Incomplete("Event resource default metadata is invalid UTF-8 TOML.") from error
    diagnostics: object = product.get("diagnostics")
    pending: object = product.get("pending")
    provider_rows: list[dict] = ([row for row in pending if type(row) is dict
                                  and row.get("path") == "diagnostics.provider"]
                                 if type(pending) is list else [])
    if ((diagnostics is not None and (type(diagnostics) is not dict or "event_provider" in diagnostics))
            or len(provider_rows) != 1 or provider_rows[0].get("owner") != "W11-W08"
            or provider_rows[0].get("required_stage") != "release"):
        raise ENV.Incomplete("Event resource default provider is no longer pending and unselected.")
    if inventory is None:
        payload: bytes = _windows_role_source_bytes(
            root, "policy/verification-manifest.toml", maximum=512 * 1024)
        try:
            inventory = tomllib.loads(payload.decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Event resource role inventory is invalid UTF-8 TOML.") from error
    expected: WindowsEventResourceRole = WindowsEventResourceRole(
        "lab-event-resource", "nevrotick-test-events.dll", "resource-only-dll",
        "x86_64-pc-windows-msvc", "metadata/build_event_resource.py::build_event_resource",
        "metadata/event_resource_pe.py::read_resource_dll",
        "tools/windows-service-fixture/msix/prepare_payload.py::event_resource_image",
        "tools/windows-service-fixture/msix/check_package.py::--include-event-resource",
        "explicit-laboratory-profile-only", "fixture", "W11-W08/W11-W10-resource-consumer",
        "unsigned-no-code-resource-source-only", "pending-signed-installed-resource-qualification")
    section: object = inventory.get("windows_event_resource_role") if type(inventory) is dict else None
    wanted: dict[str, object] = {"schema_version": 1,
                                 "scope": "optional-laboratory-event-resource-source-binding",
                                 **expected._asdict()}
    if type(section) is not dict or type(section.get("schema_version")) is not int or section != wanted:
        raise ENV.Incomplete("Event resource role differs from its closed fixture-only source binding.")
    return expected


def windows_allocation_observer_role(root: Path, inventory: dict | None = None, *,
                                     source_snapshot: dict[str, bytes] | None = None
                                     ) -> WindowsAllocationObserverRole:
    """Admit one generated observer role and its bounded immutable source inputs."""
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_ALLOCATION_ROLE_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_ALLOCATION_ROLE_SOURCES):
        raise ENV.Incomplete("Allocation role source snapshot differs from its fixed roster.")
    for name, maximum in WINDOWS_ALLOCATION_ROLE_SOURCES.items():
        payload: object = source_snapshot[name]
        if type(payload) is not bytes or not 0 < len(payload) <= maximum:
            raise ENV.Incomplete("Allocation role source snapshot is not bounded immutable bytes.")
    if inventory is None:
        payload: bytes = _windows_role_source_bytes(
            root, "policy/verification-manifest.toml", maximum=512 * 1024)
        try:
            inventory = tomllib.loads(payload.decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Allocation role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Allocation role inventory must be a table.")
    expected: WindowsAllocationObserverRole = WindowsAllocationObserverRole(
        "time-domain-allocation-observer", r"NevroTick-[0-9a-f]{32}\.exe",
        r"NevroTick-[0-9a-f]{32}\.pdb", "policy/time-domain-windows-allocation-observer.rs",
        "scripts/verify-time-domain-windows-allocation.py::build",
        "scripts/verify-time-domain-windows-allocation.py::native", "time-domain",
        "x86_64-pc-windows-msvc", ("debug", "release", "verify-release"), "console",
        "fixture", "ordinary-user-supervisor", "rust-entry-source-only", "toolchain",
        "pending-complete-role-qualification")
    section: object = inventory.get("windows_allocation_observer_role")
    wanted: dict[str, object] = dict(expected._asdict())
    wanted["profiles"] = list(expected.profiles)
    if (type(section) is not dict or set(section) != {"schema_version", "scope", *wanted}
            or type(section.get("schema_version")) is not int or section["schema_version"] != 1
            or section.get("scope") != "direct-rustc-allocation-diagnostic-source-binding"
            or section != {"schema_version": 1,
                           "scope": "direct-rustc-allocation-diagnostic-source-binding", **wanted}):
        raise ENV.Incomplete("Allocation observer role differs from its closed source binding.")
    return expected


def windows_engine_diagnostic_roles(root: Path, inventory: dict | None = None, *,
                                    source_snapshot: dict[str, bytes] | None = None
                                    ) -> dict[str, WindowsEngineDiagnosticRole]:
    """Bind three test helpers to the direct-rustc build/export/native child recipe.

    The source-span pins deliberately require review when these producer or
    consumer functions change. They do not qualify emitted images, linked modules
    or effective Windows process policy.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_ENGINE_HELPER_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_ENGINE_HELPER_SOURCES):
        raise ENV.Incomplete("Engine helper source snapshot differs from its fixed source roster.")
    for name, maximum in WINDOWS_ENGINE_HELPER_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Engine helper source is stale or not bounded immutable bytes.")
    script: bytes = source_snapshot["scripts/verify-engine-native.py"]
    if hashlib.sha256(script).hexdigest() != (
        "bfa601219e51a1fbcff76cf236b6089ee044fb16863848b853d22206d687e3f9"
    ):
        raise ENV.Incomplete("Engine helper producer source changed; re-review its closed role binding.")
    try:
        tree: ast.Module = ast.parse(script.decode("utf-8"))
    except (UnicodeError, SyntaxError) as error:
        raise ENV.Incomplete("Engine helper producer is invalid UTF-8 Python.") from error
    literals: dict[str, object] = {}
    name: str
    for name in ("SELF", "LAUNCHER", "CPU", "TARGET", "CONTROL_SOURCE", "WATCH_ACTOR"):
        assignments: list[ast.Assign] = [
            node for node in tree.body if isinstance(node, ast.Assign)
            and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name)
            and node.targets[0].id == name
        ]
        if (len(assignments) != 1 or not isinstance(assignments[0].value, ast.Constant)
                or type(assignments[0].value.value) is not str):
            raise ENV.Incomplete("Engine helper source owner is missing a unique literal.")
        literals[name] = assignments[0].value.value
    actor: str = "tools/windows-service-fixture/msix/prestart_actor_token.cs"
    if (literals["WATCH_ACTOR"] != actor or hashlib.sha256(source_snapshot[actor]).hexdigest()
            != "b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1"):
        raise ENV.Incomplete("Engine supervisor ordinary-user token verifier changed.")
    if (literals["SELF"] != "scripts/verify-engine-native.py"
            or literals["LAUNCHER"] != "tools/windows-sandbox/gated-console-launcher.rs"
            or literals["CPU"] != "tools/windows-sandbox/cpu-os-v3-admission.rs"
            or literals["TARGET"] != "x86_64-pc-windows-msvc"
            or hashlib.sha256(literals["CONTROL_SOURCE"].encode("utf-8")).hexdigest()
            != "d8e6765a607e43f388b4e762f089d5241658f4e49ec7a2689592b2f0affc8e46"):
        raise ENV.Incomplete("Engine helper literal source or target differs from the admitted recipe.")
    extras: list[ast.Assign] = [
        node for node in tree.body if isinstance(node, ast.Assign)
        and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name)
        and node.targets[0].id == "EXTRAS"
    ]
    if (len(extras) != 1 or not isinstance(extras[0].value, ast.Tuple)
            or not {"SELF", "LAUNCHER", "CPU", "WATCH_ACTOR"}.issubset(
                {item.id for item in extras[0].value.elts if isinstance(item, ast.Name)})):
        raise ENV.Incomplete("Engine build no longer freezes the launcher, CPU probe, actor and producer.")
    # These exact spans cover: v3 product versus x86-64 diagnostic substitution,
    # release-profile direct rustc, literal control generation, three-name image
    # map, complete export pair, fixed native child selection and staged copy.
    recipe_spans: dict[str, str] = {
        "build": "bd5c37f8310cf0e0d0b452e5b043f602605dc804635b50cc579a5e7e12d19f13",
        "export_build_artifacts": "ceb690f05846d41341f6d43a05fa0e45746bd9909c116230f52a4c118a2d9f09",
        "mode_profile": "3703b25c56f36e078dd2094c4335e96e7212c47dd1baac167aab0b3ab4b4d385",
        "watch_request_reader": "71503eba48fc89e2507791b6feeb690ba6a1e679982b1e388ac999738456cd5c",
        "validate_history_watch": "4add2cef654b5d017313e25532052c652324444ea57a9579683ff36341ba78c5",
        "native_supervisor": "8cfe3cd74e87cb71fc9c423d76bfe110eaa773756a30fe602575ecb9533f805c",
        "native": "bf504be8fb6bd8ff69681a5d888dfdec94e9505c72be2ce14c1244ac02750f33",
    }
    lines: list[bytes] = script.splitlines(keepends=True)
    for name, digest in recipe_spans.items():
        functions: list[ast.FunctionDef] = [node for node in tree.body
                                            if isinstance(node, ast.FunctionDef) and node.name == name]
        if (len(functions) != 1 or hashlib.sha256(b"".join(
                lines[functions[0].lineno - 1:functions[0].end_lineno])).hexdigest() != digest):
            raise ENV.Incomplete("Engine helper build/export/native recipe changed; re-review its source binding.")
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Engine helper role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Engine helper role inventory must be a table.")
    owner: str = "scripts/verify-engine-native.py"
    common: dict[str, str] = {
        "image_class": "direct-rustc-diagnostic-exe", "producer": owner + "::build",
        "exporter": owner + "::export_build_artifacts", "target": "x86_64-pc-windows-msvc",
        "profile": "release", "target_cpu": "x86-64", "subsystem": "console",
        "source_state": "fixture", "activation_owner": "ordinary-user-native-supervisor",
        "entry_scope": "rust-entry-source-only", "preentry_owner": "toolchain",
        "runtime_policy": "pending-complete-role-qualification",
    }
    expected: dict[str, WindowsEngineDiagnosticRole] = {
        "gated-launcher": WindowsEngineDiagnosticRole(
            "gated-launcher", "gated-launcher.exe", common["image_class"], literals["LAUNCHER"],
            common["producer"], common["exporter"], owner + "::native/launcher",
            common["target"], common["profile"], common["target_cpu"], common["subsystem"],
            common["source_state"], common["activation_owner"], common["entry_scope"],
            common["preentry_owner"], common["runtime_policy"]),
        "cpu-v3-probe": WindowsEngineDiagnosticRole(
            "cpu-v3-probe", "cpu-v3-probe.exe", common["image_class"], literals["CPU"],
            common["producer"], common["exporter"], owner + "::native/fixed-child",
            common["target"], common["profile"], common["target_cpu"], common["subsystem"],
            common["source_state"], common["activation_owner"], common["entry_scope"],
            common["preentry_owner"], common["runtime_policy"]),
        "gate-control": WindowsEngineDiagnosticRole(
            "gate-control", "gate-control.exe", common["image_class"], owner + "::CONTROL_SOURCE",
            common["producer"], common["exporter"], owner + "::native/fixed-child",
            common["target"], common["profile"], common["target_cpu"], common["subsystem"],
            common["source_state"], common["activation_owner"], common["entry_scope"],
            common["preentry_owner"], common["runtime_policy"]),
    }
    section: object = inventory.get("windows_engine_diagnostic_roles")
    wanted: dict[str, object] = {"schema_version": 1,
                                 "scope": "direct-rustc-engine-diagnostic-source-binding",
                                 "product_target_cpu": "x86-64-v3",
                                 "roles": [dict(role._asdict()) for role in expected.values()]}
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != wanted):
        raise ENV.Incomplete("Engine diagnostic roles differ from their closed source binding.")
    return expected


def windows_engine_selected_roles(root: Path, inventory: dict | None = None, *,
                                  source_snapshot: dict[str, bytes] | None = None
                                  ) -> dict[str, WindowsEngineSelectedRole]:
    """Bind the two alternative Engine images and their distinct managed observer.

    The existing helper and allocation readers own their producers. This table
    names additional build-input owners; it is not an emitted/loaded module graph
    or native mitigation result. The two main images are alternatives per run.
    """
    windows_engine_diagnostic_roles(root, inventory, source_snapshot=source_snapshot)
    # Allocation's generated template is admitted by its separate managed-role
    # reader in read_configuration; this row never promotes that host evidence.
    manifest_name: str = "crates/nevrotick-engine/Cargo.toml"
    manifest_source: object = (source_snapshot.get(manifest_name)
                               if source_snapshot is not None else _windows_role_source_bytes(
                                   root, manifest_name, maximum=64 * 1024))
    if type(manifest_source) is not bytes:
        raise ENV.Incomplete("Engine selected-image Cargo snapshot is not immutable bytes.")
    try:
        manifest: dict = tomllib.loads(manifest_source.decode("utf-8"))
    except (UnicodeError, ValueError) as error:
        raise ENV.Incomplete("Engine selected-image Cargo source is invalid UTF-8 TOML.") from error
    package: object = manifest.get("package")
    if (type(package) is not dict or package.get("name") != "nevrotick-engine"
            or "autolib" in package or "lib" in manifest):
        raise ENV.Incomplete("Engine selected-image implicit libtest target differs from Cargo source.")
    for name in ("crates/nevrotick-engine/src/lib.rs",
                 "tools/windows-sandbox/engine-facade-consumer.rs"):
        maximum: int = WINDOWS_ENGINE_HELPER_SOURCES[name]
        current: bytes = _windows_role_source_bytes(root, name, maximum=maximum)
        if (source_snapshot is not None
                and (type(source_snapshot.get(name)) is not bytes or source_snapshot[name] != current)):
            raise ENV.Incomplete("Engine selected-image source changed after its bounded snapshot.")
    common_features: tuple[str, ...] = ("no-default-features", "ke-association-prototype")
    image_evidence: str = "exact-emitted-and-loaded-modules-plus-effective-native-policy-pending"
    managed_evidence: str = "exact-host-clr-and-emitted-adapter-native-policy-pending"
    expected: dict[str, WindowsEngineSelectedRole] = {
        "engine-tests": WindowsEngineSelectedRole(
            "engine-tests", "engine-tests.exe", "cargo-libtest-exe",
            "crates/nevrotick-engine/src/lib.rs", "scripts/verify-engine-native.py::build",
            "scripts/verify-engine-native.py::native/fixed-child", "x86-64-v3",
            common_features, ("Cargo.toml", "Cargo.lock", "crates/nevrotick-engine/Cargo.toml",
                              "ntp-wire", "time-domain", "windows-platform-native",
                              "optional-rustls-cng-crypto", "optional-rustls-platform-verifier",
                              "prebuilt-rust-std", "prebuilt-msvc-crt", "os-provider-dlls"),
            "fixture", "ordinary-user-native-supervisor", "source-attribution-only", image_evidence),
        "engine-facade-consumer": WindowsEngineSelectedRole(
            "engine-facade-consumer", "engine-facade-consumer.exe",
            "direct-rustc-cargo-linked-exe", "tools/windows-sandbox/engine-facade-consumer.rs",
            "scripts/verify-engine-native.py::build",
            "scripts/verify-engine-native.py::native/fixed-child", "x86-64-v3",
            ("ke-association-prototype",), ("Cargo.toml", "Cargo.lock", "crates/nevrotick-engine/Cargo.toml",
                              "tools/windows-sandbox/engine-facade-consumer.rs",
                              "linked-nevrotick-engine-library", "prebuilt-rust-std",
                              "prebuilt-msvc-crt", "os-provider-dlls"),
            "fixture", "ordinary-user-native-supervisor", "source-attribution-only", image_evidence),
        "engine-powershell-host": WindowsEngineSelectedRole(
            "engine-powershell-host", "powershell.exe", "os-managed-host-exe",
            "os-installed-WindowsPowerShell", "os-installed-WindowsPowerShell",
            "scripts/verify-engine-native.py::native", "os-owned", (),
            ("os-WindowsPowerShell", "os-CLR"),
            "os-owned", "ordinary-user-native-supervisor", "source-attribution-only", managed_evidence),
        "engine-supervisor-script": WindowsEngineSelectedRole(
            "engine-supervisor-script", "supervise.ps1", "generated-powershell-source",
            "scripts/verify-engine-native.py::native_supervisor",
            "scripts/verify-engine-native.py::native",
            "WindowsPowerShell::-File", "os-owned", (),
            ("scripts/verify-engine-native.py", "scripts/verify-time-domain-windows-allocation.py",
             "tools/windows-service-fixture/msix/prestart_actor_token.cs",
             "os-WindowsPowerShell", "os-CLR"),
            "generated-fixture", "ordinary-user-native-supervisor", "source-attribution-only",
            managed_evidence),
        "engine-supervisor-adapter": WindowsEngineSelectedRole(
            "engine-supervisor-adapter", "native-supervisor-adapter.dll", "generated-clr-code-dll",
            "scripts/verify-engine-native.py::native_supervisor",
            "NATIVE_SUPERVISOR::Add-Type-OutputAssembly",
            "NATIVE_SUPERVISOR::Add-Type-Path", "clr-generated-unknown", (),
            ("scripts/verify-engine-native.py", "scripts/verify-time-domain-windows-allocation.py",
             "tools/windows-service-fixture/msix/prestart_actor_token.cs",
             "os-WindowsPowerShell", "os-CLR", "os-csharp-compiler"),
            "generated-fixture", "ordinary-user-native-supervisor", "source-attribution-only",
            managed_evidence),
    }
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Engine selected-role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Engine selected-role inventory must be a table.")
    section: object = inventory.get("windows_engine_selected_roles")
    wanted: dict[str, object] = {
        "schema_version": 1,
        "scope": "engine-native-selected-image-and-managed-observer-source-binding",
        "roles": [{**role._asdict(), "feature_profiles": list(role.feature_profiles),
                   "module_build_inputs_to_reconcile": list(role.module_build_inputs_to_reconcile)}
                  for role in expected.values()],
    }
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != wanted):
        raise ENV.Incomplete("Engine selected image or managed observer differs from its source owner.")
    return expected


def _windows_role_source_bytes(root: Path, name: str, *, maximum: int) -> bytes:
    """Read bounded regular source without following symbolic links.

    Reject redirects and changed file identities. This is admission of the
    selected source paths, not complete source-map or module-closure custody.
    """
    parts: tuple[str, ...] = tuple(name.split("/"))
    directory: int = -1
    descriptor: int = -1
    try:
        if (not root.is_absolute() or root.resolve(strict=True) != root
                or not parts or any(part in {"", ".", ".."} for part in parts)):
            raise ENV.Incomplete("Windows release role source requires canonical checkout paths.")
        directory = os.open(root, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW)
        part: str
        for part in parts[:-1]:
            next_directory: int = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC
                                          | os.O_NOFOLLOW, dir_fd=directory)
            os.close(directory)
            directory = next_directory
        descriptor = os.open(parts[-1], os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW
                             | os.O_NONBLOCK, dir_fd=directory)
        before: os.stat_result = os.fstat(descriptor)
        if not stat.S_ISREG(before.st_mode) or not 0 <= before.st_size <= maximum:
            raise ENV.Incomplete("Windows release role source exceeds its regular-file byte bound.")
        payload: bytes = b""
        while len(payload) <= maximum:
            chunk: bytes = os.read(descriptor, maximum + 1 - len(payload))
            if not chunk:
                break
            payload += chunk
        after: os.stat_result = os.fstat(descriptor)
        named: os.stat_result = os.stat(parts[-1], dir_fd=directory, follow_symlinks=False)
        identity: tuple[int, ...] = (before.st_dev, before.st_ino, before.st_mode,
                                    before.st_size, before.st_mtime_ns, before.st_ctime_ns)
        if (len(payload) != before.st_size or any(
                (item.st_dev, item.st_ino, item.st_mode, item.st_size,
                 item.st_mtime_ns, item.st_ctime_ns) != identity for item in (after, named))):
            raise ENV.Incomplete("Windows release role source changed during admission.")
        return payload
    except OSError as error:
        raise ENV.Incomplete("Windows release role source is missing, redirected or unreadable.") from error
    finally:
        if descriptor >= 0:
            os.close(descriptor)
        if directory >= 0:
            os.close(directory)


def windows_release_role_bindings(root: Path, inventory: dict | None = None, *,
                                  source_snapshot: dict[str, bytes] | None = None
                                  ) -> dict[str, WindowsReleaseRole]:
    """Match only the workspace UI/Observe exports to immutable source bindings."""
    if source_snapshot is not None and (type(source_snapshot) is not dict
                                        or set(source_snapshot) != set(WINDOWS_RELEASE_ROLE_SOURCES)):
        raise ENV.Incomplete("Workspace role source snapshot differs from the fixed source roster.")
    expected: dict[str, WindowsReleaseRole] = {
        "ui": WindowsReleaseRole(
            "ui", "nevrotick-ui.exe", "nevrotick-ui", "crates/nevrotick-ui/Cargo.toml",
            "crates/nevrotick-ui/src/main.rs", "package-default-main", (), "gui", "fixture",
            "entrypoint", "rust-entry-source-only", "scripts/verify.py:compile_ui_entry",
            "pending-complete-role-qualification"),
        "observer": WindowsReleaseRole(
            "observer", "nevrotick-observe.exe", "nevrotick-engine", "crates/nevrotick-engine/Cargo.toml",
            "crates/nevrotick-engine/src/bin/nevrotick-observe.rs", "declared-bin", (), "console", "experiment",
            "entrypoint", "rust-entry-source-only", "toolchain", "pending-complete-role-qualification"),
    }
    return _windows_role_bindings(root, inventory, section_name="windows_release_roles",
                                  scope="workspace-release-export-pair-source-binding", expected=expected,
                                  source_snapshot=source_snapshot)


def windows_lab_service_role_bindings(root: Path, inventory: dict | None = None
                                      ) -> dict[str, WindowsReleaseRole]:
    """Match only the two inert service targets; grant no native/production authority."""
    expected: dict[str, WindowsReleaseRole] = {
        "lab-engine": WindowsReleaseRole(
            "lab-engine", "nevrotick-lab-s02-engine.exe", "nevrotick-windows-service-fixture",
            "tools/windows-service-fixture/Cargo.toml", "tools/windows-service-fixture/src/bin/engine.rs",
            "declared-bin", (), "console", "fixture", "SCM-laboratory-controller",
            "rust-entry-source-only", "scripts/cross-link-service-fixture.py:run",
            "pending-complete-role-qualification"),
        "lab-broker": WindowsReleaseRole(
            "lab-broker", "nevrotick-lab-s02-broker.exe", "nevrotick-windows-service-fixture",
            "tools/windows-service-fixture/Cargo.toml", "tools/windows-service-fixture/src/bin/broker.rs",
            "declared-bin", (), "console", "fixture", "SCM-laboratory-controller",
            "rust-entry-source-only", "scripts/cross-link-service-fixture.py:run",
            "pending-complete-role-qualification"),
    }
    return _windows_role_bindings(root, inventory, section_name="windows_lab_service_roles",
                                  scope="standalone-laboratory-service-source-binding", expected=expected)


def windows_prestart_compiler_role_bindings(
        root: Path, inventory: dict | None = None, *,
        source_snapshot: dict[str, bytes] | None = None) -> dict[str, WindowsReleaseRole]:
    """Bind the distinct diagnostic compiler entry without service authority.

    This identifies source and an intended Cargo target only. It grants no
    cross-built image, effective Windows policy, compiler execution or DLL pin.
    """
    if source_snapshot is not None and (type(source_snapshot) is not dict
                                        or set(source_snapshot) != set(WINDOWS_PRESTART_COMPILER_SOURCES)):
        raise ENV.Incomplete("Pre-start compiler source snapshot differs from the fixed roster.")
    if source_snapshot is not None and any(
            type(source_snapshot[name]) is not bytes
            or len(source_snapshot[name]) > maximum
            for name, maximum in WINDOWS_PRESTART_COMPILER_SOURCES.items()):
        raise ENV.Incomplete("Pre-start compiler source snapshot exceeds its exact byte bounds.")
    expected: dict[str, WindowsReleaseRole] = {
        "prestart-compiler-owner": WindowsReleaseRole(
            "prestart-compiler-owner", "prestart-compiler-owner.exe",
            "nevrotick-windows-service-fixture", "tools/windows-service-fixture/Cargo.toml",
            "tools/windows-service-fixture/src/bin/prestart_compiler_owner.rs",
            "declared-bin", (), "console", "fixture", "ordinary-user-sandbox-controller",
            "rust-entry-source-only", "scripts/cross-link-service-fixture.py:run/prestart-link",
            "pending-complete-role-qualification"),
    }
    return _windows_role_bindings(
        root, inventory, section_name="windows_prestart_compiler_role",
        scope="standalone-prestart-compiler-diagnostic-source-binding", expected=expected,
        source_snapshot=source_snapshot)


def windows_service_libtest_role(root: Path, inventory: dict | None = None, *,
                                source_snapshot: dict[str, bytes] | None = None
                                ) -> WindowsServiceLibtestRole:
    """Bind the implicit library test target and its separate development graph.

    This names source and build-input owners only. The cross-link receipt binds
    actual Cargo output bytes; neither this row nor that receipt proves native
    execution, loaded module closure or effective process protection.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_SERVICE_LIBTEST_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_SERVICE_LIBTEST_SOURCES):
        raise ENV.Incomplete("Service libtest source snapshot differs from its fixed roster.")
    for name, maximum in WINDOWS_SERVICE_LIBTEST_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or len(value) > maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Service libtest source changed after its bounded snapshot.")
    try:
        manifest: dict = tomllib.loads(source_snapshot[
            "tools/windows-service-fixture/Cargo.toml"].decode("utf-8"))
    except (UnicodeError, ValueError) as error:
        raise ENV.Incomplete("Service libtest Cargo source is invalid UTF-8 TOML.") from error
    package: object = manifest.get("package")
    normal: object = manifest.get("dependencies")
    development: object = manifest.get("dev-dependencies")
    selected_engine: object = (development.get("nevrotick-engine")
                               if type(development) is dict else None)
    targets: object = manifest.get("target")
    windows: object = targets.get("cfg(windows)") if type(targets) is dict else None
    windows_dev: object = windows.get("dev-dependencies") if type(windows) is dict else None
    windows_sys: object = windows_dev.get("windows-sys") if type(windows_dev) is dict else None
    engine: dict[str, object] = {"version": "=0.0.0", "path": "../../crates/nevrotick-engine",
                                 "default-features": False}
    selected_windows: dict[str, object] = {
        "version": "=0.61.2", "default-features": False,
        "features": ["Win32_Security_Authorization", "Win32_System_Diagnostics_Etw",
                     "Win32_System_Time"],
    }
    if (type(package) is not dict or package.get("name") != "nevrotick-windows-service-fixture"
            or "autolib" in package or "lib" in manifest or "features" in manifest
            or type(normal) is not dict or "nevrotick-engine" in normal
            or type(selected_engine) is not dict or selected_engine != engine
            or type(selected_engine.get("default-features")) is not bool
            or selected_engine["default-features"] is not False
            or type(windows_sys) is not dict or windows_sys != selected_windows
            or type(windows_sys.get("default-features")) is not bool
            or windows_sys["default-features"] is not False):
        raise ENV.Incomplete("Service libtest implicit target or development feature graph changed.")
    role = WindowsServiceLibtestRole(
        "lab-service-libtest",
        "/work/target/x86_64-pc-windows-msvc/release/build/"
        "nevrotick-windows-service-fixture/{hash}/out/"
        "nevrotick_windows_service_fixture-{hash}.exe",
        "cargo-libtest-exe", "nevrotick-windows-service-fixture",
        "tools/windows-service-fixture/Cargo.toml", "tools/windows-service-fixture/src/lib.rs",
        "scripts/cross-link-service-fixture.py::run/libtest-link",
        "scripts/cross-link-service-fixture.py::libtest_artifact",
        "x86_64-pc-windows-msvc", "release-test", (),
        "standalone-normal-build-plus-separate-dev-tests",
        ("tools/windows-service-fixture/Cargo.toml", "tools/windows-service-fixture/Cargo.lock",
         "windows-platform-normal", "windows-platform-native-windows-normal",
         "windows-sys-windows-normal-and-dev", "nevrotick-engine-dev-only",
         "garde-serde-serde_json-dev-only", "prebuilt-rust-std", "prebuilt-msvc-crt",
         "os-provider-dlls"),
        "fixture", "owned-fixture-test-harness", "toolchain-Cargo-libtest",
        "source-attribution-only", "emitted-and-loaded-modules-plus-effective-native-policy-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Service libtest role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Service libtest role inventory must be a table.")
    wanted: dict[str, object] = {
        "schema_version": 1,
        "scope": "standalone-service-libtest-source-binding",
        **role._asdict(),
        "features": list(role.features),
        "module_build_inputs_to_reconcile": list(role.module_build_inputs_to_reconcile),
    }
    section: object = inventory.get("windows_service_libtest_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != wanted):
        raise ENV.Incomplete("Service libtest role differs from its closed source binding.")
    return role


def windows_msix_inert_role(root: Path, inventory: dict | None = None, *,
                           source_snapshot: dict[str, bytes] | None = None) -> WindowsMsixInertRole:
    """Bind the current ScmFixture C entry, static recipe and package route to source.

    The private historical recipe is unavailable. The current WSL recipe and
    its separate static receipt do not qualify a final image or native launch.
    The AST checks select current shapes, not general Python dataflow; repinned
    source needs fresh review and real stager/package-reader behavior controls.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_MSIX_INERT_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_MSIX_INERT_SOURCES):
        raise ENV.Incomplete("MSIX Inert source snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_MSIX_INERT_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("MSIX Inert source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    entry: bytes = source_snapshot[base + "inert.c"]
    native_header: bytes = source_snapshot[base + "baseline_native_cpuid.h"]
    admission: bytes = source_snapshot[base + "inert_admission.h"]
    v3: bytes = source_snapshot[base + "inert_v3.c"]
    if (entry.count(b'#include "baseline_native_cpuid.h"') != 1
            or entry.count(b'inert_launch(query_cpuid, query_xcr0, inert_v3_payload)') != 1
            or entry.count(b'void __stdcall inert_entry(void)') != 1
            or native_header.count(b'#include "inert_admission.h"') != 1
            or admission.count(b'static inline unsigned long inert_launch(') != 1
            or v3.count(b'unsigned long inert_v3_payload(void)') != 1):
        raise ENV.Incomplete("MSIX Inert baseline entry or separate v3 source differs.")

    try:
        package: ET.Element = ET.fromstring(source_snapshot[base + "AppxManifest.xml"])
        payload_tree: ast.Module = ast.parse(source_snapshot[base + "prepare_payload.py"].decode("utf-8"))
        reader_tree: ast.Module = ast.parse(source_snapshot[base + "check_package.py"].decode("utf-8"))
        ast.parse(source_snapshot[base + "build_inert.py"].decode("utf-8"))
    except (ET.ParseError, SyntaxError, UnicodeError) as error:
        raise ENV.Incomplete("MSIX Inert manifest, package or recipe source cannot be parsed.") from error
    ns: str = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}"
    uap: str = "{http://schemas.microsoft.com/appx/manifest/uap/windows10}"
    uap10: str = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/10}"
    desktop6: str = "{http://schemas.microsoft.com/appx/manifest/desktop/windows10/6}"
    apps: list[ET.Element] = package.findall(ns + "Applications/" + ns + "Application")
    integrity: list[ET.Element] = package.findall(
        ns + "Properties/" + uap10 + "PackageIntegrity/" + uap10 + "Content")
    if (len(apps) != 1 or apps[0].attrib != {
            "Id": "Inert", "Executable": "Inert.exe",
            uap10 + "RuntimeBehavior": "packagedClassicApp", uap10 + "TrustLevel": "mediumIL"}
            or len(apps[0].findall(uap + "VisualElements")) != 1
            or apps[0].findall(uap + "VisualElements")[0].get("AppListEntry") != "none"
            or len(integrity) != 1 or integrity[0].attrib != {"Enforcement": "on"}):
        raise ENV.Incomplete("MSIX Inert application activation differs from its lab role.")
    expected_services: dict[str, str] = {
        "nevrotick-lab-s02-engine.exe": "NevroTick-Lab-S02-Engine",
        "nevrotick-lab-s02-broker.exe": "NevroTick-Lab-S02-Broker",
    }
    services: list[ET.Element] = apps[0].findall(ns + "Extensions/" + desktop6 + "Extension")
    observed_services: dict[str, str] = {}
    for extension in services:
        service: list[ET.Element] = extension.findall(desktop6 + "Service")
        executable: str | None = extension.get("Executable")
        if (executable is None or executable in observed_services or len(service) != 1
                or extension.attrib != {"Category": "windows.service", "Executable": executable,
                                        "EntryPoint": "Windows.FullTrustApplication"}
                or service[0].attrib != {"Name": expected_services.get(executable),
                                         "StartupType": "disabled", "StartAccount": "localService"}):
            raise ENV.Incomplete("MSIX Inert service extensions differ from the lab manifest.")
        observed_services[executable] = service[0].get("Name", "")
    if len(services) != 2 or observed_services != expected_services:
        raise ENV.Incomplete("MSIX Inert service extensions differ from the lab manifest.")
    main: list[ast.FunctionDef] = [node for node in payload_tree.body
                                   if isinstance(node, ast.FunctionDef) and node.name == "main"]
    assignment: ast.stmt = ast.parse(
        'payload["Inert.exe"] = inert_image(args.inert.absolute(), '
        'args.inert_receipt_sha256, args.inert_sha256)').body[0]
    staged: ast.stmt = ast.parse('report = stage_payload(args.output, payload, sdk_source)').body[0]
    if len(main) != 1:
        raise ENV.Incomplete("MSIX Inert pinned payload producer differs.")
    receipt_options: list[ast.Call] = [
        node for node in ast.walk(main[0])
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
        and isinstance(node.func.value, ast.Name) and node.func.value.id == "parser"
        and node.func.attr == "add_argument" and node.args
        and isinstance(node.args[0], ast.Constant)
        and node.args[0].value == "--inert-receipt-sha256"
    ]
    if (len(receipt_options) != 1
            or not any(keyword.arg == "required" and isinstance(keyword.value, ast.Constant)
                       and keyword.value.value is True for keyword in receipt_options[0].keywords)):
        raise ENV.Incomplete("MSIX Inert build receipt selection must be mandatory.")
    writes: list[ast.Subscript] = [node for node in ast.walk(main[0])
                                   if isinstance(node, ast.Subscript)
                                   and isinstance(node.ctx, (ast.Store, ast.Del))
                                   and isinstance(node.value, ast.Name) and node.value.id == "payload"
                                   and isinstance(node.slice, ast.Constant)
                                   and node.slice.value == "Inert.exe"]
    if (len(writes) != 1
            or sum(ast.dump(node) == ast.dump(assignment) for node in ast.walk(main[0])) != 1
            or sum(ast.dump(node) == ast.dump(staged) for node in ast.walk(main[0])) != 1):
        raise ENV.Incomplete("MSIX Inert pinned payload producer differs.")
    base_payload: list[ast.AnnAssign] = [node for node in reader_tree.body
                                         if isinstance(node, ast.AnnAssign)
                                         and isinstance(node.target, ast.Name)
                                         and node.target.id == "BASE_PAYLOAD"]
    expected_payload: ast.expr = ast.parse('{MANIFEST, "Inert.exe", *SERVICES, *ASSETS}', mode="eval").body
    if (len(base_payload) != 1 or base_payload[0].value is None
            or ast.dump(base_payload[0].value) != ast.dump(expected_payload)):
        raise ENV.Incomplete("MSIX Inert package membership reader differs.")

    role = WindowsMsixInertRole(
        "lab-msix-inert", "Inert.exe", "c-source-laboratory-exe", "x86_64-pc-windows-msvc",
        base + "inert.c", "inert_entry",
        (base + "inert.c", base + "baseline_native_cpuid.h", base + "inert_admission.h"),
        base + "inert_v3.c", "inert_v3_payload", "x86-64", "x86-64-v3",
        base + "build_inert.py", "wsl-static-feasibility-warning-fatal-final-build-pending",
        base + "AppxManifest.xml", base + "prepare_payload.py::main",
        base + "check_package.py::read_fixture_package", "fixture",
        "ScmFixture-Application-Inert-direct-launch", "source-attribution-only",
        "role-import-profile-final-emitted-image-identity-package-membership-installed-activation-native-policy-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("MSIX Inert role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("MSIX Inert role inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1, "scope": "scmfixture-inert-application-source-binding",
        **role._asdict(), "baseline_inputs": list(role.baseline_inputs),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_MSIX_INERT_SOURCES
        ],
    }
    section: object = inventory.get("windows_msix_inert_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("MSIX Inert role differs from its closed source binding.")
    return role


def windows_prestart_identity_role(root: Path, inventory: dict | None = None, *,
                                   source_snapshot: dict[str, bytes] | None = None) -> WindowsPrestartIdentityRole:
    """Admit the pinned observer-to-script-to-module-to-helper source route.

    This checks selected fragments and exact current bytes; fragment presence is
    not C#/PowerShell route parsing. Any repin needs fresh route review and
    receiving/loaded-byte evidence. This does not attribute a built DLL or
    establish effective Windows policy.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_IDENTITY_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_PRESTART_IDENTITY_SOURCES):
        raise ENV.Incomplete("Pre-start identity source snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_PRESTART_IDENTITY_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Pre-start identity source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    launch: bytes = source_snapshot[base + "prestart_observer_child.cs"]
    entry: bytes = source_snapshot[base + "observe_installed_identity.ps1"]
    module: bytes = source_snapshot[base + "installed_identity.psm1"]
    helper: bytes = source_snapshot[base + "prestart_image_path.cs"]
    selected: tuple[tuple[bytes, tuple[bytes, ...]], ...] = (
        (launch, (
            b'private const string PowerShellName = "powershell.exe";',
            b'private const string IdentityEntryName = "observe_installed_identity.ps1";',
            b'private const string IdentityModuleName = "installed_identity.psm1";',
            b'private const string IdentityHelperName = "prestart_image_path.dll";',
            b'string systemDirectory = Environment.SystemDirectory;',
            b'string powershellDirectory = systemDirectory + @"\\WindowsPowerShell\\v1.0";',
            b'if (!string.Equals(powershellPath, systemPowerShell, StringComparison.Ordinal))',
            b'CheckLocalPath(entryPath, IdentityEntryName);',
            b'CheckLocalPath(modulePath, IdentityModuleName);',
            b'CheckLocalPath(helperPath, IdentityHelperName);',
            b'entryPath + "\\\" -RunId " + runId.ToString("D")',
            b'new HeldFile(entryPath, entryBytes, entrySha256)',
            b'new HeldFile(helperPath, helperBytes, helperSha256)',
            b'return StartFixed(new HeldFile(powershellPath, expectedBytes, expectedSha256, resolveSystemSpelling: true), inputs,',
            b'bool launched = CreateProcessW(image.Path, commandLine, IntPtr.Zero, IntPtr.Zero, true,',
        )),
        (entry, (
            b"#Requires -PSEdition Desktop",
            b"$null = Import-Module -Name ([IO.Path]::Combine($PSScriptRoot, 'installed_identity.psm1'))",
            b"installed_identity\\Write-S06InstalledIdentity -Inputs $inputs -OutputStream ([Console]::OpenStandardOutput())",
        )),
        (module, (
            b"[string]$path = [IO.Path]::Combine($PSScriptRoot, 'prestart_image_path.dll')",
            b"[Reflection.Assembly]$assembly = [Reflection.Assembly]::LoadFile($path)",
            b"[type]$reader = $assembly.GetType('NevroTick.S06ImagePath', $false, $false)",
        )),
        (helper, (
            b"public static class S06ImagePath",
            b"public static string Read(SafeFileHandle handle)",
        )),
    )
    if any(source.count(fragment) != 1 for source, fragments in selected for fragment in fragments):
        raise ENV.Incomplete("Pre-start identity selected source route differs.")

    role = WindowsPrestartIdentityRole(
        "lab-prestart-installed-identity", "Environment.SystemDirectory\\WindowsPowerShell\\v1.0\\powershell.exe",
        "Windows-System32", base + "prestart_observer_child.cs",
        base + "observe_installed_identity.ps1", base + "installed_identity.psm1",
        "prestart_image_path.dll", base + "prestart_image_path.cs", "fixture",
        "current-helper-compiler-argv-and-source-to-dll-attribution-unavailable",
        "source-attribution-only",
        "emitted-helper-dll-loaded-modules-effective-native-policy-installed-package-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Pre-start identity role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Pre-start identity role inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1,
        "scope": "w11-prestart-installed-identity-source-binding",
        **role._asdict(),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_PRESTART_IDENTITY_SOURCES
        ],
    }
    section: object = inventory.get("windows_prestart_identity_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("Pre-start identity role differs from its closed source binding.")
    return role


def windows_prestart_deployment_owner_role(
    root: Path, inventory: dict | None = None, *, source_snapshot: dict[str, bytes] | None = None,
) -> WindowsPrestartDeploymentOwnerRole:
    """Bind candidate renderer, host, imported modules and helper source plan.

    Exact pins and fragments require review after any source change. They do
    not establish a concrete MappedRelayGuest, guest receiver, emitted helper
    assembly, rendered/staged bytes or native policy.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES):
        raise ENV.Incomplete("Pre-start deployment owner source snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Pre-start deployment owner source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    selected: dict[str, tuple[bytes, ...]] = {
        "prestart_deployment_owner.py": (
            b"contents, pin = render_deployment_owner(",
            b"expected_payload_sha256=inputs.expected_payload_sha256, full_prestart=True,",
            b"return self._guest.start(RenderedDeploymentOwner(run, contents, pin), deadline, retirement_deadline)",
            b'template.name == "prestart_deployment_owner.ps1.in"',
            b'entry: bytes = b"".join(block if line == _BINDINGS else line for line in lines)',
        ),
        "prestart_deployment_owner.ps1.in": (
            b"# PRESTART_DEPLOYMENT_BINDINGS\n",
            b"[string]$sessionPath = [IO.Path]::Combine($PSScriptRoot, 'prestart_deployment_session.psm1')",
            b"$null = Import-Module -Name $sessionPath -DisableNameChecking",
            b"prestart_deployment_session\\Invoke-PrestartDeploymentOwner -RunId $RunId -Clock $clock",
        ),
        "prestart_mapped_deployment.py": (
            b"class MappedRelayGuest(Protocol):",
            b"require(self._guest.prepare(entry.run, deadline, retirement_deadline) is None,",
            b"publish_deployment_activation(self._in, entry, deadline, retirement_deadline)",
        ),
        "prestart_deployment_activation.py": (
            b'f"nevrotick-prestart-activation-v1 {entry.run.id} {entry.pin.size} {entry.pin.sha256}\\n"',
            b"stream.write(entry.contents)",
            b'os.close(os.open(_LEAF + ".commit", access, 0o600, dir_fd=mapping))',
        ),
        "prestart_deployment_session.psm1": (
            b"Import-Module (Join-Path $PSScriptRoot 'prestart_child.psm1') -Scope Local -DisableNameChecking -ErrorAction Stop",
            b"function Invoke-PrestartDeploymentOwner {",
            b"prestart_child\\Import-PrestartDeploymentHelpers `\n            -Path ([IO.Path]::Combine($PSScriptRoot, 'prestart_deployment_helpers.dll'))",
        ),
        "prestart_child.psm1": (
            b"$script:PrestartDeploymentAssemblyName = 'prestart_deployment_helpers'",
            b"function Import-PrestartDeploymentHelpers {",
            b"[Reflection.Assembly]$assembly = [Reflection.Assembly]::Load($bytes)",
            b"[type[]]$types = @(Add-Type -LiteralPath $sources",
        ),
        "prestart_helper_build.py": (
            b'OUTPUT_NAME = "prestart_deployment_helpers.dll"',
            b'"prestart_actor_token.cs",\n        "'
            b'b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1"',
            b'("prestart_observer_child.cs", "f53b93efd6bedab83d755552d4b58ca041de57ba77ec52663d81d786ad3f9581")',
            b'("prestart_archive_facts.cs", "59d22b378eca578e10f5c62a407c44571212d1b95fe41c23ab0bdfa52d4e5411")',
            b'("prestart_scm_window.cs", "7e1ea7a721f45796ef6f176115029f16c7bdf9f99fb1e097aef9f4e96427629b")',
            b'def admit_sources(source_directory: Path) -> tuple[FilePin, ...]:',
            b'def compiler_args() -> tuple[str, ...]:',
            b'FRAMEWORK64: str = r"C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319"',
            b'"mscorlib.dll", "System.dll", "System.Core.dll", "System.Security.dll",',
            b'"/nologo", "/noconfig", "/target:library", "/platform:x64"',
            b'"/warnaserror+", "/debug-", "/nostdlib+",',
            b'*("/reference:" + FRAMEWORK64 + "\\\\" + name for name in FRAMEWORK_REFERENCES)',
            b'def admit_output(output_directory: Path, expected: FilePin) -> bytes:',
        ),
        "prestart_actor_token.cs": (b"public sealed class PrestartActor : IDisposable",),
        "prestart_observer_child.cs": (b"public sealed partial class PrestartObserverChild : IDisposable",),
        "prestart_archive_facts.cs": (b"public sealed class PrestartArchiveFacts",),
        "prestart_scm_window.cs": (b"public sealed class PrestartScmWindow : IDisposable",),
    }
    if (set(selected) != {name.removeprefix(base) for name in WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES}
            or any(source_snapshot[base + name].count(fragment) != 1
                   for name, fragments in selected.items() for fragment in fragments)):
        raise ENV.Incomplete("Pre-start deployment owner selected host source differs.")

    role = WindowsPrestartDeploymentOwnerRole(
        "lab-prestart-deployment-owner-entry", "rendered-powershell-script-source",
        "prestart_deployment_owner.ps1", base + "prestart_deployment_owner.py",
        base + "prestart_deployment_owner.ps1.in", base + "prestart_mapped_deployment.py",
        base + "prestart_deployment_activation.py", "prestart_deployment_session.psm1",
        base + "prestart_deployment_session.psm1", base + "prestart_child.psm1",
        base + "prestart_helper_build.py", base + "prestart_actor_token.cs",
        base + "prestart_observer_child.cs", base + "prestart_archive_facts.cs",
        base + "prestart_scm_window.cs",
        "fixed-command-plan-and-output-admission-source-only",
        "test-composed-host-attempt-concrete-guest-and-installed-activation-pending",
        "session-child-source-bound-helper-emission-and-loaded-module-closure-pending",
        "fixture", "source-attribution-only",
        "guest-receiver-helper-source-to-dll-rendered-staged-bytes-loaded-modules-native-policy-installed-package-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Pre-start deployment owner inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Pre-start deployment owner inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1,
        "scope": "w11-prestart-rendered-deployment-owner-source-binding",
        **role._asdict(),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES
        ],
    }
    section: object = inventory.get("windows_prestart_deployment_owner_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("Pre-start deployment owner role differs from its closed source binding.")
    return role


def windows_prestart_guardian_role(
    root: Path, inventory: dict | None = None, *, source_snapshot: dict[str, bytes] | None = None,
) -> WindowsPrestartGuardianRole:
    """Bind the test-composed guardian's distinct in-memory Add-Type route.

    The fixed four-source DLL plan is a different compilation. This route has
    a fifth C# input and no OutputAssembly; source binding cannot attribute a
    generated assembly, concrete guest launch or effective native policy.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_GUARDIAN_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_PRESTART_GUARDIAN_SOURCES):
        raise ENV.Incomplete("Pre-start guardian source snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_PRESTART_GUARDIAN_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Pre-start guardian source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    guardian: bytes = source_snapshot[base + "prestart_deployment_guardian.ps1"]
    ordered_inputs: bytes = (
        b"[string[]]$names = @('prestart_actor_token.cs', 'prestart_archive_facts.cs',\n"
        b"        'prestart_observer_child.cs', 'prestart_scm_window.cs', 'prestart_deployment_job.cs')"
    )
    add_type: bytes = (
        b"    Add-Type -LiteralPath $sources -ReferencedAssemblies "
        b"@('System.dll', 'System.Core.dll', 'System.Security.dll') -WarningAction Stop"
    )
    source_pipeline: bytes = (
        ordered_inputs + b"\n"
        b"    [string[]]$sources = @($names | ForEach-Object { Join-Path $PSScriptRoot $_ })\n"
        + add_type
    )
    if (guardian.count(source_pipeline) != 1 or guardian.count(b"Add-Type ") != 1
            or add_type not in guardian.splitlines() or guardian.count(b"$names") != 2
            or guardian.count(b"$sources") != 2):
        raise ENV.Incomplete("Pre-start guardian Add-Type roster differs.")
    selected: dict[str, tuple[bytes, ...]] = {
        "prestart_actor_token.cs": (b"public sealed class PrestartActor : IDisposable",),
        "prestart_archive_facts.cs": (b"public sealed class PrestartArchiveFacts",),
        "prestart_observer_child.cs": (
            b"public sealed partial class PrestartObserverChild : IDisposable",
            b'private const string PowerShellName = "powershell.exe";',
        ),
        "prestart_scm_window.cs": (b"public sealed class PrestartScmWindow : IDisposable",),
        "prestart_deployment_job.cs": (
            b"private const string DeploymentGuardianName = \"prestart_deployment_guardian.ps1\";",
            b"private const string DeploymentRelayName = \"prestart_deployment_relay.ps1\";",
            b"public static DeploymentJobReport RunDeploymentOwnerJob(",
            b"public static DeploymentJobReport RunDeploymentGuardianJob(",
            b"public static DeploymentJobReport RunDeploymentRelayJob(",
            b"CheckLocalPath(entryPath, relay ? DeploymentRelayName :",
            b"guardian == null ? DeploymentEntryName : DeploymentGuardianName);",
            b"string systemDirectory = Environment.SystemDirectory;",
            b"string powerShellDirectory = systemDirectory + @\"\\WindowsPowerShell\\v1.0\";",
            b"image = new HeldFile(powerShellPath, powerShellBytes, powerShellSha256, resolveSystemSpelling: true);",
            b'" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File ',
            b"if (!CreateProcessW(image.Path, command, IntPtr.Zero, IntPtr.Zero, true,",
        ),
        "prestart_deployment_guardian.ps1": (
            b"$PSVersionTable.PSEdition -cne 'Desktop'",
            b"![Environment]::Is64BitProcess",
            b"[string[]]$sources = @($names | ForEach-Object { Join-Path $PSScriptRoot $_ })",
            b"Add-Type -LiteralPath $sources -ReferencedAssemblies @('System.dll', 'System.Core.dll', 'System.Security.dll') -WarningAction Stop",
            b"[NevroTick.PrestartObserverChild]::RunDeploymentOwnerJob($EntryPath, $EntryBytes, $EntrySha256,",
            b"if ($record.owner_exit -eq 0 -and $record.job_empty -and !$record.recovered -and",
        ),
    }
    if (set(selected) != {name.removeprefix(base) for name in WINDOWS_PRESTART_GUARDIAN_SOURCES}
            or any(source_snapshot[base + name].count(fragment) != 1
                   for name, fragments in selected.items() for fragment in fragments)):
        raise ENV.Incomplete("Pre-start guardian selected source route differs.")
    if hashlib.sha256(guardian).hexdigest() != WINDOWS_PRESTART_GUARDIAN_SCRIPT_SHA256:
        raise ENV.Incomplete("Pre-start guardian script differs from its code-owned source pin.")

    role = WindowsPrestartGuardianRole(
        "lab-prestart-guardian-add-type", "powershell-hosted-in-memory-clr-source",
        "Environment.SystemDirectory\\WindowsPowerShell\\v1.0\\powershell.exe",
        base + "prestart_deployment_guardian.ps1", base + "prestart_actor_token.cs",
        base + "prestart_archive_facts.cs", base + "prestart_observer_child.cs",
        base + "prestart_scm_window.cs", base + "prestart_deployment_job.cs",
        "in-memory-add-type-no-outputassembly-source-only",
        "guardian-entry-test-composed-activation-and-relay-only",
        "fixture", "source-attribution-only",
        "guardian-clr-assembly-watchdog-image-staged-scripts-loaded-modules-native-policy-installed-package-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Pre-start guardian role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Pre-start guardian role inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1,
        "scope": "w11-prestart-guardian-runtime-add-type-source-binding",
        **role._asdict(),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_PRESTART_GUARDIAN_SOURCES
        ],
    }
    section: object = inventory.get("windows_prestart_guardian_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("Pre-start guardian role differs from its closed source binding.")
    return role


def windows_prestart_watchdog_relay_role(
    root: Path, inventory: dict | None = None, *, source_snapshot: dict[str, bytes] | None = None,
) -> WindowsPrestartWatchdogRelayRole:
    """Bind intended watchdog inputs and the test-composed relay/activation route.

    The separate recipe source is pinned; compiler/reference bytes, legal
    compilation, emitted EXE, staged relay and actual managed host/load remain
    unobserved. Exact source pins are review triggers, not a PowerShell data-flow
    or C# execution proof.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES.items()
        }
    if (type(source_snapshot) is not dict
            or set(source_snapshot) != set(WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES)):
        raise ENV.Incomplete("Pre-start watchdog/relay source snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Pre-start watchdog/relay source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    for leaf, expected_pin in WINDOWS_PRESTART_WATCHDOG_RELAY_CODE_PINS.items():
        if hashlib.sha256(source_snapshot[base + leaf]).hexdigest() != expected_pin:
            raise ENV.Incomplete("Pre-start watchdog/relay source route differs from its code-owned pin.")
    if hashlib.sha256(source_snapshot[base + "prestart_deployment_guardian.ps1"]).hexdigest() != (
            WINDOWS_PRESTART_GUARDIAN_SCRIPT_SHA256):
        raise ENV.Incomplete("Pre-start watchdog/relay source route differs from its guardian pin.")

    selected: dict[str, tuple[bytes, ...]] = {
        "prestart_deployment_job.cs": (
            b'private const string DeploymentRelayName = "prestart_deployment_relay.ps1";',
            b"public static DeploymentJobReport RunDeploymentRelayJob(",
        ),
        "prestart_deployment_watchdog.cs": (
            b"private static int Main(string[] args)",
            b"PrestartObserverChild.RunDeploymentGuardianJob(",
            b"return observeAccessSettlement && failedAfterWriterSettlement ? FailedAfterWriterSettlement : 1;",
        ),
        "prestart_deployment_relay.psm1": (
            b"Import-Module (Join-Path $PSScriptRoot 'prestart_deployment_activation.psm1') -ErrorAction Stop",
            b"Start-PrestartDeploymentActivation @Launch",
            b"Export-ModuleMember -Function Invoke-PrestartMappedDeployment",
        ),
        "prestart_deployment_activation.psm1": (
            b"[string]$watchdog = [IO.Path]::Combine($Stage, 'prestart_deployment_watchdog.exe')",
            b"$start.FileName = $watchdog",
            b"if (!$Process.Start())",
        ),
        "test_prestart_mapped_deployment.ps1": (
            b"$entryScript = @'\n",
            b"& '__TEST__' -Relay -Root '__ROOT__' -WorkTick $WorkDeadlineTick -RetireTick $RetirementDeadlineTick",
            b"[IO.File]::WriteAllText((Join-Path $root 'job\\prestart_deployment_relay.ps1'), $entryScript, [Text.Encoding]::ASCII)",
            b"Import-Module (Join-Path $PSScriptRoot 'prestart_deployment_relay.psm1')",
        ),
        "prestart_watchdog_build.py": (
            b"def compiler_args() -> tuple[str, ...]:",
            b'"/noconfig", "/target:exe", "/platform:x64"',
            b'"/warnaserror+", "/debug-", "/nostdlib+"',
            b'"prestart_deployment_watchdog.cs"',
        ),
    }
    if any(source_snapshot[base + leaf].count(fragment) != 1
           for leaf, fragments in selected.items() for fragment in fragments):
        raise ENV.Incomplete("Pre-start watchdog/relay selected source route differs.")

    intended_csharp_sources: tuple[str, ...] = tuple(base + name for name in (
        "prestart_actor_token.cs", "prestart_archive_facts.cs", "prestart_observer_child.cs",
        "prestart_scm_window.cs", "prestart_deployment_job.cs", "prestart_deployment_watchdog.cs",
    ))
    role: WindowsPrestartWatchdogRelayRole = WindowsPrestartWatchdogRelayRole(
        "lab-prestart-watchdog-relay", "prestart_deployment_watchdog.exe",
        "managed-csharp-exe-source", intended_csharp_sources,
        base + "prestart_deployment_watchdog.cs",
        base + "prestart_watchdog_build.py",
        base + "prestart_deployment_guardian.ps1",
        base + "prestart_deployment_relay.psm1",
        base + "prestart_deployment_activation.psm1",
        base + "test_prestart_mapped_deployment.ps1",
        "managed-CLR-host-unselected",
        "fixed-six-source-x64-command-plan-no-compiler-or-image",
        "test-composed-relay-entry-producer-bound-no-concrete-guest",
        "fixture", "source-attribution-only",
        "compiler-reference-pins-legal-compile-emitted-image-staged-relay-loaded-modules-native-policy-installed-package-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Pre-start watchdog/relay role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Pre-start watchdog/relay role inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1,
        "scope": "w11-prestart-watchdog-relay-source-binding",
        **role._asdict(),
        "intended_csharp_sources": list(role.intended_csharp_sources),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES
        ],
    }
    section: object = inventory.get("windows_prestart_watchdog_relay_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("Pre-start watchdog/relay role differs from its closed source binding.")
    return role


def windows_prestart_observer_fixture_role(
    root: Path, inventory: dict[str, object] | None = None, *,
    source_snapshot: dict[str, bytes] | None = None,
) -> WindowsPrestartObserverFixtureRole:
    """Bind the fixture's C# source, x64 compiler call and observer launch route.

    A later staged observer path may select this C# image or a separate Cargo
    libtest image. This row binds only the C# fixture source route, not either
    emitted image. Its compiler switches and reference names are explicit;
    actual compiler and reference bytes remain a separate native admission.
    """
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES.items()
        }
    if (type(source_snapshot) is not dict
            or set(source_snapshot) != set(WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES)):
        raise ENV.Incomplete("Pre-start observer fixture snapshot differs from its closed roster.")
    for name, maximum in WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES.items():
        value: object = source_snapshot[name]
        if (type(value) is not bytes or not 0 < len(value) <= maximum
                or _windows_role_source_bytes(root, name, maximum=maximum) != value):
            raise ENV.Incomplete("Pre-start observer fixture source changed after its bounded snapshot.")

    base: str = "tools/windows-service-fixture/msix/"
    for leaf, pin in WINDOWS_PRESTART_OBSERVER_FIXTURE_PINS.items():
        if hashlib.sha256(source_snapshot[base + leaf]).hexdigest() != pin:
            raise ENV.Incomplete("Pre-start observer fixture source route differs from its code-owned pin.")
    selected: dict[str, tuple[bytes, ...]] = {
        "test_prestart_observer.ps1": (
            b"$fixtureSource = @'\n",
            b"$imageName = 'nevrotick-prestart-observer.exe'",
            b"$sourceImage = Join-Path $fixtureRoot $imageName",
            b"$image = Join-Path $Directory $imageName",
            b"[IO.File]::Copy($sourceImage, $image)",
            b"Import-Module (Join-Path $PSScriptRoot 'prestart_child.psm1') -Force -PassThru",
            b"$sourcePath = Join-Path $fixtureRoot 'observer.cs'",
            b"[IO.File]::WriteAllText($sourcePath, $fixtureSource)",
            b"$runtimeDirectory = [Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory()\n"
            b"    $compiler = Join-Path $runtimeDirectory 'csc.exe'\n"
            b"    $mscorlib = Join-Path $runtimeDirectory 'mscorlib.dll'\n"
            b"    $system = Join-Path $runtimeDirectory 'System.dll'\n"
            b"    if (![IO.File]::Exists($compiler) -or ![IO.File]::Exists($mscorlib) -or ![IO.File]::Exists($system)) {\n"
            b"        throw 'Fixture compiler or explicit reference is unavailable'\n"
            b"    }\n"
            b"    $compilerArgs = @(\n"
            b"        '/nologo'\n"
            b"        '/noconfig'\n"
            b"        '/target:exe'\n"
            b"        '/platform:x64'\n"
            b"        '/warnaserror+'\n"
            b"        '/debug-'\n"
            b"        '/nostdlib+'\n"
            b"        \"/reference:$mscorlib\"\n"
            b"        \"/reference:$system\"\n"
            b"        \"/out:$sourceImage\"\n"
            b"        $sourcePath\n"
            b"    )\n"
            b"    $compilerOutput = @(& $compiler @compilerArgs 2>&1)",
            b"$imageBytes = (Get-Item -LiteralPath $sourceImage).Length",
            b"$imageDigest = (Get-FileHash -LiteralPath $sourceImage -Algorithm SHA256).Hash.ToLowerInvariant()",
            b"if ($DirectLauncher -or $RestartAfterLaunch) {",
            b"foreach ($direct in @($false, $true)) {",
            b"-ProvisioningUserSid $currentSid -DirectLauncher:$direct",
            b"$child = [NevroTick.PrestartObserverChild]::Start($ImagePath, $imageBytes, $Digest, $Selector,\n"
            b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid, $ProvisioningUserSid)",
            b"$child = [NevroTick.PrestartObserverChild]::Start($ImagePath, $imageBytes, $Digest, $Selector,\n"
            b"                        $Actor, $clock, $TimeoutMilliseconds, $StandardUserSid)",
            b"Invoke-PrestartObserver -Actor $Actor -ImagePath $ImagePath",
        ),
        "prestart_child.psm1": (
            b"(Join-Path $PSScriptRoot 'prestart_actor_token.cs')",
            b"(Join-Path $PSScriptRoot 'prestart_observer_child.cs')",
            b"(Join-Path $PSScriptRoot 'prestart_archive_facts.cs')",
            b"Test-Path -LiteralPath $scmSource -PathType Leaf",
            b"[type[]]$types = @(Add-Type -LiteralPath $sources",
            b"function Invoke-PrestartObserver {",
            b"$launcher::Start($ImagePath, $ExpectedBytes, $ExpectedSha256, $Selector, $Actor, $Clock",
        ),
        "prestart_observer_child.cs": (b"public static PrestartObserverChild Start(",),
    }
    if any(source_snapshot[base + leaf].count(fragment) != 1
           for leaf, fragments in selected.items() for fragment in fragments):
        raise ENV.Incomplete("Pre-start observer fixture selected source route differs.")

    role: WindowsPrestartObserverFixtureRole = WindowsPrestartObserverFixtureRole(
        "lab-prestart-observer-fixture-exe", "nevrotick-prestart-observer.exe",
        "fixture-generated-csharp-exe", base + "test_prestart_observer.ps1",
        tuple(base + name for name in (
            "prestart_actor_token.cs", "prestart_observer_child.cs",
            "prestart_archive_facts.cs", "prestart_scm_window.cs")),
        base + "prestart_child.psm1", base + "prestart_observer_child.cs",
        ("/nologo", "/noconfig", "/target:exe", "/platform:x64",
         "/warnaserror+", "/debug-", "/nostdlib+"),
        ("mscorlib.dll", "System.dll"),
        "runtime-csc-explicit-command-source-bound-input-bytes-unverified",
        "fixture-requires-x64-windows-powershell-5.1-desktop-not-observed",
        "fixture-wrapper-and-direct-csharp-start-branches-source-only",
        "fixture", "source-attribution-only",
        "compiler-and-reference-byte-identity-emitted-image-staged-name-native-policy-installed-package-pending",
    )
    if inventory is None:
        try:
            inventory = tomllib.loads(_windows_role_source_bytes(
                root, "policy/verification-manifest.toml", maximum=512 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Pre-start observer fixture inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Pre-start observer fixture inventory must be a table.")
    expected: dict[str, object] = {
        "schema_version": 1,
        "scope": "w11-prestart-observer-fixture-csharp-source-binding",
        **role._asdict(),
        "launcher_host_sources": list(role.launcher_host_sources),
        "compiler_flags": list(role.compiler_flags),
        "compiler_references": list(role.compiler_references),
        "source_sha256": [
            {"path": name, "sha256": hashlib.sha256(source_snapshot[name]).hexdigest()}
            for name in WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES
        ],
    }
    section: object = inventory.get("windows_prestart_observer_fixture_role")
    if (type(section) is not dict or type(section.get("schema_version")) is not int
            or section != expected):
        raise ENV.Incomplete("Pre-start observer fixture role differs from its closed source binding.")
    return role


def _cng_automatic_binary_sources(root: Path) -> set[str]:
    """Enumerate Cargo's direct and directory-main auto-discovered bin entries."""
    directory: Path = root / "tools/crypto-cng-lifecycle/src/bin"
    if directory.is_symlink() or not directory.is_dir():
        raise ENV.Incomplete("CNG binary source directory is missing or redirected.")
    try:
        children: list[Path] = list(directory.iterdir())
        if len(children) > 256:
            raise ENV.Incomplete("CNG binary source directory exceeds its entry bound.")
        discovered: set[str] = set()
        child: Path
        for child in children:
            if child.is_symlink():
                raise ENV.Incomplete("CNG binary source directory contains a redirect.")
            if child.is_file() and child.suffix == ".rs":
                discovered.add(child.name)
            elif child.is_dir():
                nested: Path = child / "main.rs"
                if nested.is_symlink():
                    raise ENV.Incomplete("CNG binary source directory contains a redirect.")
                if nested.exists():
                    if not nested.is_file():
                        raise ENV.Incomplete("CNG directory-main entry is not a regular file.")
                    discovered.add(f"{child.name}/main.rs")
        return discovered
    except OSError as error:
        raise ENV.Incomplete("CNG binary source directory cannot be enumerated.") from error


def windows_cng_fixture_role_bindings(root: Path, inventory: dict | None = None, *,
                                      source_snapshot: dict[str, bytes] | None = None
                                      ) -> dict[str, WindowsReleaseRole]:
    """Bind the complete standalone CNG diagnostic bin roster to source only."""
    live_capture: bool = source_snapshot is None
    if source_snapshot is None:
        source_snapshot = {
            name: _windows_role_source_bytes(root, name, maximum=maximum)
            for name, maximum in WINDOWS_CNG_ROLE_SOURCES.items()
        }
    if type(source_snapshot) is not dict or set(source_snapshot) != set(WINDOWS_CNG_ROLE_SOURCES):
        raise ENV.Incomplete("CNG role source snapshot differs from the fixed six-file roster.")
    launch_source: object = source_snapshot["tools/windows-sandbox/cng-lab-launch.ps1"]
    if (type(launch_source) is not bytes
            or hashlib.sha256(launch_source).hexdigest() != CNG_LAB_LAUNCH_SHA256):
        raise ENV.Incomplete("CNG laboratory launch recipe differs from its reviewed source.")
    expected: dict[str, WindowsReleaseRole] = {
        "cng-public-api": WindowsReleaseRole(
            "cng-public-api", "nevrotick-crypto-cng-lifecycle.exe", "nevrotick-crypto-cng-lifecycle",
            "tools/crypto-cng-lifecycle/Cargo.toml", "tools/crypto-cng-lifecycle/src/main.rs",
            "package-default-main", (), "console", "fixture",
            "tools/windows-sandbox/cng-lab-launch.ps1",
            "rust-entry-source-only", "toolchain",
            "pending-complete-role-qualification"),
        "cng-init-probe": WindowsReleaseRole(
            "cng-init-probe", "nevrotick-cng-init-probe.exe", "nevrotick-crypto-cng-lifecycle",
            "tools/crypto-cng-lifecycle/Cargo.toml", "tools/crypto-cng-lifecycle/src/bin/init-probe.rs",
            "declared-bin", ("init-probe",), "console", "fixture",
            "tools/windows-sandbox/cng-lab-launch.ps1",
            "rust-entry-source-only", "toolchain",
            "pending-complete-role-qualification"),
        "nts-ke-probe": WindowsReleaseRole(
            "nts-ke-probe", "nevrotick-nts-ke-probe.exe", "nevrotick-crypto-cng-lifecycle",
            "tools/crypto-cng-lifecycle/Cargo.toml", "tools/crypto-cng-lifecycle/src/bin/nts-ke-probe.rs",
            "declared-bin", (), "console", "fixture", "Windows-Sandbox-KE-laboratory-controller",
            "rust-entry-source-only", "toolchain", "pending-complete-role-qualification"),
        "nts-ke-peer": WindowsReleaseRole(
            "nts-ke-peer", "nevrotick-nts-ke-peer.exe", "nevrotick-crypto-cng-lifecycle",
            "tools/crypto-cng-lifecycle/Cargo.toml", "tools/crypto-cng-lifecycle/src/bin/nts-ke-peer.rs",
            "declared-bin", (), "console", "fixture", "Windows-Sandbox-KE-laboratory-controller",
            "rust-entry-source-only", "toolchain", "pending-complete-role-qualification"),
    }
    checked: dict[str, WindowsReleaseRole] = _windows_role_bindings(
        root, inventory, section_name="windows_cng_fixture_roles",
        scope="standalone-cng-diagnostic-source-binding", expected=expected,
        source_snapshot=source_snapshot)
    cargo_source: object = source_snapshot["tools/crypto-cng-lifecycle/Cargo.toml"]
    if type(cargo_source) is not bytes:
        raise ENV.Incomplete("CNG role Cargo source must be bounded immutable bytes.")
    try:
        manifest: dict = tomllib.loads(cargo_source.decode("utf-8"))
    except (UnicodeError, ValueError) as error:
        raise ENV.Incomplete("CNG role Cargo source is invalid UTF-8 TOML.") from error
    if manifest.get("workspace") != {
            "resolver": "3",
            "exclude": ["vendor/rustls-cng-crypto", "vendor/rustls-platform-verifier"]}:
        raise ENV.Incomplete("CNG standalone workspace or inherited dependencies differ.")
    package: object = manifest.get("package")
    if (type(package) is not dict or type(package.get("autobins", True)) is not bool
            or not package.get("autobins", True) or "default-run" in package):
        raise ENV.Incomplete("CNG automatic package main differs from its selected target.")
    declared: list[dict[str, object]] = [
        {"name": "nevrotick-cng-init-probe", "path": "src/bin/init-probe.rs",
         "required-features": ["init-probe"]},
        {"name": "nevrotick-nts-ke-probe", "path": "src/bin/nts-ke-probe.rs"},
        {"name": "nevrotick-nts-ke-peer", "path": "src/bin/nts-ke-peer.rs"},
    ]
    if manifest.get("bin") != declared:
        raise ENV.Incomplete("CNG Cargo declared binary roster differs from four-role admission.")
    if manifest.get("features") != {"init-probe": ["rustls-cng-crypto/fixture-init-probe"]}:
        raise ENV.Incomplete("CNG init-probe feature forwarding or default enrollment differs.")
    targets: object = manifest.get("target")
    windows_target: object = targets.get("cfg(windows)") if type(targets) is dict else None
    windows_dependencies: object = (windows_target.get("dependencies")
                                    if type(windows_target) is dict else None)
    selected_vendor: dict[str, object] = {"version": "=0.1.2", "default-features": False}
    vendor_spec: object = (windows_dependencies.get("rustls-cng-crypto")
                           if type(windows_dependencies) is dict else None)
    if (type(vendor_spec) is not dict or set(vendor_spec) != set(selected_vendor)
            or type(vendor_spec["version"]) is not str
            or vendor_spec["version"] != selected_vendor["version"]
            or type(vendor_spec["default-features"]) is not bool
            or vendor_spec["default-features"] is not False):
        raise ENV.Incomplete("CNG Windows vendor dependency differs from no-default feature admission.")
    direct_tables: list[tuple[str, object]] = [
        (group, manifest.get(group, {}))
        for group in ("dependencies", "dev-dependencies", "build-dependencies")
    ]
    if type(targets) is not dict:
        raise ENV.Incomplete("CNG target dependency tables are missing.")
    target_name: str
    target_value: object
    for target_name, target_value in targets.items():
        if type(target_value) is not dict:
            raise ENV.Incomplete("CNG target dependency table is malformed.")
        group: str
        for group in ("dependencies", "dev-dependencies", "build-dependencies"):
            direct_tables.append((f"target.{target_name}.{group}", target_value.get(group, {})))
    table_name: str
    table_value: object
    for table_name, table_value in direct_tables:
        if type(table_value) is not dict:
            raise ENV.Incomplete("CNG direct dependency table is malformed.")
        dependency_name: str
        dependency_value: object
        for dependency_name, dependency_value in table_value.items():
            is_vendor: bool = (dependency_name == "rustls-cng-crypto"
                               or (type(dependency_value) is dict
                                   and dependency_value.get("package") == "rustls-cng-crypto"))
            if is_vendor and (table_name != "target.cfg(windows).dependencies"
                              or dependency_name != "rustls-cng-crypto"
                              or dependency_value != selected_vendor):
                raise ENV.Incomplete("CNG alternate direct vendor feature activation is unadmitted.")
    if _cng_automatic_binary_sources(root) != {
            "init-probe.rs", "nts-ke-probe.rs", "nts-ke-peer.rs"}:
        raise ENV.Incomplete("CNG Cargo auto-discovered binary roster differs from four-role admission.")
    if live_capture and any(_windows_role_source_bytes(root, name, maximum=maximum) != source_snapshot[name]
                            for name, maximum in WINDOWS_CNG_ROLE_SOURCES.items()):
        raise ENV.Incomplete("CNG role source inputs changed during admission.")
    return checked


def _windows_role_bindings(root: Path, inventory: dict | None, *, section_name: str,
                           scope: str, expected: dict[str, WindowsReleaseRole],
                           source_snapshot: dict[str, bytes] | None = None
                           ) -> dict[str, WindowsReleaseRole]:
    """Validate one code-owned closed roster against bounded exact Cargo/entry sources.

    Immutable returned rows attest source attribution only. Neither current
    process policy nor final module closure is established by this reader.
    """
    def role_source(name: str, maximum: int) -> bytes:
        """Consume captured immutable bytes, or perform a bounded live admission."""
        if source_snapshot is None:
            return _windows_role_source_bytes(root, name, maximum=maximum)
        payload: object = source_snapshot.get(name)
        if type(payload) is not bytes or len(payload) > maximum:
            raise ENV.Incomplete("Role source snapshot omits bounded immutable input bytes.")
        return payload

    payload: bytes = _windows_role_source_bytes(
        root, "policy/verification-manifest.toml", maximum=512 * 1024)
    if inventory is None:
        try:
            inventory = tomllib.loads(payload.decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Windows release role inventory is invalid UTF-8 TOML.") from error
    if type(inventory) is not dict:
        raise ENV.Incomplete("Windows release role inventory must be a table.")
    section: object = inventory.get(section_name)
    if (type(section) is not dict or set(section) != {"schema_version", "scope", "roles"}
            or type(section.get("schema_version")) is not int or section["schema_version"] != 1
            or type(section.get("scope")) is not str
            or section["scope"] != scope):
        raise ENV.Incomplete("Windows release role section differs from the bounded source-binding schema.")
    rows: object = section["roles"]
    if type(rows) is not list or len(rows) != len(expected):
        raise ENV.Incomplete("Windows role roster differs from its code-owned section.")
    checked: dict[str, WindowsReleaseRole] = {}
    row: object
    for row in rows:
        if type(row) is not dict or set(row) != set(WindowsReleaseRole._fields):
            raise ENV.Incomplete("Windows release role fields are missing or unknown.")
        field: str
        value: object
        for field, value in row.items():
            if field == "required_features":
                if (type(value) is not list or len(value) > 256
                        or any(type(feature) is not str or not 0 < len(feature) <= 128 for feature in value)):
                    raise ENV.Incomplete("Windows release role required features must be a string array.")
            elif type(value) is not str or not 0 < len(value) <= 256:
                raise ENV.Incomplete("Windows release role fields require exact string types.")
        role: str = row["role"]
        if role not in expected or role in checked:
            raise ENV.Incomplete("Windows release role is unknown or duplicated.")
        binding: WindowsReleaseRole = expected[role]
        wanted: dict[str, object] = dict(binding._asdict())
        wanted["required_features"] = list(binding.required_features)
        if row != wanted:
            raise ENV.Incomplete("Windows release role binding or pending qualification differs from its export owner.")
        try:
            manifest: dict = tomllib.loads(role_source(
                binding.cargo_manifest, 64 * 1024).decode("utf-8"))
        except (UnicodeError, ValueError) as error:
            raise ENV.Incomplete("Windows release role Cargo source is invalid UTF-8 TOML.") from error
        package: object = manifest.get("package")
        binaries: object = manifest.get("bin", [])
        if (type(package) is not dict or type(package.get("name")) is not str
                or package["name"] != binding.package or type(binaries) is not list
                or len(binaries) > 256 or any(type(binary) is not dict for binary in binaries)):
            raise ENV.Incomplete("Windows release role Cargo package or binary targets differ.")
        local_entry: str = str(Path(binding.entry_source).relative_to(Path(binding.cargo_manifest).parent))
        selected: list[dict] = [binary for binary in binaries
                                if binary.get("name") == binding.artifact.removesuffix(".exe")]
        if binding.cargo_target == "package-default-main":
            if (type(package.get("autobins", True)) is not bool or not package.get("autobins", True)
                    or selected or any(binary.get("path") == local_entry for binary in binaries)):
                raise ENV.Incomplete("Windows release role default main was disabled or substituted.")
        else:
            if (len(selected) != 1 or type(selected[0].get("path")) is not str
                    or selected[0]["path"] != local_entry
                    or type(selected[0].get("required-features", [])) is not list
                    or selected[0].get("required-features", []) != list(binding.required_features)):
                raise ENV.Incomplete("Windows release role declared entry or required features differ.")
        role_source(binding.entry_source, 512 * 1024)
        checked[role] = binding
    if set(checked) != set(expected):
        raise ENV.Incomplete("Windows role roster differs from its code-owned section.")
    return checked


def read_configuration(root: Path, snapshot: dict | None = None, *,
                       role_snapshot: dict[str, bytes] | None = None,
                       cng_snapshot: dict[str, bytes] | None = None,
                       service_libtest_snapshot: dict[str, bytes] | None = None,
                       prestart_compiler_snapshot: dict[str, bytes] | None = None,
                       msix_inert_snapshot: dict[str, bytes] | None = None,
                       prestart_identity_snapshot: dict[str, bytes] | None = None,
                       prestart_deployment_owner_snapshot: dict[str, bytes] | None = None,
                       prestart_guardian_snapshot: dict[str, bytes] | None = None,
                       prestart_watchdog_relay_snapshot: dict[str, bytes] | None = None,
                       prestart_observer_fixture_snapshot: dict[str, bytes] | None = None,
                       allocation_snapshot: dict[str, bytes] | None = None,
                       event_resource_snapshot: dict[str, bytes] | None = None,
                       engine_helper_snapshot: dict[str, bytes] | None = None) -> dict:
    require_clippy_locations(root)
    data = snapshot or {name: (root / name).read_bytes() for name in CONFIG_FILES}
    parsed = {name: tomllib.loads(data[name].decode("utf-8")) for name in CONFIG_FILES}
    policy = parsed["policy/rust-workspace.toml"]
    if set(policy) != {"workspace", "profile"} or set(policy["workspace"]) != {"lints"}:
        raise ENV.Incomplete("Rust workspace policy must contain only lints and profiles.")
    required = {
        "rust": {"warnings", "unsafe_code", "unsafe_op_in_unsafe_fn", "unused_unsafe",
                 "unused_must_use", "let_underscore_drop", "unused_macro_rules", "unused_lifetimes",
                 "unfulfilled_lint_expectations", "unknown_lints",
                 "renamed_and_removed_lints", "improper_ctypes", "improper_ctypes_definitions",
                 "unexpected_cfgs", "missing_docs", "unreachable_pub", "unused_qualifications"},
        "clippy": {"all", "pedantic", "missing_docs_in_private_items",
                   "undocumented_unsafe_blocks", "allow_attributes_without_reason",
                   "allow_attributes", "multiple_unsafe_ops_per_block", "unused_result_ok", "string_slice",
                   "unwrap_used", "expect_used", "panic", "todo", "unimplemented", "unreachable",
                   "dbg_macro", "let_underscore_must_use", "as_conversions", "mem_forget", "exit"},
        "rustdoc": {"all", "broken_intra_doc_links", "private_intra_doc_links"},
    }
    rules_by_tool = policy["workspace"]["lints"]
    if set(rules_by_tool) != set(required):
        raise ENV.Incomplete("Missing or unadmitted workspace lint tool tables.")
    for tool, names in required.items():
        if not names.issubset(rules_by_tool[tool]):
            raise ENV.Incomplete(f"Required strict lint missing from {tool} policy.")
    for tool, rules in policy["workspace"]["lints"].items():
        for name, value in rules.items():
            level = value.get("level") if isinstance(value, dict) else value
            if level != "deny":
                raise ENV.Incomplete(f"Unexpected non-deny workspace rule: {tool}::{name}")
            expected_priority = -1 if name in {"warnings", "all", "pedantic"} else 0
            priority = value.get("priority", 0) if isinstance(value, dict) else 0
            if priority != expected_priority:
                raise ENV.Incomplete(f"Unexpected workspace lint priority: {tool}::{name}")
    profiles = {
        "release": {"opt-level": 3, "lto": "thin", "codegen-units": 1,
                    "overflow-checks": True, "debug-assertions": False, "panic": "unwind",
                    "incremental": False, "debug": "limited", "strip": "none"},
        "verify-release": {"inherits": "release", "debug-assertions": True},
        "test": {"package": {"nevrotick-ui": {"debug": 0}}},
    }
    if (policy["profile"] != profiles
            or type(policy["profile"]["test"]["package"]["nevrotick-ui"]["debug"]) is not int):
        raise ENV.Incomplete("Workspace release/verification profiles differ from admitted policy.")
    inventory = parsed["policy/verification-manifest.toml"]
    if (inventory.get("schema_version") != 1
            or inventory.get("security_module_minimum_executable_line_percent") != 90
            or inventory.get("critical_file_minimum_mutation_percent") != 95):
        raise ENV.Incomplete("Verification policy must retain reviewed per-module/file thresholds.")
    windows_release_role_bindings(root, inventory, source_snapshot=role_snapshot)
    windows_service_libtest_role(root, inventory, source_snapshot=service_libtest_snapshot)
    windows_prestart_compiler_role_bindings(root, inventory,
                                            source_snapshot=prestart_compiler_snapshot)
    windows_msix_inert_role(root, inventory, source_snapshot=msix_inert_snapshot)
    windows_prestart_identity_role(root, inventory, source_snapshot=prestart_identity_snapshot)
    windows_prestart_deployment_owner_role(root, inventory, source_snapshot=prestart_deployment_owner_snapshot)
    windows_prestart_guardian_role(root, inventory, source_snapshot=prestart_guardian_snapshot)
    windows_prestart_watchdog_relay_role(root, inventory, source_snapshot=prestart_watchdog_relay_snapshot)
    windows_prestart_observer_fixture_role(
        root, inventory, source_snapshot=prestart_observer_fixture_snapshot)
    windows_cng_fixture_role_bindings(root, inventory, source_snapshot=cng_snapshot)
    windows_engine_diagnostic_roles(root, inventory, source_snapshot=engine_helper_snapshot)
    windows_engine_selected_roles(root, inventory, source_snapshot=engine_helper_snapshot)
    windows_allocation_observer_role(root, inventory, source_snapshot=allocation_snapshot)
    windows_allocation_managed_roles(root, inventory, source_snapshot=allocation_snapshot)
    windows_event_resource_role(root, inventory, source_snapshot=event_resource_snapshot)
    require_nextest_configuration(parsed[".config/nextest.toml"])
    require_analysis_configuration(parsed)
    native_configs = {
        "rustfmt.toml": {"edition": "2024", "style_edition": "2024", "newline_style": "Unix",
                         "max_width": 100, "hard_tabs": False, "tab_spaces": 4,
                         "reorder_imports": True, "reorder_modules": True, "force_explicit_abi": True},
        "clippy.toml": COMMON_CLIPPY,
        **dict.fromkeys(PURE_CLIPPY_FILES, PURE_CLIPPY),
    }
    for name, expected in native_configs.items():
        if parsed[name] != expected:
            raise ENV.Incomplete(f"Unadmitted configuration keys or values: {name}")
    return parsed


def require_clippy_locations(root: Path) -> None:
    """Reject missing, linked or shadowing Clippy policy before invoking Cargo.

    Only the root adapter policy and the three pure-role policies are admitted.
    Nested/alternate files must not change Clippy's nearest-file discovery.
    """
    admitted = {"clippy.toml", *PURE_CLIPPY_FILES}
    for name in admitted:
        path = root / name
        if path.is_symlink() or not path.is_file():
            raise ENV.Incomplete(f"Missing or linked admitted Clippy configuration: {name}")
    candidates = [root / ".clippy.toml"]
    crates = root / "crates"
    if crates.is_dir():
        candidates.extend(path for path in crates.rglob("*clippy.toml")
                          if path.name in {"clippy.toml", ".clippy.toml"})
    for path in candidates:
        if (path.exists() or path.is_symlink()) and str(path.relative_to(root)) not in admitted:
            raise ENV.Incomplete(f"Unadmitted shadow Clippy configuration: {path.relative_to(root)}")


def require_analysis_configuration(parsed: dict) -> None:
    """Reject silent auditor/mutation policy changes, including unknown keys.

    These are bootstrap policy invariants, not a dependency-graph, advisory-age
    or mutation-score gate. Future reviewed exceptions must update this policy
    deliberately alongside the tool's native configuration and controls.
    """
    denied = parsed.get("deny.toml", {}).get("bans", {})
    denied = denied.get("deny") if isinstance(denied, dict) else None
    held = {"ring", "aws-lc-rs", "aws-lc-sys", "aws-lc-fips-sys"}
    if (not isinstance(denied, list) or len(denied) != len(held)
            or any(not isinstance(entry, dict) or set(entry) != {"crate", "reason"}
                   or not isinstance(entry["crate"], str)
                   or not isinstance(entry["reason"], str) or not entry["reason"].strip()
                   for entry in denied)
            or {entry["crate"] for entry in denied} != held):
        raise ENV.Incomplete("Analysis policy must retain every reasoned held-provider ban.")
    expected = {
        "deny.toml": {
            "graph": {"all-features": False, "no-default-features": False},
            "output": {"feature-depth": 2},
            "advisories": {
                "db-urls": ["https://github.com/RustSec/advisory-db"],
                "unmaintained": "all", "unsound": "all", "yanked": "deny",
                "disable-yank-checking": False, "maximum-db-staleness": "P1D",
                "unused-ignored-advisory": "deny", "ignore": [],
            },
            "licenses": {
                "allow": ["GPL-2.0-only"], "confidence-threshold": 1.0,
                "include-dev": True, "include-build": True,
                "unused-allowed-license": "deny", "unused-license-exception": "deny",
                "exceptions": [], "private": {"ignore": False},
            },
            "bans": {
                "multiple-versions": "deny", "multiple-versions-include-dev": True,
                "wildcards": "deny", "allow-wildcard-paths": False,
                "highlight": "all", "deny": denied, "skip": [], "skip-tree": [],
                "build": {"allow-build-scripts": [], "executables": "deny",
                          "interpreted": "deny", "enable-builtin-globs": True,
                          "include-dependencies": True, "include-workspace": True,
                          "include-archives": True},
            },
            "sources": {
                "unknown-registry": "deny", "unknown-git": "deny",
                "allow-registry": ["https://github.com/rust-lang/crates.io-index"],
                "allow-git": [], "required-git-spec": "rev",
                "unused-allowed-source": "allow", "unused-allowed-org": "deny",
            },
        },
        ".cargo/audit.toml": {
            "advisories": {"ignore": [], "informational_warnings": ["unmaintained", "unsound", "notice"]},
            "database": {"url": "https://github.com/RustSec/advisory-db.git", "fetch": False, "stale": False},
            "output": {"deny": ["warnings"], "format": "json", "quiet": False, "show_tree": True},
            "yanked": {"enabled": True, "update_index": False},
        },
        ".cargo/mutants.toml": {
            "additional_cargo_args": ["--frozen"], "all_features": False,
            "cap_lints": False, "copy_vcs": False, "copy_target": False,
            "gitignore": True, "test_tool": "cargo", "test_workspace": True,
            "timeout_multiplier": 3.0, "build_timeout_multiplier": 2.0,
            "minimum_test_timeout": 10.0, "output": "target",
        },
    }

    def require(actual, admitted, path):
        if type(actual) is not type(admitted):
            raise ENV.Incomplete(f"Unadmitted analysis policy type: {path}")
        if isinstance(admitted, dict):
            if set(actual) != set(admitted):
                raise ENV.Incomplete(f"Unknown or missing analysis configuration keys: {path}")
            for key, value in admitted.items():
                require(actual[key], value, f"{path}.{key}")
        elif actual != admitted:
            raise ENV.Incomplete(f"Unadmitted analysis policy value: {path}")

    for name, admitted in expected.items():
        require(parsed.get(name), admitted, name)


def require_nextest_configuration(config: dict) -> None:
    """Nextest only warns about unknown keys; make them and weakened budgets fatal."""
    rebind_cases: tuple[str, ...] = (
        "three_real_requests_retain_distinct_identity_and_one_exact_origin",
        "ipv6_real_requests_retain_distinct_identity_and_one_exact_origin",
        "unavailable_measurements_still_consume_once_after_rejected_neighbors",
        "middle_request_timeout_preserves_earlier_facts_and_starts_final_attempt",
        "stop_preserves_first_completion_and_marks_third_not_started",
        "invalidation_preserves_first_completion_and_marks_third_not_started",
        "total_deadline_preserves_first_completion_and_prevents_third_send",
    )
    expected = {
        "nextest-version": {"required": "0.9.150", "recommended": "0.9.150"},
        "profile": {"default": {
            "default-filter": "all()", "test-threads": ENV.CPU_JOBS, "retries": 0,
            "flaky-result": "fail", "fail-fast": False, "global-timeout": "10m",
            "slow-timeout": {"period": "30s", "terminate-after": 2,
                             "grace-period": "5s", "on-timeout": "fail"},
            "leak-timeout": {"period": "500ms", "result": "fail"},
            "status-level": "all", "final-status-level": "all",
            "failure-output": "immediate-final", "success-output": "never",
            "overrides": [{
                "filter": " |\n".join(f"test(={name})" for name in rebind_cases) + "\n",
                "threads-required": "num-test-threads",
            }],
            "junit": {"path": "junit.xml", "report-name": "nevrotick",
                      "store-success-output": False, "store-failure-output": True,
                      "report-skipped": "all", "flaky-fail-status": "failure"},
        }},
    }
    if config != expected:
        raise ENV.Incomplete("Nextest configuration contains unknown keys or differs from admitted strict budgets.")


def require_warning_free(result: dict) -> str:
    output = ENV.require_ok(result)
    if re.search(r"(?im)^\s*warning(?:\[|:)", output):
        raise ENV.Incomplete("Tool returned success with warnings; strict policy requires clean configuration/output.")
    return output


def admit_extensions(root: Path) -> dict:
    """Hash executables before asking them to identify themselves."""
    policy = json.loads((root / "policy/tool-manifest.json").read_text())
    admitted = {}
    for entry in policy["tools"]:
        name = entry["name"]
        found = shutil.which(name)
        if not found:
            raise ENV.Incomplete(f"Missing admitted extension: {name}")
        path = Path(found).resolve()
        identity = ENV.require_admitted_binary(path, entry["binary_sha256"], name)
        output = ENV.require_ok(ENV.run([str(path), *entry["version_args"]], cwd=root))
        if not re.search(r"(?<![\d.])" + re.escape(entry["version"]) + r"(?![\d.])", output):
            raise ENV.Incomplete(f"Unexpected extension version: {name}")
        admitted[name] = {"path": str(path), "sha256": identity, "version": output}
    return admitted


def require_workspace_adoption(root: Path, policy: dict, metadata: dict) -> dict:
    manifest = root / "Cargo.toml"
    if not manifest.is_file():
        raise ENV.Incomplete("No application Cargo workspace exists; application checks remain pending.")
    workspace = tomllib.loads(manifest.read_text())
    if workspace.get("workspace", {}).get("lints") != policy["workspace"]["lints"]:
        raise ENV.Incomplete("Workspace lint tables differ from policy/rust-workspace.toml.")
    if workspace.get("profile") != policy["profile"]:
        raise ENV.Incomplete("Workspace profiles differ from policy/rust-workspace.toml.")
    result = ENV.run([metadata["tools"]["cargo"]["path"], "metadata", "--no-deps",
                      "--frozen", "--format-version", "1"], cwd=root)
    graph = json.loads(ENV.require_ok(result))
    members = set(graph["workspace_members"])
    packages = [package for package in graph["packages"] if package["id"] in members]
    if not packages or len(packages) != len(members):
        raise ENV.Incomplete("Workspace member selection is empty or incomplete.")
    manifests = []
    for package in packages:
        path = Path(package["manifest_path"])
        if not path.resolve().is_relative_to(root.resolve()):
            raise ENV.Incomplete("Workspace member is outside the admitted checkout.")
        parsed = tomllib.loads(path.read_text())
        if parsed.get("lints") != {"workspace": True}:
            raise ENV.Incomplete(f"Member must inherit all workspace lints: {package['name']}")
        manifests.append({"path": str(path.relative_to(root)), "sha256": ENV.digest(path)})
    return {"scope": "manifest policy adoption only; no application build/test execution",
            "members": manifests}


def fixture_command(metadata: dict, work: Path, command: list[str], extensions: dict) -> list[str]:
    toolchain = Path(metadata["tools"]["rustc"]["path"]).parent.parent
    args = ENV.sandbox_command(toolchain, work, command)
    offset = args.index("--")
    extra = ["--dir", "/tools"]
    for name, entry in extensions.items():
        extra.extend(["--ro-bind", entry["path"], f"/tools/{name}"])
    extra.extend(["--setenv", "PATH", "/tools:/toolchain/bin:/usr/bin:/bin"])
    return args[:offset] + extra + args[offset:]


def fixture_workspace_policy(snapshot: dict, adapter: str) -> str:
    """Scope the admitted test-debug budget to an existing synthetic adapter.

    Both fixed fixture graphs omit Slint. Preserve the validated policy's lint
    and profile values while naming their actual adapter for its package-only
    debug budget. This does not modify or relax the product policy.
    """
    if adapter not in {"nevrotick-policy-control", "adapter-control"}:
        raise ENV.Incomplete("Unknown synthetic fixture adapter.")
    fragment = snapshot["policy/rust-workspace.toml"].decode("utf-8")
    header = "[profile.test.package.nevrotick-ui]"
    if fragment.count(header) != 1:
        raise ENV.Incomplete("Expected exactly one admitted UI test-debug profile.")
    return fragment.replace(header, f"[profile.test.package.{adapter}]", 1)


PURE_API_HEALTHY = '''//! A pure-role explicit-input policy control.
/// Advance only the supplied coordinate without ambient state or effects.
#[must_use]
pub const fn explicit_tick(tick: u64) -> Option<u64> {
    tick.checked_add(1)
}
/// Compute a monotonic span from two supplied coordinates.
#[must_use]
pub fn explicit_monotonic_span(
    end: std::time::Instant,
    start: std::time::Instant,
) -> Option<std::time::Duration> {
    end.checked_duration_since(start)
}
/// Compute a UTC span from two supplied coordinates.
/// # Errors
/// Returns the supplied-coordinate ordering error when `end` precedes `start`.
pub fn explicit_utc_span(
    end: std::time::SystemTime,
    start: std::time::SystemTime,
) -> Result<std::time::Duration, std::time::SystemTimeError> {
    end.duration_since(start)
}
'''

PURE_ELAPSED_CONTROLS = (
    ("instant", "std::time::Instant::elapsed", '''
/// Deliberately read elapsed time from a supplied monotonic timestamp.
#[must_use]
pub fn ambient_monotonic_elapsed(since: std::time::Instant) -> std::time::Duration {
    use std::time::Instant as Clock;
    Clock::elapsed(&since)
}
'''),
    ("system-time", "std::time::SystemTime::elapsed", '''
/// Deliberately read elapsed time from a supplied UTC timestamp.
/// # Errors
/// Returns the standard error when the supplied coordinate is later than now.
pub fn ambient_utc_elapsed(
    since: std::time::SystemTime,
) -> Result<std::time::Duration, std::time::SystemTimeError> {
    since.elapsed()
}
'''),
)

PURE_API_VIOLATIONS = '''
/// Deliberately read the ambient monotonic clock through an alias.
#[must_use]
pub fn ambient_clock() -> std::time::Instant {
    use std::time::Instant as Clock;
    Clock::now()
}
/// Deliberately read the ambient UTC clock.
#[must_use]
pub fn ambient_utc() -> std::time::SystemTime {
    std::time::SystemTime::now()
}
/// Deliberately read ambient configuration through an alias.
/// # Errors
/// Returns the standard error when the synthetic variable is absent.
pub fn ambient_configuration() -> Result<String, std::env::VarError> {
    use std::env::var as read_environment;
    read_environment("NEVROTICK_PURE_CONTROL")
}
/// Deliberately read a file through an alias; this function is never executed.
/// # Errors
/// Returns the underlying file error.
pub fn read_external_file() -> std::io::Result<String> {
    use std::fs::read_to_string as read_file;
    read_file("synthetic-not-executed")
}
/// Deliberately name a socket effect; this function is never executed.
/// # Errors
/// Returns the underlying bind error.
pub fn bind_external_socket() -> std::io::Result<std::net::TcpListener> {
    std::net::TcpListener::bind("127.0.0.1:0")
}
/// Deliberately construct an external-work capability without executing it.
#[must_use]
pub fn external_command() -> std::process::Command {
    std::process::Command::new("synthetic-not-executed")
}
/// Deliberately name a thread effect; this function is never executed.
#[must_use]
pub fn external_thread() -> std::thread::JoinHandle<()> {
    std::thread::spawn(|| ())
}
/// A type-only effect capability, without calling its constructor.
pub type ExternalFile = std::fs::File;
/// Deliberately print from a calculation; this function is never executed.
pub fn implicit_output() {
    println!("synthetic-not-executed");
}
/// Deliberately capture ambient build configuration.
#[must_use]
pub const fn implicit_build_configuration() -> Option<&'static str> {
    option_env!("NEVROTICK_PURE_CONTROL")
}
'''


def qualify_pure_api_fixtures(root: Path, metadata: dict, evidence: dict,
                             snapshot: dict) -> None:
    """Exercise actual workspace discovery, alias bans and adapter permissions.

    These dependency-free functions are compiled, never executed. A healthy
    workspace and the identical adapter-role source distinguish policy rejection
    from compiler/setup failures. Every pure role must reject all three lints.
    """
    if shutil.disk_usage("/tmp").free < 512 * 1024 * 1024:
        raise ENV.Incomplete("Pure API fixtures require 512 MiB free scratch space.")
    lanes = evidence.setdefault("lanes", [])
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="nevrotick-pure-api-") as temporary:
        work = Path(temporary)
        fixture = work / "fixture"
        fixture.mkdir()
        (work / "cargo-home").mkdir()
        (fixture / ".cargo").mkdir()
        (fixture / ".cargo/config.toml").write_bytes(snapshot[".cargo/config.toml"])
        (fixture / "clippy.toml").write_bytes(snapshot["clippy.toml"])
        roles = [Path(name).parent.name for name in PURE_CLIPPY_FILES]
        members = [*roles, "adapter-control"]
        (fixture / "Cargo.toml").write_text(
            '[workspace]\nmembers = ' + json.dumps([f"crates/{name}" for name in members])
            + '\nresolver = "3"\n' + fixture_workspace_policy(snapshot, "adapter-control"))
        lock = "version = 4\n"
        for name in members:
            member = fixture / "crates" / name
            (member / "src").mkdir(parents=True)
            (member / "Cargo.toml").write_text(
                f'[package]\nname="{name}"\nversion="0.0.0"\nedition="2024"\n'
                '[lints]\nworkspace=true\n')
            (member / "src/lib.rs").write_text(PURE_API_HEALTHY)
            lock += f'\n[[package]]\nname="{name}"\nversion="0.0.0"\n'
        (fixture / "Cargo.lock").write_text(lock)
        for name in PURE_CLIPPY_FILES:
            (fixture / name).write_bytes(snapshot[name])
        toolchain = Path(metadata["tools"]["rustc"]["path"]).parent.parent

        def execute(label: str, selection: list[str], rejected: bool = False,
                    required: tuple[str, ...] | None = None) -> None:
            command = ["cargo", "clippy", *selection, "--all-targets", "--frozen",
                       "--jobs", str(ENV.CPU_JOBS), "--", "-D", "warnings"]
            result = ENV.run(ENV.sandbox_command(toolchain, work, command), cwd=root, timeout=90)
            lanes.append({"lane": label, "expected": "rejected" if rejected else "passed", **result})
            if not rejected:
                require_warning_free(result)
                return
            if required is None:
                required = ("disallowed_methods", "disallowed_types", "disallowed_macros", PURE_API_REASON,
                            "std::time::Instant::now", "std::time::SystemTime::now", "std::env::var",
                            "std::fs::read_to_string", "std::net::TcpListener::bind",
                            "std::process::Command::new", "std::thread::spawn")
            if (result["failure"] or result["exit_code"] == 0
                    or any(marker not in result["output"] for marker in required)):
                raise ENV.Incomplete(f"{label}: intended pure API rejection diagnostics absent.")

        execute("pure-explicit-input-workspace-positive", ["--workspace"])
        adapter = fixture / "crates/adapter-control/src/lib.rs"
        adapter.write_text(PURE_API_HEALTHY + PURE_API_VIOLATIONS
                           + "".join(control for _, _, control in PURE_ELAPSED_CONTROLS))
        execute("adapter-identical-capabilities-positive", ["--package", "adapter-control"])
        for name in roles:
            source = fixture / "crates" / name / "src/lib.rs"
            source.write_text(PURE_API_HEALTHY + PURE_API_VIOLATIONS)
            execute(f"{name}-ambient-capabilities-negative", ["--package", name], rejected=True)
            for label, method, control in PURE_ELAPSED_CONTROLS:
                source.write_text(PURE_API_HEALTHY + control)
                execute(f"{name}-{label}-elapsed-negative", ["--package", name],
                        rejected=True, required=("disallowed_methods", PURE_API_REASON, method))
            source.write_text(PURE_API_HEALTHY)
        source = fixture / "crates" / roles[0] / "src/lib.rs"
        source.write_text(PURE_API_HEALTHY + '''
/// Deliberately retain an ambient clock function without calling it.
#[must_use]
pub const fn ambient_clock_reader() -> fn() -> std::time::Instant {
    std::time::Instant::now
}
''')
        execute("pure-ambient-clock-function-reference-negative", ["--package", roles[0]],
                rejected=True, required=("disallowed_methods", PURE_API_REASON, "std::time::Instant::now"))
    evidence["status"] = "passed"
    evidence["scope"] = "selected direct API enforcement; no proof of effect-free wrappers/dependencies"


def qualify_fixtures(root: Path, metadata: dict, extensions: dict, evidence: dict,
                     snapshot: dict) -> None:
    if shutil.disk_usage("/tmp").free < 512 * 1024 * 1024:
        raise ENV.Incomplete("Strict fixture requires 512 MiB free scratch space.")
    lanes = evidence.setdefault("lanes", [])
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="nevrotick-strict-") as temporary:
        work = Path(temporary)
        fixture = work / "fixture"
        (fixture / "src").mkdir(parents=True)
        (work / "cargo-home").mkdir()
        (fixture / ".cargo").mkdir()
        (fixture / ".cargo/config.toml").write_bytes(snapshot[".cargo/config.toml"])
        for name in CONFIG_FILES:
            if name == "policy/rust-workspace.toml" or name == "policy/verification-manifest.toml":
                continue
            destination = fixture / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(snapshot[name])
        manifest = (
            '[package]\nname = "nevrotick-policy-control"\nversion = "0.0.0"\n'
            'edition = "2024"\nlicense = "GPL-2.0-only"\npublish = false\n'
            '[lints]\nworkspace = true\n[workspace]\nresolver = "3"\n'
        )
        (fixture / "Cargo.toml").write_text(manifest + fixture_workspace_policy(snapshot, "nevrotick-policy-control"))
        (fixture / "Cargo.lock").write_text(
            'version = 4\n\n[[package]]\nname = "nevrotick-policy-control"\nversion = "0.0.0"\n'
        )
        source = fixture / "src/lib.rs"
        source.write_text(SOURCE)

        def execute(label: str, command: list[str], diagnostic: str | None = None) -> str:
            result = ENV.run(fixture_command(metadata, work, command, extensions), cwd=root, timeout=90)
            lanes.append({"lane": label, "expected": "rejected" if diagnostic else "passed", **result})
            if diagnostic is None:
                return require_warning_free(result)
            if result["failure"] or result["exit_code"] == 0 or diagnostic not in result["output"]:
                raise ENV.Incomplete(f"{label}: required rejection diagnostic absent: {diagnostic}")
            return result["output"]

        cargo = ["cargo", "check", "--workspace", "--all-targets", "--frozen", "--jobs", "12"]
        clippy = ["cargo", "clippy", "--workspace", "--all-targets", "--frozen", "--jobs", "12",
                  "--", "-D", "warnings"]
        docs = ["cargo", "doc", "--workspace", "--no-deps", "--frozen", "--jobs", "12"]
        execute("format-positive", ["cargo", "fmt", "--all", "--", "--check"])
        execute("compiler-positive", cargo)
        execute("clippy-positive", clippy)
        # Existing clippy::all supplies clone_on_copy; these are new controls,
        # not a newly enabled rule or proof that all accidental clones are found.
        clone_healthy, clone_negatives = clone_policy_controls()
        source.write_text(with_control(clone_healthy))
        execute("clone-policy-positive", clippy)
        for label, negative, diagnostic in clone_negatives:
            source.write_text(with_control(negative))
            execute(label, clippy, diagnostic)
        source.write_text(SOURCE)
        # all already supplies let_underscore_future. A deliberate Drop is
        # cancellation, not execution; the forwarding neighbor retains ownership.
        future_healthy, future_negatives = future_policy_controls()
        source.write_text(with_control(future_healthy))
        execute("future-policy-positive", clippy)
        for label, negative, diagnostic in future_negatives:
            source.write_text(with_control(negative))
            execute(label, clippy, diagnostic)
        source.write_text(SOURCE)
        # One genuine neighbor exercises all four selected lint alternatives.
        # Each negative below changes only its own construct in this same source.
        # In particular, use an owned String rather than a mutex: the existing
        # let_underscore_lock rule must not masquerade as let_underscore_drop.
        four_lint_control = '''
/// Hold the owned value until the end of this scope.
pub fn retain_guard() {
    let _guard = String::from("guard");
}

/// Select a fixed byte through either of two deliberately exercised rules.
macro_rules! lint_choice {
    (first) => { 1_u8 };
    (second) => { 2_u8 };
}

/// Exercise the first macro rule.
pub const LINT_FIRST: u8 = lint_choice!(first);
/// Exercise the second macro rule.
pub const LINT_SECOND: u8 = lint_choice!(second);

/// Return the first borrow; the second input makes the named lifetime necessary.
#[must_use]
pub fn borrow_first<'a>(first: &'a str, _second: &str) -> &'a str {
    first
}

/// Return the byte-one tail only when the input has that UTF-8 boundary.
#[must_use]
pub fn checked_tail(value: &str) -> Option<&str> {
    value.get(1..)
}
'''
        source.write_text(with_control(four_lint_control))
        execute("four-lint-cohort-positive", clippy)
        for label, before, after, command, diagnostic in (
            ("let-underscore-drop-negative", 'let _guard = String::from("guard");',
             'let _ = String::from("guard");', cargo,
             "non-binding let on a type that has a destructor"),
            ("unused-macro-rules-negative", "lint_choice!(second)", "2_u8", cargo,
             "of macro `lint_choice` is never used"),
            ("unused-lifetimes-negative", "borrow_first<'a>", "borrow_first<'a, 'unused>", cargo,
             "lifetime parameter `'unused` never used"),
            ("clippy-string-slice-negative",
             "/// Return the byte-one tail only when the input has that UTF-8 boundary.\n"
             "#[must_use]\npub fn checked_tail(value: &str) -> Option<&str> {\n"
             "    value.get(1..)\n}",
             "/// Deliberately slice the synthetic input at byte one.\n"
             "/// # Panics\n"
             "/// Panics when byte one is outside the input or inside a UTF-8 character.\n"
             "#[must_use]\npub fn checked_tail(value: &str) -> Option<&str> {\n"
             "    Some(&value[1..])\n}", clippy,
             "indexing into a string may panic"),
        ):
            if four_lint_control.count(before) != 1:
                raise ENV.Incomplete(f"{label}: intended source control is absent or ambiguous.")
            source.write_text(with_control(four_lint_control.replace(before, after, 1)))
            execute(label, command, diagnostic)
        source.write_text(SOURCE)
        # This proves documentation presence on a private helper. Its prose and
        # semantic pre/postconditions still need independent contract review.
        private_control = '''
/// Return the checked successor through the private contract boundary.
#[must_use]
pub const fn private_contract_entry(value: u64) -> Option<u64> {
    checked_successor(value)
}

/// Return the successor or `None` on overflow, without modifying state.
const fn checked_successor(value: u64) -> Option<u64> {
    value.checked_add(1)
}
'''
        source.write_text(with_control(private_control))
        execute("private-contract-docs-positive", clippy)
        source.write_text(with_control(private_control.replace(
            "/// Return the successor or `None` on overflow, without modifying state.\n", ""
        )))
        execute("private-contract-docs-negative", clippy, "missing_docs_in_private_items")
        source.write_text(SOURCE)
        execute("rustdoc-positive", docs)
        tests = execute("unit-positive", ["cargo", "test", "--lib", "--frozen", "--jobs", "12"])
        ENV.require_test_count(tests, 2, "policy unit control")
        tests = execute("doctest-positive", ["cargo", "test", "--doc", "--frozen", "--jobs", "12"])
        ENV.require_test_count(tests, 1, "policy doctest control")
        execute("windows-compiler-positive", cargo + ["--target", ENV.WINDOWS_TARGET])
        for label, addition, diagnostic in (
            ("unsafe-negative", '\n/// Deliberately forbidden.\npub unsafe fn forbidden() {}\n',
             "declaration of an `unsafe` function"),
            ("missing-docs-negative", '\npub const UNDOCUMENTED: u8 = 0;\n', "missing documentation"),
            ("stale-expectation-negative", '\n#[expect(dead_code, reason = "deliberate control")]\n'
             '/// Public control.\npub const LIVE: u8 = 0;\n', "this lint expectation is unfulfilled"),
            ("unknown-cfg-negative", '\n#[cfg(nevrotick_unreviewed)]\nfn wrong_cfg() {}\n',
             "unexpected `cfg` condition name"),
            ("unknown-lint-negative", '\n#[deny(nevrotick_unknown_lint)]\n'
             '/// Deliberate lint control.\npub const UNKNOWN: u8 = 0;\n', "unknown lint"),
            ("ignored-result-negative", '\n/// Deliberate result control.\npub fn discard() { '
             'std::fs::read("synthetic-not-executed"); }\n', "unused `Result` that must be used"),
        ):
            source.write_text(with_control(addition))
            execute(label, cargo, diagnostic)
        for label, addition, diagnostic in (
            ("clippy-todo-negative", '\n/// Deliberate panic control.\npub fn prohibited() { todo!() }\n',
             "clippy::todo"),
            ("clippy-cast-negative", '\n/// Deliberate narrowing control.\n#[must_use]\n'
             'pub const fn narrow(value: u64) -> u8 { value as u8 }\n', "as_conversions"),
            ("clippy-ignored-result-negative", '\n/// Deliberate result control.\npub fn discard() { '
             'let _ = std::fs::read("synthetic-not-executed"); }\n', "let_underscore_must_use"),
            ("clippy-unwrap-negative", '\n/// Deliberate unwrap control.\n/// # Panics\n'
             '/// Panics when the value is absent.\n#[must_use]\n'
             'pub fn extract(value: Option<u8>) -> u8 { value.unwrap() }\n', "unwrap_used"),
            ("clippy-expect-negative", '\n/// Deliberate expect control.\n/// # Panics\n'
             '/// Panics when the value is absent.\n#[must_use]\n'
             'pub fn extract(value: Option<u8>) -> u8 { value.expect("synthetic") }\n', "expect_used"),
            ("clippy-reason-negative", '\n#[allow(dead_code)]\nfn unreasoned() {}\n',
             "allow_attributes_without_reason"),
            ("clippy-permanent-allow-negative", '\n#[allow(dead_code, reason = "isolated control")]\n'
             'fn permanently_suppressed() {}\n', "allow_attributes"),
            ("clippy-result-ok-negative", '\n/// Deliberate ignored error control.\n'
             'pub fn discard(value: Result<(), std::io::Error>) { value.ok(); }\n',
             "unused_result_ok"),
            ("clippy-test-unwrap-negative", '\n/// Deliberate test exemption control.\n/// # Panics\n'
             '/// Panics if the synthetic option is absent.\n#[test]\nfn test_scope() { '
             'let value = std::hint::black_box(Some(1_u8)); assert_eq!(value.unwrap(), 1); }\n',
             "unwrap_used"),
        ):
            source.write_text(with_control(addition))
            execute(label, clippy, diagnostic)
        unsafe_control = '''
/// Read one caller-owned byte.
///
/// # Safety
/// The pointer must be aligned, valid and initialized for a byte read.
#[expect(unsafe_code, reason = "isolated compiler control of a reviewed adapter exception")]
#[must_use]
pub unsafe fn read_control(pointer: *const u8) -> u8 {
    // SAFETY: The caller supplies the documented valid readable byte.
    unsafe { *pointer }
}
'''
        source.write_text(with_control(unsafe_control))
        execute("reasoned-unsafe-exception-positive", clippy)
        source.write_text(with_control(unsafe_control.replace(
            "unsafe { *pointer }",
            "unsafe { let first = *pointer; let second = *pointer; first.saturating_add(second) }",
        )))
        execute("multiple-unsafe-operations-negative", clippy, "multiple_unsafe_ops_per_block")
        source.write_text(with_control(unsafe_control.replace(
            "    // SAFETY: The caller supplies the documented valid readable byte.\n", ""
        )))
        execute("undocumented-unsafe-negative", clippy, "undocumented_unsafe_blocks")
        source.write_text(with_control('''
#[expect(dead_code, reason = "isolated control proves a fulfilled local expectation")]
/// Deliberately unused helper for the fulfilled-expectation control.
fn deliberately_unreferenced() {}

/// Preserve an intentionally consumed optional result.
#[must_use]
pub fn optional_result(value: Result<u8, std::io::Error>) -> Option<u8> {
    value.ok()
}
'''))
        execute("fulfilled-expectation-and-used-result-positive", clippy)
        source.write_text(SOURCE.replace("Advance a tick without wrapping.", "See [`MissingControlType`]."))
        execute("rustdoc-link-negative", docs, "unresolved link")
        source.write_text(SOURCE.replace("tick.checked_add(1)", "tick.checked_add( 1 )"))
        execute("format-negative", ["cargo", "fmt", "--all", "--", "--check"], "Diff in")
        source.write_text(SOURCE)
        execute("restored-clippy-positive", clippy)
        execute("restored-rustdoc-positive", docs)

        # Exercise optimized profile semantics, rather than only inspecting TOML.
        binary = fixture / "src/main.rs"
        binary.write_text('''//! Profile control.
fn main() {
    let value = std::hint::black_box(u8::MAX - 1);
    let increment = std::hint::black_box(1_u8);
    assert_eq!(value + increment, u8::MAX);
    assert_eq!(u8::MAX.checked_add(increment), None);
    println!("RELEASE_BOUNDARY_OK");
}
''')
        output = execute("release-boundary-positive", ["cargo", "run", "--release", "--frozen", "--jobs", "12"])
        if "RELEASE_BOUNDARY_OK" not in output:
            raise ENV.Incomplete("Optimized arithmetic positive observer did not execute.")
        binary.write_text('''//! Profile control.
fn main() {
    let value = std::hint::black_box(u8::MAX);
    let increment = std::hint::black_box(1_u8);
    println!("{}", value + increment);
}
''')
        execute("release-overflow-negative", ["cargo", "run", "--release", "--frozen", "--jobs", "12"],
                "attempt to add with overflow")
        binary.write_text('''//! Profile control.
fn main() {
    assert!(cfg!(debug_assertions));
    println!("VERIFY_PROFILE_OK");
}
''')
        output = execute("verify-release-positive", ["cargo", "run", "--profile", "verify-release",
                         "--frozen", "--jobs", "12"])
        if "VERIFY_PROFILE_OK" not in output:
            raise ENV.Incomplete("Verification profile observer did not execute.")
        binary.unlink()
        output = execute("nextest-positive", ["cargo", "nextest", "run", "--workspace", "--frozen",
                         "--user-config-file", "none", "--no-tests=fail", "--color", "never"])
        if not re.search(r"2 tests run: 2 passed", output):
            raise ENV.Incomplete("Nextest positive control did not execute exactly two tests.")
        execute("nextest-empty-negative", ["cargo", "nextest", "run", "--workspace", "--frozen",
                "--user-config-file", "none", "--no-tests=fail", "-E", "test(does_not_exist)",
                "--color", "never"], "no tests")
    evidence["status"] = "passed"
    evidence["scope"] = "fixed std-only controls; no application, dependency graph or Windows runtime qualification"


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixtures", action="store_true", help="exercise strict policy in isolated temporary workspaces")
    parser.add_argument("--workspace", action="store_true", help="check real workspace policy inheritance (no builds)")
    parser.add_argument("--pure-api-fixtures", action="store_true",
                        help="exercise only pure-role API restrictions and adapter controls")
    parser.add_argument("--json", type=Path, help="write exact command results to an external evidence path")
    parser.add_argument("--preview-contract", action="store_true",
                        help="check the selected UI preview admission and consumer seams")
    parser.add_argument("--fixture-toolchain-dir", type=Path,
                        help="use an explicitly admitted Linux runner toolchain for fixtures")
    parser.add_argument("--fixture-nextest", type=Path,
                        help="use the pinned nextest executable for explicit runner fixtures")
    args = parser.parse_args(argv)
    explicit_fixtures = args.fixture_toolchain_dir is not None or args.fixture_nextest is not None
    if explicit_fixtures and (not args.fixture_toolchain_dir or not args.fixture_nextest
                              or not args.fixtures or args.workspace or args.pure_api_fixtures
                              or args.preview_contract):
        parser.error("Both explicit fixture tool paths require --fixtures alone.")
    if args.preview_contract:
        if args.fixtures or args.workspace or args.pure_api_fixtures or args.json:
            parser.error("--preview-contract selects a separate source-only JSON report")
        try:
            from preview_contract import report as preview_report

            report = preview_report(ROOT)
        except (ImportError, OSError, ValueError) as error:
            report = {"scope": "UI preview source policy", "status": "incomplete", "error": str(error)}
        print(json.dumps(report, indent=2))
        return int(report["status"] != "passed")
    report = {"scope": "NevroTick strict development policy", "status": "incomplete"}
    receipt = None
    try:
        if args.json:
            receipt = ENV.external_receipt(args.json, ROOT)
        inputs = (*CONFIG_FILES, ".cargo/config.toml", "rust-toolchain.toml",
                  "policy/tool-manifest.json", "scripts/check-strict.py", "scripts/check-environment.py")
        if explicit_fixtures:
            inputs += ("scripts/verify.py",)
        snapshot = {name: (ROOT / name).read_bytes() for name in inputs}
        role_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_RELEASE_ROLE_SOURCES.items()
        }
        cng_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_CNG_ROLE_SOURCES.items()
        }
        service_libtest_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_SERVICE_LIBTEST_SOURCES.items()
        }
        prestart_compiler_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_COMPILER_SOURCES.items()
        }
        msix_inert_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_MSIX_INERT_SOURCES.items()
        }
        prestart_identity_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_IDENTITY_SOURCES.items()
        }
        prestart_deployment_owner_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES.items()
        }
        prestart_guardian_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_GUARDIAN_SOURCES.items()
        }
        prestart_watchdog_relay_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES.items()
        }
        prestart_observer_fixture_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES.items()
        }
        engine_helper_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_ENGINE_HELPER_SOURCES.items()
        }
        allocation_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_ALLOCATION_ROLE_SOURCES.items()
        }
        event_resource_snapshot: dict[str, bytes] = {
            name: _windows_role_source_bytes(ROOT, name, maximum=maximum)
            for name, maximum in WINDOWS_EVENT_RESOURCE_ROLE_SOURCES.items()
        }
        config = read_configuration(ROOT, snapshot, role_snapshot=role_snapshot,
                                    cng_snapshot=cng_snapshot,
                                    service_libtest_snapshot=service_libtest_snapshot,
                                    prestart_compiler_snapshot=prestart_compiler_snapshot,
                                    msix_inert_snapshot=msix_inert_snapshot,
                                    prestart_identity_snapshot=prestart_identity_snapshot,
                                    prestart_deployment_owner_snapshot=prestart_deployment_owner_snapshot,
                                    prestart_guardian_snapshot=prestart_guardian_snapshot,
                                    prestart_watchdog_relay_snapshot=prestart_watchdog_relay_snapshot,
                                    prestart_observer_fixture_snapshot=prestart_observer_fixture_snapshot,
                                    allocation_snapshot=allocation_snapshot,
                                    event_resource_snapshot=event_resource_snapshot,
                                    engine_helper_snapshot=engine_helper_snapshot)
        report["role_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in role_snapshot.items()
        }
        report["cng_role_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in cng_snapshot.items()
        }
        report["service_libtest_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in service_libtest_snapshot.items()
        }
        report["prestart_compiler_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in prestart_compiler_snapshot.items()
        }
        report["msix_inert_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in msix_inert_snapshot.items()
        }
        report["prestart_identity_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in prestart_identity_snapshot.items()
        }
        report["prestart_deployment_owner_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in prestart_deployment_owner_snapshot.items()
        }
        report["prestart_guardian_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in prestart_guardian_snapshot.items()
        }
        report["prestart_watchdog_relay_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in prestart_watchdog_relay_snapshot.items()
        }
        report["prestart_observer_fixture_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest()
            for name, data in prestart_observer_fixture_snapshot.items()
        }
        report["engine_helper_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in engine_helper_snapshot.items()
        }
        report["allocation_role_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in allocation_snapshot.items()
        }
        report["event_resource_role_source_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in event_resource_snapshot.items()
        }
        managed_supervisor: bytes
        managed_adapter: bytes
        managed_supervisor, managed_adapter = allocation_managed_source_bytes(
            allocation_snapshot["scripts/verify-time-domain-windows-allocation.py"])
        report["allocation_managed_source_sha256"] = {
            "native-supervisor.ps1": hashlib.sha256(managed_supervisor).hexdigest(),
            "native-supervisor-adapter.dll::csharp-source": hashlib.sha256(managed_adapter).hexdigest(),
        }
        if explicit_fixtures:
            import verify as product

            context = ENV.require_cargo_context(ROOT)
            toolchain = args.fixture_toolchain_dir.resolve(strict=True)
            nextest = args.fixture_nextest.resolve(strict=True)

            def runner_tools() -> dict:
                try:
                    return product.admit_tools(ROOT, toolchain, nextest, "portable")
                except product.ENV.Incomplete as error:
                    raise ENV.Incomplete(str(error)) from error

            identities = runner_tools()
            report["runner_tool_sha256"] = identities
            report["metadata"] = {"tools": {"rustc": {"path": str(toolchain / "bin/rustc")}}}
            report["extensions"] = {"cargo-nextest": {"path": str(nextest), "sha256": identities["cargo-nextest"]}}
            report["runner_smoke"] = {"status": "incomplete", "lanes": []}
            ENV.smoke(ROOT, report["metadata"], report["runner_smoke"])
        else:
            report["metadata"] = ENV.inspect(ROOT)
            report["extensions"] = admit_extensions(ROOT) if args.fixtures or not args.pure_api_fixtures else {}
        report["configuration_sha256"] = {
            name: hashlib.sha256(data).hexdigest() for name, data in snapshot.items()
        }
        if args.workspace:
            report["workspace"] = require_workspace_adoption(
                ROOT, config["policy/rust-workspace.toml"], report["metadata"]
            )
        if args.fixtures:
            report["fixtures"] = {"status": "incomplete", "lanes": []}
            qualify_fixtures(ROOT, report["metadata"], report["extensions"], report["fixtures"], snapshot)
        if args.fixtures or args.pure_api_fixtures:
            report["pure_api_fixtures"] = {"status": "incomplete", "lanes": []}
            qualify_pure_api_fixtures(ROOT, report["metadata"], report["pure_api_fixtures"], snapshot)
        if explicit_fixtures and (runner_tools() != identities
                                  or ENV.require_cargo_context(ROOT) != context):
            raise ENV.Incomplete("Explicit runner tooling or Cargo context changed during fixture execution.")
        require_clippy_locations(ROOT)
        if any((ROOT / name).read_bytes() != data for name, data in snapshot.items()):
            raise ENV.Incomplete("Policy/tooling inputs changed during the check; results are stale.")
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_RELEASE_ROLE_SOURCES[name]) != data
               for name, data in role_snapshot.items()):
            raise ENV.Incomplete("Workspace role source inputs changed during the check; results are stale.")
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_CNG_ROLE_SOURCES[name]) != data
               for name, data in cng_snapshot.items()):
            raise ENV.Incomplete("CNG role source inputs changed during the check; results are stale.")
        windows_cng_fixture_role_bindings(ROOT, config["policy/verification-manifest.toml"],
                                          source_snapshot=cng_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_SERVICE_LIBTEST_SOURCES[name]) != data
               for name, data in service_libtest_snapshot.items()):
            raise ENV.Incomplete("Service libtest source inputs changed during the check; results are stale.")
        windows_service_libtest_role(ROOT, config["policy/verification-manifest.toml"],
                                     source_snapshot=service_libtest_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_PRESTART_COMPILER_SOURCES[name]) != data
               for name, data in prestart_compiler_snapshot.items()):
            raise ENV.Incomplete("Pre-start compiler source inputs changed during the check; results are stale.")
        windows_prestart_compiler_role_bindings(
            ROOT, config["policy/verification-manifest.toml"],
            source_snapshot=prestart_compiler_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_MSIX_INERT_SOURCES[name]) != data
               for name, data in msix_inert_snapshot.items()):
            raise ENV.Incomplete("MSIX Inert source inputs changed during the check; results are stale.")
        windows_msix_inert_role(ROOT, config["policy/verification-manifest.toml"],
                               source_snapshot=msix_inert_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_PRESTART_IDENTITY_SOURCES[name]) != data
               for name, data in prestart_identity_snapshot.items()):
            raise ENV.Incomplete("Pre-start identity source inputs changed during the check; results are stale.")
        windows_prestart_identity_role(ROOT, config["policy/verification-manifest.toml"],
                                      source_snapshot=prestart_identity_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_PRESTART_DEPLOYMENT_OWNER_SOURCES[name]) != data
               for name, data in prestart_deployment_owner_snapshot.items()):
            raise ENV.Incomplete("Pre-start deployment owner source inputs changed during the check; results are stale.")
        windows_prestart_deployment_owner_role(ROOT, config["policy/verification-manifest.toml"],
                                               source_snapshot=prestart_deployment_owner_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_PRESTART_GUARDIAN_SOURCES[name]) != data
               for name, data in prestart_guardian_snapshot.items()):
            raise ENV.Incomplete("Pre-start guardian source inputs changed during the check; results are stale.")
        windows_prestart_guardian_role(ROOT, config["policy/verification-manifest.toml"],
                                       source_snapshot=prestart_guardian_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_PRESTART_WATCHDOG_RELAY_SOURCES[name]) != data
               for name, data in prestart_watchdog_relay_snapshot.items()):
            raise ENV.Incomplete("Pre-start watchdog/relay source inputs changed during the check; results are stale.")
        windows_prestart_watchdog_relay_role(ROOT, config["policy/verification-manifest.toml"],
                                            source_snapshot=prestart_watchdog_relay_snapshot)
        if any(_windows_role_source_bytes(
                ROOT, name, maximum=WINDOWS_PRESTART_OBSERVER_FIXTURE_SOURCES[name]) != data
               for name, data in prestart_observer_fixture_snapshot.items()):
            raise ENV.Incomplete("Pre-start observer fixture source inputs changed during the check; results are stale.")
        windows_prestart_observer_fixture_role(
            ROOT, config["policy/verification-manifest.toml"],
            source_snapshot=prestart_observer_fixture_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_ENGINE_HELPER_SOURCES[name]) != data
               for name, data in engine_helper_snapshot.items()):
            raise ENV.Incomplete("Engine helper role source inputs changed during the check; results are stale.")
        windows_engine_diagnostic_roles(ROOT, config["policy/verification-manifest.toml"],
                                        source_snapshot=engine_helper_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_ALLOCATION_ROLE_SOURCES[name]) != data
               for name, data in allocation_snapshot.items()):
            raise ENV.Incomplete("Allocation role source inputs changed during the check; results are stale.")
        windows_allocation_observer_role(ROOT, config["policy/verification-manifest.toml"],
                                         source_snapshot=allocation_snapshot)
        windows_allocation_managed_roles(ROOT, config["policy/verification-manifest.toml"],
                                         source_snapshot=allocation_snapshot)
        if any(_windows_role_source_bytes(ROOT, name, maximum=WINDOWS_EVENT_RESOURCE_ROLE_SOURCES[name]) != data
               for name, data in event_resource_snapshot.items()):
            raise ENV.Incomplete("Event resource role source inputs changed during the check; results are stale.")
        windows_event_resource_role(ROOT, config["policy/verification-manifest.toml"],
                                    source_snapshot=event_resource_snapshot)
        report["status"] = "passed"
    except (ENV.Incomplete, OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        report["error"] = str(error)
    if receipt is not None:
        try:
            ENV.external_receipt(args.json, ROOT).write_text(json.dumps(report, indent=2) + "\n")
        except (ENV.Incomplete, OSError) as error:
            report["status"] = "incomplete"
            report["error"] = str(error)
    print(f"{report['status'].upper()}: {report['scope']}")
    if "error" in report:
        print(report["error"], file=sys.stderr)
    elif not args.workspace:
        print("Application workspace/critical-code gates remain pending; fixture results have bootstrap scope.")
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
